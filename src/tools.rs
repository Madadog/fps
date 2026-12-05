//! Two of the spawn menu's tools, for getting about (right click with one
//! picked, unless what's in hand uses right click).
//!
//! The grappling hook: holding right click shoots a hook out along the
//! crosshair, as far as it reaches. Where it bites (the world, a crate, a
//! vehicle, a creature) a rope runs back to the hand, reeled in at its
//! speed for as long as the button's held ([`crate::player::Rope`] holds
//! the body to it): up a wall, across a gap, swinging under a branch.
//! What it's in feels the pull too: a light crate comes flying, a sheep is
//! dragged over; the world, a vehicle, a brute hold. Letting go lets go,
//! and the body flies on as it was going. It works on foot, swimming and
//! flying (not in noclip), and the player dying stows it, the rope gone,
//! until right click is let go and pressed again. Thrown from a vehicle's seat,
//! the rope's tied to the vehicle instead: it's the vehicle that's reeled
//! in, swung and held (and what the hook's in feels a vehicle's weight).
//!
//! Thrown into a warp, the hook flies on out of its other end and bites
//! what's there, the rope going through after it; it holds and reels in as
//! though the hook were where it's seen to be through the warp: up to it,
//! through it and on. Either end going through a warp, the rope goes back
//! through that one too, or (back through one it goes through) through it
//! no more ([`crate::player::Via`]); swung past the edge of the opening, it's
//! caught on the rim, and comes off it again swung back. A warp it goes
//! through closed against it, or taken away, it lets go.
//!
//! Blink: holding right click shows where it would go (on what the
//! crosshair's on, if there's room to stand there, within its reach);
//! letting go puts the body there in a flash, standing as the world has up
//! there (on the side of a planetoid aimed at, on that side). Aimed through
//! a warp, it goes where that is, on the far side, turned as going through
//! would turn it.
//!
//! In first person the left hand works them: the hook in it, thrown
//! forward as it flies out and cranking the rope in after; a glow in it
//! for the blink, swelling and pulsing as it's aimed, pushed out in a
//! flash as it goes.

use bevy::prelude::*;

use crate::input::{Action, Keys};
use crate::collision::{CollisionWorld, depenetrate_along};
use crate::effects::{Burst, EffectGizmos, Effects};
use crate::enemies::{Creature, CreatureSet, Hitbox, Side, Who, first_hit};
use crate::gravity;
use crate::models::{Shape, srgb};
use crate::player::{EYE, GROUND_Y, HALF, MoveMode, Player, PlayerSet, RADIUS, Rope, Via};
use crate::possess::Possession;
use crate::procedural::warp::{MOST, Map, Warps};
use crate::props::{Props, Went};
use crate::sfx::{Sfx, Sound};
use crate::spawn::{SpawnSettings, Spawnable};
use crate::vehicles::{Driving, Ride, Vehicle};
use crate::{CurrentWorld, GameState, PlayerSettings};

/// What the player weighs, for what the rope pulls on (kg).
const WEIGHT: f32 = 80.0;
/// A vehicle on the rope: reeled in no shorter than this much less than
/// it is from the hook (m), and not at all once it's this near (a vehicle
/// can't come right up to the hook as a body can: hauled on into what
/// the hook's in, it would crash into it again and again).
const TOW_SLACK: f32 = 0.5;
const TOW_NEAR: f32 = 3.5;
/// After a blink, the next can't be for this long (s).
pub const BLINK_REST: f32 = 0.35;
/// The left hand in first person (from the eye, at the default field of
/// view): where it rests, low at the bottom left; up in view working a
/// tool; thrown forward. (It's the same fist and forearm as the right's:
/// [`crate::models`] draws it.) At rest, as near the eye as the right fist
/// on a gun's grip, so the two look the same size.
const FIST_REST: Vec3 = Vec3::new(-0.17 * NEAR, -0.19 * NEAR, -0.3 * NEAR);
const FIST_UP: Vec3 = Vec3::new(-0.12 * NEAR, -0.12 * NEAR, -0.34 * NEAR);
const FIST_THROWN: Vec3 = Vec3::new(-0.07 * NEAR, -0.08 * NEAR, -0.46 * NEAR);
/// How much nearer than they were first set (0.3 m off at rest) the left
/// hand's places are, in the same places on the screen.
const NEAR: f32 = 0.166 / 0.3;
/// How long the blink's flash in the hand lasts (s), and its streak seen
/// from outside.
const FLASH: f32 = 0.3;
const STREAK: f32 = 0.25;

/// What the hook's in.
#[derive(Clone, Copy, Debug)]
enum Bite {
    World,
    /// A prop, at a point in its own frame.
    Prop(Entity, Vec3),
    /// A vehicle's box (as numbered in [`CollisionWorld::boxes`]), likewise.
    Vehicle(usize, Vec3),
    /// A creature, so far from its middle.
    Creature(Entity, Vec3),
}

/// The hook: away in the hand, flying out, or in something.
#[derive(Clone, Copy, Debug, Default)]
enum Line {
    #[default]
    Stowed,
    Out { at: Vec3, dir: Vec3, gone: f32 },
    In { at: Vec3, bite: Bite },
}

#[derive(Resource, Default)]
pub struct Tools {
    line: Line,
    /// The button's been let go since the menu shut (or the tool was picked).
    armed: bool,
    /// Blink: where it would go now (held), and from the eye's space to
    /// there (seen through warps); and when it can again.
    blink: Option<Option<(Vec3, Map)>>,
    rest: f32,
    /// The rope and the hook, as drawn.
    rope: Option<Entity>,
    hook: Option<Entity>,
    /// The vehicle it was thrown from (whose seat the player's in), and
    /// the rope tied to it once the hook bites.
    towed: Option<Entity>,
    towing: Option<Rope>,
    /// The warps the rope goes through, from the hand (or the vehicle) to
    /// the hook; how much of it's beyond where it's caught on the rim of one,
    /// as it was when the rope was last set (the rope holds the rest); the
    /// first place the rope goes to from the hand, as seen from there; where
    /// a creature it's in was when last looked at (to tell its step through
    /// a warp from no step at all); and the rope as drawn beyond each warp.
    via: Via,
    beyond: f32,
    toward: Vec3,
    last: Vec3,
    pieces: [Option<Entity>; MOST],
    /// How many times the player had died when last looked (dying stows it).
    deaths: u32,
    /// The left hand in first person: the hook held in it and the blink's
    /// glow; where the fist is (from the eye, at the default field of
    /// view, eased), how bright the glow is (eased), the flash after a
    /// blink, and the time, to pulse and crank by.
    left: Option<[Entity; 2]>,
    fist: Vec3,
    glow: f32,
    flash: f32,
    time: f32,
    /// The last blink: from where, to where, and how long ago (s).
    blinked: Option<(Vec3, Vec3, f32)>,
}

/// What the tools are up to, as the body shows it in third person
/// ([`crate::models`]): where the hook is (and whether it's in something),
/// whether a blink's being aimed (and where it would go), and how long
/// since the last blink, as a share of the rest after it (1 just now, 0
/// long since).
pub struct ToolsShown {
    pub hook: Option<(Vec3, bool)>,
    pub aiming: Option<Option<Vec3>>,
    pub arrived: f32,
}

impl Tools {
    /// The hook's out, or the body's just blinked.
    pub fn busy(&self) -> bool {
        !matches!(self.line, Line::Stowed) || self.blinked.is_some()
    }

    /// What the body should show of them.
    pub fn shown(&self) -> ToolsShown {
        // (Through a warp, the way the rope goes from the hand.)
        let seen = |at: Vec3| if self.via.is_empty() { at } else { self.toward };
        let hook = match self.line {
            Line::Stowed => None,
            Line::Out { at, .. } => Some((seen(at), false)),
            Line::In { at, .. } => Some((seen(at), true)),
        };
        let arrived = self.blinked.map_or(0.0, |(.., since)| (1.0 - since / BLINK_REST).clamp(0.0, 1.0));
        ToolsShown { hook, aiming: self.blink.map(|to| to.map(|(at, _)| at)), arrived }
    }

    /// Where the hook is, if it's out.
    fn hook_at(&self) -> Option<Vec3> {
        match self.line {
            Line::Stowed => None,
            Line::Out { at, .. } | Line::In { at, .. } => Some(at),
        }
    }
}

pub struct ToolsPlugin;

impl Plugin for ToolsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Tools>()
            .add_systems(Startup, setup)
            .add_systems(Update, (grapple, blink).chain().before(PlayerSet))
            .add_systems(PostStartup, spawn_left)
            .add_systems(Update, left_hand.after(PlayerSet).before(crate::combat::WeaponSet))
            .add_systems(
                Update,
                (draw, aim_blink).chain().after(PlayerSet).after(CreatureSet).after(crate::props::PhysicsSet).after(crate::models::AvatarSet),
            );
    }
}

