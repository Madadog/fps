//! The cubes: wooden crates from the spawn menu, simulated by
//! [`crate::physics`]. Each frame, once the player and the creatures have
//! moved, the cubes get shoved by whoever walked into them and weighed down
//! by whoever stands on them, take a step, and tell the collision world
//! where they are now, so that characters and rays meet them. Vehicles are
//! solid to them; the gravity gun ([`crate::gravity`]) carries them about
//! and freezes them in place (they go pale, like ice).

use bevy::prelude::*;

use crate::collision::{CollisionWorld, Obb};
use crate::enemies::{Creature, CreatureSet};
use crate::gravity::Grip;
use crate::physics::{self, Body, CHARACTER_MASS, Character, PUSH_FORCE, Solver};
use crate::player::{GRAVITY, HALF, MoveMode, Player, PlayerSet, RADIUS};
use crate::sfx::{Sfx, Sound};
use crate::vehicles::Driving;
use crate::{CurrentWorld, GameState, MazeEntity};

/// A cube whose speed changes by more than this in a frame (m/s) has hit
/// something hard enough to hear.
const THUD: f32 = 4.5;

/// Light wooden crates (kg/m³): a 1 m cube weighs 30 kg.
pub const DENSITY: f32 = 30.0;

#[derive(Component)]
pub struct Cube(pub Body);

#[derive(Resource)]
pub struct CubeAssets {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    /// Frozen in place.
    frozen: Handle<StandardMaterial>,
}

/// The simulation, kept between frames.
#[derive(Resource, Default)]
pub struct Cubes {
    solver: Solver,
    /// Which cube each of [`CollisionWorld::boxes`] is.
    order: Vec<Entity>,
    /// Knocks for the next step: box, point, impulse.
    kicks: Vec<(u32, Vec3, Vec3)>,
}

impl Cubes {
    /// How many of [`CollisionWorld::boxes`] are cubes: the first so many
    /// (the vehicles' come after).
    pub fn count(&self) -> usize {
        self.order.len()
    }

    /// Knock box `body` of [`CollisionWorld::boxes`] at `point`.
    pub fn kick(&mut self, body: u32, point: Vec3, impulse: Vec3) {
        self.kicks.push((body, point, impulse));
    }

    /// The cube that box `body` of [`CollisionWorld::boxes`] is.
    pub fn entity(&self, body: u32) -> Option<Entity> {
        self.order.get(body as usize).copied()
    }

    /// Which of [`CollisionWorld::boxes`] the cube `entity` is.
    pub fn index(&self, entity: Entity) -> Option<u32> {
        self.order.iter().position(|e| *e == entity).map(|k| k as u32)
    }
}

/// `tf` (in the world) as seen from the cube at `obb`, for something stuck
/// to it as its child (a cube's transform is scaled by its size).
pub fn local(obb: &Obb, tf: Transform) -> Transform {
    let size = obb.half.x * 2.0;
    let inv = obb.rot.inverse();
    Transform { translation: inv * (tf.translation - obb.pos) / size, rotation: inv * tf.rotation, scale: tf.scale / size }
}

/// The cubes' step: after everyone has moved, before anyone shoots.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PhysicsSet;

pub struct CubePlugin;

impl Plugin for CubePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cubes>()
            .add_systems(Startup, load)
            .add_systems(Update, simulate.after(PlayerSet).after(CreatureSet).in_set(PhysicsSet));
    }
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let side = crate::textures::tile(&server, "crate");
    let wood = |tint: Color, glow: LinearRgba| StandardMaterial {
        base_color: tint,
        base_color_texture: Some(side.clone()),
        perceptual_roughness: 0.85,
        reflectance: 0.25,
        emissive: glow,
        ..default()
    };
    commands.insert_resource(CubeAssets {
        mesh: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        material: materials.add(wood(Color::WHITE, LinearRgba::BLACK)),
        frozen: materials.add(wood(Color::srgb(0.62, 0.82, 1.0), LinearRgba::rgb(0.02, 0.05, 0.09))),
    });
}

/// A crate `size` metres on a side.
pub fn spawn(commands: &mut Commands, assets: &CubeAssets, pos: Vec3, rot: Quat, size: f32) -> Entity {
    let body = Body::new(pos, rot, Vec3::splat(size), DENSITY);
    commands
        .spawn((
            MazeEntity,
            Cube(body),
            Mesh3d(assets.mesh.clone()),
            MeshMaterial3d(assets.material.clone()),
            Transform { translation: pos, rotation: rot, scale: Vec3::splat(size) },
        ))
        .id()
}

fn character(p: &Player) -> Character {
    Character { pos: p.pos, half: if p.mode == MoveMode::Walk { HALF } else { 0.0 }, radius: RADIUS, vel: p.vel }
}

