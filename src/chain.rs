//! The ball and chain cannon: left click fires an iron ball out along the
//! crosshair, on a chain from the cannon. The chain pays out behind it as
//! far as it goes, up to its length, and there it's brought up short: the
//! ball and the one holding the cannon each tugged by the other, as heavy
//! as each is (a big ball yanks you after it; a small one's stopped dead
//! and swings round). The ball's a prop like any other ([`crate::props`]):
//! it bounces and rolls, knocks things about and hurts whoever it hits
//! going fast ([`crate::gravity::crush`]), never the one who fired it.
//! Walked away from, it's dragged along behind, or holds you back.
//!
//! Right click winds the chain in, as fast as the settings say, drawing in
//! the end they say ([`Retract`]). You to the ball (as it's set at first):
//! up a wall it went over, across a gap, swinging under it as on the
//! grappling hook's rope ([`crate::player::Rope`] holds the body to it), and
//! over the edge of what's in the way if the ball's up on it; the chain
//! doesn't pull on the ball while it's wound, so it stays where it lies.
//! The ball to you: it's hauled back, you held where you are. Both ways:
//! the two come together as heavy as each is against the other, a small
//! ball flying back, a big one hardly stirring. The winch hauls no faster
//! than a little over its speed, and stalls against what won't come. Wound
//! in, the chain stays as short as it got. Winding with the ball in reach
//! catches it back in the cannon, ready to fire again; a left click while
//! it's out only says so.
//!
//! The chain wraps round the corners of the world it comes round (the
//! world's own surfaces: not props or vehicles), each end held towards the
//! nearest bend by what's left of the chain beyond the rest of the way, and
//! slips off a corner once the straight way past it is clear on the side
//! it came round from (gone on round a post or a tree, the way past is
//! clear on its far side, but the chain's still round it): over the top of
//! a wall, the ball hangs down behind it, and winding draws the player up
//! to the top and over (round a pillar, the chain shortens as it winds
//! round). ([`wrap`] finds the corners: where the straight way to an end
//! went from clear to blocked as that end moved, looked at every so often
//! along its way, so as not to miss anything thin it went past at once.)
//! Slack, it slides along the edges it's round ([`slide`]): towards where
//! the way round is shortest (along the top of a wall, after the one
//! walking along beside it), and down an edge that slopes as far as some
//! of the slack lets it (down a post or a tree, to the ground); come to
//! the end of one, on round the corner onto the next (off the top of a
//! wall, round its end and down that), or off it. Taut, it holds where it
//! is.
//!
//! Putting the cannon away, getting into a vehicle, going limp, dying or
//! flying through walls brings the ball back into the cannon at once; so
//! does losing it off the bottom of the world.
//!
//! The chain's drawn as links from the cannon's mouth round its bends to
//! the ball (and round what's in the way of the mouth, off to the side of
//! the body), hanging in a curve where it's slack, resting on what's under
//! it; each link hung in the next, drawn smaller (and nearer together)
//! close to the eye in first person, as the cannon is.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::combat::{Arsenal, Combat, Weapon, WeaponSet};
use crate::enemies::Creature;
use crate::models::{Shape, srgb};
use crate::physics::{self, Stuff};
use crate::player::{AIM_HOLD, HALF, MoveMode, Player, RADIUS, Rope, TAKE_UP};
use crate::possess::Possession;
use crate::props::{Prop, PropAssets, Props};
use crate::sfx::{Sfx, Sound};
use crate::{GameState, PlayerSettings};

/// How fast the ball leaves the cannon (m/s), besides how the player's
/// going.
const LAUNCH: f32 = 30.0;
/// What the player weighs against the ball (kg), as against what the
/// grappling hook's in.
const WEIGHT: f32 = 80.0;
/// After the ball's caught, the next can't be fired for this long (s).
const REST: f32 = 0.3;
/// Wound in, the ball's caught this near (m) beyond touching the body (its
/// middle, as far from the body's middle as the body reaches down and out,
/// and the ball's radius): reeled in to a quarter of a metre nearer.
const CATCH: f32 = 0.4;
/// Wound against something in the way for so long (s), the ball more than
/// so far above the feet (m), the player's lifted this far (m) over the
/// ball's height, up to so far.
const CLIMB: (f32, f32, f32, f32) = (0.1, 0.5, 0.35, 3.5);
/// The ball's size (m across) as the settings may have it.
pub const SIZES: (f32, f32) = (0.06, 1.2);
/// How far the chain's links are drawn apart, as a share of how long each
/// is; each so long for each metre of the ball's radius, within these (m);
/// at most so many of them (further apart, and as much longer, to reach).
const PITCH: f32 = 0.78;
const LINK: (f32, f32, f32) = (1.2, 0.1, 0.4);
const MOST_LINKS: usize = 640;
/// How many links there are to start with (more are made as they're
/// wanted, showing a frame or two later).
const FIRST_LINKS: usize = 320;
/// Points along the chain's curve, from the cannon to the ball (from one
/// bend to the next).
const SAMPLES: usize = 32;
/// At most so many bends round the world's corners; each so far off its
/// corner (m); slipping off one when the straight way past it is clear even
/// so much further into it (m). Each end's way since it was last looked at
/// looked along every so far (m) for what the chain's come round.
const BENDS: usize = 48;
const GAP: f32 = 0.04;
const SLIP: f32 = 0.03;
const SWEEP: f32 = 0.1;
/// Slipping off a bend, the way from it across to the straight way is
/// looked along so many times, from one end of that to the other.
const FAN: usize = 16;
/// How many times over where the way to an end came against something is
/// halved, to find it.
const EDGE_LOOKS: usize = 20;
/// Slack, a bend slides along the edge it's round as freely as there's so
/// much more chain than reaches round (m), up to so fast (m/s); down an
/// edge that slopes (from not at all to freely, as steeply as these: the
/// sine of its slope) as far as lets out so much of its share of the slack.
const SAG: f32 = 0.25;
const SLIDE: f32 = 12.0;
const SLOPE: (f32, f32) = (0.15, 0.5);
const DROP: f32 = 0.5;
/// Slid, the edge is found again across it from so far out either side
/// (m).
const ACROSS: f32 = 0.25;
/// Two bends no further apart than this (m), round edges that meet no
/// further off: they're taken for one, round the corner there, if that's a
/// shorter way round.
const MEET: f32 = 1.0;

/// How heavy an iron ball `across` metres across is (kg).
pub fn heft(across: f32) -> f32 {
    let r = across * 0.5;
    4.0 / 3.0 * PI * r * r * r * Stuff::Steel.density()
}

/// The ball's radius (m), as big as the settings have it across.
fn radius(settings: &PlayerSettings) -> f32 {
    settings.chain_ball.clamp(SIZES.0, SIZES.1) * 0.5
}

/// Which end winding the chain in draws in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retract {
    /// The player, to the ball (the chain doesn't pull the ball).
    ToBall,
    /// The ball, to the player (the chain doesn't pull the player).
    ToYou,
    /// Both together, as heavy as each is against the other.
    Both,
}

impl Retract {
    pub const ALL: [Retract; 3] = [Retract::ToBall, Retract::ToYou, Retract::Both];

    pub fn name(self) -> &'static str {
        match self {
            Retract::ToBall => "You to the ball",
            Retract::ToYou => "The ball to you",
            Retract::Both => "Both ways",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Retract::ToBall => "Only you're drawn in, to the ball; the chain doesn't pull it",
            Retract::ToYou => "Only the ball's drawn in, to you; the chain doesn't pull you",
            Retract::Both => "You and the ball are drawn together, as heavy as each is",
        }
    }

    /// Winding, each end's share of the pull (the player's, the ball's), the
    /// ball weighing `mass` (kg).
    fn shares(self, mass: f32) -> (f32, f32) {
        match self {
            Retract::ToBall => (1.0, 0.0),
            Retract::ToYou => (0.0, 1.0),
            Retract::Both => by_weight(mass),
        }
    }
}

/// Each end's share of a pull (the player's, the ball's): as heavy as the
/// other is against them both.
fn by_weight(mass: f32) -> (f32, f32) {
    (mass / (mass + WEIGHT), WEIGHT / (mass + WEIGHT))
}

/// The cannon's ball and chain.
#[derive(Resource, Default)]
pub struct Chain {
    /// The ball, while it's out of the cannon (a prop); none, it's in.
    pub ball: Option<Entity>,
    /// How big it is (its radius, m), and where its middle was and how it
    /// was going when last looked at.
    pub radius: f32,
    pub at: Vec3,
    pub vel: Vec3,
    /// How much chain's out (m), and whether it's been wound in since the
    /// ball was fired (then it doesn't pay out again: it stays as short as
    /// it got).
    pub out: f32,
    wound: bool,
    /// Where it's bent round the corners of the world it's come round, from
    /// the player's end to the ball's (each just off its corner); where the
    /// two ends were when last looked at (to see what they've come round
    /// since); and how much of it's beyond the bend nearest the player, as
    /// it was when the player's rope was last set (the rope holds the
    /// rest).
    pub bends: Vec<Vec3>,
    ends: (Vec3, Vec3),
    beyond: f32,
    /// The bends left where they were when it last slid ([`slide`]).
    still: Vec<Still>,
    /// Being wound in just now; pulling just now.
    pub winding: bool,
    pub taut: bool,
    /// How many times the player had died when last looked (dying brings
    /// the ball back).
    deaths: u32,
    /// Until the next can be fired (s); until the winding next clicks (s);
    /// how long it's been wound against something in the way (s).
    rest: f32,
    click: f32,
    held_back: f32,
}

impl Chain {
    /// The ball's out of the cannon.
    pub fn out(&self) -> bool {
        self.ball.is_some()
    }

    /// How it is, in a few words (for a scripted run's log: see
    /// [`crate::debug`]).
    pub fn shown(&self) -> String {
        if !self.out() {
            return "in".to_string();
        }
        let how = match (self.winding, self.taut) {
            (true, _) => " winding",
            (false, true) => " taut",
            _ => "",
        };
        let bends = if self.bends.is_empty() { String::new() } else { format!(" bent {}", self.bends.len()) };
        format!("{:.2} m out{how}{bends} ball {:.2}", self.out, self.at)
    }
}

pub struct ChainPlugin;

impl Plugin for ChainPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chain>()
            .add_systems(Startup, setup)
            .add_systems(Update, (ready, draw.after(WeaponSet)));
    }
}

/// A new world: the ball's gone with the old one.
pub fn reset(mut chain: ResMut<Chain>) {
    *chain = Chain::default();
}

/// What the chain's drawn with: a link (a ring a metre long, lying across
/// x, along z), dark iron, and the links made so far (tiny while they
/// aren't wanted: one only just made isn't drawn for a frame or two).
#[derive(Resource)]
struct Links {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    links: Vec<Entity>,
}

