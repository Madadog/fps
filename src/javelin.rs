//! The javelin. Left click throws it: it flies in an arc (how fast it's
//! thrown and how hard it falls are settings), runs through the enemies in
//! its way and sticks in whatever it lands on, cubes included (knocking them
//! about); the next one comes to hand after the reload. Holding right click
//! rides one along that same arc instead ([`crate::player`] does the riding),
//! from the speed it's thrown at, speeding up or slowing down as set; its tip
//! runs through the enemies on the way, and let go of, it flies on.
//! Creatures carrying javelins throw them too ([`launch`]); a javelin only
//! hurts those not on its thrower's side (enemies' hurt the player).
//!
//! The arc is worked out ahead ([`Flight`]): points a frame apart until it
//! hits something. Rides follow one, the aim guide draws one, and thrown
//! javelins keep to the same arc ([`Throw`]). In a level world that's the
//! arc of something falling straight down at the throw's gravity; on a
//! world of planetoids it falls towards whatever's nearest, as hard (less
//! between surfaces), worked out step by step: thrown far on a little one,
//! it comes down further round it, or goes on round to the far side.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::combat::{self, Combat, Weapon, WeaponSet};
use crate::props::{self, Props};
use crate::effects::{EffectGizmos, Effects, Struck};
use crate::enemies::{Creature, Hitbox, Side, Who};
use crate::models::JavelinLook;
use crate::player::{AIM_HOLD, Player, Sling};
use crate::procedural::pull::Field;
use crate::procedural::warp::{self, Map};
use crate::sfx::{Cry, Sfx, Sound};
use crate::{CurrentWorld, GameState, MazeEntity, PlayerSettings};

/// From the hand (and the model's origin) to the tip, which is what keeps
/// to the arc (m).
pub const LEAD: f32 = 1.2;
/// The arc's points are this far apart in time (s).
const STEP: f32 = 1.0 / 60.0;
/// The longest arc worked out ahead, and the longest a thrown javelin flies (s).
const MAX_FLIGHT: f32 = 6.0;
const MAX_THROWN: f32 = 12.0;
/// How deep the tip goes into what it sticks in (m).
const SINK: f32 = 0.12;
/// Javelins left sticking out of things; more and the oldest go.
const STUCK_LIMIT: usize = 24;
/// How hard a javelin knocks a cube, per m/s (newton seconds).
const KNOCK: f32 = 1.2;
/// How hard it shoves an enemy it runs through (m/s).
const SHOVE: f32 = 4.0;
/// Thrown, it's drawn out of the hand onto its arc over this long (s).
const DRAW: f32 = 0.18;
/// The aim guide starts this far along the arc (m), clear of the crosshair.
const GUIDE_FROM: f32 = 1.5;

/// A throw: from `origin` at `vel`, falling at `gravity` (m/s²).
#[derive(Clone, Copy, Debug)]
pub struct Throw {
    pub origin: Vec3,
    pub vel: Vec3,
    pub gravity: f32,
}

impl Throw {
    /// Where the tip is `t` seconds in, in a level world.
    pub fn pos(&self, t: f32) -> Vec3 {
        self.origin + self.vel * t - Vec3::Y * (0.5 * self.gravity * t * t)
    }

    /// How fast it's going `t` seconds in, in a level world.
    pub fn velocity(&self, t: f32) -> Vec3 {
        self.vel - Vec3::Y * (self.gravity * t)
    }

    /// How it's sped up at `p` in `field` (m/s²): towards whatever's
    /// nearest, as hard as `gravity` where the ground pulls all it can.
    pub fn pull(&self, field: &Field, p: Vec3) -> Vec3 {
        crate::effects::pulled(field, p, self.gravity)
    }

    /// Where it is and how fast it's going `dt` on from `pos` at `vel`, `t`
    /// seconds in: in a level world the arc itself ([`Throw::pos`],
    /// [`Throw::velocity`]), whatever `pos` and `vel` are; else a step
    /// through `field` (as the arc, where it pulls the same way all along).
    pub fn step(&self, field: &Field, t: f32, (pos, vel): (Vec3, Vec3), dt: f32) -> (Vec3, Vec3) {
        if field.level() {
            return (self.pos(t + dt), self.velocity(t + dt));
        }
        let a = self.pull(field, pos);
        let to = pos + vel * dt + a * (0.5 * dt * dt);
        (to, vel + (a + self.pull(field, to)) * (0.5 * dt))
    }
}

/// A javelin's arc, worked out ahead until it hits something, falls off the
/// world or [`MAX_FLIGHT`] runs out.
pub struct Flight {
    pub throw: Throw,
    /// Points along it a [`STEP`] apart (but the last), when each is
    /// reached, how far along the arc each is and how fast it's going there.
    pub points: Vec<Vec3>,
    times: Vec<f32>,
    along: Vec<f32>,
    vels: Vec<Vec3>,
    /// Worked out in a level world: the arc is [`Throw::pos`]'s.
    level: bool,
    /// What it runs into at its last point: the surface's normal (facing
    /// back along the arc) and which cube, if one.
    pub hit: Option<(Vec3, Option<u32>)>,
    /// It ends short of a warp it would go into, a step before it: how it
    /// goes on from the warp's far end, as a throw from there.
    pub onward: Option<Throw>,
}

impl Flight {
    /// The arc of `throw` through `world` (pulled as its field pulls), up
    /// to the first thing in its way (or `floor`, below which it has fallen
    /// off the world), or the step before it would go into a warp (see
    /// [`Flight::onward`]).
    pub fn new(world: &mut CollisionWorld, throw: Throw, floor: f32) -> Flight {
        let o = throw.origin;
        let level = world.pull.level();
        let mut f = Flight { throw, points: vec![o], times: vec![0.0], along: vec![0.0], vels: vec![throw.vel], level, hit: None, onward: None };
        let mut now = (o, throw.vel);
        for k in 0..(MAX_FLIGHT / STEP) as u32 {
            let (t0, t1) = (k as f32 * STEP, (k + 1) as f32 * STEP);
            let next = if level { (throw.pos(t1), throw.velocity(t1)) } else { throw.step(&world.pull, t0, now, STEP) };
            let (a, b) = (if level { throw.pos(t0) } else { now.0 }, next.0);
            // (Through glass, which it'll break.)
            if let Some(hit) = world.ray_past_glass(a, b) {
                f.push(a.lerp(b, hit.t), t0 + STEP * hit.t, now.1.lerp(next.1, hit.t));
                f.hit = Some((facing(hit.normal, b - a), hit.body));
                break;
            }
            // Into a warp (there's nothing in the way before it): what's
            // beyond it isn't on this arc. A ride's let go of short of it,
            // and both fly on through.
            if let Some(p) = world.warps.pass(a, b) {
                let vel = if level { throw.velocity(t0 + STEP * p.t) } else { now.1.lerp(next.1, p.t) };
                f.onward = Some(Throw { origin: p.landed(p.at), vel: p.vel(vel), gravity: throw.gravity });
                break;
            }
            f.push(b, t1, next.1);
            now = next;
            if b.y < floor {
                break;
            }
        }
        f
    }

