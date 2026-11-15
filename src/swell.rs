//! A floor that moves (the waves world's: [`crate::procedural::Floor`]):
//! drawn as a mesh of its own, its heights at the simulation's time.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::procedural::Floor;
use crate::procedural::mesh::{TEX, scale};

/// The moving floor's mesh.
#[derive(Component)]
pub struct FloorMesh;

/// `floor`'s mesh as it is at time `t`: its grid's points (a pattern of
/// patches in its colour, fixed where they are, so the waves are seen to
/// pass), facing as the slope does there.
pub fn floor_mesh(floor: &Floor, t: f32) -> Mesh {
    let (nx, nz) = floor.size;
    let mut positions = Vec::with_capacity(nx * nz);
    let mut normals = Vec::with_capacity(nx * nz);
    let mut uvs = Vec::with_capacity(nx * nz);
    let mut colours = Vec::with_capacity(nx * nz);
    for j in 0..nz {
        for i in 0..nx {
            let p = floor.point(i, j);
            positions.push([p.x, floor.height(p, t), p.y]);
            let s = floor.slope(p, t);
            normals.push(Vec3::new(-s.x, 1.0, -s.y).normalize().to_array());
            uvs.push([p.x / TEX, p.y / TEX]);
            // (Patches 8 m across, a shade lighter or darker.)
            let patch = ((p.x / 8.0).floor() as i64 + (p.y / 8.0).floor() as i64).rem_euclid(2) as f32;
            colours.push(scale(floor.colour, 0.92 + 0.12 * patch).to_f32_array());
        }
    }
    let indices: Vec<u32> = floor.corners().into_iter().flatten().collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices))
}
