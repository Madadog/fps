//! The bow. Holding left click draws it, all the way over the draw time;
//! letting go looses an arrow, the faster and the harder-hitting the
//! further it was drawn (barely drawn, the string's only let back). Arrows
//! fly in an arc, stop in the first creature they hit (through the head, a
//! headshot), left sticking out of it, and stick in whatever else they
//! meet, crates included, which they knock. While it's drawn, the javelin's aim guide shows where it
//! would fly (as the same setting says). They fall as the javelin does,
//! towards whatever's nearest.

use bevy::prelude::*;

use crate::input::{Action, Keys};
use crate::collision::CollisionWorld;
use crate::combat::{self, Combat, Weapon};
use crate::effects::{EffectGizmos, Effects, Struck};
use crate::enemies::{self, Creature, Side, Who};
use crate::javelin::{self, Flight, Owner, Throw};
use crate::models::ArrowLook;
use crate::player::{AIM_HOLD, Player};
use crate::props::{self, Props};
use crate::sfx::{Cry, Sfx, Sound};
use crate::{CurrentWorld, GameState, MazeEntity, PlayerSettings};

/// Drawn less than this (of the way), letting go doesn't shoot.
const LEAST: f32 = 0.15;
/// After a shot, the next arrow's on the string this long after (s).
const NOCK: f32 = 0.35;
/// The last of that, in which it's seen coming up onto the string (s).
const NOCKING: f32 = 0.2;
/// How hard arrows fall (m/s²): less than everything else, for a flat
/// flight.
pub const FALL: f32 = 11.0;
/// How long an arrow flies at most (s), and how many are left sticking out
/// of things (more, and the oldest go).
const FLIGHT: f32 = 10.0;
const STUCK_LIMIT: usize = 40;
/// How deep an arrow goes into what it sticks in (m), and into a creature
/// (from where its hitbox is met, wider than it is); how hard it knocks a
/// crate (newton seconds per m/s), and a creature it hits (m/s).
const SINK: f32 = 0.08;
const SINK_IN: f32 = 0.24;
const KNOCK: f32 = 0.25;
const SHOVE: f32 = 2.5;

/// The bow in hand.
#[derive(Resource)]
pub struct Bow {
    /// How far it's drawn (0 to 1).
    pub draw: f32,
    /// Since the last arrow left it (s), and how far it was drawn then.
    pub since_loose: f32,
    loosed: f32,
    /// The button's been let go since it came out (or the menu shut).
    armed: bool,
}

impl Default for Bow {
    fn default() -> Self {
        Bow { draw: 0.0, since_loose: 10.0, loosed: 0.0, armed: false }
    }
}

impl Bow {
    /// An arrow's on the string.
    pub fn nocked(&self) -> bool {
        self.since_loose >= NOCK
    }

    /// How far the next arrow's come onto the string (0: none yet; 1: on).
    pub fn nock(&self) -> f32 {
        ((self.since_loose - (NOCK - NOCKING)) / NOCKING).clamp(0.0, 1.0)
    }

    /// How far back the hand that draws is (0 to 1): with the string; and
    /// for a moment after it lets go, still where it did, then forward
    /// again for the next arrow.
    pub fn hand(&self) -> f32 {
        self.draw.max(released(self.loosed, self.since_loose))
    }

    /// How far the hand that draws is up at the string with the next arrow
    /// (0 to 1): bringing it, then letting go of it and away.
    pub fn nocking(&self) -> f32 {
        let (up, away) = (self.nock(), ((self.since_loose - NOCK) / NOCKING).clamp(0.0, 1.0));
        up * up * (3.0 - 2.0 * up) * (1.0 - away * away * (3.0 - 2.0 * away))
    }

    /// How fast an arrow leaves it drawn `draw` of the way, and how much it
    /// hurts.
    fn shot(draw: f32, settings: &PlayerSettings) -> (f32, f32) {
        (settings.bow_speed * (0.3 + 0.7 * draw), settings.bow_damage * (0.2 + 0.8 * draw))
    }
}

