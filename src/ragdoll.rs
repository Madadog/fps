//! Ragdolls: a creature killed by a blow that doesn't tear it apart (see
//! [`crate::enemies::GIBS`]) falls limp instead of flying to pieces. Each
//! part of its model becomes a box-shaped body in the physics
//! ([`Physics::add_limb`]), as big as the part's mesh and together about as
//! heavy as the creature, hung from the part it hangs from in the model:
//! by a hinge where a limb bends only one way, counted from it lying
//! straight (a walker's elbows and knees, a hopper's knees, which fold
//! only as they're folded: [`Physics::hinge`]), else by a ball joint that
//! lets it swing so far either way from as it was ([`Physics::hang`]);
//! glowing bits (eyes and the like) stay fixed on the part they're on. A
//! centipede is a chain of its segments, each with its legs and fangs, bent
//! between them no further than it bends crawling. The parts meet the
//! world, props and vehicles, not characters nor each other, and start off
//! going as the creature was before the blow that laid it down; that blow
//! then lands where it hit ([`Push`]): on the part nearest there, as hard
//! as it threw the whole creature (a plain shot, by its damage), so the
//! body turns and folds round it; a blast throws each part by its own
//! distance from it (all told, as hard as it threw the whole). Parts are in
//! their own colours, not the flash of a hit.
//!
//! The body is a corpse of its own (copies of the parts' meshes following
//! the bodies), so the creature can go as it always has. It lies a while
//! ([`LIFE`]) and then shrinks away. Its parts count against the pieces kept
//! ([`Gibs`]), and no more than [`MOST`] lie about at once: past either, the
//! creature flies apart instead. Blasts throw what lies about, and tear a
//! corpse apart where they would have torn apart what it was; a shot
//! nudges the part it hits, and the rail or a shotgun tears a corpse
//! apart. With sprites (3D models off) there are no ragdolls.
//!
//! A living creature knocked hard ([`crate::enemies::Brain::knocked`]:
//! thrown, turned or shoved hard by the gravity gun, hit by a prop or a
//! vehicle, blown off its feet, nearly killed) goes limp the same way, if
//! the settings let it ([`crate::PlayerSettings::ragdolls`]): a statue
//! falls as one stone box, a fly and a bomber as one ball. It neither
//! thinks nor moves while its model lies limp (hidden, the ragdoll drawn in
//! its place; a centipede's legs still wriggle: [`Ragdolls::twist`]), its
//! body kept where the ragdoll's root part is (a centipede's segments where
//! its segments lie) so it can still be seen, hit and hurt. Once the root
//! has lain still a moment, or after [`LIMP`] seconds whatever, it gets up
//! (a statue not while it's watched: it lies as stone, as it would stand)
//! where the root lies (pushed out to where it fits; if nowhere, it tries
//! again), upright as the world's down has it there (on the side of a
//! planetoid, out of its side), facing the way its torso points (a
//! centipede following on from where its segments lie); the ragdoll's
//! parts ease over [`RISE`] seconds into its model's, posed as it goes on
//! (knocked or killed meanwhile, it falls from where they are).
//! Hurt, it flashes as it would standing; a blast or a shot pushes it by
//! what it does to the creature ([`Ragdolls::shove`]), once, as it would
//! push it standing. Killed while limp, the ragdoll stays as its corpse, in
//! its own colours and its eyes shut, going on as it was, the blow that
//! killed it landing on it too (or, if the blow tears it apart:
//! [`crate::enemies::GIBS`], the creature comes apart from where it lies,
//! as it would standing: [`Ragdolls::tear_out`]); a limp centipede
//! with a segment shot dead gets up at once where it lies, to come apart as
//! it would standing. The player goes limp the same way
//! ([`crate::player::Player::limp`]), the blow that lays them down, and
//! those that land on them lying there, as a creature's
//! ([`crate::player::Player::blow`]); dead, the body lies on (the view kept
//! on it) and never gets up.

use bevy::math::Affine3A;
use bevy::prelude::*;
use rapier3d::prelude::RigidBodyHandle;

use crate::collision::{CollisionWorld, depenetrate_along};
use crate::effects::Gibs;
use crate::enemies::Creature;
use crate::physics::Physics;
use crate::player::{HALF, Player, RADIUS};
use crate::props::{PhysicsSet, Props};
use crate::{CurrentWorld, GameState, MazeEntity};

/// How many ragdolls may lie about at once.
pub const MOST: usize = 20;
/// How long a corpse lies before it shrinks away (s, between these), and
/// how long that takes.
pub const LIFE: (f32, f32) = (6.0, 9.0);
const SHRINK: f32 = 0.5;
/// How far a part may swing from as it was (radians, each way about each
/// axis), unless it says otherwise; and how fast any part may go (m/s: thin
/// ones mustn't pass through walls), but off the bottom of the world (with
/// nothing there to pass through, one that's fallen off it, or died of
/// falling off it, goes on as fast as it fell, and faster).
pub const SWING: f32 = 0.9;
const FASTEST: f32 = 25.0;
/// Limp, it gets up once its root has gone slower than the first (m/s) for
/// the second (s), and it's lain at least the third; or after [`LIMP`],
/// whatever.
const STILL: (f32, f32, f32) = (0.5, 1.0, 1.2);
pub const LIMP: f32 = 8.0;
/// Getting up, the ragdoll eases into the model's pose over this long (s),
/// after a moment for the model to be posed where it now stands.
pub const RISE: f32 = 0.35;
const POSED: f32 = 0.05;

/// How a limb hangs from its parent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hang {
    /// A ball joint, free to swing so far either way about each axis
    /// (radians) from as it is now.
    Ball(f32),
    /// A hinge about `axis` (in the limb's own frame), its angle kept
    /// within `limits` (radians): counted from the limb lined up with its
    /// parent (`rest`: an elbow or a knee, 0 being straight), or from as
    /// it is now.
    Hinge { axis: Vec3, limits: (f32, f32), rest: bool },
}

/// How the blow that makes a ragdoll (or lands on one) pushes it: at a
/// point, a change in the whole body's speed (m/s), given to its part
/// nearest there (it turns and folds round it, the rest following through
/// the joints); or a blast from a point, reaching `radius`, throwing what's
/// at its middle at `speed`, each part by its own distance and way from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Push {
    At { at: Vec3, dv: Vec3 },
    Blast { at: Vec3, radius: f32, speed: f32 },
}

/// A shot's push on a ragdoll, with no knock of its own: so fast (m/s) for
/// each point of damage, up to so fast.
pub const SHOT: (f32, f32) = (0.05, 3.0);

/// A body laid down by a hard landing (the player's, killed or knocked down
/// by a fall) starts off going down into the ground as fast as it landed,
/// up to this (m/s), so it slams down and crumples; any faster and it'd
/// come apart at the joints.
pub const SLAM: f32 = 15.0;

/// A part of a model going limp: how it looks, where it's drawn (its
/// global transform), the middle and half size of its mesh in its own
/// frame, which part it hangs from (by index; none: the first, unless it's
/// the first), whether it stays fixed on that one rather than swinging
/// (glowing bits), how it hangs and where (in the world), and the model's
/// part it is (to ease back into); and, if it looks otherwise once what it
/// was is dead (eyes shut), how: its material, and a change to its shape
/// in its own frame.
pub struct Limb {
    pub look: (Mesh3d, MeshMaterial3d<StandardMaterial>),
    pub global: GlobalTransform,
    pub centre: Vec3,
    pub half: Vec3,
    pub parent: Option<usize>,
    pub fixed: bool,
    pub hang: Hang,
    pub at: Vec3,
    pub part: Option<Entity>,
    pub dead: Option<(Handle<StandardMaterial>, Transform)>,
    /// What it's flung off as when the ragdoll's torn apart, if not as it
    /// is: each thing it's made of on its own (a pair of eyes: each eye),
    /// its mesh and where its middle is in the part's own frame.
    pub apart: Vec<(Handle<Mesh>, Vec3)>,
}

/// `limbs`, as their parts were drawn (where the frame's transforms have
/// them, worked out after the last frame's moves), moved on `by`: as far
/// as the body they're of has gone since, so a ragdoll's laid where the
/// body is now, not a frame behind (a long way behind, falling fast).
pub fn moved(limbs: &mut [Limb], by: Vec3) {
    for l in limbs {
        l.global = GlobalTransform::from(Affine3A::from_translation(by) * l.global.affine());
        l.at += by;
    }
}

/// How a ragdoll's bodies are made: a body for each part, joined; or one
/// rigid body for the whole of it, a box (a statue) or a ball (a fly, a
/// bomber), all its parts on it as they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    Jointed,
    Box,
    Ball,
}

/// Who a living ragdoll is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Creature(Entity),
    Player,
}

/// A ragdoll to lay down: its limbs, how heavy they are all told and how
/// fast they were going before the blow that lays it down, and that blow
/// (if it pushes) and how hard it threw the body standing (m/s: a blast
/// throws the ragdoll as hard all told, see [`apply`]); how it's built, whose it is while they're alive (none:
/// a corpse) and the model it stands in for (hidden while it does), whether
/// it's a centipede's chain of segments, and the full health of what it was
/// (a blast that would have torn that apart tears its corpse apart).
pub struct Lay {
    pub limbs: Vec<Limb>,
    pub mass: f32,
    pub vel: Vec3,
    pub push: Option<Push>,
    pub thrown: Vec3,
    pub build: Build,
    pub owner: Option<Owner>,
    pub rig: Option<Entity>,
    pub chain: bool,
    pub full: f32,
}

/// One part of a ragdoll, drawn as its body is: the entity, its body,
/// where the entity is from the body, and the model's part it stands in
/// for; its own material (not a hit's flash), and how it looks once what it
/// was is dead, if otherwise (see [`Limb::dead`]); how it's turned in its
/// own frame from as it was laid (see [`Ragdolls::twist`]).
struct Piece {
    entity: Entity,
    body: RigidBodyHandle,
    offset: Transform,
    part: Option<Entity>,
    own: Handle<StandardMaterial>,
    dead: Option<(Handle<StandardMaterial>, Transform)>,
    twist: Quat,
    /// See [`Limb::apart`].
    apart: Vec<(Handle<Mesh>, Vec3)>,
}

impl Piece {
    /// Where it's drawn from its body, turned as it is.
    fn drawn(&self) -> Transform {
        self.offset.mul_transform(Transform::from_rotation(self.twist))
    }
}

