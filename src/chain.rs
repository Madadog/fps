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
//! Right click winds the chain in, as fast as the settings say, drawing
//! the player to the ball: up a wall it went over, across a gap, swinging
//! under it as on the grappling hook's rope ([`crate::player::Rope`] holds
//! the body to it), and over the edge of what's in the way if the ball's up
//! on it. One way (as it's set at first), only the player's drawn in: the
//! chain doesn't pull on the ball while it's wound, so it stays where it
//! lies; both ways, the ball's drawn in too, the two coming together as
//! heavy as each is against the other: a small ball comes flying back, a
//! big one hardly stirs. The winch hauls no faster than a little over its
//! speed, and stalls against what won't come. Wound in, the chain stays as
//! short as it got. Winding with the ball in reach catches it back in the
//! cannon, ready to fire again; a left click while it's out only says so.
//!
//! Putting the cannon away, getting into a vehicle, going limp, dying or
//! flying through walls brings the ball back into the cannon at once; so
//! does losing it off the bottom of the world.
//!
//! The chain's drawn as links from the cannon's mouth to the ball, hanging
//! in a curve where it's slack (no lower than the ground under its middle).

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
/// Points along the chain's curve, from the cannon to the ball.
const SAMPLES: usize = 32;

/// How heavy an iron ball `across` metres across is (kg).
pub fn heft(across: f32) -> f32 {
    let r = across * 0.5;
    4.0 / 3.0 * PI * r * r * r * Stuff::Steel.density()
}