/// How far back the hand that loosed an arrow drawn `draw` of the way
/// still is, `since` seconds after.
pub fn released(draw: f32, since: f32) -> f32 {
    let x = ((since - 0.1) / 0.22).clamp(0.0, 1.0);
    draw * (1.0 - x * x * (3.0 - 2.0 * x))
}

/// An arrow in flight, and whose (how hard it hits).
#[derive(Component)]
pub struct Arrow {
    pos: Vec3,
    vel: Vec3,
    owner: Owner,
    age: f32,
}

/// An arrow loosed from `from` at `vel`, by `owner`.
pub fn launch(commands: &mut Commands, look: &ArrowLook, from: Vec3, vel: Vec3, owner: Owner) {
    let model = (Mesh3d(look.mesh.clone()), MeshMaterial3d(look.material.clone()));
    commands.spawn((MazeEntity, model, placed(from, vel), Arrow { pos: from, vel, owner, age: 0.0 }));
}

/// An arrow stuck in something.
#[derive(Component)]
pub struct Stuck {
    age: f32,
}

/// The arrow model with its tip at `tip`, pointing along `dir`.
fn placed(tip: Vec3, dir: Vec3) -> Transform {
    Transform::from_translation(tip).with_rotation(Quat::from_rotation_arc(Vec3::NEG_Z, dir.normalize_or(Vec3::NEG_Z)))
}

/// A new world: nothing drawn.
pub fn reset(mut bow: ResMut<Bow>) {
    *bow = Bow::default();
}

/// Drawing the bow and letting go.
#[allow(clippy::too_many_arguments)]
pub fn wield(
    mut commands: Commands,
    time: Res<Time>,
    keys: Keys,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    (mut bow, mut combat): (ResMut<Bow>, ResMut<Combat>),
    (look, world): (Option<Res<ArrowLook>>, Res<CollisionWorld>),
    mut sfx: ResMut<Sfx>,
) {
    let dt = time.delta_secs();
    let b = &mut *bow;
    b.since_loose += dt;
    let held = keys.pressed(Action::Fire) && game.aiming();
    if !game.aiming() || settings.weapon != Weapon::Bow {
        (b.armed, b.draw) = (false, 0.0);
        return;
    }
    b.armed |= !held;
    if held && b.armed && b.nocked() {
        if b.draw == 0.0 {
            sfx.play(Sound::BowDraw);
        }
        b.draw = (b.draw + dt / settings.bow_draw.max(0.05)).min(1.0);
        player.aim_hold = AIM_HOLD;
        return;
    }
    if b.draw <= 0.0 {
        return;
    }
    // Let go: an arrow, if it was drawn enough.
    let draw = std::mem::take(&mut b.draw);
    if draw < LEAST {
        return;
    }
    let (speed, damage) = Bow::shot(draw, &settings);
    let (eye, dir) = player.sight();
    let vel = dir * speed + player.vel * 0.5;
    if let Some(look) = &look {
        // (From a little ahead of the eye, so it isn't seen inside the head:
        // beyond a warp stood at, if that's in between.)
        let (from, vel) = combat::sent_from(&world.warps, eye, eye + dir * 0.4, vel);
        launch(&mut commands, look, from, vel, Owner { by: Who::Player, side: Side::Ally, damage });
    }
    (b.since_loose, b.loosed) = (0.0, draw);
    combat.since_shot = 0.0;
    player.aim_hold = AIM_HOLD;
    sfx.cue(Sound::BowLoose, None, 0.6 + 0.4 * draw, 1.15 - 0.2 * draw);
}

