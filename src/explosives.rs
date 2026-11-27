//! Things that blow up. Rockets fly straight and go off on what they hit;
//! grenades are lobbed, bounce about and go off when their fuse runs out, or
//! at once on anyone they're meant for; spitters' globs fall in a high arc
//! and burst where they land. A blast ([`Blast`]) hurts everyone near it who
//! isn't on its maker's side, less the further off they are and not at all
//! behind a wall, and throws them, the cubes and the vehicles about: the
//! one who fired it too, which is how a rocket at your own feet (it hurts a
//! little) sends you over a wall.
//!
//! What falls falls towards whatever's nearest, as the world pulls where it
//! is (straight down, but on a world of planetoids: a grenade lobbed hard
//! comes down further round a little one), and a blast's "up a little" is
//! up where what it throws is.

use bevy::prelude::*;

use crate::collision::{CollisionWorld, closest_segment_box, closest_segments};
use crate::combat::{Arsenal, Combat, Weapon};
use crate::props::Props;
use crate::effects::{Burst, Effects};
use crate::enemies::{Creature, Hitbox, Side, Who, first_hit};
use crate::javelin::Owner;
use crate::models::{Shape, srgb};
use crate::player::{AIM_HOLD, HALF, MoveMode, Player};
use crate::sfx::{Cry, Sfx, Sound};
use crate::vehicles::Ride;
use crate::{CurrentWorld, GameState, MazeEntity, PlayerSettings};

/// Rockets: how fast they fly (m/s), how long before they give out (s), how
/// far their blast reaches (m), and how long until the next (s).
pub const ROCKET: (f32, f32, f32, f32) = (34.0, 6.0, 4.5, 0.9);
/// Grenades: how fast they're lobbed (m/s), how hard they fall (m/s²), how
/// long their fuse is (s), how far their blast reaches (m), and how long
/// until the next (s).
pub const GRENADE: (f32, f32, f32, f32, f32) = (20.0, 20.0, 2.2, 5.0, 0.7);
/// How much of its speed a grenade keeps bouncing: into what it hit, and
/// along it; slower than the last, on the ground, it stays where it is.
const BOUNCE: (f32, f32, f32) = (0.42, 0.75, 1.2);
/// Globs: how hard they fall (m/s²), and how far they splash (m).
pub const GLOB: (f32, f32) = (12.0, 2.6);
/// How much of a blast someone in a vehicle feels.
const ARMOUR: f32 = 0.5;
/// How much harder than people a blast wears vehicles.
const BLAST_WEAR: f32 = 1.5;
/// A blast throws a cube as fast as it throws a person if it weighs this
/// much (kg); heavier ones less, lighter ones more.
const LIGHT: f32 = 40.0;

/// What kind of thing is flying.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellKind {
    Rocket,
    Grenade,
    Glob,
}

/// A rocket, a grenade or a glob on its way.
#[derive(Component)]
pub struct Shell {
    pub kind: ShellKind,
    owner: Owner,
    pos: Vec3,
    vel: Vec3,
    age: f32,
    /// Lying where it stopped (a grenade), waiting for its fuse.
    resting: bool,
    /// Towards its next puff of smoke.
    trail: f32,
}

/// A blast: at `at`, reaching `radius`, hurting by `damage` at its middle
/// and throwing what's there at `push` m/s, both falling away to nothing at
/// its edge.
#[derive(Clone, Copy, Debug)]
pub struct Blast {
    pub at: Vec3,
    pub radius: f32,
    pub damage: f32,
    pub push: f32,
    /// Whose doing it is, and whose side it spares (none: no one's).
    pub by: Who,
    pub spares: Option<Side>,
    /// A glob's splash rather than an explosion.
    pub splat: bool,
}

/// Blasts going off this frame.
#[derive(Resource, Default)]
pub struct Blasts(pub Vec<Blast>);

#[derive(Resource)]
pub struct ShellAssets {
    /// Per [`ShellKind`].
    meshes: [Handle<Mesh>; 3],
    material: Handle<StandardMaterial>,
}

pub struct ExplosivesPlugin;

impl Plugin for ExplosivesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Blasts>().add_systems(Startup, load);
    }
}

