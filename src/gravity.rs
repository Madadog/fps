//! The gravity gun: for moving cubes about and putting them where they're
//! wanted. Right click picks up the cube under the crosshair, from a good
//! way off, and it hangs in front of the view, following it round (through
//! nothing: walls and other cubes stop it, and falling too far behind lets
//! go of it); right click again puts it down. Held, the wheel brings it
//! nearer or moves it further off, T with the mouse turns it about, G
//! squares it up to the view, and X (or the middle button) freezes it where
//! it is: fixed in mid-air like part of the world, to stand on or build
//! with, until it's picked up or frozen-clicked again. Left click throws
//! what's held; with nothing held it shoves whatever is ahead: cubes,
//! creatures, vehicles.
//!
//! How far it reaches and how heavy a thing it moves at full speed are
//! settings, either without limit: then nothing's too far or too heavy, and
//! what's held is never torn away, however far it falls behind.
//!
//! Cubes going fast hurt whoever they hit ([`crush`]), whatever sent them
//! flying: this gun, a blast, a car.

use bevy::ecs::system::SystemParam;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};

use crate::collision::{CollisionWorld, closest_segment_box};
use crate::combat::{Combat, Weapon, WeaponSet};
use crate::cubes::{Cube, Cubes, PhysicsSet};
use crate::effects::{Burst, EffectGizmos, Effects};
use crate::enemies::{Creature, CreatureAssets, CreatureSet, Hitbox, Side, Who, first_hit};
use crate::physics::Body;
use crate::player::{AIM_HOLD, GRAVITY, Player, PlayerSet};
use crate::sfx::{Sfx, Sound};
use crate::vehicles::Ride;
use crate::{GameState, PlayerSettings};

/// How far off it reaches, set to no limit (m).
const UNLIMITED: f32 = 5000.0;
/// How far in front of the eye something's held, beyond its own size: at
/// the nearest, and when it's picked up (at most) (m). At the furthest, its
/// reach.
const HOLD: (f32, f32) = (1.3, 3.5);
/// How quickly what's held comes to where it's held (1/s) and turns to how
/// it's held, and the fastest it's carried (m/s).
const PULL: f32 = 12.0;
const CARRY: f32 = 30.0;
/// How fast it throws a light cube, and shoves one (m/s).
const THROW: f32 = 26.0;
const SHOVE: f32 = 15.0;
/// What's held falling this far behind (m) is let go.
const LET_GO: f32 = 4.5;
/// Seconds between shoves.
const PERIOD: f32 = 0.5;
/// Put down, it keeps no more than this of its speed (m/s).
const GENTLE: f32 = 2.5;
/// A cube hurts what it hits going at least this fast into it (m/s).
const CRUSH: f32 = 6.0;

pub struct GravityPlugin;

impl Plugin for GravityPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Grip>()
            .add_systems(Update, wield.after(PlayerSet).after(CreatureSet).before(PhysicsSet))
            .add_systems(Update, (crush.after(PhysicsSet), show.after(WeaponSet)));
    }
}

/// The gravity gun's hold on things.
#[derive(Resource)]
pub struct Grip {
    held: Option<Entity>,
    /// How far in front of the eye it's held, and how it's turned, as seen
    /// by someone facing the way the holder does.
    distance: f32,
    turn: Quat,
    /// How far what's held is from where it should be (0 to 1).
    strain: f32,
    /// Each button (throw, pick up, freeze) has been let go since it last
    /// did something (or play resumed).
    armed: [bool; 3],
    cooldown: f32,
    /// The mouse is turning what's held (T), not the view.
    pub turning: bool,
    /// What the crosshair's on that could be picked up.
    target: Option<Entity>,
}

impl Default for Grip {
    fn default() -> Self {
        Grip { held: None, distance: HOLD.1, turn: Quat::IDENTITY, strain: 0.0, armed: [false; 3], cooldown: 0.0, turning: false, target: None }
    }
}

impl Grip {
    pub fn holding(&self) -> bool {
        self.held.is_some()
    }

    pub fn held(&self) -> Option<Entity> {
        self.held
    }

    pub fn strain(&self) -> f32 {
        self.strain
    }

    fn let_go(&mut self) {
        (self.held, self.strain, self.turning) = (None, 0.0, false);
    }
}

