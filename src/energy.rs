//! Energy balls: a weapon that makes its own ammunition. While it's in
//! hand, balls gather one at a time (how often, and how many at most, are
//! settings) and go round and round the wielder (about its own up, on the
//! side of a planetoid as anywhere). Left click throws the one
//! in front at the crosshair: it flies straight until it hits someone on
//! the other side, who takes the hurt and spends it (it doesn't go on
//! through), or a wall, where it stops and waits, as it does at the end of
//! its range. Right click calls back all that are out: they come straight
//! home, through walls, hitting anyone on the other side on the way, and go
//! round again. Its wielder killed, those waiting fizzle out; those still
//! flying fly on, and fizzle out where they'd have stopped to wait. Creatures carrying them (ghosts do) throw theirs and call
//! them back the same way. Enemies' balls are red.

use std::f32::consts::TAU;

use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::combat::{Combat, Weapon, WeaponSet};
use crate::props::Props;
use crate::effects::{Effects, Struck};
use crate::enemies::{BALLS, Creature, Hitbox, Side, Species, Who, first_hit};
use crate::facing::{self, FacingLook, Way};
use crate::javelin::Owner;
use crate::player::{AIM_HOLD, Player};
use crate::procedural::pull::Frame;
use crate::procedural::warp::Leg;
use crate::sfx::{Cry, Sfx, Sound};
use crate::{GameState, MainCamera, MazeEntity, PlayerSettings};

/// How big a ball is (radius, m), and its picture (m across).
pub const BALL: f32 = 0.1;
const SIZE: f32 = 0.3;
/// How far from the middle of the wielder they go round (m): the player's
/// (wide, so in first person they pass along the bottom of the view rather
/// than fill it), and creatures'.
const ORBIT: f32 = 1.0;
pub const CREATURE_ORBIT: f32 = 0.6;
/// How quickly they go round (radians a second).
const SPIN: f32 = 2.2;
/// How far one flies before stopping (m).
const RANGE: f32 = 45.0;
/// How fast they come back (m/s).
const RETURN: f32 = 26.0;
/// Holding the button, the player throws one this often (s).
const THROW_EVERY: f32 = 0.12;
/// Thrown balls knock cubes this hard, per m/s (newton seconds).
const KNOCK: f32 = 0.15;

/// A wielder's balls: going round them, and out (thrown, not back yet).
#[derive(Clone, Copy, Debug, Default)]
pub struct Reserve {
    pub balls: u32,
    pub out: u32,
    /// Towards the next one.
    gathering: f32,
}

impl Reserve {
    pub fn full(most: u32) -> Reserve {
        Reserve { balls: most, out: 0, gathering: 0.0 }
    }

    /// Another every `every` seconds, while there are fewer than `most`
    /// (counting those out).
    pub fn gather(&mut self, dt: f32, every: f32, most: u32) {
        if self.balls + self.out >= most {
            self.gathering = 0.0;
            return;
        }
        self.gathering += dt;
        if self.gathering >= every.max(0.01) {
            self.gathering = 0.0;
            self.balls += 1;
        }
    }

    /// Take one to throw, if there is one.
    pub fn take(&mut self) -> bool {
        if self.balls == 0 {
            return false;
        }
        self.balls -= 1;
        self.out += 1;
        true
    }

    /// One came back.
    fn caught(&mut self, most: u32) {
        self.balls = (self.balls + 1).min(most.max(1));
        self.out = self.out.saturating_sub(1);
    }
}

/// The player's balls.
#[derive(Resource, Default)]
pub struct PlayerEnergy {
    pub reserve: Reserve,
    /// Round the orbit (radians), and the balls showing on it.
    phase: f32,
    orbit: Vec<Entity>,
    pub since_throw: f32,
    cooldown: f32,
    /// Each button (throw, call back) has been let go since play resumed
    /// or the weapon came out, so the click that closes the menu doesn't
    /// throw.
    armed: [bool; 2],
    /// How often the player had died ([`Combat::deaths`]) when last looked.
    deaths: u32,
}

/// A ball out of its orbit.
#[derive(Component)]
pub struct Ball {
    owner: Owner,
    pos: Vec3,
    going: Going,
    /// Its wielder was killed while it was out: it has no home to wait for.
    orphan: bool,
}

impl Ball {
    pub fn owned_by(&self, who: Who) -> bool {
        self.owner.by == who
    }

