// A sign over a unit or another pilot's aircraft (signs.rs): its picture as it is, nothing drawn
// where it is blank (what is drawn may be marked in the picture's alpha and in the depth).

#import bevy_pbr::{
    forward_io::VertexOutput,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::main_pass_post_lighting_processing,
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> @location(0) vec4<f32> {
    let pbr_input = pbr_input_from_standard_material(in, is_front);
    let c = pbr_input.material.base_color;
    if (c.a < 0.02) {
        discard;
    }
    return main_pass_post_lighting_processing(pbr_input, c);
}
