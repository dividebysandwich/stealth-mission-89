// VGA colours for the OpenGL headset renderer (src/glvr/vga.rs; vga.wgsl's on the desktop): the
// eyes' images in the 256 colours a VGA card shows at a time. NEAREST draws the table of the
// nearest colour to each of the card's 64 x 64 x 64 (vga.wgsl), PICTURE both eyes' images
// through it, from a copy of them.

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

// The table's picture: 8 x 8 squares, one per step of blue, of 64 x 64 texels, red across and
// green up.
const uint STEPS = 64u;
const uint ACROSS = 8u;

#ifdef NEAREST
// The 256 colours in Oklab, and as linear RGB (vga.rs `uniform`).
layout(std140, binding = 2) uniform Colours {
    vec4 lab[256];
    vec4 rgb[256];
};

// How much a difference in hue counts against one in lightness (vga.wgsl).
const float HUE = 2.0;

vec3 linear(vec3 s) {
    return mix(pow((s + 0.055) / 1.055, vec3(2.4)), s / 12.92, lessThanEqual(s, vec3(0.04045)));
}

// Linear RGB to Oklab (vga.wgsl).
vec3 oklab(vec3 c) {
    vec3 lms = pow(vec3(
        dot(c, vec3(0.4122214708, 0.5363325363, 0.0514459929)),
        dot(c, vec3(0.2119034982, 0.6806995451, 0.1073969566)),
        dot(c, vec3(0.0883024619, 0.2817188376, 0.6299787005))
    ), vec3(1.0 / 3.0));
    return vec3(
        dot(lms, vec3(0.2104542553, 0.7936177850, -0.0040720468)),
        dot(lms, vec3(1.9779984951, -2.4285922050, 0.4505937099)),
        dot(lms, vec3(0.0259040371, 0.7827717662, -0.8086757660))
    );
}

void main() {
    uvec2 p = uvec2(gl_FragCoord.xy);
    uvec2 square = p / STEPS;
    uvec3 c = uvec3(p % STEPS, square.x + ACROSS * square.y);
    vec3 at = oklab(linear(vec3(c) / float(STEPS - 1u)));
    int best = 0;
    float least = 1.0e9;
    for (int i = 0; i < 256; i++) {
        vec3 d = (lab[i].xyz - at) * vec3(1.0, HUE, HUE);
        float d2 = dot(d, d);
        if (d2 < least) {
            least = d2;
            best = i;
        }
    }
    o_colour = rgb[best];
}
#endif

#ifdef PICTURE
// Under this alpha a pixel is the HUD's or a sign's and keeps its colours (vga.wgsl `OWN`;
// render.rs `own_colours`).
const float OWN = 0.87;
// The copy (both eyes' layers), the table.
uniform sampler2DArray u_picture;
uniform sampler2D u_table;

vec3 srgb(vec3 c) {
    return mix(1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, c * 12.92, lessThanEqual(c, vec3(0.0031308)));
}

void main() {
    vec4 c = texelFetch(u_picture, ivec3(ivec2(gl_FragCoord.xy), int(VIEW)), 0);
    if (c.a < OWN) {
        o_colour = vec4(c.rgb, 1.0);
        return;
    }
    uvec3 i = uvec3(round(srgb(clamp(c.rgb, 0.0, 1.0)) * float(STEPS - 1u)));
    uvec2 square = uvec2(i.b % ACROSS, i.b / ACROSS);
    o_colour = vec4(texelFetch(u_table, ivec2(i.rg + STEPS * square), 0).rgb, 1.0);
}
#endif
#endif
