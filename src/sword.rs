//! The sword, and the hammer, swung the same way. Left click swings it
//! across in front, from one side to the other, and back again the next
//! time; holding the button keeps it going. The blade (or the hammer's
//! head) sweeps a slanting arc out to the sword's reach, through whoever is
//! in it: each is cut once a swing (through the head, as a headshot) and
//! knocked on the way it goes, the blade held back a moment as it bites.
//! Crates it meets are knocked aside, and a wall stops it with a clang and
//! sparks: it springs back from there. One swing after another goes on
//! from where the last ended. The hammer's heavier: longer raised and
//! slower across ([`HAMMER`]), it hurts more ([`HAMMER_HURTS`]) and knocks
//! them all so many times as hard (a setting: ten).
//!
//! Either can be swung from a vehicle's seat, as the guns are shot from
//! it: then what it hits is knocked so many times harder again as the
//! vehicle's going in metres a second (at walking pace or slower, as
//! hard as on foot).

use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::combat::{self, Combat, Weapon};
use crate::effects::{EffectGizmos, Effects, Struck};
use crate::enemies::{Creature, Hitbox, Side, Who};
use crate::player::{AIM_HOLD, Player};
use crate::props::Props;
use crate::sfx::{Cry, Sfx, Sound};
use crate::{GameState, PlayerSettings};

/// How a swing goes (s): all of it, from raising the blade to the end of
/// the cut's follow-through; the part of it in which it cuts; the pause
/// before the next; and how long a blow that lands holds it back (the
/// blade biting: it goes on a fifth as fast meanwhile).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pace {
    pub whole: f32,
    pub cut: (f32, f32),
    pause: f32,
    bite: f32,
}

/// The sword's; and the hammer's, heavier: longer raised, slower across.
pub const SWORD: Pace = Pace { whole: 0.34, cut: (0.06, 0.2), pause: 0.05, bite: 0.04 };
pub const HAMMER: Pace = Pace { whole: 0.56, cut: (0.21, 0.37), pause: 0.1, bite: 0.08 };
/// How many times as hard as the sword the hammer hits whoever it hits (as
/// many times as long as its swings take, about).
pub const HAMMER_HURTS: f32 = 1.6;
/// How long after a swing the blade takes to come back to rest (s): another
/// begun meanwhile goes on from wherever it's got to.
const SETTLE: f32 = 0.24;

impl Pace {
    /// That of `weapon`.
    pub fn of(weapon: Weapon) -> Pace {
        if weapon == Weapon::Hammer { HAMMER } else { SWORD }
    }

    /// How far through its arc the blade is (0 to 1), `t` seconds into a
    /// swing: still raised before the cut, all the way across after it.
    pub fn progress(&self, t: f32) -> f32 {
        let u = ((t - self.cut.0) / (self.cut.1 - self.cut.0)).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    }
}

/// How far the arc the blade sweeps slants (radians: high on the side it
/// starts from). (How far either side of the crosshair it sweeps is a
/// setting, `sword_arc`.)
const SLANT: f32 = 0.4;
/// How hard a cut throws the one cut (m/s), and knocks a crate (newton
/// seconds); and the most it throws anyone, however hard it's swung (m/s).
const THROW: f32 = 5.0;
const KNOCK: f32 = 30.0;
const THROW_LIMIT: f32 = 300.0;

/// The sword in hand.
#[derive(Resource)]
pub struct Swing {
    /// Since the last swing began (s: less while the blade bit).
    pub t: f32,
    /// Which way it went: from the right (1) or from the left (-1).
    pub side: f32,
    /// How it goes (the weapon's it was begun with), and how far either
    /// side of the crosshair it sweeps (radians: as set when it began).
    pub pace: Pace,
    pub arc: f32,
    /// How far through the cut it got last frame (0 to 1).
    done: f32,
    /// Those cut this swing (and which segment, of a centipede).
    struck: Vec<(Who, usize)>,
    /// It has met a wall (and stopped there) or a crate this swing.
    stopped: bool,
    knocked: Vec<u32>,
    /// How much longer the blow that landed holds it back (s).
    bite: f32,
    /// Where a wall stopped it: how far through the cut, and when (s into
    /// the swing).
    halt: Option<(f32, f32)>,
    /// How it was held as the swing began.
    from: Held,
}