    fn push(&mut self, p: Vec3, t: f32, vel: Vec3) {
        let (last, so_far) = (self.points[self.points.len() - 1], self.along[self.along.len() - 1]);
        self.along.push(so_far + last.distance(p));
        self.points.push(p);
        self.times.push(t);
        self.vels.push(vel);
    }

    /// How long the arc is (m).
    pub fn length(&self) -> f32 {
        self.along[self.along.len() - 1]
    }

    /// Which piece of the arc `s` metres along it is in, and how far into
    /// that piece (0..1).
    fn piece(&self, s: f32) -> (usize, f32) {
        let n = self.points.len();
        if n < 2 {
            return (0, 0.0);
        }
        let i = self.along.partition_point(|a| *a <= s).clamp(1, n - 1) - 1;
        let span = self.along[i + 1] - self.along[i];
        (i, if span > 1e-6 { ((s - self.along[i]) / span).clamp(0.0, 1.0) } else { 1.0 })
    }

    /// The point `s` metres along the arc (its ends, beyond them).
    pub fn at(&self, s: f32) -> Vec3 {
        let (i, f) = self.piece(s);
        self.points.get(i + 1).map_or(self.points[i], |b| self.points[i].lerp(*b, f))
    }

    /// How far into the flight it is `s` metres along (s).
    pub fn time_at(&self, s: f32) -> f32 {
        let (i, f) = self.piece(s);
        self.times.get(i + 1).map_or(self.times[i], |b| self.times[i] + (b - self.times[i]) * f)
    }

    /// How fast it's going `s` metres along (m/s).
    pub fn velocity_at(&self, s: f32) -> Vec3 {
        if self.level {
            return self.throw.velocity(self.time_at(s));
        }
        let (i, f) = self.piece(s);
        self.vels.get(i + 1).map_or(self.vels[i], |b| self.vels[i].lerp(*b, f))
    }

    /// Which way it goes `s` metres along.
    pub fn direction(&self, s: f32) -> Vec3 {
        self.velocity_at(s).normalize_or(Vec3::NEG_Z)
    }

    /// Where something flying on along it from `s` metres along starts, and
    /// how fast it's going, for [`Throw::step`] to take on from there (in a
    /// level world, where the arc itself has it that far into the flight).
    fn going_on(&self, s: f32) -> (Vec3, Vec3) {
        match self.level {
            true => {
                let t = self.time_at(s);
                (self.throw.pos(t), self.throw.velocity(t))
            }
            false => (self.at(s), self.velocity_at(s)),
        }
    }
}

/// `normal` turned back against `dir`: the side that was hit (a 2D maze's
/// floor is two-faced).
fn facing(normal: Vec3, dir: Vec3) -> Vec3 {
    if normal.dot(dir) > 0.0 { -normal } else { normal }
}

/// The javelin in hand.
#[derive(Resource)]
pub struct Quiver {
    /// Time until the next one comes to hand (none: it's there).
    pub reload: f32,
    /// Since one last left the hand (thrown or let go), and since the next
    /// one came, for the animations.
    pub since_throw: f32,
    pub since_ready: f32,
    /// Riding one: for how long.
    pub ride: Option<f32>,
    /// On this ride: how far along enemies have been looked for, and the
    /// ones run through (and which segment, of a centipede).
    checked: f32,
    struck: Vec<(Who, usize)>,
    /// Each button (throw, ride) has been let go since play resumed or the
    /// javelin came out, so the click that closes the menu doesn't throw.
    armed: [bool; 2],
}

impl Default for Quiver {
    fn default() -> Self {
        let struck = Vec::new();
        Quiver { reload: 0.0, since_throw: 10.0, since_ready: 10.0, ride: None, checked: 0.0, struck, armed: [false; 2] }
    }
}

impl Quiver {
    pub fn in_hand(&self) -> bool {
        self.reload <= 0.0 && self.ride.is_none()
    }

    /// One has left the hand: the next is on its way.
    fn gone(&mut self, reload: f32) {
        self.ride = None;
        self.reload = reload.max(1e-3);
        self.since_throw = 0.0;
    }
}

/// Whose a javelin is: who threw it, for which side, and how much it hurts.
#[derive(Clone, Copy, Debug)]
pub struct Owner {
    pub by: Who,
    pub side: Side,
    pub damage: f32,
}

/// A javelin in flight, keeping to its arc.
#[derive(Component)]
pub struct Thrown {
    throw: Throw,
    owner: Owner,
    /// How far into the flight (s), where its tip is and how fast it's
    /// going ([`Throw::step`]).
    t: f32,
    pos: Vec3,
    vel: Vec3,
    /// Those it has run through (and which segment, of a centipede).
    struck: Vec<(Who, usize)>,
    /// Where the hand was from the start of the arc: the javelin is drawn
    /// out of it onto the arc over [`DRAW`].
    hand: Vec3,
    age: f32,
    /// Thrown from the eye, it stays unseen until it's this far out (m), clear
    /// of the camera (which it would otherwise fill as it goes past).
    unseen: f32,
}

