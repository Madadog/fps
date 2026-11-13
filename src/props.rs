//! The props: wooden crates, and the balls, planks, wheels, cones, ramps
//! and the rest from the spawn menu's physics tools, made of crate wood,
//! wood, stone, steel, rubber, ice or foam, simulated by [`crate::physics`].
//! Each frame, once the player and the creatures have moved, they're put
//! where they now are in the simulation (as things props can't move);
//! props get shoved by whoever walked into them and weighed down by whoever
//! stands on them; everything takes a step, the vehicles' wheels and
//! engines pushing them along ([`crate::vehicles`]); and the props tell the
//! collision world where they are now, so that characters and rays meet
//! them. The
//! gravity gun ([`crate::gravity`]) carries them about and freezes them in
//! place (they go pale, like ice). Joints made with the spawn menu's tool
//! hold them to each other or to the world; ropes and springs show.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use bevy::prelude::*;
use rapier3d::prelude::{Collider, ImpulseJointHandle, RigidBodyHandle};

use crate::collision::{CollisionWorld, Obb};
use crate::effects::EffectGizmos;
use crate::enemies::{Creature, CreatureSet};
use crate::gravity::Grip;
use crate::physics::{self, CHARACTER_MASS, Joint, Mover, PUSH_FORCE, Physics, Shape, Stuff};
use crate::player::{GRAVITY, HALF, MoveMode, Player, PlayerSet, RADIUS};
use crate::sfx::{Sfx, Sound};
use crate::vehicles::Ride;
use crate::{CurrentWorld, GameState, MazeEntity};

/// A prop whose speed changes by more than this in a frame (m/s) has hit
/// something hard enough to hear.
const THUD: f32 = 4.5;

/// Light wooden crates (kg/m³): a 1 m cube weighs 30 kg.
pub const DENSITY: f32 = 30.0;

#[derive(Component)]
pub struct Prop {
    pub body: RigidBodyHandle,
    pub shape: Shape,
    pub stuff: Stuff,
}

#[derive(Resource)]
pub struct PropAssets {
    /// Per [`Stuff`]: as it is, and frozen in place.
    looks: Vec<[Handle<StandardMaterial>; 2]>,
}

impl PropAssets {
    fn look(&self, stuff: Stuff, frozen: bool) -> Handle<StandardMaterial> {
        self.looks[stuff as usize][frozen as usize].clone()
    }
}

/// A joint made with the spawn menu's tool: what it is, and what it holds
/// (the second may be the world).
pub struct Join {
    pub handle: ImpulseJointHandle,
    pub kind: Joint,
    pub a: Entity,
    pub b: Option<Entity>,
}

/// The simulation, kept between frames, and what's in it.
#[derive(Resource, Default)]
pub struct Props {
    pub physics: Physics,
    /// Which prop each of [`CollisionWorld::boxes`] is (the first so many;
    /// the vehicles' come after).
    order: Vec<Entity>,
    /// Knocks for the next step: box, point, impulse.
    kicks: Vec<(u32, Vec3, Vec3)>,
    /// Which vehicle each of the boxes after the props' is (as
    /// [`crate::vehicles`] last put them there), and the blows they've
    /// taken since it last looked: whose, where, how hard.
    pub(crate) riders: Vec<Entity>,
    pub(crate) dents: Vec<(Entity, Vec3, f32)>,
    /// Whose each body is.
    owner: HashMap<RigidBodyHandle, Entity>,
    /// The characters' capsules (the player's under None), how long their
    /// middles are and whether they're cylinders; the vehicles' bodies.
    characters: HashMap<Option<Entity>, (RigidBodyHandle, f32, bool)>,
    vehicles: HashMap<Entity, RigidBodyHandle>,
    pub joins: Vec<Join>,
    /// Each prop's speed last frame, to hear knocks by.
    speeds: HashMap<RigidBodyHandle, Vec3>,
    meshes: HashMap<[u32; 4], Handle<Mesh>>,
    /// A new world's surfaces being made on another thread (a big world's
    /// take a while): props hold still until they're in.
    surfaces: Option<Arc<OnceLock<Option<Collider>>>>,
}

