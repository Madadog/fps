// How a maze's own surfaces look (src/edged.rs): the standard material,
// darkened along the creases about each polygon, in a band that fades out
// away from them. The band isn't made of triangles (a wall is two): each
// pixel works out how near it is to its polygon's creases. Those are
// listed in a picture (`edges`: two texels each, the first from where to
// where the crease runs in the polygon's own texture coordinates, the
// second's first number one over how far its darkening reaches); a
// polygon's corners all name the first of its creases there and how many
// there are, in their second texture coordinates. As
// `procedural::mesher::shade` works it out.

import bevy_pbr::{
    render::{
        pbr_functions::alpha_discard,
        pbr_fragment::pbr_input_from_standard_material,
    },
    decal::clustered::apply_decals,
};

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{VertexOutput, FragmentOutput},
    deferred::functions::deferred_output,
};
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var edges: texture_2d<f32>;

// How bright a crease is, of what the surface would be without it.
const SHADE: f32 = 0.35;
// How many texels across the picture is; and no polygon has more creases
// than this.
const ACROSS: i32 = 256;
const MOST: i32 = 48;

fn texel(k: i32) -> vec4<f32> {
    return textureLoad(edges, vec2<i32>(k % ACROSS, k / ACROSS), 0);
}

fn edge_shade(uv: vec2<f32>, named: vec2<f32>) -> f32 {
    let first = i32(round(named.x));
    let count = min(i32(round(named.y)), MOST);
    var least = 1.0;
    for (var k = 0; k < count; k++) {
        let ends = texel(2 * (first + k));
        let reach = texel(2 * (first + k) + 1).x;
        let d = ends.zw - ends.xy;
        let along = clamp(dot(uv - ends.xy, d) / max(dot(d, d), 1e-12), 0.0, 1.0);
        least = min(least, distance(uv, ends.xy + d * along) * reach);
    }
    return SHADE + (1.0 - SHADE) * clamp(least, 0.0, 1.0);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

@if(VERTEX_UVS_A && VERTEX_UVS_B) {
    let shade = edge_shade(in.uv, in.uv_b);
    pbr_input.material.base_color = vec4<f32>(pbr_input.material.base_color.rgb * shade, pbr_input.material.base_color.a);
}

    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );

    apply_decals(&pbr_input);

@if(PREPASS_PIPELINE)
    let out = deferred_output(in, pbr_input);
@if(!PREPASS_PIPELINE)
    var out: FragmentOutput;
@if(!PREPASS_PIPELINE)
    out.color = apply_pbr_lighting(pbr_input);
@if(!PREPASS_PIPELINE)
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);

    return out;
}
