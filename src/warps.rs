//! Warps in the game: pairs of ends, whatever goes into one coming out of
//! the other (see [`crate::procedural::warp`] for what an end is and how
//! going through one works). Each end is an entity ([`Warp`]) with a body
//! in the simulation ([`Physics::add_warp`]) and a look of its own: its
//! surface ([`Surface`]: a flat colour, the pair's own, for now) and, if it
//! has one, its frame ([`Frame`]).
//!
//! An end stays where it's put (only the gravity gun moves it), unless its
//! pair is framed and made to fall: then its ends fall and are knocked
//! about as props are. Each frame, once the simulation's stepped and the
//! vehicles' boxes are in, [`sync`] puts each end where its body is and
//! gives the collision world its ends ([`CollisionWorld::warps`], in a
//! steady order: by entity), each with how it's moved since the frame
//! before; and the bars of their frames, as moving boxes after the props'
//! and the vehicles' ([`Props::warp`]), so characters and rays meet them
//! too. Taking either end of a pair away takes the other with it, and both
//! their bodies (an end that falls off the bottom of the world is taken
//! away, as a prop is); a new world has none.

use std::collections::HashSet;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use rapier3d::prelude::RigidBodyHandle;

use crate::CurrentWorld;
use crate::collision::{CollisionWorld, Form, Obb};
use crate::physics::warp_of;
use crate::procedural::warp::{self, Gate, Map};
use crate::props::Props;

/// How a pair is made: how wide and how long both its ends are (m);
/// whether it goes both ways (else only into its first end); whether its
/// ends have frames; and whether framed ones fall and are knocked about
/// (nothing, without a frame).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair {
    pub size: Vec2,
    pub two_way: bool,
    pub frame: bool,
    pub falls: bool,
}

impl Default for Pair {
    fn default() -> Self {
        Pair { size: Vec2::new(1.4, 2.2), two_way: true, frame: false, falls: false }
    }
}

impl Pair {
    /// The least and the most an end may be, each way (m).
    pub const LEAST: f32 = 0.3;
    pub const MOST: f32 = 12.0;

    /// As it says, its size within the limits.
    pub fn limited(self) -> Pair {
        let size = if self.size.is_finite() { self.size } else { Pair::default().size };
        Pair { size: size.clamp(Vec2::splat(Pair::LEAST), Vec2::splat(Pair::MOST)), ..self }
    }

    /// Half its ends' size each way.
    pub fn half(&self) -> Vec2 {
        self.limited().size * 0.5
    }

    /// How thick its frames' bars are, if it has frames.
    pub fn bars(&self) -> Option<f32> {
        self.frame.then(|| warp::bar_thickness(self.limited().size))
    }

    /// Whether its ends fall: framed, and made to.
    pub fn falling(&self) -> bool {
        self.frame && self.falls
    }
}

/// One end of a pair.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Warp {
    /// The other end (none yet: it's closed).
    pub twin: Option<Entity>,
    pub pair: Pair,
    /// The end made first: a one-way pair's way in.
    pub first: bool,
    /// Its body in the simulation ([`Props::physics`]).
    pub body: RigidBodyHandle,
}

impl Warp {
    /// Whether it can be gone into: it has a twin, and it's the first end
    /// or its pair goes both ways.
    pub fn open(&self) -> bool {
        self.twin.is_some() && (self.first || self.pair.two_way)
    }
}

/// An end's surface: a child of its own, a quad as big as the end in the
/// end's own x and y, seen from both faces.
#[derive(Component)]
pub struct Surface;

/// A surface still shown as a flat colour ([`dress`] keeps it the pair's
/// own, and dark when closed). Whatever draws something else on it takes
/// this off.
#[derive(Component)]
pub struct Flat;

/// A flat surface is drawn this much nearer than it is (in the depth
/// buffer's own steps), so one flat on a wall or the floor is seen in
/// front of it, not mixed into it.
const SHOWN: f32 = 64.0;

/// An end's frame, if it has one: a child of its own, its four bars.
#[derive(Component)]
pub struct Frame;

/// What ends are drawn with: their frames' metal, and a surface's look
/// until [`dress`] gives it its own.
#[derive(Resource)]
pub struct WarpLooks {
    pub bars: Handle<StandardMaterial>,
    pub blank: Handle<StandardMaterial>,
}

impl WarpLooks {
    /// Looks of nothing, for tests that make ends.
    #[cfg(test)]
    pub(crate) fn blank() -> WarpLooks {
        WarpLooks { bars: Handle::default(), blank: Handle::default() }
    }
}

/// Which end each of [`CollisionWorld::warps`]' gates is, as [`sync`] last
/// set them (by entity, in order).
#[derive(Resource, Default)]
pub struct Ends {
    entities: Vec<Entity>,
}

// (For the parts that go through warps, and those that put them up.)
#[allow(dead_code)]
impl Ends {
    /// The end that's gate `gate`.
    pub fn entity(&self, gate: u32) -> Option<Entity> {
        self.entities.get(gate as usize).copied()
    }

    /// Which gate the end `entity` is.
    pub fn gate(&self, entity: Entity) -> Option<u32> {
        self.entities.binary_search(&entity).ok().map(|k| k as u32)
    }

    pub fn entities(&self) -> &[Entity] {
        &self.entities
    }
}

/// The end a gate is (by its [`Gate::id`]).
#[allow(dead_code)]
pub fn entity_of(gate: &Gate) -> Option<Entity> {
    Entity::try_from_bits(gate.id)
}

/// An end that's moved further than this (m) since the frame before was
/// put there (by a tool, or through another pair) rather than carried or
/// falling: it went over nothing on the way ([`Gate::carry`]).
pub(crate) const JUMP: f32 = 2.0;

/// Where the ends are put in the collision world, each frame: after the
/// simulation's step and the vehicles' boxes, before anyone shoots.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct WarpSet;

pub struct WarpPlugin;

impl Plugin for WarpPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ends>()
            .add_systems(Startup, load)
            .add_systems(Update, (fallen, gone, sync).chain().in_set(WarpSet).after(crate::vehicles::register).before(crate::combat::WeaponSet))
            .add_systems(Update, dress.after(WarpSet));
    }
}

