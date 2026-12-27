// What the cockpit hides of the clouds (src/glvr/cloud_cover.rs), at the resolution they are
// marched at. MASK: the cockpit's opaque parts drawn as 1, multisampled: a pixel is 1 only where
// they cover all of it. Without: the march's depth set to the nearest where the mask is 1 for
// MARGIN pixels all round, so nothing of a cloud is drawn there. Compiled with VERTEX or FRAGMENT.

#ifdef MASK
uniform mat4 u_view_proj[2];
uniform mat4 u_model;

#ifdef VERTEX
#ifndef SINGLE
layout(num_views = 2) in;
#endif
layout(location = 0) in vec3 a_position;
out float v_distance;

void main() {
    gl_Position = u_view_proj[VIEW] * (u_model * vec4(a_position, 1.0));
    v_distance = gl_Position.w;
}
#endif

#ifdef FRAGMENT
in float v_distance;
layout(location = 0) out vec4 o_colour;

// Only what is close (view units) hides clouds: they may stand before anything farther.
const float REACH = 6.0;

void main() {
    if (v_distance > REACH) { discard; }
    o_colour = vec4(1.0);
}
#endif
#else

#ifdef VERTEX
#ifndef SINGLE
layout(num_views = 2) in;
#endif
out vec2 v_uv;

void main() {
    vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    v_uv = p;
    // The nearest depth (reversed).
    gl_Position = vec4(p * 2.0 - 1.0, 1.0, 1.0);
}
#endif

#ifdef FRAGMENT
in vec2 v_uv;
layout(location = 0) out vec4 o_colour;
layout(location = 1) out vec4 o_distance;
uniform sampler2DArray u_mask;
// Test aid: mark what is left out in magenta, just behind the cockpit; none may be seen.
uniform float u_check;

// The composite reads the clouds up to 1.6 pixels off a view pixel (its own pixel and its
// neighbours, spread by the smoothing); one more for the foveated passes' larger blocks. Linear
// reads between two pixels each: -3 .. 3.
const float MARGIN[4] = float[4](-2.5, -0.5, 0.5, 2.5);

void main() {
    vec2 texel = 1.0 / vec2(textureSize(u_mask, 0).xy);
    float least = 1.0;
    for (int y = 0; y < 4; y++) {
        for (int x = 0; x < 4; x++) {
            vec2 at = v_uv + vec2(MARGIN[x], MARGIN[y]) * texel;
            least = min(least, textureLod(u_mask, vec3(at, float(VIEW)), 0.0).r);
        }
        if (least < 0.998) { discard; }
    }
    o_colour = vec4(1.0, 0.0, 1.0, 1.0) * u_check;
    o_distance = vec4(u_check > 0.0 ? 10.0 : 65504.0);
}
#endif
#endif
