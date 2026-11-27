//! The gravity gun: for moving things about and putting them where they're
//! wanted. Right click picks up what's under the crosshair (a cube or
//! another prop, a vehicle, a creature), from a good way off, and it's
//! drawn in to hang in front of the view, following it round (through
//! nothing: walls and other things stop it, and falling too far behind
//! lets go of it); right
//! click again puts it down. Held, the wheel brings it nearer or moves it
//! further off, T with the mouse turns it about, G squares it up to the
//! view, and X (or the middle button) freezes it where it is (not a
//! creature): fixed in mid-air like part of the world, to stand on or build
//! with, until it's picked up or frozen-clicked again. Left click throws
//! what's held; with nothing held it shoves whatever is ahead. A creature
//! held does nothing for itself until it's let go of, and the heavy go
//! slowly (a car is many times a crate's weight).
//!
//! How far it reaches and how heavy a thing it moves at full speed are
//! settings, either without limit: then nothing's too far or too heavy, and
//! what's held is never torn away, however far it falls behind.
//!
//! Props going fast hurt whoever they hit ([`crush`]), whatever sent them
//! flying: this gun, a blast, a car.

use bevy::ecs::system::SystemParam;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;

use rapier3d::prelude::RigidBodyHandle;

use crate::collision::{CollisionWorld, closest_segment_box};
use crate::combat::{Combat, Weapon, WeaponSet};
use crate::props::{PhysicsSet, Prop, Props};
use crate::effects::{Burst, EffectGizmos, Effects};
use crate::enemies::{Creature, CreatureSet, Hitbox, Side, Species, Who, first_hit};
use crate::player::{AIM_HOLD, Player, PlayerSet};
use crate::sfx::{Cry, Sfx, Sound};
use crate::vehicles::Ride;
use crate::{GameState, PlayerSettings};

/// How far off it reaches, set to no limit (m).
const UNLIMITED: f32 = 5000.0;
/// How far in front of the eye something's held, beyond its own size: at
/// the nearest, and where it's drawn in to when it's picked up (at most)
/// (m). At the furthest, its reach.
const HOLD: (f32, f32) = (1.3, 3.5);
/// How quickly what's held comes to where it's held (1/s) and turns to how
/// it's held, and the fastest it's carried (m/s).
const PULL: f32 = 12.0;
const CARRY: f32 = 30.0;
/// Picked up further off than it's held (or sent nearer or further with
/// the wheel), it's brought there at this share of the fastest it can be
/// carried, so as not to fall behind and be let go.
const DRAW: f32 = 0.75;
/// How fast it throws a light cube, and shoves one (m/s).
const THROW: f32 = 26.0;
const SHOVE: f32 = 15.0;
/// What's held falling this far behind (m) is let go.
const LET_GO: f32 = 4.5;
/// Seconds between shoves.
const PERIOD: f32 = 0.5;
/// Put down, it keeps no more than this of its speed (m/s).
const GENTLE: f32 = 2.5;
/// A cube (or a vehicle) hurts what it hits going at least this fast
/// into it (m/s).
pub const CRUSH: f32 = 6.0;
/// A creature thrown (or hit, by a prop or a vehicle) at least this fast
/// (m/s) goes limp ([`crate::ragdoll`]).
pub const KNOCK_SPEED: f32 = 6.0;

pub struct GravityPlugin;

impl Plugin for GravityPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Grip>()
            .add_systems(Update, wield.after(PlayerSet).after(CreatureSet).before(PhysicsSet))
            .add_systems(Update, (crush.after(PhysicsSet), show.after(WeaponSet)));
    }
}

/// What the gun holds, or could pick up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Prop(Entity),
    Vehicle(Entity),
    Creature(Entity),
}

impl Hold {
    pub fn entity(self) -> Entity {
        match self {
            Hold::Prop(e) | Hold::Vehicle(e) | Hold::Creature(e) => e,
        }
    }
}

/// How heavy a creature is to the gun (kg): as heavy as a person for one
/// as tall, a statue (stone) much more.
pub fn weight(species: Species) -> f32 {
    let w = 80.0 * (species.size() / 1.8).powi(3);
    if species == Species::Statue { w * 4.0 } else { w }
}

/// The gravity gun's hold on things.
#[derive(Resource)]
pub struct Grip {
    held: Option<Hold>,
    /// How far in front of the eye it's held, and how it's turned, as seen
    /// by someone facing the way the holder does; and how far it's wanted
    /// (where it's being drawn to).
    distance: f32,
    want: f32,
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
    target: Option<Hold>,
}

