//! The sword, and the hammer, swung the same way. Left click swings it
//! across in front, from one side to the other, and back again the next
//! time; holding the button keeps it going. The blade (or the hammer's
//! head) sweeps a slanting arc out to the sword's reach, through whoever is
//! in it: each is cut once a swing (through the head, as a headshot) and
//! knocked on the way it goes. Crates it meets are knocked aside, and a
//! wall stops it with a clang and sparks. The hammer knocks them all so
//! many times as hard (a setting: ten).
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

/// A whole swing, from raising the blade to the end of the follow-through
/// (s); the part of it in which it cuts; and the pause before the next.
pub const SWING: f32 = 0.34;
pub const CUT: (f32, f32) = (0.06, 0.2);
const PAUSE: f32 = 0.05;
/// How far either side of the crosshair the blade sweeps (radians), and how
/// far the arc slants (high on the side it starts from).
const ARC: f32 = 1.25;
const SLANT: f32 = 0.4;
/// How hard a cut throws the one cut (m/s), and knocks a crate (newton
/// seconds); and the most it throws anyone, however hard it's swung (m/s).
const THROW: f32 = 5.0;
const KNOCK: f32 = 30.0;
const THROW_LIMIT: f32 = 300.0;

/// The sword in hand.
#[derive(Resource)]
pub struct Swing {
    /// Since the last swing began (s).
    pub t: f32,
    /// Which way it went: from the right (1) or from the left (-1).
    pub side: f32,
    /// How far through the cut it got last frame (0 to 1).
    done: f32,
    /// Those cut this swing (and which segment, of a centipede).
    struck: Vec<(Who, usize)>,
    /// It has met a wall (and stopped there) or a crate this swing.
    stopped: bool,
    knocked: Vec<u32>,
}

impl Default for Swing {
    fn default() -> Self {
        Swing { t: 10.0, side: -1.0, done: 1.0, struck: Vec::new(), stopped: false, knocked: Vec::new() }
    }
}

impl Swing {
    /// Swinging just now.
    pub fn swinging(&self) -> bool {
        self.t < SWING
    }

    /// How far through its arc the blade is (0 to 1), `t` seconds into a
    /// swing: still raised before the cut, all the way across after it.
    pub fn progress(t: f32) -> f32 {
        let u = ((t - CUT.0) / (CUT.1 - CUT.0)).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    }
}

/// Which way the blade points (from the eye, in the view's own frame:
/// -z ahead) `u` of the way through a swing from `side`: from out to that
/// side and high, across the middle, out to the other side and low.
pub fn blade(side: f32, u: f32) -> Vec3 {
    let across = side * ARC * (2.0 * u - 1.0);
    Quat::from_rotation_z(side * SLANT) * (Quat::from_rotation_y(across) * Vec3::NEG_Z)
}

/// Which way the blade's held at rest (in the view's frame): up, ahead,
/// leaning in a little.
pub const REST: Vec3 = Vec3::new(-0.22, 0.72, -0.66);

/// Which way the blade points in hand (in the view's frame) as `swing`
/// goes: at rest, raised out to the side, sweeping across, and back.
pub fn held(swing: &Swing) -> Vec3 {
    let rest = REST.normalize();
    let t = swing.t;
    if !swing.swinging() {
        return rest;
    }
    let ease = |x: f32| x * x * (3.0 - 2.0 * x);
    if t < CUT.0 {
        rest.slerp(blade(swing.side, 0.0), ease(t / CUT.0))
    } else if t <= CUT.1 {
        blade(swing.side, Swing::progress(t))
    } else {
        blade(swing.side, 1.0).slerp(rest, ease((t - CUT.1) / (SWING - CUT.1)))
    }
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
    s.t += dt;
    let weapon = settings.weapon;
    if !weapon.swung() {
        s.t = s.t.max(SWING);
        return;
    }
    let hammer = weapon == Weapon::Hammer;
    // A new swing, the other way from the last.
    let held = mouse.pressed(MouseButton::Left) && game.aiming();
    if combat.trigger(game.aiming(), held) {
        combat.cooldown = SWING + PAUSE;
        combat.since_shot = 0.0;
        player.aim_hold = AIM_HOLD;
        (s.t, s.side, s.done, s.stopped) = (0.0, -s.side, 0.0, false);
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
    let u = Swing::progress(s.t);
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
        let dir = look * blade(s.side, at);
        // Which way the blade's moving there: across, towards the other side.
        let sweep = (look * blade(s.side, (at + 0.02).min(1.0)) - look * blade(s.side, (at - 0.02).max(0.0))).normalize_or(dir);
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
                if c.brain.wound(h.part, settings.sword_damage * times, Who::Player) {
                    combat.kills += 1;
                }
                let throw = ((sweep * 0.6 + flat).normalize_or(flat) + lift).normalize_or(flat) * (THROW * force).min(THROW_LIMIT);
                c.brain.struck(eye + dir * d, dir, settings.sword_damage * times, throw);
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
                    s.stopped = true;
                    break 'sweep;
                }
            }
            break;
        }
    }
    s.done = u;
}

/// The blade's edge through the air: a fading streak along where its tip
/// has been this swing.
pub fn trail(mut gizmos: Gizmos<EffectGizmos>, game: Res<GameState>, settings: Res<PlayerSettings>, swing: Res<Swing>, player: Res<Player>) {
    if !game.playing() || !settings.weapon.swung() || !swing.swinging() || player.third_person {
        return;
    }
    let u = Swing::progress(swing.t);
    let fade = 1.0 - ((swing.t - CUT.1) / (SWING - CUT.1)).clamp(0.0, 1.0);
    if u <= 0.0 || fade <= 0.0 {
        return;
    }
    let (eye, _) = player.sight();
    let look = player.look_rotation();
    // Close to the eye, as the blade is seen held: the streak's where its
    // edge goes across the view.
    let from = (u - 0.45).max(0.0);
    let n = 10;
    let point = |k: usize, r: f32| eye + look * (blade(swing.side, from + (u - from) * k as f32 / n as f32) * r);
    for k in 0..n {
        let alpha = fade * 0.45 * (k + 1) as f32 / n as f32;
        for r in [0.55, 0.62, 0.7] {
            gizmos.line(point(k, r), point(k + 1, r), Color::srgba(1.0, 1.0, 1.0, alpha));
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
            let (start, middle, end) = (blade(side, 0.0), blade(side, 0.5), blade(side, 1.0));
            assert!(start.x * side > 0.8 && start.y > 0.2, "{side}: {start}");
            assert!(middle.distance(Vec3::NEG_Z) < 1e-4, "{side}: {middle}");
            assert!(end.x * side < -0.8 && end.y < -0.2, "{side}: {end}");
        }
        assert_eq!((Swing::progress(0.0), Swing::progress(SWING)), (0.0, 1.0));
        assert!(Swing::progress((CUT.0 + CUT.1) * 0.5) > 0.4 && Swing::progress((CUT.0 + CUT.1) * 0.5) < 0.6);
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
            across = across.max(Swing::progress(w.resource::<Swing>().t));
            frames += 1;
            assert!(frames < 60, "the swing never ends");
        }
        assert!(across > 0.99 && (frames as f32 / 60.0 - SWING).abs() < 0.05, "across {across} in {frames} frames");
        // With the menu up, it waits.
        let mut swing = w.resource_mut::<Swing>();
        swing.t = 0.1;
        w.resource_mut::<GameState>().menu_open = true;
        w.run_system_once(wield).unwrap();
        assert_eq!(w.resource::<Swing>().t, 0.1);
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