impl Default for Swing {
    fn default() -> Self {
        Swing { t: 10.0, side: -1.0, pace: SWORD, arc: 1.25, done: 1.0, struck: Vec::new(), stopped: false, knocked: Vec::new(), bite: 0.0, halt: None, from: Held::REST }
    }
}

impl Swing {
    /// Swinging just now.
    pub fn swinging(&self) -> bool {
        self.t < self.pace.whole
    }

    /// Swinging, or still on the way back to rest after it.
    pub fn out(&self) -> bool {
        self.t < self.pace.whole + SETTLE
    }

    /// How far through its arc the blade is (0 to 1).
    pub fn progress(&self) -> f32 {
        self.pace.progress(self.t)
    }

    /// Whether the blade's cutting just now (on its way across, not yet
    /// stopped by a wall).
    pub fn cutting(&self) -> bool {
        self.swinging() && self.halt.is_none() && self.t > self.pace.cut.0 && self.t < self.pace.cut.1
    }
}

/// Which way the blade points (from the eye, in the view's own frame:
/// -z ahead) `u` of the way through a swing from `side` that sweeps `arc`
/// radians either side of the middle: from out to that side and high,
/// across the middle, out to the other side and low.
pub fn blade(side: f32, u: f32, arc: f32) -> Vec3 {
    let across = side * arc * (2.0 * u - 1.0);
    Quat::from_rotation_z(side * SLANT) * (Quat::from_rotation_y(across) * Vec3::NEG_Z)
}

/// How a sword (or a hammer) is held, in the view's frame.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    /// Which way the blade points.
    pub blade: Vec3,
    /// Where the fist is from where it rests, as it's seen in first person
    /// (m, at the default field of view).
    pub fist: Vec3,
    /// Where the body's hand is (seen in third person), from the middle of
    /// its shoulders (m).
    pub hand: Vec3,
}

impl Held {
    /// At rest, poised to swing: the blade up and back over the shoulder,
    /// half way to lying flat, a little out to the side; the fist up in
    /// front of the chest.
    pub const REST: Held = Held { blade: Vec3::new(0.2795, 0.6888, 0.6689), fist: Vec3::new(0.01, 0.0, -0.05), hand: Vec3::new(0.2, -0.2, -0.3) };

    /// `u` of the way through the cut of a swing from `side`. The fist goes
    /// across with the blade, from high on that side to low on the other,
    /// furthest out ahead in the middle; the blade behind the fist at
    /// first, then whipped on past it.
    pub fn cut(side: f32, u: f32, arc: f32) -> Held {
        let across = side * arc * (2.0 * u - 1.0);
        let whip = (u - 0.09 * (std::f32::consts::TAU * u).sin()).clamp(0.0, 1.0);
        let fist = Vec3::new(-0.065 - 0.15 * across.sin(), 0.045 * (1.0 - 2.0 * u) - 0.015, -0.025 - 0.06 * across.cos());
        // (The hand no further round than the arm reaches across the body.)
        let hand = Quat::from_rotation_y((0.95 * across).clamp(-1.3, 1.3)) * Vec3::new(0.0, -0.08 - 0.2 * u, -0.42);
        Held { blade: blade(side, whip, arc), fist, hand }
    }

    /// From this to `to`, `x` of the way.
    fn towards(self, to: Held, x: f32) -> Held {
        let blade = self.blade.normalize_or(Vec3::NEG_Z).slerp(to.blade.normalize_or(Vec3::NEG_Z), x);
        Held { blade, fist: self.fist.lerp(to.fist, x), hand: self.hand.lerp(to.hand, x) }
    }
}