/// What the settings let the gun do: how far it reaches (m), the heaviest
/// it moves at full speed (kg; infinite: anything), and whether what it
/// holds can be torn from it.
#[derive(Clone, Copy, Debug)]
pub struct Power {
    pub reach: f32,
    pub strength: f32,
    pub lets_go: bool,
}

impl Power {
    pub fn of(s: &PlayerSettings) -> Power {
        Power {
            reach: if s.gravity_unlimited_reach { UNLIMITED } else { s.gravity_reach },
            strength: if s.gravity_unlimited_strength { f32::INFINITY } else { s.gravity_strength },
            lets_go: !s.gravity_unlimited_strength,
        }
    }

    /// How much slower than a light one a cube of `mass` is moved.
    pub fn heft(&self, mass: f32) -> f32 {
        if self.strength.is_infinite() { 1.0 } else { (self.strength / mass.max(self.strength)).sqrt() }
    }

    /// The speed to give something of `mass` held at `pos` to bring it to
    /// `target`, which is itself moving at `follow`.
    pub fn carry(&self, pos: Vec3, target: Vec3, follow: Vec3, mass: f32) -> Vec3 {
        ((target - pos) * PULL).clamp_length_max(CARRY * self.heft(mass)) + follow
    }
}

impl Default for Power {
    fn default() -> Self {
        Power::of(&PlayerSettings::default())
    }
}

/// The spin to give something turned `rot` to turn it to `want`.
pub fn turn_to(rot: Quat, want: Quat) -> Vec3 {
    let d = want * rot.inverse();
    let d = if d.w < 0.0 { -d } else { d };
    let (axis, angle) = d.to_axis_angle();
    (axis * angle * PULL).clamp_length_max(12.0)
}

/// Where something `size` across is held: `distance` along the sight from
/// `eye`, but short of any wall in the way.
fn hold_point(world: &mut CollisionWorld, eye: Vec3, dir: Vec3, distance: f32, size: f32) -> Vec3 {
    let reach = distance + size * 0.5;
    let room = world.raycast_static(eye, eye + dir * reach).map_or(distance, |(t, _)| (t * reach - size * 0.5).max(size * 0.5));
    eye + dir * room.min(distance)
}

/// The mouse, the wheel and the keys.
#[derive(SystemParam)]
pub struct Hands<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    motion: Res<'w, AccumulatedMouseMotion>,
    scroll: Res<'w, AccumulatedMouseScroll>,
    cursor: Single<'w, 's, &'static CursorOptions>,
}