impl Links {
    fn more(&mut self, commands: &mut Commands) {
        let tiny = Transform::from_scale(Vec3::splat(1e-4));
        let link = (Mesh3d(self.mesh.clone()), MeshMaterial3d(self.material.clone()), tiny, Visibility::Visible);
        self.links.push(commands.spawn(link).id());
    }
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    // Two straight sides joined round each end by half a circle, of round
    // wire: a metre long and half as wide overall.
    let (wire, wide, straight) = (0.085, 0.18, 0.235);
    let iron = srgb(110, 112, 118);
    let half = |middle: f32, from: f32, toward: f32| {
        (0..=6).map(move |k| {
            let a = from + PI * k as f32 / 6.0;
            Vec3::new(wide * a.cos(), 0.0, middle - toward * wide * a.sin())
        })
    };
    let path: Vec<Vec3> = half(-straight, 0.0, 1.0).chain(half(straight, PI, 1.0)).collect();
    let mut ring = Shape::default();
    for (k, &p) in path.iter().enumerate() {
        ring.tube(p, path[(k + 1) % path.len()], (wire, wire), 6, iron);
        ring.ball(p, Vec3::splat(wire), 0, iron);
    }
    let material = materials.add(StandardMaterial { base_color: Color::WHITE, metallic: 0.6, perceptual_roughness: 0.5, ..default() });
    let mut links = Links { mesh: meshes.add(ring.mesh()), material, links: Vec::new() };
    for _ in 0..FIRST_LINKS {
        links.more(&mut commands);
    }
    commands.insert_resource(links);
}

/// A ball as the cannon would fire it, kept tiny in front of the view so
/// that its look (and its mesh, made for each size) is ready to draw the
/// moment one's fired: one only just made isn't drawn for some frames, as
/// isn't the first prop in a world.
#[derive(Component)]
struct Ready(f32);

fn ready(
    mut commands: Commands,
    settings: Res<PlayerSettings>,
    assets: Option<Res<PropAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut props: ResMut<Props>,
    camera: Option<Single<Entity, With<crate::MainCamera>>>,
    mut made: Query<(&mut Ready, &mut Mesh3d)>,
) {
    let (Some(assets), Some(camera)) = (assets, camera) else { return };
    let r = radius(&settings);
    let ball = physics::Shape::Ball(r);
    match made.single_mut() {
        Ok((mut ready, mut mesh)) => {
            if ready.0 != r {
                (ready.0, mesh.0) = (r, props.mesh(&mut meshes, ball, Stuff::Steel));
            }
        }
        Err(_) => {
            let tiny = Transform::from_xyz(0.0, 0.0, -0.5).with_scale(Vec3::splat(1e-4));
            let look = (Mesh3d(props.mesh(&mut meshes, ball, Stuff::Steel)), MeshMaterial3d(assets.look(Stuff::Steel, false)));
            commands.spawn((Ready(r), look, tiny, Visibility::Visible, ChildOf(*camera)));
        }
    }
}

/// The body can work the cannon now: it's in hand, on foot, swimming or
/// flying (not in noclip, nor in a seat), not lying limp or dead, nor
/// driving a creature or off with the free camera.
fn able(settings: &PlayerSettings, player: &Player, possession: &Possession) -> bool {
    settings.weapon == Weapon::Chain
        && player.seat.is_none()
        && player.mode != MoveMode::Noclip
        && !(player.limp || player.knocked || player.dead || player.puppet)
        && player.free.is_none()
        && possession.creature.is_none()
}

/// Firing the ball, winding it in, catching it, and holding the player and
/// the ball to each other by the chain: once the simulation's stepped, for
/// the next frame (the player's step holds the body to the ball where it is
/// now, and the ball's kicked for its share of the pull in the simulation's
/// next step).
#[allow(clippy::too_many_arguments)]
pub fn wield(
    mut commands: Commands,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    (game, settings, possession): (Res<GameState>, Res<PlayerSettings>, Res<Possession>),
    (mut combat, mut arsenal): (ResMut<Combat>, ResMut<Arsenal>),
    mut chain: ResMut<Chain>,
    mut player: ResMut<Player>,
    mut world: ResMut<CollisionWorld>,
    mut props: ResMut<Props>,
    (assets, mut meshes): (Option<Res<PropAssets>>, Option<ResMut<Assets<Mesh>>>),
    mut sfx: ResMut<Sfx>,
    mut creatures: Query<(Entity, &mut Creature)>,
    balls: Query<(), With<Prop>>,
) {
    let dt = if game.simulating() { time.delta_secs().min(0.05) } else { 0.0 };
    chain.rest -= dt;
    let died = std::mem::replace(&mut chain.deaths, combat.deaths) != combat.deaths;
    let able = able(&settings, &player, &possession);
    let left = mouse.pressed(MouseButton::Left) && game.aiming();
    let Some(ball) = chain.ball else {
        // In the cannon: fired on a click.
        if settings.weapon != Weapon::Chain || !combat.trigger(game.aiming(), left) || !able || chain.rest > 0.0 {
            return;
        }
        let (Some(assets), Some(meshes)) = (assets, meshes.as_deref_mut()) else { return };
        let r = radius(&settings);
        // Out of the cannon's mouth at whatever the crosshair's on.
        let (eye, dir) = player.sight();
        let target = eye + dir * world.ray(eye, eye + dir * 80.0).map_or(80.0, |h| h.t * 80.0);
        let from = crate::combat::muzzle(&player, Weapon::Chain, game.models, player.fov(settings.fov), target);
        let aim = (target - from).normalize_or(dir);
        let Some(at) = mouth(&mut world, &player, (eye, from), aim, r) else {
            arsenal.say("No room to fire the ball".to_string());
            sfx.play(Sound::DryFire);
            combat.armed = false;
            return;
        };
        let vel = aim * LAUNCH + player.vel;
        let ball = crate::props::launch(&mut commands, &assets, meshes, &mut props, physics::Shape::Ball(r), Stuff::Steel, (at, Quat::IDENTITY), vel);
        let out = player.pos.distance(at);
        *chain = Chain { ball: Some(ball), radius: r, at, vel, out, deaths: chain.deaths, ends: (player.pos, at), ..default() };
        (combat.since_shot, combat.armed) = (0.0, false);
        player.aim_hold = AIM_HOLD;
        sfx.cue(Sound::GrenadeFire, None, 1.0, 0.6);
        crate::combat::alert(&mut creatures, player.pos);
        return;
    };
    // Out: back in the cannon at once if it can't be held now, or it's gone.
    let there = balls.contains(ball);
    if died || !able || !there {
        back(&mut chain, &mut player, &mut commands, there);
        return;
    }
    // (Clicked again: it says so, and the click's used up.)
    if combat.trigger(game.aiming(), left) {
        combat.armed = false;
        arsenal.say("The ball's out: right click winds it in".to_string());
    }
    // (Not in the simulation yet, made just now; or the game's paused.)
    let Some(k) = props.index(ball).filter(|_| dt > 0.0) else { return };
    let Some(b) = world.boxes().get(k as usize).copied() else { return };
    (chain.at, chain.vel) = (b.pos, b.vel);
    let winding = game.aiming() && mouse.pressed(MouseButton::Right);
    // Each end's share of the pull: as heavy as the other is against them
    // both; winding, as the settings say which end it draws in.
    let mass = b.mass.max(0.1);
    let (mine, its) = if winding { settings.chain_retract.shares(mass) } else { by_weight(mass) };
    let (p, d) = (player.pos, player.pos.distance(b.pos));
    let reach = HALF + RADIUS + chain.radius + CATCH;
    // Wound in with it in reach: caught.
    if winding && d <= reach {
        back(&mut chain, &mut player, &mut commands, true);
        chain.rest = REST;
        sfx.play(Sound::Reload);
        return;
    }
    // The chain's way: round the corners of the world it's come round since,
    // and off those it's slipped off; slack, slid along them. Each end's
    // nearest bend (or the other end), which way that is from it and how
    // far; how long the way is.
    let was = std::mem::replace(&mut chain.ends, (p, b.pos));
    wrap(&mut world, &mut chain.bends, was, (p, b.pos));
    let slack = chain.out - way_round(&[&[p][..], &chain.bends, &[b.pos]].concat());
    let Chain { bends, still, .. } = &mut *chain;
    slide(&mut world, bends, (p, b.pos), slack, dt, still);
    let bent = !chain.bends.is_empty();
    let first = chain.bends.first().copied().unwrap_or(b.pos);
    let last = chain.bends.last().copied().unwrap_or(p);
    let (near, far) = (p.distance(first), b.pos.distance(last));
    let (to_first, to_last) = ((first - p) / near.max(1e-3), (last - b.pos) / far.max(1e-3));
    let between = way_round(&chain.bends);
    let way = if bent { near + between + far } else { d };
    // What's out: paid out as far as it reaches, up to the chain's length,
    // until it's been wound; then as much as the player's step reeled it in
    // to.
    let shortest = reach - 0.25;
    let rope = player.rope.unwrap_or_else(|| Rope::new(first, chain.out - chain.beyond, 0.0, shortest));
    let mut had = if chain.wound { rope.length + chain.beyond } else { chain.out };
    if winding && !chain.winding {
        chain.wound = true;
        had = had.min(way).max(shortest);
    }
    let full = settings.chain_length.max(shortest);
    let out = if chain.wound { had.min(full) } else { had.max(way).min(full) };
    // (Wound against what won't come, it stalls: no shorter than it reaches
    // but for the stretch that pulls at its speed, so what's held back isn't
    // flung on when it's let go.)
    let reel = if winding { settings.chain_reel.max(0.0) } else { 0.0 };
    let stall = way - (reel * dt / TAKE_UP + 0.05);
    let out = if winding { out.max(stall.min(full)) } else { out };
    // Each end held to its nearest bend by what's left of the chain past
    // the rest of the way, the other end's going on along it as though that
    // bend went with it (bent, along the chain; straight, the other end's
    // own going). (Paying out, all of it that would pay out: neither end's
    // held till it's all out. As far as it reaches, the two going apart
    // would pull, and the bent way round's a hair longer than its parts.)
    let held = if chain.wound { out } else { full };
    let (rest_mine, rest_its) = if bent { (between + far, near + between) } else { (0.0, 0.0) };
    let (going_mine, going_its) = if bent {
        (to_first * -b.vel.dot(to_last), to_last * -player.vel.dot(to_first))
    } else {
        (b.vel, player.vel)
    };
    // The ball's share of the pull, for the simulation's next step (the
    // player's step takes the player's).
    let mut back_along = Rope { going: going_its, ..Rope::new(last, held - rest_its, 0.0, shortest) };
    if let Some((dir, more)) = back_along.wanted(b.pos, b.vel, dt) {
        if its > 0.0 && more > 0.0 {
            props.kick(k, b.pos, dir * (more * its * mass));
        }
        // (Brought up short: a clank.)
        if !chain.taut && more > 6.0 {
            sfx.cue(Sound::GrappleHook, Some(b.pos), (more / 15.0).clamp(0.4, 1.2), 0.7);
        }
    }
    // Wound against what's in the way (pulled at it a moment, or up to the
    // corner it's bent over, not coming any nearer), what it's drawn to
    // well above the feet: up over it, as though climbing (a hop as high as
    // that and a little more, unless it's rising already; and drawn to as
    // far above it as the body's tall, so it's not pulled back down
    // against what's in the way as it rises, but up over its edge).
    let closing = player.vel.dot(to_first) + b.vel.dot(to_last);
    let held_back = winding && closing < 0.3 * reel;
    chain.held_back = if held_back { chain.held_back + dt } else { 0.0 };
    let mut toward = first;
    if chain.held_back > CLIMB.0 && mine > 0.0 && player.mode == MoveMode::Walk {
        let up = player.up();
        let high = (first - (player.pos - up * (player.half() + RADIUS))).dot(up);
        let over = (high + CLIMB.2).min(CLIMB.3);
        let rise = player.vel.dot(up);
        let hop = (2.0 * world.pull.accel(player.pos).length() * over.max(0.0)).sqrt();
        if high > CLIMB.1 {
            toward = first + up * 2.0 * (player.half() + RADIUS);
            if rise < hop * 0.5 {
                player.launch(up * (hop - rise.max(0.0)));
            }
        }
    }
    // Winding: the ratchet clicking as it comes in.
    chain.click -= dt;
    if winding && chain.click <= 0.0 && out < chain.out - 1e-3 {
        chain.click = 0.08;
        sfx.cue(Sound::DryFire, None, 0.2, 1.5);
    }
    (chain.out, chain.taut, chain.winding) = (out, back_along.taut, winding);
    // (Winding, no faster than a little over its speed: as fast as the
    // winch can haul. Bent, the player's drawn right up to the corner.)
    let most = if winding { reel * 1.2 + 2.0 } else { f32::INFINITY };
    let shortest = if bent { RADIUS + 0.1 } else { shortest };
    // (Aimed above the corner, the rope's as much longer as that is
    // further, and as much less of it is beyond.)
    let lift = toward.distance(p) - near;
    let length = held - rest_mine + lift;
    player.rope = Some(Rope { anchor: toward, going: going_mine, length, reel, shortest, share: mine, most, pull: Vec3::ZERO, ..rope });
    chain.beyond = rest_mine - lift;
}

