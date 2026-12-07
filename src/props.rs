//! The props: wooden crates, and the balls, planks, wheels, cones, ramps
//! and the rest from the spawn menu's physics tools, made of crate wood,
//! wood, stone, steel, rubber, ice or foam, simulated by [`crate::physics`].
//! Each frame, once the player and the creatures have moved, they're put
//! where they now are in the simulation (as things props can't move);
//! props get shoved by whoever walked into them and weighed down by whoever
//! stands on them; everything takes a step, the vehicles' wheels and
//! engines pushing them along ([`crate::vehicles`]); and the props tell the
//! collision world where they are now, so that characters and rays meet
//! them. A prop is hurt by how suddenly its speed changes (thrown into a
//! wall, rammed); one going fast into another prop or a vehicle hurts that
//! too, as fast as they closed and as heavy as the two are ([`strike`]), so
//! a heavy block or a car that it hardly moves still takes the blow. The
//! gravity gun ([`crate::gravity`]) carries them about and freezes them in
//! place (they go pale, like ice). Joints made with the spawn menu's tool
//! hold them to each other, to the vehicles, the creatures or the world (or
//! vehicles and creatures to each other, or to the world); ropes and
//! springs show.
//!
//! A creature moves itself, not the simulation, so a joint holds a body
//! standing in for it ([`Physics::add_stand_in`]: as heavy as it is, meeting
//! nothing, not turning): each step, that's put where the creature was
//! after the last and set going as the creature has moved itself since;
//! whatever the joints do to it in the step (holding it back, pulling it
//! along, pulling what's joined to it along instead) is then done to the
//! creature ([`crate::enemies::Brain::pulled`]): a creature roped to a post
//! walks no further than the rope, one roped to a car is dragged off behind
//! it (yanked hard, or dragged faster than it would go, it's knocked down,
//! and lies as a ragdoll, its joints holding the ragdoll's root while it
//! lies), one welded to the world stays where it is, and a crate welded to
//! one goes where it goes. A joined creature doesn't get into a vehicle;
//! put somewhere else entirely (fallen off the world and back), its joints
//! come off.
//!
//! How Rapier simulates is the menu's Physics page's ([`PhysicsSettings`]),
//! put to the simulation as soon as it changes; and how it's going is kept
//! for the page to show ([`PhysicsReadout`]).
//!
//! Some worlds are built with props of their own ([`crate::structures`]):
//! made with the world (and gone with it, not counted as spawned), and what
//! stands is put to sleep once the world's surfaces are in.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, OnceLock};

use bevy::prelude::*;
use rapier3d::prelude::{Collider, ImpulseJointHandle, RigidBodyHandle};

use crate::collision::{CollisionWorld, Obb};
use crate::effects::EffectGizmos;
use crate::enemies::{Creature, CreatureSet};
use crate::gravity::Grip;
use crate::physics::{self, CHARACTER_MASS, Joint, Mover, PUSH_FORCE, Physics, PhysicsSettings, Shape, Stuff, Timings};
use crate::prop_looks::{self, PropMaterial, PropTiles, TileArray};
use crate::player::{gee, HALF, MoveMode, Player, PlayerSet, RADIUS};
use crate::sfx::{Sfx, Sound};
use crate::structures::Piece;
use crate::vehicles::Ride;
use crate::{CurrentWorld, GameState, Level, MazeEntity, MenuTab};

/// A prop whose speed changes by more than this in a frame (m/s) has hit
/// something hard enough to hear; by more than this, hard enough to hurt it
/// (so much for each (m/s)² over), if it can break: a crate thrown by the
/// gravity gun straight into a wall takes a little over half what it can.
const THUD: f32 = 4.5;
const KNOCK_SAFE: f32 = 9.0;
const KNOCK_HARM: f32 = 0.15;
/// How many fragments a broken prop (not a crate) comes apart into: so
/// many, and so many more for each metre of its size, up to so many.
const FRAGMENTS: (f32, f32, usize) = (2.0, 5.0, 14);
/// A crate's walls are so thick for each metre of its smallest side,
/// within these (m).
const WALL: (f32, f32, f32) = (0.06, 0.015, 0.1);
/// Ways each shape may break, to pick from at random.
const WAYS: u64 = 3;

/// Light wooden crates (kg/m³): a 1 m cube weighs 30 kg.
pub const DENSITY: f32 = 30.0;
/// A prop going at least this much faster (m/s) into another prop, or a
/// vehicle, than it's going hurts it, so much for each m/s more (for a
/// light crate's weight: see [`strike`]), up to so much.
const STRIKE: (f32, f32, f32) = (6.0, 3.0, 400.0);

/// What a prop going `closing` m/s into another prop or a vehicle does to
/// it, the two weighing `mass` (kg) together, as one body (each against the
/// other: as heavy as the prop, against something much heavier): more the
/// heavier, by its square root, as against a 1 m crate's 30 kg.
pub fn strike(closing: f32, mass: f32) -> f32 {
    if closing <= STRIKE.0 || mass <= 0.0 {
        return 0.0;
    }
    ((closing - STRIKE.0) * STRIKE.1 * (mass / DENSITY).sqrt()).min(STRIKE.2)
}

/// The colour of the bits that fly off something made of `stuff`, shot
/// or broken (sRGB): its own, as it looks.
pub fn chip(stuff: Stuff) -> [u8; 3] {
    match stuff {
        Stuff::Crate => [172, 124, 72],
        Stuff::Wood => [196, 150, 104],
        Stuff::Stone => [150, 148, 143],
        Stuff::Steel => [138, 146, 158],
        Stuff::Rubber => [190, 62, 38],
        Stuff::Ice => [196, 230, 255],
        Stuff::Foam => [250, 218, 122],
    }
}

#[derive(Component)]
pub struct Prop {
    pub body: RigidBodyHandle,
    pub shape: Shape,
    pub stuff: Stuff,
    /// How much more it can take before it breaks (if it can: see
    /// [`Stuff::strength`]).
    pub health: f32,
}

impl Prop {
    /// What a `shape` of `stuff` can take: its stuff's strength for each
    /// metre of its size (infinite if it doesn't break).
    pub fn toughness(shape: Shape, stuff: Stuff) -> f32 {
        stuff.strength().map_or(f32::INFINITY, |s| s * shape.volume().cbrt())
    }
}

/// A piece of a broken prop (a crate's wall, a fragment of anything else):
/// a prop itself while it lasts (it falls and slides and piles up on the
/// rest, is knocked about and picked up), that goes as pieces that are
/// only seen do ([`crate::effects::Debris`]): after a while, shrinking
/// away; or in splinters (those only seen), hurt at all.
#[derive(Component)]
pub struct Scrap {
    age: f32,
    life: f32,
    /// Until it's this old (s) nothing breaks it: a piece of what a blast
    /// broke isn't broken again by the same blast, or by landing from it.
    sturdy: f32,
    /// What it breaks into, hurt at all.
    of: Splinters,
}

/// What a scrap breaks into: as the piece it is of those its prop came
/// apart into ([`ShardLook::splinters`]); or, a piece of something else (a
/// vehicle's wreck: [`Props::scrap`]), the fragments made for it.
enum Splinters {
    Shard(Arc<Vec<ShardLook>>, usize),
    Made(Arc<Vec<Splinter>>),
}

/// A fragment of a scrap that's a piece of something other than a prop: how
/// it looks, where its middle is from the scrap's (in the scrap's frame),
/// how far it reaches, and how its mesh is placed from its own middle
/// (the mesh is made in whatever frame the thing it's a piece of was: a
/// vehicle's, the world's).
pub struct Splinter {
    pub mesh: Handle<Mesh>,
    pub material: Handle<StandardMaterial>,
    pub middle: Vec3,
    pub half: Vec3,
    pub placed: Transform,
}

/// No more scraps than this lie about at once: a prop broken with as many
/// about already breaks into pieces that are only seen.
const SCRAPS: usize = 96;
/// How long a scrap that's a piece of a wreck takes no harm (s).
const STURDY: f32 = 1.5;
/// A scrap bigger than [`SPLINTERS`].0 (m, its longest side) breaks into
/// .1 fragments of itself, a smaller one into .2.
const SPLINTERS: (f32, usize, usize) = (0.5, 3, 2);

#[derive(Resource)]
pub struct PropAssets {
    /// Per [`Stuff`]: as it is, and frozen in place (see
    /// [`crate::prop_looks`]).
    looks: Vec<[Handle<PropMaterial>; 2]>,
    /// Per [`Stuff`]: broken open, plain, in its colour.
    inner: Vec<Handle<StandardMaterial>>,
}

impl PropAssets {
    pub(crate) fn look(&self, stuff: Stuff, frozen: bool) -> Handle<PropMaterial> {
        self.looks[stuff as usize][frozen as usize].clone()
    }

    /// Looks of nothing, for tests that make props.
    #[cfg(test)]
    pub(crate) fn blank() -> PropAssets {
        PropAssets { looks: Stuff::ALL.iter().map(|_| [Handle::default(), Handle::default()]).collect(), inner: vec![Handle::default(); Stuff::ALL.len()] }
    }
}

/// A joint made with the spawn menu's tool: what it is, and what it holds,
/// props, vehicles or creatures (the second may be the world).
pub struct Join {
    pub handle: ImpulseJointHandle,
    pub kind: Joint,
    pub a: Entity,
    pub b: Option<Entity>,
}

/// A creature held by joints, as the simulation has it: a body standing in
/// for it ([`Physics::add_stand_in`]), and where the creature was after the
/// last step (put back there for each step, going as the creature has
/// moved itself since: [`tether`]); how fast it was set going for this
/// one, if it was (none: it's being carried, by a vehicle it's in or by
/// its ragdoll); lying limp, its ragdoll's root, and where the stand-in is
/// seen from it (it's kept there: its joints hold the root meanwhile,
/// [`Props::swapped`]).
struct StandIn {
    body: RigidBodyHandle,
    last: Vec3,
    given: Option<Vec3>,
    limp: Option<(RigidBodyHandle, rapier3d::prelude::Pose)>,
}

/// Further than this (m) from where it was after the last step, a creature
/// has been put somewhere else entirely (fallen off the world and back):
/// its joints come off. (With warps about, further than a warp's end is
/// taken to have moved in a frame, [`crate::warps::JUMP`]: it went through
/// one, and what held it can't follow it.)
const JUMP: f32 = 10.0;

/// What went through a warp in the simulation ([`Props::warped`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Went {
    Prop(Entity),
    Vehicle(Entity),
    /// A ragdoll, by whose it is (none: a corpse's).
    Ragdoll(Option<crate::ragdoll::Owner>),
    /// A warp's end (a framed one that falls), through another pair.
    Warp(Entity),
}

/// A speed kept for each of the simulation's bodies that has one, found by the body's slot in the simulation's
/// arena and told from another body's there before it by its generation: every prop's is read and written
/// every frame, and that's with no hashing.
#[derive(Default)]
struct Speeds(Vec<Option<(u32, Vec3)>>);

impl Speeds {
    fn get_mut(&mut self, body: RigidBodyHandle) -> Option<&mut Vec3> {
        let (slot, generation) = body.into_raw_parts();
        self.0.get_mut(slot as usize)?.as_mut().filter(|(g, _)| *g == generation).map(|(_, v)| v)
    }

    /// `body`'s is `vel` from now on: what it was, if it had one.
    fn insert(&mut self, body: RigidBodyHandle, vel: Vec3) -> Option<Vec3> {
        let (slot, generation) = body.into_raw_parts();
        if self.0.len() <= slot as usize {
            self.0.resize(slot as usize + 1, None);
        }
        self.0[slot as usize].replace((generation, vel)).filter(|(g, _)| *g == generation).map(|(_, v)| v)
    }

    fn remove(&mut self, body: RigidBodyHandle) {
        if self.get_mut(body).is_some() {
            self.0[body.into_raw_parts().0 as usize] = None;
        }
    }
}

/// The simulation, kept between frames, and what's in it.
#[derive(Resource, Default)]
pub struct Props {
    pub physics: Physics,
    /// Which prop each of [`CollisionWorld::boxes`] is (the first so many;
    /// the vehicles' come after).
    order: Vec<Entity>,
    /// And what each of those is made of.
    stuffs: Vec<Stuff>,
    /// Knocks for the next step: box, point, impulse.
    kicks: Vec<(u32, Vec3, Vec3)>,
    /// Which vehicle each of the boxes after the props' is (as
    /// [`crate::vehicles`] last put them there), and the blows they've
    /// taken since it last looked: whose, where, how hard.
    pub(crate) riders: Vec<Entity>,
    pub(crate) dents: Vec<(Entity, Vec3, f32)>,
    /// Which warp's end each of the boxes after the vehicles' is a bar of
    /// the frame of (as [`crate::warps`] last put them there).
    pub(crate) frames: Vec<Entity>,
    /// Blows the props have taken since they were last looked at: which,
    /// where, which way and how hard it threw (m/s), how much it did.
    hits: Vec<(Entity, Vec3, Vec3, f32)>,
    /// Those to be broken outright ([`Props::smash`]), and which way their
    /// pieces go.
    smashed: Vec<(Entity, Vec3)>,
    shattered: Vec<(Entity, Vec3)>,
    /// What went through a warp in this frame's steps, and how (see
    /// [`Physics::step_with`]): filled by [`simulate`], emptied as it
    /// begins. A prop, a vehicle or a warp's end by its entity, a ragdoll
    /// by whose it is, each once (all of what's joined together through
    /// one by the same passage).
    pub warped: Vec<(Went, crate::procedural::warp::Passage)>,
    /// Whose each body is.
    owner: HashMap<RigidBodyHandle, Entity>,
    /// The characters' capsules (the player's under None), how long their
    /// middles are and whether they're cylinders; the vehicles' bodies.
    characters: HashMap<Option<Entity>, (RigidBodyHandle, f32, bool)>,
    vehicles: HashMap<Entity, RigidBodyHandle>,
    pub joins: Vec<Join>,
    /// The creatures held by joints; and the joints holding those lying
    /// limp, each copied to hold its ragdoll's root instead meanwhile (see
    /// [`Physics::swap_joint`]): the copy, and the bodies it holds.
    stand_ins: HashMap<Entity, StandIn>,
    swapped: HashMap<ImpulseJointHandle, (ImpulseJointHandle, [RigidBodyHandle; 2])>,
    /// Each prop's speed last frame, to hear knocks by.
    speeds: Speeds,
    meshes: HashMap<([u32; 4], Stuff), Handle<Mesh>>,
    shards: HashMap<([u32; 4], Stuff, Way), Arc<Vec<ShardLook>>>,
    /// How many scraps lie about (as of the last frame's breaking).
    lying: usize,
    /// A new world's surfaces being made on another thread (a big world's
    /// take a while): props hold still until they're in.
    surfaces: Option<Arc<OnceLock<(Plots, Plots)>>>,
    /// Blows to the world's own triangles and blasts, this frame, for what
    /// of the world takes harm ([`Props::harm_world`], [`Props::blast_world`]).
    pub struck: Vec<(u32, Vec3, Vec3, f32)>,
    pub blasts: Vec<(Vec3, f32, f32)>,
}

