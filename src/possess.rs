//! Taking over a creature and driving it from afar: P (or right click with
//! the spawn menu's "Possess" tool) on one under the crosshair, however far
//! off. Then it's driven as the player's own body is in third person: the
//! mouse swings the view round it, and the keys move it by the view (Shift
//! faster, Space jumps, or climbs if it flies, C goes down): it turns to go
//! where they point, no faster than it can, and keeps facing as it was
//! when they're let go. Left click makes it attack as its kind does, at
//! the crosshair, turning it to where the view looks for a moment (a blow
//! is wound up first, as it does of itself: [`Brain::pilot`]); right click
//! does its kind's special move (a brute charges, a hopper leaps, a turtle
//! pulls into its shell...: [`Species::special`]). The view follows behind
//! it. The player's own body stands where it was, the weapon put away, and
//! can still be hurt (killed, it comes back to life at the start, and the
//! driving goes on). P again comes back; so does the creature dying.

use bevy::prelude::*;

use crate::input::{Action, Keys};
use crate::collision::CollisionWorld;
use crate::combat::{Weapon, WeaponSet};
use crate::enemies::{Creature, CreatureSet, Hitbox, Pilot, Side, Species, Who, first_hit};
use crate::hands::Hands;
use crate::player::{self, MoveInput, Player, PlayerSet};
use crate::sfx::{Sfx, Sound};
use crate::spawn::{SpawnSettings, Spawnable};
use crate::{GameState, MainCamera, PlayerSettings};

/// How far off a creature can be taken over (m), and how far the
/// crosshair reaches while driving one.
const REACH: f32 = 150.0;

/// Who's being driven, and how.
#[derive(Resource, Default)]
pub struct Possession {
    pub creature: Option<Entity>,
    pub species: Option<Species>,
    pub controls: Pilot,
    /// The weapon put away meanwhile.
    stowed: Weapon,
    /// Why taking over didn't work, for a moment.
    pub note: Option<(String, f32)>,
    /// How far behind it the view is.
    boom: f32,
    /// Its frame was coming round after a warp as the view last followed
    /// it ([`follow`]).
    righting: bool,
}

pub struct PossessPlugin;

impl Plugin for PossessPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Possession>()
            .add_systems(Update, take.after(PlayerSet).before(CreatureSet))
            .add_systems(Update, follow.after(CreatureSet).before(WeaponSet).before(player::ViewSet));
    }
}

/// Back in the player's own body: the view looking where it looked, in
/// the body's own frame now rather than the creature's.
fn release(p: &mut Possession, player: &mut Player, settings: &mut PlayerSettings) {
    if p.creature.take().is_some() && settings.weapon == Weapon::Empty {
        settings.weapon = p.stowed;
    }
    (p.species, p.righting) = (None, false);
    if player.puppet && player.driven != player.frame {
        let look = player.look_rotation() * Vec3::NEG_Z;
        player.yaw = player.frame.yaw(look);
        player.pitch = player.frame.rise(look).clamp(-1.0, 1.0).asin().clamp(-1.55, 1.55);
    }
    player.puppet = false;
}