impl Thrown {
    /// Gone through a warp (or taken along by one that went over it) `t`
    /// seconds into its flight, by `map`, coming out at `pos` going at
    /// `vel`: from there on its arc is that of a javelin thrown from there
    /// so then, falling as the world pulls there; what it carries goes with
    /// it, and it's in sight at once.
    fn through(&mut self, pos: Vec3, vel: Vec3, t: f32, map: &Map) {
        // (Its arc, `throw.pos`, at `t` there, going so.)
        let g = self.throw.gravity;
        self.throw = Throw { origin: pos - vel * t - Vec3::Y * (0.5 * g * t * t), vel: vel + Vec3::Y * (g * t), gravity: g };
        (self.pos, self.vel) = (pos, vel);
        self.hand = map.dir(self.hand);
        self.unseen = 0.0;
    }
}

/// A javelin stuck in something, quivering for a moment after it hits.
#[derive(Component)]
pub struct Stuck {
    /// How it rests, in whatever it's stuck in (the world, or a cube).
    rest: Transform,
    age: f32,
}

impl Stuck {
    fn transform(&self) -> Transform {
        // Swinging about the buried tip.
        let tip = self.rest.transform_point(Vec3::NEG_Z * LEAD);
        let swing = 0.09 * (-6.0 * self.age).exp() * (55.0 * self.age).sin();
        let rotation = Quat::from_axis_angle(self.rest.rotation * Vec3::X, swing) * self.rest.rotation;
        Transform { translation: tip - rotation * (Vec3::NEG_Z * LEAD * self.rest.scale.x), rotation, scale: self.rest.scale }
    }
}

/// The javelin model with its tip at `tip`, pointing along `dir`.
fn placed(tip: Vec3, dir: Vec3) -> Transform {
    let rotation = Quat::from_rotation_arc(Vec3::NEG_Z, dir.normalize_or(Vec3::NEG_Z));
    Transform::from_translation(tip - rotation * (Vec3::NEG_Z * LEAD)).with_rotation(rotation)
}

pub struct JavelinPlugin;

impl Plugin for JavelinPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Quiver>().add_systems(Update, guide.after(WeaponSet));
    }
}

/// A new world: one in hand.
pub fn reset(mut quiver: ResMut<Quiver>) {
    *quiver = Quiver::default();
}

/// What javelins do to what they hit.
#[derive(SystemParam)]
pub struct Strike<'w, 's> {
    commands: Commands<'w, 's>,
    settings: Res<'w, PlayerSettings>,
    look: Option<Res<'w, JavelinLook>>,
    combat: ResMut<'w, Combat>,
    effects: ResMut<'w, Effects>,
    cubes: ResMut<'w, Props>,
    sfx: ResMut<'w, Sfx>,
    creatures: Query<'w, 's, (Entity, &'static mut Creature)>,
}

impl Strike<'_, '_> {
    /// The player's javelins.
    fn players(&self) -> Owner {
        Owner { by: Who::Player, side: Side::Ally, damage: self.settings.javelin_damage }
    }

    /// Run the tip of `owner`'s javelin from `a` towards `b`, for `reach`
    /// metres, through those not on its side in the way (the player too,
    /// an enemy's), but not those in `struck` (which the others join). The
    /// player struck: where.
    fn pierce(&mut self, a: Vec3, b: Vec3, reach: f32, owner: Owner, struck: &mut Vec<(Who, usize)>, player: &Player) -> Option<Vec3> {
        let mut on_player = None;
        let dir = (b - a).normalize_or_zero();
        let side = owner.side.firing(self.settings.friendly_fire);
        let mut boxes = Vec::new();
        if side.harms(Side::Ally) && owner.by != Who::Player {
            boxes.push(Hitbox::player(player));
        }
        for (entity, c) in &self.creatures {
            if c.brain.alive() && side.harms(c.brain.side) && owner.by != Who::Creature(entity) {
                c.brain.hitboxes(Who::Creature(entity), &mut boxes);
            }
        }
        for h in boxes {
            if struck.contains(&(h.who, h.part)) {
                continue;
            }
            let Some(d) = h.along(a, b).filter(|d| *d <= reach) else { continue };
            struck.push((h.who, h.part));
            let Who::Creature(entity) = h.who else {
                self.combat.hurt(owner.damage);
                on_player = Some(a + dir * d);
                continue;
            };
            let Ok((_, mut c)) = self.creatures.get_mut(entity) else { continue };
            let brain = &mut c.brain;
            let times = brain.head_hit(h.part, a, dir, self.settings.headshot);
            if times > 1.0 && owner.by == Who::Player {
                self.sfx.play(Sound::Headshot);
            }
            if brain.wound(h.part, owner.damage * times, owner.by) && owner.by == Who::Player {
                self.combat.kills += 1;
            }
            brain.struck(a + dir * d, dir, owner.damage * times, dir * SHOVE);
            self.sfx.cry(brain.species, Cry::Hurt, brain.body.pos, 1.0);
            self.effects.impact(a + dir * d, -dir, dir, Struck::Creature(h.side), false);
        }
        on_player
    }

    /// Stick a javelin going along `dir` at `speed` into what it hit at
    /// `tip` (facing `normal`): the world, or a cube, which it knocks and
    /// stays in.
    #[allow(clippy::too_many_arguments)]
    fn stick(&mut self, world: &CollisionWorld, tip: Vec3, dir: Vec3, normal: Vec3, body: Option<u32>, speed: f32, damage: f32) {
        self.effects.impact(tip, normal, dir, body.map_or(Struck::Wall, Struck::Prop), true);
        self.sfx.at(Sound::JavelinStick, tip);
        let Some(look) = &self.look else { return };
        let mut rest = placed(tip + dir * SINK, dir);
        let mut cube = None;
        if let Some(b) = body {
            self.cubes.kick(b, tip, dir * (speed * KNOCK));
            self.cubes.harm(b, tip, dir * (speed * 0.15), damage);
            let (Some(obb), Some(entity)) = (world.boxes().get(b as usize), self.cubes.entity(b)) else { return };
            rest = props::local(obb, rest);
            cube = Some(entity);
        }
        let stuck = Stuck { rest, age: 0.0 };
        let model = (Mesh3d(look.mesh.clone()), MeshMaterial3d(look.material.clone()), stuck.transform(), stuck);
        match cube {
            // It goes wherever the cube goes.
            Some(cube) => self.commands.spawn((model, ChildOf(cube))),
            None => self.commands.spawn((MazeEntity, model)),
        };
    }