/// The hook: a shank with three barbs; the rope: a thin line a metre long,
/// stretched to fit.
fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let (steel, cord) = (srgb(150, 152, 158), srgb(176, 150, 104));
    let mut hook = Shape::default();
    hook.tube(Vec3::new(0.0, 0.0, 0.12), Vec3::new(0.0, 0.0, -0.08), (0.02, 0.02), 6, steel);
    hook.ball(Vec3::new(0.0, 0.0, 0.13), Vec3::splat(0.03), 0, steel);
    for k in 0..3 {
        let a = std::f32::consts::TAU * k as f32 / 3.0;
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        hook.tube(Vec3::new(0.0, 0.0, -0.06), out * 0.09 + Vec3::Z * 0.02, (0.014, 0.008), 4, steel);
    }
    let mut line = Shape::default();
    line.tube(Vec3::ZERO, Vec3::Y, (0.012, 0.012), 5, cord);
    let material = materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.6, ..default() });
    let hidden = (Transform::from_scale(Vec3::splat(1e-4)), Visibility::Visible);
    let hook_mesh = meshes.add(hook.mesh());
    let hook = commands.spawn((Mesh3d(hook_mesh.clone()), MeshMaterial3d(material.clone()), hidden)).id();
    let line = meshes.add(line.mesh());
    let rope = commands.spawn((Mesh3d(line.clone()), MeshMaterial3d(material.clone()), hidden)).id();
    let pieces = [(); MOST].map(|_| Some(commands.spawn((Mesh3d(line.clone()), MeshMaterial3d(material.clone()), hidden)).id()));
    commands.insert_resource(Tools { rope: Some(rope), hook: Some(hook), pieces, fist: FIST_REST, ..default() });
    commands.insert_resource(LeftLooks {
        hook: hook_mesh,
        steel: material,
        ball: meshes.add(Sphere::new(1.0).mesh().ico(2).expect("a ball")),
        glow: materials.add(StandardMaterial { base_color: srgb(150, 235, 255), unlit: true, ..default() }),
    });
}

/// What the left hand's made of.
#[derive(Resource)]
struct LeftLooks {
    hook: Handle<Mesh>,
    steel: Handle<StandardMaterial>,
    ball: Handle<Mesh>,
    glow: Handle<StandardMaterial>,
}

/// The left hand's parts, on the camera, tiny until a tool's picked.
fn spawn_left(mut commands: Commands, looks: Res<LeftLooks>, mut tools: ResMut<Tools>, camera: Single<Entity, With<crate::MainCamera>>) {
    let tiny = Transform::from_xyz(0.0, 0.0, -0.5).with_scale(Vec3::splat(1e-4));
    let mut part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>| {
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), tiny, ChildOf(*camera))).id()
    };
    let hook = part(&looks.hook, &looks.steel);
    let orb = part(&looks.ball, &looks.glow);
    tools.left = Some([hook, orb]);
}

/// The left hand in first person, with the grappling hook or blink picked:
/// at rest low at the bottom left (the hook in it, or a faint glow);
/// thrown forward as the hook flies out, then cranking the rope in while
/// it holds; up in view with the glow swelling and pulsing while a blink's
/// aimed, pushed out in a flash as it goes.
#[allow(clippy::too_many_arguments)]
fn left_hand(
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    spawn: Res<SpawnSettings>,
    possession: Res<Possession>,
    player: Res<Player>,
    mut tools: ResMut<Tools>,
    mut hand: ResMut<crate::models::FirstPersonHand>,
    mut parts: Query<&mut Transform>,
) {
    let Some([hook, orb]) = tools.left else { return };
    let tool = spawn.chosen;
    let blink = tool == Spawnable::Blink;
    // (Not while the view's behind the body: in third person, or lying limp.)
    let shown = game.models
        && !player.behind()
        && player.free.is_none()
        && possession.creature.is_none()
        && settings.weapon != crate::combat::Weapon::Bow
        && !player.seat.is_some_and(|s| s.armed)
        && (tool == Spawnable::Grapple || (blink && player.seat.is_none()));
    if !shown {
        for e in [hook, orb] {
            if let Ok(mut tf) = parts.get_mut(e) {
                tf.scale = Vec3::splat(1e-4);
            }
        }
        (tools.fist, tools.glow) = (FIST_REST, 0.0);
        return;
    }
    let dt = if game.simulating() { time.delta_secs() } else { 0.0 };
    tools.time += dt;
    tools.flash = (tools.flash - dt / FLASH).max(0.0);
    let t = tools.time;
    let (want, glow, quick) = if blink {
        match (tools.flash > 0.0, tools.blink.is_some()) {
            (true, _) => (FIST_THROWN, 0.0, 30.0),
            (_, true) => (FIST_UP + Vec3::new(0.0, 0.004 * (t * 9.0).sin(), 0.0), 1.0, 14.0),
            _ => (FIST_REST, 0.2, 10.0),
        }
    } else {
        match tools.line {
            Line::Stowed => (FIST_REST, 0.0, 10.0),
            Line::Out { .. } => (FIST_THROWN, 0.0, 30.0),
            // Cranking it in, round and round.
            Line::In { .. } => (FIST_UP + Vec3::new(0.012 * (t * 11.0).cos(), 0.012 * (t * 11.0).sin(), 0.0), 0.0, 20.0),
        }
    };
    let ease = |k: f32| 1.0 - (-k * dt).exp();
    let (fist_at, glowing) = (tools.fist, tools.glow);
    tools.fist = fist_at + (want - fist_at) * ease(quick);
    tools.glow = glowing + (glow - glowing) * ease(10.0);
    // (Walking, it bobs a little: on its own feet, not carried along in a
    // seat, where the body's speed and its standing on the ground are the
    // vehicle's.)
    let afoot = player.grounded && player.seat.is_none() && player.mode == MoveMode::Walk;
    let speed = player.frame.flat(player.vel).length().min(8.0);
    let bob = Vec3::new(0.004 * (t * 7.0).sin(), -0.005 * (t * 14.0).cos().abs(), 0.0) * (speed / 8.0) * (afoot as u8 as f32);
    // Same size on screen at any field of view, as the right arm is.
    let fov = (player.fov(settings.fov).to_radians() * 0.5).tan() / 42.5f32.to_radians().tan();
    let place = |p: Vec3| Vec3::new(p.x * fov, p.y * fov, p.z);
    // (Dipped by a landing as what the right hand holds is.)
    let at = place(tools.fist + bob - Vec3::Y * hand.dip());
    let fist_size = crate::models::FIST * 0.5 * fov;
    // (What the fist holds is put away while it's off at other work, a
    // reload, and until it's back: not left hanging where it was.)
    let here = hand.left_is_at(at);
    hand.left_at(at, fov);
    // The hook, held out of the top of the fist pointing ahead, while it's
    // in hand.
    if let Ok(mut tf) = parts.get_mut(hook) {
        let held = !blink && matches!(tools.line, Line::Stowed) && here;
        let ahead = Quat::from_rotation_arc(Vec3::NEG_Z, Vec3::new(0.25, 0.15, -1.0).normalize());
        *tf = Transform::from_translation(at + ahead * Vec3::new(0.0, 0.0, -0.03) * fov)
            .with_rotation(ahead)
            .with_scale(Vec3::splat(if held { 0.32 * fov } else { 1e-4 }));
    }
    // The glow in the palm (towards the middle of the view): pulsing as
    // it's aimed, a burst as it goes.
    if let Ok(mut tf) = parts.get_mut(orb) {
        let pulse = 1.0 + 0.18 * (t * 12.0).sin() * tools.glow;
        let size = if blink && here { (0.4 + 0.6 * tools.glow) * pulse * 0.6 * fist_size + 2.5 * fist_size * tools.flash.powi(2) } else { 0.0 };
        *tf = Transform::from_translation(at + Vec3::new(0.7, 0.5, -0.6) * fist_size).with_scale(Vec3::splat(size.max(1e-4)));
    }
}

/// The button that works `tool`, picked ([`crate::spawn::button`]: right
/// click, or the spawn tool's trigger), if it works it just now: playing,
/// the mouse for aiming (the menu shut, or open beside the world), the
/// spawn tool in hand or nothing that uses right click, and not driving a
/// creature.
fn using(tool: Spawnable, (spawn, game, settings, possession): (&SpawnSettings, &GameState, &PlayerSettings, &Possession), player: &Player) -> Option<Action> {
    (spawn.chosen == tool && crate::spawn::button_free(game, settings, possession)).then(|| crate::spawn::button(settings, player))
}

/// Where the rope leaves the body: the hand, out in front (in first person
/// the left one, as it's drawn: [`left_hand`]).
fn hand(player: &Player, tools: &Tools, fov: f32) -> Vec3 {
    if player.behind() || player.free.is_some() {
        let right = player.frame.turned(player.heading) * Vec3::X;
        return player.pos + player.up() * 0.45 + right * 0.25;
    }
    let k = (fov.to_radians() * 0.5).tan() / 42.5f32.to_radians().tan();
    player.eye() + player.look_rotation() * Vec3::new(tools.fist.x * k, tools.fist.y * k, tools.fist.z)
}

/// Where the rope's tied to a vehicle it's thrown from: at its centre of
/// mass, so it pulls the vehicle along rather than turning it over.
fn tow_point(v: &Vehicle) -> Vec3 {
    v.pos + v.rot * v.spec().com
}

/// Going through warps, the rope lets go if its way round is ever so much
/// longer (m) than it is: a warp it goes through has been carried off.
const SNAP: f32 = 3.0;

/// The rope's way from the end that holds it to the hook, through the warps
/// it goes through ([`Via`]): where the holding end's held to (the hook as
/// it's seen through them, or where the rope's caught on the rim of one on
/// the way), how much of it's beyond that, how long it is in all, the first
/// place it goes to from the holding end; and how what pulls on the hook
/// along its last piece is turned into the hook's own space.
struct Way {
    anchor: Vec3,
    beyond: f32,
    long: f32,
    toward: Vec3,
    /// From the holding end's space to the hook's, and which way the last
    /// piece leaves the hook there (towards the holding end), if it's not
    /// straight on from the first.
    far: Map,
    last: Option<Vec3>,
}

