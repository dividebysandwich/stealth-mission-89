// The palette material for the OpenGL headset renderer (src/glvr), palette.wgsl translated:
// colour words, haze, face shading, the background (sky bands, night sky, stratus beyond its
// planes, lightning), clouds and smoke plumes, dot lights, the lighting options (local lights;
// no sun shadows yet), FLIR, night vision. Both eyes in one pass (GL_OVR_multiview2; one view
// with SINGLE). Compiled with VERTEX or FRAGMENT, a kind (render.rs `Kind`): BACKGROUND, CLOUD
// (palette_material.rs `KIND_CLOUD`), DOT (dots.rs `dot_batch`), LIVERY, SOLID or SOLID and
// PLAIN; and before this file a `const bool` for every effect (render.rs `FEATURES`: MODERN, LIT,
// MIST, ...), true if it can show. What is off must be left out by the compiler, not skipped by
// a uniform at run time: on the Steam Frame's GPU the size of the program alone is most of what
// a pixel costs (skipping short branches is dearer than running them, so it runs them).

layout(std140) uniform Globals {
    vec4 palette[256];
    vec4 sky_ring[4];
    vec4 ground_g[4];
    // x: haze enabled, y: metres per world unit, z: FLIR, w: modern mode
    vec4 params;
    vec4 sun;
    vec4 ambient;
    vec4 light_info;
    vec4 dots;
    vec4 local_lights[64];
    vec4 clouds;
    vec4 weather;
    vec4 noise;
    vec4 stratus;
    vec4 bolt_a;
    vec4 bolt_b;
    vec4 sky_sun;
    vec4 sky_moon;
    vec4 sky_night;
    vec4 recon_palette[256];
    vec4 moon;
    vec4 shadow;
    vec4 shadow_bounds;
    // The key light's cascades (palette.wgsl; unused here: no sun shadows).
    mat4 shadow_cascades[4];
    vec4 shadow_texel;
    vec4 shadow_light;
    // Storm haze under an overcast: strength 0..1 (x), visibility in metres (y).
    vec4 storm_haze;
    vec4 burst;
    vec4 burst_colour;
    vec4 atmos;
    vec4 shadow_grid;
    vec4 shadow_far;
    // Night sky extras (x, y, z); desert specks (w).
    vec4 sky_fx;
    vec4 retro;
    vec4 shadow_cells[144];
    vec4 shadow_clouds[112];
    // The stars' frame (palette.wgsl).
    vec4 star_frame[3];
    // The sea (palette.wgsl).
    vec4 sea;
    // The simulated ocean (palette.wgsl `ocean`, `ocean_mask`, `ocean_levels`).
    vec4 ocean;
    vec4 ocean_mask;
    vec4 ocean_levels[4];
    // Aircraft stirring the water (palette.wgsl `downwash`, `wash_vel`).
    vec4 downwash[2];
    vec4 wash_vel[2];
    // The cirrus (palette.wgsl `cirrus`).
    vec4 cirrus;
    // World lighting (palette.wgsl `world_sky`, `world_ground`; unused here).
    vec4 world_sky;
    vec4 world_ground;
    // The towns' lights and floating origin (also for absolute heights; always supplied).
    vec4 city;
    vec4 city_origin;
    // The stratus sheet's species and the high clouds' genus (palette.wgsl `deck_cells`...).
    vec4 deck_cells;
    vec4 deck_weights;
    vec4 deck_look;
    vec4 deck_grain;
    vec4 high;
    vec4 ground_detail;
    // Reflections (the `REFLECT` variants): x 1 on glass, y 1 on water.
    vec4 reflections;
} g;

uniform mat4 u_view_proj[2];
uniform vec3 u_eye[2];
uniform vec3 u_forward[2];
uniform uint u_word;
// The stratus sheet's halves (palette_material.rs), and the coverage from which it is solid.
const uint FLAG_DECK_SOLID = 4096u;
const uint FLAG_DECK_THIN = 8192u;
const uint FLAG_CIRRUS = 16384u;
const uint FLAG_CLOUD_FACETS = 32768u;
const float DECK_SOLID = 0.97;
uniform uint u_flags;
// The image's size in pixels, each eye's projection y scale, whether a dot batch carries a
// colour per dot.
uniform vec2 u_viewport;
// Whether the program draws water: not the sky, the lamps, the clouds, the painted aircraft and
// the `SOLID` surfaces, those without holes that are no water (render.rs `draw_world`). The
// water's code is left out of theirs by the compiler: switched off by a flag it still made every
// pixel of the ground dearer, and its `discard`s kept the GPU from skipping what is hidden.
#if defined(SOLID) || defined(BACKGROUND) || defined(DOT) || defined(CLOUD) || defined(LIVERY)
const bool WET = false;
#else
const bool WET = true;
#endif
// Whether the program draws walls with windows (WORD_WINDOWS) or glass (0x90, 0x91): not the
// PLAIN surfaces, most of the ground, nor lamps, clouds and the sky.
#if defined(PLAIN) || defined(DOT) || defined(CLOUD) || defined(BACKGROUND)
const bool WALLS = false;
#else
const bool WALLS = true;
#endif
uniform float u_proj_y[2];
uniform uint u_dot_colour;
// The ocean (palette.wgsl `ocean_disp`, `ocean_deriv`, `ocean_mask`).
uniform sampler2DArray u_ocean_disp;
uniform sampler2DArray u_ocean_deriv;
// The sheet clouds' patterns (weather/sheets.rs).
uniform sampler2DArray u_cloud_sheets;
uniform sampler2D u_ocean_mask;
const uint FLAG_OCEAN = 512u;
const vec3 OCEAN_LENGTHS = vec3(640.0, 80.0, 10.0);
const float OCEAN_CELL0 = 0.5;
const float OCEAN_HALF = 32.0;
const uint OCEAN_LEVELS = 8u;

vec2 ocean_level_centre(uint l) {
    vec4 v = g.ocean_levels[l >> 1u];
    return (l & 1u) == 0u ? v.xy : v.zw;
}

vec2 ocean_mask_at(vec2 p) {
    if (g.ocean_mask.w == 0.0) {
        return vec2(0.0);
    }
    vec2 uv = (p - g.ocean_mask.xy) / g.ocean_mask.z;
    if (any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) {
        return vec2(0.0);
    }
    return textureLod(u_ocean_mask, uv, 0.0).rg;
}

const uint MAX_LOCAL_LIGHTS = 32u;
const uint LIGHT_SHADOWS = 1u;
const uint LIGHT_LOCAL = 2u;
const uint LIGHT_MOON_KEY = 4u;
const uint TAG_SMOKE = 8192u;
const uint TAG_SMOKE_FIRE = 16384u;
const uint TAG_WARM = 2048u;
const uint TAG_HOT = 131072u;
const uint TAG_DOT_NEAR = 4096u;
const uint TAG_DOT_SPOT = 32768u;
const uint TAG_DOT_FAR = 2147483648u;
const uint TAG_VERTEX_HAZE = 1073741824u;
const uint TAG_HILLS = 65536u;
const uint WORD_FLAT_LIT = 65536u;
// palette.wgsl's ground drawing keys (scenery/projection.rs, whose `shader_constants_match`
// test checks these too): a key moves a surface PRIORITY_STEP of its distance towards the eye,
// PRIORITY_STEP_HI per key above PRIORITY_KNEE.
const uint PROJECT_TILE = 536870912u;
const float PRIORITY_STEP = 0.0000005;
const float PRIORITY_STEP_HI = 0.000008;
const float PRIORITY_KNEE = 368.0;
const uint PRIORITY_SHIFT = 18u;
const uint PRIORITY_MASK = 2047u;
const uint WORD_KEY_SHIFT = 21u;
const uint WORD_GROUND = 524288u;
// palette.wgsl `FLAG_GLOW`: the towns' glowing lamps.
const uint FLAG_GLOW = 1024u;
const float DOT_FAR_MIN = 3000.0;
const float AIRCRAFT_NIGHT = 0.95;
const uint CLOUD_RAMP = 0xE0u;
const uint WORD_PER_VERTEX = 0xFFFFFFFFu;
const float DOT_SIZE = 0.6;
const float DOT_MIN_PIXELS = 2.0;

// Whether the goggles see pixel `frag` (palette.wgsl `nvg_seen`, light_info.z): everywhere, or
// with their tube (3) only inside it (`in_tube`; the offscreen pictures whole).
bool nvg_seen(vec2 frag) {
    float z = g.light_info.z;
    if (z < 2.5) { return z != 0.0; }
    return in_tube(frag);
}

#ifdef VERTEX
#ifndef SINGLE
layout(num_views = 2) in;
#endif
layout(location = 0) in vec3 a_position;
#ifdef DOT
layout(location = 2) in vec2 a_corner;
layout(location = 3) in uint a_colour;
flat out uint v_dot_colour;
// The quad corner (xy, -1..1) and the dot's size over the lamp's (z: above 1 a goggles halo).
out vec3 v_dot_uv;
const float NVG_HALO = 3.5;
#endif
// Per instance: the model matrix (locations 4..7) and the mesh tag.
layout(location = 4) in mat4 a_model;
layout(location = 8) in uint a_tag;
// The colour word of each vertex, with u_word WORD_PER_VERTEX (a mesh of several colours).
layout(location = 9) in uint a_word;
#ifdef LIVERY
// An aircraft's face on its livery's texture (xy), the light baked into its colour (z; 0: the
// face takes no paint).
layout(location = 10) in vec3 a_livery;
out vec3 v_livery;
#endif
flat out uint v_word;
out vec3 v_world;
// The waves' mesh (palette.wgsl `VertexOutput::ocean`).
out vec4 v_ocean;

// palette.wgsl `ocean_vertex`.
vec4 ocean_vertex(vec3 cell) {
    uint l = uint(cell.y + 0.5);
    float s = OCEAN_CELL0 * exp2(float(l));
    vec2 c = ocean_level_centre(l);
    float edge = max(abs(cell.x), abs(cell.z)) / OCEAN_HALF;
    vec2 p = c + cell.xz * s;
    float foot = s;
    if (l + 1u < OCEAN_LEVELS) {
        float k = clamp((edge - 0.75) / 0.2, 0.0, 1.0);
        vec2 gr = cell.xz * 0.5;
        p -= (gr - floor(gr)) * 2.0 * s * k;
        foot = s * (1.0 + k);
    }
    float rise = ocean_mask_at(p).y * g.ocean.y;
    if (l + 1u == OCEAN_LEVELS) {
        rise *= 1.0 - smoothstep(0.8, 1.0, edge);
    }
    vec2 w = p + g.noise.xy;
    float n = float(textureSize(u_ocean_disp, 0).x);
    vec3 d = vec3(0.0);
    for (uint i = 0u; i < 3u; i++) {
        float len = OCEAN_LENGTHS[i];
        float lod = log2(max(foot * n / len, 1.0));
        d += textureLod(u_ocean_disp, vec3(w / len, float(i)), lod).xyz;
    }
    d *= rise;
    v_ocean = vec4(p, float(l), rise);
    return vec4(p.x + d.x, d.y - g.city_origin.y, p.y + d.z, 1.0);
}
flat out uint v_fog;
flat out float v_fog_f;
// Bit 0: warm object or dot light (FLIR); bit 1: aircraft; bit 2: spotting dot; bit 3: the
// hills' ground; bit 4: lit as flat ground (the hills' skirts); bit 5: hot (FLIR: a unit, a
// fire or a dot light); bits 6 and 7: a field's crop rows run along x or along z (DETAIL); bit
// 8: the scenery's ground (WORD_GROUND); bit 9: a wall with windows (WORD_WINDOWS; with bit 6
// a house's few).
flat out uint v_warm;
#ifdef CLOUD
// Smoke volumes, in the plume's local space (unit radius, y 0..1): position (w: noise offset),
// eye (w: 1 smoke, 2 smoke over a fire), sun direction, scale (metres per local unit).
out vec4 v_puff_pos;
flat out vec4 v_puff_eye;
flat out vec3 v_puff_sun;
flat out vec3 v_puff_scale;
#endif

const float AIRCRAFT_DOT_METRES = 0.3;
const float AIRCRAFT_DOT_MAX = 5.0;
const float DOT_RANGE = 30000.0;
const float DOT_VIS_FACTOR = 1.5;
const float DOT_NEAR = 0.4;
const float SPOT_PIXELS = 12.0;
// In a headset's eyes that many pixels are too small an aircraft to make out: there its dot
// stays until it also spans this angle (rad; 12 m at 600 m).
const float SPOT_XR_ANGLE = 0.02;

#ifdef DOT
// palette.wgsl `glow_lamp`.
const float GLOW_PIXELS = 2.4;
const float GLOW_REF = 1500.0;
const float GLOW_MIN = 1.2;
const float GLOW_GAIN = 2.0;
const float GLOW_MAX = 7.0;
const float GLOW_QUAD = 2.2;
const float GLOW_RANGE_DIM = 0.3;
const float GLOW_WINDOW_FADE = 500.0;

vec2 glow_lamp(uint word, float dist, float focal) {
    float level = float((word >> 8u) & 15u) / 15.0;
    uint kind = (word >> 12u) & 3u;
    uint seed = word >> 18u;
    float b = GLOW_GAIN * (0.25 + 0.75 * level);
    float scale = min(u_viewport.y / 1080.0, focal / 935.0);
    float core = GLOW_PIXELS * scale * sqrt((0.25 + 0.75 * level) * GLOW_REF / max(dist, 30.0));
    float least = GLOW_MIN * max(scale, 0.75);
    if (core < least) {
        b *= core / least;
        core = least;
    }
    core = min(core, GLOW_MAX * scale);
    float range = DOT_RANGE * (GLOW_RANGE_DIM + (1.0 - GLOW_RANGE_DIM) * level);
    if (g.weather.z > 0.0) {
        range = min(range, g.weather.z * DOT_VIS_FACTOR);
    }
    b *= 1.0 - smoothstep(range * 0.6, range, dist);
    if (kind == 1u) {
        b *= smoothstep(g.city.y, g.city.y + GLOW_WINDOW_FADE, dist);
    }
    float twinkle = sin(g.dots.y * (2.0 + float(seed & 7u)) + float(seed)) * smoothstep(3000.0, 9000.0, dist);
    b *= 1.0 + 0.25 * twinkle;
    return vec2(core * GLOW_QUAD, b);
}
#endif

float level_unit(uint code) {
    switch (code) {
        case 0u: return 0.5;
        case 1u: return 1.0;
        case 2u: return 4.0;
        case 3u: return 16.0;
        case 4u: return 64.0;
        default: return 0.125;
    }
}

