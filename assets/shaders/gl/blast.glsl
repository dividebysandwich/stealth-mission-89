// The fire and smoke of explosions for the OpenGL headset renderer (src/glvr), as
// bevy_fast_clouds' blast.wgsl (its comments explain the look; change both): each blast's box
// marched into a reduced-resolution image of both eyes (premultiplied colour and coverage, and
// the view distance of what is seen, the nearest kept), composited as the clouds' (clouds.glsl,
// COMPOSITE: that distance as the depth, so nearer geometry hides them). The march isn't clipped
// by the scene's depth (it isn't drawn yet), only by the ground's height. Compiled with VERTEX or
// FRAGMENT; MARCH_STEPS, RES_SCALE, RELIEF, FINE as in the WGSL, LOBES and MAX_BLASTS.

struct Lobe {
    // Middle, radius.
    vec4 centre;
    vec4 turn;
    // Heat, seed.
    vec4 fire;
};

struct Blast {
    // The ground's height (w).
    vec4 box_min;
    // A seed (w).
    vec4 box_max;
    // The cloud's axis, the fireball's radius.
    vec4 centre;
    // Where it went off, its age.
    vec4 foot;
    // Lobes, how much is left.
    vec4 misc;
    // Radius, height of its top, density.
    vec4 stem;
    // Radius, crown's height, density.
    vec4 surge;
    Lobe lobes[LOBES];
};

// (`Blasts::packed`)
layout(std140) uniform Blasts {
    // Direction to the sun, haze distance.
    vec4 sun;
    // Resolution scale, height of the haze's top, the goggles over the whole view (1 + daylight).
    vec4 params;
    vec4 sun_color;
    vec4 haze;
    vec4 above;
    vec4 below;
    vec4 flash;
    vec4 fog;
    vec4 goggles;
    Blast blasts[MAX_BLASTS];
} u;

uniform mat4 u_view_proj[2];
uniform vec3 u_eye[2];
uniform vec3 u_forward[2];

#ifdef VERTEX
#ifndef SINGLE
layout(num_views = 2) in;
#endif
out vec3 v_world;
flat out uint v_blast;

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
    uint b = uint(gl_InstanceID);
    vec3 world = mix(u.blasts[b].box_min.xyz, u.blasts[b].box_max.xyz, CUBE_UNIT[gl_VertexID]);
    gl_Position = u_view_proj[VIEW] * vec4(world, 1.0);
    v_world = world;
    v_blast = b;
}
#endif

#ifdef FRAGMENT
in vec3 v_world;
flat in uint v_blast;
layout(location = 0) out vec4 o_colour;
// View distance of the blast seen (blended to the nearest).
layout(location = 1) out vec4 o_distance;

uniform vec2 u_viewport;
uniform float u_proj_y[2];
uniform sampler3D u_noise;

const float NONE = 65504.0;

// --- The look -------------------------------------------------------------------------------
// How far the billows stand out of a lobe (its radii; blast.rs `BILLOWS`), and lobes merge.
const float BILLOW = 0.95;
const float MERGE = 0.34;
// Extinction over the fireball's radius.
const float EXTINCTION = 46.0;
// Smoke's own colour, lit and in the shade; the dust's and the spray's.
const vec3 SMOKE = vec3(0.050, 0.041, 0.033);
const vec3 DUST = vec3(0.50, 0.40, 0.28);
const vec3 SPRAY = vec3(0.92, 0.95, 1.0);
// --------------------------------------------------------------------------------------------

float sat(float x) {
    return clamp(x, 0.0, 1.0);
}

float ign(vec2 p) {
    return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715))));
}

// p turned back by the quaternion q.
vec3 unturn(vec4 q, vec3 p) {
    vec3 t = 2.0 * cross(-q.xyz, p);
    return p + q.w * t + cross(-q.xyz, t);
}

// The lobes round a point: the two nearest, how much the second counts (0..0.5), the distance
// to their joined smooth surface (m, inside negative), the heat's glow there.
struct Near {
    float d;
    int i;
    int j;
    float w;
    float glow;
};

