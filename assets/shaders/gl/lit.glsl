// Lit and unlit textured surfaces for the OpenGL headset renderer (src/glvr): the cockpit
// (cockpit.wgsl's materials), the kneeboard and the other StandardMaterial meshes. Lit by the
// world's sun, moon and ambient light (palette.wgsl's `sky_light`, relative to flat ground),
// not Bevy's PBR. Compiled with VERTEX or FRAGMENT defined; both eyes in one pass.

layout(std140) uniform Globals {
    vec4 palette[256];
    vec4 sky_ring[4];
    vec4 ground_g[4];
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
    mat4 shadow_cascades[4];
    vec4 shadow_texel;
    vec4 shadow_light;
    vec4 storm_haze;
    vec4 burst;
    vec4 burst_colour;
    vec4 atmos;
    vec4 shadow_grid;
    vec4 shadow_far;
    vec4 sky_fx;
    vec4 retro;
    vec4 shadow_cells[144];
    vec4 shadow_clouds[112];
} g;

uniform mat4 u_view_proj[2];
uniform vec3 u_eye[2];
uniform mat4 u_model;
uniform mat3 u_normal;
uniform vec4 u_base;
uniform vec4 u_emissive;
// bit 0: base colour texture, 1: emissive texture, 2: unlit, 3: never darkened, 4: alpha mask,
// 9: the instrument atlas (its emissive texture the glow twin), 10: blended
uniform uint u_flags;
uniform float u_cutoff;
// x: darkness of a night without moonlight, y: night vision goggles (3: only inside their
// tube, `in_tube`), z: daylight 0..1 (cockpit3d/shading.rs `CockpitShading::night`)
uniform vec4 u_night;
// The night flood light (rgb) and the master caution (w) (`CockpitShading::flood`).
uniform vec4 u_flood;
// A self-lit screen's brightness, dimmed at night (`CockpitShading::glow`'s x), 1 for others.
uniform float u_gain;
uniform sampler2D u_base_tex;
uniform sampler2D u_emissive_tex;
// MIP_BIAS (defined by src/glvr/render.rs): the headset's mip level bias (camera.rs
// `VR_MIP_BIAS`, what Bevy's eye cameras sample with), so the screens stay sharp.

#ifdef VERTEX
#ifndef SINGLE
layout(num_views = 2) in;
#endif
layout(location = 0) in vec3 a_position;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec2 a_uv;
// The baked night light (cockpit3d/bake.rs, Mesh::ATTRIBUTE_UV_1; u_flags 128).
layout(location = 4) in vec2 a_bake;
out vec3 v_world;
out vec3 v_normal;
out vec2 v_uv;
out vec2 v_bake;

void main() {
    vec4 world = u_model * vec4(a_position, 1.0);
    v_world = world.xyz;
    v_normal = u_normal * a_normal;
    v_uv = a_uv;
    v_bake = a_bake;
    gl_Position = u_view_proj[VIEW] * world;
}
#endif

#ifdef FRAGMENT
in vec3 v_world;
in vec3 v_normal;
in vec2 v_uv;
in vec2 v_bake;
layout(location = 0) out vec4 o_colour;

// cockpit.wgsl `SPILL` and `FLOOD_ALBEDO`: the backlit instruments' glow against the flood
// lamps', the albedo the night lights see over the surface's own.
const float SPILL = 8.0;
const float FLOOD_ALBEDO = 0.012;

const vec3 MOON_TINT = vec3(0.75, 0.85, 1.0);
const float SKY_LIGHT_MAX = 2.0;

vec3 sun_moon(vec3 n) {
    return g.ambient.rgb + vec3(g.sun.w * max(dot(n, g.sun.xyz), 0.0))
        + MOON_TINT * g.moon.w * max(dot(n, g.moon.xyz), 0.0);
}

vec3 sky_light(vec3 n) {
    return min(sun_moon(n) / max(sun_moon(vec3(0.0, 1.0, 0.0)), vec3(1e-4)), vec3(SKY_LIGHT_MAX));
}

// A combat flash's light (palette.glsl `burst_glow`), brighter by night.
vec3 burst_glow(vec3 world) {
    float i = g.burst.w;
    if (i <= 0.0) { return vec3(0.0); }
    float d = length(world - g.burst.xyz);
    float reach = g.burst_colour.w;
    float core = d / (reach * 0.06);
    float halo = d / (reach * 0.3);
    return g.burst_colour.rgb * i * mix(1.0, 0.3, g.light_info.y) * (1.0 - smoothstep(0.3 * reach, reach, d)) * (1.6 / (1.0 + core * core) + 0.3 / (1.0 + halo * halo));
}

// Whether the goggles see this fragment (cockpit.wgsl `nvg_px`): with their tube (u_night.y 3)
// only inside it (set first thing in `main`).
bool nvg_px = false;
// How much of this fragment is the cockpit's own light (cockpit.wgsl `nvg_light`): through the
// tube the intensifier amplifies it to a glare (glvr/goggles.rs blooms what saturates).
float nvg_light = 0.0;
const float NVG_LIGHT_GAIN = 10.0;
// cockpit.wgsl `NVG_FLOOD`: the flood light's share under the goggles' tube.
const float NVG_FLOOD = 0.44;
// nvg_optics.rs `DEFOCUS` over `MAX_BLUR`: the share of the goggles' largest blur circle of
// something one metre off (it goes with 1 / distance).
const float NEAR_SHARE = 0.4545;