    /// Back home, through anything.
    pub fn call_back(&mut self) {
        self.going = Going::Back;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Going {
    /// Flying at `vel`, with `left` metres to go.
    Out { vel: Vec3, left: f32 },
    /// Stopped at a wall or the end of its range, until it's called back.
    Waiting,
    Back,
}

/// A ball's picture: facing the camera (each camera that sees it: see
/// [`crate::facing`]), flickering through its frames.
#[derive(Component)]
struct Shine {
    side: Side,
    time: f32,
    frame: usize,
}

/// The balls going round a creature.
#[derive(Component, Default)]
struct Orbit(Vec<Entity>);

#[derive(Resource)]
pub struct EnergyAssets {
    quad: Handle<Mesh>,
    /// Per side, the three frames: enemies' tinted red.
    looks: [[Handle<FacingLook>; 3]; 3],
}

pub struct EnergyPlugin;

impl Plugin for EnergyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerEnergy>().add_systems(Startup, load).add_systems(Update, show.after(WeaponSet));
    }
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FacingLook>>,
) {
    let frames = [1, 2, 3].map(|k| {
        let settings = |s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest();
        server.load_builder().with_settings(settings).load(format!("entities/energy_{k}.png"))
    });
    let looks = Side::ALL.map(|side| {
        frames.clone().map(|image| {
            materials.add(facing::look(StandardMaterial {
                base_color: if side.against_player() { Color::srgb(1.0, 0.42, 0.42) } else { Color::WHITE },
                base_color_texture: Some(image),
                alpha_mode: AlphaMode::Mask(0.5),
                unlit: true,
                double_sided: true,
                cull_mode: None,
                ..default()
            }))
        })
    });
    commands.insert_resource(EnergyAssets { quad: meshes.add(Rectangle::new(SIZE, SIZE)), looks });
}

/// A new world: a full set to start with.
pub fn reset(mut energy: ResMut<PlayerEnergy>, settings: Res<PlayerSettings>) {
    let orbit = std::mem::take(&mut energy.orbit);
    *energy = PlayerEnergy { reserve: Reserve::full(settings.energy_max), orbit, ..default() };
}

/// Where `n` balls going round `centre`, `radius` out, have got to at
/// `phase`: the `k`th, bobbing as it goes.
fn orbit_point(centre: Vec3, radius: f32, phase: f32, k: u32, n: u32) -> Vec3 {
    let a = phase + TAU * k as f32 / n.max(1) as f32;
    centre + Vec3::new(a.cos() * radius, 0.07 * (2.0 * a).sin(), a.sin() * radius)
}

/// Which of `n` balls going round at `phase` is most in front, looking
/// along `dir` (in the axes they go round in: [`orbit_in`]'s frame's).
fn front(phase: f32, n: u32, dir: Vec3) -> u32 {
    let ahead = Vec2::new(dir.x, dir.z).normalize_or(Vec2::NEG_Y);
    let along = |k: u32| {
        let a = phase + TAU * k as f32 / n.max(1) as f32;
        Vec2::new(a.cos(), a.sin()).dot(ahead)
    };
    (0..n).max_by(|a, b| along(*a).total_cmp(&along(*b))).unwrap_or(0)
}

/// [`orbit_point`] for balls going round about the up of `frame` (a
/// wielder's own: on the side of a planetoid, round the way it stands).
fn orbit_in(frame: Frame, centre: Vec3, radius: f32, phase: f32, k: u32, n: u32) -> Vec3 {
    centre + frame.out(orbit_point(Vec3::ZERO, radius, phase, k, n))
}

/// What the player's balls go round: their middle, below the eye.
fn player_centre(player: &Player) -> Vec3 {
    player.eye() - player.up() * 0.45
}

/// What a creature's balls go round, from where it is.
fn creature_centre(species: Species) -> Vec3 {
    match species {
        Species::Fly => Vec3::ZERO,
        _ => Vec3::Y * 0.1,
    }
}

/// Where a creature at `pos` throws a ball at `target` from: the ball going
/// round it nearest that way.
pub fn throw_from(species: Species, pos: Vec3, target: Vec3) -> Vec3 {
    let toward = Vec3::new(target.x - pos.x, 0.0, target.z - pos.z).normalize_or(Vec3::NEG_Z);
    pos + creature_centre(species) + toward * CREATURE_ORBIT
}