impl Way {
    /// From `from` (in its own space) to the hook at `to` (really, beyond
    /// all of `via`). None if a warp it goes through is gone, or closed.
    fn of(via: &Via, warps: &Warps, from: Vec3, to: Vec3) -> Option<Way> {
        if via.is_empty() {
            return Some(Way { anchor: to, beyond: 0.0, long: from.distance(to), toward: to, far: Map::SAME, last: None });
        }
        let u = via.unfold(warps)?;
        let n = u.len();
        let image = u.image(n, to);
        let through = u.through(&[(from, 0), (image, n)]);
        let mut corners = vec![from];
        corners.extend(through[..n].iter().filter(|(_, rim)| *rim).map(|(at, _)| *at));
        corners.push(image);
        let (anchor, long) = (corners[1], corners.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>());
        let last = (corners.len() > 2).then(|| (corners[corners.len() - 2] - image).normalize_or_zero());
        Some(Way { anchor, beyond: long - from.distance(anchor), long, toward: through[0].0, far: u.far(), last })
    }

    /// A tug `pull` on the hook, as the holding end has it along the rope
    /// (in its own space): along the rope's last piece, in the hook's.
    fn tug(&self, pull: Vec3) -> Vec3 {
        match self.last {
            _ if self.far.is_same() => pull,
            None => self.far.dir(pull),
            Some(last) => self.far.dir(last * pull.length()),
        }
    }
}

/// What a hook flying from `from` to `to`, along `dir` for `long` metres,
/// first bites: the world (or what's in it), or one of the creatures'
/// `boxes`; where, and what it's in.
fn bite_along(
    world: &mut CollisionWorld,
    cubes: &Props,
    creatures: &Query<(Entity, &mut Creature)>,
    boxes: &[Hitbox],
    (from, to): (Vec3, Vec3),
    dir: Vec3,
    long: f32,
) -> Option<(Vec3, Bite)> {
    let wall = world.ray(from, to);
    let reach = wall.map_or(long, |w| w.t * long);
    match first_hit(boxes, (Side::None, Who::Player), from, dir, reach) {
        Some((Hitbox { who: Who::Creature(e), .. }, t)) => {
            let point = from + dir * t;
            creatures.get(e).ok().map(|(_, c)| (point, Bite::Creature(e, point - c.brain.body.pos)))
        }
        _ => wall.map(|w| {
            let point = from + dir * reach;
            let bite = match w.body {
                Some(k) if (k as usize) < cubes.count() => match (cubes.entity(k), world.boxes().get(k as usize)) {
                    (Some(e), Some(b)) => Bite::Prop(e, b.rot.inverse() * (point - b.pos)),
                    _ => Bite::World,
                },
                Some(k) => world.boxes().get(k as usize).map_or(Bite::World, |b| Bite::Vehicle(k as usize, b.rot.inverse() * (point - b.pos))),
                None => Bite::World,
            };
            (point, bite)
        }),
    }
}

/// The rope kept through the warps its two ends went through since last
/// time ([`Via`]): the body holding it (as its rope heard: [`Rope::through`])
/// or the vehicle it's tied to; and what the hook's in (a prop or a vehicle
/// as the simulation took it through, a creature by its own step, or its
/// ragdoll's), whose place it's in is turned with it. False if it can't be
/// kept: through more of them than are followed, or one that can't be told.
fn follow(tools: &mut Tools, player: &mut Player, world: &CollisionWorld, cubes: &Props, creatures: &Query<(Entity, &mut Creature)>) -> bool {
    let ends = |p: &crate::procedural::warp::Passage| (p.entrance().id, p.exit().id);
    let went = |w: Went| cubes.warped.iter().find(|(was, _)| *was == w).map(|(_, p)| *p);
    match tools.towed {
        Some(e) => {
            if let Some(p) = went(Went::Vehicle(e))
                && !tools.via.near(p.entrance().id, p.exit().id, true)
            {
                return false;
            }
        }
        None => {
            let Some(crossed) = player.rope.as_mut().map(Rope::crossings) else { return true };
            if crossed.lost() || !crossed.iter().all(|(into, out)| tools.via.near(into, out, true)) {
                return false;
            }
        }
    }
    let Line::In { at, bite } = tools.line else { return true };
    let passage = match bite {
        Bite::World => None,
        Bite::Prop(e, _) => went(Went::Prop(e)),
        Bite::Vehicle(k, _) => cubes.vehicle(k as u32).and_then(|e| went(Went::Vehicle(e))),
        Bite::Creature(e, offset) => {
            let Ok((_, c)) = creatures.get(e) else { return true };
            let body = &c.brain.body;
            let limp = went(Went::Ragdoll(Some(crate::ragdoll::Owner::Creature(e))));
            // (Its own step: only if it stepped since, else what it went
            // through was heard already.)
            let stepped = body.warped.filter(|_| limp.is_none() && body.pos != tools.last);
            let (into, out, map) = match (limp, stepped) {
                (Some(p), _) => (p.entrance().id, p.exit().id, p.map),
                (None, Some(map)) => {
                    let Some(g) = crate::player::went_into(&world.warps, map).and_then(|i| world.warps.gate(i)) else { return false };
                    (g.id, world.warps.gate(g.twin).map_or(0, |t| t.id), map)
                }
                (None, None) => return true,
            };
            tools.line = Line::In { at, bite: Bite::Creature(e, map.dir(offset)) };
            return tools.via.far(into, out, true);
        }
    };
    passage.is_none_or(|p| {
        let (into, out) = ends(&p);
        tools.via.far(into, out, true)
    })
}