// Night vision goggles: cockpit.wgsl's `nvg`, the cockpit as the goggles show it.
vec3 nvg(vec3 rgb) {
    if (!nvg_px) { return rgb; }
    float lum = dot(rgb, vec3(0.2126, 0.7152, 0.0722));
    if (u_night.y > 2.5) { lum *= 1.0 + NVG_LIGHT_GAIN * nvg_light; }
    float gain = mix(14.0, 2.5, clamp(u_night.z, 0.0, 1.0));
    float v = smoothstep(0.12, 0.95, sqrt(1.0 - exp(-lum * gain)));
    uvec2 p = uvec2(gl_FragCoord.xy);
    uint h = p.x * 0x27d4eb2du ^ p.y * 0x165667b1u ^ uint(g.dots.y * 60.0) * 0x9e3779b9u;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    // Scintillation: the tube's grain, with the goggles effect strongest in the dark.
    float grain = u_night.y > 1.5 ? mix(0.16, 0.05, v) : 0.06;
    v = clamp(v + (float(h >> 8u) / 16777216.0 - 0.5) * grain, 0.0, 1.0);
    vec3 c = mix(vec3(0.0, 0.04, 0.01), vec3(0.3, 0.85, 0.2), v) + vec3(0.5, 0.15, 0.4) * v * v * v;
    return pow(min(c, vec3(1.0)), vec3(2.2));
}

void main() {
    nvg_px = u_night.y > 2.5 ? in_tube(gl_FragCoord.xy) : u_night.y != 0.0;
    vec4 base = u_base;
    if ((u_flags & 1u) != 0u) {
        base *= texture(u_base_tex, v_uv, MIP_BIAS);
    }
    if ((u_flags & 16u) != 0u && base.a < u_cutoff) {
        discard;
    }
    vec3 e = u_emissive.rgb;
    if ((u_flags & 2u) != 0u) {
        e *= texture(u_emissive_tex, v_uv, MIP_BIAS).rgb;
    }
    float dark = (u_flags & 8u) != 0u || nvg_px ? 0.0 : u_night.x;
    nvg_light = clamp(max(max(e.r, e.g), e.b) * 8.0, 0.0, 1.0);
    vec3 rgb;
    if ((u_flags & 4u) != 0u) {
        // Unlit: dark at night but where it glows (cockpit.wgsl).
        float glow = clamp(max(max(e.r, e.g), e.b) * 8.0, 0.0, 1.0);
        rgb = base.rgb * mix(1.0 - dark, 1.0, glow) * u_gain;
        // The instrument atlas (u_flags 512): where it glows, as bright as its glow twin.
        if ((u_flags & 512u) != 0u) {
            rgb = mix(base.rgb * (1.0 - dark), e, glow);
        }
    } else {
        vec3 n = v_normal;
        if (dot(n, n) < 1e-8) {
            n = cross(dFdx(v_world), dFdy(v_world));
        }
        n = normalize(n);
        if (!gl_FrontFacing) {
            n = -n;
        }
        rgb = base.rgb * sky_light(n) * (1.0 - dark) + e;
    }
    if ((u_flags & 8u) == 0u) {
        rgb += base.rgb * burst_glow(v_world);
        // The flood light and the master caution's amber pulse (cockpit.wgsl `flood_light`).
        float pulse = u_flood.w * max(sin(g.dots.y * 6.2831853 * 1.5), 0.0);
        // The baked night light (cockpit.wgsl `baked`): evenly without it.
        vec2 bake = (u_flags & 128u) != 0u ? v_bake : vec2(1.0, 0.0);
        // Through the goggles' tube the dim blue-green they tolerate (cockpit.wgsl).
        float k = u_night.y > 2.5 && nvg_px ? NVG_FLOOD : 1.0;
        rgb += (base.rgb + FLOOD_ALBEDO) * u_flood.rgb * k * (bake.x + SPILL * bake.y)
            + base.rgb * vec3(0.1, 0.05, 0.0) * pulse;
    }
    rgb = nvg(rgb);
    // A black and white picture (cockpit.wgsl's `sharp.y`).
    if ((u_flags & 32u) != 0u) {
        float grey = dot(rgb, vec3(0.2126, 0.7152, 0.0722));
        if ((u_flags & 64u) != 0u) {
            grey = pow(1.0 - pow(clamp(grey, 0.0, 1.0), 1.0 / 2.2), 2.2);
        }
        rgb = vec3(grey);
    }
    // VGA colours (palette.glsl `retro`).
    if (g.retro.x > 0.0) {
        uvec2 p = uvec2(gl_FragCoord.xy) & 3u;
        float m[16] = float[16](0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
        vec3 s = pow(max(rgb, vec3(0.0)), vec3(1.0 / 2.2));
        vec3 q = floor(s * 63.0 + (m[p.y * 4u + p.x] + 0.5) / 16.0) / 63.0;
        rgb = pow(min(q, vec3(1.0)), vec3(2.2));
    }
    // An opaque surface's alpha is 1 (the eyes' image's alpha must stay 1: the compositor shows
    // black through less; an alpha-masked legend's texture has its edges' in it). Through the
    // goggles' tube its nearness goes in the alpha (1 - the share of the largest blur circle):
    // the optics pass blurs by it and sets the alpha back to 1.
    bool opaque = (u_flags & 1024u) == 0u;
    float a = opaque ? 1.0 : base.a;
    if (u_tube.w > 0.0 && nvg_px && opaque) {
        float metres = length(v_world - u_eye[VIEW]) / max(u_tube_px.z, 1e-4);
        a = 1.0 - clamp(NEAR_SHARE / max(metres, 1e-3), 0.0, 1.0);
    }
    o_colour = vec4(rgb, a);
}
#endif