/// A ball thrown from `from` at `vel` by `owner`.
pub fn launch(commands: &mut Commands, assets: &EnergyAssets, from: Vec3, vel: Vec3, owner: Owner) {
    let look = (Mesh3d(assets.quad.clone()), MeshMaterial3d(assets.looks[owner.side as usize][0].clone()), Way::Face.tag());
    let ball = Ball { owner, pos: from, going: Going::Out { vel, left: RANGE }, orphan: false };
    let shine = Shine { side: owner.side, time: 0.0, frame: 0 };
    commands.spawn((MazeEntity, look, Transform::from_translation(from), shine, ball));
}

/// The energy balls in the player's hand: gathering, thrown with left click
/// (the one in front, at the crosshair; held, one after another), called
/// back with right click.
#[allow(clippy::too_many_arguments)]
pub fn wield(
    mut commands: Commands,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    mut energy: ResMut<PlayerEnergy>,
    mut world: ResMut<CollisionWorld>,
    assets: Option<Res<EnergyAssets>>,
    mut sfx: ResMut<Sfx>,
    mut balls: Query<&mut Ball>,
) {
    let dt = time.delta_secs();
    let e = &mut *energy;
    e.since_throw += dt;
    e.cooldown -= dt;
    e.reserve.out = balls.iter().filter(|b| b.owned_by(Who::Player)).count() as u32;
    let held = [MouseButton::Left, MouseButton::Right].map(|b| mouse.pressed(b));
    if !game.aiming() || settings.weapon != Weapon::Energy {
        e.armed = [false; 2];
        return;
    }
    e.reserve.gather(dt, settings.energy_interval, settings.energy_max);
    for (armed, held) in e.armed.iter_mut().zip(held) {
        *armed |= !held;
    }
    if !game.aiming() {
        return;
    }
    if held[1] && e.armed[1] {
        e.armed[1] = false;
        let mut out = false;
        for mut ball in balls.iter_mut().filter(|b| b.owned_by(Who::Player)) {
            ball.call_back();
            out = true;
        }
        if out {
            sfx.play(Sound::EnergyRecall);
        }
    }
    let n = e.reserve.balls;
    let Some(assets) = assets.filter(|_| held[0] && e.armed[0] && e.cooldown <= 0.0 && n > 0) else { return };
    let (eye, dir) = player.sight();
    // (Through the warps it's seen through, where it seems to be from here.)
    let target = eye + dir * crate::combat::reach(&mut world, eye, dir, 100.0);
    let k = front(e.phase, n, player.frame.local(dir));
    let from = orbit_in(player.frame, player_centre(&player), ORBIT, e.phase, k, n);
    e.reserve.take();
    // The ball after it keeps its place as the rest spread out to fill the gap.
    if n > 1 {
        e.phase += TAU * ((k + 1) as f32 / n as f32 - k as f32 / (n - 1) as f32);
    }
    let owner = Owner { by: Who::Player, side: Side::Ally, damage: settings.energy_damage };
    // (Going round, it may be through a warp the wielder stands at: then
    // it's sent off from where it is beyond it.)
    let (from, vel) = crate::combat::sent_from(&world.warps, player_centre(&player), from, (target - from).normalize_or(dir) * settings.energy_speed);
    launch(&mut commands, &assets, from, vel, owner);
    (e.cooldown, e.since_throw) = (THROW_EVERY, 0.0);
    player.aim_hold = AIM_HOLD;
    sfx.play(Sound::EnergyThrow);
}