/// Arrows in flight: falling as they go, into the first they meet that
/// they'd hurt (the player's: creatures not on the player's side; a
/// creature's: those against its side, the player too), or stuck in
/// whatever else.
#[allow(clippy::too_many_arguments)]
pub fn fly(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
    mut cubes: ResMut<Props>,
    (mut effects, mut sfx, mut combat): (ResMut<Effects>, ResMut<Sfx>, ResMut<Combat>),
    mut player: ResMut<Player>,
    mut arrows: Query<(Entity, &mut Arrow, &mut Transform), Without<Stuck>>,
    mut stuck: Query<(Entity, &mut Stuck)>,
    mut creatures: Query<(Entity, &mut Creature)>,
    (rigs, places): (Query<&crate::models::Rig>, Query<&GlobalTransform>),
) {
    if !game.simulating() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let floor = current.map_or(f32::NEG_INFINITY, |c| c.fall_limit());
    let mut boxes = Vec::new();
    if !arrows.is_empty() {
        boxes.push(enemies::Hitbox::player(&player));
        for (entity, c) in &creatures {
            if c.brain.alive() {
                c.brain.hitboxes(Who::Creature(entity), &mut boxes);
            }
        }
    }
    'arrows: for (entity, mut arrow, mut tf) in &mut arrows {
        // (Taken along by a warp's end that went over it since the frame
        // before.)
        if let Some((pos, vel, _)) = combat::swept(&world.warps, arrow.pos, arrow.vel) {
            (arrow.pos, arrow.vel) = (pos, vel);
        }
        let a = arrow.pos;
        // (Down as the world pulls where it is.)
        arrow.vel += crate::effects::pulled(&world.pull, a, FALL) * dt;
        let b = a + arrow.vel * dt;
        arrow.age += dt;
        let (dir, length) = ((b - a).normalize_or(Vec3::NEG_Z), a.distance(b));
        let owner = arrow.owner;
        let mine = owner.by == Who::Player;
        // Leg by leg through the warps it goes into: into the first thing
        // on any of them, as it's going there.
        let legs = world.warps.legs(a, b);
        for (n, leg) in legs.iter().enumerate() {
            let (a, dir, vel) = (leg.from, combat::along(&leg.map, dir), combat::carried(&world.warps, legs.as_slice(), n, arrow.vel));
            let length = if legs.len() == 1 { length } else { leg.length() };
            let wall = world.ray_breaking(a, leg.to, vel * 0.2);
            let reach = wall.map_or(length, |w| w.t * length);
            if let Some((h, d)) = enemies::first_hit(&boxes, (owner.side.firing(settings.friendly_fire), owner.by), a, dir, reach) {
                if h.who == Who::Player {
                    combat.hurt(owner.damage);
                    player.vel += dir * SHOVE;
                    player.struck(a + dir * d, dir * SHOVE, dir * SHOVE);
                    sfx.at(Sound::SwordHit, a + dir * d);
                }
                if let Who::Creature(e) = h.who
                    && let Ok((_, mut c)) = creatures.get_mut(e)
                {
                    let times = c.brain.head_hit(h.part, a, dir, settings.headshot);
                    if times > 1.0 && mine {
                        sfx.play(Sound::Headshot);
                    }
                    if c.brain.wound(h.part, owner.damage * times, owner.by) && mine {
                        combat.kills += 1;
                    }
                    c.brain.struck(a + dir * d, dir, owner.damage * times, dir * SHOVE);
                    sfx.cry(c.brain.species, Cry::Hurt, c.brain.body.pos, 1.0);
                    sfx.at(Sound::SwordHit, a + dir * d);
                }
                effects.impact(a + dir * d, -dir, dir, Struck::Creature(h.side), false);
                // Left sticking out of whichever part of it that was, to go
                // about with it (its model's, if that's what's shown).
                let rest = placed(a + dir * (d + SINK_IN), dir);
                let part = match h.who {
                    Who::Creature(e) if game.models => rigs.get(e).ok().and_then(|rig| rig.part_near(rest.translation, &places)),
                    _ => None,
                };
                match part {
                    Some((part, place)) => {
                        let local = GlobalTransform::from(rest).reparented_to(&place);
                        commands.entity(entity).remove::<Arrow>().insert((local, Stuck { age: 0.0 }, ChildOf(part)));
                    }
                    None => commands.entity(entity).despawn(),
                }
                continue 'arrows;
            }
            let Some(hit) = wall else { continue };
            // Into the wall (or a crate, which it goes along with).
            let tip = a + dir * reach;
            let normal = if hit.normal.dot(dir) > 0.0 { -hit.normal } else { hit.normal };
            effects.impact(tip, normal, dir, hit.body.map_or(Struck::Wall, Struck::Prop), false);
            sfx.cue(Sound::JavelinStick, Some(tip), 0.5, 1.35);
            let rest = placed(tip + dir * SINK, dir);
            let prop = hit.body.filter(|k| (*k as usize) < cubes.count());
            match prop.and_then(|k| Some((k, world.boxes().get(k as usize)?, cubes.entity(k)?))) {
                Some((k, obb, cube)) => {
                    cubes.kick(k, tip, vel * KNOCK);
                    cubes.harm(k, tip, vel * 0.1, owner.damage);
                    let local = props::local(obb, rest);
                    commands.entity(entity).remove::<Arrow>().insert((local, Stuck { age: 0.0 }, ChildOf(cube)));
                }
                // (A vehicle takes it and drives off: the arrow just falls
                // away.)
                None if let Some(k) = hit.body => {
                    cubes.dent(k, tip, owner.damage * 0.5);
                    commands.entity(entity).despawn();
                }
                None => {
                    cubes.harm_world(hit.tri, tip, vel * 0.1, owner.damage);
                    commands.entity(entity).remove::<Arrow>().insert((rest, Stuck { age: 0.0 }));
                }
            }
            continue 'arrows;
        }
        // On from the end of the last leg, going as it goes there.
        arrow.vel = combat::carried(&world.warps, legs.as_slice(), legs.len() - 1, arrow.vel);
        let b = legs.last().to;
        arrow.pos = b;
        if b.y < floor || arrow.age > FLIGHT {
            commands.entity(entity).despawn();
            continue;
        }
        *tf = placed(b, arrow.vel);
    }
    let mut ages: Vec<(f32, Entity)> = Vec::new();
    for (entity, mut s) in &mut stuck {
        s.age += dt;
        ages.push((s.age, entity));
    }
    if ages.len() > STUCK_LIMIT {
        ages.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, entity) in &ages[..ages.len() - STUCK_LIMIT] {
            commands.entity(*entity).try_despawn();
        }
    }
}

