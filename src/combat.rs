//! The player's side of the fight: health, the gun and dying.
//!
//! The gun is hitscan along the crosshair, stopped by walls and cubes (which
//! it knocks about), drawn as a sprite at the bottom of the screen or as a
//! 3D model ([`crate::models`]); in third person the body holds it. Shots
//! wake up enemies nearby. Dying puts the player back at the start with full
//! health.

use bevy::audio::Volume;
use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};

use crate::collision::{CollisionWorld, closest_segments};
use crate::cubes::{Cubes, PhysicsSet};
use crate::enemies::{Enemy, EnemyAssets, EnemySet, Species, sound_at};
use crate::player::{AIM_HOLD, MoveMode, Player};
use crate::{CurrentWorld, GameState, PlayerSettings};

/// How far a shot carries.
const RANGE: f32 = 250.0;
/// Enemies this close hear a shot.
const EARSHOT: f32 = 14.0;
/// Height of the gun sprite, as a share of the window height.
const GUN_SIZE: f32 = 42.0;
/// How hard a shot knocks a cube, per point of damage (newton seconds).
const KNOCK: f32 = 0.6;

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
    cooldown: f32,
    /// The trigger has been let go since play resumed, so the click that
    /// closes the menu doesn't fire.
    armed: bool,
    hurt: bool,
}

impl Default for Combat {
    fn default() -> Self {
        Combat { health: 100.0, kills: 0, deaths: 0, flash: 0.0, died: 0.0, grace: 0.0, since_shot: 10.0, cooldown: 0.0, armed: false, hurt: false }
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
struct GunAssets {
    /// Idle, then the three frames of firing.
    frames: [Handle<Image>; 4],
    fire: Handle<AudioSource>,
    hurt: Handle<AudioSource>,
}

#[derive(Component)]
struct Gun {
    bob: f32,
    sway: f32,
}

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Combat>().add_systems(Startup, setup).add_systems(
            Update,
            (reset.run_if(resource_exists_and_changed::<CurrentWorld>), fire, suffer, show_gun).chain().after(EnemySet).after(PhysicsSet),
        );
    }
}