/// The gravity gun in hand, each frame before the cubes take their step.
#[allow(clippy::too_many_arguments)]
pub fn wield(
    time: Res<Time>,
    hands: Hands,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    mut grip: ResMut<Grip>,
    mut combat: ResMut<Combat>,
    mut world: ResMut<CollisionWorld>,
    mut state: ResMut<Cubes>,
    mut effects: ResMut<Effects>,
    mut sfx: ResMut<Sfx>,
    mut cubes: Query<&mut Cube>,
    mut creatures: Query<(Entity, &mut Creature)>,
    mut rides: Query<&mut Ride>,
) {
    let dt = time.delta_secs();
    let power = Power::of(&settings);
    let g = &mut *grip;
    g.cooldown -= dt;
    g.target = None;
    // What's held went (with the world, or was removed)?
    if g.held.is_some_and(|e| cubes.get(e).is_err()) {
        g.let_go();
    }
    if !game.playing() {
        g.turning = false;
        return;
    }
    let in_hand = settings.weapon == Weapon::Gravity && player.seat.is_none();
    if !in_hand {
        // Put away: what it held is put down.
        if let Some(mut cube) = g.held.and_then(|e| cubes.get_mut(e).ok()) {
            cube.0.vel = cube.0.vel.clamp_length_max(GENTLE);
        }
        g.let_go();
        g.armed = [false; 3];
        return;
    }
    let aiming = game.aiming() && hands.cursor.grab_mode != CursorGrabMode::None;
    let down = [
        hands.mouse.pressed(MouseButton::Left),
        hands.mouse.pressed(MouseButton::Right),
        hands.mouse.pressed(MouseButton::Middle) || hands.keys.pressed(KeyCode::KeyX),
    ];
    let mut clicked = [false; 3];
    for k in 0..3 {
        if !aiming {
            g.armed[k] = false;
        } else if !down[k] {
            g.armed[k] = true;
        } else if g.armed[k] {
            (clicked[k], g.armed[k]) = (true, false);
        }
    }
    let [throw, grab, freeze] = clicked;
    let (eye, dir) = player.sight();

    if let Some(entity) = g.held {
        let Ok(mut cube) = cubes.get_mut(entity) else { return };
        let body = &mut cube.0;
        let size = body.half.max_element() * 2.0;
        let facing = Quat::from_rotation_y(player.yaw);
        // Nearer and further with the wheel; turned with T and the mouse;
        // squared up with G.
        let steps = match hands.scroll.unit {
            MouseScrollUnit::Line => hands.scroll.delta.y,
            MouseScrollUnit::Pixel => hands.scroll.delta.y / 40.0,
        };
        // (Further off, the wheel goes further at a time.)
        let step = 0.5 * (g.distance / 10.0).max(1.0);
        g.distance = (g.distance + steps * step).clamp(size * 0.87 + HOLD.0, (size + power.reach * 0.6).max(size * 0.87 + HOLD.0));
        g.turning = aiming && hands.keys.pressed(KeyCode::KeyT);
        if g.turning {
            let s = settings.sensitivity * 0.004;
            let by = Quat::from_rotation_y(hands.motion.delta.x * s) * Quat::from_rotation_x(hands.motion.delta.y * s);
            g.turn = (by * g.turn).normalize();
        }
        if hands.keys.just_pressed(KeyCode::KeyG) {
            g.turn = Quat::IDENTITY;
        }
        let target = hold_point(&mut world, eye, dir, g.distance, size);
        let behind = body.pos.distance(target);
        g.strain = (behind / LET_GO).min(1.0);
        let torn = power.lets_go && behind > LET_GO;
        // Standing on it would be flying.
        let underfoot = player.ground_body.is_some() && player.ground_body == state.index(entity);
        if throw {
            body.wake();
            body.vel = dir * (THROW * power.heft(body.mass())) + player.vel;
            g.let_go();
            g.cooldown = PERIOD;
            combat.since_shot = 0.0;
            sfx.play(Sound::GravityPunt);
            player.aim_hold = AIM_HOLD;
        } else if freeze {
            body.freeze(true);
            g.let_go();
            sfx.play(Sound::GravityFreeze);
        } else if grab || torn || underfoot {
            body.vel = body.vel.clamp_length_max(GENTLE);
            body.spin = body.spin.clamp_length_max(1.0);
            g.let_go();
            sfx.play(Sound::GravityDrop);
        } else {
            // Carried: to where it's held, turned as it's held, weightless.
            body.wake();
            body.vel = power.carry(body.pos, target, player.vel, body.mass());
            body.spin = turn_to(body.rot, facing * g.turn);
            body.push(body.pos, Vec3::Y * (GRAVITY * body.mass()));
        }
        return;
    }

    // Nothing held: what's the crosshair on?
    g.turning = false;
    let wall = world.ray(eye, eye + dir * power.reach);
    let reach = wall.map_or(power.reach, |w| w.t * power.reach);
    let cube = wall.and_then(|w| w.body).and_then(|k| state.entity(k).map(|e| (k, e)));
    g.target = cube.map(|(_, e)| e);
    if let Some((_, entity)) = cube
        && let Ok(mut cube) = cubes.get_mut(entity)
    {
        let body = &mut cube.0;
        if grab {
            let size = body.half.max_element() * 2.0;
            body.freeze(false);
            body.wake();
            g.held = Some(entity);
            g.distance = reach.clamp(size * 0.87 + HOLD.0, size + HOLD.1);
            g.turn = Quat::from_rotation_y(-player.yaw) * body.rot;
            sfx.play(Sound::GravityGrab);
            return;
        }
        if freeze {
            let on = !body.frozen;
            body.freeze(on);
            if !on {
                body.wake();
            }
            sfx.play(Sound::GravityFreeze);
            return;
        }
    }
    if !(throw && g.cooldown <= 0.0) {
        return;
    }
    // A shove for whatever's ahead: the nearest creature, or the cube or
    // vehicle the sight ends on.
    g.cooldown = PERIOD;
    combat.since_shot = 0.0;
    player.aim_hold = AIM_HOLD;
    sfx.play(Sound::GravityPunt);
    let mut boxes = Vec::new();
    for (entity, c) in &creatures {
        if c.brain.alive() {
            c.brain.hitboxes(Who::Creature(entity), &mut boxes);
        }
    }
    for h in &mut boxes {
        h.r += 0.25;
    }
    if let Some((h, d)) = first_hit(&boxes, (Side::None, Who::Player), eye, dir, reach.min(power.reach * 0.6))
        && let Who::Creature(entity) = h.who
        && let Ok((_, mut c)) = creatures.get_mut(entity)
    {
        let b = &mut c.brain;
        if b.wound(h.part, 6.0, Who::Player) {
            combat.kills += 1;
        }
        b.body.launch(dir * SHOVE + Vec3::Y * 4.0);
        effects.burst(Burst::Zap, eye + dir * d, -dir);
        return;
    }
    let Some(wall) = wall else { return };
    let at = eye + dir * reach;
    effects.burst(Burst::Zap, at, -dir);
    match wall.body {
        Some(k) if (k as usize) < state.count() => {
            let mass = world.boxes.get(k as usize).map_or(30.0, |b| b.mass);
            state.kick(k, at, (dir + Vec3::Y * 0.15) * (SHOVE * power.heft(mass) * mass));
        }
        Some(_) => {
            // A vehicle: the one whose box that is.
            for mut ride in &mut rides {
                let touches = ride.v.boxes().any(|b| {
                    let (p, q) = closest_segment_box(at, at, &b);
                    p.distance(q) < 0.1
                });
                if touches {
                    let mass = ride.v.spec().mass();
                    ride.v.knock(at, (dir + Vec3::Y * 0.2) * (SHOVE * 0.6 * power.heft(mass)));
                    break;
                }
            }
        }
        None => {}
    }
}

