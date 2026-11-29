// Pictures standing in the world that turn to face whoever looks at them
// (src/facing.rs): placed as the mesh's transform has them, then turned
// about their own middle (their origin) to face the camera this is drawn for,
// as their tag says (1: facing the way it looks; 2: about their own up, to
// face the way it looks; 3: facing the way it looks, turned in their plane
// as far as that camera sees them turned). One that faces this camera
// already, as each is placed to face the main one, is drawn exactly as it's
// placed; so is anything with no tag. The vertex shader of the pictures'
// own look and of the looks cut at warps (src/warp_copies.rs), which are
// mostly of things that don't turn at all. (Nothing in the game is skinned
// or morphed: this doesn't do either.)
//
// Only where a turned one's drawn on the screen is turned: each of its
// points is lit, shadowed, fogged and cut (at a warp) where it is as it's
// placed, with the normal it has there. So it looks to every camera just as
// it does to the main one, and isn't darkened by the shadow of itself as
// it's placed (what casts its shadow, which every camera shares).

import bevy_pbr::render::{
    mesh_functions,
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    view_transformations::position_world_to_clip,
    mesh_view_bindings::view,
};

const FACE: u32 = 1u;
const UPRIGHT: u32 = 2u;
const SPIN: u32 = 3u;

// How near (the cosine of the angle) a picture's turn as it's placed must be
// to the one it would have facing this camera to be left as it is.
const SAME: f32 = 0.99999;

// A picture turned to face this camera: the turn that takes it there round
// its middle, and whether it's turned at all (not, if it faces it already).
struct Turn {
    by: mat3x3<f32>,
    turned: bool,
}

// How a picture placed as `placed` is turned to face this camera, the way
// `how` says.
fn facing(placed: mat4x4<f32>, how: u32) -> Turn {
    var none: Turn;
    none.turned = false;
    if how < FACE || how > SPIN {
        return none;
    }
    // (Its turn as it's placed, by its up and its front: its first axis may
    // be turned about, to show it the other way round.)
    let up = normalize(placed[1].xyz);
    let front = normalize(placed[2].xyz);
    let own = mat3x3<f32>(cross(up, front), up, front);
    let eye = mat3x3<f32>(normalize(view.world_from_view[0].xyz), normalize(view.world_from_view[1].xyz), normalize(view.world_from_view[2].xyz));
    var want = own;
    if how == FACE {
        want = eye;
    } else if how == UPRIGHT {
        let ahead = -eye[2];
        let flat = ahead - up * dot(ahead, up);
        if length(flat) > 1e-4 {
            let back = -normalize(flat);
            want = mat3x3<f32>(cross(up, back), up, back);
        }
    } else {
        // (Its up as this camera sees it: in the camera's axes, across the
        // picture's plane.)
        let seen = (transpose(eye) * up).xy;
        if length(seen) > 1e-4 {
            let u = normalize(seen);
            want = eye * mat3x3<f32>(vec3(u.y, -u.x, 0.0), vec3(u.x, u.y, 0.0), vec3(0.0, 0.0, 1.0));
        }
    }
    if dot(want[2], front) > SAME && dot(want[1], up) > SAME {
        return none;
    }
    var turn: Turn;
    turn.by = want * transpose(own);
    turn.turned = true;
    return turn;
}

@vertex
fn vertex(vertex_in: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_in, vertex_in.instance_index);
    let placed = mesh_functions::get_world_from_local(vertex_in.instance_index);
    let turn = facing(placed, mesh_functions::get_tag(vertex_in.instance_index));

@if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex_in.instance_index);

@if(VERTEX_POSITIONS) {
    out.world_position = mesh_functions::mesh_position_local_to_world(placed, vec4<f32>(vertex.position, 1.0));
    // (Turned round its middle, where its points are on the screen.)
    var drawn = out.world_position.xyz;
    if turn.turned {
        drawn = placed[3].xyz + turn.by * (drawn - placed[3].xyz);
    }
    out.position = position_world_to_clip(drawn);
}

@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;

@if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(placed, vertex.tangent, vertex_in.instance_index);

@if(VERTEX_COLORS)
    out.color = vertex.color;

@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_in.instance_index;

@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(vertex_in.instance_index, placed[3]);

    return out;
}