/// Balls out of their orbits: flying until they hit someone not on their
/// side (who's hurt, and that's the ball spent) or a wall (where it waits),
/// or coming home (through walls, but not through anyone in the way) to go
/// round again. Those whose wielder is gone, or was killed while they were
/// out (the player, back since or not), fizzle out: waiting, or once they
/// would be; flying, they fly on until then.
#[allow(clippy::too_many_arguments)]
pub fn fly(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    mut world: ResMut<CollisionWorld>,
    mut player: ResMut<Player>,
    settings: Res<PlayerSettings>,
    mut energy: ResMut<PlayerEnergy>,
    mut combat: ResMut<Combat>,
    mut effects: ResMut<Effects>,
    mut cubes: ResMut<Props>,
    mut sfx: ResMut<Sfx>,
    mut balls: Query<(Entity, &mut Ball)>,
    mut creatures: Query<(Entity, &mut Creature)>,
) {
    if !game.simulating() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    // Everyone a ball can hit, a ball's size bigger.
    let mut boxes = vec![Hitbox::player(&player)];
    for (entity, c) in &creatures {
        if c.brain.alive() {
            c.brain.hitboxes(Who::Creature(entity), &mut boxes);
        }
    }
    for h in &mut boxes {
        h.r += BALL;
    }
    let died = std::mem::replace(&mut energy.deaths, combat.deaths) != combat.deaths || player.dead;
    'balls: for (entity, mut ball) in &mut balls {
        let ball = &mut *ball;
        let owner = ball.owner;
        ball.orphan |= died && owner.by == Who::Player;
        // Where home is, if its wielder is still about; waiting for one
        // who's gone, it fizzles out.
        let home = match owner.by {
            Who::Player => (!ball.orphan).then(|| player_centre(&player)),
            Who::Creature(e) => creatures.get(e).ok().filter(|(_, c)| c.brain.alive()).map(|(_, c)| c.brain.body.pos),
        };
        if home.is_none() && ball.going == Going::Waiting {
            fizzle(&mut effects, &world, ball.pos);
            commands.entity(entity).despawn();
            continue;
        }
        // (Taken along by a warp's end that went over it since the frame
        // before, waiting or not.)
        let going = if let Going::Out { vel, .. } = ball.going { vel } else { Vec3::ZERO };
        if let Some((pos, vel, _)) = crate::combat::swept(&world.warps, ball.pos, going) {
            ball.pos = pos;
            if let Going::Out { left, .. } = ball.going {
                ball.going = Going::Out { vel, left };
            }
        }
        // Coming home through a warp, the end it's coming through.
        let mut via = None;
        let (from, to) = match ball.going {
            Going::Out { vel, left } => {
                let step = (vel.length() * dt).min(left);
                (ball.pos, ball.pos + vel.normalize_or_zero() * step)
            }
            Going::Waiting => (ball.pos, ball.pos),
            Going::Back => {
                let Some(home) = home else {
                    fizzle(&mut effects, &world, ball.pos);
                    commands.entity(entity).despawn();
                    continue;
                };
                if ball.pos.distance(home) < 0.5 {
                    // Caught: round again.
                    match owner.by {
                        Who::Player => energy.reserve.caught(settings.energy_max),
                        Who::Creature(e) => {
                            if let Ok((_, mut c)) = creatures.get_mut(e) {
                                c.brain.reserve.caught(BALLS);
                            }
                        }
                    }
                    commands.entity(entity).despawn();
                    continue;
                }
                // Straight home, through walls; or if home's seen from here
                // only through a warp, for where it seems to be through it,
                // and so through it.
                let target = match world.warps.is_empty() {
                    true => home,
                    false => world.sees(ball.pos, home).map_or(home, |seen| {
                        via = seen.via;
                        seen.at
                    }),
                };
                (ball.pos, ball.pos + (target - ball.pos).clamp_length_max(RETURN * dt))
            }
        };
        if from == to {
            continue;
        }
        let (dir, len) = ((to - from).normalize_or_zero(), from.distance(to));
        let out = matches!(ball.going, Going::Out { .. });
        // Leg by leg through the warps it goes into: all of them, out;
        // coming back, only the one it's coming home through (it goes by any
        // other as it goes through walls).
        let legs = world.warps.legs(from, to);
        let straight = [Leg { from, to, ..default() }];
        let legs = if out || via.is_some() { legs.as_slice() } else { &straight };
        for (n, leg) in legs.iter().enumerate() {
            let (from, dir) = (leg.from, crate::combat::along(&leg.map, dir));
            let span = if legs.len() == 1 { len } else { leg.length() };
            // Out, walls stop it (at its own size off them); coming back, they don't.
            let wall = out.then(|| world.ray_breaking(from, leg.to + dir * BALL, dir * 3.0)).flatten();
            let reach = wall.map_or(span, |w| (w.t * (span + BALL) - BALL).max(0.0));
            let hit = first_hit(&boxes, (owner.side.firing(settings.friendly_fire), owner.by), from, dir, reach);
            if let Some((h, d)) = hit {
                // Spent on whoever it hit.
                let at = from + dir * d;
                match h.who {
                    Who::Player => {
                        combat.hurt(owner.damage);
                        // (For a ragdoll it lays down: as a creature's pushed.)
                        player.struck(at, dir * 2.0, Vec3::ZERO);
                    }
                    Who::Creature(e) => {
                        if let Ok((_, mut c)) = creatures.get_mut(e) {
                            let b = &mut c.brain;
                            let times = b.head_hit(h.part, from, dir, settings.headshot);
                            if times > 1.0 && owner.by == Who::Player {
                                sfx.play(Sound::Headshot);
                            }
                            if b.wound(h.part, owner.damage * times, owner.by) && owner.by == Who::Player {
                                combat.kills += 1;
                            }
                            b.struck(at, dir, owner.damage * times, dir * 2.0);
                            sfx.cry(b.species, Cry::Hurt, b.body.pos, 1.0);
                        }
                        effects.impact(at, -dir, dir, Struck::Creature(h.side), false);
                    }
                }
                effects.impact(at, -dir, dir, Struck::Energy, false);
                sfx.at(Sound::EnergyHit, at);
                commands.entity(entity).despawn();
                continue 'balls;
            }
            ball.pos = from + dir * reach;
            match (ball.going, wall) {
                (Going::Out { vel, .. }, Some(w)) => {
                    let vel = crate::combat::carried(&world.warps, legs, n, vel);
                    let normal = if w.normal.dot(dir) > 0.0 { -w.normal } else { w.normal };
                    match w.body {
                        Some(cube) => {
                            cubes.kick(cube, ball.pos, vel * KNOCK);
                            cubes.harm(cube, ball.pos, vel * 0.1, owner.damage);
                        }
                        None => cubes.harm_world(w.tri, ball.pos, vel * 0.1, owner.damage),
                    }
                    effects.impact(ball.pos, normal, dir, Struck::Energy, false);
                    sfx.cue(Sound::EnergyHit, Some(ball.pos), 0.6, 1.3);
                    ball.going = Going::Waiting;
                    continue 'balls;
                }
                // (On from the end of the last leg, going as it goes there.)
                (Going::Out { vel, left }, None) if n + 1 == legs.len() => {
                    let (vel, left) = (crate::combat::carried(&world.warps, legs, n, vel), left - len);
                    ball.going = if left <= 0.0 { Going::Waiting } else { Going::Out { vel, left } };
                }
                _ => {}
            }
        }
    }
}

