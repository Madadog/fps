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

use crate::collision::{CollisionWorld, depenetrate_along};
use crate::effects::{Burst, EffectGizmos, Effects};
use crate::enemies::{Creature, CreatureSet, Hitbox, Side, Who, first_hit};
use crate::gravity;
use crate::models::{Shape, srgb};
use crate::player::{EYE, GROUND_Y, HALF, MoveMode, Player, PlayerSet, RADIUS, Rope};
use crate::possess::Possession;
use crate::procedural::warp::Map;
use crate::props::Props;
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
    /// What the body should show of them.
    pub fn shown(&self) -> ToolsShown {
        let hook = match self.line {
            Line::Stowed => None,
            Line::Out { at, .. } => Some((at, false)),
            Line::In { at, .. } => Some((at, true)),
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
    let rope = commands.spawn((Mesh3d(meshes.add(line.mesh())), MeshMaterial3d(material.clone()), hidden)).id();
    commands.insert_resource(Tools { rope: Some(rope), hook: Some(hook), fist: FIST_REST, ..default() });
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

/// Right click with `tool` picked works it just now: playing, the mouse
/// for aiming (the menu shut, or open beside the world), nothing in hand
/// that uses right click, and not driving a creature.
fn using(tool: Spawnable, (spawn, game, settings, possession): (&SpawnSettings, &GameState, &PlayerSettings, &Possession)) -> bool {
    spawn.chosen == tool
        && game.aiming()
        && !settings.weapon.uses_right_click()
        && possession.creature.is_none()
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

/// The grappling hook: out while right click's held, biting into what it
/// meets, then holding the body (or the vehicle it's in) on its rope; what
/// it's in kept up with, and pulled on.
#[allow(clippy::too_many_arguments)]
fn grapple(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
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
    let on = using(Spawnable::Grapple, (&*spawn, &*game, &*settings, &*possession));
    let held = mouse.pressed(MouseButton::Right);
    // Died: the hook's stowed and the rope dropped, and it waits for the
    // button to be let go before it's thrown again.
    if tools.deaths != combat.deaths {
        tools.deaths = combat.deaths;
        (tools.line, tools.towing, tools.armed, player.rope) = (Line::Stowed, None, false, None);
        return;
    }
    tools.armed |= !held || !on;
    // (On foot, swimming or flying: not in noclip, nor lying limp or dead;
    // nor with the hands on the arthropod's sticks.)
    let armed = player.seat.is_some_and(|s| s.armed);
    let able = player.mode != MoveMode::Noclip && player.free.is_none() && !player.puppet && !player.limp && !player.dead && !armed;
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
    let from = hand(&player, &tools, player.fov(settings.fov));
    match tools.line {
        Line::Stowed => {
            if !tools.armed {
                return;
            }
            tools.armed = false;
            // From the hand to what the crosshair's on (in third person,
            // the hand's off the line of sight).
            let (eye, look) = player.sight();
            let reach = settings.grapple_reach;
            let target = world.ray(eye, eye + look * reach).map_or(eye + look * reach, |h| eye + look * (reach * h.t));
            tools.line = Line::Out { at: from, dir: (target - from).normalize_or(look), gone: 0.0 };
            tools.towed = seat;
            sfx.play(Sound::GrappleFire);
        }
        Line::Out { at, dir, gone } => {
            // On out, into the first thing it meets: the world (or what's
            // in it), or a creature.
            let step = (settings.grapple_speed.max(1.0) * dt).min(settings.grapple_reach - gone);
            let to = at + dir * step;
            let wall = world.ray(at, to);
            let reach = wall.map_or(step, |w| w.t * step);
            let mut boxes: Vec<Hitbox> = Vec::new();
            for (e, c) in &creatures {
                if c.brain.alive() {
                    c.brain.hitboxes(Who::Creature(e), &mut boxes);
                }
            }
            let bite = match first_hit(&boxes, (Side::None, Who::Player), at, dir, reach) {
                Some((Hitbox { who: Who::Creature(e), .. }, t)) => {
                    let point = at + dir * t;
                    creatures.get(e).ok().map(|(_, c)| (point, Bite::Creature(e, point - c.brain.body.pos)))
                }
                _ => wall.map(|w| {
                    let point = at + dir * reach;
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
            };
            match bite {
                Some((point, bite)) => {
                    tools.line = Line::In { at: point, bite };
                    let rope = |from: Vec3| Rope::new(point, from.distance(point), settings.reel_speed, settings.grapple_min);
                    match tools.towed.and_then(|e| rides.get(e).ok()) {
                        Some(ride) => tools.towing = Some(rope(tow_point(&ride.v))),
                        None => player.rope = Some(rope(player.pos)),
                    }
                    sfx.at(Sound::GrappleHook, point);
                }
                // Nothing in reach: it comes back.
                None if gone + step >= settings.grapple_reach - 1e-3 => tools.line = Line::Stowed,
                None => tools.line = Line::Out { at: to, dir, gone: gone + step },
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
                Bite::Prop(e, local) => cubes.index(e).and_then(|k| {
                    let b = world.boxes().get(k as usize)?;
                    let point = b.pos + b.rot * local;
                    cubes.kick(k, point, -pull);
                    Some(point)
                }),
                Bite::Vehicle(k, local) => world.boxes().get(k).map(|b| b.pos + b.rot * local),
                Bite::Creature(e, offset) => creatures.get_mut(e).ok().filter(|(_, c)| c.brain.alive()).map(|(_, mut c)| {
                    let b = &mut c.brain;
                    b.body.vel -= pull / gravity::weight(b.species);
                    b.body.pos + offset
                }),
            };
            match now {
                Some(point) => {
                    tools.line = Line::In { at: point, bite };
                    for rope in [player.rope.as_mut(), tools.towing.as_mut()].into_iter().flatten() {
                        (rope.anchor, rope.reel, rope.pull) = (point, settings.reel_speed, Vec3::ZERO);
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
                // What it was in is gone.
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
    mouse: Res<ButtonInput<MouseButton>>,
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
    let on = using(Spawnable::Blink, (&*spawn, &*game, &*settings, &*possession));
    let held = mouse.pressed(MouseButton::Right);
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

/// The rope from the hand to the hook, and the hook, while it's out.
fn draw(
    tools: Res<Tools>,
    player: Res<Player>,
    settings: Res<PlayerSettings>,
    held: Res<crate::models::AvatarHand>,
    mut transforms: Query<&mut Transform>,
) {
    let (Some(rope), Some(hook)) = (tools.rope, tools.hook) else { return };
    let hidden = Transform::from_scale(Vec3::splat(1e-4));
    let Some(at) = tools.hook_at() else {
        for e in [rope, hook] {
            if let Ok(mut tf) = transforms.get_mut(e) {
                *tf = hidden;
            }
        }
        return;
    };
    // (In third person, from the body's left hand.)
    let from = held.0.filter(|_| player.behind() && player.free.is_none()).unwrap_or_else(|| hand(&player, &tools, player.fov(settings.fov)));
    let way = (at - from).normalize_or(Vec3::NEG_Z);
    if let Ok(mut tf) = transforms.get_mut(rope) {
        let rotation = Quat::from_rotation_arc(Vec3::Y, way);
        *tf = Transform { translation: from, rotation, scale: Vec3::new(1.0, from.distance(at), 1.0) };
    }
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
    use crate::player::GRAVITY;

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

    #[test]
    fn the_rope_holds_swings_and_reels_in() {
        // Hanging 5 m under a hook, going sideways: it swings round, never
        // further out than the rope.
        let anchor = Vec3::new(0.0, 10.0, 0.0);
        let mut rope = Rope::new(anchor, 5.0, 0.0, crate::player::SHORTEST);
        let (mut pos, mut vel, dt) = (Vec3::new(0.0, 5.0, 0.0), Vec3::new(6.0, 0.0, 0.0), 1.0 / 60.0);
        let mut highest = pos.y;
        for _ in 0..120 {
            vel.y -= GRAVITY * dt;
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
            vel.y -= GRAVITY * dt;
            rope.hold(pos, &mut vel, dt);
            pos += vel * dt;
        }
        assert!(pos.distance(anchor) < crate::player::SHORTEST + 0.6, "{pos}");
    }
}
