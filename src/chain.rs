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
//! Fired into a warp, the ball flies on out of its other end, the chain
//! going through after it: each end's held to the other as it's seen
//! through the warp, the chain as long as its pieces either side, wrapped
//! round what's on either side and slid along it piece by piece, each where
//! it really is ([`threaded`]), and caught on the warp's rim if it's swung
//! past the edge of the opening. Winding draws the player through after
//! the ball, or the ball back through to the player. Either end going back
//! through it, the chain's through it no more; through another, it goes
//! through that too ([`crate::player::Via`]).
//!
//! Putting the cannon away, getting into a vehicle, going limp, dying or
//! flying through walls brings the ball back into the cannon at once; so
//! does losing it off the bottom of the world, or a warp the chain goes
//! through closed against it or taken away (or carried off with it).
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
use crate::player::{AIM_HOLD, Crossed, HALF, MoveMode, Player, RADIUS, Rope, TAKE_UP, Unfolded, Via};
use crate::possess::Possession;
use crate::procedural::warp::{CLEAR, Gate, MOST, Passage};
use crate::props::{Prop, PropAssets, Props, Went};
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
    /// The warps it goes through, from the player's end ([`Via`]); how many
    /// of them along the chain each of `bends` is (each bend kept where it
    /// really is); where it went through each when last looked at, on the
    /// near side and the far (each where it really is: the ends of the
    /// pieces of it either side); and the bends left where they were in
    /// each piece beyond the first. Through none, these are left alone.
    pub via: Via,
    pub sheets: Vec<usize>,
    pub rims: Vec<(Vec3, Vec3)>,
    still_on: Vec<Vec<Still>>,
    /// Caught on the rim of the first warp straight from the player's end:
    /// where winding draws the player instead, through it (see
    /// [`threaded`]).
    way_in: Option<Vec3>,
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
        let via = if self.via.is_empty() { String::new() } else { format!(" through {}", self.via.len()) };
        format!("{:.2} m out{how}{bends}{via} ball {:.2}", self.out, self.at)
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
        // (Out of a mouth that's through a warp the body's at: out of its
        // far end, the chain through it.)
        let (mut via, mut rims) = (Via::default(), Vec::new());
        let (at, vel) = match world.warps.pass(player.pos, at) {
            Some(p) => {
                via.far(p.entrance().id, p.exit().id, true);
                rims.push((p.at, p.landed(p.at)));
                (p.landed(at), p.vel(vel))
            }
            None => (at, vel),
        };
        let ball = crate::props::launch(&mut commands, &assets, meshes, &mut props, physics::Shape::Ball(r), Stuff::Steel, (at, Quat::IDENTITY), vel);
        let out = player.pos.distance(at);
        *chain = Chain { ball: Some(ball), radius: r, at, vel, out, deaths: chain.deaths, ends: (player.pos, at), via, rims, ..default() };
        // (With warps about, the rope's there from now on, to hear of the
        // body's going through one before the ball's first pulled.)
        if !world.warps.is_empty() {
            player.rope = Some(Rope::new(at, f32::INFINITY, 0.0, RADIUS));
        }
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
    // Through warps: the chain kept through those either end went through
    // since last time, and the ball as it's seen from the player's end,
    // through them all (where the chain's straight, or bent, as it's seen
    // from there; what's done to the ball turned back to where it is). The
    // ball comes back if that can't be kept up, or a warp it goes through is
    // gone, or closed.
    let crossed = player.rope.as_mut().map(Rope::crossings).unwrap_or_default();
    let went = props.warped.iter().find(|(w, _)| *w == Went::Prop(ball)).map(|(_, p)| *p);
    if (!crossed.is_empty() || went.is_some()) && !follow(&mut chain, crossed, went, player.pos) {
        back(&mut chain, &mut player, &mut commands, true);
        return;
    }
    let unfolded = if chain.via.is_empty() { None } else { chain.via.unfold(&world.warps) };
    if !chain.via.is_empty() && unfolded.is_none() {
        back(&mut chain, &mut player, &mut commands, true);
        return;
    }
    let (ball_at, ball_vel) = match &unfolded {
        Some(u) => (u.image(u.len(), b.pos), u.far().inverse().dir(b.vel)),
        None => (b.pos, b.vel),
    };
    let to_ball = |v: Vec3| unfolded.as_ref().map_or(v, |u| u.far().dir(v));
    let winding = game.aiming() && mouse.pressed(MouseButton::Right);
    // Each end's share of the pull: as heavy as the other is against them
    // both; winding, as the settings say which end it draws in.
    let mass = b.mass.max(0.1);
    let (mine, its) = if winding { settings.chain_retract.shares(mass) } else { by_weight(mass) };
    let (p, d) = (player.pos, player.pos.distance(ball_at));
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
    // far; how long the way is. (Through warps, piece by piece where each
    // really is, then as it's seen from the player's end, where it's caught
    // on the rim of one among its bends.)
    let threaded = unfolded.map(|u| threaded(&mut world, &mut chain, &u, p, b.pos, dt));
    if threaded.is_none() {
        let was = std::mem::replace(&mut chain.ends, (p, b.pos));
        wrap(&mut world, &mut chain.bends, was, (p, b.pos));
        let slack = chain.out - way_round(&[&[p][..], &chain.bends, &[b.pos]].concat());
        let Chain { bends, still, .. } = &mut *chain;
        slide(&mut world, bends, (p, b.pos), slack, dt, still);
    }
    let bends = threaded.as_deref().unwrap_or(&chain.bends);
    let bent = !bends.is_empty();
    let first = bends.first().copied().unwrap_or(ball_at);
    let last = bends.last().copied().unwrap_or(p);
    let (near, far) = (p.distance(first), ball_at.distance(last));
    let (to_first, to_last) = ((first - p) / near.max(1e-3), (last - ball_at) / far.max(1e-3));
    let between = way_round(bends);
    let way = if bent { near + between + far } else { d };
    // (Dragged out much further than it's long, by a warp it goes through
    // carried off with it: it comes back.)
    if threaded.is_some() && way > settings.chain_length.max(chain.out) + SNAP {
        back(&mut chain, &mut player, &mut commands, true);
        return;
    }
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
        (to_first * -ball_vel.dot(to_last), to_last * -player.vel.dot(to_first))
    } else {
        (ball_vel, player.vel)
    };
    // The ball's share of the pull, for the simulation's next step (the
    // player's step takes the player's).
    let mut back_along = Rope { going: going_its, ..Rope::new(last, held - rest_its, 0.0, shortest) };
    if let Some((dir, more)) = back_along.wanted(ball_at, ball_vel, dt) {
        if its > 0.0 && more > 0.0 {
            props.kick(k, b.pos, to_ball(dir * (more * its * mass)));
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
    let closing = player.vel.dot(to_first) + ball_vel.dot(to_last);
    let held_back = winding && closing < 0.3 * reel;
    chain.held_back = if held_back { chain.held_back + dt } else { 0.0 };
    let mut toward = first;
    // (Caught on the rim of a warp, the player's drawn on through it, not
    // up against its edge.)
    if let Some(inside) = chain.way_in.filter(|_| winding && mine > 0.0 && threaded.is_some()) {
        toward = inside;
    }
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
    chain.via = Via::default();
    chain.sheets.clear();
    chain.rims.clear();
    chain.still_on.clear();
    chain.way_in = None;
}

/// Going through warps, the ball comes back if the chain's way round is
/// ever so much longer (m) than it's long: a warp it goes through has been
/// carried off with it.
const SNAP: f32 = 3.0;

/// The chain kept through the warps its two ends went through since last
/// time ([`Via`]): the player's (as its rope heard: [`Rope::through`],
/// `crossed`), from `at` now; and the ball's (as the simulation took it
/// through). An end that went back through the warp its piece of the chain
/// goes into straight from it (no bend between) leaves the chain through
/// that no more, and what was beyond is on its side now; through any other,
/// the chain goes back through that one first (the player's end) or on
/// through it (the ball's). False if it can't be kept up: through more of
/// them than are followed.
fn follow(chain: &mut Chain, crossed: Crossed, ball: Option<Passage>, at: Vec3) -> bool {
    if crossed.lost() {
        return false;
    }
    if chain.via.is_empty() {
        (chain.sheets, chain.rims) = (vec![0; chain.bends.len()], Vec::new());
    }
    chain.still.clear();
    chain.still_on.clear();
    for (into, out) in crossed.iter() {
        let n = chain.via.len();
        if !chain.via.near(into, out, !chain.sheets.contains(&0)) {
            return false;
        }
        if chain.via.len() < n {
            chain.sheets.iter_mut().for_each(|s| *s -= 1);
            chain.ends.0 = if chain.rims.is_empty() { at } else { chain.rims.remove(0).1 };
        } else {
            chain.sheets.iter_mut().for_each(|s| *s += 1);
            chain.rims.insert(0, (at, chain.ends.0));
            chain.ends.0 = at;
        }
    }
    if let Some(p) = ball {
        let n = chain.via.len();
        if !chain.via.far(p.entrance().id, p.exit().id, !chain.sheets.contains(&n)) {
            return false;
        }
        if chain.via.len() < n {
            chain.ends.1 = chain.rims.pop().map_or(chain.ends.1, |(near, _)| near);
        } else {
            let landed = p.landed(chain.ends.1);
            chain.rims.push((chain.ends.1, landed));
            chain.ends.1 = landed;
        }
    }
    true
}

/// The chain through the warps it goes through (as they are now, `u`), its
/// ends the player's at `p` and the ball's at `ball` (where that really
/// is), for `dt` s: wrapped round the corners of the world it's come round
/// ([`wrap`]) and slid along them ([`slide`]) piece by piece, each piece
/// (from the player's end, or from where it comes out of a warp, to where
/// it goes into the next, or to the ball) where it really is, so that every
/// ray cast for it is cast where it really is. Where it goes through each
/// warp is where the way between what's either side of that crosses it, or
/// round its rim ([`Unfolded::through`]): those are the ends of the pieces.
/// The bends and where it's caught on rims, as the player's end sees them,
/// from its end to the ball's.
fn threaded(world: &mut CollisionWorld, chain: &mut Chain, u: &Unfolded, p: Vec3, ball: Vec3, dt: f32) -> Vec<Vec3> {
    let n = u.len();
    let mut pieces: Vec<Vec<Vec3>> = vec![Vec::new(); n + 1];
    for (b, &s) in chain.bends.iter().zip(&chain.sheets) {
        pieces[s.min(n)].push(*b);
    }
    let x = crossings(u, &pieces, p, ball);
    let now = pieces_ends(u, &pieces, &x, p, ball);
    for s in 0..=n {
        let start = if s == 0 { chain.ends.0 } else { chain.rims.get(s - 1).map_or(now[s].0, |r| r.1) };
        let end = if s == n { chain.ends.1 } else { chain.rims.get(s).map_or(now[s].1, |r| r.0) };
        wrap(world, &mut pieces[s], (start, end), now[s]);
    }
    // (As slack as the whole of it is, as the player's end sees it.)
    let x = crossings(u, &pieces, p, ball);
    let slack = chain.out - way_round(&[&[p][..], &seen(u, &pieces, &x), &[u.image(n, ball)]].concat());
    let now = pieces_ends(u, &pieces, &x, p, ball);
    chain.still_on.resize(n, Vec::new());
    for (s, piece) in pieces.iter_mut().enumerate() {
        let still = if s == 0 { &mut chain.still } else { &mut chain.still_on[s - 1] };
        slide(world, piece, now[s], slack, dt, still);
    }
    let x = crossings(u, &pieces, p, ball);
    let now = pieces_ends(u, &pieces, &x, p, ball);
    chain.rims = (0..n).map(|j| (now[j].1, now[j + 1].0)).collect();
    chain.ends = (p, ball);
    chain.sheets = pieces.iter().enumerate().flat_map(|(s, piece)| std::iter::repeat_n(s, piece.len())).collect();
    let way = seen(u, &pieces, &x);
    // (Caught on the rim of the first, straight from the player's end: the
    // way into it, a body's width inside its edge and on through it the way
    // the chain goes on.)
    chain.way_in = (pieces[0].is_empty() && x[0].1).then(|| {
        let g = &u.ends(0)[0];
        let (l, h) = (g.local(x[0].0), (g.half - Vec2::splat(RADIUS + 0.15)).max(Vec2::ZERO));
        let next = way.get(1).copied().unwrap_or_else(|| u.image(n, ball));
        g.out(Vec3::new(l.x.clamp(-h.x, h.x), l.y.clamp(-h.y, h.y), 0.0)) + (next - x[0].0).normalize_or_zero()
    });
    chain.bends = pieces.concat();
    way
}

/// Where the chain whose bends beyond each warp are `pieces` (where they
/// really are), from the player's end at `p` to the ball at `ball`, goes
/// through each warp ([`Unfolded::through`]).
fn crossings(u: &Unfolded, pieces: &[Vec<Vec3>], p: Vec3, ball: Vec3) -> [(Vec3, bool); MOST] {
    let mut points = vec![(p, 0)];
    for (s, piece) in pieces.iter().enumerate() {
        points.extend(piece.iter().map(|b| (u.image(s, *b), s)));
    }
    points.push((u.image(u.len(), ball), u.len()));
    u.through(&points)
}

/// The bends of the chain (`pieces`, where they really are) as the player's
/// end sees them, and where it's caught on a rim going through a warp (`x`),
/// in order.
fn seen(u: &Unfolded, pieces: &[Vec<Vec3>], x: &[(Vec3, bool); MOST]) -> Vec<Vec3> {
    let mut way = Vec::new();
    for (s, piece) in pieces.iter().enumerate() {
        way.extend(piece.iter().map(|b| u.image(s, *b)));
        if let Some((at, true)) = x.get(s).filter(|_| s < u.len()) {
            way.push(*at);
        }
    }
    way
}

/// Where each piece of the chain begins and ends, where it really is: the
/// player's end at `p`, or just out of the far end of the warp before it,
/// on the side the piece goes on from there; and the near end of the next,
/// or the ball at `ball`. (Each kept a hair inside the end's edges, so that
/// a ray to it from the piece never meets what the end's flat on.)
fn pieces_ends(u: &Unfolded, pieces: &[Vec<Vec3>], x: &[(Vec3, bool); MOST], p: Vec3, ball: Vec3) -> Vec<(Vec3, Vec3)> {
    let n = u.len();
    (0..=n)
        .map(|s| {
            let end = if s == n { ball } else { inside(&u.ends(s)[0], u.map(s).point(x[s].0)) };
            if s == 0 {
                return (p, end);
            }
            let out = &u.ends(s - 1)[1];
            let next = pieces[s].first().copied().unwrap_or(end);
            let mut start = inside(out, u.map(s).point(x[s - 1].0));
            let side = if out.front(next) < 0.0 { -1.0 } else { 1.0 };
            start += out.normal() * (side * CLEAR * 2.0);
            (start, end)
        })
        .collect()
}

/// `at` on end `g`'s plane, a millimetre inside its edges.
fn inside(g: &Gate, at: Vec3) -> Vec3 {
    let l = g.local(at);
    let h = (g.half - Vec2::splat(1e-3)).max(Vec2::ZERO);
    g.out(Vec3::new(l.x.clamp(-h.x, h.x), l.y.clamp(-h.y, h.y), 0.0))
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
    let unfolded = if chain.via.is_empty() { None } else { chain.via.unfold(&world.warps) };
    let wanted = if chain.out() && chain.radius > 0.0 && (chain.via.is_empty() || unfolded.is_some()) {
        // From the cannon's mouth (as it's held at the crosshair) round its
        // bends to the near side of the ball; what's slack shared out along
        // the way, hanging. (Through warps, each piece where it really is:
        // to where it goes into the first, from where it comes out of that
        // to the next, and so on.)
        let (eye, dir) = player.sight();
        let target = eye + dir * world.ray(eye, eye + dir * 80.0).map_or(80.0, |h| h.t * 80.0);
        let from = crate::combat::muzzle(&player, Weapon::Chain, game.models, player.fov(settings.fov), target);
        let mut corners = match &unfolded {
            None => vec![[&[from][..], &chain.bends].concat()],
            Some(u) => {
                let n = u.len();
                let mut pieces: Vec<Vec<Vec3>> = vec![Vec::new(); n + 1];
                for (b, &s) in chain.bends.iter().zip(&chain.sheets) {
                    pieces[s.min(n)].push(*b);
                }
                let x = crossings(u, &pieces, from, chain.at);
                let ends = pieces_ends(u, &pieces, &x, from, chain.at);
                let last = [&[ends[n].0][..], &pieces[n]].concat();
                pieces.iter().zip(ends).take(n).map(|(piece, (a, b))| [&[a][..], piece, &[b]].concat()).chain([last]).collect()
            }
        };
        let last = corners[corners.len() - 1].last().copied().unwrap_or(from);
        let to = chain.at + (last - chain.at).normalize_or(Vec3::Y) * chain.radius;
        if let Some(c) = corners.last_mut() {
            c.push(to);
        }
        let size = (chain.radius * LINK.0).clamp(LINK.1, LINK.2);
        // (It goes round what's in the way of the body's middle; from the
        // mouth, off to the side of that, round what's in the way of that
        // too, if anything: a post, close by.)
        let first = corners[0][1];
        if let Some(mouth) = world.raycast_static(from, first).and_then(|_| corner(&mut world, first, player.pos, from)) {
            corners[0].insert(1, mouth);
        }
        let way: f32 = corners.iter().map(|c| way_round(c)).sum();
        let reached = match &unfolded {
            None => way_round(&[&[player.pos][..], &chain.bends, &[chain.at]].concat()),
            Some(u) => {
                let mut pieces: Vec<Vec<Vec3>> = vec![Vec::new(); u.len() + 1];
                for (b, &s) in chain.bends.iter().zip(&chain.sheets) {
                    pieces[s.min(u.len())].push(*b);
                }
                let x = crossings(u, &pieces, player.pos, chain.at);
                way_round(&[&[player.pos][..], &seen(u, &pieces, &x), &[u.image(u.len(), chain.at)]].concat())
            }
        };
        let slack = (chain.out - reached).max(0.0);
        // (Near the eye in first person, smaller, as the cannon's drawn: the
        // chain coming out of its mouth; only on the eye's side of any warp.)
        let first_person = !player.behind() && player.free.is_none();
        let mut wanted = Vec::new();
        for (piece, corners) in corners.iter().enumerate() {
            let mut points = vec![corners[0]];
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
            let near = |at: Vec3| if first_person && piece == 0 { 0.3 + 0.7 * ((at.distance(eye) - 0.2) / 1.3).clamp(0.0, 1.0) } else { 1.0 };
            wanted.extend(links_along(&points, &lengths, size, near));
        }
        wanted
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

    use crate::procedural::warp::{Warps, facing};

    /// An end of a warp at `at`, its front facing `front`, `half` its size
    /// each way, called `id`.
    fn end(at: Vec3, front: Vec3, half: Vec2, id: u64) -> Gate {
        Gate { id, ..Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), half) }
    }

    /// A doorway 2 m wide 8 m ahead of the player, facing them (its bottom
    /// a little under the floor), whose other end stands 30 m off to the
    /// side facing +z: what goes in going +x comes out going +z.
    fn doorway() -> Warps {
        let half = Vec2::new(1.0, 1.2);
        Warps::with_pairs(&[(end(Vec3::new(8.0, 1.0, 0.0), Vec3::NEG_X, half, 11), end(Vec3::new(-20.0, 1.0, 30.0), Vec3::Z, half, 12))])
    }

    /// [`yard`] with the [`doorway`], the ball small.
    fn yard_with_a_doorway(settings: PlayerSettings) -> World {
        let mut w = yard(PlayerSettings { chain_ball: 0.16, ..settings });
        w.resource_mut::<CollisionWorld>().warps = doorway();
        w
    }

    /// The chain's bends sorted by how many warps along each is.
    fn pieces_of(chain: &Chain, n: usize) -> Vec<Vec<Vec3>> {
        let mut pieces = vec![Vec::new(); n + 1];
        for (k, b) in chain.bends.iter().enumerate() {
            let s = if chain.via.is_empty() { 0 } else { chain.sheets[k] };
            pieces[s].push(*b);
        }
        pieces
    }

    /// How long the chain is from the player's end round its bends to the
    /// ball, as the player's end sees it, through the warps it goes through.
    fn way_seen(w: &World) -> f32 {
        let (chain, p, world) = (w.resource::<Chain>(), w.resource::<Player>().pos, w.resource::<CollisionWorld>());
        let Some(u) = chain.via.unfold(&world.warps) else { return f32::INFINITY };
        let pieces = pieces_of(chain, u.len());
        let x = crossings(&u, &pieces, p, chain.at);
        way_round(&[&[p][..], &seen(&u, &pieces, &x), &[u.image(u.len(), chain.at)]].concat())
    }

    #[test]
    fn fired_through_a_warp_the_chain_goes_through_it_and_is_never_longer_than_whats_out() {
        // Fired into the doorway: through it straight away, the chain with it;
        // out of the other end, brought up short there, the way round through
        // the doorway never longer than what's out (as the chain is pulled
        // out a little, here as anywhere), never more out than its length.
        let mut w = yard_with_a_doorway(PlayerSettings { chain_length: 14.0, ..default() });
        fire(&mut w, 0.0);
        let mut threaded = None;
        for frame in 0..150 {
            play(&mut w, 1, MoveInput::default());
            let chain = w.resource::<Chain>();
            assert!(chain.out(), "frame {frame}: the ball came back");
            if !chain.via.is_empty() && threaded.is_none() {
                threaded = Some(frame);
            }
            let long = way_seen(&w);
            assert!(long < chain.out + 1.0 && chain.out <= 14.0 + 1e-3, "frame {frame}: {long} m round, {} m out", chain.out);
        }
        let chain = w.resource::<Chain>();
        assert!(threaded.is_some_and(|f| f < 20) && chain.via.ids() == [11], "through {:?} from frame {threaded:?}", chain.via);
        assert!(chain.at.z > 30.5 && (chain.at.x + 20.0).abs() < 2.0, "the ball's at {}", chain.at);
        assert!(way_seen(&w) > 12.0, "only {} m round", way_seen(&w));
    }

    /// A frame of winding in: whether the ball's still out, how many warps
    /// the chain goes through, where the player and the ball are.
    type Wound = (bool, usize, Vec3, Vec3);

    /// Fired through the doorway and left to lie, then wound in (as the
    /// settings say): each frame, whether it's still out, how many warps it
    /// goes through, where the player and the ball are; and across the frame
    /// the player went through a warp (if it did), its speed and the rope's
    /// pull just before (turned as the warp turns them) and just after.
    fn wound_through(retract: Retract) -> (Vec<Wound>, Option<[Vec3; 4]>) {
        let mut w = yard_with_a_doorway(PlayerSettings { chain_length: 14.0, chain_retract: retract, ..default() });
        fire(&mut w, 0.0);
        play(&mut w, 180, MoveInput::default());
        assert!(w.resource::<Chain>().via.len() == 1, "not through the doorway: {}", w.resource::<Chain>().shown());
        click(&mut w, MouseButton::Right, true);
        let (mut frames, mut across, mut was) = (Vec::new(), None, (Vec3::ZERO, Vec3::ZERO));
        for _ in 0..360 {
            play(&mut w, 1, MoveInput::default());
            let (chain, p) = (w.resource::<Chain>(), w.resource::<Player>());
            let pull = p.rope.map_or(Vec3::ZERO, |r| r.pull);
            if let Some(m) = p.warped {
                across = Some([m.dir(was.0), p.vel, m.dir(was.1), pull]);
            }
            was = (p.vel, pull);
            frames.push((chain.out(), chain.via.len(), p.pos, chain.at));
            if !chain.out() {
                break;
            }
        }
        (frames, across)
    }

    #[test]
    fn wound_in_through_a_warp_the_player_is_drawn_through_to_the_ball() {
        // Wound in, you to the ball: drawn to the doorway, through it (the
        // chain no longer through it), out of the other end and on to the
        // ball, and it's caught; going as fast, and pulled as hard, either
        // side of the frame it went through.
        let (frames, across) = wound_through(Retract::ToBall);
        let last = frames.last().unwrap();
        assert!(!last.0 && last.2.z > 29.0, "not caught: the player's at {}, the ball at {}", last.2, last.3);
        let unthreaded = frames.iter().position(|f| f.1 == 0).expect("still through the doorway when caught");
        assert!(frames[unthreaded].0 && frames[..unthreaded].iter().all(|f| f.1 == 1));
        let [vel_was, vel, pull_was, pull] = across.expect("never went through");        assert!(vel.distance(vel_was) < 0.15 * vel_was.length().max(1.0) && vel_was.length() > 3.0, "going {vel_was}, then {vel}");
        assert!(pull.distance(pull_was) < 0.5 + 0.25 * pull_was.length(), "pulled {pull_was}, then {pull}");
    }

    #[test]
    fn wound_in_through_a_warp_the_ball_is_hauled_back_through_to_the_player() {
        // Wound in, the ball to you: hauled back to the other end, through
        // it, out of the doorway (the chain no longer through it) and on to
        // the player, who stays where they are, and it's caught.
        let (frames, _) = wound_through(Retract::ToYou);
        let last = frames.last().unwrap();
        assert!(!last.0, "not caught: the player's at {}, the ball at {}", last.2, last.3);
        assert!(last.2.x.abs() < 0.5 && last.2.z.abs() < 0.5, "the player went to {}", last.2);
        let unthreaded = frames.iter().position(|f| f.1 == 0).expect("still through the doorway when caught");
        assert!(frames[unthreaded].0 && frames[unthreaded].3.x < 8.0, "the ball's at {}", frames[unthreaded].3);
    }

    #[test]
    fn walking_through_a_warp_the_chain_doesnt_go_through_threads_it_and_back_again_unthreads_it() {
        // The ball lying a few metres off ahead; the player turns round and
        // walks through a doorway behind them: the chain goes back through
        // that, as long round as it was; walking back, plain again.
        let mut w = yard(PlayerSettings { chain_length: 10.0, chain_ball: 0.16, ..default() });
        let half = Vec2::new(1.0, 1.2);
        w.resource_mut::<CollisionWorld>().warps =
            Warps::with_pairs(&[(end(Vec3::new(-3.0, 1.0, 0.0), Vec3::X, half, 21), end(Vec3::new(0.0, 1.0, -8.0), Vec3::NEG_Z, half, 22))]);
        fire(&mut w, -0.2);
        play(&mut w, 120, MoveInput::default());
        assert!(w.resource::<Chain>().via.is_empty() && w.resource::<Chain>().at.x > 2.0);
        // (Facing -x, as yaw goes in the frame.)
        w.resource_mut::<Player>().yaw = FRAC_PI_2;
        let mut through = false;
        for _ in 0..120 {
            play(&mut w, 1, MoveInput { dir: Vec2::Y, ..default() });
            through |= w.resource::<Chain>().via.ids() == [22];
            if through {
                break;
            }
        }
        let p = w.resource::<Player>().pos;
        assert!(through && p.z < -8.0, "the player's at {p}, the chain through {:?}", w.resource::<Chain>().via);
        assert!(way_seen(&w) < w.resource::<Chain>().out + 1.0, "{} m round, {} m out", way_seen(&w), w.resource::<Chain>().out);
        // Back through it: plain again.
        {
            let mut p = w.resource_mut::<Player>();
            let (eye, rope) = (p.eye(), p.rope);
            p.place(eye, Vec3::Z);
            p.rope = rope;
        }
        for _ in 0..120 {
            play(&mut w, 1, MoveInput { dir: Vec2::Y, ..default() });
            if w.resource::<Chain>().via.is_empty() {
                break;
            }
        }
        let (chain, p) = (w.resource::<Chain>(), w.resource::<Player>().pos);
        assert!(chain.out() && chain.via.is_empty() && p.x > -3.0 && p.x < 0.0, "the player's at {p}, the chain through {:?}", chain.via);
    }

    #[test]
    fn closing_or_taking_away_a_warp_the_chain_goes_through_brings_the_ball_back() {
        for close in [true, false] {
            let mut w = yard_with_a_doorway(PlayerSettings { chain_length: 14.0, ..default() });
            fire(&mut w, 0.0);
            play(&mut w, 60, MoveInput::default());
            assert!(w.resource::<Chain>().via.len() == 1);
            w.resource_mut::<CollisionWorld>().warps = if close {
                let g = doorway().gates().to_vec();
                Warps::with_pairs(&[(Gate { open: false, ..g[0] }, g[1])])
            } else {
                Warps::default()
            };
            play(&mut w, 1, MoveInput::default());
            assert!(!w.resource::<Chain>().out() && w.resource::<Player>().rope.is_none(), "closed {close}: still out");
        }
    }

    /// A chain through the [`doorway`] in a world of `tris`, from the player
    /// at `p` to the ball at `ball` (beyond the doorway's other end).
    fn chain_through(tris: Vec<[Vec3; 3]>, p: Vec3, ball: Vec3) -> (CollisionWorld, Chain) {
        let mut world = CollisionWorld::new(tris, 2.0);
        world.warps = doorway();
        let mut chain = Chain { out: 40.0, ends: (p, ball), ..default() };
        chain.via.far(11, 12, true);
        let u = chain.via.unfold(&world.warps).unwrap();
        let x = crossings(&u, &[Vec::new(), Vec::new()], p, ball);
        chain.rims = vec![(x[0].0, u.map(1).point(x[0].0))];
        (world, chain)
    }

    /// Each piece of the chain, where it really is, clear of the world.
    fn clear_pieces(world: &mut CollisionWorld, chain: &Chain) -> bool {
        let u = chain.via.unfold(&world.warps).unwrap();
        let pieces = pieces_of(chain, u.len());
        let x = crossings(&u, &pieces, chain.ends.0, chain.ends.1);
        let ends = pieces_ends(&u, &pieces, &x, chain.ends.0, chain.ends.1);
        pieces.iter().zip(ends).all(|(piece, (a, b))| clear_through(world, &[&[a][..], piece, &[b]].concat()))
    }

    #[test]
    fn swung_round_a_post_beyond_a_warp_the_chain_wraps_it_there_and_unwraps() {
        // A post 0.4 m across 6 m out of the doorway's other end; the ball
        // beyond it, swung across behind it from one side to the other: the
        // chain comes round it there (a bend beyond the doorway), through
        // nothing all the way; swung back, off it again.
        let mut tris = floor();
        tris.truncate(2);
        tris.extend(block(Vec3::new(-20.2, 0.0, 35.8), Vec3::new(-19.8, 6.0, 36.2)));
        let p = Vec3::new(0.0, 1.0, 0.0);
        let round = |t: f32| Vec3::new(-21.5 + 3.0 * t, 1.0, 42.0);
        let (mut world, mut chain) = chain_through(tris, p, round(0.0));
        for k in 1..=60 {
            let u = chain.via.unfold(&world.warps).unwrap();
            threaded(&mut world, &mut chain, &u, p, round(k as f32 / 60.0), DT);
            assert!(clear_pieces(&mut world, &chain), "step {k}: through the post, bent at {:?}", chain.bends);
        }
        let round_it = |b: &Vec3| b.xz().distance(Vec2::new(-20.0, 36.0)) < 0.4;
        assert!(!chain.bends.is_empty() && chain.sheets.iter().all(|s| *s == 1) && chain.bends.iter().all(round_it), "bent at {:?} ({:?})", chain.bends, chain.sheets);
        for k in (0..60).rev() {
            let u = chain.via.unfold(&world.warps).unwrap();
            threaded(&mut world, &mut chain, &u, p, round(k as f32 / 60.0), DT);
            assert!(clear_pieces(&mut world, &chain), "back, step {k}: through the post, bent at {:?}", chain.bends);
        }
        assert!(chain.bends.is_empty(), "still bent at {:?}", chain.bends);
    }

    #[test]
    fn swung_off_to_the_side_beyond_a_warp_the_chain_catches_on_its_rim() {
        // The ball well off to the side beyond the doorway's other end: the
        // straight way to it as the player sees it passes beside the doorway;
        // the chain's caught on its edge, on the way round it as it's seen.
        let p = Vec3::new(0.0, 1.0, 0.0);
        let mut tris = floor();
        tris.truncate(2);
        let (mut world, mut chain) = chain_through(tris, p, Vec3::new(-20.0, 1.0, 34.0));
        let mut way = Vec::new();
        for k in 1..=30 {
            let ball = Vec3::new(-20.0 - 8.0 * k as f32 / 30.0, 1.0, 34.0);
            let u = chain.via.unfold(&world.warps).unwrap();
            way = threaded(&mut world, &mut chain, &u, p, ball, DT);
        }
        let door = doorway().gates()[0];
        assert!(way.len() == 1 && chain.bends.is_empty(), "{way:?}");
        let l = door.local(way[0]);
        assert!(l.z.abs() < 1e-3 && ((l.x.abs() - 1.0).abs() < 1e-3 || (l.y.abs() - 1.2).abs() < 1e-3), "caught at {l} of the doorway");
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