/// A ball fizzling out at `at`: a crackle of light up off it.
fn fizzle(effects: &mut Effects, world: &CollisionWorld, at: Vec3) {
    let up = world.pull.up(at);
    effects.impact(at, up, -up, Struck::Energy, false);
}

/// The balls going round: the player's while the weapon is in hand, and
/// every creature's carrying them, as many as each has. Every ball faces
/// the camera, flickering through its frames; those waiting bob in place.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    world: Res<CollisionWorld>,
    assets: Option<Res<EnergyAssets>>,
    mut energy: ResMut<PlayerEnergy>,
    cameras: Query<&Transform, (With<MainCamera>, Without<Shine>)>,
    mut creatures: Query<(Entity, &Creature, Option<&mut Orbit>)>,
    mut shines: Query<(&mut Transform, &mut MeshMaterial3d<FacingLook>, &mut Shine, Option<&Ball>, Option<&ChildOf>), Without<MainCamera>>,
    mut spin: Local<f32>,
) {
    let (Some(assets), Ok(camera)) = (assets, cameras.single()) else { return };
    // Frozen with the game while paused.
    let dt = if game.simulating() { time.delta_secs() } else { 0.0 };
    let shine = |side: Side| {
        let look = (Mesh3d(assets.quad.clone()), MeshMaterial3d(assets.looks[side as usize][0].clone()), Way::Face.tag());
        (Shine { side, time: 0.0, frame: 0 }, look)
    };
    let e = &mut *energy;
    e.phase = (e.phase + SPIN * dt) % TAU;
    let n = if settings.weapon == Weapon::Energy { e.reserve.balls } else { 0 } as usize;
    while e.orbit.len() < n {
        e.orbit.push(commands.spawn((shine(Side::Ally), Transform::from_scale(Vec3::splat(1e-4)))).id());
    }
    for gone in e.orbit.drain(n..) {
        commands.entity(gone).despawn();
    }
    let centre = player_centre(&player);
    for (k, &ball) in e.orbit.iter().enumerate() {
        if let Ok((mut tf, ..)) = shines.get_mut(ball) {
            tf.translation = orbit_in(player.frame, centre, ORBIT, e.phase, k as u32, n as u32);
            tf.scale = Vec3::ONE;
        }
    }
    *spin = (*spin + SPIN * dt) % (TAU * 1000.0);
    for (entity, c, orbit) in &mut creatures {
        let b = &c.brain;
        if b.weapon != Weapon::Energy {
            continue;
        }
        let Some(mut orbit) = orbit else {
            commands.entity(entity).insert(Orbit::default());
            continue;
        };
        let n = if b.alive() { b.reserve.balls as usize } else { 0 };
        while orbit.0.len() < n {
            let ball = (shine(b.side), Transform::from_scale(Vec3::splat(1e-4)), ChildOf(entity));
            orbit.0.push(commands.spawn(ball).id());
        }
        for gone in orbit.0.drain(n..) {
            commands.entity(gone).despawn();
        }
        // Each one going round at its own place in the turn.
        let phase = *spin + (entity.to_bits() % 1000) as f32;
        for (k, &ball) in orbit.0.iter().enumerate() {
            if let Ok((mut tf, ..)) = shines.get_mut(ball) {
                tf.translation = orbit_point(creature_centre(b.species), CREATURE_ORBIT, phase, k as u32, n as u32);
                tf.scale = Vec3::ONE;
                // (Facing the camera from in its creature's frame, which it
                // goes round in.)
                tf.rotation = b.body.frame.0.inverse() * camera.rotation;
            }
        }
    }
    for (mut tf, mut material, mut s, ball, orbiting) in &mut shines {
        s.time += dt;
        let frame = (s.time * 12.0) as usize % 3;
        if frame != s.frame {
            s.frame = frame;
            material.0 = assets.looks[s.side as usize][frame].clone();
        }
        if orbiting.is_none() {
            tf.rotation = camera.rotation;
        }
        if let Some(ball) = ball {
            tf.translation = match ball.going {
                // (Bobbing up and down as the world has them there.)
                Going::Waiting => ball.pos + world.pull.up(ball.pos) * (0.05 * (3.0 * s.time).sin()),
                _ => ball.pos,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ball_thrown_faces_whoever_sees_it() {
        let mut w = World::new();
        let assets = EnergyAssets { quad: default(), looks: std::array::from_fn(|_| std::array::from_fn(|_| default())) };
        launch(&mut w.commands(), &assets, Vec3::ZERO, Vec3::X, Owner { by: Who::Player, side: Side::Ally, damage: 1.0 });
        w.flush();
        let mut balls = w.query_filtered::<&bevy::mesh::MeshTag, With<Ball>>();
        assert_eq!(balls.iter(&w).collect::<Vec<_>>(), [&Way::Face.tag()]);
    }

    #[test]
    fn balls_gather_up_to_the_most() {
        let mut r = Reserve::default();
        for _ in 0..100 {
            r.gather(0.1, 0.25, 5);
        }
        assert_eq!(r.balls, 5);
        // Those out count: thrown, none gather until there's room.
        assert!(r.take() && r.take());
        assert_eq!((r.balls, r.out), (3, 2));
        r.gather(1.0, 0.25, 5);
        assert_eq!(r.balls, 3);
        // One back, one spent: room for another.
        r.caught(5);
        r.out -= 1;
        assert_eq!((r.balls, r.out), (4, 0));
        r.gather(0.3, 0.25, 5);
        assert_eq!(r.balls, 5);
        assert!(!Reserve::default().take(), "threw a ball it didn't have");
    }

    #[test]
    fn the_ball_in_front_is_thrown() {
        for n in 1..7 {
            for k in 0..n {
                let phase = 0.3 + k as f32 * 0.9;
                let dir = Vec3::new(1.0, -0.2, 0.4).normalize();
                let pick = front(phase, n, dir);
                let p = orbit_point(Vec3::ZERO, 1.0, phase, pick, n);
                for other in 0..n {
                    let q = orbit_point(Vec3::ZERO, 1.0, phase, other, n);
                    assert!(p.x * dir.x + p.z * dir.z >= q.x * dir.x + q.z * dir.z - 1e-5);
                }
            }
        }
        // Going round: all of them the same distance out.
        for k in 0..5 {
            let p = orbit_point(Vec3::new(1.0, 2.0, 3.0), 0.75, 1.0, k, 5);
            assert!((Vec2::new(p.x - 1.0, p.z - 3.0).length() - 0.75).abs() < 1e-5);
        }
    }

    /// What [`fly`] needs, in `world`, with the player at `at`.
    fn flying(world: CollisionWorld, at: Vec3) -> World {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(world);
        let mut player = Player::default();
        player.pos = at;
        w.insert_resource(player);
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(PlayerEnergy::default());
        w.insert_resource(Combat::default());
        w.insert_resource(Effects::default());
        w.insert_resource(Props::default());
        w.insert_resource(Sfx::default());
        w
    }

    #[test]
    fn balls_waiting_fizzle_out_when_their_wielder_is_killed_and_those_flying_once_they_stop() {
        use crate::combat::quad;
        use bevy::ecs::system::RunSystemOnce;
        // A floor, and a wall at x = 10. One ball waiting on the wall, one
        // on its way to it (a second and more off), one waiting whose
        // wielder (a creature) isn't about any more.
        let p = Vec3::new;
        let mut tris = quad(p(-100.0, 0.0, -100.0), p(-100.0, 0.0, 100.0), p(100.0, 0.0, 100.0), p(100.0, 0.0, -100.0)).to_vec();
        tris.extend(quad(p(10.0, 0.0, -10.0), p(10.0, 0.0, 10.0), p(10.0, 6.0, 10.0), p(10.0, 6.0, -10.0)));
        let mut w = flying(CollisionWorld::new(tris, 2.0), p(0.0, 1.0, 0.0));
        let owner = Owner { by: Who::Player, side: Side::Ally, damage: 10.0 };
        let stuck = w.spawn(Ball { owner, pos: p(10.0 - BALL, 1.5, 0.0), going: Going::Waiting, orphan: false }).id();
        let thrown = w.spawn(Ball { owner, pos: p(-20.0, 1.5, 2.0), going: Going::Out { vel: Vec3::X * 20.0, left: RANGE }, orphan: false }).id();
        // (Alive, both wait and fly as ever.)
        for _ in 0..30 {
            w.run_system_once(fly).unwrap();
        }
        assert!(w.get::<Ball>(stuck).is_some() && w.get::<Ball>(thrown).is_some());
        // Killed (and back at once, as with no ragdoll to lie about): the
        // one waiting goes; the one flying flies on to the wall, and goes
        // there rather than wait.
        w.resource_mut::<Combat>().deaths += 1;
        w.run_system_once(fly).unwrap();
        w.flush();
        assert!(w.get::<Ball>(stuck).is_none(), "still waiting for the dead");
        let mut furthest = -20.0f32;
        for _ in 0..120 {
            if let Some(ball) = w.get::<Ball>(thrown) {
                assert!(matches!(ball.going, Going::Out { .. }) || ball.pos.x > 9.0, "{:?} at {}", ball.going, ball.pos);
                furthest = furthest.max(ball.pos.x);
            }
            w.run_system_once(fly).unwrap();
            w.flush();
        }
        assert!(w.get::<Ball>(thrown).is_none() && furthest > 9.0, "got to {furthest}");
        // One thrown since is theirs as ever: it waits.
        let new = w.spawn(Ball { owner, pos: p(10.0 - BALL, 1.5, 0.0), going: Going::Waiting, orphan: false }).id();
        for _ in 0..10 {
            w.run_system_once(fly).unwrap();
        }
        assert!(w.get::<Ball>(new).is_some());
        // Lying dead, the same.
        w.resource_mut::<Player>().dead = true;
        w.run_system_once(fly).unwrap();
        w.flush();
        assert!(w.get::<Ball>(new).is_none());
    }

    #[test]
    fn a_ball_thrown_into_a_warp_waits_beyond_it_and_comes_home_back_through_it() {
        use crate::combat::{door, quad};
        use crate::procedural::warp::Warps;
        use bevy::ecs::system::RunSystemOnce;
        // In at an end stood at x = 6 (a wall just behind it), out of its
        // twin at z = 40 facing up z, to a wall at z = 50.
        let p = Vec3::new;
        let mut tris = quad(p(-100.0, 0.0, -100.0), p(-100.0, 0.0, 100.0), p(100.0, 0.0, 100.0), p(100.0, 0.0, -100.0)).to_vec();
        tris.extend(quad(p(6.3, 0.0, -10.0), p(6.3, 0.0, 10.0), p(6.3, 6.0, 10.0), p(6.3, 6.0, -10.0)));
        tris.extend(quad(p(-10.0, 0.0, 50.0), p(10.0, 0.0, 50.0), p(10.0, 6.0, 50.0), p(-10.0, 6.0, 50.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        world.warps = Warps::with_pairs(&[(door(p(6.0, 1.5, 0.0), Vec3::NEG_X), door(p(0.0, 1.5, 40.0), Vec3::Z))]);
        let mut w = flying(world, p(2.0, 1.0, 0.0));
        let owner = Owner { by: Who::Player, side: Side::Ally, damage: 10.0 };
        let e = w.spawn(Ball { owner, pos: p(0.0, 1.5, 0.0), going: Going::Out { vel: Vec3::X * 20.0, left: RANGE }, orphan: false }).id();
        for _ in 0..120 {
            w.run_system_once(fly).unwrap();
        }
        // Out of the twin going up z (as fast as it went in), into the wall
        // beyond, waiting there.
        let ball = w.get::<Ball>(e).unwrap();
        assert!(ball.going == Going::Waiting && ball.pos.distance(p(0.0, 1.5, 50.0 - BALL)) < 1e-3, "{:?} at {}", ball.going, ball.pos);
        // Called back: its wielder's seen from there only through the warp
        // (straight on, through its far end, isn't where they are), so home
        // back through it, sooner than straight through the walls.
        w.get_mut::<Ball>(e).unwrap().call_back();
        let mut frames = 0;
        let mut through = false;
        while let Some(ball) = w.get::<Ball>(e) {
            through |= ball.pos.z < 30.0 && ball.pos.x > 4.0;
            w.run_system_once(fly).unwrap();
            frames += 1;
            assert!(frames < 60, "not home yet, at {}", w.get::<Ball>(e).unwrap().pos);
        }
        assert!(through && w.resource::<PlayerEnergy>().reserve.balls == 1, "home after {frames} frames");
        // With a pair far off, out and home again every step to the last bit
        // as with none.
        let mut path = |warps: Warps| {
            let mut world = CollisionWorld::new(quad(p(-100.0, 0.0, -100.0), p(-100.0, 0.0, 100.0), p(100.0, 0.0, 100.0), p(100.0, 0.0, -100.0)).to_vec(), 2.0);
            world.warps = warps;
            w.insert_resource(world);
            let e = w.spawn(Ball { owner, pos: p(0.0, 1.5, 0.0), going: Going::Out { vel: Vec3::new(20.0, 0.3, 5.0), left: RANGE }, orphan: false }).id();
            let mut path = Vec::new();
            for k in 0..200 {
                if k == 100 {
                    w.get_mut::<Ball>(e).unwrap().call_back();
                }
                let Some(ball) = w.get::<Ball>(e) else { break };
                path.push(ball.pos.to_array().map(f32::to_bits));
                w.run_system_once(fly).unwrap();
            }
            path
        };
        let far = Warps::with_pairs(&[(door(p(80.0, 1.5, 0.0), Vec3::NEG_X), door(p(0.0, 1.5, -80.0), Vec3::Z))]);
        assert_eq!(path(Warps::default()), path(far));
    }

    #[test]
    fn balls_go_round_their_wielder_about_its_own_up() {
        // Stood on the side of a planetoid (up mostly along x): round it
        // across that up, all the same distance out, bobbing a little along
        // it; and the one thrown is the one most in front, across the ground.
        let frame = Frame::upright(Vec3::new(1.0, 0.2, -0.3).normalize());
        let (centre, up) = (Vec3::new(5.0, 1.0, -2.0), frame.up());
        let dir = frame.out(Vec3::new(0.6, -0.3, -0.7).normalize());
        for n in 1..7 {
            for k in 0..n {
                let d = orbit_in(frame, centre, 0.8, 0.4, k, n) - centre;
                assert!(d.dot(up).abs() <= 0.0701 && (frame.flat(d).length() - 0.8).abs() < 1e-4, "{n}: {k} at {d}");
            }
            let along = |k: u32| (orbit_in(frame, centre, 0.8, 0.4, k, n) - centre).dot(frame.flat(dir));
            let pick = front(0.4, n, frame.local(dir));
            assert!((0..n).all(|other| along(pick) >= along(other) - 1e-5), "{n}: threw {pick}");
        }
        // Level, as ever.
        assert_eq!(orbit_in(Frame::LEVEL, centre, 1.0, 0.3, 2, 5), orbit_point(centre, 1.0, 0.3, 2, 5));
    }
}