fn setup(mut commands: Commands, server: Res<AssetServer>) {
    let image = |path: &'static str| {
        server.load_builder().with_settings(|s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest()).load(path)
    };
    let frames = [image("fps/gun_idle.png"), image("fps/gun_fire_1.png"), image("fps/gun_fire_2.png"), image("fps/gun_fire_3.png")];
    commands.spawn((
        Gun { bob: 0.0, sway: 0.0 },
        ImageNode::new(frames[0].clone()),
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
    commands.insert_resource(GunAssets { frames, fire: server.load("sfx/gun_fire.ogg"), hurt: server.load("sfx/player_hurt.ogg") });
}

/// A new world: full health, fresh tallies.
fn reset(mut combat: ResMut<Combat>, settings: Res<PlayerSettings>) {
    *combat = Combat { health: settings.health, ..default() };
}

/// Distance along a shot from `from` (unit `dir`) to where it would hit an
/// enemy of `species` centred at `centre`.
fn hit_distance(from: Vec3, dir: Vec3, species: Species, centre: Vec3) -> Option<f32> {
    let r = species.size();
    let (a, b) = match species {
        Species::Walker => (centre - Vec3::Y * 0.55, centre + Vec3::Y * 0.55),
        Species::Fly => (centre, centre),
    };
    let (on_ray, on_body) = closest_segments(from, from + dir * RANGE, a, b);
    let d = on_ray.distance(on_body);
    (d <= r).then(|| ((on_ray - from).length() - (r * r - d * d).sqrt()).max(0.0))
}

/// Which of `targets` (species, centre) a shot hits first, if a wall doesn't
/// stop it: index and distance.
pub fn hitscan(world: &mut CollisionWorld, from: Vec3, dir: Vec3, targets: &[(Species, Vec3)]) -> Option<(usize, f32)> {
    let wall = world.raycast(from, from + dir * RANGE).map_or(RANGE, |(t, _)| t * RANGE);
    targets
        .iter()
        .enumerate()
        .filter_map(|(i, (species, c))| hit_distance(from, dir, *species, *c).filter(|t| *t < wall).map(|t| (i, t)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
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
    gun: Option<Res<GunAssets>>,
    enemy_assets: Option<Res<EnemyAssets>>,
    mut cubes: ResMut<Cubes>,
    mut enemies: Query<&mut Enemy>,
) {
    let dt = time.delta_secs();
    combat.cooldown -= dt;
    combat.since_shot += dt;
    let held = mouse.pressed(MouseButton::Left);
    if !game.aiming() || !settings.gun {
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
    let (Some(gun), Some(enemy_assets)) = (gun, enemy_assets) else { return };
    combat.cooldown = 1.0 / settings.fire_rate.max(0.1);
    combat.since_shot = 0.0;
    commands.spawn((AudioPlayer::new(gun.fire.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.6))));
    player.aim_hold = AIM_HOLD;

    let (eye, dir) = player.sight();
    let targets: Vec<(Species, Vec3)> =
        enemies.iter().filter(|e| e.brain.alive()).map(|e| (e.brain.species, e.brain.body.pos)).collect();
    let hit = hitscan(&mut world, eye, dir, &targets).map(|(i, _)| i);
    if hit.is_none()
        && let Some(wall) = world.ray(eye, eye + dir * RANGE)
        && let Some(cube) = wall.body
    {
        cubes.kick(cube, eye + dir * (RANGE * wall.t), dir * (KNOCK * settings.gun_damage));
    }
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
    gun: Option<Res<GunAssets>>,
    mut enemies: Query<&mut Enemy>,
) {
    let dt = time.delta_secs();
    combat.flash = (combat.flash - dt).max(0.0);
    combat.died = (combat.died - dt).max(0.0);
    combat.grace = (combat.grace - dt).max(0.0);
    if combat.hurt {
        combat.hurt = false;
        if let Some(gun) = &gun {
            commands.spawn((AudioPlayer::new(gun.hurt.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.8))));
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

/// The gun at the bottom of the screen: firing frames, a kick, and a bob
/// while walking.
#[allow(clippy::too_many_arguments)]
fn show_gun(
    time: Res<Time>,
    game: Res<GameState>,
    combat: Res<Combat>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    gun_assets: Option<Res<GunAssets>>,
    mut guns: Query<(&mut Gun, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    let (Some(assets), Ok((mut gun, mut image, mut node, mut visibility))) = (gun_assets, guns.single_mut()) else { return };
    let shown = settings.gun && !game.models && !player.third_person;
    *visibility = if shown { Visibility::Inherited } else { Visibility::Hidden };
    let t = combat.since_shot;
    let frame = if t < 0.05 {
        1
    } else if t < 0.1 {
        2
    } else if t < 0.17 {
        3
    } else {
        0
    };
    if image.image != assets.frames[frame] {
        image.image = assets.frames[frame].clone();
    }
    let dt = time.delta_secs();
    let speed = Vec2::new(player.vel.x, player.vel.z).length();
    let walking = player.mode == MoveMode::Walk && player.grounded && speed > 0.5;
    gun.bob += dt * speed * 1.3;
    // Ease the sway in and out rather than snapping.
    let target = if walking { 1.0 } else { 0.0 };
    gun.sway += (target - gun.sway) * (1.0 - (-8.0 * dt).exp());
    let kick = if t < 0.08 { 1.5 * (1.0 - t / 0.08) } else { 0.0 };
    node.margin.left = Val::Vh(-GUN_SIZE / 2.0 + gun.bob.sin() * 1.6 * gun.sway);
    node.bottom = Val::Vh(-(gun.bob * 2.0).cos().abs() * 1.2 * gun.sway - kick);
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
}