    /// Let the player's javelin fly on along `flight`, from `s` metres along.
    fn release(&mut self, flight: &Flight, s: f32, struck: Vec<(Who, usize)>) {
        let Some(look) = &self.look else { return };
        let (throw, t, (pos, vel)) = (flight.throw, flight.time_at(s), flight.going_on(s));
        let thrown = Thrown { throw, owner: self.players(), t, pos, vel, struck, hand: Vec3::ZERO, age: DRAW, unseen: 0.0 };
        let model = (Mesh3d(look.mesh.clone()), MeshMaterial3d(look.material.clone()));
        self.commands.spawn((MazeEntity, model, placed(pos, vel), thrown));
    }
}

/// A javelin thrown by a creature, from its hand.
pub fn launch(commands: &mut Commands, look: &JavelinLook, throw: Throw, owner: Owner) {
    let (pos, vel) = (throw.origin, throw.vel);
    let thrown = Thrown { throw, owner, t: 0.0, pos, vel, struck: Vec::new(), hand: Vec3::ZERO, age: DRAW, unseen: 0.0 };
    let model = (Mesh3d(look.mesh.clone()), MeshMaterial3d(look.material.clone()));
    commands.spawn((MazeEntity, model, placed(throw.origin, throw.vel), thrown));
}

/// The javelin in hand: left click throws it, holding right click rides it.
/// The player's movement does the riding; this starts it, runs the tip
/// through the enemies on the way, and sees to the javelin when it ends.
#[allow(clippy::too_many_arguments)]
pub fn wield(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut player: ResMut<Player>,
    mut quiver: ResMut<Quiver>,
    mut world: ResMut<CollisionWorld>,
    mut strike: Strike,
) {
    let dt = time.delta_secs();
    let s = &strike.settings;
    let (speed, gravity, accel, reload) = (s.javelin_speed, s.javelin_gravity, s.ride_accel, s.javelin_reload);
    let q = &mut *quiver;
    q.since_throw += dt;
    q.since_ready += dt;
    if q.reload > 0.0 && q.ride.is_none() {
        q.reload -= dt;
        if q.reload <= 0.0 {
            (q.reload, q.since_ready) = (0.0, 0.0);
        }
    }

    // Riding: the tip runs through whatever is in its way.
    let owner = strike.players();
    if let Some(sl) = &player.sling {
        strike.pierce(sl.flight.at(q.checked + LEAD), sl.tip(), f32::INFINITY, owner, &mut q.struck, &player);
        q.checked = sl.s;
        q.ride = Some(q.ride.unwrap_or(0.0) + dt);
    }
    if let Some(end) = player.sling_end.take() {
        let sl = end.sling;
        strike.pierce(sl.flight.at(q.checked + LEAD), sl.tip(), f32::INFINITY, owner, &mut q.struck, &player);
        let tip = sl.s + LEAD;
        let dir = sl.flight.direction(tip);
        // At the end of the arc, into whatever is there now (a cube may have
        // moved); else it flies on.
        let (a, b) = (sl.flight.at(tip) - dir, sl.flight.at(tip) + dir * 0.5);
        match world.ray_breaking(a, b, dir * sl.speed * 0.3).filter(|_| end.arrived && sl.flight.hit.is_some()) {
            Some(hit) => {
                let damage = strike.settings.javelin_damage;
                strike.cubes.harm_world(hit.tri.filter(|_| hit.body.is_none()), a.lerp(b, hit.t), dir * (sl.speed * 0.15), damage);
                strike.stick(&world, a.lerp(b, hit.t), dir, facing(hit.normal, dir), hit.body, sl.speed, damage)
            }
            None => strike.release(&sl.flight, tip, std::mem::take(&mut q.struck)),
        }
        q.gone(reload);
    } else if q.ride.is_some() && player.sling.is_none() {
        // Cut short (died, or took to flying): that one's gone.
        q.gone(reload);
    }

    let held = [MouseButton::Left, MouseButton::Right].map(|b| mouse.pressed(b));
    if !game.aiming() || strike.settings.weapon != Weapon::Javelin {
        q.armed = [false; 2];
        return;
    }
    for (armed, held) in q.armed.iter_mut().zip(held) {
        *armed |= !held;
    }
    if !q.in_hand() {
        return;
    }
    let (eye, dir) = player.sight();
    let throw = Throw { origin: eye, vel: dir * speed, gravity };
    if held[0] && q.armed[0] {
        // Out of the hand, onto the arc (seen once clear of the eye).
        let (hand, unseen) = match player.third_person {
            true => (Vec3::new(0.3, -0.5, 0.2), 0.0),
            false => (Vec3::new(0.16, -0.18, 0.05), LEAD + 1.5),
        };
        let hand = player.look_rotation() * hand;
        if let Some(look) = &strike.look {
            let model = (Mesh3d(look.mesh.clone()), MeshMaterial3d(look.material.clone()));
            let thrown = Thrown { throw, owner, t: 0.0, pos: eye, vel: throw.vel, struck: Vec::new(), hand, age: 0.0, unseen };
            let tf = placed(eye + hand, dir).with_scale(Vec3::splat(if unseen > 0.0 { 1e-4 } else { 1.0 }));
            strike.commands.spawn((MazeEntity, model, tf, thrown));
        }
        q.armed[0] = false;
        q.gone(reload);
        player.aim_hold = AIM_HOLD;
        strike.sfx.play(Sound::JavelinThrow);
    } else if held[1] && q.armed[1] && player.seat.is_none() {
        let floor = current.map_or(f32::NEG_INFINITY, |c| c.fall_limit());
        let flight = Flight::new(&mut world, throw, floor);
        let offset = player.pos - eye;
        player.sling = Some(Sling { flight, s: 0.0, speed, accel, offset });
        (q.ride, q.checked) = (Some(0.0), 0.0);
        q.struck.clear();
        q.armed[1] = false;
        player.aim_hold = AIM_HOLD;
        strike.sfx.cue(Sound::JavelinThrow, None, 1.0, 0.8);
    }
}

/// Javelins in flight keep to their arcs, running through those not on
/// their thrower's side and sticking where they land; stuck ones quiver a
/// moment, and the oldest go.
#[allow(clippy::too_many_arguments)]
pub fn fly(
    time: Res<Time>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut player: ResMut<Player>,
    mut world: ResMut<CollisionWorld>,
    mut strike: Strike,
    mut thrown: Query<(Entity, &mut Thrown, &mut Transform), Without<Stuck>>,
    mut stuck: Query<(Entity, &mut Stuck, &mut Transform), Without<Thrown>>,
) {
    if !game.simulating() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let floor = current.map_or(f32::NEG_INFINITY, |c| c.fall_limit());
    let level = world.pull.level();
    'thrown: for (entity, mut j, mut tf) in &mut thrown {
        let j = &mut *j;
        // (Taken along by a warp's end that went over it since the frame
        // before.)
        let (pos, vel) = if level { (j.throw.pos(j.t), j.throw.velocity(j.t)) } else { (j.pos, j.vel) };
        if let Some((pos, vel, map)) = combat::swept(&world.warps, pos, vel) {
            j.through(pos, vel, j.t, &map);
        }
        let a = if level { j.throw.pos(j.t) } else { j.pos };
        let (b, vel) = j.throw.step(&world.pull, j.t, (a, j.vel), dt);
        (j.pos, j.vel) = (b, vel);
        let t = j.t;
        j.t += dt;
        j.age += dt;
        // Leg by leg through the warps it goes into: through those in the
        // way on any, into the first thing on one.
        let (legs, blow, dir) = (world.warps.legs(a, b), (b - a) / dt.max(1e-4) * 0.3, (b - a).normalize_or(Vec3::NEG_Z));
        for (k, leg) in legs.iter().enumerate() {
            let (a, b) = (leg.from, leg.to);
            let wall = world.ray_breaking(a, b, combat::along(&leg.map, blow));
            let reach = wall.map_or(f32::INFINITY, |h| h.t * a.distance(b));
            if let Some(at) = strike.pierce(a, b, reach, j.owner, &mut j.struck, &player) {
                // (For a ragdoll it lays down: as a creature's shoved.)
                player.struck(at, (b - a).normalize_or_zero() * SHOVE, Vec3::ZERO);
            }
            if let Some(hit) = wall {
                let (dir, vel) = (combat::along(&leg.map, dir), combat::carried(&world.warps, legs.as_slice(), k, vel));
                strike.cubes.harm_world(hit.tri.filter(|_| hit.body.is_none()), a.lerp(b, hit.t), dir * (vel.length() * 0.15), j.owner.damage);
                strike.stick(&world, a.lerp(b, hit.t), dir, facing(hit.normal, dir), hit.body, vel.length(), j.owner.damage);
                strike.commands.entity(entity).despawn();
                continue 'thrown;
            }
        }
        // Through: on from where it came out of the last, its arc that of
        // one thrown from there as it was going there.
        if legs.len() > 1 {
            let (last, n) = (*legs.last(), legs.len() - 1);
            match level {
                true => {
                    let crossed = t + dt * (last.before / a.distance(b).max(1e-6)).min(1.0);
                    let vel = combat::carried(&world.warps, legs.as_slice(), n, j.throw.velocity(crossed));
                    j.through(last.from, vel, crossed, &last.map);
                    (j.pos, j.vel) = (j.throw.pos(j.t), j.throw.velocity(j.t));
                }
                false => j.through(last.to, combat::carried(&world.warps, legs.as_slice(), n, vel), j.t, &last.map),
            }
        }
        let (b, vel) = (j.pos, j.vel);
        if b.y < floor || j.t > MAX_THROWN {
            strike.commands.entity(entity).despawn();
            continue;
        }
        let draw = (1.0 - j.age / DRAW).max(0.0).powi(2);
        let seen = b.distance(j.throw.origin) >= j.unseen;
        *tf = placed(b + j.hand * draw, vel).with_scale(Vec3::splat(if seen { 1.0 } else { 1e-4 }));
    }
    let mut ages = Vec::new();
    for (entity, mut s, mut tf) in &mut stuck {
        // Quivering a moment, then still.
        if s.age < 1.0 {
            *tf = s.transform();
        }
        s.age += dt;
        ages.push((s.age, entity));
    }
    if ages.len() > STUCK_LIMIT {
        ages.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, entity) in &ages[..ages.len() - STUCK_LIMIT] {
            strike.commands.entity(*entity).try_despawn();
        }
    }
}