struct Corpse {
    pieces: Vec<Piece>,
    bodies: Vec<RigidBodyHandle>,
    /// How heavy each body is (as `bodies`), and the full health of what it
    /// was.
    masses: Vec<f32>,
    full: f32,
    age: f32,
    life: f32,
    /// Whose it is while they live (and whose it was: a blow that killed
    /// them lands on it after, see [`Ragdolls::shove`]), and how long its
    /// root has lain still; the model hidden meanwhile; getting up, how long
    /// it's been and where each part was when it began; a centipede's chain.
    owner: Option<Owner>,
    was: Option<Owner>,
    still: f32,
    rig: Option<Entity>,
    rising: Option<(f32, Vec<Transform>)>,
    chain: bool,
}

/// The ragdolls lying about; and blasts and shots this frame that may reach
/// them (see [`Ragdolls::blast`], [`Ragdolls::shot`]).
#[derive(Resource, Default)]
pub struct Ragdolls {
    corpses: Vec<Corpse>,
    blasts: Vec<(Vec3, f32, f32, f32)>,
    shots: Vec<(Vec3, Vec3, f32, f32, bool)>,
}

impl Ragdolls {
    pub fn count(&self) -> usize {
        self.corpses.len()
    }

    /// Each ragdoll's bodies (its root first).
    #[cfg(test)]
    pub fn bodies(&self) -> Vec<Vec<RigidBodyHandle>> {
        self.corpses.iter().map(|c| c.bodies.clone()).collect()
    }

    /// Every ragdoll's pieces.
    #[cfg(test)]
    pub fn pieces(&self) -> Vec<Entity> {
        self.corpses.iter().flat_map(|c| c.pieces.iter().map(|p| p.entity)).collect()
    }

    /// Each ragdoll lying about: its pieces, and its bodies.
    pub fn lying(&self) -> impl Iterator<Item = (Vec<Entity>, &[RigidBodyHandle])> + '_ {
        self.corpses.iter().map(|c| (c.pieces.iter().map(|p| p.entity).collect(), c.bodies.as_slice()))
    }

    /// Every ragdoll's pieces, each with the body it's drawn on.
    #[cfg(test)]
    pub fn piece_bodies(&self) -> Vec<(Entity, RigidBodyHandle)> {
        self.corpses.iter().flat_map(|c| c.pieces.iter().map(|p| (p.entity, p.body))).collect()
    }

    /// How heavy each of each ragdoll's bodies is.
    #[cfg(test)]
    pub fn masses(&self) -> Vec<Vec<f32>> {
        self.corpses.iter().map(|c| c.masses.clone()).collect()
    }

    /// A blast at `at` reaching `radius`, hurting `damage` and throwing at
    /// `speed` at its middle: each ragdoll's parts it reaches are thrown, a
    /// corpse torn apart if it would have torn apart what it was.
    pub fn blast(&mut self, at: Vec3, radius: f32, damage: f32, speed: f32) {
        self.blasts.push((at, radius, damage, speed));
    }

    /// A shot from `from` along `dir` (of unit length) as far as `reach`,
    /// doing `damage`: the first ragdoll's part on its way is nudged along
    /// it; a corpse hit by something `violent` torn apart.
    pub fn shot(&mut self, from: Vec3, dir: Vec3, reach: f32, damage: f32, violent: bool) {
        self.shots.push((from, dir, reach, damage, violent));
    }

    /// A blow landing on whoever's lying limp as `owner` (pushing as `push`
    /// says); or, if it killed them, on their corpse (a living ragdoll's made
    /// a corpse as soon as what it was is dead, which may be before the blow
    /// that killed it lands). The body they lie in comes before any they
    /// left (the player's last, lying on a while after they're back).
    pub fn shove(&mut self, owner: Owner, push: Push, physics: &mut Physics) {
        let theirs = |c: &&Corpse| c.rising.is_none() && c.owner == Some(owner);
        let left = |c: &&Corpse| c.rising.is_none() && c.owner.is_none() && c.was == Some(owner);
        if let Some(c) = self.corpses.iter().find(theirs).or_else(|| self.corpses.iter().find(left)) {
            apply(physics, &c.bodies, &c.masses, push, None);
        }
    }

    /// Every ragdoll's parts as the physics has them: where each is, turned
    /// how, how big (half each way), and whether it's a ball (as big round
    /// as its half's x).
    pub fn shapes(&self, physics: &Physics) -> Vec<(Vec3, Quat, Vec3, bool)> {
        let mut out = Vec::new();
        for &b in self.corpses.iter().flat_map(|c| &c.bodies) {
            let Some(body) = physics.world.bodies.get(b) else { continue };
            for &h in body.colliders() {
                let Some(c) = physics.world.colliders.get(h) else { continue };
                let (pos, rot) = (c.translation(), c.rotation());
                if let Some(cuboid) = c.shape().as_cuboid() {
                    out.push((pos, rot, cuboid.half_extents, false));
                } else if let Some(ball) = c.shape().as_ball() {
                    out.push((pos, rot, Vec3::splat(ball.radius), true));
                }
            }
        }
        out
    }

    /// Whoever's lying limp as `owner`: each piece standing in for one of
    /// `turns`' parts turned as it says, in its own frame from as it was
    /// laid (a centipede's legs wriggling); the rest left as they are.
    pub fn twist(&mut self, owner: Owner, turns: &[(Entity, Quat)]) {
        let Some(c) = self.corpses.iter_mut().find(|c| c.owner == Some(owner) && c.rising.is_none()) else { return };
        for p in &mut c.pieces {
            if let Some((_, turn)) = turns.iter().find(|(part, _)| p.part == Some(*part)) {
                p.twist = *turn;
            }
        }
    }

    /// The pieces of whoever's lying limp as `owner`, and the model's part
    /// each stands in for.
    pub fn pieces_of(&self, owner: Owner) -> Vec<(Entity, Option<Entity>)> {
        let c = self.corpses.iter().find(|c| c.owner == Some(owner) && c.rising.is_none());
        c.map_or(Vec::new(), |c| c.pieces.iter().map(|p| (p.entity, p.part)).collect())
    }

    /// The root body of the ragdoll laid last that's still lying (none:
    /// none is).
    pub fn newest(&self) -> Option<RigidBodyHandle> {
        self.corpses.iter().rev().find_map(|c| c.bodies.first().copied())
    }

    /// Whose ragdoll `body` is the root of, if it's one's (the inner none:
    /// a corpse's).
    pub fn root_whose(&self, body: RigidBodyHandle) -> Option<Option<Owner>> {
        self.corpses.iter().find(|c| c.bodies.first() == Some(&body)).map(|c| c.owner)
    }

    /// The root body of whoever's lying limp as `owner` (none: they aren't).
    pub fn root_of(&self, owner: Owner) -> Option<RigidBodyHandle> {
        self.corpses.iter().find(|c| c.owner == Some(owner) && c.rising.is_none()).and_then(|c| c.bodies.first().copied())
    }

    /// A creature torn apart as it gets up: the ragdoll easing into its
    /// model (`rig`) goes at once, not on into the model's parts as they go.
    pub fn torn(&mut self, commands: &mut Commands, rig: Entity) {
        self.unrise(commands, rig);
    }

    /// Whoever's lying limp as `owner`, killed by a blow that tears them
    /// apart: their ragdoll taken out, its pieces and bodies gone; where each
    /// piece was drawn, by the model's part it stood in for, for the model
    /// to come apart from there, its own way (see [`follow`]).
    pub fn tear_out(&mut self, commands: &mut Commands, physics: &mut Physics, owner: Owner) -> Vec<(Entity, GlobalTransform)> {
        let Some(k) = self.corpses.iter().position(|c| c.owner == Some(owner) && c.rising.is_none()) else { return Vec::new() };
        let c = self.corpses.remove(k);
        let mut drawn = Vec::with_capacity(c.pieces.len());
        for p in &c.pieces {
            if let (Some(part), Some((pos, rot))) = (p.part, physics.pose(p.body)) {
                drawn.push((part, GlobalTransform::from(Transform::from_translation(pos).with_rotation(rot).mul_transform(p.drawn()))));
            }
            commands.entity(p.entity).try_despawn();
        }
        for &b in &c.bodies {
            physics.remove(b);
        }
        drawn
    }

    /// The ragdoll still easing into `rig` (getting up), if there's one,
    /// taken out, its pieces gone (its bodies went as it began to get up),
    /// the model left as it is.
    fn unrise(&mut self, commands: &mut Commands, rig: Entity) -> Option<Corpse> {
        let k = self.corpses.iter().position(|c| c.rig == Some(rig) && c.rising.is_some())?;
        let c = self.corpses.remove(k);
        for p in &c.pieces {
            commands.entity(p.entity).try_despawn();
        }
        Some(c)
    }
}

pub struct RagdollPlugin;

impl Plugin for RagdollPlugin {
    fn build(&self, app: &mut App) {
        // (Before the models are posed: a creature killed lying limp is a
        // corpse by then, so posing it can't leave its pieces flashing.)
        app.init_resource::<Ragdolls>().add_systems(Update, (follow, loose).chain().after(PhysicsSet).before(crate::models::AvatarSet));
    }
}

/// A piece of a creature torn apart (its look a child, about its middle),
/// loose in the simulation: it falls, bounces, tumbles and comes to rest as
/// a broken crate's pieces do, on the world, on props and on vehicles, and
/// is knocked about by them; but nobody walks into it (it's in no one's
/// way), nothing picks it up, and one doesn't meet another. After a while
/// it shrinks away and goes, as pieces that are only seen do
/// ([`Debris`]).
#[derive(Component)]
pub struct Gib {
    pub(crate) body: RigidBodyHandle,
    age: f32,
    life: f32,
}

/// How heavy a loose piece is for its size (kg/m³, as a box), within these
/// (kg); and how long one takes to shrink away at the end (s).
const GIB_WEIGHT: (f32, f32, f32) = (300.0, 0.2, 12.0);
const GIB_SHRINK: f32 = 0.6;
/// How hard a shot knocks a loose piece on (newton seconds).
const GIB_KNOCK: f32 = 1.0;

/// A piece of something torn apart, loose in the simulation ([`Gib`]): its
/// middle at `at`, turned by `rot`, `half` across each way, going at `vel`
/// and tumbling at `spin`, there for `life` s; looking like both of `looks`
/// that there are, each placed `offset` from its middle. (Not if as many
/// have been made this frame as are kept: see [`Gibs`].) Its entity, if it
/// was made.
#[allow(clippy::too_many_arguments)]
pub fn fling<A: Bundle, B: Bundle>(
    commands: &mut Commands,
    physics: &mut Physics,
    gibs: &mut Gibs,
    looks: (Option<A>, Option<B>),
    offset: Transform,
    (at, rot): (Vec3, Quat),
    half: Vec3,
    (vel, spin): (Vec3, Vec3),
    life: f32,
) -> Option<Entity> {
    if gibs.left() == 0 {
        return None;
    }
    gibs.spend(1);
    let half = half.max(Vec3::splat(0.03));
    let mass = (8.0 * half.x * half.y * half.z * GIB_WEIGHT.0).clamp(GIB_WEIGHT.1, GIB_WEIGHT.2);
    let body = physics.add_limb(at, rot, half, mass, vel);
    if let Some(b) = physics.world.bodies.get_mut(body) {
        b.set_angvel(spin, true);
    }
    let placed = Transform::from_translation(at).with_rotation(rot);
    let root = commands.spawn((MazeEntity, placed, Visibility::default(), Gib { body, age: 0.0, life })).id();
    if let Some(look) = looks.0 {
        commands.spawn((look, offset, ChildOf(root)));
    }
    if let Some(look) = looks.1 {
        commands.spawn((look, offset, ChildOf(root)));
    }
    Some(root)
}

