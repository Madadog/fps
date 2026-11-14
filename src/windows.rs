//! The world's panes of glass ([`crate::procedural::Pane`]): solid until
//! something breaks one ([`CollisionWorld::break_pane`]: a shot, a blast, a
//! blow, something thrown or going fast enough through it), then gone in a
//! shower of shards with a crash of glass. Walking into one doesn't break
//! it, nor does looking through it: creatures can't see through it either,
//! until it's broken.
//!
//! A city has tens of thousands, so they're drawn together, a mesh for all
//! those in each patch of the world ([`PATCH`] across), made again without
//! one when it breaks.

use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::effects::{self, Debris};
use crate::maze::Rng;
use crate::procedural::{Mat, Pane};
use crate::sfx::{Sfx, Sound};
use crate::{CurrentWorld, MazeAssets, MazeEntity};

/// How many shards a pane breaks into, from and to.
const SHARDS: (usize, usize) = (8, 14);
/// How thick a pane's shards are (m).
const THICK: f32 = 0.012;
/// The panes in each square this big (m, seen from above) are drawn as one.
const PATCH: f32 = 24.0;

/// Panes drawn together: the mesh, its entity, and which panes (by their
/// place in [`CollisionWorld::panes`]).
struct Patch {
    entity: Entity,
    mesh: Handle<Mesh>,
    panes: Vec<u32>,
}

/// The patches, and which each pane is in.
#[derive(Resource, Default)]
pub struct Windows {
    patches: Vec<Patch>,
    of: Vec<u32>,
}

/// The unbroken ones of `panes` (of `all`), as one mesh: each pane a square
/// of two triangles (the glass is drawn from both sides).
fn patch_mesh(all: &[Pane], panes: &[u32], world: &CollisionWorld) -> Mesh {
    let (mut positions, mut normals, mut uvs, mut indices) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for &k in panes.iter().filter(|k| !world.pane_broken(**k)) {
        let p = &all[k as usize];
        let base = positions.len() as u32;
        for (c, uv) in p.corners().into_iter().zip([[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]) {
            positions.push(c.to_array());
            normals.push(p.normal.to_array());
            uvs.push(uv);
        }
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(bevy::mesh::Indices::U32(indices))
}

pub struct WindowsPlugin;

impl Plugin for WindowsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Windows>()
            .add_systems(Update, (show.run_if(resource_exists_and_changed::<CurrentWorld>), shatter).chain().after(crate::combat::WeaponSet));
    }
}

/// Where a pane's square goes: on it, facing the way it does, its size.
fn placed(p: &Pane) -> Transform {
    let (along, up) = (p.along.normalize_or(Vec3::X), p.up.normalize_or(Vec3::Y));
    let rotation = Quat::from_mat3(&Mat3::from_cols(along, up, along.cross(up)));
    Transform { translation: p.centre, rotation, scale: Vec3::new(2.0 * p.along.length(), 2.0 * p.up.length(), 1.0) }
}

/// A new world's panes, drawn with the glass, patch by patch.
fn show(mut commands: Commands, world: Res<CollisionWorld>, mut windows: ResMut<Windows>, mut meshes: ResMut<Assets<Mesh>>, maze: Res<MazeAssets>) {
    let glass = maze.procedural[Mat::Glass as usize].clone();
    let all = world.panes();
    let mut keys: Vec<(IVec2, u32)> =
        all.iter().enumerate().map(|(k, p)| ((Vec2::new(p.centre.x, p.centre.z) / PATCH).floor().as_ivec2(), k as u32)).collect();
    keys.sort_by_key(|(key, _)| (key.x, key.y));
    windows.patches.clear();
    windows.of = vec![0; all.len()];
    for group in keys.chunk_by(|a, b| a.0 == b.0) {
        let panes: Vec<u32> = group.iter().map(|(_, k)| *k).collect();
        let mesh = meshes.add(patch_mesh(all, &panes, &world));
        let entity = commands.spawn((MazeEntity, Mesh3d(mesh.clone()), MeshMaterial3d(glass.clone()), Transform::IDENTITY)).id();
        for &k in &panes {
            windows.of[k as usize] = windows.patches.len() as u32;
        }
        windows.patches.push(Patch { entity, mesh, panes });
    }
    info!("{} panes of glass in {} patches", all.len(), windows.patches.len());
}