impl Props {
    /// How many of [`CollisionWorld::boxes`] are props: the first so many
    /// (the vehicles' come after).
    pub fn count(&self) -> usize {
        self.order.len()
    }

    /// Knock box `body` of [`CollisionWorld::boxes`] at `point`.
    pub fn kick(&mut self, body: u32, point: Vec3, impulse: Vec3) {
        self.kicks.push((body, point, impulse));
    }

    /// A blow of `damage` at `point` to box `body` of
    /// [`CollisionWorld::boxes`]: if it's a vehicle's, the vehicle takes it.
    pub fn dent(&mut self, body: u32, point: Vec3, damage: f32) {
        if let Some(&e) = (body as usize).checked_sub(self.count()).and_then(|k| self.riders.get(k)) {
            self.dents.push((e, point, damage));
        }
    }

    /// The prop that box `body` of [`CollisionWorld::boxes`] is.
    pub fn entity(&self, body: u32) -> Option<Entity> {
        self.order.get(body as usize).copied()
    }

    /// Which of [`CollisionWorld::boxes`] the prop `entity` is.
    pub fn index(&self, entity: Entity) -> Option<u32> {
        self.order.iter().position(|e| *e == entity).map(|k| k as u32)
    }

    /// The mesh for `shape` (made once for each size).
    fn mesh(&mut self, meshes: &mut Assets<Mesh>, shape: Shape) -> Handle<Mesh> {
        let key = match shape {
            Shape::Box(s) => [0, s.x.to_bits(), s.y.to_bits(), s.z.to_bits()],
            Shape::Ball(r) => [1, r.to_bits(), 0, 0],
            Shape::Capsule(r, l) => [2, r.to_bits(), l.to_bits(), 0],
            Shape::Cylinder(r, h) => [3, r.to_bits(), h.to_bits(), 0],
            Shape::Cone(r, h) => [4, r.to_bits(), h.to_bits(), 0],
            Shape::Wedge(s) => [5 | s.x.to_bits() << 3, s.y.to_bits(), s.z.to_bits(), 5],
        };
        self.meshes.entry(key).or_insert_with(|| meshes.add(shape.mesh())).clone()
    }
}

/// `tf` (in the world) as seen from the prop at `obb`, for something stuck
/// to it as its child.
pub fn local(obb: &Obb, tf: Transform) -> Transform {
    let inv = obb.rot.inverse();
    Transform { translation: inv * (tf.translation - obb.pos), rotation: inv * tf.rotation, scale: tf.scale }
}

/// The props' step: after everyone has moved, before anyone shoots.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PhysicsSet;

pub struct PropPlugin;

impl Plugin for PropPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Props>()
            .add_systems(Startup, load)
            .add_systems(Update, simulate.after(PlayerSet).after(CreatureSet).in_set(PhysicsSet))
            .add_systems(Update, draw_joints.after(PhysicsSet));
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let tile = |name: &str| crate::textures::tile(&server, name);
    let (wood, planks, stone, noise) = (tile("crate"), tile("planks"), tile("cobblestone"), tile("noise"));
    let looks = Stuff::ALL
        .map(|stuff| {
            let (texture, tint, rough, metal) = match stuff {
                Stuff::Crate => (&wood, Color::WHITE, 0.85, 0.0),
                Stuff::Wood => (&planks, Color::srgb(0.92, 0.78, 0.6), 0.8, 0.0),
                Stuff::Stone => (&stone, Color::srgb(0.75, 0.74, 0.72), 0.95, 0.0),
                Stuff::Steel => (&noise, Color::srgb(0.62, 0.66, 0.72), 0.35, 0.85),
                Stuff::Rubber => (&noise, Color::srgb(0.85, 0.28, 0.16), 0.9, 0.0),
                Stuff::Ice => (&noise, Color::srgb(0.78, 0.92, 1.0), 0.1, 0.0),
                Stuff::Foam => (&noise, Color::srgb(1.0, 0.86, 0.45), 1.0, 0.0),
            };
            let look = |tint: Color, glow: LinearRgba| StandardMaterial {
                base_color: tint,
                base_color_texture: Some(texture.clone()),
                perceptual_roughness: rough,
                metallic: metal,
                reflectance: 0.25,
                emissive: glow,
                ..default()
            };
            let (ice, t) = (Color::srgb(0.62, 0.82, 1.0).to_linear(), tint.to_linear());
            let icy = Color::from(LinearRgba::rgb(ice.red * t.red, ice.green * t.green, ice.blue * t.blue));
            [materials.add(look(tint, LinearRgba::BLACK)), materials.add(look(icy, LinearRgba::rgb(0.02, 0.05, 0.09)))]
        })
        .to_vec();
    commands.insert_resource(PropAssets { looks });
}