/// The world's surfaces as the simulation has them: a mesh for each plot
/// (see [`physics::world_colliders`]). (There are two lots: the ground's
/// and the rest's, and those of what stands on its own.)
type Plots = Vec<(IVec2, Collider)>;

impl Props {
    /// How many of [`CollisionWorld::boxes`] are props: the first so many
    /// (the vehicles' come after).
    pub fn count(&self) -> usize {
        self.order.len()
    }

    /// Whether a new world's surfaces are still being made (the simulation
    /// hasn't them yet: what's changed of the world meanwhile has to wait
    /// for them, see [`crate::edit`]).
    pub fn making(&self) -> bool {
        self.surfaces.is_some()
    }

    /// Fix the prop `entity` where it is, as the gravity gun freezes one
    /// (for a scripted run's walls: see [`crate::debug`]).
    pub fn fix(&mut self, entity: Entity) {
        if let Some(body) = self.owner.iter().find_map(|(b, e)| (*e == entity).then_some(*b)) {
            self.physics.freeze(body, true);
        }
    }

    /// Set the body `body` going at `vel` by hand (thrown or put down by the
    /// gravity gun or the hands). A prop's knocks are reckoned from that:
    /// it's hurt by what it hits, not by being thrown.
    /// The prop `entity` made to bounce by `bounce` ([`Physics::set_bounce`]).
    pub fn set_bounce(&mut self, entity: Entity, bounce: f32) {
        if let Some((&body, _)) = self.owner.iter().find(|(_, e)| **e == entity) {
            self.physics.set_bounce(body, bounce);
        }
    }

    pub fn set_going(&mut self, body: RigidBodyHandle, vel: Vec3) {
        if let Some(b) = self.physics.world.bodies.get_mut(body) {
            b.set_linvel(vel, true);
        }
        if let Some(was) = self.speeds.get_mut(body) {
            *was = vel;
        }
    }

    /// Knock box `body` of [`CollisionWorld::boxes`] at `point`.
    pub fn kick(&mut self, body: u32, point: Vec3, impulse: Vec3) {
        self.kicks.push((body, point, impulse));
    }

    /// A blow of `damage` at `point` to box `body` of
    /// [`CollisionWorld::boxes`]: if it's a vehicle's, the vehicle takes it.
    pub fn dent(&mut self, body: u32, point: Vec3, damage: f32) {
        self.harm(body, point, Vec3::ZERO, damage);
    }

    /// A blow of `damage` at `point` to triangle `tri` of the world's,
    /// along `blow` (m/s): for whatever of the world takes harm (a tree:
    /// [`crate::trees`]) to take, if it's a triangle of that.
    pub fn harm_world(&mut self, tri: Option<u32>, point: Vec3, blow: Vec3, damage: f32) {
        if let Some(tri) = tri.filter(|_| damage > 0.0 && self.struck.len() < 256) {
            self.struck.push((tri, point, blow, damage));
        }
    }

    /// A blast at `at` reaching `radius`, of `damage` at its middle:
    /// likewise.
    pub fn blast_world(&mut self, at: Vec3, radius: f32, damage: f32) {
        if self.blasts.len() < 64 {
            self.blasts.push((at, radius, damage));
        }
    }

    /// A blow of `damage` at `point` to box `body` of
    /// [`CollisionWorld::boxes`], throwing along `blow` (m/s): a vehicle
    /// takes it, and so does a prop (which may break: [`break_props`]).
    pub fn harm(&mut self, body: u32, point: Vec3, blow: Vec3, damage: f32) {
        if let Some(e) = self.vehicle(body) {
            self.dents.push((e, point, damage));
        } else if let Some(e) = self.entity(body) {
            self.hits.push((e, point, blow, damage));
        }
    }


    /// The prop `entity` broken now, whatever it's made of and whether or
    /// not props break ([`break_props`]), its pieces thrown along `blow`
    /// (m/s): only seen, all of them (nothing of it is left in the way).
    pub fn smash(&mut self, entity: Entity, blow: Vec3) {
        self.smashed.push((entity, blow));
    }

    /// The prop `entity` broken now as it breaks when it's hurt enough
    /// (its pieces lying about a while, in the way), whether or not props
    /// break.
    pub fn shatter(&mut self, entity: Entity, blow: Vec3) {
        self.shattered.push((entity, blow));
    }

    /// The prop that box `body` of [`CollisionWorld::boxes`] is.
    pub fn entity(&self, body: u32) -> Option<Entity> {
        self.order.get(body as usize).copied()
    }

    /// What the prop that box `body` of [`CollisionWorld::boxes`] is is
    /// made of (not a prop: none).
    pub fn stuff(&self, body: u32) -> Option<Stuff> {
        self.stuffs.get(body as usize).copied()
    }

    /// Which of [`CollisionWorld::boxes`] are the vehicle `entity`'s.
    pub fn boxes_of(&self, entity: Entity) -> Option<std::ops::Range<usize>> {
        let first = self.riders.iter().position(|o| *o == entity)?;
        let many = self.riders[first..].iter().take_while(|o| **o == entity).count();
        Some(self.count() + first..self.count() + first + many)
    }

    /// The vehicle box `body` of [`CollisionWorld::boxes`] is one of.
    pub fn vehicle(&self, body: u32) -> Option<Entity> {
        (body as usize).checked_sub(self.count()).and_then(|k| self.riders.get(k)).copied()
    }

    /// The warp's end box `body` of [`CollisionWorld::boxes`] is a bar of
    /// the frame of (those come after the vehicles').
    #[allow(dead_code)]
    pub fn warp(&self, body: u32) -> Option<Entity> {
        (body as usize).checked_sub(self.count() + self.riders.len()).and_then(|k| self.frames.get(k)).copied()
    }

    /// The vehicle `entity`'s body in the simulation, if it's in it.
    pub fn vehicle_body(&self, entity: Entity) -> Option<RigidBodyHandle> {
        self.vehicles.get(&entity).copied()
    }

    /// The body of the prop or the vehicle `entity` in the simulation, if
    /// it's in it.
    pub fn body_of(&self, entity: Entity) -> Option<RigidBodyHandle> {
        self.owner.iter().find_map(|(b, e)| (*e == entity).then_some(*b)).or_else(|| self.vehicle_body(entity))
    }

    /// The body standing in for the creature `entity` in the simulation,
    /// made for it if it hasn't one (to be joined: one that's no joint on
    /// it by the next step goes again), where its body is, upright in its
    /// frame, as heavy as it is.
    pub fn stand_in(&mut self, entity: Entity, brain: &crate::enemies::Brain) -> RigidBodyHandle {
        let physics = &mut self.physics;
        let s = self.stand_ins.entry(entity).or_insert_with(|| {
            let (pos, rot) = creature_pose(brain);
            let body = physics.add_stand_in(pos, rot, crate::gravity::weight(brain.species));
            StandIn { body, last: pos, given: None, limp: None }
        });
        s.body
    }

    /// Which of [`CollisionWorld::boxes`] the prop `entity` is.
    pub fn index(&self, entity: Entity) -> Option<u32> {
        self.order.iter().position(|e| *e == entity).map(|k| k as u32)
    }

    /// The mesh for `shape` made of `stuff` (made once for each size and
    /// stuff: see [`crate::prop_looks`]).
    pub(crate) fn mesh(&mut self, meshes: &mut Assets<Mesh>, shape: Shape, stuff: Stuff) -> Handle<Mesh> {
        self.meshes.entry((key(shape), stuff)).or_insert_with(|| meshes.add(prop_looks::mesh(shape, stuff))).clone()
    }

    /// A piece of something that's no prop (a vehicle's wreck, a tree) as a
    /// scrap: a `shape` (a box about as big as it is; a cylinder, to roll)
    /// at `at`, going at `vel` and turning at
    /// `spin`, of `stuff` (as it lands, sounds and breaks) but only `share`
    /// as heavy (a panel's hollow), lasting
    /// `life` seconds; hurt at all once it's had a moment, it breaks into
    /// `splinters` (with none, it doesn't break). What it looks like is
    /// the caller's to hang on it (children of the entity given back). None
    /// if as many scraps lie about as may, or no more pieces may be made
    /// this frame: then it's for the caller to throw it as a piece that's
    /// only seen.
    #[allow(clippy::too_many_arguments)]
    pub fn scrap(
        &mut self,
        commands: &mut Commands,
        assets: &PropAssets,
        gibs: &mut crate::effects::Gibs,
        (shape, stuff, share): (Shape, Stuff, f32),
        (at, rot): (Vec3, Quat),
        (vel, spin): (Vec3, Vec3),
        life: f32,
        splinters: Arc<Vec<Splinter>>,
    ) -> Option<Entity> {
        if self.lying >= SCRAPS || gibs.left() == 0 {
            return None;
        }
        let shape = match shape {
            Shape::Box(size) => Shape::Box(size.max(Vec3::splat(0.02))),
            other => other,
        };
        let body = self.physics.add_light(shape, stuff, share, at, rot);
        if let Some(b) = self.physics.world.bodies.get_mut(body) {
            b.set_linvel(vel, true);
            b.set_angvel(spin, true);
        }
        let health = if splinters.is_empty() { f32::INFINITY } else { f32::MIN_POSITIVE };
        let prop = Prop { body, shape, stuff, health };
        let scrap = Scrap { age: 0.0, life, sturdy: STURDY, of: Splinters::Made(splinters) };
        // (A prop's material, as every prop has, though there's no mesh
        // here for it: its looks are its children.)
        let seen = (MeshMaterial3d(assets.look(stuff, false)), Transform::from_translation(at).with_rotation(rot), Visibility::default());
        let made = commands.spawn((MazeEntity, prop, seen, scrap)).id();
        self.owner.insert(body, made);
        gibs.spend(1);
        self.lying += 1;
        Some(made)
    }

    /// What `shape` made of `stuff` comes apart into (made once for each
    /// shape, stuff and way): see [`crate::shards`].
    fn shards(&mut self, meshes: &mut Assets<Mesh>, shape: Shape, stuff: Stuff, way: Way) -> Arc<Vec<ShardLook>> {
        let made = self.shards.entry((key(shape), stuff, way)).or_insert_with(|| {
            let (parts, tiles): (Vec<_>, Vec<_>) = prop_looks::surface(shape, stuff).into_iter().unzip();
            let pieces = match (way, shape) {
                (Way::Walls(split), Shape::Box(size)) => {
                    // (A wall split in two splits between its boards.)
                    let thick = (size.min_element() * WALL.0).clamp(WALL.1, WALL.2);
                    let boards = prop_looks::crate_boards(size);
                    crate::shards::panels(&parts, size, thick, std::array::from_fn(|k| split.then_some(boards[k])))
                }
                (Way::Fragments(n, seed), _) => crate::shards::shatter(&parts, n.max(2) as usize, seed as u64),
                (Way::Walls(_), _) => crate::shards::shatter(&parts, 6, 0),
            };
            // (Each with its own fragments made ready too, for when it's a
            // scrap that breaks: the piece, shattered in its turn.)
            let mut look = |piece: &crate::shards::Shard, thin: bool, splinters: Vec<ShardLook>| {
                let (middle, half) = piece.bounds()?;
                let piece = piece.clone().moved(-middle);
                // (A panel's thin across its face.)
                let thin = thin.then(|| Vec3::AXES[half.min_position()]);
                let outside = piece.parts.iter().any(|t| !t.is_empty()).then(|| meshes.add(prop_looks::worn(piece.parts.iter().zip(tiles.iter().copied()), stuff)));
                let cut = (!piece.cut.is_empty()).then(|| meshes.add(piece.cut.mesh()));
                Some(ShardLook { outside, cut, middle, half, thin, splinters })
            };
            let looks = pieces
                .into_iter()
                .enumerate()
                .filter_map(|(k, piece)| {
                    let (middle, half) = piece.bounds()?;
                    let n = if half.max_element() * 2.0 > SPLINTERS.0 { SPLINTERS.1 } else { SPLINTERS.2 };
                    let seed = match way {
                        Way::Fragments(_, seed) => seed as u64,
                        Way::Walls(split) => split as u64,
                    };
                    let small = piece.clone().moved(-middle).shatter(n, seed * 31 + k as u64 + 1);
                    let splinters = small.iter().filter_map(|s| look(s, false, Vec::new())).collect();
                    look(&piece, matches!(way, Way::Walls(_)), splinters)
                })
                .collect();
            Arc::new(looks)
        });
        made.clone()
    }
}

/// A shape's key, for what's made once for each.
fn key(shape: Shape) -> [u32; 4] {
    match shape {
        Shape::Box(s) => [0, s.x.to_bits(), s.y.to_bits(), s.z.to_bits()],
        Shape::Ball(r) => [1, r.to_bits(), 0, 0],
        Shape::Capsule(r, l) => [2, r.to_bits(), l.to_bits(), 0],
        Shape::Cylinder(r, h) => [3, r.to_bits(), h.to_bits(), 0],
        Shape::Cone(r, h) => [4, r.to_bits(), h.to_bits(), 0],
        Shape::Wedge(s) => [5 | s.x.to_bits() << 3, s.y.to_bits(), s.z.to_bits(), 5],
    }
}