/// Loose pieces ([`Gib`]) drawn where their bodies are; each shrinks away
/// when its time's up and goes, its body with it; off the bottom of the
/// world, it goes at once; more of them than pieces are kept
/// ([`crate::PlayerSettings::gibs`]), and the oldest go. Those gone some
/// other way (with the world, removed) take their bodies with them.
#[allow(clippy::too_many_arguments)]
fn loose(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<crate::PlayerSettings>,
    current: Option<Res<CurrentWorld>>,
    mut props: ResMut<Props>,
    mut pieces: Query<(Entity, &mut Gib, &mut Transform)>,
    mut bodies: Local<Vec<(Entity, RigidBodyHandle)>>,
) {
    let physics = &mut props.physics;
    bodies.retain(|(e, body)| {
        let there = pieces.contains(*e);
        if !there {
            physics.remove(*body);
        }
        there
    });
    let dt = if game.simulating() { time.delta_secs().min(0.05) } else { 0.0 };
    let floor = current.map_or(f32::NEG_INFINITY, |c| c.fall_limit());
    // (Too many: the oldest have that much less time left.)
    let most = settings.gibs as usize;
    let mut ages: Vec<f32> = pieces.iter().map(|(_, g, _)| g.age).collect();
    let old = if ages.len() > most {
        ages.sort_by(|a, b| b.total_cmp(a));
        ages[ages.len() - most - 1]
    } else {
        f32::INFINITY
    };
    for (e, mut gib, mut tf) in &mut pieces {
        if !bodies.iter().any(|(known, _)| *known == e) {
            bodies.push((e, gib.body));
        }
        gib.age += dt;
        if gib.age >= old {
            gib.life = gib.life.min(gib.age + GIB_SHRINK);
        }
        let pose = physics.pose(gib.body).filter(|(pos, _)| pos.y >= floor && gib.age < gib.life);
        let Some((pos, rot)) = pose else {
            physics.remove(gib.body);
            bodies.retain(|(known, _)| *known != e);
            commands.entity(e).despawn();
            continue;
        };
        physics.cap_speed(gib.body, FASTEST);
        let shrink = ((gib.life - gib.age) / GIB_SHRINK).clamp(1e-3, 1.0);
        *tf = Transform { translation: pos, rotation: rot, scale: Vec3::splat(shrink) };
    }
}