/// The grappling hook: out while right click's held, biting into what it
/// meets, then holding the body (or the vehicle it's in) on its rope; what
/// it's in kept up with, and pulled on.
#[allow(clippy::too_many_arguments)]
fn grapple(
    time: Res<Time>,
    keys: Keys,
    (game, spawn, settings, possession): (Res<GameState>, Res<SpawnSettings>, Res<PlayerSettings>, Res<Possession>),
    mut tools: ResMut<Tools>,
    mut player: ResMut<Player>,
    mut world: ResMut<CollisionWorld>,
    mut cubes: ResMut<Props>,
    mut sfx: ResMut<Sfx>,
    mut creatures: Query<(Entity, &mut Creature)>,
    (driving, mut rides, combat): (Res<Driving>, Query<&mut Ride>, Res<crate::combat::Combat>),
) {
    let dt = if game.simulating() { time.delta_secs().min(0.05) } else { 0.0 };
    let button = using(Spawnable::Grapple, (&*spawn, &*game, &*settings, &*possession), &player);
    let (on, held) = (button.is_some(), button.is_some_and(|b| keys.pressed(b)));
    // Died: the hook's stowed and the rope dropped, and it waits for the
    // button to be let go before it's thrown again.
    if tools.deaths != combat.deaths {
        tools.deaths = combat.deaths;
        (tools.line, tools.towing, tools.armed, player.rope, tools.via) = (Line::Stowed, None, false, None, Via::default());
        return;
    }
    tools.armed |= !held || !on;
    // (On foot, swimming or flying: not in noclip, nor lying limp or dead;
    // nor with the hands on the arthropod's sticks.)
    let armed = player.seat.is_some_and(|s| s.armed);
    let able = player.able() && !armed;
    // (Into a vehicle or out of one since it was thrown: it's let go.)
    let seat = driving.vehicle.filter(|_| player.seat.is_some());
    let moved = !matches!(tools.line, Line::Stowed) && tools.towed != seat;
    // Let go of: the hook's gone (and the body flies on).
    if !(on && held && able) || !game.playing() || moved {
        if !matches!(tools.line, Line::Stowed) {
            tools.line = Line::Stowed;
            player.rope = None;
            tools.towing = None;
        }
        return;
    }
    // Gone through warps since last time, the rope follows: what the body
    // holding it (or the vehicle) went through, and what the hook's in; if
    // it can't, it lets go.
    if !matches!(tools.line, Line::Stowed) && !follow(&mut tools, &mut player, &world, &cubes, &creatures) {
        (tools.line, player.rope, tools.towing) = (Line::Stowed, None, None);
        return;
    }
    let from = hand(&player, &tools, player.fov(settings.fov));
    match tools.line {
        Line::Stowed => {
            if !tools.armed {
                return;
            }
            tools.armed = false;
            // From the hand to what the crosshair's on (in third person,
            // the hand's off the line of sight); through a warp, to where
            // that's seen to be (it flies on through).
            let (eye, look) = player.sight();
            let reach = settings.grapple_reach;
            let target = if world.warps.is_empty() {
                world.ray(eye, eye + look * reach).map_or(eye + look * reach, |h| eye + look * (reach * h.t))
            } else {
                let seen = world.ray_through(eye, eye + look * reach);
                seen.leg.map.inverse().point(seen.at)
            };
            tools.line = Line::Out { at: from, dir: (target - from).normalize_or(look), gone: 0.0 };
            (tools.towed, tools.via, tools.beyond, tools.toward) = (seat, Via::default(), 0.0, target);
            // (With warps about, a rope out already that holds nothing,
            // to hear of the body's going through one while the hook's out.)
            if !world.warps.is_empty() && seat.is_none() {
                player.rope = Some(Rope::new(from, f32::INFINITY, 0.0, settings.grapple_min));
            }
            sfx.play(Sound::GrappleFire);
        }
        Line::Out { at, dir, gone } => {
            // On out, into the first thing it meets: the world (or what's
            // in it), or a creature; on through the warps it flies into.
            let step = (settings.grapple_speed.max(1.0) * dt).min(settings.grapple_reach - gone);
            let to = at + dir * step;
            let legs = world.warps.legs(at, to);
            let mut boxes: Vec<Hitbox> = Vec::new();
            for (e, c) in &creatures {
                if c.brain.alive() {
                    c.brain.hitboxes(Who::Creature(e), &mut boxes);
                }
            }
            let mut bite = None;
            for (k, leg) in legs.iter().enumerate() {
                // (With none in the way, the step itself.)
                let (way, long) = if legs.len() == 1 { (dir, step) } else { (leg.map.dir(dir).normalize_or(dir), leg.length()) };
                bite = bite_along(&mut world, &cubes, &creatures, &boxes, (leg.from, leg.to), way, long);
                if bite.is_some() || k + 1 == legs.len() {
                    break;
                }
                // (Flown on through: the rope goes through after it.)
                let Some(went) = leg.gate.and_then(|i| world.warps.gate(i)) else { break };
                let out = world.warps.gate(went.twin).map_or(0, |g| g.id);
                if !tools.via.far(went.id, out, true) {
                    tools.line = Line::Stowed;
                    player.rope = None;
                    return;
                }
            }
            let last = legs.last();
            let (to, dir) = if legs.len() == 1 { (to, dir) } else { (last.to, last.map.dir(dir).normalize_or(dir)) };
            match bite {
                Some((point, bite)) => {
                    // From the body (or the vehicle) through the warps the
                    // hook flew through, as long as it reaches.
                    let holder = tools.towed.and_then(|e| rides.get(e).ok()).map(|ride| tow_point(&ride.v));
                    let Some(way) = Way::of(&tools.via, &world.warps, holder.unwrap_or(player.pos), point) else {
                        (tools.line, player.rope) = (Line::Stowed, None);
                        return;
                    };
                    tools.line = Line::In { at: point, bite };
                    (tools.beyond, tools.toward) = (way.beyond, way.toward);
                    if let Bite::Creature(e, _) = bite {
                        tools.last = creatures.get(e).map_or(Vec3::ZERO, |(_, c)| c.brain.body.pos);
                    }
                    let rope = |from: Vec3| Rope::new(way.anchor, from.distance(way.anchor), settings.reel_speed, settings.grapple_min);
                    match holder {
                        Some(at) => tools.towing = Some(rope(at)),
                        None => player.rope = Some(rope(player.pos)),
                    }
                    sfx.at(Sound::GrappleHook, point);
                }
                // Nothing in reach (or round and round through warps facing
                // each other): it comes back.
                None if gone + step >= settings.grapple_reach - 1e-3 || legs.cut() => {
                    tools.line = Line::Stowed;
                    if tools.towing.is_none() {
                        player.rope = None;
                    }
                }
                None => {
                    tools.line = Line::Out { at: to, dir, gone: gone + step };
                    if !tools.via.is_empty() {
                        let u = tools.via.unfold(&world.warps);
                        tools.toward = u.map_or(to, |u| u.through(&[(from, 0), (u.image(u.len(), to), u.len())])[0].0);
                    }
                }
            }
        }
        // The rope's gone from the body's side (noclip, a javelin, a seat):
        // so's the hook.
        Line::In { .. } if player.rope.is_none() && tools.towing.is_none() => tools.line = Line::Stowed,
        Line::In { at, bite } => {
            // Where it is now, in whatever it's in; what that feels of the
            // pull since last time (the body's change of speed along the
            // rope, the other way, as heavy as the body is against it, or
            // the vehicle).
            let towed = tools.towed.and_then(|e| rides.get(e).ok()).map(|r| r.v.spec().mass());
            let pull = match (tools.towing, towed) {
                (Some(rope), Some(mass)) => rope.pull * mass,
                _ => player.rope.map_or(Vec3::ZERO, |r| r.pull) * WEIGHT,
            };
            let now = match bite {
                Bite::World => Some(at),
                Bite::Prop(e, local) => cubes.index(e).and_then(|k| world.boxes().get(k as usize)).map(|b| b.pos + b.rot * local),
                Bite::Vehicle(k, local) => world.boxes().get(k).map(|b| b.pos + b.rot * local),
                Bite::Creature(e, offset) => creatures.get(e).ok().filter(|(_, c)| c.brain.alive()).map(|(_, c)| c.brain.body.pos + offset),
            };
            // The way from the body (or the vehicle) through the warps the
            // rope goes through, if they're all still there.
            let holder = tools.towed.and_then(|e| rides.get(e).ok()).map(|ride| tow_point(&ride.v)).unwrap_or(player.pos);
            let way = now.and_then(|point| Way::of(&tools.via, &world.warps, holder, point).map(|way| (point, way)));
            // (Dragged much further than the rope reaches, by a warp carried
            // off with it: it lets go.)
            let held = [player.rope, tools.towing].into_iter().flatten().map(|r| r.length).fold(0.0, f32::max) + tools.beyond;
            let way = way.filter(|(_, way)| tools.via.is_empty() || way.long < held + SNAP);
            match way {
                Some((point, way)) => {
                    // It feels it along the rope's last piece, in the
                    // space it's in.
                    let tug = way.tug(-pull);
                    match bite {
                        Bite::Prop(e, _) => {
                            if let Some(k) = cubes.index(e) {
                                cubes.kick(k, point, tug);
                            }
                        }
                        Bite::Creature(e, _) => {
                            if let Ok((_, mut c)) = creatures.get_mut(e) {
                                let b = &mut c.brain;
                                b.body.vel += tug / gravity::weight(b.species);
                                tools.last = b.body.pos;
                            }
                        }
                        _ => {}
                    }
                    tools.line = Line::In { at: point, bite };
                    // (Caught on a rim, so much more or less of it's beyond
                    // where it's caught than when it was last set: all of it
                    // held again, once it's through no more.)
                    let more = tools.beyond - way.beyond;
                    (tools.beyond, tools.toward) = (way.beyond, way.toward);
                    for rope in [player.rope.as_mut(), tools.towing.as_mut()].into_iter().flatten() {
                        (rope.anchor, rope.reel, rope.pull) = (way.anchor, settings.reel_speed, Vec3::ZERO);
                        if more != 0.0 {
                            rope.length = (rope.length + more).max(0.0);
                        }
                    }
                    // Thrown from a vehicle: the vehicle's held to it and
                    // reeled in (as the body is, on foot), by a knock at
                    // where it's tied, for the coming step.
                    let ride = tools.towed.and_then(|e| rides.get_mut(e).ok());
                    if let (Some(rope), Some(mut ride), true) = (tools.towing.as_mut(), ride, dt > 0.0) {
                        let v = &mut ride.v;
                        let at = tow_point(v);
                        let far = at.distance(rope.anchor);
                        rope.length = rope.length.max(far - TOW_SLACK);
                        if far < TOW_NEAR {
                            rope.reel = 0.0;
                        }
                        let before = v.vel + v.ang.cross(at - v.pos);
                        let mut vel = before;
                        if rope.hold(at, &mut vel, dt) {
                            v.knock(at, vel - before);
                        }
                    }
                }
                // What it was in is gone (or a warp the rope goes through,
                // or it's been closed against it).
                None => {
                    tools.line = Line::Stowed;
                    player.rope = None;
                    tools.towing = None;
                }
            }
        }
    }
}

/// Where a blink would put the body (its middle), aiming from `eye` along
/// `dir` no further than `reach`: standing on a floor that's aimed at, off
/// a wall, under a ceiling (each as the world has up there); a step nearer
/// each time there's no room. None if there's nowhere. Seen through warps,
/// where it really is, on the far side (never stepped back through the
/// warp), and from the eye's space to there.
fn landing(world: &mut CollisionWorld, current: Option<&CurrentWorld>, sight: (Vec3, Vec3), reach: f32, half: f32) -> Option<(Vec3, Map)> {
    let mut aimed = None;
    for s in crate::spawn::stretches(world, sight, reach) {
        let hit = world.ray(s.from, s.to);
        aimed = Some(match hit {
            Some(h) => (s.from + s.way * (s.long * h.t), if h.normal.dot(s.way) > 0.0 { -h.normal } else { h.normal }, s),
            None => (s.to, -s.way, s),
        });
        if hit.is_some() {
            break;
        }
    }
    let (point, normal, s) = aimed?;
    let (eye, dir) = (s.from, s.way);
    let up = world.pull.up(point);
    let tall = half + RADIUS + 0.05;
    let mut scratch = Vec::new();
    for k in 0..8 {
        if !s.map.is_same() && 0.5 * k as f32 >= point.distance(eye) {
            break;
        }
        let back = point - dir * (0.5 * k as f32);
        let mut at = if normal.dot(up) > GROUND_Y {
            back + up * tall
        } else if normal.dot(up) < -GROUND_Y {
            back - up * tall
        } else {
            back + normal * (RADIUS + 0.05)
        };
        let was = at;
        depenetrate_along(world, &mut scratch, &mut at, up, half, RADIUS, &mut Vec::new());
        let room = at.distance(was) < 0.5 && current.is_none_or(|c| c.is_open_space(at, world));
        // (Still in sight: not pushed out through a thin wall, nor through a
        // warp's end.)
        if room && world.warps.stop(eye, at).is_none() && world.clear(eye, at) {
            return Some((at, s.map));
        }
    }
    None
}

