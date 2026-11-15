//! Ragdolls: a creature killed by a blow that doesn't tear it apart (see
//! [`crate::enemies::GIBS`]) falls limp instead of flying to pieces. Each
//! part of its model becomes a box-shaped body in the physics
//! ([`Physics::add_limb`]), as big as the part's mesh and together about as
//! heavy as the creature, hung from the part it hangs from in the model by
//! a ball joint that lets it swing so far either way ([`Physics::hang`]);
//! glowing bits (eyes and the like) stay fixed on the part they're on. The
//! parts meet the world, props and vehicles, not characters nor each other,
//! and start off going as the creature was.
//!
//! The body is a corpse of its own (copies of the parts' meshes following
//! the bodies), so the creature can go as it always has. It lies a while
//! ([`LIFE`]) and then shrinks away. Its parts count against the pieces kept
//! ([`Gibs`]), and no more than [`MOST`] lie about at once: past either, the
//! creature flies apart instead. With sprites (3D models off) there are no
//! ragdolls.

use bevy::prelude::*;
use rapier3d::prelude::RigidBodyHandle;

use crate::effects::Gibs;
use crate::physics::Physics;
use crate::props::{PhysicsSet, Props};
use crate::{GameState, MazeEntity};

/// How many corpses may lie about at once.
pub const MOST: usize = 20;
/// How long a corpse lies before it shrinks away (s, between these), and
/// how long that takes.
pub const LIFE: (f32, f32) = (6.0, 9.0);
const SHRINK: f32 = 0.5;
/// How far a part may swing from its parent's way (radians, each way about
/// each axis), and how fast any part may go (m/s: thin ones mustn't pass
/// through walls).
const SWING: f32 = 0.9;
const FASTEST: f32 = 25.0;

/// A part of a model going limp: how it looks, where it's drawn (its
/// global transform), the middle and half size of its mesh in its own
/// frame, which part it hangs from (by index; none: the root), and whether
/// it stays fixed on that one rather than swinging (glowing bits).
pub struct Limb {
    pub look: (Mesh3d, MeshMaterial3d<StandardMaterial>),
    pub global: GlobalTransform,
    pub centre: Vec3,
    pub half: Vec3,
    pub parent: Option<usize>,
    pub fixed: bool,
}

/// One part of a corpse, drawn as its body is: the entity, its body, and
/// where the entity is from the body.
struct Piece {
    entity: Entity,
    body: RigidBodyHandle,
    offset: Transform,
}

struct Corpse {
    pieces: Vec<Piece>,
    bodies: Vec<RigidBodyHandle>,
    age: f32,
    life: f32,
}

/// The corpses lying about.
#[derive(Resource, Default)]
pub struct Ragdolls {
    corpses: Vec<Corpse>,
}

impl Ragdolls {
    pub fn count(&self) -> usize {
        self.corpses.len()
    }
}

pub struct RagdollPlugin;

impl Plugin for RagdollPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ragdolls>().add_systems(Update, follow.after(PhysicsSet));
    }
}

/// A corpse of `limbs` (`mass` heavy all told, going at `vel`), if there's
/// room for one: else false, and nothing's made.
pub fn corpse(commands: &mut Commands, physics: &mut Physics, ragdolls: &mut Ragdolls, gibs: &mut Gibs, limbs: Vec<Limb>, mass: f32, vel: Vec3) -> bool {
    if limbs.is_empty() || ragdolls.count() >= MOST || gibs.budget(limbs.len()) < limbs.len() {
        return false;
    }
    gibs.spend(limbs.len());
    // Each part's share of the weight, by how big its box is.
    let size = |l: &Limb| {
        let (scale, ..) = l.global.to_scale_rotation_translation();
        (l.half * scale.abs()).max(Vec3::splat(0.02))
    };
    let volume: f32 = limbs.iter().filter(|l| !l.fixed).map(|l| size(l).x * size(l).y * size(l).z).sum::<f32>().max(1e-6);
    // Each limb's body (a fixed one rides on its parent's), in order: a
    // part's parent always comes before it.
    let mut bodies: Vec<RigidBodyHandle> = Vec::with_capacity(limbs.len());
    let mut own = Vec::new();
    let mut pieces = Vec::with_capacity(limbs.len());
    for l in &limbs {
        let (scale, rot, at) = l.global.to_scale_rotation_translation();
        let middle = at + rot * (l.centre * scale);
        let parent = l.parent.and_then(|p| bodies.get(p).copied());
        let body = match (l.fixed, parent) {
            (true, Some(p)) => p,
            _ => {
                let half = size(l);
                let body = physics.add_limb(middle, rot, half, mass * half.x * half.y * half.z / volume, vel);
                // Hung where it meets its parent: its own origin in the model.
                if let Some(p) = parent {
                    physics.hang(p, body, at, SWING);
                }
                own.push(body);
                body
            }
        };
        bodies.push(body);
        // Drawn from the body's middle (its parent's, for a fixed one).
        let (pos, turn) = physics.pose(body).unwrap_or((middle, rot));
        let placed = Transform::from_translation(at).with_rotation(rot).with_scale(scale);
        let offset = Transform::from_translation(pos).with_rotation(turn).compute_affine().inverse() * placed.compute_affine();
        let entity = commands.spawn((MazeEntity, l.look.clone(), placed, Visibility::default())).id();
        pieces.push(Piece { entity, body, offset: Transform::from_matrix(offset.into()) });
    }
    let life = LIFE.0 + (LIFE.1 - LIFE.0) * ((pieces.len() as f32 * 0.618).fract());
    ragdolls.corpses.push(Corpse { pieces, bodies: own, age: 0.0, life });
    true
}

