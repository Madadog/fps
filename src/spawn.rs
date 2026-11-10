//! The spawn menu (Q): pick something and it appears where the crosshair
//! points, if there's room for it. Creatures come as enemies or allies, and
//! walkers, flies and ghosts with a weapon if one is picked (ghosts carry
//! energy balls otherwise). While the menu is open
//! a wireframe shows where; right click while playing spawns another of the
//! last thing picked, and holding it keeps spawning, four a second (unless
//! the javelin or energy balls are in hand: right click rides the one and
//! calls back the other). Vehicles appear on the ground, facing the way
//! the view does. Spawned things go with the world, or with the menu's
//! "Remove" button.

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};

use crate::collision::{CollisionWorld, Obb, closest_segment_box, depenetrate};
use crate::combat::Weapon;
use crate::cubes::{self, CubeAssets, PhysicsSet};
use crate::enemies::{self, Brain, CreatureAssets, CreatureRng, EnemySettings, SEGMENT, Side, Species};
use crate::physics;
use crate::player::{HALF, MoveMode, Player, RADIUS};
use crate::vehicles::{self, Kind, Vehicle, VehicleAssets};
use crate::{CurrentWorld, GameState, PlayerSettings};

/// How far away things can be put.
const REACH: f32 = 60.0;
/// Holding right click spawns this many a second.
const REPEAT: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spawnable {
    Cube = 0,
    Walker = 1,
    Fly = 2,
    Centipede = 3,
    Ghost = 4,
    Motorcycle = 5,
    Sedan = 6,
    Jeep = 7,
    Helicopter = 8,
}

impl Spawnable {
    pub const ALL: [Spawnable; 9] = [
        Spawnable::Cube,
        Spawnable::Walker,
        Spawnable::Fly,
        Spawnable::Centipede,
        Spawnable::Ghost,
        Spawnable::Motorcycle,
        Spawnable::Sedan,
        Spawnable::Jeep,
        Spawnable::Helicopter,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Spawnable::Cube => "Cube",
            Spawnable::Walker => "Walker",
            Spawnable::Fly => "Fly",
            Spawnable::Centipede => "Centipede",
            Spawnable::Ghost => "Ghost",
            kind => kind.vehicle().map_or("", Kind::name),
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Spawnable::Cube => "a wooden crate: push it, stack it, stand on it",
            Spawnable::Walker => "sees what it's after, then chases it",
            Spawnable::Fly => "hears what's near, flies over walls",
            Spawnable::Centipede => "a head and its segments: kill one in the middle and it splits in two",
            Spawnable::Ghost => "throws energy balls, keeping its distance",
            Spawnable::Motorcycle => "quick, and leans into turns (E to get on)",
            Spawnable::Sedan => "fast on the flat (E to get in; Space: handbrake)",
            Spawnable::Jeep => "big wheels for rough ground and slopes",
            Spawnable::Helicopter => "Space up, C down; the rotor needs a moment to spin up",
        }
    }

    /// The vehicle it is, if it is one.
    pub fn vehicle(self) -> Option<Kind> {
        match self {
            Spawnable::Motorcycle => Some(Kind::Motorcycle),
            Spawnable::Sedan => Some(Kind::Sedan),
            Spawnable::Jeep => Some(Kind::Jeep),
            Spawnable::Helicopter => Some(Kind::Helicopter),
            _ => None,
        }
    }

    /// The creature it is, if it is one.
    pub fn species(self) -> Option<Species> {
        match self {
            Spawnable::Cube | Spawnable::Motorcycle | Spawnable::Sedan | Spawnable::Jeep | Spawnable::Helicopter => None,
            Spawnable::Walker => Some(Species::Walker),
            Spawnable::Fly => Some(Species::Fly),
            Spawnable::Centipede => Some(Species::Centipede),
            Spawnable::Ghost => Some(Species::Ghost),
        }
    }
}

