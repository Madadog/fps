//! The player's side of the fight: health, weapons and dying.
//!
//! The scroll wheel picks what's in hand: nothing, the gun or the javelin
//! ([`crate::javelin`]). The gun is hitscan along the crosshair, stopped by
//! walls and cubes (which it knocks about), and leaves a line along the shot
//! and a hole and a burst of sparks where it hits ([`crate::effects`]).
//! Weapons are drawn as sprites at the bottom of the screen or as 3D models
//! ([`crate::models`]); in third person the body holds them. Shots wake up
//! enemies nearby. Dying puts the player back at the start with full health.

use bevy::audio::Volume;
use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};

use crate::collision::{CollisionWorld, closest_segments};
use crate::cubes::{Cubes, PhysicsSet};
use crate::effects::{Effects, Struck};
use crate::enemies::{Enemy, EnemyAssets, EnemySet, Species, sound_at};
use crate::javelin::{self, Quiver};
use crate::models;
use crate::player::{AIM_HOLD, MoveMode, Player};
use crate::{CurrentWorld, GameState, PlayerSettings};

/// How far a shot carries.
const RANGE: f32 = 250.0;
/// Enemies this close hear a shot.
const EARSHOT: f32 = 14.0;
/// Height of the weapon sprites, as a share of the window height.
const GUN_SIZE: f32 = 42.0;
/// How hard a shot knocks a cube, per point of damage (newton seconds).
const KNOCK: f32 = 0.6;
/// How long a weapon takes to come up into view after a change (s).
const RAISE: f32 = 0.18;
/// Scrolling this many pixels (on a touchpad) changes weapon once.
const SCROLL_STEP: f32 = 40.0;

/// What's in hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Weapon {
    Empty,
    #[default]
    Gun,
    Javelin,
}

impl Weapon {
    pub const ALL: [Weapon; 3] = [Weapon::Empty, Weapon::Gun, Weapon::Javelin];

    pub fn name(self) -> &'static str {
        match self {
            Weapon::Empty => "Empty",
            Weapon::Gun => "Gun",
            Weapon::Javelin => "Javelin",
        }
    }

    /// `steps` further along the list (back if negative), round and round.
    pub fn cycle(self, steps: i32) -> Weapon {
        let n = Weapon::ALL.len() as i32;
        let i = Weapon::ALL.iter().position(|w| *w == self).unwrap_or(0) as i32;
        Weapon::ALL[(i + steps).rem_euclid(n) as usize]
    }
}

#[derive(Resource)]
pub struct Combat {
    pub health: f32,
    pub kills: u32,
    pub deaths: u32,
    /// Red flash after being hit, fading.
    pub flash: f32,
    /// Time left showing that the player died.
    pub died: f32,
    /// Untouchable for a moment after coming back to life.
    pub grace: f32,
    /// Since the last shot, for the gun's animation.
    pub since_shot: f32,
    /// What was in hand last frame, and how long ago that changed.
    pub weapon: Weapon,
    pub since_switch: f32,
    cooldown: f32,
    /// The trigger has been let go since play resumed (or the gun came out),
    /// so the click that closes the menu doesn't fire.
    armed: bool,
    hurt: bool,
}

impl Default for Combat {
    fn default() -> Self {
        Combat {
            health: 100.0,
            kills: 0,
            deaths: 0,
            flash: 0.0,
            died: 0.0,
            grace: 0.0,
            since_shot: 10.0,
            weapon: Weapon::default(),
            since_switch: 10.0,
            cooldown: 0.0,
            armed: false,
            hurt: false,
        }
    }
}

impl Combat {
    pub fn hurt(&mut self, damage: f32) {
        if damage <= 0.0 || self.health <= 0.0 || self.grace > 0.0 {
            return;
        }
        self.health -= damage;
        self.flash = 0.5;
        self.hurt = true;
    }
}