/// Panes broken since last time: gone, in shards flung out along the blow
/// (and a little every way), with a crash of glass.
fn shatter(
    mut commands: Commands,
    mut world: ResMut<CollisionWorld>,
    windows: Res<Windows>,
    mut meshes: ResMut<Assets<Mesh>>,
    maze: Res<MazeAssets>,
    mut sfx: ResMut<Sfx>,
    (mut rng, mut shard): (Local<Option<Rng>>, Local<Option<Handle<Mesh>>>),
) {
    let broken = std::mem::take(&mut world.breaks);
    if broken.is_empty() {
        return;
    }
    let rng = rng.get_or_insert_with(|| Rng::new(0x61A55));
    let glass = maze.procedural[Mat::Glass as usize].clone();
    // Every shard is the same box, scaled to its size (a mesh each would be
    // hundreds made and sent to the GPU at once when a blast breaks many).
    let shard = shard.get_or_insert_with(|| meshes.add(Cuboid::from_size(Vec3::ONE))).clone();
    let unit = |rng: &mut Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
    let mut changed: Vec<u32> = Vec::new();
    for b in broken {
        let Some(&p) = world.panes().get(b.pane as usize) else { continue };
        if let Some(&patch) = windows.of.get(b.pane as usize)
            && !changed.contains(&patch)
        {
            changed.push(patch);
        }
        sfx.cue(Sound::GlassBreak, Some(b.at), 1.0, 0.9 + 0.2 * unit(rng));
        let n = effects::budget(SHARDS.0 + rng.below(SHARDS.1 - SHARDS.0 + 1));
        let half = Vec3::new(p.along.length(), p.up.length(), THICK * 0.5);
        let rot = placed(&p).rotation;
        for (centre, h) in crate::props::chunks(half, n, rng) {
            let at = p.centre + rot * centre;
            // Off along the blow, out from where it was hit, some falling
            // out either side.
            let out = (at - b.at).normalize_or(Vec3::Y);
            let side = p.normal * (unit(rng) - 0.5) * 2.0;
            let vel = b.blow * (0.4 + 0.6 * unit(rng)) + out * (1.0 + 1.5 * unit(rng)) + side;
            let spin = Vec3::new(unit(rng) - 0.5, unit(rng) - 0.5, unit(rng) - 0.5) * 18.0;
            let debris = Debris::new(vel, spin, THICK, 4.0 + 3.0 * unit(rng), false);
            let look = (Mesh3d(shard.clone()), MeshMaterial3d(glass.clone()));
            effects::tear_off(&mut commands, look, Transform::from_scale(h * 2.0), (at, rot), debris);
        }
    }
    // The patches they were in, drawn again without them.
    for k in changed {
        let Some(patch) = windows.patches.get(k as usize) else { continue };
        let mesh = patch_mesh(world.panes(), &patch.panes, &world);
        if mesh.indices().is_none_or(|i| i.is_empty()) {
            commands.entity(patch.entity).try_despawn();
        } else {
            let _ = meshes.insert(&patch.mesh, mesh);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::procedural::Pane;

    /// A pane 2 m wide and 1.5 m high across x = 0 (facing +x), in front of
    /// a wall at x = -3.
    fn glazed() -> CollisionWorld {
        let pane = Pane { centre: Vec3::new(0.0, 1.5, 0.0), along: Vec3::Z, up: Vec3::Y * 0.75, normal: Vec3::X };
        let w = |z: f32, y: f32| Vec3::new(-3.0, y, z);
        let wall = vec![[w(-5.0, 0.0), w(5.0, 0.0), w(5.0, 4.0)], [w(-5.0, 0.0), w(5.0, 4.0), w(-5.0, 4.0)]];
        CollisionWorld::with_panes(wall, vec![pane], 1.0)
    }

    #[test]
    fn panes_stop_rays_and_bodies_until_they_break() {
        let mut world = glazed();
        let (from, to) = (Vec3::new(2.0, 1.5, 0.2), Vec3::new(-5.0, 1.5, 0.2));
        // A ray stops at it, either way through; it's a pane, not the wall.
        let hit = world.ray(from, to).expect("stopped");
        assert!((from.lerp(to, hit.t).x).abs() < 1e-4 && world.pane_of(hit.tri.unwrap()) == Some(0));
        let back = world.ray(Vec3::new(-1.0, 1.5, 0.2), Vec3::new(2.0, 1.5, 0.2)).expect("stopped from behind");
        assert!(world.pane_of(back.tri.unwrap()) == Some(0));
        // So does a body walking into it.
        let body = |world: &mut CollisionWorld| {
            let mut p = Vec3::new(0.3, 1.5, 0.0);
            for _ in 0..30 {
                p.x -= 0.05;
                crate::collision::depenetrate(world, &mut Vec::new(), &mut p, 0.5, 0.25, &mut Vec::new());
            }
            p
        };
        assert!(body(&mut world).x > 0.2, "walked through the glass");
        // Broken: rays go on to the wall, bodies through, and it's said so.
        assert!(world.break_pane(0, Vec3::new(0.0, 1.5, 0.2), Vec3::NEG_X) && !world.break_pane(0, Vec3::ZERO, Vec3::ZERO));
        let hit = world.ray(from, to).expect("the wall");
        assert!((from.lerp(to, hit.t).x + 3.0).abs() < 1e-4 && world.pane_of(hit.tri.unwrap()).is_none());
        assert!(body(&mut world).x < -0.5, "stopped where the glass was");
        assert_eq!(world.breaks.len(), 1);
        assert!(world.pane_broken(0));
    }

    #[test]
    fn shots_blasts_and_fast_things_break_panes() {
        // A shot breaks it and goes on, as far as the wall.
        let mut world = glazed();
        let (from, to) = (Vec3::new(2.0, 1.5, 0.2), Vec3::new(-5.0, 1.5, 0.2));
        let hit = world.ray_breaking(from, to, Vec3::NEG_X * 5.0).expect("the wall");
        assert!((from.lerp(to, hit.t).x + 3.0).abs() < 1e-4 && world.pane_broken(0));
        // A blast in reach breaks it; out of reach, not.
        let mut world = glazed();
        world.break_near(Vec3::new(4.0, 1.5, 0.0), 3.0, 10.0);
        assert!(!world.pane_broken(0));
        world.break_near(Vec3::new(2.0, 1.5, 0.0), 3.0, 10.0);
        assert!(world.pane_broken(0));
        // Something going fast at it breaks it; slowly, or away, not.
        let mut world = glazed();
        world.smash(&[Vec3::new(0.8, 1.5, 0.0)], Vec3::NEG_X * 6.0, 1.0 / 60.0, 0.5, 8.0);
        world.smash(&[Vec3::new(0.8, 1.5, 0.0)], Vec3::X * 20.0, 1.0 / 60.0, 0.5, 8.0);
        assert!(!world.pane_broken(0));
        world.smash(&[Vec3::new(0.8, 1.5, 0.0)], Vec3::NEG_X * 18.0, 1.0 / 60.0, 0.5, 8.0);
        assert!(world.pane_broken(0));
    }
}