/// How hard a cube of `mass` hurts something it closes on at `closing` m/s
/// (nothing, slower than [`CRUSH`]).
pub fn blow(closing: f32, mass: f32) -> f32 {
    if closing < CRUSH {
        return 0.0;
    }
    ((closing - 4.0) * 2.0 * (mass / 30.0).powf(0.4)).min(200.0)
}

/// Cubes going fast hurt whoever they hit, and are slowed by it. (Not the
/// one in the gravity gun's hold, nor one that's being stood on.)
#[allow(clippy::too_many_arguments)]
pub fn crush(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    world: Res<CollisionWorld>,
    mut state: ResMut<Cubes>,
    player: Res<Player>,
    grip: Res<Grip>,
    mut combat: ResMut<Combat>,
    mut effects: ResMut<Effects>,
    mut sfx: ResMut<Sfx>,
    creature_assets: Option<Res<CreatureAssets>>,
    mut creatures: Query<(Entity, &mut Creature)>,
    mut recent: Local<Vec<(Entity, Who, f32)>>,
) {
    if !game.playing() {
        return;
    }
    let dt = time.delta_secs();
    recent.retain_mut(|r| {
        r.2 -= dt;
        r.2 > 0.0
    });
    let count = state.count().min(world.boxes.len());
    if !world.boxes[..count].iter().any(|b| b.vel.length() >= CRUSH) {
        return;
    }
    let mut boxes = Vec::new();
    if player.seat.is_none() {
        boxes.push((Hitbox::player(&player), player.vel));
    }
    for (entity, c) in &creatures {
        if c.brain.alive() {
            let from = boxes.len();
            let mut own = Vec::new();
            c.brain.hitboxes(Who::Creature(entity), &mut own);
            boxes.extend(own.into_iter().map(|h| (h, c.brain.body.vel)));
            debug_assert!(boxes.len() >= from);
        }
    }
    for k in 0..count {
        let obb = world.boxes[k];
        let Some(cube) = state.entity(k as u32).filter(|_| obb.vel.length() >= CRUSH) else { continue };
        for (h, vel) in &boxes {
            let (on_body, on_cube) = closest_segment_box(h.a, h.b, &obb);
            if on_body.distance(on_cube) > h.r + 0.1 || recent.iter().any(|r| r.0 == cube && r.1 == h.who) {
                continue;
            }
            let towards = ((h.a + h.b) * 0.5 - obb.pos).normalize_or(Vec3::Y);
            let closing = (obb.point_velocity(on_cube) - *vel).dot(towards);
            let damage = blow(closing, obb.mass);
            if damage <= 0.0 {
                continue;
            }
            match h.who {
                Who::Player => {
                    if grip.held() == Some(cube) || player.ground_body == Some(k as u32) {
                        continue;
                    }
                    combat.hurt(damage * 0.5);
                }
                Who::Creature(entity) => {
                    let Ok((_, mut c)) = creatures.get_mut(entity) else { continue };
                    let b = &mut c.brain;
                    if b.wound(h.part, damage, Who::Player) {
                        combat.kills += 1;
                    }
                    b.body.launch(towards * (closing * 0.5) + Vec3::Y * 2.0);
                    effects.impact(on_cube, towards, towards, crate::effects::Struck::Creature(h.side), false);
                    if let Some(assets) = &creature_assets {
                        commands.spawn(assets.hurt_sound(b.species, b.body.pos));
                    }
                }
            }
            recent.push((cube, h.who, 0.5));
            sfx.cue(Sound::Thud, Some(on_cube), (closing / 15.0).clamp(0.4, 1.3), 1.0);
            state.kick(k as u32, on_cube, -towards * (closing * 0.6 * obb.mass.min(80.0)));
        }
    }
}