/// Blink: holding right click aims, letting go goes.
#[allow(clippy::too_many_arguments)]
fn blink(
    time: Res<Time>,
    keys: Keys,
    (game, spawn, settings, possession): (Res<GameState>, Res<SpawnSettings>, Res<PlayerSettings>, Res<Possession>),
    current: Option<Res<CurrentWorld>>,
    mut tools: ResMut<Tools>,
    mut player: ResMut<Player>,
    mut world: ResMut<CollisionWorld>,
    mut effects: ResMut<Effects>,
    mut sfx: ResMut<Sfx>,
) {
    tools.rest -= time.delta_secs();
    if let Some((.., since)) = &mut tools.blinked {
        *since += time.delta_secs();
    }
    let button = using(Spawnable::Blink, (&*spawn, &*game, &*settings, &*possession), &player);
    let (on, held) = (button.is_some(), button.is_some_and(|b| keys.pressed(b)));
    // (Not from a seat, nor lying limp or dead.)
    if !on || player.seat.is_some() || player.puppet || player.limp || player.dead {
        tools.blink = None;
        return;
    }
    if held {
        let half = if player.mode == MoveMode::Walk { HALF } else { 0.0 };
        tools.blink = Some(landing(&mut world, current.as_deref(), player.sight(), settings.blink_reach, half));
        return;
    }
    // Let go: there, if there was somewhere.
    let Some(Some((to, map))) = tools.blink.take() else { return };
    if tools.rest > 0.0 {
        return;
    }
    (tools.rest, tools.flash) = (BLINK_REST, 1.0);
    let from = player.pos;
    // (Through a warp, the streak seen comes out of its far end: from where
    // the body would have been on that side.)
    tools.blinked = Some((if map.is_same() { from } else { map.point(from) }, to, 0.0));
    let up = world.pull.up(to);
    effects.burst(Burst::Zap, from, player.up());
    effects.burst(Burst::Zap, to, up);
    sfx.at(Sound::Blink, from);
    sfx.play(Sound::Blink);
    // (Standing as the world has up there: carried round to it, so the
    // view faces as nearly as it can the way it did; through a warp, as
    // going through turns it first.)
    let p = &mut *player;
    if !map.is_same() {
        turned_through(p, map, world.pull.level());
    }
    p.frame.snap(up);
    (p.pos, p.vel, p.grounded, p.ground_body, p.coast, p.dash, p.rope) = (to, Vec3::ZERO, false, None, false, 0.0, None);
    p.trail.push(to - up * (HALF + RADIUS - 0.08));
}

/// The body's frame, and so the way it looks, turned as going through a
/// warp turns them (`map`). In a level world, where a body's frame is the
/// world's, the view's turned instead: its heading and how far it looks up
/// or down, as the way it looks comes out (its heading kept, if that's
/// straight up or down).
fn turned_through(p: &mut Player, map: Map, level: bool) {
    if !level {
        p.frame = map.frame(p.frame);
        return;
    }
    let look = map.dir(p.frame.look(p.yaw, p.pitch) * Vec3::NEG_Z);
    let ahead = map.dir(p.frame.facing(p.yaw));
    let flat = if Vec2::new(look.x, look.z).length() > 1e-3 { look } else { ahead };
    let yaw = (-flat.x).atan2(-flat.z);
    p.heading += yaw - p.yaw;
    (p.yaw, p.pitch) = (yaw, look.y.clamp(-1.0, 1.0).asin().clamp(-1.55, 1.55));
}

/// The rope from the hand to the hook, and the hook, while it's out:
/// through warps, each piece of it where it really is (from the hand to the
/// first warp, from the other end of that on, and so on to the hook).
fn draw(
    tools: Res<Tools>,
    player: Res<Player>,
    settings: Res<PlayerSettings>,
    world: Res<CollisionWorld>,
    held: Res<crate::models::AvatarHand>,
    mut transforms: Query<&mut Transform>,
) {
    let (Some(rope), Some(hook)) = (tools.rope, tools.hook) else { return };
    let hidden = Transform::from_scale(Vec3::splat(1e-4));
    let pieces = tools.pieces.iter().flatten().copied();
    let Some(at) = tools.hook_at() else {
        for e in [rope, hook].into_iter().chain(pieces) {
            if let Ok(mut tf) = transforms.get_mut(e) {
                *tf = hidden;
            }
        }
        return;
    };
    // (In third person, from the body's left hand.)
    let mut from = held.0.filter(|_| player.behind() && player.free.is_none()).unwrap_or_else(|| hand(&player, &tools, player.fov(settings.fov)));
    // (Through warps, as the rope goes now: through those the body's gone
    // through since the hook last looked, and from the hand where it really
    // is, if that's through one the body's middle isn't yet.)
    let mut via = tools.via;
    if !world.warps.is_empty() && tools.towing.is_none() {
        for (into, out) in player.rope.iter().flat_map(|r| r.crossed.iter()) {
            via.near(into, out, true);
        }
        if let Some(p) = world.warps.pass(player.pos, from) {
            from = p.landed(from);
            via.near(p.entrance().id, p.exit().id, true);
        }
    }
    let mut ends = [(from, at); MOST + 1];
    let mut n = 0;
    if let Some(u) = via.unfold(&world.warps).filter(|u| !u.is_empty()) {
        n = u.len();
        let through = u.through(&[(from, 0), (u.image(n, at), n)]);
        for (k, end) in ends.iter_mut().enumerate().take(n + 1) {
            let start = if k == 0 { from } else { u.map(k).point(through[k - 1].0) };
            *end = (start, if k == n { at } else { u.map(k).point(through[k].0) });
        }
    }
    let lines = std::iter::once(rope).chain(pieces);
    for (k, e) in lines.enumerate() {
        let Ok(mut tf) = transforms.get_mut(e) else { continue };
        let (a, b) = ends[k.min(MOST)];
        if k <= n {
            let rotation = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::NEG_Z));
            *tf = Transform { translation: a, rotation, scale: Vec3::new(1.0, a.distance(b), 1.0) };
        } else if *tf != hidden {
            *tf = hidden;
        }
    }
    let (a, b) = ends[n];
    let way = (b - a).normalize_or((at - from).normalize_or(Vec3::NEG_Z));
    if let Ok(mut tf) = transforms.get_mut(hook) {
        *tf = Transform::from_translation(at).with_rotation(Quat::from_rotation_arc(Vec3::NEG_Z, way));
    }
}

