//! Things that blow up. Rockets fly straight and go off on what they hit;
//! grenades are lobbed, bounce about and go off when their fuse runs out, or
//! at once on anyone they're meant for; spitters' globs fall in a high arc
//! and burst where they land; a tank's shells go fast, dropping a little on
//! the way. A blast ([`Blast`]) hurts everyone near it who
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

use crate::input::{Action, Keys};
use crate::collision::{CollisionWorld, Obb, closest_segment_box, closest_segments};
use crate::procedural::warp;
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
/// A tank's shells: how fast they fly (m/s), how hard they fall (m/s²), how
/// long before they give out (s), how far their blast reaches (m), and how
/// much harder than a rocket's it hurts.
pub const CANNON: (f32, f32, f32, f32, f32) = (110.0, 5.0, 4.0, 5.6, 1.4);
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
    Cannon,
}

/// A rocket, a grenade, a glob or a tank's shell on its way.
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
    meshes: [Handle<Mesh>; 4],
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
/// A tank's shell, glowing at its base.
fn meshes() -> [Shape; 4] {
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
    let mut shell = Shape::default();
    shell.tube(at(0.12), at(-0.1), (0.055, 0.055), 8, srgb(150, 120, 70));
    shell.tube(at(-0.1), at(-0.28), (0.055, 0.006), 8, dark);
    shell.tube(at(0.12), at(1.5), (0.045, 0.004), 6, flame);
    [rocket, grenade, glob, shell]
}

fn load(mut commands: Commands, mut meshes_: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(ShellAssets {
        meshes: meshes().map(|shape| meshes_.add(shape.mesh())),
        material: materials.add(StandardMaterial { perceptual_roughness: 0.5, reflectance: 0.4, ..default() }),
    });
}