/// A ragdoll laid down as `lay` says, if there's room for one: else false,
/// and nothing's made. Laid for a model that's getting up (knocked or
/// killed before its ragdoll's eased into it), it takes that one's place,
/// from where that one's drawn.
pub fn lay(commands: &mut Commands, physics: &mut Physics, ragdolls: &mut Ragdolls, gibs: &mut Gibs, lay: Lay) -> bool {
    let Lay { mut limbs, mass, vel, push, thrown, build, owner, rig, chain, full } = lay;
    let rising = rig.is_some_and(|r| ragdolls.corpses.iter().any(|c| c.rig == Some(r) && c.rising.is_some()));
    if limbs.is_empty() || ragdolls.count() - rising as usize >= MOST || gibs.budget(limbs.len()) < limbs.len() {
        return false;
    }
    gibs.spend(limbs.len());
    if let Some(old) = rig.and_then(|r| ragdolls.unrise(commands, r)) {
        as_drawn(&mut limbs, &old);
    }
    // Each part's size in the world, and its share of the weight by that.
    let size = |l: &Limb| {
        let (scale, ..) = l.global.to_scale_rotation_translation();
        (l.half * scale.abs()).max(Vec3::splat(0.02))
    };
    let volume: f32 = limbs.iter().filter(|l| !l.fixed).map(|l| size(l).x * size(l).y * size(l).z).sum::<f32>().max(1e-6);
    // Built whole: one body round all of it, turned as its first part is.
    let whole = (build != Build::Jointed).then(|| {
        let (_, turn, _) = limbs[0].global.to_scale_rotation_translation();
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for l in &limbs {
            let (scale, rot, at) = l.global.to_scale_rotation_translation();
            for k in 0..8 {
                let corner = Vec3::new([-1.0, 1.0][k & 1], [-1.0, 1.0][(k >> 1) & 1], [-1.0, 1.0][(k >> 2) & 1]) * l.half + l.centre;
                let p = turn.inverse() * (at + rot * (corner * scale));
                (lo, hi) = (lo.min(p), hi.max(p));
            }
        }
        let half = (hi - lo) * 0.5;
        physics.add_limb_as(turn * ((lo + hi) * 0.5), turn, half, build == Build::Ball, mass, vel)
    });
    // Each limb's body (a fixed one rides on its parent's), in order: a
    // part's parent always comes before it.
    let mut bodies: Vec<RigidBodyHandle> = Vec::with_capacity(limbs.len());
    let mut own: Vec<RigidBodyHandle> = whole.into_iter().collect();
    let mut masses: Vec<f32> = whole.map(|_| mass).into_iter().collect();
    let mut pieces = Vec::with_capacity(limbs.len());
    for (k, l) in limbs.iter().enumerate() {
        let (scale, rot, at) = l.global.to_scale_rotation_translation();
        let middle = at + rot * (l.centre * scale);
        let parent = l.parent.or((k > 0).then_some(0)).and_then(|p| bodies.get(p).copied());
        let body = match (whole, l.fixed, parent) {
            (Some(w), ..) => w,
            (None, true, Some(p)) => p,
            _ => {
                let half = size(l);
                let share = mass * half.x * half.y * half.z / volume;
                let body = physics.add_limb(middle, rot, half, share, vel);
                masses.push(share);
                if let Some(p) = parent {
                    let (_, parent_rot, _) = limbs[l.parent.unwrap_or(0)].global.to_scale_rotation_translation();
                    match l.hang {
                        Hang::Ball(swing) => physics.hang(p, body, l.at, swing),
                        // Straight when lined up with its parent: the
                        // frames meet then, about the axis as the limb has
                        // it.
                        Hang::Hinge { axis, limits, rest: true } => {
                            let frame = Quat::from_rotation_arc(Vec3::X, axis.normalize_or(Vec3::X));
                            physics.hinge(p, body, l.at, (frame, frame), limits)
                        }
                        // As it is now: the frames meet as they are.
                        Hang::Hinge { axis, limits, rest: false } => {
                            let frame = Quat::from_rotation_arc(Vec3::X, (rot * axis).normalize_or(Vec3::X));
                            physics.hinge(p, body, l.at, (parent_rot.inverse() * frame, rot.inverse() * frame), limits)
                        }
                    };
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
        let (own, dead) = (l.look.1.0.clone(), l.dead.clone());
        pieces.push(Piece { entity, body, offset: Transform::from_matrix(offset.into()), part: l.part, own, dead, twist: Quat::IDENTITY, apart: l.apart.clone() });
    }
    if let Some(rig) = rig {
        commands.entity(rig).insert(Visibility::Hidden);
    }
    if let Some(push) = push {
        apply(physics, &own, &masses, push, (thrown != Vec3::ZERO).then(|| thrown.length()));
    }
    let life = match owner {
        Some(_) => f32::INFINITY,
        None => LIFE.0 + (LIFE.1 - LIFE.0) * ((pieces.len() as f32 * 0.618).fract()),
    };
    ragdolls.corpses.push(Corpse { pieces, bodies: own, masses, full, age: 0.0, life, owner, was: owner, still: 0.0, rig, rising: None, chain });
    true
}

/// How far a ragdoll getting up has eased into its model `t` s since it
/// began (0 to 1).
fn eased(t: f32) -> f32 {
    let k = ((t - POSED) / RISE).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// A part `k` of the way from `from` to `to`.
fn between(from: &Transform, to: &Transform, k: f32) -> Transform {
    let (translation, scale) = (from.translation.lerp(to.translation, k), from.scale.lerp(to.scale, k));
    Transform { translation, rotation: from.rotation.slerp(to.rotation, k), scale }
}

/// `limbs` (posed as their model is) moved to where `old`'s pieces are
/// drawn as it eases into that model: each where its piece is, what's fixed
/// on one moved with it (eyes, shut or not), the joints with them.
fn as_drawn(limbs: &mut [Limb], old: &Corpse) {
    let Some((t, from)) = &old.rising else { return };
    let k = eased(*t);
    let mut moved: Vec<Affine3A> = Vec::with_capacity(limbs.len());
    for (n, l) in limbs.iter_mut().enumerate() {
        let parent = l.parent.or((n > 0).then_some(0)).and_then(|p| moved.get(p).copied());
        let piece = old.pieces.iter().zip(from).find(|(p, _)| p.part.is_some() && p.part == l.part);
        let by = match (l.fixed, parent, piece) {
            (true, Some(p), _) => p,
            (_, _, Some((_, from))) => between(from, &l.global.compute_transform(), k).compute_affine() * l.global.affine().inverse(),
            (_, p, None) => p.unwrap_or(Affine3A::IDENTITY),
        };
        l.global = GlobalTransform::from(by * l.global.affine());
        l.at = by.transform_point3(l.at);
        moved.push(by);
    }
}

/// `push` given to a ragdoll's `bodies` (`masses` heavy): at a point, to
/// the body nearest it, as much as the whole would take; a blast, each its
/// own, by its own distance from it (with `whole`, all told as hard as that
/// throws the whole: m/s; the body standing feels a blast where it's
/// nearest, its parts each further off, so as they come they'd go slower).
fn apply(physics: &mut Physics, bodies: &[RigidBodyHandle], masses: &[f32], push: Push, whole: Option<f32>) {
    let places: Vec<Vec3> = bodies.iter().map(|b| physics.pose(*b).map_or(Vec3::splat(f32::MAX), |p| p.0)).collect();
    match push {
        Push::At { at: point, dv } => {
            let total: f32 = masses.iter().sum();
            let nearest = (0..bodies.len()).min_by(|a, b| places[*a].distance_squared(point).total_cmp(&places[*b].distance_squared(point)));
            if let Some(k) = nearest {
                physics.strike(bodies[k], point, dv * total);
            }
        }
        Push::Blast { at: middle, radius, speed } => {
            let throws: Vec<Vec3> = masses
                .iter()
                .zip(&places)
                .map(|(&mass, &pos)| crate::explosives::thrown_up(middle, pos, physics.field().up(pos)) * (speed * crate::explosives::felt(pos.distance(middle), radius) * mass))
                .collect();
            let all = throws.iter().sum::<Vec3>().length();
            let k = whole.filter(|_| all > 1e-6).map_or(1.0, |w| w * masses.iter().sum::<f32>() / all);
            for ((&body, &pos), throw) in bodies.iter().zip(&places).zip(throws) {
                if throw != Vec3::ZERO {
                    physics.strike(body, pos, throw * k);
                }
            }
        }
    }
}

/// A ragdoll's pieces as they look dead: in their own colours (not a hit's
/// flash), eyes shut.
fn lifeless(commands: &mut Commands, c: &mut Corpse) {
    for p in &mut c.pieces {
        let material = match p.dead.take() {
            Some((material, shape)) => {
                p.offset = p.offset.mul_transform(shape);
                material
            }
            None => p.own.clone(),
        };
        p.own = material.clone();
        commands.entity(p.entity).try_insert(MeshMaterial3d(material));
    }
}

/// `c` torn apart: each piece flung off as debris from where it is (as it
/// looks dead), on as its body was going and out from the middle (as many
/// as may be made; the rest gone), its bodies taken out of the physics.
fn tear(commands: &mut Commands, physics: &mut Physics, gibs: &mut Gibs, c: &mut Corpse) {
    lifeless(commands, c);
    let poses: Vec<(Vec3, Quat)> = c.pieces.iter().filter_map(|p| physics.pose(p.body)).collect();
    let middle = poses.iter().map(|p| p.0).sum::<Vec3>() / poses.len().max(1) as f32;
    // (Flung up off the ground it lies on, up as it is there.)
    let up = physics.field().up(middle);
    let n = gibs.budget(c.pieces.len());
    for (k, p) in c.pieces.iter().enumerate() {
        let Some((pos, rot)) = physics.pose(p.body).filter(|_| k < n) else {
            commands.entity(p.entity).try_despawn();
            continue;
        };
        let spin = Vec3::new((k as f32 * 1.7).sin(), (k as f32 * 2.3).cos(), (k as f32 * 3.1).sin()) * 9.0;
        let vel = physics.velocity_at(p.body, pos) + (pos - middle).normalize_or(up) * 2.5 + up * 2.0;
        let life = 6.0 + (k % 4) as f32;
        if p.apart.is_empty() {
            // (As big as its body, if that's its alone.)
            let alone = c.pieces.iter().filter(|q| q.body == p.body).count() == 1;
            let half = physics.half(p.body).filter(|_| alone).unwrap_or(Vec3::splat(0.08));
            let nothing = (None::<()>, None::<()>);
            if let Some(root) = fling(commands, physics, gibs, nothing, Transform::IDENTITY, (pos, rot), half, (vel, spin), life) {
                commands.entity(p.entity).try_insert((ChildOf(root), p.drawn()));
            } else {
                commands.entity(p.entity).try_despawn();
            }
            continue;
        }
        // (A pair of eyes: each its own piece, from where it is, the two
        // going apart.)
        let drawn = Transform::from_translation(pos).with_rotation(rot).mul_transform(p.drawn());
        let whole = p.apart.iter().map(|a| a.1).sum::<Vec3>() / p.apart.len() as f32;
        for (j, (mesh, centre)) in p.apart.iter().enumerate() {
            let at = drawn.transform_point(*centre);
            let aside = (drawn.rotation * (*centre - whole)).normalize_or_zero() * 1.2;
            let offset = Transform { translation: -(*centre * drawn.scale), rotation: Quat::IDENTITY, scale: drawn.scale };
            let looks = (Some((Mesh3d(mesh.clone()), MeshMaterial3d(p.own.clone()))), None::<()>);
            let going = (vel + aside, spin * (1.0 + 0.3 * j as f32));
            fling(commands, physics, gibs, looks, offset, (at, drawn.rotation), Vec3::splat(0.04), going, life + 0.5 * j as f32);
        }
        commands.entity(p.entity).try_despawn();
    }
    for &b in &c.bodies {
        physics.remove(b);
    }
}

/// Where someone standing up from lying at `root` fits: standing where it
/// lies (their feet about level with it, up as it is there), pushed out of
/// what's in the way, if that's not far (none: nowhere).
pub fn standing_room(world: &mut CollisionWorld, root: Vec3) -> Option<Vec3> {
    let up = world.pull.up(root);
    let want = root + up * (HALF + RADIUS - 0.1);
    let mut at = want;
    depenetrate_along(world, &mut Vec::new(), &mut at, up, HALF, RADIUS, &mut Vec::new());
    let head = at + up * (HALF + RADIUS);
    (at.distance(want) < 0.8 && world.clear(at, head + up * 0.1)).then_some(at)
}

/// Someone getting up from lying with their torso turned `rot`: stood
/// upright where they'll be (`body`'s frame brought round to the way up
/// is at `at`), and the heading in that frame that faces the way the torso
/// points (along the ground; a level world's yaw, there).
fn rising(body: &mut Player, world: &CollisionWorld, at: Vec3, rot: Quat) -> f32 {
    let ahead = rot * Vec3::NEG_Z;
    if world.pull.level() && body.frame.level() {
        return (-ahead.x).atan2(-ahead.z);
    }
    body.frame.snap(world.pull.up(at));
    body.frame.yaw(ahead)
}

/// The ragdolls' parts drawn where their bodies are, the living kept with
/// them and stood up again in time, easing into their models; old corpses
/// shrink away and go (bodies and all); those gone with the world (a new
/// one) take their bodies with them.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn follow(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
    mut ragdolls: ResMut<Ragdolls>,
    mut props: ResMut<Props>,
    mut transforms: Query<&mut Transform, (Without<Creature>, Without<Camera>)>,
    globals: Query<&GlobalTransform>,
    mut creatures: Query<&mut Creature>,
    mut player: ResMut<Player>,
    mut gibs: ResMut<Gibs>,
    settings: Res<crate::PlayerSettings>,
) {
    let dt = if game.simulating() { time.delta_secs() } else { 0.0 };
    let physics = &mut props.physics;
    let floor = current.map_or(f32::NEG_INFINITY, |c| c.fall_limit());
    let oob = settings.out_of_bounds;
    let warp = oob == crate::OutOfBounds::Warp;
    let ragdolls = &mut *ragdolls;
    // Blasts: every part reached thrown (not through walls); a corpse torn
    // apart by one that would have torn apart what it was. (A living
    // creature lying limp, or the player limp or dead, is thrown by what its
    // blast does to it, as it would be standing: see [`Ragdolls::shove`].)
    for (at, radius, damage, speed) in std::mem::take(&mut ragdolls.blasts) {
        ragdolls.corpses.retain_mut(|c| {
            if c.owner.is_some() {
                return true;
            }
            let poses: Vec<Vec3> = c.bodies.iter().filter_map(|b| physics.pose(*b).map(|p| p.0)).collect();
            let Some(nearest) = poses.iter().copied().min_by(|a, b| a.distance_squared(at).total_cmp(&b.distance_squared(at))) else { return true };
            let f = crate::explosives::felt(nearest.distance(at), radius);
            if f <= 0.0 || world.raycast_static(at, nearest).is_some() {
                return true;
            }
            if c.owner.is_none() && c.rising.is_none() && damage * f >= crate::enemies::GIBS.0 * c.full {
                tear(&mut commands, physics, &mut gibs, c);
                return false;
            }
            apply(physics, &c.bodies, &c.masses, Push::Blast { at, radius, speed }, None);
            true
        });
    }
    // Shots: the first part on the way nudged, a corpse torn by a violent
    // one. (A living creature's pushed by where the shot struck it, as for
    // a blast; the player's likewise.)
    for (from, dir, reach, damage, violent) in std::mem::take(&mut ragdolls.shots) {
        let Some((t, body)) = physics.cast_limbs(from, dir, reach) else { continue };
        let point = from + dir * t;
        let Some(k) = ragdolls.corpses.iter().position(|c| c.bodies.contains(&body)) else {
            // (A loose piece of one: knocked on.)
            physics.strike(body, point, dir * GIB_KNOCK);
            continue;
        };
        let c = &mut ragdolls.corpses[k];
        if c.owner.is_some() {
            continue;
        }
        if violent && c.rising.is_none() {
            tear(&mut commands, physics, &mut gibs, c);
            ragdolls.corpses.remove(k);
            continue;
        }
        let mass = c.bodies.iter().position(|b| *b == body).and_then(|i| c.masses.get(i)).copied().unwrap_or(1.0);
        physics.strike(body, point, dir * ((damage * SHOT.0 * 2.0).min(SHOT.1 * 1.5) * mass));
    }
    ragdolls.corpses.retain_mut(|c| {
        c.age += dt;
        // Getting up: the parts easing into the model's, posed where it
        // now stands; then the model shown again.
        if let Some((t, from)) = &mut c.rising {
            *t += dt;
            let k = eased(*t);
            if *t >= POSED + RISE {
                for p in &c.pieces {
                    commands.entity(p.entity).try_despawn();
                }
                if let Some(rig) = c.rig {
                    commands.entity(rig).try_insert(Visibility::Inherited);
                }
                return false;
            }
            for (p, from) in c.pieces.iter().zip(from.iter()) {
                let (Some(to), Ok(mut tf)) = (p.part.and_then(|e| globals.get(e).ok()), transforms.get_mut(p.entity)) else { continue };
                *tf = between(from, &to.compute_transform(), k);
            }
            return true;
        }
        // Limp and living: kept with the root part; up again once that's
        // lain still a while (or it's fallen off the world, to be put back
        // on it, if that's what's done: else it falls on lying limp, dead of
        // it or not). Killed meanwhile, it's a corpse.
        let root = c.bodies.first().and_then(|&b| physics.pose(b).map(|(pos, rot)| (b, pos, rot)));
        let up = match (c.owner, root) {
            (Some(Owner::Creature(who)), Some((body, pos, rot))) => match creatures.get_mut(who) {
                Ok(mut creature) if creature.brain.alive() => {
                    let vel = physics.velocity_at(body, pos);
                    let b = &mut creature.brain;
                    (b.body.pos, b.body.vel) = (pos, vel);
                    // Fallen off the world lying limp, with the settings
                    // saying that kills: dead where it falls, this its
                    // corpse, falling on as fast.
                    if pos.y < floor && oob == crate::OutOfBounds::Kill {
                        b.kill();
                    }
                    let chain: Vec<Vec3> = if c.chain { c.bodies.iter().filter_map(|&s| physics.pose(s).map(|p| p.0)).collect() } else { Vec::new() };
                    if c.chain {
                        b.lie(&chain);
                    }
                    // A limp centipede's segment killed: up at once where
                    // its segments lie, to come apart as it would standing.
                    if c.chain && b.segments.iter().any(|s| s.health <= 0.0) {
                        b.get_up_chain(&chain, vel);
                        b.rising = POSED;
                        for p in &c.pieces {
                            commands.entity(p.entity).try_despawn();
                        }
                        for &body in &c.bodies {
                            physics.remove(body);
                        }
                        if let Some(rig) = c.rig {
                            commands.entity(rig).try_insert(Visibility::Inherited);
                        }
                        return false;
                    }
                    // (Not while the gravity gun holds it, nor a statue
                    // while it's watched, nor a turtle still in its shell.
                    // Picked up in the hands, it's up at once, to be carried
                    // as it is standing.)
                    let risen = rise(c, (pos, vel), floor, warp, dt, &mut world, b.held, b.stone() || b.in_shell());
                    match if b.carried.is_some() { Some(pos) } else { risen } {
                        Some(at) => {
                            let going = kept(pos, vel, floor);
                            match c.chain {
                                true => b.get_up_chain(&chain, going),
                                false => {
                                    let yaw = rising(&mut b.body, &world, at, rot);
                                    b.get_up(at, yaw, going);
                                }
                            }
                            b.rising = POSED + RISE;
                            true
                        }
                        None => false,
                    }
                }
                // Killed: the corpse (as it looks dead, whatever's posing the
                // creature made of it meanwhile); or, by a blow that tears it
                // apart, left lying as it is for its model to come apart from
                // there as it would standing ([`Ragdolls::tear_out`]: a
                // bomber's ball bursting, a statue shattering); a centipede's
                // chain (which its model doesn't tear) in pieces from where
                // it lies.
                Ok(creature) if creature.brain.gibbed && !c.chain => false,
                Ok(creature) if creature.brain.gibbed => {
                    tear(&mut commands, physics, &mut gibs, c);
                    return false;
                }
                Ok(_) => {
                    lifeless(&mut commands, c);
                    (c.owner, c.life) = (None, c.age + LIFE.0);
                    false
                }
                // (The creature's gone: so's its ragdoll.)
                Err(_) => {
                    (c.owner, c.life) = (None, 0.0);
                    false
                }
            },
            // The player limp: kept with it, up again in time; dead, kept
            // with it (the view on it) but never up.
            (Some(Owner::Player), Some((body, pos, rot))) if player.limp || player.dead => {
                let vel = physics.velocity_at(body, pos);
                (player.pos, player.vel) = (pos, vel);
                match rise(c, (pos, vel), floor, warp, dt, &mut world, false, false).filter(|_| !player.dead) {
                    Some(at) => {
                        let yaw = rising(&mut player, &world, at, rot);
                        player.get_up(at, yaw, kept(pos, vel, floor));
                        true
                    }
                    None => false,
                }
            }
            // (Back at the start after dying, or the like: a corpse.)
            (Some(Owner::Player), Some(_)) => {
                (c.owner, c.life) = (None, c.age + LIFE.0);
                false
            }
            (Some(_), None) => {
                (c.owner, c.life) = (None, 0.0);
                false
            }
            (None, _) => false,
        };
        if up {
            // Up: the bodies go; the parts ease into the model from where
            // they lie.
            for &b in &c.bodies {
                physics.remove(b);
            }
            c.bodies.clear();
            let from = c.pieces.iter().map(|p| transforms.get(p.entity).map_or(Transform::IDENTITY, |t| *t)).collect();
            (c.owner, c.rising) = (None, Some((0.0, from)));
            return true;
        }
        if c.owner.is_some() {
            return keep(c, physics, &mut transforms, 1.0, floor);
        }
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
        keep(c, physics, &mut transforms, shrink, floor)
    });
}

/// Whether a living ragdoll whose root is at `pos` going at `vel` gets up
/// now, and where: lain still long enough (or long enough whatever) and
/// with room to stand, unless it's `held` (by the gravity gun) or `stone`
/// (a statue watched, a turtle in its shell: lying still all the same, it's
/// up once it isn't).
/// Fallen off the world (below `floor`): up at once, to be put back on it,
/// if that's what's done (`warp`); else never, falling on as it is (dead
/// of it, or not: [`crate::OutOfBounds`]), as fast as it fell.
#[allow(clippy::too_many_arguments)]
fn rise(c: &mut Corpse, (pos, vel): (Vec3, Vec3), floor: f32, warp: bool, dt: f32, world: &mut CollisionWorld, held: bool, stone: bool) -> Option<Vec3> {
    c.still = if vel.length() < STILL.0 && !held { c.still + dt } else { 0.0 };
    let rested = c.still >= STILL.1 && c.age >= STILL.2;
    if pos.y < floor {
        warp.then_some(pos)
    } else if !held && !stone && (rested || c.age >= LIMP) {
        standing_room(world, pos)
    } else {
        None
    }
}

/// How fast someone getting up from a ragdoll whose root is at `pos` going
/// at `vel` is going as they stand: as fast as it was (up in the middle of
/// a fall, they fall on no slower), unless it's fallen off the world (below
/// `floor`: they're put back on it, at rest).
fn kept(pos: Vec3, vel: Vec3, floor: f32) -> Vec3 {
    if pos.y < floor { Vec3::ZERO } else { vel }
}

/// A ragdoll's parts drawn where their bodies are, so big (1: as they
/// were), none going too fast (above `floor`, the bottom of the world:
/// [`FASTEST`]). True: it's kept.
fn keep(c: &Corpse, physics: &mut Physics, transforms: &mut Query<&mut Transform, (Without<Creature>, Without<Camera>)>, shrink: f32, floor: f32) -> bool {
    // (All of it, or none: by where its root is.)
    let off = c.bodies.first().and_then(|&b| physics.pose(b)).is_some_and(|(pos, _)| pos.y < floor);
    for &b in c.bodies.iter().filter(|_| !off) {
        physics.cap_speed(b, FASTEST);
    }
    for p in &c.pieces {
        let (Some((pos, rot)), Ok(mut tf)) = (physics.pose(p.body), transforms.get_mut(p.entity)) else { continue };
        let mut placed = Transform::from_translation(pos).with_rotation(rot).mul_transform(p.drawn());
        placed.scale *= shrink.max(1e-4);
        *tf = placed;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loose_pieces_fall_and_lie_as_bodies_meet_no_character_and_go_in_time() {
        use bevy::ecs::system::RunSystemOnce;
        use crate::physics::{Mover, Shape, Stuff};
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(crate::PlayerSettings::default());
        let mut props = Props::default();
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        props.physics.set_world(&[[at(-20.0, -20.0), at(20.0, 20.0), at(20.0, -20.0)], [at(-20.0, -20.0), at(-20.0, 20.0), at(20.0, 20.0)]]);
        // A crate to land on, and a character standing where another falls.
        let crate_at = Vec3::new(3.0, 0.5, 0.0);
        props.physics.add(Shape::Box(Vec3::splat(1.0)), Stuff::Steel, crate_at, Quat::IDENTITY);
        let someone = props.physics.add_mover(Mover::Character { half: HALF, radius: RADIUS, cylinder: false });
        props.physics.place(someone, Vec3::new(-3.0, HALF + RADIUS, 0.0), Quat::IDENTITY);
        w.insert_resource(props);
        w.insert_resource(Gibs::default());
        let half = Vec3::new(0.1, 0.06, 0.15);
        let made: Vec<Entity> = [Vec3::new(0.0, 2.0, 0.0), Vec3::new(3.0, 3.0, 0.0), Vec3::new(-3.0, 3.5, 0.0)]
            .into_iter()
            .map(|from| {
                w.resource_scope(|w, mut props: Mut<Props>| {
                    w.resource_scope(|w, mut gibs: Mut<Gibs>| {
                        let looks = (None::<()>, None::<()>);
                        let mut commands = w.commands();
                        fling(&mut commands, &mut props.physics, &mut gibs, looks, Transform::IDENTITY, (from, Quat::IDENTITY), half, (Vec3::ZERO, Vec3::X * 3.0), 4.0).expect("made")
                    })
                })
            })
            .collect();
        w.flush();
        let bodies = w.resource::<Props>().physics.world.bodies.len();
        let frame = |w: &mut World| {
            w.resource_mut::<Props>().physics.step(1.0 / 60.0);
            w.run_system_once(loose).unwrap();
        };
        for _ in 0..150 {
            frame(&mut w);
        }
        // On the floor; on the crate; and through the character to the
        // floor, as if no one were there.
        let lies = |w: &World, e: Entity| w.get::<Transform>(e).expect("still there").translation;
        let (floor, on_crate, by) = (lies(&w, made[0]), lies(&w, made[1]), lies(&w, made[2]));
        assert!(floor.y > 0.0 && floor.y < 0.2 && floor.distance(Vec3::ZERO) < 1.0, "{floor}");
        assert!(on_crate.y > 1.0 && on_crate.y < 1.2, "{on_crate}");
        assert!(by.y < 0.2 && Vec3::new(by.x + 3.0, 0.0, by.z).length() < RADIUS, "{by}");
        // Their time up, they shrink away and go, bodies and all.
        for _ in 0..80 {
            frame(&mut w);
        }
        assert!(w.get::<Transform>(made[0]).is_some_and(|t| t.scale.x < 0.9), "not shrinking");
        for _ in 0..40 {
            frame(&mut w);
        }
        assert!(made.iter().all(|e| w.get_entity(*e).is_err()), "still there");
        frame(&mut w);
        assert_eq!(w.resource::<Props>().physics.world.bodies.len(), bodies - 3);
    }

    /// A walker-like rig standing at `at`: a torso, a head on it, two arms
    /// and two legs hanging from it; eyes fixed on the head; knees on
    /// hinges.
    fn walker(at: Vec3) -> Vec<Limb> {
        let part = |parent: Option<usize>, pos: Vec3, half: Vec3, fixed: bool, hang: Hang| Limb {
            look: (Mesh3d(Handle::default()), MeshMaterial3d(Handle::default())),
            global: GlobalTransform::from(Transform::from_translation(at + pos)),
            centre: Vec3::Y * -half.y,
            half,
            parent,
            fixed,
            hang,
            at: at + pos,
            part: None,
            dead: None,
            apart: Vec::new(),
        };
        let knee = Hang::Hinge { axis: Vec3::X, limits: (-2.4, 0.2), rest: true };
        vec![
            part(None, Vec3::new(0.0, 1.4, 0.0), Vec3::new(0.2, 0.3, 0.12), false, Hang::Ball(SWING)),
            part(Some(0), Vec3::new(0.0, 1.75, 0.0), Vec3::new(0.12, 0.12, 0.12), false, Hang::Ball(SWING)),
            part(Some(1), Vec3::new(0.05, 1.9, -0.12), Vec3::splat(0.02), true, Hang::Ball(SWING)),
            part(Some(0), Vec3::new(-0.28, 1.35, 0.0), Vec3::new(0.05, 0.3, 0.05), false, Hang::Ball(SWING)),
            part(Some(0), Vec3::new(0.28, 1.35, 0.0), Vec3::new(0.05, 0.3, 0.05), false, Hang::Ball(SWING)),
            part(Some(0), Vec3::new(-0.1, 0.8, 0.0), Vec3::new(0.07, 0.2, 0.07), false, Hang::Ball(SWING)),
            part(Some(5), Vec3::new(-0.1, 0.4, 0.0), Vec3::new(0.06, 0.2, 0.06), false, knee),
        ]
    }

    /// A world with the ragdolls' system's resources, the game running, on
    /// a floor 40 m across at 0.
    fn ground() -> World {
        let floor = [[Vec3::new(-20.0, 0.0, -20.0), Vec3::new(20.0, 0.0, 20.0), Vec3::new(20.0, 0.0, -20.0)], [Vec3::new(-20.0, 0.0, -20.0), Vec3::new(-20.0, 0.0, 20.0), Vec3::new(20.0, 0.0, 20.0)]];
        ground_of(&floor, procedural::pull::Field::default())
    }

    /// The same on the surfaces `tris`, falling as `field` has it.
    fn ground_of(tris: &[[Vec3; 3]], field: procedural::pull::Field) -> World {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(crate::PlayerSettings::default());
        w.insert_resource(Ragdolls::default());
        w.insert_resource(Player::default());
        w.insert_resource(Gibs::new(400));
        let mut props = Props::default();
        props.physics.set_world(tris);
        props.physics.set_field(field.clone());
        w.insert_resource(props);
        let mut world = CollisionWorld::new(tris.to_vec(), 2.0);
        world.pull = field;
        w.insert_resource(world);
        w
    }

    fn step(w: &mut World, frames: usize) {
        use bevy::ecs::system::RunSystemOnce;
        for _ in 0..frames {
            w.resource_mut::<Props>().physics.step(1.0 / 60.0);
            w.run_system_once(follow).unwrap();
        }
    }

    #[test]
    fn getting_up_needs_room_to_stand() {
        // On open ground: up, standing on it. Under a slab 1 m up: nowhere.
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let quad = |y: f32| [[at(-9.0, y, -9.0), at(9.0, y, 9.0), at(9.0, y, -9.0)], [at(-9.0, y, -9.0), at(-9.0, y, 9.0), at(9.0, y, 9.0)]];
        let mut open = CollisionWorld::new(quad(0.0).to_vec(), 2.0);
        let up = standing_room(&mut open, at(0.0, 0.1, 0.0)).expect("room to stand");
        assert!((up.y - (HALF + RADIUS)).abs() < 0.1, "stood at {up}");
        let mut low = CollisionWorld::new([quad(0.0), quad(1.0)].concat(), 2.0);
        assert_eq!(standing_room(&mut low, at(0.0, 0.2, 0.0)), None);
    }

    /// A walker ragdoll laid in `w` a metre up, owned by `owner`.
    fn laid(w: &mut World, owner: Option<Owner>) {
        use bevy::ecs::system::RunSystemOnce;
        let made = w
            .run_system_once(move |mut commands: Commands, mut props: ResMut<Props>, mut ragdolls: ResMut<Ragdolls>| {
                let lay = Lay { limbs: walker(Vec3::Y), mass: 75.0, vel: Vec3::ZERO, build: Build::Jointed, owner, rig: None, chain: false, push: None, thrown: Vec3::ZERO, full: 100.0 };
                super::lay(&mut commands, &mut props.physics, &mut ragdolls, &mut Gibs::new(400), lay)
            })
            .unwrap();
        assert!(made);
    }

    /// A walker ragdoll laid in `w` with its feet at `at`, owned by
    /// `owner`, its limbs as `limbs` has them.
    fn laid_at(w: &mut World, at: Vec3, owner: Option<Owner>, limbs: impl FnOnce(&mut [Limb])) {
        use bevy::ecs::system::RunSystemOnce;
        let mut parts = walker(at);
        limbs(&mut parts);
        let mut parts = Some(parts);
        let made = w
            .run_system_once(move |mut commands: Commands, mut props: ResMut<Props>, mut ragdolls: ResMut<Ragdolls>| {
                let limbs = parts.take().expect("laid once");
                let lay = Lay { limbs, mass: 75.0, vel: Vec3::ZERO, build: Build::Jointed, owner, rig: None, chain: false, push: None, thrown: Vec3::ZERO, full: 100.0 };
                super::lay(&mut commands, &mut props.physics, &mut ragdolls, &mut Gibs::new(400), lay)
            })
            .unwrap();
        assert!(made);
    }

    #[test]
    fn a_creature_on_a_rope_lying_limp_hangs_from_it() {
        // A walker roped from a point 1.5 m over its middle, laid limp in the
        // air: its ragdoll hangs from the rope (held by its root) rather
        // than falling to the floor; up again (lain still a while, hanging
        // there), it hangs on as it stands, the rope still on it.
        use bevy::ecs::system::RunSystemOnce;
        use crate::enemies::{Brain, Species};
        use crate::physics::{End, Joint, JointSettings};
        let mut w = ground();
        w.insert_resource(crate::gravity::Grip::default());
        w.insert_resource(crate::sfx::Sfx::default());
        w.insert_resource(crate::physics::PhysicsSettings::default());
        w.insert_resource(crate::props::PhysicsReadout::default());
        let mut rng = crate::maze::Rng::new(1);
        let pos = Vec3::new(0.0, 3.0, 0.0);
        let who = w.spawn(Creature::bare(Brain::new(Species::Walker, pos, 1.0, &mut rng))).id();
        let over = pos + Vec3::Y * 1.5;
        w.run_system_once(move |creatures: Query<&Creature>, mut props: ResMut<Props>| {
            let body = props.stand_in(who, &creatures.get(who).unwrap().brain);
            let ground = props.physics.ground;
            let ends = (End { body, point: pos, normal: Vec3::Y }, End { body: ground, point: over, normal: Vec3::NEG_Y });
            let handle = props.physics.join(Joint::Rope, ends.0, ends.1, &JointSettings::default()).expect("roped");
            props.joins.push(crate::props::Join { handle, kind: Joint::Rope, a: who, b: None });
        })
        .unwrap();
        w.get_mut::<Creature>(who).unwrap().brain.limp = true;
        laid_at(&mut w, pos - Vec3::Y * (HALF + RADIUS), Some(Owner::Creature(who)), |_| {});
        let (mut lowest, mut got_up) = (f32::INFINITY, false);
        // (Up after LIMP seconds at the most.)
        for _ in 0..((LIMP + 1.0) * 60.0) as usize {
            w.run_system_once(crate::props::simulate).unwrap();
            w.run_system_once(follow).unwrap();
            let b = &w.get::<Creature>(who).unwrap().brain;
            lowest = lowest.min(b.body.pos.y);
            got_up |= !b.limp;
        }
        let b = &w.get::<Creature>(who).unwrap().brain;
        assert!(lowest > 2.0, "it fell to {lowest}");
        let props = w.resource::<Props>();
        assert!(props.joins.len() == 1 && b.tied && b.body.pos.distance(over) < 1.6, "let go of, at {}", b.body.pos);
        assert!(got_up && !b.limp, "never got up");
        // (Up, the rope holds it as it did: no copy of it on a root.)
        let rope = props.physics.world.impulse_joints.get(props.joins[0].handle).expect("still roped");
        assert!(rope.data.is_enabled() && props.physics.world.impulse_joints.len() == 1);
    }

    #[test]
    fn a_blast_throws_a_limp_creature_as_hard_as_a_corpse() {
        // A corpse, a living creature and the player lying limp round a
        // blast: the corpse thrown by the blast, the creature and the
        // player by what the blast did to them (the blow they took landing
        // on their ragdolls); each once, as hard as the others.
        use bevy::ecs::system::RunSystemOnce;
        use crate::enemies::{Brain, Species};
        let mut w = ground();
        let mut rng = crate::maze::Rng::new(1);
        w.resource_mut::<Player>().limp = true;
        let who = w.spawn(Creature::bare(Brain::new(Species::Walker, Vec3::new(3.0, 1.0, 0.0), 1.0, &mut rng))).id();
        laid_at(&mut w, Vec3::new(-3.0, 0.0, 0.0), None, |_| {});
        laid_at(&mut w, Vec3::new(3.0, 0.0, 0.0), Some(Owner::Creature(who)), |_| {});
        laid_at(&mut w, Vec3::new(0.0, 0.0, 3.0), Some(Owner::Player), |_| {});
        let (at, radius, speed) = (Vec3::new(0.0, 1.0, 0.0), 6.0, 10.0);
        w.resource_mut::<Ragdolls>().blast(at, radius, 1.0, speed);
        for owner in [Owner::Creature(who), Owner::Player] {
            w.resource_scope(|w, mut r: Mut<Ragdolls>| r.shove(owner, Push::Blast { at, radius, speed }, &mut w.resource_mut::<Props>().physics));
        }
        w.run_system_once(follow).unwrap();
        let speeds: Vec<f32> = {
            let (r, props) = (w.resource::<Ragdolls>(), w.resource::<Props>());
            r.bodies().iter().map(|b| props.physics.velocity_at(b[0], props.physics.pose(b[0]).unwrap().0).length()).collect()
        };
        let like = |k: usize| (speeds[k] / speeds[0] - 1.0).abs() < 0.25;
        assert!(speeds[0] > 1.0 && like(1) && like(2), "corpse thrown at {} m/s, the creature at {}, the player at {}", speeds[0], speeds[1], speeds[2]);
        // A shot through each: the corpse nudged by it, the creature and
        // the player left to the blow they took (which lands on them as the
        // blast's did).
        let mut w = ground();
        w.resource_mut::<Player>().limp = true;
        let who = w.spawn(Creature::bare(Brain::new(Species::Walker, Vec3::new(3.0, 1.0, 0.0), 1.0, &mut rng))).id();
        laid_at(&mut w, Vec3::new(-3.0, 0.0, 0.0), None, |_| {});
        laid_at(&mut w, Vec3::new(3.0, 0.0, 0.0), Some(Owner::Creature(who)), |_| {});
        laid_at(&mut w, Vec3::new(9.0, 0.0, 0.0), Some(Owner::Player), |_| {});
        step(&mut w, 1);
        let going = |w: &World| -> Vec<Vec<Vec3>> {
            let (r, props) = (w.resource::<Ragdolls>(), w.resource::<Props>());
            r.bodies().iter().map(|b| b.iter().map(|b| props.physics.velocity_at(*b, props.physics.pose(*b).unwrap().0)).collect()).collect()
        };
        let before = going(&w);
        for x in [-3.0, 3.0, 9.0] {
            w.resource_mut::<Ragdolls>().shot(Vec3::new(x, 1.2, -5.0), Vec3::Z, 10.0, 30.0, false);
        }
        w.run_system_once(follow).unwrap();
        let nudged: Vec<bool> = going(&w).iter().zip(&before).map(|(now, was)| now.iter().zip(was).any(|(a, b)| a.distance(*b) > 0.5)).collect();
        assert_eq!(nudged, [true, false, false]);
    }

    #[test]
    fn a_blast_that_lays_a_ragdoll_down_throws_it_as_hard_as_it_threw_the_body() {
        // A blast at the feet, which threw the body standing at 15 m/s (it
        // feels it where it's nearest): the ragdoll it lays down is thrown
        // as hard all told, its feet hardest (so it tumbles); not knowing
        // how hard, each part only as hard as it feels it from its middle,
        // slower all told.
        use bevy::ecs::system::RunSystemOnce;
        let momentum = |thrown: Vec3| {
            let mut w = ground();
            let made = w
                .run_system_once(move |mut commands: Commands, mut props: ResMut<Props>, mut ragdolls: ResMut<Ragdolls>| {
                    let push = Some(Push::Blast { at: Vec3::Y * 0.1, radius: 4.5, speed: 15.0 });
                    let lay = Lay { limbs: walker(Vec3::Y * 0.3), mass: 80.0, vel: Vec3::ZERO, build: Build::Jointed, owner: None, rig: None, chain: false, push, thrown, full: 100.0 };
                    super::lay(&mut commands, &mut props.physics, &mut ragdolls, &mut Gibs::new(400), lay)
                })
                .unwrap();
            assert!(made);
            // (Each part: where, how fast, how heavy.)
            let (r, props) = (w.resource::<Ragdolls>(), w.resource::<Props>());
            let parts: Vec<(Vec3, Vec3, f32)> = r.bodies()[0]
                .iter()
                .zip(&r.masses()[0])
                .map(|(b, m)| {
                    let at = props.physics.pose(*b).unwrap().0;
                    (at, props.physics.velocity_at(*b, at), *m)
                })
                .collect();
            let by_height = |a: &&(Vec3, Vec3, f32), b: &&(Vec3, Vec3, f32)| a.0.y.total_cmp(&b.0.y);
            let (lowest, highest) = (parts.iter().min_by(by_height).unwrap().1, parts.iter().max_by(by_height).unwrap().1);
            (parts.iter().map(|(_, v, m)| *v * *m).sum::<Vec3>(), lowest, highest)
        };
        let (all, feet, head) = momentum(Vec3::Y * 15.0);
        assert!((all.length() / 80.0 - 15.0).abs() < 0.3 && all.y > all.length() * 0.95, "thrown at {} m/s all told", all / 80.0);
        assert!(feet.y > head.y * 1.3, "the feet at {feet}, the head at {head}");
        let (slower, ..) = momentum(Vec3::ZERO);
        assert!(slower.length() / 80.0 < 12.0, "as it comes, {} m/s all told", slower / 80.0);
    }

    #[test]
    fn killed_lying_limp_a_creature_is_a_corpse_in_its_own_colours_its_eyes_shut() {
        // Lying limp and flashing from a hit (its pieces in the hit's
        // material), then killed: its corpse is in its own material, its
        // eyes in theirs and shut, whatever posing it did meanwhile.
        use crate::enemies::{Brain, Species, Who};
        let mut w = ground();
        let mut materials = Assets::<StandardMaterial>::default();
        let [own, hurt, shut] = [(); 3].map(|_| materials.add(StandardMaterial::default()));
        let mut rng = crate::maze::Rng::new(1);
        let who = w.spawn(Creature::bare(Brain::new(Species::Walker, Vec3::new(0.0, 1.0, 0.0), 1.0, &mut rng))).id();
        let squash = Transform::from_scale(Vec3::new(1.0, 0.2, 1.0));
        laid_at(&mut w, Vec3::Y, Some(Owner::Creature(who)), |limbs| {
            for (k, l) in limbs.iter_mut().enumerate() {
                l.look.1 = MeshMaterial3d(own.clone());
                if k == 2 {
                    l.dead = Some((shut.clone(), squash));
                }
            }
        });
        step(&mut w, 2);
        let pieces = w.resource::<Ragdolls>().pieces();
        for &p in &pieces {
            w.entity_mut(p).insert(MeshMaterial3d(hurt.clone()));
        }
        let eye = w.get::<Transform>(pieces[2]).unwrap().scale;
        {
            let mut c = w.get_mut::<Creature>(who).unwrap();
            let health = c.brain.health;
            assert!(c.brain.wound(0, health + 1.0, Who::Player) && !c.brain.gibbed);
        }
        step(&mut w, 2);
        for (k, &p) in pieces.iter().enumerate() {
            let material = &w.get::<MeshMaterial3d<StandardMaterial>>(p).unwrap().0;
            assert_eq!(*material, if k == 2 { shut.clone() } else { own.clone() }, "piece {k}");
        }
        let shut_eye = w.get::<Transform>(pieces[2]).unwrap().scale;
        assert!(shut_eye.y < eye.y * 0.3 && (shut_eye.x - eye.x).abs() < 1e-3, "the eye from {eye} to {shut_eye}");
    }

    #[test]
    fn a_corpse_laid_standing_still_crumples() {
        // Standing on its feet, nothing pushing it: two seconds later it's
        // down, its head near the floor.
        use bevy::ecs::system::RunSystemOnce;
        let mut w = ground();
        w.run_system_once(move |mut commands: Commands, mut props: ResMut<Props>, mut ragdolls: ResMut<Ragdolls>| {
            let lay = Lay { limbs: walker(Vec3::Y * -0.19), mass: 75.0, vel: Vec3::ZERO, build: Build::Jointed, owner: None, rig: None, chain: false, push: None, thrown: Vec3::ZERO, full: 100.0 };
            assert!(super::lay(&mut commands, &mut props.physics, &mut ragdolls, &mut Gibs::new(400), lay));
        })
        .unwrap();
        step(&mut w, 120);
        let head = w.resource::<Ragdolls>().corpses[0].bodies[1];
        let at = w.resource::<Props>().physics.pose(head).unwrap().0;
        assert!(at.y < 0.5, "head still {} m up", at.y);
    }

    #[test]
    fn a_body_laid_by_a_hard_landing_slams_down_and_crumples() {
        // Standing on the floor, going on across it at 3 m/s: laid as it
        // lands (going down into it as fast as it fell, so far), it's down
        // sooner than one laid at rest, carried on along the ground, in one
        // piece, nothing under the floor.
        use bevy::ecs::system::RunSystemOnce;
        let mut heads = Vec::new();
        for down in [0.0, SLAM] {
            let mut w = ground();
            w.run_system_once(move |mut commands: Commands, mut props: ResMut<Props>, mut ragdolls: ResMut<Ragdolls>| {
                let vel = Vec3::new(3.0, -down, 0.0);
                let lay = Lay { limbs: walker(Vec3::Y * -0.19), mass: 80.0, vel, build: Build::Jointed, owner: None, rig: None, chain: false, push: None, thrown: Vec3::ZERO, full: 100.0 };
                assert!(super::lay(&mut commands, &mut props.physics, &mut ragdolls, &mut Gibs::new(400), lay));
            })
            .unwrap();
            let mut low = Vec::new();
            for _ in 0..90 {
                step(&mut w, 1);
                let r = w.resource::<Ragdolls>();
                let props = w.resource::<Props>();
                let at: Vec<Vec3> = r.corpses[0].bodies.iter().map(|b| props.physics.pose(*b).unwrap().0).collect();
                assert!(at.iter().all(|p| p.y > -0.05 && p.distance(at[0]) < 1.3), "came apart or through the floor: {at:?}");
                low.push(at[1].y);
            }
            let r = w.resource::<Ragdolls>();
            let torso = w.resource::<Props>().physics.pose(r.corpses[0].bodies[0]).unwrap().0;
            assert!(torso.x > 0.6, "didn't carry on: torso at {torso}");
            heads.push(low);
        }
        // How soon the head's within half a metre of the floor (frames).
        let down = |low: &Vec<f32>| low.iter().position(|y| *y < 0.5).unwrap_or(usize::MAX);
        assert!(down(&heads[1]) + 10 < down(&heads[0]), "slammed down at frame {}, laid at rest at {}", down(&heads[1]), down(&heads[0]));
    }

    #[test]
    fn a_ragdoll_goes_with_its_creature() {
        // Lying limp when the creature's gone (a new world): the ragdoll
        // goes too, bodies and all, its place free again.
        let mut w = ground();
        let gone = w.spawn_empty().id();
        w.despawn(gone);
        laid(&mut w, Some(Owner::Creature(gone)));
        step(&mut w, 60);
        assert_eq!(w.resource::<Ragdolls>().count(), 0);
        assert_eq!(w.resource::<Props>().physics.world.bodies.len(), 1, "bodies left behind");
    }

    #[test]
    fn the_dead_player_never_gets_up() {
        // Killed standing (laid dead), or killed lying limp: the body lies
        // on (the view kept on it) and never gets up; back at the start, a
        // corpse, gone in time.
        for limp in [false, true] {
            let mut w = ground();
            {
                let mut p = w.resource_mut::<Player>();
                (p.limp, p.dead) = (true, !limp);
            }
            laid(&mut w, Some(Owner::Player));
            if limp {
                step(&mut w, 30);
                w.resource_mut::<Player>().dead = true;
            }
            step(&mut w, (LIMP * 60.0) as usize + 60);
            let p = w.resource::<Player>();
            assert!(p.limp && p.dead && p.rising == 0.0 && p.pos.y < 0.6, "limp {limp}: got up ({} at {})", p.rising, p.pos);
            assert!(w.resource::<Ragdolls>().root_of(Owner::Player).is_some());
            {
                let mut p = w.resource_mut::<Player>();
                (p.limp, p.dead) = (false, false);
            }
            step(&mut w, (LIFE.1 * 60.0) as usize + 60);
            assert_eq!(w.resource::<Ragdolls>().count(), 0);
        }
    }

    /// A blow on the player lying limp lands on the body they lie in, with
    /// the one they died in a moment before still lying where they left it.
    /// (It landed on the first of theirs come to, which is the older: the
    /// corpse jumped, and the player lay as if nothing had hit them.)
    #[test]
    fn a_blow_on_the_limp_player_lands_on_the_body_they_lie_in_not_the_one_they_left_dead() {
        let mut w = ground();
        let set = |w: &mut World, limp: bool, dead: bool| {
            let mut p = w.resource_mut::<Player>();
            (p.limp, p.dead) = (limp, dead);
        };
        // Killed 8 m one way; back alive, and knocked down 8 m the other.
        set(&mut w, true, true);
        laid_at(&mut w, Vec3::new(-8.0, 0.0, 0.0), Some(Owner::Player), |_| {});
        step(&mut w, 30);
        set(&mut w, false, false);
        step(&mut w, 1);
        set(&mut w, true, false);
        laid_at(&mut w, Vec3::new(8.0, 0.0, 0.0), Some(Owner::Player), |_| {});
        step(&mut w, 30);
        assert_eq!(w.resource::<Ragdolls>().count(), 2);
        let going = |w: &World| -> Vec<Vec3> {
            let (r, props) = (w.resource::<Ragdolls>(), w.resource::<Props>());
            r.bodies().iter().map(|b| b.iter().map(|b| props.physics.velocity_at(*b, props.physics.pose(*b).unwrap().0)).sum()).collect()
        };
        let before = going(&w);
        let push = Push::At { at: Vec3::new(8.0, 0.5, 0.0), dv: Vec3::Z * 5.0 };
        w.resource_scope(|w, mut r: Mut<Ragdolls>| r.shove(Owner::Player, push, &mut w.resource_mut::<Props>().physics));
        let pushed: Vec<f32> = going(&w).iter().zip(&before).map(|(now, was)| now.distance(*was)).collect();
        assert!(pushed[0] < 0.1 && pushed[1] > 1.0, "the corpse pushed {} m/s, the body lain in {}", pushed[0], pushed[1]);
    }

    #[test]
    fn lying_limp_off_the_world_the_player_gets_up_only_to_be_put_back() {
        // The player's ragdoll fallen below the bottom of the world (a small
        // maze's), going fast: up at once to be put back on it, with the
        // settings saying so; else lying on, falling as fast (to die of it,
        // or not), never up.
        use crate::OutOfBounds;
        for oob in OutOfBounds::ALL {
            let mut w = ground();
            let s = crate::MazeSettings { size_2d: [4, 4], ..default() };
            let maze = crate::maze::Maze::generate(crate::geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
            let level = crate::Level::Maze { maze, build: s.build_params(), polygons: (0, 0) };
            let current = CurrentWorld { level, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 };
            let limit = current.fall_limit();
            w.insert_resource(current);
            w.resource_mut::<crate::PlayerSettings>().out_of_bounds = oob;
            w.resource_mut::<Player>().limp = true;
            laid_at(&mut w, Vec3::new(0.0, limit - 3.0, 0.0), Some(Owner::Player), |_| {});
            for b in w.resource::<Ragdolls>().bodies().concat() {
                let physics = &mut w.resource_mut::<Props>().physics;
                let (pos, rot) = physics.pose(b).unwrap();
                physics.set_motion(b, pos, rot, Vec3::Y * -30.0, Vec3::ZERO);
            }
            step(&mut w, 3);
            let p = w.resource::<Player>();
            match oob {
                OutOfBounds::Warp => assert!(!p.limp && p.rising > 0.0, "{oob:?}: still lying"),
                _ => assert!(p.limp && p.vel.y < -25.0, "{oob:?}: limp {}, going {}", p.limp, p.vel),
            }
        }
    }

    #[test]
    fn laid_on_the_side_of_a_ball_the_body_lies_there_and_gets_up_standing_out_of_it() {
        // The player knocked down on the side of a ball 10 m round, standing
        // along x there: the ragdoll falls onto the ground there (not off
        // towards -y), comes to rest, and the body gets up where it lies,
        // its feet on the ground and upright as it is there.
        use crate::procedural::pull::{Field, Mass};
        let r = 10.0;
        let mut w = ground_of(&crate::physics::tests::globe(Vec3::ZERO, r, 48, false), Field::new(vec![Mass::ball(Vec3::ZERO, r)]));
        w.resource_mut::<Player>().limp = true;
        let side = Quat::from_rotation_arc(Vec3::Y, Vec3::X);
        let feet = Vec3::X * (r + 0.02);
        laid_at(&mut w, Vec3::ZERO, Some(Owner::Player), |limbs| {
            // (Stood out of the side: turned about where its feet are.)
            for l in limbs.iter_mut() {
                l.global = GlobalTransform::from(Affine3A::from_rotation_translation(side, feet) * l.global.affine());
                l.at = feet + side * l.at;
            }
        });
        let mut lay = Vec::new();
        for _ in 0..(LIMP * 60.0) as usize + 60 {
            step(&mut w, 1);
            if !w.resource::<Player>().limp {
                break;
            }
            let (dolls, props) = (w.resource::<Ragdolls>(), w.resource::<Props>());
            lay = dolls.bodies()[0].iter().map(|b| props.physics.pose(*b).unwrap().0).collect();
        }
        assert!(lay.iter().all(|p| p.length() < r + 0.5 && p.normalize().dot(Vec3::X) > 0.97), "lay at {lay:?}");
        let p = w.resource::<Player>();
        assert!(!p.limp && p.rising > 0.0, "never got up");
        let up = p.frame.up();
        let over = p.pos.length() - r;
        assert!(up.dot(p.pos.normalize()) > 0.999 && up.dot(Vec3::X) > 0.97, "stood up along {up} at {}", p.pos);
        // (Stood where its torso lay: its feet as high as that, to come down
        // the rest of the way.)
        assert!(over > HALF + RADIUS - 0.1 && over < HALF + RADIUS + 0.3, "its middle {over} m over the ground");
    }

    #[test]
    fn a_corpse_falls_onto_the_floor_in_one_piece_and_goes() {
        use bevy::ecs::system::RunSystemOnce;
        for build in [Build::Jointed, Build::Box, Build::Ball] {
            let mut w = ground();
            let mut gibs = Gibs::new(400);
            // Dropped from a metre up, going sideways a little.
            let made = w
                .run_system_once(move |mut commands: Commands, mut props: ResMut<Props>, mut ragdolls: ResMut<Ragdolls>| {
                    let lay = Lay { limbs: walker(Vec3::Y), mass: 75.0, vel: Vec3::X * 2.0, build, owner: None, rig: None, chain: false, push: None, thrown: Vec3::ZERO, full: 100.0 };
                    super::lay(&mut commands, &mut props.physics, &mut ragdolls, &mut gibs, lay)
                })
                .unwrap();
            assert!(made);
            step(&mut w, 240);
            // At rest on the floor: nothing below it, nothing flung off, every
            // joint holding its parts together.
            let pieces: Vec<(Vec3, Vec3)> = {
                let r = w.resource::<Ragdolls>();
                let props = w.resource::<Props>();
                r.corpses[0].bodies.iter().map(|b| (props.physics.pose(*b).unwrap().0, props.physics.velocity_at(*b, props.physics.pose(*b).unwrap().0))).collect()
            };
            assert_eq!(pieces.len(), if build == Build::Jointed { 6 } else { 1 }, "{build:?}");
            for (k, (at, vel)) in pieces.iter().enumerate() {
                // (A box as tall as the walker may stand on end.)
                assert!(at.y > -0.02 && at.y < 1.0, "{build:?} part {k} at {at}");
                assert!(vel.length() < 0.3, "{build:?} part {k} still going at {vel}");
                assert!(at.distance(pieces[0].0) < 1.3, "{build:?} part {k} flung off to {at} (torso at {})", pieces[0].0);
            }
            // Gone after its time, bodies and all.
            step(&mut w, (LIFE.1 * 60.0) as usize + 60);
            assert_eq!(w.resource::<Ragdolls>().count(), 0);
            assert_eq!(w.resource::<Props>().physics.world.bodies.len(), 1, "{build:?}: bodies left behind");
        }
    }

    #[test]
    fn a_ragdoll_thrown_through_a_warp_comes_out_whole() {
        // A walker's ragdoll thrown at a doorway of warps (one end stood
        // across its way, the other 20 m east facing east): all of it
        // through in the same step, by the same way, none left behind and
        // every part as far from its root as it was; out of the other end
        // going east.
        use crate::procedural::warp::{Gate, Warps, facing};
        let mut w = ground();
        let half = Vec2::new(1.0, 1.4);
        let door = |at: Vec3, front: Vec3| Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), half);
        w.resource_mut::<Props>().physics.set_warps(&Warps::with_pairs(&[(door(Vec3::new(0.0, 1.4, 0.0), Vec3::Z), door(Vec3::new(20.0, 1.4, 0.0), Vec3::X))]));
        use bevy::ecs::system::RunSystemOnce;
        let made = w
            .run_system_once(move |mut commands: Commands, mut props: ResMut<Props>, mut ragdolls: ResMut<Ragdolls>| {
                let lay = Lay { limbs: walker(Vec3::new(0.0, 0.05, 3.0)), mass: 75.0, vel: Vec3::new(0.0, 2.0, -8.0), build: Build::Jointed, owner: None, rig: None, chain: false, push: None, thrown: Vec3::ZERO, full: 100.0 };
                super::lay(&mut commands, &mut props.physics, &mut ragdolls, &mut Gibs::new(400), lay)
            })
            .unwrap();
        assert!(made);
        let bodies = w.resource::<Ragdolls>().bodies()[0].clone();
        let apart = |w: &World| -> Vec<f32> {
            let physics = &w.resource::<Props>().physics;
            let root = physics.pose(bodies[0]).unwrap().0;
            bodies.iter().map(|b| physics.pose(*b).unwrap().0.distance(root)).collect()
        };
        let mut went = None;
        for frame in 0..60 {
            let was = apart(&w);
            step(&mut w, 1);
            let warped = w.resource::<Props>().physics.warped.clone();
            if !warped.is_empty() {
                went = Some((frame, was, warped));
                break;
            }
        }
        let (_, was, warped) = went.expect("went through");
        assert!(warped.len() == bodies.len() && bodies.iter().all(|b| warped.iter().any(|(h, p)| h == b && *p == warped[0].1)), "{} of {}", warped.len(), bodies.len());
        assert_eq!(w.resource::<Ragdolls>().root_whose(bodies[0]), Some(None));
        step(&mut w, 1);
        for (k, (now, then)) in apart(&w).iter().zip(&was).enumerate() {
            assert!((now - then).abs() < 0.1, "part {k} was {then} from its root, now {now}");
        }
        let physics = &w.resource::<Props>().physics;
        let (root, going) = (physics.pose(bodies[0]).unwrap().0, physics.world.bodies[bodies[0]].linvel());
        assert!(root.x > 19.5 && going.x > 5.0 && going.z.abs() < 1.0, "{root} going {going}");
    }
}