/// A rocket, its nose along -z: a tube with a pointed nose, fins and a
/// flame behind. A grenade: a ball with a band round it and a cap. A glob.
fn meshes() -> [Shape; 3] {
    let (body, dark, nose, flame) = (srgb(190, 190, 190), srgb(95, 95, 95), srgb(226, 64, 70), srgb(255, 225, 158));
    let at = |z: f32| Vec3::new(0.0, 0.0, z);
    let mut rocket = Shape::default();
    rocket.tube(at(0.2), at(-0.16), (0.045, 0.045), 8, body);
    rocket.tube(at(-0.16), at(-0.3), (0.045, 0.004), 8, nose);
    rocket.tube(at(0.2), at(0.24), (0.03, 0.036), 6, dark);
    for k in 0..4 {
        let rot = Quat::from_rotation_z(k as f32 * std::f32::consts::FRAC_PI_2);
        rocket.cuboid(rot * Vec3::new(0.0, 0.07, 0.15), Vec3::new(0.004, 0.035, 0.06), rot, dark);
    }
    rocket.tube(at(0.24), at(0.5), (0.03, 0.002), 6, flame);
    let mut grenade = Shape::default();
    grenade.ball(Vec3::ZERO, Vec3::splat(0.075), 1, srgb(70, 84, 60));
    grenade.tube(Vec3::new(0.0, -0.012, 0.0), Vec3::new(0.0, 0.012, 0.0), (0.079, 0.079), 10, dark);
    grenade.tube(Vec3::new(0.0, 0.06, 0.0), Vec3::new(0.0, 0.1, 0.0), (0.025, 0.02), 6, body);
    let mut glob = Shape::default();
    glob.ball(Vec3::ZERO, Vec3::new(0.16, 0.14, 0.16), 1, srgb(150, 220, 70));
    glob.ball(Vec3::new(0.05, 0.03, 0.12), Vec3::splat(0.07), 0, srgb(190, 240, 110));
    [rocket, grenade, glob]
}

fn load(mut commands: Commands, mut meshes_: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(ShellAssets {
        meshes: meshes().map(|shape| meshes_.add(shape.mesh())),
        material: materials.add(StandardMaterial { perceptual_roughness: 0.5, reflectance: 0.4, ..default() }),
    });
}

impl ShellAssets {
    /// Something to draw with each mesh, for warming up (see
    /// [`crate::effects`]).
    pub fn looks(&self) -> impl Iterator<Item = (Mesh3d, MeshMaterial3d<StandardMaterial>)> + '_ {
        self.meshes.iter().map(|m| (Mesh3d(m.clone()), MeshMaterial3d(self.material.clone())))
    }
}

/// Send a `kind` off from `from` at `vel`.
pub fn launch(commands: &mut Commands, assets: &ShellAssets, kind: ShellKind, from: Vec3, vel: Vec3, owner: Owner) {
    let look = (Mesh3d(assets.meshes[kind as usize].clone()), MeshMaterial3d(assets.material.clone()));
    let shell = Shell { kind, owner, pos: from, vel, age: 0.0, resting: false, trail: 0.0 };
    commands.spawn((MazeEntity, look, placed(from, vel, 0.0), shell));
}

/// Where it's drawn: at `pos`, its nose the way it goes (a grenade
/// tumbling instead, the longer it's been going).
fn placed(pos: Vec3, vel: Vec3, tumble: f32) -> Transform {
    let along = Quat::from_rotation_arc(Vec3::NEG_Z, vel.normalize_or(Vec3::NEG_Z));
    Transform::from_translation(pos).with_rotation(along * Quat::from_rotation_x(tumble))
}

