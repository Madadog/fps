//! Rigid bodies, simulated by Rapier: the props (crates, balls, planks,
//! wheels, ramps...), what joins them, and the solids that push them about.
//!
//! The world itself is fixed triangle meshes (two-sided, as 2D mazes'
//! floors have their undersides back to back with them): one for each
//! plot of it with anything over it ([`PLOT`] across: a triangle is part of
//! the plot its middle is over), so that when the world's changed (the
//! spawn menu's world tools: [`crate::edit`]) only the plots it changed in
//! are made again ([`Physics::remake_plot`]), which is quick enough to do
//! as it changes. (Where a wall and a floor meet in different plots, each
//! mesh has a lip of the other's face, that nothing rests on, for Rapier
//! to know the edge between them by: [`seams`].) Props are dynamic
//! bodies of a [`Shape`] and a [`Stuff`] (how heavy, slippery and bouncy);
//! fast ones are swept, so they don't pass through thin walls. Characters
//! (the player, the creatures) are capsules that move as they will and
//! can't be pushed: props rest on them and are stopped by them, but they
//! push props only as hard as [`press`] says, and weigh down what they
//! stand on. Vehicles are dynamic bodies too, of boxes, held up by their
//! wheels ([`crate::vehicles`] pushes them about before each step, with
//! [`Physics::step_with`]): they meet the world, the props and each other,
//! but not the characters, which they run down. Joints ([`Joint`]) hold props
//! to each other or to the world, and vehicles likewise; a creature, by a
//! stand-in of its own that meets nothing ([`Physics::add_stand_in`]). A
//! prop can be frozen where it is: fixed, like part of the world, until let
//! go.
//!
//! How Rapier does it is the menu's Physics page ([`PhysicsSettings`]): its
//! solver for everything, sleeping, sweeping and slowing down for the props;
//! the defaults are as it's always been. Each frame's steps are timed, all
//! told and stage by stage ([`Timings`]). What's built to stand (a world's
//! towers: [`crate::structures`]) is put to sleep once it's settled
//! ([`Physics::settle`]).
//!
//! Everything falls as the world's field has it ([`crate::procedural::pull`],
//! given to the simulation with the world's surfaces: [`Physics::set_field`]).
//! In a level world (every world but planetoids) that's Rapier's own
//! gravity, straight down, as it's always been. In one with masses that
//! pull, Rapier has none: each body awake (a prop, a vehicle, a ragdoll's
//! part, anything) is pulled towards the nearest surface, as hard as the
//! field says where it is, step by step ([`Physics::pull`]). Characters
//! weigh down what they stand on along their own down, and a prop counts
//! them as standing on it by their own up. Nothing goes faster than a body
//! falls ([`FASTEST`]).
//!
//! Also here: the box-overlap test ([`overlaps`]) used to find room for
//! things.

use bevy::prelude::*;
use rapier3d::parry::query::Ray;
use rapier3d::parry::shape::TriMeshFlags;
use rapier3d::prelude::{
    ActiveHooks, Collider, ColliderBuilder, ColliderHandle, ContactModificationContext, FrictionModel, GenericJoint,
    GenericJointBuilder, Group, ImpulseJointHandle, InteractionGroups, InteractionTestMode, JointAxesMask, JointAxis,
    MassProperties, PairFilterContext, PhysicsHooks, PhysicsWorld, Pose, QueryFilter, RigidBody, RigidBodyBuilder,
    RigidBodyHandle, RigidBodyType, RopeJointBuilder, SolverContact, SolverFlags, SpringCoefficients, SpringJointBuilder,
};

use crate::collision::{CollisionWorld, Obb, closest_segments, wedge_points};
use crate::player::{gee, GROUND_Y, Touch};
use crate::procedural::pull::Field;
use crate::procedural::warp::{CLEAR, CUT, Gate, Map, Passage, Reach, Warps};
pub use crate::structures::{Joint, Shape, Stuff};

/// How hard characters push props (newtons), and how heavy they are when
/// standing on one. A 1.5 m crate is about as heavy as can be shoved.
pub const PUSH_FORCE: f32 = 1500.0;
pub const CHARACTER_MASS: f32 = 80.0;
/// A character standing on a prop weighs on it with no more than this many
/// times the prop's own weight: on anything of 8 kg or more, all of its
/// own.
const WEIGH_MOST: f32 = 10.0;
/// Contacts are made this far out, so resting bodies keep theirs.
const MARGIN: f32 = 0.01;
/// A body come through a warp this far (m) into what's fixed at the far
/// end is taken to have had no room to: it's stopped at the end it went
/// into instead ([`Physics::landing_blocked`]).
const DEEP: f32 = 0.05;
/// How much deeper a triangle's face may be than another axis and still be
/// chosen: sliding over the seams of a floor mustn't catch on its edges.
const FACE_BIAS: f32 = 0.01;
/// The same for a box's face against an edge.
const EDGE_BIAS: f32 = 0.005;
/// A body's pull by the field is worked out again once it's this far (m)
/// from where it was last: a degree's turn of down round the tightest
/// curve there is (a beam's, a metre or so round), and much less elsewhere.
const EASE: f32 = 0.02;
/// The fastest anything simulated goes (m/s): as fast as a body falls
/// ([`crate::player`]). Else something going round and round through a pair
/// of warps (falling into one in the floor that lets out of the ceiling over
/// it, rolling down a slope into one that lets out further up it) would
/// gain speed for ever, and soon go further in a step than round the loop.
pub const FASTEST: f32 = 60.0;
/// The longest step simulated at once (s): a frame takes as many as it needs.
/// (Not a setting: the vehicles' tuning holds only at this, and shorter
/// steps fail their tests.)
const STEP: f32 = 1.0 / 60.0;
/// What a prop's body is marked with ([`RigidBody::user_data`]), so the
/// props' own settings reach them all and nothing else.
const PROP: u128 = 1;
/// What a warp's end's body is marked with, in the low bits of its
/// [`RigidBody::user_data`], its entity's bits above them ([`warp_of`]).
const WARP: u128 = 2;
/// What a creature's stand-in is marked with ([`Physics::add_stand_in`]):
/// what's joined to one is held where the creature has it, and never goes
/// through a warp of itself.
const STAND_IN: u128 = 3;
/// Characters' capsules as the props see them are this much thinner than
/// they are, so one leaning on a prop doesn't nudge it along.
const SKIN: f32 = 0.015;
/// The world's surfaces are in the simulation by plots this wide (m), a
/// mesh for each. (Smaller, and there's less to make again where the world
/// changes, but more of them: a brush a few metres wide has a couple of
/// thousand triangles' worth made again each frame it moves anything, two
/// or three milliseconds.)
pub const PLOT: f32 = 8.0;
/// A plot's in use by whatever the simulation moves that's within this
/// far of it across (m): further than a wheel or a leg reaches for the
/// ground from the thing it's on.
const USED: f32 = 6.0;
/// The world's triangles tagged this or more ([`CollisionWorld::tag`]) are
/// of things that stand on their own (its buildings kept as rooms:
/// `rooms`): they've meshes of their own here, plot by plot, apart from
/// the ground's and the rest's. So the ground reshaped beside a tower
/// has its own few triangles made into a mesh again, not the tower's
/// thousands with them.
pub const APART: u32 = 1 << 30;
/// Two faces that meet along an edge are taken for one flat face there,
/// where they're in different plots, unless they face more than this far
/// apart (its cosine: 15°); and where they do, each plot's mesh has this
/// much of the other's face along the edge (m): see [`seams`].
const CREASE: f32 = 0.966;
const LIP: f32 = 0.05;

/// The plot a triangle of the world's is part of: the one its middle is
/// over.
pub fn plot_of(t: &[Vec3; 3]) -> IVec2 {
    ((t[0] + t[1] + t[2]).xz() / (3.0 * PLOT)).floor().as_ivec2()
}

/// The plots the stretch from `lo` to `hi` across reaches into.
pub fn plots_over(lo: Vec2, hi: Vec2) -> impl Iterator<Item = IVec2> {
    let (first, last) = ((lo / PLOT).floor().as_ivec2(), (hi / PLOT).floor().as_ivec2());
    (first.y..=last.y).flat_map(move |z| (first.x..=last.x).map(move |x| IVec2::new(x, z)))
}

/// Who meets whom: props everything; characters only props; vehicles the
/// world, props and each other; the parts of ragdolls ([`crate::ragdoll`])
/// the world, props and vehicles, but not characters nor each other.
const PROPS: Group = Group::GROUP_1;
const WORLD: Group = Group::GROUP_2;
const CHARACTERS: Group = Group::GROUP_3;
const VEHICLES: Group = Group::GROUP_4;
const LIMBS: Group = Group::GROUP_5;

fn groups(member: Group, filter: Group) -> InteractionGroups {
    InteractionGroups::new(member, filter, InteractionTestMode::And)
}

/// Whose warp's end `body` is, if it's one's: its entity's bits (see
/// [`Physics::add_warp`]). (Not a prop's, nor anything else's.)
pub fn warp_of(body: &RigidBody) -> Option<u64> {
    (body.user_data & u64::MAX as u128 == WARP).then_some((body.user_data >> 64) as u64)
}

/// Characters stop props that come at them, but don't shove them or press
/// them down themselves: [`press`] sees to that, as hard as they can push
/// and as heavy as they are. (Stood on is by the character's own up.) Moving as they will, they would otherwise
/// shove anything in their way however heavy, and drive what they land on
/// into the floor.
///
/// And an open warp's end is a hole in what's behind it for what's in
/// front of it ([`Warps::beyond`]): a contact is passed over where the
/// line from the middle of a body that moves (of either) to the point it
/// touches the other at goes through an end, so a crate on a warp lying on
/// the floor sinks into the floor till its middle's through. (Only bodies
/// near an end have the hook for that: [`Physics::holed`].)
///
/// And something going fast and steeply into the hole of an end lying on
/// a floor (or a ceiling) meets nothing fixed in the step it's diving in
/// ([`Physics::diving`]): else Rapier, sweeping whatever goes fast along
/// its way so it can't pass through what's in it, stops it for a step on
/// the floor behind the end.
///
/// And what's fixed beyond an end's twin, brought back through the warp
/// to lie behind the end ([`Ghost`]), is met only by the bodies reaching
/// through the end to it, and only where it's through the end as each
/// one's middle sees it ([`Warps::past`]): the other half of the hole.
struct Hooks<'a> {
    warps: &'a Warps,
    unholed: &'a [(RigidBodyHandle, Option<u64>)],
    diving: &'a [RigidBodyHandle],
    ghosts: &'a [Ghost],
}

impl Hooks<'_> {
    /// The ghost the collider `c` is, if it's one's.
    fn ghost(&self, colliders: &rapier3d::prelude::ColliderSet, c: ColliderHandle) -> Option<&Ghost> {
        if colliders.get(c).is_none_or(|c| c.user_data != GHOST) {
            return None;
        }
        self.ghosts.iter().find(|g| g.mesh == Some(c))
    }
}

/// Whether `point` is in the hole of an open end of `warps` as seen from
/// `from` by the body `h` (`b`): not for one held where it is, nor through
/// an end it's gone over held so ([`Physics::unholed`]), nor, for a warp's
/// frame, through its own pair's ends.
/// (Of the ends `which` lets count only.)
fn in_hole(warps: &Warps, unholed: &[(RigidBodyHandle, Option<u64>)], (h, b): (RigidBodyHandle, &RigidBody), from: Vec3, point: Vec3, which: impl Fn(u32) -> bool) -> bool {
    let key = h.into_raw_parts();
    let mine = &unholed[unholed.partition_point(|(u, _)| u.into_raw_parts() < key)..];
    let mine = &mine[..mine.partition_point(|(u, _)| *u == h)];
    if mine.iter().any(|(_, id)| id.is_none()) {
        return false;
    }
    let own = warp_of(b);
    warps.beyond_where(from, point, |g| which(g) && !own.is_some_and(|id| warps.of_pair(g, id)) && !mine.iter().any(|(_, id)| *id == warps.gate(g).map(|g| g.id)))
}

impl PhysicsHooks for Hooks<'_> {
    fn filter_contact_pair(&self, context: &PairFilterContext) -> Option<SolverFlags> {
        // (A ghost, by those reaching through to it alone.)
        let haunted = |c, other: Option<RigidBodyHandle>| self.ghost(context.colliders, c).map(|g| other.is_some_and(|h| g.haunts(h)));
        if let Some(met) = haunted(context.collider1, context.rigid_body2).or_else(|| haunted(context.collider2, context.rigid_body1)) {
            return met.then(SolverFlags::default);
        }
        let diving = |h: Option<RigidBodyHandle>| h.is_some_and(|h| self.diving.binary_search_by_key(&h.into_raw_parts(), |d| d.into_raw_parts()).is_ok());
        let fixed = |h: Option<RigidBodyHandle>| h.and_then(|h| context.bodies.get(h)).is_none_or(|b| b.is_fixed());
        let (one, two) = (context.rigid_body1, context.rigid_body2);
        if (diving(one) && fixed(two)) || (diving(two) && fixed(one)) {
            return None;
        }
        Some(SolverFlags::default())
    }

    fn modify_solver_contacts(&self, context: &mut ContactModificationContext) {
        // A ghost is met where it's through its end as the middle of what
        // meets it sees it, and nowhere else.
        let colliders = context.colliders;
        let (first, second) = (context.collider1, context.collider2);
        let ghost = self.ghost(colliders, first).map(|g| (g, true)).or_else(|| self.ghost(colliders, second).map(|g| (g, false)));
        if let Some((g, first)) = ghost {
            let other = if first { context.rigid_body2 } else { context.rigid_body1 };
            let Some(middle) = other.and_then(|h| context.bodies.get(h)).map(|b| b.center_of_mass()) else { return };
            let (warps, gate) = (self.warps, g.gate);
            if let Some(m) = context.rigid_mut() {
                m.solver_contacts.retain(|c| warps.past(gate, middle, if first { c.anchor1 } else { c.anchor2 }));
            }
            return;
        }
        // Nothing rests on a lip (a bit of the next plot's faces in a
        // plot's mesh: see [`seams`]): the face it's a lip of is solid
        // there in its own plot's mesh.
        let lip = |h, triangle: u32| colliders.get(h).is_some_and(|c| c.user_data != 0 && triangle as u128 >= c.user_data - 1);
        if let Some(m) = context.rigid_mut()
            && (lip(first, m.manifold.subshape1) || lip(second, m.manifold.subshape2))
        {
            m.solver_contacts.clear();
            return;
        }
        // What's in a warp's hole, for either body (each by its own middle:
        // where it touches the other).
        if !self.warps.is_empty() {
            let bodies = context.bodies;
            let moving = |h: Option<RigidBodyHandle>| h.and_then(|h| bodies.get(h).filter(|b| b.is_dynamic()).map(|b| (h, b)));
            let (one, two) = (moving(context.rigid_body1), moving(context.rigid_body2));
            if (one.is_some() || two.is_some())
                && let Some(m) = context.rigid_mut()
            {
                let (warps, unholed) = (self.warps, self.unholed);
                let side = |body: Option<(RigidBodyHandle, &RigidBody)>, at: Vec3| body.is_some_and(|b| in_hole(warps, unholed, b, b.1.center_of_mass(), at, |_| true));
                let hole = |c: &SolverContact| side(one, c.anchor2) || side(two, c.anchor1);
                // (Whether the middle of what moves, against what's fixed,
                // is over the hole: the point under it on what it touches,
                // along the way they touch, is in it.)
                let over = |normal: Vec3, contacts: &[SolverContact], gone: &[bool]| {
                    let Some(q) = (0..gone.len()).find(|j| !gone[*j]).map(|j| contacts[j]) else { return false };
                    match (one, two) {
                        (Some(b), None) => side(one, b.1.center_of_mass() + normal * normal.dot(q.anchor2 - b.1.center_of_mass())),
                        (None, Some(b)) => side(two, b.1.center_of_mass() + normal * normal.dot(q.anchor1 - b.1.center_of_mass())),
                        _ => false,
                    }
                };
                let contacts = &mut *m.solver_contacts;
                let mut gone = [false; 16];
                for (k, c) in contacts.iter().enumerate().take(16) {
                    gone[k] = hole(c);
                }
                let n = contacts.len().min(16);
                if contacts.len() > 16 {
                    contacts.retain(|c| !hole(c));
                } else if gone[..n].iter().all(|g| *g) {
                    contacts.clear();
                } else if over(*m.normal, contacts, &gone[..n]) {
                    // Its middle over the hole (what's under it, across
                    // what it touches, is in the hole): it's going in, and
                    // only what's out of the hole holds it up.
                    let mut k = 0;
                    contacts.retain(|_| {
                        k += 1;
                        !gone[k - 1]
                    });
                } else if gone[..n].iter().any(|g| *g) {
                    // Some of it over the hole, some not: what's over it is
                    // brought in to the hole's edge, towards the nearest
                    // that's not (else a crate resting with its middle off
                    // the hole would be held up only by its far side, its
                    // contacts there having been made for all of its
                    // underside at once, and tip in). No deeper into what
                    // it touches there than that one is: what's sunk into
                    // the hole (fallen in, tipping in) is deep in the floor
                    // behind it as the floor's mesh sees it, and taken to
                    // be that deep at the edge it was shoved up out of the
                    // hole, hard, step after step, and never came to rest.
                    for k in (0..n).filter(|k| gone[*k]) {
                        let c = contacts[k];
                        let Some(q) = (0..n).filter(|j| !gone[*j]).map(|j| contacts[j]).min_by(|a, b| a.anchor1.distance_squared(c.anchor1).total_cmp(&b.anchor1.distance_squared(c.anchor1))) else { continue };
                        let toward = |t: f32| {
                            let mut moved = c;
                            (moved.anchor1, moved.anchor2, moved.dist) = (c.anchor1.lerp(q.anchor1, t), c.anchor2.lerp(q.anchor2, t), (c.dist + (q.dist - c.dist) * t).max(q.dist.min(0.0)));
                            moved
                        };
                        let (mut lo, mut hi) = (0.0, 1.0);
                        for _ in 0..10 {
                            let mid = (lo + hi) * 0.5;
                            if hole(&toward(mid)) { lo = mid } else { hi = mid }
                        }
                        contacts[k] = toward(hi);
                    }
                }
            }
        }
        let character = |h| context.colliders.get(h).is_some_and(|c| c.collision_groups().memberships.contains(CHARACTERS));
        let (first, second) = (character(context.collider1), character(context.collider2));
        let moving = |h: Option<RigidBodyHandle>| h.and_then(|h| context.bodies.get(h)).map_or(Vec3::ZERO, |b| b.linvel());
        let (v1, v2) = (moving(context.rigid_body1), moving(context.rigid_body2));
        // (Which way is up for the character: its capsule stands along its
        // own up, as its frame has it.)
        let standing = |h: Option<RigidBodyHandle>| h.and_then(|h| context.bodies.get(h)).map_or(Vec3::Y, |b| *b.rotation() * Vec3::Y);
        let (s1, s2) = (standing(context.rigid_body1), standing(context.rigid_body2));
        let Some(m) = context.rigid_mut() else { return };
        // The way from the prop to the character, how fast the character's
        // coming at it, and which way is up for it.
        let (towards, vel, up) = match (first, second) {
            (true, false) => (-*m.normal, v1, s1),
            (false, true) => (*m.normal, v2, s2),
            _ => return,
        };
        // (Upright in a level world, that's how much of the way is up, to
        // the last bit.)
        if towards.dot(up) > GROUND_Y || vel.dot(-towards) > 0.05 {
            m.solver_contacts.clear();
        }
    }
}

/// What a ghost's collider is marked with ([`Collider::user_data`]).
const GHOST: u128 = 1 << 127;

/// What's fixed beyond an open end's twin (the world's surfaces, and
/// whatever's fixed or frozen there), straight out through the twin's
/// opening on one side of it, brought back through the warp to lie behind
/// the end: so a body part-way through the end, from the other side, meets
/// what's at the far end in the steps as it meets what's on its own side,
/// pushed, held up, rubbed against (see [`Hooks`], [`Physics::haunt`]).
/// One mesh, fixed, of what's there up to `depth` out of the twin's plane:
/// made again only when the ends move, what's fixed there changes, or a
/// body reaches deeper.
struct Ghost {
    /// The end (by its id), and which side of it is met through it (its
    /// front, or its back).
    id: u64,
    front: bool,
    /// Its place in [`Physics::warps`] this frame, and the bodies that may
    /// meet it, sorted: those reaching through it from that side.
    gate: u32,
    bodies: Vec<RigidBodyHandle>,
    /// Its mesh, if there's anything there.
    mesh: Option<ColliderHandle>,
    /// What it was made from: the two ends as they were, how far out of
    /// the twin's plane it goes, and [`Physics::fixed`] as it was.
    made: Option<([Vec3; 2], [Quat; 2], f32, u64)>,
}

impl Ghost {
    /// Whether `body` may meet it.
    fn haunts(&self, body: RigidBodyHandle) -> bool {
        self.bodies.binary_search_by_key(&body.into_raw_parts(), |b| b.into_raw_parts()).is_ok()
    }
}

/// What moves, as it was before a frame's steps, with warps about (see
/// [`Physics::gather`]): each body, where its middle was and how heavy it
/// is; the lot of those joined together each is in (by the place of one
/// of them), and whether that lot's held where it is.
#[derive(Default)]
struct Crowd {
    bodies: Vec<(RigidBodyHandle, Vec3, f32)>,
    lots: Vec<u32>,
    held: Vec<bool>,
}

/// A prop's body, by its shape.
fn collider(shape: Shape) -> ColliderBuilder {
    match shape {
        Shape::Box(size) => ColliderBuilder::cuboid(size.x * 0.5, size.y * 0.5, size.z * 0.5),
        Shape::Ball(r) => ColliderBuilder::ball(r),
        Shape::Capsule(r, len) => ColliderBuilder::capsule_y(len * 0.5, r),
        Shape::Cylinder(r, h) => ColliderBuilder::cylinder(h * 0.5, r),
        Shape::Cone(r, h) => ColliderBuilder::cone(h * 0.5, r),
        Shape::Wedge(size) => {
            let half = size * 0.5;
            ColliderBuilder::convex_hull(&wedge_points(half)).unwrap_or_else(|| ColliderBuilder::cuboid(half.x, half.y, half.z))
        }
    }
}

/// The four bars of a warp's end's frame (`thick`, round an end `half` its
/// size each way), in the end's own axes: steel, met as props are.
fn warp_bars(half: Vec2, thick: f32) -> impl Iterator<Item = ColliderBuilder> {
    crate::procedural::warp::bars(half, thick).into_iter().map(|(middle, h)| {
        ColliderBuilder::cuboid(h.x, h.y, h.z)
            .translation(middle)
            .density(Stuff::Steel.density())
            .friction(Stuff::Steel.friction())
            .restitution(Stuff::Steel.bounce())
            .collision_groups(groups(PROPS, PROPS | WORLD | CHARACTERS | VEHICLES | LIMBS))
    })
}

/// How the joints are made: a motor's speed (rad/s), a spring's stiffness
/// (N/m) and damping (N·s/m), how far a slider goes either way (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JointSettings {
    pub motor_speed: f32,
    pub motor_force: f32,
    pub stiffness: f32,
    pub damping: f32,
    pub slide: f32,
}

impl Default for JointSettings {
    fn default() -> Self {
        JointSettings { motor_speed: 6.0, motor_force: 3000.0, stiffness: 600.0, damping: 20.0, slide: 2.0 }
    }
}

/// How Rapier simulates, as the menu's Physics page has it. Sleeping,
/// sweeping and slowing down are the props' (vehicles keep Rapier's own,
/// their wheels waking them as they go); the solver's are for everything.
/// The defaults are what it's always been (Rapier's own, but for the props'
/// slowing turn and their sweeping).
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct PhysicsSettings {
    /// Props go to sleep (out of the simulation until something touches
    /// them) once they've been slower than `sleep_speed` (m/s, at their
    /// furthest point) for `sleep_time` (s). Rapier puts them to sleep a
    /// heap at a time: only once every piece of it is that still.
    pub sleep: bool,
    pub sleep_speed: f32,
    pub sleep_time: f32,
    /// The solver: how many times a step it goes over everything (each a
    /// substep, gravity shared among them); in each, how many passes it
    /// makes at the contacts and joints, and how many more without pushing
    /// apart what's sunk in (0: none).
    pub iterations: u32,
    pub passes: u32,
    pub settle: u32,
    /// Friction for each point of a contact, rather than once for each
    /// patch of up to four (quicker, rougher).
    pub coulomb: bool,
    /// Contacts are stiff springs: how stiff (Hz) between moving things,
    /// and against the world; and how damped (a ratio: 1 just stops it
    /// ringing).
    pub stiffness: f32,
    pub world_stiffness: f32,
    pub damping: f32,
    /// The fastest what's sunk into something is pushed back out (m/s),
    /// and how far apart things start to touch (m).
    pub push_out: f32,
    pub reach: f32,
    /// Pairs that have hardly moved since the last step keep the contacts
    /// they had, rather than having them worked out again.
    pub reuse: bool,
    /// Props swept along their way against moving things too (props,
    /// vehicles), not only the world, so fast ones don't pass through each
    /// other; and how many times in a step sweeping goes back over what's
    /// hit at most (0: no sweeping at all, even against walls).
    pub swept: bool,
    pub ccd_steps: u32,
    /// How quickly props slow down by themselves, going along and turning
    /// (/s: at 1, they've about a third of their speed left after a second).
    pub linear_damping: f32,
    pub angular_damping: f32,
    /// How hard everything falls (m/s²): props, vehicles, the player, the
    /// creatures and whatever's thrown alike ([`crate::player::gee`]).
    pub gravity: f32,
    /// What the physics is doing, shown in a corner while playing.
    pub readout: bool,
}

impl Default for PhysicsSettings {
    fn default() -> Self {
        PhysicsSettings {
            sleep: true,
            sleep_speed: 0.05,
            sleep_time: 0.5,
            iterations: 4,
            passes: 1,
            settle: 1,
            coulomb: false,
            stiffness: 30.0,
            world_stiffness: 60.0,
            damping: 10.0,
            push_out: 3.0,
            reach: 0.02,
            reuse: true,
            swept: true,
            ccd_steps: 1,
            linear_damping: 0.0,
            angular_damping: 0.05,
            gravity: crate::player::GRAVITY,
            readout: false,
        }
    }
}

impl PhysicsSettings {
    /// Sets the one named `name` (as the fields are) to `value` (1 or 0 for
    /// those on or off): false if there's none of that name.
    pub fn set(&mut self, name: &str, value: f32) -> bool {
        let (on, count) = (value != 0.0, value.max(0.0).round() as u32);
        match name {
            "sleep" => self.sleep = on,
            "sleep_speed" => self.sleep_speed = value,
            "sleep_time" => self.sleep_time = value,
            "iterations" => self.iterations = count,
            "passes" => self.passes = count,
            "settle" => self.settle = count,
            "coulomb" => self.coulomb = on,
            "stiffness" => self.stiffness = value,
            "world_stiffness" => self.world_stiffness = value,
            "damping" => self.damping = value,
            "push_out" => self.push_out = value,
            "reach" => self.reach = value,
            "reuse" => self.reuse = on,
            "swept" => self.swept = on,
            "ccd_steps" => self.ccd_steps = count,
            "linear_damping" => self.linear_damping = value,
            "angular_damping" => self.angular_damping = value,
            "gravity" => self.gravity = value.max(0.0),
            "readout" => self.readout = on,
            _ => return false,
        }
        true
    }

    /// A prop's body as these have it.
    fn tune(&self, b: &mut RigidBody) {
        b.set_linear_damping(self.linear_damping.max(0.0));
        b.set_angular_damping(self.angular_damping.max(0.0));
        b.enable_ccd(self.swept);
        let a = b.activation_mut();
        a.normalized_linear_threshold = if self.sleep { self.sleep_speed.max(0.0) } else { -1.0 };
        a.time_until_sleep = self.sleep_time.max(0.0);
    }
}

/// How long a frame's steps took (ms): all told (with the vehicles' pushing
/// before each), and Rapier's own stages (finding what's near what, working
/// out the contacts, solving, sweeping, the heaps that sleep); in how many
/// steps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Timings {
    pub total: f32,
    pub rapier: f32,
    pub broad: f32,
    pub narrow: f32,
    pub solver: f32,
    pub ccd: f32,
    pub islands: f32,
    pub steps: f32,
}

impl Timings {
    /// Rapier's counters for the step just taken, added on.
    fn add(&mut self, c: &rapier3d::counters::Counters) {
        let ms = |t: &rapier3d::counters::Timer| t.time_ms() as f32;
        self.rapier += ms(&c.step_time);
        self.broad += ms(&c.cd.broad_phase_time) + ms(&c.cd.final_broad_phase_time);
        self.narrow += ms(&c.cd.narrow_phase_time);
        self.solver += ms(&c.stages.solver_time);
        self.ccd += ms(&c.stages.ccd_time);
        self.islands += ms(&c.stages.island_construction_time);
        self.steps += 1.0;
    }

    /// The average of `all` (none: all nought).
    pub fn mean<'a>(all: impl Iterator<Item = &'a Timings>) -> Timings {
        let (mut sum, mut n) = ([0.0; 8], 0.0);
        for t in all {
            let parts = [t.total, t.rapier, t.broad, t.narrow, t.solver, t.ccd, t.islands, t.steps];
            for (a, b) in sum.iter_mut().zip(parts) {
                *a += b;
            }
            n += 1.0;
        }
        let [total, rapier, broad, narrow, solver, ccd, islands, steps] = sum.map(|a| if n > 0.0 { a / n } else { 0.0 });
        Timings { total, rapier, broad, narrow, solver, ccd, islands, steps }
    }
}

/// One end of a joint: a body, a point on it and the way out of its
/// surface there (in the world).
#[derive(Clone, Copy, Debug)]
pub struct End {
    pub body: RigidBodyHandle,
    pub point: Vec3,
    pub normal: Vec3,
}

/// The simulation.
#[derive(Resource)]
pub struct Physics {
    pub world: PhysicsWorld,
    /// The fixed body joints to the world hold to.
    pub ground: RigidBodyHandle,
    /// The world's surfaces, a mesh for each plot with anything over it
    /// ([`PLOT`]). They're on no body, like the panes: one can be changed
    /// or taken out without Rapier going over all the rest.
    plots: std::collections::HashMap<IVec2, ColliderHandle>,
    /// And those of what stands on its own ([`APART`]), likewise.
    apart: std::collections::HashMap<IVec2, ColliderHandle>,
    /// A floor that moves, as a height field on no body (see
    /// [`Physics::put_floor`]).
    floor: Option<ColliderHandle>,
    /// The world's panes of glass, each its own thin box, fixed where it is
    /// (none, once broken). They're on no body: taking one off the ground,
    /// with tens of thousands on it, had Rapier go over every one of them
    /// (and the world's mesh) in the next step.
    panes: Vec<Option<ColliderHandle>>,
    /// How it's simulating (see [`Physics::configure`]).
    settings: PhysicsSettings,
    /// Props built to stand still, to be put to sleep once what they stand
    /// on is in ([`Physics::settle`]); and bodies being put to sleep, with
    /// how many more steps to try ([`Physics::hush`]).
    standing: Vec<RigidBodyHandle>,
    hushing: (Vec<RigidBodyHandle>, u32),
    /// Which way is down where everything is ([`Physics::set_field`]).
    field: Field,
    /// The bodies the field's pulling in the step being taken, with the
    /// pushes they had of their own (given back after it: see
    /// [`Physics::pull`]).
    pulled: Vec<(RigidBodyHandle, Vec3)>,
    /// How the field pulled each body, as last worked out, and where (by
    /// its handle's index): the same again till it's gone [`EASE`] from
    /// there.
    pulls: Vec<Option<(RigidBodyHandle, Vec3, Vec3)>>,
    /// How long the last frame's steps took; and of that, how long working
    /// out the field's pull on each body took (ms: none in a level world).
    pub last: Timings,
    pub pulling: f32,
    /// The warps' ends, as the collision world last had them
    /// ([`Physics::set_warps`]: none, in most worlds); and the warps' own
    /// bodies, by their entities' bits ([`warp_of`]), as last found.
    warps: Warps,
    ends: Vec<(u64, RigidBodyHandle)>,
    /// The bodies near an open end, whose colliders have the hook on that
    /// passes over what's in its hole ([`Hooks`]). Only those: with it on,
    /// Rapier works out a pair's contacts afresh every step, rather than
    /// keeping those it had ([`PhysicsSettings::reuse`]).
    holed: Vec<RigidBodyHandle>,
    /// Those of them going fast into an end's hole (as they're going, in
    /// the frame's steps), sorted: they meet nothing fixed meanwhile
    /// ([`Hooks`]), and have the hook for that on.
    diving: Vec<RigidBodyHandle>,
    /// The ends whose holes don't count for a body, sorted by body: none
    /// of them (None) for what's held where it is by a joint (to the world,
    /// to something fixed, to a creature's stand-in), which goes over an
    /// end's plane as if it weren't there; the one it went over so (by its
    /// id), for what did ([`Physics::over`]).
    unholed: Vec<(RigidBodyHandle, Option<u64>)>,
    /// What went over an end's plane held so, and not through it: the body,
    /// the end (its id), and whether it came from in front of it. Till it's
    /// back on that side, that end's nothing to it: it's not let through on
    /// the way back.
    over: Vec<(RigidBodyHandle, u64, bool)>,
    /// What went through which end in the last frame's steps: each body
    /// (all of what's joined together through one, by the same passage).
    pub warped: Vec<(RigidBodyHandle, Passage)>,
    /// What's fixed beyond the ends that bodies reach through, brought back
    /// through them ([`Ghost`]); and how many times what's fixed has changed
    /// (the world's surfaces made again, something frozen, let go, taken
    /// out, put somewhere), for them to be made again by.
    ghosts: Vec<Ghost>,
    fixed: u64,
    /// [`Physics::fixed`] as it was when the last steps were taken: what's
    /// changed since then may not be found where it is yet (Rapier finds
    /// what's where by what it knew as it last stepped).
    stepped: u64,
}