/// The ball's back in the cannon (gone from the world, if it's still
/// there), and the chain with it.
fn back(chain: &mut Chain, player: &mut Player, commands: &mut Commands, there: bool) {
    if let Some(ball) = chain.ball.take()
        && there
    {
        commands.entity(ball).despawn();
    }
    player.rope = None;
    (chain.out, chain.taut, chain.winding, chain.wound, chain.beyond) = (0.0, false, false, false, 0.0);
    chain.bends.clear();
    chain.still.clear();
}

/// The chain's `bends` kept up as its two ends (the player's, the ball's)
/// have gone from `was` to `now`: off each corner it's slipped off (the
/// straight way past it clear, on the side it came round from), and round
/// each it's come round (the straight way from an end to its nearest bend,
/// or the other end, not clear any more, or not at some time between),
/// as many as there's room for. (One end at a time: the player's first,
/// the ball still where it was, then the ball's. Both going at once, from
/// where each is now the other's last place may be out of sight already,
/// round what neither saw come between them.)
fn wrap(world: &mut CollisionWorld, bends: &mut Vec<Vec3>, was: (Vec3, Vec3), now: (Vec3, Vec3)) {
    let between = (now.0, was.1);
    wrap_by(world, bends, was, between);
    wrap_by(world, bends, between, now);
}

/// [`wrap`], as the ends went at once.
fn wrap_by(world: &mut CollisionWorld, bends: &mut Vec<Vec3>, was: (Vec3, Vec3), now: (Vec3, Vec3)) {
    slip_off(world, bends, now);
    for _ in 0..2 {
        let next = bends.first().copied().unwrap_or(now.1);
        let Some(to) = swept(world, next, was.0, now.0).filter(|_| bends.len() < BENDS) else { break };
        let Some(at) = corner(world, next, was.0, to) else { break };
        bends.insert(0, at);
    }
    for _ in 0..2 {
        let next = bends.last().copied().unwrap_or(now.0);
        let Some(to) = swept(world, next, was.1, now.1).filter(|_| bends.len() < BENDS) else { break };
        let Some(at) = corner(world, next, was.1, to) else { break };
        bends.push(at);
    }
}

/// The chain's `bends` between its `ends` (the player's, the ball's), off
/// each corner it's slipped off ([`slips`]).
fn slip_off(world: &mut CollisionWorld, bends: &mut Vec<Vec3>, ends: (Vec3, Vec3)) {
    let mut k = 0;
    while k < bends.len() {
        let (before, after) = around(bends, ends, k);
        if slips(world, before, bends[k], after) {
            // (And the one before may slip off now, round to the next.)
            bends.remove(k);
            k = k.saturating_sub(1);
        } else {
            k += 1;
        }
    }
}

/// What's either side of bend `k` along the chain: the bend before it, or
/// the player's end of `ends`; the one after it, or the ball's.
fn around(bends: &[Vec3], ends: (Vec3, Vec3), k: usize) -> (Vec3, Vec3) {
    (if k == 0 { ends.0 } else { bends[k - 1] }, bends.get(k + 1).copied().unwrap_or(ends.1))
}

/// The chain slack, `slack` m more of it than reaches round its `bends`
/// between its `ends`, for `dt` s: each bend slid along the edge it's round
/// ([`edge_along`]), as freely as there's slack ([`SAG`]), towards where the
/// way round it is shortest; and on an edge that slopes, as much further
/// down it as some of the slack lets it, as steeply as it slopes. Slid
/// past the end of its edge, it's on round whatever edge the chain comes
/// against beyond it, as the way from the bend before it sees it (or off,
/// and maybe slipped off: [`slip_off`]); two round edges that meet, come
/// together there, are one round the corner they meet at ([`cornered`]).
/// (Taut, it's held where it is, as though by how hard it's pressed
/// against what it's round.)
///
/// Those that were left where they were last time (`still`), nothing
/// either side of them moved since, are left again without being looked at
/// (a chain wound round and round a post costs nothing once it's settled);
/// `still` is kept up for next time.
fn slide(
    world: &mut CollisionWorld,
    bends: &mut Vec<Vec3>,
    ends: (Vec3, Vec3),
    mut slack: f32,
    dt: f32,
    still: &mut Vec<Still>,
) {
    let free = (slack / SAG).min(1.0);
    let was = std::mem::take(still);
    if free <= 0.0 || bends.is_empty() {
        return;
    }
    let most = SLIDE * free * dt;
    // (What slack there is is shared out among them all, each of those that
    // slope letting out its share.)
    let share = DROP / bends.len() as f32;
    let mut runs = vec![None; bends.len()];
    for k in 0..bends.len() {
        let (prev, next) = around(bends, ends, k);
        let at = bends[k];
        let left = |s: &&Still| s.around[1] == at && s.around[0].distance(prev) < 1e-3 && s.around[2].distance(next) < 1e-3;
        if let Some(left) = was.iter().find(left) {
            runs[k] = left.runs;
            still.push(*left);
            continue;
        }
        // (Which way its edge runs: by a corner, where it's come to the end
        // of one, either of those that meet there, the one it's come along
        // first, maybe; not to be told at all (right at the corner), as
        // though straight up and down, if there's an edge that way where it
        // goes: down the end of a wall from the corner of its top.)
        let ways = match edge_along(world, prev, at, next) {
            Some((e, None)) => vec![(e, true)],
            Some((e, Some(f))) => vec![(e, true), (f, true)],
            None => vec![(world.pull.up(at), false)],
        };
        runs[k] = (ways.len() == 1 && ways[0].1).then_some(ways[0].0);
        let placed = ways.into_iter().find_map(|way| slid_along(world, (prev, at, next), way, (slack, share), most));
        match placed.filter(|p| p.distance(at) > 1e-4) {
            Some(placed) => {
                slack += way_round(&[prev, at, next]) - way_round(&[prev, placed, next]);
                bends[k] = placed;
                // (Gone off along it, round another, which way that runs
                // isn't known.)
                let d = placed - at;
                runs[k] = runs[k].filter(|e| (d - *e * d.dot(*e)).length() < GAP * 0.5);
            }
            None => still.push(Still { around: [prev, at, next], runs: runs[k] }),
        }
    }
    // Two bends round edges that meet (the chain over a wall's top slid
    // along it to where its end meets it): round the corner they meet at
    // instead, the way round that's shorter, and clear (off the top, round
    // the end and so down it).
    let mut k = 0;
    while k + 1 < bends.len() {
        let met = runs[k].zip(runs[k + 1]).and_then(|edges| cornered(world, bends, ends, k, edges));
        if let Some(at) = met {
            (bends[k], runs[k]) = (at, None);
            bends.remove(k + 1);
            runs.remove(k + 1);
        } else {
            k += 1;
        }
    }
    slip_off(world, bends, ends);
}

/// A bend that was left where it was when the chain last slid ([`slide`]):
/// what was either side of it (and it), and which way the one edge it's
/// round runs, if it's round one.
#[derive(Clone, Copy, Debug)]
pub struct Still {
    around: [Vec3; 3],
    runs: Option<Vec3>,
}

/// How freely a bend slides down an edge for how steeply it slopes, `up`
/// the sine of its slope (one way or the other along it): from not at all
/// to all it can ([`SLOPE`]).
fn steep(up: f32) -> f32 {
    ((up.abs() - SLOPE.0) / (SLOPE.1 - SLOPE.0)).clamp(0.0, 1.0)
}