fn load(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    let bars = materials.add(StandardMaterial { base_color: Color::srgb(0.17, 0.18, 0.2), metallic: 0.85, perceptual_roughness: 0.4, ..default() });
    let blank = materials.add(StandardMaterial { base_color: Color::srgb(0.05, 0.05, 0.06), unlit: true, cull_mode: None, double_sided: true, depth_bias: SHOWN, ..default() });
    commands.insert_resource(WarpLooks { bars, blank });
}

/// A pair as `pair` says, its first end at `a` (its middle, and how it's
/// turned: x across it, y along it, z out of its front) and its second at
/// `b`: the two ends.
pub fn spawn_pair(commands: &mut Commands, looks: &WarpLooks, meshes: &mut Assets<Mesh>, props: &mut Props, pair: Pair, a: (Vec3, Quat), b: (Vec3, Quat)) -> [Entity; 2] {
    let (first, second) = (commands.spawn_empty().id(), commands.spawn_empty().id());
    make(commands, looks, meshes, props, first, pair, a, Some(second), true);
    make(commands, looks, meshes, props, second, pair, b, Some(first), false);
    [first, second]
}

/// One end on its own at `at` (closed until it's paired: [`link`]), for
/// putting down one end at a time.
#[allow(dead_code)]
pub fn spawn_end(commands: &mut Commands, looks: &WarpLooks, meshes: &mut Assets<Mesh>, props: &mut Props, pair: Pair, at: (Vec3, Quat)) -> Entity {
    let end = commands.spawn_empty().id();
    make(commands, looks, meshes, props, end, pair, at, None, true);
    end
}

/// The end `entity`, as `pair` says, at `pos` turned `rot`.
#[allow(clippy::too_many_arguments)]
fn make(commands: &mut Commands, looks: &WarpLooks, meshes: &mut Assets<Mesh>, props: &mut Props, entity: Entity, pair: Pair, (pos, rot): (Vec3, Quat), twin: Option<Entity>, first: bool) {
    let pair = pair.limited();
    let body = props.physics.add_warp(pos, rot, pair.half(), pair.bars(), pair.falling(), entity.to_bits());
    let rot = rot.normalize();
    commands.entity(entity).insert((crate::MazeEntity, Warp { twin, pair, first, body }, Transform::from_translation(pos).with_rotation(rot), Visibility::default()));
    let quad = meshes.add(Rectangle::from_size(pair.size));
    let frame = pair.bars().map(|thick| meshes.add(frame_mesh(pair.half(), thick)));
    commands.entity(entity).with_children(|c| {
        c.spawn((Surface, Flat, Mesh3d(quad), MeshMaterial3d(looks.blank.clone()), Transform::default(), NotShadowCaster));
        if let Some(mesh) = frame {
            c.spawn((Frame, Mesh3d(mesh), MeshMaterial3d(looks.bars.clone()), Transform::default()));
        }
    });
}

/// A frame's four bars round an end `half` its size each way, `thick`.
fn frame_mesh(half: Vec2, thick: f32) -> Mesh {
    let [first, rest @ ..] = warp::bars(half, thick).map(|(middle, h)| Mesh::from(Cuboid::from_size(h * 2.0)).translated_by(middle));
    let mut mesh = first;
    for bar in rest {
        let _ = mesh.merge(&bar);
    }
    mesh
}

/// Both ends of the pair `end` is one of made as `pair` says from now on
/// (their size, which ways they go, their frames, whether they fall): the
/// bodies they have made over where they are, so what's joined to them or
/// carrying them keeps hold ([`crate::physics::Physics::alter_warp`]), and their looks (the
/// surfaces kept, with whatever's drawn on them; their meshes made again).
/// Done once the commands are.
#[allow(dead_code)]
pub fn alter(commands: &mut Commands, end: Entity, pair: Pair) {
    commands.queue(move |world: &mut World| {
        let twin = world.get::<Warp>(end).and_then(|w| w.twin);
        for e in std::iter::once(end).chain(twin) {
            remake(world, e, pair);
        }
    });
}

/// The ends `a` and `b` made a pair, `a` the first (the way in, if it's
/// one way), `b` made as `a` is; whatever either was paired with before
/// left on its own, closed. Done once the commands are.
#[allow(dead_code)]
pub fn link(commands: &mut Commands, a: Entity, b: Entity) {
    commands.queue(move |world: &mut World| {
        let (Some(wa), Some(wb)) = (world.get::<Warp>(a).copied(), world.get::<Warp>(b).copied()) else { return };
        if a == b {
            return;
        }
        for old in [wa.twin, wb.twin].into_iter().flatten().filter(|o| *o != a && *o != b) {
            if let Some(mut w) = world.get_mut::<Warp>(old) {
                w.twin = None;
            }
        }
        if let Some(mut w) = world.get_mut::<Warp>(a) {
            (w.twin, w.first) = (Some(b), true);
        }
        if let Some(mut w) = world.get_mut::<Warp>(b) {
            (w.twin, w.first) = (Some(a), false);
        }
        if wb.pair != wa.pair {
            remake(world, b, wa.pair);
        }
    });
}

/// The end `end` made as `pair` says, where it is now (see [`alter`]).
fn remake(world: &mut World, end: Entity, pair: Pair) {
    let pair = pair.limited();
    let Some(warp) = world.get::<Warp>(end).copied() else { return };
    let placed = world.get::<Transform>(end).map_or((Vec3::ZERO, Quat::IDENTITY), |t| (t.translation, t.rotation));
    // (In the body it has: what's joined to it, and whoever's carrying it,
    // keep hold. Only if its frame or whether it falls has changed: with no
    // frame its size is nothing to its body.)
    let had = warp.pair.limited();
    if (had.bars(), had.falling()) != (pair.bars(), pair.falling()) || (pair.frame && had.size != pair.size) {
        let mut props = world.resource_mut::<Props>();
        let pos = props.physics.pose(warp.body).map_or(placed.0, |p| p.0);
        props.physics.alter_warp(warp.body, pair.half(), pair.bars(), pair.falling());
        // (What leant on its frame, or lay on it, falls.)
        props.physics.wake_near(pos, 3.0);
    }
    if let Some(mut w) = world.get_mut::<Warp>(end) {
        w.pair = pair;
    }
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let quad = meshes.add(Rectangle::from_size(pair.size));
    let frame = pair.bars().map(|thick| meshes.add(frame_mesh(pair.half(), thick)));
    let children: Vec<Entity> = world.get::<Children>(end).map(|c| c.iter().collect()).unwrap_or_default();
    for c in children {
        if world.get::<Surface>(c).is_some() {
            world.entity_mut(c).insert(Mesh3d(quad.clone()));
        } else if world.get::<Frame>(c).is_some() {
            world.entity_mut(c).despawn();
        }
    }
    if let Some(mesh) = frame {
        let look = world.get_resource::<WarpLooks>().map(|l| l.bars.clone()).unwrap_or_default();
        world.spawn((Frame, Mesh3d(mesh), MeshMaterial3d(look), Transform::default(), ChildOf(end)));
    }
}

