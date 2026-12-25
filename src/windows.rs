//! The world's panes of glass ([`crate::procedural::Pane`]): solid until
//! something breaks one ([`CollisionWorld::break_pane`]: a shot, a blast, a
//! blow, something thrown or going fast enough through it), then gone in a
//! shower of shards with a crash of glass. Walking into one doesn't break
//! it, nor does looking through it: creatures can't see through it either,
//! until it's broken.
//!
//! A city has tens of thousands, so they're drawn together, a mesh for all
//! those in each patch of the world ([`PATCH`] across), made again without
//! one when it breaks. Those of a building that's drawn as from afar
//! ([`crate::rooms`]) are apart from the rest, and not drawn while it is
//! ([`detail`]).

use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::effects::{self, Debris, Gibs};
use crate::maze::Rng;
use crate::procedural::{Mat, Pane};
use crate::rooms::Standing;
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
    /// Which square of the world it is; and whether it's drawn still (not
    /// once all its panes are gone).
    key: IVec2,
    drawn: bool,
    /// Which of the world's buildings its panes are in ([`NONE`]: none of
    /// those kept as rooms); and whether it's shown (as that building's
    /// drawn in full).
    owner: u32,
    shown: bool,
}

/// The owner of panes that are no building's.
const NONE: u32 = u32::MAX;

/// Which building pane `k` is in, as `standing` has them.
fn owner(standing: Option<&Standing>, k: u32) -> u32 {
    standing.and_then(|s| s.0.iter().position(|stood| stood.panes.contains(&k))).map_or(NONE, |b| b as u32)
}

/// Whether the panes of the building `owner` are to be shown.
fn seen(standing: Option<&Standing>, owner: u32) -> bool {
    owner == NONE || standing.and_then(|s| s.0.get(owner as usize)).is_none_or(|stood| stood.near)
}

fn visibility(shown: bool) -> Visibility {
    if shown { Visibility::Inherited } else { Visibility::Hidden }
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
            .add_systems(Update, (show.run_if(resource_exists_and_changed::<CurrentWorld>), shatter, detail).chain().after(crate::combat::WeaponSet));
    }
}

/// Where a pane's square goes: on it, facing the way it does, its size.
fn placed(p: &Pane) -> Transform {
    let (along, up) = (p.along.normalize_or(Vec3::X), p.up.normalize_or(Vec3::Y));
    let rotation = Quat::from_mat3(&Mat3::from_cols(along, up, along.cross(up)));
    Transform { translation: p.centre, rotation, scale: Vec3::new(2.0 * p.along.length(), 2.0 * p.up.length(), 1.0) }
}

/// A new world's panes, drawn with the glass, patch by patch.
fn show(mut commands: Commands, world: Res<CollisionWorld>, standing: Option<Res<Standing>>, mut windows: ResMut<Windows>, mut meshes: ResMut<Assets<Mesh>>, maze: Res<MazeAssets>) {
    let glass = maze.procedural[Mat::Glass as usize].clone();
    let all = world.panes();
    // (Each building's panes are one stretch of them.)
    let mut owners = vec![NONE; all.len()];
    for (b, stood) in standing.iter().flat_map(|s| s.0.iter().enumerate()) {
        for k in stood.panes.clone().filter(|k| (*k as usize) < all.len()) {
            owners[k as usize] = b as u32;
        }
    }
    let mut keys: Vec<(IVec2, u32, u32)> =
        all.iter().enumerate().map(|(k, p)| ((Vec2::new(p.centre.x, p.centre.z) / PATCH).floor().as_ivec2(), owners[k], k as u32)).collect();
    keys.sort_by_key(|(key, owner, _)| (key.x, key.y, *owner));
    windows.patches.clear();
    windows.of = vec![0; all.len()];
    for group in keys.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)) {
        let panes: Vec<u32> = group.iter().map(|(.., k)| *k).collect();
        let (mesh, shown) = (meshes.add(patch_mesh(all, &panes, &world)), seen(standing.as_deref(), group[0].1));
        let entity = commands.spawn((MazeEntity, Mesh3d(mesh.clone()), MeshMaterial3d(glass.clone()), Transform::IDENTITY, visibility(shown))).id();
        for &k in &panes {
            windows.of[k as usize] = windows.patches.len() as u32;
        }
        windows.patches.push(Patch { entity, mesh, panes, key: group[0].0, drawn: true, owner: group[0].1, shown });
    }
    info!("{} panes of glass in {} patches", all.len(), windows.patches.len());
}

/// The panes of each building shown while it's drawn in full, and not
/// while it's drawn as from afar (its windows are drawn on it then).
fn detail(standing: Option<Res<Standing>>, mut windows: ResMut<Windows>, mut shown: Query<&mut Visibility>) {
    let Some(standing) = standing else { return };
    for patch in windows.bypass_change_detection().patches.iter_mut().filter(|p| p.drawn && p.owner != NONE) {
        let now = seen(Some(&standing), patch.owner);
        if now != patch.shown
            && let Ok(mut visible) = shown.get_mut(patch.entity)
        {
            (*visible, patch.shown) = (visibility(now), now);
        }
    }
}