/// How a prop comes apart: a crate as its walls (each whole, or each split
/// in two: see [`crate::shards::panels`]); anything else in so many
/// fragments, one of a few ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Way {
    Walls(bool),
    Fragments(u8, u8),
}

/// A piece of a broken prop, ready to show: the meshes of its outside (as
/// the prop looks there) and of where it was broken open, all about its
/// middle; where that middle was in the prop, and how far it reaches from
/// there; which way it's thin, if it's a panel; and the fragments of
/// itself it breaks into in its turn (each's middle from its own; they've
/// none of their own).
struct ShardLook {
    outside: Option<Handle<Mesh>>,
    cut: Option<Handle<Mesh>>,
    middle: Vec3,
    half: Vec3,
    thin: Option<Vec3>,
    splinters: Vec<ShardLook>,
}

/// What the physics is doing, for the menu's Physics page and the readout
/// in play: how long a frame's steps take, kept up while playing (the menu
/// pauses it, so the page shows how it was going just before); what's in
/// it, counted only while it's shown; and what the page asks of it.
#[derive(Resource, Default)]
pub struct PhysicsReadout {
    /// A frame's steps, averaged over the last 60 frames of play, and the
    /// slowest of them (ms).
    pub average: Timings,
    pub slowest: f32,
    recent: VecDeque<Timings>,
    /// Props and vehicles awake and asleep; colliders (the world's mesh and
    /// panes of glass among them), pairs of them touching, joints.
    pub awake: usize,
    pub asleep: usize,
    pub colliders: usize,
    pub touching: usize,
    pub joints: usize,
    /// Asked for from the page: everything woken (true) or put to sleep.
    pub rouse: Option<bool>,
}

impl PhysicsReadout {
    /// A frame's steps, taken into the average.
    fn record(&mut self, took: Timings) {
        self.recent.push_back(took);
        if self.recent.len() > 60 {
            self.recent.pop_front();
        }
        self.average = Timings::mean(self.recent.iter());
        self.slowest = self.recent.iter().map(|t| t.total).fold(0.0, f32::max);
    }

    /// What's in `physics` now.
    fn count(&mut self, physics: &Physics) {
        let w = &physics.world;
        (self.awake, self.asleep) = physics.awake();
        self.colliders = w.colliders.len();
        self.touching = w.narrow_phase.contact_pairs().filter(|p| p.has_any_active_contact()).count();
        self.joints = w.impulse_joints.len();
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
            .init_resource::<PhysicsSettings>()
            .init_resource::<PhysicsReadout>()
            .add_plugins(MaterialPlugin::<PropMaterial>::default())
            .add_systems(Startup, load)
            .add_systems(Update, prop_looks::make_array)
            .add_systems(Update, furnish.run_if(resource_exists_and_changed::<CurrentWorld>).before(PhysicsSet))
            .add_systems(Update, simulate.after(PlayerSet).after(CreatureSet).in_set(PhysicsSet))
            .add_systems(Update, (break_props, fade_scraps).chain().after(crate::combat::WeaponSet))
            .add_systems(Update, draw_joints.after(PhysicsSet));
    }
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut worn: ResMut<Assets<PropMaterial>>,
    images: Res<Assets<Image>>,
) {
    // (Their pictures are the props' tiles, picked part by part: see
    // crate::prop_looks.)
    let tiles = TileArray::load(&server, &images);
    let looks = Stuff::ALL
        .map(|stuff| {
            let (tint, rough, metal) = match stuff {
                Stuff::Crate => (Color::WHITE, 0.85, 0.0),
                Stuff::Wood => (Color::srgb(0.92, 0.78, 0.6), 0.8, 0.0),
                Stuff::Stone => (Color::srgb(0.75, 0.74, 0.72), 0.95, 0.0),
                Stuff::Steel => (Color::srgb(0.62, 0.66, 0.72), 0.35, 0.85),
                Stuff::Rubber => (Color::srgb(0.85, 0.28, 0.16), 0.9, 0.0),
                Stuff::Ice => (Color::srgb(0.78, 0.92, 1.0), 0.1, 0.0),
                Stuff::Foam => (Color::srgb(1.0, 0.86, 0.45), 1.0, 0.0),
            };
            let look = |tint: Color, glow: LinearRgba| PropMaterial {
                base: StandardMaterial { base_color: tint, perceptual_roughness: rough, metallic: metal, reflectance: 0.25, emissive: glow, ..default() },
                extension: PropTiles { tiles: tiles.array.clone() },
            };
            let (ice, t) = (Color::srgb(0.62, 0.82, 1.0).to_linear(), tint.to_linear());
            let icy = Color::from(LinearRgba::rgb(ice.red * t.red, ice.green * t.green, ice.blue * t.blue));
            [worn.add(look(tint, LinearRgba::BLACK)), worn.add(look(icy, LinearRgba::rgb(0.02, 0.05, 0.09)))]
        })
        .to_vec();
    commands.insert_resource(tiles);
    // Broken open: plain, the colour of what it's made of.
    let inner = Stuff::ALL
        .map(|stuff| {
            let colour = match stuff {
                Stuff::Crate => Color::srgb(0.86, 0.68, 0.45),
                Stuff::Wood => Color::srgb(0.8, 0.6, 0.4),
                Stuff::Stone => Color::srgb(0.6, 0.59, 0.57),
                Stuff::Steel => Color::srgb(0.55, 0.58, 0.62),
                Stuff::Rubber => Color::srgb(0.6, 0.2, 0.12),
                Stuff::Ice => Color::srgb(0.8, 0.92, 1.0),
                Stuff::Foam => Color::srgb(1.0, 0.9, 0.6),
            };
            materials.add(StandardMaterial { base_color: colour, perceptual_roughness: 0.95, reflectance: 0.2, ..default() })
        })
        .to_vec();
    commands.insert_resource(PropAssets { looks, inner });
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
    let piece = Piece { shape, stuff, pos, rot, asleep: false };
    make(commands, assets, meshes, props, &piece).0
}

/// A prop as [`spawn`] makes one, set going at `vel` (fired: see
/// [`crate::chain`]).
#[allow(clippy::too_many_arguments)]
pub fn launch(
    commands: &mut Commands,
    assets: &PropAssets,
    meshes: &mut Assets<Mesh>,
    props: &mut Props,
    shape: Shape,
    stuff: Stuff,
    (pos, rot): (Vec3, Quat),
    vel: Vec3,
) -> Entity {
    let piece = Piece { shape, stuff, pos, rot, asleep: false };
    let (entity, body) = make(commands, assets, meshes, props, &piece);
    props.set_going(body, vel);
    entity
}

/// A prop as `piece` says (standing still and put to sleep once settled,
/// if it's to be asleep): its entity and its body.
fn make(commands: &mut Commands, assets: &PropAssets, meshes: &mut Assets<Mesh>, props: &mut Props, piece: &Piece) -> (Entity, RigidBodyHandle) {
    let &Piece { shape, stuff, pos, rot, asleep } = piece;
    let body = props.physics.add_built(shape, stuff, pos, rot, asleep);
    let mesh = props.mesh(meshes, shape, stuff);
    let look = (Mesh3d(mesh), MeshMaterial3d(assets.look(stuff, false)));
    let prop = Prop { body, shape, stuff, health: Prop::toughness(shape, stuff) };
    let entity = commands.spawn((MazeEntity, prop, look, Transform::from_translation(pos).with_rotation(rot))).id();
    props.owner.insert(body, entity);
    (entity, body)
}

/// A new world's own props, where it built them, and the joints between
/// them (shown as the spawn menu's are, but not undone by Z): the world's,
/// gone with it, not counted as spawned.
fn furnish(mut commands: Commands, current: Res<CurrentWorld>, assets: Option<Res<PropAssets>>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>) {
    let (Level::Procedural(w), Some(assets)) = (&current.level, assets) else { return };
    build(&mut commands, &assets, &mut meshes, &mut props, &w.build);
}

/// Something built of props ([`crate::structures`]): each of its pieces
/// made where it goes (what stands, asleep once settled), and the joints
/// between them, or to the world. The pieces, in its order.
pub fn build(commands: &mut Commands, assets: &PropAssets, meshes: &mut Assets<Mesh>, props: &mut Props, built: &crate::structures::Build) -> Vec<Entity> {
    let made: Vec<(Entity, RigidBodyHandle)> = built.pieces.iter().map(|p| make(commands, assets, meshes, props, p)).collect();
    let settings = physics::JointSettings::default();
    for l in &built.links {
        let ground = props.physics.ground;
        let end = |t: crate::structures::Tie| physics::End { body: t.piece.map_or(ground, |k| made[k].1), point: t.point, normal: t.normal };
        let Some(handle) = props.physics.join_built(l.kind, end(l.a), end(l.b), &settings) else { continue };
        let (Some(a), b) = (l.a.piece, l.b.piece) else { continue };
        props.joins.push(Join { handle, kind: l.kind, a: made[a].0, b: b.map(|k| made[k].0) });
    }
    made.into_iter().map(|(e, _)| e).collect()
}

/// A crate `size` metres on a side.
pub fn spawn_crate(commands: &mut Commands, assets: &PropAssets, meshes: &mut Assets<Mesh>, props: &mut Props, pos: Vec3, rot: Quat, size: f32) -> Entity {
    spawn(commands, assets, meshes, props, Shape::Box(Vec3::splat(size)), Stuff::Crate, pos, rot)
}