#[derive(Resource)]
struct WeaponAssets {
    /// The gun: idle, then the three frames of firing.
    gun: [Handle<Image>; 4],
    /// The javelin: in hand, three frames of throwing it (the hand empty),
    /// then four of riding one.
    javelin: [Handle<Image>; 8],
    fire: Handle<AudioSource>,
    hurt: Handle<AudioSource>,
}

/// The weapon sprite at the bottom of the screen.
#[derive(Component)]
struct Held {
    bob: f32,
    sway: f32,
    time: f32,
}

/// Choosing, firing and throwing weapons, once everyone has moved and the
/// cubes have taken their step. The models and the effects come after.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct WeaponSet;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Combat>().add_systems(Startup, setup).add_systems(
            Update,
            (
                (reset, javelin::reset).run_if(resource_exists_and_changed::<CurrentWorld>),
                switch_weapon,
                fire,
                javelin::wield,
                javelin::fly,
                suffer,
                show_weapon,
            )
                .chain()
                .in_set(WeaponSet)
                .after(EnemySet)
                .after(PhysicsSet),
        );
    }
}

fn setup(mut commands: Commands, server: Res<AssetServer>) {
    let image = |path: String| -> Handle<Image> {
        server.load_builder().with_settings(|s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest()).load(path)
    };
    let gun = ["idle", "fire_1", "fire_2", "fire_3"].map(|f| image(format!("fps/gun_{f}.png")));
    let javelin = ["idle", "throw_1", "throw_2", "throw_3", "slingshot_1", "slingshot_2", "slingshot_3", "slingshot_4"]
        .map(|f| image(format!("fps/javelin_{f}.png")));
    commands.spawn((
        Held { bob: 0.0, sway: 0.0, time: 0.0 },
        ImageNode::new(gun[0].clone()),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Vh(GUN_SIZE),
            height: Val::Vh(GUN_SIZE),
            left: Val::Percent(50.0),
            bottom: Val::Px(0.0),
            margin: UiRect::left(Val::Vh(-GUN_SIZE / 2.0)),
            ..default()
        },
    ));
    let (fire, hurt) = (server.load("sfx/gun_fire.ogg"), server.load("sfx/player_hurt.ogg"));
    commands.insert_resource(WeaponAssets { gun, javelin, fire, hurt });
}

/// A new world: full health, fresh tallies.
fn reset(mut combat: ResMut<Combat>, settings: Res<PlayerSettings>) {
    *combat = Combat { health: settings.health, weapon: settings.weapon, ..default() };
}

/// The scroll wheel goes through the weapons: down to the next, up to the
/// one before. Not while riding a javelin (it's in hand).
fn switch_weapon(
    time: Res<Time>,
    scroll: Res<AccumulatedMouseScroll>,
    game: Res<GameState>,
    player: Res<Player>,
    mut settings: ResMut<PlayerSettings>,
    mut combat: ResMut<Combat>,
    mut wheel: Local<f32>,
) {
    combat.since_switch += time.delta_secs();
    if game.aiming() && player.sling.is_none() {
        *wheel += match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / SCROLL_STEP,
        };
        let steps = wheel.trunc();
        if steps != 0.0 {
            *wheel -= steps;
            let next = settings.weapon.cycle(-steps as i32);
            settings.weapon = next;
        }
    } else {
        *wheel = 0.0;
    }
    // Changed here or in the menu: the new one comes up, and the trigger
    // has to be let go first.
    if settings.weapon != combat.weapon {
        combat.weapon = settings.weapon;
        combat.since_switch = 0.0;
        combat.armed = false;
    }
}

/// Distance along the segment `from → to` to where it would hit an enemy of
/// `species` centred at `centre`, if it does.
pub fn hit_along(from: Vec3, to: Vec3, species: Species, centre: Vec3) -> Option<f32> {
    let r = species.size();
    let (a, b) = match species {
        Species::Walker => (centre - Vec3::Y * 0.55, centre + Vec3::Y * 0.55),
        Species::Fly => (centre, centre),
    };
    let (on_ray, on_body) = closest_segments(from, to, a, b);
    let d = on_ray.distance(on_body);
    (d <= r).then(|| ((on_ray - from).length() - (r * r - d * d).sqrt()).max(0.0))
}