#[allow(clippy::too_many_arguments)]
fn simulate(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    player: Res<Player>,
    creatures: Query<&Creature>,
    mut world: ResMut<CollisionWorld>,
    mut state: ResMut<Cubes>,
    mut cubes: Query<(Entity, &mut Cube, &mut Transform, &mut MeshMaterial3d<StandardMaterial>)>,
    (driving, grip, assets): (Res<Driving>, Res<Grip>, Option<Res<CubeAssets>>),
    mut sfx: ResMut<Sfx>,
) {
    if !game.playing() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let Cubes { solver, order, kicks } = &mut *state;
    let ids: Vec<Entity> = cubes.iter().map(|(e, ..)| e).collect();
    let mut bodies: Vec<Body> = cubes.iter().map(|(_, c, ..)| c.0.clone()).collect();
    // Touches and knocks name last frame's boxes.
    let index: Vec<Option<usize>> = order.iter().map(|e| ids.iter().position(|id| id == e)).collect();
    let find = |k: u32| index.get(k as usize).copied().flatten();
    if index.iter().any(Option::is_none) {
        // Some went: whatever they held up has to fall.
        bodies.iter_mut().for_each(Body::wake);
    }
    for (k, point, impulse) in kicks.drain(..) {
        if let Some(i) = find(k) {
            bodies[i].impulse(point, impulse);
        }
    }
    let mut chars = Vec::new();
    if player.mode != MoveMode::Noclip && player.seat.is_none() {
        physics::press(&mut bodies, &player.touches, find, CHARACTER_MASS, PUSH_FORCE, dt);
        chars.push(character(&player));
    }
    for creature in creatures.iter().filter(|c| c.brain.alive()) {
        let body = &creature.brain.body;
        physics::press(&mut bodies, &body.touches, find, CHARACTER_MASS * 0.75, PUSH_FORCE * 0.6, dt);
        chars.push(character(body));
    }
    // The vehicles are solid to them too.
    solver.solids.clone_from(&driving.boxes);
    let before: Vec<Vec3> = bodies.iter().map(|b| b.vel).collect();
    solver.step(&mut bodies, &mut world, &chars, dt);
    // Those that hit something hard: a thud, deeper for the bigger ones.
    // (Not the one the gravity gun is pulling about.)
    for ((body, was), id) in bodies.iter().zip(before).zip(&ids) {
        let knock = (body.vel - was + Vec3::Y * (GRAVITY * dt)).length();
        if knock > THUD && was.length() > 2.5 && !body.frozen && grip.held() != Some(*id) {
            let size = body.half.max_element() * 2.0;
            sfx.cue(Sound::Thud, Some(body.pos), (knock / 14.0).clamp(0.25, 1.2), (1.1 / size.sqrt()).clamp(0.6, 1.6));
        }
    }

    let limit = current.map_or(f32::NEG_INFINITY, |c| c.fall_limit());
    world.boxes.clear();
    order.clear();
    for (id, body) in ids.into_iter().zip(bodies) {
        let Ok((_, mut cube, mut tf, mut material)) = cubes.get_mut(id) else { continue };
        if body.pos.y < limit {
            commands.entity(id).despawn();
            continue;
        }
        if let Some(assets) = &assets
            && (material.0 == assets.frozen) != body.frozen
        {
            material.0 = if body.frozen { assets.frozen.clone() } else { assets.material.clone() };
        }
        tf.translation = body.pos;
        tf.rotation = body.rot;
        world.boxes.push(body.obb());
        order.push(id);
        cube.0 = body;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn things_stuck_to_cubes_stay_where_they_were_put() {
        // Made a child of the cube, it ends up where it was in the world.
        let turned = Quat::from_euler(EulerRot::YXZ, 0.4, 0.2, -0.3);
        let obb = Body::new(Vec3::new(1.0, 2.0, 3.0), turned, Vec3::splat(1.6), DENSITY).obb();
        let cube = Transform { translation: obb.pos, rotation: obb.rot, scale: Vec3::splat(1.6) };
        let (at, rotation) = (Vec3::new(1.5, 2.9, 3.1), Quat::from_rotation_x(0.7));
        let there = Transform { translation: at, rotation, scale: Vec3::new(0.12, 0.12, 1.0) };
        let back = cube.mul_transform(local(&obb, there));
        assert!(back.translation.distance(there.translation) < 1e-5, "{} not {}", back.translation, there.translation);
        assert!(back.rotation.angle_between(there.rotation) < 1e-4);
        assert!((back.scale - there.scale).length() < 1e-5, "{}", back.scale);
    }
}