void main() {
    vec3 eye = u_eye[VIEW];
    uint tag = a_tag;
    // A ground surface's drawing key (palette.wgsl `vertex`): flat tile primitives flattened
    // onto their tile's plane, the key's order kept by a relative reversed-depth bias.
    vec3 local = a_position;
    float priority = 0.0;
    if ((!WET || (u_flags & FLAG_OCEAN) == 0u) && (tag & (TAG_SMOKE | TAG_DOT_SPOT | 128u)) == 0u) {
        priority = float((tag >> PRIORITY_SHIFT) & PRIORITY_MASK);
        if ((tag & PROJECT_TILE) != 0u) {
            local.y = 0.0;
        }
        if (u_word == WORD_PER_VERTEX && ((a_word & WORD_GROUND) != 0u || (tag & TAG_HILLS) != 0u)) {
            priority = float((a_word >> WORD_KEY_SHIFT) & PRIORITY_MASK);
        }
    }
    vec4 world = a_model * vec4(local, 1.0);
    v_ocean = vec4(0.0);
    if (WET && (u_flags & FLAG_OCEAN) != 0u) {
        world = ocean_vertex(a_position);
    }
#ifdef LIVERY
    v_livery = a_livery;
#endif
    v_world = world.xyz;
    gl_Position = u_view_proj[VIEW] * world;
    gl_Position.z *= 1.0 + min(priority, PRIORITY_KNEE) * PRIORITY_STEP
        + max(priority - PRIORITY_KNEE, 0.0) * PRIORITY_STEP_HI;
    v_word = u_word == WORD_PER_VERTEX ? a_word & 0xFFFFu : u_word;
    v_warm = ((tag & (TAG_WARM | 128u)) != 0u ? 1u : 0u) | (((tag & 7u) == 5u) ? 2u : 0u)
        | ((tag & (TAG_DOT_SPOT | 128u)) == (TAG_DOT_SPOT | 128u) ? 4u : 0u)
        | ((tag & (TAG_HILLS | TAG_SMOKE | TAG_DOT_SPOT | 128u)) == TAG_HILLS ? 8u : 0u)
        | (u_word == WORD_PER_VERTEX && (a_word & WORD_FLAT_LIT) != 0u ? 16u : 0u)
        | (u_word == WORD_PER_VERTEX ? ((a_word >> 17u) & 15u) << 6u : 0u)
        | (u_word == WORD_PER_VERTEX ? ((a_word >> 21u) & 0x7FFu) << 16u : 0u)
        | ((tag & 128u) != 0u
            || (tag & (TAG_WARM | TAG_HOT | TAG_SMOKE | TAG_DOT_SPOT)) == (TAG_WARM | TAG_HOT) ? 32u : 0u);
#ifdef CLOUD
    v_puff_pos = vec4(0.0);
    v_puff_eye = vec4(0.0);
    v_puff_sun = vec3(0.0);
    v_puff_scale = vec3(1.0);
    if ((tag & TAG_SMOKE) != 0u) {
        mat3 m = mat3(a_model);
        vec3 s2 = vec3(dot(m[0], m[0]), dot(m[1], m[1]), dot(m[2], m[2]));
        vec3 o = a_model[3].xyz;
        vec3 eye_local = (transpose(m) * (eye - o)) / s2;
        v_puff_pos = vec4(a_position, float(tag >> 16u) * 0.01);
        v_puff_eye = vec4(eye_local, (tag & TAG_SMOKE_FIRE) != 0u ? 2.0 : 1.0);
        v_puff_sun = normalize((transpose(m) * g.sun.xyz) / s2);
        v_puff_scale = sqrt(s2);
    }
#endif
#ifdef DOT
    // Spread by the quad corner to a constant size in pixels: in XR at most a 320x200 pixel's
    // angular size.
    v_dot_colour = u_dot_colour != 0u ? a_colour : (u_word & 0xFFu);
    v_dot_uv = vec3(a_corner * 2.0, 1.0);
    if (((tag >> 7u) & 1u) == 1u) {
        vec3 center = world.xyz;
        bool spot = (tag & TAG_DOT_SPOT) != 0u;
        float spot_m = float((tag >> 16u) & 0xFFu);
        if (spot) {
            center = center + normalize(eye - center) * spot_m;
        }
        vec4 clip = u_view_proj[VIEW] * vec4(center, 1.0);
        vec2 vp = u_viewport;
        float py = abs(u_proj_y[VIEW]);
        float px = max(vp.y / 200.0 * DOT_SIZE, DOT_MIN_PIXELS);
        if (g.dots.x > 0.0) {
            px = min(px, max(g.dots.x * 0.5 * vp.y * py, DOT_MIN_PIXELS));
        }
        if ((tag & 7u) == 5u) {
            float lamp = AIRCRAFT_DOT_METRES * 0.5 * vp.y * py / max(clip.w, 0.01);
            px = max(px, min(lamp, px * AIRCRAFT_DOT_MAX));
        }
        uint tenths = (tag >> 24u) & 0x7Fu;
        px = tenths != 0u ? px * float(tenths) / 10.0 : px * float(((tag >> 8u) & 7u) + 1u);
        bool bright = (tag & 7u) == 5u || tenths > 10u || ((tag >> 8u) & 7u) != 0u;
        // Glowing lamps: their own size, and their brightness for the fragment (negative).
        bool glowing = (u_flags & FLAG_GLOW) != 0u;
        if (glowing) {
            vec2 lamp = glow_lamp(a_colour, distance(center, eye), 0.5 * vp.y * py);
            px = lamp.x;
            v_dot_uv.z = -lamp.y;
        }
        if (g.light_info.z > 1.5 && bright && !spot && !glowing
                && nvg_seen((clip.xy / clip.w * 0.5 + 0.5) * vp)) {
            px *= NVG_HALO;
            v_dot_uv.z = NVG_HALO;
        }
        v_world = center;
        gl_Position = clip + vec4(a_corner * px * 2.0 / vp * clip.w, 0.0, 0.0);
        float range = DOT_RANGE;
        if (g.weather.z > 0.0) {
            range = min(range, g.weather.z * DOT_VIS_FACTOR);
        }
        if ((tag & TAG_DOT_NEAR) != 0u) {
            range = range * DOT_NEAR;
        }
        float span = spot_m * 0.5 * vp.y * py / max(clip.w, 0.01);
        float dist = distance(center, eye);
        bool near = (tag & TAG_DOT_FAR) != 0u && dist < DOT_FAR_MIN;
        bool eyes = g.dots.x > 0.0 && any(greaterThanEqual(abs(vp - g.dots.zw), vec2(0.5)));
        bool seen = spot && span > SPOT_PIXELS && (!eyes || spot_m > SPOT_XR_ANGLE * dist);
        if (dist > range || near || seen || (glowing && v_dot_uv.z > -1e-3)) {
            // Out of range: a degenerate quad outside the clip volume.
            gl_Position = vec4(0.0, 0.0, -1.0, 1.0);
        }
    }
#endif
    // Per-object haze: fog = clamp((depth/512 in object units) - sizeClass, 0, 31) >> 1
    uint size_class = (tag >> 3u) & 7u;
    uint no_fog = (tag >> 6u) & 1u;
    vec3 origin = a_model[3].xyz;
    if ((tag & TAG_VERTEX_HAZE) != 0u && (tag & (TAG_SMOKE | TAG_DOT_SPOT | 128u)) == 0u) {
        origin = world.xyz;
    }
    float depth_m = max(dot(origin - eye, u_forward[VIEW]), 0.0);
    float depth_units = depth_m * max(g.weather.x, 1.0) / (g.params.y * level_unit(tag & 7u));
    int d = int(depth_units / 512.0) - int(size_class);
    uint fog = uint(clamp(d, 0, 31)) >> 1u;
    float fog_f = clamp(depth_units / 512.0 - float(size_class), 0.0, 31.0) / 2.0;
    if (no_fog == 1u || g.params.x == 0.0) {
        fog = 0u;
        fog_f = 0.0;
    }
    v_fog = fog;
    v_fog_f = fog_f;
}
#endif

#ifdef FRAGMENT
#ifdef DOT
flat in uint v_dot_colour;
in vec3 v_dot_uv;
#endif
flat in uint v_word;
in vec3 v_world;
in vec4 v_ocean;
#ifdef LIVERY
in vec3 v_livery;
uniform sampler2D u_livery;
// The livery's paint here (a: 0 where the model keeps its own colour), read in `main`.
vec4 livery_paint;
#endif
flat in uint v_fog;
flat in float v_fog_f;
flat in uint v_warm;
#ifdef CLOUD
in vec4 v_puff_pos;
flat in vec4 v_puff_eye;
flat in vec3 v_puff_sun;
flat in vec3 v_puff_scale;
#endif
layout(location = 0) out vec4 o_colour;

vec3 eye_pos() {
    return u_eye[VIEW];
}

float ring(vec4 arr[4], uint i) {
    return arr[i >> 2u][i & 3u];
}

// `nvg_seen` for this fragment (set first thing in `main`): the darkness of the night is lifted
// where the goggles see (`night_dark`).
bool nvg_px = false;

// A recon camera's view (recon.rs), by its picture size: it sees by day and night alike.
bool recon_view() {
#ifndef SINGLE
    return false;
#endif
    return all(lessThan(abs(u_viewport - g.sky_night.zw), vec2(0.5)));
}

vec3 pal(uint i) {
    if (recon_view()) {
        return g.recon_palette[i & 0xFFu].rgb;
    }
    return g.palette[i & 0xFFu].rgb;
}

uint haze(uint idx, uint fog) {
    if (idx < 0xA0u || fog == 0u) {
        return idx;
    }
    return max(idx & 0xF0u, idx - min(fog, idx));
}

vec3 haze_smooth(uint idx, float fog) {
    if (idx < 0xA0u || fog <= 0.0) {
        return pal(idx);
    }
    uint lo = haze(idx, uint(floor(fog)));
    uint hi = haze(idx, uint(floor(fog)) + 1u);
    return mix(pal(lo), pal(hi), fract(fog));
}

uvec2 band(vec3 dir) {
    float horiz = max(length(dir.xz), 1e-6);
    float r = 256.0 * abs(dir.y) / horiz;
    uint k = 0u;
    if (dir.y >= 0.0) {
        for (uint i = 1u; i < 16u; i++) {
            if (r >= ring(g.sky_ring, i)) { k = i; }
        }
        return uvec2(0x80u + k, 1u);
    }
    for (uint i = 1u; i < 16u; i++) {
        if (r >= ring(g.ground_g, i)) { k = i; }
    }
    return uvec2(0x70u + k, 0u);
}

vec3 band_f(vec3 dir) {
    float horiz = max(length(dir.xz), 1e-6);
    float r = 256.0 * abs(dir.y) / horiz;
    bool sky = dir.y >= 0.0;
    uint base = sky ? 0x80u : 0x70u;
    uint k = 0u;
    for (uint i = 1u; i < 16u; i++) {
        if (r >= (sky ? ring(g.sky_ring, i) : ring(g.ground_g, i))) { k = i; }
    }
    float f = 0.0;
    if (k < 15u) {
        float a = sky ? ring(g.sky_ring, k) : ring(g.ground_g, k);
        float b = sky ? ring(g.sky_ring, k + 1u) : ring(g.ground_g, k + 1u);
        if (b > a) { f = clamp((r - a) / (b - a), 0.0, 1.0); }
    }
    return vec3(float(base), float(k), f);
}

const vec3 MOON_TINT = vec3(0.75, 0.85, 1.0);
const float SKY_LIGHT_MAX = 2.0;

vec3 sun_moon(vec3 n) {
    return g.ambient.rgb + vec3(g.sun.w * max(dot(n, g.sun.xyz), 0.0))
        + MOON_TINT * g.moon.w * max(dot(n, g.moon.xyz), 0.0);
}

vec3 sky_light(vec3 n) {
    return min(sun_moon(n) / sun_moon(vec3(0.0, 1.0, 0.0)), vec3(SKY_LIGHT_MAX));
}

// The rolling hills' slopes (palette.wgsl `hill_shade`).
const float HILL_SHADE = 1.4;
const float HILL_LIGHT_UP = 0.57;
const float HILL_SHADE_MIN = 0.5;
const float HILL_SHADE_MAX = 1.4;

float hill_shade(vec3 face, vec3 dir) {
    vec3 n = normalize(face);
    if (dot(n, dir) > 0.0) { n = -n; }
    vec3 key = g.sun.w >= g.moon.w ? g.sun.xyz : g.moon.xyz;
    vec2 h = vec2(key.x, key.z);
    if (length(h) < 1e-3) { h = vec2(-1.0, -1.0); }
    h = normalize(h) * sqrt(1.0 - HILL_LIGHT_UP * HILL_LIGHT_UP);
    float f = dot(n, vec3(h.x, HILL_LIGHT_UP, h.y)) / HILL_LIGHT_UP;
    return clamp(1.0 + HILL_SHADE * (f - 1.0), HILL_SHADE_MIN, HILL_SHADE_MAX);
}

vec3 shade(vec3 face, vec3 dir) {
    vec3 n = normalize(face);
    if (dot(n, dir) > 0.0) { n = -n; }
    return sky_light(n);
}

const vec2 GLOSS_AIRCRAFT = vec2(0.6, 48.0);
const vec2 GLOSS_OBJECT = vec2(0.2, 16.0);
const vec2 GLOSS_GROUND = vec2(0.15, 24.0);

// The lighting options: the palette colour lit by the sun and the moon (shadow maps not yet)
// and the local lights, with the flat face normal n.
// A spotlight's cone: cosines of the half angles where it starts to fade and where it is dark.
const float SPOT_INNER = 0.990;
const float SPOT_OUTER = 0.966;

// A spotlight's direction from its colour's w (lighting.rs `encode_spot`): 1 + u + 1024 v, the
// direction folded onto an octahedron.
vec3 spot_direction(float w) {
    float k = w - 1.0;
    float v = floor(k / 1024.0);
    vec2 o = vec2(k - v * 1024.0, v) / 1023.0 * 2.0 - 1.0;
    vec3 n = vec3(o.x, 1.0 - abs(o.x) - abs(o.y), o.y);
    float t = max(-n.y, 0.0);
    n.x += n.x >= 0.0 ? -t : t;
    n.z += n.z >= 0.0 ? -t : t;
    return normalize(n);
}

vec3 lit_surface(vec3 rgb, vec3 world, vec3 n, vec3 dir, uint flags, float dark, vec2 gloss) {
    vec3 light = g.ambient.rgb;
    vec3 spec = vec3(0.0);
    if ((flags & LIGHT_SHADOWS) != 0u) {
        vec3 sun_l = vec3(g.sun.w * max(dot(n, g.sun.xyz), 0.0));
        vec3 moon_l = MOON_TINT * g.moon.w * max(dot(n, g.moon.xyz), 0.0);
        light += sun_l + moon_l;
        light = min(light / sun_moon(vec3(0.0, 1.0, 0.0)), vec3(SKY_LIGHT_MAX));
    } else if (MODERN) {
        light = sky_light(n);
    } else {
        light = vec3(1.0);
    }
    light *= 1.0 - dark;
    if ((flags & LIGHT_LOCAL) != 0u) {
        uint count = min(uint(g.light_info.x), MAX_LOCAL_LIGHTS);
        vec3 to_eye = -normalize(dir);
        for (uint i = 0u; i < count; i++) {
            vec4 p = g.local_lights[2u * i];
            vec4 c = g.local_lights[2u * i + 1u];
            vec3 to_light = p.xyz - world;
            float d = length(to_light);
            if (d < p.w) {
                vec3 l = to_light / max(d, 1e-3);
                float att = (1.0 - d / p.w) * (1.0 - d / p.w);
                // A spotlight (lighting.rs `encode_spot`) lights its cone only.
                if (c.w > 0.5) {
                    att *= smoothstep(SPOT_OUTER, SPOT_INNER, dot(-l, spot_direction(c.w)));
                }
                float facing = dot(n, l);
                light += c.rgb * att * (max(facing, 0.0) * 0.7 + 0.3);
                if (facing > 0.0) {
                    vec3 h = normalize(l + to_eye);
                    spec += c.rgb * att * gloss.x * pow(max(dot(n, h), 0.0), gloss.y);
                }
            }
        }
    }
    return rgb * light + spec;
}

vec3 lit(vec3 rgb, vec3 world, vec3 face, vec3 dir, uint flags, float dark, vec2 gloss) {
    vec3 n = normalize(face);
    if (dot(n, dir) > 0.0) { n = -n; }
    return lit_surface(rgb, world, n, dir, flags, dark, gloss);
}

// Cloud texture: Perlin noise in world space, the lattice wrapping every NOISE_PERIOD metres.
const float NOISE_PERIOD = 81920.0;
const float NOISE_CELL = 1280.0;
const uint NOISE_OCTAVES = 5u;

uint noise_hash(ivec3 p) {
    uint h = (uint(p.x) * 0x8DA6B343u) ^ (uint(p.y) * 0xD8163841u) ^ (uint(p.z) * 0xCB1AB31Fu) ^ uint(g.noise.z);
    h ^= h >> 16u;
    h *= 0x7FEB352Du;
    h ^= h >> 15u;
    h *= 0x846CA68Bu;
    h ^= h >> 16u;
    return h;
}

float noise_grad(uint h, vec3 f) {
    uint gr = h % 12u;
    float u = gr < 8u ? f.x : f.y;
    float v = gr < 4u ? f.y : ((gr == 12u || gr == 14u) ? f.x : f.z);
    return ((gr & 1u) != 0u ? -u : u) + ((gr & 2u) != 0u ? -v : v);
}

float perlin(vec3 p, int period) {
    ivec3 i = ivec3(floor(p));
    vec3 f = fract(p);
    vec3 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    float c[8];
    for (uint k = 0u; k < 8u; k++) {
        ivec3 o = ivec3(int(k & 1u), int((k >> 1u) & 1u), int((k >> 2u) & 1u));
        ivec3 q = i + o;
        ivec3 w = ivec3(((q.x % period) + period) % period, q.y, ((q.z % period) + period) % period);
        c[k] = noise_grad(noise_hash(w), f - vec3(o));
    }
    float x0 = mix(mix(c[0], c[1], u.x), mix(c[2], c[3], u.x), u.y);
    float x1 = mix(mix(c[4], c[5], u.x), mix(c[6], c[7], u.x), u.y);
    return mix(x0, x1, u.z);
}

float value_hash(int ix, int iy, uint seed) {
    uint h = (uint(ix) * 0x8DA6B343u) ^ (uint(iy) * 0xD8163841u) ^ (seed * 0xCB1AB31Fu);
    h ^= h >> 16u;
    h *= 0x7FEB352Du;
    h ^= h >> 15u;
    h *= 0x846CA68Bu;
    h ^= h >> 16u;
    return float(h >> 8u) / 16777216.0;
}

float value_noise(vec2 p, uint seed) {
    vec2 f = floor(p);
    ivec2 i = ivec2(f);
    vec2 t = p - f;
    vec2 u = t * t * (3.0 - 2.0 * t);
    float a = value_hash(i.x, i.y, seed);
    float b = value_hash(i.x + 1, i.y, seed);
    float c = value_hash(i.x, i.y + 1, seed);
    float d = value_hash(i.x + 1, i.y + 1, seed);
    float top = a + (b - a) * u.x;
    float bottom = c + (d - c) * u.x;
    return top + (bottom - top) * u.y;
}

// A render-space position in map units, and the stratus field there
// (stealth_mission::Weather::stratus_field).
vec2 stratus_map(vec3 world) {
    float map_unit = 32.0 * g.params.y;
    float east = world.x + g.stratus.z;
    float north = -(world.z + g.stratus.w);
    return vec2(east / map_unit, 32768.0 - north / map_unit);
}

// The field where what is smaller than `foot` map units can't be told apart (x), and how far the
// clouds left out reach over and under it (y).
vec2 stratus_field_far(vec2 m, float foot) {
    uint seed = uint(g.stratus.y);
    vec4 cells = g.deck_cells;
    vec2 along = g.deck_weights.zw;
    vec2 q = vec2((m.x * along.x + m.y * along.y) / cells.w, m.y * along.x - m.x * along.y);
    vec3 w = vec3(g.deck_weights.xy, 1.0 - g.deck_weights.x - g.deck_weights.y);
    vec3 k = 1.0 - smoothstep(vec3(0.25), vec3(0.8), foot / cells.xyz);
    vec3 n = vec3(value_noise(q / cells.x, seed), value_noise(q / cells.y, seed + 1u), value_noise(q / cells.z, seed + 2u));
    return vec2(dot(w, mix(vec3(0.5), n, k)), 0.35 * dot(w, 1.0 - k));
}

float stratus_field_at(vec2 m) {
    return stratus_field_far(m, 0.0).x;
}

// The field at `world` as seen from the eye `d` metres away.
vec2 stratus_field(vec3 world, float d) {
    float slope = max(abs(world.y - eye_pos().y) / max(d, 1.0), 0.03);
    return stratus_field_far(stratus_map(world), 0.0015 * d / slope / (32.0 * g.params.y));
}

// Stratus coverage 0..1 at a position: an edge from `soft.x` to `soft.y` over the threshold, the
// average coverage far away.
float stratus_reach(vec3 world, float d, vec2 soft) {
    float thr = g.stratus.x;
    vec2 f = stratus_field(world, d);
    float local = smoothstep(thr + soft.x - f.y, thr + soft.y + f.y, f.x);
    return mix(local, g.noise.w, smoothstep(25000.0, 70000.0, d));
}

float stratus_cover(vec3 world) {
    if (g.clouds.z == 0.0) { return 0.0; }
    float d = length(world - eye_pos());
    return stratus_reach(world, d, vec2(0.0, 0.035));
}

float cloud_noise(vec3 world, float dist) {
    vec3 p = world + vec3(g.noise.x, g.city_origin.y, g.noise.y);
    float sum = 0.0;
    float amp = 0.6;
    float cell = NOISE_CELL;
    for (uint o = 0u; o < NOISE_OCTAVES; o++) {
        float fade = 1.0 - smoothstep(cell * 15.0, cell * 40.0, dist);
        sum += amp * fade * perlin(p / cell, int(NOISE_PERIOD / cell));
        amp *= 0.5;
        cell *= 0.5;
    }
    return sum;
}