/// The rocket launcher and the grenade launcher in the player's hand.
#[allow(clippy::too_many_arguments)]
pub fn wield(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    mut combat: ResMut<Combat>,
    mut arsenal: ResMut<Arsenal>,
    mut world: ResMut<CollisionWorld>,
    mut sfx: ResMut<Sfx>,
    assets: Option<Res<ShellAssets>>,
) {
    let weapon = settings.weapon;
    if !matches!(weapon, Weapon::Rocket | Weapon::Grenade) {
        return;
    }
    let held = mouse.pressed(MouseButton::Left) && game.aiming();
    if !combat.trigger(game.aiming(), held) {
        return;
    }
    let Some(assets) = assets else { return };
    match arsenal.spend(weapon, settings.unlimited_ammo, settings.reloading) {
        crate::combat::Fire::Go => {}
        crate::combat::Fire::Wait => return,
        crate::combat::Fire::Dry => {
            sfx.play(Sound::DryFire);
            combat.armed = false;
            return;
        }
    }
    // Out of the launcher, at whatever the crosshair is on.
    let (eye, dir) = player.sight();
    let target = eye + dir * world.ray(eye, eye + dir * 80.0).map_or(80.0, |h| h.t * 80.0);
    let from = crate::combat::muzzle(&player, weapon, game.models, player.fov(settings.fov), target);
    let from = if world.clear(eye, from + dir * 0.3) { from + dir * 0.3 } else { eye };
    let aim = (target - from).normalize_or(dir);
    let owner = |damage: f32| Owner { by: Who::Player, side: Side::Ally, damage };
    let period = match weapon {
        Weapon::Rocket => {
            launch(&mut commands, &assets, ShellKind::Rocket, from, aim * ROCKET.0, owner(settings.rocket_damage));
            sfx.play(Sound::RocketFire);
            ROCKET.3
        }
        _ => {
            // Lobbed a little above the aim, with half the thrower's own speed.
            let vel = (aim + player.up() * 0.1).normalize() * GRENADE.0 + player.vel * 0.5;
            launch(&mut commands, &assets, ShellKind::Grenade, from, vel, owner(settings.grenade_damage));
            sfx.play(Sound::GrenadeFire);
            GRENADE.4
        }
    };
    (combat.cooldown, combat.since_shot) = (period, 0.0);
    player.aim_hold = AIM_HOLD;
}

/// One step of a grenade that hit something facing `normal` going at `vel`,
/// with `up` the way up there: how it comes off it, and whether it stays
/// there (on a floor).
fn bounce(vel: Vec3, normal: Vec3, up: Vec3) -> (Vec3, bool) {
    let into = vel.dot(normal);
    let along = vel - normal * into;
    let off = along * BOUNCE.1 - normal * (into * BOUNCE.0);
    (off, normal.dot(up) > 0.6 && off.length() < BOUNCE.2)
}

/// Shells on their way: rockets straight, grenades and globs falling;
/// through no one on their own side, into the first of anyone else or the
/// world.
#[allow(clippy::too_many_arguments)]
pub fn fly(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    current: Option<Res<CurrentWorld>>,
    player: Res<Player>,
    mut world: ResMut<CollisionWorld>,
    mut blasts: ResMut<Blasts>,
    mut effects: ResMut<Effects>,
    mut cubes: ResMut<Props>,
    mut sfx: ResMut<Sfx>,
    creatures: Query<(Entity, &Creature)>,
    mut shells: Query<(Entity, &mut Shell, &mut Transform)>,
) {
    if !game.simulating() || shells.is_empty() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let floor = current.map_or(f32::NEG_INFINITY, |c| c.fall_limit());
    let mut boxes = vec![Hitbox::player(&player)];
    for (entity, c) in &creatures {
        if c.brain.alive() {
            c.brain.hitboxes(Who::Creature(entity), &mut boxes);
        }
    }
    for h in &mut boxes {
        h.r += 0.08;
    }
    for (entity, mut shell, mut tf) in &mut shells {
        let s = &mut *shell;
        s.age += dt;
        let (fall, life) = match s.kind {
            ShellKind::Rocket => (0.0, ROCKET.1),
            ShellKind::Grenade => (GRENADE.1, GRENADE.2),
            ShellKind::Glob => (GLOB.0, 8.0),
        };
        let blast = |at: Vec3, s: &Shell| {
            let (radius, push, splat) = match s.kind {
                ShellKind::Rocket => (ROCKET.2, settings.blast_push, false),
                ShellKind::Grenade => (GRENADE.3, settings.blast_push, false),
                ShellKind::Glob => (GLOB.1, 4.0, true),
            };
            Blast { at, radius, damage: s.owner.damage, push, by: s.owner.by, spares: Some(s.owner.side.firing(settings.friendly_fire)), splat }
        };
        if s.age >= life {
            blasts.0.push(blast(s.pos, s));
            commands.entity(entity).despawn();
            continue;
        }
        if s.resting {
            continue;
        }
        if fall > 0.0 {
            s.vel += crate::effects::pulled(&world.pull, s.pos, fall) * dt;
        }
        let (a, b) = (s.pos, s.pos + s.vel * dt);
        let (dir, len) = ((b - a).normalize_or(Vec3::NEG_Z), a.distance(b));
        let wall = world.ray_breaking(a, b + dir * 0.06, s.vel * 0.3);
        let reach = wall.map_or(len, |w| (w.t * (len + 0.06) - 0.06).max(0.0));
        // Whoever it's meant for: it goes off on them.
        if let Some((_, d)) = first_hit(&boxes, (s.owner.side.firing(settings.friendly_fire), s.owner.by), a, dir, reach) {
            blasts.0.push(blast(a + dir * d, s));
            commands.entity(entity).despawn();
            continue;
        }
        s.pos = a + dir * reach;
        if let Some(w) = wall {
            let normal = if w.normal.dot(dir) > 0.0 { -w.normal } else { w.normal };
            if s.kind != ShellKind::Grenade {
                blasts.0.push(blast(s.pos + normal * 0.05, s));
                commands.entity(entity).despawn();
                continue;
            }
            let hard = -s.vel.dot(normal);
            if let Some(cube) = w.body {
                cubes.kick(cube, s.pos, s.vel * 0.4);
            }
            (s.vel, s.resting) = bounce(s.vel, normal, world.pull.up(s.pos));
            s.pos += normal * 0.02;
            if hard > 2.0 {
                sfx.cue(Sound::GrenadeBounce, Some(s.pos), (hard / 10.0).clamp(0.3, 1.2), 1.0);
            }
        }
        if s.pos.y < floor {
            commands.entity(entity).despawn();
            continue;
        }
        // A trail behind rockets.
        s.trail += dt;
        if s.kind == ShellKind::Rocket && s.trail > 0.025 {
            s.trail = 0.0;
            effects.burst(Burst::Trail, s.pos - dir * 0.3, -dir);
        }
        *tf = placed(s.pos, s.vel, if s.kind == ShellKind::Grenade { s.age * 11.0 } else { 0.0 });
    }
}