impl Default for Grip {
    fn default() -> Self {
        Grip { held: None, distance: HOLD.1, want: HOLD.1, turn: Quat::IDENTITY, strain: 0.0, armed: [false; 3], cooldown: 0.0, turning: false, target: None }
    }
}

impl Grip {
    pub fn holding(&self) -> bool {
        self.held.is_some()
    }

    pub fn held(&self) -> Option<Entity> {
        self.held.map(Hold::entity)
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

    /// How far off something of `mass` is held after `dt`, brought from
    /// `distance` to `want` no faster than it can follow.
    pub fn draw(&self, distance: f32, want: f32, mass: f32, dt: f32) -> f32 {
        let most = CARRY * self.heft(mass) * DRAW * dt;
        distance + (want - distance).clamp(-most, most)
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
pub struct Hands<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    motion: Res<'w, AccumulatedMouseMotion>,
    scroll: Res<'w, AccumulatedMouseScroll>,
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
    mut state: ResMut<Props>,
    mut effects: ResMut<Effects>,
    mut sfx: ResMut<Sfx>,
    props: Query<&Prop>,
    mut creatures: Query<(Entity, &mut Creature)>,
    (mut rides, ragdolls): (Query<(Entity, &mut Ride)>, Res<crate::ragdoll::Ragdolls>),
) {
    let dt = time.delta_secs();
    let power = Power::of(&settings);
    let g = &mut *grip;
    g.cooldown -= dt;
    g.target = None;
    // What's held went (with the world, or was removed, or died)?
    let gone = match g.held {
        Some(Hold::Prop(e)) => props.get(e).is_err(),
        Some(Hold::Vehicle(e)) => rides.get(e).is_err(),
        Some(Hold::Creature(e)) => creatures.get(e).is_ok_and(|(_, c)| !c.brain.alive()) || creatures.get(e).is_err(),
        None => false,
    };
    if gone {
        if let Some(Hold::Creature(e)) = g.held
            && let Ok((_, mut c)) = creatures.get_mut(e)
        {
            c.brain.held = false;
        }
        g.let_go();
    }
    if !game.playing() {
        g.turning = false;
        return;
    }
    // Its body in the simulation, if it has one, and how big it is.
    let body = |hold: Hold, rides: &Query<(Entity, &mut Ride)>| -> Option<(Option<RigidBodyHandle>, f32)> {
        match hold {
            Hold::Prop(e) => props.get(e).ok().map(|p| (Some(p.body), p.shape.size())),
            Hold::Vehicle(e) => rides.get(e).ok().map(|(_, r)| (r.v.body, r.v.size())),
            // (A creature lying limp is held by its ragdoll's root, as a
            // prop is.)
            Hold::Creature(e) => creatures.get(e).ok().map(|(_, c)| (ragdolls.root_of(crate::ragdoll::Owner::Creature(e)).filter(|_| c.brain.limp), c.brain.species.size())),
        }
    };
    let in_hand = settings.weapon == Weapon::Gravity && player.seat.is_none();
    if !in_hand {
        // Put away: what it held is put down.
        match g.held {
            Some(Hold::Creature(e)) => {
                if let Ok((_, mut c)) = creatures.get_mut(e) {
                    let vel = c.brain.body.vel.clamp_length_max(GENTLE);
                    c.brain.release(vel);
                }
            }
            Some(hold) => {
                if let Some(h) = body(hold, &rides).and_then(|(b, _)| b)
                    && let Some(b) = state.physics.world.bodies.get_mut(h)
                {
                    b.set_gravity_scale(1.0, true);
                    let vel = b.linvel().clamp_length_max(GENTLE);
                    state.set_going(h, vel);
                }
            }
            None => {}
        }
        g.let_go();
        g.armed = [false; 3];
        return;
    }
    let aiming = game.aiming();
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

    if let Some(hold) = g.held {
        let Some((handle, size)) = body(hold, &rides) else { return };
        let mass = match handle {
            Some(h) => state.physics.world.bodies.get(h).map_or(0.0, |b| b.mass()),
            None => creatures.get(hold.entity()).map_or(0.0, |(_, c)| weight(c.brain.species)),
        };
        // Standing on it would be flying.
        let under = player.ground_body.filter(|_| player.grounded).and_then(|k| world.boxes().get(k as usize).copied());
        let underfoot = match hold {
            Hold::Prop(e) => player.ground_body.is_some() && player.ground_body == state.index(e),
            Hold::Vehicle(e) => under.is_some_and(|u| rides.get(e).is_ok_and(|(_, r)| r.v.boxes().any(|b| b.pos.distance(u.pos) < 0.01))),
            Hold::Creature(_) => false,
        };
        // (Facing as the holder does, in its own frame: held on the side
        // of a planet, it's turned as it would be standing on top.)
        let facing = player.frame.turned(player.yaw);
        // Nearer and further with the wheel; turned with T and the mouse;
        // squared up with G.
        let steps = match hands.scroll.unit {
            MouseScrollUnit::Line => hands.scroll.delta.y,
            MouseScrollUnit::Pixel => hands.scroll.delta.y / 40.0,
        };
        // (Further off, the wheel goes further at a time.)
        let step = 0.5 * (g.want / 10.0).max(1.0);
        g.want = (g.want + steps * step).clamp(size * 0.87 + HOLD.0, (size + power.reach * 0.6).max(size * 0.87 + HOLD.0));
        g.distance = power.draw(g.distance, g.want, mass, dt);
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
        let Some(handle) = handle else {
            // A creature: carried through the world as it would walk; turned
            // (T), it goes limp, to be held by its ragdoll from then on; it
            // can't be frozen (that puts it down).
            let Ok((_, mut c)) = creatures.get_mut(hold.entity()) else { return };
            c.brain.knocked |= g.turning;
            let pos = c.brain.body.pos;
            let behind = pos.distance(target);
            g.strain = (behind / LET_GO).min(1.0);
            let torn = power.lets_go && behind > LET_GO;
            if throw {
                c.brain.thrown(dir * (THROW * power.heft(mass)) + player.vel);
                // (Thrown hard, it goes limp.)
                c.brain.knocked |= c.brain.body.vel.length() >= KNOCK_SPEED;
                g.let_go();
                g.cooldown = PERIOD;
                combat.since_shot = 0.0;
                sfx.play(Sound::GravityPunt);
                player.aim_hold = AIM_HOLD;
            } else if grab || freeze || torn {
                let vel = c.brain.body.vel.clamp_length_max(GENTLE);
                c.brain.release(vel);
                g.let_go();
                sfx.play(Sound::GravityDrop);
            } else {
                let vel = power.carry(pos, target, player.vel, mass);
                c.brain.carry(&mut world, vel, dt);
            }
            return;
        };
        // (A limp creature isn't frozen, just put down.)
        let limp = matches!(hold, Hold::Creature(_));
        let (freeze, grab) = if limp { (false, grab || freeze) } else { (freeze, grab) };
        if freeze {
            state.physics.freeze(handle, true);
        }
        let Some(body) = state.physics.world.bodies.get_mut(handle) else { return };
        let (pos, rot) = (body.translation(), *body.rotation());
        // (A vehicle's held by its middle.)
        let pos = if matches!(hold, Hold::Vehicle(_)) { body.center_of_mass() } else { pos };
        let behind = pos.distance(target);
        g.strain = (behind / LET_GO).min(1.0);
        let torn = power.lets_go && behind > LET_GO;
        // Weightless while it's held.
        body.set_gravity_scale(if throw || freeze || grab || torn || underfoot { 1.0 } else { 0.0 }, true);
        if throw {
            state.set_going(handle, dir * (THROW * power.heft(mass)) + player.vel);
            g.let_go();
            g.cooldown = PERIOD;
            combat.since_shot = 0.0;
            sfx.play(Sound::GravityPunt);
            player.aim_hold = AIM_HOLD;
        } else if freeze {
            g.let_go();
            sfx.play(Sound::GravityFreeze);
        } else if grab || torn || underfoot {
            let vel = body.linvel().clamp_length_max(GENTLE);
            body.set_angvel(body.angvel().clamp_length_max(1.0), true);
            state.set_going(handle, vel);
            g.let_go();
            sfx.play(Sound::GravityDrop);
        } else {
            // Carried: to where it's held, turned as it's held.
            body.set_linvel(power.carry(pos, target, player.vel, mass), true);
            body.set_angvel(turn_to(rot, facing * g.turn), true);
        }
        // Let go of, a limp creature's no longer held.
        if limp && g.held.is_none() && let Ok((_, mut c)) = creatures.get_mut(hold.entity()) {
            c.brain.held = false;
        }
        return;
    }

    // Nothing held: what's the crosshair on? The nearest creature in the
    // sight, or what the sight ends on (a prop, a vehicle).
    g.turning = false;
    let wall = world.ray(eye, eye + dir * power.reach);
    let reach = wall.map_or(power.reach, |w| w.t * power.reach);
    let at = eye + dir * reach;
    let mut boxes = Vec::new();
    for (entity, c) in &creatures {
        if c.brain.alive() {
            c.brain.hitboxes(Who::Creature(entity), &mut boxes);
        }
    }
    for h in &mut boxes {
        h.r += 0.25;
    }
    let creature = first_hit(&boxes, (Side::None, Who::Player), eye, dir, reach);
    let vehicle = |k: u32| {
        let hit = world.boxes().get(k as usize)?;
        rides.iter().find(|(_, r)| r.v.boxes().any(|b| b.pos.distance(hit.pos) < 0.01)).map(|(e, _)| e)
    };
    let aimed = match creature {
        Some((Hitbox { who: Who::Creature(e), .. }, _)) => Some(Hold::Creature(e)),
        _ => wall.and_then(|w| w.body).and_then(|k| match (k as usize) < state.count() {
            true => state.entity(k).map(Hold::Prop),
            false => vehicle(k).map(Hold::Vehicle),
        }),
    };
    g.target = aimed;
    if let Some(hold) = aimed
        && let Some((handle, size)) = body(hold, &rides)
    {
        let near = creature.map_or(reach, |(_, d)| d);
        if grab {
            if let Some(handle) = handle {
                state.physics.freeze(handle, false);
            }
            let rot = handle.and_then(|h| state.physics.pose(h)).map_or(Quat::IDENTITY, |p| p.1);
            // Where it is (a vehicle by its middle), to be drawn in from.
            let pos = match handle.and_then(|h| state.physics.world.bodies.get(h)) {
                Some(b) if matches!(hold, Hold::Vehicle(_)) => b.center_of_mass(),
                Some(b) => b.translation(),
                None => creatures.get(hold.entity()).map_or(eye + dir * near, |(_, c)| c.brain.body.pos),
            };
            if let Hold::Creature(e) = hold
                && let Ok((_, mut c)) = creatures.get_mut(e)
            {
                c.brain.held = true;
            }
            g.held = Some(hold);
            g.want = near.clamp(size * 0.87 + HOLD.0, size + HOLD.1);
            g.distance = (pos - eye).dot(dir).max(size * 0.87 + HOLD.0);
            g.turn = player.frame.turned(player.yaw).inverse() * rot;
            sfx.play(Sound::GravityGrab);
            return;
        }
        if freeze && let Some(handle) = handle {
            let on = !state.physics.frozen(handle);
            state.physics.freeze(handle, on);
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
    if let Some((h, d)) = first_hit(&boxes, (Side::None, Who::Player), eye, dir, reach.min(power.reach * 0.6))
        && let Who::Creature(entity) = h.who
        && let Ok((_, mut c)) = creatures.get_mut(entity)
    {
        let b = &mut c.brain;
        if b.wound(h.part, 6.0, Who::Player) {
            combat.kills += 1;
        }
        // (Where the crosshair is on it; lifted off its feet, up as it
        // stands.)
        let up = b.body.up();
        b.struck(eye + dir * d, dir, 6.0, dir * SHOVE + up * 4.0);
        // (Sent flying, it goes limp.)
        b.knocked |= b.body.vel.length() >= KNOCK_SPEED;
        effects.burst(Burst::Zap, eye + dir * d, -dir);
        return;
    }
    let Some(wall) = wall else { return };
    effects.burst(Burst::Zap, at, -dir);
    // (With a little lift, off the ground it's on: up as it is there.)
    let up = world.pull.up(at);
    match wall.body {
        Some(k) if (k as usize) < state.count() => {
            let mass = world.boxes().get(k as usize).map_or(30.0, |b| b.mass);
            state.kick(k, at, (dir + up * 0.15) * (SHOVE * power.heft(mass) * mass));
        }
        Some(k) => {
            // A vehicle: the one whose box that is.
            if let Some(e) = vehicle(k)
                && let Ok((_, mut ride)) = rides.get_mut(e)
            {
                let mass = ride.v.spec().mass();
                ride.v.knock(at, (dir + up * 0.2) * (SHOVE * 0.6 * power.heft(mass)));
            }
        }
        None => {}
    }
}

/// How hard a cube (or a vehicle) of `mass` hurts something it closes on
/// at `closing` m/s (nothing, slower than [`CRUSH`]).
pub fn blow(closing: f32, mass: f32) -> f32 {
    if closing < CRUSH {
        return 0.0;
    }
    ((closing - 4.0) * 2.0 * (mass / 30.0).powf(0.4)).min(200.0)
}

/// Props going fast hurt whoever they hit, and are slowed by it. (Not the
/// player by the one in the gravity gun's hold, nor by one that's being
/// stood on, nor by the ball on the end of their own chain.)
#[allow(clippy::too_many_arguments)]
pub fn crush(
    time: Res<Time>,
    game: Res<GameState>,
    world: Res<CollisionWorld>,
    mut state: ResMut<Props>,
    mut player: ResMut<Player>,
    (grip, chain): (Res<Grip>, Res<crate::chain::Chain>),
    mut combat: ResMut<Combat>,
    mut effects: ResMut<Effects>,
    mut sfx: ResMut<Sfx>,
    mut creatures: Query<(Entity, &mut Creature)>,
    mut recent: Local<Vec<(Entity, Who, f32)>>,
) {
    if !game.simulating() {
        return;
    }
    let dt = time.delta_secs();
    recent.retain_mut(|r| {
        r.2 -= dt;
        r.2 > 0.0
    });
    let count = state.count().min(world.boxes().len());
    if !world.boxes()[..count].iter().any(|b| b.vel.length() >= CRUSH) {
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
    for (k, &obb) in world.boxes()[..count].iter().enumerate() {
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
                    if grip.held() == Some(cube) || player.ground_body == Some(k as u32) || chain.ball == Some(cube) {
                        continue;
                    }
                    combat.hurt(damage * 0.5);
                    // (Hit hard by it: knocked down, the ragdoll pushed as a
                    // creature's would be, where it struck; off its feet, up
                    // as it stands.)
                    player.knocked |= closing >= KNOCK_SPEED;
                    let up = player.up();
                    player.struck(on_body, towards * (closing * 0.5) + up * 2.0, Vec3::ZERO);
                }
                Who::Creature(entity) => {
                    let Ok((_, mut c)) = creatures.get_mut(entity) else { continue };
                    let b = &mut c.brain;
                    b.violent();
                    if b.wound(h.part, damage, Who::Player) {
                        combat.kills += 1;
                    }
                    let up = b.body.up();
                    b.struck(on_body, towards, damage, towards * (closing * 0.5) + up * 2.0);
                    // (Hit hard by it, and alive: knocked down.)
                    b.knocked |= closing >= KNOCK_SPEED;
                    effects.impact(on_cube, towards, towards, crate::effects::Struck::Creature(h.side), false);
                    sfx.cry(b.species, Cry::Hurt, b.body.pos, 1.0);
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
#[allow(clippy::too_many_arguments)]
pub fn show(
    mut gizmos: Gizmos<EffectGizmos>,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    grip: Res<Grip>,
    state: Res<Props>,
    props: Query<&Prop>,
    rides: Query<&Ride>,
    creatures: Query<&Creature>,
) {
    if settings.weapon != Weapon::Gravity || !game.playing() {
        return;
    }
    let glow = Color::srgba(0.55, 0.9, 1.0, 0.8);
    // Its outline, in `color`, and where its middle is.
    let mut outline = |hold: Hold, color: Color| -> Option<Vec3> {
        let mut draw = |body: &crate::collision::Obb| match body.form {
            crate::collision::Form::Ball(r) => {
                gizmos.sphere(Isometry3d::from_translation(body.pos), r * 1.01, color);
            }
            _ => gizmos.cube(Transform { translation: body.pos, rotation: body.rot, scale: body.half * 2.02 }, color),
        };
        match hold {
            Hold::Prop(e) => {
                let p = props.get(e).ok()?;
                let body = state.physics.solid(p.body, p.shape)?;
                draw(&body);
                Some(body.pos)
            }
            Hold::Vehicle(e) => {
                let v = &rides.get(e).ok()?.v;
                v.boxes().for_each(|b| draw(&b));
                Some(v.pos + v.rot * Vec3::Y * (v.spec().boxes[0].at.y))
            }
            Hold::Creature(e) => {
                let c = creatures.get(e).ok()?;
                let mut boxes = Vec::new();
                c.brain.hitboxes(Who::Creature(e), &mut boxes);
                for h in &boxes {
                    let (mid, along) = ((h.a + h.b) * 0.5, h.b - h.a);
                    let rot = Quat::from_rotation_arc(Vec3::Y, along.normalize_or(Vec3::Y));
                    gizmos.primitive_3d(&Capsule3d::new(h.r * 1.05, along.length()), Isometry3d::new(mid, rot), color);
                }
                Some(c.brain.body.pos)
            }
        }
    };
    if let Some(hold) = grip.held
        && let Some(middle) = outline(hold, glow)
    {
        // From the gun to it, in a few wavering pieces.
        let (_, dir) = player.sight();
        let from = crate::combat::muzzle(&player, Weapon::Gravity, game.models, player.fov(settings.fov), middle);
        let t = time.elapsed_secs();
        // (Wavering across it and up and down, as the holder stands.)
        let up = player.up();
        let across = dir.cross(up).normalize_or(player.frame.out(Vec3::X));
        let pieces = 8;
        let at = |k: usize| {
            let f = k as f32 / pieces as f32;
            let wave = (f * std::f32::consts::PI).sin() * 0.06 * (1.0 + 2.0 * grip.strain);
            from.lerp(middle, f) + (across * (t * 23.0 + f * 9.0).sin() + up * (t * 17.0 + f * 7.0).cos()) * wave
        };
        for k in 0..pieces {
            gizmos.line(at(k), at(k + 1), glow);
        }
    } else if let Some(hold) = grip.target {
        let body = match hold {
            Hold::Prop(e) => props.get(e).ok().map(|p| p.body),
            Hold::Vehicle(e) => rides.get(e).ok().and_then(|r| r.v.body),
            Hold::Creature(_) => None,
        };
        let frozen = body.is_some_and(|b| state.physics.frozen(b));
        outline(hold, if frozen { Color::srgba(0.6, 0.75, 1.0, 0.5) } else { Color::srgba(0.55, 0.9, 1.0, 0.3) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{Physics, Shape, Stuff};
    use rapier3d::prelude::RigidBodyHandle;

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
    fn carried(physics: &mut Physics, body: RigidBodyHandle, target: Vec3, want: Quat, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            let b = &mut physics.world.bodies[body];
            let (pos, rot, mass) = (b.translation(), *b.rotation(), b.mass());
            b.set_gravity_scale(0.0, true);
            b.set_linvel(Power::default().carry(pos, target, Vec3::ZERO, mass), true);
            b.set_angvel(turn_to(rot, want), true);
            physics.step(DT);
        }
    }

    #[test]
    fn held_crates_come_to_hand_and_stay_there() {
        let mut physics = Physics::new();
        physics.set_world(floor().triangles());
        let crate_at = |physics: &mut Physics, pos: Vec3, size: f32| physics.add(Shape::Box(Vec3::splat(size)), Stuff::Crate, pos, Quat::IDENTITY);
        let at = |physics: &Physics, b: RigidBodyHandle| physics.pose(b).map_or(Vec3::NAN, |p| p.0);
        let body = crate_at(&mut physics, Vec3::new(3.0, 0.5, -3.0), 1.0);
        // Up off the floor to where it's held, turned as asked, and it
        // stays: weightless, not sagging or wandering.
        let target = Vec3::new(0.0, 1.8, -3.0);
        let want = Quat::from_rotation_y(0.6) * Quat::from_rotation_x(0.3);
        carried(&mut physics, body, target, want, 1.5);
        let turned = physics.pose(body).map_or(10.0, |p| p.1.angle_between(want));
        assert!(at(&physics, body).distance(target) < 0.03 && turned < 0.03, "at {} turned {turned}", at(&physics, body));
        let was = at(&physics, body);
        carried(&mut physics, body, target, want, 1.0);
        assert!(at(&physics, body).distance(was) < 0.01, "drifted to {}", at(&physics, body));
        // Asked to go through the wall, it stops against it.
        carried(&mut physics, body, Vec3::new(0.0, 1.8, -9.0), want, 1.5);
        assert!(at(&physics, body).z > -6.0 + 0.4, "through the wall at {}", at(&physics, body));
        // A heavy one comes slower.
        let heavy = crate_at(&mut physics, Vec3::new(20.0, 1.5, 20.0), 3.0);
        let light = crate_at(&mut physics, Vec3::new(20.0, 0.5, 30.0), 1.0);
        carried(&mut physics, heavy, Vec3::new(40.0, 5.0, 20.0), Quat::IDENTITY, 0.5);
        let heavy = at(&physics, heavy);
        carried(&mut physics, light, Vec3::new(40.0, 5.0, 30.0), Quat::IDENTITY, 0.5);
        let light = at(&physics, light);
        assert!(heavy.x < light.x - 3.0 && heavy.x > 22.0, "heavy at {heavy}, light at {light}");
    }

    #[test]
    fn creatures_and_vehicles_are_held_too() {
        // A walker comes up off the floor to where it's held and hangs there,
        // as a crate does, doing nothing for itself; against the wall, no
        // further.
        let mut world = floor();
        let mut rng = crate::maze::Rng::new(3);
        let mut walker = crate::enemies::Brain::new(Species::Walker, Vec3::new(3.0, 0.86, -2.0), 1.0, &mut rng);
        let hold = |b: &mut crate::enemies::Brain, world: &mut CollisionWorld, target: Vec3, seconds: f32| {
            for _ in 0..(seconds / DT) as usize {
                let vel = Power::default().carry(b.body.pos, target, Vec3::ZERO, weight(b.species));
                b.carry(world, vel, DT);
            }
        };
        let target = Vec3::new(0.0, 2.5, -2.0);
        hold(&mut walker, &mut world, target, 1.5);
        assert!(walker.held && walker.body.pos.distance(target) < 0.05, "at {}", walker.body.pos);
        hold(&mut walker, &mut world, Vec3::new(0.0, 2.5, -9.0), 1.5);
        assert!(walker.body.pos.z > -6.0 + crate::player::RADIUS - 0.01, "through the wall at {}", walker.body.pos);
        walker.release(Vec3::NEG_X * 10.0);
        assert!(!walker.held && walker.body.coast && walker.body.vel.x < -9.0);
        // A car comes too, slower than a crate.
        let mut physics = Physics::new();
        physics.set_world(floor().triangles());
        let mut car = crate::vehicles::Vehicle::new(crate::vehicles::Kind::Sedan, Vec3::new(20.0, 0.0, 20.0), Quat::IDENTITY);
        car.enter(&mut physics);
        let cube = physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, Vec3::new(20.0, 0.5, 30.0), Quat::IDENTITY);
        let body = car.body.expect("in it");
        // (Its weight's worked out at the first step.)
        physics.step(DT);
        carried(&mut physics, body, Vec3::new(40.0, 5.0, 20.0), Quat::IDENTITY, 0.5);
        carried(&mut physics, cube, Vec3::new(40.0, 5.0, 30.0), Quat::IDENTITY, 0.5);
        let (car, cube) = (physics.pose(body).expect("there").0, physics.pose(cube).expect("there").0);
        assert!(car.x < cube.x - 3.0 && car.x > 21.0 && car.y > 0.5, "the car at {car}, the crate at {cube}");
    }

    #[test]
    fn crates_picked_up_far_off_are_drawn_in_not_let_go() {
        // Picked up from well beyond where they're held, a light crate and a
        // heavy (slow) stone one come to hand, never falling far enough
        // behind the hold to be let go of on the way.
        let (eye, dir, power) = (Vec3::new(0.0, 1.5, 0.0), Vec3::X, Power::default());
        for (far, stuff, seconds) in [(18.0, Stuff::Crate, 2.0), (60.0, Stuff::Crate, 4.0), (30.0, Stuff::Stone, 8.0)] {
            let mut physics = Physics::new();
            physics.set_world(floor().triangles());
            let body = physics.add(Shape::Box(Vec3::ONE), stuff, Vec3::new(far, 0.5, 0.0), Quat::IDENTITY);
            let size = Shape::Box(Vec3::ONE).size();
            // (As the gun picks it up: held where it is, wanted near.)
            let nearest = size * 0.87 + HOLD.0;
            let want = (far - 0.5).clamp(nearest, size + HOLD.1);
            let mut distance = (physics.world.bodies[body].translation() - eye).dot(dir).max(nearest);
            let mut worst = 0.0f32;
            for _ in 0..(seconds / DT) as usize {
                let b = &mut physics.world.bodies[body];
                let (pos, mass) = (b.translation(), b.mass());
                distance = power.draw(distance, want, mass, DT);
                let target = hold_point(&mut floor(), eye, dir, distance, size);
                worst = worst.max(pos.distance(target));
                b.set_gravity_scale(0.0, true);
                b.set_linvel(power.carry(pos, target, Vec3::ZERO, mass), true);
                physics.step(DT);
            }
            let at = physics.pose(body).expect("there").0;
            assert!(worst < LET_GO * 0.7, "{stuff:?} from {far} m: {worst} m behind");
            assert!(at.distance(eye + dir * want) < 0.1, "{stuff:?} from {far} m: at {at}");
        }
    }

    #[test]
    fn on_the_side_of_a_ball_what_is_held_hangs_weightless_turned_as_the_holder_faces() {
        // Standing on the side of a ball 10 m round (up along x), holding a
        // crate turned a little: it's carried to in front of the view and
        // hangs there weightless, turned as it would be held by someone
        // facing that way on level ground (by the holder's own frame, not
        // the world's axes). Let go, it falls to the ball, not down.
        use crate::procedural::pull::{Field, Frame, Mass};
        use bevy::ecs::system::RunSystemOnce;
        use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
        let r = 10.0;
        let tris = crate::physics::tests::globe(Vec3::ZERO, r, 48, false);
        let field = Field::new(vec![Mass::ball(Vec3::ZERO, r)]);
        let mut player = Player::default();
        (player.frame, player.yaw, player.pos) = (Frame::upright(Vec3::X), 0.4, Vec3::X * (r + 0.85));
        let (eye, dir) = player.sight();
        // (Picked up a little way off where it's held.)
        let mut props = Props::default();
        props.physics.set_world(&tris);
        props.physics.set_field(field.clone());
        let body = props.physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, eye + dir * 3.0 + Vec3::new(-0.6, 0.4, 0.5), Quat::from_rotation_arc(Vec3::Y, Vec3::X));
        let mut world = CollisionWorld::new(tris, 2.0);
        world.pull = field;
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(DT));
        w.insert_resource(time);
        w.init_resource::<ButtonInput<KeyCode>>();
        w.init_resource::<ButtonInput<MouseButton>>();
        w.init_resource::<AccumulatedMouseMotion>();
        w.init_resource::<AccumulatedMouseScroll>();
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Gravity, ..default() });
        w.insert_resource(player);
        w.insert_resource(Combat::default());
        w.insert_resource(world);
        w.insert_resource(props);
        w.insert_resource(Effects::default());
        w.insert_resource(Sfx::default());
        w.insert_resource(crate::ragdoll::Ragdolls::default());
        w.insert_resource(crate::chain::Chain::default());
        let e = w.spawn(Prop { body, shape: Shape::Box(Vec3::ONE), stuff: Stuff::Crate, health: 100.0 }).id();
        let turn = Quat::from_rotation_x(0.5);
        w.insert_resource(Grip { held: Some(Hold::Prop(e)), distance: 3.0, want: 3.0, turn, armed: [true; 3], ..default() });
        let pose = |w: &World| w.resource::<Props>().physics.pose(body).expect("there");
        for _ in 0..90 {
            w.run_system_once(wield).unwrap();
            w.resource_mut::<Props>().physics.step(DT);
        }
        let p = w.resource::<Player>();
        let (eye, dir) = p.sight();
        let (want, level) = (p.frame.turned(p.yaw) * turn, Quat::from_rotation_y(p.yaw) * turn);
        let (at, rot) = pose(&w);
        assert!(at.distance(eye + dir * 3.0) < 0.05, "held at {at}, not {}", eye + dir * 3.0);
        assert!(rot.angle_between(want) < 0.03 && rot.angle_between(level) > 0.5, "turned {rot}, not {want}");
        let was = at;
        for _ in 0..30 {
            w.run_system_once(wield).unwrap();
            w.resource_mut::<Props>().physics.step(DT);
        }
        assert!(pose(&w).0.distance(was) < 0.01, "sagged to {}", pose(&w).0);
        // Put away: let go of gently, its weight back.
        w.resource_mut::<PlayerSettings>().weapon = Weapon::Empty;
        w.run_system_once(wield).unwrap();
        for _ in 0..150 {
            w.resource_mut::<Props>().physics.step(DT);
        }
        let (at, _) = pose(&w);
        assert!((at.length() - (r + 0.5)).abs() < 0.05 && at.normalize().dot(was.normalize()) > 0.99, "let go, fell to {at}");
        w.run_system_once(crush).unwrap();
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
