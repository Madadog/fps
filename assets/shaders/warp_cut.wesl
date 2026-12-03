// A thing part-way through a warp (src/warp_copies.rs), drawn at one end
// of it: as the standard material draws it (and, with CUT_TILES, as the
// props' material does: its picture from the layer of the props' tiles
// each corner names), but only on the side of the end's plane it's to be
// seen on. `cut` is that plane in the world: what's at `p` is drawn where
// dot(cut.xyz, p) + cut.w is above nought.
//
// Cut open, the thing would be hollow: its inside (its faces seen from
// behind, which aren't drawn otherwise) is drawn a flat shade of it, so it
// looks solid. (Not a look drawn from both faces anyway: a sheet's back; nor
// a picture standing in the world, `sheet.x` 1, turned about to show it the
// other way round: src/facing.rs.)
//
// Its vertex shader is assets/shaders/facing.wesl: what's a copy of a
// picture that turns to face whoever sees it is turned so for each camera,
// as the picture itself is.
//
// Each pixel kept is drawn as deep as its middle is, in all its samples
// (they're all drawn as its middle is, kept or not, and one of them as deep
// as it is itself, beyond the plane, would show through the end, seen from
// behind it, where nothing of the thing is); and within a pixel of the
// plane, a pixel deeper than that, so the end's own surface there is drawn
// over it.

import bevy_pbr::{
    render::{
        pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
        pbr_fragment::pbr_input_from_standard_material,
        forward_io::VertexOutput,
        pbr_types::{STANDARD_MATERIAL_FLAGS_UNLIT_BIT, STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT},
    },
    decal::clustered::apply_decals,
};

@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

@group(constants::MATERIAL_BIND_GROUP) @binding(200) var<uniform> cut: vec4<f32>;

@if(!CUT_TILES)
@group(constants::MATERIAL_BIND_GROUP) @binding(201) var<uniform> sheet: vec4<f32>;

@if(CUT_TILES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var tiles: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var tiles_sampler: sampler;
}

struct Out {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> Out {
    let off = dot(cut.xyz, in.world_position.xyz) + cut.w;
    let step = fwidth(off);
    let deep = fwidth(in.position.z);
    if off <= 0.0 {
        discard;
    }

@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);

    var pbr_input = pbr_input_from_standard_material(in, is_front);

@if(CUT_TILES) {
    var layer = 0;
@if(VERTEX_UVS_B)
    layer = i32(round(in.uv_b.x));
@if(VERTEX_UVS_A)
    pbr_input.material.base_color *= textureSample(tiles, tiles_sampler, in.uv, layer);
}

    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );

@if(!CUT_TILES)
    apply_decals(&pbr_input);

    var out: Out;
    out.depth = select(in.position.z, max(in.position.z - deep, 0.0), off < step);
    var solid = true;
@if(!CUT_TILES)
    solid = sheet.x == 0.0;
    if solid && !is_front && (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT) == 0u {
        let inside = vec4(pbr_input.material.base_color.rgb * 0.45, 1.0);
        out.color = main_pass_post_lighting_processing(pbr_input, inside);
        return out;
    }
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        out.color = apply_pbr_lighting(pbr_input);
    } else {
        out.color = pbr_input.material.base_color;
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
