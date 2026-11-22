//! The world's buildings that are kept as rooms and what joins them
//! ([`crate::procedural::building`]), as the game has them: each drawn on
//! its own, in full near the camera (its insides, its windows cut out,
//! lit by its own lightmap) and as its outside alone from further off
//! ([`detail`]); what's solid of each tagged as its own in the collision
//! world, so that the tools that reshape the ground leave it standing.

use std::ops::Range;

use bevy::pbr::Lightmap;
use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::procedural::{self, building::Built};
use crate::{MainCamera, MazeAssets, MazeEntity};

/// What the collision world's triangles of building number `k` are tagged:
/// this and `k`. (Pieces put up are tagged from one up: `edit`.)
pub const TAG: u32 = 1 << 30;

/// A building's drawn in full while the camera's this near it (m), and
/// from afar once it's this much further off than that.
const NEAR: f32 = 70.0;
const SLACK: f32 = 12.0;

/// Part of a building as it's drawn: one of its meshes in full, or one of
/// those seen from afar.
#[derive(Component)]
pub struct Part {
    pub building: u32,
    pub far: bool,
}

/// A building standing in the world: from where to where it reaches, the
/// entities that draw it in full and from afar, whether it's shown in
/// full, its lightmap, and which of the collision world's triangles, its
/// panes and the world's lamps are its own.
pub struct Stood {
    pub bounds: (Vec3, Vec3),
    pub full: Vec<Entity>,
    pub far: Vec<Entity>,
    pub near: bool,
    pub lightmap: Option<Handle<Image>>,
    pub solid: Vec<Range<u32>>,
    pub panes: Range<u32>,
    pub lamps: Range<u32>,
}

/// The world's buildings, in the order the world has them.
#[derive(Resource, Default)]
pub struct Standing(pub Vec<Stood>);

/// A building's meshes spawned as it's `built`, number `k`: those in full
/// (lit by its lightmap, hidden until it's near) and those from afar.
pub fn draw(k: u32, built: &mut Built, commands: &mut Commands, meshes: &mut Assets<Mesh>, images: &mut Assets<Image>, assets: &MazeAssets) -> (Vec<Entity>, Vec<Entity>, Option<Handle<Image>>) {
    let lightmap = built.lightmap.take().map(|baked| images.add(crate::lamps::lightmap_image(&baked)));
    let mut part = |far: bool, mat: procedural::Mat, buf: procedural::build::MeshBuf| {
        let lit = buf.lightmapped();
        let look = (Mesh3d(meshes.add(crate::models::into_mesh(buf))), MeshMaterial3d(assets.procedural[mat as usize].clone()));
        let mut e = commands.spawn((MazeEntity, Part { building: k, far }, look, if far { Visibility::Inherited } else { Visibility::Hidden }));
        if let (Some(image), true) = (&lightmap, lit) {
            e.insert(Lightmap { image: image.clone(), uv_rect: Rect::new(0.0, 0.0, 1.0, 1.0), bicubic_sampling: false });
        }
        e.id()
    };
    let full = std::mem::take(&mut built.meshes).into_iter().map(|(mat, buf)| part(false, mat, buf)).collect();
    let far = std::mem::take(&mut built.far).into_iter().map(|(mat, buf)| part(true, mat, buf)).collect();
    (full, far, lightmap)
}

/// A new world's buildings: drawn ([`draw`]), and what's solid of each
/// tagged its own in `collision`.
pub fn stand(world: &mut procedural::World, collision: &mut CollisionWorld, commands: &mut Commands, meshes: &mut Assets<Mesh>, images: &mut Assets<Image>, assets: &MazeAssets) -> Standing {
    let mut standing = Standing::default();
    for (k, built) in world.built.iter_mut().enumerate() {
        let (full, far, lightmap) = draw(k as u32, built, commands, meshes, images, assets);
        collision.tag_range(built.collision.clone(), TAG + k as u32);
        standing.0.push(Stood { bounds: built.bounds, full, far, near: false, lightmap, solid: vec![built.collision.clone()], panes: built.panes.clone(), lamps: built.lamps.clone() });
    }
    standing
}

/// Each building shown in full while the camera's near it, and as its
/// outside alone from further off.
pub fn detail(camera: Query<&GlobalTransform, With<MainCamera>>, standing: Option<ResMut<Standing>>, mut shown: Query<&mut Visibility, With<Part>>) {
    let (Some(mut standing), Ok(eye)) = (standing, camera.single().map(|t| t.translation())) else { return };
    for stood in standing.bypass_change_detection().0.iter_mut() {
        let off = (eye - eye.clamp(stood.bounds.0, stood.bounds.1)).length();
        let near = off < if stood.near { NEAR + SLACK } else { NEAR };
        if near == stood.near {
            continue;
        }
        stood.near = near;
        for (parts, show) in [(&stood.full, near), (&stood.far, !near)] {
            for &e in parts {
                if let Ok(mut vis) = shown.get_mut(e) {
                    *vis = if show { Visibility::Inherited } else { Visibility::Hidden };
                }
            }
        }
    }
}