/// Which of `targets` (species, centre) a shot from `from` along `dir` hits
/// first within `reach`: index and distance.
fn nearest_target(from: Vec3, dir: Vec3, targets: &[(Species, Vec3)], reach: f32) -> Option<(usize, f32)> {
    targets
        .iter()
        .enumerate()
        .filter_map(|(i, (species, c))| hit_along(from, from + dir * RANGE, *species, *c).filter(|t| *t < reach).map(|t| (i, t)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Which of `targets` (species, centre) a shot hits first, if a wall doesn't
/// stop it: index and distance.
#[cfg(test)]
fn hitscan(world: &mut CollisionWorld, from: Vec3, dir: Vec3, targets: &[(Species, Vec3)]) -> Option<(usize, f32)> {
    let wall = world.raycast(from, from + dir * RANGE).map_or(RANGE, |(t, _)| t * RANGE);
    nearest_target(from, dir, targets, wall)
}

/// Where the gun on show has its muzzle, for the line along a shot at
/// `target`: the sprite's or the model's in first person (at rest), or the
/// body's held up at the target in third person.
fn muzzle(player: &Player, models: bool, fov: f32, target: Vec3) -> Vec3 {
    if player.third_person {
        return models::avatar_muzzle(player, target);
    }
    let at = if models {
        models::gun_muzzle(fov)
    } else {
        // In line with where the sprite's muzzle shows on the screen.
        let k = (fov.to_radians() * 0.5).tan();
        Vec3::new(0.236 * k, -0.554 * k, -1.0) * 0.4
    };
    player.eye() + player.look_rotation() * at
}

#[allow(clippy::too_many_arguments)]
fn fire(
    mut commands: Commands,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    cursor: Single<&CursorOptions>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    mut combat: ResMut<Combat>,
    mut world: ResMut<CollisionWorld>,
    assets: Option<Res<WeaponAssets>>,
    enemy_assets: Option<Res<EnemyAssets>>,
    mut cubes: ResMut<Cubes>,
    mut effects: ResMut<Effects>,
    mut enemies: Query<&mut Enemy>,
) {
    let dt = time.delta_secs();
    combat.cooldown -= dt;
    combat.since_shot += dt;
    let held = mouse.pressed(MouseButton::Left);
    if !game.aiming() || settings.weapon != Weapon::Gun {
        combat.armed = false;
        return;
    }
    if !held {
        combat.armed = true;
    }
    let grabbed = cursor.grab_mode != CursorGrabMode::None;
    if !(held && combat.armed && grabbed && combat.cooldown <= 0.0) {
        return;
    }
    let (Some(assets), Some(enemy_assets)) = (assets, enemy_assets) else { return };
    combat.cooldown = 1.0 / settings.fire_rate.max(0.1);
    combat.since_shot = 0.0;
    commands.spawn((AudioPlayer::new(assets.fire.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.6))));
    player.aim_hold = AIM_HOLD;

    let (eye, dir) = player.sight();
    let targets: Vec<(Species, Vec3)> =
        enemies.iter().filter(|e| e.brain.alive()).map(|e| (e.brain.species, e.brain.body.pos)).collect();
    let wall = world.ray(eye, eye + dir * RANGE);
    let reach = wall.map_or(RANGE, |w| w.t * RANGE);
    let hit = nearest_target(eye, dir, &targets, reach);
    let end = eye + dir * hit.map_or(reach, |(_, t)| t);
    effects.tracer(muzzle(&player, game.models, settings.fov, end), end);
    match (hit, wall) {
        (Some(_), _) => effects.impact(end, -dir, dir, Struck::Enemy, false),
        (None, Some(wall)) => {
            // The side seen (a 2D maze's floor is two-faced).
            let normal = if wall.normal.dot(dir) > 0.0 { -wall.normal } else { wall.normal };
            if let Some(cube) = wall.body {
                cubes.kick(cube, end, dir * (KNOCK * settings.gun_damage));
            }
            effects.impact(end, normal, dir, wall.body.map_or(Struck::Wall, Struck::Cube), true);
        }
        (None, None) => {}
    }
    let hit = hit.map(|(i, _)| i);
    for (i, mut enemy) in enemies.iter_mut().filter(|e| e.brain.alive()).enumerate() {
        let b = &mut enemy.brain;
        if Some(i) == hit {
            if b.wound(settings.gun_damage) {
                combat.kills += 1;
            }
            commands.spawn(sound_at(&enemy_assets.hurt[b.species as usize], b.body.pos, 1.0));
        } else if b.body.pos.distance(player.pos) < EARSHOT {
            b.alert();
        }
    }
}

/// Getting hurt, and dying.
#[allow(clippy::too_many_arguments)]
fn suffer(
    mut commands: Commands,
    time: Res<Time>,
    mut combat: ResMut<Combat>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    current: Option<Res<CurrentWorld>>,
    assets: Option<Res<WeaponAssets>>,
    mut enemies: Query<&mut Enemy>,
) {
    let dt = time.delta_secs();
    combat.flash = (combat.flash - dt).max(0.0);
    combat.died = (combat.died - dt).max(0.0);
    combat.grace = (combat.grace - dt).max(0.0);
    if combat.hurt {
        combat.hurt = false;
        if let Some(assets) = &assets {
            commands.spawn((AudioPlayer::new(assets.hurt.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.8))));
        }
    }
    combat.health = combat.health.min(settings.health);
    if combat.health > 0.0 {
        return;
    }
    // Back to the start with full health, and the hunt is off. Anything
    // lurking at the start goes back where it came from.
    combat.deaths += 1;
    combat.died = 2.5;
    combat.grace = 3.0;
    combat.health = settings.health;
    let Some(current) = current else { return };
    player.place(current.cell_eye(current.start()), current.start_facing());
    let start = player.pos;
    for mut enemy in &mut enemies {
        if enemy.brain.body.pos.distance(start) < 15.0 {
            enemy.brain.send_home();
        } else {
            enemy.brain.calm();
        }
    }
}

/// Which javelin sprite shows, how far it has dropped out of view (a share
/// of its height) and how much it shakes: riding one, it judders; thrown,
/// the hand follows through and drops away until the next one comes up.
fn javelin_look(q: &Quiver) -> (usize, f32, f32) {
    if let Some(ride) = q.ride {
        return (4 + (ride * 14.0) as usize % 4, 0.0, 1.0);
    }
    let t = q.since_throw;
    if q.reload > 0.0 || t < 0.2 {
        let frame = if t < 0.05 { 1 } else if t < 0.1 { 2 } else { 3 };
        return (frame, ((t - 0.2) / 0.15).clamp(0.0, 1.0), 0.0);
    }
    (0, (1.0 - q.since_ready / 0.15).clamp(0.0, 1.0).powi(2), 0.0)
}

/// The weapon at the bottom of the screen: the gun's firing frames and kick,
/// the javelin's throwing and riding, a bob while walking, and coming up
/// into view after a change.
#[allow(clippy::too_many_arguments)]
fn show_weapon(
    time: Res<Time>,
    game: Res<GameState>,
    combat: Res<Combat>,
    quiver: Res<Quiver>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    assets: Option<Res<WeaponAssets>>,
    mut sprites: Query<(&mut Held, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    let (Some(assets), Ok((mut held, mut image, mut node, mut visibility))) = (assets, sprites.single_mut()) else { return };
    let shown = settings.weapon != Weapon::Empty && !game.models && !player.third_person;
    visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    if !shown {
        return;
    }
    let t = combat.since_shot;
    let (frame, drop, kick, shake) = match settings.weapon {
        Weapon::Javelin => {
            let (frame, drop, shake) = javelin_look(&quiver);
            (&assets.javelin[frame], drop, 0.0, shake)
        }
        _ => {
            let frame = if t < 0.05 {
                1
            } else if t < 0.1 {
                2
            } else if t < 0.17 {
                3
            } else {
                0
            };
            (&assets.gun[frame], 0.0, if t < 0.08 { 1.5 * (1.0 - t / 0.08) } else { 0.0 }, 0.0)
        }
    };
    if image.image != *frame {
        image.image = frame.clone();
    }
    let dt = time.delta_secs();
    held.time += dt;
    let speed = Vec2::new(player.vel.x, player.vel.z).length();
    let walking = player.mode == MoveMode::Walk && player.grounded && speed > 0.5;
    held.bob += dt * speed * 1.3;
    // Ease the sway in and out rather than snapping.
    let target = if walking { 1.0 } else { 0.0 };
    held.sway += (target - held.sway) * (1.0 - (-8.0 * dt).exp());
    let raise = (combat.since_switch / RAISE).min(1.0);
    let drop = drop.max((1.0 - raise).powi(2));
    let jitter = Vec2::new((held.time * 71.0).sin(), (held.time * 53.0).cos()) * 0.35 * shake;
    node.margin.left = Val::Vh(-GUN_SIZE / 2.0 + held.bob.sin() * 1.6 * held.sway + jitter.x);
    node.bottom = Val::Vh(-(held.bob * 2.0).cos().abs() * 1.2 * held.sway - kick - drop * GUN_SIZE + jitter.y);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall_world() -> CollisionWorld {
        // A wall across x = 5, 3 m high and 10 m wide.
        let (a, b, c, d) = (Vec3::new(5.0, 0.0, -5.0), Vec3::new(5.0, 0.0, 5.0), Vec3::new(5.0, 3.0, 5.0), Vec3::new(5.0, 3.0, -5.0));
        CollisionWorld::new(vec![[a, b, c], [a, c, d]], 1.0)
    }

    #[test]
    fn shots_hit_the_nearest_enemy_in_front_of_walls() {
        let mut world = wall_world();
        let from = Vec3::new(0.0, 1.5, 0.0);
        let targets = [(Species::Walker, Vec3::new(8.0, 1.0, 0.0)), (Species::Fly, Vec3::new(3.0, 1.5, 0.2)), (Species::Walker, Vec3::new(2.0, 1.0, 3.0))];
        // Through the fly, not the walker behind the wall or the one to the side.
        assert_eq!(hitscan(&mut world, from, Vec3::X, &targets).map(|h| h.0), Some(1));
        // The walker behind the wall is safe even with nothing else about.
        assert_eq!(hitscan(&mut world, from, Vec3::X, &targets[..1]), None);
        // Over the wall it isn't.
        let up = Vec3::new(8.0, 1.0, 0.0) - Vec3::new(0.0, 9.0, 0.0);
        assert_eq!(hitscan(&mut world, Vec3::new(0.0, 9.0, 0.0), up.normalize(), &targets[..1]).map(|h| h.0), Some(0));
        // A walker is tall: aiming at its head still hits.
        let head = Vec3::new(2.0, 1.75, 3.0) - from;
        assert_eq!(hitscan(&mut world, from, head.normalize(), &targets[2..]).map(|h| h.0), Some(0));
    }

    #[test]
    fn the_scroll_wheel_goes_round_the_weapons() {
        assert_eq!(Weapon::Empty.cycle(1), Weapon::Gun);
        assert_eq!(Weapon::Gun.cycle(1), Weapon::Javelin);
        assert_eq!(Weapon::Javelin.cycle(1), Weapon::Empty);
        assert_eq!(Weapon::Empty.cycle(-1), Weapon::Javelin);
        assert_eq!(Weapon::Gun.cycle(-4), Weapon::Empty);
        assert_eq!(Weapon::Javelin.cycle(3), Weapon::Javelin);
    }
}