/// P (or the tool): taking over what's under the crosshair, or coming back;
/// while driving, the controls.
#[allow(clippy::too_many_arguments)]
fn take(
    time: Res<Time>,
    keys: Keys,
    game: Res<GameState>,
    (mut settings, spawn, hands): (ResMut<PlayerSettings>, Res<SpawnSettings>, Res<Hands>),
    mut player: ResMut<Player>,
    mut possession: ResMut<Possession>,
    mut world: ResMut<CollisionWorld>,
    creatures: Query<(Entity, &Creature)>,
    mut sfx: ResMut<Sfx>,
) {
    let p = &mut *possession;
    if let Some((_, left)) = &mut p.note {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            p.note = None;
        }
    }
    // The one driven died or went. (The player dying doesn't stop it: the
    // body comes back to life at the start meanwhile.)
    let gone = p.creature.is_some_and(|e| creatures.get(e).map_or(true, |(_, c)| !c.brain.alive()));
    if gone || player.seat.is_some() {
        release(p, &mut player, &mut settings);
    }
    if !game.playing() {
        p.controls = Pilot::default();
        return;
    }
    let right = game.aiming() && keys.just_pressed(Action::Alt);
    // (Driving one, right click is its special move.)
    let button = crate::spawn::button(&settings, &player);
    let tool = spawn.chosen == Spawnable::Possess && p.creature.is_none() && crate::spawn::button_free(&game, &settings, p) && keys.just_pressed(button);
    if (keys.just_pressed(Action::Possess) || tool) && player.free.is_some() {
        p.note = Some((crate::input::worded("Bring the free camera back first ({free_cam})"), 2.0));
    } else if (keys.just_pressed(Action::Possess) || tool) && !player.limp && !player.dead {
        if p.creature.is_some() {
            release(p, &mut player, &mut settings);
            sfx.play(Sound::GravityDrop);
        } else if hands.full() {
            p.note = Some(("Put down what you're carrying first".to_string(), 2.0));
        } else if player.seat.is_none() {
            let (eye, dir) = player.sight();
            // (Not one in a vehicle: it's driving.)
            let mut boxes: Vec<Hitbox> = Vec::new();
            for (e, c) in &creatures {
                if c.brain.alive() && !c.brain.in_vehicle() {
                    c.brain.hitboxes(Who::Creature(e), &mut boxes);
                }
            }
            // (Short of a warp's end, too: what's straight on behind one
            // isn't what's seen there.)
            let wall = world.ray(eye, eye + dir * REACH).map(|h| h.t).or_else(|| world.warps.stop(eye, eye + dir * REACH)).map_or(REACH, |t| t * REACH);
            match first_hit(&boxes, (Side::None, Who::Player), eye, dir, wall) {
                Some((Hitbox { who: Who::Creature(e), .. }, _)) => {
                    p.creature = Some(e);
                    p.species = creatures.get(e).ok().map(|(_, c)| c.brain.species);
                    p.stowed = settings.weapon;
                    settings.weapon = Weapon::Empty;
                    player.puppet = true;
                    // Facing the way it does (in its frame).
                    if let Ok((_, c)) = creatures.get(e) {
                        (player.yaw, player.driven) = (c.brain.body.yaw, c.brain.body.frame);
                    }
                    sfx.play(Sound::GravityGrab);
                }
                _ => p.note = Some(("No creature there".to_string(), 2.0)),
            }
        }
    }
    let Some(e) = p.creature else { return };
    // Took up a weapon: that's for the player's own hands.
    if settings.weapon != Weapon::Empty {
        settings.weapon = Weapon::Empty;
    }
    // (The view's yaw and pitch are in the creature's frame, which turns
    // as it goes.)
    if let Ok((_, c)) = creatures.get(e) {
        player.driven = c.brain.body.frame;
    }
    let input = MoveInput {
        dir: Vec2::new(keys.axis(Action::Right, Action::Left), keys.axis(Action::Forward, Action::Back)),
        sprint: keys.pressed(Action::Sprint),
        up: keys.pressed(Action::Jump),
        down: keys.pressed(Action::Walk) || keys.pressed(Action::Crouch),
        jump: keys.just_pressed(Action::Jump),
        ..default()
    };
    // Where the crosshair points (past the creature itself): on a wall, or
    // on whoever's in front of it (the player's own body too).
    let (eye, dir) = player.sight();
    let from = creatures.get(e).map_or(eye, |(_, c)| {
        let past = (c.brain.body.pos - eye).dot(dir).max(0.0) + c.brain.species.size() * 0.5;
        eye + dir * past
    });
    let wall = world.ray(from, from + dir * REACH).map_or(REACH, |h| REACH * h.t);
    let mut boxes = vec![Hitbox::player(&player)];
    for (other, c) in creatures.iter().filter(|(other, c)| *other != e && c.brain.alive()) {
        c.brain.hitboxes(Who::Creature(other), &mut boxes);
    }
    let aim = from + dir * first_hit(&boxes, (Side::None, Who::Creature(e)), from, dir, wall).map_or(wall, |(_, t)| t);
    let attack = game.aiming() && keys.pressed(Action::Fire);
    let special = game.aiming() && right;
    p.controls = Pilot { input, yaw: player.yaw, pitch: player.pitch, attack, special, aim };
}

