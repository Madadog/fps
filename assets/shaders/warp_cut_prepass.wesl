// A thing part-way through a warp (src/warp_copies.rs), in the passes that
// only find how deep things are (the shadows' above all): nothing of it
// on the side of the end's plane it isn't to be seen on (see
// warp_cut.wesl), so it casts no shadow from there either.

import bevy_pbr::{
    prepass::io::{VertexOutput, FragmentOutput},
    render::pbr_prepass_functions::{prepass_sample_color_and_alpha_discard, calculate_motion_vector},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(200) var<uniform> cut: vec4<f32>;

@if(PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    if dot(cut.xyz, in.world_position.xyz) + cut.w <= 0.0 {
        discard;
    }
    prepass_sample_color_and_alpha_discard(in);

    var out: FragmentOutput;
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
@if(NORMAL_PREPASS)
    out.normal = vec4(normalize(in.world_normal) * 0.5 + vec3(0.5), 1.0);
@if(MOTION_VECTOR_PREPASS)
    out.motion_vector = calculate_motion_vector(in.world_position, in.previous_world_position);
    return out;
}
@else
@fragment
fn fragment(in: VertexOutput) {
    if dot(cut.xyz, in.world_position.xyz) + cut.w <= 0.0 {
        discard;
    }
    prepass_sample_color_and_alpha_discard(in);
}
