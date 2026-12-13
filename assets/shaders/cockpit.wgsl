// Cockpit materials (cockpit3d/shading.rs): Bevy's forward StandardMaterial fragment shader in
// three variants. COCKPIT_UNLIT leaves out the PBR lighting; COCKPIT_SIMPLE_LIT (lit materials
// without local lights) does only what is active then: the directional lights (with their
// shadow maps with COCKPIT_SHADOWS), the ambient light and emissive, with Bevy's own BRDF;
// COCKPIT_FULL is Bevy's full lighting (point lights, shadows).

#import bevy_pbr::{
    mesh_view_bindings::{globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
}
#ifdef COCKPIT_UNLIT
#import bevy_pbr::pbr_bindings
#endif
#ifdef COCKPIT_SIMPLE_LIT
#import bevy_pbr::{
    pbr_types::PbrInput,
    pbr_functions::{calculate_diffuse_color, calculate_F0, calculate_F0_dielectric},
    lighting,
    lighting::LAYER_BASE,
    ambient,
    mesh_view_bindings as view_bindings,
}
#endif
#ifdef COCKPIT_GLASS
#ifndef COCKPIT_SIMPLE_LIT
#import bevy_pbr::mesh_view_bindings as view_bindings
#endif
#endif
#ifdef COCKPIT_SHADOWS
#import bevy_pbr::shadows
#import bevy_pbr::mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT
#import bevy_pbr::mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT
#endif
#ifdef COCKPIT_FULL
#import bevy_pbr::{
    pbr_functions::{apply_pbr_lighting, calculate_diffuse_color, calculate_F0},
    pbr_types::{PbrInput, STANDARD_MATERIAL_FLAGS_UNLIT_BIT},
}
#endif
#ifndef COCKPIT_UNLIT
#import bevy_pbr::{
    lighting::{EnvBRDFApprox, F_AB},
    mesh_view_bindings::lights as view_lights,
}
#endif

// x: darkness of a night without moonlight 0..1, y: night vision goggles (3: only inside their
// tube, `nvg_seen`), z: daylight 0..1, w: classic shaders (shading.rs `CockpitShading::night`).
@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> night: vec4<f32>;
// Night lighting (shading.rs `CockpitShading::flood`): the flood light's colour (rgb) and the
// master caution (w = 1).
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var<uniform> flood: vec4<f32>;