/// Drawn, where the arrow would fly (the javelin's guide, as set).
pub fn guide(
    mut gizmos: Gizmos<EffectGizmos>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    bow: Res<Bow>,
    player: Res<Player>,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
) {
    if !game.playing() || !settings.javelin_guide || settings.weapon != Weapon::Bow || bow.draw < LEAST {
        return;
    }
    let (eye, dir) = player.sight();
    let throw = Throw { origin: eye, vel: dir * Bow::shot(bow.draw, &settings).0, gravity: FALL };
    let floor = current.map_or(f32::NEG_INFINITY, |c| c.fall_limit());
    let flight = Flight::new(&mut world, throw, floor);
    javelin::draw_onward(&mut gizmos, &mut world, &flight, 3.0, floor);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawn_further_they_fly_faster_and_hit_harder() {
        let s = PlayerSettings::default();
        let (slow, weak) = Bow::shot(LEAST, &s);
        let (fast, hard) = Bow::shot(1.0, &s);
        assert!(slow < fast * 0.5 && weak < hard * 0.4, "{slow} {fast} {weak} {hard}");
        assert_eq!((fast, hard), (s.bow_speed, s.bow_damage));
    }

    #[test]
    fn the_hand_that_draws_stays_back_a_moment_then_brings_the_next_arrow() {
        let mut b = Bow { draw: 0.0, since_loose: 0.0, loosed: 0.8, armed: true };
        // Just let go: still where it drew to, no arrow on the string yet.
        assert!((b.hand(), b.nock(), b.nocking()) == (0.8, 0.0, 0.0) && !b.nocked());
        // Then forward, and up with the next arrow, on the string at NOCK;
        // and away again after.
        let mut hands = Vec::new();
        for k in 1..=40 {
            b.since_loose = k as f32 * 0.02;
            hands.push((b.hand(), b.nock(), b.nocking()));
            assert_eq!(b.nocked(), b.since_loose >= NOCK);
            assert_eq!(b.nock() >= 1.0, b.nocked(), "{}", b.since_loose);
        }
        assert!(hands.windows(2).all(|w| w[1].0 <= w[0].0 && w[1].1 >= w[0].1), "{hands:?}");
        assert!(hands.iter().all(|h| h.1 < 1.0 || h.0 == 0.0), "forward by the time the next arrow's on: {hands:?}");
        assert!(hands.iter().any(|h| h.2 > 0.95) && hands.last().unwrap().2 == 0.0, "{hands:?}");
        // Drawing again, the hand's with the string.
        b.draw = 0.3;
        assert_eq!(b.hand(), 0.3);
    }

    /// An arrow of the player's from `from` at `vel` flown through `world`
    /// for at most `frames`: where it was each frame, and where it's stuck
    /// (its model's tip), if it is.
    fn flown(world: CollisionWorld, from: Vec3, vel: Vec3, frames: usize) -> (Vec<Vec3>, Option<Vec3>) {
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(world);
        w.insert_resource(Props::default());
        w.insert_resource(Effects::default());
        w.insert_resource(Sfx::default());
        w.insert_resource(Combat::default());
        let mut player = Player::default();
        player.pos = Vec3::new(0.0, 500.0, 0.0);
        w.insert_resource(player);
        let owner = Owner { by: Who::Player, side: Side::Ally, damage: 30.0 };
        let e = w.spawn((Arrow { pos: from, vel, owner, age: 0.0 }, Transform::default())).id();
        let mut path = Vec::new();
        for _ in 0..frames {
            w.run_system_once(fly).unwrap();
            match w.get::<Arrow>(e) {
                Some(arrow) => path.push(arrow.pos),
                None => return (path, w.get::<Stuck>(e).and(w.get::<Transform>(e)).map(|tf| tf.translation)),
            }
        }
        (path, None)
    }

    #[test]
    fn an_arrow_into_a_warp_flies_on_out_of_its_twin_and_sticks_in_what_is_there() {
        use crate::combat::{door, quad};
        use crate::procedural::warp::Warps;
        // In at an end stood at x = 6 (a wall just behind it), out of its
        // twin at z = 40 facing up z, into a wall at z = 50.
        let p = Vec3::new;
        let mut tris = quad(p(-100.0, 0.0, -100.0), p(-100.0, 0.0, 100.0), p(100.0, 0.0, 100.0), p(100.0, 0.0, -100.0)).to_vec();
        tris.extend(quad(p(6.3, 0.0, -10.0), p(6.3, 0.0, 10.0), p(6.3, 6.0, 10.0), p(6.3, 6.0, -10.0)));
        tris.extend(quad(p(-10.0, 0.0, 50.0), p(10.0, 0.0, 50.0), p(10.0, 6.0, 50.0), p(-10.0, 6.0, 50.0)));
        let world = || CollisionWorld::new(tris.clone(), 2.0);
        let mut warped = world();
        warped.warps = Warps::with_pairs(&[(door(p(6.0, 1.5, 0.0), Vec3::NEG_X), door(p(0.0, 1.5, 40.0), Vec3::Z))]);
        let (path, stuck) = flown(warped, p(0.0, 1.5, 0.2), p(40.0, 1.0, 0.0), 120);
        let k = path.iter().position(|a| a.z > 30.0).expect("went through");
        assert!(path[k - 1].x < 6.0 && path[k].distance(p(-0.2, path[k].y, 40.0)) < 0.7, "{} then {}", path[k - 1], path[k]);
        // On the far side going up z, as fast as it was going along x, and
        // falling on as before.
        let dt = 1.0 / 60.0;
        let (before, after) = ((path[k - 1] - path[k - 2]) / dt, (path[k + 2] - path[k + 1]) / dt);
        assert!((after.z - before.x).abs() < 1e-2 && after.x.abs() < 1e-3 && after.y < before.y, "{before} then {after}");
        assert!(stuck.is_some_and(|at| (at.z - 50.0 - SINK).abs() < 0.02 && (at.x + 0.2).abs() < 1e-3), "stuck at {stuck:?}");
        // With no warp, in the wall behind the end; and with the pair far
        // off, every step to the last bit as with none.
        let plain = flown(world(), p(0.0, 1.5, 0.2), p(40.0, 1.0, 0.0), 120);
        assert!(plain.1.is_some_and(|at| (at.x - 6.3 - SINK).abs() < 0.02), "stuck at {:?}", plain.1);
        let mut far = world();
        far.warps = Warps::with_pairs(&[(door(p(60.0, 1.5, 0.0), Vec3::NEG_X), door(p(0.0, 1.5, -60.0), Vec3::Z))]);
        assert_eq!(flown(far, p(0.0, 1.5, 0.2), p(40.0, 1.0, 0.0), 120), plain);
    }

    #[test]
    fn an_arrow_loosed_at_a_warp_right_in_front_of_the_face_starts_beyond_it() {
        use crate::combat::door;
        use crate::procedural::warp::Warps;
        use bevy::ecs::system::RunSystemOnce;
        // An end stood 0.2 m in front of the eye (the arrow's let go of 0.4
        // m out), its twin 20 m off facing along x: the arrow starts out of
        // the twin, going along x. Without it, where it always did.
        for warped in [false, true] {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            w.insert_resource(ButtonInput::<MouseButton>::default());
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(PlayerSettings { weapon: Weapon::Bow, ..default() });
            let mut player = Player::default();
            player.pos = Vec3::new(0.0, 1.0, 0.0);
            let (eye, dir) = player.sight();
            w.insert_resource(player);
            w.insert_resource(Bow::default());
            w.insert_resource(Combat::default());
            w.insert_resource(ArrowLook { mesh: Handle::default(), material: Handle::default() });
            w.insert_resource(Sfx::default());
            let mut world = CollisionWorld::new(Vec::new(), 2.0);
            if warped {
                world.warps = Warps::with_pairs(&[(door(eye + dir * 0.2, -dir), door(Vec3::new(20.0, eye.y, 0.0), Vec3::X))]);
            }
            w.insert_resource(world);
            // Let go of, drawn, and let go again.
            w.run_system_once(wield).unwrap();
            w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
            for _ in 0..60 {
                w.run_system_once(wield).unwrap();
            }
            w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Left);
            w.run_system_once(wield).unwrap();
            let arrows: Vec<(Vec3, Vec3)> = w.query::<&Arrow>().iter(&w).map(|a| (a.pos, a.vel)).collect();
            assert_eq!(arrows.len(), 1);
            let (pos, vel) = arrows[0];
            match warped {
                true => assert!(pos.distance(Vec3::new(20.2, eye.y, 0.0)) < 0.01 && vel.normalize().distance(Vec3::X) < 1e-4, "{pos} {vel}"),
                false => assert!(pos == eye + dir * 0.4 && vel.normalize().distance(dir) < 1e-4, "{pos} {vel}"),
            }
        }
    }

    #[test]
    fn arrows_loosed_round_a_little_planetoid_stick_in_it_further_round() {
        // Along the ground of a ball 10 m round: falling towards it all the
        // way, it sticks in it past its side, further round than anything
        // falling straight down could; loosed under it, it falls up into it.
        let (_, stuck) = flown(crate::effects::ball_world(10.0, None), Vec3::new(0.0, 11.5, 0.0), Vec3::new(11.0, 3.0, 0.0), 600);
        assert!(stuck.is_some_and(|at| (at.length() - 10.0).abs() < 0.15 && at.y < 0.0), "stuck at {stuck:?}");
        let (_, stuck) = flown(crate::effects::ball_world(10.0, None), Vec3::new(0.2, -11.5, 0.0), Vec3::ZERO, 600);
        assert!(stuck.is_some_and(|at| at.y > -10.05 && at.y < -9.8), "stuck at {stuck:?}");
        // Over level ground, every step as it always was.
        let floor = vec![[Vec3::new(-50.0, 0.0, -50.0), Vec3::new(-50.0, 0.0, 50.0), Vec3::new(50.0, 0.0, 50.0)]];
        let (mut pos, mut vel) = (Vec3::new(-40.0, 2.0, 20.0), Vec3::new(30.0, 3.0, -8.0));
        let (path, stuck) = flown(CollisionWorld::new(floor, 2.0), pos, vel, 120);
        let dt = 1.0 / 60.0;
        for p in &path {
            vel.y -= FALL * dt;
            pos += vel * dt;
            assert_eq!(*p, pos);
        }
        assert!(path.len() > 30 && stuck.is_some_and(|at| at.y.abs() < 0.1), "{} steps, stuck at {stuck:?}", path.len());
    }
}