/// How much of a blast reaching `radius` is felt `distance` from it: all of
/// it at its middle, none at its edge.
pub fn felt(distance: f32, radius: f32) -> f32 {
    (1.0 - distance / radius.max(1e-3)).clamp(0.0, 1.0)
}

/// Which way a blast at `at` throws something whose middle is at `pos`: away
/// from it, and up a little (so things on the ground are thrown off it), in
/// a level world ([`thrown_up`]).
#[cfg(test)]
pub fn thrown(at: Vec3, pos: Vec3) -> Vec3 {
    thrown_up(at, pos, Vec3::Y)
}

/// [`thrown`] where `up` is the way up at `pos` (as the world pulls there:
/// on the underside of a planetoid, what's on the ground is thrown off it
/// downwards).
pub fn thrown_up(at: Vec3, pos: Vec3, up: Vec3) -> Vec3 {
    ((pos - at).normalize_or(up) + up * 0.3).normalize()
}

/// What `blast` does to a body from `a` to `b`, `r` thick, with its middle
/// at `pos`: how much it's hurt and how it's thrown, or nothing if it's out
/// of reach or behind a wall.
fn caught(world: &mut CollisionWorld, blast: &Blast, (a, b, r): (Vec3, Vec3, f32), pos: Vec3) -> Option<(f32, Vec3)> {
    let (nearest, _) = closest_segments(a, b, blast.at, blast.at);
    let f = felt((nearest.distance(blast.at) - r).max(0.0), blast.radius);
    // Walls shelter; cubes don't (they're thrown about themselves).
    let sheltered = |world: &mut CollisionWorld, to: Vec3| world.raycast_static(blast.at, to).is_some();
    if f <= 0.0 || (sheltered(world, pos) && sheltered(world, nearest)) {
        return None;
    }
    Some((blast.damage * f, thrown_up(blast.at, pos, world.pull.up(pos)) * (blast.push * f)))
}