/// How the sword's held as `swing` goes: at rest; raised out to the side
/// (from however it was held: a swing that follows another goes straight
/// on from where that one ended); sweeping across; and after it, back to
/// rest. Stopped by a wall, it springs back from there.
pub fn held(swing: &Swing) -> Held {
    let (t, pace) = (swing.t, swing.pace);
    let ease = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let over = pace.whole + SETTLE;
    if t >= over {
        return Held::REST;
    }
    if let Some((u, at)) = swing.halt {
        let x = (t - at) / (over - at);
        return Held::cut(swing.side, u - 0.16 * ease(x * 5.0), swing.arc).towards(Held::REST, ease(x));
    }
    if t < pace.cut.0 {
        swing.from.towards(Held::cut(swing.side, 0.0, swing.arc), ease(t / pace.cut.0))
    } else if t <= pace.cut.1 {
        Held::cut(swing.side, pace.progress(t), swing.arc)
    } else {
        Held::cut(swing.side, 1.0, swing.arc).towards(Held::REST, ease((t - pace.cut.1) / (over - pace.cut.1)))
    }
}

/// Where the blade was last drawn, for its streak through the air: its
/// middle and its tip, and whether that's in the view's own frame (in
/// first person, where the streak stays with the view) or the world's.
/// Whoever draws the sword says, each frame it's drawn.
#[derive(Resource, Default)]
pub struct Edge {
    pub seen: Option<(Vec3, Vec3, bool)>,
    /// Where it's been this swing, and how long ago (s).
    trail: std::collections::VecDeque<(Vec3, Vec3, f32)>,
    own: bool,
}

/// How many times as hard as a sword on foot `weapon` knocks what it hits:
/// the hammer more, and either the faster the vehicle it's swung from goes.
pub fn force(weapon: Weapon, settings: &PlayerSettings, player: &Player) -> f32 {
    let hammer = if weapon == Weapon::Hammer { settings.hammer_knock } else { 1.0 };
    let riding = if player.seat.is_some() { player.vel.length().max(1.0) } else { 1.0 };
    hammer * riding
}

/// A new world: back at rest.
pub fn reset(mut swing: ResMut<Swing>) {
    *swing = Swing::default();
}