/// Ends that fall, fallen off the bottom of the world (knocked off its
/// edge, say), taken away as a prop that falls off is, and so their twins
/// with them ([`gone`]); unless the settings say what falls off falls on.
fn fallen(mut commands: Commands, current: Option<Res<CurrentWorld>>, rules: Res<crate::PlayerSettings>, warps: Query<(Entity, &Warp)>, props: Res<Props>) {
    let Some(current) = current.filter(|_| rules.out_of_bounds != crate::OutOfBounds::Nothing) else { return };
    let limit = current.fall_limit();
    for (e, warp) in &warps {
        if warp.pair.falling() && props.physics.pose(warp.body).is_some_and(|(at, _)| at.y < limit) {
            commands.entity(e).try_despawn();
        }
    }
}

/// Ends taken away (with the world, or one by one): their bodies out of
/// the simulation, and their twins taken away with them.
fn gone(mut commands: Commands, mut removed: RemovedComponents<Warp>, warps: Query<(Entity, &Warp)>, mut props: ResMut<Props>) {
    let removed: HashSet<Entity> = removed.read().collect();
    if removed.is_empty() {
        return;
    }
    // (Found by their marks: the ends, and what they knew of them, are gone.)
    let ids: HashSet<u64> = removed.iter().map(|e| e.to_bits()).collect();
    let bodies: Vec<RigidBodyHandle> = props.physics.world.bodies.iter().filter(|(_, b)| warp_of(b).is_some_and(|id| ids.contains(&id))).map(|(h, _)| h).collect();
    for body in bodies {
        let at = props.physics.pose(body).map(|(at, _)| at);
        props.physics.remove(body);
        // (What lay on a frame, or leant on it, falls.)
        if let Some(at) = at {
            props.physics.wake_near(at, 3.0);
        }
    }
    for (e, w) in &warps {
        if w.twin.is_some_and(|t| removed.contains(&t)) {
            commands.entity(e).try_despawn();
        }
    }
}

/// Each end put where its body is now, and the collision world given the
/// ends as they are ([`CollisionWorld::warps`]), each with how it's moved
/// since it was last given them ([`Gate::carry`]), and the bars of their
/// frames among its moving boxes, after the props' and the vehicles'.
/// (With none, it's left as it was.)
pub fn sync(mut world: ResMut<CollisionWorld>, mut props: ResMut<Props>, mut ends: ResMut<Ends>, mut warps: Query<(Entity, &Warp, &mut Transform)>) {
    let keep = props.count() + props.riders.len();
    if warps.is_empty() {
        if !world.warps.is_empty() {
            world.warps.set(Vec::new());
        }
        if !props.frames.is_empty() {
            world.boxes_mut().truncate(keep);
            props.frames.clear();
        }
        if !ends.entities.is_empty() {
            ends.entities.clear();
        }
        return;
    }
    // Where each is, and how it's going.
    let mut here = Vec::new();
    for (e, warp, mut tf) in &mut warps {
        let Some(b) = props.physics.world.bodies.get(warp.body) else { continue };
        let (pos, rot) = (b.translation(), b.rotation().normalize());
        tf.set_if_neq(Transform { translation: pos, rotation: rot, scale: tf.scale });
        here.push((e, *warp, pos, rot, b.velocity_at_point(pos), b.angvel(), b.mass().max(0.01)));
    }
    here.sort_unstable_by_key(|h| h.0);
    let index = |e: Entity| here.binary_search_by_key(&e, |h| h.0).ok().map(|k| k as u32);
    let (mut gates, mut boxes, mut frames) = (Vec::with_capacity(here.len()), Vec::new(), Vec::new());
    for &(e, warp, pos, rot, vel, spin, mass) in &here {
        let id = e.to_bits();
        let twin = warp.twin.and_then(index);
        // (How it's moved since the last frame: none, exactly, for one
        // that hasn't, nor for one just made, nor for one put somewhere
        // else entirely.)
        let was = world.warps.find(id).and_then(|i| world.warps.gate(i)).filter(|was| was.pos.distance(pos) <= JUMP);
        let carry = was.map_or(Map::SAME, |was| Map::between((was.pos, was.rot), (pos, rot)));
        let open = twin.is_some() && warp.open();
        let half = warp.pair.half();
        gates.push(Gate { pos, rot, half, twin: twin.unwrap_or(Gate::NONE), open, vel, spin, id, carry });
        let Some(thick) = warp.pair.bars() else { continue };
        let body = props.physics.world.bodies.get(warp.body);
        for (middle, h) in warp::bars(half, thick) {
            let at = pos + rot * middle;
            let going = body.map_or(Vec3::ZERO, |b| b.velocity_at_point(at));
            boxes.push(Obb { pos: at, rot, half: h, vel: going, spin, mass, form: Form::Cuboid });
            frames.push(e);
        }
    }
    world.warps.set(gates);
    if !boxes.is_empty() || !props.frames.is_empty() {
        let all = world.boxes_mut();
        all.truncate(keep);
        all.extend(boxes);
    }
    props.frames = frames;
    let entities: Vec<Entity> = here.iter().map(|h| h.0).collect();
    if ends.entities != entities {
        ends.entities = entities;
    }
}