/// Puts the characters where they now are in the simulation, and new
/// vehicles in it (making, dropping and switching off what's needed).
/// While it's paused (`still`), the characters are put straight there: the
/// next step mustn't sweep them all the way from where they were.
///
/// (With warps about, one that's gone further since the last step than it
/// could have gone, through one, is put straight there too, so its body
/// doesn't sweep everything between there and here out of its way.)
fn movers(props: &mut Props, player: &Player, creatures: &Query<(Entity, &mut Creature)>, rides: &mut Query<(Entity, &mut Ride)>, still: bool, warps: bool) {
    let Props { physics, characters, vehicles, .. } = props;
    let mut seen: Vec<Option<Entity>> = Vec::new();
    let mut put = |who: Option<Entity>, body: &Player, solid: bool| {
        let half = if body.mode == MoveMode::Walk { HALF } else { 0.0 };
        let cylinder = body.cylinder;
        // (Standing along its own up: its frame's.)
        let stood = body.frame.0;
        let entry = characters.get(&who).copied().filter(|(_, h, c)| *h == half && *c == cylinder);
        let handle = match entry {
            Some((h, ..)) => {
                let jumped = warps && physics.pose(h).is_some_and(|(at, _)| at.distance(body.pos) > crate::warps::JUMP);
                if still || jumped {
                    physics.place(h, body.pos, stood);
                } else {
                    physics.move_to(h, body.pos, stood);
                }
                h
            }
            None => {
                if let Some((old, ..)) = characters.remove(&who) {
                    physics.remove(old);
                }
                let h = physics.add_mover(Mover::Character { half, radius: RADIUS, cylinder });
                physics.place(h, body.pos, stood);
                characters.insert(who, (h, half, cylinder));
                h
            }
        };
        physics.set_solid(handle, solid);
        seen.push(who);
    };
    put(None, player, player.mode != MoveMode::Noclip && player.seat.is_none());
    for (e, c) in creatures.iter() {
        // (Limp, its capsule's no longer in the way: the ragdoll is.)
        if c.brain.alive() && !c.brain.limp {
            put(Some(e), &c.brain.body, true);
        }
    }
    // (Sorted, to look in: with hundreds of creatures, going through the
    // list for each of them adds up.)
    seen.sort_unstable();
    characters.retain(|who, (h, ..)| {
        let keep = seen.binary_search(who).is_ok();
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

/// Where a creature's stand-in is put: where its body is, upright in its
/// frame (not turned the way it faces: that's its own, as it is for its
/// capsule in the simulation, so what's joined to it isn't swung about as
/// it looks round).
pub fn creature_pose(brain: &crate::enemies::Brain) -> (Vec3, Quat) {
    (brain.body.pos, brain.body.frame.0)
}

/// The stand-ins of creatures no joint holds any more (taken off, or what
/// held them gone), or that are gone or dead themselves, or have been put
/// somewhere else entirely ([`JUMP`]), taken out, with whatever joints
/// they had; the rest's creatures marked as held ([`crate::enemies::Brain::tied`]).
///
/// (With warps about, one lying limp isn't taken to have been put
/// anywhere: its ragdoll goes through one with what it's joined to, its
/// joints holding it, [`Physics::step_with`].)
fn untether(state: &mut Props, creatures: &mut Query<(Entity, &mut Creature)>, warps: bool) {
    let Props { physics, joins, stand_ins, .. } = state;
    let joints = &physics.world.impulse_joints;
    let joined: Vec<Entity> = joins.iter().filter(|j| joints.get(j.handle).is_some()).flat_map(|j| [Some(j.a), j.b]).flatten().collect();
    let jump = if warps { crate::warps::JUMP } else { JUMP };
    stand_ins.retain(|e, s| {
        let near = |b: &crate::enemies::Brain| b.body.pos.distance(s.last) < jump || (warps && b.limp);
        let here = creatures.get(*e).is_ok_and(|(_, c)| c.brain.alive() && near(&c.brain));
        let keep = here && joined.contains(e);
        if !keep {
            physics.remove(s.body);
        }
        keep
    });
    for (e, mut c) in creatures.iter_mut() {
        let tied = stand_ins.contains_key(&e);
        if c.brain.tied != tied {
            c.brain.tied = tied;
        }
    }
}

/// Each creature held by joints, before the step: its stand-in put where it
/// was after the last one, going as it's moved itself since (`dt` ago), so
/// the joints take that for its own move, and hold it back or let it go on
/// (pulling what's joined to it along) as they would anything else; it's
/// moved as they have it after the step ([`pull_back`]). Lying limp, its
/// joints hold its ragdoll's root instead, as they'd hold a prop (see
/// [`swap`]), its stand-in kept where it is on the root; up again, they
/// hold the stand-in again. In a vehicle, the vehicle takes it where it
/// goes, joints or no joints. (Not `stepping`, it's only put where it is.)
fn tether(state: &mut Props, creatures: &Query<(Entity, &mut Creature)>, ragdolls: Option<&crate::ragdoll::Ragdolls>, dt: f32, stepping: bool) {
    let Props { physics, stand_ins, .. } = state;
    for (e, s) in stand_ins.iter_mut() {
        let Ok((_, c)) = creatures.get(*e) else { continue };
        let b = &c.brain;
        let (pos, rot) = creature_pose(b);
        s.given = None;
        let root = ragdolls.filter(|_| b.limp).and_then(|r| r.root_of(crate::ragdoll::Owner::Creature(*e)));
        // (Its ragdoll's root no longer the one it lay on: up, or laid
        // down again.)
        if s.limp.is_some_and(|(was, _)| Some(was) != root) {
            s.limp = None;
            s.last = pos;
        }
        if let Some(root) = root {
            if s.limp.is_none()
                && let (Some(r), Some(b)) = (physics.world.bodies.get(root), physics.world.bodies.get(s.body))
            {
                s.limp = Some((root, r.position().inv_mul(b.position())));
            }
            on_root(physics, s);
            s.last = pos;
            continue;
        }
        if !stepping {
            physics.set_motion(s.body, pos, rot, Vec3::ZERO, Vec3::ZERO);
            s.last = pos;
            continue;
        }
        let vel = (pos - s.last) / dt.max(1e-4);
        physics.set_motion(s.body, s.last, rot, vel, Vec3::ZERO);
        if b.vehicle.is_none() {
            s.given = Some(vel);
        }
    }
    swap(state);
}

/// A stand-in whose creature lies limp put where it lay on its ragdoll's
/// root (so its joints, which hold the root meanwhile, are drawn from
/// there).
fn on_root(physics: &mut Physics, s: &StandIn) {
    let Some((root, seen)) = s.limp else { return };
    let Some(at) = physics.world.bodies.get(root).map(|r| *r.position() * seen) else { return };
    physics.set_motion(s.body, at.translation, at.rotation, Vec3::ZERO, Vec3::ZERO);
}

/// The joints holding creatures lying limp, each copied to hold the
/// ragdoll's root (as it would a prop) instead of the stand-in, the joint
/// itself holding nothing meanwhile (see [`Physics::swap_joint`]); those
/// whose creatures are up again (the root gone, and the copy with it), or
/// that hold a different root now, or that have gone themselves (taken
/// off, or with what they held), back as they were. (So they keep their
/// handles, for "Unjoin" and Z to find; and a stand-in held to the root
/// by a joint of its own would be one more joint for the pull to go
/// through: see [`Physics::swap_joint`].)
fn swap(state: &mut Props) {
    let Props { physics, stand_ins, joins, swapped, .. } = state;
    let laid: HashMap<RigidBodyHandle, (RigidBodyHandle, rapier3d::prelude::Pose)> = stand_ins.values().filter_map(|s| s.limp.map(|l| (s.body, l))).collect();
    let joints = &physics.world.impulse_joints;
    let wanted = |h: ImpulseJointHandle| -> Option<[RigidBodyHandle; 2]> {
        let j = joints.get(h)?;
        let swapped = |b: RigidBodyHandle| laid.get(&b).map_or(b, |l| l.0);
        (laid.contains_key(&j.body1()) || laid.contains_key(&j.body2())).then(|| [swapped(j.body1()), swapped(j.body2())])
    };
    let wants: HashMap<ImpulseJointHandle, [RigidBodyHandle; 2]> = joins.iter().filter_map(|j| wanted(j.handle).map(|w| (j.handle, w))).collect();
    let stale: Vec<ImpulseJointHandle> = swapped
        .iter()
        .filter(|(h, (copy, holds))| wants.get(*h) != Some(holds) || physics.world.impulse_joints.get(*copy).is_none())
        .map(|(h, _)| *h)
        .collect();
    for h in stale {
        if let Some((copy, _)) = swapped.remove(&h) {
            physics.unswap_joint(h, copy);
        }
    }
    for (h, holds) in wants {
        if !swapped.contains_key(&h)
            && let Some(copy) = physics.swap_joint(h, |b| laid.get(&b).copied())
        {
            swapped.insert(h, (copy, holds));
        }
    }
}

/// Each creature held by joints, after the step: moved (through nothing)
/// as far as its stand-in was moved from where the creature had gone, and
/// sped up as it was ([`crate::enemies::Brain::pulled`]); and where it is
/// now kept, for the next.
fn pull_back(state: &mut Props, creatures: &mut Query<(Entity, &mut Creature)>, world: &mut CollisionWorld, dt: f32) {
    let Props { physics, stand_ins, .. } = state;
    for (e, s) in stand_ins.iter_mut() {
        let Ok((_, mut c)) = creatures.get_mut(*e) else { continue };
        if let (Some(given), Some(body)) = (s.given.take(), physics.world.bodies.get(s.body)) {
            let (by, dv) = (body.translation() - c.brain.body.pos, body.linvel() - given);
            if by.length_squared() > 1e-8 || dv.length_squared() > 1e-6 {
                c.brain.pulled(world, by, dv, dt);
            }
        }
        on_root(physics, s);
        s.last = c.brain.body.pos;
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn simulate(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    player: Res<Player>,
    (mut creatures, ragdolls): (Query<(Entity, &mut Creature)>, Option<Res<crate::ragdoll::Ragdolls>>),
    mut rides: Query<(Entity, &mut Ride)>,
    mut world: ResMut<CollisionWorld>,
    mut state: ResMut<Props>,
    mut props: Query<(Entity, &Prop, &mut Transform, &mut MeshMaterial3d<PropMaterial>)>,
    (grip, assets, rules): (Res<Grip>, Option<Res<PropAssets>>, Res<crate::PlayerSettings>),
    mut sfx: ResMut<Sfx>,
    mut removed: RemovedComponents<Prop>,
    (settings, mut readout, swell): (Res<PhysicsSettings>, ResMut<PhysicsReadout>, Option<ResMut<crate::swell::Swell>>),
) {
    let state = &mut *state;
    state.warped.clear();
    // A new world: its surfaces (the old props went with the old one), made
    // off to the side.
    let new_world = current.as_ref().is_some_and(|c| c.is_changed());
    if new_world {
        // (And which way is down in it: level, as most are, or towards
        // its masses.)
        state.physics.set_field(world.pull.clone());
        state.physics.put_world(Vec::new());
        state.physics.put_panes(world.panes());
        world.unsimulated.clear();
        // (Not a floor that moves: that's a height field of its own.)
        state.physics.put_floor(None, (0.0, 0.0));
        // (What stands on its own, its buildings, apart from the rest.)
        state.physics.put_apart(Vec::new());
        let (made, (tris, apart)) = (Arc::new(OnceLock::new()), world.still_apart(physics::APART));
        let to = made.clone();
        procedural::threads::spawn(move || {
            let _ = to.set((physics::world_colliders(&tris), physics::world_colliders(&apart)));
        });
        state.surfaces = Some(made);
    }
    if let Some(made) = &state.surfaces
        && let Some((plots, apart)) = made.get()
    {
        state.physics.put_world(plots.clone());
        state.physics.put_apart(apart.clone());
        state.surfaces = None;
    }
    // A floor that moves, as it is now (and what's on it carried up as it
    // rises).
    if let (Some(mut swell), Some(floor)) = (swell, current.as_ref().and_then(|c| c.floor()))
        && swell.fresh
    {
        let step = if swell.time > 0.0 { time.delta_secs().min(0.05) } else { 0.0 };
        state.physics.put_floor(Some((floor, &swell.heights)), (swell.time, step));
        swell.fresh = false;
    }
    // Props that went (with the world, or removed): out of the simulation,
    // and the joints that held them.
    let removed: Vec<Entity> = removed.read().collect();
    let gone: Vec<RigidBodyHandle> = state.owner.iter().filter(|(_, e)| removed.contains(e)).map(|(h, _)| *h).collect();
    for h in gone {
        state.owner.remove(&h);
        state.speeds.remove(h);
        // (What rested on it or leant on it falls; not the new world's own,
        // where the old world's were.)
        let near = state.physics.pose(h).map(|(at, _)| at).filter(|_| !new_world);
        state.physics.remove(h);
        if let Some(at) = near {
            state.physics.wake_near(at, 3.0);
        }
    }
    // (And creatures no joint holds any more, out; or gone, and the joints
    // that held them.)
    untether(state, &mut creatures, !world.warps.is_empty());
    let joints = &state.physics.world.impulse_joints;
    state.joins.retain(|j| joints.get(j.handle).is_some());
    // The Physics page's settings, as soon as they change (the menu's open
    // then), and what it asks for; what's in the simulation counted while
    // it's shown.
    if *settings != *state.physics.settings() {
        state.physics.configure(&settings);
    }
    if let Some(awake) = readout.rouse.take() {
        state.physics.rouse(awake);
    }
    let shown = if game.menu_open { game.menu_tab == MenuTab::Physics } else { settings.readout };
    if shown {
        readout.count(&state.physics);
    }
    if !game.playing() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    // Paused, nothing moves (but what's knocked keeps the knock for later,
    // and what's spawned meanwhile joins the boxes).
    let still = !game.simulating();
    movers(state, &player, &creatures, &mut rides, still, !world.warps.is_empty());
    let stepping = state.surfaces.is_none() && !still;
    tether(state, &creatures, ragdolls.as_deref(), dt, stepping);
    // Touches and knocks name last frame's boxes: the props', then the
    // vehicles' (not here), then the bars of warps' frames.
    let order = std::mem::take(&mut state.order);
    state.stuffs.clear();
    let bars: Vec<Option<RigidBodyHandle>> = state.frames.iter().map(|e| state.physics.warp_body(e.to_bits())).collect();
    let first_bar = order.len() + state.riders.len();
    let body = |k: u32| match order.get(k as usize) {
        Some(e) => props.get(*e).ok().map(|(_, p, ..)| p.body),
        None => (k as usize).checked_sub(first_bar).and_then(|i| bars.get(i).copied().flatten()),
    };
    // (What's knocked by a shot or a blast or thrown is hurt by that, not
    // by how suddenly it's set going.)
    let mut kicked = Vec::new();
    for (k, point, impulse) in std::mem::take(&mut state.kicks) {
        if let Some(h) = body(k) {
            state.physics.kick(h, point, impulse);
            kicked.push(h);
        }
    }
    for (_, p, ..) in &props {
        state.physics.clear_pushes(p.body);
    }
    // (The frames of warps' ends that fall likewise: stood on, they're
    // weighed down like props, and that weight is this frame's alone.)
    for bar in bars.iter().flatten() {
        state.physics.clear_pushes(*bar);
    }
    if player.mode != MoveMode::Noclip && player.seat.is_none() && !still {
        physics::press(&mut state.physics, &player.touches, player.up(), body, CHARACTER_MASS, PUSH_FORCE, dt);
    }
    for (_, creature) in creatures.iter().filter(|(_, c)| c.brain.alive() && !still) {
        let b = &creature.brain.body;
        physics::press(&mut state.physics, &b.touches, b.up(), body, CHARACTER_MASS * 0.75, PUSH_FORCE * 0.6, dt);
    }
    // Going fast enough into a pane of glass (a vehicle, something
    // flung), through it; and those broken since the last step gone.
    if !still {
        for (_, ride) in rides.iter() {
            let v = &ride.v;
            for b in v.boxes() {
                let side = b.rot * Vec3::X * (b.half.x * 0.8);
                world.smash(&[b.pos, b.pos + side, b.pos - side], v.vel, dt, b.half.max_element(), 4.0);
            }
        }
        for (_, prop, ..) in &props {
            if !state.physics.sleeping(prop.body)
                && let Some(solid) = state.physics.solid(prop.body, prop.shape)
            {
                world.smash(&[solid.pos], solid.vel, dt, solid.half.max_element(), 6.0);
            }
        }
    }
    state.physics.more_panes(world.panes());
    for k in std::mem::take(&mut world.unsimulated) {
        state.physics.break_pane(k);
    }
    if stepping {
        // What's built to stand put to sleep, its surfaces in.
        state.physics.settle();
        // (The warps' ends as the collision world has them: what goes into
        // one goes through it in the steps.)
        state.physics.set_warps(&world.warps);
        // The vehicles' wheels and engines push them before each step.
        let water = world.water;
        let mut rides: Vec<(Entity, Mut<Ride>)> = rides.iter_mut().collect();
        state.physics.step_with(dt, |physics, h| {
            for (_, ride) in rides.iter_mut() {
                let (c, driven) = (ride.controls, ride.driven);
                ride.v.step(physics, water, c, driven, h);
            }
        });
        // What went through a warp takes what it knows of where it was
        // with it (a vehicle before it's followed: its turn on the way is
        // no turn of its own, its change of speed no crash).
        if !state.physics.warped.is_empty() {
            went_through(state, &mut rides, ragdolls.as_deref());
        }
        for (_, ride) in rides.iter_mut() {
            ride.v.follow(&state.physics);
        }
        readout.record(state.physics.last);
    }

    // (Off the bottom of the world, gone; unless the settings say it falls
    // on.)
    let limit = match rules.out_of_bounds {
        crate::OutOfBounds::Nothing => f32::NEG_INFINITY,
        _ => current.map_or(f32::NEG_INFINITY, |c| c.fall_limit()),
    };
    world.boxes_mut().clear();
    world.skip = 0..0;
    // (The vehicles' shells go with their boxes, till they're put back.)
    world.shells.clear();
    let level = state.physics.field().level();
    // (Where the world's masses pull, nothing falls off the bottom, and what's got under the ground of one
    // falls to and fro through its middle for good: that's off the world too, [`CollisionWorld::buried`].
    // Only what's awake is asked after: under there nothing comes to rest.)
    let sinks = !level && !matches!(rules.out_of_bounds, crate::OutOfBounds::Nothing);
    // The blows of the props hurt just now (each its worst), those that hit
    // something going fast, and how each was going before the step.
    let mut blows: Vec<(Entity, Vec3, Vec3, f32)> = Vec::new();
    let (mut strikers, mut before) = (Vec::new(), Vec::new());
    for (id, prop, mut tf, mut material) in &mut props {
        let Some(solid) = state.physics.solid(prop.body, prop.shape) else { continue };
        // (What it fell in the frame: a frame of Rapier's gravity in a level world, of the field's pull on it
        // in another; none there asleep, fixed or held weightless.)
        let fell = if level { Vec3::Y * (gee() * dt) } else { -state.physics.gravity_on(prop.body, dt) * dt };
        if solid.pos.y < limit || (sinks && fell != Vec3::ZERO && world.buried(solid.pos)) {
            commands.entity(id).despawn();
            continue;
        }
        // Those that hit something hard: a thud, as what it's made of
        // sounds, deeper for the bigger ones.
        // (Not the one the gravity gun is pulling about.) What it fell in
        // the frame is no knock: a frame of Rapier's gravity in a level
        // world, of the field's pull on it in another (none, asleep).
        let frozen = state.physics.frozen(prop.body);
        let was = state.speeds.insert(prop.body, solid.vel).unwrap_or(solid.vel);
        before.push((prop.body, was));
        let knock = (solid.vel - was + fell).length();
        let felt = !frozen && !still && grip.held() != Some(id);
        if knock > THUD && was.length() > 2.5 && felt {
            let size = prop.shape.size();
            sfx.cue(Sound::thud(prop.stuff), Some(solid.pos), (knock / 14.0).clamp(0.25, 1.2), (1.1 / size.sqrt()).clamp(0.6, 1.6));
        }
        // Hard enough, it's hurt (rammed by a vehicle, thrown into a wall).
        if knock > KNOCK_SAFE && felt && !kicked.contains(&prop.body) && prop.health.is_finite() {
            let over = knock - KNOCK_SAFE;
            worst(&mut blows, (id, solid.pos, (solid.vel - was) * 0.3, over * over * KNOCK_HARM));
        }
        // Going fast, it hit something: what that was may be hurt (below).
        if knock > THUD && was.length() > STRIKE.0 && !frozen && !still {
            strikers.push((prop.body, was, solid.mass));
        }
        if let Some(assets) = &assets {
            let look = &assets.looks[prop.stuff as usize][frozen as usize];
            if material.0 != *look {
                material.0 = look.clone();
            }
        }
        // (Only if it moved: a field of sleeping towers mustn't have every
        // piece's place sent to the GPU again each frame.)
        tf.set_if_neq(Transform { translation: solid.pos, rotation: solid.rot, scale: tf.scale });
        world.boxes_mut().push(solid);
        state.order.push(id);
        state.stuffs.push(prop.stuff);
    }
    // What those going fast hit, of the props and the vehicles: hurt as hard
    // as it was hit, the two closing as they were before (a prop by the
    // worse of that and its own knock); a vehicle dented where.
    let before: HashMap<RigidBodyHandle, Vec3> = if strikers.is_empty() { HashMap::new() } else { before.into_iter().collect() };
    for (body, was, mass) in strikers {
        for (other, out, at) in state.physics.touching(body) {
            let going = before.get(&other).copied().unwrap_or_else(|| state.physics.velocity_at(other, at));
            let closing = (was - going).dot(out);
            let theirs = state.physics.mass_of(other);
            let together = if theirs.is_finite() { mass * theirs / (mass + theirs) } else { mass };
            let damage = strike(closing, together);
            if damage <= 0.0 {
                continue;
            }
            if let Some(&e) = state.owner.get(&other) {
                if props.get(e).is_ok_and(|(_, p, ..)| p.health.is_finite()) {
                    worst(&mut blows, (e, at, out * (closing * 0.3), damage));
                }
            } else if let Some(v) = state.vehicles.iter().find_map(|(e, h)| (*h == other).then_some(*e)) {
                state.dents.push((v, at, damage));
            }
        }
    }
    state.hits.extend(blows);
    // The creatures held by joints, where they've had them go (against the
    // props where they are now).
    pull_back(state, &mut creatures, &mut world, dt);
}

/// What went through a warp in the steps just taken ([`Physics::warped`]),
/// each once, in [`Props::warped`]; and what each knows of where it was
/// and how it was going taken through with it: a prop's speed last frame
/// (else the change in it would be a knock), a vehicle's all ([`Ride::warped`]).
fn went_through(state: &mut Props, rides: &mut [(Entity, Mut<Ride>)], ragdolls: Option<&crate::ragdoll::Ragdolls>) {
    for (body, p) in state.physics.warped.clone() {
        if let Some(&e) = state.owner.get(&body) {
            if let Some(was) = state.speeds.get_mut(body) {
                *was = p.vel(*was);
            }
            state.warped.push((Went::Prop(e), p));
        } else if let Some((e, ride)) = rides.iter_mut().find(|(_, r)| r.v.body == Some(body)) {
            ride.warped(&p);
            state.warped.push((Went::Vehicle(*e), p));
        } else if let Some(id) = state.physics.world.bodies.get(body).and_then(physics::warp_of) {
            state.warped.extend(Entity::try_from_bits(id).map(|e| (Went::Warp(e), p)));
        } else if let Some(owner) = ragdolls.and_then(|r| r.root_whose(body)) {
            state.warped.push((Went::Ragdoll(owner), p));
        }
    }
}

/// `blow` (a prop, where, which way and how hard it threw, how much it
/// did) among `blows`, or instead of the one there for the same prop if
/// it's worse.
fn worst(blows: &mut Vec<(Entity, Vec3, Vec3, f32)>, blow: (Entity, Vec3, Vec3, f32)) {
    match blows.iter_mut().find(|b| b.0 == blow.0) {
        Some(had) if had.3 < blow.3 => *had = blow,
        Some(_) => {}
        None => blows.push(blow),
    }
}

/// The blows the props took: with breaking on, they wear down those that
/// can break, and those worn out break: gone (and their joints with them;
/// whatever rested on them falls), with a burst of splinters, a crack, and
/// their pieces flung out with how they were going and the blow: a crate's
/// walls, or fragments of anything else, more for bigger ones (as many as
/// the pieces kept allow: [`crate::effects::Gibs`]; see [`crate::shards`]),
/// each a prop itself for as long as it lasts ([`Scrap`]).
#[allow(clippy::too_many_arguments)]
fn break_props(
    mut commands: Commands,
    settings: Res<crate::PlayerSettings>,
    mut state: ResMut<Props>,
    mut props: Query<&mut Prop>,
    scraps: Query<&Scrap>,
    assets: Option<Res<PropAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    (mut effects, mut gibs): (ResMut<crate::effects::Effects>, ResMut<crate::effects::Gibs>),
    mut sfx: ResMut<Sfx>,
    mut rng: Local<Option<crate::maze::Rng>>,
) {
    let mut lying = scraps.iter().len();
    state.lying = lying;
    let hits = std::mem::take(&mut state.hits);
    let mut broken = std::mem::take(&mut state.smashed);
    broken.dedup_by_key(|b| b.0);
    let gone: Vec<Entity> = broken.iter().map(|b| b.0).collect();
    // (Those broken as they'd break of themselves: not twice over.)
    for b in std::mem::take(&mut state.shattered) {
        if !broken.iter().any(|(e, _)| *e == b.0) {
            broken.push(b);
        }
    }
    let Some(assets) = assets.filter(|_| settings.prop_damage || !broken.is_empty()) else { return };
    let rng = rng.get_or_insert_with(|| crate::maze::Rng::new(0xC2A7E));
    for (e, _, blow, damage) in hits.into_iter().filter(|_| settings.prop_damage) {
        let Ok(mut prop) = props.get_mut(e) else { continue };
        if !prop.health.is_finite() || broken.iter().any(|(b, _)| *b == e) || scraps.get(e).is_ok_and(|s| s.age < s.sturdy) {
            continue;
        }
        prop.health -= damage;
        if prop.health <= 0.0 {
            broken.push((e, blow));
        }
    }
    for (e, blow) in broken {
        let Ok(prop) = props.get(e) else { continue };
        let Some(solid) = state.physics.solid(prop.body, prop.shape) else { continue };
        commands.entity(e).despawn();
        let (stuff, shape) = (prop.stuff, prop.shape);
        // (Thrown up off the ground it's on: up as it is there.)
        let up = state.physics.field().up(solid.pos);
        effects.burst(crate::effects::Burst::Chips(chip(stuff)), solid.pos, blow.normalize_or(up));
        // (A piece of a wreck is steel that does break: it clangs.)
        let sound = if stuff == Stuff::Steel { Sound::thud(stuff) } else { Sound::broken(stuff) };
        sfx.cue(sound, Some(solid.pos), 1.0, (1.0 / shape.size().sqrt()).clamp(0.7, 1.4));
        let pieces: Vec<Arc<Vec<ShardLook>>>;
        let unit = |rng: &mut crate::maze::Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        // A scrap goes in splinters: the fragments of itself made ready
        // with it, from where they were in it (as many as may be made),
        // only seen (or there'd be no end of it).
        if let Ok(Scrap { of: Splinters::Made(splinters), .. }) = scraps.get(e) {
            for piece in splinters.iter().take(gibs.budget(splinters.len())) {
                let out = solid.rot * piece.middle;
                let vel = solid.vel + blow * 0.5 + out.normalize_or(up) * (1.0 + unit(rng)) + up * (0.5 + unit(rng));
                let spin = Vec3::new(unit(rng) - 0.5, unit(rng) - 0.5, unit(rng) - 0.5) * 20.0;
                let debris = crate::effects::Debris::new(vel, spin, piece.half.min_element().max(0.01), 3.0 + 2.0 * unit(rng), false);
                let look = (Mesh3d(piece.mesh.clone()), MeshMaterial3d(piece.material.clone()));
                crate::effects::tear_off(&mut commands, &mut gibs, look, piece.placed, (solid.pos + out, solid.rot), debris);
            }
            continue;
        }
        if let Ok(Scrap { of: Splinters::Shard(of, k), .. }) = scraps.get(e) {
            let splinters = &of[*k].splinters;
            for piece in splinters.iter().take(gibs.budget(splinters.len())) {
                let out = solid.rot * piece.middle;
                let at = solid.pos + out;
                let vel = solid.vel + blow * 0.5 + out.normalize_or(up) * (1.0 + unit(rng)) + up * (0.5 + unit(rng));
                let spin = Vec3::new(unit(rng) - 0.5, unit(rng) - 0.5, unit(rng) - 0.5) * 20.0;
                let debris = crate::effects::Debris::new(vel, spin, piece.half.min_element().max(0.01), 3.0 + 2.0 * unit(rng), false);
                let outside = piece.outside.clone().map(|m| (Mesh3d(m), MeshMaterial3d(assets.look(stuff, false))));
                let cut = piece.cut.clone().map(|m| (Mesh3d(m), MeshMaterial3d(assets.inner[stuff as usize].clone())));
                crate::effects::tear_off_parts(&mut commands, &mut gibs, (outside, cut), Transform::IDENTITY, (at, solid.rot), debris);
            }
            continue;
        }
        // (Each as which of the pieces made together it is.)
        let chosen: Vec<(&Arc<Vec<ShardLook>>, usize)> = match (shape, stuff) {
            // A crate: its six walls, a few split in two between boards
            // (fewer if fewer pieces may be made).
            (Shape::Box(_), Stuff::Crate) => {
                let mut split = rng.below(64) as u8;
                while 6 + split.count_ones() as usize > gibs.budget(12).max(6) && split != 0 {
                    split &= split - 1;
                }
                pieces = vec![state.shards(&mut meshes, shape, stuff, Way::Walls(false)), state.shards(&mut meshes, shape, stuff, Way::Walls(true))];
                let (whole, halves) = (&pieces[0], &pieces[1]);
                match (whole.len(), halves.len()) {
                    (6, 12) => (0..6).flat_map(|k| if split & (1 << k) != 0 { vec![(halves, 2 * k), (halves, 2 * k + 1)] } else { vec![(whole, k)] }).collect(),
                    _ => (0..whole.len()).map(|k| (whole, k)).collect(),
                }
            }
            _ => {
                let n = ((FRAGMENTS.0 + FRAGMENTS.1 * shape.size()).round() as usize).clamp(3, FRAGMENTS.2);
                pieces = vec![state.shards(&mut meshes, shape, stuff, Way::Fragments(gibs.budget(n).max(2) as u8, rng.below(WAYS as usize) as u8))];
                (0..pieces[0].len()).map(|k| (&pieces[0], k)).collect()
            }
        };
        let (look, inner) = (assets.look(stuff, false), assets.inner[stuff as usize].clone());
        for (of, k) in chosen {
            let piece = &of[k];
            let at = solid.pos + solid.rot * piece.middle;
            let out = (solid.rot * piece.middle).normalize_or(up);
            let vel = solid.vel + blow + out * (1.5 + 2.0 * unit(rng)) + up * (1.0 + unit(rng));
            let spin = Vec3::new(unit(rng) - 0.5, unit(rng) - 0.5, unit(rng) - 0.5) * 12.0;
            let life = 5.0 + 3.0 * unit(rng);
            let cut = piece.cut.clone().map(|m| (Mesh3d(m), MeshMaterial3d(inner.clone())));
            // A scrap, a prop while it lasts (as many as may be made, and
            // may lie about; not what was all inside, with none of the
            // outside to show): a box about as big as it is, a wall as it
            // is, a fragment a little inside its corners.
            if let Some(outside) = piece.outside.clone().filter(|_| lying < SCRAPS && gibs.left() > 0 && !gone.contains(&e)) {
                let fits = if piece.thin.is_some() { 2.0 } else { 1.6 };
                let scrap = Shape::Box((piece.half * fits).max(Vec3::splat(0.02)));
                let body = state.physics.add_built(scrap, stuff, at, solid.rot, false);
                if let Some(b) = state.physics.world.bodies.get_mut(body) {
                    b.set_linvel(vel, true);
                    b.set_angvel(spin * 0.5, true);
                }
                // (Whatever hurts it at all breaks it.)
                let prop = Prop { body, shape: scrap, stuff, health: f32::MIN_POSITIVE };
                let seen = (Mesh3d(outside), MeshMaterial3d(look.clone()), Transform::from_translation(at).with_rotation(solid.rot));
                let made = commands.spawn((MazeEntity, prop, seen, Scrap { age: 0.0, life, sturdy: 0.0, of: Splinters::Shard(of.clone(), k) })).id();
                if let Some(cut) = cut {
                    commands.spawn((cut, Transform::IDENTITY, ChildOf(made)));
                }
                state.owner.insert(body, made);
                gibs.spend(1);
                lying += 1;
                continue;
            }
            let debris = crate::effects::Debris::new(vel, spin, piece.half.min_element().max(0.01), life, false);
            let outside = piece.outside.clone().map(|m| (Mesh3d(m), MeshMaterial3d(look.clone())));
            crate::effects::tear_off_parts(&mut commands, &mut gibs, (outside, cut), Transform::IDENTITY, (at, solid.rot), debris);
        }
    }
}

/// Scraps last as long as pieces do, shrink away at the end, and go.
/// Frozen while paused.
fn fade_scraps(mut commands: Commands, time: Res<Time>, game: Res<crate::GameState>, mut scraps: Query<(Entity, &mut Scrap, &mut Transform)>) {
    if !game.simulating() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    for (e, mut scrap, mut tf) in &mut scraps {
        scrap.age += dt;
        if scrap.age >= scrap.life {
            commands.entity(e).despawn();
            continue;
        }
        let left = ((scrap.life - scrap.age) / 0.5).clamp(0.0, 1.0);
        if left < 1.0 {
            tf.scale = Vec3::splat(left.max(1e-3));
        }
    }
}

/// A box `half` its size each way (about its middle) cut into `n` pieces
/// (a pane of glass broken: [`crate::windows`]):
/// each time the biggest one so far cut across its longest side, somewhere
/// near the middle. Each piece's middle and half its size.
pub fn chunks(half: Vec3, n: usize, rng: &mut crate::maze::Rng) -> Vec<(Vec3, Vec3)> {
    let mut pieces = vec![(Vec3::ZERO, half)];
    while pieces.len() < n {
        let (k, _) = pieces.iter().enumerate().fold((0, -1.0), |best, (k, (_, h))| {
            let v = h.x * h.y * h.z;
            if v > best.1 { (k, v) } else { best }
        });
        let (c, h) = pieces.swap_remove(k);
        let axis = if h.x >= h.y && h.x >= h.z { 0 } else if h.y >= h.z { 1 } else { 2 };
        let f = 0.35 + 0.3 * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        // From the low side: the first so far across, the second the rest.
        let (lo, len) = (c[axis] - h[axis], 2.0 * h[axis]);
        let (mut a, mut b) = ((c, h), (c, h));
        a.1[axis] = len * f * 0.5;
        a.0[axis] = lo + a.1[axis];
        b.1[axis] = len * (1.0 - f) * 0.5;
        b.0[axis] = lo + len * f + b.1[axis];
        pieces.push(a);
        pieces.push(b);
    }
    pieces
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
                // Hanging a little when slack (down as it is there).
                let slack = props.physics.world.impulse_joints.get(j.handle).map_or(0.0, |r| {
                    let length = r.data.limits(rapier3d::prelude::JointAxis::LinX).map_or(0.0, |l| l.max);
                    (length - a.distance(b)).max(0.0)
                });
                let field = props.physics.field();
                let down = if field.level() { Vec3::NEG_Y } else { field.down((a + b) * 0.5) };
                let sag = |t: f32| down * (slack * 0.5 * 4.0 * t * (1.0 - t));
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
    use crate::physics::Joint;

    #[test]
    fn a_bodys_speed_is_kept_for_it_alone_not_for_another_in_its_slot() {
        // The speeds are found by each body's slot in the simulation: a body made where another was (the same
        // slot, a later generation) has none until it's given one, and taking the old one's away again
        // afterwards doesn't take the new one's.
        let (old, new, other) = (RigidBodyHandle::from_raw_parts(7, 0), RigidBodyHandle::from_raw_parts(7, 1), RigidBodyHandle::from_raw_parts(2, 0));
        let mut speeds = Speeds::default();
        assert_eq!(speeds.insert(old, Vec3::X), None);
        assert_eq!(speeds.insert(old, Vec3::Y), Some(Vec3::X));
        assert_eq!(speeds.get_mut(old).copied(), Some(Vec3::Y));
        assert!(speeds.get_mut(new).is_none() && speeds.get_mut(other).is_none() && speeds.get_mut(RigidBodyHandle::from_raw_parts(90, 0)).is_none());
        assert_eq!(speeds.insert(new, Vec3::Z), None);
        assert!(speeds.get_mut(old).is_none());
        speeds.remove(old);
        *speeds.get_mut(new).expect("still there") = Vec3::ONE;
        assert_eq!(speeds.insert(new, Vec3::ZERO), Some(Vec3::ONE));
        speeds.remove(new);
        speeds.remove(RigidBodyHandle::from_raw_parts(90, 0));
        assert!(speeds.get_mut(new).is_none());
        assert_eq!(speeds.insert(new, Vec3::X), None);
    }

    /// A world with the props' systems' resources, the game running, and
    /// props of each of `stuffs` side by side, 1 m crates: their entities.
    fn yard(stuffs: &[Stuff]) -> (World, Vec<Entity>) {
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(crate::PlayerSettings::default());
        w.insert_resource(Player::default());
        w.insert_resource(CollisionWorld::default());
        w.insert_resource(Grip::default());
        w.insert_resource(Sfx::default());
        w.insert_resource(crate::effects::Effects::default());
        w.insert_resource(crate::effects::Gibs::default());
        w.insert_resource(PhysicsSettings::default());
        w.insert_resource(PhysicsReadout::default());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(PropAssets { looks: Stuff::ALL.iter().map(|_| [Handle::default(), Handle::default()]).collect(), inner: vec![Handle::default(); Stuff::ALL.len()] });
        w.insert_resource(Props::default());
        let stuffs = stuffs.to_vec();
        let made = w
            .run_system_once(move |mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                let at = |k: usize| Vec3::new(k as f32 * 1.0, 0.5, 0.0);
                stuffs.iter().enumerate().map(|(k, s)| spawn(&mut commands, &assets, &mut meshes, &mut props, Shape::Box(Vec3::ONE), *s, at(k), Quat::IDENTITY)).collect::<Vec<_>>()
            })
            .unwrap();
        (w, made)
    }

    #[test]
    fn a_prop_under_the_ground_of_a_planetoid_is_gone_as_one_fallen_off_the_world_is() {
        // Nothing falls off the bottom of a world whose masses pull, and under the ground of one there's
        // nothing to land on: a crate that got through it (blown through by a blast, as some of a tower's are)
        // fell to and fro through the middle for good, awake and simulated for as long as the world lasted.
        // With the settings leaving what's fallen off the world to fall on, it's left to.
        use crate::procedural::pull::{Field, Mass};
        use bevy::ecs::system::RunSystemOnce;
        for falls_on in [false, true] {
            let (mut w, _) = yard(&[]);
            let r = 10.0;
            let tris = crate::physics::tests::globe(Vec3::ZERO, r, 48, false);
            let field = Field::new(vec![Mass::ball(Vec3::ZERO, r)]);
            let mut world = CollisionWorld::new(tris.clone(), 2.0);
            world.pull = field.clone();
            w.insert_resource(world);
            let mut props = w.resource_mut::<Props>();
            props.physics.set_world(&tris);
            props.physics.set_field(field);
            if falls_on {
                w.resource_mut::<crate::PlayerSettings>().out_of_bounds = crate::OutOfBounds::Nothing;
            }
            let made = w
                .run_system_once(move |mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                    [Vec3::Y * (r + 0.5), Vec3::new(1.0, 4.0, 0.5)].map(|at| spawn(&mut commands, &assets, &mut meshes, &mut props, Shape::Box(Vec3::ONE), Stuff::Crate, at, Quat::IDENTITY))
                })
                .unwrap();
            for _ in 0..120 {
                w.run_system_once(simulate).unwrap();
            }
            assert!(w.get_entity(made[0]).is_ok(), "the crate on the ground is gone (left to fall on: {falls_on})");
            assert_eq!(w.get_entity(made[1]).is_ok(), falls_on, "the crate under the ground (left to fall on: {falls_on})");
        }
    }

    #[test]
    fn crates_break_under_shots_but_steel_does_not() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut w, made) = yard(&[Stuff::Crate, Stuff::Steel]);
        let (wood, steel) = (made[0], made[1]);
        // Shotgun pellets (9 each): thirteen don't break a metre's crate,
        // fourteen do.
        let shoot = |w: &mut World, e: Entity, n: usize| {
            for _ in 0..n {
                w.resource_mut::<Props>().hits.push((e, Vec3::ZERO, Vec3::X, 9.0));
            }
            w.run_system_once(break_props).unwrap();
        };
        shoot(&mut w, wood, 13);
        assert!(w.get_entity(wood).is_ok());
        assert!((w.get::<Prop>(wood).unwrap().health - 3.0).abs() < 1e-4);
        shoot(&mut w, wood, 1);
        assert!(w.get_entity(wood).is_err(), "the crate didn't break");
        // Steel takes anything.
        shoot(&mut w, steel, 500);
        assert!(w.get_entity(steel).is_ok() && w.get::<Prop>(steel).unwrap().health.is_infinite());
        // With breaking off, nothing breaks.
        let (mut w, made) = yard(&[Stuff::Crate]);
        w.resource_mut::<crate::PlayerSettings>().prop_damage = false;
        shoot(&mut w, made[0], 50);
        assert!(w.get_entity(made[0]).is_ok());
    }

    #[test]
    fn props_going_fast_hurt_the_props_they_hit() {
        // A block of wood a metre on a side (600 kg) on the floor, and an
        // iron ball (0.2 m across, 33 kg) sent into it: so heavy, the block
        // hardly moves, but at 30 m/s it's hurt, by about half what it can
        // take; at 5 m/s, not at all. A light crate in its place is hurt at
        // least as badly as it was by how suddenly it's sent flying.
        use bevy::ecs::system::RunSystemOnce;
        let floor = |w: &mut World| {
            let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
            let (a, b, c, d) = (at(-50.0, -50.0), at(50.0, -50.0), at(50.0, 50.0), at(-50.0, 50.0));
            w.resource_mut::<Props>().physics.set_world(&[[a, c, b], [a, d, c]]);
        };
        let hurt = |stuff: Stuff, speed: f32| -> f32 {
            let (mut w, made) = yard(&[stuff]);
            floor(&mut w);
            // (The player well out of the way.)
            w.resource_mut::<Player>().pos = Vec3::new(0.0, HALF + RADIUS, 20.0);
            for _ in 0..20 {
                w.run_system_once(simulate).unwrap();
            }
            w.resource_mut::<Props>().hits.clear();
            w.run_system_once(move |mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                let ball = Shape::Ball(0.1);
                launch(&mut commands, &assets, &mut meshes, &mut props, ball, Stuff::Steel, (Vec3::new(-2.0, 0.5, 0.0), Quat::IDENTITY), Vec3::X * speed);
            })
            .unwrap();
            let mut taken = 0.0;
            for _ in 0..30 {
                w.run_system_once(simulate).unwrap();
                taken += std::mem::take(&mut w.resource_mut::<Props>().hits).iter().filter(|h| h.0 == made[0]).map(|h| h.3).sum::<f32>();
            }
            taken
        };
        let (fast, slow) = (hurt(Stuff::Wood, 30.0), hurt(Stuff::Wood, 5.0));
        let tough = Prop::toughness(Shape::Box(Vec3::ONE), Stuff::Wood);
        assert!(fast > tough * 0.3 && fast < tough && slow == 0.0, "the block took {fast} at 30 m/s, {slow} at 5, of {tough}");
        assert!(hurt(Stuff::Crate, 30.0) >= fast * 0.5, "the crate took {}", hurt(Stuff::Crate, 30.0));
        assert_eq!(strike(STRIKE.0, 1e6), 0.0);
        assert!(strike(20.0, 120.0) > 2.0 * strike(20.0, 30.0) * 0.99 && strike(1e3, 1e6) == STRIKE.2);
    }

    #[test]
    fn thrown_crates_are_hurt_by_what_they_hit_not_by_the_throw() {
        // A crate thrown as the gravity gun throws one (26 m/s) at a block
        // of steel 3 m off: not hurt leaving the hand; hurt hitting it, but
        // not broken by one throw (nor nearly).
        use bevy::ecs::system::RunSystemOnce;
        let (mut w, made) = yard(&[Stuff::Crate]);
        w.run_system_once(|mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
            spawn(&mut commands, &assets, &mut meshes, &mut props, Shape::Box(Vec3::ONE), Stuff::Steel, Vec3::new(3.0, 0.5, 0.0), Quat::IDENTITY);
        })
        .unwrap();
        let body = w.get::<Prop>(made[0]).unwrap().body;
        let hurt = |w: &mut World| -> f32 {
            w.run_system_once(simulate).unwrap();
            let hits = std::mem::take(&mut w.resource_mut::<Props>().hits);
            hits.iter().filter(|h| h.0 == made[0]).map(|h| h.3).sum()
        };
        hurt(&mut w);
        w.resource_mut::<Props>().set_going(body, Vec3::X * 26.0);
        let thrown: f32 = (0..3).map(|_| hurt(&mut w)).sum();
        assert_eq!(thrown, 0.0, "hurt by being thrown");
        let hit: f32 = (0..20).map(|_| hurt(&mut w)).sum();
        let can = Prop::toughness(Shape::Box(Vec3::ONE), Stuff::Crate);
        assert!(hit > can * 0.3 && hit < can * 0.8, "hitting the steel: {hit} of {can}");
    }

    #[test]
    fn a_scrap_of_something_else_breaks_into_the_fragments_made_for_it_where_they_were_in_it() {
        // A piece of a wreck (or of a tree): a scrap with two fragments of
        // itself, their meshes made in the frame of what it was a piece of,
        // 20 m off. Too new, it takes no harm; later, hurt, it's gone and
        // its fragments fly from where each was in it, each mesh placed
        // from its fragment's middle (not from the scrap's, 20 m away).
        use crate::effects::Debris;
        use bevy::ecs::system::RunSystemOnce;
        let (mut w, _) = yard(&[]);
        let (at, turn) = (Vec3::new(5.0, 3.0, -2.0), Quat::from_rotation_y(0.7));
        let far = Vec3::new(20.0, 1.0, 0.0);
        let splinter = |by: Vec3| Splinter { mesh: Handle::default(), material: Handle::default(), middle: by, half: Vec3::splat(0.1), placed: Transform::from_translation(-(far + by)) };
        let made = Arc::new(vec![splinter(Vec3::X * 0.2), splinter(Vec3::X * -0.2)]);
        let scrap = w
            .run_system_once(move |mut commands: Commands, assets: Res<PropAssets>, mut props: ResMut<Props>, mut gibs: ResMut<crate::effects::Gibs>| {
                props.scrap(&mut commands, &assets, &mut gibs, (Shape::Box(Vec3::new(0.8, 0.2, 0.2)), Stuff::Wood, 1.0), (at, turn), (Vec3::ZERO, Vec3::ZERO), 8.0, made.clone())
            })
            .unwrap()
            .expect("a scrap");
        assert_eq!(w.get::<Prop>(scrap).unwrap().stuff, Stuff::Wood);
        let smash = |w: &mut World| {
            w.resource_mut::<Props>().hits.push((scrap, Vec3::ZERO, Vec3::X, 5.0));
            w.run_system_once(break_props).unwrap();
            w.insert_resource(crate::effects::Gibs::default());
        };
        smash(&mut w);
        assert!(w.get_entity(scrap).is_ok(), "broken as soon as it was made");
        w.get_mut::<Scrap>(scrap).unwrap().age = STURDY + 0.1;
        smash(&mut w);
        assert!(w.get_entity(scrap).is_err());
        let mut pieces = w.query_filtered::<(&Transform, &Children), With<Debris>>();
        let found: Vec<(Vec3, Entity)> = pieces.iter(&w).map(|(tf, c)| (tf.translation, c[0])).collect();
        assert_eq!(found.len(), 2);
        for (root, look) in found {
            // (Where a corner of its mesh at the fragment's middle, as
            // made, is drawn: at the piece's own middle.)
            let by = turn.inverse() * (root - at);
            assert!((by.abs() - Vec3::X * 0.2).length() < 1e-4, "a fragment {by} from the scrap's middle");
            let placed = w.get::<Transform>(look).unwrap();
            assert!(placed.transform_point(far + by).length() < 1e-4, "its mesh {} off", placed.transform_point(far + by));
        }
    }

    #[test]
    fn broken_props_come_apart_into_their_own_pieces() {
        // A crate: its six walls (some split in two), each its outside and
        // where it broke, and a prop itself; a second crate the same size
        // breaks into the same meshes. A wooden ball: fragments of itself,
        // more for a bigger one.
        use crate::effects::Debris;
        use bevy::ecs::system::RunSystemOnce;
        let (mut w, made) = yard(&[Stuff::Crate, Stuff::Crate]);
        let pieces = |w: &mut World| -> Vec<usize> {
            let mut q = w.query::<(&Debris, &Children)>();
            q.iter(w).map(|(_, c)| c.len()).collect()
        };
        let scraps = |w: &mut World| -> Vec<(Entity, usize)> {
            let mut q = w.query_filtered::<(Entity, &Children), (With<Scrap>, With<Prop>, With<Mesh3d>)>();
            q.iter(w).map(|(e, c)| (e, c.len())).collect()
        };
        let smash = |w: &mut World, e: Entity| {
            w.resource_mut::<Props>().hits.push((e, Vec3::ZERO, Vec3::X, 1000.0));
            w.run_system_once(break_props).unwrap();
            w.insert_resource(crate::effects::Gibs::default());
        };
        smash(&mut w, made[0]);
        let first = scraps(&mut w);
        assert!((6..=12).contains(&first.len()) && first.iter().all(|b| b.1 == 1) && pieces(&mut w).is_empty(), "{first:?}");
        let meshes = w.resource::<Assets<Mesh>>().len();
        smash(&mut w, made[1]);
        assert!(scraps(&mut w).len() > first.len());
        assert_eq!(w.resource::<Assets<Mesh>>().len(), meshes, "made the walls again");
        // The scraps fall and lie about as props do: on the floor, or on
        // each other, none through it.
        w.resource_mut::<Props>().physics.set_world(&crate::combat::quad(Vec3::new(-50.0, 0.0, -50.0), Vec3::new(-50.0, 0.0, 50.0), Vec3::new(50.0, 0.0, 50.0), Vec3::new(50.0, 0.0, -50.0)));
        for _ in 0..180 {
            w.run_system_once(simulate).unwrap();
        }
        let lying: Vec<Vec3> = scraps(&mut w).iter().map(|b| w.get::<Transform>(b.0).unwrap().translation).collect();
        assert!(lying.iter().all(|p| p.y > 0.0 && p.y < 0.6), "{lying:?}");
        // One hurt at all goes in splinters: the fragments of itself made
        // ready with it, as big as they were in it (not itself again,
        // smaller); not more scraps.
        let (all, hurt, seen) = (scraps(&mut w).len(), scraps(&mut w)[0].0, pieces(&mut w).len());
        w.resource_mut::<Props>().hits.push((hurt, Vec3::ZERO, Vec3::X, 0.5));
        let was = w.get::<Mesh3d>(hurt).map(|m| m.0.clone());
        let meshes = w.resource::<Assets<Mesh>>().len();
        w.run_system_once(break_props).unwrap();
        assert_eq!(w.resource::<Assets<Mesh>>().len(), meshes, "its fragments weren't ready");
        let mut q = w.query::<(&Transform, &Mesh3d, &ChildOf)>();
        let again = q.iter(&w).filter(|(_, m, c)| Some(&m.0) == was.as_ref() && w.get::<Debris>(c.parent()).is_some()).count();
        assert!(again == 0 && pieces(&mut w).len() >= seen + 2, "{again} of itself, {} pieces from {seen}", pieces(&mut w).len());
        assert!(q.iter(&w).all(|(tf, ..)| tf.scale == Vec3::ONE));
        assert!(w.get_entity(hurt).is_err() && scraps(&mut w).len() == all - 1 && pieces(&mut w).len() >= 2, "{} scraps, {} pieces", scraps(&mut w).len(), pieces(&mut w).len());
        // The rest go as pieces do, after a while; and out of the simulation.
        for _ in 0..9 * 60 {
            w.run_system_once(fade_scraps).unwrap();
        }
        w.run_system_once(simulate).unwrap();
        assert!(scraps(&mut w).is_empty() && w.resource::<Props>().owner.is_empty(), "{} left", w.resource::<Props>().owner.len());
        let mut counts = Vec::new();
        for r in [0.25, 1.0] {
            let (mut w, _) = yard(&[]);
            let ball = w
                .run_system_once(move |mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                    spawn(&mut commands, &assets, &mut meshes, &mut props, Shape::Ball(r), Stuff::Wood, Vec3::Y * 2.0, Quat::IDENTITY)
                })
                .unwrap();
            smash(&mut w, ball);
            // (Each a scrap, its outside its own and where it broke a
            // child; or only seen, both children.)
            let (made, seen) = (scraps(&mut w), pieces(&mut w));
            assert!(made.len() + seen.len() >= 3 && made.iter().all(|c| c.1 == 1) && seen.iter().all(|c| *c == 2), "{made:?} {seen:?}");
            assert!(!made.is_empty(), "no scraps of a ball");
            counts.push(made.len() + seen.len());
        }
        assert!(counts[1] > counts[0], "{counts:?}");
    }

    #[test]
    #[ignore]
    fn how_long_breaking_fifty_crates_takes() {
        // A blast in fifty crates (their walls made once, then shared).
        use bevy::ecs::system::RunSystemOnce;
        for round in 0..2 {
            let (mut w, made) = yard(&[Stuff::Crate; 50]);
            w.insert_resource(crate::effects::Gibs::new(1000));
            for (k, e) in made.iter().enumerate() {
                w.resource_mut::<Props>().hits.push((*e, Vec3::ZERO, Vec3::X, 1000.0 + k as f32));
            }
            let t = bevy::platform::time::Instant::now();
            w.run_system_once(break_props).unwrap();
            eprintln!("round {round}: {:.2} ms", t.elapsed().as_secs_f64() * 1000.0);
        }
    }

    #[test]
    fn a_broken_crates_joints_go_with_it() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut w, made) = yard(&[Stuff::Crate, Stuff::Crate, Stuff::Crate]);
        // The middle one welded to each of the others.
        w.run_system_once(simulate).unwrap();
        let mut props = w.resource_mut::<Props>();
        let body = |props: &Props, e: Entity| props.owner.iter().find(|(_, o)| **o == e).map(|(h, _)| *h).unwrap();
        let settings = crate::physics::JointSettings::default();
        for k in [0, 2] {
            let (a, b) = (body(&props, made[1]), body(&props, made[k]));
            let end = |body| crate::physics::End { body, point: Vec3::new(0.5, 0.5, 0.0), normal: Vec3::X };
            let handle = props.physics.join(Joint::Weld, end(a), end(b), &settings).expect("welded");
            props.joins.push(Join { handle, kind: Joint::Weld, a: made[1], b: Some(made[k]) });
        }
        assert_eq!((props.joins.len(), props.physics.world.impulse_joints.len()), (2, 2));
        props.hits.push((made[1], Vec3::ZERO, Vec3::Y, 1000.0));
        w.run_system_once(break_props).unwrap();
        w.run_system_once(simulate).unwrap();
        // (Its scraps are props too, while they last.)
        let scraps = w.query::<&Scrap>().iter(&w).count();
        let props = w.resource::<Props>();
        assert_eq!((props.joins.len(), props.physics.world.impulse_joints.len(), props.owner.len()), (0, 0, 2 + scraps));
        assert!(w.get_entity(made[0]).is_ok() && w.get_entity(made[2]).is_ok());
    }

    #[test]
    fn a_fixed_prop_stays_where_it_was_put() {
        // Two over nothing, the first fixed: it stays, the other falls.
        use bevy::ecs::system::RunSystemOnce;
        let (mut w, made) = yard(&[Stuff::Stone, Stuff::Stone]);
        w.resource_mut::<Props>().fix(made[0]);
        for _ in 0..30 {
            w.run_system_once(simulate).unwrap();
        }
        let props = w.resource::<Props>();
        let y = |e: Entity| props.owner.iter().find(|(_, o)| **o == e).and_then(|(b, _)| props.physics.solid(*b, Shape::Box(Vec3::ONE))).map(|s| s.pos.y);
        assert_eq!(y(made[0]), Some(0.5));
        assert!(y(made[1]).is_none_or(|y| y < 0.0), "{:?}", y(made[1]));
    }

    #[test]
    fn on_the_side_of_a_ball_a_crate_dropped_on_someone_stands_on_their_head() {
        // Someone standing on the side of a ball 10 m round (up along x),
        // and a board let go of just over them: it comes to rest on top of
        // their head, their body standing along their own up in the
        // simulation, not the world's.
        use crate::procedural::pull::{Field, Frame, Mass};
        use bevy::ecs::system::RunSystemOnce;
        let r = 10.0;
        let (mut w, _) = yard(&[]);
        let tris = crate::physics::tests::globe(Vec3::ZERO, r, 48, false);
        let field = Field::new(vec![Mass::ball(Vec3::ZERO, r)]);
        {
            let mut props = w.resource_mut::<Props>();
            props.physics.set_world(&tris);
            props.physics.set_field(field.clone());
        }
        let mut world = CollisionWorld::new(tris, 2.0);
        world.pull = field;
        w.insert_resource(world);
        let mut player = Player::default();
        (player.frame, player.pos, player.mode) = (Frame::upright(Vec3::X), Vec3::X * (r + HALF + RADIUS), MoveMode::Walk);
        w.insert_resource(player);
        // (The top of their capsule, which is a little thinner than they
        // are, as the props see it.)
        let head = r + 2.0 * (HALF + RADIUS) - 0.015;
        let dropped = w
            .run_system_once(move |mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                // (A board, flat side down: it lies steady on a head.)
                spawn(&mut commands, &assets, &mut meshes, &mut props, Shape::Box(Vec3::new(0.8, 0.3, 0.8)), Stuff::Crate, Vec3::X * (head + 0.2), Quat::from_rotation_arc(Vec3::Y, Vec3::X))
            })
            .unwrap();
        for _ in 0..150 {
            w.run_system_once(simulate).unwrap();
        }
        let body = w.get::<Prop>(dropped).unwrap().body;
        let at = w.resource::<Props>().physics.pose(body).unwrap().0;
        assert!((at.x - (head + 0.15)).abs() < 0.03 && Vec2::new(at.y, at.z).length() < 0.1, "came to rest at {at}");
    }

    #[test]
    fn a_new_worlds_down_reaches_the_simulation_and_a_level_one_puts_it_back() {
        // A world of one planetoid: the simulation falls towards it (and
        // not by Rapier's gravity); then a maze, level: as ever.
        use bevy::ecs::system::RunSystemOnce;
        use procedural::{Kind, PlanetoidSettings, ProcSettings};
        let (mut w, _) = yard(&[]);
        let one = PlanetoidSettings { count: 1, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, size: 10.0, ..default() };
        let planet = procedural::generate(&ProcSettings { kind: Kind::Planetoids, planetoids: one, ..default() }, 1).expect("made");
        let mut world = CollisionWorld::new(planet.collision.clone(), planet.cell);
        world.pull = planet.pull.clone();
        let pull = planet.pull.clone();
        w.insert_resource(world);
        w.insert_resource(CurrentWorld { level: Level::Procedural(Box::new(planet)), settings: default(), generation_ms: 0.0, triangles: 0, vertices: 0 });
        w.run_system_once(simulate).unwrap();
        let physics = &w.resource::<Props>().physics;
        assert!(*physics.field() == pull && physics.world.gravity == Vec3::ZERO);
        let s = crate::MazeSettings { size_2d: [4, 4], ..default() };
        let maze = crate::maze::Maze::generate(crate::geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
        w.insert_resource(CollisionWorld::default());
        w.insert_resource(CurrentWorld { level: Level::Maze { maze, build: s.build_params(), polygons: (0, 0) }, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 });
        w.run_system_once(simulate).unwrap();
        let physics = &w.resource::<Props>().physics;
        assert!(physics.field().level() && physics.world.gravity == Vec3::NEG_Y * gee() && physics.world.integration_parameters.contact_clustering);
    }

    #[test]
    fn broken_boxes_come_apart_into_pieces_that_fill_them() {
        let mut rng = crate::maze::Rng::new(3);
        let half = Vec3::new(0.5, 0.3, 0.8);
        for n in [1, 6, 10] {
            let pieces = chunks(half, n, &mut rng);
            assert_eq!(pieces.len(), n);
            // As much of them as there was of it, all within it.
            let volume: f32 = pieces.iter().map(|(_, h)| 8.0 * h.x * h.y * h.z).sum();
            assert!((volume - 8.0 * half.x * half.y * half.z).abs() < 1e-4, "{volume}");
            for (c, h) in &pieces {
                assert!(((*c - *h).cmpge(-half - 1e-5).all() && (*c + *h).cmple(half + 1e-5).all()), "{c} {h}");
                assert!(h.min_element() > 0.0);
            }
        }
    }

    #[test]
    fn what_breaks_and_how_much_it_takes() {
        // What breaks and how much it takes: a metre's crate 120, half the
        // size 60; stone, steel and rubber never.
        assert_eq!(Prop::toughness(Shape::Box(Vec3::ONE), Stuff::Crate), 120.0);
        assert!((Prop::toughness(Shape::Box(Vec3::splat(0.5)), Stuff::Crate) - 60.0).abs() < 1e-4);
        for stuff in [Stuff::Stone, Stuff::Steel, Stuff::Rubber] {
            assert!(Prop::toughness(Shape::Ball(0.5), stuff).is_infinite());
        }
    }

    /// A yard with a floor, a walker standing on it at the middle facing
    /// along x, props of `things` (1 m cubes, where and of what), and the
    /// player 4 m off along -z: the walker and the props.
    fn by_a_walker(things: &[(Vec3, Stuff)]) -> (World, Entity, Vec<Entity>) {
        use bevy::ecs::system::RunSystemOnce;
        let (mut w, _) = yard(&[]);
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let tris = [[at(-50.0, -50.0), at(50.0, 50.0), at(50.0, -50.0)], [at(-50.0, -50.0), at(-50.0, 50.0), at(50.0, 50.0)]];
        w.insert_resource(CollisionWorld::new(tris.to_vec(), 2.0));
        w.resource_mut::<Props>().physics.set_world(&tris);
        w.insert_resource(crate::spawn::SpawnSettings::default());
        let things = things.to_vec();
        let made = w
            .run_system_once(move |mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                things.iter().map(|(pos, stuff)| spawn(&mut commands, &assets, &mut meshes, &mut props, Shape::Box(Vec3::ONE), *stuff, *pos, Quat::IDENTITY)).collect::<Vec<_>>()
            })
            .unwrap();
        let mut rng = crate::maze::Rng::new(3);
        let mut brain = crate::enemies::Brain::new(crate::enemies::Species::Walker, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        brain.body.yaw = crate::procedural::pull::Frame::LEVEL.yaw(Vec3::X);
        let walker = w.spawn(Creature::bare(brain)).id();
        let mut player = w.resource_mut::<Player>();
        (player.pos, player.mode) = (Vec3::new(0.0, HALF + RADIUS, -4.0), MoveMode::Walk);
        w.run_system_once(simulate).unwrap();
        (w, walker, made)
    }

    /// `frames` frames of the walker walking (forwards, as it faces, at
    /// `ahead` of its pace: none, it stands), each followed by the props'
    /// step.
    fn walk(w: &mut World, e: Entity, ahead: f32, frames: usize) {
        use bevy::ecs::system::RunSystemOnce;
        for _ in 0..frames {
            let settings = w.resource::<crate::PlayerSettings>().clone();
            w.resource_scope(|w, mut world: Mut<CollisionWorld>| {
                let mut c = w.get_mut::<Creature>(e).unwrap();
                let input = crate::player::MoveInput { dir: Vec2::Y * ahead, ..default() };
                crate::player::step(&mut c.brain.body, &mut world, &settings, input, 0.016);
            });
            w.run_system_once(simulate).unwrap();
        }
    }

    /// Right clicked with `tool` on what's at `at` (the player looking
    /// there): what it says.
    fn click(w: &mut World, tool: crate::spawn::Spawnable, at: Vec3) -> String {
        use bevy::ecs::system::RunSystemOnce;
        {
            let mut p = w.resource_mut::<Player>();
            let d = (at - p.eye()).normalize();
            (p.yaw, p.pitch) = (crate::procedural::pull::Frame::LEVEL.yaw(d), d.y.asin());
        }
        let used = move |mut s: ResMut<crate::spawn::SpawnSettings>,
                         mut world: ResMut<CollisionWorld>,
                         p: Res<Player>,
                         mut props: ResMut<Props>,
                         bodies: Query<&Prop>,
                         creatures: Query<(Entity, &Creature)>| {
            crate::spawn::use_tool(tool, &mut s, &mut world, &p, &mut props, &bodies, &creatures)
        };
        w.run_system_once(used).unwrap()
    }

    fn walker_at(w: &World, e: Entity) -> Vec3 {
        w.get::<Creature>(e).unwrap().brain.body.pos
    }

    #[test]
    fn a_creature_roped_to_the_world_walks_no_further_than_the_rope() {
        // A walker roped by its side to the floor 2 m off: walking on, it
        // goes round as far as the rope lets it and no further, on its feet;
        // unjoined, it walks off.
        use crate::spawn::Spawnable;
        let (mut w, e, _) = by_a_walker(&[]);
        let rope = Spawnable::Joint(Joint::Rope);
        assert_eq!(click(&mut w, rope, Vec3::new(0.0, 0.9, -0.45)), "Rope: now right click what to join it to (or the world)");
        assert_eq!(click(&mut w, rope, Vec3::new(0.0, 0.0, -2.0)), "Rope made");
        let joins = &w.resource::<Props>().joins;
        assert!(joins.len() == 1 && joins[0].a == e && joins[0].b.is_none());
        let handle = joins[0].handle;
        let (a, b) = w.resource::<Props>().physics.joint_ends(handle).expect("tied");
        let length = a.distance(b);
        walk(&mut w, e, 1.0, 180);
        let (a, b) = w.resource::<Props>().physics.joint_ends(handle).expect("still tied");
        let pos = walker_at(&w, e);
        assert!(a.distance(b) < length + 0.05, "the rope's {length} m, its ends {} m apart", a.distance(b));
        assert!(pos.x < 1.7 && pos.x > 0.5, "roped, it walked to {pos}");
        assert!((pos.y - (HALF + RADIUS)).abs() < 0.05 && w.get::<Creature>(e).unwrap().brain.body.grounded, "off its feet at {pos}");
        assert!(w.get::<Creature>(e).unwrap().brain.tied);
        assert_eq!(click(&mut w, Spawnable::Unjoin, pos), "1 joint taken off");
        walk(&mut w, e, 1.0, 120);
        assert!(walker_at(&w, e).x > pos.x + 3.0, "let go, it only went from {pos} to {}", walker_at(&w, e));
        // (Its stand-in gone with the joint.)
        assert!(w.resource::<Props>().stand_ins.is_empty() && !w.get::<Creature>(e).unwrap().brain.tied);
    }

    #[test]
    fn a_crate_welded_to_a_creature_goes_where_it_goes() {
        // A crate beside a walker, welded to it: the walker walks off with
        // it, the crate kept beside it as it was, square as it was.
        use crate::spawn::Spawnable;
        let (mut w, e, made) = by_a_walker(&[(Vec3::new(-1.2, 0.5, 0.0), Stuff::Crate)]);
        let weld = Spawnable::Joint(Joint::Weld);
        assert_eq!(click(&mut w, weld, Vec3::new(-1.2, 0.5, -0.5)), "Weld: now right click what to join it to (or the world)");
        assert_eq!(click(&mut w, weld, Vec3::new(0.0, 0.9, -0.45)), "Weld made");
        let held = |w: &World| w.get::<Transform>(made[0]).unwrap().translation - walker_at(w, e);
        let was = held(&w);
        walk(&mut w, e, 1.0, 120);
        assert!(walker_at(&w, e).x > 3.0, "it only got to {}", walker_at(&w, e));
        assert!(held(&w).distance(was) < 0.15, "the crate went from {was} to {} of it", held(&w));
        assert!(w.get::<Transform>(made[0]).unwrap().rotation.angle_between(Quat::IDENTITY) < 0.1);
    }

    #[test]
    fn a_creature_roped_to_something_heavy_going_off_is_yanked_after_it() {
        // A block of steel roped to a walker standing still, then set going
        // away from it (as a car drives off): the walker's yanked after it,
        // knocked down, and dragged along.
        use crate::spawn::Spawnable;
        let (mut w, e, made) = by_a_walker(&[(Vec3::new(2.5, 0.5, 0.0), Stuff::Steel)]);
        let rope = Spawnable::Joint(Joint::Rope);
        click(&mut w, rope, Vec3::new(0.1, 0.9, -0.45));
        assert_eq!(click(&mut w, rope, Vec3::new(2.5, 0.5, -0.5)), "Rope made");
        let body = w.get::<Prop>(made[0]).unwrap().body;
        for _ in 0..30 {
            w.resource_mut::<Props>().set_going(body, Vec3::X * 8.0);
            walk(&mut w, e, 0.0, 1);
        }
        let brain = &w.get::<Creature>(e).unwrap().brain;
        assert!(brain.knocked, "not knocked down");
        assert!(brain.body.pos.x > 2.5, "dragged only to {}", brain.body.pos);
        // Set going gently instead (as a car does, nought to 10 m/s in a
        // second and a half): no yank, but once it's dragged along faster
        // than it would go itself, it's knocked down all the same; not
        // before.
        let (mut w, e, made) = by_a_walker(&[(Vec3::new(2.5, 0.5, 0.0), Stuff::Steel)]);
        click(&mut w, rope, Vec3::new(0.1, 0.9, -0.45));
        assert_eq!(click(&mut w, rope, Vec3::new(2.5, 0.5, -0.5)), "Rope made");
        let body = w.get::<Prop>(made[0]).unwrap().body;
        let mut knocked_at = None;
        for k in 0..120 {
            let speed = (k as f32 / 90.0).min(1.0) * 10.0;
            w.resource_mut::<Props>().set_going(body, Vec3::X * speed);
            walk(&mut w, e, 0.0, 1);
            let b = &w.get::<Creature>(e).unwrap().brain;
            if b.knocked && knocked_at.is_none() {
                knocked_at = Some((speed, b.body.vel.length()));
            }
        }
        let (speed, going) = knocked_at.expect("never knocked down");
        assert!(speed > 5.0 && going >= crate::gravity::KNOCK_SPEED, "knocked down dragged at {going} m/s (the block at {speed})");
    }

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

    #[test]
    fn a_crate_sent_into_a_warp_on_a_wall_comes_out_of_its_twin_going_the_same_speed_unhurt() {
        // Along the floor fast into a warp's end flat on a wall (its face to
        // the west at x = 5), whose twin stands on the floor to the south
        // facing south: out of that going south as fast, its knock not a
        // knock, unhurt and unheard; and said to have gone through. (The
        // end on the wall reaching a little under the floor: one only down
        // to it has its hole's edge, a little inside it, as a sill.)
        use bevy::ecs::system::RunSystemOnce;
        use crate::procedural::warp::{Gate, Warps, facing};
        let (mut w, _) = yard(&[]);
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let mut tris = vec![[p(-50.0, 0.0, -50.0), p(50.0, 0.0, 50.0), p(50.0, 0.0, -50.0)], [p(-50.0, 0.0, -50.0), p(-50.0, 0.0, 50.0), p(50.0, 0.0, 50.0)]];
        // (The wall's face, and its top.)
        tris.extend([[p(5.0, 0.0, -6.0), p(5.0, 3.0, -6.0), p(5.0, 3.0, 6.0)], [p(5.0, 0.0, -6.0), p(5.0, 3.0, 6.0), p(5.0, 0.0, 6.0)]]);
        w.resource_mut::<Props>().physics.set_world(&tris);
        let half = Vec2::new(0.6, 0.75);
        let (wall, out) = (Gate::new(p(5.0, 0.7, 0.0), facing(Vec3::NEG_X, Vec3::Y, Vec3::NEG_Z), half), Gate::new(p(0.0, 0.7, 8.0), facing(Vec3::Z, Vec3::Y, Vec3::NEG_Z), half));
        w.resource_mut::<CollisionWorld>().warps = Warps::with_pairs(&[(wall, out)]);
        w.resource_mut::<Player>().pos = p(0.0, HALF + RADIUS, -20.0);
        let made = w
            .run_system_once(|mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                spawn(&mut commands, &assets, &mut meshes, &mut props, Shape::Box(Vec3::splat(0.5)), Stuff::Ice, Vec3::new(3.0, 0.25, 0.1), Quat::IDENTITY)
            })
            .unwrap();
        for _ in 0..10 {
            w.run_system_once(simulate).unwrap();
        }
        let body = w.get::<Prop>(made).unwrap().body;
        w.resource_mut::<Props>().set_going(body, Vec3::X * 14.0);
        let (mut going, mut through) = (Vec3::ZERO, None);
        for frame in 0..30 {
            w.run_system_once(simulate).unwrap();
            let props = w.resource::<Props>();
            let v = props.physics.world.bodies[body].linvel();
            if let Some((went, passage)) = props.warped.first() {
                through = Some((frame, *went, passage.gate, going, v));
                break;
            }
            going = v;
        }
        let (_, went, gate, before, after) = through.expect("went through");
        assert!(went == Went::Prop(made) && gate == 0 && before.x > 12.0, "{went:?} {gate} {before}");
        assert!(after.distance(Vec3::Z * before.x) < 0.5, "going {before} in, {after} out");
        for _ in 0..20 {
            w.run_system_once(simulate).unwrap();
        }
        let props = w.resource::<Props>();
        let at = props.physics.pose(body).unwrap().0;
        assert!(at.z > 9.0 && at.x.abs() < 0.7 && (at.y - 0.25).abs() < 0.05, "out at {at}");
        assert!(props.hits.iter().all(|h| h.0 != made), "hurt: {:?}", props.hits);
        assert!(!w.resource::<Sfx>().asked(Sound::Thud), "heard");
    }
}