impl Default for Physics {
    fn default() -> Self {
        Physics::new()
    }
}

impl Physics {
    pub fn new() -> Physics {
        let mut world = PhysicsWorld { gravity: Vec3::NEG_Y * gee(), ..default() };
        world.integration_parameters.dt = STEP;
        let ground = world.insert_body(RigidBodyBuilder::fixed());
        let mut physics = Physics {
            world,
            ground,
            plots: default(),
            apart: default(),
            floor: None,
            panes: Vec::new(),
            settings: default(),
            standing: Vec::new(),
            hushing: default(),
            field: Field::default(),
            pulled: Vec::new(),
            pulls: Vec::new(),
            last: default(),
            pulling: 0.0,
            warps: Warps::default(),
            ends: Vec::new(),
            holed: Vec::new(),
            diving: Vec::new(),
            unholed: Vec::new(),
            over: Vec::new(),
            warped: Vec::new(),
            ghosts: Vec::new(),
            fixed: 0,
            stepped: 0,
        };
        physics.configure(&PhysicsSettings::default());
        physics
    }

    /// The warps' ends from now on (the collision world's, given before
    /// each frame's steps): what's in front of an open one sinks into
    /// what's behind it ([`Hooks`]) and goes through it ([`Physics::step_with`]).
    /// What's asleep near one that's new, or moved, or opened or shut, is
    /// woken. (As they were, nothing's done.)
    pub fn set_warps(&mut self, warps: &Warps) {
        if self.warps.gates() == warps.gates() {
            return;
        }
        let same = |a: &Gate, b: &Gate| a.pos == b.pos && a.rot == b.rot && a.half == b.half && a.open == b.open;
        let was = &self.warps;
        let changed: Vec<(Vec3, f32)> = warps
            .gates()
            .iter()
            .filter(|g| was.find(g.id).and_then(|i| was.gate(i)).is_none_or(|w| !same(w, g)))
            .chain(was.gates().iter().filter(|w| warps.find(w.id).and_then(|i| warps.gate(i)).is_none_or(|g| !same(w, g))))
            .map(|g| (g.pos, g.half.length() + 3.0))
            .collect();
        if !changed.is_empty() {
            let near = |b: &RigidBody| b.is_dynamic() && b.is_sleeping() && changed.iter().any(|(at, r)| b.translation().distance(*at) < *r);
            for h in self.bodies(near) {
                if let Some(b) = self.world.bodies.get_mut(h) {
                    b.wake_up(true);
                }
            }
        }
        self.warps = warps.clone();
    }

    /// The warp's end `id`'s body (its entity's bits: see [`warp_of`]).
    pub fn warp_body(&self, id: u64) -> Option<RigidBodyHandle> {
        let found = |h: &RigidBodyHandle| self.world.bodies.get(*h).and_then(warp_of) == Some(id);
        match self.ends.iter().find(|(e, _)| *e == id).map(|(_, h)| *h).filter(found) {
            Some(h) => Some(h),
            None => self.world.bodies.iter().find(|(_, b)| warp_of(b) == Some(id)).map(|(h, _)| h),
        }
    }

    /// Things fall as `field` has it from now on (the world's: given with
    /// its surfaces). A level one has Rapier's own gravity pull everything
    /// straight down, as it always has; one with masses has none of that,
    /// every body awake being pulled instead by the field where it is,
    /// step by step ([`Physics::pull`]).
    ///
    /// (Nor, there, does Rapier take the contacts of a body with triangles
    /// of a mesh facing nearly the same way for contacts with one face, as
    /// it otherwise does to have fewer to solve: on a ball's flats, each a
    /// few degrees from the next, a crate resting on its side and pulled
    /// down across them never comes to rest, but rattles about at half a
    /// metre a second, the face it's taken to rest on changing from step to
    /// step. Pulled straight down onto the same, as in a level world, it
    /// comes to rest, so level worlds are left as they were.)
    pub fn set_field(&mut self, field: Field) {
        self.world.gravity = if field.level() { Vec3::NEG_Y * gee() } else { Vec3::ZERO };
        self.world.integration_parameters.contact_clustering = field.level();
        self.field = field;
        self.pulls.clear();
    }

    /// Which way is down where everything is.
    pub fn field(&self) -> &Field {
        &self.field
    }

    /// How fast `body` is sped up by falling in a step `h` long about to be
    /// taken (m/s²), as the simulation will have it: by its gravity scale,
    /// and where the field's worked out for it ([`Physics::pull`]; to a
    /// hair: what's barely moved may be pulled as it was a step or two
    /// before). Nothing for what's fixed or asleep.
    pub fn gravity_on(&self, body: RigidBodyHandle, h: f32) -> Vec3 {
        let Some(b) = self.world.bodies.get(body).filter(|b| b.is_dynamic() && !b.is_sleeping()) else { return Vec3::ZERO };
        if self.field.level() {
            return self.world.gravity * b.gravity_scale();
        }
        self.field.accel(b.center_of_mass() + b.linvel() * (h * 0.5)) * b.gravity_scale()
    }

    /// Simulates as `s` has it from now on: the solver at once, and every
    /// prop, those there are and those to come. (Props kept from sleeping
    /// are woken, so they don't lie asleep until touched.)
    pub fn configure(&mut self, s: &PhysicsSettings) {
        let p = &mut self.world.integration_parameters;
        p.num_solver_iterations = s.iterations.max(1) as usize;
        p.num_internal_pgs_iterations = s.passes.max(1) as usize;
        p.num_internal_stabilization_iterations = s.settle as usize;
        p.friction_model = if s.coulomb { FrictionModel::Coulomb } else { FrictionModel::Simplified };
        p.contact_softness = SpringCoefficients::new(s.stiffness.max(0.1), s.damping.max(0.0));
        p.static_contact_softness = SpringCoefficients::new(s.world_stiffness.max(0.1), s.damping.max(0.0));
        p.normalized_max_corrective_velocity = s.push_out.max(0.0);
        p.normalized_prediction_distance = s.reach.max(0.0);
        p.contact_recycling = s.reuse;
        p.max_ccd_substeps = s.ccd_steps as usize;
        // (How hard things fall is the whole program's: everything's woken
        // to fall as it now does.)
        if s.gravity != self.settings.gravity {
            crate::procedural::body::set_gee(s.gravity);
            if self.field.level() {
                self.world.gravity = Vec3::NEG_Y * gee();
            }
            for h in self.bodies(|b| b.is_dynamic()) {
                if let Some(b) = self.world.bodies.get_mut(h) {
                    b.wake_up(true);
                }
            }
        }
        let props = s.linear_damping != self.settings.linear_damping
            || s.angular_damping != self.settings.angular_damping
            || s.swept != self.settings.swept
            || s.sleep != self.settings.sleep
            || s.sleep_speed != self.settings.sleep_speed
            || s.sleep_time != self.settings.sleep_time;
        if props {
            // (A warp's end that falls is simulated as a prop is.)
            for h in self.bodies(|b| b.user_data == PROP || (warp_of(b).is_some() && b.is_dynamic())) {
                let Some(b) = self.world.bodies.get_mut(h) else { continue };
                s.tune(b);
                if !s.sleep {
                    b.wake_up(true);
                }
            }
        }
        self.settings = *s;
    }

    /// The bodies that `which` picks. (Borrowing them all mutably to look
    /// would have Rapier take every one, the world's mesh's too, as changed.)
    fn bodies(&self, which: impl Fn(&RigidBody) -> bool) -> Vec<RigidBodyHandle> {
        self.world.bodies.iter().filter(|(_, b)| which(b)).map(|(h, _)| h).collect()
    }

    /// How it's simulating.
    pub fn settings(&self) -> &PhysicsSettings {
        &self.settings
    }

    /// Wakes every prop and vehicle (`awake`), or puts them all to sleep.
    pub fn rouse(&mut self, awake: bool) {
        let all = self.bodies(RigidBody::is_dynamic);
        if awake {
            self.hushing.0.clear();
            for h in all {
                if let Some(b) = self.world.bodies.get_mut(h) {
                    b.wake_up(true);
                }
            }
        } else {
            self.hush(all);
        }
    }

    /// `bodies` put to sleep, Rapier's way: each step (for half a second),
    /// those still awake stopped where they are and let sleep at once, so
    /// Rapier puts them to sleep a heap at a time as soon as it can (what's
    /// falling, or hanging on joints, it may not). (Put to sleep straight
    /// off, a heap Rapier wasn't ready to put to sleep yet would fall
    /// through the floor.)
    fn hush(&mut self, bodies: Vec<RigidBodyHandle>) {
        if self.settings.sleep {
            self.hushing.0.extend(bodies);
            self.hushing.1 = 30;
        }
    }

    /// One step's worth of [`Physics::hush`].
    fn hushed(&mut self) {
        let (list, left) = &mut self.hushing;
        if list.is_empty() {
            return;
        }
        *left = left.saturating_sub(1);
        if *left == 0 {
            list.clear();
        }
        let bodies = &mut self.world.bodies;
        list.retain(|h| {
            let Some(b) = bodies.get_mut(*h).filter(|b| !b.is_sleeping()) else { return false };
            b.set_linvel(Vec3::ZERO, false);
            b.set_angvel(Vec3::ZERO, false);
            let a = b.activation_mut();
            a.time_since_can_sleep = a.time_until_sleep;
            true
        });
    }

    /// Props and vehicles awake, and asleep.
    pub fn awake(&self) -> (usize, usize) {
        let moving = self.world.bodies.iter().filter(|(_, b)| b.is_dynamic());
        moving.fold((0, 0), |(on, off), (_, b)| if b.is_sleeping() { (on, off + 1) } else { (on + 1, off) })
    }

    /// The world's surfaces (made here and now: see [`world_colliders`]).
    #[cfg(test)]
    pub fn set_world(&mut self, tris: &[[Vec3; 3]]) {
        self.put_world(world_colliders(tris));
    }

    /// The world's surfaces made by [`world_colliders`] (a mesh for each
    /// plot), in place of the last.
    pub fn put_world(&mut self, plots: Vec<(IVec2, Collider)>) {
        self.fixed = self.fixed.wrapping_add(1);
        for (_, old) in self.plots.drain() {
            self.world.remove_collider(old);
        }
        for (plot, mesh) in plots {
            self.plots.insert(plot, self.world.insert_collider(mesh, None));
        }
    }

    /// [`Physics::put_world`], of what stands on its own ([`APART`]).
    pub fn put_apart(&mut self, plots: Vec<(IVec2, Collider)>) {
        self.fixed = self.fixed.wrapping_add(1);
        for (_, old) in self.apart.drain() {
            self.world.remove_collider(old);
        }
        for (plot, mesh) in plots {
            self.apart.insert(plot, self.world.insert_collider(mesh, None));
        }
    }

    /// The world's surfaces over `plot` are `mesh` from now on
    /// ([`plot_collider`]'s; none: nothing's over it), in place of what was
    /// there. (The mesh that's there is given its new shape rather than
    /// taken out and another put in: Rapier goes over every fixed thing
    /// there is when one's taken out.)
    /// (Of the ground's meshes and the rest's; or, `apart`, of those of
    /// what stands on its own.)
    fn put_plot(&mut self, apart: bool, plot: IVec2, mesh: Option<Collider>) {
        self.fixed = self.fixed.wrapping_add(1);
        let plots = if apart { &mut self.apart } else { &mut self.plots };
        let there = plots.get(&plot).copied();
        match (there.and_then(|h| self.world.colliders.get_mut(h)), mesh) {
            (Some(old), Some(mesh)) => {
                old.set_shape(mesh.shared_shape().clone());
                old.user_data = mesh.user_data;
                old.set_active_hooks(mesh.active_hooks());
            }
            (None, Some(mesh)) => {
                plots.insert(plot, self.world.insert_collider(mesh, None));
            }
            (_, None) => {
                if let Some(old) = plots.remove(&plot) {
                    self.world.remove_collider(old);
                }
            }
        }
    }

    /// The world's surfaces over `plot` made again as `world` has them now:
    /// those of its triangles that stay put (not a moving floor's, nor a
    /// pane of glass's, nor one taken out) whose middles are over the plot,
    /// and a lip of each triangle of another plot that meets one of them at
    /// an angle ([`seams`]). (Not those of what stands on its own:
    /// [`Physics::remake_apart`].)
    pub fn remake_plot(&mut self, plot: IVec2, world: &mut CollisionWorld) {
        self.remake(false, plot, world);
    }

    /// [`Physics::remake_plot`], of what stands on its own over `plot`
    /// ([`APART`]).
    pub fn remake_apart(&mut self, plot: IVec2, world: &mut CollisionWorld) {
        self.remake(true, plot, world);
    }

    fn remake(&mut self, apart: bool, plot: IVec2, world: &mut CollisionWorld) {
        const FAR: f32 = 1.0e7;
        let still = |world: &CollisionWorld, i: u32| !world.of_floor(i) && world.pane_of(i).is_none() && !world.removed(i) && world.tag(i).is_some_and(|tag| tag >= APART) == apart;
        // (A little beyond it: a triangle's middle may be a hair outside
        // what the triangle itself reaches, as it's worked out.)
        let (lo, hi) = (plot.as_vec2() * PLOT - 0.01, (plot + IVec2::ONE).as_vec2() * PLOT + 0.01);
        let mut near = Vec::new();
        world.query(Vec3::new(lo.x, -FAR, lo.y), Vec3::new(hi.x, FAR, hi.y), &mut near);
        near.retain(|i| still(world, *i));
        // Whatever of another plot shares an edge with one of this one's
        // reaches at least to that edge's ends: it's about the plot, or
        // (the edge one of a triangle that reaches out of the plot) about
        // a corner of the triangle's that's out of it.
        let own = |t: &[Vec3; 3]| plot_of(t) == plot;
        let out: Vec<Vec3> = near.iter().map(|i| world.tri(*i)).filter(own).flatten().filter(|p| p.xz().cmplt(lo).any() || p.xz().cmpgt(hi).any()).collect();
        if !out.is_empty() {
            let mut there = Vec::new();
            for p in out {
                world.query(p, p, &mut there);
                near.extend(there.iter().filter(|i| still(world, **i)));
            }
            near.sort_unstable();
            near.dedup();
        }
        let (mut tris, about): (Vec<[Vec3; 3]>, Vec<[Vec3; 3]>) = near.iter().map(|i| world.tri(*i)).partition(own);
        untwin(&mut tris);
        let own = tris.len();
        // Only where its triangles and the others' have corners in common
        // is there anything to look into: a few of each, as a rule.
        let mut about = sharing(about, &tris);
        untwin(&mut about);
        let mut edge = sharing(tris.clone(), &about);
        edge.extend(about);
        let lips = seams(&edge, Some(plot));
        tris.extend(lips.into_iter().map(|(_, lip)| lip));
        self.put_plot(apart, plot, plot_collider(&tris, own));
    }

    /// The plots that anything the simulation moves is over or near (a
    /// prop, a vehicle, asleep or not: within [`USED`] of it across, and as
    /// much further as it goes in a quarter of a second): those whose
    /// meshes it may come to touch, or look for with a ray (a wheel, a
    /// leg), before anyone's looked again.
    pub fn plots_in_use(&self) -> std::collections::HashSet<IVec2> {
        let mut used = std::collections::HashSet::new();
        for (_, body) in self.world.bodies.iter().filter(|(_, b)| b.is_dynamic()) {
            let at = body.translation();
            let (mut lo, mut hi) = (at.xz(), at.xz());
            for shape in body.colliders().iter().filter_map(|c| self.world.colliders.get(*c)) {
                let about = shape.compute_aabb();
                (lo, hi) = (lo.min(Vec2::new(about.mins.x, about.mins.z)), hi.max(Vec2::new(about.maxs.x, about.maxs.z)));
            }
            let reach = Vec2::splat(USED + body.linvel().length() * 0.25);
            used.extend(plots_over(lo - reach, hi + reach));
        }
        used
    }

    /// How many meshes the world's in: one for each plot with anything
    /// solid over it, and another for each with something there that
    /// stands on its own.
    pub fn plots(&self) -> usize {
        self.plots.len() + self.apart.len()
    }

    /// Wakes what's asleep over the stretch from `lo` to `hi` across (x
    /// and z), at any height: the ground under it may have moved, or gone.
    pub fn wake_over(&mut self, lo: Vec2, hi: Vec2) {
        let over = |b: &RigidBody| {
            let p = b.translation();
            b.is_dynamic() && b.is_sleeping() && p.x >= lo.x && p.x <= hi.x && p.z >= lo.y && p.z <= hi.y
        };
        for h in self.bodies(over) {
            if let Some(b) = self.world.bodies.get_mut(h) {
                b.wake_up(true);
            }
        }
    }

    /// What's over the stretch from `lo` to `hi` across (at any height)
    /// goes up with the ground that's rising there: each body by as much
    /// as `by` says the ground rose where it is (if it did), and which way
    /// (straight up; off the level, the way up was for the ground there).
    /// (Ground that rises does so in one go each frame, faster than a body
    /// resting on it can be pushed out of it: left to that, it would sink
    /// in.)
    pub fn carry(&mut self, lo: Vec2, hi: Vec2, by: impl Fn(Vec3) -> Vec3) {
        let over = |b: &RigidBody| {
            let p = b.translation();
            b.is_dynamic() && p.x >= lo.x && p.x <= hi.x && p.z >= lo.y && p.z <= hi.y
        };
        for h in self.bodies(over) {
            let Some(b) = self.world.bodies.get_mut(h) else { continue };
            let p = b.translation();
            let up = by(p);
            if up != Vec3::ZERO {
                b.set_translation(p + up, true);
            }
        }
    }

    /// What's ended up under ground that came up over it in one go (a
    /// pit filled in again, over the stretch from `lo` to `hi` across, at
    /// any height) is set down on it: `surface` says which way's up at a
    /// point that's under it, and how high the ground's top is over it
    /// that way (what that is of a point: on the level, its y); none: it
    /// isn't under it.
    pub fn unbury(&mut self, lo: Vec2, hi: Vec2, mut surface: impl FnMut(Vec3) -> Option<(Vec3, f32)>) {
        let over = |b: &RigidBody| {
            let p = b.translation();
            b.is_dynamic() && p.x >= lo.x && p.x <= hi.x && p.z >= lo.y && p.z <= hi.y
        };
        for h in self.bodies(over) {
            let Some(b) = self.world.bodies.get(h) else { continue };
            let p = b.translation();
            let Some((up, top)) = surface(p) else { continue };
            // (As far over it as its lowest point is under its middle. Off
            // the level, that way: the lowest corner of its shapes' own
            // boxes, turned as they are, where it is now, which may have
            // been put there since the simulation last moved them with it.)
            let colliders = b.colliders().iter().filter_map(|c| self.world.colliders.get(*c));
            let to = if up == Vec3::Y {
                let low = colliders.map(|c| c.compute_aabb().mins.y).fold(p.y, f32::min);
                Vec3::new(p.x, top + (p.y - low) + 0.02, p.z)
            } else {
                let pose = *b.position();
                let corners = |c: &Collider| {
                    let (at, a) = (pose * c.position_wrt_parent().copied().unwrap_or(Pose::IDENTITY), c.shape().compute_local_aabb());
                    (0..8).map(move |k| at.transform_point(Vec3::new([a.mins.x, a.maxs.x][k & 1], [a.mins.y, a.maxs.y][(k >> 1) & 1], [a.mins.z, a.maxs.z][k >> 2])).dot(up))
                };
                let low = colliders.flat_map(corners).fold(p.dot(up), f32::min);
                p + up * (top - low + 0.02)
            };
            if let Some(b) = self.world.bodies.get_mut(h) {
                b.set_translation(to, true);
                b.set_linvel(Vec3::ZERO, true);
            }
        }
    }

    /// A floor that moves ([`crate::swell`]) at these heights now (its
    /// points', x fastest), at time `t`, `dt` on from last time: a height
    /// field, put in, or put to them; whatever lies low enough to be on it
    /// woken (asleep, it'd stay where it was as the floor moved away under
    /// it, or up through it); and whatever touched it carried up as it
    /// rises (going up at least as fast as the floor under it), rather than
    /// sunk into it and then flung out. None: it goes.
    pub fn put_floor(&mut self, floor: Option<(&crate::procedural::Floor, &[f32])>, (t, dt): (f32, f32)) {
        self.fixed = self.fixed.wrapping_add(1);
        let Some((floor, heights)) = floor else {
            if let Some(old) = self.floor.take() {
                self.world.remove_collider(old);
            }
            return;
        };
        let (nx, nz) = floor.size;
        if heights.len() != nx * nz || nx < 2 || nz < 2 {
            return;
        }
        // (A height field's rows go along z, its columns along x, a column
        // after another.)
        let mut data = vec![0.0; nx * nz];
        for j in 0..nz {
            for i in 0..nx {
                data[j + i * nz] = heights[j * nx + i];
            }
        }
        let extent = Vec3::new((nx - 1) as f32 * floor.cell, 1.0, (nz - 1) as f32 * floor.cell);
        let shape = rapier3d::prelude::SharedShape::heightfield(rapier3d::parry::utils::Array2::new(nz, nx, data), extent);
        match self.floor.and_then(|h| self.world.colliders.get_mut(h)) {
            Some(c) => c.set_shape(shape),
            None => {
                let middle = floor.origin + Vec2::new(extent.x, extent.z) * 0.5;
                let c = ColliderBuilder::new(shape)
                    .translation(Vec3::new(middle.x, 0.0, middle.y))
                    .friction(0.7)
                    .collision_groups(groups(WORLD, PROPS | VEHICLES | LIMBS))
                    .build();
                self.floor = Some(self.world.insert_collider(c, None));
            }
        }
        let top = floor.reach() + 4.0;
        let low: Vec<RigidBodyHandle> =
            self.world.bodies.iter().filter(|(_, b)| b.is_dynamic() && b.is_sleeping() && b.translation().y < top).map(|(h, _)| h).collect();
        for h in low {
            if let Some(b) = self.world.bodies.get_mut(h) {
                b.wake_up(true);
            }
        }
        // (Those touching it as of the last step.)
        let Some(handle) = self.floor else { return };
        if dt <= 0.0 {
            return;
        }
        let on: Vec<RigidBodyHandle> = self
            .world
            .narrow_phase
            .contact_pairs_with(handle)
            .filter(|pair| pair.has_any_active_contact())
            .filter_map(|pair| {
                let other = if pair.collider1 == handle { pair.collider2 } else { pair.collider1 };
                self.world.colliders.get(other)?.parent()
            })
            .collect();
        for h in on {
            let Some(b) = self.world.bodies.get_mut(h) else { continue };
            if !b.is_dynamic() {
                continue;
            }
            let p = b.translation();
            let under = Vec2::new(p.x, p.z);
            let rising = (floor.height(under, t) - floor.height(under, t - dt)) / dt;
            let v = b.linvel();
            if rising > v.y {
                b.set_linvel(Vec3::new(v.x, rising, v.z), true);
            }
        }
    }

    /// The world's panes of glass (those there were go): each a thin box,
    /// solid to props and vehicles as the world is.
    pub fn put_panes(&mut self, panes: &[crate::procedural::Pane]) {
        self.fixed = self.fixed.wrapping_add(1);
        for old in std::mem::take(&mut self.panes).into_iter().flatten() {
            self.world.remove_collider(old);
        }
        for p in panes {
            let (along, up) = (p.along.normalize_or(Vec3::X), p.up.normalize_or(Vec3::Y));
            let rot = Quat::from_mat3(&bevy::math::Mat3::from_cols(along, up, along.cross(up)));
            let half = Vec3::new(p.along.length(), p.up.length(), 0.01);
            let c = ColliderBuilder::cuboid(half.x, half.y, half.z)
                .position(Pose::from_parts(p.centre, rot))
                .friction(0.5)
                .collision_groups(groups(WORLD, PROPS | VEHICLES | LIMBS))
                .build();
            self.panes.push(Some(self.world.insert_collider(c, None)));
        }
    }

    /// The panes put into the world since ([`CollisionWorld::add_panes`]:
    /// those of `panes` after the ones there are boxes for), solid too.
    pub fn more_panes(&mut self, panes: &[crate::procedural::Pane]) {
        // (Asked every frame: with none new, nothing fixed has changed.)
        if panes.len() > self.panes.len() {
            self.fixed = self.fixed.wrapping_add(1);
        }
        for p in panes.iter().skip(self.panes.len()) {
            let (along, up) = (p.along.normalize_or(Vec3::X), p.up.normalize_or(Vec3::Y));
            let rot = Quat::from_mat3(&bevy::math::Mat3::from_cols(along, up, along.cross(up)));
            let half = Vec3::new(p.along.length(), p.up.length(), 0.01);
            let c = ColliderBuilder::cuboid(half.x, half.y, half.z)
                .position(Pose::from_parts(p.centre, rot))
                .friction(0.5)
                .collision_groups(groups(WORLD, PROPS | VEHICLES | LIMBS))
                .build();
            self.panes.push(Some(self.world.insert_collider(c, None)));
        }
    }

    /// Pane `k` of the world's glass is broken: its box goes.
    pub fn break_pane(&mut self, k: u32) {
        self.fixed = self.fixed.wrapping_add(1);
        if let Some(c) = self.panes.get_mut(k as usize).and_then(Option::take) {
            self.world.remove_collider(c);
        }
    }

    /// A prop: `shape` made of `stuff`, at `pos` turned `rot`.
    #[cfg(test)]
    pub fn add(&mut self, shape: Shape, stuff: Stuff, pos: Vec3, rot: Quat) -> RigidBodyHandle {
        self.add_built(shape, stuff, pos, rot, false)
    }

    /// [`Physics::add`], for a piece of something built: if `standing`, it
    /// stands still where it's put, asleep (until something touches it)
    /// once what it stands on is in ([`Physics::settle`]).
    pub fn add_built(&mut self, shape: Shape, stuff: Stuff, pos: Vec3, rot: Quat, standing: bool) -> RigidBodyHandle {
        self.add_as_heavy(shape, stuff, 1.0, pos, rot, standing)
    }

    /// [`Physics::add_built`], but only `share` as heavy as a solid one of
    /// its stuff: a hollow thing, a panel of a vehicle's wreck.
    pub fn add_light(&mut self, shape: Shape, stuff: Stuff, share: f32, pos: Vec3, rot: Quat) -> RigidBodyHandle {
        self.add_as_heavy(shape, stuff, share, pos, rot, false)
    }

    fn add_as_heavy(&mut self, shape: Shape, stuff: Stuff, share: f32, pos: Vec3, rot: Quat, standing: bool) -> RigidBodyHandle {
        let mut body = RigidBodyBuilder::dynamic().pose(Pose::from_parts(pos, rot)).user_data(PROP).build();
        self.settings.tune(&mut body);
        let collider = collider(shape)
            .density(stuff.density() * share)
            .friction(stuff.friction())
            .restitution(stuff.bounce())
            .collision_groups(groups(PROPS, PROPS | WORLD | CHARACTERS | VEHICLES | LIMBS));
        let body = self.world.insert(body, collider).0;
        if standing {
            self.standing.push(body);
        }
        body
    }

    /// What's been built to stand still put to sleep where it stands, once
    /// what it stands on is in: asleep, it costs nearly nothing until
    /// something touches it. (Made asleep, it would wake at once, as Rapier
    /// wakes whatever starts touching something; put to sleep before its
    /// first step, it would sink through what it stands on; after only
    /// one, what's on a slope would wake again as its contacts took hold.
    /// So it takes two steps first, coming down a few millimetres, or a few
    /// centimetres down a slope. Nothing's moving yet, so it can be put to
    /// sleep straight off, unlike [`Physics::hush`]: and it must be, as
    /// what hangs on joints is never still enough for Rapier to.)
    pub fn settle(&mut self) {
        if self.standing.is_empty() {
            return;
        }
        self.world.integration_parameters.dt = STEP;
        for _ in 0..2 {
            self.advance();
        }
        for h in std::mem::take(&mut self.standing) {
            if let Some(b) = self.world.bodies.get_mut(h).filter(|_| self.settings.sleep) {
                b.sleep();
            }
        }
    }

    /// Something that moves as it will and pushes props out of its way: a
    /// character's capsule (from `pos - half·Y` to `pos + half·Y`, `radius`
    /// thick) or cylinder (as tall and thick).
    pub fn add_mover(&mut self, parts: Mover) -> RigidBodyHandle {
        let body = self.world.insert_body(RigidBodyBuilder::kinematic_position_based());
        let Mover::Character { half, radius, cylinder } = parts;
        let r = (radius - SKIN).max(0.05);
        let shape = match (half > 0.0, cylinder) {
            (true, true) => ColliderBuilder::cylinder(half + r, r),
            (true, false) => ColliderBuilder::capsule_y(half, r),
            _ => ColliderBuilder::ball(r),
        };
        let shape = shape.collision_groups(groups(CHARACTERS, PROPS)).active_hooks(ActiveHooks::MODIFY_SOLVER_CONTACTS);
        self.world.insert_collider(shape, Some(body));
        body
    }

    /// A warp's end ([`crate::warps`]), `half` its size each way, at `pos`
    /// turned `rot`, marked as the warp `id`'s (its entity's bits: see
    /// [`warp_of`]). With no frame (`bars` none) it has nothing to meet
    /// anything with (but some weight, and none of it pulled down, for
    /// being carried); with one, four steel bars that thick round it
    /// ([`crate::procedural::warp::bars`]), met as props are met. Fixed
    /// where it is (as [`Physics::freeze`] fixes a prop), unless it's
    /// framed and `falls`: then it's simulated as a prop is.
    pub fn add_warp(&mut self, pos: Vec3, rot: Quat, half: Vec2, bars: Option<f32>, falls: bool, id: u64) -> RigidBodyHandle {
        let falls = falls && bars.is_some();
        let builder = if falls { RigidBodyBuilder::dynamic() } else { RigidBodyBuilder::fixed() };
        let mut body = builder.pose(Pose::from_parts(pos, rot)).user_data(WARP | (id as u128) << 64).build();
        if falls {
            self.settings.tune(&mut body);
        }
        let Some(thick) = bars else {
            let heft = MassProperties::new(Vec3::ZERO, 20.0, Vec3::splat(5.0));
            body.set_additional_mass_properties(heft, false);
            body.set_gravity_scale(0.0, false);
            return self.world.insert_body(body);
        };
        let body = self.world.insert_body(body);
        for bar in warp_bars(half, thick) {
            self.world.insert_collider(bar, Some(body));
        }
        body
    }