vec3 cloud_ramp(float shade_, float dist, bool modern) {
    float k = clamp(shade_, 0.0, 14.0);
    float fog = clamp(dist / max(g.weather.z, 1.0) * 15.0, 0.0, 15.0);
    float f = max(k - fog, 0.0);
    if (modern) {
        return mix(pal(CLOUD_RAMP + uint(floor(f))), pal(CLOUD_RAMP + uint(floor(f)) + 1u), fract(f));
    }
    return pal(CLOUD_RAMP + uint(round(f)));
}

vec3 cloud_color(float noise, vec3 n, float dist, bool modern) {
    float shading = (1.0 - n.y) * 4.0 + 4.0 - 3.0 * max(dot(n, g.sun.xyz), 0.0);
    return cloud_ramp(shading + 4.5 * noise, dist, modern);
}

// --- The stratus sheet up close (modern) -----------------------------------------------------
// Its top is a relief the eye's ray is followed into, its underside a sheet more or less thick;
// both from patterns made beforehand (`cloud_sheets`), a pair of them for each genus.

const float DECK_STRATOCUMULUS = 0.0;
const float DECK_STRATUS = 1.0;
const float DECK_ALTOCUMULUS = 2.0;
const float DECK_ALTOSTRATUS = 3.0;

// Clear air above the clouds (metres of haze distance, as bevy_fast_clouds has it).
const float CLEAR_HAZE = 80000.0;
// How wide a pixel of the picture is (radians): what is finer in a pattern is averaged.
const float SHEET_PIXEL = 0.001;
// The patterns are turned the wind's way by whole numbers (2, 1): this many times too large.
const float WAY = 2.236;

// `v` along the wind (x) and across it, WAY times too long.
vec2 along_way(vec2 v, vec2 way) {
    return vec2(way.x * v.x + way.y * v.y, way.x * v.y - way.y * v.x);
}

// Where a sheet is seen, on its pattern: the place (metres, `along_way`) and how far a pixel
// reaches there across the view and along it.
struct SheetSpot {
    vec2 p;
    vec2 across;
    vec2 along;
};

SheetSpot sheet_spot(vec2 at, vec2 dir, float d, float slope, vec2 way) {
    vec2 to = along_way(dir / max(length(dir), 1e-4), way) * SHEET_PIXEL * d;
    return SheetSpot(along_way(at, way), vec2(-to.y, to.x), to / max(slope, 0.004));
}

// A layer of the patterns, `tile` metres (`along_way`) wide.
vec4 sheet_layer(int layer, SheetSpot s, float tile, vec2 begin) {
    return textureGrad(u_cloud_sheets, vec3(s.p / tile + begin, float(layer)), s.across / tile, s.along / tile);
}

// The same a quarter turned: with the first one here and there in its place no repetition shows.
vec4 sheet_layer_turned(int layer, SheetSpot s, float tile, vec2 begin) {
    SheetSpot q = SheetSpot(vec2(-s.p.y, s.p.x), vec2(-s.across.y, s.across.x), vec2(-s.along.y, s.along.x));
    return sheet_layer(layer, q, tile, begin.yx + 0.37);
}

// Lattice cell i in a noise repeating every `period` cells (% is undefined below 0).
ivec2 wrap_cell(ivec2 i, int period) {
    return i - period * ivec2(floor(vec2(i) / float(period)));
}

// Smooth noise 0..1 over `cell` metres, repeating with the floating origin (NOISE_PERIOD).
float swell_noise(vec2 p, float cell, uint seed) {
    vec2 q = p / cell;
    vec2 fl = floor(q);
    vec2 t = q - fl;
    vec2 u = t * t * (3.0 - 2.0 * t);
    int period = int(NOISE_PERIOD / cell);
    ivec2 a = wrap_cell(ivec2(fl), period);
    ivec2 b = wrap_cell(a + 1, period);
    return mix(mix(value_hash(a.x, a.y, seed), value_hash(b.x, a.y, seed), u.x),
        mix(value_hash(a.x, b.y, seed), value_hash(b.x, b.y, seed), u.x), u.y);
}

// The height of the sheet's top at a spot, 0..1 of its relief; `turned`: the share of the turned
// pattern there.
float deck_height(SheetSpot s, float turned) {
    float genus = g.deck_look.x;
    vec2 begin = g.deck_grain.zw;
    if (genus == DECK_STRATOCUMULUS || genus == DECK_ALTOCUMULUS) {
        bool small = genus == DECK_ALTOCUMULUS;
        float tile = (small ? 27306.667 : 40960.0);
        vec2 h = vec2(0.0);
        if (turned < 1.0) { h += (1.0 - turned) * sheet_layer(0, s, tile, begin).ra; }
        if (turned > 0.0) { h += turned * sheet_layer_turned(0, s, tile, begin).ra; }
        if (small) { return h.y; }
        // Smaller heads on the heads.
        return h.x + 0.16 * (sheet_layer(0, s, 5851.4286, begin.yx).r - 0.55);
    }
    float backs = sheet_layer(0, s, 81920.0, begin).g;
    if (genus == DECK_STRATUS) { return backs; }
    float fibres = sheet_layer(1, s, 81920.0, begin).b;
    return mix(fibres, backs, (genus == DECK_ALTOSTRATUS ? 0.6 : 0.92));
}

// How much there is of the sheet where its field gives `reach` and its pattern `h`: towards its
// edge only the highest heads are left, and an altocumulus' are apart all over.
float deck_there(float reach, float h) {
    float genus = g.deck_look.x;
    if (genus == DECK_ALTOCUMULUS) { return smoothstep(0.12, 0.42, h + 0.55 * (reach - 1.0)) * step(0.001, reach); }
    if (genus == DECK_STRATOCUMULUS) { return smoothstep(0.02, 0.3, 1.9 * reach - 1.1 * (1.0 - h)); }
    return smoothstep(0.05, 0.85, reach + 0.3 * (h - 0.5) * (1.0 - reach));
}

// The edge of the coverage field (`stratus_reach`), wide enough for the pattern to break it up.
vec2 deck_soft() {
    return (g.deck_look.x == DECK_STRATOCUMULUS ? vec2(-0.09, 0.13) : vec2(0.0, 0.09));
}

vec3 sun_colour(float h);

// The direction to the sun in the sky.
vec3 sky_sun_dir() {
    return g.sky_sun.w > 0.0 ? normalize(g.sky_sun.xyz) : g.sun.xyz;
}

// How far the deck's planes reach round the eye (weather.rs `DECK_HALF`, metres).
const float DECK_HALF = 280000.0;

// Steps the ray takes through the relief, and between the last two of them.
const int DECK_MARCH = 14;
const int DECK_CLOSER = 4;

// Where the eye's ray `nd` meets the sheet under the plane of its top, going in at `world`.
struct DeckHit {
    SheetSpot s;
    // The height there, how much there is of the sheet, the share of the turned pattern.
    float h;
    float there;
    float turned;
};

DeckHit deck_march(vec3 world, vec3 nd, float dist) {
    float slope = max(abs(nd.y), 0.004);
    vec2 way = g.deck_grain.xy;
    // The way through the relief; far off the sheet is a flat picture again.
    float near = 1.0 - smoothstep(60000.0, 110000.0, dist);
    float depth = min(g.deck_look.y / slope, 9000.0) * near;
    vec2 soft = deck_soft();
    float reach_in = stratus_reach(world, dist, soft);
    float reach_out = (depth > 100.0 ? stratus_reach(world + nd * depth, dist + depth, soft) : reach_in);
    vec2 at = world.xz + g.noise.xy;
    DeckHit hit;
    hit.s = sheet_spot(at, nd.xz, dist, slope, way);
    hit.there = 0.0;
    if (max(reach_in, reach_out) <= 0.0) { return hit; }
    hit.turned = smoothstep(0.42, 0.58, swell_noise(at, 10240.0, 91u));
    vec2 stride = along_way(nd.xz * depth, way);
    vec2 start = hit.s.p;
    // Step by step to the first one inside the sheet, then closer and closer between it and the
    // one before.
    float before = 0.0;
    float inside = 2.0;
    int closer = 0;
    float t = 0.0;
    hit.h = deck_height(hit.s, hit.turned);
    hit.there = deck_there(reach_in, hit.h);
    if (near <= 0.0) { return hit; }
    for (int i = 0; i < DECK_MARCH + DECK_CLOSER; i++) {
        if (hit.h * hit.there <= 1.0 - t) {
            before = t;
            if (inside > 1.0) {
                if (t >= 1.0) { hit.there = 0.0; break; }
                t = min(t + 1.0 / float(DECK_MARCH), 1.0);
            } else {
                t = 0.5 * (before + inside);
            }
        } else {
            if (t <= 0.0) { break; }
            inside = t;
            closer += 1;
            if (closer > DECK_CLOSER) { break; }
            t = 0.5 * (before + inside);
        }
        hit.s.p = start + stride * t;
        hit.h = deck_height(hit.s, hit.turned);
        hit.there = deck_there(mix(reach_in, reach_out, t), hit.h);
    }
    return hit;
}

// The sunlit side of the sheet where the ray met it.
vec3 deck_lit(DeckHit hit, vec2 at, float dist) {
    float relief = g.deck_look.y;
    vec2 way = g.deck_grain.xy;
    float h = hit.h;
    // The slope of the surface, and how deep it lies among what is round it.
    float e = max(80.0, 1.5 * SHEET_PIXEL * dist);
    SheetSpot s = hit.s;
    s.p = hit.s.p + along_way(vec2(e, 0.0), way);
    float hx = deck_height(s, hit.turned);
    s.p = hit.s.p + along_way(vec2(0.0, e), way);
    float hz = deck_height(s, hit.turned);
    s.p = hit.s.p;
    vec2 wide = vec2(max(length(s.across), 1800.0), max(length(s.along), 1800.0));
    s.across = normalize(s.across + 1e-6) * wide.x;
    s.along = normalize(s.along + 1e-6) * wide.y;
    float round_it = deck_height(s, hit.turned);
    vec3 up = normalize(vec3((h - hx) * relief / e, 1.0, (h - hz) * relief / e));
    vec3 sun = g.sun.xyz;
    // The slopes to the sun bright, those away from it in soft shade (cloud lets light through),
    // the hollows darkest.
    float facing = clamp(0.35 + 0.65 * dot(up, sun) + 0.35 * dot(up.xz, sun.xz), 0.0, 1.0);
    float hollow = clamp(1.6 * (round_it - h) + 1.1 * (0.5 - h), 0.0, 1.0);
    // Whole regions stand higher or lower.
    float swell = 0.6 * swell_noise(at, 10240.0, 92u) + 0.4 * swell_noise(at, 4096.0, 94u);
    float deep = clamp(1.0 - facing + 0.75 * hollow + 0.35 * (0.5 - swell), 0.0, 1.0);
    // Air is clear above the clouds.
    float hazed = dist * g.weather.z / max(g.weather.z, CLEAR_HAZE);
    vec3 c = cloud_ramp(9.0 * deep, hazed, true);
    // Lit heads are brighter than the ramp's lightest grey, shaded ones take the sky's blue.
    vec3 tint = mix(vec3(1.45), vec3(0.9, 0.98, 1.09), smoothstep(0.05, 0.6, deep));
    return min(c * mix(vec3(1.0), tint, exp(-dist / CLEAR_HAZE)), vec3(1.0));
}

// Steps the ray takes along the sides of the sheet.
const int SIDE_STEPS = 16;

// How dense the cloud is `t` of the way up the side of a sheet, over 0 inside it: heads in three
// dimensions, two patterns leaning opposite ways with the height.
float side_density(SheetSpot s, float t, float reach) {
    float lean = WAY * g.deck_look.y * t;
    SheetSpot a = s;
    a.p += lean * vec2(1.1, 0.5);
    SheetSpot b = s;
    b.p = vec2(s.p.y, -s.p.x) + lean * vec2(0.6, -1.0);
    vec2 begin = g.deck_grain.zw;
    float heads = 0.5 * (sheet_layer(0, a, 20480.0, begin).r + sheet_layer(0, b, 13653.333, begin).r);
    return 1.5 * reach - 0.75 + 1.6 * (heads - 0.5) - 0.8 * t * t;
}

// The sides of the sheet seen from below through its gaps, where the eye's ray goes in at `world`:
// their colour (times the cover) and how much they cover.
vec4 deck_side(vec3 world, vec3 nd, float dist) {
    float slope = max(abs(nd.y), 0.004);
    float near = 1.0 - smoothstep(30000.0, 60000.0, dist);
    float depth = min(g.deck_look.y / slope, 6000.0);
    if (near <= 0.0) { return vec4(0.0); }
    vec2 way = g.deck_grain.xy;
    vec2 soft = deck_soft();
    float pace = depth / float(SIDE_STEPS);
    SheetSpot s = sheet_spot(world.xz + g.noise.xy, nd.xz, dist, slope, way);
    // What is finer than a step would show as slices.
    float wide = max(WAY * max(pace, SHEET_PIXEL * dist), 60.0);
    s.across = vec2(0.0, 0.45 * wide);
    s.along = vec2(0.45 * wide, 0.0);
    vec2 start = s.p;
    vec2 stride = along_way(nd.xz * pace, way);
    vec3 sun = g.sun.xyz;
    vec2 to_sun = along_way(sun.xz * 130.0, way);
    float reach_near = stratus_reach(world, dist, soft);
    float reach_far = reach_near;
    vec4 sum = vec4(0.0);
    for (int i = 1; i <= SIDE_STEPS; i++) {
        float t = float(i) / float(SIDE_STEPS);
        int part = (i - 1) % 4;
        if (part == 0) {
            reach_near = reach_far;
            float far = float(i + 3) * pace;
            reach_far = stratus_reach(world + nd * far, dist + far, soft);
        }
        if (max(reach_near, reach_far) <= 0.0) { continue; }
        float reach = mix(reach_near, reach_far, float(part + 1) / 4.0);
        s.p = start + stride * float(i);
        float d = side_density(s, t, reach);
        if (d <= 0.0) { continue; }
        // Bright where there is less of it to the sun.
        SheetSpot lit = s;
        lit.p += to_sun;
        float shut = side_density(lit, t + sun.y * 130.0 / g.deck_look.y, reach) - d;
        float deep = clamp(0.36 + 2.4 * shut + 0.5 * (0.5 - t), 0.0, 1.0);
        float a = (1.0 - exp(-0.09 * d * pace)) * (1.0 - sum.a);
        vec3 tint = mix(vec3(1.45), vec3(0.9, 0.98, 1.09), smoothstep(0.05, 0.6, deep));
        vec3 c = cloud_ramp(9.0 * deep, dist, true) * mix(vec3(1.0), tint, exp(-dist / CLEAR_HAZE));
        sum += a * vec4(min(c, vec3(1.0)), 1.0);
        if (sum.a > 0.97) { break; }
    }
    return sum * near;
}

// How much the sheet hides where the ray met it: only its thinnest edge is seen through.
float deck_opaque(float there) {
    return smoothstep(0.0, 0.35, there);
}

vec4 deck_top(vec3 world, vec3 nd, float dist) {
    DeckHit hit = deck_march(world, nd, dist);
    if (hit.there <= 0.0) { return vec4(0.0); }
    return vec4(deck_lit(hit, world.xz + g.noise.xy, dist), deck_opaque(hit.there));
}

// The sheet from below: light where it is thin, grey where it is thick, the sun showing through a
// thin one as through ground glass.
vec4 deck_under(vec3 world, vec3 nd, float dist) {
    float genus = g.deck_look.x;
    vec4 look = g.deck_look;
    vec2 begin = g.deck_grain.zw;
    vec2 at = world.xz + g.noise.xy;
    float reach = stratus_reach(world, dist, deck_soft());
    SheetSpot s = sheet_spot(at, nd.xz, dist, abs(nd.y), g.deck_grain.xy);
    float turned = smoothstep(0.42, 0.58, swell_noise(at, 10240.0, 91u));
    float swell = 0.6 * swell_noise(at, 10240.0, 92u) + 0.4 * swell_noise(at, 4096.0, 94u);
    float thick;
    float cover;
    if (genus == DECK_ALTOCUMULUS) {
        // Bright grains, grey only in the thick of a bank.
        float h = deck_height(s, turned);
        cover = smoothstep(0.08, 0.62, h + 0.55 * (reach - 1.0)) * step(0.001, reach);
        // Their sides to the sun are the brightest.
        SheetSpot there = s;
        there.p += along_way(normalize(g.sun.xz + 1e-4) * 90.0, g.deck_grain.xy);
        float away = deck_height(there, turned) - h;
        thick = 0.35 + 0.6 * away + 0.3 * (0.6 - h) + 0.7 * max(swell - 0.45, 0.0) * reach;
    } else if (genus == DECK_STRATOCUMULUS) {
        // Pebbles and rolls: grey in their middle, light between them.
        float pebbles = 0.2 * sheet_layer(0, s, 3413.3333, begin).b + 0.55 * mix(sheet_layer(0, s, 13653.333, begin).b, sheet_layer_turned(0, s, 13653.333, begin).b, turned)
            + 0.25 * sheet_layer(0, s, 40960.0, begin).b;
        float ragged = 0.7 * (sheet_layer(0, s, 5851.4286, begin.yx).r - 0.5);
        float there = deck_there(reach, deck_height(s, turned) + ragged);
        cover = deck_opaque(there);
        thick = there * (0.12 + 0.88 * smoothstep(0.1, 0.9, pebbles)) * smoothstep(0.1, 1.0, reach) + 0.35 * (swell - 0.5);
    } else if (genus == DECK_ALTOSTRATUS) {
        float fibres = sheet_layer(1, s, 40960.0, begin).b;
        cover = smoothstep(0.0, 0.8, reach + 0.3 * (fibres - 0.5) * (1.0 - reach));
        thick = 0.45 + 0.16 * (fibres - 0.5) + 0.3 * (swell - 0.5);
    } else {
        // Wide and soft, no grain.
        float backs = 0.6 * sheet_layer(0, s, 13653.333, begin).g + 0.4 * sheet_layer(0, s, 40960.0, begin.yx).g;
        cover = smoothstep(0.0, 0.8, reach + 0.4 * (backs - 0.5) * (1.0 - reach));
        thick = 0.5 + 0.4 * (backs - 0.5) + 0.3 * (swell - 0.5);
    }
    thick = clamp(thick, 0.0, 1.0);
    float shade = 2.0 + look.w + 7.0 * thick;
    vec3 sun = sky_sun_dir();
    float c = max(dot(nd, sun), 0.0);
    float through = look.z * (1.0 - 0.45 * thick) * smoothstep(-0.05, 0.1, sun.y);
    shade -= 5.0 * through * pow(c, 5.0);
    float glow = through * (0.25 * pow(c, 24.0) + 0.5 * pow(c, 300.0));
    // Where the light comes through it is brighter than the ramp's lightest grey, the thick parts
    // are a cold grey.
    float light = 1.0 - smoothstep(0.0, 6.0, shade);
    vec3 tint = mix(vec3(0.93, 0.98, 1.05), vec3(1.32), light);
    float near = exp(-dist / CLEAR_HAZE);
    vec3 c_under = cloud_ramp(clamp(shade, 0.0, 14.0), dist, true) * mix(vec3(1.0), tint, near) + glow * sun_colour(sun.y);
    // Through its gaps the sides of what stands beyond them show.
    if (cover < 0.98 && genus == DECK_STRATOCUMULUS) {
        vec4 side = deck_side(world, nd, dist);
        float both = cover + side.a * (1.0 - cover);
        c_under = (cover * min(c_under, vec3(1.0)) + (1.0 - cover) * side.rgb) / max(both, 1e-3);
        cover = both;
    }
    return vec4(min(c_under, vec3(1.0)), cover);
}