impl ShellAssets {
    /// None to draw, for tests in which shells fly.
    #[cfg(test)]
    pub fn blank() -> ShellAssets {
        ShellAssets { meshes: default(), material: default() }
    }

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
    keys: Keys,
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
    let held = keys.pressed(Action::Fire) && game.aiming();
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
    // Out of the launcher, at whatever the crosshair is on (through the
    // warps it's seen through, where it seems to be from here).
    let (eye, dir) = player.sight();
    let target = eye + dir * crate::combat::reach(&mut world, eye, dir, 80.0);
    let from = crate::combat::muzzle(&player, weapon, game.models, player.fov(settings.fov), target);
    // (From the eye if the muzzle's past a wall, or a warp: it goes into
    // that on its way.)
    let from = if world.clear(eye, from + dir * 0.3) && world.warps.stop(eye, from + dir * 0.3).is_none() { from + dir * 0.3 } else { eye };
    let aim = (target - from).normalize_or(dir);
    let owner = |damage: f32| Owner { by: Who::Player, side: Side::Ally, damage };
    let period = match weapon {
        Weapon::Rocket => {
            launch(&mut commands, &assets, ShellKind::Rocket, from, aim * ROCKET.0, owner(settings.rocket_damage));
            sfx.play(Sound::RocketFire);
            combat.rockets += 1;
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
    'shells: for (entity, mut shell, mut tf) in &mut shells {
        let s = &mut *shell;
        s.age += dt;
        let (fall, life) = match s.kind {
            ShellKind::Rocket => (0.0, ROCKET.1),
            ShellKind::Grenade => (GRENADE.1, GRENADE.2),
            ShellKind::Glob => (GLOB.0, 8.0),
            ShellKind::Cannon => (CANNON.1, CANNON.2),
        };
        let blast = |at: Vec3, s: &Shell| {
            let (radius, push, splat) = match s.kind {
                ShellKind::Rocket => (ROCKET.2, settings.blast_push, false),
                ShellKind::Grenade => (GRENADE.3, settings.blast_push, false),
                ShellKind::Glob => (GLOB.1, 4.0, true),
                ShellKind::Cannon => (CANNON.3, settings.blast_push, false),
            };
            Blast { at, radius, damage: s.owner.damage, push, by: s.owner.by, spares: Some(s.owner.side.firing(settings.friendly_fire)), splat }
        };
        if s.age >= life {
            blasts.0.push(blast(s.pos, s));
            commands.entity(entity).despawn();
            continue;
        }
        // (Taken along by a warp's end that went over it since the frame
        // before, lying still or not.)
        if let Some((pos, vel, _)) = crate::combat::swept(&world.warps, s.pos, s.vel) {
            (s.pos, s.vel, s.resting) = (pos, vel, false);
        }
        if s.resting {
            continue;
        }
        if fall > 0.0 {
            s.vel += crate::effects::pulled(&world.pull, s.pos, fall) * dt;
        }
        let (a, b) = (s.pos, s.pos + s.vel * dt);
        let (dir, len) = ((b - a).normalize_or(Vec3::NEG_Z), a.distance(b));
        // Leg by leg through the warps it goes into, as it's going on each.
        let (legs, going) = (world.warps.legs(a, b), s.vel);
        let mut ahead = dir;
        for (n, leg) in legs.iter().enumerate() {
            let (a, dir) = (leg.from, crate::combat::along(&leg.map, dir));
            let len = if legs.len() == 1 { len } else { leg.length() };
            (s.vel, ahead) = (crate::combat::carried(&world.warps, legs.as_slice(), n, going), dir);
            let wall = world.ray_breaking(a, leg.to + dir * 0.06, s.vel * 0.3);
            let reach = wall.map_or(len, |w| (w.t * (len + 0.06) - 0.06).max(0.0));
            // Whoever it's meant for: it goes off on them.
            if let Some((_, d)) = first_hit(&boxes, (s.owner.side.firing(settings.friendly_fire), s.owner.by), a, dir, reach) {
                blasts.0.push(blast(a + dir * d, s));
                commands.entity(entity).despawn();
                continue 'shells;
            }
            s.pos = a + dir * reach;
            let Some(w) = wall else { continue };
            let normal = if w.normal.dot(dir) > 0.0 { -w.normal } else { w.normal };
            if s.kind != ShellKind::Grenade {
                blasts.0.push(blast(s.pos + normal * 0.05, s));
                commands.entity(entity).despawn();
                continue 'shells;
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
            break;
        }
        let dir = ahead;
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

/// A blast's image through a warp it reaches: where it's felt from on the
/// far side ([`images`]), and the end it comes out of.
#[derive(Clone, Copy, Debug)]
struct Image {
    at: Vec3,
    twin: u32,
}

/// `to` brought back towards `from` by a hair (two millimetres, or as far
/// as `from`): a ray ending there doesn't meet what a warp's end at `to` is
/// flat on.
fn short_of(from: Vec3, to: Vec3) -> Vec3 {
    to + (from - to).clamp_length_max(2.0 * warp::FLUSH)
}

/// Whether there's nothing solid from `a` to `b`, and no open warp's end
/// on the way.
fn open_between(world: &mut CollisionWorld, a: Vec3, b: Vec3) -> bool {
    world.raycast_static(a, b).is_none() && world.warps.stop(a, b).is_none()
}

/// Where a blast at `at` reaching `radius` is felt from on the far sides of
/// the warps it reaches: for each open end whose rectangle is in reach (its
/// nearest point, with nothing in the way to it), the blast's image there,
/// which the far side feels as it would a blast at that point. One warp
/// deep; none with no warps about.
fn images(world: &mut CollisionWorld, at: Vec3, radius: f32) -> Vec<Image> {
    let mut out = Vec::new();
    for i in 0..world.warps.gates().len() as u32 {
        let g = world.warps.gates()[i as usize];
        if !world.warps.open(i) {
            continue;
        }
        let l = g.local(at);
        let nearest = g.out(Vec3::new(l.x.clamp(-g.half.x, g.half.x), l.y.clamp(-g.half.y, g.half.y), 0.0));
        if nearest.distance(at) < radius && open_between(world, at, short_of(at, nearest)) {
            out.push(Image { at: world.warps.map(i).point(at), twin: g.twin });
        }
    }
    out
}

/// Whether a blast at `at` reaches `p` (on the far side of `image`'s warp)
/// through it: the straight line from the image to `p` goes through the far
/// end's rectangle, and there's nothing solid (nor another warp) on it
/// between there and `p`, nor between the blast and the near end.
fn reached(world: &mut CollisionWorld, at: Vec3, image: &Image, p: Vec3) -> bool {
    let Some((gate, t)) = world.warps.meet(image.at, p) else { return false };
    if gate != image.twin {
        return false;
    }
    // (Each way from the warp's ends, so what's flat behind them isn't met:
    // from `p` back to the far end, from the blast to the near one.)
    let far = image.at.lerp(p, t);
    let near = world.warps.map(image.twin).point(far);
    open_between(world, p, short_of(p, far)) && open_between(world, at, short_of(at, near))
}

/// Whether `blast`, felt from its middle (`image` none) or from its image
/// through a warp, reaches `p`. From its middle, walls shelter, and so does
/// an open warp's end (what's straight on behind one isn't what's there).
fn reaches(world: &mut CollisionWorld, blast: &Blast, image: Option<&Image>, p: Vec3) -> bool {
    match image {
        None => open_between(world, blast.at, p),
        Some(image) => reached(world, blast.at, image, p),
    }
}

/// What `blast` does to a body from `a` to `b`, `r` thick, with its middle
/// at `pos`: how much it's hurt and how it's thrown, or nothing if it's out
/// of reach or behind a wall.
fn caught(world: &mut CollisionWorld, blast: &Blast, body: (Vec3, Vec3, f32), pos: Vec3) -> Option<(f32, Vec3)> {
    caught_from(world, blast, None, body, pos)
}

/// [`caught`], `blast` felt from its middle or (with `image`) from its
/// image through a warp, and thrown away from that.
fn caught_from(world: &mut CollisionWorld, blast: &Blast, image: Option<&Image>, (a, b, r): (Vec3, Vec3, f32), pos: Vec3) -> Option<(f32, Vec3)> {
    let at = image.map_or(blast.at, |i| i.at);
    let (nearest, _) = closest_segments(a, b, at, at);
    let f = felt((nearest.distance(at) - r).max(0.0), blast.radius);
    // Walls shelter; cubes don't (they're thrown about themselves).
    if f <= 0.0 || !(reaches(world, blast, image, pos) || reaches(world, blast, image, nearest)) {
        return None;
    }
    Some((blast.damage * f, thrown_up(at, pos, world.pull.up(pos)) * (blast.push * f)))
}

/// [`caught`], felt from the blast's middle or any of its `images`,
/// whichever's the harder (never more than once): how much it's hurt, how
/// it's thrown, and where it was felt from.
fn caught_any(world: &mut CollisionWorld, blast: &Blast, images: &[Image], body: (Vec3, Vec3, f32), pos: Vec3) -> Option<(f32, Vec3, Vec3)> {
    let mut best = caught(world, blast, body, pos).map(|(damage, push)| (damage, push, blast.at));
    for image in images {
        if let Some((damage, push)) = caught_from(world, blast, Some(image), body, pos)
            && best.is_none_or(|b| damage > b.0)
        {
            best = Some((damage, push, image.at));
        }
    }
    best
}

/// How `blast` knocks the box `obb` (a prop): at the point of it nearest
/// where it's felt from (its middle, or the harder of its `images`), which
/// way, and how much of the blast it feels there. None if it's out of reach
/// or sheltered.
fn knocked(world: &mut CollisionWorld, blast: &Blast, images: &[Image], obb: &Obb) -> Option<(Vec3, Vec3, f32)> {
    let mut best: Option<(Vec3, Vec3, f32)> = None;
    for image in std::iter::once(None).chain(images.iter().map(Some)) {
        let at = image.map_or(blast.at, |i| i.at);
        let (_, nearest) = closest_segment_box(at, at, obb);
        let f = felt(nearest.distance(at), blast.radius);
        if f > 0.0 && best.is_none_or(|b| f > b.2) && (reaches(world, blast, image, obb.pos) || reaches(world, blast, image, nearest)) {
            best = Some((nearest, thrown_dir(world, at, obb.pos), f));
        }
    }
    best
}

/// Glass in reach of a blast at `at` shatters ([`CollisionWorld::break_near`]);
/// with warps about, only what's on this side of them, and through each
/// open one in reach ([`images`]), what's in reach of the image on the far
/// side, through the far end.
fn shatter(world: &mut CollisionWorld, at: Vec3, radius: f32, push: f32, images: &[Image]) {
    if world.warps.is_empty() {
        world.break_near(at, radius, push);
        return;
    }
    if world.panes().is_empty() {
        return;
    }
    let break_near = |world: &mut CollisionWorld, at: Vec3, keep: &dyn Fn(&CollisionWorld, Vec3) -> bool| {
        let mut tris = Vec::new();
        world.query(at - Vec3::splat(radius), at + Vec3::splat(radius), &mut tris);
        let mut panes: Vec<u32> = tris.into_iter().filter_map(|t| world.pane_of(t)).collect();
        panes.sort_unstable();
        panes.dedup();
        for k in panes {
            let pane = world.panes()[k as usize];
            let near = pane.nearest(at);
            let d = near.distance(at);
            if !world.pane_broken(k) && d < radius && keep(world, near) {
                let out = (near - at).normalize_or(pane.normal);
                world.break_pane(k, near, out * push * (1.0 - d / radius).max(0.3));
            }
        }
    };
    break_near(world, at, &|world, p| world.warps.stop(at, p).is_none());
    for image in images {
        break_near(world, image.at, &|world, p| world.warps.meet(image.at, p).is_some_and(|(gate, _)| gate == image.twin));
    }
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
    (mut sfx, mut ragdolls, mut wounds): (ResMut<Sfx>, ResMut<crate::ragdoll::Ragdolls>, ResMut<crate::destruction::Wounds>),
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
        // Near a warp, it's felt on the far side too, from its image there.
        let images = if world.warps.is_empty() { Vec::new() } else { images(&mut world, blast.at, blast.radius) };
        // Glass in reach shatters.
        if !blast.splat {
            shatter(&mut world, blast.at, blast.radius, blast.push, &images);
        }
        // The player: their own blast hurts less (and throws as hard);
        // their allies' not at all.
        let own = blast.by == Who::Player;
        let spared = !own && blast.spares.is_some_and(|side| !side.harms(Side::Ally));
        if (player.mode != MoveMode::Noclip || player.hunted) && !spared {
            let half = if player.mode == MoveMode::Walk { HALF } else { 0.0 };
            let up = player.up();
            let body = (player.pos - up * half, player.pos + up * half, crate::player::RADIUS);
            if let Some((damage, push, from)) = caught_any(&mut world, &blast, &images, body, player.pos) {
                let seated = player.seat.is_some();
                let share = if own { settings.self_damage } else { 1.0 } * if seated { ARMOUR } else { 1.0 };
                combat.hurt_through(damage * share);
                if !seated {
                    // (Thrown hard while off its feet: limp.)
                    player.knocked |= !player.grounded && push.length() >= 8.0;
                    player.launch(push);
                    player.blasted(from, blast.radius, blast.push, push);
                }
            }
        }
        // Ragdolls lying about (see [`crate::ragdoll`]).
        if !blast.splat {
            ragdolls.blast(blast.at, blast.radius, blast.damage, blast.push);
            for image in &images {
                ragdolls.blast(image.at, blast.radius, blast.damage, blast.push);
            }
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
            let Some((damage, push, from)) = caught_any(&mut world, &blast, &images, (h.a, h.b, h.r), (h.a + h.b) * 0.5) else { continue };
            let b = &mut c.brain;
            b.violent();
            if b.wound(h.part, damage, blast.by) && own {
                combat.kills += 1;
            }
            if !thrown.contains(&entity) {
                thrown.push(entity);
                // (Thrown hard while off its feet: limp.)
                b.knocked |= !b.body.grounded && push.length() >= 8.0;
                b.blasted(from, blast.radius, blast.push, push);
                sfx.cry(b.species, Cry::Hurt, b.body.pos, 1.0);
            }
        }
        // (What of the world takes harm: a tree; and what it's made of.)
        if !blast.splat {
            cubes.blast_world(blast.at, blast.radius, blast.damage);
            wounds.blast(blast.at, blast.radius);
        }
        // Props: knocked where the blast is nearest them, the light ones
        // flying.
        for k in 0..cubes.count().min(world.boxes().len()) {
            let obb = world.boxes()[k];
            if let Some((nearest, way, f)) = knocked(&mut world, &blast, &images, &obb) {
                let speed = blast.push * f * (LIGHT / obb.mass.max(1.0)).sqrt().clamp(0.2, 1.6);
                cubes.kick(k as u32, nearest, way * (speed * obb.mass));
                cubes.harm(k as u32, nearest, way * speed, blast.damage * f);
            }
        }
        // The frames of warps that fall: knocked as props are, each once, by
        // whichever of its bars the blast is felt most at (one that stays
        // put isn't moved by a knock).
        let mut frames: Vec<(Entity, u32, Vec3, Vec3)> = Vec::new();
        for k in cubes.count()..world.boxes().len() {
            let Some(end) = cubes.warp(k as u32) else { continue };
            let obb = world.boxes()[k];
            let Some((nearest, way, f)) = knocked(&mut world, &blast, &images, &obb) else { continue };
            let speed = blast.push * f * (LIGHT / obb.mass.max(1.0)).sqrt().clamp(0.2, 1.6);
            let knock = (end, k as u32, nearest, way * (speed * obb.mass));
            match frames.iter_mut().find(|had| had.0 == end) {
                Some(had) if had.3.length_squared() < knock.3.length_squared() => *had = knock,
                Some(_) => {}
                None => frames.push(knock),
            }
        }
        for (_, k, at, knock) in frames {
            cubes.kick(k, at, knock);
        }
        // Vehicles (one blowing up just now isn't thrown by its own blast:
        // it hops, [`crate::vehicles`]).
        for mut ride in &mut rides {
            if ride.wrecked.is_some_and(|t| t < 0.25) {
                continue;
            }
            let v = &mut ride.v;
            // (Felt from the blast's middle, or the harder of its images.)
            let mut best: Option<(Vec3, f32, Vec3)> = None;
            for image in std::iter::once(None).chain(images.iter().map(Some)) {
                let at = image.map_or(blast.at, |i| i.at);
                let hit = v.boxes().map(|b| closest_segment_box(at, at, &b).1).min_by(|a, b| a.distance_squared(at).total_cmp(&b.distance_squared(at)));
                let Some(nearest) = hit else { continue };
                let f = felt(nearest.distance(at), blast.radius);
                if f > 0.0 && best.is_none_or(|b| f > b.1) && reaches(&mut world, &blast, image, nearest) {
                    best = Some((nearest, f, at));
                }
            }
            if let Some((nearest, f, at)) = best {
                let speed = blast.push * f * (300.0 / v.spec().mass()).sqrt().min(1.0);
                v.knock(nearest, thrown_dir(&world, at, v.pos + world.pull.up(v.pos) * 0.6) * speed);
                // (Blasts are what wreck vehicles best.)
                if !blast.splat {
                    ride.harm_at(blast.damage * f * BLAST_WEAR, at, &settings);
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
    use crate::player::{self, gee, MoveInput, RADIUS};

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
        let height = push.y * push.y / (2.0 * gee());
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

    use crate::combat::{door, quad};
    use crate::procedural::warp::{Gate, Warps};

    /// A floor, and a doorway's ends: one stood at x = 2 facing back down x,
    /// its twin far off at x = 30, z = 20, facing up z; with `tris` too.
    fn doorway(tris: Vec<[Vec3; 3]>) -> CollisionWorld {
        let mut world = floored(tris);
        world.warps = Warps::with_pairs(&[(door(Vec3::new(2.0, 1.1, 0.0), Vec3::NEG_X), door(Vec3::new(30.0, 1.1, 20.0), Vec3::Z))]);
        world
    }

    /// A floor 400 m across, and `tris`.
    fn floored(mut tris: Vec<[Vec3; 3]>) -> CollisionWorld {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        tris.extend(quad(at(-200.0, -200.0), at(-200.0, 200.0), at(200.0, 200.0), at(200.0, -200.0)));
        CollisionWorld::new(tris, 2.0)
    }

    /// Someone standing with their middle at `at`: their body, and its
    /// middle.
    fn standing(at: Vec3) -> ((Vec3, Vec3, f32), Vec3) {
        ((at - Vec3::Y * 0.5, at + Vec3::Y * 0.5, RADIUS), at)
    }

    /// A crate a metre across, its middle at `at`.
    fn crate_at(at: Vec3) -> Obb {
        Obb { pos: at, rot: Quat::IDENTITY, half: Vec3::splat(0.5), vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 20.0, form: crate::collision::Form::Cuboid }
    }

    #[test]
    fn a_blast_in_front_of_a_warp_is_felt_through_it_on_the_far_side() {
        // A metre in front of the near end: felt 1.5 m out of the far one as
        // a blast 2.5 m off would be, thrown on out of it.
        let b = blast(Vec3::new(1.0, 1.0, 0.0));
        let (body, middle) = standing(Vec3::new(30.0, 1.0, 21.5));
        let mut world = doorway(Vec::new());
        let images = images(&mut world, b.at, b.radius);
        assert!(images.len() == 1 && images[0].at.distance(Vec3::new(30.0, 1.0, 19.0)) < 1e-4, "{images:?}");
        let (damage, push, from) = caught_any(&mut world, &b, &images, body, middle).expect("felt through it");
        let far = caught(&mut floored(Vec::new()), &blast(Vec3::new(30.0, 1.0, 19.0)), body, middle).unwrap();
        assert!((damage - far.0).abs() < 1e-3 && push.distance(far.1) < 1e-3 && push.z > 5.0 && from == images[0].at, "{damage} {push}");
        // With no warps it's much too far off.
        assert!(caught(&mut floored(Vec::new()), &b, body, middle).is_none());
        // Behind the far end (where its image is), not at all.
        let (behind, at) = standing(Vec3::new(30.0, 1.0, 18.5));
        assert!(caught_any(&mut world, &b, &images, behind, at).is_none());
        // A wall on the far side shelters what's behind it.
        let wall = quad(Vec3::new(25.0, 0.0, 20.8), Vec3::new(35.0, 0.0, 20.8), Vec3::new(35.0, 4.0, 20.8), Vec3::new(25.0, 4.0, 20.8));
        let mut sheltered = doorway(wall.to_vec());
        let images = super::images(&mut sheltered, b.at, b.radius);
        assert!(images.len() == 1 && caught_any(&mut sheltered, &b, &images, body, middle).is_none());
        // So does one between the blast and the near end: no image at all.
        let wall = quad(Vec3::new(1.5, 0.0, -5.0), Vec3::new(1.5, 0.0, 5.0), Vec3::new(1.5, 4.0, 5.0), Vec3::new(1.5, 4.0, -5.0));
        assert!(super::images(&mut doorway(wall.to_vec()), b.at, b.radius).is_empty());
        // Nor through an end that's closed (the far one the way in).
        let mut closed = doorway(Vec::new());
        let gates = closed.warps.gates().to_vec();
        closed.warps = Warps::with_pairs(&[(gates[1], Gate { open: false, ..gates[0] })]);
        let images = super::images(&mut closed, b.at, b.radius);
        assert!(images.is_empty() && caught_any(&mut closed, &b, &images, body, middle).is_none());
        // On the near side, what's straight on behind the near end isn't
        // reached through it (as with no warp it would be).
        let (behind, at) = standing(Vec3::new(3.5, 1.0, 0.0));
        let images = super::images(&mut world, b.at, b.radius);
        assert!(caught_any(&mut world, &b, &images, behind, at).is_none() && caught(&mut floored(Vec::new()), &b, behind, at).is_some());
    }

    #[test]
    fn a_blast_in_front_of_a_warp_throws_a_crate_beyond_it_away_from_the_far_end() {
        let b = blast(Vec3::new(1.0, 1.0, 0.0));
        let beyond = crate_at(Vec3::new(30.3, 0.5, 21.6));
        let mut world = doorway(Vec::new());
        let images = images(&mut world, b.at, b.radius);
        let (at, way, f) = knocked(&mut world, &b, &images, &beyond).expect("knocked");
        assert!(way.z > 0.8 && way.y > 0.0 && f > 0.4 && (at.z - 21.1).abs() < 1e-3, "at {at} along {way}, {f}");
        assert!(knocked(&mut floored(Vec::new()), &b, &[], &beyond).is_none());
        // Behind a wall there: not.
        let wall = quad(Vec3::new(25.0, 0.0, 20.8), Vec3::new(35.0, 0.0, 20.8), Vec3::new(35.0, 4.0, 20.8), Vec3::new(25.0, 4.0, 20.8));
        let mut sheltered = doorway(wall.to_vec());
        let images = super::images(&mut sheltered, b.at, b.radius);
        assert!(knocked(&mut sheltered, &b, &images, &beyond).is_none());
        // Nor through a closed end.
        let mut closed = doorway(Vec::new());
        let gates = closed.warps.gates().to_vec();
        closed.warps = Warps::with_pairs(&[(gates[1], Gate { open: false, ..gates[0] })]);
        let images = super::images(&mut closed, b.at, b.radius);
        assert!(knocked(&mut closed, &b, &images, &beyond).is_none());
        // A crate by the blast, beside the near end: as with no warps.
        let near = crate_at(Vec3::new(1.0, 0.5, 2.0));
        let images = super::images(&mut world, b.at, b.radius);
        assert_eq!(format!("{:?}", knocked(&mut world, &b, &images, &near)), format!("{:?}", knocked(&mut floored(Vec::new()), &b, &[], &near)));
    }

    #[test]
    fn blasts_far_from_any_warp_are_as_with_none() {
        // A pair far off: everyone and every crate caught to the last bit as
        // with no warps at all.
        let mut none = floor();
        let mut far_walled = floor();
        far_walled.warps = Warps::with_pairs(&[(door(Vec3::new(150.0, 1.1, 0.0), Vec3::NEG_X), door(Vec3::new(-150.0, 1.1, 20.0), Vec3::Z))]);
        for k in 0..40 {
            let b = blast(Vec3::new(k as f32 * 0.3 - 2.0, 0.1 + (k % 4) as f32 * 0.4, (k % 7) as f32 * 0.5 - 1.5));
            let (body, middle) = standing(Vec3::new(4.5 + (k % 3) as f32, 0.85, 0.5));
            let images = images(&mut far_walled, b.at, b.radius);
            assert!(images.is_empty());
            let with = caught_any(&mut far_walled, &b, &images, body, middle).map(|(d, p, _)| (d.to_bits(), p.to_array().map(f32::to_bits)));
            let without = caught(&mut none, &b, body, middle).map(|(d, p)| (d.to_bits(), p.to_array().map(f32::to_bits)));
            assert_eq!(with, without, "{}", b.at);
            let obb = crate_at(Vec3::new(3.0 + (k % 5) as f32, 0.5, 1.0));
            assert_eq!(format!("{:?}", knocked(&mut far_walled, &b, &images, &obb)), format!("{:?}", knocked(&mut none, &b, &[], &obb)));
        }
    }

    #[test]
    fn a_blast_by_a_warp_breaks_the_glass_beyond_it_and_not_behind_either_end() {
        let pane = |centre: Vec3, normal: Vec3| {
            let along = normal.cross(Vec3::Y).normalize() * 0.5;
            crate::procedural::Pane { centre, along, up: Vec3::Y * 0.5, normal }
        };
        // Out of the far end, and behind it; straight on behind the near
        // end, and off to its side.
        let panes = vec![pane(Vec3::new(30.0, 1.1, 21.5), Vec3::Z), pane(Vec3::new(30.0, 1.1, 18.5), Vec3::Z), pane(Vec3::new(3.0, 1.1, 0.0), Vec3::X), pane(Vec3::new(1.0, 1.1, 2.5), Vec3::Z)];
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let mut world = CollisionWorld::with_panes(quad(at(-200.0, -200.0), at(-200.0, 200.0), at(200.0, 200.0), at(200.0, -200.0)).to_vec(), panes, 2.0);
        world.warps = doorway(Vec::new()).warps.clone();
        let b = blast(Vec3::new(1.0, 1.0, 0.0));
        let images = images(&mut world, b.at, b.radius);
        shatter(&mut world, b.at, b.radius, b.push, &images);
        assert_eq!((0..4).map(|k| world.pane_broken(k)).collect::<Vec<_>>(), [true, false, false, true]);
    }

    #[test]
    fn a_rocket_into_a_warp_flies_on_out_of_the_far_end_and_blows_up_there() {
        // Fired along x at the near end (a wall just behind it), it comes
        // out of the far one going up z, and goes off on a wall 6 m on.
        let behind = quad(Vec3::new(2.3, 0.0, -5.0), Vec3::new(2.3, 0.0, 5.0), Vec3::new(2.3, 4.0, 5.0), Vec3::new(2.3, 4.0, -5.0));
        let ahead = quad(Vec3::new(25.0, 0.0, 26.0), Vec3::new(35.0, 0.0, 26.0), Vec3::new(35.0, 4.0, 26.0), Vec3::new(25.0, 4.0, 26.0));
        let mut w = flying(doorway([behind, ahead].concat()));
        let (path, went) = flown(&mut w, ShellKind::Rocket, Vec3::new(-5.0, 1.1, 0.1), Vec3::X * ROCKET.0, 120);
        let went = went.expect("went off");
        assert!(went.distance(Vec3::new(29.9, 1.1, 25.89)) < 0.01, "went off at {went}");
        // Each step on the far side as fast, the way out of it.
        let out: Vec<Vec3> = path.iter().copied().filter(|p| p.z > 20.0).collect();
        assert!(out.len() > 5 && out.windows(2).all(|p| (p[1] - p[0]).distance(Vec3::Z * ROCKET.0 * DT) < 1e-3), "{path:?}");
        // With no warp, on the wall behind it.
        let mut w = flying(floored([behind, ahead].concat()));
        let (_, went) = flown(&mut w, ShellKind::Rocket, Vec3::new(-5.0, 1.1, 0.1), Vec3::X * ROCKET.0, 120);
        assert!(went.is_some_and(|at| (at.x - 2.19).abs() < 0.01), "{went:?}");
    }

    #[test]
    fn a_grenade_dropped_into_a_warp_on_the_floor_comes_out_of_one_on_a_wall() {
        // A warp lying on the floor, its twin flat on a wall at x = 20 facing
        // back down x: dropped in, the grenade's thrown out of the wall as
        // fast as it fell, falls to the floor there, and goes off there.
        let wall = quad(Vec3::new(20.0, 0.0, -10.0), Vec3::new(20.0, 0.0, 10.0), Vec3::new(20.0, 4.0, 10.0), Vec3::new(20.0, 4.0, -10.0));
        let mut world = floored(wall.to_vec());
        world.warps = Warps::with_pairs(&[(door(Vec3::ZERO, Vec3::Y), door(Vec3::new(20.0, 1.5, 0.0), Vec3::NEG_X))]);
        let mut w = flying(world);
        let (path, went) = flown(&mut w, ShellKind::Grenade, Vec3::new(0.1, 1.0, 0.2), Vec3::new(0.0, -3.0, 0.0), 300);
        let k = path.iter().position(|p| p.x > 10.0).expect("came out");
        let (before, after) = (path[k - 1], path[k]);
        assert!(before.y > 0.0 && before.distance(Vec3::new(0.1, 0.0, 0.2)) < 0.3 && after.x < 20.0 && after.x > 19.5 && (after.y - 1.3).abs() < 0.15, "{before} then {after}");
        // (Out of the wall going down x, as fast as it was falling.)
        let going = (path[k + 1] - path[k]) / DT;
        assert!(going.x < -5.0 && going.x > -8.5, "{going}");
        // Never into the floor under the warp; off on the far side's floor.
        assert!(path.iter().all(|p| p.y > -0.1), "{path:?}");
        assert!(went.is_some_and(|at| at.x < 19.0 && at.x > 8.0 && at.y < 0.2), "went off at {went:?}");
    }

    #[test]
    fn a_warp_come_down_over_a_grenade_lying_still_takes_it_through() {
        use bevy::ecs::system::RunSystemOnce;
        use crate::procedural::warp::Map;
        // An end lying face up that was a metre higher a frame ago, now on
        // the floor, over a grenade lying there: it went into its back, and
        // comes out of the back of its twin (stood at x = 20 facing on up
        // x), to fall from there.
        let lying = door(Vec3::ZERO, Vec3::Y);
        let dropped = Gate { carry: Map::between((Vec3::Y, lying.rot), (Vec3::ZERO, lying.rot)), ..lying };
        for (hole, through) in [(dropped, true), (lying, false)] {
            let mut world = floored(Vec::new());
            world.warps = Warps::with_pairs(&[(hole, door(Vec3::new(20.0, 1.5, 0.0), Vec3::X))]);
            let mut w = flying(world);
            let owner = Owner { by: Who::Player, side: Side::Ally, damage: 50.0 };
            let at = Vec3::new(0.1, 0.02, 0.1);
            let e = w.spawn((Shell { kind: ShellKind::Grenade, owner, pos: at, vel: Vec3::ZERO, age: 0.0, resting: true, trail: 0.0 }, Transform::default())).id();
            w.run_system_once(fly).unwrap();
            let s = w.get::<Shell>(e).unwrap();
            match through {
                true => assert!(s.pos.distance(Vec3::new(19.98, 1.4, 0.1)) < 0.01 && !s.resting, "{} {}", s.pos, s.resting),
                false => assert!(s.pos == at && s.resting),
            }
        }
    }

    #[test]
    fn shells_far_from_any_warp_fly_as_with_none() {
        // Each step to the last bit, and where it goes off.
        let far = || {
            let mut far = floor();
            far.warps = Warps::with_pairs(&[(door(Vec3::new(150.0, 1.1, 0.0), Vec3::NEG_X), door(Vec3::new(-150.0, 1.1, 20.0), Vec3::Z))]);
            far
        };
        for (kind, vel) in [(ShellKind::Rocket, Vec3::new(30.0, 1.0, 2.0)), (ShellKind::Grenade, Vec3::new(9.0, 6.0, -1.0)), (ShellKind::Glob, Vec3::new(7.0, 5.0, 0.5))] {
            let from = Vec3::new(-10.0, 1.5, 0.3);
            let plain = flown(&mut flying(floor()), kind, from, vel, 200);
            let warped = flown(&mut flying(far()), kind, from, vel, 200);
            assert!(plain.1.is_some() && format!("{plain:?}") == format!("{warped:?}"), "{kind:?}");
        }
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