#[derive(Resource)]
pub struct SpawnSettings {
    /// What right click spawns.
    pub chosen: Spawnable,
    /// Side of new cubes, in metres.
    pub cube_size: f32,
    /// Which side new creatures are on, what walkers and flies carry, and
    /// how many segments centipedes have.
    pub side: Side,
    pub weapon: Weapon,
    pub length: usize,
    /// Spawn this now (set by the menu).
    pub request: Option<Spawnable>,
    /// Remove everything spawned (set by the menu).
    pub clear: bool,
    /// What the pointer is over in the menu: previewed instead of `chosen`.
    pub hover: Option<Spawnable>,
    /// Why the last spawn didn't happen, and for how much longer to say so.
    pub note: Option<(String, f32)>,
    /// How many spawned things there are of each kind.
    pub counts: [usize; 9],
}

impl Default for SpawnSettings {
    fn default() -> Self {
        Self {
            chosen: Spawnable::Cube,
            cube_size: 1.0,
            side: Side::Enemy,
            weapon: Weapon::Empty,
            length: enemies::LENGTH,
            request: None,
            clear: false,
            hover: None,
            note: None,
            counts: [0; 9],
        }
    }
}

/// Put there from the spawn menu.
#[derive(Component)]
pub struct Spawned(pub Spawnable);

pub struct SpawnPlugin;

impl Plugin for SpawnPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpawnSettings>().add_systems(Update, (keys, spawn, preview).chain().after(PhysicsSet));
    }
}

/// Number keys spawn while the menu is open; right click while it isn't
/// (unless what's in hand uses it), again and again while it's held.
#[allow(clippy::too_many_arguments)]
fn keys(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    cursor: Single<&CursorOptions>,
    game: Res<GameState>,
    player_settings: Res<PlayerSettings>,
    mut settings: ResMut<SpawnSettings>,
    mut wait: Local<f32>,
) {
    if !game.playing() {
        return;
    }
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    if game.spawn_menu {
        for (key, kind) in digits.into_iter().zip(Spawnable::ALL) {
            if keys.just_pressed(key) {
                settings.chosen = kind;
                settings.request = Some(kind);
            }
        }
    }
    let held = !game.spawn_menu
        && mouse.pressed(MouseButton::Right)
        && cursor.grab_mode != CursorGrabMode::None
        && !player_settings.weapon.uses_right_click();
    if !held {
        // The next click spawns at once.
        *wait = 0.0;
        return;
    }
    *wait -= time.delta_secs();
    if *wait <= 0.0 {
        settings.request = Some(settings.chosen);
        *wait = (*wait + 1.0 / REPEAT).max(0.0);
    }
}

/// Where the crosshair points: a point and the surface's normal there, or
/// a spot in mid-air ahead (facing back) if nothing is in reach.
pub fn aim(world: &mut CollisionWorld, player: &Player) -> (Vec3, Vec3) {
    let (eye, dir) = player.sight();
    match world.ray(eye, eye + dir * REACH) {
        // The side we see (a 2D maze's floor is two-faced: its underside
        // lies back to back with it).
        Some(hit) => (eye + dir * (REACH * hit.t), if hit.normal.dot(dir) > 0.0 { -hit.normal } else { hit.normal }),
        None => (eye + dir * 6.0, -dir),
    }
}