// --- Polygon clouds (palette.wgsl) --------------------------------------------------------------
// Flat faces as in the DOS flight simulators: the sheet's coverage field and its relief taken only
// at the corners of a grid, straight between them, so its edges are straight lines too.

// Width of the triangles (map units), and how high their corners stand (metres).
const float FACET_CELL = 96.0;
const float FACET_RELIEF = 650.0;

bool polygon_clouds() {
    return g.storm_haze.z > 1.5;
}

// A corner of the grid: the field there, and its height 0..1.
vec2 facet_corner(vec2 c) {
    return vec2(stratus_field_at(c * FACET_CELL), value_hash(int(c.x), int(c.y), 71u));
}

// The sheet's triangle at `world`: the field (x), the slope of its top (yz), and a number 0..1 of
// its own (w).
vec4 deck_facet(vec3 world) {
    vec2 q = stratus_map(world) / FACET_CELL;
    vec2 c = floor(q);
    vec2 f = q - c;
    // Each square is cut one way or the other; `r` is the triangle's right-angled corner.
    float way = value_hash(int(c.x), int(c.y), 72u);
    vec2 r;
    if (way < 0.5) {
        r = f.x > f.y ? vec2(1.0, 0.0) : vec2(0.0, 1.0);
    } else {
        r = f.x + f.y < 1.0 ? vec2(0.0) : vec2(1.0);
    }
    vec2 v = facet_corner(c + r);
    vec2 dx = facet_corner(c + vec2(1.0 - r.x, r.y)) - v;
    vec2 dy = facet_corner(c + vec2(r.x, 1.0 - r.y)) - v;
    vec2 to = abs(f - r);
    vec2 slope = vec2(dx.y, dy.y) * (1.0 - 2.0 * r) * FACET_RELIEF / (FACET_CELL * 32.0 * g.params.y);
    return vec4(v.x + dx.x * to.x + dy.x * to.y, slope, fract(way * 7.0 + 0.37 * r.x + 0.21 * r.y));
}

// The sheet's coverage in hard edged polygons.
float facet_cover(vec3 world) {
    float d = length(world - eye_pos());
    // An edge about a pixel wide.
    float edge = 2e-4 + 1.5e-7 * d;
    float thr = g.stratus.x;
    float local = smoothstep(thr, thr + edge, deck_facet(world).x);
    return mix(local, g.noise.w, smoothstep(25000.0, 70000.0, d));
}

// A flat face with normal n, `darker` ramp steps down.
vec3 facet_color(vec3 n, float darker, float dist, bool modern) {
    float shade_ = (1.0 - n.y) * 4.0 + 4.0 - 5.0 * max(dot(n, g.sun.xyz), 0.0) + darker;
    vec3 c = cloud_ramp(shade_, dist, modern);
    if (!modern) { return c; }
    // Sunlit faces brighter than the ramp's lightest grey (as `deck_top`).
    vec3 tint = mix(vec3(1.45), vec3(0.9, 0.98, 1.08), smoothstep(0.0, 6.0, shade_));
    return min(c * mix(vec3(1.0), tint, exp(-dist / CLEAR_HAZE)), vec3(1.0));
}

// The distance that hazes a cloud at `world`: over a deck the air is clear.
float facet_haze(vec3 world, float dist) {
    if (g.clouds.z == 0.0) { return dist; }
    float lo = min(eye_pos().y, world.y);
    float hi = max(eye_pos().y, world.y);
    float low = clamp((g.clouds.y - lo) / max(hi - lo, 1.0), 0.0, 1.0);
    return dist * mix(g.weather.z / max(g.weather.z, CLEAR_HAZE), 1.0, low);
}

// The sheet's triangle at `world`, its top (n up) or its underside.
vec3 deck_facet_color(vec3 world, vec3 n, float dist, bool modern) {
    vec4 f = deck_facet(world);
    // Far off a triangle is smaller than a pixel: an even grey.
    float near = 1.0 - smoothstep(30000.0, 90000.0, dist);
    if (n.y < 0.0) {
        return cloud_ramp(8.0 + 5.0 * near * (f.w - 0.5), dist, modern);
    }
    vec3 up = normalize(vec3(-f.y * near, 1.0, -f.z * near));
    // Air is clear above the clouds.
    float hazed = dist * g.weather.z / max(g.weather.z, CLEAR_HAZE);
    return facet_color(up, 0.0, hazed, modern);
}

// The sheet as drawn where the eye's ray meets the plane of its top (n up) or of its base, `dist`
// metres off: its colour and how much it covers.
vec4 deck_sheet(vec3 world, vec3 n, float dist, bool modern) {
    if (g.clouds.z == 0.0) { return vec4(0.0); }
    if (polygon_clouds()) {
        float cover = facet_cover(world);
        if (cover <= 0.0) { return vec4(0.0); }
        return vec4(deck_facet_color(world, n, dist, modern), cover);
    }
    if (!modern) {
        return vec4(cloud_color(cloud_noise(world, dist), n, dist, false), stratus_cover(world));
    }
    vec3 nd = (world - eye_pos()) / max(dist, 1.0);
    if (n.y < 0.0) { return deck_under(world, nd, dist); }
    return deck_top(world, nd, dist);
}

const float SUN_RADIUS = 0.014;

vec3 sun_colour(float h) {
    return mix(vec3(1.0, 0.42, 0.1), vec3(1.0, 0.93, 0.78), smoothstep(-0.02, 0.3, h));
}

// Modern shaders, continuous time of day: the sun's glare over everything in its direction.
vec3 sun_glare(vec3 dir) {
    if (g.sky_sun.w == 0.0 || !MODERN) {
        return vec3(0.0);
    }
    vec3 s = normalize(g.sky_sun.xyz);
    float up = smoothstep(-0.03, 0.02, s.y);
    if (up <= 0.0) {
        return vec3(0.0);
    }
    float c = max(dot(normalize(dir), s), 0.0);
    float strength = clamp(g.sun.w / 0.3, 0.0, 1.0) * up;
    float glow = pow(c, 900.0) * 0.9 + pow(c, 60.0) * 0.16 + pow(c, 8.0) * 0.05;
    return sun_colour(s.y) * glow * strength;
}

const float MOON_RADIUS = 0.022;
const vec3 MOON_COLOR = vec3(0.82, 0.80, 0.74);
const float STAR_ROWS = 512.0;
const float STAR_COLS = 1020.0;
const float STAR_PIXELS = 0.55;
const float STAR_MIN_RADIUS = 0.00015;
const float STAR_GROW = 2.0;
const float PI = 3.14159265;
const float TAU = 6.28318531;

// The star catalogue's cells (stars.rs `grid`; render.rs binds it to unit STAR_UNIT).
uniform sampler2D u_stars;