/// The corpses' parts drawn where their bodies are; old ones shrink away,
/// and go (bodies and all); those gone with the world (a new one) take
/// their bodies with them.
fn follow(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    mut ragdolls: ResMut<Ragdolls>,
    mut props: ResMut<Props>,
    mut transforms: Query<&mut Transform>,
) {
    let dt = if game.simulating() { time.delta_secs() } else { 0.0 };
    let physics = &mut props.physics;
    ragdolls.corpses.retain_mut(|c| {
        c.age += dt;
        let lost = c.pieces.iter().any(|p| transforms.get(p.entity).is_err());
        let shrink = ((c.life + SHRINK - c.age) / SHRINK).clamp(0.0, 1.0);
        if lost || shrink <= 0.0 {
            for p in &c.pieces {
                commands.entity(p.entity).try_despawn();
            }
            for &b in &c.bodies {
                physics.remove(b);
            }
            return false;
        }
        for &b in &c.bodies {
            physics.cap_speed(b, FASTEST);
        }
        for p in &c.pieces {
            let (Some((pos, rot)), Ok(mut tf)) = (physics.pose(p.body), transforms.get_mut(p.entity)) else { continue };
            let mut placed = Transform::from_translation(pos).with_rotation(rot).mul_transform(p.offset);
            placed.scale *= shrink.max(1e-4);
            *tf = placed;
        }
        true
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A walker-like rig standing at `at`: a torso, a head on it, two arms
    /// and two legs hanging from it; eyes fixed on the head.
    fn walker(at: Vec3) -> Vec<Limb> {
        let part = |parent: Option<usize>, pos: Vec3, half: Vec3, fixed: bool| Limb {
            look: (Mesh3d(Handle::default()), MeshMaterial3d(Handle::default())),
            global: GlobalTransform::from(Transform::from_translation(at + pos)),
            centre: Vec3::Y * -half.y,
            half,
            parent,
            fixed,
        };
        vec![
            part(None, Vec3::new(0.0, 1.4, 0.0), Vec3::new(0.2, 0.3, 0.12), false),
            part(Some(0), Vec3::new(0.0, 1.75, 0.0), Vec3::new(0.12, 0.12, 0.12), false),
            part(Some(1), Vec3::new(0.05, 1.9, -0.12), Vec3::splat(0.02), true),
            part(Some(0), Vec3::new(-0.28, 1.35, 0.0), Vec3::new(0.05, 0.3, 0.05), false),
            part(Some(0), Vec3::new(0.28, 1.35, 0.0), Vec3::new(0.05, 0.3, 0.05), false),
            part(Some(0), Vec3::new(-0.1, 0.8, 0.0), Vec3::new(0.07, 0.4, 0.07), false),
            part(Some(0), Vec3::new(0.1, 0.8, 0.0), Vec3::new(0.07, 0.4, 0.07), false),
        ]
    }

    #[test]
    fn a_corpse_falls_onto_the_floor_in_one_piece_and_goes() {
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(Ragdolls::default());
        let mut props = Props::default();
        let floor = [[Vec3::new(-20.0, 0.0, -20.0), Vec3::new(20.0, 0.0, 20.0), Vec3::new(20.0, 0.0, -20.0)], [Vec3::new(-20.0, 0.0, -20.0), Vec3::new(-20.0, 0.0, 20.0), Vec3::new(20.0, 0.0, 20.0)]];
        props.physics.set_world(&floor);
        w.insert_resource(props);
        let mut gibs = Gibs::new(400);
        // Dropped from a metre up, going sideways a little.
        let made = w
            .run_system_once(move |mut commands: Commands, mut props: ResMut<Props>, mut ragdolls: ResMut<Ragdolls>| {
                corpse(&mut commands, &mut props.physics, &mut ragdolls, &mut gibs, walker(Vec3::Y), 75.0, Vec3::X * 2.0)
            })
            .unwrap();
        assert!(made);
        let step = |w: &mut World, frames: usize| {
            for _ in 0..frames {
                w.resource_mut::<Props>().physics.step(1.0 / 60.0);
                w.run_system_once(follow).unwrap();
            }
        };
        step(&mut w, 240);
        // At rest on the floor: nothing below it, nothing flung off, every
        // joint holding its parts together.
        let pieces: Vec<(Vec3, Vec3)> = {
            let r = w.resource::<Ragdolls>();
            let props = w.resource::<Props>();
            r.corpses[0].bodies.iter().map(|b| (props.physics.pose(*b).unwrap().0, props.physics.velocity_at(*b, props.physics.pose(*b).unwrap().0))).collect()
        };
        for (k, (at, vel)) in pieces.iter().enumerate() {
            assert!(at.y > -0.02 && at.y < 0.6, "part {k} at {at}");
            assert!(vel.length() < 0.3, "part {k} still going at {vel}");
            assert!(at.distance(pieces[0].0) < 1.3, "part {k} flung off to {at} (torso at {})", pieces[0].0);
        }
        // Gone after its time, bodies and all.
        step(&mut w, (LIFE.1 * 60.0) as usize + 60);
        assert_eq!(w.resource::<Ragdolls>().count(), 0);
        assert_eq!(w.resource::<Props>().physics.world.bodies.len(), 1, "bodies left behind");
    }
}
