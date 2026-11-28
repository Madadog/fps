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
    p.species = None;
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
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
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
    let right = game.aiming() && mouse.just_pressed(MouseButton::Right);
    // (Driving one, right click is its special move.)
    let tool = spawn.chosen == Spawnable::Possess && right && p.creature.is_none() && !settings.weapon.uses_right_click();
    if (keys.just_pressed(KeyCode::KeyP) || tool) && player.free.is_some() {
        p.note = Some(("Bring the free camera back first (L)".to_string(), 2.0));
    } else if (keys.just_pressed(KeyCode::KeyP) || tool) && !player.limp && !player.dead {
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
            let wall = world.ray(eye, eye + dir * REACH).map_or(REACH, |h| h.t * REACH);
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
    let pressed = |k: &[KeyCode]| keys.any_pressed(k.iter().copied());
    let axis = |plus: &[KeyCode], minus: &[KeyCode]| pressed(plus) as u8 as f32 - pressed(minus) as u8 as f32;
    let input = MoveInput {
        dir: Vec2::new(axis(&[KeyCode::KeyD, KeyCode::ArrowRight], &[KeyCode::KeyA, KeyCode::ArrowLeft]), axis(&[KeyCode::KeyW, KeyCode::ArrowUp], &[KeyCode::KeyS, KeyCode::ArrowDown])),
        sprint: pressed(&[KeyCode::ShiftLeft, KeyCode::ShiftRight]),
        up: keys.pressed(KeyCode::Space),
        down: pressed(&[KeyCode::KeyC, KeyCode::ControlLeft, KeyCode::ControlRight]),
        jump: keys.just_pressed(KeyCode::Space),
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
    let attack = game.aiming() && mouse.pressed(MouseButton::Left);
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
    let up = if b.species == Species::Centipede { b.up } else { b.body.up() };
    // (From its middle: where its eye would be were it not through a warp
    // its middle isn't, and on from there.)
    let eye = if b.body.through.is_some() { b.body.own_eye() } else { b.eye() };
    let (pivot, map) = player::along(&world, b.body.pos, eye + up * (0.3 + size * 0.15), None);
    // (Its frame as it is now it's moved.)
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