float hash2(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

// palette.wgsl `star_row_cells`, `star_light` and `star_field`.
float star_row_cells(float row) {
    return max(floor(STAR_COLS * cos(((row + 0.5) / STAR_ROWS - 0.5) * PI) + 0.5), 1.0);
}

vec3 star_light(float row, float col, float n, vec3 e, float r, float lim, float ext) {
    vec4 t = texelFetch(u_stars, ivec2(int(col), int(row)), 0);
    float mag = (t.b * 255.0 - 1.0) / 25.0 - 2.0 + ext;
    if (t.b == 0.0 || mag > lim + 0.5) { return vec3(0.0); }
    float ra = (col + t.r) / n * TAU;
    float dec = (row + t.g) / STAR_ROWS * PI - 0.5 * PI;
    vec3 s = vec3(cos(dec) * cos(ra), cos(dec) * sin(ra), sin(dec));
    float grow = 1.0 + (STAR_GROW - 1.0) * clamp((1.0 - mag) / 2.5, 0.0, 1.0);
    if (length(e - s) >= r * grow) { return vec3(0.0); }
    float bv = t.a * 255.0 / 80.0 - 0.5;
    vec3 c = mix(vec3(0.72, 0.82, 1.0), vec3(1.0, 0.97, 0.92), smoothstep(-0.3, 0.4, bv));
    c = mix(c, vec3(1.0, 0.78, 0.55), smoothstep(0.4, 1.6, bv));
    return c * min(pow(10.0, -0.3 * (mag - 1.0)), 1.0) * smoothstep(lim + 0.5, lim - 0.5, mag);
}

vec3 star_field(vec3 nd, float stars, float px) {
    vec3 e = mat3(g.star_frame[0].xyz, g.star_frame[1].xyz, g.star_frame[2].xyz) * nd;
    float up = (asin(clamp(e.z, -1.0, 1.0)) / PI + 0.5) * STAR_ROWS;
    float row = clamp(floor(up), 0.0, STAR_ROWS - 1.0);
    float n = star_row_cells(row);
    float around = fract(atan(e.y, e.x) / TAU);
    float across = around * n;
    float col = min(floor(across), n - 1.0);
    float dim = 1.0 - stars;
    float lim = 6.0 - 7.5 * dim * dim;
    float ext = 0.2 * (1.0 / max(nd.y, 0.03) - 1.0);
    float r = max(px * STAR_PIXELS, STAR_MIN_RADIUS);
    vec3 light = star_light(row, col, n, e, r, lim, ext);
    float reach = r * STAR_GROW;
    float side = reach * n / (TAU * max(sqrt(1.0 - e.z * e.z), 1e-3));
    float fx = across - col;
    if (fx < side) {
        light += star_light(row, col == 0.0 ? n - 1.0 : col - 1.0, n, e, r, lim, ext);
    } else if (fx > 1.0 - side) {
        light += star_light(row, col + 1.0 >= n ? 0.0 : col + 1.0, n, e, r, lim, ext);
    }
    float fy = up - row;
    float high = reach * STAR_ROWS / PI;
    float row2 = -1.0;
    if (fy < high && row > 0.0) {
        row2 = row - 1.0;
    } else if (fy > 1.0 - high && row < STAR_ROWS - 1.0) {
        row2 = row + 1.0;
    }
    if (row2 >= 0.0) {
        float n2 = star_row_cells(row2);
        light += star_light(row2, min(floor(around * n2), n2 - 1.0), n2, e, r, lim, ext);
    }
    float low = 1.0 - smoothstep(0.05, 0.5, nd.y);
    float h = hash2(vec2(col, row));
    if (SKY_FX) {
        light *= max(1.0 + g.sky_fx.z * low * 0.7 * sin(g.dots.y * (7.0 + 9.0 * h) + h * 400.0), 0.0);
    }
    return light * smoothstep(0.0, 0.05, nd.y);
}

// palette.wgsl `aurora` and `meteor`.
vec3 aurora(vec3 nd) {
    float s = g.sky_fx.x;
    if (s <= 0.0 || nd.y <= 0.0) { return vec3(0.0); }
    float az = atan(nd.x, -nd.z);
    float north = exp(-az * az / 1.2);
    float t = g.dots.y;
    float above = asin(nd.y) - (0.18 + 0.06 * sin(az * 3.0 + t * 0.05) + 0.03 * sin(az * 7.0 - t * 0.08));
    if (above < -0.03 || north < 0.01) { return vec3(0.0); }
    float height = 0.25 + 0.08 * sin(az * 5.0 + t * 0.03);
    float curtain = smoothstep(-0.03, 0.01, above) * exp(-max(above, 0.0) / height * 2.2);
    float rays = 0.6 + 0.4 * sin(az * 90.0 + 3.0 * sin(az * 11.0 + t * 0.2) + t * 0.4) * (0.4 + 0.6 * sin(az * 23.0 - t * 0.15));
    vec3 c = mix(vec3(0.02, 0.28, 0.11), vec3(0.18, 0.02, 0.07), smoothstep(0.08, 0.3, above));
    return c * curtain * rays * north * s;
}

const float METEOR_PERIOD = 7.0;
const float METEOR_LIFE = 0.7;
const float METEOR_CHANCE = 0.05;
float meteor(vec3 nd, float px) {
    if (g.sky_fx.y <= 0.0 || nd.y <= 0.0) { return 0.0; }
    float t = g.dots.y;
    float k = floor(t / METEOR_PERIOD);
    float p = (t - k * METEOR_PERIOD) / METEOR_LIFE;
    if (p > 1.0 || hash2(vec2(k, 3.7)) > METEOR_CHANCE) { return 0.0; }
    float az = hash2(vec2(k, 1.1)) * 6.2831853;
    float el = 0.35 + 0.6 * hash2(vec2(k, 2.3));
    vec3 start = vec3(cos(el) * sin(az), sin(el), -cos(el) * cos(az));
    vec3 east = normalize(cross(vec3(0.0, 1.0, 0.0), start));
    vec3 up = cross(start, east);
    float a = hash2(vec2(k, 5.9)) * 6.2831853;
    vec3 dir = normalize(cos(a) * east - (0.6 + 0.4 * abs(sin(a))) * up) * 0.25;
    vec3 head = normalize(start + dir * p);
    vec3 tail = normalize(start + dir * max(p - 0.35, 0.0));
    vec3 ab = head - tail;
    float along = clamp(dot(nd - tail, ab) / max(dot(ab, ab), 1e-8), 0.0, 1.0);
    float d = length(nd - tail - ab * along);
    float w = max(px * 0.8, 0.0006);
    return (1.0 - smoothstep(w * 0.5, w * 1.5, d)) * along * (1.0 - 0.6 * p);
}


// How deep the night is 0..1 (continuous time of day, `sky_sun.w` 2): from the sun 14 degrees
// under the horizon, the end of the dusk, to 30 degrees under it. Never for the recon cameras.
float night_deep() {
    if (g.sky_sun.w < 1.5 || recon_view()) {
        return 0.0;
    }
    return 1.0 - smoothstep(-0.5, -0.24, normalize(g.sky_sun.xyz).y);
}

// A moonlit sky as the night deepens: the dusk's purple goes for the moonlight's blue, which
// is left only round the moon (MOONLIT_NEAR of its brightness) and fades away from it (to
// MOONLIT_FAR opposite), for the stars to come out.
const vec3 MOONLIT_BLUE = vec3(0.5, 0.8, 1.5);
const float MOONLIT_NEAR = 0.9;
const float MOONLIT_FAR = 0.2;
vec3 moonlit_sky(vec3 bg, vec3 nd, vec3 m) {
    float deep = night_deep();
    if (deep <= 0.0) {
        return bg;
    }
    vec3 blue = dot(bg, vec3(0.3, 0.5, 0.2)) * MOONLIT_BLUE;
    float toward = pow(0.5 + 0.5 * dot(nd, m), 3.0);
    return mix(bg, blue * mix(MOONLIT_FAR, MOONLIT_NEAR, toward), deep);
}

// The haze round the moon, a bright one's glare in the air: a glow close round the disc and a
// faint wide one (strength, angle in radians it falls to 1/e over), by its lit share.
const vec3 MOON_HAZE_COLOR = vec3(0.45, 0.6, 0.95);
const vec4 MOON_HAZE = vec4(0.12, 0.07, 0.022, 0.35);
vec3 moon_haze(vec3 nd, vec3 m, vec3 sun) {
    float lit_ = 0.5 - 0.5 * dot(sun, m);
    float up = smoothstep(-MOON_RADIUS, 0.12, m.y);
    float a = acos(clamp(dot(nd, m), -1.0, 1.0));
    return MOON_HAZE_COLOR * (MOON_HAZE.x * exp(-a / MOON_HAZE.y) + MOON_HAZE.z * exp(-a / MOON_HAZE.w)) * lit_ * lit_ * up;
}

// Continuous time of day: the sun, stars and the moon over the sky colour (`nd` normalised).
vec3 night_sky(vec3 bg_in, vec3 nd, float px) {
    vec3 m = normalize(g.sky_moon.xyz);
    vec3 bg = moonlit_sky(bg_in, nd, m);
    float daylight = clamp(g.light_info.y, 0.0, 1.0);
    float stars = g.sky_moon.w;
    if (STARS && stars > 0.0) {
        bg += star_field(nd, stars, px);
        if (SKY_FX) { bg += (aurora(nd) + vec3(1.0, 0.95, 0.85) * meteor(nd, px)) * stars; }
    }
    vec3 sun = normalize(g.sky_sun.xyz);
    if (sun.y > -SUN_RADIUS) {
        float a = acos(clamp(dot(nd, sun), -1.0, 1.0));
        float edge = 1.0 - smoothstep(SUN_RADIUS - px, SUN_RADIUS + px, a);
        bg = mix(bg, sun_colour(sun.y) * 1.6, edge);
    }
    float c = dot(nd, m);
    if (m.y > -MOON_RADIUS) {
        bg += moon_haze(nd, m, sun) * (1.0 - daylight);
    }
    if (m.y > -MOON_RADIUS && c > cos(MOON_RADIUS * 8.0)) {
        vec3 o = (nd - m * c) / MOON_RADIUS;
        float r2 = dot(o, o);
        float fw = px / MOON_RADIUS;
        float edge = 1.0 - smoothstep(1.0 - fw, 1.0 + fw, sqrt(r2));
        if (edge > 0.0) {
            vec3 n = normalize(o - m * sqrt(max(1.0 - r2, 0.0)));
            float lit_ = smoothstep(-0.05, 0.05, dot(n, normalize(g.sky_sun.xyz)));
            float sh = mix(0.04, 1.0, lit_) * mix(1.0, 0.35, daylight);
            vec3 disc = MOON_COLOR * sh;
            bg = mix(bg, max(bg, disc), edge);
        }
        float a = acos(min(c, 1.0)) / MOON_RADIUS;
        float halo = exp(-a * a * 0.25) * smoothstep(8.0, 5.0, a) * 0.12 * (1.0 - daylight);
        bg += MOON_COLOR * halo * g.sky_moon.w;
    }
    return bg;
}

float night_dark() {
    if (recon_view() || nvg_px) {
        return 0.0;
    }
    return g.sky_night.x;
}

// --- Cirrus ------------------------------------------------------------------------------------
// A thin sheet of ice clouds high over the weather (weather.rs `cirrus`), in banks with clear sky
// between them: filaments combed out of tufts, with hooks round the banks (cirrus), fine grains
// and ripples (cirrocumulus), or an even veil with a halo round the sun (cirrostratus): see
// `Globals.high`. The patterns are `cloud_sheets`; their tiles divide the period of
// `Globals.cirrus` (weather.rs `CIRRUS_PERIOD`).
const float CIRRUS_PERIOD = 655360.0;
// The sheet at its thickest hides this much of what is behind it.
const float CIRRUS_ALPHA = 0.85;

// The halo of ice crystals: a ring 22 degrees from the sun.
const float HALO = 0.384;

// How much of the sky the cirrus covers where a ray from the eye along `nd` meets the sheet
// after `d` metres, at `hit`: 0..1.
float cirrus_cover(vec3 hit, vec3 nd, float d) {
    // A ray along the sheet sees no pattern, only haze; near the sheet it thins out round the eye.
    float slope = abs(nd.y);
    float edge = smoothstep(0.015, 0.11, slope) * smoothstep(300.0, 4000.0, d);
    if (edge <= 0.0) { return 0.0; }
    SheetSpot s = sheet_spot(hit.xz + g.cirrus.zw, nd.xz, d, slope, g.high.zw);
    // The banks.
    float banks = 0.65 * sheet_layer(1, s, CIRRUS_PERIOD / 2.0, vec2(0.0)).a
        + 0.35 * sheet_layer_turned(1, s, CIRRUS_PERIOD / 5.0, vec2(0.0)).a;
    float veil = g.high.y;
    float grains = g.high.x;
    float want = 1.0 - g.cirrus.x;
    float there = smoothstep(want - 0.3, want + 0.3, banks);
    float thick;
    if (veil > 0.5) {
        there = mix(there, 1.0, 0.6);
        float fibres = sheet_layer(1, s, CIRRUS_PERIOD / 4.0, vec2(0.0)).b;
        // The halo, on the inside sharper than on the outside.
        vec3 sun = sky_sun_dir();
        float away = acos(clamp(dot(nd, sun), -1.0, 1.0)) - HALO;
        float off_ring = away / (away < 0.0 ? 0.014 : 0.045);
        float ring = exp(-off_ring * off_ring) * smoothstep(-0.05, 0.1, sun.y);
        thick = there * (0.38 + 0.25 * fibres + 0.3 * ring);
    } else if (grains > 0.5) {
        // Elsewhere another part of the pattern, so that no repetition shows; the rows lie the same
        // way all over.
        float tile = CIRRUS_PERIOD / 28.0;
        float other = smoothstep(0.35, 0.65, sheet_layer(1, s, CIRRUS_PERIOD / 16.0, vec2(0.3)).a);
        float grain = mix(sheet_layer(2, s, tile, vec2(0.0)).r, sheet_layer(2, s, tile, vec2(0.43, 0.61)).r, other);
        // A thin veil between the grains; at the edge of a bank only the grains are left.
        thick = there * (0.12 + 0.2 * there) + smoothstep(0.0, 0.5, there) * grain * (0.35 + 0.35 * there);
    } else {
        float long_ = sheet_layer(1, s, CIRRUS_PERIOD / 6.0, vec2(0.0)).r;
        float fine = sheet_layer(1, s, CIRRUS_PERIOD / 17.0, vec2(0.4)).r;
        float hooks = sheet_layer(1, s, CIRRUS_PERIOD / 7.0, vec2(0.2)).g;
        float combed = there * (1.25 * long_ * (0.7 + 0.6 * fine));
        float single = 0.8 * hooks * smoothstep(want - 0.65, want - 0.25, banks);
        thick = 1.0 - (1.0 - min(combed, 1.0)) * (1.0 - single);
    }
    return min(thick, 1.0) * edge;
}

// The cirrus' colour along `nd`: white by day, the sun shining through it, in the low sun's
// colours at dusk, dark at night.
vec3 cirrus_colour(vec3 nd) {
    vec3 sun = sky_sun_dir();
    float h = sun.y;
    float low = (1.0 - smoothstep(0.02, 0.3, h)) * smoothstep(-0.14, -0.03, h);
    float through = pow(max(dot(nd, sun), 0.0), 8.0) * smoothstep(-0.05, 0.1, h);
    vec3 c = pal(CLOUD_RAMP) * mix(vec3(1.5), 1.9 * sun_colour(h), 0.75 * low);
    return min(c * (1.0 + 0.5 * through) * (1.0 - night_dark()), vec3(1.0));
}

vec3 night_red(uint k) {
    const float red[10] = float[10](64.0, 48.0, 36.0, 28.0, 24.0, 16.0, 12.0, 8.0, 6.0, 3.0);
    if (k >= 10u) { return vec3(0.0); }
    float r = red[k] / 255.0 * g.sky_night.y;
    return pow(min(vec3(r, 0.0, r * 0.07), vec3(1.0)), vec3(2.2));
}

vec3 night_background(vec3 bg, vec3 dir, vec3 b, bool modern) {
    float dark = night_dark();
    if (dark <= 0.0) {
        return bg;
    }
    vec3 c = bg * (1.0 - dark);
    if (dir.y >= 0.0) {
        uint k = uint(b.y);
        vec3 red = night_red(k);
        if (modern) {
            red = mix(red, night_red(k + 1u), b.z);
        }
        c += red * dark;
    }
    return c;
}

float bayer4(uvec2 p) {
    const float m[16] = float[16](0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
    return (m[(p.y & 3u) * 4u + (p.x & 3u)] + 0.5) / 16.0;
}

// Inside a cloud everything but the cockpit fades into it; an overcast turns the day greyer.
vec3 whiteout(vec3 rgb, float dist) {
    float gloom = g.weather.w;
    vec3 grey = mix(rgb, vec3(dot(rgb, vec3(0.2126, 0.7152, 0.0722))), 0.4 * gloom) * (1.0 - 0.3 * gloom);
    float w = g.clouds.w * smoothstep(3.0, 60.0, dist);
    return mix(grey, pal(CLOUD_RAMP + 2u) * (1.0 - night_dark()), w);
}

// How thick the storm haze is at the visibility distance (1 - exp(-this)).
const float STORM_HAZE_DEPTH = 2.0;

// In a storm the air under the deck is hazy with rain, the more the deck covers the sky: the
// colour seen along view direction `nd` at `dist` metres fades into grey over the part of the
// ray below the deck's base.
const float MIST_DEPTH = 1200.0;

// palette.wgsl `ground_mist`.
vec3 ground_mist(vec3 rgb, vec3 world, float dist) {
    float s = g.atmos.x;
    float top = g.atmos.w + g.atmos.y;
    if (!MIST || s <= 0.0 || world.y >= top) { return rgb; }
    float eye_y = eye_pos().y;
    float path = dist;
    if (eye_y > top) {
        float up = (eye_y - world.y) / max(dist, 1.0);
        path = min(dist, (top - world.y) / max(up, 1e-3));
    }
    float a = s * (1.0 - exp(-path / MIST_DEPTH));
    return mix(rgb, pal(CLOUD_RAMP) * (1.0 - night_dark()), a);
}

// palette.wgsl `cloud_shadow`.
const float SHADOW_GRID = 12.0;

float cloud_shadow(vec3 world) {
    float s = g.atmos.z;
    vec3 sun = g.sun.xyz;
    if (!CLOUD_SHADOWS || s <= 0.0 || sun.y < 0.05) { return 1.0; }
    float shade = 0.0;
    float base = g.clouds.x;
    if (g.clouds.z != 0.0 && world.y < base) {
        shade = g.shadow_far.y * stratus_cover(world + sun * ((base - world.y) / sun.y));
    }
    vec4 grid = g.shadow_grid;
    if (g.shadow_far.x > 0.0 && world.y < grid.w) {
        vec2 p = world.xz + sun.xz * ((grid.w - world.y) / sun.y);
        vec2 q = (p - grid.xy) / grid.z;
        float local = 0.0;
        if (all(greaterThanEqual(q, vec2(0.0))) && all(lessThan(q, vec2(SHADOW_GRID)))) {
            vec4 cell = g.shadow_cells[int(q.y) * int(SHADOW_GRID) + int(q.x)];
            for (int k = 0; k < 4; k++) {
                float n = cell[k];
                if (n < 0.5) { break; }
                vec4 c = g.shadow_clouds[int(n) - 1];
                local = max(local, c.w * (1.0 - smoothstep(0.45, 1.0, length(p - c.xy) / c.z)));
            }
        }
        vec2 off = abs(q - vec2(SHADOW_GRID * 0.5)) / (SHADOW_GRID * 0.5);
        shade = max(shade, mix(local, g.shadow_far.z, smoothstep(0.75, 1.0, max(off.x, off.y))));
    }
    return 1.0 - s * shade;
}

vec3 storm_haze(vec3 rgb, vec3 nd, float dist) {
    float s = g.storm_haze.x;
    if (s <= 0.0) {
        return rgb;
    }
    float base = g.clouds.x;
    float y = eye_pos().y;
    float path = 0.0;
    if (y < base) {
        path = nd.y > 0.0 ? min(dist, (base - y) / nd.y) : dist;
    } else if (nd.y < 0.0) {
        path = max(dist - (y - base) / -nd.y, 0.0);
    }
    float a = s * (1.0 - exp(-STORM_HAZE_DEPTH * path / g.storm_haze.y));
    return mix(rgb, pal(CLOUD_RAMP + 3u) * (1.0 - night_dark()), a);
}

const vec3 BOLT_COLOR = vec3(0.55, 0.58, 0.75);

float bolt_glow(vec3 world) {
    float i = g.bolt_a.w;
    if (i <= 0.0) { return 0.0; }
    vec3 a = g.bolt_a.xyz;
    vec3 ab = g.bolt_b.xyz - a;
    float t = clamp(dot(world - a, ab) / max(dot(ab, ab), 1e-3), 0.0, 1.0);
    float d = length(world - (a + ab * t));
    float reach = g.bolt_b.w;
    float core = d / (reach * 0.06);
    float halo = d / (reach * 0.3);
    return i * (1.0 - smoothstep(0.3 * reach, reach, d)) * (1.6 / (1.0 + core * core) + 0.3 / (1.0 + halo * halo));
}

float flash_scale() {
    return mix(1.0, 0.3, g.light_info.y);
}

vec3 burst_glow(vec3 world) {
    float i = g.burst.w;
    if (i <= 0.0) { return vec3(0.0); }
    float d = length(world - g.burst.xyz);
    float reach = g.burst_colour.w;
    float core = d / (reach * 0.06);
    float halo = d / (reach * 0.3);
    return g.burst_colour.rgb * i * (1.0 - smoothstep(0.3 * reach, reach, d)) * (1.6 / (1.0 + core * core) + 0.3 / (1.0 + halo * halo));
}

vec3 flash(vec3 rgb, vec3 world) {
    if (!BURST) { return rgb; }
    return rgb + (BOLT_COLOR * (g.weather.y + bolt_glow(world)) + burst_glow(world)) * flash_scale();
}

vec3 nvg(vec3 rgb) {
    if (!nvg_px) { return rgb; }
    float lum = dot(rgb, vec3(0.2126, 0.7152, 0.0722));
    float gain = mix(14.0, 2.5, clamp(g.light_info.y, 0.0, 1.0));
    float v = smoothstep(0.12, 0.95, sqrt(1.0 - exp(-lum * gain)));
    uvec2 p = uvec2(gl_FragCoord.xy);
    uint h = p.x * 0x27d4eb2du ^ p.y * 0x165667b1u ^ uint(g.dots.y * 60.0) * 0x9e3779b9u;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    // Scintillation: the tube's grain, with the goggles effect strongest in the dark.
    float grain = g.light_info.z > 1.5 ? mix(0.16, 0.05, v) : 0.06;
    v = clamp(v + (float(h >> 8u) / 16777216.0 - 0.5) * grain, 0.0, 1.0);
    vec3 c = mix(vec3(0.0, 0.04, 0.01), vec3(0.3, 0.85, 0.2), v) + vec3(0.5, 0.15, 0.4) * v * v * v;
    return pow(min(c, vec3(1.0)), vec3(2.2));
}

// The tracking camera's view in FLIR, by its picture size.
bool flir_view() {
#ifndef SINGLE
    return false;
#endif
    return g.params.z != 0.0 && all(lessThan(abs(u_viewport - g.dots.zw), vec2(0.5)));
}

// The warm buildings' level (before the shade's share), and the most haze takes of the hot.
const float FLIR_WARM = 0.5;
const float FLIR_HOT_HAZE = 0.4;

vec3 flir(vec3 rgb) {
    float s = sqrt(dot(rgb, vec3(0.2126, 0.7152, 0.0722)));
    float cold = 0.3 + 0.25 * s;
    float v = cold;
    if ((v_warm & 32u) != 0u) {
        v = mix(0.95 + 0.05 * s, cold, clamp(v_fog_f / 24.0, 0.0, FLIR_HOT_HAZE));
    } else if ((v_warm & 1u) != 0u) {
        v = mix(FLIR_WARM + 0.12 * s, cold, clamp(v_fog_f / 24.0, 0.0, 0.6));
    }
    return vec3(pow(v, 2.2));
}

#ifdef CLOUD
const uint SMOKE_STEPS = 12u;
const uint SMOKE_STEPS_XR = 6u;
const float SMOKE_LEAN = 0.4;
const float SMOKE_R0 = 0.06;
const float SMOKE_R1 = 0.58;
const float SMOKE_RISE = 9.0;
const vec3 FIRE_COLOR = vec3(1.0, 0.42, 0.1);
const float SMOKE_PROXY = 1.0196;

vec2 cylinder_bounds(vec3 ro, vec3 rd) {
    float a = rd.x * rd.x + rd.z * rd.z;
    float b = ro.x * rd.x + ro.z * rd.z;
    float c = ro.x * ro.x + ro.z * ro.z - 1.0;
    vec2 t = vec2(-1e9, 1e9);
    if (a > 1e-9) {
        float disc = b * b - a * c;
        if (disc < 0.0) { return vec2(1.0, 0.0); }
        float sq = sqrt(disc);
        t = vec2((-b - sq) / a, (-b + sq) / a);
    } else if (c > 0.0) {
        return vec2(1.0, 0.0);
    }
    if (abs(rd.y) > 1e-6) {
        vec2 ty = vec2(-ro.y / rd.y, (1.0 - ro.y) / rd.y);
        t = vec2(max(t.x, min(ty.x, ty.y)), min(t.y, max(ty.x, ty.y)));
    } else if (ro.y < 0.0 || ro.y > 1.0) {
        return vec2(1.0, 0.0);
    }
    return t;
}

bool proxy_fragment(vec3 p, vec3 ro) {
    bool inside = dot(ro.xz, ro.xz) < SMOKE_PROXY * SMOKE_PROXY && ro.y > 0.0 && ro.y < 1.0;
    vec3 n;
    if (p.y > 0.9999) {
        n = vec3(0.0, 1.0, 0.0);
    } else if (p.y < 0.0001) {
        n = vec3(0.0, -1.0, 0.0);
    } else {
        n = vec3(p.x, 0.0, p.z);
    }
    return inside || dot(n, ro - p) > 0.0;
}

float smoke_density(vec3 p, vec3 aspect, float seed, float rise, float start, bool detail) {
    float y = p.y;
    if (y <= 0.0 || y >= 1.0) { return 0.0; }
    float cx = SMOKE_LEAN * pow(y, 1.6);
    float r = mix(SMOKE_R0, SMOKE_R1, pow(y, 0.7));
    float shape_ = 1.0 - length(vec2(p.x - cx, p.z)) / r;
    shape_ -= smoothstep(0.55, 1.0, y) * 1.1;
    if (shape_ < -0.6) { return 0.0; }
    vec3 pn = p * aspect + vec3(seed, -rise, seed * 0.7);
    float n = perlin(pn * 2.2, 1024);
    if (detail) {
        n += 0.5 * perlin((pn + vec3(0.0, -rise * 0.6, 0.0)) * 5.3, 1024);
    }
    return clamp((shape_ + 0.65 * n) * 3.0, 0.0, 1.0) * (1.0 - 0.55 * y) * smoothstep(start * 0.3, start * 2.0, y);
}

vec4 smoke_volume(vec3 dir, bool modern) {
    float dist = length(dir);
    bool fire = v_puff_eye.w > 1.5;
    vec3 ro = v_puff_eye.xyz;
    vec3 rd = v_puff_pos.xyz - ro;
    if (!proxy_fragment(v_puff_pos.xyz, ro)) { discard; }
    vec2 tb = cylinder_bounds(ro, rd);
    float t0 = max(tb.x, 0.0);
    float t1 = tb.y;
    if (t1 <= t0) { discard; }
    vec3 aspect = v_puff_scale / v_puff_scale.x;
    float m_per_t = length(rd * v_puff_scale);
    bool xr = g.dots.x > 0.0;
    uint steps = xr ? SMOKE_STEPS_XR : SMOKE_STEPS;
    float dt = (t1 - t0) / float(steps);
    float ds = dt * m_per_t;
    float thick = v_puff_scale.x * 0.2;
    float rise = g.dots.y * SMOKE_RISE / v_puff_scale.x;
    float jitter = bayer4(uvec2(gl_FragCoord.xy));
    vec3 sun = v_puff_sun * 0.08;
    float start = fire ? v_puff_scale.x * SMOKE_R0 / v_puff_scale.y : 0.0;
    float glow_top = start * 4.0;
    float trans = 1.0;
    float light = 0.0;
    float glow = 0.0;
    for (uint i = 0u; i < steps; i++) {
        vec3 p = ro + rd * (t0 + (float(i) + jitter) * dt);
        float dens = smoke_density(p, aspect, v_puff_pos.w, rise, start, !xr);
        if (dens <= 0.001) { continue; }
        float a = 1.0 - exp(-dens * ds / thick);
        float lit_ = clamp(0.5 + 0.25 * p.y, 0.0, 1.0);
        if (!xr) {
            float towards_sun = smoke_density(p + sun, aspect, v_puff_pos.w, rise, start, false);
            lit_ = clamp(0.4 + (dens - towards_sun) * 1.4 + 0.25 * p.y, 0.0, 1.0);
        }
        light += trans * a * lit_;
        if (fire) {
            float gg = 1.0 - smoothstep(start, glow_top, p.y);
            glow += trans * a * gg * gg;
        }
        trans *= 1.0 - a;
        if (trans < 0.03) { break; }
    }
    float alpha = 1.0 - trans;
    if (alpha < 0.01) { discard; }
    vec3 rgb = cloud_ramp(7.0 + (1.0 - light / alpha) * 6.5, dist, modern);
    rgb += FIRE_COLOR * min(glow / alpha, 1.0) * mix(0.5, 0.15, g.light_info.y);
    rgb = flash(whiteout(storm_haze(rgb, normalize(dir), dist), dist), eye_pos() + dir);
    if (!modern) {
        if (alpha < bayer4(uvec2(gl_FragCoord.xy) + uvec2(2u, 1u))) { discard; }
        alpha = 1.0;
    }
    return vec4(rgb, alpha);
}
#endif

// Water (palette_material.rs FLAG_WATER): sparse specks of about a pixel, lighter and
// darker, pinned to the world at random spots of a grid (the floating origin is handed over
// modulo NOISE_PERIOD, a multiple of the spacing), so the height over the sea can be judged
// low down. They fade out with height, and in the distance before they crowd into noise.
const uint FLAG_WATER = 256u;
const float WATER_GRID = 12.0;
// Share of the grid cells with a speck.
const float WATER_SPECKS = 0.35;
const vec2 WATER_DOTS_HIGH = vec2(80.0, 300.0);
// Least speck radius up close (metres); otherwise a dot light's size.
const float WATER_SPECK_M = 0.25;
// The desert's specks (linear): the sand darkened to brown, and pale sand to mix in.
const vec3 SAND_DARK = vec3(0.5, 0.4, 0.3);
const vec3 SAND_LIGHT = vec3(0.85, 0.7, 0.45);

// A dot light's size in this view's pixels (the vertex shader's DOT).
float dot_pixels() {
    vec2 vp = u_viewport;
    float px = max(vp.y / 200.0 * DOT_SIZE, DOT_MIN_PIXELS);
    if (g.dots.x > 0.0) {
        px = min(px, max(g.dots.x * 0.5 * vp.y * abs(u_proj_y[VIEW]), DOT_MIN_PIXELS));
    }
    return px;
}

// A ground plane offset in screen pixels, from the plane's change per pixel across and down.
vec2 pixels(vec2 off, vec2 dx, vec2 dy) {
    float det = dx.x * dy.y - dx.y * dy.x;
    if (abs(det) < 1e-9) {
        return vec2(1e4);
    }
    return vec2(off.x * dy.y - off.y * dy.x, dx.x * off.y - dx.y * off.x) / det;
}

// Specks pinned to the ground plane at `xz`, seen from `h` metres above it: their weight 0..1
// (x) and whether the one here is a light one (y).
vec2 specks(vec2 xz, float h, float foot, vec2 gdx, vec2 gdy, bool modern) {
    float fade = (1.0 - smoothstep(WATER_DOTS_HIGH.x, WATER_DOTS_HIGH.y, h))
        * (1.0 - smoothstep(0.15, 0.4, foot / WATER_GRID));
    if (fade <= 0.0) {
        return vec2(0.0);
    }
    vec2 p = (xz + g.noise.xy) / WATER_GRID;
    vec2 cell = floor(p);
    float n = hash2(cell);
    if (n >= WATER_SPECKS) {
        return vec2(0.0);
    }
    vec2 at = cell + vec2(hash2(cell + 17.0), hash2(cell + 43.0));
    // Distance from the speck in screen pixels (a little world size up close).
    vec2 off = (p - at) * WATER_GRID;
    float px = length(pixels(off, gdx, gdy));
    float r = max(dot_pixels() * 0.5, WATER_SPECK_M / max(foot, 1e-3));
    float k = modern ? 1.0 - smoothstep(r - 0.3, r + 0.3, px) : (px < r ? 1.0 : 0.0);
    return vec2(k * fade, n < WATER_SPECKS * 0.5 ? 1.0 : 0.0);
}

vec3 water_dots(vec3 rgb, vec3 world, vec3 face, float foot, vec2 gdx, vec2 gdy, bool modern) {
    if (abs(normalize(face).y) <= 0.95) {
        return rgb;
    }
    vec2 s = specks(world.xz, eye_pos().y - world.y, foot, gdx, gdy, modern);
    vec3 tone = s.y > 0.5 ? rgb * 0.4 + vec3(0.4) : rgb * 0.4;
    return mix(rgb, tone, s.x);
}

// The desert theaters' ground gradient (g.sky_fx.w): the water's specks in earth colours, a
// darker brown and a pale sand, on the ground plane at `xz`.
vec3 sand_dots(vec3 rgb, vec2 xz, float foot, vec2 gdx, vec2 gdy, bool modern) {
    vec2 s = specks(xz, eye_pos().y + g.city_origin.y, foot, gdx, gdy, modern);
    vec3 tone = s.y > 0.5 ? mix(rgb, SAND_LIGHT, 0.5) : rgb * SAND_DARK;
    return mix(rgb, tone, s.x);
}

// palette.wgsl `ground_detail` (the `DETAIL` variants: `Effects::ground_detail`).
const float DETAIL_PERIOD = 1024.0;
const float DETAIL_FOOT = 2.0;
const float FURROW_M = 0.8;
const float TRAMLINE_M = 32.0;
const float DETAIL_SHADE_MIN = 0.7;
const float DETAIL_SHADE_MAX = 1.3;

vec3 detail_noise(vec2 p, float cell, uint seed) {
    int n = int(DETAIL_PERIOD / cell) - 1;
    vec2 q = p / cell;
    vec2 f = floor(q);
    ivec2 i = ivec2(f);
    vec2 t = q - f;
    vec2 u = t * t * (3.0 - 2.0 * t);
    vec2 du = 6.0 * t * (1.0 - t);
    float a = value_hash(i.x & n, i.y & n, seed);
    float b = value_hash((i.x + 1) & n, i.y & n, seed);
    float c = value_hash(i.x & n, (i.y + 1) & n, seed);
    float d = value_hash((i.x + 1) & n, (i.y + 1) & n, seed);
    float k = a - b - c + d;
    float v = a + (b - a) * u.x + (c - a) * u.y + k * u.x * u.y;
    return vec3(v, vec2(du.x * (b - a + k * u.y), du.y * (c - a + k * u.x)) / cell);
}

float detail_fade(float size, float foot) {
    return 1.0 - smoothstep(size * 0.2, size * 0.5, foot);
}

float detail_stripe(float d, float half_w, float foot) {
    return clamp((half_w - d) / max(foot, 1e-3) + 0.5, 0.0, 1.0);
}

vec3 ground_detail(vec3 rgb, vec3 world, float foot, uint rows) {
    if (foot >= DETAIL_FOOT || g.ground_detail.x == 0.0) {
        return rgb;
    }
    vec2 p = world.xz + g.ground_detail.yz;
    float top = max(rgb.r, max(rgb.g, rgb.b));
    float spread = top - min(rgb.r, min(rgb.g, rgb.b));
    float tone = 1.0;
    vec2 slope = vec2(0.0);
    if (rows != 0u) {
        float across = rows == 1u ? p.y : p.x;
        vec2 axis = rows == 1u ? vec2(0.0, 1.0) : vec2(1.0, 0.0);
        float bend = detail_noise(p, 8.0, 7u).x;
        float ph = (across + (bend - 0.5) * 0.3) * 6.28318531 / FURROW_M;
        float w = detail_fade(FURROW_M, foot);
        slope = axis * 0.07 * 6.28318531 / FURROW_M * cos(ph) * w;
        tone = 1.0 + 0.1 * sin(ph) * w;
        tone *= 1.0 + 0.18 * (detail_noise(p, 2.0, 11u).x - 0.5) * detail_fade(2.0, foot);
        float t = abs(fract(across / TRAMLINE_M) - 0.5) * TRAMLINE_M;
        tone *= 1.0 - 0.25 * detail_stripe(abs(t - 0.9), 0.25, foot) * detail_fade(4.0, foot);
    } else if (spread < 0.12 * top) {
        vec3 gr = detail_noise(p, 0.125, 13u);
        float w = detail_fade(0.125, foot);
        float stones = top < 0.15 ? 0.3 : 0.12;
        tone = 1.0 + stones * (gr.x - 0.5) * w
            + 0.08 * (detail_noise(p, 0.5, 23u).x - 0.5) * detail_fade(0.5, foot)
            + 0.1 * (detail_noise(p, 2.0, 17u).x - 0.5) * detail_fade(2.0, foot)
            + 0.06 * (detail_noise(p, 16.0, 19u).x - 0.5) * detail_fade(16.0, foot);
        slope = gr.yz * 0.01 * w;
    } else {
        bool green = rgb.g >= rgb.r;
        float small = green ? 0.5 : 0.25;
        vec3 n1 = detail_noise(p, small, 3u);
        vec3 n2 = detail_noise(p, small * 4.0, 5u);
        float w1 = detail_fade(small, foot);
        float w2 = detail_fade(small * 4.0, foot);
        slope = n1.yz * small * 0.25 * w1 + n2.yz * small * 0.6 * w2;
        tone = 1.0 + 0.2 * (n1.x - 0.5) * w1 + 0.16 * (n2.x - 0.5) * w2
            + 0.12 * (detail_noise(p, 8.0, 9u).x - 0.5) * detail_fade(8.0, foot);
    }
    vec3 n = normalize(vec3(-slope.x, 1.0, -slope.y));
    vec3 key = g.sun.w >= g.moon.w ? g.sun.xyz : g.moon.xyz;
    vec2 h = key.xz;
    if (length(h) < 1e-3) { h = vec2(-1.0, -1.0); }
    h = normalize(h) * sqrt(1.0 - HILL_LIGHT_UP * HILL_LIGHT_UP);
    float lit_k = dot(n, vec3(h.x, HILL_LIGHT_UP, h.y)) / HILL_LIGHT_UP;
    return rgb * max(tone, 0.0) * clamp(lit_k, DETAIL_SHADE_MIN, DETAIL_SHADE_MAX);
}

// palette.wgsl `mirrored_sky`, `glint`, `glass_reflection`, `water_reflection`
// (`Effects::glass`, `Effects::water`).
vec3 mirrored_sky(vec3 r) {
    vec3 b = band_f(vec3(r.x, max(r.y, 0.0), r.z));
    uint k = uint(b.y);
    vec3 c = mix(pal(uint(b.x) + k), pal(uint(b.x) + min(k + 1u, 15u)), b.z);
    vec3 d = normalize(vec3(r.x, max(r.y, 0.0), r.z));
    return moonlit_sky(c * (1.0 - night_dark()), d, normalize(g.sky_moon.xyz));
}

vec3 glint(vec3 r, float sharp) {
    vec3 s = pow(max(dot(r, g.sun.xyz), 0.0), sharp) * g.sun.w * sun_colour(g.sun.y);
    vec3 m = pow(max(dot(r, g.moon.xyz), 0.0), sharp) * g.moon.w * MOON_TINT;
    return s + m;
}

const float GLASS_F0 = 0.3;
const float GLASS_GLINT = 4.0;
const float GLASS_SHEEN = 0.35;

vec3 glass_reflection(vec3 rgb, vec3 face, vec3 dir, float dark) {
    vec3 n = normalize(face);
    if (dot(n, dir) > 0.0) { n = -n; }
    vec3 v = normalize(dir);
    vec3 r = reflect(v, n);
    float f = GLASS_F0 + (1.0 - GLASS_F0) * pow(1.0 - clamp(-dot(v, n), 0.0, 1.0), 5.0);
    vec3 shine = glint(r, 600.0) * GLASS_GLINT + glint(r, 40.0) * GLASS_SHEEN;
    return mix(rgb, mirrored_sky(r), f) + shine * (1.0 - dark);
}

const float WATER_F0 = 0.02;
const float WATER_MIRROR = 0.85;
const float WATER_PATH = 1.6;
const float WATER_SPARKLE = 7.0;
const float WATER_GLITTER = 3.5;
const float WATER_CALM = 0.45;
const float WATER_ROUGH = 1.5;
const float WATER_TINT = 0.18;

vec2 water_wave(vec2 p, float t, vec2 d, float len, float slope, float foot) {
    float k = TAU / len;
    float phase = k * (dot(d, p) - sqrt(9.81 / k) * t);
    return d * slope * cos(phase) * (1.0 - smoothstep(0.08 * len, 0.4 * len, foot));
}

float water_group(vec2 p, float t, float len, uint i) {
    vec2 q = p / (len * 5.0) + vec2(float(i) * 31.7 + t * 0.03, float(i) * 17.1 - t * 0.02);
    return 0.3 + 1.4 * value_noise(q, 11u + i);
}

// palette.wgsl `sea_slope`, `sea_length`, `sea_dir`.
float sea_slope() {
    float s = g.sea.x;
    return s < 3.0 ? 0.35 + 0.65 * s / 3.0 : 1.0 + (s - 3.0) * 0.28;
}

float sea_length() {
    return 1.0 + max(g.sea.x - 3.0, 0.0) * 0.35;
}

vec2 sea_dir(vec2 d) {
    vec2 wd = g.sea.yz;
    vec2 rot = vec2(wd.x * 0.8 + wd.y * 0.6, wd.y * 0.8 - wd.x * 0.6);
    vec2 r = vec2(d.x * rot.x - d.y * rot.y, d.x * rot.y + d.y * rot.x);
    return normalize(mix(r, wd, 0.6 * smoothstep(1.0, 5.0, g.sea.x)) + vec2(1e-4, 0.0));
}

vec3 water_normal(vec2 p, float t, float foot, float rough) {
    vec2 q = p / 48.0 + vec2(t * 0.03, -t * 0.02);
    vec2 w = p + (vec2(value_noise(q, 3u), value_noise(q + 17.3, 5u)) - 0.5) * 14.0;
    float l = sea_length();
    vec2 s = water_wave(w, t, sea_dir(vec2(0.8, 0.6)), 64.0 * l, 0.045 * water_group(p, t, 64.0 * l, 0u), foot);
    s += water_wave(w, t, sea_dir(vec2(-0.6, 0.8)), 40.0 * l, 0.05 * water_group(p, t, 40.0 * l, 1u), foot);
    s += water_wave(w, t, sea_dir(vec2(0.96, -0.28)), 20.0 * sqrt(l), 0.06 * water_group(p, t, 20.0, 2u), foot);
    s += water_wave(w, t, sea_dir(vec2(-0.28, -0.96)), 12.8, 0.07 * water_group(p, t, 12.8, 3u), foot);
    s += water_wave(w, t, sea_dir(vec2(0.6, -0.8)), 5.12, 0.08 * water_group(p, t, 5.12, 4u), foot);
    s += water_wave(w, t, sea_dir(vec2(-0.92, 0.39)), 2.5, 0.09 * water_group(p, t, 2.5, 5u), foot);
    vec2 r = p / 3.0 + vec2(t * 0.2, t * 0.13);
    float r0 = value_noise(r, 7u);
    vec2 ripple = vec2(value_noise(r + vec2(0.15, 0.0), 7u) - r0, value_noise(r + vec2(0.0, 0.15), 7u) - r0);
    s += ripple * 0.5 * (1.0 - smoothstep(0.3, 1.5, foot));
    s *= rough * sea_slope();
    return normalize(vec3(-s.x, 1.0, -s.y));
}

// palette.wgsl `whitecaps`.
vec3 foam_white();

vec3 whitecaps(vec3 rgb, vec2 p, float t, float foot) {
    float caps = g.sea.w;
    if (caps <= 0.0) {
        return rgb;
    }
    vec2 wd = g.sea.yz;
    float speed = 2.0 + 3.0 * g.sea.x;
    vec2 q = vec2(dot(p, wd) - t * speed, dot(p, vec2(-wd.y, wd.x)));
    float n = value_noise(q / vec2(3.0, 9.0), 23u) * 0.6
        + value_noise(q / vec2(1.2, 3.5) + vec2(t * 0.4, 0.0), 29u) * 0.4;
    float life = value_noise(q / 40.0 + vec2(t * 0.05, 0.0), 31u);
    float thr = 1.0 - 0.32 * caps * (0.4 + 0.6 * life);
    float near_ = smoothstep(thr, thr + 0.06, n);
    float mean = 0.18 * caps * caps;
    float foam = mix(near_, mean, smoothstep(0.3, 1.5, foot));
    return mix(rgb, foam_white(), foam);
}

// palette.wgsl `foam_white`, `ocean_foam`, `ocean_lod`, `ocean_surface`.
vec3 foam_white() {
    vec3 sky = mirrored_sky(vec3(0.0, 1.0, 0.0));
    return vec3(min(dot(sky, vec3(0.3, 0.59, 0.11)) * 2.4, 0.92));
}

float ocean_foam(float foam, vec2 p, float t, float foot) {
    vec2 wd = g.sea.yz;
    vec2 q = vec2(dot(p, wd) - t * 0.6, dot(p, vec2(-wd.y, wd.x)));
    float n = value_noise(q / vec2(2.5, 0.9), 37u) * 0.65 + value_noise(q / 0.45, 41u) * 0.35;
    float fine = smoothstep(0.0, 0.18, foam - (1.0 - n) * 0.75);
    float mean = smoothstep(0.05, 0.9, foam) * 0.55;
    return mix(fine, mean, smoothstep(0.15, 0.6, foot));
}

float ocean_lod(float foot, float len) {
    float n = float(textureSize(u_ocean_deriv, 0).x);
    return log2(max(foot * n / len, 1.0));
}

vec4 ocean_surface(vec2 p, float foot) {
    vec2 w = p + g.noise.xy;
    vec4 d = vec4(0.0);
    float foam = 0.0;
    for (uint c = 0u; c < 3u; c++) {
        float len = OCEAN_LENGTHS[c];
        float lod = ocean_lod(foot, len);
        d += textureLod(u_ocean_deriv, vec3(w / len, float(c)), lod);
        if (c < 2u) {
            foam += textureLod(u_ocean_disp, vec3(w / len, float(c)), lod).w;
        }
    }
    float rise = 1.0;
    if (g.ocean_mask.w != 0.0) {
        vec2 uv = (p - g.ocean_mask.xy) / g.ocean_mask.z;
        if (all(greaterThanEqual(uv, vec2(0.0))) && all(lessThanEqual(uv, vec2(1.0)))) {
            rise = textureLod(u_ocean_mask, uv, 0.0).g;
        }
    }
    vec2 slope = vec2(d.x / max(1.0 + d.z, 0.2), d.y / max(1.0 + d.w, 0.2)) * rise;
    return vec4(normalize(vec3(-slope.x, 1.0, -slope.y)), clamp(foam * rise, 0.0, 1.0));
}

float water_patches(vec2 p, float t) {
    float a = perlin(vec3(p.x / 640.0, t * 0.004, p.y / 640.0), int(NOISE_PERIOD / 640.0));
    float b = perlin(vec3(p.x / 2560.0, t * 0.002 + 7.3, p.y / 2560.0), int(NOISE_PERIOD / 2560.0));
    return clamp(0.6 * a + 0.8 * b, -1.0, 1.0);
}

vec2 water_hash(vec3 p) {
    return fract(sin(vec2(dot(p, vec3(127.1, 311.7, 74.7)), dot(p, vec3(269.5, 183.3, 246.1)))) * 43758.5453);
}

const float SPARKLE_LIFE = 3.0;
const float GLITTER_CYCLE = 5.0;
const float GLITTER_NEAR = 800.0;
const float GLITTER_FAR = 4000.0;

vec2 water_cell(vec2 c) {
    return c - 4096.0 * floor(c / 4096.0);
}

float water_sparkle(vec2 p, vec3 v, vec3 n, vec3 l, float foot, float t) {
    float cell = exp2(ceil(log2(max(foot * 2.0, 0.01))));
    vec2 c = water_cell(floor(p / cell));
    float age = t / SPARKLE_LIFE + water_hash(vec3(c, 41.0)).x;
    vec2 h = water_hash(vec3(c, floor(age)));
    vec2 tilt = (h - 0.5) * 0.35;
    vec3 r = reflect(v, normalize(n + vec3(tilt.x, 0.0, tilt.y)));
    float fade = sin(PI * fract(age));
    float strength = 0.35 + 0.65 * water_hash(vec3(c, floor(age) + 0.5)).x;
    return smoothstep(0.996, 0.9995, dot(r, l)) * fade * fade * strength;
}

float water_glitter(vec2 p, vec3 r, vec3 l, float across, float t, float rough) {
    float cell = exp2(ceil(log2(max(across * 3.0, 0.01))));
    vec2 k = floor(p / cell);
    vec2 c = water_cell(k);
    float age = t / GLITTER_CYCLE + water_hash(vec3(c, 17.0)).x;
    float life = floor(age);
    vec2 h = water_hash(vec3(c, life + 0.25));
    vec2 at = (k + 0.25 + 0.5 * water_hash(vec3(c, life + 0.75))) * cell;
    float dot_ = 1.0 - smoothstep(0.2 * cell, 0.4 * cell, distance(p, at));
    float shown = sin(PI * clamp(2.0 * fract(age), 0.0, 1.0));
    float toward = max(dot(r, l), 0.0);
    float density = (0.012 + 0.05 * toward * toward) * rough;
    float on = (h.y < density ? 1.0 : 0.0) * dot_;
    float strength = 0.3 + 0.7 * fract(h.x * 13.0);
    return on * shown * shown * strength * (0.35 + 0.65 * toward) * smoothstep(-0.02, 0.1, l.y);
}

// palette.wgsl `water_light`: no sun shadow maps here, the cloud shadows only.
vec2 water_light(vec3 world) {
    return vec2(clamp(1.0 - 4.0 * (1.0 - cloud_shadow(world)), 0.0, 1.0), 1.0);
}

// palette.wgsl `downwash`, `hover_wash`, `wake`.
const float WASH_REACH = 5.0;
const float WAKE_SECONDS = 3.0;
const float WAKE_SPREAD = 7.0;

vec3 hover_wash(vec2 off, float r, float s, float strength, float t, float foot) {
    float d = length(off);
    float reach = r * (1.6 + 1.8 * s);
    if (d >= reach) { return vec3(0.0); }
    vec2 dir = off / max(d, 1e-3);
    float env = smoothstep(0.1 * r, 0.9 * r, d) * (1.0 - smoothstep(0.45 * reach, reach, d));
    float gust = value_noise((off - dir * t * 4.0) / 3.0, 43u);
    float k1 = TAU / 0.9;
    float k2 = TAU / 2.4;
    float fade1 = 1.0 - smoothstep(0.08 * 0.9, 0.4 * 0.9, foot);
    float fade2 = 1.0 - smoothstep(0.08 * 2.4, 0.4 * 2.4, foot);
    float arcs = value_noise(dir * 3.5 + vec2(d / 4.0 - t * 1.2, 0.0), 59u);
    float rings = (0.16 * cos(k1 * (d - 3.0 * t) + gust * 6.0) * fade1
        + 0.12 * cos(k2 * (d - 4.5 * t) + gust * 4.0) * fade2) * (0.2 + 1.6 * arcs * arcs);
    vec2 q = (off - dir * t * 3.0) / 0.7;
    float q0 = value_noise(q, 47u);
    vec2 chop = vec2(value_noise(q + vec2(0.2, 0.0), 47u) - q0, value_noise(q + vec2(0.0, 0.2), 47u) - q0)
        * 4.0 * fade1;
    float k = env * strength * (0.4 + 1.2 * gust);
    vec2 slope = dir * rings * k + chop * k;
    float fine = value_noise((off - dir * t * 6.0) / 0.5, 53u);
    float near = smoothstep(0.75, 0.95, gust * 0.6 + fine * 0.6);
    float spray = mix(near, 0.25, smoothstep(0.2, 1.0, foot)) * env * strength * strength * 0.8;
    return vec3(slope, spray);
}

vec3 wake(vec2 off, vec2 p, vec2 fwd, float speed, float r, float strength, float t, float foot) {
    vec2 side = vec2(-fwd.y, fwd.x);
    float behind = -dot(off, fwd);
    float across = dot(off, side);
    float lat = abs(across);
    float age = behind / speed;
    float width = r * 0.8 + WAKE_SPREAD * max(age, 0.0);
    if (behind < -0.5 * r || age > WAKE_SECONDS || lat >= width) { return vec3(0.0); }
    float env = smoothstep(-0.5 * r, 0.3 * r, behind) * pow(1.0 - age / WAKE_SECONDS, 1.5)
        * (1.0 - smoothstep(0.35 * width, width, lat));
    float fade1 = 1.0 - smoothstep(0.08 * 0.9, 0.4 * 0.9, foot);
    float fade2 = 1.0 - smoothstep(0.08 * 2.4, 0.4 * 2.4, foot);
    float gust = value_noise(p / 3.0 + vec2(t * 0.9, -t * 0.6), 43u);
    float rings = (0.16 * cos(TAU / 0.9 * (lat - 3.0 * age) + gust * 6.0) * fade1
        + 0.12 * cos(TAU / 2.4 * (lat - 4.5 * age) + gust * 4.0) * fade2) * (0.4 + gust);
    vec2 q = p / 0.7 + vec2(t * 1.7, -t * 1.3);
    float q0 = value_noise(q, 47u);
    vec2 chop = vec2(value_noise(q + vec2(0.2, 0.0), 47u) - q0, value_noise(q + vec2(0.0, 0.2), 47u) - q0)
        * 4.0 * fade1;
    float k = env * strength * (0.5 + gust);
    vec2 slope = side * sign(across) * rings * k + chop * k;
    float fine = value_noise(p / 0.5 + vec2(0.0, t * 2.0), 53u) * 0.6
        + value_noise(vec2(p.x + p.y, p.x - p.y) / 0.3 + vec2(t * 3.0, 0.0), 61u) * 0.4;
    float core = (1.0 - smoothstep(0.0, 0.6 * width, lat)) * (1.0 - smoothstep(0.0, 1.2, age));
    float near = smoothstep(0.6, 0.9, gust * 0.5 + fine * 0.7) + 0.25;
    float spray = mix(near, 0.4, smoothstep(0.2, 1.0, foot)) * core * env * strength * strength;
    return vec3(slope, spray);
}

vec3 downwash(vec3 world, vec2 p, float t, float foot) {
    vec3 outv = vec3(0.0);
    for (uint i = 0u; i < 2u; i++) {
        vec4 w = g.downwash[i];
        vec4 wv = g.wash_vel[i];
        float r = w.w;
        float h = w.y - world.y;
        float s = 1.0 - h / (WASH_REACH * max(r, 1e-3));
        if (r <= 0.0 || h <= 0.0 || s <= 0.0) { continue; }
        float strength = s * sqrt(s);
        vec2 off = world.xz - w.xz;
        float speed = length(wv.xz);
        float ring = wv.w > 0.5 ? 1.0 - smoothstep(8.0, 25.0, speed) : 0.0;
        float trail = smoothstep(4.0, 15.0, speed);
        if (ring > 0.0) { outv += hover_wash(off, r, s, strength, t, foot) * ring; }
        if (trail > 0.0) { outv += wake(off, p, wv.xz / max(speed, 1e-3), speed, r, strength, t, foot) * trail; }
    }
    return vec3(outv.xy, min(outv.z, 0.85));
}

vec3 water_reflection(vec3 rgb, vec3 world, vec2 wave, vec3 dir, float foot, float across, float dark) {
    vec3 v = normalize(dir);
    vec2 p = world.xz + g.noise.xy;
    float t = g.dots.y;
    float m = water_patches(p, t);
    float calm = mix(WATER_CALM, WATER_ROUGH * 0.8, smoothstep(2.0, 6.0, g.sea.x));
    float rough = calm + (WATER_ROUGH - calm) * smoothstep(-0.6, 0.6, m);
    vec3 n;
    float foam = -1.0;
    if (OCEAN && g.ocean.x > 0.5) {
        vec4 o = ocean_surface(wave, foot);
        n = o.xyz;
        foam = o.w;
    } else {
        n = water_normal(p, t, foot, rough);
    }
    vec3 wash = downwash(world, p, t, foot);
    n = normalize(n + vec3(-wash.x, 0.0, -wash.y));
    vec3 r = reflect(v, n);
    r.y = abs(r.y);
    float f = WATER_F0 + (1.0 - WATER_F0) * pow(1.0 - clamp(-dot(v, n), 0.0, 1.0), 5.0);
    float mirror = f * WATER_MIRROR * (0.8 + 0.4 * smoothstep(-0.6, 0.6, m));
    vec3 c = mix(rgb * (1.0 + WATER_TINT * m), mirrored_sky(r), mirror);
    vec2 lights = water_light(world);
    float far = 1.0 - smoothstep(GLITTER_NEAR, GLITTER_FAR, length(dir));
    float sun_hl = pow(max(dot(r, g.sun.xyz), 0.0), 250.0) * WATER_PATH
        + water_sparkle(p, v, n, g.sun.xyz, foot, t) * WATER_SPARKLE
        + water_glitter(p, r, g.sun.xyz, across, t, rough) * WATER_GLITTER * far;
    float moon_hl = pow(max(dot(r, g.moon.xyz), 0.0), 250.0) * WATER_PATH
        + water_sparkle(p, v, n, g.moon.xyz, foot, t) * WATER_SPARKLE
        + water_glitter(p, r, g.moon.xyz, across, t, rough) * WATER_GLITTER * far;
    c += (sun_hl * g.sun.w * sun_colour(g.sun.y) * lights.x
        + moon_hl * g.moon.w * MOON_TINT * lights.y) * (1.0 - dark);
    c = mix(c, foam_white(), wash.z);
    if (foam >= 0.0) {
        return mix(c, foam_white(), ocean_foam(foam, wave + g.noise.xy, t, foot));
    }
    return whitecaps(c, p, t, foot);
}

#ifdef DOT
// palette.wgsl `glow_colour`.
const float GLOW_FALLOFF = 4.5;

vec3 glow_colour(uint word, vec3 palette) {
    switch ((word >> 14u) & 15u) {
        case 1u: return mix(vec3(1.0, 0.5, 0.12), vec3(1.0, 0.74, 0.3), float((word >> 18u) & 15u) / 15.0);
        case 2u: return vec3(0.85, 0.9, 1.0);
        case 3u: return vec3(0.6, 1.0, 0.85);
        case 4u: return mix(vec3(1.0, 0.58, 0.24), vec3(1.0, 0.78, 0.45), float((word >> 22u) & 7u) / 7.0);
        case 5u: return vec3(0.75, 0.85, 1.0);
        case 6u: return vec3(0.25, 1.0, 0.35);
        case 7u: return vec3(0.3, 0.45, 1.0);
        case 8u: return vec3(0.72, 0.35, 1.0);
        default: return palette;
    }
}
#else
// palette.wgsl `city_windows`.
const float WIN_STOREY = 3.0;
const float WIN_BAY = 3.2;
const float WIN_HOUSE_BAY = 4.8;
const float WIN_CURTAIN_BAY = 1.6;
const uint WIN_FLATS = 0u;
const uint WIN_HOUSE = 1u;
const uint WIN_CURTAIN = 2u;
const vec2 WIN_HALF = vec2(0.4, 0.33);
const vec2 WIN_HOUSE_HALF = vec2(0.17, 0.25);
const vec2 WIN_CURTAIN_HALF = vec2(0.46, 0.36);
const float WIN_CURTAIN_RUN = 9.0;
const float WIN_CURTAIN_SILL = 0.56;
const vec2 WIN_CURTAIN_LIT = vec2(0.25, 0.75);
const float WIN_CURTAIN_COOL = 0.65;
const float WIN_RUN = 4.0;
const float WIN_SILL = 0.5;
const vec2 WIN_LIT = vec2(0.2, 0.65);
const vec2 WIN_HOUSE_LIT = vec2(0.1, 0.45);
const float WIN_PATCH = 5.0;
const float WIN_WALL_BIN = 40.0;
const vec3 WIN_WARM = vec3(1.0, 0.62, 0.28);
const vec3 WIN_COOL = vec3(0.7, 0.82, 1.0);
const float WIN_COOL_SHARE = 0.3;
const float WIN_GLOW = 1.1;
const float WIN_FAR = 0.12;
const vec3 WIN_PANE = vec3(0.025, 0.07, 0.22);
const vec3 WIN_TINT = vec3(0.45, 0.65, 1.0);
const vec3 WIN_CURTAIN_PANE = vec3(0.02, 0.09, 0.12);
const vec3 WIN_CURTAIN_TINT = vec3(0.4, 0.68, 0.8);
const float WIN_PANE_FAR = 0.6;

const float WALL_ANGLES = 2048.0;

// `gdx`, `gdy`: `world`'s screen derivatives. (Differencing the cells here instead kept the
// helper pixels round every triangle running through all of the shader.)
vec4 city_windows(vec3 world, vec3 face, vec3 gdx, vec3 gdy, uint angle, uint style) {
    if (abs(normalize(face).y) > 0.3) {
        return vec4(0.0);
    }
    bool few = style == WIN_HOUSE;
    bool curtain = style == WIN_CURTAIN;
    float bay = curtain ? WIN_CURTAIN_BAY : few ? WIN_HOUSE_BAY : WIN_BAY;
    vec2 hw = curtain ? WIN_CURTAIN_HALF : few ? WIN_HOUSE_HALF : WIN_HALF;
    vec2 lit_share = curtain ? WIN_CURTAIN_LIT : few ? WIN_HOUSE_LIT : WIN_LIT;
    float run_bays = curtain ? WIN_CURTAIN_RUN : few ? 1.0 : WIN_RUN;
    float sill = curtain ? WIN_CURTAIN_SILL : WIN_SILL;
    float cool = curtain ? WIN_CURTAIN_COOL : WIN_COOL_SHARE;
    vec3 p = world + g.city_origin.xyz;
    float a = float(angle) / WALL_ANGLES * 6.2831853;
    vec2 nh = vec2(cos(a), sin(a));
    vec2 t = vec2(-nh.y, nh.x);
    vec2 cell = vec2(dot(p.xz, t) / bay, p.y / WIN_STOREY);
    ivec2 ci = ivec2(floor(cell));
    uint wall = uint(int(floor(dot(p.xz, nh) / WIN_WALL_BIN)) + 0x4000) * 4u + uint(dot(nh, vec2(1.0, 2.0)) + 3.0);
    ivec2 patch_ = ivec2(floor(cell / WIN_PATCH));
    float share = mix(lit_share.x, lit_share.y, value_hash(patch_.x, patch_.y, wall ^ 0x51u));
    int stagger = int(value_hash(0, ci.y, wall ^ 0x3Cu) * run_bays);
    int run = int(floor(float(ci.x + stagger) / run_bays));
    float h = value_hash(run, ci.y, wall);
    float h2 = value_hash(ci.y, run, wall ^ 0xA7u);
    float lit = h < share ? 1.0 : 0.0;
    vec3 tint = (h2 < cool ? WIN_COOL : WIN_WARM) * (0.5 + 0.5 * fract(h2 * 7.0));
    vec2 cell_dx = vec2(dot(gdx.xz, t) / bay, gdx.y / WIN_STOREY);
    vec2 cell_dy = vec2(dot(gdy.xz, t) / bay, gdy.y / WIN_STOREY);
    vec2 aa = max(abs(cell_dx) + abs(cell_dy), vec2(1e-4));
    vec2 off = abs(fract(cell) - vec2(0.5, sill));
    vec2 k = smoothstep(vec2(0.6), vec2(1.5), aa);
    vec2 inside = vec2(
        1.0 - smoothstep(hw.x - aa.x, hw.x + aa.x, off.x),
        1.0 - smoothstep(hw.y - aa.y, hw.y + aa.y, off.y));
    vec2 cover = mix(inside, 2.0 * hw, k);
    float far = max(k.x, k.y);
    vec3 light = mix(lit * tint, share * mix(WIN_WARM, WIN_COOL, cool) * 0.75 * WIN_FAR, far);
    float pane = mix(1.0, WIN_PANE_FAR, far);
    return vec4(light * WIN_GLOW / pane, cover.x * cover.y * pane);
}
#endif

// `v_world`'s screen derivatives, taken first thing in `main`.
vec3 world_dx;
vec3 world_dy;

vec4 shade_fragment(vec3 face, float sky_px, float foot, vec2 gdx, vec2 gdy) {
    vec3 dir = v_world - eye_pos();
    const bool modern = MODERN;
#if defined(CLOUD)
    if ((uint(g.light_info.w) & 8u) != 0u) {
        return vec4(pal(CLOUD_RAMP + 4u), 1.0);
    }
    float d = length(dir);
    if (v_puff_eye.w > 0.0) {
        return smoke_volume(dir, modern);
    }
    if ((u_flags & FLAG_CIRRUS) != 0u) {
        vec3 nd = dir / d;
        float a = CIRRUS_ALPHA * cirrus_cover(v_world, nd, d);
        if (!modern || a <= 0.004) { discard; }
        return vec4(flash(whiteout(cirrus_colour(nd), d), v_world), a);
    }
    vec3 n = normalize(face);
    if (dot(n, dir) > 0.0) { n = -n; }
    if ((u_flags & FLAG_CLOUD_FACETS) != 0u) {
        vec3 c = facet_color(n, float(v_word & 15u), facet_haze(v_world, d), modern) * (1.0 - night_dark());
        return vec4(flash(whiteout(storm_haze(c, dir / d, d), d), v_world), 1.0);
    }
    // Stratus sheet: only where the layer's coverage field says so.
    vec4 sheet = deck_sheet(v_world, n, d, modern);
    float cover = sheet.w;
    if (modern) {
        // Drawn in two halves: solid before the clouds, thin over them (palette.wgsl).
        if (cover <= 0.0) { discard; }
        if ((u_flags & FLAG_DECK_SOLID) != 0u) {
            if (cover < DECK_SOLID) { discard; }
            cover = 1.0;
        }
        if ((u_flags & FLAG_DECK_THIN) != 0u && cover >= 0.9995) { discard; }
    } else {
        if ((u_flags & FLAG_DECK_THIN) != 0u) { discard; }
        if (cover < bayer4(uvec2(gl_FragCoord.xy))) { discard; }
        cover = 1.0;
    }
    vec3 c = sheet.rgb * (1.0 - night_dark());
    return vec4(flash(whiteout(storm_haze(c, dir / d, d), d), v_world), cover);
#elif defined(BACKGROUND)
    if ((uint(g.light_info.w) & 2u) != 0u) {
        return vec4(pal(dir.y >= 0.0 ? 0x88u : 0x7Cu), 1.0);
    }
    // The FLIR camera's background: flat sky and ground.
    if ((u_flags & 4u) != 0u) {
        return vec4(pal(dir.y >= 0.0 ? 0x88u : 0x7Cu), 1.0);
    }
    vec3 bg;
    vec3 b = band_f(dir);
    if (modern) {
        uint k = uint(b.y);
        uint k1 = min(k + 1u, 15u);
        bg = mix(pal(uint(b.x) + k), pal(uint(b.x) + k1), b.z);
    } else {
        bg = pal(band(dir).x);
    }
    vec3 eye = eye_pos();
    float altitude = eye.y + g.city_origin.y;
    if (SAND && g.sky_fx.w != 0.0 && dir.y < 0.0 && altitude > 0.0) {
        bg = sand_dots(bg, eye.xz + dir.xz * (altitude / -dir.y), foot, gdx, gdy, modern);
    }
    if (DETAIL && dir.y < 0.0 && altitude > 0.0) {
        bg = ground_detail(bg, eye + dir * (altitude / -dir.y), foot, 0u);
    }
    bool ground_lit = false;
    uint flags = uint(g.ambient.w);
    if (LIT && flags != 0u && dir.y < 0.0 && altitude > 0.0) {
        vec3 ground = eye + dir * (-altitude / dir.y);
        bg = lit_surface(bg, ground, vec3(0.0, 1.0, 0.0), dir, flags, night_dark(), GLOSS_GROUND);
        ground_lit = true;
    }
    if (!ground_lit) {
        bg = night_background(bg, dir, b, modern);
    }
    if (g.sky_sun.w > 0.0 && dir.y > 0.0) {
        bg = night_sky(bg, normalize(dir), sky_px);
    }
    // The cirrus over the eye, behind all other clouds.
    if (modern && g.cirrus.x > 0.0 && dir.y > 0.0 && g.cirrus.y > eye.y) {
        vec3 nd = normalize(dir);
        float d = (g.cirrus.y - eye.y) / nd.y;
        float a = CIRRUS_ALPHA * cirrus_cover(eye + nd * d, nd, d);
        bg = mix(bg, max(bg, cirrus_colour(nd)), a);
    }
    // Stratus beyond its planes: its underside over the sky below it, its top over the
    // ground above it (how much of that it hides, and how far off).
    vec2 hidden = vec2(0.0);
    if (STRATUS && g.clouds.z != 0.0) {
        float eye_y = eye.y;
        vec3 nd = normalize(dir);
        float dd = -1.0;
        vec3 n = vec3(0.0, -1.0, 0.0);
        if (eye_y <= g.clouds.x && nd.y > 0.0) {
            dd = (g.clouds.x - eye_y) / nd.y;
        } else if (eye_y >= g.clouds.y && nd.y < 0.0) {
            dd = (eye_y - g.clouds.y) / -nd.y;
            n = vec3(0.0, 1.0, 0.0);
        } else if (eye_y > g.clouds.x && eye_y < g.clouds.y) {
            bg = mix(bg, pal(CLOUD_RAMP + 2u) * (1.0 - night_dark()), stratus_cover(eye));
        }
        // (Nearer than their edge the planes draw it.)
        if (dd * max(abs(nd.x), abs(nd.z)) > DECK_HALF) {
            vec4 sheet = deck_sheet(eye + nd * dd, n, dd, modern);
            bg = mix(bg, sheet.rgb * (1.0 - night_dark()), sheet.w);
            hidden = vec2(sheet.w * n.y, dd);
        }
    }
    // Lightning: the channel's light where the view ray meets cloud or ground, and the glow
    // of a strike over the sky in its direction.
    vec3 to_bolt = (g.bolt_a.xyz + g.bolt_b.xyz) * 0.5 - eye;
    float bolt_d = length(to_bolt);
    float along = min(bolt_d, 60000.0);
    float sheet = pow(max(dot(normalize(dir), to_bolt / max(bolt_d, 1.0)), 0.0), 6.0) * g.bolt_a.w * 0.25 * flash_scale();
    // The ground gradient lies at sea level; the sky is far.
    vec3 nd = normalize(dir);
    float haze_d = nd.y < 0.0 ? max(altitude, 0.0) / -nd.y : 1e9;
    if (nd.y < 0.0) {
        vec3 ground = eye + nd * haze_d;
        bg = mix(ground_mist(bg * cloud_shadow(ground), ground, haze_d), bg, max(hidden.x, 0.0));
        haze_d = hidden.x > 0.5 ? hidden.y : haze_d;
    }
    bg = storm_haze(bg, nd, haze_d);
    bg = flash(whiteout(bg, 1e4), eye + nd * along) + BOLT_COLOR * sheet;
    if (BURST && g.burst.w > 0.0) {
        float burst_d = length(g.burst.xyz - eye);
        float far = smoothstep(0.5, 2.0, burst_d / g.burst_colour.w);
        bg += burst_glow(eye + nd * burst_d) * flash_scale() * far;
    }
    return vec4(bg, 1.0);
#else
    uint hi = (v_word >> 8u) & 0xFFu;
    uint lo = v_word & 0xFFu;
#ifdef DOT
    lo = v_dot_colour & 0xFFu;
#endif
    if ((uint(g.light_info.w) & 4u) != 0u) {
        return vec4(pal(haze(lo, v_fog)), 1.0);
    }
    uvec2 px = uvec2(gl_FragCoord.xy);
    bool is_line = (u_flags & 2u) != 0u;
    vec3 rgb;
    if (is_line || hi == 0xFFu) {
        rgb = modern ? haze_smooth(lo, v_fog_f) : pal(haze(lo, v_fog));
#ifndef SOLID
    } else if (hi == 0xFBu) {
        discard;
    } else if (hi == 0xFCu) {
        if (((px.x + px.y) & 1u) == 1u) { discard; }
        rgb = pal(lo);
#endif
    } else if (hi == 0xFEu || hi == 0xFDu) {
        // On the hills: the gradient of the flat ground under the point.
        vec3 gdir = (v_warm & 8u) != 0u ? vec3(dir.x, -max(eye_pos().y + g.city_origin.y, 0.5), dir.z) : dir;
        if (modern) {
            vec3 b = band_f(gdir);
            uint k = uint(b.x) + uint(b.y);
            uint k1 = uint(b.x) + min(uint(b.y) + 1u, 15u);
            uint c0 = hi == 0xFEu ? (k & lo) : (k | lo);
            uint c1 = hi == 0xFEu ? (k1 & lo) : (k1 | lo);
            rgb = mix(pal(c0), pal(c1), b.z);
        } else {
            uint k = band(gdir).x;
            rgb = pal(hi == 0xFEu ? (k & lo) : (k | lo));
        }
    } else {
        rgb = modern ? (pal(lo) + pal(hi)) * 0.5 : pal(((px.x + px.y) & 1u) == 1u ? hi : lo);
    }
#ifdef LIVERY
    // The aircraft's paint in the place of its face's colour (palette.wgsl).
    if (v_livery.z > 0.0 && !flir_view()) {
        vec3 now = pal(0xE6u) + pal(0xEAu) + pal(0xEEu);
        vec3 day = g.recon_palette[0xE6u].rgb + g.recon_palette[0xEAu].rgb + g.recon_palette[0xEEu].rgb;
        vec3 tint = min(now / max(day, vec3(0.01)), vec3(1.5));
        float hazed = clamp(v_fog_f / float(max(lo & 15u, 1u)), 0.0, 1.0);
        vec3 paint = mix(livery_paint.rgb * v_livery.z * tint, rgb, hazed);
        rgb = mix(rgb, paint, livery_paint.a);
    }
#endif
    // The water's dots, the low-power stand-in for its reflections (`WATER`).
    if (WET && !WATER && (u_flags & FLAG_WATER) != 0u) {
        rgb = water_dots(rgb, v_world, face, foot, gdx, gdy, modern);
    }
    if (DETAIL && !is_line && (v_warm & 39u) == 0u && (u_flags & FLAG_WATER) == 0u
        && ((v_warm & 264u) != 0u || v_world.y + g.city_origin.y < 1.0)
        && abs(normalize(face).y) > 0.8) {
        rgb = ground_detail(rgb, v_world, foot, (v_warm >> 6u) & 3u);
    }
    if (!is_line && (v_warm & 8u) != 0u) {
        rgb = rgb * hill_shade(face, dir);
    }
    // A dark night blacks out the scenery; lights (lines and dots) show, aircraft barely.
    float dark = (is_line && (u_flags & 64u) == 0u) ? 0.0 : night_dark();
    if ((v_warm & 4u) != 0u) {
        dark = night_dark() * AIRCRAFT_NIGHT;
    } else if ((v_warm & 2u) != 0u) {
        dark *= AIRCRAFT_NIGHT;
    }
    uint flags = uint(g.ambient.w);
    if (LIT && !is_line && flags != 0u) {
        vec2 gloss = (v_warm & 2u) != 0u ? GLOSS_AIRCRAFT : GLOSS_OBJECT;
        rgb = lit(rgb, v_world, face, dir, flags, dark, gloss);
    } else {
        if ((modern || (v_warm & 8u) != 0u) && !is_line) {
            rgb = rgb * shade(face, dir);
        }
        rgb = rgb * (1.0 - dark);
    }
    if (GLASS && WALLS && !is_line && hi == 0xFFu && (lo == 0x90u || lo == 0x91u)) {
        rgb = glass_reflection(rgb, face, dir, dark);
    }
    if (WET && WATER && !is_line && (u_flags & FLAG_WATER) != 0u) {
        vec2 wave = (u_flags & FLAG_OCEAN) != 0u ? v_ocean.xy : v_world.xz;
        rgb = water_reflection(rgb, v_world, wave, dir, foot, min(length(gdx), length(gdy)), dark);
    }
#ifndef DOT
    if (CITY && WALLS && !is_line && (v_warm & 512u) != 0u && g.city.z > 0.0 && !recon_view()) {
        bool glass = hi == 0xFFu && (lo == 0x90u || lo == 0x91u);
        uint style = glass ? WIN_CURTAIN : (v_warm & 64u) != 0u ? WIN_HOUSE : WIN_FLATS;
        vec4 win = city_windows(v_world, face, world_dx, world_dy, (v_warm >> 16u) & 0x7FFu, style);
        // Blue panes mirroring the sky (palette.wgsl), the curtain walls' darker and greener.
        vec3 pane = (glass ? WIN_CURTAIN_PANE : WIN_PANE) * shade(face, dir) * (1.0 - dark);
        if (GLASS) {
            pane = glass_reflection(pane, face, dir, dark) * (glass ? WIN_CURTAIN_TINT : WIN_TINT);
        }
        rgb = mix(rgb, pane, win.a);
        rgb += win.rgb * win.a * g.city.x;
    }
#endif
    float dl = length(dir);
    if (!is_line) {
        rgb = ground_mist(rgb * cloud_shadow(v_world), v_world, dl);
    }
    float alpha = 1.0;
#ifdef DOT
    // A glowing lamp (palette.wgsl): its light through the storm haze and the whiteout, its
    // falloff as a negative alpha for `main` to scale it by.
    if (v_dot_uv.z < 0.0) {
        vec3 nd = dir / max(dl, 1e-3);
        vec3 c = glow_colour(v_dot_colour, rgb);
        vec3 seen = whiteout(storm_haze(c, nd, dl), dl) - whiteout(storm_haze(vec3(0.0), nd, dl), dl);
        float r2 = dot(v_dot_uv.xy, v_dot_uv.xy);
        return vec4(max(seen, vec3(0.0)), min(-exp(-GLOW_FALLOFF * r2) * -v_dot_uv.z, -1e-6));
    }
    if (v_dot_uv.z > 1.0) {
        float r = (length(v_dot_uv.xy) * v_dot_uv.z - 1.0) / (v_dot_uv.z - 1.0);
        float k = clamp(1.0 - r, 0.0, 1.0);
        alpha = r <= 0.0 ? 1.0 : 0.6 * k * k;
    }
#endif
    return vec4(flash(whiteout(storm_haze(rgb, dir / max(dl, 1e-3), dl), dl), v_world), alpha);
#endif
}

void main() {
    nvg_px = nvg_seen(gl_FragCoord.xy);
#ifdef LIVERY
    livery_paint = texture(u_livery, v_livery.xy);
#endif
    world_dx = dFdx(v_world);
    world_dy = dFdy(v_world);
    vec3 face = (v_warm & 16u) != 0u ? vec3(0.0, 1.0, 0.0) : cross(world_dx, world_dy);
    float sky_px = max(length(fwidth(normalize(v_world - eye_pos()))), 1e-5);
    float foot = length(abs(world_dx) + abs(world_dy));
    vec2 gdx = world_dx.xz;
    vec2 gdy = world_dy.xz;
    // The waves' mesh only over the open water and not where the finer level is (reaching one
    // of its cells into it: multisampling drops a fragment's samples by the pixel's centre);
    // the flat sea not under the mesh (palette.wgsl `fragment`).
    if (WET && (u_flags & FLAG_OCEAN) != 0u) {
        if (ocean_mask_at(v_ocean.xy).x < 0.5) {
            discard;
        }
        uint level = uint(v_ocean.z + 0.5);
        if (level > 0u) {
            float half_ = (OCEAN_HALF - 1.0) * OCEAN_CELL0 * exp2(float(level - 1u));
            if (all(lessThan(abs(v_ocean.xy - ocean_level_centre(level - 1u)), vec2(half_)))) {
                discard;
            }
        }
    } else if (WET && (u_flags & FLAG_WATER) != 0u && g.ocean.z > 0.5) {
        uint last = OCEAN_LEVELS - 1u;
        float half_ = (OCEAN_HALF - 0.5) * OCEAN_CELL0 * exp2(float(last));
        vec2 p = v_world.xz;
        if (all(lessThan(abs(p - ocean_level_centre(last)), vec2(half_))) && ocean_mask_at(p).x >= 0.5) {
            discard;
        }
    }
#ifdef BACKGROUND
    // The background sphere: the sea-level plane where the view ray meets it (the
    // desert's specks).
    vec3 ray = v_world - eye_pos();
    vec3 ground = eye_pos() + ray * ((eye_pos().y + g.city_origin.y) / max(-ray.y, 1e-4));
    foot = length(fwidth(ground));
    gdx = dFdx(ground.xz);
    gdy = dFdy(ground.xz);
#endif
    if ((uint(g.light_info.w) & 1u) != 0u) {
        o_colour = vec4(pal(v_word & 0xFFu), 1.0);
        return;
    }
    if (flir_view()) {
#ifdef BACKGROUND
        if ((u_flags & 4u) != 0u) {
            vec3 dir = v_world - eye_pos();
            o_colour = vec4(vec3(pow(dir.y < 0.0 ? 0.35 : 0.2, 2.2)), 1.0);
            return;
        }
#endif
        vec4 c = shade_fragment(face, sky_px, foot, gdx, gdy);
        o_colour = c.a < 0.0 ? vec4(flir(c.rgb) * -c.a, 0.0) : vec4(flir(c.rgb), c.a);
        return;
    }
    vec4 c = shade_fragment(face, sky_px, foot, gdx, gdy);
    // A glowing lamp: premultiplied by its falloff, alpha 0, added to what is behind it.
    if (c.a < 0.0) {
        o_colour = vec4(nvg(c.rgb) * -c.a, 0.0);
        return;
    }
    vec3 glare = sun_glare(v_world - eye_pos());
    o_colour = vec4(nvg(c.rgb + glare * c.a), c.a);
}
#endif