/// Panes broken since last time: gone, in shards flung out along the blow
/// (and a little every way), with a crash of glass. Many broken at once
/// share the shards that may be made this frame ([`Gibs`]), a couple each at
/// least while they last, rather than the first taking them all.
#[allow(clippy::too_many_arguments)]
fn shatter(
    mut commands: Commands,
    mut world: ResMut<CollisionWorld>,
    mut windows: ResMut<Windows>,
    mut meshes: ResMut<Assets<Mesh>>,
    (maze, standing): (Res<MazeAssets>, Option<Res<Standing>>),
    mut sfx: ResMut<Sfx>,
    mut gibs: ResMut<Gibs>,
    (mut rng, mut shard): (Local<Option<Rng>>, Local<Option<Handle<Mesh>>>),
) {
    let broken = std::mem::take(&mut world.breaks);
    let mut changed: Vec<u32> = Vec::new();
    // Panes put in or taken out since (a building built again: `rooms`):
    // new ones go with the patch of their square (a new one, if it has
    // none drawn), and each one's patch is drawn again.
    let glass = maze.procedural[Mat::Glass as usize].clone();
    for k in std::mem::take(&mut world.repaned) {
        let Some(pane) = world.panes().get(k as usize) else { continue };
        if (k as usize) >= windows.of.len() {
            let key = (Vec2::new(pane.centre.x, pane.centre.z) / PATCH).floor().as_ivec2();
            let owner = owner(standing.as_deref(), k);
            let patch = windows.patches.iter().position(|p| p.key == key && p.owner == owner && p.drawn).unwrap_or_else(|| {
                let (mesh, shown) = (meshes.add(patch_mesh(world.panes(), &[], &world)), seen(standing.as_deref(), owner));
                let entity = commands.spawn((MazeEntity, Mesh3d(mesh.clone()), MeshMaterial3d(glass.clone()), Transform::IDENTITY, visibility(shown))).id();
                windows.patches.push(Patch { entity, mesh, panes: Vec::new(), key, drawn: true, owner, shown });
                windows.patches.len() - 1
            });
            windows.of.resize(k as usize + 1, patch as u32);
            windows.patches[patch].panes.push(k);
        }
        let patch = windows.of[k as usize];
        if !changed.contains(&patch) {
            changed.push(patch);
        }
    }
    if broken.is_empty() && changed.is_empty() {
        return;
    }
    let rng = rng.get_or_insert_with(|| Rng::new(0x61A55));
    // Every shard is the same box, scaled to its size (a mesh each would be
    // hundreds made and sent to the GPU at once when a blast breaks many).
    let shard = shard.get_or_insert_with(|| meshes.add(Cuboid::from_size(Vec3::ONE))).clone();
    let unit = |rng: &mut Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
    let count = broken.len();
    for (k, b) in broken.into_iter().enumerate() {
        let Some(&p) = world.panes().get(b.pane as usize) else { continue };
        if let Some(&patch) = windows.of.get(b.pane as usize)
            && !changed.contains(&patch)
        {
            changed.push(patch);
        }
        sfx.cue(Sound::GlassBreak, Some(b.at), 1.0, 0.9 + 0.2 * unit(rng));
        // Its share of what may still be made this frame, with the rest
        // still to break.
        let share = (gibs.left() / (count - k)).max(2);
        let n = gibs.budget(SHARDS.0 + rng.below(SHARDS.1 - SHARDS.0 + 1)).min(share);
        if n == 0 {
            continue;
        }
        let half = Vec3::new(p.along.length(), p.up.length(), THICK * 0.5);
        let rot = placed(&p).rotation;
        for (centre, h) in crate::props::chunks(half, n, rng) {
            let at = p.centre + rot * centre;
            // Off along the blow, out from where it was hit, some falling
            // out either side.
            let out = (at - b.at).try_normalize().unwrap_or_else(|| world.pull.up(at));
            let side = p.normal * (unit(rng) - 0.5) * 2.0;
            let vel = b.blow * (0.4 + 0.6 * unit(rng)) + out * (1.0 + 1.5 * unit(rng)) + side;
            let spin = Vec3::new(unit(rng) - 0.5, unit(rng) - 0.5, unit(rng) - 0.5) * 18.0;
            let debris = Debris::new(vel, spin, THICK, 4.0 + 3.0 * unit(rng), false);
            let look = (Mesh3d(shard.clone()), MeshMaterial3d(glass.clone()));
            effects::tear_off(&mut commands, &mut gibs, look, Transform::from_scale(h * 2.0), (at, rot), debris);
        }
    }
    // The patches they were in, drawn again without them.
    for k in changed {
        let Some(patch) = windows.patches.get_mut(k as usize).filter(|p| p.drawn) else { continue };
        let mesh = patch_mesh(world.panes(), &patch.panes, &world);
        if mesh.indices().is_none_or(|i| i.is_empty()) {
            commands.entity(patch.entity).try_despawn();
            patch.drawn = false;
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
    fn a_buildings_panes_are_drawn_only_while_its_drawn_in_full() {
        // Two panes side by side, one a building's (drawn as from afar),
        // one no building's: a patch each, the building's not shown.
        let pane = |z: f32| Pane { centre: Vec3::new(0.0, 1.5, z), along: Vec3::Z, up: Vec3::Y * 0.75, normal: Vec3::X };
        let mut w = World::new();
        w.insert_resource(CollisionWorld::with_panes(Vec::new(), vec![pane(1.0), pane(4.0)], 1.0));
        let stood = crate::rooms::Stood { bounds: (Vec3::ZERO, Vec3::ONE), full: Vec::new(), far: Vec::new(), near: false, lightmap: None, solid: Vec::new(), panes: 0..1, lamps: 0..0, mat: crate::procedural::Mat::Brick, bites: Vec::new(), bitten: true };
        w.insert_resource(Standing(vec![stood]));
        w.insert_resource(Windows::default());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(MazeAssets {
            surfaces: std::array::from_fn(|_| Handle::default()),
            procedural: std::array::from_fn(|_| Handle::default()),
            goal_mesh: Handle::default(),
            goal_material: Handle::default(),
            beacon_mesh: Handle::default(),
            beacon_material: Handle::default(),
        });
        let (show, detail) = (w.register_system(show), w.register_system(detail));
        w.run_system(show).unwrap();
        let seen = |w: &mut World| -> Vec<(u32, bool)> {
            let patches: Vec<(u32, Entity)> = w.resource::<Windows>().patches.iter().map(|p| (p.owner, p.entity)).collect();
            patches.into_iter().map(|(owner, e)| (owner, *w.get::<Visibility>(e).unwrap() != Visibility::Hidden)).collect()
        };
        assert_eq!(seen(&mut w), vec![(0, false), (NONE, true)]);
        // Drawn in full: shown; and from afar again: not.
        for near in [true, false, true] {
            w.resource_mut::<Standing>().0[0].near = near;
            w.run_system(detail).unwrap();
            assert_eq!(seen(&mut w), vec![(0, near), (NONE, true)]);
        }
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

    /// `n` panes in a row along x, 3 m apart (2 m wide), all broken in the
    /// same frame, ready for [`shatter`], with `most` pieces kept.
    pub(super) fn all_broken(n: usize, most: usize) -> World {
        let panes: Vec<Pane> = (0..n).map(|k| Pane { centre: Vec3::new(k as f32 * 3.0, 1.5, 0.0), along: Vec3::X, up: Vec3::Y * 0.75, normal: Vec3::Z }).collect();
        let floor = vec![[Vec3::new(-10.0, 0.0, -10.0), Vec3::new(-10.0, 0.0, 10.0), Vec3::new(n as f32 * 3.0 + 10.0, 0.0, 10.0)]];
        let mut world = CollisionWorld::with_panes(floor, panes.clone(), 4.0);
        for (k, p) in panes.iter().enumerate() {
            world.break_pane(k as u32, p.centre, Vec3::NEG_Z * 5.0);
        }
        let mut w = World::new();
        w.insert_resource(world);
        w.insert_resource(Windows::default());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Sfx::default());
        w.insert_resource(Gibs::new(most));
        let h = Handle::<StandardMaterial>::default;
        let procedural = std::array::from_fn(|_| h());
        w.insert_resource(MazeAssets { surfaces: std::array::from_fn(|_| Handle::default()), procedural, goal_mesh: default(), goal_material: h(), beacon_mesh: default(), beacon_material: h() });
        w
    }

    #[test]
    fn panes_broken_at_once_share_the_pieces_kept() {
        use bevy::ecs::system::RunSystemOnce;
        // (Panes, pieces kept, the least each should shed.)
        for (n, most, least) in [(40, 400, 8), (40, 100, 2), (5, 400, 8), (60, 100, 0), (40, 0, 0)] {
            let mut w = all_broken(n, most);
            w.run_system_once(shatter).unwrap();
            let at: Vec<Vec3> = w.query::<(&Debris, &Transform)>().iter(&w).map(|(_, tf)| tf.translation).collect();
            assert!(at.len() <= most, "{n} panes, {most} kept: {} made", at.len());
            // Each pane's shards are where it was.
            let mut each = vec![0; n];
            for p in &at {
                each[((p.x / 3.0).round() as usize).min(n - 1)] += 1;
            }
            assert!(each.iter().all(|k| *k >= least), "{n} panes, {most} kept: {each:?}");
            // Many to share among: all of them made (as evenly as they go,
            // two each while they last).
            if n * 2 > most {
                assert_eq!(at.len(), most, "{n} panes, {most} kept");
                assert!(each.iter().all(|k| *k <= 2), "{each:?}");
            }
        }
    }
}