    /// A warp's end made over as its pair now says, in the body it has and
    /// where it is: its frame's bars put on, taken off or made another
    /// size (`half`, `bars`: as for [`Physics::add_warp`]), and made to fall
    /// or to stay put. Whatever's joined to it keeps hold of it, as does
    /// whoever's carrying it: a new body would be let go of by both.
    pub fn alter_warp(&mut self, body: RigidBodyHandle, half: Vec2, bars: Option<f32>, falls: bool) {
        self.fixed = self.fixed.wrapping_add(1);
        let falls = falls && bars.is_some();
        let Some(old) = self.world.bodies.get(body).map(|b| b.colliders().to_vec()) else { return };
        for c in old {
            self.world.remove_collider(c);
        }
        if let Some(thick) = bars {
            for bar in warp_bars(half, thick) {
                self.world.insert_collider(bar, Some(body));
            }
        }
        // (Its new bars have no hook for another warp's hole yet: looked at
        // afresh before the next step.)
        self.holed.retain(|h| *h != body);
        self.diving.retain(|h| *h != body);
        let Some(b) = self.world.bodies.get_mut(body) else { return };
        // (With no frame there's nothing to weigh: it's given a weight of
        // its own, and doesn't fall when it's let go of.)
        let heft = if bars.is_some() { MassProperties::new(Vec3::ZERO, 0.0, Vec3::ZERO) } else { MassProperties::new(Vec3::ZERO, 20.0, Vec3::splat(5.0)) };
        b.set_additional_mass_properties(heft, true);
        b.set_gravity_scale(if bars.is_some() { 1.0 } else { 0.0 }, true);
        b.set_body_type(if falls { RigidBodyType::Dynamic } else { RigidBodyType::Fixed }, true);
        if falls {
            self.settings.tune(b);
        } else {
            b.set_linvel(Vec3::ZERO, false);
            b.set_angvel(Vec3::ZERO, false);
        }
    }

    /// Whether `body` is a warp's end's.
    #[allow(dead_code)]
    pub fn is_warp(&self, body: RigidBodyHandle) -> bool {
        self.world.bodies.get(body).is_some_and(|b| warp_of(b).is_some())
    }

    /// A character's stand-in, for joints to hold ([`crate::props`] moves it
    /// as the character moves itself, and the character as the joints move
    /// it): a body with nothing to meet anything with, `mass` heavy, that
    /// neither falls nor turns of itself (the character's own moves see to
    /// that); at `pos`, turned `rot`.
    pub fn add_stand_in(&mut self, pos: Vec3, rot: Quat, mass: f32) -> RigidBodyHandle {
        let body = RigidBodyBuilder::dynamic()
            .pose(Pose::from_parts(pos, rot))
            .gravity_scale(0.0)
            .can_sleep(false)
            .lock_rotations()
            .user_data(STAND_IN)
            .additional_mass_properties(MassProperties::new(Vec3::ZERO, mass, Vec3::splat(mass * 0.1)));
        self.world.insert_body(body)
    }

    /// A copy of `joint` with each of its two bodies that `swap` names
    /// swapped for the one it gives, along with where the body swapped out
    /// sits as that one sees it (so the copy's end is where the joint's
    /// was): a creature's stand-in swapped for its ragdoll's root while it
    /// lies limp. The joint itself holds nothing meanwhile (till
    /// [`Physics::unswap_joint`]). The copy (none: there's nothing to swap,
    /// or the joint's gone).
    ///
    /// (Not the stand-in held to the root by a joint of its own: a joint
    /// between the stand-in and something heavy going off, a car say, all
    /// but lets go of it, Rapier solving joints a little at a time and the
    /// stand-in, light or heavy, being one more to go through. Nor is a
    /// multibody's joint to the root, solved all at once, any better.)
    pub fn swap_joint(&mut self, joint: ImpulseJointHandle, swap: impl Fn(RigidBodyHandle) -> Option<(RigidBodyHandle, Pose)>) -> Option<ImpulseJointHandle> {
        let j = self.world.impulse_joints.get(joint)?;
        let (s1, s2) = (swap(j.body1()), swap(j.body2()));
        let (a, b) = (s1.map_or(j.body1(), |s| s.0), s2.map_or(j.body2(), |s| s.0));
        if (s1.is_none() && s2.is_none()) || a == b {
            return None;
        }
        let mut data = j.data;
        if let Some((_, seen)) = s1 {
            data.local_frame1 = seen * data.local_frame1;
        }
        if let Some((_, seen)) = s2 {
            data.local_frame2 = seen * data.local_frame2;
        }
        data.set_enabled(true);
        self.world.impulse_joints.get_mut(joint, false)?.data.set_enabled(false);
        Some(self.world.impulse_joints.insert(a, b, data, true))
    }

    /// `joint` holding what it held again, its `copy` gone (see
    /// [`Physics::swap_joint`]).
    pub fn unswap_joint(&mut self, joint: ImpulseJointHandle, copy: ImpulseJointHandle) {
        self.world.impulse_joints.remove(copy, true);
        if let Some(j) = self.world.impulse_joints.get_mut(joint, true) {
            j.data.set_enabled(true);
        }
    }

    /// A vehicle: solid as `boxes` (middle, half size, turn, in its own frame),
    /// and the helicopter's rotor too, a thin disc (its middle, how far it
    /// reaches); `mass` heavy, its weight centred on `com`, as hard to turn
    /// about its own axes as `inertia`; at `pos`, turned `rot`.
    #[allow(clippy::too_many_arguments)]
    pub fn add_vehicle(
        &mut self,
        boxes: &[(Vec3, Vec3, Quat)],
        disc: Option<(Vec3, f32)>,
        mass: f32,
        com: Vec3,
        inertia: Vec3,
        pos: Vec3,
        rot: Quat,
    ) -> RigidBodyHandle {
        let body = RigidBodyBuilder::dynamic()
            .pose(Pose::from_parts(pos, rot))
            .ccd_enabled(true)
            .additional_mass_properties(MassProperties::new(com, mass, inertia));
        let body = self.world.insert_body(body);
        let mut parts: Vec<ColliderBuilder> = boxes.iter().map(|&(c, h, q)| ColliderBuilder::cuboid(h.x, h.y, h.z).position(Pose::from_parts(c, q))).collect();
        if let Some((c, r)) = disc {
            parts.push(ColliderBuilder::cylinder(0.04, r).translation(c));
        }
        for c in parts {
            // (Its weight is as given, not from what it's made of.)
            let c = c.density(0.0).friction(0.35).restitution(0.1).collision_groups(groups(VEHICLES, PROPS | WORLD | VEHICLES | LIMBS));
            self.world.insert_collider(c, Some(body));
        }
        body
    }

    /// The first thing a ray from `from` along `dir` (of unit length) meets
    /// within `reach` that a vehicle would (the world, props, vehicles), but
    /// `skip` itself: how far along, the way out of its surface, and its
    /// body if it moves.
    /// (Nothing in an open warp's hole, as `skip` sees it: the ray ends at
    /// the warp, as one in the collision world does, so a wheel or a foot
    /// over a warp on the floor finds no floor there.)
    pub fn cast(&self, from: Vec3, dir: Vec3, reach: f32, skip: RigidBodyHandle) -> Option<(f32, Vec3, Option<RigidBodyHandle>)> {
        let real = |_, c: &Collider| c.user_data != GHOST;
        let filter = QueryFilter::default().exclude_rigid_body(skip).groups(groups(VEHICLES, PROPS | WORLD | VEHICLES)).predicate(&real);
        let (collider, hit) = self.world.cast_ray_and_get_normal(&Ray::new(from, dir), reach, true, filter)?;
        if !self.warps.is_empty() {
            let at = from + dir * hit.time_of_impact;
            let hole = match self.world.bodies.get(skip) {
                Some(b) => in_hole(&self.warps, &self.unholed, (skip, b), from, at, |_| true),
                None => self.warps.beyond(from, at),
            };
            if hole {
                return None;
            }
        }
        let body = self.world.colliders.get(collider).and_then(|c| c.parent());
        let moves = body.filter(|b| self.world.bodies.get(*b).is_some_and(|b| b.is_dynamic()));
        let normal = if hit.normal.dot(dir) > 0.0 { -hit.normal } else { hit.normal };
        Some((hit.time_of_impact, normal, moves))
    }

    /// `body` made to bounce off whatever it meets by `bounce` (0: not
    /// at all; 1: as fast as it came), whatever that's made of.
    pub fn set_bounce(&mut self, body: RigidBodyHandle, bounce: f32) {
        let Some(b) = self.world.bodies.get(body) else { return };
        for c in b.colliders().to_vec() {
            if let Some(c) = self.world.colliders.get_mut(c) {
                c.set_restitution(bounce.clamp(0.0, 1.0));
                c.set_restitution_combine_rule(rapier3d::prelude::CoefficientCombineRule::Max);
            }
        }
    }

    /// How fast the point `p` of `body` is going.
    pub fn velocity_at(&self, body: RigidBodyHandle, p: Vec3) -> Vec3 {
        self.world.bodies.get(body).map_or(Vec3::ZERO, |b| b.velocity_at_point(p))
    }

    /// How heavy `body` is (kg): as heavy as the world if nothing moves it
    /// (fixed, or moving as it's told).
    pub fn mass_of(&self, body: RigidBodyHandle) -> f32 {
        self.world.bodies.get(body).filter(|b| b.is_dynamic()).map_or(f32::INFINITY, |b| b.mass())
    }

    /// The other bodies `body` touches as of the last step (not the world's
    /// surfaces, which aren't bodies): each one, which way it's touched (out
    /// of `body`, towards it) and where (the deepest point of their touch).
    pub fn touching(&self, body: RigidBodyHandle) -> Vec<(RigidBodyHandle, Vec3, Vec3)> {
        let Some(b) = self.world.bodies.get(body) else { return Vec::new() };
        let mut touched = Vec::new();
        for &mine in b.colliders() {
            for pair in self.world.narrow_phase.contact_pairs_with(mine).filter(|p| p.has_any_active_contact()) {
                let first = pair.collider1 == mine;
                let other = if first { pair.collider2 } else { pair.collider1 };
                let Some(them) = self.world.colliders.get(other).and_then(|c| c.parent()).filter(|h| *h != body) else { continue };
                let Some((manifold, contact)) = pair.find_deepest_contact() else { continue };
                let Some(one) = self.world.colliders.get(pair.collider1) else { continue };
                let at = one.position().transform_point(contact.local_p1);
                let out = if first { manifold.data.normal } else { -manifold.data.normal };
                touched.push((them, out, at));
            }
        }
        touched
    }

    /// Puts a body straight at `pos` turned `rot`, going at `vel` and
    /// turning at `ang`.
    pub fn set_motion(&mut self, body: RigidBodyHandle, pos: Vec3, rot: Quat, vel: Vec3, ang: Vec3) {
        if self.world.bodies.get(body).is_some_and(|b| b.is_fixed()) {
            self.fixed = self.fixed.wrapping_add(1);
        }
        if let Some(b) = self.world.bodies.get_mut(body) {
            b.set_position(Pose::from_parts(pos, rot), true);
            b.set_linvel(vel, true);
            b.set_angvel(ang, true);
        }
    }

    /// Where a mover is going this step.
    pub fn move_to(&mut self, body: RigidBodyHandle, pos: Vec3, rot: Quat) {
        if let Some(b) = self.world.bodies.get_mut(body) {
            b.set_next_kinematic_position(Pose::from_parts(pos, rot));
        }
    }

    /// A mover put straight where it is (just made, or jumped there).
    pub fn place(&mut self, body: RigidBodyHandle, pos: Vec3, rot: Quat) {
        if let Some(b) = self.world.bodies.get_mut(body) {
            b.set_position(Pose::from_parts(pos, rot), false);
            b.set_next_kinematic_position(Pose::from_parts(pos, rot));
        }
    }

    /// A part of a ragdoll: a box `half` across each way (no thinner than
    /// 4 cm), `mass` heavy, its middle at `pos` turned `rot`, going at
    /// `vel`; swept, so thin ones don't pass through walls.
    pub fn add_limb(&mut self, pos: Vec3, rot: Quat, half: Vec3, mass: f32, vel: Vec3) -> RigidBodyHandle {
        self.add_limb_as(pos, rot, half, false, mass, vel)
    }

    /// [`Physics::add_limb`], round (`ball`: a ball as big as the box's
    /// biggest half, slowed rolling so it comes to rest) or not.
    pub fn add_limb_as(&mut self, pos: Vec3, rot: Quat, half: Vec3, ball: bool, mass: f32, vel: Vec3) -> RigidBodyHandle {
        let body = RigidBodyBuilder::dynamic()
            .pose(Pose::from_parts(pos, rot))
            .linvel(vel)
            .linear_damping(0.1)
            .angular_damping(if ball { 4.0 } else { 0.8 })
            .ccd_enabled(true)
            .build();
        let half = half.max(Vec3::splat(0.02));
        let shape = if ball { ColliderBuilder::ball(half.max_element()) } else { ColliderBuilder::cuboid(half.x, half.y, half.z) };
        let collider = shape
            .mass(mass.max(0.05))
            .friction(0.8)
            .restitution(0.05)
            .collision_groups(groups(LIMBS, PROPS | WORLD | VEHICLES));
        self.world.insert(body, collider).0
    }

    /// How far across each way `body`'s box is, from its middle (its first
    /// collider's, if that's a box).
    pub fn half(&self, body: RigidBodyHandle) -> Option<Vec3> {
        let c = *self.world.bodies.get(body)?.colliders().first()?;
        self.world.colliders.get(c)?.shape().as_cuboid().map(|c| c.half_extents)
    }

    /// Hangs ragdoll part `b` from `a` by a ball joint at `at` (in the
    /// world): free to turn as they are now, up to `swing` (radians) about
    /// each axis either way, and never touching each other.
    pub fn hang(&mut self, a: RigidBodyHandle, b: RigidBodyHandle, at: Vec3, swing: f32) -> Option<ImpulseJointHandle> {
        let (pa, pb) = (*self.world.bodies.get(a)?.position(), *self.world.bodies.get(b)?.position());
        // Frames that meet now, so as posed is where it rests.
        let frame = Pose::from_translation(at);
        let mut joint = GenericJointBuilder::new(JointAxesMask::LOCKED_SPHERICAL_AXES)
            .local_frame1(pa.inv_mul(&frame))
            .local_frame2(pb.inv_mul(&frame))
            .contacts_enabled(false);
        for axis in [JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ] {
            joint = joint.limits(axis, [-swing, swing]);
        }
        Some(self.world.impulse_joints.insert(a, b, joint.build(), true))
    }

    /// Hangs ragdoll part `b` from `a` by a hinge at `at` (in the world):
    /// it turns about the x axis of each one's `frames` (rotations in its
    /// own frame), the angle between them kept within `limits` (radians);
    /// the two never touch.
    pub fn hinge(&mut self, a: RigidBodyHandle, b: RigidBodyHandle, at: Vec3, frames: (Quat, Quat), limits: (f32, f32)) -> Option<ImpulseJointHandle> {
        let (pa, pb) = (*self.world.bodies.get(a)?.position(), *self.world.bodies.get(b)?.position());
        let (la, lb) = (pa.inverse_transform_point(at), pb.inverse_transform_point(at));
        let joint = GenericJointBuilder::new(JointAxesMask::LOCKED_REVOLUTE_AXES)
            .local_frame1(Pose::from_parts(la, frames.0))
            .local_frame2(Pose::from_parts(lb, frames.1))
            .contacts_enabled(false)
            .limits(JointAxis::AngX, [limits.0, limits.1]);
        Some(self.world.impulse_joints.insert(a, b, joint.build(), true))
    }

    /// The angle a hinge has turned to (radians, as its limits count).
    #[cfg(test)]
    pub fn hinge_angle(&self, joint: ImpulseJointHandle) -> Option<f32> {
        let j = self.world.impulse_joints.get(joint)?;
        let (a, b) = (self.world.bodies.get(j.body1())?, self.world.bodies.get(j.body2())?);
        let f1 = a.position().rotation * j.data.local_frame1.rotation;
        let f2 = b.position().rotation * j.data.local_frame2.rotation;
        let (axis, angle) = (f1.inverse() * f2).to_axis_angle();
        Some(if axis.x < 0.0 { -angle } else { angle })
    }

    /// Slows a body to no faster than `most` (m/s), so a light, thin part
    /// flung hard can't tunnel or fly off.
    pub fn cap_speed(&mut self, body: RigidBodyHandle, most: f32) {
        let fast = self.world.bodies.get(body).is_some_and(|b| b.linvel().length() > most);
        if fast
            && let Some(b) = self.world.bodies.get_mut(body)
        {
            let v = b.linvel();
            b.set_linvel(v.clamp_length_max(most), true);
        }
    }

    /// Takes a body out (with its colliders and joints).
    pub fn remove(&mut self, body: RigidBodyHandle) {
        self.fixed = self.fixed.wrapping_add(1);
        self.world.remove_body_with_colliders(body, true);
    }

    /// Wakes whatever's within `reach` of `at` (something it rested on, or
    /// against, may have gone).
    pub fn wake_near(&mut self, at: Vec3, reach: f32) {
        for (_, b) in self.world.bodies.iter_mut() {
            if b.is_dynamic() && b.translation().distance(at) < reach {
                b.wake_up(true);
            }
        }
    }

    /// Lets a mover's colliders meet props, or not (a character noclipping,
    /// sitting in a vehicle).
    pub fn set_solid(&mut self, body: RigidBodyHandle, solid: bool) {
        let Some(b) = self.world.bodies.get(body) else { return };
        let colliders: Vec<ColliderHandle> = b.colliders().to_vec();
        for c in colliders {
            // (Looked at first: Rapier takes one borrowed mutably as changed,
            // and a changed one that's off as taken out, which has it go over
            // the whole world in the next step: a city's every pane.)
            if self.world.colliders.get(c).is_some_and(|c| c.is_enabled() != solid)
                && let Some(c) = self.world.colliders.get_mut(c)
            {
                c.set_enabled(solid);
            }
        }
    }

    /// A frame's worth of simulation, in steps no longer than [`STEP`].
    #[cfg(test)]
    pub fn step(&mut self, dt: f32) {
        self.step_with(dt, |_, _| {});
    }

    /// [`Physics::step`], with `before` doing what it will before each of
    /// the steps (given how long it is).
    ///
    /// With warps about ([`Physics::set_warps`]), whatever moves goes
    /// through them after the steps: each lot of bodies joined together
    /// (each body, if it's joined to nothing), once its middle (of its
    /// weight, all told) has gone through an open end, put where the
    /// passage has it on the other side, all of it at once, going on as it
    /// went in ([`Physics::warped`]). A lot that's held where it is by a
    /// joint (to the world, to something fixed, to a creature's stand-in)
    /// never goes through, and nothing's a hole for it.
    pub fn step_with(&mut self, dt: f32, mut before: impl FnMut(&mut Physics, f32)) {
        if dt <= 0.0 {
            return;
        }
        let started = bevy::platform::time::Instant::now();
        let mut took = Timings::default();
        self.pulling = 0.0;
        self.warped.clear();
        let crowd = if self.warps.is_empty() {
            self.unhole();
            None
        } else {
            Some(self.gather(dt))
        };
        let n = (dt / STEP).ceil().clamp(1.0, 4.0);
        self.world.integration_parameters.dt = dt / n;
        for _ in 0..n as usize {
            before(self, dt / n);
            self.hushed();
            self.advance();
            took.add(&self.world.physics_pipeline.counters);
        }
        if let Some(crowd) = crowd {
            self.through(crowd);
        }
        self.no_faster();
        self.stepped = self.fixed;
        took.total = started.elapsed().as_secs_f32() * 1000.0;
        self.last = took;
    }

    /// Whatever's awake and going faster than [`FASTEST`] slowed to that,
    /// going the same way. (What's slower isn't touched.)
    fn no_faster(&mut self) {
        let fast = |b: &RigidBody| b.is_dynamic() && b.linvel().length_squared() > FASTEST * FASTEST;
        let bodies = &self.world.bodies;
        let many: Vec<RigidBodyHandle> = self.world.islands.active_bodies().filter(|h| bodies.get(*h).is_some_and(fast)).collect();
        for h in many {
            if let Some(b) = self.world.bodies.get_mut(h) {
                let v = b.linvel();
                b.set_linvel(v * (FASTEST / v.length()), true);
            }
        }
    }

    /// One of Rapier's steps, as long as its parameters say, with every
    /// body awake pulled by the field meanwhile.
    fn advance(&mut self) {
        self.pull();
        let Physics { world, warps, unholed, diving, ghosts, .. } = self;
        world.step_with_events(&Hooks { warps, unholed, diving, ghosts }, &());
        self.unpull();
    }

    /// No warps: no body has the hook for their holes on, and nothing's
    /// held from them.
    fn unhole(&mut self) {
        for h in std::mem::take(&mut self.holed) {
            self.hook_holes(h, ActiveHooks::MODIFY_SOLVER_CONTACTS, false);
        }
        for h in std::mem::take(&mut self.diving) {
            self.hook_holes(h, ActiveHooks::FILTER_CONTACT_PAIRS, false);
        }
        self.unholed.clear();
        self.over.clear();
        for g in std::mem::take(&mut self.ghosts) {
            if let Some(c) = g.mesh {
                self.world.remove_collider(c);
            }
        }
    }

    /// The hook `hook` for the warps' holes on `body`'s colliders, or off.
    /// (Looked at first: Rapier takes a collider borrowed mutably as
    /// changed.)
    fn hook_holes(&mut self, body: RigidBodyHandle, hook: ActiveHooks, on: bool) {
        let Some(b) = self.world.bodies.get(body) else { return };
        for c in b.colliders().to_vec() {
            let Some(had) = self.world.colliders.get(c).map(|c| c.active_hooks()) else { continue };
            let want = if on { had | hook } else { had - hook };
            if want != had
                && let Some(c) = self.world.colliders.get_mut(c)
            {
                c.set_active_hooks(want);
            }
        }
    }

    /// Before a frame's steps, with warps about: each body that moves (but
    /// a stand-in), where its middle is and how heavy it is; which are
    /// joined together, and which of those lots are held where they are;
    /// what's held, and what's gone over an end held, kept from the holes
    /// ([`Physics::unholed`]); and the hook for the holes on what's near an
    /// open end (going as it is, as far as it might go in the steps), off
    /// what's left them.
    fn gather(&mut self, dt: f32) -> Crowd {
        self.find_ends();
        let mut crowd = Crowd::default();
        let mut index = Vec::new();
        for (h, b) in self.world.bodies.iter().filter(|(_, b)| b.is_dynamic() && b.user_data != STAND_IN) {
            let k = h.into_raw_parts().0 as usize;
            if index.len() <= k {
                index.resize(k + 1, u32::MAX);
            }
            index[k] = crowd.bodies.len() as u32;
            crowd.bodies.push((h, b.center_of_mass(), b.mass().max(1e-3)));
        }
        // Joined together: one lot (by the first of it found), held if any
        // joint of it holds it to what doesn't move of itself.
        let mut lot: Vec<u32> = (0..crowd.bodies.len() as u32).collect();
        let mut held = vec![false; crowd.bodies.len()];
        fn root(lot: &mut [u32], mut k: u32) -> u32 {
            while lot[k as usize] != k {
                lot[k as usize] = lot[lot[k as usize] as usize];
                k = lot[k as usize];
            }
            k
        }
        let of = |h: RigidBodyHandle| index.get(h.into_raw_parts().0 as usize).copied().filter(|k| *k != u32::MAX && crowd.bodies[*k as usize].0 == h);
        for (_, j) in self.world.impulse_joints.iter().filter(|(_, j)| j.data.is_enabled()) {
            match (of(j.body1()), of(j.body2())) {
                (Some(a), Some(b)) => {
                    let (a, b) = (root(&mut lot, a), root(&mut lot, b));
                    if a != b {
                        lot[b as usize] = a;
                        held[a as usize] |= held[b as usize];
                    }
                }
                (Some(a), None) | (None, Some(a)) => {
                    let a = root(&mut lot, a);
                    held[a as usize] = true;
                }
                (None, None) => {}
            }
        }
        crowd.lots = (0..crowd.bodies.len() as u32).map(|k| root(&mut lot, k)).collect();
        crowd.held = crowd.lots.iter().map(|r| held[*r as usize]).collect();
        // Kept from the holes: what's held; what's gone over an end held,
        // that end.
        self.unholed.clear();
        self.unholed.extend(crowd.bodies.iter().zip(&crowd.held).filter(|(_, held)| **held).map(|((h, ..), _)| (*h, None)));
        self.unholed.extend(self.over.iter().map(|(h, id, _)| (*h, Some(*id))));
        self.unholed.sort_unstable_by_key(|(h, id)| (h.into_raw_parts(), *id));
        // Near an open end: its contacts looked at for what's in the hole.
        let gates: Vec<(Gate, Quat)> = (0..self.warps.gates().len() as u32).filter(|i| self.warps.open(*i)).map(|i| (self.warps.gates()[i as usize], self.warps.gates()[i as usize].rot.inverse())).collect();
        let (mut near, mut dive) = (Vec::new(), Vec::new());
        for &(h, middle, _) in &crowd.bodies {
            let Some(b) = self.world.bodies.get(h) else { continue };
            // (Roughly first, by how far it is from each end's middle.)
            let going = b.linvel().length() * dt * 2.0 + 0.1;
            if gates.iter().all(|(g, _)| middle.distance(g.pos) > g.half.length() + going + 25.0) {
                continue;
            }
            let mut reach = 0.0f32;
            for c in b.colliders().iter().filter_map(|c| self.world.colliders.get(*c)) {
                let about = c.compute_aabb();
                reach = reach.max((about.center() - middle).length() + about.half_extents().length());
            }
            let by = |(g, unturn): &(Gate, Quat)| {
                let l = *unturn * (middle - g.pos);
                Vec3::new((l.x.abs() - g.half.x).max(0.0), (l.y.abs() - g.half.y).max(0.0), l.z).length()
            };
            if !gates.iter().any(|end| by(end) < reach + going) {
                continue;
            }
            near.push(h);
            // Going fast (as Rapier has it: in a step, further than half
            // as thick as it is, nearly) and steeply into the hole of one
            // that lies face up or down (on a floor, what's behind it is
            // what it'd stand on: one on a wall, what it slides along
            // beside it isn't), as far as it reaches on its way.
            let v = b.linvel();
            let thin = b.colliders().iter().filter_map(|c| self.world.colliders.get(*c)).map(|c| c.shape().compute_local_aabb().half_extents().min_element()).fold(f32::MAX, f32::min);
            let (warps, field) = (&self.warps, &self.field);
            let lying = |g: u32| warps.gate(g).is_some_and(|g| g.normal().dot(field.up(g.pos)).abs() > 0.7 && g.normal().dot(v.normalize_or_zero()).abs() > 0.7);
            if v.length() * dt * 2.0 > thin && in_hole(warps, &self.unholed, (h, b), middle, middle + v * (dt * 2.0) + v.normalize_or_zero() * reach, lying) {
                dive.push(h);
            }
        }
        let (holed, diving) = (std::mem::take(&mut self.holed), std::mem::take(&mut self.diving));
        for (now, was, hook) in [(&near, holed, ActiveHooks::MODIFY_SOLVER_CONTACTS), (&dive, diving, ActiveHooks::FILTER_CONTACT_PAIRS)] {
            for &h in now.iter().filter(|h| !was.contains(h)) {
                self.hook_holes(h, hook, true);
            }
            for &h in was.iter().filter(|h| !now.contains(h)) {
                self.hook_holes(h, hook, false);
            }
        }
        dive.sort_unstable_by_key(|h| h.into_raw_parts());
        (self.holed, self.diving) = (near, dive);
        self.haunt(dt);
        crowd
    }

    /// Whether neither end of end `i`'s pair is moving: what's beyond it
    /// stays where it is through it for the frame, and is met through it
    /// as a [`Ghost`]. (Through one that moves, it's met after the steps:
    /// [`Physics::stop_short`].)
    fn still(&self, i: u32) -> bool {
        let still = |g: &Gate| g.vel == Vec3::ZERO && g.spin == Vec3::ZERO && !g.moved();
        self.warps.gate(i).is_some_and(|g| still(g) && self.warps.gate(g.twin).is_some_and(still))
    }

    /// Before a frame's steps: the ghosts of what's beyond each end of a
    /// still pair that a body near it reaches through (from either side),
    /// with the bodies that may meet each, and as far out of the far end's
    /// plane as they reach (made again if they reach further than it goes,
    /// or what it was made from has changed). Those no body reaches through
    /// meet nothing meanwhile; those of ends gone are taken out.
    fn haunt(&mut self, dt: f32) {
        let mut wanted: Vec<(u32, bool, Vec<RigidBodyHandle>, f32)> = Vec::new();
        for &h in &self.holed {
            let Some(b) = self.world.bodies.get(h).filter(|b| b.is_dynamic()) else { continue };
            let key = h.into_raw_parts();
            let mine = &self.unholed[self.unholed.partition_point(|(u, _)| u.into_raw_parts() < key)..];
            let mine = &mine[..mine.partition_point(|(u, _)| *u == h)];
            if mine.iter().any(|(_, id)| id.is_none()) {
                continue;
            }
            let (middle, own) = (b.center_of_mass(), warp_of(b));
            let going = b.linvel().length() * dt * 2.0 + 0.1;
            for co in b.colliders().iter().filter_map(|c| self.world.colliders.get(*c)).filter(|c| !c.is_sensor() && c.is_enabled()) {
                let about = co.compute_aabb();
                let (centre, half) = (about.center(), about.half_extents() + Vec3::splat(going));
                for end in self.warps.reaching(middle, centre, centre, half.length()) {
                    let id = self.warps.gates()[end.gate as usize].id;
                    let own_pair = own.is_some_and(|own| self.warps.of_pair(end.gate, own));
                    if !self.still(end.gate) || own_pair || mine.iter().any(|(_, over)| *over == Some(id)) {
                        continue;
                    }
                    let front = self.warps.gates()[end.gate as usize].front(middle) > 0.0;
                    // (How far out of the far end's plane it reaches.)
                    let corner = |k: usize| centre + half * Vec3::new([-1.0, 1.0][k & 1], [-1.0, 1.0][(k >> 1) & 1], [-1.0, 1.0][k >> 2]);
                    let deep = (0..8).map(|k| end.out_of(end.map.point(corner(k)))).fold(0.0, f32::max);
                    match wanted.iter_mut().find(|w| w.0 == end.gate && w.1 == front) {
                        Some(w) => {
                            if !w.2.contains(&h) {
                                w.2.push(h);
                            }
                            w.3 = w.3.max(deep);
                        }
                        None => wanted.push((end.gate, front, vec![h], deep)),
                    }
                }
            }
        }
        // (Those of ends gone, out; the rest met by nobody, till they're
        // wanted.)
        let gone: Vec<usize> = (0..self.ghosts.len()).filter(|&k| self.warps.find(self.ghosts[k].id).is_none_or(|i| !self.warps.open(i))).collect();
        for k in gone.into_iter().rev() {
            if let Some(c) = self.ghosts.remove(k).mesh {
                self.world.remove_collider(c);
            }
        }
        for g in &mut self.ghosts {
            (g.gate, g.bodies) = (u32::MAX, Vec::new());
        }
        for (gate, front, mut bodies, deep) in wanted {
            let id = self.warps.gates()[gate as usize].id;
            let k = match self.ghosts.iter().position(|g| g.id == id && g.front == front) {
                Some(k) => k,
                None => {
                    self.ghosts.push(Ghost { id, front, gate, bodies: Vec::new(), mesh: None, made: None });
                    self.ghosts.len() - 1
                }
            };
            let (g, t) = (self.warps.gates()[gate as usize], self.warps.gates()[self.warps.gates()[gate as usize].twin as usize]);
            let fresh = |(pos, rot, depth, fixed): ([Vec3; 2], [Quat; 2], f32, u64)| pos == [g.pos, t.pos] && rot == [g.rot, t.rot] && depth >= deep && fixed == self.fixed;
            let fresh = self.ghosts[k].made.is_some_and(fresh);
            if !fresh {
                self.raise(k, gate, front, deep + 1.0);
            }
            bodies.sort_unstable_by_key(|b| b.into_raw_parts());
            (self.ghosts[k].gate, self.ghosts[k].bodies) = (gate, bodies);
        }
    }