/// The ball's radius (m), as big as the settings have it across.
fn radius(settings: &PlayerSettings) -> f32 {
    settings.chain_ball.clamp(SIZES.0, SIZES.1) * 0.5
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
        format!("{:.2} m out{how} ball {:.2}", self.out, self.at)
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
        *chain = Chain { ball: Some(ball), radius: r, at, vel, out, deaths: chain.deaths, ..default() };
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
    // both; one way while winding, all the player's (the ball isn't pulled).
    let mass = b.mass.max(0.1);
    let (mine, its) = if winding && !settings.chain_both_ways { (1.0, 0.0) } else { (mass / (mass + WEIGHT), WEIGHT / (mass + WEIGHT)) };
    let d = player.pos.distance(b.pos);
    let reach = HALF + RADIUS + chain.radius + CATCH;
    // Wound in with it in reach: caught.
    if winding && d <= reach {
        back(&mut chain, &mut player, &mut commands, true);
        chain.rest = REST;
        sfx.play(Sound::Reload);
        return;
    }
    // What's out: as much as the player's step reeled it in to; paid out as
    // far as it's pulled, up to the chain's length, until it's been wound.
    let shortest = reach - 0.25;
    let mut rope = player.rope.unwrap_or_else(|| Rope::new(b.pos, chain.out, 0.0, shortest));
    if winding && !chain.winding {
        chain.wound = true;
        rope.length = rope.length.min(d).max(shortest);
    }
    let full = settings.chain_length.max(shortest);
    let out = if chain.wound { rope.length.min(full) } else { rope.length.max(d).min(full) };
    // (Wound against what won't come, it stalls: no shorter than it reaches
    // but for the stretch that pulls at its speed, so what's held back isn't
    // flung on when it's let go.)
    let reel = if winding { settings.chain_reel.max(0.0) } else { 0.0 };
    let stall = d - (reel * dt / TAKE_UP + 0.05);
    let out = if winding { out.max(stall.min(full)) } else { out };
    // The ball's share of the pull, for the simulation's next step (the
    // player's step takes the player's).
    let mut back_along = Rope { going: player.vel, ..Rope::new(player.pos, out, 0.0, shortest) };
    if let Some((dir, more)) = back_along.wanted(b.pos, b.vel, dt) {
        if its > 0.0 && more > 0.0 {
            props.kick(k, b.pos, dir * (more * its * mass));
        }
        // (Brought up short: a clank.)
        if !chain.taut && more > 6.0 {
            sfx.cue(Sound::GrappleHook, Some(b.pos), (more / 15.0).clamp(0.4, 1.2), 0.7);
        }
    }
    // Wound against what's in the way (pulled at it a moment, not coming
    // any nearer), the ball well above the feet: up over it, as though
    // climbing (a hop as high as the ball and a little more, unless it's
    // rising already).
    let closing = (player.vel - b.vel).dot((b.pos - player.pos) / d.max(1e-3));
    let held_back = winding && back_along.taut && closing < 0.3 * reel;
    chain.held_back = if held_back { chain.held_back + dt } else { 0.0 };
    if chain.held_back > CLIMB.0 && player.mode == MoveMode::Walk {
        let up = player.up();
        let high = (b.pos - (player.pos - up * (player.half() + RADIUS))).dot(up);
        let over = (high + CLIMB.2).min(CLIMB.3);
        let rise = player.vel.dot(up);
        let hop = (2.0 * world.pull.accel(player.pos).length() * over.max(0.0)).sqrt();
        if high > CLIMB.1 && rise < hop * 0.5 {
            player.launch(up * (hop - rise.max(0.0)));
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
    // winch can haul.)
    let most = if winding { reel * 1.2 + 2.0 } else { f32::INFINITY };
    player.rope = Some(Rope { anchor: b.pos, going: b.vel, length: out, reel, shortest, share: mine, most, pull: Vec3::ZERO, ..rope });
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
    (chain.out, chain.taut, chain.winding, chain.wound) = (0.0, false, false, false);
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

/// The chain from `from` to `to` with `slack` more of it than reaches
/// between them: points along it, hanging down (as the world has down
/// there) in a curve about as long as that, no lower than what's under its
/// middle.
fn hang(world: &mut CollisionWorld, from: Vec3, to: Vec3, slack: f32, thick: f32) -> [Vec3; SAMPLES + 1] {
    let span = from.distance(to);
    let along = (to - from).normalize_or(Vec3::NEG_Z);
    let middle = (from + to) * 0.5;
    let up = world.pull.up(middle);
    let down = -(up - along * up.dot(along)).normalize_or(Vec3::ZERO);
    // (A parabola that deep over that span is as much longer as the slack.)
    let mut sag = if slack > 0.0 && span > 1e-3 { (3.0 * span * slack / 8.0).sqrt() } else { 0.0 };
    if sag > 0.01 && down != Vec3::ZERO {
        let reach = sag + 0.2;
        if let Some(h) = world.ray(middle, middle + down * reach) {
            sag = sag.min((h.t * reach - thick).max(0.0));
        }
    }
    std::array::from_fn(|k| {
        let t = k as f32 / SAMPLES as f32;
        from + (to - from) * t + down * (4.0 * sag * t * (1.0 - t))
    })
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
        // From the cannon's mouth (as it's held at the crosshair) to the
        // near side of the ball.
        let (eye, dir) = player.sight();
        let target = eye + dir * world.ray(eye, eye + dir * 80.0).map_or(80.0, |h| h.t * 80.0);
        let from = crate::combat::muzzle(&player, Weapon::Chain, game.models, player.fov(settings.fov), target);
        let to = chain.at + (from - chain.at).normalize_or(Vec3::Y) * chain.radius;
        let size = (chain.radius * LINK.0).clamp(LINK.1, LINK.2);
        let slack = (chain.out - player.pos.distance(chain.at)).max(0.0);
        let points = hang(&mut world, from, to, slack, size * 0.3);
        let mut lengths = [0.0; SAMPLES + 1];
        for k in 1..=SAMPLES {
            lengths[k] = lengths[k - 1] + points[k].distance(points[k - 1]);
        }
        let total = lengths[SAMPLES];
        let pitch = (size * PITCH).max(total / MOST_LINKS as f32);
        let size = size.max(pitch / PITCH);
        Some((points, lengths, pitch, size, (total / pitch) as usize, eye))
    } else {
        None
    };
    let n = wanted.as_ref().map_or(0, |w| w.4);
    while links.links.len() < n {
        links.more(&mut commands);
    }
    // (Near the eye in first person, smaller, as the cannon's drawn: the
    // chain coming out of its mouth.)
    let first_person = !player.behind() && player.free.is_none();
    let mut seg = 0;
    for (i, &e) in links.links.iter().enumerate() {
        let Ok(mut tf) = transforms.get_mut(e) else { continue };
        let Some((points, lengths, pitch, size, _, eye)) = wanted.as_ref().filter(|_| i < n) else {
            if tf.scale != tiny {
                tf.scale = tiny;
            }
            continue;
        };
        let s = (i as f32 + 0.5) * pitch;
        while seg + 1 < SAMPLES && lengths[seg + 1] < s {
            seg += 1;
        }
        let (a, b) = (points[seg], points[seg + 1]);
        let f = ((s - lengths[seg]) / (lengths[seg + 1] - lengths[seg]).max(1e-6)).clamp(0.0, 1.0);
        let at = a.lerp(b, f);
        let way = (b - a).normalize_or(Vec3::NEG_Z);
        // (Each turned a quarter about the chain from the one before.)
        let turn = Quat::from_rotation_arc(Vec3::NEG_Z, way) * Quat::from_rotation_z(if i % 2 == 1 { FRAC_PI_2 } else { 0.0 });
        let near = if first_person { 0.3 + 0.7 * ((at.distance(*eye) - 0.2) / 1.3).clamp(0.0, 1.0) } else { 1.0 };
        *tf = Transform { translation: at, rotation: turn, scale: Vec3::splat(size * near) };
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
        let mut w = yard(PlayerSettings { chain_length: 12.0, ..settings });
        fire(&mut w, 0.15);
        play(&mut w, 240, MoveInput::default());
        let before = ball_at(&w);
        click(&mut w, MouseButton::Right, true);
        play(&mut w, (seconds * 60.0) as usize, MoveInput::default());
        (before, ball_at(&w), w.resource::<Player>().pos, !w.resource::<Chain>().out())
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
            let s = PlayerSettings { chain_ball: across, chain_both_ways: true, ..default() };
            let (before, after, at, caught) = wound(s, 4.0);
            assert!(caught, "{across} m across: not caught: the player's at {at}, the ball at {after}");
            let came = before.x - after.x;
            let went = at.x;
            assert_eq!(came > went, ball_comes, "{across} m across: the ball came {came} m, the player went {went} m");
        }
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
        // A lot: down on the floor, not through it.
        let lots = hang(&mut world, from, to, 8.0, 0.02);
        assert!(lots.iter().all(|p| p.y > 0.0) && lots[SAMPLES / 2].y < 0.05, "{}", lots[SAMPLES / 2]);
    }
}