/// Swinging the sword, and what it cuts.
#[allow(clippy::too_many_arguments)]
pub fn wield(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    (mut combat, mut swing): (ResMut<Combat>, ResMut<Swing>),
    mut world: ResMut<CollisionWorld>,
    mut cubes: ResMut<Props>,
    mut effects: ResMut<Effects>,
    mut sfx: ResMut<Sfx>,
    mut creatures: Query<(Entity, &mut Creature)>,
) {
    // (The player's own arm: it swings on with the simulation paused, as
    // the guns shoot and the bow draws; only what's in flight stands still.)
    let dt = if game.playing() { time.delta_secs() } else { 0.0 };
    let s = &mut *swing;
    // (A blow that's landed holds the blade back a moment.)
    s.t += if s.bite > 0.0 { dt * 0.2 } else { dt };
    s.bite -= dt;
    let weapon = settings.weapon;
    if !weapon.swung() {
        s.t = s.t.max(s.pace.whole + SETTLE);
        return;
    }
    let hammer = weapon == Weapon::Hammer;
    // A new swing, the other way from the last.
    let held = mouse.pressed(MouseButton::Left) && game.aiming();
    if combat.trigger(game.aiming(), held) {
        let pace = Pace::of(weapon);
        combat.cooldown = pace.whole + pace.pause;
        combat.since_shot = 0.0;
        player.aim_hold = AIM_HOLD;
        s.from = self::held(s);
        (s.t, s.side, s.pace, s.done, s.stopped, s.bite, s.halt) = (0.0, -s.side, pace, 0.0, false, 0.0, None);
        s.arc = settings.sword_arc.to_radians();
        s.struck.clear();
        s.knocked.clear();
        // (The hammer's heavier: lower, a whoosh.)
        sfx.cue(Sound::SwordSwing, None, 1.0, if hammer { 0.62 } else { 1.0 });
        combat::alert(&mut creatures, player.pos);
    }
    if !s.swinging() || s.stopped || s.done >= 1.0 {
        return;
    }
    // Sweep the blade from where it was to where it is, a few degrees at
    // a time, so nothing slips between frames.
    let u = s.progress();
    let (eye, _) = player.sight();
    let look = player.look_rotation();
    let reach = settings.sword_reach;
    let force = self::force(weapon, &settings, &player);
    let mut boxes = Vec::new();
    for (entity, c) in &creatures {
        if c.brain.alive() {
            c.brain.hitboxes(Who::Creature(entity), &mut boxes);
        }
    }
    let harmed: Vec<Hitbox> = boxes.into_iter().filter(|h| Side::Ally.firing(settings.friendly_fire).harms(h.side)).collect();
    let steps = ((u - s.done) / 0.04).ceil().max(1.0) as usize;
    'sweep: for k in 1..=steps {
        let at = s.done + (u - s.done) * k as f32 / steps as f32;
        let dir = look * blade(s.side, at, s.arc);
        // Which way the blade's moving there: across, towards the other side.
        let sweep = (look * blade(s.side, (at + 0.02).min(1.0), s.arc) - look * blade(s.side, (at - 0.02).max(0.0), s.arc)).normalize_or(dir);
        // (Thrown up a little too, the harder the more, to clear the ground
        // rather than plough along it.)
        let (flat, lift) = (player.frame.flat(dir).normalize_or_zero(), player.up() * (0.15 * (force.min(60.0) - 1.0) / 59.0));
        // Out to its reach through the warps it goes into, leg by leg, each
        // as the blade goes there.
        let legs = world.warps.legs(eye, eye + dir * reach);
        for leg in &legs {
            let (eye, [dir, sweep, flat, lift]) = (leg.from, [dir, sweep, flat, lift].map(|v| combat::along(&leg.map, v)));
            let span = if legs.len() == 1 { reach } else { leg.length() };
            let wall = world.ray_breaking(eye, leg.to, sweep * 4.0);
            let short = wall.map_or(span, |w| w.t * span);
            for h in &harmed {
                let Some(d) = h.along(eye, eye + dir * short) else { continue };
                if s.struck.contains(&(h.who, h.part)) {
                    continue;
                }
                s.struck.push((h.who, h.part));
                let Who::Creature(entity) = h.who else { continue };
                let Ok((_, mut c)) = creatures.get_mut(entity) else { continue };
                let times = c.brain.head_hit(h.part, eye, dir, settings.headshot);
                if times > 1.0 {
                    sfx.play(Sound::Headshot);
                }
                let damage = settings.sword_damage * times * if hammer { HAMMER_HURTS } else { 1.0 };
                if c.brain.wound(h.part, damage, Who::Player) {
                    combat.kills += 1;
                }
                let throw = ((sweep * 0.6 + flat).normalize_or(flat) + lift).normalize_or(flat) * (THROW * force).min(THROW_LIMIT);
                c.brain.struck(eye + dir * d, dir, damage, throw);
                s.bite = s.pace.bite;
                sfx.cry(c.brain.species, Cry::Hurt, c.brain.body.pos, 1.0);
                sfx.at(if hammer { Sound::HammerHit } else { Sound::SwordHit }, eye + dir * d);
                effects.impact(eye + dir * d, -dir, sweep, Struck::Creature(h.side), false);
            }
            let Some(hit) = wall else { continue };
            let point = eye + dir * short;
            let normal = if hit.normal.dot(dir) > 0.0 { -hit.normal } else { hit.normal };
            match hit.body.filter(|b| (*b as usize) < cubes.count()) {
                // A crate: knocked aside, and the blade goes on.
                Some(body) => {
                    if !s.knocked.contains(&body) {
                        s.knocked.push(body);
                        cubes.kick(body, point, (sweep + dir * 0.3) * (KNOCK * force));
                        let damage = settings.sword_damage * if hammer { 3.0 } else { 1.0 } * force.min(10.0);
                        cubes.harm(body, point, sweep * 3.0, damage);
                        sfx.at(cubes.stuff(body).map_or(Sound::Thud, Sound::thud), point);
                    }
                }
                // A wall (or a vehicle, which it dents, the hammer badly): it
                // stops there.
                None => {
                    if let Some(k) = hit.body {
                        cubes.dent(k, point, settings.sword_damage * if hammer { 3.0 } else { 0.5 } * force.min(10.0));
                    }
                    effects.impact(point, normal, sweep, Struck::Wall, false);
                    sfx.cue(Sound::SwordClang, Some(point), 1.0, if hammer { 0.55 } else { 1.0 });
                    (s.stopped, s.halt) = (true, Some((at, s.t)));
                    break 'sweep;
                }
            }
            break;
        }
    }
    s.done = u;
}