/// Each end's surface, while it's a flat colour: its pair's own (a hue
/// picked by the first end's entity, so pairs can be told apart), glowing
/// a little, the second end a shade different; dark and dull, closed.
fn dress(changed: Query<(Entity, &Warp, &Children), Changed<Warp>>, mut surfaces: Query<&mut MeshMaterial3d<StandardMaterial>, (With<Surface>, With<Flat>)>, mut materials: ResMut<Assets<StandardMaterial>>) {
    for (e, warp, children) in &changed {
        let pair = if warp.first { e } else { warp.twin.unwrap_or(e) };
        let hue = (pair.index_u32() as f32 * 0.618_034).fract() * 360.0;
        let look = if warp.open() {
            let colour = if warp.first { Color::hsl(hue, 0.8, 0.55) } else { Color::hsl((hue + 25.0) % 360.0, 0.65, 0.42) };
            StandardMaterial { base_color: colour, emissive: colour.to_linear() * 0.6, unlit: true, cull_mode: None, double_sided: true, depth_bias: SHOWN, ..default() }
        } else {
            StandardMaterial { base_color: Color::hsl(hue, 0.15, 0.08), unlit: true, cull_mode: None, double_sided: true, depth_bias: SHOWN, ..default() }
        };
        let look = materials.add(look);
        for c in children.iter() {
            if let Ok(mut m) = surfaces.get_mut(c) {
                m.0 = look.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{PhysicsSettings, Shape};
    use crate::props::{PhysicsReadout, PropAssets};
    use crate::GameState;
    use crate::player::Player;
    use bevy::ecs::system::RunSystemOnce;

    /// A world with what the props', the vehicles' and the warps' systems
    /// need, the game running, a floor at nought for the simulation.
    fn yard() -> World {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(crate::PlayerSettings::default());
        w.insert_resource(Player::default());
        w.insert_resource(CollisionWorld::default());
        w.insert_resource(crate::gravity::Grip::default());
        w.insert_resource(crate::sfx::Sfx::default());
        w.insert_resource(crate::effects::Effects::default());
        w.insert_resource(crate::effects::Gibs::default());
        w.insert_resource(PhysicsSettings::default());
        w.insert_resource(PhysicsReadout::default());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        w.insert_resource(PropAssets::blank());
        w.insert_resource(WarpLooks::blank());
        w.insert_resource(crate::vehicles::Driving::default());
        w.insert_resource(Ends::default());
        let mut props = Props::default();
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-50.0, -50.0), at(50.0, -50.0), at(50.0, 50.0), at(-50.0, 50.0));
        props.physics.set_world(&[[a, c, b], [a, d, c]]);
        w.insert_resource(props);
        w
    }

    /// A frame of the systems that move things and set the ends.
    fn frame(w: &mut World) {
        w.run_system_once(crate::props::simulate).unwrap();
        w.run_system_once(crate::vehicles::register).unwrap();
        w.run_system_once(fallen).unwrap();
        w.run_system_once(gone).unwrap();
        w.run_system_once(sync).unwrap();
        w.run_system_once(dress).unwrap();
    }

    /// A pair made as `pair` says, its ends at `a` and `b`.
    fn pair(w: &mut World, pair: Pair, a: (Vec3, Quat), b: (Vec3, Quat)) -> [Entity; 2] {
        w.run_system_once(move |mut commands: Commands, looks: Res<WarpLooks>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
            spawn_pair(&mut commands, &looks, &mut meshes, &mut props, pair, a, b)
        })
        .unwrap()
    }

    /// Stood like a door at `at`, facing `front`.
    fn door(at: Vec3, front: Vec3) -> (Vec3, Quat) {
        (at, warp::facing(front, Vec3::Y, Vec3::NEG_Z))
    }

    /// Lying face up at `at`.
    fn lying(at: Vec3) -> (Vec3, Quat) {
        (at, warp::facing(Vec3::Y, Vec3::Y, Vec3::NEG_Z))
    }

    #[test]
    fn a_pair_made_is_two_ends_in_the_collision_world_twins_of_each_other() {
        let mut w = yard();
        let [a, b] = pair(&mut w, Pair::default(), door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(8.0, 1.1, 0.0), Vec3::NEG_X));
        frame(&mut w);
        let world = w.resource::<CollisionWorld>();
        let gates = world.warps.gates();
        assert_eq!(gates.len(), 2);
        let ends = w.resource::<Ends>();
        let (ia, ib) = (ends.gate(a).unwrap(), ends.gate(b).unwrap());
        assert!(ends.entity(ia) == Some(a) && entity_of(&gates[ib as usize]) == Some(b));
        assert!(gates[ia as usize].twin == ib && gates[ib as usize].twin == ia && world.warps.open(ia) && world.warps.open(ib));
        assert!(gates[ia as usize].pos.distance(Vec3::new(0.0, 1.1, 0.0)) < 1e-6 && gates[ia as usize].normal().distance(Vec3::Z) < 1e-6);
        assert!(gates[ia as usize].half == Vec2::new(0.7, 1.1) && gates.iter().all(|g| !g.moved() && g.vel == Vec3::ZERO));
        // Walked into: through. (Frameless: nothing in the boxes, and
        // nothing of it in the simulation's way.)
        assert!(world.warps.pass(Vec3::new(0.0, 1.0, 0.3), Vec3::new(0.0, 1.0, -0.3)).is_some_and(|p| p.gate == ia));
        assert!(world.boxes().is_empty() && w.resource::<Props>().frames.is_empty());
        let props = w.resource::<Props>();
        let body = w.get::<Warp>(a).unwrap().body;
        assert!(props.physics.frozen(body) && props.physics.is_warp(body) && props.physics.world.bodies[body].colliders().is_empty());
        // Their surfaces, each its own look; the first open, the second.
        let looks: Vec<StandardMaterial> = [a, b].map(|e| surface_look(&mut w, e)).to_vec();
        assert!(looks[0].base_color != looks[1].base_color && looks.iter().all(|l| l.unlit && l.cull_mode.is_none()));
        // One way: into the first only.
        let mut w = yard();
        let [a, b] = pair(&mut w, Pair { two_way: false, ..default() }, door(Vec3::ZERO, Vec3::Z), door(Vec3::new(8.0, 0.0, 0.0), Vec3::Z));
        frame(&mut w);
        let (world, ends) = (w.resource::<CollisionWorld>(), w.resource::<Ends>());
        assert!(world.warps.open(ends.gate(a).unwrap()) && !world.warps.open(ends.gate(b).unwrap()));
        let (open, closed) = (surface_look(&mut w, a), surface_look(&mut w, b));
        assert!(open.emissive != LinearRgba::BLACK && closed.emissive == LinearRgba::BLACK);
    }

    /// The look of end `e`'s surface.
    fn surface_look(w: &mut World, e: Entity) -> StandardMaterial {
        let children: Vec<Entity> = w.get::<Children>(e).unwrap().iter().collect();
        let surface = children.into_iter().find(|c| w.get::<Surface>(*c).is_some()).expect("a surface");
        let handle = w.get::<MeshMaterial3d<StandardMaterial>>(surface).unwrap().0.clone();
        w.resource::<Assets<StandardMaterial>>().get(&handle).expect("its look").clone()
    }

    #[test]
    fn a_framed_pair_puts_its_bars_after_the_vehicles_boxes() {
        let mut w = yard();
        let crate_ = w
            .run_system_once(|mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                crate::props::spawn(&mut commands, &assets, &mut meshes, &mut props, Shape::Box(Vec3::ONE), crate::physics::Stuff::Crate, Vec3::new(5.0, 0.5, 5.0), Quat::IDENTITY)
            })
            .unwrap();
        let framed = Pair { frame: true, ..default() };
        let [a, b] = pair(&mut w, framed, door(Vec3::new(0.0, 1.2, 0.0), Vec3::Z), door(Vec3::new(8.0, 1.2, 0.0), Vec3::NEG_X));
        w.run_system_once(crate::props::simulate).unwrap();
        // (Two vehicles' boxes after the crate's, as they'd be put back.)
        let somebody = w.spawn_empty().id();
        {
            let mut world = w.resource_mut::<CollisionWorld>();
            let one = world.boxes()[0];
            world.boxes_mut().extend([one, one]);
            w.resource_mut::<Props>().riders = vec![somebody, somebody];
        }
        w.run_system_once(sync).unwrap();
        let (world, props) = (w.resource::<CollisionWorld>(), w.resource::<Props>());
        assert_eq!(world.boxes().len(), 1 + 2 + 8);
        assert!(props.entity(0) == Some(crate_) && props.vehicle(1) == Some(somebody) && props.vehicle(3).is_none());
        let whose: Vec<Option<Entity>> = (0..11).map(|k| props.warp(k)).collect();
        assert!(whose[..3].iter().all(Option::is_none) && whose[3..7].iter().all(|e| *e == Some(a.min(b))) && whose[7..].iter().all(|e| *e == Some(a.max(b))));
        assert!(props.warp(11).is_none() && props.entity(5).is_none());
        // The bars are round the opening: a ray through it meets none, one
        // at the side meets one.
        let mut world = w.resource_mut::<CollisionWorld>();
        assert!(world.ray(Vec3::new(0.3, 1.2, 2.0), Vec3::new(0.3, 1.2, 0.01)).is_none());
        let side = world.ray(Vec3::new(0.73, 1.2, 2.0), Vec3::new(0.73, 1.2, -2.0)).expect("the bar");
        assert!(side.body.is_some_and(|k| k >= 3) && (side.t - (2.0 - 0.03) / 4.0).abs() < 1e-4, "{side:?}");
        // Again: as many, not more.
        w.run_system_once(sync).unwrap();
        assert_eq!(w.resource::<CollisionWorld>().boxes().len(), 11);
        // The frame is in the simulation, fixed, steel.
        let props = w.resource::<Props>();
        let body = w.get::<Warp>(a).unwrap().body;
        assert!(props.physics.frozen(body) && props.physics.world.bodies[body].colliders().len() == 4 && props.physics.mass_of(body).is_infinite());
    }

    #[test]
    fn taking_either_end_away_takes_both_and_their_gates() {
        let mut w = yard();
        let framed = Pair { frame: true, ..default() };
        let [a, b] = pair(&mut w, framed, door(Vec3::new(0.0, 1.2, 0.0), Vec3::Z), door(Vec3::new(8.0, 1.2, 0.0), Vec3::NEG_X));
        let [c, d] = pair(&mut w, Pair::default(), door(Vec3::new(0.0, 1.2, 9.0), Vec3::Z), door(Vec3::new(8.0, 1.2, 9.0), Vec3::NEG_X));
        frame(&mut w);
        let bodies = w.resource::<Props>().physics.world.bodies.len();
        assert_eq!(w.resource::<CollisionWorld>().warps.gates().len(), 4);
        w.despawn(b);
        frame(&mut w);
        frame(&mut w);
        assert!(w.get_entity(a).is_err() && w.get_entity(c).is_ok() && w.get_entity(d).is_ok());
        let world = w.resource::<CollisionWorld>();
        assert!(world.warps.gates().len() == 2 && world.boxes().is_empty() && w.resource::<Props>().frames.is_empty());
        assert_eq!(w.resource::<Props>().physics.world.bodies.len(), bodies - 2);
        let ends = w.resource::<Ends>();
        assert!(ends.gate(c).is_some() && ends.gate(a).is_none());
        // And the last two: none left, and the world as it was.
        w.despawn(c);
        frame(&mut w);
        frame(&mut w);
        assert!(w.get_entity(d).is_err() && w.resource::<CollisionWorld>().warps.is_empty() && w.resource::<Ends>().entities().is_empty());
        assert_eq!(w.resource::<Props>().physics.world.bodies.len(), bodies - 4);
    }

    #[test]
    fn altered_both_ends_change_size_and_frame() {
        let mut w = yard();
        let [a, b] = pair(&mut w, Pair::default(), door(Vec3::new(0.0, 1.2, 0.0), Vec3::Z), door(Vec3::new(8.0, 1.2, 0.0), Vec3::NEG_X));
        frame(&mut w);
        let surface = w.get::<Children>(a).unwrap().iter().find(|c| w.get::<Surface>(*c).is_some()).unwrap();
        let bodies = [a, b].map(|e| w.get::<Warp>(e).unwrap().body);
        let wide = Pair { size: Vec2::new(3.0, 1.0), frame: true, two_way: false, falls: false };
        w.run_system_once(move |mut commands: Commands| alter(&mut commands, b, wide)).unwrap();
        frame(&mut w);
        for (e, body) in [a, b].into_iter().zip(bodies) {
            let warp = *w.get::<Warp>(e).unwrap();
            assert_eq!(warp.pair, wide);
            // (In the body it had: what's joined to it keeps hold.)
            assert_eq!(warp.body, body);
            assert_eq!(w.resource::<Props>().physics.world.bodies[warp.body].colliders().len(), 4);
            let kids: Vec<Entity> = w.get::<Children>(e).unwrap().iter().collect();
            assert!(kids.iter().filter(|c| w.get::<Frame>(**c).is_some()).count() == 1 && kids.iter().filter(|c| w.get::<Surface>(**c).is_some()).count() == 1);
        }
        // (The surface kept, its mesh made again as big.)
        assert!(w.get::<Surface>(surface).is_some());
        let mesh = w.get::<Mesh3d>(surface).unwrap().0.clone();
        let corners = match w.resource::<Assets<Mesh>>().get(&mesh).unwrap().attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) => p.clone(),
            _ => Vec::new(),
        };
        let size = corners.iter().fold(Vec3::ZERO, |m, p| m.max(Vec3::from(*p).abs()));
        assert!((size - Vec3::new(1.5, 0.5, 0.0)).length() < 1e-5, "{size:?}");
        let world = w.resource::<CollisionWorld>();
        let ends = w.resource::<Ends>();
        let (ia, ib) = (ends.gate(a).unwrap(), ends.gate(b).unwrap());
        assert!(world.warps.gates()[ia as usize].half == Vec2::new(1.5, 0.5) && world.warps.open(ia) && !world.warps.open(ib));
        assert_eq!(world.boxes().len(), 8);
        // Made to fall, an end falls (the far one: the player's standing in
        // the near one's frame); made to stay put again, it stops where it's
        // got to, still in the body it had.
        w.run_system_once(move |mut commands: Commands| alter(&mut commands, a, Pair { falls: true, ..wide })).unwrap();
        for _ in 0..12 {
            frame(&mut w);
        }
        let fell = w.resource::<Props>().physics.pose(bodies[1]).unwrap().0;
        assert!(fell.y < 1.15 && !w.resource::<Props>().physics.frozen(bodies[1]), "at {fell}");
        w.run_system_once(move |mut commands: Commands| alter(&mut commands, a, wide)).unwrap();
        frame(&mut w);
        let stopped = w.resource::<Props>().physics.pose(bodies[1]).unwrap().0;
        for _ in 0..20 {
            frame(&mut w);
        }
        assert!(w.resource::<Props>().physics.frozen(bodies[1]) && w.resource::<Props>().physics.pose(bodies[1]).unwrap().0 == stopped && w.get::<Warp>(b).unwrap().body == bodies[1]);
        // Frameless again: the bars gone.
        w.run_system_once(move |mut commands: Commands| alter(&mut commands, a, Pair::default())).unwrap();
        frame(&mut w);
        assert!(w.resource::<CollisionWorld>().boxes().is_empty());
        assert!([a, b].into_iter().zip(bodies).all(|(e, body)| w.get::<Warp>(e).unwrap().body == body && w.resource::<Props>().physics.world.bodies[body].colliders().is_empty()));
        assert!(w.get::<Children>(a).unwrap().iter().all(|c| w.get::<Frame>(c).is_none()));
        // Sizes are kept within their limits.
        assert_eq!(Pair { size: Vec2::new(0.01, 40.0), ..default() }.limited().size, Vec2::new(Pair::LEAST, Pair::MOST));
    }

    #[test]
    fn ends_put_down_one_at_a_time_are_closed_till_linked() {
        let mut w = yard();
        let made = w
            .run_system_once(|mut commands: Commands, looks: Res<WarpLooks>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                let a = spawn_end(&mut commands, &looks, &mut meshes, &mut props, Pair { frame: true, ..default() }, door(Vec3::new(0.0, 1.2, 0.0), Vec3::Z));
                let b = spawn_end(&mut commands, &looks, &mut meshes, &mut props, Pair::default(), door(Vec3::new(5.0, 1.2, 0.0), Vec3::Z));
                [a, b]
            })
            .unwrap();
        frame(&mut w);
        let world = w.resource::<CollisionWorld>();
        assert!(world.warps.gates().len() == 2 && (0..2).all(|i| !world.warps.open(i)));
        let [a, b] = made;
        w.run_system_once(move |mut commands: Commands| link(&mut commands, a, b)).unwrap();
        frame(&mut w);
        let world = w.resource::<CollisionWorld>();
        assert!((0..2).all(|i| world.warps.open(i)) && world.boxes().len() == 8);
        assert!(w.get::<Warp>(a).unwrap().first && !w.get::<Warp>(b).unwrap().first && w.get::<Warp>(b).unwrap().pair.frame);
    }

    #[test]
    fn a_falling_frame_comes_to_rest_on_the_floor_and_its_end_goes_with_it() {
        let mut w = yard();
        let falls = Pair { frame: true, falls: true, ..default() };
        let [a, _] = pair(&mut w, falls, lying(Vec3::new(0.0, 2.0, 0.0)), door(Vec3::new(8.0, 3.0, 0.0), Vec3::NEG_X));
        let (mut moved, mut lowest) = (0, f32::MAX);
        for _ in 0..300 {
            frame(&mut w);
            let world = w.resource::<CollisionWorld>();
            let i = w.resource::<Ends>().gate(a).unwrap();
            let g = world.warps.gates()[i as usize];
            moved += g.moved() as usize;
            lowest = lowest.min(g.pos.y);
            assert!(w.get::<Transform>(a).unwrap().translation == g.pos);
        }
        let i = w.resource::<Ends>().gate(a).unwrap();
        let g = w.resource::<CollisionWorld>().warps.gates()[i as usize];
        // On its bars (6 cm thick), lying flat; still now, after moving.
        let thick = falls.bars().unwrap();
        assert!((g.pos.y - thick * 0.5).abs() < 0.01 && g.normal().y > 0.99 && lowest > thick * 0.5 - 0.02, "{} {}", g.pos, g.normal());
        assert!(moved > 20 && !g.moved() && g.vel.length() < 0.05, "{moved} {g:?}");
        // The other end fell too, standing on its bars.
        let other = w.resource::<CollisionWorld>().warps.gates()[g.twin as usize];
        assert!(other.pos.y < 3.0 - 1.0, "{}", other.pos);
    }

    #[test]
    fn an_end_carried_sweeps_what_it_goes_over_and_one_put_somewhere_else_nothing() {
        let mut w = yard();
        let (at, rot) = door(Vec3::new(0.0, 1.2, 0.0), Vec3::Z);
        let [a, _] = pair(&mut w, Pair::default(), (at, rot), door(Vec3::new(8.0, 1.2, 0.0), Vec3::NEG_X));
        frame(&mut w);
        let gate = |w: &World| w.resource::<CollisionWorld>().warps.gates()[w.resource::<Ends>().gate(a).unwrap() as usize];
        let body = w.get::<Warp>(a).unwrap().body;
        let put = |w: &mut World, to: Vec3| w.resource_mut::<Props>().physics.set_motion(body, to, rot, Vec3::ZERO, Vec3::ZERO);
        // Carried half a metre back: what it went back over goes through.
        put(&mut w, at - Vec3::Z * 0.5);
        frame(&mut w);
        let over = at - Vec3::Z * 0.25;
        assert!(gate(&w).moved() && w.resource::<CollisionWorld>().warps.swept(over).is_some_and(|p| !p.front));
        // Put 20 m off: over nothing on the way.
        put(&mut w, at + Vec3::Z * 20.0);
        frame(&mut w);
        assert!(!gate(&w).moved() && gate(&w).pos == at + Vec3::Z * 20.0);
        assert!(w.get::<Transform>(a).unwrap().translation == at + Vec3::Z * 20.0);
    }

    #[test]
    fn a_still_frame_stays_put() {
        let mut w = yard();
        let framed = Pair { frame: true, ..default() };
        let [a, b] = pair(&mut w, framed, lying(Vec3::new(0.0, 2.0, 0.0)), door(Vec3::new(8.0, 3.0, 0.0), Vec3::NEG_X));
        frame(&mut w);
        let was = w.resource::<CollisionWorld>().warps.gates().to_vec();
        for _ in 0..60 {
            frame(&mut w);
        }
        let now = w.resource::<CollisionWorld>().warps.gates().to_vec();
        assert_eq!(was, now);
        assert!(now.iter().all(|g| !g.moved()) && w.get::<Transform>(a).unwrap().translation == Vec3::new(0.0, 2.0, 0.0));
        assert!(w.get::<Transform>(b).is_some());
    }

    #[test]
    fn an_end_that_falls_off_the_bottom_of_the_world_goes_with_its_twin_as_a_prop_would() {
        // Framed pairs that fall, one end of each well under the world (as
        // if knocked off its edge): gone, and the other end with it; but
        // not if the settings say what falls off falls on, nor an end that
        // stays put, wherever it's been put.
        use crate::OutOfBounds;
        for (falls, oob) in [(true, OutOfBounds::Warp), (true, OutOfBounds::Kill), (true, OutOfBounds::Nothing), (false, OutOfBounds::Warp)] {
            let mut w = yard();
            let s = crate::MazeSettings { size_2d: [4, 4], ..default() };
            let maze = crate::maze::Maze::generate(crate::geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
            let current = CurrentWorld { level: crate::Level::Maze { maze, build: s.build_params(), polygons: (0, 0) }, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 };
            let limit = current.fall_limit();
            w.insert_resource(current);
            w.resource_mut::<crate::PlayerSettings>().out_of_bounds = oob;
            let [a, b] = pair(&mut w, Pair { frame: true, falls, ..default() }, lying(Vec3::new(0.0, 2.0, 0.0)), door(Vec3::new(8.0, 3.0, 0.0), Vec3::NEG_X));
            let [c, d] = pair(&mut w, Pair { frame: true, falls, ..default() }, lying(Vec3::new(0.0, 2.0, 9.0)), door(Vec3::new(8.0, 3.0, 9.0), Vec3::NEG_X));
            let bodies = w.resource::<Props>().physics.world.bodies.len();
            let body = w.get::<Warp>(b).unwrap().body;
            let (_, rot) = w.resource::<Props>().physics.pose(body).unwrap();
            w.resource_mut::<Props>().physics.set_motion(body, Vec3::new(8.0, limit - 1.0, 0.0), rot, Vec3::NEG_Y * 30.0, Vec3::ZERO);
            for _ in 0..2 {
                w.run_system_once(fallen).unwrap();
                w.run_system_once(gone).unwrap();
            }
            let lost = falls && oob != OutOfBounds::Nothing;
            assert!([a, b].iter().all(|e| w.get_entity(*e).is_err() == lost) && w.get_entity(c).is_ok() && w.get_entity(d).is_ok(), "{falls} {oob:?}");
            assert_eq!(w.resource::<Props>().physics.world.bodies.len(), if lost { bodies - 2 } else { bodies }, "{falls} {oob:?}");
        }
    }

    #[test]
    fn a_new_world_has_none() {
        // (Its entities go with the world; what's left of them, the
        // collision world's, goes with it.)
        let mut w = yard();
        let [a, b] = pair(&mut w, Pair { frame: true, ..default() }, door(Vec3::ZERO, Vec3::Z), door(Vec3::new(8.0, 0.0, 0.0), Vec3::Z));
        frame(&mut w);
        assert!(w.get::<crate::MazeEntity>(a).is_some() && w.get::<crate::MazeEntity>(b).is_some());
        let bodies = w.resource::<Props>().physics.world.bodies.len();
        w.despawn(a);
        w.despawn(b);
        w.insert_resource(CollisionWorld::default());
        frame(&mut w);
        assert!(w.resource::<CollisionWorld>().warps.is_empty() && w.resource::<Props>().physics.world.bodies.len() == bodies - 2);
    }

    #[test]
    fn a_falling_frame_dropped_flat_over_a_crate_takes_it_through_its_twin() {
        // A framed pair that falls, one end let go of lying face up a metre
        // over a small crate on the floor: the frame lands round the crate,
        // its end going down over it, and the crate comes out of the other
        // end (wherever that's fallen to), said to have gone through.
        let mut w = yard();
        w.resource_mut::<Player>().pos = Vec3::new(0.0, 1.0, 30.0);
        let crate_ = w
            .run_system_once(|mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                crate::props::spawn(&mut commands, &assets, &mut meshes, &mut props, Shape::Box(Vec3::splat(0.4)), crate::physics::Stuff::Crate, Vec3::new(0.1, 0.2, 0.3), Quat::IDENTITY)
            })
            .unwrap();
        let falls = Pair { frame: true, falls: true, ..default() };
        let [a, b] = pair(&mut w, falls, lying(Vec3::new(0.0, 1.0, 0.0)), door(Vec3::new(8.0, 1.2, 0.0), Vec3::NEG_X));
        let mut went = None;
        for frame_ in 0..120 {
            frame(&mut w);
            if let Some(&(what, p)) = w.resource::<Props>().warped.first() {
                went = Some((frame_, what, p));
                break;
            }
        }
        let (_, what, p) = went.expect("went through");
        assert!(what == crate::props::Went::Prop(crate_) && crate::warps::entity_of(p.entrance()) == Some(a) && !p.front, "{what:?} {p:?}");
        let body = w.get::<crate::props::Prop>(crate_).unwrap().body;
        let at = w.resource::<Props>().physics.pose(body).unwrap().0;
        let other = w.get::<Transform>(b).unwrap().translation;
        assert!(at.distance(other) < 1.5, "the crate's at {at}, the other end at {other}");
        // The frame's down on the floor round where the crate was.
        for _ in 0..60 {
            frame(&mut w);
        }
        let lies = w.get::<Transform>(a).unwrap().translation;
        assert!(lies.y < 0.1 && Vec2::new(lies.x, lies.z).length() < 0.3, "{lies}");
    }

    #[test]
    fn a_fallen_frame_is_knocked_by_what_hits_it_and_shoved_by_who_walks_into_it_but_a_still_one_is_not() {
        // Framed ends lying on the floor, one pair that falls and one that
        // doesn't: a shot at a bar of each, and someone walking into it.
        for falls in [true, false] {
            let mut w = yard();
            w.resource_mut::<Player>().pos = Vec3::new(0.0, 1.0, 30.0);
            let pair_ = Pair { frame: true, falls, ..default() };
            let [a, _] = pair(&mut w, pair_, lying(Vec3::new(0.0, 0.03, 0.0)), lying(Vec3::new(8.0, 0.03, 0.0)));
            for _ in 0..60 {
                frame(&mut w);
            }
            let at = |w: &World| w.get::<Transform>(a).unwrap().translation;
            let was = at(&w);
            // (Its bars are the boxes after the props' and vehicles', by
            // end: this one's first, as the ends go by entity.)
            let first = {
                let props = w.resource::<Props>();
                let k = props.frames.iter().position(|e| *e == a).expect("its bars");
                (props.count() + props.riders.len() + k) as u32
            };
            let bar = w.resource::<CollisionWorld>().boxes()[first as usize];
            w.resource_mut::<Props>().kick(first, bar.pos, Vec3::X * 2000.0);
            frame(&mut w);
            let kicked = w.resource::<CollisionWorld>().warps.gates()[w.resource::<Ends>().gate(a).unwrap() as usize].vel;
            for _ in 0..30 {
                frame(&mut w);
            }
            let shot = at(&w);
            // Walked into from the west.
            let touch = crate::player::Touch { body: first, point: bar.pos, normal: Vec3::NEG_X, speed: 3.0, through: None };
            for _ in 0..30 {
                let mut player = w.resource_mut::<Player>();
                (player.touches, player.mode) = (vec![touch], crate::player::MoveMode::Walk);
                frame(&mut w);
            }
            let shoved = at(&w);
            match falls {
                true => assert!(kicked.x > 0.5 && shot.x > was.x + 0.2 && shoved.x > shot.x + 0.1, "{was} {kicked} {shot} {shoved}"),
                false => assert!(kicked == Vec3::ZERO && shot == was && shoved == was, "{was} {shot} {shoved}"),
            }
        }
    }

    #[test]
    fn a_falling_frame_stood_on_is_weighed_down_for_as_long_as_its_stood_on_and_no_longer() {
        // A framed end that falls, stood upright; someone stands on the
        // edge of its bottom bar for a second, then is gone. Their weight
        // is on it each frame they're there, not added to the last
        // frame's: it's never pressed harder than they weigh, and once
        // they're off nothing presses it at all (it had gone on being
        // pressed, by a second's worth of them and more, tipped over at
        // many times the speed anything falls over at, and spun on).
        let mut w = yard();
        w.resource_mut::<Player>().pos = Vec3::new(0.0, 1.0, 30.0);
        let pair_ = Pair { frame: true, falls: true, ..default() };
        let [a, _] = pair(&mut w, pair_, door(Vec3::new(0.0, 1.17, 0.0), Vec3::Z), lying(Vec3::new(8.0, 0.03, 0.0)));
        for _ in 0..30 {
            frame(&mut w);
        }
        let body = w.get::<Warp>(a).unwrap().body;
        let (first, bar) = {
            let props = w.resource::<Props>();
            let k = props.frames.iter().position(|e| *e == a).expect("its bars");
            let first = (props.count() + props.riders.len() + k) as u32;
            let boxes = w.resource::<CollisionWorld>().boxes();
            // (The lowest of its four: the one it stands on.)
            (first..first + 4).map(|k| (k, boxes[k as usize])).min_by(|a, b| a.1.pos.y.total_cmp(&b.1.pos.y)).unwrap()
        };
        let touch = crate::player::Touch { body: first, point: bar.pos + Vec3::new(0.0, bar.half.y, 0.03), normal: Vec3::Y, speed: 0.0, through: None };
        let weight = crate::physics::CHARACTER_MASS * crate::player::GRAVITY;
        let (mut hardest, mut fastest) = (0.0f32, 0.0f32);
        for k in 0..240 {
            let mut player = w.resource_mut::<Player>();
            (player.touches, player.mode) = (if k < 60 { vec![touch] } else { Vec::new() }, crate::player::MoveMode::Walk);
            frame(&mut w);
            let b = &w.resource::<Props>().physics.world.bodies[body];
            hardest = hardest.max(b.user_force().length());
            fastest = fastest.max(b.angvel().length());
            assert!(k < 60 || b.user_force() == Vec3::ZERO, "pressed with {} at frame {k}, nobody on it", b.user_force());
        }
        assert!(hardest > 0.9 * weight && hardest < 1.1 * weight, "pressed with {hardest}, by someone weighing {weight}");
        // (Falling over of itself it turns at 4 or 5 rad/s as it lands.)
        assert!(fastest < 8.0, "turned at up to {fastest} rad/s");
    }
}