/// Where a bend at `at`, from `prev` round to `next`, slides to along an
/// edge running `e` (as it's been found to, or not `known` but only taken
/// to), so much slack in the chain (and so much of it its share, as far as
/// it slopes: `slack`), up to `most` m: towards where the way round it's
/// shortest, and down from there as far as its share of the slack (what
/// there'd be with it there) lets it. None if it's not to go anywhere, or
/// can't (taken to run so, only if there's an edge there that does).
fn slid_along(
    world: &mut CollisionWorld,
    (prev, at, next): (Vec3, Vec3, Vec3),
    (e, known): (Vec3, bool),
    (slack, share): (f32, f32),
    most: f32,
) -> Option<Vec3> {
    // How far along the edge from here each end of the way round it is, and
    // how far off it; how long the way round is from so far along it, and
    // where it's shortest (where it's as far along between them as it's as
    // far off the one as the other).
    let foot = |x: Vec3| {
        let d = x - at;
        let s = d.dot(e);
        (s, (d - e * s).length())
    };
    let ((sp, dp), (sn, dn)) = (foot(prev), foot(next));
    let long = |s: f32| (s - sp).hypot(dp) + (s - sn).hypot(dn);
    let short = if dp + dn > 1e-4 { sp + (sn - sp) * dp / (dp + dn) } else { 0.0 };
    let up = e.dot(world.pull.up(at));
    let mut to = short;
    if steep(up) > 0.0 {
        let spare = share * steep(up) * (slack + long(0.0) - long(short)).max(0.0);
        let down = -up.signum();
        let (mut lo, mut hi) = (0.0f32, spare + (sp - short).abs() + (sn - short).abs() + dp + dn);
        for _ in 0..24 {
            let mid = (lo + hi) * 0.5;
            if long(short + down * mid) - long(short) < spare {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        to = short + down * lo;
    }
    let s = to.clamp(-most, most);
    if s.abs() < 1e-4 {
        return None;
    }
    // No further than what's in its own way (the ground at the foot of a
    // post); then just off the edge there (found across it, from the way to
    // the one end round to the way to the other); past the end of it, round
    // whatever the way from the one before comes against beyond (on round
    // the corner); or off it, nothing in the way.
    let mut moved = at + e * s;
    if let Some((t, _)) = world.raycast_static(at, moved) {
        moved = at + e * s * (t - GAP / s.abs()).max(0.0);
    }
    // (Across it from the way to the one end to past it, into it, on the
    // way to the other: so as to come against it however little it's bent
    // round it.)
    let across = |x: Vec3| {
        let d = x - moved;
        (d - e * d.dot(e)).normalize_or_zero()
    };
    let (back, on) = (across(prev), across(next));
    let into = (back + on).normalize_or_zero();
    let (back, on) = (moved + back * ACROSS, moved + (on + into) * ACROSS);
    let here = edge(world, back, moved, on).filter(|(at, ..)| at.distance(moved) < ACROSS);
    let round = here.and_then(|(at, ..)| off_edge(world, at, e, prev, next));
    if round.is_some() || !known {
        return round;
    }
    let beyond = edge(world, prev, moved, next).filter(|(at, ..)| at.distance(moved) < 0.5);
    beyond.and_then(|f| off(world, prev, next, f)).or_else(|| {
        let clear = world.raycast_static(prev, moved).is_none() && world.raycast_static(moved, next).is_none();
        clear.then_some(moved)
    })
}

/// Bend `k` and the next, round edges that meet near by (running `e` and
/// `f`): just off where they meet, if the way round that's in sight of
/// either side of the two and shorter than round them both.
fn cornered(
    world: &mut CollisionWorld,
    bends: &[Vec3],
    ends: (Vec3, Vec3),
    k: usize,
    (e, f): (Vec3, Vec3),
) -> Option<Vec3> {
    let ((prev, _), (_, next)) = (around(bends, ends, k), around(bends, ends, k + 1));
    let (here, there) = (bends[k], bends[k + 1]);
    if here.distance(there) > MEET || e.dot(f).abs() > 0.95 {
        return None;
    }
    // (Each just off its edge, along it: where the two come nearest is
    // as far off both.)
    let (e, f) = (e * (MEET * 2.0), f * (MEET * 2.0));
    let (p, q) = crate::collision::closest_segments(here - e, here + e, there - f, there + f);
    let meet = (p + q) * 0.5;
    if p.distance(q) > GAP * 2.0 || meet.distance(here) > MEET || meet.distance(there) > MEET {
        return None;
    }
    let long = prev.distance(here) + here.distance(there) + there.distance(next);
    let out = -((prev - meet).normalize_or_zero() + (next - meet).normalize_or_zero()).normalize_or_zero();
    let mut tries = (0..3).map(|j| meet + out * (GAP * j as f32));
    tries.find(|&at| {
        prev.distance(at) + at.distance(next) < long - 1e-3
            && world.raycast_static(prev, at).is_none()
            && world.raycast_static(at, next).is_none()
    })
}

/// Which way the edge runs (one way or the other along it) that the chain's
/// bent round at `at`, from `prev` round to `next`: through where the way
/// from `prev` comes against it, as it's bent and a little to either side
/// ([`edge`]). Not along one straight edge, it's at a corner where two
/// meet: which way each of those runs, as it's found them either side of
/// the way it's bent. None if that's not to be found near by.
fn edge_along(world: &mut CollisionWorld, prev: Vec3, at: Vec3, next: Vec3) -> Option<(Vec3, Option<Vec3>)> {
    let n = (at - prev).cross(next - at).normalize_or_zero();
    if n == Vec3::ZERO {
        return None;
    }
    let mut on = |s: f32| {
        let o = n * (s * GAP * 0.5);
        edge(world, prev + o, at + o, next + o).map(|(p, ..)| p).filter(|p| p.distance(at) < 0.5)
    };
    let (a, here, b) = (on(-1.0)?, on(0.0)?, on(1.0)?);
    let e = (b - a).normalize_or_zero();
    let off = (here - a) - e * (here - a).dot(e);
    if e == Vec3::ZERO {
        return None;
    }
    if off.length() < GAP * 0.1 {
        return Some((e, None));
    }
    let (one, other) = ((here - a).normalize_or_zero(), (b - here).normalize_or_zero());
    (one != Vec3::ZERO && other != Vec3::ZERO).then_some((one, Some(other)))
}

/// The first place along the way an end went from `was` to `now` that the
/// straight way to it from `a` isn't clear, if any: looked at every so
/// often ([`SWEEP`]), so that it doesn't go right past something thin
/// (a tree, a post) in a moment, unseen.
fn swept(world: &mut CollisionWorld, a: Vec3, was: Vec3, now: Vec3) -> Option<Vec3> {
    let looks = (was.distance(now) / SWEEP).ceil().clamp(1.0, 8.0) as usize;
    (1..=looks).map(|k| was.lerp(now, k as f32 / looks as f32)).find(|&p| world.raycast_static(a, p).is_some())
}

/// Whether the chain bent round `at`, between `before` and `after`, has
/// slipped off it: the straight way between them is clear, even moved a
/// little further into the corner (so it doesn't come back round it at
/// once), and nothing's left between the two ways (clear from the bend
/// across to it, all along it: [`FAN`] looks). (Gone on round something
/// thin, a post or a tree, the straight way's clear on its far side: the
/// chain's still round it, there between.)
fn slips(world: &mut CollisionWorld, before: Vec3, at: Vec3, after: Vec3) -> bool {
    let along = (after - before).normalize_or_zero();
    let nearest = before + along * (at - before).dot(along);
    let into = (nearest - at).normalize_or_zero() * SLIP;
    let (from, to) = (before + into, after + into);
    world.raycast_static(from, to).is_none()
        && (0..FAN).all(|k| world.raycast_static(at, from.lerp(to, (k as f32 + 0.5) / FAN as f32)).is_none())
}

/// Where a chain from `a`, its other end gone from `was` (in sight of `a`)
/// to `now` (not), has come round what's in the way: just off its edge, on
/// the side that was clear. None if `was` wasn't in sight either, or no
/// such place sees both `a` and `now`.
fn corner(world: &mut CollisionWorld, a: Vec3, was: Vec3, now: Vec3) -> Option<Vec3> {
    let found = edge(world, a, was, now)?;
    off(world, a, now, found)
}

/// Just off an edge as [`edge`] found it from `a` (where, the way from `a`,
/// and back towards where it was clear), in sight of `a` and `now`. (Which
/// faces it meets so near the edge is anyone's guess: it's put off the edge
/// towards the side that was clear, and if that's no good, a little on or
/// back along the way.)
fn off(world: &mut CollisionWorld, a: Vec3, now: Vec3, (edge, along, side): (Vec3, Vec3, Vec3)) -> Option<Vec3> {
    let ways = [side, (side + along * 0.5).normalize_or_zero(), (side - along * 0.5).normalize_or_zero()];
    let mut tries = (1..=3).flat_map(|k| ways.map(|w| edge + w * (GAP * k as f32)));
    tries.find(|at| world.raycast_static(a, *at).is_none() && world.raycast_static(*at, now).is_none())
}

/// Just off an edge running `e` through `on`, the chain round it from
/// `prev` to `next`: straight out from it the way the chain's pressed
/// against it (where each end is from it, across it, put together), as near
/// as is in sight of both ends.
fn off_edge(world: &mut CollisionWorld, on: Vec3, e: Vec3, prev: Vec3, next: Vec3) -> Option<Vec3> {
    let across = |x: Vec3| {
        let d = x - on;
        (d - e * d.dot(e)).normalize_or_zero()
    };
    let out = -(across(prev) + across(next)).normalize_or_zero();
    if out == Vec3::ZERO {
        return None;
    }
    let mut tries = (1..=3).map(|k| on + out * (GAP * k as f32));
    tries.find(|at| world.raycast_static(prev, *at).is_none() && world.raycast_static(*at, next).is_none())
}

/// Where the straight way from `a` to an end gone from `was` (in sight of
/// `a`) to `now` (not) first came against what's in the way, as near its
/// edge as can be found; which way it went from `a`, and which way's off
/// the edge from there, back towards where it was clear. None if `was`
/// wasn't in sight either, or `now` is.
fn edge(world: &mut CollisionWorld, a: Vec3, was: Vec3, now: Vec3) -> Option<(Vec3, Vec3, Vec3)> {
    if world.raycast_static(a, was).is_some() {
        return None;
    }
    // (Where it went from clear to blocked, as near as can be.)
    let (mut clear, mut blocked) = (0.0f32, 1.0f32);
    for _ in 0..EDGE_LOOKS {
        let half = (clear + blocked) * 0.5;
        if world.raycast_static(a, was.lerp(now, half)).is_none() {
            clear = half;
        } else {
            blocked = half;
        }
    }
    // Barely in the way, the way goes into it and out again just by the
    // edge: the edge is between.
    let past = was.lerp(now, blocked);
    let (t, _) = world.raycast_static(a, past)?;
    let into = a + (past - a) * t;
    let edge = world.raycast_static(past, a).map_or(into, |(s, _)| into.lerp(past + (a - past) * s, 0.5));
    // (Back the way it came, towards where it was clear: from where it was
    // found so near, not the difference between the two places, which is
    // too small to tell.)
    let along = (past - a).normalize_or_zero();
    let back = was - now;
    Some((edge, along, (back - along * back.dot(along)).normalize_or_zero()))
}

/// Where a ball of radius `r` comes out of the cannon's mouth at `from`
/// (the eye at `eye`), fired along `aim`: the first place along the way
/// that's clear of the body (as it stands, by a little), the world not in
/// the way of it from the eye; none if the world's in the way first.
fn mouth(world: &mut CollisionWorld, player: &Player, (eye, from): (Vec3, Vec3), aim: Vec3, r: f32) -> Option<Vec3> {
    let up = player.up();
    let half = if player.mode == MoveMode::Walk { player.half() } else { 0.0 };
    let (a, b) = (player.pos - up * half, player.pos + up * half);
    let clear = RADIUS + r + 0.05;
    let off_body = |p: Vec3| {
        let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
        p.distance(a + (b - a) * t) >= clear
    };
    let at = (0..60).map(|k| from + aim * (k as f32 * 0.05)).find(|p| off_body(*p))?;
    world.clear(eye, at + aim * r).then_some(at)
}

/// The chain from `from` to `to` (in sight of each other) with `slack`
/// more of it than reaches between them: points along it, hanging down (as
/// the world has down there) in a curve about as long as that, but resting
/// on whatever's under it, a link's half thickness (`thick`) off it, and
/// through nothing between one point and the next: where two can't see
/// each other, the lower's raised just enough that they can (and so on,
/// till none's in the way: straight from end to end, nothing is), so it
/// comes up over an edge and down off it as steeply as it must.
fn hang(world: &mut CollisionWorld, from: Vec3, to: Vec3, slack: f32, thick: f32) -> [Vec3; SAMPLES + 1] {
    let span = from.distance(to);
    let along = (to - from).normalize_or(Vec3::NEG_Z);
    let up = world.pull.up((from + to) * 0.5);
    let down = -(up - along * up.dot(along)).normalize_or(Vec3::ZERO);
    // (A parabola that deep over that span is as much longer as the slack.)
    let sag = if slack > 0.0 && span > 1e-3 && down != Vec3::ZERO { (3.0 * span * slack / 8.0).sqrt() } else { 0.0 };
    let straight: [Vec3; SAMPLES + 1] = std::array::from_fn(|k| from + (to - from) * (k as f32 / SAMPLES as f32));
    // As deep as it hangs, or down to what's under it.
    let mut deep: [f32; SAMPLES + 1] = std::array::from_fn(|k| {
        let t = k as f32 / SAMPLES as f32;
        let hangs = 4.0 * sag * t * (1.0 - t);
        let reach = hangs + thick;
        match world.raycast_static(straight[k], straight[k] + down * reach) {
            Some((h, _)) if hangs > 0.0 => (reach * h - thick).max(0.0),
            _ => hangs,
        }
    });
    let at = |deep: &[f32; SAMPLES + 1], k: usize| straight[k] + down * deep[k];
    // (Along it a few times over: raising one may come between it and the
    // one before, seen already.)
    for _ in 0..8 {
        let mut raised = false;
        for k in 1..=SAMPLES {
            if deep[k - 1].max(deep[k]) <= 0.0 || world.raycast_static(at(&deep, k - 1), at(&deep, k)).is_none() {
                continue;
            }
            let (lower, other) = if deep[k - 1] > deep[k] { (k - 1, k) } else { (k, k - 1) };
            let (mut clear, mut blocked) = (0.0, deep[lower]);
            for _ in 0..10 {
                let half = (clear + blocked) * 0.5;
                if world.raycast_static(straight[lower] + down * half, at(&deep, other)).is_none() {
                    clear = half;
                } else {
                    blocked = half;
                }
            }
            (deep[lower], raised) = (clear, true);
        }
        if !raised {
            break;
        }
    }
    std::array::from_fn(|k| at(&deep, k))
}

/// Links `size` long (and wide: [`PITCH`] apart) along the way through
/// `points` (each `lengths` along it): where each goes, which way it lies
/// and how big it's drawn, as much smaller where it's drawn smaller
/// (`near`), and as much nearer the one before, so that each still hangs
/// in the next.
fn links_along(points: &[Vec3], lengths: &[f32], size: f32, near: impl Fn(Vec3) -> f32) -> Vec<(Vec3, Vec3, f32)> {
    let total = lengths.last().copied().unwrap_or(0.0);
    let pitch = size * PITCH;
    let (mut placed, mut s, mut seg) = (Vec::new(), 0.0, 0);
    while placed.len() < MOST_LINKS && points.len() >= 2 {
        while seg + 2 < points.len() && lengths[seg + 1] < s {
            seg += 1;
        }
        let (a, b) = (points[seg], points[seg + 1]);
        let f = ((s - lengths[seg]) / (lengths[seg + 1] - lengths[seg]).max(1e-6)).clamp(0.0, 1.0);
        let at = a.lerp(b, f);
        let near = near(at);
        // (The first half a link in from the start.)
        if placed.is_empty() && s < pitch * near * 0.5 {
            s = pitch * near * 0.5;
            continue;
        }
        if s > total {
            break;
        }
        placed.push((at, (b - a).normalize_or(Vec3::NEG_Z), size * near));
        s += pitch * near;
    }
    placed
}

/// How long the way is through `points`, one after another.
fn way_round(points: &[Vec3]) -> f32 {
    points.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// The chain from the cannon's mouth to the ball, link by link, while the
/// ball's out.
#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    chain: Res<Chain>,
    player: Res<Player>,
    (settings, game): (Res<PlayerSettings>, Res<GameState>),
    mut world: ResMut<CollisionWorld>,
    links: Option<ResMut<Links>>,
    mut transforms: Query<&mut Transform>,
) {
    let Some(mut links) = links else { return };
    let tiny = Vec3::splat(1e-4);
    let wanted = if chain.out() && chain.radius > 0.0 {
        // From the cannon's mouth (as it's held at the crosshair) round its
        // bends to the near side of the ball; what's slack shared out along
        // the way, hanging.
        let (eye, dir) = player.sight();
        let target = eye + dir * world.ray(eye, eye + dir * 80.0).map_or(80.0, |h| h.t * 80.0);
        let from = crate::combat::muzzle(&player, Weapon::Chain, game.models, player.fov(settings.fov), target);
        let last = chain.bends.last().copied().unwrap_or(from);
        let to = chain.at + (last - chain.at).normalize_or(Vec3::Y) * chain.radius;
        let size = (chain.radius * LINK.0).clamp(LINK.1, LINK.2);
        // (It goes round what's in the way of the body's middle; from the
        // mouth, off to the side of that, round what's in the way of that
        // too, if anything: a post, close by.)
        let first = chain.bends.first().copied().unwrap_or(to);
        let mouth = world.raycast_static(from, first).and_then(|_| corner(&mut world, first, player.pos, from));
        let corners: Vec<Vec3> = [from].into_iter().chain(mouth).chain(chain.bends.iter().copied()).chain([to]).collect();
        let way = way_round(&corners);
        let reached = way_round(&[&[player.pos][..], &chain.bends, &[chain.at]].concat());
        let slack = (chain.out - reached).max(0.0);
        let mut points = vec![from];
        for w in corners.windows(2) {
            let share = if way > 1e-3 { w[0].distance(w[1]) / way } else { 0.0 };
            points.extend_from_slice(&hang(&mut world, w[0], w[1], slack * share, size * 0.3)[1..]);
        }
        let mut lengths = vec![0.0; points.len()];
        for k in 1..points.len() {
            lengths[k] = lengths[k - 1] + points[k].distance(points[k - 1]);
        }
        // (No more than so many: as much bigger as it takes to reach.)
        let size = size.max(lengths[points.len() - 1] / MOST_LINKS as f32 / PITCH);
        // (Near the eye in first person, smaller, as the cannon's drawn: the
        // chain coming out of its mouth.)
        let first_person = !player.behind() && player.free.is_none();
        let near = |at: Vec3| if first_person { 0.3 + 0.7 * ((at.distance(eye) - 0.2) / 1.3).clamp(0.0, 1.0) } else { 1.0 };
        links_along(&points, &lengths, size, near)
    } else {
        Vec::new()
    };
    while links.links.len() < wanted.len() {
        links.more(&mut commands);
    }
    for (i, &e) in links.links.iter().enumerate() {
        let Ok(mut tf) = transforms.get_mut(e) else { continue };
        let Some(&(at, way, size)) = wanted.get(i) else {
            if tf.scale != tiny {
                tf.scale = tiny;
            }
            continue;
        };
        // (Each turned a quarter about the chain from the one before.)
        let turn = Quat::from_rotation_arc(Vec3::NEG_Z, way) * Quat::from_rotation_z(if i % 2 == 1 { FRAC_PI_2 } else { 0.0 });
        *tf = Transform { translation: at, rotation: turn, scale: Vec3::splat(size) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use crate::player::{MoveInput, step};

    const DT: f32 = 1.0 / 60.0;

    /// A floor 200 m across at y = 0 (with a wall 6 m high across x = 60,
    /// facing back), for the player and the simulation both.
    fn floor() -> Vec<[Vec3; 3]> {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-100.0, 0.0, -100.0), at(100.0, 0.0, -100.0), at(100.0, 0.0, 100.0), at(-100.0, 0.0, 100.0));
        let (e, f, g, h) = (at(60.0, 0.0, -100.0), at(60.0, 0.0, 100.0), at(60.0, 6.0, 100.0), at(60.0, 6.0, -100.0));
        vec![[a, c, b], [a, d, c], [e, g, f], [e, h, g]]
    }

    /// A world with what [`wield`] and the simulation need, the game
    /// running, the cannon in hand, the player standing at the origin
    /// looking along +x.
    fn yard(settings: PlayerSettings) -> World {
        yard_of(settings, floor())
    }

    /// [`yard`], its ground made of `tris`.
    fn yard_of(settings: PlayerSettings, tris: Vec<[Vec3; 3]>) -> World {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(DT));
        w.insert_resource(time);
        w.insert_resource(ButtonInput::<MouseButton>::default());
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Chain, ..settings });
        w.insert_resource(Possession::default());
        let mut combat = Combat::default();
        combat.armed = true;
        w.insert_resource(combat);
        w.insert_resource(Arsenal::default());
        w.insert_resource(Chain::default());
        let mut player = Player::default();
        player.place(Vec3::new(0.0, HALF + RADIUS + crate::player::EYE, 0.0), Vec3::X);
        w.insert_resource(player);
        w.insert_resource(CollisionWorld::new(tris.clone(), 4.0));
        let mut props = Props::default();
        props.physics.set_world(&tris);
        w.insert_resource(props);
        w.insert_resource(PropAssets::blank());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Sfx::default());
        w.insert_resource(crate::effects::Effects::default());
        w.insert_resource(crate::gravity::Grip::default());
        w.insert_resource(physics::PhysicsSettings::default());
        w.insert_resource(crate::props::PhysicsReadout::default());
        w
    }

    /// `frames` of the game, as it goes: the player's step (walking as
    /// `input` says), the simulation's, then the cannon.
    fn play(w: &mut World, frames: usize, input: MoveInput) {
        for _ in 0..frames {
            w.resource_scope(|w, mut world: Mut<CollisionWorld>| {
                let settings = w.resource::<PlayerSettings>().clone();
                let mut player = w.resource_mut::<Player>();
                step(&mut player, &mut world, &settings, input, DT);
            });
            w.run_system_once(crate::props::simulate).unwrap();
            w.run_system_once(wield).unwrap();
        }
    }

    fn click(w: &mut World, button: MouseButton, down: bool) {
        let mut mouse = w.resource_mut::<ButtonInput<MouseButton>>();
        if down {
            mouse.press(button);
        } else {
            mouse.release(button);
        }
    }

    /// Fired with a click, looking `pitch` up: the ball, made.
    fn fire(w: &mut World, pitch: f32) -> Entity {
        w.resource_mut::<Player>().pitch = pitch;
        click(w, MouseButton::Left, true);
        play(w, 1, MoveInput::default());
        click(w, MouseButton::Left, false);
        w.resource::<Chain>().ball.expect("fired")
    }

    fn ball_at(w: &World) -> Vec3 {
        w.resource::<Chain>().at
    }

    #[test]
    fn the_ball_flies_out_until_the_chain_brings_it_up_short() {
        // Fired a little upwards on a chain of 8 m: it goes out, and
        // never gets much further than the chain from the player (it
        // pulls the player along after it, as heavy as it is); a heavier
        // ball pulls the player further.
        let mut pulled = Vec::new();
        for across in [0.16, 0.4] {
            let mut w = yard(PlayerSettings { chain_length: 8.0, chain_ball: across, ..default() });
            fire(&mut w, 0.2);
            let mut furthest: f32 = 0.0;
            for _ in 0..120 {
                play(&mut w, 1, MoveInput::default());
                let p = w.resource::<Player>().pos;
                furthest = furthest.max(p.distance(ball_at(&w)));
            }
            let (chain, p) = (w.resource::<Chain>(), w.resource::<Player>());
            assert!(chain.out() && furthest > 7.0 && furthest < 9.0, "{across} m across: as far as {furthest} m off");
            assert!((chain.out - 8.0).abs() < 1e-3, "{across} m across: {} m out", chain.out);
            assert!(chain.at.x > 5.0, "{across} m across: the ball's at {}", chain.at);
            pulled.push(p.pos.x);
        }
        assert!(pulled[0] > 0.3 && pulled[1] > pulled[0] + 1.0, "pulled along to {pulled:?}");
    }

    /// Fired and left to come to rest; then wound in with right click
    /// held, for so long: where the ball was before winding, where it is
    /// after, where the player is, and whether it's back in the cannon.
    fn wound(settings: PlayerSettings, seconds: f32) -> (Vec3, Vec3, Vec3, bool) {
        let (before, after, (_, at), caught) = wound_from(settings, seconds);
        (before, after, at, caught)
    }

    /// [`wound`], with where the player was before winding as well.
    fn wound_from(settings: PlayerSettings, seconds: f32) -> (Vec3, Vec3, (Vec3, Vec3), bool) {
        let mut w = yard(PlayerSettings { chain_length: 12.0, ..settings });
        fire(&mut w, 0.15);
        play(&mut w, 240, MoveInput::default());
        let (before, was) = (ball_at(&w), w.resource::<Player>().pos);
        click(&mut w, MouseButton::Right, true);
        play(&mut w, (seconds * 60.0) as usize, MoveInput::default());
        (before, ball_at(&w), (was, w.resource::<Player>().pos), !w.resource::<Chain>().out())
    }

    #[test]
    fn winding_in_one_way_draws_the_player_to_the_ball() {
        // The ball lies some way off; wound in, the player comes to it, and
        // it's caught back into the cannon, not having moved.
        let (before, after, at, caught) = wound(PlayerSettings::default(), 3.0);
        assert!(before.x > 6.0, "the ball's only at {before}");
        assert!(caught, "not caught: the player's at {at}, the ball at {after}");
        assert!(after.distance(before) < 0.3, "the ball moved from {before} to {after}");
        assert!(at.x > before.x - 2.0, "the player's only at {at}");
    }

    #[test]
    fn winding_in_both_ways_brings_a_small_ball_back_and_goes_to_a_big_one() {
        // Both ways: a small ball comes most of the way back to the player;
        // a big one, the player goes most of the way to it.
        for (across, ball_comes) in [(0.12, true), (0.6, false)] {
            let s = PlayerSettings { chain_ball: across, chain_retract: Retract::Both, ..default() };
            let (before, after, at, caught) = wound(s, 4.0);
            assert!(caught, "{across} m across: not caught: the player's at {at}, the ball at {after}");
            let came = before.x - after.x;
            let went = at.x;
            assert_eq!(came > went, ball_comes, "{across} m across: the ball came {came} m, the player went {went} m");
        }
    }

    #[test]
    fn winding_the_ball_to_you_hauls_even_a_big_one_back_and_holds_you_still() {
        // The ball to you: a ball 0.6 m across (880 kg) comes all the way
        // back and is caught; the player stays where they were.
        let s = PlayerSettings { chain_ball: 0.6, chain_retract: Retract::ToYou, ..default() };
        let (before, after, (was, at), caught) = wound_from(s, 5.0);
        assert!(caught, "not caught: the ball's at {after}, from {before}; the player at {at}");
        assert!(at.distance(was) < 0.3, "the player went from {was} to {at}");
        assert!(before.distance(was) > 6.0, "the ball was only {} m off", before.distance(was));
    }

    #[test]
    fn wound_in_to_a_ball_up_on_a_ledge_the_player_climbs_over_its_edge() {
        // Ground at y = 0 up to x = 10, and a ledge 3 m up from there on;
        // the ball lying up on it 8 m back from its edge, the player 8 m
        // short of it below. Wound in, the player's drawn to the foot of
        // it, up and over, to the ball, never going much faster than it
        // winds (nor flung on by what was wound while held back), and
        // catches it.
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (h, edge) = (3.0, 10.0);
        let tris = vec![
            [at(-50.0, 0.0, -50.0), at(edge, 0.0, 50.0), at(edge, 0.0, -50.0)],
            [at(-50.0, 0.0, -50.0), at(-50.0, 0.0, 50.0), at(edge, 0.0, 50.0)],
            [at(edge, h, -50.0), at(50.0, h, 50.0), at(50.0, h, -50.0)],
            [at(edge, h, -50.0), at(edge, h, 50.0), at(50.0, h, 50.0)],
            [at(edge, 0.0, -50.0), at(edge, h, 50.0), at(edge, h, -50.0)],
            [at(edge, 0.0, -50.0), at(edge, 0.0, 50.0), at(edge, h, 50.0)],
        ];
        let s = PlayerSettings::default();
        let mut w = yard_of(s.clone(), tris);
        w.resource_mut::<Player>().pos.x = 2.0;
        let r = radius(&s);
        let lying = at(18.0, h + r, 0.0);
        let ball = w
            .run_system_once(move |mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                crate::props::launch(&mut commands, &assets, &mut meshes, &mut props, physics::Shape::Ball(r), Stuff::Steel, (lying, Quat::IDENTITY), Vec3::ZERO)
            })
            .unwrap();
        {
            let mut chain = w.resource_mut::<Chain>();
            (chain.ball, chain.radius, chain.out) = (Some(ball), r, 17.0);
        }
        play(&mut w, 20, MoveInput::default());
        click(&mut w, MouseButton::Right, true);
        let mut fastest: f32 = 0.0;
        for _ in 0..300 {
            play(&mut w, 1, MoveInput::default());
            fastest = fastest.max(w.resource::<Player>().vel.length());
            if !w.resource::<Chain>().out() {
                break;
            }
        }
        let p = w.resource::<Player>();
        assert!(!w.resource::<Chain>().out(), "not caught: the player's at {}", p.pos);
        assert!(p.pos.y > h + 0.5 && p.pos.x > 15.0, "the player's at {}", p.pos);
        assert!(fastest < s.chain_reel * 1.2 + 6.0, "as fast as {fastest} m/s");
    }

    /// The faces of a box from `lo` to `hi`, facing out.
    fn block(lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
        let at = |x: usize, y: usize, z: usize| Vec3::new([lo.x, hi.x][x], [lo.y, hi.y][y], [lo.z, hi.z][z]);
        let quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| [[a, b, c], [a, c, d]];
        [
            quad(at(0, 0, 0), at(0, 0, 1), at(0, 1, 1), at(0, 1, 0)),
            quad(at(1, 0, 0), at(1, 1, 0), at(1, 1, 1), at(1, 0, 1)),
            quad(at(0, 0, 0), at(1, 0, 0), at(1, 0, 1), at(0, 0, 1)),
            quad(at(0, 1, 0), at(0, 1, 1), at(1, 1, 1), at(1, 1, 0)),
            quad(at(0, 0, 0), at(0, 1, 0), at(1, 1, 0), at(1, 0, 0)),
            quad(at(0, 0, 1), at(1, 0, 1), at(1, 1, 1), at(0, 1, 1)),
        ]
        .concat()
    }

    #[test]
    fn the_chain_wraps_round_corners_and_slips_off_them() {
        // A square pillar 2 m across at the middle; the ball's end 5 m off
        // to its left (-x). The player's end goes round from in front of
        // it (+z) to its right: the chain comes round its front left
        // corner, then its front right, just off each. Going back round,
        // it slips off each again.
        let mut world = CollisionWorld::new(block(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 10.0, 1.0)), 2.0);
        let ball = Vec3::new(-5.0, 1.0, 0.0);
        let round = |a: f32| Vec3::new(5.0 * a.cos(), 1.0, 5.0 * a.sin());
        let steps: Vec<f32> = (0..=60).map(|k| FRAC_PI_2 * (1.0 - k as f32 / 60.0)).collect();
        let mut bends = Vec::new();
        for w in steps.windows(2) {
            wrap(&mut world, &mut bends, (round(w[0]), ball), (round(w[1]), ball));
        }
        assert_eq!(bends.len(), 2, "{bends:?}");
        let near = |at: Vec3, corner: Vec3| at.distance(corner) < 0.1 && at.x.abs() > 1.0 && at.z > 1.0;
        assert!(near(bends[0], Vec3::new(1.0, 1.0, 1.0)) && near(bends[1], Vec3::new(-1.0, 1.0, 1.0)), "{bends:?}");
        for w in steps.windows(2).rev() {
            wrap(&mut world, &mut bends, (round(w[1]), ball), (round(w[0]), ball));
        }
        assert!(bends.is_empty(), "{bends:?}");
    }

    #[test]
    fn links_drawn_smaller_go_nearer_together() {
        // Along a straight way 3 m long: links 0.1 m long, drawn half as
        // big over its first metre. Each as far from the next as their
        // sizes (as much of a share of it), all the way to the end.
        let points = [Vec3::ZERO, Vec3::new(0.0, 0.0, -3.0)];
        let links = links_along(&points, &[0.0, 3.0], 0.1, |at| if at.z > -1.0 { 0.5 } else { 1.0 });
        assert!(links.len() > 40 && links.len() < MOST_LINKS, "{} links", links.len());
        for w in links.windows(2) {
            let ((a, way, s), (b, _, _)) = (w[0], w[1]);
            assert!(way.distance(Vec3::NEG_Z) < 1e-5 && (a.distance(b) - s * PITCH).abs() < 1e-4, "{a} to {b}, {s} big");
        }
        let last = links[links.len() - 1];
        assert!(links[0].2 == 0.05 && last.2 == 0.1 && last.0.z < -3.0 + 0.1 * PITCH, "first {:?}, last {last:?}", links[0]);
    }

    #[test]
    fn the_chain_stays_round_a_thin_post_it_is_swept_across() {
        // A post 0.3 m across at the middle, the ball's end 15 m beyond it
        // (+z), just off to its left: the player's end goes across in
        // front of it from left to right, the chain coming round its near
        // left corner and staying round it (the straight way past it clear
        // on its far side), through nothing all the way; and back again,
        // slipping off it.
        let mut world = CollisionWorld::new(block(Vec3::new(-0.15, 0.0, -0.15), Vec3::new(0.15, 10.0, 0.15)), 2.0);
        let ball = Vec3::new(-0.5, 1.0, 15.0);
        let across = |t: f32| Vec3::new(-0.6 + 3.6 * t, 1.0, -4.0);
        let clear = |world: &mut CollisionWorld, bends: &[Vec3], end: Vec3| {
            let way = [&[end][..], bends, &[ball]].concat();
            way.windows(2).all(|w| world.raycast_static(w[0], w[1]).is_none())
        };
        let mut bends = Vec::new();
        for k in 0..60 {
            let (from, to) = (across(k as f32 / 60.0), across((k + 1) as f32 / 60.0));
            wrap(&mut world, &mut bends, (from, ball), (to, ball));
            assert!(clear(&mut world, &bends, to), "step {k}: through the post, bent at {bends:?}");
        }
        assert_eq!(bends.len(), 1, "{bends:?}");
        assert!(bends[0].distance(Vec3::new(-0.15, 1.0, -0.15)) < 0.15 && bends[0].x < -0.15, "{bends:?}");
        for k in (0..60).rev() {
            let (from, to) = (across((k + 1) as f32 / 60.0), across(k as f32 / 60.0));
            wrap(&mut world, &mut bends, (from, ball), (to, ball));
            assert!(clear(&mut world, &bends, to), "back, step {k}: through the post, bent at {bends:?}");
        }
        assert!(bends.is_empty(), "{bends:?}");
        // Both ends going at once, from over the top of a wall 0.5 m thick
        // to down either side of it: over both its edges.
        let mut world = CollisionWorld::new(block(Vec3::new(10.0, 0.0, -5.0), Vec3::new(10.5, 3.0, 5.0)), 2.0);
        let (was, now) = ((Vec3::new(8.0, 4.0, 0.0), Vec3::new(14.0, 4.0, 0.0)), (Vec3::new(8.0, 1.0, 0.0), Vec3::new(14.0, 1.0, 0.0)));
        let mut over = Vec::new();
        wrap(&mut world, &mut over, was, now);
        let way = [&[now.0][..], &over, &[now.1]].concat();
        assert!(way.windows(2).all(|w| world.raycast_static(w[0], w[1]).is_none()), "through the wall: {over:?}");
        assert!(over.len() == 2 && over.iter().all(|b| b.y > 3.0 && b.y < 3.2), "bent at {over:?}");
        let mut world = CollisionWorld::new(block(Vec3::new(-0.15, 0.0, -0.15), Vec3::new(0.15, 10.0, 0.15)), 2.0);
        // The ball's end swung right across behind it in a moment: round it
        // all the same (round its left side, by its far corner at least).
        let (player, from, to) = (Vec3::new(0.0, 1.0, -4.0), Vec3::new(-3.0, 1.0, 6.0), Vec3::new(3.0, 1.0, 6.0));
        wrap(&mut world, &mut bends, (player, from), (player, to));
        let last = bends.last().copied().unwrap_or(player);
        assert!(bends.len() <= 2 && bends.iter().all(|b| b.x < -0.15) && last.z > 0.15, "swung past, bent at {bends:?}");
        let way = [&[player][..], &bends, &[to]].concat();
        assert!(way.windows(2).all(|w| world.raycast_static(w[0], w[1]).is_none()), "swung past, through the post: {bends:?}");
    }

    /// Each straight stretch of the way through `points` clear.
    fn clear_through(world: &mut CollisionWorld, points: &[Vec3]) -> bool {
        points.windows(2).all(|w| world.raycast_static(w[0], w[1]).is_none())
    }

    /// The chain's bends (and those of them left where they were), slid
    /// along for `frames` frames between `ends` with so much chain out (`out`
    /// m), the way round through nothing all the while.
    fn slid(
        world: &mut CollisionWorld,
        (bends, still): (&mut Vec<Vec3>, &mut Vec<Still>),
        ends: (Vec3, Vec3),
        out: f32,
        frames: usize,
    ) {
        for k in 0..frames {
            let way = [&[ends.0][..], bends, &[ends.1]].concat();
            slide(world, bends, ends, out - way_round(&way), DT, still);
            let way = [&[ends.0][..], bends, &[ends.1]].concat();
            assert!(clear_through(world, &way), "frame {k}: through something, bent at {bends:?}");
        }
    }

    #[test]
    fn slack_round_a_post_the_chain_slides_down_it_to_the_ground() {
        // A square pillar 2 m across on the floor; the chain round its front
        // right corner (+x, +z) 2 m up, its ends 2 m up either side of it.
        // Taut, the bend's held where it is; a little slack, it slides some
        // way down the corner, the chain no longer than there is of it; a
        // lot, down to the floor. Just off the corner all the way down.
        let mut tris = floor();
        tris.truncate(2);
        tris.extend(block(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 6.0, 1.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        let (player, ball) = (Vec3::new(2.0, 2.0, -0.5), Vec3::new(-0.5, 2.0, 2.0));
        let mut bent = Vec::new();
        wrap(&mut world, &mut bent, (Vec3::new(2.0, 2.0, 2.0), ball), (player, ball));
        assert!(bent.len() == 1 && bent[0].distance(Vec3::new(1.0, 2.0, 1.0)) < 0.1, "{bent:?}");
        let reach = way_round(&[player, bent[0], ball]);
        let on_corner = |b: Vec3| (b.x > 1.0 || b.z > 1.0) && Vec2::new(b.x - 1.0, b.z - 1.0).length() < 0.1;
        // (Taut, from lower down on the one side: not slid down to where
        // the way round's shortest.)
        let low = player - Vec3::Y * 1.5;
        let mut taut = bent.clone();
        slid(&mut world, (&mut taut, &mut Vec::new()), (low, ball), way_round(&[low, bent[0], ball]), 60);
        assert!(taut.len() == 1 && taut[0].distance(bent[0]) < 1e-4, "taut, slid to {taut:?}");
        let mut slack = bent.clone();
        slid(&mut world, (&mut slack, &mut Vec::new()), (player, ball), reach + 0.6, 120);
        let way = way_round(&[player, slack[0], ball]);
        assert!(slack.len() == 1 && on_corner(slack[0]), "a little slack, slid to {slack:?}");
        assert!(slack[0].y < 1.6 && slack[0].y > 0.9 && way < reach + 0.5, "a little slack, slid to {slack:?}, {way} m round");
        let mut lots = bent.clone();
        slid(&mut world, (&mut lots, &mut Vec::new()), (player, ball), reach + 8.0, 120);
        assert!(lots.len() == 1 && on_corner(lots[0]) && lots[0].y > 0.0 && lots[0].y < 0.15, "a lot of slack, slid to {lots:?}");
    }

    #[test]
    fn slack_over_a_wall_the_chain_slides_along_its_top_and_round_its_end() {
        // A wall 3 m high, half a metre thick and 4 m long on the floor; the
        // ball's end lying 2.5 m behind it, the chain over its top from the
        // player's end 3 m in front, plenty of it slack. The player's end
        // goes along the wall and on past its end: the chain slides along
        // its top after it (as far as is shortest), then round the corner
        // at the end of it and down the end of the wall to the floor,
        // through nothing all the way; and off it once the way's clear.
        let mut tris = floor();
        tris.truncate(2);
        tris.extend(block(Vec3::new(6.0, 0.0, -2.0), Vec3::new(6.5, 3.0, 2.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        let ball = Vec3::new(9.0, 0.2, 0.0);
        let mut bends = Vec::new();
        let mut player = Vec3::new(3.0, 1.0, 0.0);
        for k in 0..20 {
            let (from, to) = (Vec3::new(9.0, 6.0 - 0.29 * k as f32, 0.0), Vec3::new(9.0, 6.0 - 0.29 * (k + 1) as f32, 0.0));
            wrap(&mut world, &mut bends, (player, from), (player, to));
        }
        assert!(bends.len() == 2 && bends.iter().all(|b| b.y > 3.0 && b.y < 3.1), "{bends:?}");
        let (mut along, mut down, mut still) = (false, false, Vec::new());
        for k in 0..150 {
            let now = Vec3::new(3.0, 1.0, -7.0 * (k + 1) as f32 / 150.0);
            wrap(&mut world, &mut bends, (player, ball), (now, ball));
            player = now;
            slid(&mut world, (&mut bends, &mut still), (player, ball), 16.0, 1);
            if k == 30 {
                let on_top = |b: &Vec3| b.y > 3.0 && b.y < 3.1 && b.z < -0.5 && b.z > player.z;
                along = bends.len() == 2 && bends.iter().all(on_top);
                assert!(along, "the player at {player}: bent at {bends:?}");
            }
            // (Down it just off its edge, as far off all the way down.)
            let off = |b: &Vec3| Vec2::new(b.x - 6.5, b.z + 2.0).length();
            if let [b] = bends[..]
                && b.y < 2.9
            {
                assert!(off(&b) > GAP * 0.6 && off(&b) < GAP * 1.5, "the player at {player}: bent at {b}, {} m off the edge", off(&b));
                down |= b.y < 1.0;
            }
        }
        assert!(along && down && bends.is_empty(), "never down the end of the wall, or still bent at {bends:?}");
    }

    /// The faces of an upright prism on `foot` (anticlockwise seen from
    /// above) from `y0` to `y1`, facing out.
    fn prism(foot: &[Vec2], y0: f32, y1: f32) -> Vec<[Vec3; 3]> {
        let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
        let mut tris = Vec::new();
        for k in 0..foot.len() {
            let (a, b) = (foot[k], foot[(k + 1) % foot.len()]);
            tris.push([at(a, y0), at(a, y1), at(b, y1)]);
            tris.push([at(a, y0), at(b, y1), at(b, y0)]);
        }
        for k in 1..foot.len() - 1 {
            tris.push([at(foot[0], y1), at(foot[k + 1], y1), at(foot[k], y1)]);
            tris.push([at(foot[0], y0), at(foot[k], y0), at(foot[k + 1], y0)]);
        }
        tris
    }

    /// How far round the post at the middle (rad) the way through `points`
    /// goes, seen from above.
    fn winding(points: &[Vec3]) -> f32 {
        points.windows(2).map(|w| {
            let (a, b) = (w[0].xz(), w[1].xz());
            a.perp_dot(b).atan2(a.dot(b))
        }).sum()
    }

    #[test]
    fn round_and_round_a_post_the_chain_goes_round_it_never_through() {
        // Posts of three and four sides, a flagpole 0.24 m across among
        // them, 16 m high on the floor; the ball lying off to one side, the
        // player's end going round and round the post (from where the way to
        // the ball's clear), at different speeds and so far off, the chain
        // taut or with so much slack (as much more of it out all the while).
        // Round it, wound on round it, slid down it: never through it (the
        // way's clear, and how far round it it's wound never jumps, as it
        // would going through it however clear the way was after).
        let square = |h: f32| vec![Vec2::new(-h, -h), Vec2::new(-h, h), Vec2::new(h, h), Vec2::new(h, -h)];
        let third = std::f32::consts::TAU / 3.0;
        let triangle = |r: f32| (0..3).map(|k| Vec2::from_angle(k as f32 * -third) * r).collect::<Vec<_>>();
        let mut through = Vec::new();
        for (post, foot) in [("flagpole", square(0.12)), ("square", square(0.4)), ("triangle", triangle(0.45))] {
            let mut tris = floor();
            tris.truncate(2);
            tris.extend(prism(&foot, 0.0, 16.0));
            let mut world = CollisionWorld::new(tris, 2.0);
            for (off, speed, slack, ball) in [
                (1.5, 2.0, 0.0, Vec3::new(0.0, 0.2, 6.0)),
                (1.5, 2.0, 2.0, Vec3::new(0.0, 0.2, 6.0)),
                (3.0, 4.0, 2.0, Vec3::new(0.0, 0.2, 6.0)),
                (0.8, 3.0, 2.0, Vec3::new(0.0, 0.2, 6.0)),
                (1.0, 6.0, 1.0, Vec3::new(1.0, 0.2, 3.0)),
                (2.0, 1.0, 5.0, Vec3::new(-0.5, 0.2, 2.0)),
            ] {
                let (mut bends, mut still) = (Vec::new(), Vec::new());
                let round = |a: f32| Vec3::new(off * a.cos(), 1.0, off * a.sin());
                let mut was = round(0.0);
                let mut wound = winding(&[was, ball]);
                for k in 1..400 {
                    let now = round(-speed * k as f32 * DT);
                    wrap(&mut world, &mut bends, (was, ball), (now, ball));
                    slide(&mut world, &mut bends, (now, ball), slack, DT, &mut still);
                    let way = [&[now][..], &bends, &[ball]].concat();
                    let w = winding(&way);
                    if !clear_through(&mut world, &way) || (w - wound).abs() > 1.0 {
                        let how = format!("{post}, {off} m off at {speed} rad/s, {slack} m slack");
                        through.push(format!("{how}: frame {k}, wound {wound} to {w}, {way:?}"));
                        break;
                    }
                    (was, wound) = (now, w);
                }
            }
        }
        assert!(through.is_empty(), "{through:#?}");
    }

    #[test]
    fn fired_over_a_wall_and_walked_after_the_chain_comes_over_it_not_through() {
        // A wall 3 m high 6 m off; the ball fired high over it on a chain of
        // 20 m, the player walking up to it while the ball's still flying
        // out: bent over its top as the player comes in under it, and
        // through nothing all the way; and the player's not hauled up the
        // wall after it while it's paying out.
        let mut tris = floor();
        tris.truncate(2);
        tris.extend(block(Vec3::new(6.0, 0.0, -50.0), Vec3::new(6.5, 3.0, 50.0)));
        let mut w = yard_of(PlayerSettings { chain_length: 20.0, ..default() }, tris);
        let standing = w.resource::<Player>().pos.y;
        fire(&mut w, 0.7);
        for k in 0..150 {
            play(&mut w, 1, MoveInput { dir: Vec2::Y, ..default() });
            let (chain, p) = (w.resource::<Chain>(), w.resource::<Player>().pos);
            let way = [&[p][..], &chain.bends, &[chain.at]].concat();
            assert!(chain.out > 19.9 || p.y < standing + 0.2, "frame {k}: lifted to {p}, {:.2} m out", chain.out);
            // (Paying out, the player's held as far off as the chain will
            // go, not as far as it reaches: that, the two going apart, and a
            // hair short of the way round, would haul it after the ball.)
            if let Some(rope) = w.resource::<Player>().rope.filter(|_| chain.out < 19.0) {
                let slack = rope.length - rope.anchor.distance(p);
                assert!(slack > 20.0 - chain.out - 0.1, "frame {k}: held {slack:.2} m slack with {:.2} m out", chain.out);
            }
            let mut world = w.resource_mut::<CollisionWorld>();
            assert!(way.windows(2).all(|s| world.raycast_static(s[0], s[1]).is_none()), "frame {k}: through the wall, {way:?}");
        }
        let (ball, bends) = (ball_at(&w), &w.resource::<Chain>().bends);
        assert!(ball.x > 6.5 && !bends.is_empty(), "the ball's at {ball}, the chain bent at {bends:?}");
    }

    #[test]
    fn fired_over_a_wall_the_chain_wraps_over_it_and_winds_the_player_over() {
        // A wall 3 m high 10 m off; the ball fired over it, on a 12 m
        // chain, comes down behind it, the chain bent over its top. Wound
        // in, the player's drawn to the wall, up it and over, and catches
        // the ball.
        let mut tris = floor();
        tris.truncate(2);
        tris.extend(block(Vec3::new(10.0, 0.0, -50.0), Vec3::new(10.5, 3.0, 50.0)));
        let mut w = yard_of(PlayerSettings { chain_length: 12.0, ..default() }, tris);
        fire(&mut w, 0.3);
        play(&mut w, 120, MoveInput::default());
        let (ball, bends) = (ball_at(&w), w.resource::<Chain>().bends.clone());
        assert!(ball.x > 10.5 && ball.y < 1.5, "the ball's at {ball}");
        // (Over each of its top edges: it's half a metre thick.)
        let over = |b: &Vec3| b.y > 3.0 && b.y < 3.15 && b.x > 9.9 && b.x < 10.6;
        assert!(!bends.is_empty() && bends.len() <= 2 && bends.iter().all(over), "bent at {bends:?}");
        click(&mut w, MouseButton::Right, true);
        for _ in 0..360 {
            play(&mut w, 1, MoveInput::default());
            if !w.resource::<Chain>().out() {
                break;
            }
        }
        let p = w.resource::<Player>().pos;
        assert!(!w.resource::<Chain>().out() && p.x > 10.5, "not caught: the player's at {p}, the ball at {}", ball_at(&w));
    }

    #[test]
    fn fired_over_a_wall_and_walked_along_it_slack_the_chain_slides_along_its_top() {
        // A wall 3 m high 10 m off; the ball fired over it comes down behind
        // it, the chain over its top. The player steps nearer, so it's
        // slack, then goes sideways along the wall: the chain slides along
        // its top after them, through nothing.
        let mut tris = floor();
        tris.truncate(2);
        tris.extend(block(Vec3::new(10.0, 0.0, -50.0), Vec3::new(10.5, 3.0, 50.0)));
        let mut w = yard_of(PlayerSettings { chain_length: 12.0, ..default() }, tris);
        fire(&mut w, 0.3);
        play(&mut w, 120, MoveInput::default());
        play(&mut w, 30, MoveInput { dir: Vec2::Y, ..default() });
        let bends = w.resource::<Chain>().bends.clone();
        assert!(!bends.is_empty() && bends.iter().all(|b| b.z.abs() < 0.2), "bent at {bends:?}");
        for k in 0..60 {
            play(&mut w, 1, MoveInput { dir: Vec2::X, ..default() });
            let (chain, p) = (w.resource::<Chain>(), w.resource::<Player>().pos);
            let way = [&[p][..], &chain.bends, &[chain.at]].concat();
            let mut world = w.resource_mut::<CollisionWorld>();
            assert!(clear_through(&mut world, &way), "frame {k}: through the wall, {way:?}");
        }
        let (chain, p) = (w.resource::<Chain>(), w.resource::<Player>().pos);
        let over = |b: &Vec3| b.y > 3.0 && b.y < 3.15 && (b.z - p.z * 0.5).abs() < p.z.abs() * 0.3;
        assert!(p.z.abs() > 2.0 && !chain.bends.is_empty() && chain.bends.iter().all(over), "the player's at {p}, bent at {:?}", chain.bends);
    }

    #[test]
    fn putting_the_cannon_away_brings_the_ball_back() {
        let mut w = yard(PlayerSettings::default());
        let ball = fire(&mut w, 0.1);
        play(&mut w, 30, MoveInput::default());
        assert!(w.get_entity(ball).is_ok() && w.resource::<Player>().rope.is_some());
        w.resource_mut::<PlayerSettings>().weapon = Weapon::Gun;
        play(&mut w, 1, MoveInput::default());
        assert!(w.get_entity(ball).is_err() && !w.resource::<Chain>().out() && w.resource::<Player>().rope.is_none());
        // Back to the cannon: it fires again.
        w.resource_mut::<PlayerSettings>().weapon = Weapon::Chain;
        play(&mut w, 30, MoveInput::default());
        let again = fire(&mut w, 0.1);
        assert_ne!(again, ball);
    }

    #[test]
    fn walking_away_from_the_ball_drags_it_along() {
        // Fired a short way on a short chain, then walked away from: once
        // the chain's taut, the ball comes too.
        let mut w = yard(PlayerSettings { chain_length: 4.0, ..default() });
        fire(&mut w, -0.3);
        play(&mut w, 120, MoveInput::default());
        let before = ball_at(&w);
        w.resource_mut::<Player>().yaw = std::f32::consts::PI * 0.5;
        play(&mut w, 240, MoveInput { dir: Vec2::new(0.0, 1.0), ..default() });
        let (after, p) = (ball_at(&w), w.resource::<Player>().pos);
        assert!(p.x < -2.0 && after.x < before.x - 2.0, "the ball went from {before} to {after}; the player's at {p}");
        assert!(p.distance(after) < 4.0 + 0.8, "{} m apart", p.distance(after));
    }

    #[test]
    fn the_ball_never_hurts_whoever_fired_it() {
        // A ball about to hit the player going fast: one on their own
        // chain doesn't hurt them; any other does.
        for own in [true, false] {
            let mut w = yard(PlayerSettings::default());
            let at = w.resource::<Player>().pos + Vec3::X * (RADIUS + 0.15 + 0.08);
            let ball = w
                .run_system_once(move |mut commands: Commands, assets: Res<PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
                    let shape = physics::Shape::Ball(0.15);
                    crate::props::launch(&mut commands, &assets, &mut meshes, &mut props, shape, Stuff::Steel, (at, Quat::IDENTITY), Vec3::NEG_X * 15.0)
                })
                .unwrap();
            if own {
                w.resource_mut::<Chain>().ball = Some(ball);
            }
            // (Where it is, as the simulation has it, without a step.)
            w.resource_mut::<GameState>().frozen = true;
            w.run_system_once(crate::props::simulate).unwrap();
            w.resource_mut::<GameState>().frozen = false;
            w.run_system_once(crate::gravity::crush).unwrap();
            let health = w.resource::<Combat>().health;
            assert_eq!(health < 100.0, !own, "own {own}: health {health}");
        }
    }

    #[test]
    fn no_room_to_fire_against_a_wall() {
        // Right up against the wall, facing it: nothing's fired.
        let mut w = yard(PlayerSettings::default());
        w.resource_mut::<Player>().pos.x = 60.0 - RADIUS - 0.05;
        click(&mut w, MouseButton::Left, true);
        play(&mut w, 1, MoveInput::default());
        assert!(!w.resource::<Chain>().out());
        assert!(w.resource::<Arsenal>().note.is_some());
    }

    #[test]
    fn the_chain_hangs_where_its_slack_and_rests_on_the_ground() {
        let mut world = CollisionWorld::new(floor(), 4.0);
        let (from, to) = (Vec3::new(0.0, 1.5, 0.0), Vec3::new(10.0, 1.5, 0.0));
        // Taut: straight.
        let straight = hang(&mut world, from, to, 0.0, 0.02);
        assert!(straight.iter().all(|p| (p.y - 1.5).abs() < 1e-4));
        // A little slack: hanging lower in the middle, about as long.
        let slack = hang(&mut world, from, to, 0.3, 0.02);
        let long: f32 = slack.windows(2).map(|p| p[0].distance(p[1])).sum();
        assert!(slack[SAMPLES / 2].y < 1.0 && (long - 10.3).abs() < 0.1, "{} m down, {long} m long", slack[SAMPLES / 2].y);
        // A lot: down on the floor, not through it, all along.
        let lots = hang(&mut world, from, to, 8.0, 0.02);
        assert!(lots.iter().all(|p| p.y > 0.0) && lots[SAMPLES / 2].y < 0.05, "{}", lots[SAMPLES / 2]);
        // From high up to low down by the floor (as to a ball lying on it):
        // near the low end, where it's straight just over the floor, it
        // doesn't hang through it either.
        let low = hang(&mut world, Vec3::new(0.0, 3.0, 0.0), Vec3::new(10.0, 0.15, 0.0), 2.0, 0.02);
        assert!(low.iter().all(|p| p.y > 0.015), "{low:?}");
        // Over a low wall between the ends: lying on its top, down off its
        // far edge to the floor, and through nothing at any point.
        let mut tris = floor();
        tris.truncate(2);
        tris.extend(block(Vec3::new(4.75, 0.0, -50.0), Vec3::new(5.25, 1.0, 50.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        let over = hang(&mut world, from, to, 3.0, 0.02);
        let through: Vec<usize> = (1..over.len()).filter(|&k| world.raycast_static(over[k - 1], over[k]).is_some()).collect();
        assert!(through.is_empty(), "through something after points {through:?}: {over:?}");
        let on_top = over.iter().filter(|p| p.x > 4.75 && p.x < 5.25).all(|p| p.y > 1.0 && p.y < 1.1);
        assert!(on_top && over[SAMPLES / 4].y < 0.05 && over[3 * SAMPLES / 4].y < 0.05, "{over:?}");
    }
}