/// Where to put `kind` against the surface at `point` (facing `normal`),
/// clear of the world, the cubes and the player: right there if it fits,
/// else a little nearer along the surface, else a little higher. None if
/// there's no room.
pub fn place(
    kind: Spawnable,
    cube_size: f32,
    (point, normal): (Vec3, Vec3),
    world: &mut CollisionWorld,
    player: &Player,
    current: &CurrentWorld,
) -> Option<(Vec3, Quat)> {
    let mut scratch = Vec::new();
    let (p0, p1) = match player.mode {
        MoveMode::Walk => (player.pos - Vec3::Y * HALF, player.pos + Vec3::Y * HALF),
        _ => (player.pos, player.pos),
    };
    // Nearer along the surface, then higher, in steps of `step`.
    let back = player.sight().0 - point;
    let back = (back - normal * back.dot(normal)).normalize_or_zero();
    let tries = |base: Vec3, step: f32| {
        (0..5).map(move |k| base + back * (k as f32 * step)).chain((1..12).map(move |k| base + Vec3::Y * (k as f32 * step)))
    };
    if let Some(vehicle) = kind.vehicle() {
        // On the ground (or above it, to drop onto it), facing the way the
        // view does, clear of everything.
        let rot = Quat::from_rotation_y(player.yaw);
        let base = if normal.y > 0.5 { point + Vec3::Y * 0.03 } else { point + normal * 2.5 };
        return tries(base, 0.5).find_map(|pos| {
            let v = Vehicle::new(vehicle, pos, rot);
            let clear = v.boxes().all(|b| {
                let (ps, pb) = closest_segment_box(p0, p1, &b);
                (player.mode == MoveMode::Noclip || ps.distance(pb) > RADIUS + 0.05) && !physics::overlaps(world, &b, &mut scratch)
            });
            (clear && current.is_open_space(pos + Vec3::Y * 1.0, world)).then_some((pos, rot))
        });
    }
    match kind {
        Spawnable::Cube => {
            // Square to the view.
            let rot = Quat::from_rotation_y(player.yaw);
            let half = Vec3::splat(cube_size / 2.0);
            let reach: f32 = (0..3).map(|i| half[i] * (rot * Vec3::AXES[i]).dot(normal).abs()).sum();
            let base = point + normal * (reach + 0.02);
            tries(base, 0.25 * cube_size).find_map(|pos| {
                let obb = Obb { pos, rot, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0 };
                let (ps, pb) = closest_segment_box(p0, p1, &obb);
                let clear = player.mode == MoveMode::Noclip || ps.distance(pb) > RADIUS + 0.05;
                (clear && current.is_open_space(pos, world) && !physics::overlaps(world, &obb, &mut scratch)).then_some((pos, rot))
            })
        }
        _ => {
            // Centipedes' heads and ghosts walk like walkers.
            let walks = kind != Spawnable::Fly;
            let half = if walks { HALF } else { 0.0 };
            let base = if walks && normal.y > 0.5 {
                point + Vec3::Y * (HALF + RADIUS + 0.05)
            } else {
                point + normal * (RADIUS + if walks { 0.1 } else { 0.4 })
            };
            tries(base, 0.3).find_map(|pos| {
                let mut moved = pos;
                depenetrate(world, &mut scratch, &mut moved, half, RADIUS, &mut Vec::new());
                let apart = Vec2::new(pos.x - player.pos.x, pos.z - player.pos.z).length() > 2.0 * RADIUS + 0.1
                    || (pos.y - player.pos.y).abs() > half + HALF + 2.0 * RADIUS;
                (moved.distance(pos) < 0.02 && apart && current.is_open_space(pos, world)).then_some((pos, Quat::IDENTITY))
            })
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn(
    mut commands: Commands,
    time: Res<Time>,
    mut settings: ResMut<SpawnSettings>,
    mut world: ResMut<CollisionWorld>,
    player: Res<Player>,
    current: Option<Res<CurrentWorld>>,
    cube_assets: Option<Res<CubeAssets>>,
    creature_assets: Option<Res<CreatureAssets>>,
    enemy_settings: Res<EnemySettings>,
    mut rng: ResMut<CreatureRng>,
    vehicle_assets: Option<Res<VehicleAssets>>,
    spawned: Query<(Entity, &Spawned)>,
) {
    let mut counts = [0; 9];
    for (_, s) in &spawned {
        counts[s.0 as usize] += 1;
    }
    settings.counts = counts;
    if let Some((_, left)) = &mut settings.note {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            settings.note = None;
        }
    }
    if std::mem::take(&mut settings.clear) {
        for (e, _) in &spawned {
            commands.entity(e).despawn();
        }
    }
    let Some(kind) = settings.request.take() else { return };
    let (Some(current), Some(cube_assets), Some(creature_assets)) = (current, cube_assets, creature_assets) else { return };
    let target = aim(&mut world, &player);
    let Some((pos, rot)) = place(kind, settings.cube_size, target, &mut world, &player, &current) else {
        settings.note = Some(("No room there".to_string(), 2.0));
        return;
    };
    let entity = match (kind.species(), kind.vehicle()) {
        (_, Some(vehicle)) => {
            let Some(assets) = &vehicle_assets else { return };
            vehicles::spawn(&mut commands, assets, Vehicle::new(vehicle, pos, rot), &mut rng.0)
        }
        (None, None) => cubes::spawn(&mut commands, &cube_assets, pos, rot, settings.cube_size),
        (Some(species), None) => {
            // Allies are as they are; the settings toughen enemies.
            let toughness = if settings.side.against_player() { enemy_settings.toughness } else { 1.0 };
            let brain = Brain::new(species, pos, toughness, &mut rng.0).with_side(settings.side);
            let brain = brain.with_weapon(settings.weapon).with_length(settings.length);
            enemies::spawn(&mut commands, &creature_assets, brain, &mut rng.0)
        }
    };
    commands.entity(entity).insert(Spawned(kind));
    settings.note = None;
}

/// While the menu is open: a wireframe of what would appear and where.
fn preview(
    mut gizmos: Gizmos,
    game: Res<GameState>,
    settings: Res<SpawnSettings>,
    mut world: ResMut<CollisionWorld>,
    player: Res<Player>,
    current: Option<Res<CurrentWorld>>,
) {
    let Some(current) = current else { return };
    if !game.spawn_menu || !game.playing() {
        return;
    }
    let kind = settings.hover.unwrap_or(settings.chosen);
    let target = aim(&mut world, &player);
    let good = Color::srgb(0.35, 1.0, 0.45);
    match place(kind, settings.cube_size, target, &mut world, &player, &current) {
        Some((pos, rot)) => match kind {
            _ if kind.vehicle().is_some() => {
                let v = Vehicle::new(kind.vehicle().unwrap_or(Kind::Sedan), pos, rot);
                for b in v.boxes() {
                    gizmos.cube(Transform { translation: b.pos, rotation: b.rot, scale: b.half * 2.0 }, good);
                }
            }
            Spawnable::Cube => {
                gizmos.cube(Transform { translation: pos, rotation: rot, scale: Vec3::splat(settings.cube_size) }, good);
            }
            Spawnable::Walker | Spawnable::Ghost => {
                for y in [-HALF, HALF] {
                    gizmos.sphere(Isometry3d::from_translation(pos + Vec3::Y * y), RADIUS, good);
                }
                for x in [-RADIUS, RADIUS] {
                    gizmos.line(pos + Vec3::new(x, -HALF, 0.0), pos + Vec3::new(x, HALF, 0.0), good);
                }
            }
            Spawnable::Fly => {
                gizmos.sphere(Isometry3d::from_translation(pos), 0.45, good);
            }
            _ => {
                // A centipede's head, on the floor, and the coil of its body round it.
                let floor = pos - Vec3::Y * (HALF + RADIUS);
                gizmos.sphere(Isometry3d::from_translation(floor + Vec3::Y * SEGMENT), SEGMENT, good);
                let coil = Isometry3d::new(floor + Vec3::Y * 0.02, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
                gizmos.circle(coil, 0.9, good);
            }
        },
        None => gizmos.cross(Isometry3d::from_translation(target.0), 0.3, Color::srgb(1.0, 0.35, 0.3)),
    }
}