/// How long the blade's streak through the air lasts (s).
const STREAK: f32 = 0.11;

/// The blade's edge through the air: a fading streak along where it's been
/// this swing, as it was drawn ([`Edge`]).
pub fn trail(mut gizmos: Gizmos<EffectGizmos>, time: Res<Time>, game: Res<GameState>, swing: Res<Swing>, player: Res<Player>, mut edge: ResMut<Edge>) {
    let e = &mut *edge;
    let seen = e.seen.take();
    if !game.playing() {
        return;
    }
    let dt = time.delta_secs();
    for p in &mut e.trail {
        p.2 += dt;
    }
    while e.trail.front().is_some_and(|p| p.2 > STREAK) {
        e.trail.pop_front();
    }
    // (Only what's been drawn the same way all along: not from the view's
    // own frame on into the world's.)
    if let Some((middle, tip, own)) = seen.filter(|_| swing.cutting()) {
        if own != e.own {
            e.trail.clear();
        }
        e.own = own;
        e.trail.push_back((middle, tip, 0.0));
    }
    let (eye, _) = player.sight();
    let look = player.look_rotation();
    let placed = |p: Vec3| if e.own { eye + look * p } else { p };
    // Smoothly through where it's been (a few frames only, far apart).
    let n = e.trail.len();
    let at = |k: usize| e.trail[k.min(n.max(1) - 1)];
    let between = |a: f32, b: f32, c: f32, d: f32, x: f32| 0.5 * (2.0 * b + (c - a) * x + (2.0 * a - 5.0 * b + 4.0 * c - d) * x * x + (3.0 * b - a - 3.0 * c + d) * x * x * x);
    let curve = |k: usize, x: f32, r: f32| {
        let p = [at(k.saturating_sub(1)), at(k), at(k + 1), at(k + 2)].map(|(middle, tip, _)| middle.lerp(tip, r));
        placed(Vec3::new(
            between(p[0].x, p[1].x, p[2].x, p[3].x, x),
            between(p[0].y, p[1].y, p[2].y, p[3].y, x),
            between(p[0].z, p[1].z, p[2].z, p[3].z, x),
        ))
    };
    const STEPS: usize = 4;
    for k in 0..n.saturating_sub(1) {
        for j in 0..STEPS {
            let (x0, x1) = (j as f32 / STEPS as f32, (j + 1) as f32 / STEPS as f32);
            let age = at(k).2 + (at(k + 1).2 - at(k).2) * x0;
            let alpha = 0.5 * (1.0 - age / STREAK).clamp(0.0, 1.0);
            for r in [0.0, 0.5, 1.0] {
                gizmos.line(curve(k, x0, r), curve(k, x1, r), Color::srgba(1.0, 1.0, 1.0, alpha));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swings_go_from_one_side_across_to_the_other() {
        // Before the cut it's held out to the side it swings from, high;
        // through the middle on the way; out the other side, low, after.
        for side in [1.0f32, -1.0] {
            let (start, middle, end) = (blade(side, 0.0, 1.25), blade(side, 0.5, 1.25), blade(side, 1.0, 1.25));
            assert!(start.x * side > 0.8 && start.y > 0.2, "{side}: {start}");
            assert!(middle.distance(Vec3::NEG_Z) < 1e-4, "{side}: {middle}");
            assert!(end.x * side < -0.8 && end.y < -0.2, "{side}: {end}");
            // Set narrower, it starts and ends nearer the middle.
            let narrow = blade(side, 0.0, 0.5);
            assert!(narrow.angle_between(Vec3::NEG_Z) < start.angle_between(Vec3::NEG_Z) - 0.5 && (narrow.angle_between(Vec3::NEG_Z) - 0.5).abs() < 1e-3);
        }
        // (As wide as the setting says, by default as it always was, about.)
        assert!((PlayerSettings::default().sword_arc.to_radians() - 1.25).abs() < 0.01);
        for pace in [SWORD, HAMMER] {
            assert_eq!((pace.progress(0.0), pace.progress(pace.whole)), (0.0, 1.0));
            let half = pace.progress((pace.cut.0 + pace.cut.1) * 0.5);
            assert!(half > 0.4 && half < 0.6 && pace.cut.1 < pace.whole);
        }
        assert!(Held::REST.blade.is_normalized());
    }

    #[test]
    fn a_swing_goes_through_with_the_simulation_paused() {
        use bevy::ecs::system::RunSystemOnce;
        // The simulation paused (K), the player still goes about: a click
        // swings the sword all the way across and back to rest (it used to
        // start, with its whoosh, and hang there, again at every click).
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Left);
        w.insert_resource(mouse);
        w.insert_resource(GameState { menu_open: false, frozen: true, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Sword, ..default() });
        w.insert_resource(Player::default());
        let mut combat = Combat::default();
        combat.armed = true;
        w.insert_resource(combat);
        w.insert_resource(Swing::default());
        w.insert_resource(CollisionWorld::new(Vec::new(), 2.0));
        w.insert_resource(Props::default());
        w.insert_resource(Effects::default());
        w.insert_resource(Sfx::default());
        w.run_system_once(wield).unwrap();
        assert!(w.resource::<Swing>().swinging() && w.resource::<Swing>().t < 0.02);
        w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
        let (mut across, mut frames) = (0.0f32, 0);
        while w.resource::<Swing>().swinging() {
            w.run_system_once(wield).unwrap();
            across = across.max(w.resource::<Swing>().progress());
            frames += 1;
            assert!(frames < 60, "the swing never ends");
        }
        assert!(across > 0.99 && (frames as f32 / 60.0 - SWORD.whole).abs() < 0.05, "across {across} in {frames} frames");
        // With the menu up, it waits.
        let mut swing = w.resource_mut::<Swing>();
        swing.t = 0.1;
        w.resource_mut::<GameState>().menu_open = true;
        w.run_system_once(wield).unwrap();
        assert_eq!(w.resource::<Swing>().t, 0.1);
    }

    /// A world to swing in: the player at 0, 1, 0 looking down -z with
    /// `weapon`, the button held, over `tris`.
    fn arena(weapon: Weapon, tris: Vec<[Vec3; 3]>) -> World {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Left);
        w.insert_resource(mouse);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon, ..default() });
        let mut player = Player::default();
        player.pos = Vec3::new(0.0, 1.0, 0.0);
        w.insert_resource(player);
        let mut combat = Combat::default();
        combat.armed = true;
        w.insert_resource(combat);
        w.insert_resource(Swing::default());
        w.insert_resource(CollisionWorld::new(tris, 2.0));
        w.insert_resource(Props::default());
        w.insert_resource(Effects::default());
        w.insert_resource(Sfx::default());
        w
    }

    #[test]
    fn a_wall_stops_the_blade_which_springs_back_from_it() {
        use crate::combat::quad;
        use bevy::ecs::system::RunSystemOnce;
        // A wall a metre ahead: the blade meets it on the way across, and
        // from then on it's never seen further across than that, but back
        // towards the side it came from, and to rest.
        let p = Vec3::new;
        let mut w = arena(Weapon::Sword, quad(p(-9.0, -5.0, -1.0), p(9.0, -5.0, -1.0), p(9.0, 9.0, -1.0), p(-9.0, 9.0, -1.0)).to_vec());
        let (mut met, mut after) = (None, Vec::new());
        for _ in 0..60 {
            w.run_system_once(wield).unwrap();
            let s = w.resource::<Swing>();
            match (met, s.halt) {
                (None, Some((u, _))) => met = Some((u, s.side)),
                (Some(_), _) => after.push(held(s)),
                _ => {}
            }
            w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
        }
        let (u, side) = met.expect("met the wall");
        assert!(u > 0.0 && u < 0.5, "met it {u} of the way across");
        let there = blade(side, u, w.resource::<Swing>().arc);
        assert!(after[0].blade.angle_between(there) < 0.25, "{} just after meeting it at {there}", after[0].blade);
        // (How far out to the side it came from: no less than where it
        // stopped, for the next few frames, and more.)
        let out: Vec<f32> = after[..6].iter().map(|h| h.blade.x * side).collect();
        assert!(out.iter().all(|x| *x > there.x * side - 0.02), "it went on through: {out:?} from {}", there.x * side);
        assert!(out.iter().any(|x| *x > there.x * side + 0.05), "it never sprang back: {out:?} from {}", there.x * side);
        assert!(after.last().unwrap().blade.distance(Held::REST.blade) < 1e-4 && !w.resource::<Swing>().out());
    }

    #[test]
    fn a_blow_that_lands_holds_the_blade_back_and_the_hammer_is_slower_and_hits_harder() {
        use crate::enemies::{Brain, Species};
        use bevy::ecs::system::RunSystemOnce;
        // A walker just ahead, or no one: how long the swing takes, and what
        // it did to the walker.
        let swung = |weapon: Weapon, someone: bool| {
            let mut w = arena(weapon, Vec::new());
            let mut rng = crate::maze::Rng::new(3);
            let mut brain = Brain::new(Species::Walker, Vec3::new(0.0, 1.0, -1.3), 1.0, &mut rng);
            brain.health = 10_000.0;
            let walker = someone.then(|| w.spawn(Creature::bare(brain)).id());
            let mut frames = 0;
            loop {
                w.run_system_once(wield).unwrap();
                w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
                if !w.resource::<Swing>().swinging() {
                    break;
                }
                frames += 1;
                assert!(frames < 200, "the swing never ends");
            }
            (frames, walker.map_or(0.0, |e| 10_000.0 - w.get::<Creature>(e).unwrap().brain.health))
        };
        let (sword, hammer) = (swung(Weapon::Sword, true), swung(Weapon::Hammer, true));
        let (sword_air, hammer_air) = (swung(Weapon::Sword, false), swung(Weapon::Hammer, false));
        assert!(sword.1 > 0.0 && (hammer.1 / sword.1 - HAMMER_HURTS).abs() < 1e-3, "sword {} hammer {}", sword.1, hammer.1);
        assert!(sword.0 > sword_air.0 && sword.0 <= sword_air.0 + 3, "sword {} frames, {} through the air", sword.0, sword_air.0);
        assert!(hammer.0 > hammer_air.0 + 2 && hammer.0 <= hammer_air.0 + 5, "hammer {} frames, {} through the air", hammer.0, hammer_air.0);
        assert!(hammer_air.0 as f32 > sword_air.0 as f32 * 1.4, "hammer {} sword {}", hammer_air.0, sword_air.0);
    }

    #[test]
    fn swings_one_after_another_go_on_from_where_the_last_ended() {
        use bevy::ecs::system::RunSystemOnce;
        // The button held through three swings and let go: from frame to
        // frame the blade and the fist never jump (as they would, were each
        // swing begun from rest), and it all ends at rest.
        for weapon in [Weapon::Sword, Weapon::Hammer] {
            let mut w = arena(weapon, Vec::new());
            let (mut last, mut swings, mut side, mut frames) = (Held::REST, 0, 0.0, 0);
            while swings < 4 || w.resource::<Swing>().out() {
                w.resource_mut::<Combat>().cooldown -= 1.0 / 60.0;
                w.run_system_once(wield).unwrap();
                let s = w.resource::<Swing>();
                if s.side != side {
                    (side, swings) = (s.side, swings + 1);
                }
                if swings == 4 {
                    w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
                }
                let now = held(w.resource::<Swing>());
                let (turned, moved) = (now.blade.angle_between(last.blade), now.fist.distance(last.fist).max(now.hand.distance(last.hand) * 0.3));
                assert!(turned < 0.75 && moved < 0.07, "{weapon:?} frame {frames}: the blade turned {turned}, the fist went {moved}");
                last = now;
                frames += 1;
                assert!(frames < 600, "never done");
            }
            assert!(last.blade.distance(Held::REST.blade) < 1e-4 && last.fist == Held::REST.fist);
        }
    }

    #[test]
    fn a_swing_cuts_someone_standing_just_through_a_warp() {
        use crate::combat::door;
        use crate::enemies::{Brain, Species};
        use crate::procedural::warp::Warps;
        use bevy::ecs::system::RunSystemOnce;
        // An end stood 0.8 m in front of the eye, facing it; its twin 20 m
        // off facing along x, and a walker a step out of that: the blade
        // reaches through to it. Without the warp, nothing's in reach.
        for warped in [true, false] {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            let mut mouse = ButtonInput::<MouseButton>::default();
            mouse.press(MouseButton::Left);
            w.insert_resource(mouse);
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(PlayerSettings { weapon: Weapon::Sword, ..default() });
            let mut player = Player::default();
            player.pos = Vec3::new(0.0, 1.0, 0.0);
            let eye = player.eye();
            w.insert_resource(player);
            let mut combat = Combat::default();
            combat.armed = true;
            w.insert_resource(combat);
            w.insert_resource(Swing::default());
            let mut world = CollisionWorld::new(Vec::new(), 2.0);
            if warped {
                world.warps = Warps::with_pairs(&[(door(eye - Vec3::Z * 0.8, Vec3::Z), door(Vec3::new(20.0, eye.y, 0.0), Vec3::X))]);
            }
            w.insert_resource(world);
            w.insert_resource(Props::default());
            w.insert_resource(Effects::default());
            w.insert_resource(Sfx::default());
            let mut rng = crate::maze::Rng::new(3);
            let walker = w.spawn(Creature::bare(Brain::new(Species::Walker, Vec3::new(20.9, 1.0, 0.0), 1.0, &mut rng))).id();
            let full = w.get::<Creature>(walker).unwrap().brain.health;
            for _ in 0..30 {
                w.run_system_once(wield).unwrap();
            }
            let cut = w.get::<Creature>(walker).unwrap().brain.health < full;
            assert_eq!(cut, warped, "through a warp {warped}");
        }
    }

    #[test]
    fn the_hammer_knocks_harder_and_so_does_swinging_from_a_fast_vehicle() {
        let s = PlayerSettings::default();
        let mut p = Player::default();
        assert_eq!(force(Weapon::Sword, &s, &p), 1.0);
        assert_eq!(force(Weapon::Hammer, &s, &p), s.hammer_knock);
        // In a vehicle doing 20 m/s: twenty times as hard; crawling, as on foot.
        p.seat = Some(crate::vehicles::Vehicle::new(crate::vehicles::Kind::Sedan, Vec3::ZERO, Quat::IDENTITY).seat());
        p.vel = Vec3::new(0.0, 0.0, -20.0);
        assert_eq!(force(Weapon::Sword, &s, &p), 20.0);
        assert_eq!(force(Weapon::Hammer, &s, &p), 20.0 * s.hammer_knock);
        p.vel = Vec3::new(0.3, 0.0, 0.0);
        assert_eq!(force(Weapon::Sword, &s, &p), 1.0);
    }
}