/// The aim guide: with a javelin in hand, a dashed line along where it would
/// fly and a ring where it would land; riding one, the rest of the way.
fn guide(
    mut gizmos: Gizmos<EffectGizmos>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    quiver: Res<Quiver>,
    player: Res<Player>,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
) {
    if !game.playing() || !settings.javelin_guide || settings.weapon != Weapon::Javelin {
        return;
    }
    let floor = current.map_or(f32::NEG_INFINITY, |c| c.fall_limit());
    if let Some(sl) = &player.sling {
        draw_onward(&mut gizmos, &mut world, &sl.flight, sl.s + LEAD, floor);
    } else if quiver.in_hand() && game.aiming() {
        let (eye, dir) = player.sight();
        let throw = Throw { origin: eye, vel: dir * settings.javelin_speed, gravity: settings.javelin_gravity };
        let flight = Flight::new(&mut world, throw, floor);
        draw_onward(&mut gizmos, &mut world, &flight, GUIDE_FROM, floor);
    }
}

/// [`draw_flight`], and on along the arc from the far end of each warp it
/// goes into (as many in a row as a line's followed through).
pub fn draw_onward(gizmos: &mut Gizmos<EffectGizmos>, world: &mut CollisionWorld, flight: &Flight, from: f32, floor: f32) {
    draw_flight(gizmos, flight, from);
    let mut onward = flight.onward;
    for _ in 0..warp::MOST {
        let Some(throw) = onward else { break };
        let next = Flight::new(world, throw, floor);
        draw_flight(gizmos, &next, 0.0);
        onward = next.onward;
    }
}