/// A prop: `shape`, made of `stuff`, at `pos` turned `rot`.
#[allow(clippy::too_many_arguments)]
pub fn spawn(
    commands: &mut Commands,
    assets: &PropAssets,
    meshes: &mut Assets<Mesh>,
    props: &mut Props,
    shape: Shape,
    stuff: Stuff,
    pos: Vec3,
    rot: Quat,
) -> Entity {
    let body = props.physics.add(shape, stuff, pos, rot);
    let mesh = props.mesh(meshes, shape);
    let look = (Mesh3d(mesh), MeshMaterial3d(assets.look(stuff, false)));
    let entity = commands.spawn((MazeEntity, Prop { body, shape, stuff }, look, Transform::from_translation(pos).with_rotation(rot))).id();
    props.owner.insert(body, entity);
    entity
}

/// A crate `size` metres on a side.
pub fn spawn_crate(commands: &mut Commands, assets: &PropAssets, meshes: &mut Assets<Mesh>, props: &mut Props, pos: Vec3, rot: Quat, size: f32) -> Entity {
    spawn(commands, assets, meshes, props, Shape::Box(Vec3::splat(size)), Stuff::Crate, pos, rot)
}

/// Puts the characters where they now are in the simulation, and new
/// vehicles in it (making, dropping and switching off what's needed).
/// While it's paused (`still`), the characters are put straight there: the
/// next step mustn't sweep them all the way from where they were.
fn movers(props: &mut Props, player: &Player, creatures: &Query<(Entity, &Creature)>, rides: &mut Query<(Entity, &mut Ride)>, still: bool) {
    let Props { physics, characters, vehicles, .. } = props;
    let mut seen: Vec<Option<Entity>> = Vec::new();
    let mut put = |who: Option<Entity>, body: &Player, solid: bool| {
        let half = if body.mode == MoveMode::Walk { HALF } else { 0.0 };
        let cylinder = body.cylinder;
        let entry = characters.get(&who).copied().filter(|(_, h, c)| *h == half && *c == cylinder);
        let handle = match entry {
            Some((h, ..)) => {
                if still {
                    physics.place(h, body.pos, Quat::IDENTITY);
                } else {
                    physics.move_to(h, body.pos, Quat::IDENTITY);
                }
                h
            }
            None => {
                if let Some((old, ..)) = characters.remove(&who) {
                    physics.remove(old);
                }
                let h = physics.add_mover(Mover::Character { half, radius: RADIUS, cylinder });
                physics.place(h, body.pos, Quat::IDENTITY);
                characters.insert(who, (h, half, cylinder));
                h
            }
        };
        physics.set_solid(handle, solid);
        seen.push(who);
    };
    put(None, player, player.mode != MoveMode::Noclip && player.seat.is_none());
    for (e, c) in creatures.iter() {
        if c.brain.alive() {
            put(Some(e), &c.brain.body, true);
        }
    }
    characters.retain(|who, (h, ..)| {
        let keep = seen.contains(who);
        if !keep {
            physics.remove(*h);
        }
        keep
    });
    let mut here = Vec::new();
    for (e, mut ride) in rides.iter_mut() {
        if ride.v.body.is_none_or(|b| !physics.world.bodies.contains(b)) {
            ride.v.enter(physics);
        }
        if let Some(b) = ride.v.body {
            vehicles.insert(e, b);
        }
        here.push(e);
    }
    vehicles.retain(|e, h| {
        let keep = here.contains(e);
        if !keep {
            physics.remove(*h);
        }
        keep
    });
}

