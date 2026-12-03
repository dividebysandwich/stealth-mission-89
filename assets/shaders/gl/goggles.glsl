// The goggles' optics for the OpenGL headset renderer (src/glvr/goggles.rs; nvg_optics.wgsl's
// on the desktop): inside the tube (`in_tube`, render.rs `TUBE_GLSL`) what is near blurred
// (the objective is focused at infinity: the cockpit shader leaves each opaque pixel's
// nearness in its alpha, lit.glsl) and the saturated lights glaring; its rim and vignette.
// Both eyes in one pass each, over a copy of the tube's box of the eyes' images (`u_src`):
// BRIGHT (the saturated pixels, a quarter of the size; and how near the nearest is), BLUR
// (across with BLUR_X, then down: the halo, and the nearness spread round), COMPOSITE (back
// into the eyes' images, every alpha 1 again; the blur gathered only where something near is
// within reach).

#ifdef VERTEX
#ifndef SINGLE
layout(num_views = 2) in;
#endif

void main() {
    // One triangle over the viewport.
    vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
#endif

#ifdef FRAGMENT
layout(location = 0) out vec4 o_colour;

// The tube's box in the eyes' images (pixels: x, y, width, height).
uniform vec4 u_box;
// Glare from, full (linear luminance), the halo's strength, the clock (s).
uniform vec4 u_glare;
// Pixels per tangent unit, the largest blur circle's radius (pixels), the halo's sigma (small
// pixels), the image's pixels per small pixel.
uniform vec4 u_focus;
// The copy of the box (both eyes' layers), the halo picture.
uniform sampler2DArray u_src;
uniform sampler2DArray u_small;

const vec3 LUMA = vec3(0.2126, 0.7152, 0.0722);

float hash(uvec2 p, uint seed) {
    uint h = p.x * 0x27d4eb2du ^ p.y * 0x165667b1u ^ seed * 0x9e3779b9u;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = h ^ (h >> 13u);
    return float(h >> 8u) / 16777216.0;
}

#ifdef BRIGHT
// How much a small pixel's image pixels glare (inside the tube), and the nearest's nearness.
void main() {
    int n = int(u_focus.w);
    ivec2 base = ivec2(gl_FragCoord.xy) * n;
    ivec2 hi = ivec2(u_box.zw) - 1;
    float sum = 0.0;
    float near = 0.0;
    for (int y = 0; y < n; y++) {
        for (int x = 0; x < n; x++) {
            ivec2 q = min(base + ivec2(x, y), hi);
            if (tube_r2(u_box.xy + vec2(q) + 0.5) >= 1.0) { continue; }
            vec4 c = texelFetch(u_src, ivec3(q, int(VIEW)), 0);
            sum += smoothstep(u_glare.x, u_glare.y, dot(c.rgb, LUMA));
            near = max(near, 1.0 - c.a);
        }
    }
    o_colour = vec4(sum / float(n * n), near, 0.0, 1.0);
}
#endif

#ifdef BLUR
// A gaussian over 3 sigmas either side.
const int TAPS = 12;

void main() {
    vec2 size = vec2(textureSize(u_small, 0).xy);
    vec2 uv = gl_FragCoord.xy / size;
#ifdef BLUR_X
    vec2 dir = vec2(1.0 / size.x, 0.0);
#else
    vec2 dir = vec2(0.0, 1.0 / size.y);
#endif
    float step_ = u_focus.z * 3.0 / float(TAPS);
    vec2 sum = vec2(0.0);
    float total = 0.0;
    for (int k = -TAPS; k <= TAPS; k++) {
        float t = float(k) * 3.0 / float(TAPS);
        float w = exp(-0.5 * t * t);
        sum += w * textureLod(u_small, vec3(uv + dir * float(k) * step_, float(VIEW)), 0.0).rg;
        total += w;
    }
    o_colour = vec4(sum / total, 0.0, 1.0);
}
#endif

#ifdef COMPOSITE
// Samples gathered for the blur of what is near (fewer than on the desktop: the headset's
// pixels are many).
const int SAMPLES = 16;
const float GOLDEN = 2.39996323;
// nvg_optics.wgsl's halo colour, grain put back over the blur, vignette.
const vec3 HALO = vec3(0.25, 0.75, 0.12);
const float GRAIN = 0.18;
const float VIGNETTE = 0.3;
// The rim (goggles.rs `RIM`, as shares of the tube's radius): dark from its first to its
// second radius, clear again by its third; and its darkness.
const vec3 RIM = vec3(0.965, 0.995, 1.05);
const float RIM_DARK = 0.9;

vec4 at(ivec2 q) {
    return texelFetch(u_src, ivec3(clamp(q, ivec2(0), ivec2(u_box.zw) - 1), int(VIEW)), 0);
}

// The radius (pixels) of the blur circle of a pixel whose alpha is `a` (lit.glsl: 1 - its
// share of the largest).
float blur_circle(float a) {
    return max((1.0 - a) * u_focus.y - 0.5, 0.0);
}

// A point pulled inside the tube (the eyes' own night outside it is no part of its picture).
vec2 in_tube_px(vec2 p, vec2 centre) {
    for (int i = 0; i < 3 && tube_r2(p) > 0.94; i++) {
        p = mix(centre, p, 0.9);
    }
    return p;
}

void main() {
    vec2 frag = gl_FragCoord.xy;
    ivec2 q = ivec2(frag - u_box.xy);
    vec4 src = at(q);
    float r = sqrt(tube_r2(frag));
    // The rim's dark ring round the tube.
    float rim = 1.0 - RIM_DARK * smoothstep(RIM.x, RIM.y, r) * (1.0 - smoothstep(RIM.y, RIM.z, r));
    if (r >= 1.0) {
        o_colour = vec4(src.rgb * rim, 1.0);
        return;
    }
    vec3 c = src.rgb;
    vec2 uv = (vec2(q) + 0.5) / (vec2(textureSize(u_small, 0).xy) * u_focus.w);
    vec2 halo = textureLod(u_small, vec3(uv, float(VIEW)), 0.0).rg;
    // Gathered from round the pixel (nvg_optics.wgsl): a sample adds where its own blur circle
    // reaches this pixel; one farther off than this pixel at most with twice this pixel's. Not
    // where nothing near is within reach (the halo's spread nearness: the halo is wider).
    float own = blur_circle(src.a);
    float blurred = 0.0;
    if (own > 0.0 || halo.g > 2e-4) {
    float reach = u_focus.y;
    float turn = fract(52.9829189 * fract(dot(frag, vec2(0.06711056, 0.00583715)))) * 6.2831853;
    vec2 centre = u_box.xy + 0.5 * u_box.zw;
    float total = 1.0;
    for (int i = 0; i < SAMPLES; i++) {
        float d = reach * sqrt((float(i) + 0.5) / float(SAMPLES));
        float a = float(i) * GOLDEN + turn;
        vec2 p = in_tube_px(frag + vec2(cos(a), sin(a)) * d, centre);
        vec4 s = at(ivec2(p - u_box.xy));
        float circle = blur_circle(s.a);
        if (s.a > src.a) { circle = min(circle, own * 2.0); }
        float m = smoothstep(d - 1.0, d + 1.0, circle);
        c += mix(c / total, s.rgb, m);
        total += 1.0;
        blurred += m;
    }
    c /= total;
    blurred = clamp(blurred / float(SAMPLES) * 4.0, 0.0, 1.0);
    }
    float n = hash(uvec2(frag), uint(u_glare.w * 60.0) + 7u) - 0.5;
    c *= 1.0 + n * GRAIN * blurred;
    // The saturated lights' halo.
    float g = halo.r * u_glare.z;
    c += HALO * g + vec3(0.4, 0.3, 0.3) * g * g;
    c *= (1.0 - VIGNETTE * smoothstep(0.45, 1.0, r * r)) * rim;
    o_colour = vec4(min(c, vec3(1.0)), 1.0);
}
#endif
#endif