// Retro output (shading.rs `CockpitShading::retro`; palette.wgsl `retro`).
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var<uniform> retro_mode: vec4<f32>;
// Pixelize (shading.rs `CockpitShading::sharp`): x = 1 leaves the surface out of the pixelized
// picture, by drawing it with an alpha of 0 (pixelize.wgsl keeps those pixels as they are).
@group(#{MATERIAL_BIND_GROUP}) @binding(103) var<uniform> sharp: vec4<f32>;
const SCANLINE: f32 = 0.6;
// The ambient light from the sky above and the ground below (shading.rs `CockpitShading::sky`),
// factors of Bevy's ambient light: sky (rgb, w = 1: on), ground (rgb).
@group(#{MATERIAL_BIND_GROUP}) @binding(105) var<uniform> sky: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(106) var<uniform> ground: vec4<f32>;
// x: a self-lit screen's brightness, dimmed at night (shading.rs `CockpitShading::glow`; 0
// reads as 1); z: 1 the instrument atlas, its emissive texture the glow twin (dimmed lamps).
@group(#{MATERIAL_BIND_GROUP}) @binding(104) var<uniform> glow: vec4<f32>;

fn retro(rgb: vec3<f32>, frag: vec2<f32>) -> vec3<f32> {
    var c = rgb;
    if (retro_mode.x > 0.0) {
        var m = array<f32, 16>(0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
        let p = vec2<u32>(frag) & vec2<u32>(3u);
        let s = pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
        let q = floor(s * 63.0 + (m[p.y * 4u + p.x] + 0.5) / 16.0) / 63.0;
        c = pow(min(q, vec3<f32>(1.0)), vec3<f32>(2.2));
    }
    if (retro_mode.y > 0.0) {
        let period = max(floor(view.viewport.w / 300.0), 2.0);
        c *= select(1.0, SCANLINE, fract(frag.y / period) >= 0.5);
    }
    return c;
}

// Whether the goggles see pixel `frag` (palette.wgsl `nvg_seen`): with their tube (night.y 3)
// only inside its circle (goggles.rs `TUBE_Y`, `TUBE_R`), the eye's own night round it.
fn nvg_seen(frag: vec2<f32>) -> bool {
    if (night.y < 2.5) { return night.y != 0.0; }
    let vp = view.viewport;
    let d = (frag - vp.xy - vec2<f32>(0.5 * vp.z, 0.35 * vp.w)) / (0.35 * vp.w);
    return dot(d, d) < 1.0;
}

// `nvg_seen` for this fragment (set first thing in `fragment`).
var<private> nvg_px: bool = false;

// How much of this fragment is the cockpit's own light (its emissive: screens, lit legends,
// lamps; set in `fragment`): through the goggles' tube the intensifier amplifies it to a glare
// (nvg_optics.rs blooms what saturates).
var<private> nvg_light: f32 = 0.0;
const NVG_LIGHT_GAIN: f32 = 10.0;

// The night's darkness (`night.x`), lifted where the goggles see.
fn night_dark() -> f32 {
    return select(night.x, 0.0, nvg_px);
}

// The flood light's share under the goggles' tube (cockpit3d `FLOOD_NVG` against `FLOOD_RED`).
const NVG_FLOOD: f32 = 0.44;

const CAUTION: vec3<f32> = vec3<f32>(0.1, 0.05, 0.0);
// The share of the baked lamps' light kept with local lights (their point lights light it).
const FULL_LAMPS: f32 = 0.35;
// The backlit instruments' glow on the panel round them, against the flood lamps'.
const SPILL: f32 = 8.0;
// Albedo the night lights see over the surface's own (linear): even black paint reflects some
// of them (the panels' palette colours go near black at night).
const FLOOD_ALBEDO: f32 = 0.012;

// The baked night light (bake.rs): x the flood lamps', y the backlit instruments' spill. A mesh
// without it (a moving part) is lit evenly by the flood.
fn baked(in: VertexOutput) -> vec2<f32> {
#ifdef VERTEX_UVS_B
    return in.uv_b;
#else
    return vec2<f32>(1.0, 0.0);
#endif
}

// The baked sky occlusion (occlusion.rs): how much of the sky the cockpit's parts leave this
// vertex against the cockpit's mean, in the vertex colour's alpha (white); 1 without it.
fn sky_visibility(in: VertexOutput) -> f32 {
#ifdef VERTEX_COLORS
    return in.color.a;
#else
    return 1.0;
#endif
}

// The flood light and the master caution's amber pulse on a surface of colour `base`.
fn flood_light(base: vec3<f32>, bake: vec2<f32>) -> vec3<f32> {
    let pulse = flood.w * max(sin(globals.time * 6.2831853 * 1.5), 0.0);
#ifdef COCKPIT_FULL
    let lamps = bake.x * FULL_LAMPS;
#else
    let lamps = bake.x;
#endif
    let albedo = base + FLOOD_ALBEDO;
    // Through the goggles' tube the flood light is the dim blue-green they tolerate (as bright
    // to them as `NVG_FLOOD` of the red or green one).
    let k = select(1.0, NVG_FLOOD, night.y > 2.5 && nvg_px);
    return albedo * flood.rgb * k * (lamps + SPILL * bake.y) + base * CAUTION * pulse;
}

#ifdef COCKPIT_SHADOWS
// One shadow map sample, like the world's (palette.wgsl `sun_shadow`): classic shaders hard
// edged (the nearest texel), modern (`hard` false, VR) the hardware's 2x2 comparison filter.
fn one_shadow(i: u32, world: vec4<f32>, n: vec3<f32>, view_z: f32, hard: bool) -> f32 {
    let light = &view_bindings::lights.directional_lights[i];
    let ci = shadows::get_cascade_index(i, view_z);
    if (ci >= (*light).num_cascades) {
        return 1.0;
    }
    let cascade = &(*light).cascades[ci];
    let p = world.xyz + (*light).shadow_normal_bias * (*cascade).texel_size * n
        + (*light).shadow_depth_bias * (*light).direction_to_light;
    let l = shadows::world_to_directional_light_local(i, ci, vec4<f32>(p, 1.0));
    if (l.w == 0.0) {
        return 1.0;
    }
#ifdef NO_ARRAY_TEXTURES_SUPPORT
    // WebGL2 (GLSL can't load from a depth texture): the hardware's 2x2 comparison filter.
    return textureSampleCompareLevel(view_bindings::directional_shadow_textures, view_bindings::directional_shadow_textures_comparison_sampler, l.xy, l.z);
#else
    let layer = i32((*light).depth_texture_base_index + ci);
    if (!hard) {
        return textureSampleCompareLevel(view_bindings::directional_shadow_textures, view_bindings::directional_shadow_textures_comparison_sampler, l.xy, layer, l.z);
    }
    let size = vec2<f32>(textureDimensions(view_bindings::directional_shadow_textures));
    let d = textureLoad(view_bindings::directional_shadow_textures, vec2<i32>(l.xy * size), layer, 0);
    return select(0.0, 1.0, l.z >= d);
#endif
}
#endif

#ifndef COCKPIT_UNLIT
// Bevy's ambient light (bevy_pbr::ambient::ambient_light) from the sky above and the ground
// below: the sky's colour on what faces up, the ground's on what faces down (world normal).
fn hemi_ambient(N: vec3<f32>, V: vec3<f32>, NdotV: f32, diffuse_color: vec3<f32>, F0: vec3<f32>, perceptual_roughness: f32, occlusion: vec3<f32>) -> vec3<f32> {
    let a = view_lights.ambient_color.rgb;
    let R = reflect(-V, N);
    let diffuse = mix(ground.rgb, sky.rgb, N.y * 0.5 + 0.5) * a;
    let specular = mix(ground.rgb, sky.rgb, R.y * 0.5 + 0.5) * a;
    let diffuse_ambient = EnvBRDFApprox(diffuse_color, F_AB(1.0, NdotV));
    let specular_ambient = EnvBRDFApprox(F0, F_AB(perceptual_roughness, NdotV));
    let specular_occlusion = saturate(dot(F0, vec3(50.0 * 0.33)));
    return (diffuse_ambient * diffuse + specular_ambient * specular_occlusion * specular) * occlusion;
}
#endif

// The sky's light seen along `towards`: Bevy's ambient light `even`, from the sky above and
// the ground below with the cockpit's sky light on. (No identifier may be named like an
// imported module, `ambient`, even in a part left out: naga_oil then never builds the shader,
// and says nothing.)
fn sky_seen(even: vec3<f32>, towards: vec3<f32>) -> vec3<f32> {
    if (sky.w > 0.5) {
        return even * mix(ground.rgb, sky.rgb, towards.y * 0.5 + 0.5);
    }
    return even;
}

#ifdef COCKPIT_GLASS
// The light a screen's or an instrument's glass sends back (shading.rs `GlassKind`, glow.y):
// the sun and the sky scattered over the picture (its contrast washed out: a flat panel's
// little, a tube's more, an instrument's cover glass hardly), the sky mirrored more at a
// glancing angle, and the sun's glint where it is not in the shade.
const GLASS_HAZE = array<f32, 4>(0.0, 0.008, 0.015, 0.0);
// The glass's reflectance face on: a flat panel's anti-reflection coated, a tube's face plate
// less so, an instrument's anti-glare cover glass.
const GLASS_F0 = array<f32, 4>(0.0, 0.006, 0.015, 0.02);
const GLASS_ROUGHNESS: f32 = 0.15;
fn glass(world: vec4<f32>, world_normal: vec3<f32>, is_front: bool, frag: vec4<f32>) -> vec3<f32> {
    var haze_of = GLASS_HAZE;
    var f0_of = GLASS_F0;
    let kind = clamp(u32(glow.y + 0.5), 0u, 3u);
    let haze = haze_of[kind];
    let f0 = f0_of[kind];
    var N = normalize(world_normal);
    if (!is_front) {
        N = -N;
    }
    let V = normalize(view.world_position.xyz - world.xyz);
    let NdotV = max(dot(N, V), 0.0001);
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - NdotV, 5.0);
    let a = GLASS_ROUGHNESS * GLASS_ROUGHNESS;
    let a2 = a * a;
    var direct = vec3<f32>(0.0);
    var glint = vec3<f32>(0.0);
    let lights = &view_bindings::lights;
    for (var i = 0u; i < (*lights).n_directional_lights; i++) {
        let light = &(*lights).directional_lights[i];
        let L = (*light).direction_to_light;
        let NdotL = dot(N, L);
        if (NdotL <= 0.0) {
            continue;
        }
        var shadow = 1.0;
        if (((*light).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u) {
            let view_z = (view_bindings::view.view_from_world * world).z;
#ifdef COCKPIT_ONE_SAMPLE
            shadow = one_shadow(i, world, N, view_z, night.w != 0.0);
#else
            if (night.w != 0.0) {
                shadow = one_shadow(i, world, N, view_z, true);
            } else {
                shadow = shadows::fetch_directional_shadow(i, world, N, view_z, frag.xy);
            }
#endif
        }
        let E = (*light).color.rgb * NdotL * shadow;
        direct += E;
        // GGX with the visibility term's 1 / (4 NdotL NdotV).
        let H = normalize(L + V);
        let NdotH = max(dot(N, H), 0.0);
        let d = NdotH * NdotH * (a2 - 1.0) + 1.0;
        let D = a2 / (3.14159265 * d * d);
        glint += E * D * fresnel / (4.0 * NdotL * NdotV);
    }
    let even = (*lights).ambient_color.rgb;
    let scattered = haze * (direct / 3.14159265 + sky_seen(even, N));
    let mirrored = fresnel * sky_seen(even, reflect(-V, N));
    return view.exposure * (scattered + mirrored + glint) * (1.0 - night_dark());
}
#endif

#ifdef COCKPIT_SIMPLE_LIT
// apply_pbr_lighting (bevy_pbr/src/render/pbr_functions.wgsl) for directional lights without
// shadows and the ambient light.
fn simple_lighting(in: PbrInput) -> vec4<f32> {
    let base = in.material.base_color;
    let metallic = in.material.metallic;
    let perceptual_roughness = in.material.perceptual_roughness;
    let NdotV = max(dot(in.N, in.V), 0.0001);
    let diffuse_color = calculate_diffuse_color(base.rgb, metallic, in.material.specular_transmission, in.material.diffuse_transmission);
    let F0 = calculate_F0(base.rgb, metallic, in.material.reflectance);

    var input: lighting::LightingInput;
    input.layers[LAYER_BASE].NdotV = NdotV;
    input.layers[LAYER_BASE].N = in.N;
    input.layers[LAYER_BASE].R = reflect(-in.V, in.N);
    input.layers[LAYER_BASE].perceptual_roughness = perceptual_roughness;
    input.layers[LAYER_BASE].roughness = lighting::perceptualRoughnessToRoughness(perceptual_roughness);
    input.P = in.world_position.xyz;
    input.V = in.V;
    input.diffuse_color = diffuse_color;
    input.metallic = metallic;
    input.F0_dielectric = calculate_F0_dielectric(in.material.reflectance);
    input.F0_metallic = base.rgb;
    input.F_ab = lighting::F_AB(perceptual_roughness, NdotV);

    var direct = vec3<f32>(0.0);
    for (var i = 0u; i < view_bindings::lights.n_directional_lights; i++) {
        var shadow = 1.0;
#ifdef COCKPIT_SHADOWS
        if ((in.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u
                && (view_bindings::lights.directional_lights[i].flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u
                && dot(in.N, view_bindings::lights.directional_lights[i].direction_to_light) > 0.0) {
            let view_z = (view_bindings::view.view_from_world * in.world_position).z;
#ifdef COCKPIT_ONE_SAMPLE
            shadow = one_shadow(i, in.world_position, in.world_normal, view_z, night.w != 0.0);
#else
            if (night.w != 0.0) {
                shadow = one_shadow(i, in.world_position, in.world_normal, view_z, true);
            } else {
                shadow = shadows::fetch_directional_shadow(i, in.world_position, in.world_normal, view_z, in.frag_coord.xy);
            }
#endif
        }
#endif
        direct += lighting::directional_light(i, &input, true) * shadow;
    }
    var indirect: vec3<f32>;
    if (sky.w > 0.5) {
        indirect = hemi_ambient(in.N, in.V, NdotV, diffuse_color, F0, perceptual_roughness, in.diffuse_occlusion);
    } else {
        indirect = ambient::ambient_light(in.world_position, in.N, in.V, NdotV, diffuse_color, F0, perceptual_roughness, in.diffuse_occlusion);
    }
    let emissive = in.material.emissive;
    let emissive_light = emissive.rgb * base.a * mix(1.0, view_bindings::view.exposure, emissive.a);
    return vec4<f32>(view_bindings::view.exposure * (direct + indirect) * (1.0 - night_dark()) + emissive_light, base.a);
}
#endif

// Night vision goggles: `nvg` in palette.wgsl, the cockpit as the goggles show it.
fn nvg(rgb: vec3<f32>, frag: vec4<f32>) -> vec3<f32> {
    if (!nvg_px) { return rgb; }
    var lum = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    if (night.y > 2.5) { lum *= 1.0 + NVG_LIGHT_GAIN * nvg_light; }
    let gain = mix(14.0, 2.5, clamp(night.z, 0.0, 1.0));
    var v = sqrt(1.0 - exp(-lum * gain));
    v = smoothstep(0.12, 0.95, v);
    let p = vec2<u32>(frag.xy);
    var h = p.x * 0x27d4eb2du ^ p.y * 0x165667b1u ^ u32(globals.time * 60.0) * 0x9e3779b9u;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    // Scintillation: the tube's grain, with the goggles effect strongest in the dark.
    let grain = select(0.06, mix(0.16, 0.05, v), night.y > 1.5);
    v = clamp(v + (f32(h >> 8u) / 16777216.0 - 0.5) * grain, 0.0, 1.0);
    let c = mix(vec3<f32>(0.0, 0.04, 0.01), vec3<f32>(0.3, 0.85, 0.2), v) + vec3<f32>(0.5, 0.15, 0.4) * v * v * v;
    return pow(min(c, vec3<f32>(1.0)), vec3<f32>(2.2));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    // The sky occlusion dims the ambient light (not the sun's or the lamps').
    pbr_input.diffuse_occlusion *= sky_visibility(in);
    pbr_input.material.base_color = alpha_discard(pbr_input.material, pbr_input.material.base_color);
    var out: FragmentOutput;
    nvg_px = nvg_seen(in.position.xy);
    // A dark night: unlit surfaces go dark but where they glow (lamps, screens, labels); lit
    // ones lose the sun and the ambient light but keep the cockpit lamps' light.
    let dark = night_dark();
#ifdef COCKPIT_UNLIT
    out.color = pbr_input.material.base_color;
    // Bevy leaves the emissive texture out of unlit materials.
    var e = pbr_bindings::material.emissive.rgb;
#ifdef VERTEX_UVS_A
    e *= textureSample(pbr_bindings::emissive_texture, pbr_bindings::emissive_sampler, in.uv).rgb;
#endif
    let glows = clamp(max(max(e.r, e.g), e.b) * 8.0, 0.0, 1.0);
    nvg_light = glows;
    let gain = select(1.0, glow.x, glow.x > 0.0);
    var rgb = out.color.rgb * mix(1.0 - dark, 1.0, glows);
    if (glow.z > 0.5) {
        // The instrument atlas: where it glows, as bright as its glow twin (the lamps dimmed at
        // night).
        rgb = mix(out.color.rgb * (1.0 - dark), e, glows);
    }
    out.color = vec4<f32>(rgb * gain, out.color.a);
#endif
#ifdef COCKPIT_SIMPLE_LIT
    out.color = simple_lighting(pbr_input);
#endif
#ifdef COCKPIT_FULL
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        pbr_input.diffuse_occlusion *= 1.0 - dark;
        pbr_input.specular_occlusion *= 1.0 - dark;
        // The sky's and the ground's light instead of Bevy's even ambient light (its occlusion
        // left out of Bevy's lighting, which only uses it for the ambient light).
        let occlusion = pbr_input.diffuse_occlusion;
        if (sky.w > 0.5) {
            pbr_input.diffuse_occlusion = vec3<f32>(0.0);
        }
        out.color = apply_pbr_lighting(pbr_input);
        if (sky.w > 0.5) {
            let m = pbr_input.material;
            let NdotV = max(dot(pbr_input.N, pbr_input.V), 0.0001);
            let diffuse_color = calculate_diffuse_color(m.base_color.rgb, m.metallic, m.specular_transmission, m.diffuse_transmission);
            let F0 = calculate_F0(m.base_color.rgb, m.metallic, m.reflectance);
            let hemi = hemi_ambient(pbr_input.N, pbr_input.V, NdotV, diffuse_color, F0, m.perceptual_roughness, occlusion);
            out.color = vec4<f32>(out.color.rgb + view.exposure * hemi, out.color.a);
        }
    } else {
        out.color = pbr_input.material.base_color;
    }
#endif
#ifdef COCKPIT_GLASS
    if (glow.y > 0.5) {
        out.color = vec4<f32>(out.color.rgb + glass(in.world_position, in.world_normal, is_front, in.position), out.color.a);
    }
#endif
    out.color = vec4<f32>(out.color.rgb + flood_light(pbr_input.material.base_color.rgb, baked(in)), out.color.a);
#ifndef COCKPIT_UNLIT
    let em = pbr_input.material.emissive.rgb;
    nvg_light = clamp(max(max(em.r, em.g), em.b) * 8.0, 0.0, 1.0);
#endif
    out.color = vec4<f32>(nvg(out.color.rgb, in.position), out.color.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    // A black and white picture (shading.rs `CockpitShading::mono`).
    if (sharp.y > 0.0) {
        var grey = dot(out.color.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        // Black hot: inverted as seen (not in linear light).
        if (sharp.y > 1.5) {
            grey = pow(1.0 - pow(clamp(grey, 0.0, 1.0), 1.0 / 2.2), 2.2);
        }
        out.color = vec4<f32>(vec3<f32>(grey), out.color.a);
    }
    out.color = vec4<f32>(retro(out.color.rgb, in.position.xy), out.color.a * (1.0 - sharp.x));
    return out;
}