/// Aiming a blink: a ring where the feet would be and a line up to the
/// head (up as the world has it there); a cross where the crosshair is if
/// there's no room.
fn aim_blink(mut gizmos: Gizmos<EffectGizmos>, tools: Res<Tools>, player: Res<Player>, world: Res<CollisionWorld>) {
    // Just blinked (seen from outside): a streak from where the body left
    // to where it landed, fading fast.
    if let Some((from, to, since)) = tools.blinked
        && since < STREAK
        && (player.behind() || player.free.is_some())
    {
        let fade = 1.0 - since / STREAK;
        let up = player.up();
        let side = (to - from).cross(up).normalize_or(Vec3::X) * 0.12;
        for (k, lift) in [(0.0, 0.0), (1.0, 0.45), (-1.0, -0.45)] {
            let off = side * k + up * lift;
            gizmos.line(from + off, to + off, Color::srgba(0.6, 0.92, 1.0, fade * if k == 0.0 { 0.95 } else { 0.5 }));
        }
    }
    let Some(to) = tools.blink.map(|to| to.map(|(at, _)| at)) else { return };
    let color = Color::srgba(0.55, 0.9, 1.0, 0.8);
    match to {
        Some(at) => {
            let half = if player.mode == MoveMode::Walk { HALF } else { 0.0 };
            let frame = world.pull.frame(at);
            let feet = at - frame.up() * (half + RADIUS - 0.03);
            let flat = Isometry3d::new(feet, frame.0 * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
            gizmos.circle(flat, RADIUS + 0.1, color);
            gizmos.circle(flat, RADIUS * 0.5, color.with_alpha(0.5));
            gizmos.line(feet, at + frame.up() * EYE, color.with_alpha(0.5));
        }
        None => {
            let (eye, dir) = player.sight();
            let at = eye + dir * 4.0;
            let (u, v) = (dir.any_orthonormal_vector() * 0.15, dir.cross(dir.any_orthonormal_vector()) * 0.15);
            let red = Color::srgba(1.0, 0.4, 0.35, 0.8);
            gizmos.line(at - u - v, at + u + v, red);
            gizmos.line(at - u + v, at + u - v, red);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::gee;

    /// A floor 100 m across at y = 0, and a wall 6 m high across x = 8.
    fn yard() -> CollisionWorld {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-50.0, 0.0, -50.0), at(50.0, 0.0, -50.0), at(50.0, 0.0, 50.0), at(-50.0, 0.0, 50.0));
        let (e, f, g, h) = (at(8.0, 0.0, -50.0), at(8.0, 0.0, 50.0), at(8.0, 6.0, 50.0), at(8.0, 6.0, -50.0));
        CollisionWorld::new(vec![[a, c, b], [a, d, c], [e, f, g], [e, g, h]], 2.0)
    }

    #[test]
    fn blinks_land_on_floors_and_off_walls() {
        let mut w = yard();
        let eye = Vec3::new(0.0, 1.45, 0.0);
        // At the floor ahead: standing on it there.
        let down = (Vec3::new(5.0, 0.0, 0.0) - eye).normalize();
        let at = landing(&mut w, None, (eye, down), 25.0, HALF).expect("room on the floor").0;
        assert!((at.x - 5.0).abs() < 0.6 && (at.y - (HALF + RADIUS)).abs() < 0.1, "{at}");
        // At the wall: just off it, on this side.
        let at = landing(&mut w, None, (eye, Vec3::X), 25.0, HALF).expect("room by the wall").0;
        assert!(at.x < 8.0 - RADIUS + 0.01 && at.x > 7.0, "{at}");
        // Out of reach of anything: as far as it goes, in mid-air.
        let at = landing(&mut w, None, (eye, Vec3::new(-1.0, 0.3, 0.0).normalize()), 10.0, HALF).expect("room in the air").0;
        assert!((at.distance(eye) - 10.0).abs() < 0.6, "{at}");
    }

    #[test]
    fn a_blink_seen_through_a_warp_lands_on_the_far_side_turned_as_going_through_would_turn_it() {
        use crate::procedural::pull::Frame;
        use crate::procedural::warp::{Gate, Warps, facing};
        // A doorway 4 m ahead, facing the eye; its other end 20 m west,
        // facing east. Aimed through it at the floor: there, out of the far
        // end, standing on the floor east of it.
        let mut w = yard();
        let door = |at: Vec3, front: Vec3| Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), Vec2::new(0.7, 1.1));
        w.warps = Warps::with_pairs(&[(door(Vec3::new(0.0, 1.2, -4.0), Vec3::Z), door(Vec3::new(-20.0, 1.2, 0.0), Vec3::X))]);
        let eye = Vec3::new(0.0, 1.45, 0.0);
        let down = Vec3::new(0.0, -0.2, -1.0).normalize();
        let (at, map) = landing(&mut w, None, (eye, down), 25.0, HALF).expect("room over there");
        assert!((at.x - (-20.0 + 0.65 / 0.2)).abs() < 0.6 && at.z.abs() < 0.01 && (at.y - (HALF + RADIUS)).abs() < 0.1, "{at}");
        assert!(map.dir(Vec3::NEG_Z).distance(Vec3::X) < 1e-4);
        // Not through it: as before.
        let beside = (Vec3::new(3.0, 0.0, -5.0) - eye).normalize();
        assert!(landing(&mut w, None, (eye, beside), 25.0, HALF).is_some_and(|(at, map)| map.is_same() && (at.x - 3.0).abs() < 0.6));
        // Gone through, looking a little down: looking east now, as far
        // down; the body's frame still the world's.
        let mut p = Player::default();
        p.place(eye, Vec3::NEG_Z);
        p.pitch = -0.2;
        turned_through(&mut p, map, true);
        assert!(p.frame.level() && p.frame.facing(p.yaw).distance(Vec3::X) < 1e-4 && (p.pitch + 0.2).abs() < 1e-4, "{} {}", p.yaw, p.pitch);
        // Off the level, the frame's turned, the view with it.
        let mut q = Player::default();
        q.pitch = -0.2;
        turned_through(&mut q, map, false);
        assert!((q.frame.look(q.yaw, q.pitch) * Vec3::NEG_Z).distance(map.dir(Frame::LEVEL.look(0.0, -0.2) * Vec3::NEG_Z)) < 1e-4);
    }

    #[test]
    fn blinks_land_standing_on_any_side_of_a_planetoid() {
        use bevy::ecs::system::RunSystemOnce;
        // Aimed at a ball's side, up at its underside, and at it well round
        // from there: standing on it there, out along the way up.
        let mut w = crate::effects::ball_world(10.0, None);
        let tall = HALF + RADIUS + 0.05;
        for out in [Vec3::Z, Vec3::new(0.02, -1.0, 0.0).normalize(), Vec3::new(1.0, -1.0, 0.0).normalize()] {
            let at = landing(&mut w, None, (out * 16.0, -out), 25.0, HALF).expect("room on it").0;
            // (Right over where it was aimed, stood clear of it: not put
            // beside it as by a wall and pushed out.)
            let aimed = out * 16.0 - out * (25.0 * w.ray(out * 16.0, -out * 9.0).unwrap().t);
            assert!(at.distance(aimed + w.pull.up(aimed) * tall) < 1e-3 && (at.length() - (10.0 + tall)).abs() < 0.03, "aimed in along {out}: at {at}");
        }
        // Blinking there from beside it: the body's put there, standing
        // as up is there.
        let mut app = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        app.insert_resource(time);
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Right);
        app.insert_resource(mouse);
        app.insert_resource(GameState { menu_open: false, ..default() });
        app.insert_resource(SpawnSettings { chosen: Spawnable::Blink, ..default() });
        app.insert_resource(PlayerSettings { weapon: crate::combat::Weapon::Empty, ..default() });
        app.insert_resource(Possession::default());
        app.insert_resource(Tools::default());
        let mut player = Player::default();
        player.place(Vec3::new(0.0, 0.0, 17.0), Vec3::NEG_Z);
        app.insert_resource(player);
        app.insert_resource(w);
        app.insert_resource(Effects::default());
        app.insert_resource(Sfx::default());
        app.run_system_once(blink).unwrap();
        app.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Right);
        app.run_system_once(blink).unwrap();
        let p = app.resource::<Player>();
        let up = app.resource::<CollisionWorld>().pull.up(p.pos);
        assert!((p.pos.length() - (10.0 + tall)).abs() < 0.1 && p.pos.z > 9.0, "blinked to {}", p.pos);
        assert!(p.frame.up().distance(up) < 1e-4 && up.z > 0.99, "standing along {} where up is {up}", p.frame.up());
    }

    /// A world with what [`grapple`] needs, the game running, the hook
    /// picked and right click held, and the player at `at` in `mode`
    /// looking along +x at the yard's wall.
    fn hooking(world: CollisionWorld, at: Vec3, mode: MoveMode) -> World {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Right);
        w.insert_resource(mouse);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(SpawnSettings { chosen: Spawnable::Grapple, ..default() });
        w.insert_resource(PlayerSettings { weapon: crate::combat::Weapon::Empty, ..default() });
        w.insert_resource(Possession::default());
        w.insert_resource(Tools { armed: true, ..default() });
        let mut player = Player::default();
        player.mode = mode;
        player.place(at, Vec3::X);
        w.insert_resource(player);
        w.insert_resource(world);
        w.insert_resource(Props::default());
        w.insert_resource(Sfx::default());
        w.insert_resource(Driving::default());
        w.insert_resource(crate::combat::Combat::default());
        w
    }

    /// `frames` of the hook and then the body's movement (nothing pressed
    /// but right click).
    fn reel(w: &mut World, frames: usize) {
        use bevy::ecs::system::RunSystemOnce;
        for _ in 0..frames {
            w.run_system_once(grapple).unwrap();
            w.resource_scope(|w, mut world: Mut<CollisionWorld>| {
                let settings = w.resource::<PlayerSettings>().clone();
                let mut player = w.resource_mut::<Player>();
                crate::player::step(&mut player, &mut world, &settings, crate::player::MoveInput::default(), 1.0 / 60.0);
            });
        }
    }

    #[test]
    fn the_hook_bites_and_reels_in_flying_and_swimming() {
        // Flying in the yard, and swimming in it flooded: thrown at the wall
        // 8 m off, it bites and the body's reeled in to it.
        let mut flooded = yard();
        flooded.water = 3.0;
        for (label, world, mode, at) in
            [("flying", yard(), MoveMode::Fly, Vec3::new(0.0, 3.0, 0.0)), ("swimming", flooded, MoveMode::Walk, Vec3::new(0.0, 2.0, 0.0))]
        {
            let mut w = hooking(world, at, mode);
            reel(&mut w, 8);
            let tools = w.resource::<Tools>();
            assert!(matches!(tools.line, Line::In { bite: Bite::World, .. }), "{label}: the hook's {:?}", tools.line);
            let p = w.resource::<Player>();
            assert!(p.rope.is_some(), "{label}: no rope");
            assert_eq!(p.swimming, label == "swimming");
            let start = p.pos.x;
            assert!(start < 2.0, "{label}: already at {}", p.pos);
            reel(&mut w, 90);
            let p = w.resource::<Player>();
            assert!(p.rope.is_some() && p.pos.x > 7.0, "{label}: from {start} to {}", p.pos);
        }
    }

    #[test]
    fn lying_limp_the_hook_lets_go_and_the_left_hand_is_out_of_view() {
        use bevy::ecs::system::RunSystemOnce;
        // Hooked into the wall, then knocked limp: the hook's let go of, the
        // rope gone, and it isn't thrown again while lying there (nor, the
        // button still held, on getting up).
        let mut w = hooking(yard(), Vec3::new(0.0, 1.45, 0.0), MoveMode::Walk);
        reel(&mut w, 30);
        assert!(matches!(w.resource::<Tools>().line, Line::In { .. }));
        w.resource_mut::<Player>().limp = true;
        w.run_system_once(grapple).unwrap();
        assert!(matches!(w.resource::<Tools>().line, Line::Stowed) && w.resource::<Player>().rope.is_none());
        w.run_system_once(grapple).unwrap();
        assert!(matches!(w.resource::<Tools>().line, Line::Stowed));
        w.resource_mut::<Player>().limp = false;
        w.run_system_once(grapple).unwrap();
        assert!(matches!(w.resource::<Tools>().line, Line::Stowed), "thrown again with the button never let go");
        // The left hand in first person, with the hook picked: there in
        // view; lying limp (the view behind the body), not.
        let hook = w.spawn(Transform::default()).id();
        let orb = w.spawn(Transform::default()).id();
        let mut tools = w.resource_mut::<Tools>();
        (tools.left, tools.fist) = (Some([hook, orb]), FIST_REST);
        w.insert_resource(crate::models::FirstPersonHand::default());
        // (The fist, and the hook in it: there once the fist's been drawn
        // where the tool has it, not before, as when it's on its way back
        // from other work.)
        let shown = |w: &mut World, limp: bool| {
            w.resource_mut::<Player>().limp = limp;
            w.run_system_once(left_hand).unwrap();
            let before = w.get::<Transform>(hook).unwrap().scale.x > 0.01;
            let fist = w.resource_mut::<crate::models::FirstPersonHand>().settle_left();
            w.run_system_once(left_hand).unwrap();
            w.resource_mut::<crate::models::FirstPersonHand>().settle_left();
            (fist, before, w.get::<Transform>(hook).unwrap().scale.x > 0.01)
        };
        assert_eq!(shown(&mut w, false), (true, false, true));
        assert_eq!(shown(&mut w, true), (false, false, false));
        assert_eq!(shown(&mut w, false), (true, false, true));
        // Walking, the fist bobs; sat in a vehicle going just as fast, it
        // doesn't (it's the vehicle that's going).
        let fist = |w: &mut World| {
            let mut at = Vec::new();
            for _ in 0..12 {
                w.run_system_once(left_hand).unwrap();
                at.push(w.get::<Transform>(hook).unwrap().translation);
                w.resource_mut::<crate::models::FirstPersonHand>().settle_left();
            }
            at.iter().map(|p| p.y).fold(f32::MIN, f32::max) - at.iter().map(|p| p.y).fold(f32::MAX, f32::min)
        };
        {
            let mut p = w.resource_mut::<Player>();
            (p.vel, p.grounded) = (Vec3::X * 8.0, true);
        }
        let walking = fist(&mut w);
        w.resource_mut::<Player>().seat = Some(Vehicle::new(crate::vehicles::Kind::Sedan, Vec3::ZERO, Quat::IDENTITY).seat());
        let driving = fist(&mut w);
        w.resource_mut::<Player>().seat = None;
        assert!(walking > 1e-3 && driving < 1e-5, "the fist went up and down {walking} m walking, {driving} m driving");
        // A blink isn't aimed lying limp.
        w.resource_mut::<SpawnSettings>().chosen = Spawnable::Blink;
        w.insert_resource(Effects::default());
        w.resource_mut::<Player>().limp = true;
        w.run_system_once(blink).unwrap();
        assert!(w.resource::<Tools>().blink.is_none());
        w.resource_mut::<Player>().limp = false;
        w.run_system_once(blink).unwrap();
        assert!(w.resource::<Tools>().blink.is_some());
    }

    #[test]
    fn dying_stows_the_hook() {
        // Hooked into the wall, or with the hook still flying out: the
        // player dies and comes back elsewhere; nothing's hooked, and with
        // the button still held, nothing's thrown again until it's let go.
        for frames in [30, 2] {
            let mut w = hooking(yard(), Vec3::new(0.0, 1.45, 0.0), MoveMode::Walk);
            reel(&mut w, frames);
            assert!(!matches!(w.resource::<Tools>().line, Line::Stowed), "after {frames}: not thrown");
            w.resource_mut::<crate::combat::Combat>().deaths += 1;
            w.resource_mut::<Player>().place(Vec3::new(-20.0, 1.45, 10.0), Vec3::NEG_X);
            reel(&mut w, 60);
            let (tools, p) = (w.resource::<Tools>(), w.resource::<Player>());
            assert!(matches!(tools.line, Line::Stowed) && p.rope.is_none(), "after {frames}: the hook's {:?}", tools.line);
            w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Right);
            reel(&mut w, 1);
            w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
            reel(&mut w, 1);
            assert!(!matches!(w.resource::<Tools>().line, Line::Stowed), "after {frames}: not thrown again");
        }
    }

    use crate::procedural::warp::{Gate, facing};

    /// An end of a warp at `at`, its front facing `front`, `half` its size
    /// each way, called `id`.
    fn end(at: Vec3, front: Vec3, half: Vec2, id: u64) -> Gate {
        Gate { id, ..Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), half) }
    }

    /// A skylight: an end 4 m across hung face down 6 m up, its twin as big
    /// 20 m east facing up, under a ceiling 8 m over it; the player under
    /// the first, 2 m up, looking up into it, the hook picked.
    fn skylight() -> World {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(10.0, 14.0, -10.0), at(30.0, 14.0, -10.0), at(30.0, 14.0, 10.0), at(10.0, 14.0, 10.0));
        let mut world = CollisionWorld::new(vec![[a, b, c], [a, c, d]], 2.0);
        let half = Vec2::splat(2.0);
        world.warps = Warps::with_pairs(&[(end(at(0.0, 6.0, 0.0), Vec3::NEG_Y, half, 1), end(at(20.0, 6.0, 0.0), Vec3::Y, half, 2))]);
        let mut w = hooking(world, at(0.0, 2.0, 0.0), MoveMode::Walk);
        w.resource_mut::<Player>().pitch = 1.5;
        w
    }

    /// One frame of the hook, then the body's step; how its rope pulled it
    /// in the step, and the warp it went through in it, if any.
    fn hooked_frame(w: &mut World) -> (Vec3, Option<Map>) {
        reel(w, 1);
        let p = w.resource::<Player>();
        (p.rope.map_or(Vec3::ZERO, |r| r.pull), p.warped)
    }

    #[test]
    fn a_hook_through_a_warp_bites_beyond_it_and_swings_the_body_about_the_opening() {
        // Fired up into the skylight: out of its twin, into the ceiling over
        // that. The rope's as long as the two pieces (up to the skylight,
        // and from its twin to the hook), held to the hook as it's seen
        // through it; nothing pulls it along the straight way to where the
        // hook really is.
        let mut w = skylight();
        w.resource_mut::<PlayerSettings>().reel_speed = 0.0;
        reel(&mut w, 12);
        let tools = w.resource::<Tools>();
        let Line::In { at, bite: Bite::World } = tools.line else { panic!("the hook's {:?}", tools.line) };
        assert!(at.y > 13.9 && at.x > 15.0, "in the ceiling at {at}");
        assert_eq!(tools.via.ids(), &[1]);
        let warps = w.resource::<CollisionWorld>().warps.clone();
        let image = warps.map(1).point(at);
        let p = w.resource::<Player>();
        let rope = p.rope.expect("a rope");
        let pieces = warps.legs(p.pos, image);
        assert!(pieces.len() == 2 && pieces[1].to.distance(at) < 3e-3, "{pieces:?}");
        let sum: f32 = pieces.iter().map(|l| l.length()).sum();
        assert!(rope.anchor.distance(image) < 1e-4 && (rope.length - sum).abs() < 0.3, "held to {} ({image}), {} m long, the pieces {sum} m", rope.anchor, rope.length);
        // Pushed sideways, it swings about the hook as it's seen through
        // the skylight: out and back, as far from that as the rope's long
        // all the while, straight through the opening.
        let length = rope.length;
        w.resource_mut::<Player>().vel.x = 2.0;
        let (mut most, mut least) = (0.0f32, 0.0f32);
        for frame in 0..240 {
            reel(&mut w, 1);
            let (p, tools) = (w.resource::<Player>(), w.resource::<Tools>());
            let off = p.pos.distance(image) - length;
            assert!(off.abs() < 0.3 && tools.beyond == 0.0, "frame {frame}: at {}, {off} m further than the rope, {} m beyond the rim", p.pos, tools.beyond);
            (most, least) = (most.max(p.pos.x), least.min(p.pos.x));
        }
        assert!(most > 1.0 && least < -0.5, "swung from {least} to {most}");
    }

    #[test]
    fn reeled_in_through_a_warp_the_body_goes_through_and_on_without_a_jerk() {
        // Hooked through the skylight and reeled in: drawn up to it, through
        // it (out of its twin), and on up to the hook; the rope's pull and
        // the body's speed the same across the frame it went through (as
        // the warp turns them), and plain once it's through.
        let mut w = skylight();
        reel(&mut w, 12);
        let mut was = (Vec3::ZERO, Vec3::ZERO);
        let mut through = None;
        for frame in 0..120 {
            let (pull, warped) = hooked_frame(&mut w);
            let vel = w.resource::<Player>().vel;
            if let Some(map) = warped {
                through = Some((frame, map.dir(was.0), pull, map.dir(was.1), vel));
            }
            was = (pull, vel);
        }
        let (frame, pull_was, pull, vel_was, vel) = through.expect("never went through");        assert!(pull.distance(pull_was) < 0.05 * pull_was.length().max(1.0), "frame {frame}: pulled {pull_was} then {pull}");
        assert!(vel.distance(vel_was) < 0.1 * vel_was.length().max(1.0) && vel_was.length() > 5.0, "frame {frame}: going {vel_was} then {vel}");
        let (p, tools) = (w.resource::<Player>(), w.resource::<Tools>());
        let Line::In { at, .. } = tools.line else { panic!("the hook's {:?}", tools.line) };
        assert!(tools.via.is_empty() && p.rope.is_some_and(|r| r.anchor == at), "{:?}, held to {:?}", tools.via, p.rope.map(|r| r.anchor));
        assert!(p.pos.x > 18.0 && p.pos.distance(at) < crate::player::SHORTEST + 0.6, "at {}, the hook at {at}", p.pos);
    }

    #[test]
    fn swung_past_the_edge_of_the_opening_the_rope_catches_on_its_rim_and_comes_off_again() {
        // Hooked through the skylight, set in a ceiling of its own now: swung
        // hard sideways, the straight way to the hook as it's seen would go
        // through the ceiling beside the opening; the rope's caught on the
        // opening's edge instead, held there (never pulled through the
        // ceiling), and let off again as it swings back.
        let mut w = skylight();
        {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
            let mut tris = Vec::new();
            for (lo, hi) in [(at(-10.0, 0.0, -10.0), at(-2.0, 0.0, 10.0)), (at(2.0, 0.0, -10.0), at(10.0, 0.0, 10.0)), (at(-2.0, 0.0, -10.0), at(2.0, 0.0, -2.0)), (at(-2.0, 0.0, 2.0), at(2.0, 0.0, 10.0))] {
                let (a, b, c, d) = (at(lo.x, 6.0, lo.z), at(hi.x, 6.0, lo.z), at(hi.x, 6.0, hi.z), at(lo.x, 6.0, hi.z));
                tris.extend([[a, b, c], [a, c, d]]);
            }
            let (a, b, c, d) = (at(10.0, 14.0, -10.0), at(30.0, 14.0, -10.0), at(30.0, 14.0, 10.0), at(10.0, 14.0, 10.0));
            tris.extend([[a, b, c], [a, c, d]]);
            let warps = w.resource::<CollisionWorld>().warps.clone();
            let mut world = CollisionWorld::new(tris, 2.0);
            world.warps = warps;
            w.insert_resource(world);
        }
        w.resource_mut::<PlayerSettings>().reel_speed = 0.0;
        reel(&mut w, 12);
        assert!(matches!(w.resource::<Tools>().line, Line::In { .. }));
        w.resource_mut::<Player>().vel.x = 9.0;
        let (mut caught, mut off) = (0, 0);
        for frame in 0..200 {
            reel(&mut w, 1);
            let (p, tools) = (w.resource::<Player>(), w.resource::<Tools>());
            let Some(rope) = p.rope else { panic!("frame {frame}: let go") };
            let skylight = w.resource::<CollisionWorld>().warps.gates()[0];
            if tools.beyond > 0.0 {
                // (On its edge; the body this side of the ceiling, and not
                // further from where it's caught than the rope.)
                let l = skylight.local(rope.anchor);
                assert!(l.z.abs() < 1e-3 && (l.x.abs() - 2.0).abs().min((l.y.abs() - 2.0).abs()) < 1e-3, "frame {frame}: caught at {l}");
                assert!(p.pos.y < 6.0 && p.pos.distance(rope.anchor) < rope.length + 0.3, "frame {frame}: at {}, caught at {}", p.pos, rope.anchor);
                caught += 1;
            } else if caught > 0 {
                off += 1;
            }
        }
        assert!(caught > 10 && off > 0, "caught for {caught} frames, off again for {off}");
    }

    #[test]
    fn closing_or_taking_away_a_warp_the_rope_goes_through_lets_the_hook_go() {
        for close in [true, false] {
            let mut w = skylight();
            reel(&mut w, 12);
            assert!(matches!(w.resource::<Tools>().line, Line::In { .. }) && w.resource::<Tools>().via.len() == 1);
            {
                let mut world = w.resource_mut::<CollisionWorld>();
                world.warps = if close {
                    // (Made one way from the far end: the skylight can't be
                    // gone into.)
                    let g = world.warps.gates().to_vec();
                    Warps::with_pairs(&[(Gate { open: false, ..g[0] }, g[1])])
                } else {
                    Warps::default()
                };
            }
            reel(&mut w, 1);
            let (tools, p) = (w.resource::<Tools>(), w.resource::<Player>());
            assert!(matches!(tools.line, Line::Stowed) && p.rope.is_none(), "closed {close}: the hook's {:?}", tools.line);
        }
    }

    /// [`hooking`] in a world for the simulation too: a floor, the player
    /// on it looking along +x into a doorway 6 m off, whose other end
    /// stands 20 m away facing +z; and what's put down 6 m out of that by
    /// `put` (made in the simulation), aimed at so high.
    fn doorway(put: impl FnOnce(&mut World, Vec3) -> (Entity, f32)) -> (World, Entity) {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-50.0, 0.0, -50.0), at(50.0, 0.0, -50.0), at(50.0, 0.0, 50.0), at(-50.0, 0.0, 50.0));
        let tris = vec![[a, c, b], [a, d, c]];
        let mut world = CollisionWorld::new(tris.clone(), 2.0);
        let half = Vec2::new(0.7, 1.1);
        world.warps = Warps::with_pairs(&[(end(at(6.0, 1.0, 0.0), Vec3::NEG_X, half, 1), end(at(-10.0, 1.0, 20.0), Vec3::Z, half, 2))]);
        let mut w = hooking(world, at(0.0, HALF + RADIUS, 0.0), MoveMode::Walk);
        let mut props = Props::default();
        props.physics.set_world(&tris);
        w.insert_resource(props);
        w.insert_resource(crate::props::PropAssets::blank());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Effects::default());
        w.insert_resource(crate::gravity::Grip::default());
        w.insert_resource(crate::physics::PhysicsSettings::default());
        w.insert_resource(crate::props::PhysicsReadout::default());
        let (thing, high) = put(&mut w, at(-10.0, 0.0, 26.0));
        // (Aimed at where it's seen through the doorway, 12 m straight on.)
        let eye = w.resource::<Player>().eye();
        w.resource_mut::<Player>().pitch = (at(12.0, high, 0.0) - eye).normalize().y.asin();
        (w, thing)
    }

    #[test]
    fn hooked_through_a_warp_a_crate_is_dragged_to_it_and_through() {
        use bevy::ecs::system::RunSystemOnce;
        // Hooked into the crate through the doorway, the body backing away
        // (not reeling in): the crate comes to the doorway's far end, through
        // it, and on, the rope plain once it's through.
        let (mut w, made) = doorway(|w, at| {
            let made = w
                .run_system_once(move |mut commands: Commands, assets: Res<crate::props::PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                    crate::props::spawn_crate(&mut commands, &assets, &mut meshes, &mut props, at + Vec3::Y * 0.25, Quat::IDENTITY, 0.5)
                })
                .unwrap();
            (made, 0.3)
        });
        w.resource_mut::<PlayerSettings>().reel_speed = 0.0;
        for _ in 0..5 {
            w.run_system_once(crate::props::simulate).unwrap();
        }
        let (mut bit, mut through) = (false, None);
        for frame in 0..240 {
            w.run_system_once(grapple).unwrap();
            w.resource_scope(|w, mut world: Mut<CollisionWorld>| {
                let settings = w.resource::<PlayerSettings>().clone();
                let back = crate::player::MoveInput { dir: Vec2::NEG_Y, ..default() };
                let input = if matches!(w.resource::<Tools>().line, Line::In { .. }) { back } else { default() };
                crate::player::step(&mut w.resource_mut::<Player>(), &mut world, &settings, input, 1.0 / 60.0);
            });
            w.run_system_once(crate::props::simulate).unwrap();
            let tools = w.resource::<Tools>();
            bit |= matches!(tools.line, Line::In { bite: Bite::Prop(e, _), .. } if e == made) && tools.via.len() == 1;
            if w.resource::<Props>().warped.iter().any(|(went, _)| *went == Went::Prop(made)) {
                through = Some(frame);
            }
            if through.is_some() && frame > through.unwrap() + 2 {
                break;
            }
        }
        assert!(bit, "never bit the crate through the doorway: {:?}", w.resource::<Tools>().line);
        assert!(through.is_some(), "the crate never came through");
        reel(&mut w, 1);
        let tools = w.resource::<Tools>();
        let Line::In { at, bite: Bite::Prop(..) } = tools.line else { panic!("let go: {:?}", tools.line) };
        assert!(tools.via.is_empty() && at.x < 6.0 && at.z.abs() < 1.0, "the crate's at {at}, through {:?}", tools.via);
    }

    #[test]
    fn hooked_through_a_warp_a_creature_is_pulled_along_the_far_piece() {
        // The doorway's far end faces +z: the rope's far piece runs from the
        // creature back towards it along -z, though it's along +x the body's
        // pulled.
        use crate::enemies::{Brain, Species};
        let (mut w, who) = doorway(|w, at| {
            let mut rng = crate::maze::Rng::new(3);
            (w.spawn(Creature::bare(Brain::new(Species::Walker, at + Vec3::Y * 0.9, 1.0, &mut rng))).id(), 0.9)
        });
        let mut bit = None;
        for _ in 0..20 {
            let before = w.get::<Creature>(who).unwrap().brain.body.vel;
            reel(&mut w, 1);
            let after = w.get::<Creature>(who).unwrap().brain.body.vel;
            if matches!(w.resource::<Tools>().line, Line::In { bite: Bite::Creature(..), .. }) && after != before {
                bit = Some(after - before);
                break;
            }
            // (It stands where it is: nothing steps it.)
            w.get_mut::<Creature>(who).unwrap().brain.body.vel = Vec3::ZERO;
        }
        let tug = bit.expect("never bit it, or never pulled it").normalize();
        assert!(tug.z < -0.95 && w.resource::<Tools>().via.len() == 1, "pulled along {tug}");
        let rope = w.resource::<Player>().rope.unwrap();
        assert!(rope.anchor.x > 11.0 && rope.anchor.z.abs() < 0.5, "held to {}", rope.anchor);
    }

    #[test]
    fn the_rope_holds_swings_and_reels_in() {
        // Hanging 5 m under a hook, going sideways: it swings round, never
        // further out than the rope.
        let anchor = Vec3::new(0.0, 10.0, 0.0);
        let mut rope = Rope::new(anchor, 5.0, 0.0, crate::player::SHORTEST);
        let (mut pos, mut vel, dt) = (Vec3::new(0.0, 5.0, 0.0), Vec3::new(6.0, 0.0, 0.0), 1.0 / 60.0);
        let mut highest = pos.y;
        for _ in 0..120 {
            vel.y -= gee() * dt;
            rope.hold(pos, &mut vel, dt);
            pos += vel * dt;
            highest = highest.max(pos.y);
            assert!(pos.distance(anchor) < 5.3, "{pos}");
        }
        // (6 m/s swings it up by about v²/2g.)
        assert!(highest > 5.4 && highest < 6.2, "{highest}");
        // Reeled in, it comes up to the hook.
        rope.reel = 10.0;
        for _ in 0..120 {
            vel.y -= gee() * dt;
            rope.hold(pos, &mut vel, dt);
            pos += vel * dt;
        }
        assert!(pos.distance(anchor) < crate::player::SHORTEST + 0.6, "{pos}");
    }
}