/// The view behind the creature being driven, over its head, keeping walls
/// off the lens. With warps about, where it really is: the line from the
/// creature's middle (which decides which side of a warp it's on) up over
/// its head and back to the camera followed through whatever warps that
/// goes into ([`player::along`]), and the rays keeping walls off the lens
/// too; and the crosshair's line goes on from the pivot so
/// ([`Player::pivot_through`]).
fn follow(
    time: Res<Time>,
    mut possession: ResMut<Possession>,
    mut player: ResMut<Player>,
    mut world: ResMut<CollisionWorld>,
    creatures: Query<&Creature>,
    mut cameras: Query<&mut Transform, With<MainCamera>>,
) {
    let Some(c) = possession.creature.and_then(|e| creatures.get(e).ok()) else { return };
    let b = &c.brain;
    let size = b.species.size();
    // (Off what a centipede's on, whichever way up that is: under a
    // ceiling, below it; anything else, its own up.)
    let up = b.stood();
    // (From its middle: where its eye would be were it not through a warp
    // its middle isn't, and on from there.)
    let eye = if b.body.through.is_some() { b.body.own_eye() } else { b.eye() };
    let (pivot, map) = player::along(&world, b.body.pos, eye + up * (0.3 + size * 0.15), None);
    // (Its frame as it is now it's moved: the view's angles are in it, so
    // through a warp the view turns as it's turned. Coming round after
    // one, it keeps its own line of sight by its own angles
    // ([`player::keep_upright`]), which aren't the view's: the view's are
    // worked out again here to keep the view's.)
    if possession.righting && player.driven != b.body.frame {
        let look = player.look_rotation() * Vec3::NEG_Z;
        player.yaw = b.body.frame.yaw(look);
        player.pitch = b.body.frame.rise(look).clamp(-1.0, 1.0).asin().clamp(-1.55, 1.55);
    }
    possession.righting = b.body.righting;
    player.driven = b.body.frame;
    let own = player.look_rotation();
    let look = map.map_or(own, |m| m.rot(own));
    let room = player::boom(&mut world, pivot, look, 2.5 + size * 1.2);
    let ease = 1.0 - (-6.0 * time.delta_secs()).exp();
    // (Closing in at once, easing back out.)
    let was = possession.boom;
    let boom = if room < was { room } else { was + (room - was) * ease };
    possession.boom = boom;
    let (at, camera) = player::along(&world, pivot, pivot + look * Vec3::Z * boom, map);
    let p = &mut *player;
    (p.boom, p.pivot, p.pivot_through) = (boom, pivot, map);
    for mut t in &mut cameras {
        t.translation = at;
        t.rotation = camera.map_or(own, |m| m.rot(own));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::procedural::pull::Frame;
    use crate::procedural::warp::{Gate, Warps, facing};
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn the_view_round_a_creature_driven_through_a_warp_stays_turned_as_its_frame_comes_round() {
        // Driven through a warp whose ends face different ways, a creature
        // comes out with its frame turned as the warp turns it and the view
        // with it; the frame comes round upright in the steps after, the
        // creature keeping its line of sight by its own angles. The view's
        // angles were left as they were: the view swung back the way it
        // had looked before the warp a frame after coming out, and the
        // creature, steered by it, went off that way.
        let half = Vec2::new(0.7, 1.1);
        let (a, b) = (Gate::new(Vec3::new(0.0, 1.1, 5.0), facing(Vec3::NEG_Z, Vec3::Y, Vec3::Z), half), Gate::new(Vec3::new(20.0, 1.1, 0.0), facing(Vec3::X, Vec3::Y, Vec3::Z), half));
        let m = Warps::with_pairs(&[(a, b)]).map(0);
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        w.insert_resource(CollisionWorld::new(vec![[at(-50.0, -50.0), at(50.0, 50.0), at(50.0, -50.0)], [at(-50.0, -50.0), at(-50.0, 50.0), at(50.0, 50.0)]], 2.0));
        let driven = w.spawn(Creature::bare(crate::enemies::Brain::new(Species::Walker, Vec3::new(21.0, 0.85, 0.0), 1.0, &mut crate::maze::Rng::new(1)))).id();
        w.insert_resource(Possession { creature: Some(driven), ..default() });
        let mut player = Player::default();
        (player.puppet, player.yaw, player.pitch) = (true, 0.3, -0.2);
        let before = player.look_rotation() * Vec3::NEG_Z;
        w.insert_resource(player);
        let look = |w: &World| w.resource::<Player>().look_rotation() * Vec3::NEG_Z;
        let step = |w: &mut World, frame: Frame, righting: bool| {
            let mut c = w.get_mut::<Creature>(driven).unwrap();
            (c.brain.body.frame, c.brain.body.righting) = (frame, righting);
            w.run_system_once(follow).unwrap();
        };
        // Out of the warp, its frame turned; upright again; and after.
        let turned = m.frame(Frame::LEVEL);
        assert!(turned != Frame::LEVEL && m.dir(before).distance(before) > 0.5);
        for (frame, righting) in [(turned, true), (Frame::LEVEL, false), (Frame::LEVEL, false)] {
            step(&mut w, frame, righting);
            assert!(look(&w).distance(m.dir(before)) < 1e-4, "righting {righting}: looks {}, not {}", look(&w), m.dir(before));
        }
        // (A frame that turns as it goes, on a world that's round: the
        // view's angles stay as they are in it.)
        let (yaw, pitch) = (w.resource::<Player>().yaw, w.resource::<Player>().pitch);
        let mut tipped = Frame::LEVEL;
        tipped.snap(Vec3::new(0.3, 1.0, 0.0).normalize());
        step(&mut w, tipped, false);
        let p = w.resource::<Player>();
        assert!(p.driven == tipped && (p.yaw, p.pitch) == (yaw, pitch), "{} {}", p.yaw, p.pitch);
    }

    #[test]
    fn a_creature_straight_on_behind_a_warps_end_is_not_taken_over_through_it() {
        // The one taken over is the first on the plain line from the eye,
        // as far as the first wall, and a plain line says nothing's there
        // at a warp's open end: with an end stood in the open before the
        // player and a creature behind it, P took that one over, unseen
        // (what's seen there is what's beyond the other end).
        for warp in [false, true] {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(KeyCode::KeyP);
            w.insert_resource(keys);
            w.insert_resource(GameState { menu_open: false, ..default() });
            w.insert_resource(PlayerSettings { weapon: Weapon::Empty, ..default() });
            w.init_resource::<SpawnSettings>();
            w.init_resource::<Hands>();
            w.init_resource::<Possession>();
            w.insert_resource(Sfx::default());
            let mut player = Player::default();
            (player.pos, player.mode) = (Vec3::new(0.0, 0.85, 3.0), player::MoveMode::Walk);
            let (eye, ahead) = player.sight();
            w.insert_resource(player);
            let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
            let mut world = CollisionWorld::new(vec![[at(-50.0, -50.0), at(50.0, 50.0), at(50.0, -50.0)], [at(-50.0, -50.0), at(-50.0, 50.0), at(50.0, 50.0)]], 2.0);
            if warp {
                // (An end 2 m before the eye, facing it; the other 20 m
                // east.)
                let half = Vec2::new(0.7, 1.1);
                let (door, out) = (Gate::new(eye + ahead * 2.0, facing(-ahead, Vec3::Y, Vec3::NEG_Z), half), Gate::new(Vec3::new(20.0, 1.2, 0.0), facing(Vec3::X, Vec3::Y, Vec3::NEG_Z), half));
                world.warps = Warps::with_pairs(&[(door, out)]);
            }
            w.insert_resource(world);
            let walker = w.spawn(Creature::bare(crate::enemies::Brain::new(Species::Walker, Vec3::new(0.0, 0.85, 3.0) + ahead * 5.0, 1.0, &mut crate::maze::Rng::new(1)))).id();
            w.run_system_once(take).unwrap();
            let (p, player) = (w.resource::<Possession>(), w.resource::<Player>());
            match warp {
                false => assert!(p.creature == Some(walker) && player.puppet, "nothing between: {:?}", p.creature),
                true => assert!(p.creature.is_none() && !player.puppet && p.note.is_some(), "behind a warp's end: {:?}", p.creature),
            }
        }
    }
}