/// What the gravity gun shows: a wavering beam to what it holds, and an
/// outline round what it could pick up.
pub fn show(
    mut gizmos: Gizmos<EffectGizmos>,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    grip: Res<Grip>,
    cubes: Query<&Cube>,
) {
    if settings.weapon != Weapon::Gravity || !game.playing() {
        return;
    }
    let glow = Color::srgba(0.55, 0.9, 1.0, 0.8);
    let outline = |gizmos: &mut Gizmos<EffectGizmos>, body: &Body, color: Color| {
        let tf = Transform { translation: body.pos, rotation: body.rot, scale: body.half * 2.02 };
        gizmos.cube(tf, color);
    };
    if let Some(body) = grip.held.and_then(|e| cubes.get(e).ok()).map(|c| &c.0) {
        outline(&mut gizmos, body, glow);
        // From the gun to it, in a few wavering pieces.
        let (eye, dir) = player.sight();
        let from = crate::combat::muzzle(&player, Weapon::Gravity, game.models, settings.fov, body.pos);
        let t = time.elapsed_secs();
        let across = dir.cross(Vec3::Y).normalize_or(Vec3::X);
        let pieces = 8;
        let at = |k: usize| {
            let f = k as f32 / pieces as f32;
            let wave = (f * std::f32::consts::PI).sin() * 0.06 * (1.0 + 2.0 * grip.strain);
            from.lerp(body.pos, f) + (across * (t * 23.0 + f * 9.0).sin() + Vec3::Y * (t * 17.0 + f * 7.0).cos()) * wave
        };
        for k in 0..pieces {
            gizmos.line(at(k), at(k + 1), glow);
        }
        let _ = eye;
    } else if let Some(body) = grip.target.and_then(|e| cubes.get(e).ok()).map(|c| &c.0) {
        let color = if body.frozen { Color::srgba(0.6, 0.75, 1.0, 0.5) } else { Color::srgba(0.55, 0.9, 1.0, 0.3) };
        outline(&mut gizmos, body, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::Solver;

    const DT: f32 = 1.0 / 60.0;

    fn floor() -> CollisionWorld {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-100.0, -100.0), at(100.0, -100.0), at(100.0, 100.0), at(-100.0, 100.0));
        // A wall across z = -6, 4 m high.
        let w = |x: f32, y: f32| Vec3::new(x, y, -6.0);
        let (e, f, g, h) = (w(-50.0, 0.0), w(50.0, 0.0), w(50.0, 4.0), w(-50.0, 4.0));
        CollisionWorld::new(vec![[a, c, b], [a, d, c], [e, f, g], [e, g, h]], 2.0)
    }

    /// Carry `body` towards `target` for `seconds`, as the gun does.
    fn carried(world: &mut CollisionWorld, body: &mut Body, target: Vec3, want: Quat, seconds: f32) {
        let mut solver = Solver::default();
        for _ in 0..(seconds / DT) as usize {
            body.wake();
            body.vel = Power::default().carry(body.pos, target, Vec3::ZERO, body.mass());
            body.spin = turn_to(body.rot, want);
            body.push(body.pos, Vec3::Y * (GRAVITY * body.mass()));
            solver.step(std::slice::from_mut(body), world, &[], DT);
        }
    }

    #[test]
    fn held_cubes_come_to_hand_and_stay_there() {
        let mut world = floor();
        let mut body = Body::new(Vec3::new(3.0, 0.5, -3.0), Quat::IDENTITY, Vec3::splat(1.0), 30.0);
        // Up off the floor to where it's held, turned as asked, and it
        // stays: weightless, not sagging or wandering.
        let target = Vec3::new(0.0, 1.8, -3.0);
        let want = Quat::from_rotation_y(0.6) * Quat::from_rotation_x(0.3);
        carried(&mut world, &mut body, target, want, 1.5);
        assert!(body.pos.distance(target) < 0.02 && body.rot.angle_between(want) < 0.02, "at {} turned {}", body.pos, body.rot.angle_between(want));
        let at = body.pos;
        carried(&mut world, &mut body, target, want, 1.0);
        assert!(body.pos.distance(at) < 0.01 && body.vel.length() < 0.05, "drifted to {}", body.pos);
        // Asked to go through the wall, it stops against it.
        carried(&mut world, &mut body, Vec3::new(0.0, 1.8, -9.0), want, 1.5);
        assert!(body.pos.z > -6.0 + 0.4, "through the wall at {}", body.pos);
        // A heavy one comes slower.
        let mut heavy = Body::new(Vec3::new(20.0, 1.5, 20.0), Quat::IDENTITY, Vec3::splat(3.0), 30.0);
        let mut light = Body::new(Vec3::new(20.0, 0.5, 30.0), Quat::IDENTITY, Vec3::splat(1.0), 30.0);
        carried(&mut world, &mut heavy, Vec3::new(40.0, 5.0, 20.0), Quat::IDENTITY, 0.5);
        carried(&mut world, &mut light, Vec3::new(40.0, 5.0, 30.0), Quat::IDENTITY, 0.5);
        assert!(heavy.pos.x < light.pos.x - 3.0 && heavy.pos.x > 22.0, "heavy at {}, light at {}", heavy.pos, light.pos);
    }

    #[test]
    fn held_things_stop_short_of_walls() {
        let mut world = floor();
        let eye = Vec3::new(0.0, 1.5, 0.0);
        // In the open: as far as asked; at the wall: this side of it.
        assert!(hold_point(&mut world, eye, Vec3::X, 5.0, 1.0).distance(Vec3::new(5.0, 1.5, 0.0)) < 1e-4);
        let at = hold_point(&mut world, eye, Vec3::NEG_Z, 9.0, 1.0);
        assert!((at.z + 5.5).abs() < 1e-3, "{at}");
        // Right up against it: no nearer than its own size.
        let at = hold_point(&mut world, Vec3::new(0.0, 1.5, -5.8), Vec3::NEG_Z, 3.0, 1.0);
        assert!((at.z + 6.3).abs() < 1e-3, "{at}");
    }

    #[test]
    fn fast_cubes_hurt_and_slow_ones_dont() {
        assert_eq!(blow(3.0, 30.0), 0.0);
        assert_eq!(blow(CRUSH - 0.01, 3000.0), 0.0);
        // A crate thrown by the gun: a good knock. Heavier, harder; never
        // beyond all measure.
        let thrown = blow(THROW, 30.0);
        assert!((35.0..60.0).contains(&thrown), "{thrown}");
        assert!(blow(12.0, 240.0) > blow(12.0, 30.0) * 2.0 && blow(50.0, 5000.0) <= 200.0);
        // Light ones go at full speed; heavy ones less.
        let power = Power::default();
        assert_eq!(power.heft(30.0), 1.0);
        assert!((power.heft(600.0) - 0.5).abs() < 1e-6);
        // Without limit: anything at full speed.
        let settings = PlayerSettings { gravity_unlimited_strength: true, ..default() };
        assert_eq!(Power::of(&settings).heft(1e6), 1.0);
        assert!(!Power::of(&settings).lets_go && power.lets_go);
    }
}