Near nearest_lobes(uint b, vec3 p) {
    Near n = Near(1e6, 0, 0, 0.0, 0.0);
    float second = 1e6;
    int count = int(u.blasts[b].misc.x);
    for (int k = 0; k < count; k++) {
        vec4 c = u.blasts[b].lobes[k].centre;
        vec3 o = p - c.xyz;
        float l2 = dot(o, o);
        float d = sqrt(l2) - c.w;
        n.glow += u.blasts[b].lobes[k].fire.x * c.w * c.w / (0.8 * c.w * c.w + l2);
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
    float k = MERGE * u.blasts[b].centre.w;
    float h = max(k - (second - n.d), 0.0) / k;
    n.w = 0.5 * h;
    n.d -= h * h * k * 0.25;
    return n;
}

// The noise at p in lobe k's turning frame: x how far its billows stand out (0..1), y the cracks
// between them, z a coarser mottling.
vec3 billows(uint b, int k, vec3 p, float pixel) {
    vec4 c = u.blasts[b].lobes[k].centre;
    vec4 fire = u.blasts[b].lobes[k].fire;
    float tile = 2.6 * c.w;
    vec3 q = unturn(u.blasts[b].lobes[k].turn, p - c.xyz) / tile + fire.y * vec3(3.1, 7.7, 5.3);
    float level = log2(max(pixel * float(textureSize(u_noise, 0).x) / tile, 1.0));
    vec4 n = textureLod(u_noise, q, level);
    vec3 bulge = vec3(n.g * 0.72 + n.b * 0.28, n.b, n.r);
#ifdef FINE
    vec4 m = textureLod(u_noise, q * 2.7 + 0.37, level + 1.43);
    bulge = vec3(n.g * 0.52 + n.b * 0.18 + m.g * 0.20 + m.b * 0.10, mix(n.b, m.g, 0.5), n.r);
#endif
    // Round heads with deep folds between them.
    bulge.x = smoothstep(0.24, 0.78, bulge.x);
    return bulge;
}

struct Smoke {
    // Distance to the billowing surface (m, inside negative).
    float d;
    vec3 n;
    float heat;
    float radius;
};

Smoke smoke_at(uint b, vec3 p, Near near, float pixel) {
    Smoke s;
    float ci = u.blasts[b].lobes[near.i].centre.w;
    s.n = billows(b, near.i, p, pixel);
    s.heat = u.blasts[b].lobes[near.i].fire.x;
    s.radius = ci;
    if (near.w > 0.02) {
        s.n = mix(s.n, billows(b, near.j, p, pixel), near.w);
        s.heat = mix(s.heat, u.blasts[b].lobes[near.j].fire.x, near.w);
        s.radius = mix(ci, u.blasts[b].lobes[near.j].centre.w, near.w);
    }
    // Thinning out it is eaten from its edges and its cracks.
    float gone = 1.0 - u.blasts[b].misc.y;
    s.d = near.d + s.radius * (BILLOW * (0.55 - 0.85 * s.n.x) + gone * (0.10 + 0.45 * (1.0 - s.n.z)));
    return s;
}

// The fire's colour by its temperature (1 white hot .. 0 out).
vec3 fire_colour(float t) {
    vec3 c = mix(vec3(0.0), vec3(0.42, 0.055, 0.004), smoothstep(0.02, 0.22, t));
    c = mix(c, vec3(1.0, 0.24, 0.018), smoothstep(0.18, 0.42, t));
    c = mix(c, vec3(1.25, 0.62, 0.085), smoothstep(0.42, 0.72, t));
    c = mix(c, vec3(1.35, 1.05, 0.46), smoothstep(0.72, 1.0, t));
    return mix(c, vec3(1.5, 1.42, 1.15), smoothstep(1.0, 1.3, t));
}

// The spray at p: density. A low disc running out over the water, its rim ragged, and round the
// blast a crown of jets.
float spray(uint b, vec3 p, float pixel) {
    vec4 foot = u.blasts[b].foot;
    vec4 surge = u.blasts[b].surge;
    vec2 o = p.xz - foot.xz;
    float a = length(o);
    float h = p.y - foot.y;
    if (a > 1.15 * surge.x || h > 1.7 * surge.y) { return 0.0; }
    vec2 dir = o / max(a, 1e-3);
    float x = a / surge.x;
    float seed = u.blasts[b].box_max.w;
    float tile = 0.34 * surge.x;
    float level = log2(max(pixel * float(textureSize(u_noise, 0).x) / tile, 1.0));
    vec4 grain = textureLod(u_noise,
        vec3(p.x, p.y * 0.8 - foot.w * 2.5, p.z) / tile + seed, level);
    // The crown: many jets thrown up and outwards, each as high as its own noise says, a
    // second row of low ones outside it.
    vec3 q = vec3(dir.x * 1.5, 0.05 * x - 0.02 * foot.w, dir.y * 1.5) + seed;
    vec4 jets = textureLod(u_noise, q, 1.0);
    float jet = smoothstep(0.30, 0.72, jets.g * 0.55 + jets.b * 0.45);
    float lean = x - 0.55 * h / surge.x;
    float k = (lean - 0.15) / 0.075;
    float k2 = (lean - 0.27) / 0.09;
    float crown = surge.y * (0.15 + 1.25 * jet * jet)
        * max(exp(-k * k), 0.42 * exp(-k2 * k2) * (0.4 + jets.a));
    // The disc: thin, driven outwards in streaks, its rim ragged and breaking up.
    vec4 streak = textureLod(u_noise,
        vec3(dir.x * 2.2, x * 0.55 - 0.05 * foot.w, dir.y * 2.2) + seed * 2.0, 1.0);
    float ragged = x + 0.16 * (0.6 - streak.g) + 0.10 * (0.55 - grain.b);
    float rim = 1.0 - smoothstep(0.90, 1.03, ragged);
    float disc = surge.x * (0.012 + 0.05 * grain.g * streak.g + 0.03 * smoothstep(0.75, 0.98, x)) * rim;
    bool jetted = crown > disc;
    float top = max(crown, disc);
    float soft = ((jetted) ? 0.35 * top + 0.02 * surge.y : 0.6 * top + 0.002 * surge.x);
    // Drops, not a wall: torn by the grain, the more the higher; the disc thins out in streaks.
    float torn = ((jetted) 
        ? sat(0.15 + 2.6 * (grain.b * 0.6 + grain.a * 0.4 - 0.34) - 0.25 * h / max(top, 1.0))
        : 0.25 + 0.95 * smoothstep(0.30, 0.62, streak.g * 0.55 + grain.b * 0.45));
    return sat((top - h) / soft) * torn * surge.z;
}

float stem_dust(uint b, vec3 p, float pixel) {
    vec4 stem = u.blasts[b].stem;
    vec4 foot = u.blasts[b].foot;
    float up = (p.y - foot.y) / max(stem.y - foot.y, 1.0);
    if (up > 1.0) { return 0.0; }
    vec2 axis = mix(foot.xz, u.blasts[b].centre.xz, up * up);
    // Flared at the ground, drawn in, wider into the cap.
    float r = stem.x * (0.75 + 1.5 * exp(-7.0 * up) + 0.7 * up * up);
    float d = length(p.xz - axis) / r;
    if (d > 1.6) { return 0.0; }
    vec4 n = textureLod(u_noise,
        vec3(p.x - axis.x, (p.y - foot.y) * 0.6 - foot.w * 5.0, p.z - axis.y) / (6.0 * stem.x) + u.blasts[b].box_max.w, 0.0);
    return sat((1.0 - d + 2.4 * (n.g - 0.60)) * 1.3) * stem.z * mix(0.7, 0.35, up);
}

float hg(float c, float g) {
    float g2 = g * g;
    return (1.0 - g2) / pow(max(1.0 + g2 - 2.0 * g * c, 1e-3), 1.5);
}

void main() {
    uint b = v_blast;
    vec3 cam = u_eye[VIEW];
    vec3 to = v_world - cam;
    vec3 rd = to / max(length(to), 1e-5);
    vec3 inv = 1.0 / rd;
    vec3 ta = (u.blasts[b].box_min.xyz - cam) * inv;
    vec3 tb = (u.blasts[b].box_max.xyz - cam) * inv;
    vec3 tmin = min(ta, tb);
    vec3 tmax = max(ta, tb);
    float t = max(max(max(tmin.x, tmin.y), tmin.z), 0.0);
    float t1 = min(min(tmax.x, tmax.y), tmax.z);
    if (t1 <= t) { discard; }

    float size = u.blasts[b].centre.w;
    float sigma = EXTINCTION / size;
    float pixel = 2.0 * float(RES_SCALE) / (u_proj_y[VIEW] * u_viewport.y);
    vec3 sun = u.sun.xyz;
    float cos_t = dot(rd, sun);
    float phase = 0.65 + 0.5 * hg(cos_t, 0.55);
    float jitter = ign(gl_FragCoord.xy);
    bool has_stem = u.blasts[b].stem.z > 0.0;
    bool has_spray = u.blasts[b].surge.z > 0.0;
    vec4 foot = u.blasts[b].foot;
    // (Thin old smoke has no crisp edges: longer steps.)
    float coarse = 1.0 + 1.4 * smoothstep(0.1, 0.7, 1.0 - u.blasts[b].misc.y);
    float least = coarse * max((t1 - t) / float(4 * MARCH_STEPS), max(1.9 * size / float(MARCH_STEPS), pixel * t));

    float trans = 1.0;
    vec3 light = vec3(0.0);
    // How hot what is seen is (for the goggles).
    float hot = 0.0;
    float t_sum = 0.0;
    t += jitter * least * 0.5;
    for (int s = 0; s < 2 * MARCH_STEPS; s++) {
        if (t >= t1 || trans < 0.02) { break; }
        vec3 p = cam + rd * t;
        float px = pixel * t;
        Near n = nearest_lobes(b, p);
        // The billows stand out of the smooth surface by a third of a lobe at most.
        float r_near = u.blasts[b].lobes[n.i].centre.w;
        float skip = n.d - 0.34 * r_near;
        if (has_stem) {
            vec2 axis = mix(foot.xz, u.blasts[b].centre.xz, 0.5);
            skip = min(skip, max(length(p.xz - axis) - 2.6 * u.blasts[b].stem.x
                - 0.5 * length(u.blasts[b].centre.xz - foot.xz), p.y - u.blasts[b].stem.y));
        }
        if (has_spray) {
            float x = length(p.xz - foot.xz);
            vec4 g = u.blasts[b].surge;
            float tall = ((x < 0.45 * g.x) ? 1.7 * g.y : 0.08 * g.x);
            skip = min(skip, max(x - 1.15 * g.x, p.y - foot.y - tall));
        }
        if (skip > least) {
            t += skip;
            continue;
        }
        float ds = least;
        float dens = 0.0;
        vec3 c = vec3(0.0);
        float heat = 0.0;
        // Fire's light round the hot lobes.
        vec3 glow = ((u.params.z > 0.0) ? vec3(0.25, 0.75, 0.16) : vec3(1.0, 0.36, 0.07))
            * min(n.glow, 1.6);
        if (n.d < 0.36 * r_near) {
            Smoke m = smoke_at(b, p, n, px);
            // Shorter steps close to the surface.
            if (m.d > 0.0) {
                ds = clamp(0.7 * m.d, 0.3 * least, least);
            } else {
                ds = 0.55 * least;
                // Crisp when young, then ever softer and thinner until it is a haze.
                float left = u.blasts[b].misc.y;
                float edge = mix(0.75, 0.10, left * left) * m.radius;
                float a = sat(-m.d / edge) * left * left * left;
                // Hottest inside and in the cracks, the crust cools first, in patches.
                float inside = sat(-m.d / (0.45 * m.radius));
                float hold = 0.62 * (m.n.x - 0.5) + 0.8 * (m.n.y - 0.5) + 0.8 * (m.n.z - 0.62) - 0.25 * inside;
                heat = m.heat * 1.12 - (1.0 - 0.45 * sat(m.heat - 0.6)) * max(hold + 0.14, -0.35);
                heat = ((m.heat <= 0.0) ? 0.0 : heat) * smoothstep(0.0, 0.12, m.heat);
                float burning = smoothstep(0.04, 0.24, heat);
                float tau = 2.6 * inside + 0.8 * (1.0 - m.n.x);
#ifdef RELIEF
                vec3 q = p + sun * 0.20 * m.radius;
                Near nq = nearest_lobes(b, q);
                tau += 2.6 * sat(-smoke_at(b, q, nq, px * 2.0).d / (0.22 * m.radius));
                Near far = nearest_lobes(b, p + sun * 0.9 * size);
                tau += 1.3 * sat(-far.d / (0.4 * size));
#else
                vec3 bulge = (p - u.blasts[b].lobes[n.i].centre.xyz) / r_near;
                tau += 1.6 * sat(0.6 - dot(bulge, sun));
#endif
                float open = sat(0.10 + 1.0 * m.n.x) * (1.0 - 0.6 * inside);
                float up = sat(0.5 + 0.5 * (p.y - u.blasts[b].centre.y) / size);
                vec3 lit = u.sun_color.rgb * 1.9 * phase * (exp(-tau) + 0.18 * exp(-0.3 * tau))
                    + mix(u.below.rgb, u.above.rgb, up) * (0.12 + 0.88 * open);
                // Older smoke is mixed with air and dust: lighter.
                vec3 albedo = SMOKE * (0.8 + 0.10 * min(foot.w, 14.0));
                vec3 smoke = albedo * lit + glow * 0.16 * open;
                c = mix(smoke, fire_colour(heat), burning) * a;
                dens = a;
                heat *= a;
            }
        }
        if (has_stem && p.y < u.blasts[b].stem.y) {
            float d = 0.35 * stem_dust(b, p, px);
            float side = 0.55 + 0.45 * dot(normalize(p.xz - foot.xz + vec2(1e-3)), sun.xz);
            vec3 lit = u.sun_color.rgb * 0.85 * phase * side + 0.45 * u.above.rgb;
            c += (DUST * lit + 0.12 * glow) * d;
            dens += d;
        }
        if (has_spray) {
            float d = 0.8 * spray(b, p, px);
            // White in the sun, orange round the fire.
            float h = sat((p.y - foot.y) / size);
            vec3 lit = u.sun_color.rgb * (0.42 + 0.25 * h + 0.45 * sat(1.4 * d)) * phase
                + (0.35 + 0.3 * h) * u.above.rgb;
            c += (SPRAY * min(lit, vec3(1.0)) * mix(0.82, 1.0, h) + 1.1 * glow * 0.75) * d;
            dens += d;
        }
        if (dens > 0.003) {
            float a = 1.0 - exp(-sigma * dens * ds);
            float w = trans * a;
            light += c / dens * w;
            hot += w * sat(heat / dens * 1.6);
            t_sum += t * w;
            trans *= 1.0 - a;
        }
        t += ds;
    }
    float alpha = 1.0 - trans;
    if (alpha <= 0.004) { discard; }
    vec3 rgb = light / alpha;
    float t_mean = t_sum / alpha;
    if (trans < 0.03) { alpha = 1.0; }
    // The goggles over the whole view: the smoke's colours come as they show it.
    if (u.params.z > 0.0) {
        float lum = dot(rgb, vec3(0.2126, 0.7152, 0.0722));
        float v = smoothstep(0.12, 0.95, sqrt(1.0 - exp(-lum * mix(14.0, 2.5, u.params.z - 1.0))));
        vec3 seen = mix(vec3(0.0, 0.04, 0.01), vec3(0.3, 0.85, 0.2), v) + vec3(0.5, 0.15, 0.4) * v * v * v;
        rgb = mix(rgb, seen * seen, sat(6.0 * hot / alpha));
    }
    // Hot past white keeps its hue.
    float peak = max(rgb.r, max(rgb.g, rgb.b));
    rgb = ((peak > 1.0) ? mix(rgb / peak, min(rgb, vec3(1.0)), 0.6) : rgb);
    rgb += u.flash.rgb * 0.4;
    float haze = u.sun.w;
    if (haze > 0.0) {
        float low = sat((u.params.y - min(cam.y, foot.y)) / max(abs(cam.y - foot.y), 1.0));
        rgb = mix(rgb, u.haze.rgb, sat(t_mean / 1.5 * mix(1.0 / max(haze, 80000.0), 1.0 / haze, low)));
    }
    rgb = mix(rgb, u.fog.rgb, u.fog.a);
    // What lies nearer than the blast seen hides it.
    o_distance = vec4(min(max(t_mean, 5.0) * max(dot(rd, u_forward[VIEW]), 1e-4), NONE));
    o_colour = vec4(rgb * alpha, alpha);
}
#endif