/// Dashes along `flight` from `from` metres on, and a ring where it hits.
pub fn draw_flight(gizmos: &mut Gizmos<EffectGizmos>, flight: &Flight, from: f32) {
    let color = Color::srgba(1.0, 0.86, 0.5, 0.5);
    let length = flight.length();
    let mut s = from;
    while s < length {
        gizmos.line(flight.at(s), flight.at((s + 0.5).min(length)), color);
        s += 1.0;
    }
    if let (Some((normal, _)), Some(end)) = (flight.hit, flight.points.last()) {
        let ring = Isometry3d::new(*end + normal * 0.02, Quat::from_rotation_arc(Vec3::Z, normal));
        gizmos.circle(ring, 0.3, color.with_alpha(0.9));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A floor 200 m across at y = 0 and a wall across x = `wall` (facing -x).
    fn world(wall: f32) -> CollisionWorld {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-100.0, 0.0, -100.0), at(100.0, 0.0, -100.0), at(100.0, 0.0, 100.0), at(-100.0, 0.0, 100.0));
        let (e, f, g, h) = (at(wall, 0.0, -100.0), at(wall, 0.0, 100.0), at(wall, 60.0, 100.0), at(wall, 60.0, -100.0));
        CollisionWorld::new(vec![[a, c, b], [a, d, c], [e, f, g], [e, g, h]], 2.0)
    }

    #[test]
    fn flights_keep_to_the_arc_and_stop_at_walls() {
        let mut w = world(40.0);
        let throw = Throw { origin: Vec3::new(0.0, 1.5, 0.0), vel: Vec3::new(20.0, 12.0, 0.0), gravity: 12.0 };
        let f = Flight::new(&mut w, throw, -50.0);
        // Every point is on the arc, a frame apart.
        for (k, p) in f.points.iter().enumerate() {
            assert!(p.distance(throw.pos(f.times[k])) < 1e-4, "point {k} off the arc");
        }
        // It reaches the wall (2 s in at 20 m/s, still in the air) and stops there.
        let end = *f.points.last().unwrap();
        assert!((end.x - 40.0).abs() < 1e-3, "ended at {end}");
        assert!((end.y - throw.pos(2.0).y).abs() < 0.01, "ended at {end}");
        assert_eq!(f.hit.map(|h| h.0), Some(Vec3::NEG_X));
        // Lengths and times agree along the way.
        assert!((f.time_at(f.length()) - 2.0).abs() < 1e-3);
        let mid = f.length() / 2.0;
        assert!(f.at(mid).distance(throw.pos(f.time_at(mid))) < 0.01);
        assert!(f.direction(0.0).distance(throw.vel.normalize()) < 1e-4);
        // Thrown low, it lands on the floor short of the wall, facing up.
        let low = Throw { vel: Vec3::new(10.0, 0.0, 0.0), ..throw };
        let f = Flight::new(&mut w, low, -50.0);
        let end = *f.points.last().unwrap();
        assert!(end.y.abs() < 1e-3 && end.x < 40.0, "landed at {end}");
        assert_eq!(f.hit.map(|h| h.0), Some(Vec3::Y));
        // With nothing in the way it falls off the world.
        let f = Flight::new(&mut w, Throw { origin: Vec3::new(0.0, 1.5, 150.0), ..low }, -5.0);
        assert!(f.hit.is_none() && f.points.last().unwrap().y < -5.0);
    }

    #[test]
    fn a_javelin_thrown_round_a_little_planetoid_comes_down_on_it_further_round() {
        // Thrown hard along the ground of a ball 10 m round: it falls back
        // to the ball (always towards it), past its side, further round than
        // anything falling straight down could, and sticks in it there.
        let mut w = crate::effects::ball_world(10.0, None);
        let throw = Throw { origin: Vec3::new(0.0, 11.5, 0.0), vel: Vec3::new(11.0, 4.0, 0.0), gravity: 12.0 };
        let f = Flight::new(&mut w, throw, -1000.0);
        let (end, normal) = (*f.points.last().unwrap(), f.hit.expect("came down on it").0);
        assert!((end.length() - 10.0).abs() < 0.1 && end.y < 0.0 && normal.dot(end.normalize()) > 0.9, "came down at {end} facing {normal}");
        assert!(f.points.iter().all(|p| p.length() < 25.0 && p.z.abs() < 1e-3));
        // Going the way the arc does all along it.
        for s in [1.0, f.length() * 0.5, f.length() - 0.5] {
            let ahead = (f.at(s + 0.05) - f.at(s - 0.05)).normalize();
            assert!(f.direction(s).dot(ahead) > 0.999, "at {s}: going {} along {ahead}", f.direction(s));
        }
        // Falling straight down, the same throw would miss it or come down
        // on its top.
        let mut straight = crate::effects::ball_world(10.0, None);
        straight.pull = Field::default();
        let f = Flight::new(&mut straight, throw, -1000.0);
        assert!(f.hit.is_none() || f.points.last().unwrap().y > 0.0, "straight down onto {:?}", f.points.last());
        // Let go of under it, it falls up onto it there.
        let f = Flight::new(&mut w, Throw { origin: Vec3::new(0.2, -11.5, 0.0), vel: Vec3::ZERO, gravity: 12.0 }, -1000.0);
        let (end, normal) = (*f.points.last().unwrap(), f.hit.expect("fell onto it").0);
        assert!(end.y < -9.9 && end.y > -10.05 && normal.y < -0.95, "fell onto {end} facing {normal}");
    }

    #[test]
    fn a_throws_steps_keep_to_its_arc() {
        // In a level world, exactly the arc, wherever the steps say it was.
        let throw = Throw { origin: Vec3::new(1.0, 2.0, 3.0), vel: Vec3::new(7.0, 9.0, -2.0), gravity: 12.0 };
        let level = Field::default();
        assert_eq!(throw.step(&level, 0.25, (Vec3::ZERO, Vec3::X), 0.1), (throw.pos(0.25 + 0.1), throw.velocity(0.25 + 0.1)));
        // On the top of a big ball (where its pull is all but the same
        // everywhere), step by step all but the arc too, however long each
        // step; going round a little one, they don't.
        let big = Field::new(vec![crate::procedural::pull::Mass::ball(Vec3::ZERO, 2000.0)]);
        let top = Throw { origin: Vec3::new(0.0, 2001.0, 0.0), ..throw };
        for dt in [1.0 / 60.0, 0.05] {
            let (mut now, mut t) = ((top.origin, top.vel), 0.0);
            while t < 1.2 {
                now = top.step(&big, t, now, dt);
                t += dt;
                assert!(now.0.distance(top.pos(t)) < 0.05 && now.1.distance(top.velocity(t)) < 0.05, "{dt}: at {t} s {} off the arc", now.0.distance(top.pos(t)));
            }
        }
        // Thrown along the ground of a little one just fast enough, it goes
        // round it, a metre over it all the way (a quarter of the way round
        // in a second and a half), where falling straight down it would be
        // long gone.
        let small = Field::new(vec![crate::procedural::pull::Mass::ball(Vec3::ZERO, 10.0)]);
        let speed = (12.0f32 * 11.0).sqrt();
        let round = Throw { origin: Vec3::new(0.0, 11.0, 0.0), vel: Vec3::new(speed, 0.0, 0.0), gravity: 12.0 };
        let (mut now, mut t) = ((round.origin, round.vel), 0.0);
        for _ in 0..90 {
            now = round.step(&small, t, now, 1.0 / 60.0);
            t += 1.0 / 60.0;
            assert!((now.0.length() - 11.0).abs() < 0.05, "at {t} s: {}", now.0);
        }
        let angle = speed * t / 11.0;
        assert!(now.0.distance(Vec3::new(angle.sin(), angle.cos(), 0.0) * 11.0) < 0.1 && now.0.distance(round.pos(t)) > 5.0, "{}", now.0);
    }

    use crate::combat::{door, quad};
    use crate::procedural::warp::Warps;

    /// A floor, a doorway's ends (one stood at x = 6 facing back down x, a
    /// wall just behind it; its twin far off at z = 40 facing up z) and a
    /// wall across z = 50.
    fn doorway() -> CollisionWorld {
        let p = Vec3::new;
        let mut tris = quad(p(-100.0, 0.0, -100.0), p(-100.0, 0.0, 100.0), p(100.0, 0.0, 100.0), p(100.0, 0.0, -100.0)).to_vec();
        tris.extend(quad(p(6.3, 0.0, -10.0), p(6.3, 0.0, 10.0), p(6.3, 6.0, 10.0), p(6.3, 6.0, -10.0)));
        tris.extend(quad(p(-10.0, 0.0, 50.0), p(10.0, 0.0, 50.0), p(10.0, 6.0, 50.0), p(-10.0, 6.0, 50.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        world.warps = Warps::with_pairs(&[(door(p(6.0, 1.5, 0.0), Vec3::NEG_X), door(p(0.0, 1.5, 40.0), Vec3::Z))]);
        world
    }

    /// What [`fly`] needs, javelins flying through `world` (and a look for
    /// those stuck).
    fn flying(world: CollisionWorld) -> World {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(STEP));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        let mut player = Player::default();
        player.pos = Vec3::new(0.0, 500.0, 0.0);
        w.insert_resource(player);
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(Combat::default());
        w.insert_resource(Effects::default());
        w.insert_resource(Props::default());
        w.insert_resource(Sfx::default());
        w.insert_resource(JavelinLook { mesh: Handle::default(), material: Handle::default() });
        w.insert_resource(world);
        w
    }

    #[test]
    fn a_javelin_thrown_into_a_warp_flies_on_from_its_twin_as_one_thrown_from_there() {
        use bevy::ecs::system::RunSystemOnce;
        let throw = Throw { origin: Vec3::new(0.0, 1.5, 0.1), vel: Vec3::new(30.0, 2.0, 0.0), gravity: 12.0 };
        let mut w = flying(doorway());
        let owner = Owner { by: Who::Creature(Entity::from_raw_u32(7).unwrap()), side: Side::Enemy, damage: 20.0 };
        let thrown = Thrown { throw, owner, t: 0.0, pos: throw.origin, vel: throw.vel, struck: Vec::new(), hand: Vec3::ZERO, age: DRAW, unseen: 0.0 };
        let e = w.spawn((thrown, Transform::default())).id();
        let mut path = vec![(0.0, throw.origin)];
        while let Some(j) = w.get::<Thrown>(e) {
            path.push((j.t, j.pos));
            assert!(path.len() < 120, "never landed");
            w.run_system_once(fly).unwrap();
        }
        // Up to the near end along its arc; then out of the far one, on the
        // arc of one thrown from where it went in, as fast as it was going
        // there (turned as the warp turns it: up z), and thrown then.
        let k = path.iter().position(|(_, p)| p.z > 30.0).expect("went through");
        let ((t0, a), (t1, b)) = (path[k - 1], (path[k].0, throw.pos(path[k].0)));
        assert!(path[..k].iter().all(|(t, p)| p.distance(throw.pos(*t)) < 1e-4) && a.x < 6.0 && b.x >= 6.0, "{a} {b} {path:?}");
        let warps = &w.resource::<CollisionWorld>().warps;
        let crossing = warps.pass(a, b).expect("into the near end");
        let at = t0 + (t1 - t0) * crossing.t;
        let after = Throw { origin: crossing.landed(crossing.at), vel: crossing.vel(throw.velocity(at)), gravity: throw.gravity };
        assert!(after.vel.distance(Vec3::new(0.0, throw.velocity(at).y, 30.0)) < 1e-4, "{}", after.vel);
        for (t, p) in &path[k..] {
            assert!(p.distance(after.pos(t - at)) < 1e-3, "at {t} s: {p}, the arc at {}", after.pos(t - at));
        }
        // Stuck in the wall where that arc meets it, beyond the warp.
        let stuck: Vec<Transform> = w.query::<&Stuck>().iter(&w).map(|s| s.rest).collect();
        let tip = stuck.first().expect("stuck").transform_point(Vec3::NEG_Z * LEAD);
        let landed = (50.0 - after.origin.z) / 30.0;
        assert!(stuck.len() == 1 && (tip.z - (50.0 + SINK)).abs() < 0.02 && (tip.y - after.pos(landed).y).abs() < 0.05 && tip.x.abs() < 0.2, "{tip}");
        // With no warp, in the wall behind the near end.
        let mut plain = doorway();
        plain.warps = Warps::default();
        let mut w = flying(plain);
        let e = w.spawn((Thrown { throw, owner, t: 0.0, pos: throw.origin, vel: throw.vel, struck: Vec::new(), hand: Vec3::ZERO, age: DRAW, unseen: 0.0 }, Transform::default())).id();
        while w.get::<Thrown>(e).is_some() {
            w.run_system_once(fly).unwrap();
        }
        let tip = w.query::<&Stuck>().iter(&w).next().expect("stuck").rest.transform_point(Vec3::NEG_Z * LEAD);
        assert!((tip.x - (6.3 + SINK)).abs() < 0.02, "{tip}");
        // With the pair far off, every step to the last bit as with none.
        let path = |world: CollisionWorld| {
            let mut w = flying(world);
            let e = w.spawn((Thrown { throw, owner, t: 0.0, pos: throw.origin, vel: throw.vel, struck: Vec::new(), hand: Vec3::ZERO, age: DRAW, unseen: 0.0 }, Transform::default())).id();
            let mut path = Vec::new();
            while let Some(j) = w.get::<Thrown>(e) {
                path.push(j.pos.to_array().map(f32::to_bits));
                w.run_system_once(fly).unwrap();
            }
            path
        };
        let (mut plain, mut far) = (doorway(), doorway());
        plain.warps = Warps::default();
        far.warps = Warps::with_pairs(&[(door(Vec3::new(80.0, 1.5, 0.0), Vec3::NEG_X), door(Vec3::new(0.0, 1.5, -80.0), Vec3::Z))]);
        assert_eq!(path(plain), path(far));
    }

    #[test]
    fn a_javelin_thrown_at_where_someone_is_seen_through_a_warp_runs_them_through() {
        use crate::enemies::{Brain, Species, aim_throw};
        use bevy::ecs::system::RunSystemOnce;
        // (As creatures throw: at the image of the one they're after,
        // through a warp whose ends both stand upright, so down is down on
        // both sides and the arc goes on as it was aimed.)
        let mut w = flying(doorway());
        let at = Vec3::new(0.3, 1.0, 46.0);
        let mut rng = crate::maze::Rng::new(5);
        let walker = w.spawn(Creature::bare(Brain::new(Species::Walker, at, 1.0, &mut rng))).id();
        let full = w.get::<Creature>(walker).unwrap().brain.health;
        let from = Vec3::new(0.0, 1.6, 0.4);
        let seen = w.resource_mut::<CollisionWorld>().sees(from, at).expect("seen through it");
        let vel = aim_throw(from, seen.at, Vec3::ZERO, 30.0, 12.0).expect("in reach");
        let throw = Throw { origin: from, vel, gravity: 12.0 };
        let owner = Owner { by: Who::Player, side: Side::Ally, damage: 20.0 };
        let e = w.spawn((Thrown { throw, owner, t: 0.0, pos: from, vel, struck: Vec::new(), hand: Vec3::ZERO, age: DRAW, unseen: 0.0 }, Transform::default())).id();
        for _ in 0..90 {
            if w.get::<Thrown>(e).is_none() {
                break;
            }
            w.run_system_once(fly).unwrap();
        }
        assert!(w.get::<Creature>(walker).unwrap().brain.health < full, "missed");
    }

    #[test]
    fn a_flight_ends_short_of_a_warp_and_goes_on_from_its_far_end() {
        // (A ride's let go of short of it; the aim guide goes on through.)
        let mut world = doorway();
        let throw = Throw { origin: Vec3::new(0.0, 1.5, 0.1), vel: Vec3::new(30.0, 2.0, 0.0), gravity: 12.0 };
        let f = Flight::new(&mut world, throw, -50.0);
        let end = *f.points.last().unwrap();
        assert!(f.hit.is_none() && end.x < 6.0 && end.x > 5.0 && f.points.iter().all(|p| p.x < 6.0), "ended at {end}");
        let onward = f.onward.expect("goes on");
        assert!(onward.origin.distance(Vec3::new(-0.1, throw.pos(0.2).y, 40.0)) < 0.01 && onward.vel.z > 29.9, "{onward:?}");
        let on = Flight::new(&mut world, onward, -50.0);
        let end = *on.points.last().unwrap();
        assert!(on.hit.is_some_and(|(n, _)| n == Vec3::NEG_Z) && (end.z - 50.0).abs() < 1e-3 && on.onward.is_none(), "{end}");
        // With none, into the wall behind it.
        world.warps = Warps::default();
        let f = Flight::new(&mut world, throw, -50.0);
        assert!(f.hit.is_some() && (f.points.last().unwrap().x - 6.3).abs() < 1e-3 && f.onward.is_none());
    }

    #[test]
    fn thrown_javelins_keep_to_the_flight_drawn_for_them_round_a_planetoid() {
        use bevy::ecs::system::RunSystemOnce;
        // A creature's javelin, flown frame by frame: on the guide's arc
        // all the way, and gone where that ends (stuck in the ball).
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(STEP));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        let mut player = Player::default();
        player.pos = Vec3::new(0.0, 500.0, 0.0);
        w.insert_resource(player);
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(Combat::default());
        w.insert_resource(Effects::default());
        w.insert_resource(Props::default());
        w.insert_resource(Sfx::default());
        let mut world = crate::effects::ball_world(10.0, None);
        let throw = Throw { origin: Vec3::new(0.0, 11.5, 0.0), vel: Vec3::new(11.0, 4.0, 0.0), gravity: 12.0 };
        let flight = Flight::new(&mut world, throw, -1000.0);
        w.insert_resource(world);
        let owner = Owner { by: Who::Creature(Entity::from_raw_u32(7).unwrap()), side: Side::Enemy, damage: 20.0 };
        let thrown = Thrown { throw, owner, t: 0.0, pos: throw.origin, vel: throw.vel, struck: Vec::new(), hand: Vec3::ZERO, age: DRAW, unseen: 0.0 };
        let e = w.spawn((thrown, Transform::default())).id();
        let mut k = 0;
        while w.get::<Thrown>(e).is_some() {
            w.run_system_once(fly).unwrap();
            k += 1;
            let Some(j) = w.get::<Thrown>(e) else { break };
            assert!(k < flight.points.len() && j.pos.distance(flight.points[k]) < 1e-3, "frame {k}: at {}, the arc at {:?}", j.pos, flight.points.get(k));
        }
        assert!(k + 1 >= flight.points.len() && k <= flight.points.len(), "gone after {k} frames of {}", flight.points.len());
    }
}