    /// Ghost `k` made again (see [`Ghost`]), of end `gate`'s side `front`,
    /// `depth` out of the far end's plane: what's fixed there (the world's
    /// triangles, and the surfaces of whatever else is fixed or frozen, but
    /// not a warp's own frame), cut to what's straight out through the far
    /// end's opening, more than [`CUT`] out of its plane, brought back
    /// through the warp.
    fn raise(&mut self, k: usize, gate: u32, front: bool, depth: f32) {
        let warps = &self.warps;
        let (g, t) = (warps.gates()[gate as usize], warps.gates()[warps.gates()[gate as usize].twin as usize]);
        let back = warps.map(gate).inverse();
        let out = t.normal() * if front { 1.0 } else { -1.0 };
        let local = |p: Vec3| t.local(p);
        // (Where that is, in the far end's own axes.)
        let corner = |k: usize| {
            let across = Vec3::new([-t.half.x, t.half.x][k & 1], [-t.half.y, t.half.y][(k >> 1) & 1], 0.0);
            t.out(across) + out * [CUT, depth][k >> 2]
        };
        let region = rapier3d::parry::bounding_volume::Aabb::from_points((0..8).map(corner));
        let mut tris: Vec<[Vec3; 3]> = Vec::new();
        let mut keep = |tri: [Vec3; 3]| {
            let mut poly = tri.to_vec();
            clip(&mut poly, |p| out.dot(p - t.pos) - CUT);
            clip(&mut poly, |p| t.half.x - local(p).x);
            clip(&mut poly, |p| t.half.x + local(p).x);
            clip(&mut poly, |p| t.half.y - local(p).y);
            clip(&mut poly, |p| t.half.y + local(p).y);
            for k in 2..poly.len() {
                let piece = [poly[0], poly[k - 1], poly[k]];
                if (piece[1] - piece[0]).cross(piece[2] - piece[0]).length_squared() > 1e-10 {
                    tris.push(piece.map(|p| back.point(p)));
                }
            }
        };
        for (_, co) in self.world.intersect_aabb_conservative(region, QueryFilter::default()) {
            let fixed = co.parent().and_then(|b| self.world.bodies.get(b)).is_none_or(|b| !b.is_dynamic() && warp_of(b).is_none());
            if co.is_sensor() || !co.is_enabled() || !fixed || co.user_data == GHOST {
                continue;
            }
            let at = co.position();
            match co.shape().as_trimesh() {
                Some(mesh) => {
                    // (Not the lips: see [`seams`].)
                    let lips = (co.user_data != 0).then(|| co.user_data - 1);
                    for i in mesh.bvh().intersect_aabb(&region.transform_by(&at.inverse())) {
                        if lips.is_none_or(|l| (i as u128) < l) {
                            let tri = mesh.triangle(i);
                            keep([tri.a, tri.b, tri.c].map(|p| at.transform_point(p)));
                        }
                    }
                }
                None => {
                    let Some((points, faces)) = surface(co.shape()) else { continue };
                    for f in faces {
                        keep(f.map(|i| at.transform_point(points[i as usize])));
                    }
                }
            }
        }
        // (Made again next frame too, if what's fixed has changed since the
        // last steps: what's changed may not have been found.)
        let made = Some(([g.pos, t.pos], [g.rot, t.rot], depth, if self.stepped == self.fixed { self.fixed } else { u64::MAX }));
        let ghost = &mut self.ghosts[k];
        ghost.made = made;
        let Some(mut mesh) = plot_collider(&tris, tris.len()) else {
            if let Some(c) = ghost.mesh.take() {
                self.world.remove_collider(c);
            }
            return;
        };
        mesh.user_data = GHOST;
        mesh.set_active_hooks(ActiveHooks::FILTER_CONTACT_PAIRS | ActiveHooks::MODIFY_SOLVER_CONTACTS);
        match ghost.mesh.and_then(|c| self.world.colliders.get_mut(c)) {
            Some(old) => old.set_shape(mesh.shared_shape().clone()),
            None => ghost.mesh = Some(self.world.insert_collider(mesh, None)),
        }
    }

    /// Each warp's body, by its entity's bits, found again if it's not
    /// what it was (made again: [`crate::warps::alter`]).
    fn find_ends(&mut self) {
        let bodies = &self.world.bodies;
        let fresh = self.warps.gates().iter().all(|g| self.ends.iter().any(|(id, h)| *id == g.id && bodies.get(*h).and_then(warp_of) == Some(*id)));
        if !fresh {
            self.ends = bodies.iter().filter_map(|(h, b)| warp_of(b).map(|id| (id, h))).collect();
        }
    }

    /// After a frame's steps, with warps about: each lot of bodies joined
    /// together (not held) whose middle went through an open end (as it is
    /// now, having moved in the steps, if it's falling) put through it, all
    /// of it at once; what went over one held marked as having done so
    /// ([`Physics::over`]), and what's back on its side again let be.
    fn through(&mut self, crowd: Crowd) {
        let now = self.ends_now();
        self.stop_short(&crowd, &now);
        let moved = now.gates().iter().any(Gate::moved);
        let middle = |world: &PhysicsWorld, h: RigidBodyHandle| world.bodies.get(h).map(|b| b.center_of_mass());
        let gates = now.gates();
        let over = &self.over;
        // (Of a lot, through none it's gone over held, nor, a warp's frame,
        // its own pair.)
        let counts = |members: &[usize], g: u32| {
            members.iter().all(|&k| {
                let h = crowd.bodies[k].0;
                let own = self.world.bodies.get(h).and_then(warp_of);
                !own.is_some_and(|id| now.of_pair(g, id)) && !over.iter().any(|(b, id, _)| *b == h && gates.get(g as usize).is_some_and(|g| g.id == *id))
            })
        };
        let mut order: Vec<usize> = (0..crowd.bodies.len()).collect();
        order.sort_unstable_by_key(|k| crowd.lots[*k]);
        let mut gone: Vec<(Vec<usize>, Passage)> = Vec::new();
        let mut went_over = Vec::new();
        for members in order.chunk_by(|a, b| crowd.lots[*a] == crowd.lots[*b]) {
            let asleep = members.iter().all(|&k| self.world.bodies.get(crowd.bodies[k].0).is_none_or(|b| b.is_sleeping()));
            if asleep && !moved {
                continue;
            }
            if crowd.held[members[0]] {
                // Held: over the plane as if it weren't there, each body
                // on its own.
                for &k in members {
                    let (h, was, _) = crowd.bodies[k];
                    let Some(at) = middle(&self.world, h) else { continue };
                    if let Some(p) = now.pass_swept_where(was, at, |g| counts(&[k], g)) {
                        went_over.push((h, p.entrance().id, p.front));
                    }
                }
                continue;
            }
            let (mut was, mut at, mut mass) = (Vec3::ZERO, Vec3::ZERO, 0.0);
            for &k in members {
                let (h, from, m) = crowd.bodies[k];
                let Some(to) = middle(&self.world, h) else { continue };
                (was, at, mass) = (was + from * m, at + to * m, mass + m);
            }
            if mass <= 0.0 {
                continue;
            }
            let (was, at) = (was / mass, at / mass);
            if let Some(p) = now.pass_swept_where(was, at, |g| counts(members, g)) {
                gone.push((members.to_vec(), p));
            }
        }
        for (members, p) in gone {
            // (All of it as its middle goes: that a hair out of the far
            // end's plane, the rest as far from it as they were.)
            let (mut at, mut mass) = (Vec3::ZERO, 0.0);
            for &k in &members {
                let (h, _, m) = crowd.bodies[k];
                if let Some(to) = middle(&self.world, h) {
                    (at, mass) = (at + to * m, mass + m);
                }
            }
            let at = at / mass.max(1e-6);
            let shift = p.landed(at) - p.point(at);
            // Put there, well into what's fixed at the far end (come too
            // fast to be stopped short of it: see [`Physics::stop_short`]):
            // no way through for it, and it's stopped where it went in.
            if members.iter().any(|&k| self.landing_blocked(crowd.bodies[k].0, &p, shift, p.landed(at), &now)) {
                let (entrance, side) = (p.entrance(), if p.front { 1.0 } else { -1.0 });
                let out = entrance.normal() * side;
                let back = out * (CLEAR - entrance.front(at) * side).max(0.0);
                for &k in &members {
                    let Some(b) = self.world.bodies.get_mut(crowd.bodies[k].0) else { continue };
                    b.set_translation(b.translation() + back, true);
                    let v = b.linvel();
                    b.set_linvel(v - out * v.dot(out).min(0.0), true);
                }
                continue;
            }
            for &k in &members {
                let h = crowd.bodies[k].0;
                let Some(b) = self.world.bodies.get_mut(h) else { continue };
                let (rot, local) = (*b.rotation(), b.local_center_of_mass());
                let turned = p.rot(rot);
                let middle = p.point(b.center_of_mass()) + shift;
                let (vel, spin) = (p.vel(b.linvel()), p.dir(b.angvel()));
                b.set_position(Pose::from_parts(middle - turned * local, turned), true);
                b.set_linvel(vel, true);
                b.set_angvel(spin, true);
                self.warped.push((h, p));
            }
        }
        // What's gone over an end held, and what's come back to its side.
        self.over.extend(went_over);
        let bodies = &self.world.bodies;
        self.over.retain(|(h, id, front)| {
            let (Some(b), Some(g)) = (bodies.get(*h), now.find(*id).and_then(|i| now.gate(i))) else { return false };
            let side = g.front(b.center_of_mass());
            if *front { side <= 0.0 } else { side >= 0.0 }
        });
    }

    /// The part of each body near an open end of a pair that's moving
    /// (falling, carried) that's through it (into the end's hole, as
    /// [`Hooks`] lets it go) meets what's fixed at the far end (the world,
    /// and what's fixed or frozen there): after the frame's steps, it's put
    /// back out of the deepest of it as far as it was in, and loses its
    /// speed into it. (Through a still pair, what's there is met in the
    /// steps, as a [`Ghost`]; through one that moves it can't be: it's met a
    /// frame's going late, without rubbing. Not what moves at the far end;
    /// not by what's held where it is, nor by a warp's own body.)
    fn stop_short(&mut self, crowd: &Crowd, warps: &Warps) {
        for &h in &self.holed.clone() {
            let Some(b) = self.world.bodies.get(h).filter(|b| b.is_dynamic() && warp_of(b).is_none()) else { continue };
            let key = h.into_raw_parts();
            let mine = &self.unholed[self.unholed.partition_point(|(u, _)| u.into_raw_parts() < key)..];
            let mine = &mine[..mine.partition_point(|(u, _)| *u == h)];
            if mine.iter().any(|(_, id)| id.is_none()) || crowd.bodies.iter().zip(&crowd.held).any(|((b, ..), held)| *b == h && *held) {
                continue;
            }
            let middle = b.center_of_mass();
            let mut deepest: Option<(f32, Vec3)> = None;
            for co in b.colliders().iter().filter_map(|c| self.world.colliders.get(*c)).filter(|c| !c.is_sensor() && c.is_enabled()) {
                let (pose, about) = (*co.position(), co.compute_aabb());
                for end in warps.reaching(middle, about.center(), about.center(), about.half_extents().length()) {
                    if self.still(end.gate) || mine.iter().any(|(_, id)| *id == warps.gate(end.gate).map(|g| g.id)) {
                        continue;
                    }
                    let image = Pose::from_parts(end.map.point(pose.translation), end.map.rot(pose.rotation));
                    let past = |p: Vec3| warps.past(end.gate, middle, end.back.point(p));
                    if let Some((depth, n)) = self.deepest_in_fixed(h, co.shape(), image, co.collision_groups(), Some(&end), past)
                        && deepest.is_none_or(|d| depth > d.0)
                    {
                        deepest = Some((depth, end.back.dir(n)));
                    }
                }
            }
            let Some((depth, n)) = deepest else { continue };
            if let Some(b) = self.world.bodies.get_mut(h) {
                b.set_translation(b.translation() + n * depth, true);
                let v = b.linvel();
                b.set_linvel(v - n * v.dot(n).min(0.0), true);
            }
        }
    }

    /// Whether `body`, put through `p` (moved after it by `shift`, its lot's
    /// middle coming to `middle`), would be well into what's fixed at the
    /// far end (more than [`DEEP`]), or into it so as to be pushed straight
    /// back over the far end's plane: not what's in a warp's hole from
    /// there, such as what the far end's flat on.
    fn landing_blocked(&self, body: RigidBodyHandle, p: &Passage, shift: Vec3, middle: Vec3, warps: &Warps) -> bool {
        let Some(b) = self.world.bodies.get(body) else { return false };
        let out = p.exit().normal() * if p.front { 1.0 } else { -1.0 };
        let clear = out.dot(middle - p.exit().pos);
        b.colliders().iter().filter_map(|c| self.world.colliders.get(*c)).filter(|c| !c.is_sensor() && c.is_enabled()).any(|co| {
            let pose = co.position();
            let there = Pose::from_parts(p.point(pose.translation) + shift, p.rot(pose.rotation));
            let open = |at: Vec3| !warps.beyond(middle, at);
            self.deepest_in_fixed(body, co.shape(), there, co.collision_groups(), None, open).is_some_and(|(depth, n)| depth > DEEP || -depth * n.dot(out) > clear * 0.5)
        })
    }

    /// The deepest that `shape` at `pose` (a collider of `me`'s, as it is
    /// or might be) is into what's fixed (the world, and what's fixed or
    /// frozen; not a warp's own body), of what `counts` lets count (asked
    /// of a point a hair inside what's met): how deep, and the way out of
    /// it. Of the world's triangles, if `cut` is given, only what's past
    /// that end's far plane ([`Reach::cut`]).
    fn deepest_in_fixed(&self, me: RigidBodyHandle, shape: &dyn rapier3d::parry::shape::Shape, pose: Pose, groups: InteractionGroups, cut: Option<&Reach>, counts: impl Fn(Vec3) -> bool) -> Option<(f32, Vec3)> {
        use rapier3d::parry::query::contact;
        use rapier3d::parry::shape::Triangle;
        let about = shape.compute_aabb(&pose);
        let filter = QueryFilter::default().exclude_rigid_body(me).groups(groups);
        let mut deepest: Option<(f32, Vec3)> = None;
        let mut meet = |c: Option<rapier3d::parry::query::Contact>| {
            if let Some(c) = c
                && c.dist < -1e-3
                && deepest.is_none_or(|d| -c.dist > d.0)
                && counts(c.point2 - c.normal2 * CUT)
            {
                deepest = Some((-c.dist, c.normal2));
            }
        };
        for (_, co) in self.world.intersect_aabb_conservative(about, filter) {
            let fixed = co.parent().and_then(|b| self.world.bodies.get(b)).is_none_or(|b| !b.is_dynamic() && warp_of(b).is_none());
            if co.is_sensor() || !co.is_enabled() || !fixed || co.user_data == GHOST {
                continue;
            }
            let Some(mesh) = co.shape().as_trimesh() else {
                meet(contact(&pose, shape, co.position(), co.shape(), 0.0).ok().flatten());
                continue;
            };
            let at = co.position();
            let local = about.transform_by(&at.inverse());
            for i in mesh.bvh().intersect_aabb(&local) {
                let t = mesh.triangle(i);
                let tri = [t.a, t.b, t.c].map(|p| at.transform_point(p));
                let mut each = |[a, b, c]: [Vec3; 3]| meet(contact(&pose, shape, &Pose::IDENTITY, &Triangle::new(a, b, c), 0.0).ok().flatten());
                match cut {
                    Some(end) => end.cut(tri, each),
                    None => each(tri),
                }
            }
        }
        deepest
    }

    /// The warps' ends as they are now, after the steps: each where its
    /// body is (a falling one's moved in them), going as it is, and how
    /// it's moved since they were set ([`Gate::carry`]: as the collision
    /// world has it, nothing for one put somewhere else entirely).
    fn ends_now(&self) -> Warps {
        let mut gates = self.warps.gates().to_vec();
        for g in &mut gates {
            let Some(b) = self.ends.iter().find(|(id, _)| *id == g.id).and_then(|(_, h)| self.world.bodies.get(*h)) else { continue };
            let (pos, rot) = (b.translation(), b.rotation().normalize());
            let carry = if pos.distance(g.pos) <= crate::warps::JUMP { Map::between((g.pos, g.rot), (pos, rot)) } else { Map::SAME };
            *g = Gate { pos, rot, vel: b.velocity_at_point(pos), spin: b.angvel(), carry, ..*g };
        }
        let mut now = Warps::default();
        now.set(gates);
        now
    }

    /// Each body awake that falls at all (its gravity scale: 0 holds it
    /// weightless) given its weight for the step about to be taken, as the
    /// field has it where it'll be halfway through the step (its middle of
    /// mass, going as it is), if the world isn't level (where Rapier's own
    /// gravity does it). As a push of its own, so Rapier gives it out over
    /// the solver's substeps as it does gravity: what rests on something
    /// stays still (given all at once as a change of speed, it'd creep).
    /// What's asleep or fixed isn't touched. (Pulled as from where it is at
    /// the start, something going round a ball would be pulled a little
    /// behind itself all the way and gain speed, its round widening; from
    /// halfway, it's pulled as it goes.) What's barely moved since its pull
    /// was last worked out (settling, or held up) is pulled as it was: the
    /// field's worked out by looking at every mass, a microsecond or so.
    fn pull(&mut self) {
        self.pulled.clear();
        if self.field.level() {
            return;
        }
        let started = bevy::platform::time::Instant::now();
        let half = self.world.integration_parameters.dt * 0.5;
        let falls = |b: &RigidBody| b.is_dynamic() && !b.is_sleeping() && b.gravity_scale() != 0.0;
        self.pulled.extend(self.world.bodies.iter().filter(|(_, b)| falls(b)).map(|(h, b)| (h, b.user_force())));
        for &(h, _) in &self.pulled {
            let Some(b) = self.world.bodies.get_mut(h) else { continue };
            // (What Rapier works out how heavy it is only as it first steps,
            // a vehicle, is told now.)
            if b.mass() <= 0.0 {
                b.recompute_mass_properties_from_colliders(&self.world.colliders);
            }
            let at = b.center_of_mass() + b.linvel() * half;
            let k = h.into_raw_parts().0 as usize;
            if self.pulls.len() <= k {
                self.pulls.resize(k + 1, None);
            }
            let accel = match self.pulls[k] {
                Some((was, there, accel)) if was == h && there.distance_squared(at) < EASE * EASE => accel,
                _ => {
                    let accel = self.field.accel(at);
                    self.pulls[k] = Some((h, at, accel));
                    accel
                }
            };
            let weight = accel * (b.mass() * b.gravity_scale());
            b.add_force(weight, false);
        }
        self.pulling += started.elapsed().as_secs_f32() * 1000.0;
    }

    /// The pushes the bodies just pulled had of their own given back, as
    /// they were (pushes last until they're let go of: one step's weight
    /// mustn't add to the next's).
    fn unpull(&mut self) {
        for &(h, own) in &self.pulled {
            if let Some(b) = self.world.bodies.get_mut(h) {
                b.reset_forces(false);
                b.add_force(own, false);
            }
        }
    }

    /// A prop as the characters and rays see it.
    pub fn solid(&self, body: RigidBodyHandle, shape: Shape) -> Option<Obb> {
        let b = self.world.bodies.get(body)?;
        let (pos, rot) = (b.translation(), *b.rotation());
        let (form, half) = shape.form();
        Some(Obb { pos, rot, half, vel: b.velocity_at_point(pos), spin: b.angvel(), mass: b.mass().max(0.01), form })
    }

    /// Where it is, and how it's turned.
    pub fn pose(&self, body: RigidBodyHandle) -> Option<(Vec3, Quat)> {
        self.world.bodies.get(body).map(|b| (b.translation(), *b.rotation()))
    }

    /// Lets go of the pushes it had last frame (forces and torques both).
    pub fn clear_pushes(&mut self, body: RigidBodyHandle) {
        // (Only those pushed: borrowing every one mutably, Rapier would go
        // over them all in the next step, asleep or not.)
        let pushed = self.world.bodies.get(body).is_some_and(|b| b.user_force() != Vec3::ZERO || b.user_torque() != Vec3::ZERO);
        if pushed
            && let Some(b) = self.world.bodies.get_mut(body)
        {
            b.reset_forces(false);
            b.reset_torques(false);
        }
    }

    /// A ragdoll's part (or anything else) struck at `point` with `impulse`,
    /// even before its first step (when it doesn't know how heavy it is yet).
    pub fn strike(&mut self, body: RigidBodyHandle, point: Vec3, impulse: Vec3) {
        let colliders = &self.world.colliders;
        if let Some(b) = self.world.bodies.get_mut(body)
            && b.is_dynamic()
        {
            if b.mass() <= 0.0 {
                b.recompute_mass_properties_from_colliders(colliders);
            }
            b.apply_impulse_at_point(impulse, point, true);
        }
    }

    /// The first ragdoll's part a ray from `from` along `dir` (of unit
    /// length) meets within `reach`: how far along, and its body.
    pub fn cast_limbs(&self, from: Vec3, dir: Vec3, reach: f32) -> Option<(f32, RigidBodyHandle)> {
        let filter = QueryFilter::default().groups(groups(PROPS, LIMBS));
        let (collider, t) = self.world.cast_ray(&Ray::new(from, dir), reach, true, filter)?;
        Some((t, self.world.colliders.get(collider)?.parent()?))
    }

    /// Knock it at `point` with `impulse`.
    pub fn kick(&mut self, body: RigidBodyHandle, point: Vec3, impulse: Vec3) {
        if let Some(b) = self.world.bodies.get_mut(body)
            && b.is_dynamic()
        {
            b.apply_impulse_at_point(impulse, point, true);
        }
    }

    /// Fix it where it is (`on`), or let it go again.
    pub fn freeze(&mut self, body: RigidBodyHandle, on: bool) {
        self.fixed = self.fixed.wrapping_add(1);
        if let Some(b) = self.world.bodies.get_mut(body) {
            b.set_body_type(if on { RigidBodyType::Fixed } else { RigidBodyType::Dynamic }, true);
            if on {
                b.set_linvel(Vec3::ZERO, false);
                b.set_angvel(Vec3::ZERO, false);
            }
        }
    }

    pub fn frozen(&self, body: RigidBodyHandle) -> bool {
        self.world.bodies.get(body).is_some_and(|b| b.is_fixed())
    }

    /// Asleep (out of the simulation until something touches it).
    pub fn sleeping(&self, body: RigidBodyHandle) -> bool {
        self.world.bodies.get(body).is_some_and(|b| b.is_sleeping())
    }

    /// Hold `a` to `b` (or to the world) with a joint: their ends as given
    /// (the first's put against the second's, for those that snap).
    pub fn join(&mut self, kind: Joint, a: End, b: End, settings: &JointSettings) -> Option<ImpulseJointHandle> {
        self.joint(kind, a, b, settings, true)
    }

    /// [`Physics::join`], for what's built: their ends already meet, so
    /// nothing's moved (nor woken).
    pub fn join_built(&mut self, kind: Joint, a: End, b: End, settings: &JointSettings) -> Option<ImpulseJointHandle> {
        self.joint(kind, a, b, settings, false)
    }

    fn joint(&mut self, kind: Joint, a: End, b: End, settings: &JointSettings, wake: bool) -> Option<ImpulseJointHandle> {
        if a.body == b.body {
            return None;
        }
        let nb = b.normal.normalize_or(Vec3::Y);
        if kind.snaps() && wake {
            // Face to face: the first turned so its surface faces back along
            // the second's normal, then moved so the points meet. (Only
            // moved, if it can't turn: a creature's stand-in.)
            let body = self.world.bodies.get_mut(a.body)?;
            let turns = !body.is_rotation_locked().iter().all(|l| *l);
            let turn = if turns { Quat::from_rotation_arc(a.normal.normalize_or(Vec3::Y), -nb) } else { Quat::IDENTITY };
            let (pos, rot) = (body.translation(), *body.rotation());
            let new_rot = (turn * rot).normalize();
            let moved = b.point - turn * (a.point - pos);
            body.set_position(Pose::from_parts(moved, new_rot), true);
            body.set_linvel(Vec3::ZERO, true);
            body.set_angvel(Vec3::ZERO, true);
        }
        let pose = |h: RigidBodyHandle| self.world.bodies.get(h).map(|b| *b.position());
        let (pa, pb) = (pose(a.body)?, pose(b.body)?);
        // Where the ends are in each body's own frame (for those that snap,
        // the first's end is now where the second's is).
        let at_a = if kind.snaps() { b.point } else { a.point };
        let (la, lb) = (pa.inverse_transform_point(at_a), pb.inverse_transform_point(b.point));
        let joint: GenericJoint = match kind {
            Joint::Weld => {
                // As they are now: a frame at the second end, seen from each.
                let frame = Pose::from_translation(b.point);
                GenericJointBuilder::new(JointAxesMask::LOCKED_FIXED_AXES)
                    .local_frame1(pa.inv_mul(&frame))
                    .local_frame2(pb.inv_mul(&frame))
                    .build()
            }
            Joint::Hinge | Joint::Motor | Joint::Slider => {
                let locked = if kind == Joint::Slider { JointAxesMask::LOCKED_PRISMATIC_AXES } else { JointAxesMask::LOCKED_REVOLUTE_AXES };
                let mut builder = GenericJointBuilder::new(locked)
                    .local_anchor1(la)
                    .local_anchor2(lb)
                    .local_axis1(pa.rotation.inverse() * nb)
                    .local_axis2(pb.rotation.inverse() * nb);
                if kind == Joint::Motor {
                    builder = builder
                        .motor_velocity(JointAxis::AngX, settings.motor_speed, 5.0)
                        .motor_max_force(JointAxis::AngX, settings.motor_force);
                }
                if kind == Joint::Slider {
                    builder = builder.limits(JointAxis::LinX, [-settings.slide, settings.slide]);
                }
                builder.build()
            }
            Joint::Ball => GenericJointBuilder::new(JointAxesMask::LOCKED_SPHERICAL_AXES).local_anchor1(la).local_anchor2(lb).build(),
            Joint::Rope => {
                let length = a.point.distance(b.point).max(0.05);
                RopeJointBuilder::new(length).local_anchor1(la).local_anchor2(lb).build().data
            }
            Joint::Spring => {
                let rest = a.point.distance(b.point);
                SpringJointBuilder::new(rest, settings.stiffness, settings.damping).local_anchor1(la).local_anchor2(lb).build().data
            }
        };
        if let Some(body) = self.world.bodies.get_mut(b.body).filter(|_| wake) {
            body.wake_up(true);
        }
        Some(self.world.impulse_joints.insert(a.body, b.body, joint, wake))
    }

    /// The ends of a joint in the world, if it's still there.
    pub fn joint_ends(&self, joint: ImpulseJointHandle) -> Option<(Vec3, Vec3)> {
        let j = self.world.impulse_joints.get(joint)?;
        let (a, b) = (self.world.bodies.get(j.body1())?, self.world.bodies.get(j.body2())?);
        Some((a.position().transform_point(j.data.local_anchor1()), b.position().transform_point(j.data.local_anchor2())))
    }

    /// The axis of a hinge or slider in the world.
    pub fn joint_axis(&self, joint: ImpulseJointHandle) -> Option<Vec3> {
        let j = self.world.impulse_joints.get(joint)?;
        let b = self.world.bodies.get(j.body2())?;
        Some(b.rotation() * j.data.local_axis2())
    }
}

/// Says how long the world's meshes took to set up.
struct Timer(bevy::platform::time::Instant, usize);

impl Drop for Timer {
    fn drop(&mut self) {
        debug!("physics: the world's {} triangles set up in {:.0} ms", self.1, self.0.elapsed().as_secs_f32() * 1000.0);
    }
}