#[allow(clippy::too_many_arguments)]
fn simulate(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    player: Res<Player>,
    creatures: Query<(Entity, &Creature)>,
    mut rides: Query<(Entity, &mut Ride)>,
    mut world: ResMut<CollisionWorld>,
    mut state: ResMut<Props>,
    mut props: Query<(Entity, &Prop, &mut Transform, &mut MeshMaterial3d<StandardMaterial>)>,
    (grip, assets): (Res<Grip>, Option<Res<PropAssets>>),
    mut sfx: ResMut<Sfx>,
    mut removed: RemovedComponents<Prop>,
) {
    let state = &mut *state;
    // A new world: its surfaces (the old props went with the old one), made
    // off to the side.
    if current.as_ref().is_some_and(|c| c.is_changed()) {
        state.physics.put_world(None);
        let (made, tris) = (Arc::new(OnceLock::new()), world.triangles().to_vec());
        let to = made.clone();
        std::thread::spawn(move || {
            let _ = to.set(physics::world_collider(&tris));
        });
        state.surfaces = Some(made);
    }
    if let Some(made) = &state.surfaces
        && let Some(mesh) = made.get()
    {
        state.physics.put_world(mesh.clone());
        state.surfaces = None;
    }
    // Props that went (with the world, or removed): out of the simulation,
    // and the joints that held them.
    let removed: Vec<Entity> = removed.read().collect();
    let gone: Vec<RigidBodyHandle> = state.owner.iter().filter(|(_, e)| removed.contains(e)).map(|(h, _)| *h).collect();
    for h in gone {
        state.owner.remove(&h);
        state.speeds.remove(&h);
        state.physics.remove(h);
    }
    let joints = &state.physics.world.impulse_joints;
    state.joins.retain(|j| joints.get(j.handle).is_some());
    if !game.playing() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    // Paused, nothing moves (but what's knocked keeps the knock for later,
    // and what's spawned meanwhile joins the boxes).
    let still = !game.simulating();
    movers(state, &player, &creatures, &mut rides, still);
    // Touches and knocks name last frame's boxes.
    let order = std::mem::take(&mut state.order);
    let body = |k: u32| order.get(k as usize).and_then(|e| props.get(*e).ok()).map(|(_, p, ..)| p.body);
    for (k, point, impulse) in std::mem::take(&mut state.kicks) {
        if let Some(h) = body(k) {
            state.physics.kick(h, point, impulse);
        }
    }
    for (_, p, ..) in &props {
        state.physics.clear_pushes(p.body);
    }
    if player.mode != MoveMode::Noclip && player.seat.is_none() && !still {
        physics::press(&mut state.physics, &player.touches, body, CHARACTER_MASS, PUSH_FORCE, dt);
    }
    for (_, creature) in creatures.iter().filter(|(_, c)| c.brain.alive() && !still) {
        physics::press(&mut state.physics, &creature.brain.body.touches, body, CHARACTER_MASS * 0.75, PUSH_FORCE * 0.6, dt);
    }
    if state.surfaces.is_none() && !still {
        // The vehicles' wheels and engines push them before each step.
        let water = world.water;
        let mut rides: Vec<Mut<Ride>> = rides.iter_mut().map(|(_, r)| r).collect();
        state.physics.step_with(dt, |physics, h| {
            for ride in rides.iter_mut() {
                let (c, driven) = (ride.controls, ride.driven);
                ride.v.step(physics, water, c, driven, h);
            }
        });
        for ride in rides.iter_mut() {
            ride.v.follow(&state.physics);
        }
    }

    let limit = current.map_or(f32::NEG_INFINITY, |c| c.fall_limit());
    world.boxes.clear();
    world.skip = 0..0;
    for (id, prop, mut tf, mut material) in &mut props {
        let Some(solid) = state.physics.solid(prop.body, prop.shape) else { continue };
        if solid.pos.y < limit {
            commands.entity(id).despawn();
            continue;
        }
        // Those that hit something hard: a thud, deeper for the bigger ones.
        // (Not the one the gravity gun is pulling about.)
        let frozen = state.physics.frozen(prop.body);
        let was = state.speeds.insert(prop.body, solid.vel).unwrap_or(solid.vel);
        let knock = (solid.vel - was + Vec3::Y * (GRAVITY * dt)).length();
        if knock > THUD && was.length() > 2.5 && !frozen && !still && grip.held() != Some(id) {
            let size = prop.shape.size();
            sfx.cue(Sound::Thud, Some(solid.pos), (knock / 14.0).clamp(0.25, 1.2), (1.1 / size.sqrt()).clamp(0.6, 1.6));
        }
        if let Some(assets) = &assets {
            let look = assets.look(prop.stuff, frozen);
            if material.0 != look {
                material.0 = look;
            }
        }
        (tf.translation, tf.rotation) = (solid.pos, solid.rot);
        world.boxes.push(solid);
        state.order.push(id);
    }
}