/// This frame's blasts: everyone near, the cubes and the vehicles, hurt and
/// thrown.
#[allow(clippy::too_many_arguments)]
pub fn detonate(
    mut blasts: ResMut<Blasts>,
    settings: Res<PlayerSettings>,
    mut world: ResMut<CollisionWorld>,
    mut player: ResMut<Player>,
    mut combat: ResMut<Combat>,
    mut effects: ResMut<Effects>,
    mut cubes: ResMut<Props>,
    (mut sfx, mut ragdolls): (ResMut<Sfx>, ResMut<crate::ragdoll::Ragdolls>),
    mut creatures: Query<(Entity, &mut Creature)>,
    mut rides: Query<&mut Ride>,
) {
    for blast in std::mem::take(&mut blasts.0) {
        let size = blast.radius / ROCKET.2;
        match blast.splat {
            true => sfx.cue(Sound::Splat, Some(blast.at), 1.0, 1.0),
            false => sfx.cue(Sound::Explosion, Some(blast.at), size.clamp(0.6, 1.3), (1.15 - 0.15 * size).clamp(0.8, 1.2)),
        }
        effects.blast(blast.at, blast.radius, blast.splat);
        // Glass in reach shatters.
        if !blast.splat {
            world.break_near(blast.at, blast.radius, blast.push);
        }
        // The player: their own blast hurts less (and throws as hard);
        // their allies' not at all.
        let own = blast.by == Who::Player;
        let spared = !own && blast.spares.is_some_and(|side| !side.harms(Side::Ally));
        if player.mode != MoveMode::Noclip && !spared {
            let half = if player.mode == MoveMode::Walk { HALF } else { 0.0 };
            let up = player.up();
            let body = (player.pos - up * half, player.pos + up * half, crate::player::RADIUS);
            if let Some((damage, push)) = caught(&mut world, &blast, body, player.pos) {
                let seated = player.seat.is_some();
                let share = if own { settings.self_damage } else { 1.0 } * if seated { ARMOUR } else { 1.0 };
                combat.hurt_through(damage * share);
                if !seated {
                    // (Thrown hard while off its feet: limp.)
                    player.knocked |= !player.grounded && push.length() >= 8.0;
                    player.launch(push);
                    player.blasted(blast.at, blast.radius, blast.push, push);
                }
            }
        }
        // Ragdolls lying about (see [`crate::ragdoll`]).
        if !blast.splat {
            ragdolls.blast(blast.at, blast.radius, blast.damage, blast.push);
        }
        // Creatures (each segment of a centipede).
        let mut boxes = Vec::new();
        for (entity, c) in &creatures {
            let b = &c.brain;
            if b.alive() && blast.by != Who::Creature(entity) && blast.spares.is_none_or(|side| side.harms(b.side)) {
                b.hitboxes(Who::Creature(entity), &mut boxes);
            }
        }
        let mut thrown: Vec<Entity> = Vec::new();
        for h in boxes {
            let Who::Creature(entity) = h.who else { continue };
            let Ok((_, mut c)) = creatures.get_mut(entity) else { continue };
            let Some((damage, push)) = caught(&mut world, &blast, (h.a, h.b, h.r), (h.a + h.b) * 0.5) else { continue };
            let b = &mut c.brain;
            b.violent();
            if b.wound(h.part, damage, blast.by) && own {
                combat.kills += 1;
            }
            if !thrown.contains(&entity) {
                thrown.push(entity);
                // (Thrown hard while off its feet: limp.)
                b.knocked |= !b.body.grounded && push.length() >= 8.0;
                b.blasted(blast.at, blast.radius, blast.push, push);
                sfx.cry(b.species, Cry::Hurt, b.body.pos, 1.0);
            }
        }
        // Props: knocked where the blast is nearest them, the light ones
        // flying.
        for k in 0..cubes.count().min(world.boxes().len()) {
            let obb = world.boxes()[k];
            let (_, nearest) = closest_segment_box(blast.at, blast.at, &obb);
            let f = felt(nearest.distance(blast.at), blast.radius);
            if f > 0.0 && (world.raycast_static(blast.at, obb.pos).is_none() || world.raycast_static(blast.at, nearest).is_none()) {
                let speed = blast.push * f * (LIGHT / obb.mass.max(1.0)).sqrt().clamp(0.2, 1.6);
                let way = thrown_dir(&world, blast.at, obb.pos);
                cubes.kick(k as u32, nearest, way * (speed * obb.mass));
                cubes.harm(k as u32, nearest, way * speed, blast.damage * f);
            }
        }
        // Vehicles (one blowing up just now isn't thrown by its own blast:
        // it hops, [`crate::vehicles`]).
        for mut ride in &mut rides {
            if ride.wrecked.is_some_and(|t| t < 0.25) {
                continue;
            }
            let v = &mut ride.v;
            let hit = v.boxes().map(|b| closest_segment_box(blast.at, blast.at, &b).1).min_by(|a, b| {
                a.distance_squared(blast.at).total_cmp(&b.distance_squared(blast.at))
            });
            let Some(nearest) = hit else { continue };
            let f = felt(nearest.distance(blast.at), blast.radius);
            if f > 0.0 && world.raycast_static(blast.at, nearest).is_none() {
                let speed = blast.push * f * (300.0 / v.spec().mass()).sqrt().min(1.0);
                v.knock(nearest, thrown_dir(&world, blast.at, v.pos + world.pull.up(v.pos) * 0.6) * speed);
                // (Blasts are what wreck vehicles best.)
                if !blast.splat {
                    ride.harm_at(blast.damage * f * BLAST_WEAR, blast.at, &settings);
                }
            }
        }
    }
}