/// `work` done on each of `things`, on as many threads as there are to
/// spare, if `threaded`: what it makes of each, in their order.
fn each<T: Sync, R: Send>(things: &[T], threaded: bool, work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = if threaded { std::thread::available_parallelism().map_or(1, |n| n.get()).min(things.len()) } else { 1 };
    if threads <= 1 {
        return things.iter().map(work).collect();
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let turn = || {
        let mut made = Vec::new();
        loop {
            let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let Some(thing) = things.get(k) else { break made };
            made.push((k, work(thing)));
        }
    };
    let mut made: Vec<(usize, R)> = procedural::threads::scope(|s| {
        let at_work: Vec<_> = (0..threads).map(|_| s.spawn(turn)).collect();
        at_work.into_iter().flat_map(|w| w.join().expect("the world's surfaces made")).collect()
    });
    made.sort_by_key(|(k, _)| *k);
    made.into_iter().map(|(_, made)| made).collect()
}

/// The world's surfaces (`tris`) as what props land on, for
/// [`Physics::put_world`]: a mesh for each plot with any of them over it
/// ([`plot_collider`] of those in it, [`plot_of`], and of what
/// [`seams`] has of the others), in the same order every time. Slow for a
/// big world (a city's million and a half triangles take a few seconds,
/// all told), so they're made a plot to a thread on as many as there are to
/// spare, and it can be asked for off the main one.
pub fn world_colliders(tris: &[[Vec3; 3]]) -> Vec<(IVec2, Collider)> {
    let _timer = Timer(bevy::platform::time::Instant::now(), tris.len());
    let mut plots: std::collections::HashMap<IVec2, Vec<[Vec3; 3]>> = default();
    for t in tris {
        plots.entry(plot_of(t)).or_default().push(*t);
    }
    let mut plots: Vec<(IVec2, Vec<[Vec3; 3]>)> = plots.into_iter().collect();
    plots.sort_by_key(|(plot, _)| (plot.x, plot.y));
    // (A small world's are made sooner than threads are started.)
    let threaded = tris.len() >= 20_000;
    let mut kept: Vec<(Vec<[Vec3; 3]>, usize)> = each(&plots, threaded, |(_, tris)| {
        let mut tris = tris.clone();
        untwin(&mut tris);
        let own = tris.len();
        (tris, own)
    });
    // What each plot's to have of the others': worked out over all of them
    // at once.
    let all: Vec<[Vec3; 3]> = kept.iter().flat_map(|(tris, _)| tris).copied().collect();
    let which: std::collections::HashMap<IVec2, usize> = plots.iter().enumerate().map(|(k, (plot, _))| (*plot, k)).collect();
    for (plot, lip) in seams(&all, None) {
        kept[which[&plot]].0.push(lip);
    }
    let made = each(&kept, threaded, |(tris, own)| plot_collider(tris, *own));
    plots.iter().zip(made).filter_map(|((plot, _), mesh)| Some((*plot, mesh?))).collect()
}

/// Of triangles back to back with each other (a 2D maze's floor and its
/// underside), only the first of each two is left: one does for both. And
/// none with two corners in one place (Rapier would leave those out of a
/// mesh itself, and the rest would no longer be numbered as they come).
fn untwin(tris: &mut Vec<[Vec3; 3]>) {
    // Each by its corners, to the millimetre, whichever order they come
    // in: as a number first (the same for the same corners), those with
    // the same number then looked at corner by corner.
    let corners = |t: &[Vec3; 3]| {
        let mut k = t.map(|v| (v * 1000.0).round().as_ivec3().to_array());
        k.sort();
        k
    };
    let number = |t: &[Vec3; 3]| t.iter().fold(0u64, |sum, v| sum.wrapping_add(corner_number((*v * 1000.0).round().as_ivec3().to_array().map(|c| c as u32))));
    let mut numbered: Vec<(u64, u32)> = tris.iter().enumerate().map(|(i, t)| (number(t), i as u32)).collect();
    numbered.sort_unstable();
    let mut out = vec![false; tris.len()];
    for same in numbered.chunk_by(|a, b| a.0 == b.0).filter(|same| same.len() > 1) {
        for (k, &(_, i)) in same.iter().enumerate() {
            out[i as usize] = same[..k].iter().any(|&(_, j)| corners(&tris[j as usize]) == corners(&tris[i as usize]));
        }
    }
    let mut k = 0;
    tris.retain(|t| {
        k += 1;
        !out[k - 1] && t[0] != t[1] && t[1] != t[2] && t[2] != t[0]
    });
}

/// An edge of a triangle, the same whichever of its ends comes first and
/// whichever triangle it's an edge of: by the ends' coordinates as they're
/// kept (corners in the same place to the last bit are the same corner:
/// that's what Rapier goes by, joining a mesh's triangles up).
type Edge = [[u32; 3]; 2];

fn edge(a: Vec3, b: Vec3) -> Edge {
    let (a, b) = (a.to_array().map(f32::to_bits), b.to_array().map(f32::to_bits));
    if a <= b { [a, b] } else { [b, a] }
}

/// A number for a corner, by where it is, and for an edge: the same for
/// the same one, and seldom for two.
fn corner_number(p: [u32; 3]) -> u64 {
    let h = p.iter().fold(0x9e37_79b9_7f4a_7c15u64, |h, c| (h ^ *c as u64).wrapping_mul(0x0100_0000_01b3).rotate_left(29));
    let h = (h ^ (h >> 32)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h ^ (h >> 29)
}

fn edge_number(e: &Edge) -> u64 {
    (corner_number(e[0]).rotate_left(17) ^ corner_number(e[1])).wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

/// Those of `tris` that have two corners (at least) where some of
/// `others` have corners: the only ones that could share an edge with one
/// of them. (And now and then one that doesn't: it's a quick look, by
/// what's marked in a table for the others' corners, and two corners may
/// come to the same mark.)
fn sharing(mut tris: Vec<[Vec3; 3]>, others: &[[Vec3; 3]]) -> Vec<[Vec3; 3]> {
    const MARKS: usize = 1 << 16;
    let mark = |p: &Vec3| (corner_number(p.to_array().map(f32::to_bits)) >> 48) as usize;
    let mut marked = vec![0u64; MARKS / 64];
    for p in others.iter().flatten() {
        let m = mark(p);
        marked[m / 64] |= 1 << (m % 64);
    }
    tris.retain(|t| t.iter().filter(|p| marked[mark(p) / 64] >> (mark(p) % 64) & 1 == 1).count() >= 2);
    tris
}

/// What each plot's mesh is to have of the triangles of other plots, for
/// the triangles `tris` (each of the plot [`plot_of`] says; none of them
/// twice, nor back to back with another): for each of a plot's triangles
/// that shares an edge with a triangle of another plot which faces another
/// way (by more than [`CREASE`]), a lip of that triangle along the edge
/// ([`LIP`] of it), and of any other triangle of another plot on the edge.
/// Only `only`'s, if it says.
///
/// A mesh's edges are smoothed over by Rapier going by the faces either
/// side of each (see [`plot_collider`]); an edge with one face to it in the
/// mesh it takes for the middle of a flat face. That's as good as right
/// where the face across the edge, in the next plot's mesh, is level with
/// this one or nearly. Where it isn't (a wall under the edge of a floor),
/// it's wrong: a crate overhanging that edge was shoved off the ledge, its
/// underside taken for being deep in the wall. With a lip of the other
/// face in the mesh, the edge has both its faces, as it would in one mesh
/// of the whole world. Nothing rests on the lip itself (the simulation's
/// told to pass over what touches one: [`plot_collider`]; left solid, even
/// so thin, a floor's lip in a wall's mesh held what was sliding off the
/// floor's edge), and the face it's a lip of is solid there in its own
/// plot's mesh.
fn seams(tris: &[[Vec3; 3]], only: Option<IVec2>) -> Vec<(IVec2, [Vec3; 3])> {
    let facing = |t: &[Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]).try_normalize();
    let of = |x: u32| (x as usize / 3, x as usize % 3);
    let ends = |(i, k): (usize, usize)| edge(tris[i][k], tris[i][(k + 1) % 3]);
    // Every edge of every triangle, those of the same edge together.
    let mut edges: Vec<(u64, u32)> = Vec::with_capacity(tris.len() * 3);
    for (i, t) in tris.iter().enumerate() {
        edges.extend((0..3).map(|k| (edge_number(&edge(t[k], t[(k + 1) % 3])), (3 * i + k) as u32)));
    }
    edges.sort_unstable();
    let mut lips = Vec::new();
    for shared in edges.chunk_by(|a, b| a.0 == b.0).filter(|shared| shared.len() > 1) {
        for &(_, x) in shared {
            let (i, k) = of(x);
            let plot = plot_of(&tris[i]);
            if only.is_some_and(|only| only != plot) {
                continue;
            }
            let Some(face) = facing(&tris[i]) else { continue };
            let across = shared.iter().map(|(_, y)| of(*y)).filter(|&(j, l)| j != i && ends((j, l)) == ends((i, k)) && plot_of(&tris[j]) != plot);
            if across.clone().any(|(j, _)| facing(&tris[j]).is_some_and(|other| other.dot(face) < CREASE)) {
                lips.extend(across.map(|(j, l)| (plot, lip(&tris[j], l))));
            }
        }
    }
    lips
}

/// The part of the triangle `t` along the edge after its corner `k`:
/// [`LIP`] of it (all of it, if that's all there is), wound as it is.
fn lip(t: &[Vec3; 3], k: usize) -> [Vec3; 3] {
    let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
    // (Its third corner brought in towards the point of the edge it's
    // nearest to, until it's a lip's reach off the edge's line.)
    let along = b - a;
    let foot = a + along * ((c - a).dot(along) / along.length_squared().max(1e-12)).clamp(0.0, 1.0);
    let reach = (c - a).cross(along).length() / along.length().max(1e-6);
    [a, b, if reach > LIP { foot + (c - foot) * (LIP / reach) } else { c }]
}

/// What of the flat, convex `poly` is where `d` isn't below nought (`d`
/// going evenly across it, as a plane's distance does), in its place.
fn clip(poly: &mut Vec<Vec3>, d: impl Fn(Vec3) -> f32) {
    if poly.is_empty() {
        return;
    }
    let had = std::mem::take(poly);
    for k in 0..had.len() {
        let (a, b) = (had[k], had[(k + 1) % had.len()]);
        let (da, db) = (d(a), d(b));
        if da >= 0.0 {
            poly.push(a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            poly.push(a + (b - a) * (da / (da - db)));
        }
    }
}

/// The surface of a fixed thing's shape (not a mesh's) as triangles, in
/// its own axes: a box's, a ball's... (None for those there's no telling.)
fn surface(shape: &dyn rapier3d::parry::shape::Shape) -> Option<(Vec<Vec3>, Vec<[u32; 3]>)> {
    if let Some(s) = shape.as_cuboid() {
        return Some(s.to_trimesh());
    }
    if let Some(s) = shape.as_ball() {
        return Some(s.to_trimesh(12, 6));
    }
    if let Some(s) = shape.as_capsule() {
        return Some(s.to_trimesh(12, 6));
    }
    if let Some(s) = shape.as_cylinder() {
        return Some(s.to_trimesh(12));
    }
    if let Some(s) = shape.as_cone() {
        return Some(s.to_trimesh(12));
    }
    if let Some(s) = shape.as_convex_polyhedron() {
        return Some(s.to_trimesh());
    }
    shape.as_heightfield().map(|s| s.to_trimesh())
}

/// A plot's part of the world's surfaces as what props land on, for
/// [`Physics::put_plot`]: the first `own` of `tris` its own (no two back
/// to back, none with two corners in one place: [`untwin`]), the rest the
/// lips [`seams`] has for it of other plots' (there for the edges' sake:
/// what touches one is passed over, see [`Hooks`]). Solid from either side,
/// smooth over the seams between its triangles (a box sliding over a floor
/// of many doesn't catch on their edges); none if there are none.
pub fn plot_collider(tris: &[[Vec3; 3]], own: usize) -> Option<Collider> {
    if tris.is_empty() || own == 0 {
        return None;
    }
    let mesh = |flags: TriMeshFlags| {
        let vertices: Vec<Vec3> = tris.iter().flat_map(|t| t.iter()).copied().collect();
        let indices: Vec<[u32; 3]> = (0..tris.len() as u32).map(|k| [3 * k, 3 * k + 1, 3 * k + 2]).collect();
        ColliderBuilder::trimesh_with_flags(vertices, indices, flags)
    };
    // Edges between faces smoothed over, so what slides across them isn't
    // tripped up; failing that, plain.
    let smooth = TriMeshFlags::FIX_INTERNAL_EDGES_TWO_SIDED | TriMeshFlags::DELETE_DEGENERATE_TRIANGLES;
    let plain = TriMeshFlags::MERGE_DUPLICATE_VERTICES | TriMeshFlags::DELETE_DEGENERATE_TRIANGLES;
    let mesh = mesh(smooth).or_else(|_| mesh(plain)).ok()?;
    // (Weightless: it's fixed, and Rapier would otherwise work out the
    // weight of every triangle twice over, as it's put in and in the step
    // after.)
    let mut mesh = mesh.friction(0.7).density(0.0).collision_groups(groups(WORLD, PROPS | VEHICLES | LIMBS)).build();
    // Which of its triangles are lips, for what touches them to be passed
    // over: those from `own` on, marked as one more than that (nothing's
    // marked: none are). They're numbered as they came so long as Rapier
    // left none out; if it did, there's no telling, and all are solid.
    let whole = mesh.shape().as_trimesh().is_some_and(|made| made.indices().len() == tris.len());
    if own < tris.len() && whole {
        mesh.user_data = own as u128 + 1;
        mesh.set_active_hooks(ActiveHooks::MODIFY_SOLVER_CONTACTS);
    }
    Some(mesh)
}

/// What a mover is made of: a character's capsule (or cylinder).
pub enum Mover {
    Character { half: f32, radius: f32, cylinder: bool },
}

/// What a character does to the props it touched in its last step: shoves
/// the ones it walked into (with up to `force` newtons) and weighs down the
/// ones it stands on (along the field's down there). `up` is which way is
/// up for it (its frame's: what it stands on is under it by that), and
/// `body` turns a [`Touch::body`] into a prop's body. One pressed through a
/// warp ([`Touch::through`]) is pressed where it is, the way the character
/// presses it as it comes out there.
pub fn press(physics: &mut Physics, touches: &[Touch], up: Vec3, body: impl Fn(u32) -> Option<RigidBodyHandle>, mass: f32, force: f32, dt: f32) {
    // Per body: the hardest shove (and up for the one shoving, there), and
    // where it's stood on.
    type Pressed = (RigidBodyHandle, Option<(Touch, Vec3)>, Vec3, f32);
    let mut seen: Vec<Pressed> = Vec::new();
    for t in touches {
        let Some(h) = body(t.body) else { continue };
        let k = match seen.iter().position(|s| s.0 == h) {
            Some(k) => k,
            None => {
                seen.push((h, None, Vec3::ZERO, 0.0));
                seen.len() - 1
            }
        };
        let (t, up) = match t.through {
            Some(m) => (Touch { point: m.point(t.point), normal: m.dir(t.normal), through: None, ..*t }, m.dir(up)),
            None => (*t, up),
        };
        let s = &mut seen[k];
        if t.normal.dot(up) > GROUND_Y {
            s.2 += t.point;
            s.3 += 1.0;
        } else if s.1.is_none_or(|(best, _)| t.speed > best.speed) {
            s.1 = Some((t, up));
        }
    }
    // (Upright in a level world: as it always was, to the last bit.)
    let field = &physics.field;
    for (h, shove, feet, n) in seen {
        let Some(b) = physics.world.bodies.get_mut(h).filter(|b| b.is_dynamic()) else { continue };
        if n > 0.0 {
            let weight = if up == Vec3::Y { Vec3::NEG_Y * (mass * gee()) } else { field.accel(feet / n) * mass };
            // (No more than so many times the prop's own: all of a
            // character's weight on the corner of something small and
            // light spun it and shot it out from underfoot, through the
            // floor as often as not.)
            let weight = weight * (WEIGH_MOST * b.mass() / mass).min(1.0);
            b.add_force_at_point(weight, feet / n, true);
        }
        if let Some((t, up)) = shove {
            let level = up == Vec3::Y;
            // Along the ground, unless it's pushing up from underneath; up to
            // as fast as the character goes, with no more than `force`.
            let flat = if level { Vec3::new(-t.normal.x, 0.0, -t.normal.z) } else { up * t.normal.dot(up) - t.normal };
            let dir = flat.try_normalize().filter(|_| flat.length() > 0.3).unwrap_or(-t.normal);
            // (At the height of its middle: shoved along, it slides rather
            // than tips.)
            let middle = b.center_of_mass();
            let at = if level { Vec3::new(t.point.x, middle.y, t.point.z) } else { t.point + up * (middle - t.point).dot(up) };
            let want = t.speed.min(15.0) - b.velocity_at_point(at).dot(dir);
            if want > 0.0 {
                let j = (want * b.mass()).min(force * dt);
                b.apply_impulse_at_point(dir * j, at, true);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Box overlaps

/// Does a box at `b` overlap the static world or one of its boxes?
pub fn overlaps(world: &mut CollisionWorld, b: &Obb, scratch: &mut Vec<u32>) -> bool {
    const SLACK: f32 = 0.02;
    let f = Frame::new(b.pos, b.rot, b.half);
    let reach = Vec3::splat(b.half.length());
    world.query(b.pos - reach, b.pos + reach, scratch);
    let mut points = Vec::new();
    for &ti in scratch.iter() {
        box_triangle(&f, &world.tri(ti), &mut points);
    }
    for other in world.boxes() {
        // (Only those near enough to touch it, by their bounding spheres.)
        let near = b.half.length() + other.half.length() + 1e-3;
        if other.pos.distance_squared(b.pos) <= near * near {
            box_box(&f, &Frame::new(other.pos, other.rot, other.half), &mut points);
        }
    }
    points.iter().any(|p| (p.b - p.a).dot(p.n) > SLACK)
}

/// Does a box at `b` overlap one of the world's moving boxes (a prop, a
/// vehicle)?
pub fn overlaps_boxes(world: &CollisionWorld, b: &Obb) -> bool {
    const SLACK: f32 = 0.02;
    let f = Frame::new(b.pos, b.rot, b.half);
    let mut points = Vec::new();
    for other in world.boxes() {
        let near = b.half.length() + other.half.length() + 1e-3;
        if other.pos.distance_squared(b.pos) <= near * near {
            box_box(&f, &Frame::new(other.pos, other.rot, other.half), &mut points);
        }
    }
    points.iter().any(|p| (p.b - p.a).dot(p.n) > SLACK)
}

// ---------------------------------------------------------------------------
// Contacts

/// A box as the collision tests see it.
#[derive(Clone, Copy)]
struct Frame {
    c: Vec3,
    u: [Vec3; 3],
    h: Vec3,
}

impl Frame {
    fn new(pos: Vec3, rot: Quat, half: Vec3) -> Frame {
        Frame { c: pos, u: [rot * Vec3::X, rot * Vec3::Y, rot * Vec3::Z], h: half }
    }

    /// Half the box's extent along `l`.
    fn reach(&self, l: Vec3) -> f32 {
        self.h.x * self.u[0].dot(l).abs() + self.h.y * self.u[1].dot(l).abs() + self.h.z * self.u[2].dot(l).abs()
    }

    /// Corners of the face whose outward normal is `s·u[i]`, in order round it.
    fn face(&self, i: usize, s: f32) -> [Vec3; 4] {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        let mid = self.c + self.u[i] * (s * self.h[i]);
        let (a, b) = (self.u[j] * self.h[j], self.u[k] * self.h[k]);
        [mid + a + b, mid - a + b, mid - a - b, mid + a - b]
    }

    /// The face that most faces along `d`: its axis and side.
    fn facing(&self, d: Vec3) -> (usize, f32) {
        let dots = self.u.map(|u| u.dot(d));
        let i = (0..3).max_by(|a, b| dots[*a].abs().total_cmp(&dots[*b].abs())).unwrap_or(0);
        (i, if dots[i] >= 0.0 { 1.0 } else { -1.0 })
    }

    /// The edge along `u[i]` furthest along `d`.
    fn edge(&self, i: usize, d: Vec3) -> (Vec3, Vec3) {
        let mut mid = self.c;
        for j in (0..3).filter(|j| *j != i) {
            mid += self.u[j] * if self.u[j].dot(d) >= 0.0 { self.h[j] } else { -self.h[j] };
        }
        (mid - self.u[i] * self.h[i], mid + self.u[i] * self.h[i])
    }

    /// The corner furthest along `d`.
    fn corner(&self, d: Vec3) -> Vec3 {
        let mut p = self.c;
        for j in 0..3 {
            p += self.u[j] * if self.u[j].dot(d) >= 0.0 { self.h[j] } else { -self.h[j] };
        }
        p
    }
}

/// A small convex polygon for clipping.
#[derive(Clone, Copy)]
struct Poly {
    p: [Vec3; 12],
    n: usize,
}

impl Poly {
    fn new(pts: &[Vec3]) -> Poly {
        let mut p = [Vec3::ZERO; 12];
        p[..pts.len()].copy_from_slice(pts);
        Poly { p, n: pts.len() }
    }

    fn points(&self) -> &[Vec3] {
        &self.p[..self.n]
    }

    fn push(&mut self, x: Vec3) {
        if self.n < self.p.len() {
            self.p[self.n] = x;
            self.n += 1;
        }
    }

    /// The part where `x·n <= d`.
    fn clip(&self, n: Vec3, d: f32) -> Poly {
        let mut out = Poly { p: [Vec3::ZERO; 12], n: 0 };
        for i in 0..self.n {
            let (a, b) = (self.p[i], self.p[(i + 1) % self.n]);
            let (da, db) = (a.dot(n) - d, b.dot(n) - d);
            if da <= 0.0 {
                out.push(a);
            }
            if (da <= 0.0) != (db <= 0.0) {
                out.push(a + (b - a) * (da / (da - db)));
            }
        }
        out
    }

    /// The part within the sides of box `f` across its axis `i`.
    fn within(self, f: &Frame, i: usize) -> Poly {
        let mut poly = self;
        for j in [(i + 1) % 3, (i + 2) % 3] {
            let c = f.c.dot(f.u[j]);
            poly = poly.clip(f.u[j], c + f.h[j]).clip(-f.u[j], f.h[j] - c);
        }
        poly
    }
}

/// A contact point: `a` on the box being pushed along `n`, `b` on whatever
/// it's pushed out of. They overlap by `(b - a)·n`.
#[derive(Clone, Copy, Debug)]
struct Point {
    a: Vec3,
    b: Vec3,
    n: Vec3,
}

/// How far the box has to move along `l` to clear the triangle, or back
/// along it if that's less: (distance, which way).
fn separation(a: &Frame, t: &[Vec3; 3], l: Vec3) -> (f32, Vec3) {
    let (c, r) = (a.c.dot(l), a.reach(l));
    let (p0, p1, p2) = (t[0].dot(l), t[1].dot(l), t[2].dot(l));
    let up = p0.max(p1).max(p2) - (c - r);
    let down = (c + r) - p0.min(p1).min(p2);
    if up <= down { (up, l) } else { (down, -l) }
}

/// Contacts of box `a` with triangle `t`, which is wound to face open space:
/// along its normal the box is only ever pushed out of the front, so one
/// sunk deep into a floor still comes out on top. Triangles it's behind (its
/// middle is) don't touch it: those are the backs of things, like the
/// underside of a 2D maze's floor, back to back with the floor itself.
fn box_triangle(a: &Frame, t: &[Vec3; 3], out: &mut Vec<Point>) {
    let e = [t[1] - t[0], t[2] - t[1], t[0] - t[2]];
    let Some(n) = e[0].cross(t[2] - t[0]).try_normalize() else { return };
    let plane = t[0].dot(n);
    if a.c.dot(n) < plane {
        return;
    }
    let face = plane - a.corner(-n).dot(n);
    if face < -MARGIN {
        return;
    }
    let mut best_box = (f32::INFINITY, Vec3::ZERO, 0);
    for i in 0..3 {
        let (d, dir) = separation(a, t, a.u[i]);
        if d < -MARGIN {
            return;
        }
        if d < best_box.0 {
            best_box = (d, dir, i);
        }
    }
    let mut best_edge = (f32::INFINITY, Vec3::ZERO, 0, 0);
    for i in 0..3 {
        for (j, ej) in e.iter().enumerate() {
            let l = a.u[i].cross(*ej);
            let len = l.length();
            if len < 1e-4 * ej.length() {
                continue;
            }
            let (d, dir) = separation(a, t, l / len);
            if d < -MARGIN {
                return;
            }
            if d < best_edge.0 {
                best_edge = (d, dir, i, j);
            }
        }
    }
    if face <= best_box.0 + FACE_BIAS && face <= best_edge.0 + FACE_BIAS {
        // The box's face most facing into the triangle, cut to its outline.
        let (i, s) = a.facing(-n);
        let mut poly = Poly::new(&a.face(i, s));
        for k in 0..3 {
            let inward = n.cross(e[k]);
            poly = poly.clip(-inward, -t[k].dot(inward));
        }
        let before = out.len();
        for &p in poly.points() {
            let depth = plane - p.dot(n);
            if depth > -MARGIN {
                out.push(Point { a: p, b: p + n * depth, n });
            }
        }
        if out.len() == before {
            // Only a corner or an edge pokes through the outline.
            let p = a.corner(-n);
            out.push(Point { a: p, b: p + n * face, n });
        }
    } else if best_box.0 <= best_edge.0 + EDGE_BIAS {
        // The triangle cut to the side of the box facing it.
        let (_, dir, i) = best_box;
        let plane = (a.c - dir * a.h[i]).dot(dir);
        for &q in Poly::new(t).within(a, i).points() {
            let depth = q.dot(dir) - plane;
            if depth > -MARGIN {
                out.push(Point { a: q - dir * depth, b: q, n: dir });
            }
        }
    } else {
        let (_, dir, i, j) = best_edge;
        let (p0, p1) = a.edge(i, -dir);
        let (pa, pb) = closest_segments(p0, p1, t[j], t[(j + 1) % 3]);
        out.push(Point { a: pa, b: pb, n: dir });
    }
}

/// Contacts of box `a` with box `b`, pushing `a` away from `b`.
fn box_box(a: &Frame, b: &Frame, out: &mut Vec<Point>) {
    let d = a.c - b.c;
    let test = |l: Vec3| {
        let s = d.dot(l);
        (a.reach(l) + b.reach(l) - s.abs(), if s >= 0.0 { l } else { -l })
    };
    let (mut fa, mut fb) = ((f32::INFINITY, Vec3::ZERO, 0), (f32::INFINITY, Vec3::ZERO, 0));
    for i in 0..3 {
        let (o, n) = test(a.u[i]);
        if o < -MARGIN {
            return;
        }
        if o < fa.0 {
            fa = (o, n, i);
        }
        let (o, n) = test(b.u[i]);
        if o < -MARGIN {
            return;
        }
        if o < fb.0 {
            fb = (o, n, i);
        }
    }
    let mut fe = (f32::INFINITY, Vec3::ZERO, 0, 0);
    for (i, ua) in a.u.iter().enumerate() {
        for (j, ub) in b.u.iter().enumerate() {
            let l = ua.cross(*ub);
            let len = l.length();
            if len < 1e-4 {
                continue;
            }
            let (o, n) = test(l / len);
            if o < -MARGIN {
                return;
            }
            if o < fe.0 {
                fe = (o, n, i, j);
            }
        }
    }
    if fb.0 <= fa.0 + EDGE_BIAS && fb.0 <= fe.0 + EDGE_BIAS {
        // A's face most facing `b`, cut to b's face facing it.
        let (_, n, i) = fb;
        let (k, s) = a.facing(-n);
        let plane = (b.c + n * b.h[i]).dot(n);
        for &p in Poly::new(&a.face(k, s)).within(b, i).points() {
            let depth = plane - p.dot(n);
            if depth > -MARGIN {
                out.push(Point { a: p, b: p + n * depth, n });
            }
        }
    } else if fa.0 <= fe.0 + EDGE_BIAS {
        let (_, n, i) = fa;
        let (k, s) = b.facing(n);
        let plane = (a.c - n * a.h[i]).dot(n);
        for &q in Poly::new(&b.face(k, s)).within(a, i).points() {
            let depth = q.dot(n) - plane;
            if depth > -MARGIN {
                out.push(Point { a: q - n * depth, b: q, n });
            }
        }
    } else {
        let (_, n, i, j) = fe;
        let (a0, a1) = a.edge(i, -n);
        let (b0, b1) = b.edge(j, n);
        let (pa, pb) = closest_segments(a0, a1, b0, b1);
        out.push(Point { a: pa, b: pb, n });
    }
}


#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::collision::closest_segment_box;
    use crate::player::{self, HALF, MoveInput, MoveMode, Player, RADIUS};
    use crate::procedural::Pane;
    use crate::procedural::pull::Mass;

    const DT: f32 = 1.0 / 60.0;

    /// A ball's surface, `r` round `at`: a cube's faces cut into `n` by `n`
    /// squares (each two triangles) pushed out onto it, facing out of it
    /// (or, `inside`, into it: a hollow one's inside).
    pub(crate) fn globe(at: Vec3, r: f32, n: u32, inside: bool) -> Vec<[Vec3; 3]> {
        let mut tris = Vec::new();
        for axis in 0..3 {
            for side in [-1.0f32, 1.0] {
                let (u, v, out) = (Vec3::AXES[(axis + 1) % 3], Vec3::AXES[(axis + 2) % 3], Vec3::AXES[axis] * side);
                let p = |i: u32, j: u32| at + (out + u * (2.0 * i as f32 / n as f32 - 1.0) + v * (2.0 * j as f32 / n as f32 - 1.0)).normalize() * r;
                for i in 0..n {
                    for j in 0..n {
                        let (a, b, c, d) = (p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1));
                        // (Wound to face `out` on the side it's on, or the other way.)
                        if (side > 0.0) != inside {
                            tris.extend([[a, b, c], [a, c, d]]);
                        } else {
                            tris.extend([[a, c, b], [a, d, c]]);
                        }
                    }
                }
            }
        }
        tris
    }

    /// A world of one ball `r` round, at the middle, pulling everything
    /// towards it.
    fn planet(r: f32) -> Physics {
        let mut physics = world(globe(Vec3::ZERO, r, 48, false));
        physics.set_field(Field::new(vec![Mass::ball(Vec3::ZERO, r)]));
        physics
    }

    /// How far a body's axes are turned from standing upright along `up`
    /// (any of its axes along it).
    fn tilt_from(physics: &Physics, b: RigidBodyHandle, up: Vec3) -> f32 {
        let rot = physics.pose(b).map_or(Quat::IDENTITY, |p| p.1);
        let most = (0..3).map(|i| (rot * Vec3::AXES[i]).dot(up).abs()).fold(0.0, f32::max);
        most.min(1.0).acos()
    }

    #[test]
    fn a_ragdoll_hinge_bends_one_way_only_and_within_its_limits() {
        // A shin hung from a thigh by a knee bending to -2 at most and to
        // 0.1 the other way: spun forward and back, it stays within, and
        // (counted from them lined up) starts where it's put.
        let mut physics = Physics::new();
        let thigh = physics.add_limb(Vec3::new(0.0, 5.0, 0.0), Quat::IDENTITY, Vec3::new(0.06, 0.2, 0.06), 6.0, Vec3::ZERO);
        let shin = physics.add_limb(Vec3::new(0.0, 4.6, 0.0), Quat::from_rotation_x(-0.5), Vec3::new(0.05, 0.2, 0.05), 4.0, Vec3::ZERO);
        let knee = physics.hinge(thigh, shin, Vec3::new(0.0, 4.8, 0.0), (Quat::IDENTITY, Quat::IDENTITY), (-2.0, 0.1)).expect("a knee");
        assert!((physics.hinge_angle(knee).unwrap() + 0.5).abs() < 1e-3);
        if let Some(b) = physics.world.bodies.get_mut(thigh) {
            b.set_body_type(RigidBodyType::Fixed, true);
        }
        for (spin, worst) in [(Vec3::X * 40.0, 0.1), (Vec3::NEG_X * 120.0, -2.0)] {
            physics.set_motion(shin, Vec3::new(0.0, 4.6, 0.0), Quat::from_rotation_x(-0.5), Vec3::ZERO, spin);
            let mut furthest = -0.5f32;
            for _ in 0..60 {
                physics.step(DT);
                let a = physics.hinge_angle(knee).unwrap();
                furthest = if worst > 0.0 { furthest.max(a) } else { furthest.min(a) };
            }
            // (Swung well round, and no further than the limit.)
            let within = if worst > 0.0 { furthest > 0.0 && furthest < worst + 0.1 } else { furthest < -1.2 && furthest > worst - 0.1 };
            assert!(within, "spun {spin}: got to {furthest}, the limit's {worst}");
        }
    }

    /// A flat floor at height `y`, cut into squares of side `step`, each
    /// split along a diagonal: full of seams.
    fn floor(n: i32, step: f32, y: f32) -> Vec<[Vec3; 3]> {
        let mut tris = Vec::new();
        for i in -n..n {
            for j in -n..n {
                let p = |di: i32, dj: i32| Vec3::new((i + di) as f32 * step, y, (j + dj) as f32 * step);
                tris.push([p(0, 0), p(0, 1), p(1, 1)]);
                tris.push([p(0, 0), p(1, 1), p(1, 0)]);
            }
        }
        tris
    }

    /// A closed block from `lo` to `hi`, faces outwards.
    fn block(lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
        let c = |x: usize, y: usize, z: usize| Vec3::new([lo.x, hi.x][x], [lo.y, hi.y][y], [lo.z, hi.z][z]);
        let quads = [
            [c(1, 0, 0), c(1, 1, 0), c(1, 1, 1), c(1, 0, 1)],
            [c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)],
            [c(0, 1, 0), c(0, 1, 1), c(1, 1, 1), c(1, 1, 0)],
            [c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)],
            [c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)],
            [c(0, 0, 0), c(0, 1, 0), c(1, 1, 0), c(1, 0, 0)],
        ];
        quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect()
    }

    fn world(tris: Vec<[Vec3; 3]>) -> Physics {
        let mut physics = Physics::new();
        physics.set_world(&tris);
        physics
    }

    fn crate_at(physics: &mut Physics, pos: Vec3, size: f32) -> RigidBodyHandle {
        physics.add(Shape::Box(Vec3::splat(size)), Stuff::Crate, pos, Quat::IDENTITY)
    }

    fn run(physics: &mut Physics, seconds: f32) {
        for _ in 0..(seconds / DT).round() as usize {
            physics.step(DT);
        }
    }

    fn at(physics: &Physics, b: RigidBodyHandle) -> Vec3 {
        physics.pose(b).map_or(Vec3::NAN, |p| p.0)
    }

    /// Angle between the box's axes and the nearest world axes.
    fn tilt(physics: &Physics, b: RigidBodyHandle) -> f32 {
        let rot = physics.pose(b).map_or(Quat::IDENTITY, |p| p.1);
        let up = (0..3).map(|i| (rot * Vec3::AXES[i]).dot(Vec3::Y).abs()).fold(0.0, f32::max);
        up.min(1.0).acos()
    }

    fn still(physics: &Physics, b: RigidBodyHandle) -> bool {
        physics.world.bodies.get(b).is_some_and(|b| b.is_sleeping() || (b.linvel().length() < 0.02 && b.angvel().length() < 0.05))
    }

    #[test]
    fn crates_land_and_settle() {
        for (k, angles) in [(0.0, 0.0, 0.0), (0.3, 0.2, 0.1), (0.8, 0.5, -0.3), (0.1, 0.9, 0.7)].into_iter().enumerate() {
            let mut physics = world(floor(6, 0.5, 0.0));
            let rot = Quat::from_euler(EulerRot::YXZ, angles.0, angles.1, angles.2);
            let b = physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, Vec3::new(0.13, 2.0, -0.21), rot);
            run(&mut physics, 4.0);
            let p = at(&physics, b);
            assert!(still(&physics, b), "{k}: still moving at {p}");
            assert!(tilt(&physics, b) < 0.02 && (p.y - 0.5).abs() < 0.02, "{k}: not flat on the floor: {p} tilt {}", tilt(&physics, b));
            assert!(Vec2::new(p.x - 0.13, p.z + 0.21).length() < 1.5, "{k}: rolled away to {p}");
        }
    }

    #[test]
    fn stacks_stand() {
        let mut physics = world(floor(6, 1.0, 0.0));
        let start = |k: usize| Vec3::new(0.05 * k as f32, 0.5 + 1.001 * k as f32, -0.03 * k as f32);
        let bodies: Vec<RigidBodyHandle> = (0..4).map(|k| crate_at(&mut physics, start(k), 1.0)).collect();
        run(&mut physics, 6.0);
        for (k, &b) in bodies.iter().enumerate() {
            let p = at(&physics, b);
            assert!(p.distance(start(k)) < 0.06 && tilt(&physics, b) < 0.02, "box {k} moved from {} to {p}", start(k));
            assert!(still(&physics, b), "box {k} still moving");
        }
    }

    #[test]
    fn crates_tip_off_ledges_only_past_their_middle() {
        // A 2 m step down at x = 0.
        let mut tris = block(Vec3::new(-6.0, -2.0, -6.0), Vec3::new(0.0, 0.0, 6.0));
        tris.extend(floor(6, 1.0, -2.0));
        let mut physics = world(tris);
        let on = crate_at(&mut physics, Vec3::new(-0.1, 0.5, 0.0), 1.0);
        let off = crate_at(&mut physics, Vec3::new(0.12, 0.5, -3.0), 1.0);
        run(&mut physics, 4.0);
        assert!(at(&physics, on).distance(Vec3::new(-0.1, 0.5, 0.0)) < 0.03, "fell although mostly on the ledge: {}", at(&physics, on));
        assert!(at(&physics, off).y < -1.4 && at(&physics, off).x > 0.0, "didn't fall off: {}", at(&physics, off));
    }

    #[test]
    fn crates_tip_off_a_ledge_whose_faces_are_in_different_plots_only_past_their_middle() {
        // The same step down, forty metres of it, the wall under the ledge
        // and the floor over it in strips (the wall's in other plots than
        // the floor's, and each strip in the next plot along from the
        // last): a crate at rest mostly on the ledge, anywhere along it,
        // stays there. (Each mesh has a lip of the faces that meet its own
        // at the edge. Without, the edge is taken for the middle of a flat
        // face, and the crate's shoved off.)
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let mut tris = floor(20, 1.0, -2.0);
        for k in -5..5 {
            let (a, b) = (k as f32 * 4.0, (k + 1) as f32 * 4.0);
            tris.extend([[p(-6.0, 0.0, a), p(-6.0, 0.0, b), p(0.0, 0.0, b)], [p(-6.0, 0.0, a), p(0.0, 0.0, b), p(0.0, 0.0, a)]]);
            tris.extend([[p(0.0, -2.0, a), p(0.0, 0.0, a), p(0.0, 0.0, b)], [p(0.0, -2.0, a), p(0.0, 0.0, b), p(0.0, -2.0, b)]]);
        }
        assert!(plot_of(&tris[tris.len() - 3]) != plot_of(&tris[tris.len() - 2]));
        let mut physics = world(tris.clone());
        assert!(physics.plots() > 20, "in {} plots", physics.plots());
        let tried = |physics: &mut Physics, what: &str| {
            // (Midway along a strip: over a corner of the wall's triangles
            // on the edge, Rapier has it wrong in any mesh.)
            for z in [-18.0, -10.0, -6.0, -2.0, 2.0, 6.0, 14.0] {
                let on = crate_at(physics, Vec3::new(-0.1, 0.5, z), 1.0);
                let off = crate_at(physics, Vec3::new(0.12, 0.5, z + 1.5), 1.0);
                run(physics, 3.0);
                assert!(at(physics, on).distance(Vec3::new(-0.1, 0.5, z)) < 0.03, "{what}, at z {z}: fell although mostly on the ledge: {}", at(physics, on));
                assert!(at(physics, off).y < -1.4 && at(physics, off).x > 0.0, "{what}, at z {z}: didn't fall off: {}", at(physics, off));
                physics.remove(on);
                physics.remove(off);
            }
        };
        tried(&mut physics, "as made");
        // And the same with every plot made again, as when it's changed.
        let mut world = CollisionWorld::new(tris, 4.0);
        plots_over(Vec2::splat(-20.0), Vec2::splat(20.0)).for_each(|plot| physics.remake_plot(plot, &mut world));
        tried(&mut physics, "made again");
    }

    #[test]
    fn nothing_rests_on_a_lip() {
        // A plot's mesh of a floor, with another floor beside it given as
        // a lip (a whole one, for a crate to try): a crate dropped on its
        // own floor comes to rest there, one dropped on the lip falls
        // through it. Made first with both floors its own, both hold; and
        // again after, when the lip's been a lip.
        let p = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let own = [[p(-6.0, -3.0), p(-6.0, 3.0), p(0.0, 3.0)], [p(-6.0, -3.0), p(0.0, 3.0), p(0.0, -3.0)]];
        let lip = [[p(0.0, -3.0), p(0.0, 3.0), p(6.0, 3.0)], [p(0.0, -3.0), p(6.0, 3.0), p(6.0, -3.0)]];
        let all = [own[0], own[1], lip[0], lip[1]];
        let mut physics = Physics::new();
        for (own, held) in [(4, true), (2, false), (4, true), (2, false)] {
            physics.put_plot(false, IVec2::ZERO, plot_collider(&all, own));
            assert_eq!(physics.plots(), 1);
            let (on, over) = (crate_at(&mut physics, Vec3::new(-3.0, 1.0, 0.0), 1.0), crate_at(&mut physics, Vec3::new(3.0, 1.0, 0.0), 1.0));
            run(&mut physics, 2.0);
            assert!((at(&physics, on).y - 0.5).abs() < 0.02, "{own} its own: on its floor, at {}", at(&physics, on));
            assert_eq!((at(&physics, over).y - 0.5).abs() < 0.02, held, "{own} its own: on the other, at {}", at(&physics, over));
            physics.remove(on);
            physics.remove(over);
        }
    }

    #[test]
    fn crates_slide_from_plot_to_plot_as_over_any_floor() {
        // Ice set sliding across a floor, of two triangles and of many:
        // from one plot's mesh onto the next's (and by a corner where four
        // meet), it stays flat on the floor, keeps to its line, and slows
        // down evenly, as it does in the middle of one.
        let big = |half: f32| {
            let p = |x: f32, z: f32| Vec3::new(x, 0.0, z);
            vec![[p(-half, -half), p(-half, half), p(half, half)], [p(-half, -half), p(half, half), p(half, -half)]]
        };
        for (name, tris, plots) in [("two triangles", big(40.0), 2), ("many", floor(40, 1.0, 0.0), 100)] {
            let mut physics = world(tris);
            assert_eq!(physics.plots(), plots, "{name}");
            let slide = |physics: &mut Physics, from: Vec3, vel: Vec3, seconds: f32| {
                let b = physics.add(Shape::Box(Vec3::ONE), Stuff::Ice, from, Quat::IDENTITY);
                run(physics, 0.5);
                physics.set_motion(b, from, Quat::IDENTITY, vel, Vec3::ZERO);
                let (mut was, mut worst) = (vel, (0.0f32, 0.0f32, 0.0f32));
                for _ in 0..(seconds / DT) as usize {
                    physics.step(DT);
                    let v = physics.world.bodies.get(b).unwrap().linvel();
                    let p = at(physics, b);
                    // (How far off the floor, how far over, and the
                    // sharpest change of speed in a step.)
                    worst = (worst.0.max((p.y - 0.5).abs()), worst.1.max(tilt(physics, b)), worst.2.max((v - was).length()));
                    was = v;
                }
                let end = at(physics, b);
                physics.remove(b);
                (end, was, worst)
            };
            // Within one plot, for what's usual; then onto the next and
            // the one after, along x and slantwise.
            let (_, _, usual) = slide(&mut physics, Vec3::new(1.0, 0.5, 4.3), Vec3::new(20.0, 0.0, 0.0), 0.25);
            for (from, vel) in [(Vec3::new(-14.0, 0.5, 4.3), Vec3::new(20.0, 0.0, 0.0)), (Vec3::new(-15.0, 0.5, -15.3), Vec3::new(14.0, 0.0, 14.0))] {
                let (end, v, worst) = slide(&mut physics, from, vel, 2.0);
                let along = vel.normalize();
                let gone = end - from;
                assert!(gone.dot(along) > 1.5 * PLOT, "{name}: only got {gone} from {from}");
                // (Half over one mesh and half over the next for a long way,
                // as along the line between the two triangles, it's turned a
                // touch: a hand's breadth off its line in twenty metres, where
                // in one mesh it'd be a hair.)
                assert!((gone - along * gone.dot(along)).length() < 0.25 && v.normalize_or_zero().dot(along) > 0.9995, "{name}: off its line: gone {gone}, going {v}");
                assert!(worst.0 < 0.01 && worst.1 < 0.01, "{name}: {} m off the floor, tilted {}", worst.0, worst.1);
                assert!(worst.2 < usual.2 * 1.5 + 0.02, "{name}: jolted by {} m/s in a step ({} is usual)", worst.2, usual.2);
            }
        }
    }

    #[test]
    fn a_plot_made_again_has_the_world_as_it_is_now_and_the_rest_are_left_be() {
        // A floor, then a square of it sunk a metre: the plots there made
        // again, a crate dropped over it lands a metre down, one dropped
        // beside it where the floor always was; a mesh is put in for no
        // plot that had one, and where everything's taken out, the plot's
        // goes.
        let tris = floor(20, 1.0, 0.0);
        let mut world = CollisionWorld::new(tris.clone(), 4.0);
        let mut physics = Physics::new();
        physics.set_world(&tris);
        let (plots, meshes) = (physics.plots(), physics.world.colliders.len());
        let (lo, hi) = (Vec2::new(3.0, 3.0), Vec2::new(9.0, 9.0));
        let within = |t: &[Vec3; 3]| t.iter().all(|p| p.xz().cmpge(lo).all() && p.xz().cmple(hi).all());
        for (i, t) in tris.iter().enumerate().filter(|(_, t)| within(t)) {
            world.set_triangle(i as u32, t.map(|p| p - Vec3::Y));
        }
        plots_over(lo, hi).for_each(|plot| physics.remake_plot(plot, &mut world));
        assert_eq!((physics.plots(), physics.world.colliders.len()), (plots, meshes));
        let (sunk, beside) = (crate_at(&mut physics, Vec3::new(6.0, 1.0, 6.0), 1.0), crate_at(&mut physics, Vec3::new(-6.0, 1.0, 6.0), 1.0));
        run(&mut physics, 3.0);
        assert!((at(&physics, sunk).y + 0.5).abs() < 0.02 && (at(&physics, beside).y - 0.5).abs() < 0.02, "{} and {}", at(&physics, sunk), at(&physics, beside));
        for (i, _) in tris.iter().enumerate() {
            world.remove_triangle(i as u32);
        }
        plots_over(Vec2::splat(-20.0), Vec2::splat(20.0)).for_each(|plot| physics.remake_plot(plot, &mut world));
        assert_eq!(physics.plots(), 0);
        run(&mut physics, 1.0);
        assert!(at(&physics, sunk).y < -3.0 && at(&physics, beside).y < -3.0, "{} and {}", at(&physics, sunk), at(&physics, beside));
    }

    #[test]
    fn what_stands_on_its_own_has_meshes_of_its_own_that_the_ground_made_again_leaves_be() {
        // A floor, and over one plot of it a platform 2 m up that's tagged
        // as standing on its own (as a building's triangles are): a mesh
        // for the floor there and another for the platform.
        let ground = floor(20, 1.0, 0.0);
        let p = |x: f32, z: f32| Vec3::new(x, 2.0, z);
        let platform = vec![[p(1.0, 1.0), p(1.0, 7.0), p(7.0, 7.0)], [p(1.0, 1.0), p(7.0, 7.0), p(7.0, 1.0)]];
        let mut world = CollisionWorld::new(ground.iter().chain(&platform).copied().collect(), 4.0);
        world.tag_range(ground.len() as u32..ground.len() as u32 + 2, APART + 3);
        let (rest, own) = world.still_apart(APART);
        assert_eq!((rest.len(), own.len()), (ground.len(), 2));
        let mut physics = Physics::new();
        physics.put_world(world_colliders(&rest));
        physics.put_apart(world_colliders(&own));
        let corners = |plots: &std::collections::HashMap<IVec2, ColliderHandle>, physics: &Physics| plots.get(&IVec2::ZERO).map(|h| physics.world.colliders[*h].shape().as_trimesh().unwrap().indices().len());
        let floor_there = corners(&physics.plots, &physics);
        assert!(physics.apart.len() == 1 && corners(&physics.apart, &physics) == Some(2) && floor_there.is_some_and(|n| n > 2), "{floor_there:?}");
        // A crate dropped over it lands on the platform; one beside it, on
        // the floor.
        let (on, beside) = (crate_at(&mut physics, Vec3::new(4.0, 3.0, 4.0), 1.0), crate_at(&mut physics, Vec3::new(-4.0, 3.0, 4.0), 1.0));
        run(&mut physics, 3.0);
        assert!((at(&physics, on).y - 2.5).abs() < 0.02 && (at(&physics, beside).y - 0.5).abs() < 0.02, "{} and {}", at(&physics, on), at(&physics, beside));
        // The floor's mesh made again there: as it was, the platform's none
        // of it; and the platform's own, likewise. The platform taken out
        // and its own made again: gone, and the crate's on the floor.
        let meshes = physics.world.colliders.len();
        physics.remake_plot(IVec2::ZERO, &mut world);
        assert_eq!((corners(&physics.plots, &physics), corners(&physics.apart, &physics), physics.world.colliders.len()), (floor_there, Some(2), meshes));
        physics.remake_apart(IVec2::ZERO, &mut world);
        assert_eq!((corners(&physics.plots, &physics), corners(&physics.apart, &physics)), (floor_there, Some(2)));
        for i in ground.len() as u32..ground.len() as u32 + 2 {
            world.remove_triangle(i);
        }
        physics.remake_apart(IVec2::ZERO, &mut world);
        assert!(physics.apart.is_empty() && corners(&physics.plots, &physics) == floor_there);
        physics.wake_over(Vec2::splat(-10.0), Vec2::splat(10.0));
        run(&mut physics, 3.0);
        assert!((at(&physics, on).y - 0.5).abs() < 0.02, "{}", at(&physics, on));
    }

    #[test]
    fn a_plots_mesh_has_a_lip_of_each_face_of_another_plot_that_meets_one_of_its_own_at_an_angle() {
        // A floor's edge (in one plot) and the wall under it (in the next):
        // each has a lip of the other, along the edge they share, in its
        // plane and facing as it does, no further into it than a lip goes.
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let floor = [p(7.0, 0.0, 1.0), p(7.0, 0.0, 5.0), p(9.0, 0.0, 3.0)];
        let wall = [p(9.0, 0.0, 3.0), p(7.0, 0.0, 5.0), p(9.5, -6.0, 3.5)];
        let (here, there) = (plot_of(&floor), plot_of(&wall));
        assert!(here == IVec2::ZERO && there == IVec2::X);
        let facing = |t: &[Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]).normalize();
        let lips = seams(&[floor, wall], None);
        assert_eq!(lips.len(), 2);
        for (plot, lip) in &lips {
            let of = if *plot == here { &wall } else { &floor };
            assert!(facing(lip).dot(facing(of)) > 0.9999, "{lip:?} of {of:?}");
            let on_edge = lip.iter().filter(|c| **c == floor[1] || **c == floor[2]).count();
            let reach = lip.iter().map(|c| (*c - floor[1]).cross(floor[2] - floor[1]).length() / floor[2].distance(floor[1])).fold(0.0, f32::max);
            assert!(on_edge == 2 && reach > 0.02 && reach <= LIP + 1e-4, "{lip:?}: {on_edge} corners on the edge, {reach} m into the face");
        }
        // Only the one plot's, asked for it; none for faces level with
        // each other, or in one plot, or sharing no more than a corner; and
        // a small face's lip is all of it.
        assert_eq!(seams(&[floor, wall], Some(there)).iter().map(|(plot, _)| *plot).collect::<Vec<_>>(), [there]);
        let level = [p(9.0, 0.0, 3.0), p(7.0, 0.0, 5.0), p(12.0, 0.2, 9.0)];
        let aside = [p(9.0, 0.0, 3.0), p(9.0, -6.0, 3.0), p(12.0, -6.0, 3.0)];
        assert!(plot_of(&level) != here && seams(&[floor, level], None).is_empty() && seams(&[floor, aside], None).is_empty());
        let near = [p(7.0, 0.0, 1.0), p(9.0, 0.0, 3.0), p(7.5, -3.0, 1.5)];
        assert!(plot_of(&near) == here && seams(&[floor, near], None).is_empty());
        assert_eq!(lip(&[p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.5, 0.0, 0.03)], 0)[2], p(0.5, 0.0, 0.03));
        // A world's meshes are the same made all at once and made again a
        // plot at a time: as many triangles in each.
        let mut tris = block(Vec3::new(-11.0, 0.0, -9.0), Vec3::new(5.0, 3.0, 13.0));
        tris.extend(super::tests::floor(20, 1.0, 0.0));
        let count = |physics: &Physics| {
            let mut all: Vec<(IVec2, usize)> = physics.plots.iter().map(|(plot, h)| (*plot, physics.world.colliders[*h].shape().as_trimesh().unwrap().indices().len())).collect();
            all.sort_by_key(|(plot, _)| (plot.x, plot.y));
            all
        };
        let mut physics = world(tris.clone());
        let made = count(&physics);
        assert!(made.iter().map(|(_, n)| n).sum::<usize>() > tris.len(), "no lips among {made:?}");
        // (And which of them are lips is known, where there are any.)
        let lipped = physics.plots.values().filter(|h| physics.world.colliders[**h].user_data != 0).count();
        assert!(lipped > 4 && lipped < physics.plots(), "{lipped} of {} with lips", physics.plots());
        let mut world = CollisionWorld::new(tris, 4.0);
        plots_over(Vec2::splat(-20.0), Vec2::splat(20.0)).for_each(|plot| physics.remake_plot(plot, &mut world));
        assert_eq!(count(&physics), made);
    }

    #[test]
    fn crates_hold_on_gentle_slopes_and_slide_down_steep_ones() {
        for (deg, slides) in [(20.0f32, false), (40.0, true)] {
            let (s, c) = deg.to_radians().sin_cos();
            let p = |x: f32, z: f32| Vec3::new(x * c, x * s, z);
            let mut physics = world(vec![[p(-6.0, -3.0), p(-6.0, 3.0), p(6.0, 3.0)], [p(-6.0, -3.0), p(6.0, 3.0), p(6.0, -3.0)]]);
            let rot = Quat::from_rotation_z(deg.to_radians());
            let start = rot * Vec3::new(0.0, 0.5 + 0.001, 0.0);
            let b = physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, start, rot);
            run(&mut physics, 2.0);
            let moved = at(&physics, b).distance(start);
            assert_eq!(moved > 0.5, slides, "{deg}°: moved {moved} m to {}", at(&physics, b));
            assert!(slides || moved < 0.05, "crept {moved} m down a {deg}° slope");
        }
    }

    #[test]
    fn fast_crates_dont_go_through_walls() {
        // A 0.36 m wall across x = 5 on a floor.
        let mut tris = block(Vec3::new(4.82, 0.0, -5.0), Vec3::new(5.18, 3.0, 5.0));
        tris.extend(floor(8, 1.0, 0.0));
        for size in [0.3, 1.0] {
            let mut physics = world(tris.clone());
            let b = crate_at(&mut physics, Vec3::new(0.0, 1.0, 0.0), size);
            physics.world.bodies[b].set_linvel(Vec3::new(45.0, 2.0, 0.0), true);
            run(&mut physics, 2.0);
            assert!(at(&physics, b).x < 4.82, "size {size}: went through to {}", at(&physics, b));
        }
    }

    #[test]
    fn crates_rest_on_glass_and_fall_when_it_breaks() {
        // A 3 m pane laid flat 2 m up, over a floor; a crate thrown at
        // another one stood on edge.
        let mut physics = world(floor(6, 1.0, 0.0));
        let pane = |centre: Vec3, along: Vec3, up: Vec3| Pane { centre, along, up, normal: along.cross(up).normalize() };
        let (flat, upright) = (pane(Vec3::Y * 2.0, Vec3::X * 1.5, Vec3::Z * 1.5), pane(Vec3::new(4.0, 1.5, 0.0), Vec3::Z * 1.5, Vec3::Y * 1.5));
        physics.put_panes(&[flat, upright]);
        let on = crate_at(&mut physics, Vec3::new(0.2, 2.6, -0.1), 1.0);
        let thrown = crate_at(&mut physics, Vec3::new(2.0, 1.5, 0.0), 0.5);
        physics.world.bodies[thrown].set_linvel(Vec3::X * 12.0, true);
        run(&mut physics, 4.0);
        let asleep = physics.world.bodies[on].is_sleeping();
        assert!((at(&physics, on).y - 2.51).abs() < 0.03 && asleep, "not resting on the glass: {}", at(&physics, on));
        assert!(at(&physics, thrown).x < 3.75, "went through the glass to {}", at(&physics, thrown));
        // Broken, what had gone to sleep on it wakes and falls to the floor.
        physics.break_pane(0);
        run(&mut physics, 2.0);
        assert!((at(&physics, on).y - 0.5).abs() < 0.03, "didn't fall to the floor: {}", at(&physics, on));
    }

    #[test]
    fn crates_land_on_two_faced_floors_and_in_mazes() {
        // A floor with its underside back to back with it, as in 2D mazes.
        let mut tris = floor(6, 1.0, 0.0);
        tris.extend(floor(6, 1.0, 0.0).into_iter().map(|[a, b, c]| [a, c, b]));
        let mut physics = world(tris);
        let rot = Quat::from_euler(EulerRot::YXZ, 0.4, 0.5, 0.3);
        let b = physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, Vec3::new(0.2, 1.5, 0.1), rot);
        run(&mut physics, 4.0);
        assert!(still(&physics, b) && tilt(&physics, b) < 0.02 && (at(&physics, b).y - 0.5).abs() < 0.02, "{}", at(&physics, b));

        use crate::build::{BuildParams, build};
        use crate::geometry::{Dim, GenParams, Honeycomb, Orientation, Tiling, generate};
        use crate::maze::{Algorithm, Maze};
        for tiling in [Tiling::Square, Tiling::Hexagonal] {
            let (honeycomb, orientation) = (Honeycomb::default(), Orientation::Upright);
            let params = GenParams { dim: Dim::Two, tiling, honeycomb, orientation, size: [5, 1, 5], cell_size: 4.0 };
            let maze = Maze::generate(generate(&params), Algorithm::Backtracker, 0.3, 7);
            let bp = BuildParams { shrink: 0.82, wall_height: 3.0, ceiling: false, texture_size: 1.6, edge_width: 0.4 };
            let mut physics = world(build(&maze, &bp).collision);
            let bodies: Vec<RigidBodyHandle> = maze.geo.cells.iter().take(8).enumerate().map(|(k, c)| {
                let rot = Quat::from_euler(EulerRot::YXZ, k as f32, 0.3 * k as f32, 0.2);
                physics.add(Shape::Box(Vec3::splat(0.8)), Stuff::Crate, Vec3::new(c.center.x, 2.0, c.center.z), rot)
            }).collect();
            run(&mut physics, 5.0);
            for (k, &b) in bodies.iter().enumerate() {
                let p = at(&physics, b);
                assert!(still(&physics, b) && tilt(&physics, b) < 0.02 && (p.y - 0.4).abs() < 0.02, "{tiling:?} crate {k}: {p} tilt {}", tilt(&physics, b));
            }
        }
    }

    #[test]
    fn every_shape_comes_to_rest_on_the_floor() {
        let shapes = [
            Shape::Ball(0.4),
            Shape::Capsule(0.3, 0.8),
            Shape::Cylinder(0.4, 0.6),
            Shape::Cone(0.4, 0.8),
            Shape::Wedge(Vec3::new(1.0, 0.5, 2.0)),
            Shape::Box(Vec3::new(2.0, 0.1, 0.3)),
        ];
        for (k, shape) in shapes.into_iter().enumerate() {
            let mut physics = world(floor(10, 1.0, 0.0));
            let b = physics.add(shape, Stuff::Wood, Vec3::new(0.0, 2.0, 0.0), Quat::from_rotation_x(0.2 * k as f32));
            run(&mut physics, 8.0);
            let p = at(&physics, b);
            let reach = match shape {
                Shape::Ball(r) => r,
                _ => shape.form().1.length(),
            };
            assert!(p.y > 0.0 && p.y < reach + 0.05 && p.length() < 30.0, "{shape:?} at {p}");
            // Its solid as the characters see it matches.
            let solid = physics.solid(b, shape).expect("there");
            assert!(solid.pos == p && (solid.mass - shape.volume() * Stuff::Wood.density()).abs() < 0.02 * solid.mass, "{shape:?}: {solid:?}");
        }
    }

    #[test]
    fn frozen_props_stay_where_they_are() {
        let mut physics = world(floor(10, 2.0, 0.0));
        let frozen = crate_at(&mut physics, Vec3::new(0.0, 3.0, 0.0), 1.0);
        let on_it = crate_at(&mut physics, Vec3::new(0.2, 5.0, 0.1), 0.8);
        physics.freeze(frozen, true);
        for k in 0..180 {
            if k == 60 {
                physics.kick(frozen, Vec3::new(0.5, 3.0, 0.0), Vec3::X * 500.0);
            }
            physics.step(DT);
        }
        assert!(at(&physics, frozen).distance(Vec3::new(0.0, 3.0, 0.0)) < 1e-5 && physics.frozen(frozen), "moved to {}", at(&physics, frozen));
        assert!((at(&physics, on_it).y - 3.9).abs() < 0.03, "the one on it at {}", at(&physics, on_it));
        physics.freeze(frozen, false);
        run(&mut physics, 3.0);
        assert!((at(&physics, frozen).y - 0.5).abs() < 0.03 && at(&physics, on_it).y < 1.5, "let go, at {} and {}", at(&physics, frozen), at(&physics, on_it));
    }

    #[test]
    fn a_joint_swapped_onto_another_body_holds_that_one_instead() {
        // A stand-in roped to a heavy block, the rope swapped onto a box
        // lying on the floor (as onto a ragdoll's root, its creature lying
        // limp): the block set going drags the box after it, the rope no
        // longer than it was, the stand-in left where it was; swapped back,
        // the rope holds the stand-in again.
        let mut physics = world(floor(20, 2.0, 0.0));
        let settings = JointSettings::default();
        let block = physics.add(Shape::Box(Vec3::ONE), Stuff::Steel, Vec3::new(3.0, 0.5, 0.0), Quat::IDENTITY);
        let root = physics.add_limb(Vec3::new(0.0, 0.3, 0.0), Quat::IDENTITY, Vec3::new(0.3, 0.2, 0.2), 20.0, Vec3::ZERO);
        let stand_in = physics.add_stand_in(Vec3::new(0.0, 0.5, 0.0), Quat::IDENTITY, 80.0);
        run(&mut physics, 0.3);
        let rope = physics
            .join(Joint::Rope, End { body: stand_in, point: Vec3::new(0.0, 0.5, 0.0), normal: Vec3::X }, End { body: block, point: Vec3::new(2.5, 0.5, 0.0), normal: Vec3::NEG_X }, &settings)
            .expect("roped");
        let seen = physics.world.bodies[root].position().inv_mul(physics.world.bodies[stand_in].position());
        let copy = physics.swap_joint(rope, |b| (b == stand_in).then_some((root, seen))).expect("swapped");
        let mut furthest = 0.0f32;
        for _ in 0..60 {
            physics.world.bodies[block].set_linvel(Vec3::X * 8.0, true);
            physics.step(DT);
            let (a, b) = physics.joint_ends(copy).expect("still tied");
            furthest = furthest.max(a.distance(b));
        }
        assert!(furthest < 2.6 && at(&physics, root).x > 4.0, "{furthest} m apart, the box at {}", at(&physics, root));
        assert!(at(&physics, stand_in).distance(Vec3::new(0.0, 0.5, 0.0)) < 0.01, "the stand-in went to {}", at(&physics, stand_in));
        physics.unswap_joint(rope, copy);
        assert!(physics.world.impulse_joints.get(copy).is_none() && physics.world.impulse_joints.get(rope).is_some_and(|j| j.data.is_enabled()));
        for _ in 0..10 {
            physics.world.bodies[block].set_linvel(Vec3::X * 8.0, true);
            physics.step(DT);
        }
        assert!(at(&physics, stand_in).x > 1.0, "the stand-in left at {}", at(&physics, stand_in));
    }

    #[test]
    fn joints_hold_things_together() {
        let mut physics = world(floor(20, 2.0, 0.0));
        let settings = JointSettings::default();
        // A crate hung from the world on a 2 m rope swings below where it's
        // tied, no further away.
        let hung = crate_at(&mut physics, Vec3::new(3.0, 6.0, 0.0), 0.5);
        let ground = physics.ground;
        let top = End { body: ground, point: Vec3::new(1.0, 6.25, 0.0), normal: Vec3::NEG_Y };
        let tied = End { body: hung, point: Vec3::new(3.0, 6.25, 0.0), normal: Vec3::Y };
        let rope = physics.join(Joint::Rope, tied, top, &settings).expect("roped");
        let mut furthest = 0.0f32;
        for _ in 0..240 {
            physics.step(DT);
            let (a, b) = physics.joint_ends(rope).expect("still tied");
            furthest = furthest.max(a.distance(b));
        }
        assert!(furthest < 2.08 && at(&physics, hung).y > 3.5, "pulled {furthest} m from where it's tied, at {}", at(&physics, hung));

        // Two crates welded: lifting one by a kick lifts the other.
        let a = crate_at(&mut physics, Vec3::new(-5.0, 0.5, 0.0), 1.0);
        let b = crate_at(&mut physics, Vec3::new(-6.0, 0.5, 0.0), 1.0);
        run(&mut physics, 0.5);
        let face = Vec3::new(-5.5, 0.5, 0.0);
        physics.join(Joint::Weld, End { body: a, point: face, normal: Vec3::NEG_X }, End { body: b, point: face, normal: Vec3::X }, &settings);
        physics.kick(a, Vec3::new(-5.0, 0.5, 0.0), Vec3::Y * 300.0);
        let mut highest = 0.0f32;
        for _ in 0..30 {
            physics.step(DT);
            highest = highest.max(at(&physics, b).y);
        }
        assert!(highest > 1.0 && (at(&physics, a) - at(&physics, b)).length() < 1.05, "the other only got to {highest}");

        // A wheel on a motor, on an axle out of a frozen block's side: it
        // turns, about that axle, and stays on it.
        let block = crate_at(&mut physics, Vec3::new(8.0, 3.0, 0.0), 1.0);
        physics.freeze(block, true);
        let wheel = physics.add(Shape::Cylinder(0.5, 0.2), Stuff::Wood, Vec3::new(8.0, 3.0, 4.0), Quat::IDENTITY);
        let rim = End { body: wheel, point: Vec3::new(8.0, 3.1, 4.0), normal: Vec3::Y };
        let side = End { body: block, point: Vec3::new(8.0, 3.0, 0.5), normal: Vec3::Z };
        physics.join(Joint::Motor, rim, side, &settings).expect("on its axle");
        run(&mut physics, 2.0);
        let w = &physics.world.bodies[wheel];
        let spin = w.angvel();
        assert!(spin.z.abs() > 0.8 * settings.motor_speed && Vec2::new(spin.x, spin.y).length() < 0.5, "spinning {spin}");
        assert!(w.translation().distance(Vec3::new(8.0, 3.0, 0.6)) < 0.05, "off its axle at {}", w.translation());
    }

    fn player_at(pos: Vec3, yaw: f32) -> Player {
        let mut p = Player::default();
        p.pos = pos;
        p.yaw = yaw;
        p.mode = MoveMode::Walk;
        p
    }

    /// The player's physics against props: one step of the player, what
    /// that does to the props, then a step of them.
    fn play(physics: &mut Physics, tris: Vec<[Vec3; 3]>, bodies: &[RigidBodyHandle], p: &mut Player, input: MoveInput, seconds: f32, apart: bool) {
        let mut cw = CollisionWorld::new(tris, 1.0);
        let settings = crate::PlayerSettings::default();
        let me = physics.add_mover(Mover::Character { half: HALF, radius: RADIUS, cylinder: false });
        physics.place(me, p.pos, p.frame.0);
        let shape = |b: RigidBodyHandle| physics_shape(physics, b);
        let shapes: Vec<Shape> = bodies.iter().map(|&b| shape(b)).collect();
        for _ in 0..(seconds / DT) as usize {
            *cw.boxes_mut() = bodies.iter().zip(&shapes).filter_map(|(&b, &s)| physics.solid(b, s)).collect();
            player::step(p, &mut cw, &settings, input, DT);
            press(physics, &p.touches, p.up(), |k| bodies.get(k as usize).copied(), CHARACTER_MASS, PUSH_FORCE, DT);
            physics.move_to(me, p.pos, p.frame.0);
            physics.step(DT);
            for b in bodies {
                physics.clear_pushes(*b);
            }
            for (&b, &s) in bodies.iter().zip(&shapes).filter(|_| apart) {
                let Some(solid) = physics.solid(b, s) else { continue };
                let (ps, pb) = closest_segment_box(p.pos - Vec3::Y * HALF, p.pos + Vec3::Y * HALF, &solid);
                assert!(ps.distance(pb) > RADIUS - 0.05, "player inside the prop: {} vs {solid:?}", p.pos);
            }
        }
    }

    #[test]
    fn small_props_walked_over_arent_shot_out_from_underfoot() {
        for stuff in [Stuff::Wood, Stuff::Steel] {
            for size in [0.08f32, 0.15, 0.25, 0.4] {
                for off in [0.0f32, 0.12, 0.25] {
                    let mut physics = world(floor(16, 1.0, 0.0));
                    let shape = Shape::Box(Vec3::splat(size));
                    let b = physics.add(shape, stuff, Vec3::new(2.0, size * 0.5, off), Quat::IDENTITY);
                    run(&mut physics, 0.5);
                    let mut p = player_at(Vec3::new(0.0, HALF + RADIUS, 0.0), -std::f32::consts::FRAC_PI_2);
                    let mut cw = CollisionWorld::new(floor(16, 1.0, 0.0), 1.0);
                    let settings = crate::PlayerSettings::default();
                    let me = physics.add_mover(Mover::Character { half: HALF, radius: RADIUS, cylinder: false });
                    physics.place(me, p.pos, p.frame.0);
                    let (mut fastest, mut spin) = (0.0f32, 0.0f32);
                    for _ in 0..150 {
                        *cw.boxes_mut() = physics.solid(b, shape).into_iter().collect();
                        player::step_eased(&mut p, &mut cw, &settings, MoveInput { dir: Vec2::Y, ..default() }, 0.0, DT);
                        press(&mut physics, &p.touches, p.up(), |_| Some(b), CHARACTER_MASS, PUSH_FORCE, DT);
                        physics.move_to(me, p.pos, p.frame.0);
                        physics.step(DT);
                        physics.clear_pushes(b);
                        let body = &physics.world.bodies[b];
                        (fastest, spin) = (fastest.max(body.linvel().length()), spin.max(body.angvel().length()));
                    }
                    // No faster than it's walked into (kicked along, at
                    // most), still on the floor, and the walker got by.
                    let what = format!("{stuff:?} {size} m, {off} m off the way: {fastest} m/s, {spin} rad/s, at {}", at(&physics, b));
                    assert!(fastest < 1.1 * settings.walk_speed.max(5.0) && spin < 40.0, "{what}");
                    assert!((at(&physics, b).y - size * 0.5).abs() < 0.02, "{what}");
                }
            }
        }
    }

    /// The shape of a crate made by these tests (all boxes).
    fn physics_shape(physics: &Physics, b: RigidBodyHandle) -> Shape {
        let c = physics.world.bodies[b].colliders()[0];
        let half = physics.world.colliders[c].shape().as_cuboid().map_or(Vec3::splat(0.5), |c| c.half_extents);
        Shape::Box(half * 2.0)
    }

    #[test]
    fn players_stand_on_crates_and_push_them() {
        // Dropped onto a crate: lands on top, and it stays put.
        let mut physics = world(floor(16, 1.0, 0.0));
        let b = crate_at(&mut physics, Vec3::new(0.0, 0.5, 0.0), 1.0);
        let mut p = player_at(Vec3::new(0.1, 2.5, 0.1), 0.0);
        play(&mut physics, floor(16, 1.0, 0.0), &[b], &mut p, MoveInput::default(), 1.5, true);
        let on_top = (p.pos.y - (1.0 + HALF + RADIUS)).abs() < 0.03;
        assert!(p.grounded && p.ground_body == Some(0) && on_top, "{} {:?}", p.pos, p.ground_body);
        assert!(at(&physics, b).distance(Vec3::new(0.0, 0.5, 0.0)) < 0.03, "the crate moved to {}", at(&physics, b));

        // Walking into one along x pushes it along.
        let mut physics = world(floor(16, 1.0, 0.0));
        let b = crate_at(&mut physics, Vec3::new(1.5, 0.5, 0.0), 1.0);
        let mut p = player_at(Vec3::new(0.0, HALF + RADIUS, 0.0), -std::f32::consts::FRAC_PI_2);
        play(&mut physics, floor(16, 1.0, 0.0), &[b], &mut p, MoveInput { dir: Vec2::Y, ..default() }, 2.5, true);
        let c = at(&physics, b);
        assert!(c.x > 6.0 && c.z.abs() < 0.6 && tilt(&physics, b) < 0.1, "barely moved: {c}");
        assert!(p.pos.x > 4.5, "the player didn't keep up: {}", p.pos);
    }

    #[test]
    fn walking_into_a_warp_with_a_crate_against_its_far_end_shoves_the_crate_away_from_it() {
        // A door's ends on a floor, in at the one at the origin facing +z,
        // out of the one at (20, ·, 5) facing +x, a crate stood right up
        // against that one. Walked into: the player's stopped at the
        // opening while the crate's shoved off along the far floor, along
        // +x, then goes through after it and on shoving it.
        let tris = floor(30, 1.0, 0.0);
        let mut physics = world(tris.clone());
        let door = |at: Vec3, front: Vec3| end(at, front, Vec2::new(0.7, 1.1));
        let warps = Warps::with_pairs(&[(door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(20.0, 1.1, 5.0), Vec3::X))]);
        physics.set_warps(&warps);
        let b = crate_at(&mut physics, Vec3::new(20.52, 0.5, 5.0), 1.0);
        run(&mut physics, 0.5);
        let mut cw = CollisionWorld::new(tris, 1.0);
        cw.warps = warps;
        let settings = crate::PlayerSettings::default();
        let mut p = player_at(Vec3::new(0.2, HALF + RADIUS, 2.0), 0.0);
        let (mut first, mut through) = (None, None);
        for k in 0..150 {
            *cw.boxes_mut() = physics.solid(b, Shape::Box(Vec3::ONE)).into_iter().collect();
            player::step(&mut p, &mut cw, &settings, MoveInput { dir: Vec2::Y, ..default() }, DT);
            press(&mut physics, &p.touches, p.up(), |_| Some(b), CHARACTER_MASS, PUSH_FORCE, DT);
            physics.step(DT);
            physics.clear_pushes(b);
            if first.is_none() && at(&physics, b).x > 20.6 {
                first = Some((k, p.pos));
            }
            if through.is_none() && p.warped.is_some() {
                through = Some(k);
            }
        }
        // (Shoved while the player was still this side, only its front
        // through, pressing on it there.)
        let (k, was) = first.expect("never shoved");
        assert!(was.z > 0.0 && was.z < 0.36 && through.is_none_or(|t| t > k), "first shoved at {k} with the player at {was}, through at {through:?}");
        let c = at(&physics, b);
        assert!(through.is_some() && c.x > 23.0 && (c.z - 5.0).abs() < 0.6 && p.pos.x > 21.0, "the crate at {c}, the player at {}", p.pos);
    }

    #[test]
    fn heavy_crates_wont_budge_and_tip_when_stood_on_their_overhang() {
        // A 2 m crate (240 kg) is too heavy to shove far.
        let mut physics = world(floor(10, 1.0, 0.0));
        let b = crate_at(&mut physics, Vec3::new(1.5, 1.0, 0.0), 2.0);
        let mut p = player_at(Vec3::new(0.0, HALF + RADIUS, 0.0), -std::f32::consts::FRAC_PI_2);
        play(&mut physics, floor(10, 1.0, 0.0), &[b], &mut p, MoveInput { dir: Vec2::Y, ..default() }, 2.0, true);
        assert!(at(&physics, b).x < 2.5, "shoved a heavy crate to {}", at(&physics, b));

        // A crate sticking out over a step, stood on at its outer end, tips.
        let mut tris = block(Vec3::new(-6.0, -2.0, -6.0), Vec3::new(0.0, 0.0, 6.0));
        tris.extend(floor(6, 1.0, -2.0));
        let mut physics = world(tris.clone());
        let b = crate_at(&mut physics, Vec3::new(-0.3, 0.5, 0.0), 1.0);
        let mut p = player_at(Vec3::new(0.15, 1.0 + HALF + RADIUS + 0.05, 0.0), 0.0);
        play(&mut physics, tris, &[b], &mut p, MoveInput::default(), 2.0, false);
        assert!(at(&physics, b).y < -0.5, "didn't tip under the player's weight: {}", at(&physics, b));
    }

    #[test]
    fn settings_are_as_they_always_were_by_default_and_reach_every_prop() {
        use rapier3d::prelude::{IntegrationParameters, RigidBodyActivation};
        // By default, Rapier's own (but for the step), and props as they
        // were made before there were settings.
        let mut physics = world(floor(6, 1.0, 0.0));
        assert_eq!(physics.world.integration_parameters, IntegrationParameters { dt: STEP, ..default() });
        let old = RigidBodyBuilder::dynamic().ccd_enabled(true).angular_damping(0.05).build();
        let a = crate_at(&mut physics, Vec3::new(0.0, 0.5, 0.0), 1.0);
        let made = |physics: &Physics, h: RigidBodyHandle| {
            let b = &physics.world.bodies[h];
            let s = b.activation();
            (b.linear_damping(), b.angular_damping(), b.is_ccd_enabled(), s.normalized_linear_threshold, s.angular_threshold, s.time_until_sleep)
        };
        let s = RigidBodyActivation::active();
        let then = (old.linear_damping(), old.angular_damping(), old.is_ccd_enabled(), s.normalized_linear_threshold, s.angular_threshold, s.time_until_sleep);
        assert_eq!(made(&physics, a), then);
        // Changed, they reach the solver, the props there are and those to
        // come, but not the vehicles; with sleeping off, what's asleep wakes
        // and stays awake.
        let car = physics.add_vehicle(&[(Vec3::ZERO, Vec3::new(1.0, 0.5, 2.0), Quat::IDENTITY)], None, 1200.0, Vec3::ZERO, Vec3::ONE * 900.0, Vec3::new(0.0, 0.6, 4.0), Quat::IDENTITY);
        let car_then = (physics.world.bodies[car].linear_damping(), physics.world.bodies[car].activation().normalized_linear_threshold);
        run(&mut physics, 3.0);
        assert!(physics.world.bodies[a].is_sleeping(), "never slept");
        let tuned = PhysicsSettings { sleep: false, iterations: 9, coulomb: true, swept: false, linear_damping: 0.5, angular_damping: 2.0, ..default() };
        physics.configure(&tuned);
        let b = crate_at(&mut physics, Vec3::new(3.0, 0.5, 0.0), 1.0);
        let p = &physics.world.integration_parameters;
        assert!(p.num_solver_iterations == 9 && p.friction_model == FrictionModel::Coulomb);
        for h in [a, b] {
            let (going, turning, swept, below, ..) = made(&physics, h);
            assert!(going == 0.5 && turning == 2.0 && !swept && below < 0.0, "{:?}", made(&physics, h));
        }
        assert_eq!((physics.world.bodies[car].linear_damping(), physics.world.bodies[car].activation().normalized_linear_threshold), car_then);
        run(&mut physics, 3.0);
        assert!(!physics.world.bodies[a].is_sleeping() && !physics.world.bodies[b].is_sleeping(), "slept with sleeping off");
        // Back as they were, they're as they were made.
        physics.configure(&PhysicsSettings::default());
        assert_eq!(physics.world.integration_parameters, IntegrationParameters { dt: STEP, ..default() });
        assert_eq!(made(&physics, b), then);
        // The page's buttons: everything put to sleep (the vehicle too),
        // and woken again.
        physics.rouse(false);
        run(&mut physics, 0.1);
        assert_eq!(physics.awake(), (0, 3));
        physics.rouse(true);
        assert_eq!(physics.awake(), (3, 0));
        // A heap: put to sleep while it's still landing, it stays on the
        // floor (what's still tumbling, Rapier won't put to sleep yet);
        // landed, it all goes to sleep.
        let mut physics = world(floor(16, 1.0, 0.0));
        let place = |k: usize| Vec3::new((k % 4) as f32 * 1.1 - 1.6, 1.0 + (k / 4) as f32 * 1.05, (k % 3) as f32 * 0.3);
        let heap: Vec<RigidBodyHandle> = (0..40).map(|k| crate_at(&mut physics, place(k), 1.0)).collect();
        run(&mut physics, 0.8);
        physics.rouse(false);
        run(&mut physics, 3.0);
        assert!(heap.iter().all(|h| at(&physics, *h).y > 0.45), "fell through the floor");
        run(&mut physics, 3.0);
        physics.rouse(false);
        run(&mut physics, 1.0);
        assert!(heap.iter().all(|h| at(&physics, *h).y > 0.45), "fell through the floor");
        assert_eq!(physics.world.islands.num_active_bodies(), 0);
        // Every setting can be set by its name (as the harness does).
        let names = [
            "sleep", "sleep_speed", "sleep_time", "iterations", "passes", "settle", "coulomb", "stiffness", "world_stiffness", "damping",
            "push_out", "reach", "reuse", "swept", "ccd_steps", "linear_damping", "angular_damping", "readout",
        ];
        for name in names {
            let mut s = PhysicsSettings::default();
            let value = if matches!(name, "sleep" | "reuse" | "swept") { 0.0 } else { 7.0 };
            assert!(s.set(name, value) && s != PhysicsSettings::default(), "{name}");
        }
        assert!(!PhysicsSettings::default().set("weight", 1.0));
    }

    #[test]
    fn box_on_box_contact() {
        let a = Frame::new(Vec3::new(0.1, 0.95, 0.0), Quat::from_rotation_y(0.3), Vec3::splat(0.5));
        let b = Frame::new(Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.5));
        let mut points = Vec::new();
        box_box(&a, &b, &mut points);
        assert!(points.len() >= 4, "{points:?}");
        for p in &points {
            let depth = (p.b - p.a).dot(p.n);
            assert!(p.n.y > 0.999 && (depth - 0.05).abs() < 1e-4, "{p:?}");
        }
    }

    #[test]
    fn a_level_world_falls_by_rapiers_own_gravity_as_it_always_has() {
        // Made, things fall straight down by Rapier's gravity, and the field
        // pulls nothing itself; given masses that pull, Rapier's is off;
        // level again, it's back, and a crate falls just as in a world that
        // was never otherwise, to the last bit.
        let mut physics = world(floor(6, 1.0, 0.0));
        assert!(physics.field().level() && physics.world.gravity == Vec3::NEG_Y * gee());
        let mut was = world(floor(6, 1.0, 0.0));
        was.set_field(Field::new(vec![Mass::ball(Vec3::ZERO, 10.0)]));
        assert_eq!(was.world.gravity, Vec3::ZERO);
        was.set_field(Field::default());
        assert_eq!(was.world.gravity, Vec3::NEG_Y * gee());
        let rot = Quat::from_euler(EulerRot::YXZ, 0.3, 0.2, 0.1);
        let (a, b) = (physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, Vec3::new(0.1, 2.0, 0.0), rot), was.add(Shape::Box(Vec3::ONE), Stuff::Crate, Vec3::new(0.1, 2.0, 0.0), rot));
        for _ in 0..120 {
            physics.step(DT);
            was.step(DT);
            assert!(physics.pulled.is_empty() && physics.pulling == 0.0 && physics.world.bodies[a].user_force() == Vec3::ZERO);
            assert_eq!(physics.pose(a), was.pose(b));
        }
        assert!((at(&physics, a).y - 0.5).abs() < 0.02, "{}", at(&physics, a));
    }

    #[test]
    fn crates_fall_onto_a_ball_from_any_side_and_rest_there_asleep() {
        // Let go of 2 m over its top, its side, its underside and between:
        // each falls straight in towards its middle and comes to rest on it
        // there, upright as it stands there, asleep.
        let r = 10.0;
        let mut physics = planet(r);
        let ways = [Vec3::Y, Vec3::X, Vec3::NEG_Y, Vec3::new(-1.0, -0.6, 0.8).normalize(), Vec3::NEG_Z];
        let bodies: Vec<RigidBodyHandle> = ways.iter().map(|w| physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, *w * (r + 2.0), Quat::from_rotation_arc(Vec3::Y, *w))).collect();
        run(&mut physics, 5.0);
        for (way, b) in ways.iter().zip(&bodies) {
            let p = at(&physics, *b);
            assert!(physics.sleeping(*b), "{way}: still awake at {p}");
            // (Its face on a flat of the ball's: a centimetre or two in, the
            // flats being so many chords of it.)
            assert!((p.length() - (r + 0.5)).abs() < 0.04 && p.normalize().dot(*way) > 0.9995, "{way}: at {p}, {} from the middle", p.length());
            assert!(tilt_from(&physics, *b, *way) < 0.05, "{way}: tilted {}", tilt_from(&physics, *b, *way));
        }
    }

    #[test]
    fn a_stack_on_the_side_of_a_ball_stands() {
        // Four crates one on another out of its side: they stay as they're
        // put (but for settling a few centimetres, leaning a degree or two
        // as the flats under the bottom one do), and go to sleep.
        let r = 10.0;
        let mut physics = planet(r);
        let start = |k: usize| Vec3::new(r + 0.5 + 1.001 * k as f32, 0.05 * k as f32, -0.03 * k as f32);
        let side = Quat::from_rotation_arc(Vec3::Y, Vec3::X);
        let bodies: Vec<RigidBodyHandle> = (0..4).map(|k| physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, start(k), side)).collect();
        run(&mut physics, 6.0);
        for (k, &b) in bodies.iter().enumerate() {
            // (Each as far over as it is high, leaning so.)
            let p = at(&physics, b);
            let over = 0.04 + 0.05 * (k as f32 + 0.5);
            assert!(p.distance(start(k)) < over && tilt_from(&physics, b, Vec3::X) < 0.05, "crate {k} moved from {} to {p}, tilted {}", start(k), tilt_from(&physics, b, Vec3::X));
            assert!(physics.sleeping(b), "crate {k} still awake");
        }
    }

    #[test]
    fn a_crate_between_two_balls_falls_to_the_nearer_and_one_right_between_hardly_moves() {
        // Two balls 10 m round with 10 m between them: let go of nearer
        // either, a crate falls to that one; right between, where their
        // pulls are as strong, it's pulled next to none at first.
        let (a, b) = (Mass::ball(Vec3::ZERO, 10.0), Mass::ball(Vec3::new(30.0, 0.0, 0.0), 10.0));
        let mut tris = globe(a.at, 10.0, 48, false);
        tris.extend(globe(b.at, 10.0, 48, false));
        let mut physics = world(tris);
        physics.set_field(Field::new(vec![a, b]));
        let near_a = crate_at(&mut physics, Vec3::new(13.0, 0.0, 0.0), 1.0);
        let near_b = crate_at(&mut physics, Vec3::new(17.5, 0.0, 1.0), 1.0);
        let between = crate_at(&mut physics, Vec3::new(15.0, 0.0, 0.0), 1.0);
        run(&mut physics, 0.5);
        let moved = at(&physics, between).distance(Vec3::new(15.0, 0.0, 0.0));
        assert!(moved < 0.01, "right between, moved {moved} m in half a second");
        run(&mut physics, 3.5);
        let (pa, pb) = (at(&physics, near_a), at(&physics, near_b));
        assert!((pa.distance(a.at) - 10.5).abs() < 0.05 && pa.x > 10.0, "the one nearer the first is at {pa}");
        assert!((pb.distance(b.at) - 10.5).abs() < 0.05 && pb.x < 20.0, "the one nearer the second is at {pb}");
    }

    #[test]
    fn inside_a_hollow_ball_or_a_bowl_down_is_out_into_its_wall_wherever_that_is() {
        // Inside a hollow ball 30 m round, the field pulls out to its wall
        // from anywhere: a crate let go above the middle falls up to the top
        // of it; one let go anywhere falls straight out to the wall there,
        // and rests there. Nothing goes to the bottom, there being none:
        // the wall's down everywhere. Set rolling, a ball goes on round the
        // inside, on it all the way.
        let r = 30.0;
        let mut physics = world(globe(Vec3::ZERO, r, 32, true));
        physics.set_field(Field::new(vec![Mass { hollow: true, ..Mass::ball(Vec3::ZERO, r) }]));
        let ways = [Vec3::Y, Vec3::new(10.0, -5.0, 3.0).normalize(), Vec3::new(-0.3, 0.2, -1.0).normalize()];
        let crates: Vec<RigidBodyHandle> = ways.iter().map(|w| physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, *w * (r - 3.0), Quat::from_rotation_arc(Vec3::NEG_Y, *w))).collect();
        let from = Vec3::new(0.2, -1.0, 0.5).normalize() * (r - 0.5);
        let ball = physics.add(Shape::Ball(0.5), Stuff::Stone, from, Quat::IDENTITY);
        run(&mut physics, 5.0);
        for (way, b) in ways.iter().zip(&crates) {
            let p = at(&physics, *b);
            assert!((p.length() - (r - 0.5)).abs() < 0.04 && p.normalize().dot(*way) > 0.9995 && physics.sleeping(*b), "{way}: at {p}");
        }
        // (Turning as it would rolling at that speed: about the way out of
        // the wall across the way it goes, over its radius.)
        let from = at(&physics, ball);
        let along = from.any_orthonormal_vector();
        physics.set_motion(ball, from, Quat::IDENTITY, along * 6.0, (-from.normalize()).cross(along) * 12.0);
        let mut off = 0.0f32;
        for _ in 0..180 {
            physics.step(DT);
            off = off.max((at(&physics, ball).length() - (r - 0.5)).abs());
        }
        assert!(off < 0.05 && at(&physics, ball).distance(from) > 10.0, "{off} m off the wall, {} m on", at(&physics, ball).distance(from));
        // In a bowl (the bottom of a ball 30 m round, as far up as 60° from
        // straight down) likewise: a crate let go high on its side, where
        // falling straight down it would slide to the bottom, stays where
        // it's put, its wall being as much down there as at the bottom.
        let angle = std::f32::consts::FRAC_PI_3;
        let bowl: Vec<[Vec3; 3]> = globe(Vec3::ZERO, r, 32, true).into_iter().filter(|t| t.iter().all(|p| p.normalize().dot(Vec3::NEG_Y) > angle.cos() - 0.05)).collect();
        let mut physics = world(bowl);
        let wall = 1.5;
        physics.set_field(Field::new(vec![Mass { core: crate::procedural::pull::Core::Cap { radius: r + wall, angle }, radius: wall, ..Mass::ball(Vec3::ZERO, 1.0) }]));
        let way = Quat::from_rotation_z(55f32.to_radians()) * Vec3::NEG_Y;
        let b = physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, way * (r - 0.51), Quat::from_rotation_arc(Vec3::NEG_Y, way));
        run(&mut physics, 4.0);
        let p = at(&physics, b);
        assert!((p.length() - (r - 0.5)).abs() < 0.04 && p.normalize().dot(way) > 0.9995 && physics.sleeping(b), "on the bowl's side, at {p}");
    }

    #[test]
    fn going_fast_enough_round_a_ball_a_thing_falls_round_it() {
        // Thrown along its surface 3 m up as fast as falls in a circle
        // (v² / r = g), a ball goes round and round at that height; the
        // same in frames of four steps.
        for frame in [DT, 4.0 * DT] {
            let mut physics = planet(10.0);
            let r = 13.0;
            let b = physics.add(Shape::Ball(0.3), Stuff::Wood, Vec3::new(0.0, r, 0.0), Quat::IDENTITY);
            physics.set_motion(b, Vec3::new(0.0, r, 0.0), Quat::IDENTITY, Vec3::X * (gee() * r).sqrt(), Vec3::ZERO);
            let (mut low, mut high, mut round) = (f32::MAX, 0.0f32, 0.0f32);
            let mut was = Vec3::new(0.0, r, 0.0);
            for _ in 0..(5.0 / frame) as usize {
                physics.step(frame);
                let p = at(&physics, b);
                (low, high) = (low.min(p.length()), high.max(p.length()));
                round += was.angle_between(p);
                was = p;
            }
            assert!(low > r - 0.3 && high < r + 0.3 && round > 5.5, "frames of {frame} s: from {low} to {high} m out, {round} radians round");
        }
    }

    #[test]
    fn weightless_frozen_and_sleeping_bodies_stay_put_where_things_fall_to_a_ball() {
        let r = 10.0;
        let mut physics = planet(r);
        // (Half as heavy for falling, it falls half as fast.)
        let half = crate_at(&mut physics, Vec3::new(0.0, 0.0, r + 6.0), 1.0);
        physics.world.bodies[half].set_gravity_scale(0.5, true);
        physics.step(DT);
        let v = physics.world.bodies[half].linvel();
        assert!((v.z + 0.5 * gee() * DT).abs() < 0.01 * gee() * DT, "half as heavy, going {v}");
        physics.remove(half);
        // Weightless over the side, it hangs there.
        let held = crate_at(&mut physics, Vec3::new(r + 4.0, 1.0, 0.0), 1.0);
        physics.world.bodies[held].set_gravity_scale(0.0, true);
        // Frozen over the underside, it stays, and what falls on it rests on
        // it; let go, the two fall the rest of the way.
        let frozen = crate_at(&mut physics, Vec3::new(0.0, -(r + 3.0), 0.0), 1.0);
        let on_it = crate_at(&mut physics, Vec3::new(0.1, -(r + 5.0), 0.0), 0.8);
        physics.freeze(frozen, true);
        // One landed on top goes to sleep and stays as it is.
        let resting = crate_at(&mut physics, Vec3::new(0.0, r + 0.6, 0.0), 1.0);
        run(&mut physics, 3.0);
        assert!(at(&physics, held).distance(Vec3::new(r + 4.0, 1.0, 0.0)) < 1e-4, "weightless, moved to {}", at(&physics, held));
        assert!(at(&physics, frozen) == Vec3::new(0.0, -(r + 3.0), 0.0) && physics.frozen(frozen), "frozen, at {}", at(&physics, frozen));
        assert!((at(&physics, on_it).y + r + 3.9).abs() < 0.03, "the one on it at {}", at(&physics, on_it));
        assert!(physics.sleeping(resting), "still awake");
        let (pose, user) = (physics.pose(resting), physics.world.bodies[resting].user_force());
        run(&mut physics, 2.0);
        assert!(physics.sleeping(resting) && physics.pose(resting) == pose && user == Vec3::ZERO, "woken, or moved");
        // (Asleep, frozen or weightless, it's not even looked at.)
        assert!(physics.pulled.iter().all(|(h, _)| ![resting, frozen, held].contains(h)), "pulled what doesn't fall");
        physics.freeze(frozen, false);
        // (Weightless and still, it fell asleep: let go, it's woken, as
        // the gravity gun lets go of what it held.)
        physics.world.bodies[held].set_gravity_scale(1.0, true);
        physics.world.bodies[held].wake_up(true);
        run(&mut physics, 3.0);
        assert!((at(&physics, frozen).y + r + 0.5).abs() < 0.04 && at(&physics, on_it).y > -(r + 2.0), "let go, at {} and {}", at(&physics, frozen), at(&physics, on_it));
        assert!((at(&physics, held).length() - (r + 0.5)).abs() < 0.04, "weighed again, at {}", at(&physics, held));
    }

    #[test]
    fn vehicles_and_limbs_are_pulled_from_their_first_step() {
        // Made beside a ball, before they've ever stepped (a vehicle's weight
        // is only worked out then, by Rapier): pulled in towards it at
        // once, as hard as anything else.
        let mut physics = planet(10.0);
        let car = physics.add_vehicle(&[(Vec3::ZERO, Vec3::new(1.0, 0.5, 2.0), Quat::IDENTITY)], None, 1200.0, Vec3::ZERO, Vec3::ONE * 900.0, Vec3::new(14.0, 0.0, 0.0), Quat::IDENTITY);
        let limb = physics.add_limb(Vec3::new(0.0, 0.0, -14.0), Quat::IDENTITY, Vec3::new(0.1, 0.3, 0.1), 5.0, Vec3::ZERO);
        let told = [physics.gravity_on(car, DT), physics.gravity_on(limb, DT)];
        physics.step(DT);
        for ((b, inwards), told) in [(car, Vec3::NEG_X), (limb, Vec3::Z)].into_iter().zip(told) {
            let v = physics.world.bodies[b].linvel();
            assert!(v.dot(inwards) > 0.95 * gee() * DT && v.length() < 1.05 * gee() * DT, "going {v}");
            // (As it was told it would be, but for a limb's slowing down.)
            assert!(v.distance(told * DT) < 0.003 * gee() * DT, "going {v}, told {}", told * DT);
        }
        // In a level world, by Rapier's gravity.
        let mut level = Physics::new();
        let car = level.add_vehicle(&[(Vec3::ZERO, Vec3::new(1.0, 0.5, 2.0), Quat::IDENTITY)], None, 1200.0, Vec3::ZERO, Vec3::ONE * 900.0, Vec3::Y * 5.0, Quat::IDENTITY);
        assert_eq!(level.gravity_on(car, DT), Vec3::NEG_Y * gee());
    }

    #[test]
    fn a_character_weighs_down_and_shoves_by_its_own_up() {
        // Stood on the side of a ball (up along x), on a crate there: it
        // weighs the crate down into the ball, by the field there; walked
        // into it from the side, along that side; and the crate under a
        // character standing in it a little isn't driven into the ground.
        let r = 10.0;
        let mut physics = planet(r);
        let side = Quat::from_rotation_arc(Vec3::Y, Vec3::X);
        let b = physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, Vec3::new(r + 0.5, 0.0, 0.0), side);
        run(&mut physics, 2.0);
        let top = Touch { body: 0, point: Vec3::new(r + 1.0, 0.0, 0.0), normal: Vec3::X, speed: 0.0, through: None };
        press(&mut physics, &[top], Vec3::X, |_| Some(b), CHARACTER_MASS, PUSH_FORCE, DT);
        let weight = physics.world.bodies[b].user_force();
        assert!(weight.distance(physics.field().accel(top.point) * CHARACTER_MASS) < 1e-3 && weight.x < -0.99 * CHARACTER_MASS * gee(), "weighed {weight}");
        physics.clear_pushes(b);
        let beside = Touch { body: 0, point: Vec3::new(r + 0.7, 0.5, 0.0), normal: Vec3::Y, speed: 3.0, through: None };
        press(&mut physics, &[beside], Vec3::X, |_| Some(b), CHARACTER_MASS, PUSH_FORCE, DT);
        let v = physics.world.bodies[b].linvel();
        assert!(v.y < -0.5 && v.x.abs() < 0.05, "shoved at {v}");
        // (A character's capsule, stood along z, a few centimetres into the
        // top of a weightless crate over that side: it's not pushed out of
        // the way, as it would be by what's beside it, or under it.)
        let still = physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, Vec3::new(0.0, 0.0, r + 2.0), Quat::from_rotation_arc(Vec3::Y, Vec3::Z));
        physics.world.bodies[still].set_gravity_scale(0.0, true);
        let me = physics.add_mover(Mover::Character { half: HALF, radius: RADIUS, cylinder: false });
        let stood = Quat::from_rotation_arc(Vec3::Y, Vec3::Z);
        let head = Vec3::new(0.0, 0.0, r + 2.5 + HALF + RADIUS - 0.04);
        physics.place(me, head, stood);
        for _ in 0..30 {
            physics.move_to(me, head, stood);
            physics.step(DT);
        }
        assert!(at(&physics, still).distance(Vec3::new(0.0, 0.0, r + 2.0)) < 0.005, "the crate stood on went to {}", at(&physics, still));
    }

    /// A warp's end at `at` facing `front` (stood like a door, its length
    /// up; or lying, its length to the north), `half` its size each way.
    fn end(at: Vec3, front: Vec3, half: Vec2) -> Gate {
        Gate::new(at, crate::procedural::warp::facing(front, Vec3::Y, Vec3::NEG_Z), half)
    }

    /// A floor 12 m across at nought, a wall 2 m thick from x = 5 (its face
    /// to the west), and a pair of warps' ends `half` their size each way:
    /// one lying on the floor in the middle, the other flat on the wall's
    /// face 1.5 m up (open, or a one-way pair's second end: `open`).
    fn hole_by_a_wall(half: Vec2, open: bool) -> Physics {
        let mut tris = floor(6, 1.0, 0.0);
        tris.extend(block(Vec3::new(5.0, 0.0, -6.0), Vec3::new(7.0, 4.0, 6.0)));
        let mut physics = world(tris);
        let (hole, wall) = (end(Vec3::ZERO, Vec3::Y, half), end(Vec3::new(5.0, 1.5, 0.0), Vec3::NEG_X, half));
        let pair = if open { (hole, wall) } else { (wall, Gate { open: false, ..hole }) };
        physics.set_warps(&Warps::with_pairs(&[pair]));
        physics
    }

    /// `seconds` of steps, and every passage through a warp in them.
    fn run_through(physics: &mut Physics, seconds: f32) -> Vec<(RigidBodyHandle, Passage)> {
        let mut went = Vec::new();
        for _ in 0..(seconds / DT).round() as usize {
            physics.step(DT);
            went.extend(physics.warped.iter().copied());
        }
        went
    }

    #[test]
    fn a_crate_dropped_on_a_warp_in_the_floor_comes_out_of_one_on_a_wall() {
        // Dropped from a metre up onto the middle of it: in, out of the
        // wall going away from it, down onto the floor in front of it.
        let mut physics = hole_by_a_wall(Vec2::splat(0.8), true);
        let b = crate_at(&mut physics, Vec3::new(0.1, 1.0, 0.2), 0.6);
        let went = run_through(&mut physics, 3.0);
        let p = at(&physics, b);
        assert!(went.len() == 1 && went[0].0 == b, "{went:?}");
        assert!(p.x < 4.6 && p.x > 1.0 && (p.y - 0.3).abs() < 0.03 && p.z.abs() < 0.5 && still(&physics, b), "came to rest at {p}");
        // Beside it: as ever.
        let mut physics = hole_by_a_wall(Vec2::splat(0.8), true);
        let b = crate_at(&mut physics, Vec3::new(-2.0, 0.3, 0.0), 0.6);
        assert!(run_through(&mut physics, 2.0).is_empty() && at(&physics, b).distance(Vec3::new(-2.0, 0.3, 0.0)) < 0.01);
    }

    #[test]
    fn a_crate_half_over_a_warp_in_the_floor_tips_in_only_once_its_middle_is_over_it() {
        // Its middle 0.2 m beyond the edge: it stays; 0.15 m in from it:
        // it tips in, and through.
        for (x, falls) in [(1.0, false), (-0.65, true)] {
            let mut physics = hole_by_a_wall(Vec2::splat(0.8), true);
            let b = crate_at(&mut physics, Vec3::new(x, 0.3, 0.0), 0.6);
            let went = run_through(&mut physics, 3.0);
            match falls {
                true => assert!(went.iter().any(|w| w.0 == b) && at(&physics, b).x > 1.0, "at {x}: {:?} {}", went, at(&physics, b)),
                false => assert!(went.is_empty() && at(&physics, b).distance(Vec3::new(x, 0.3, 0.0)) < 0.02 && tilt(&physics, b) < 0.02, "at {x}: {}", at(&physics, b)),
            }
        }
    }

    /// Over `seconds` more of steps, the most `b` moved from one frame to
    /// the next (infinite if it went through a warp meanwhile).
    fn most_moved(physics: &mut Physics, b: RigidBodyHandle, seconds: f32) -> f32 {
        let (mut was, mut most) = (at(physics, b), 0.0f32);
        for _ in 0..(seconds / DT).round() as usize {
            physics.step(DT);
            let now = at(physics, b);
            most = if physics.warped.is_empty() { most.max(now.distance(was)) } else { f32::INFINITY };
            was = now;
        }
        most
    }

    #[test]
    fn a_crate_dropped_on_a_warp_whose_far_end_has_a_block_just_beyond_it_stops_in_the_opening() {
        // The hole in the floor that lets out of the wall, a block 0.3 m out
        // from the wall's end (the world's own, or a crate frozen there):
        // a crate a metre across dropped in sinks into the hole only as far
        // as the block lets the part of it that's through go, and rests
        // there, never through and not flung to and fro between the ends.
        // One that only just fits (0.6 m across) isn't sent to and fro
        // either. With the block 1.5 m out, there's room: through as ever.
        for frozen in [false, true] {
            for (size, gap) in [(1.0, 0.3), (0.6, 0.3), (1.0, 1.5)] {
                let mut tris = floor(6, 1.0, 0.0);
                tris.extend(block(Vec3::new(5.0, 0.0, -6.0), Vec3::new(7.0, 4.0, 6.0)));
                let (lo, hi) = (Vec3::new(5.0 - gap - 1.0, 0.0, -2.0), Vec3::new(5.0 - gap, 3.0, 2.0));
                if !frozen {
                    tris.extend(block(lo, hi));
                }
                let mut physics = world(tris);
                if frozen {
                    let stone = physics.add(Shape::Box(hi - lo), Stuff::Stone, (lo + hi) * 0.5, Quat::IDENTITY);
                    physics.freeze(stone, true);
                }
                let (hole, wall) = (end(Vec3::ZERO, Vec3::Y, Vec2::splat(0.8)), end(Vec3::new(5.0, 1.5, 0.0), Vec3::NEG_X, Vec2::splat(0.8)));
                physics.set_warps(&Warps::with_pairs(&[(hole, wall)]));
                let b = crate_at(&mut physics, Vec3::new(0.1, 1.0, 0.2), size);
                let went = run_through(&mut physics, 2.0);
                let p = at(&physics, b);
                let what = format!("{frozen} {size} {gap}: {} through, at {p}", went.len());
                if gap > 1.0 {
                    assert!(went.len() == 1 && p.x > 5.0 - gap && p.x < 5.0, "{what}");
                } else if size < 0.7 {
                    assert!(went.is_empty(), "{what}");
                } else {
                    // (Its bottom some 0.3 m into the hole: as near as a
                    // crate tipped a little on its corner can be.)
                    assert!(went.is_empty() && p.y > -0.05 && p.y < 0.4 && Vec2::new(p.x, p.z).length() < 0.6, "{what}");
                }
                let most = most_moved(&mut physics, b, 1.0);
                assert!(most < 0.01, "{what}: then moved up to {most} m a frame, to {}", at(&physics, b));
            }
        }
    }

    #[test]
    fn what_lies_beyond_a_warps_end_is_kept_from_frame_to_frame_while_nothing_fixed_changes() {
        // A crate resting in a hole in the floor that lets out of a wall with a block just beyond it: what's
        // fixed beyond the end is brought back through it as a mesh for the crate to meet, kept while the
        // ends and what's fixed are as they were. Each frame the world's panes of glass are looked over for
        // new ones (as props::simulate does before the steps), and that alone, with no new pane, counted as
        // what's fixed having changed: the mesh was made again every frame anything was near an end.
        let mut tris = floor(6, 1.0, 0.0);
        tris.extend(block(Vec3::new(5.0, 0.0, -6.0), Vec3::new(7.0, 4.0, 6.0)));
        tris.extend(block(Vec3::new(3.7, 0.0, -2.0), Vec3::new(4.7, 3.0, 2.0)));
        let mut physics = world(tris);
        let (hole, wall) = (end(Vec3::ZERO, Vec3::Y, Vec2::splat(0.8)), end(Vec3::new(5.0, 1.5, 0.0), Vec3::NEG_X, Vec2::splat(0.8)));
        physics.set_warps(&Warps::with_pairs(&[(hole, wall)]));
        crate_at(&mut physics, Vec3::new(0.1, 1.0, 0.2), 1.0);
        let frame = |physics: &mut Physics| {
            physics.more_panes(&[]);
            physics.step(DT);
        };
        for _ in 0..30 {
            frame(&mut physics);
        }
        let shape = |physics: &Physics| {
            let mesh = physics.ghosts.iter().find_map(|g| g.mesh).expect("something beyond the end");
            std::sync::Arc::as_ptr(&physics.world.colliders[mesh].shared_shape().0) as *const ()
        };
        let was = shape(&physics);
        for k in 0..10 {
            frame(&mut physics);
            assert_eq!(shape(&physics), was, "made again in frame {k}");
        }
        // A new pane is something fixed that's changed: made again then.
        let pane = crate::procedural::Pane { centre: Vec3::new(-3.0, 1.0, 0.0), along: Vec3::X, up: Vec3::Y, normal: Vec3::Z };
        physics.more_panes(&[pane]);
        physics.step(DT);
        assert_ne!(shape(&physics), was, "not made again with a new pane up");
    }

    #[test]
    fn a_body_going_too_fast_is_slowed_to_the_most_allowed_and_a_slower_one_let_be() {
        // (What cap_speed does to the one it has to borrow, and that it leaves the other as it is.)
        let mut physics = world(floor(6, 1.0, 0.0));
        let (fast, slow) = (crate_at(&mut physics, Vec3::new(0.0, 5.0, 0.0), 1.0), crate_at(&mut physics, Vec3::new(3.0, 5.0, 0.0), 1.0));
        physics.world.bodies[fast].set_linvel(Vec3::new(90.0, 120.0, 0.0), true);
        physics.world.bodies[slow].set_linvel(Vec3::new(3.0, 4.0, 0.0), true);
        physics.cap_speed(fast, 60.0);
        physics.cap_speed(slow, 60.0);
        let v = physics.world.bodies[fast].linvel();
        assert!((v.length() - 60.0).abs() < 1e-3 && v.normalize().distance(Vec3::new(0.6, 0.8, 0.0)) < 1e-4, "{v}");
        assert_eq!(physics.world.bodies[slow].linvel(), Vec3::new(3.0, 4.0, 0.0));
    }

    #[test]
    fn a_crate_shoved_into_an_end_with_a_wall_just_beyond_the_other_stops_in_the_opening() {
        // A door's ends, the far one with a wall 0.3 m out from it; a crate
        // a metre across slid into the near one: in no further than the wall
        // lets its front go (its middle 0.2 m short of the end), stopped
        // there, never through. With the wall 1.5 m out, through and on to
        // it.
        for (gap, room) in [(0.3, false), (1.5, true)] {
            let mut tris = floor(14, 1.0, 0.0);
            tris.extend(block(Vec3::new(10.0 + gap, 0.0, -3.0), Vec3::new(11.0 + gap, 3.0, 3.0)));
            let mut physics = world(tris);
            let (near, far) = (end(Vec3::new(0.0, 1.0, 0.0), Vec3::Z, Vec2::new(0.8, 1.0)), end(Vec3::new(10.0, 1.0, 0.0), Vec3::X, Vec2::new(0.8, 1.0)));
            physics.set_warps(&Warps::with_pairs(&[(near, far)]));
            let b = crate_at(&mut physics, Vec3::new(0.1, 0.5, 2.0), 1.0);
            let mut went = Vec::new();
            for k in 0..90 {
                if let Some(c) = physics.world.bodies.get_mut(b).filter(|_| went.is_empty() && k < 45) {
                    let v = c.linvel();
                    c.set_linvel(Vec3::new(v.x, v.y, -3.0), true);
                }
                physics.step(DT);
                went.extend(physics.warped.iter().copied());
            }
            let p = at(&physics, b);
            if room {
                assert!(went.len() == 1 && p.x > 10.0 && p.x < 11.5 - 0.49, "{gap}: {went:?} at {p}");
                continue;
            }
            // (Its front no further in than the wall, nor its middle; back a
            // little from it, maybe, shoved and stopped a frame at a time.)
            assert!(went.is_empty() && p.z > 0.2 - 0.03 && p.z < 0.5, "{gap}: {} through, at {p}", went.len());
            let most = most_moved(&mut physics, b, 1.0);
            assert!(most < 0.01, "{gap}: then moved up to {most} m a frame, to {}", at(&physics, b));
        }
    }

    #[test]
    fn a_closed_end_lets_nothing_through_and_is_no_hole() {
        // A one-way pair's second end, on the floor: a crate dropped on it
        // lands on the floor as if it weren't there, to the last bit.
        let mut physics = hole_by_a_wall(Vec2::splat(0.8), false);
        let b = crate_at(&mut physics, Vec3::new(0.1, 1.0, 0.2), 0.6);
        assert!(run_through(&mut physics, 2.0).is_empty());
        let mut none = hole_by_a_wall(Vec2::splat(0.8), false);
        none.set_warps(&Warps::default());
        let c = crate_at(&mut none, Vec3::new(0.1, 1.0, 0.2), 0.6);
        run(&mut none, 2.0);
        assert!(at(&physics, b).y < 0.31 && still(&physics, b), "{}", at(&physics, b));
        assert_eq!(physics.pose(b).map(|(p, q)| (p.to_array(), q.to_array())), none.pose(c).map(|(p, q)| (p.to_array(), q.to_array())));
    }

    #[test]
    fn a_ball_dropped_into_a_floor_that_lets_out_of_the_ceiling_falls_for_ever_but_no_faster_than_a_body_falls() {
        // A warp's end on the floor, its twin over it facing down 6 m up:
        // a ball dropped in keeps falling, faster and faster, round and
        // round, never out of the loop; till it's falling as fast as
        // anything falls, and then no faster.
        let mut physics = world(floor(6, 1.0, 0.0));
        let half = Vec2::splat(1.0);
        physics.set_warps(&Warps::with_pairs(&[(end(Vec3::ZERO, Vec3::Y, half), end(Vec3::Y * 6.0, Vec3::NEG_Y, half))]));
        let b = physics.add(Shape::Ball(0.2), Stuff::Rubber, Vec3::new(0.1, 1.0, -0.15), Quat::IDENTITY);
        let (mut rounds, mut fastest) = (0, 0.0f32);
        for frame in 0..900 {
            physics.step(DT);
            rounds += physics.warped.len();
            let p = at(&physics, b);
            assert!(p.x.abs() < 0.8 && p.z.abs() < 0.8 && p.y > -0.5 && p.y < 6.0, "frame {frame}: out of the loop at {p}");
            fastest = fastest.max(physics.world.bodies[b].linvel().length());
        }
        let v = physics.world.bodies[b].linvel();
        assert!(rounds > 100 && v.y < 0.99 * -FASTEST && fastest <= FASTEST + 0.01, "{rounds} rounds, going {v}, at most {fastest}");
    }

    #[test]
    fn a_falling_frame_dropped_into_a_floor_that_lets_out_of_the_ceiling_falls_round_no_faster_than_a_body_falls() {
        // A framed warp's end that falls, dropped edge on into the loop of
        // another pair (an end on the floor, its twin facing down over it):
        // round and round, as a crate would go, at no more than a body
        // falls, staying in the loop; and one dropped off the edge of the
        // world, falling for ever, no faster either.
        let mut physics = world(floor(6, 1.0, 0.0));
        let loop_ = (end(Vec3::ZERO, Vec3::Y, Vec2::new(0.8, 1.2)), end(Vec3::Y * 6.0, Vec3::NEG_Y, Vec2::new(0.8, 1.2)));
        let half = Vec2::new(0.4, 0.6);
        let (pos, rot) = (Vec3::new(0.0, 2.0, 0.0), crate::procedural::warp::facing(Vec3::X, Vec3::Y, Vec3::NEG_Z));
        let framed = physics.add_warp(pos, rot, half, Some(0.06), true, 7);
        let off = physics.add_warp(Vec3::new(30.0, 2.0, 0.0), rot, half, Some(0.06), true, 8);
        let twin = |id: u64, at: Vec3| Gate { id, ..end(at, Vec3::Y, half) };
        let mut warps = vec![loop_];
        warps.push((twin(7, pos), twin(9, Vec3::new(-20.0, 0.5, 0.0))));
        warps.push((twin(8, Vec3::new(30.0, 2.0, 0.0)), twin(10, Vec3::new(-20.0, 0.5, 4.0))));
        let mut fastest = 0.0f32;
        let mut rounds = 0;
        for frame in 0..900 {
            // (The falling ends where their bodies are, as the game sets them
            // each frame.)
            let mut gates = Warps::with_pairs(&warps).gates().to_vec();
            for g in gates.iter_mut().filter(|g| g.id == 7 || g.id == 8) {
                let b = &physics.world.bodies[if g.id == 7 { framed } else { off }];
                (g.pos, g.rot) = (b.translation(), *b.rotation());
            }
            let mut now = Warps::default();
            now.set(gates);
            physics.set_warps(&now);
            physics.step(DT);
            rounds += physics.warped.iter().filter(|w| w.0 == framed).count();
            let p = at(&physics, framed);
            assert!(Vec2::new(p.x, p.z).length() < 1.0 && p.y > -1.0 && p.y < 6.5, "frame {frame}: out of the loop at {p}");
            fastest = fastest.max(physics.world.bodies[framed].linvel().length()).max(physics.world.bodies[off].linvel().length());
        }
        let (v, w) = (physics.world.bodies[framed].linvel(), physics.world.bodies[off].linvel());
        assert!(rounds > 100 && fastest <= FASTEST + 0.01 && v.y < 0.99 * -FASTEST && w.y < 0.99 * -FASTEST, "{rounds} rounds, going {v} and {w}, at most {fastest}");
    }


    #[test]
    fn two_crates_welded_together_go_through_together() {
        // Side by side over a warp in the floor, welded: both through in
        // the same step, by the same way, and out of the wall still as far
        // apart as they were.
        let mut physics = hole_by_a_wall(Vec2::new(1.0, 0.6), true);
        let (a, b) = (crate_at(&mut physics, Vec3::new(-0.3, 1.0, 0.0), 0.5), crate_at(&mut physics, Vec3::new(0.3, 1.0, 0.0), 0.5));
        let end = |body, x: f32| End { body, point: Vec3::new(x, 1.0, 0.0), normal: Vec3::X };
        physics.join_built(Joint::Weld, end(a, -0.05), end(b, 0.05), &JointSettings::default()).expect("welded");
        let mut went = Vec::new();
        for _ in 0..180 {
            physics.step(DT);
            if !physics.warped.is_empty() {
                went.push(physics.warped.clone());
            }
        }
        assert!(went.len() == 1 && went[0].len() == 2 && went[0][0].1 == went[0][1].1, "{went:?}");
        assert!([a, b].iter().all(|h| went[0].iter().any(|w| w.0 == *h)));
        let (pa, pb) = (at(&physics, a), at(&physics, b));
        assert!((pa.distance(pb) - 0.6).abs() < 0.03 && pa.x < 4.7 && pb.x < 4.7, "{pa} {pb}");
    }

    #[test]
    fn a_crate_roped_to_the_world_goes_over_a_warp_as_if_it_werent_there_and_not_back_through_it() {
        // Lying on a warp in the floor, roped to the floor 2 m off: no hole
        // for it, it lies there.
        let mut physics = hole_by_a_wall(Vec2::splat(0.8), true);
        let b = crate_at(&mut physics, Vec3::new(0.1, 0.25, 0.0), 0.5);
        let ground = physics.ground;
        let rope = |body, at: Vec3| End { body, point: at, normal: Vec3::Y };
        physics.join(Joint::Rope, rope(b, Vec3::new(0.1, 0.25, 0.0)), rope(ground, Vec3::new(2.0, 0.0, 0.0)), &JointSettings::default()).expect("roped");
        assert!(run_through(&mut physics, 2.0).is_empty() && (at(&physics, b).y - 0.25).abs() < 0.02, "{}", at(&physics, b));
        // Floating free (falling not at all), roped to the world behind an
        // end stood upright on its own, sent through it: over it, not
        // through. Let go, and sent back: over it again, home, not through
        // its back. Then sent through again: through.
        let mut physics = Physics::new();
        let half = Vec2::new(0.8, 1.1);
        physics.set_warps(&Warps::with_pairs(&[(end(Vec3::new(0.0, 1.0, 0.0), Vec3::Z, half), end(Vec3::new(30.0, 1.0, 0.0), Vec3::NEG_X, half))]));
        let b = crate_at(&mut physics, Vec3::new(0.1, 1.0, 1.0), 0.5);
        physics.world.bodies[b].set_gravity_scale(0.0, true);
        let ground = physics.ground;
        let tie = physics.join(Joint::Rope, rope(b, Vec3::new(0.1, 1.0, 1.0)), rope(ground, Vec3::new(0.1, 1.0, -4.0)), &JointSettings::default()).expect("roped");
        let send = |physics: &mut Physics, z: f32| physics.world.bodies[b].set_linvel(Vec3::Z * z, true);
        send(&mut physics, -3.0);
        let over = run_through(&mut physics, 0.7);
        assert!(over.is_empty() && at(&physics, b).z < -0.9 && at(&physics, b).x.abs() < 0.2, "{over:?} {}", at(&physics, b));
        physics.world.impulse_joints.remove(tie, true);
        send(&mut physics, 3.0);
        let back = run_through(&mut physics, 0.7);
        assert!(back.is_empty() && at(&physics, b).z > 0.9, "{back:?} {}", at(&physics, b));
        send(&mut physics, -3.0);
        let through = run_through(&mut physics, 0.7);
        assert!(through.len() == 1 && at(&physics, b).x > 28.0, "{through:?} {}", at(&physics, b));
    }

    /// A square of ground `half` (m) each way about `at`, facing `up`, in
    /// squares a metre across.
    fn patch(at: Vec3, up: Vec3, half: f32) -> Vec<[Vec3; 3]> {
        let rot = crate::procedural::warp::facing(up, Vec3::Y, Vec3::NEG_Z);
        let (x, y) = (rot * Vec3::X, rot * Vec3::Y);
        let n = half.ceil() as i32;
        let mut tris = Vec::new();
        for i in -n..n {
            for j in -n..n {
                let p = |a: i32, b: i32| at + x * (a as f32) + y * (b as f32);
                tris.push([p(i, j), p(i + 1, j), p(i + 1, j + 1)]);
                tris.push([p(i, j), p(i + 1, j + 1), p(i, j + 1)]);
            }
        }
        tris
    }

    #[test]
    fn a_crate_shoved_out_of_a_doorway_onto_a_slope_slides_back_into_it_and_comes_to_rest_there() {
        // A door's two ends on flat ground, the far one at the foot of a
        // slope rising 15 degrees from it: a crate shoved through comes out
        // a little way up the slope, slides back down into the doorway, and
        // comes to rest in it, rubbing on the slope beyond as it would on
        // one of its own side: not sent to and fro through the ends, not
        // sliding about as on ice, not held up in the air for ever.
        let mut tris = floor(10, 1.0, 0.0);
        tris.extend(patch(Vec3::new(30.0, 0.0, 5.0), Quat::from_rotation_z(15f32.to_radians()) * Vec3::Y, 8.0));
        let mut physics = world(tris);
        let half = Vec2::new(0.7, 1.1);
        physics.set_warps(&Warps::with_pairs(&[(end(Vec3::new(0.0, 1.12, 0.0), Vec3::Z, half), end(Vec3::new(30.0, 1.12, 5.0), Vec3::X, half))]));
        let b = crate_at(&mut physics, Vec3::new(0.0, 0.25, 2.0), 0.5);
        let (mut went, mut last) = (0, 0);
        for k in 0..300 {
            if went == 0 && k < 90 {
                let v = physics.world.bodies[b].linvel();
                physics.world.bodies[b].set_linvel(Vec3::new(v.x, v.y, -2.0), true);
            }
            physics.step(DT);
            if !physics.warped.is_empty() {
                (went, last) = (went + 1, k);
            }
        }
        let p = at(&physics, b);
        assert!((1..=3).contains(&went) && last < 150, "through {went} times, the last at frame {last}; at {p}");
        assert!(still(&physics, b) && most_moved(&mut physics, b, 1.0) < 1e-3, "still going at {p}");
        // (In the doorway, or just out of it at the foot of the slope.)
        assert!(p.distance(Vec3::new(0.0, 0.25, 0.0)) < 0.6 || p.distance(Vec3::new(30.0, 0.3, 5.0)) < 0.6, "at {p}");
    }

    #[test]
    fn a_crate_dropped_into_a_warp_that_the_ground_rises_through_goes_in_or_rests_beside_it_not_jammed_shaking() {
        // A warp's end lying on flat ground where the ground beyond a crease
        // rises a fifth of a metre for every metre through the east part of
        // it (as an end laid on a hillside has, here and there), its twin
        // stood on a floor off to the east: a crate a metre across dropped
        // into the open part, tipped as it lands on the rise, goes on
        // through it and comes to rest by the twin; one let down
        // overhanging its west edge, its middle off it, a little tipped in,
        // rests there beside it. Neither's left jammed in the hole, shaken
        // up out of it and falling back step after step.
        for (drop, turn, through) in [(Vec3::new(-0.1, 2.0, 0.2), 0.0, true), (Vec3::new(-0.95, 0.52, 0.1), 0.12, false)] {
            let mut tris = Vec::new();
            for i in -6..6 {
                for j in -6..6 {
                    let p = |a: i32, b: i32| Vec3::new(a as f32 * 0.5, (a as f32 * 0.5).max(0.0) * 0.2, b as f32 * 0.5);
                    tris.push([p(i, j), p(i, j + 1), p(i + 1, j + 1)]);
                    tris.push([p(i, j), p(i + 1, j + 1), p(i + 1, j)]);
                }
            }
            tris.extend(patch(Vec3::new(20.0, 0.0, 0.0), Vec3::Y, 4.0));
            let mut physics = world(tris);
            let half = Vec2::new(0.7, 1.1);
            physics.set_warps(&Warps::with_pairs(&[(end(Vec3::new(0.0, 0.02, 0.0), Vec3::Y, half), end(Vec3::new(20.0, 1.12, 0.0), Vec3::X, half))]));
            let b = physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, drop, Quat::from_rotation_z(turn));
            let went = run_through(&mut physics, 4.0).len();
            let (p, most) = (at(&physics, b), most_moved(&mut physics, b, 1.0));
            // (Through, it may tip back in from where it lands, and out again.)
            assert!(went % 2 == through as usize && (went > 0) == through && most < 1e-3 && still(&physics, b), "dropped at {drop}: through {went} times, at {p}, then moving up to {most} m a frame");
        }
    }

    #[test]
    fn a_crate_dropped_into_a_warp_laid_on_a_hillside_comes_to_rest() {
        // The hills (the terrain world, as it's played: seed 3), a warp's
        // end laid on the hillside as the warp tool lays one, its plane the
        // ground's at its middle, the ground rising through its far part
        // (up to 10 cm), its twin stood on a 30-degree slope facing up it:
        // a crate a metre across dropped into it lands across its edge, its
        // middle off it, part of it tipped into it, and comes to rest there
        // within a few seconds, not creeping on for ever.
        let s = crate::procedural::ProcSettings { kind: crate::procedural::Kind::Terrain, ..default() };
        let w = crate::procedural::generate(&s, 3).unwrap();
        let about = [Vec2::new(20.0, 29.0), Vec2::new(40.0, 38.0)];
        let tris: Vec<[Vec3; 3]> = w.collision.iter().filter(|t| about.iter().any(|a| t.iter().any(|p| p.xz().distance(*a) < 10.0))).copied().collect();
        let mut cw = crate::collision::CollisionWorld::new(tris.clone(), w.cell);
        let mut ground = |at: Vec2| {
            let (from, to) = (at.extend(40.0).xzy(), at.extend(0.0).xzy());
            let (t, n) = cw.raycast_static(from, to).expect("ground");
            (from.lerp(to, t), if n.y < 0.0 { -n } else { n })
        };
        let half = Vec2::new(0.7, 1.1);
        let ((x, up), (y, _)) = (ground(about[0]), ground(about[1]));
        let laid = Gate::new(x + up * 0.02, crate::procedural::warp::facing(up, Vec3::NEG_Z, Vec3::NEG_Z), half);
        let mut physics = world(tris);
        physics.set_warps(&Warps::with_pairs(&[(laid, end(y + Vec3::Y * (half.y + 0.02), Vec3::X, half))]));
        let b = crate_at(&mut physics, Vec3::new(20.1, 20.5, 29.2), 1.0);
        let went = run_through(&mut physics, 3.0);
        let p = at(&physics, b);
        assert!(went.is_empty() && still(&physics, b) && most_moved(&mut physics, b, 1.0) < 1e-3, "through {} times, at {p}", went.len());
    }

    #[test]
    fn what_is_beyond_a_far_end_is_met_through_the_near_end_only() {
        // A door's ends, a stone block just beyond the far one (0.3 m out):
        // a crate left across the near one's plane from its front, its back
        // through it, meets nothing (the block's further in); another left
        // on the floor behind the near end, on its own side of it, where
        // the block would be were it through the end, stays where it is:
        // that's not through the end as it sees it.
        let mut tris = floor(10, 1.0, 0.0);
        tris.extend(block(Vec3::new(20.3, 0.0, 3.0), Vec3::new(21.3, 3.0, 7.0)));
        let mut physics = world(tris);
        let half = Vec2::new(0.7, 1.1);
        physics.set_warps(&Warps::with_pairs(&[(end(Vec3::new(0.0, 1.12, 0.0), Vec3::Z, half), end(Vec3::new(20.0, 1.12, 5.0), Vec3::X, half))]));
        let across = crate_at(&mut physics, Vec3::new(-0.35, 0.3, 0.1), 0.6);
        let behind = crate_at(&mut physics, Vec3::new(0.35, 0.3, -0.45), 0.6);
        assert!(run_through(&mut physics, 2.0).is_empty());
        assert!(at(&physics, behind).distance(Vec3::new(0.35, 0.3, -0.45)) < 0.01 && at(&physics, across).distance(Vec3::new(-0.35, 0.3, 0.1)) < 0.01, "{} {}", at(&physics, behind), at(&physics, across));
        assert!(still(&physics, behind) && still(&physics, across));
        // A ball flung hard away from behind the near end, where the block
        // would be were it through the end, flies on: Rapier, sweeping what
        // goes fast along its way, doesn't stop it at the block.
        let ball = physics.add(Shape::Ball(0.1), Stuff::Rubber, Vec3::new(0.3, 1.0, -0.05), Quat::IDENTITY);
        physics.world.bodies[ball].set_gravity_scale(0.0, true);
        physics.world.bodies[ball].set_linvel(Vec3::NEG_Z * 40.0, true);
        run(&mut physics, 0.25);
        assert!(at(&physics, ball).z < -9.0, "the ball's at {}", at(&physics, ball));
        // And a beam lying across the near end's plane beside its opening,
        // round the end's side, its far end behind the opening but none of
        // it through it as its middle sees it, the floor beyond the far end
        // 0.1 m higher than this one: it lies flat on its own floor, not
        // held up at that end by the floor beyond.
        let mut physics = world(floor(30, 1.0, 0.0));
        physics.set_warps(&Warps::with_pairs(&[(end(Vec3::new(0.0, 1.12, 0.0), Vec3::Z, half), end(Vec3::new(20.0, 1.02, 5.0), Vec3::X, half))]));
        let plank = physics.add(Shape::Box(Vec3::new(1.6, 0.3, 0.3)), Stuff::Wood, Vec3::new(1.2, 0.15, 0.2), Quat::from_rotation_y(-0.694));
        run(&mut physics, 1.0);
        assert!(tilt(&physics, plank) < 0.005 && at(&physics, plank).distance(Vec3::new(1.2, 0.15, 0.2)) < 0.005, "at {}, tipped {}", at(&physics, plank), tilt(&physics, plank));
    }

    #[test]
    #[ignore]
    fn how_long_a_heap_of_crates_takes_with_and_without_warps() {
        // Four hundred crates in a heap, kept awake, timed over two seconds
        // of steps: with no warps; with two pairs off to the side; with one
        // end under a corner of the heap (what's near it with the hook on,
        // what's over it falling through and out of the other end, up off
        // to the side).
        let half = Vec2::splat(1.0);
        let off = Warps::with_pairs(&[(end(Vec3::new(-15.0, 1.2, -15.0), Vec3::Z, half), end(Vec3::new(-15.0, 1.2, 15.0), Vec3::Z, half)), (end(Vec3::new(15.0, 1.2, -15.0), Vec3::Z, half), end(Vec3::new(15.0, 1.2, 15.0), Vec3::Z, half))]);
        let under = Warps::with_pairs(&[(end(Vec3::new(-4.0, 0.0, -4.0), Vec3::Y, Vec2::splat(1.5)), end(Vec3::new(12.0, 3.0, 12.0), Vec3::Y, Vec2::splat(1.5)))]);
        // (And with no warps but the hook on every crate, as it would be had
        // every prop it from the first: each pair's contacts worked out
        // afresh every step.)
        let cases = [("no warps", Warps::default(), false), ("the hook on every crate, no warps", Warps::default(), true), ("two pairs off to the side", off, false), ("one under a corner", under, false)];
        for (name, warps, hooked) in cases {
            let mut physics = world(floor(20, 1.0, 0.0));
            physics.configure(&PhysicsSettings { sleep: false, ..default() });
            for k in 0..400 {
                let (i, j, l) = (k % 10, (k / 10) % 10, k / 100);
                let b = crate_at(&mut physics, Vec3::new(i as f32 * 0.82 - 4.0, 0.4 + l as f32 * 0.81, j as f32 * 0.82 - 4.0), 0.8);
                if hooked {
                    physics.hook_holes(b, ActiveHooks::MODIFY_SOLVER_CONTACTS, true);
                }
            }
            run(&mut physics, 1.0);
            physics.set_warps(&warps);
            run(&mut physics, 0.5);
            let (mut all, mut rapier, mut went) = (0.0, 0.0, 0);
            for _ in 0..120 {
                physics.step(DT);
                (all, rapier, went) = (all + physics.last.total, rapier + physics.last.rapier, went + physics.warped.len());
            }
            eprintln!("{name}: {:.2} ms a frame, Rapier's own {:.2}; {} with the hook on; {went} through", all / 120.0, rapier / 120.0, physics.holed.len());
        }
    }

    #[test]
    fn crates_falling_fast_onto_a_warp_lying_on_the_floor_go_straight_in() {
        // A warp's end lying a little over the floor (as one put down on
        // uneven ground is), its twin up off to the side facing west; three
        // crates in a column dropped from 20 m over it: each in as it gets
        // there (not stopped on the floor behind it, there till the next
        // knocks it in), and out of the other going as fast as it fell.
        let mut physics = world(floor(6, 1.0, 0.0));
        let half = Vec2::splat(0.8);
        let plane = 0.09;
        physics.set_warps(&Warps::with_pairs(&[(end(Vec3::Y * plane, Vec3::Y, half), end(Vec3::new(30.0, 5.0, 0.0), Vec3::NEG_X, half))]));
        let heights = [20.0, 21.5, 23.0];
        let crates: Vec<RigidBodyHandle> = heights.iter().map(|y| crate_at(&mut physics, Vec3::new(0.0, *y, 0.0), 0.5)).collect();
        let mut when = [None; 3];
        for frame in 0..200 {
            physics.step(DT);
            for (h, _) in &physics.warped {
                let k = crates.iter().position(|c| c == h).unwrap();
                when[k] = when[k].or(Some((frame, physics.world.bodies[*h].linvel())));
            }
        }
        // (The steps falling to the end's plane takes, stepped as the
        // simulation steps.)
        let steps = |mut y: f32| {
            let (mut v, mut n) = (0.0, 0);
            while y > plane {
                v -= gee() * DT;
                y += v * DT;
                n += 1;
            }
            n
        };
        for (k, w) in when.iter().enumerate() {
            let (frame, going) = w.expect("went in");
            assert!(frame < steps(heights[k]) + 1, "crate {k} went in at {frame}, falling there takes {}", steps(heights[k]));
            assert!(going.x < -25.0 && going.y.abs() < 1.0, "came out going {going}");
        }
    }

}
