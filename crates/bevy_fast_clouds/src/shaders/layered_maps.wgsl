// The layered clouds' map around the eye (render.rs `prepare_layered`): the deck's coverage field
// (`deck_field`), the application's value noise.

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct MapUniform {
    // The map's centre (world x, z), half span (m).
    anchor: vec4<f32>,
    // Field seed, unit (metres), the direction it is drawn out along (zw).
    field: vec4<f32>,
    // Its octaves' sizes, and how many times it is drawn out (w).
    cells: vec4<f32>,
    weights: vec4<f32>,
}

@group(0) @binding(0) var<uniform> map: MapUniform;

// --- The deck's coverage field (palette.wgsl `stratus_field`, stealth_mission's) -----------

fn value_hash(ix: i32, iy: i32, seed: u32) -> f32 {
    var h = (u32(ix) * 0x8DA6B343u) ^ (u32(iy) * 0xD8163841u) ^ (seed * 0xCB1AB31Fu);
    h ^= h >> 16u;
    h *= 0x7FEB352Du;
    h ^= h >> 15u;
    h *= 0x846CA68Bu;
    h ^= h >> 16u;
    return f32(h >> 8u) / 16777216.0;
}

fn value_noise(p: vec2<f32>, seed: u32) -> f32 {
    let f = floor(p);
    let i = vec2<i32>(f);
    let t = p - f;
    let u = t * t * (3.0 - 2.0 * t);
    let a = value_hash(i.x, i.y, seed);
    let b = value_hash(i.x + 1, i.y, seed);
    let c = value_hash(i.x, i.y + 1, seed);
    let d = value_hash(i.x + 1, i.y + 1, seed);
    let top = a + (b - a) * u.x;
    let bottom = c + (d - c) * u.x;
    return top + (bottom - top) * u.y;
}

@fragment
fn deck_field(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let half = map.anchor.z;
    let world = map.anchor.xy + vec2<f32>((in.uv.x - 0.5) * 2.0 * half, (0.5 - in.uv.y) * 2.0 * half);
    let unit = map.field.y;
    let at = vec2<f32>(world.x / unit, 32768.0 + world.y / unit);
    let a = map.field.zw;
    let m = vec2<f32>((at.x * a.x + at.y * a.y) / map.cells.w, at.y * a.x - at.x * a.y);
    let seed = u32(map.field.x);
    let f = map.weights.x * value_noise(m / map.cells.x, seed)
        + map.weights.y * value_noise(m / map.cells.y, seed + 1u)
        + map.weights.z * value_noise(m / map.cells.z, seed + 2u);
    return vec4<f32>(f, 0.0, 0.0, 1.0);
}
