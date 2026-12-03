// The picture on a warp's end (src/warp_view.rs): the far camera's picture
// taken where this fragment is on the screen, not where it is on the quad,
// so the quad shows just the part of the far view that's behind the opening.
// Unlit and unfogged (the picture has the far side's light and fog in it
// already), and not tone mapped again (it was, as it was drawn).
//
// A picture kept from the frame before (`how.z` 1) is taken instead where
// `earlier` puts the point: where the matching point on the end's twin was
// on the screen of the camera that drew the picture (which has moved
// since); clamped to the picture's edges.
//
// The quad may be blown up about the eye (`how.x` times) to keep it beyond
// the near plane as the eye comes up to the end: drawn as deep as the end
// itself really is, and a little nearer than that (`how.y` m along the way
// to the eye), so what the end's flat on (a wall, the floor) stays behind
// it. That depth is worked out with the camera's own projection, whatever it
// is: a camera looking through a warp has its near plane on the far end's
// plane, so its depths don't go as one over the distance as the main
// camera's do.

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::view,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> how: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var<uniform> earlier: mat4x4<f32>;

struct Out {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fragment(in: VertexOutput) -> Out {
    var out: Out;
    // (Where the point really is in this camera's view, not blown up.)
    let seen = (view.view_from_world * vec4<f32>(in.world_position.xyz, 1.0)).xyz / how.x;
    var uv = (in.position.xy - view.viewport.xy) / view.viewport.zw;
    if how.z > 0.5 {
        let was = earlier * vec4<f32>(in.world_position.xyz, 1.0);
        uv = clamp(was.xy / max(was.w, 1e-6) * vec2<f32>(0.5, -0.5) + 0.5, vec2<f32>(0.0), vec2<f32>(1.0));
    }
    out.color = vec4<f32>(textureSample(picture, picture_sampler, uv).rgb, 1.0);
    // (How far the end really is along the way to the eye, and its depth so
    // much nearer.)
    let far = max(length(seen), 1e-6);
    let nearer = seen * (max(far - how.y, far * 0.5) / far);
    let clip = view.clip_from_view * vec4<f32>(nearer, 1.0);
    out.depth = clamp(clip.z / clip.w, 0.0, 1.0);
    return out;
}