/// Ropes and springs, always; while the spawn menu's open, the other joints
/// too: welds, hinges with their axles, sliders with their rails, balls.
fn draw_joints(mut gizmos: Gizmos<EffectGizmos>, game: Res<GameState>, props: Res<Props>) {
    let rope = Color::srgb(0.78, 0.66, 0.42);
    let marks = Color::srgba(1.0, 0.85, 0.3, 0.8);
    for j in &props.joins {
        let Some((a, b)) = props.physics.joint_ends(j.handle) else { continue };
        match j.kind {
            Joint::Rope => {
                // Hanging a little when slack.
                let slack = props.physics.world.impulse_joints.get(j.handle).map_or(0.0, |r| {
                    let length = r.data.limits(rapier3d::prelude::JointAxis::LinX).map_or(0.0, |l| l.max);
                    (length - a.distance(b)).max(0.0)
                });
                let sag = |t: f32| Vec3::NEG_Y * (slack * 0.5 * 4.0 * t * (1.0 - t));
                for k in 0..8 {
                    let (t0, t1) = (k as f32 / 8.0, (k + 1) as f32 / 8.0);
                    gizmos.line(a.lerp(b, t0) + sag(t0), a.lerp(b, t1) + sag(t1), rope);
                }
            }
            Joint::Spring => {
                // A zigzag.
                let along = b - a;
                let side = along.any_orthonormal_vector() * 0.08;
                let n = 14;
                let mut prev = a;
                for k in 1..=n {
                    let t = k as f32 / n as f32;
                    let wiggle = if k == n { Vec3::ZERO } else if k % 2 == 0 { side } else { -side };
                    let p = a + along * t + wiggle;
                    gizmos.line(prev, p, Color::srgb(0.75, 0.78, 0.82));
                    prev = p;
                }
            }
            _ if !game.spawn_menu => {}
            Joint::Hinge | Joint::Motor | Joint::Slider => {
                let axis = props.physics.joint_axis(j.handle).unwrap_or(Vec3::Y);
                if j.kind == Joint::Slider {
                    gizmos.line(b - axis * 0.6, b + axis * 0.6, marks);
                } else {
                    gizmos.circle(Isometry3d::new(b, Quat::from_rotation_arc(Vec3::Z, axis)), 0.15, marks);
                    gizmos.line(b, b + axis * 0.3, marks);
                }
            }
            Joint::Ball => {
                gizmos.sphere(Isometry3d::from_translation(b), 0.08, marks);
            }
            Joint::Weld => {
                gizmos.cross(Isometry3d::from_translation(b), 0.12, marks);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::Form;

    #[test]
    fn things_stuck_to_props_stay_where_they_were_put() {
        // Made a child of the prop, it ends up where it was in the world.
        let turned = Quat::from_euler(EulerRot::YXZ, 0.4, 0.2, -0.3);
        let obb = Obb { pos: Vec3::new(1.0, 2.0, 3.0), rot: turned, half: Vec3::splat(0.8), vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form: Form::Cuboid };
        let prop = Transform { translation: obb.pos, rotation: obb.rot, scale: Vec3::ONE };
        let (at, rotation) = (Vec3::new(1.5, 2.9, 3.1), Quat::from_rotation_x(0.7));
        let there = Transform { translation: at, rotation, scale: Vec3::new(0.12, 0.12, 1.0) };
        let back = prop.mul_transform(local(&obb, there));
        assert!(back.translation.distance(there.translation) < 1e-5, "{} not {}", back.translation, there.translation);
        assert!(back.rotation.angle_between(there.rotation) < 1e-4);
        assert!((back.scale - there.scale).length() < 1e-5, "{}", back.scale);
    }
}