/// [`thrown`], for things that aren't people: up as `world` has it there.
fn thrown_dir(world: &CollisionWorld, at: Vec3, pos: Vec3) -> Vec3 {
    thrown_up(at, pos, world.pull.up(pos))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::{self, GRAVITY, MoveInput, RADIUS};

    const DT: f32 = 1.0 / 60.0;

    fn floor() -> CollisionWorld {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-200.0, -200.0), at(200.0, -200.0), at(200.0, 200.0), at(-200.0, 200.0));
        // And a wall across x = 6, 4 m high.
        let w = |y: f32, z: f32| Vec3::new(6.0, y, z);
        let (e, f, g, h) = (w(0.0, -50.0), w(0.0, 50.0), w(4.0, 50.0), w(4.0, -50.0));
        CollisionWorld::new(vec![[a, c, b], [a, d, c], [e, f, g], [e, g, h]], 2.0)
    }

    fn blast(at: Vec3) -> Blast {
        Blast { at, radius: ROCKET.2, damage: 90.0, push: 15.0, by: Who::Player, spares: Some(Side::Ally), splat: false }
    }

    #[test]
    fn blasts_fall_away_with_distance_and_stop_at_walls() {
        let mut world = floor();
        let body = |x: f32| (Vec3::new(x, 0.35, 0.0), Vec3::new(x, 1.35, 0.0), RADIUS);
        let at = Vec3::new(0.0, 0.1, 0.0);
        // Right at it: all of it, and thrown mostly up.
        let (damage, push) = caught(&mut world, &blast(at), body(0.0), Vec3::new(0.0, 0.85, 0.0)).unwrap();
        assert!(damage > 85.0 && push.y > 14.0 && push.length() < 15.01, "{damage} {push}");
        // Further off, less, and thrown away from it.
        let (near, _) = caught(&mut world, &blast(at), body(1.5), Vec3::new(1.5, 0.85, 0.0)).unwrap();
        let (far, push) = caught(&mut world, &blast(at), body(3.5), Vec3::new(3.5, 0.85, 0.0)).unwrap();
        assert!(near > far && far > 5.0 && near < 80.0 && push.x > 0.0 && push.y > 0.0, "{near} {far} {push}");
        assert!(caught(&mut world, &blast(at), body(5.5), Vec3::new(5.5, 0.85, 0.0)).is_none(), "out of its reach");
        // Behind the wall: nothing, though it's near enough.
        let by_wall = Vec3::new(5.0, 1.0, 0.0);
        assert!(caught(&mut world, &blast(by_wall), body(5.0), Vec3::new(5.0, 0.85, 1.0)).is_some());
        assert!(caught(&mut world, &blast(by_wall), body(7.0), Vec3::new(7.0, 0.85, 0.0)).is_none(), "through the wall");
        assert_eq!((felt(0.0, 4.0), felt(2.0, 4.0), felt(9.0, 4.0)), (1.0, 0.5, 0.0));
    }

    #[test]
    fn a_rocket_at_your_feet_sends_you_over_a_wall() {
        // Standing by the 4 m wall, looking down: the blast at the feet
        // throws the body up and over it, the keys held towards it.
        let mut world = floor();
        let settings = PlayerSettings::default();
        let mut p = Player::default();
        (p.pos, p.yaw) = (Vec3::new(4.0, HALF + RADIUS, 0.0), -std::f32::consts::FRAC_PI_2);
        let input = MoveInput { dir: Vec2::Y, ..default() };
        for _ in 0..30 {
            player::step(&mut p, &mut world, &settings, MoveInput::default(), DT);
        }
        assert!(p.grounded);
        let b = Blast { push: settings.blast_push, ..blast(p.pos - Vec3::Y * (HALF + RADIUS - 0.05)) };
        let body = (p.pos - Vec3::Y * HALF, p.pos + Vec3::Y * HALF, RADIUS);
        let (damage, push) = caught(&mut world, &b, body, p.pos).unwrap();
        assert!(damage * settings.self_damage < 35.0, "hurts {}", damage * settings.self_damage);
        p.launch(push);
        let (mut top, mut t) = (0.0f32, 0.0);
        while !(p.grounded && t > 0.2) && t < 5.0 {
            player::step(&mut p, &mut world, &settings, input, DT);
            top = top.max(p.pos.y - HALF - RADIUS);
            t += DT;
        }
        // As high as that speed carries against gravity: over the wall.
        let height = push.y * push.y / (2.0 * GRAVITY);
        assert!((top - height).abs() < 0.3 && top > 4.3, "rose {top} m, thrown at {} m/s", push.y);
        assert!(p.pos.x > 6.5 && p.landed > 0.0 && p.landed < 16.0, "came down at {} at {} m/s", p.pos, p.landed);
        // Jumping as it goes off, higher still.
        let mut q = Player::default();
        q.pos = Vec3::new(0.0, HALF + RADIUS, 0.0);
        for _ in 0..30 {
            player::step(&mut q, &mut world, &settings, MoveInput::default(), DT);
        }
        player::step(&mut q, &mut world, &settings, MoveInput { up: true, jump: true, ..default() }, DT);
        q.launch(push);
        let mut higher = 0.0f32;
        for _ in 0..240 {
            player::step(&mut q, &mut world, &settings, MoveInput::default(), DT);
            higher = higher.max(q.pos.y - HALF - RADIUS);
        }
        assert!(higher > top + 2.0, "with a jump {higher} m, without {top} m");
    }

    #[test]
    fn grenades_bounce_and_come_to_rest() {
        // Off a wall: back the way it came, slower; off the floor: up again,
        // lower each time, until it lies still.
        let (off, rests) = bounce(Vec3::new(10.0, -1.0, 2.0), Vec3::NEG_X, Vec3::Y);
        assert!(off.x < -3.0 && off.x > -5.0 && (off.z - 1.5).abs() < 1e-4 && !rests, "{off}");
        let mut vel = Vec3::new(3.0, -8.0, 0.0);
        let mut bounces = 0;
        loop {
            let (off, rests) = bounce(vel, Vec3::Y, Vec3::Y);
            assert!(off.y > 0.0 && off.length() < vel.length());
            bounces += 1;
            if rests {
                break;
            }
            // Up and down again: it comes back as fast as it left.
            vel = Vec3::new(off.x, -off.y, off.z);
            assert!(bounces < 10);
        }
        assert!((2..6).contains(&bounces), "{bounces} bounces");
        // On a wall it never rests.
        assert!(!bounce(Vec3::new(0.3, 0.0, 0.0), Vec3::NEG_X, Vec3::Y).1);
        // Nor on the underside of something (but where up's that way).
        assert!(!bounce(Vec3::new(0.3, 0.1, 0.0), Vec3::NEG_Y, Vec3::Y).1 && bounce(Vec3::new(0.3, 0.1, 0.0), Vec3::NEG_Y, Vec3::NEG_Y).1);
    }

    /// What [`fly`] needs, shells flying through `world`.
    fn flying(world: CollisionWorld) -> World {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(DT));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings::default());
        // (The player well out of the way.)
        let mut player = Player::default();
        player.pos = Vec3::new(0.0, 500.0, 0.0);
        w.insert_resource(player);
        w.insert_resource(world);
        w.insert_resource(Blasts::default());
        w.insert_resource(Effects::default());
        w.insert_resource(Props::default());
        w.insert_resource(crate::sfx::Sfx::default());
        w
    }

    /// A `kind` from `from` at `vel`, the player's, flown frame by frame
    /// through `w` for at most `frames`: where it was each frame, until it
    /// went off (and where).
    fn flown(w: &mut World, kind: ShellKind, from: Vec3, vel: Vec3, frames: usize) -> (Vec<Vec3>, Option<Vec3>) {
        use bevy::ecs::system::RunSystemOnce;
        let owner = Owner { by: Who::Player, side: Side::Ally, damage: 50.0 };
        let shell = Shell { kind, owner, pos: from, vel, age: 0.0, resting: false, trail: 0.0 };
        let e = w.spawn((shell, Transform::from_translation(from))).id();
        let mut path = Vec::new();
        for _ in 0..frames {
            w.run_system_once(fly).unwrap();
            if let Some(blast) = w.resource_mut::<Blasts>().0.pop() {
                return (path, Some(blast.at));
            }
            path.push(w.get::<Shell>(e).unwrap().pos);
        }
        (path, None)
    }

    #[test]
    fn a_grenade_lobbed_round_a_little_planetoid_comes_down_on_it_further_round() {
        // Lobbed hard along the ground of a ball 10 m round: it falls back
        // to the ball (always towards it), touching down past its side,
        // further round than anything falling straight down could, and goes
        // off on it, having bounced about on it.
        let (from, vel) = (Vec3::new(0.0, 10.6, 0.0), Vec3::new(16.0, 4.0, 0.0));
        let touched = |path: &[Vec3]| path.iter().copied().find(|p| p.length() < 10.1);
        let mut w = flying(crate::effects::ball_world(10.0, None));
        let (path, went) = flown(&mut w, ShellKind::Grenade, from, vel, 300);
        let down = touched(&path).expect("came down on it");
        let went = went.expect("went off");
        assert!(path.iter().all(|p| p.length() < 18.0) && (went.length() - 10.0).abs() < 0.3, "went off at {went}, after {path:?}");
        assert!(down.y < 0.0 && down.z.abs() < 1e-3, "came down at {down}");
        // Falling straight down, the same throw misses it, or touches down
        // on its top.
        let mut straight = crate::effects::ball_world(10.0, None);
        straight.pull = Default::default();
        let (path, _) = flown(&mut flying(straight), ShellKind::Grenade, from, vel, 300);
        assert!(touched(&path).is_none_or(|p| p.y > 0.0), "straight down onto {:?}", touched(&path));
        // Under it, let go of, it falls up to it there, and lies still.
        let under = Vec3::new(0.3, -12.0, 0.0);
        let (path, went) = flown(&mut w, ShellKind::Grenade, under, Vec3::ZERO, 300);
        let rest = *path.last().unwrap();
        assert!(went.is_some_and(|at| at.distance(rest) < 0.2) && (rest.length() - 10.0).abs() < 0.1 && rest.y < -9.9, "lay at {rest}");
        // A glob spat off round it bursts where it lands on it.
        let (path, went) = flown(&mut w, ShellKind::Glob, from, Vec3::new(9.0, 2.0, 0.0), 300);
        assert!(went.is_some_and(|at| (at.length() - 10.0).abs() < 0.2 && at.x > 5.0), "burst at {went:?} after {path:?}");
    }

    #[test]
    fn grenades_fly_over_level_ground_as_they_always_did() {
        // Every step of the way down to the floor, to the last bit as
        // before: falling straight down at the grenade's pull.
        let mut w = flying(floor());
        let (mut pos, mut vel) = (Vec3::new(-20.0, 1.5, 0.3), Vec3::new(9.0, 6.0, -1.0));
        let (path, _) = flown(&mut w, ShellKind::Grenade, pos, vel, 40);
        for p in path.iter().take_while(|p| p.y > 0.2) {
            vel.y -= GRENADE.1 * DT;
            pos += vel * DT;
            assert_eq!(*p, pos);
        }
        assert!(path.iter().take_while(|p| p.y > 0.2).count() > 30);
    }

    #[test]
    fn a_blast_under_a_planetoid_throws_what_is_by_it_off_the_ground_there() {
        // Standing on the underside of a ball, the body's up is down: a
        // blast at its feet throws it off the ground that way, and one
        // beside it away and "up" too.
        let mut world = crate::effects::ball_world(10.0, None);
        let middle = Vec3::new(0.0, -10.0 - HALF - RADIUS, 0.0);
        let body = (middle + Vec3::Y * HALF, middle - Vec3::Y * HALF, RADIUS);
        let (_, push) = caught(&mut world, &blast(Vec3::new(0.0, -10.05, 0.0)), body, middle).expect("caught");
        assert!(push.normalize().dot(Vec3::NEG_Y) > 0.99 && push.length() > 12.0, "{push}");
        let (_, push) = caught(&mut world, &blast(Vec3::new(1.5, -10.1, 0.0)), body, middle).expect("caught");
        assert!(push.x < -3.0 && push.y < -2.0, "{push}");
        assert_eq!(thrown(Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0)), thrown_up(Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0), Vec3::Y));
    }
}
