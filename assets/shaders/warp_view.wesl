// The picture on a warp's end (src/warp_view.rs): the far camera's picture
// taken where this fragment is on the screen, not where it is on the quad,
// so the quad shows just the part of the far view that's behind the opening.
// Unlit and unfogged (the picture has the far side's light and fog in it
// already), and not tone mapped again (it was, as it was drawn).
//
// The quad may be blown up about the eye (`how.x` times) to keep it beyond
// the near plane as the eye comes up to the end: drawn as deep as the end
// itself really is (the depth of a point blown up so is that many times
// less), and a little nearer than that (`how.y` m along the way to the eye),
// so what the end's flat on (a wall, the floor) stays behind it.

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::view,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> how: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;

struct Out {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fragment(in: VertexOutput) -> Out {
    var out: Out;
    let uv = (in.position.xy - view.viewport.xy) / view.viewport.zw;
    out.color = vec4<f32>(textureSample(picture, picture_sampler, uv).rgb, 1.0);
    // (How far the end really is along the way to the eye, and its depth so
    // much nearer.)
    let far = max(length(in.world_position.xyz - view.world_position) / how.x, 1e-6);
    let depth = in.position.z * how.x * far / max(far - how.y, far * 0.5);
    out.depth = clamp(depth, 0.0, 1.0);
    return out;
}
