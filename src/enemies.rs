//! Enemies scattered through the world. Walkers wander from cell to cell
//! until the player comes into view, then chase them, through the maze when
//! they can't see them. Flies buzz about, notice the player when near (walls
//! or no walls) and, with open sky above, float over the walls to get at
//! them. Both hit in melee.
//!
//! The thinking lives in [`Brain`]: plain code on top of the player's own
//! physics ([`player::step`]), so tests can run chases without the ECS. The
//! systems here add sprites, sounds and bookkeeping.

use std::f32::consts::TAU;

use bevy::audio::{AudioSinkPlayback, SpatialAudioSink, Volume};
use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::geometry::Dim;
use crate::maze::Rng;
use crate::player::{self, MoveInput, MoveMode, Player, PlayerSet};
use crate::{CellTracker, CurrentWorld, GameState, MainCamera, MazeEntity, PlayerSettings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Walker = 0,
    Fly = 1,
}

impl Species {
    fn health(self) -> f32 {
        match self {
            Species::Walker => 100.0,
            Species::Fly => 40.0,
        }
    }

    /// How close (between centres, sideways) they hit from.
    fn reach(self) -> f32 {
        match self {
            Species::Walker => 1.35,
            Species::Fly => 1.15,
        }
    }

    fn damage(self) -> f32 {
        match self {
            Species::Walker => 10.0,
            Species::Fly => 5.0,
        }
    }

    fn cooldown(self) -> f32 {
        match self {
            Species::Walker => 1.2,
            Species::Fly => 1.0,
        }
    }

    /// Radius of what can be shot.
    pub fn size(self) -> f32 {
        match self {
            Species::Walker => 0.45,
            Species::Fly => 0.5,
        }
    }

    /// How long they keep hunting without noticing the player.
    fn patience(self) -> f32 {
        12.0
    }
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct EnemySettings {
    pub walkers: u32,
    pub flies: u32,
    pub walker_speed: f32,
    pub fly_speed: f32,
    /// How far walkers see.
    pub sight: f32,
    /// How near the player has to be for flies to notice, through walls.
    pub hearing: f32,
    /// Health multiplier.
    pub toughness: f32,
    /// Damage multiplier.
    pub strength: f32,
}

impl Default for EnemySettings {
    fn default() -> Self {
        Self {
            walkers: 6,
            flies: 4,
            walker_speed: 3.0,
            fly_speed: 4.0,
            sight: 30.0,
            hearing: 12.0,
            toughness: 1.0,
            strength: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mind {
    Wander,
    /// After the player; seconds since they were last noticed.
    Hunt(f32),
}

/// What an enemy can tell about the world and the player.
pub struct Senses<'a> {
    pub world: &'a mut CollisionWorld,
    pub level: &'a CurrentWorld,
    /// Centre of the player's body, and their eye.
    pub player: Vec3,
    pub eye: Vec3,
    pub player_cell: Option<u32>,
    /// Nothing overhead: flies can go over walls.
    pub open_sky: bool,
    /// How high flies keep above route points, which lie on the floor
    /// except in 3D mazes.
    pub hover: f32,
}

impl<'a> Senses<'a> {
    pub fn new(world: &'a mut CollisionWorld, level: &'a CurrentWorld, player: &Player, player_cell: Option<u32>) -> Self {
        let three = level.maze().is_some_and(|m| m.geo.dim == Dim::Three);
        Senses {
            world,
            level,
            player: player.pos,
            eye: player.eye(),
            player_cell,
            open_sky: !level.settings.enclosed(),
            hover: if three { 0.0 } else { 1.2 },
        }
    }
}

/// What came of a moment's thought.
#[derive(Default, Debug)]
pub struct Outcome {
    /// Just noticed the player.
    pub spotted: bool,
    /// Hit the player: damage, and which way it pushes them.
    pub hit: Option<(f32, Vec3)>,
}

fn rand(rng: &mut Rng, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32
}

/// One enemy's state and behaviour.
pub struct Brain {
    pub species: Species,
    /// Moves with the player's physics: walkers walk, flies fly.
    pub body: Player,
    pub health: f32,
    pub mind: Mind,
    pub cell: Option<u32>,
    /// Where it appeared, to come back to after falling off the world.
    home: Vec3,
    /// Points to go through, and the one being headed for.
    route: Vec<Vec3>,
    next: usize,
    came_from: Option<u32>,
    replan: f32,
    look: f32,
    /// Noticed the player at the last look (walkers see them, flies hear
    /// them), and whether they're in plain view.
    aware: bool,
    sees: bool,
    cooldown: f32,
    /// Flinching from a shot.
    pub hurt: f32,
    dead: bool,
    /// Time left showing the splat once dead.
    pub dying: f32,
    rest: f32,
    /// How much higher a fly tries to go to get over what's in its way.
    climb: f32,
    /// Progress checks: time to the next, and time spent trying to move.
    check: f32,
    effort: f32,
    progress: Vec3,
}

impl Brain {
    pub fn new(species: Species, pos: Vec3, toughness: f32, rng: &mut Rng) -> Brain {
        let mut body = Player::default();
        body.pos = pos;
        body.mode = if species == Species::Fly { MoveMode::Fly } else { MoveMode::Walk };
        body.yaw = rand(rng, 0.0, TAU);
        Brain {
            species,
            body,
            health: species.health() * toughness.max(0.05),
            mind: Mind::Wander,
            cell: None,
            home: pos,
            route: Vec::new(),
            next: 0,
            came_from: None,
            replan: 0.0,
            look: rand(rng, 0.0, 0.2),
            aware: false,
            sees: false,
            cooldown: 0.0,
            hurt: 0.0,
            dead: false,
            dying: 0.0,
            rest: rand(rng, 0.0, 1.0),
            climb: 0.0,
            check: 1.0,
            effort: 0.0,
            progress: pos,
        }
    }

    pub fn alive(&self) -> bool {
        !self.dead
    }

    /// Dead and done showing it.
    pub fn gone(&self) -> bool {
        self.dead && self.dying <= 0.0
    }

    pub fn hunting(&self) -> bool {
        matches!(self.mind, Mind::Hunt(_))
    }

    /// Start hunting (shot at, or heard a gunshot). True if it wasn't already.
    pub fn alert(&mut self) -> bool {
        let fresh = !self.hunting();
        self.mind = Mind::Hunt(0.0);
        if fresh {
            self.route.clear();
            self.replan = 0.0;
        }
        fresh
    }

    /// Back to where it appeared, wandering (so the player doesn't come
    /// back to life in its arms).
    pub fn send_home(&mut self) {
        self.body.pos = self.home;
        self.body.vel = Vec3::ZERO;
        self.cell = None;
        self.calm();
    }

    /// Back to wandering.
    pub fn calm(&mut self) {
        self.mind = Mind::Wander;
        self.route.clear();
        self.climb = 0.0;
        self.aware = false;
        self.sees = false;
    }

    /// Take a shot; true if it killed.
    pub fn wound(&mut self, damage: f32) -> bool {
        if self.dead {
            return false;
        }
        self.health -= damage;
        self.hurt = 0.18;
        self.alert();
        if self.health <= 0.0 {
            self.dead = true;
            self.dying = 0.6;
            return true;
        }
        false
    }

    /// Walkers look from eye height, ahead and to the sides; walls block.
    pub fn can_see(&self, world: &mut CollisionWorld, eye: Vec3, range: f32) -> bool {
        let own = self.body.eye();
        let to = eye - own;
        let dist = to.length();
        if dist > range {
            return false;
        }
        let ahead = Quat::from_rotation_y(self.body.yaw) * Vec3::NEG_Z;
        let side = Vec3::new(to.x, 0.0, to.z).normalize_or_zero();
        // A 150° view, but anyone right next to them gets noticed.
        if dist > 2.5 && ahead.dot(side) < 0.26 {
            return false;
        }
        world.clear(own, eye)
    }

    pub fn think(&mut self, s: &mut Senses, cfg: &EnemySettings, rng: &mut Rng, dt: f32) -> Outcome {
        let mut out = Outcome::default();
        if self.dead {
            self.dying -= dt;
            return out;
        }
        for t in [&mut self.cooldown, &mut self.hurt, &mut self.look, &mut self.replan, &mut self.rest, &mut self.check] {
            *t -= dt;
        }
        let pos = self.body.pos;
        self.cell = s.level.locate(pos, self.cell).or(self.cell);

        // Notice the player: walkers by sight, flies by being near.
        if self.look <= 0.0 {
            self.look = rand(rng, 0.15, 0.25);
            let noticed = match self.species {
                Species::Walker => self.can_see(s.world, s.eye, cfg.sight),
                Species::Fly => pos.distance(s.player) < cfg.hearing,
            };
            self.aware = noticed;
            self.sees = match self.species {
                Species::Walker => noticed,
                Species::Fly => noticed && s.world.clear(pos, s.player),
            };
            if noticed {
                out.spotted = self.alert();
            }
        }
        if let Mind::Hunt(unseen) = &mut self.mind {
            *unseen = if self.aware { 0.0 } else { *unseen + dt };
            if *unseen > self.species.patience() {
                self.calm();
            }
        }

        let hunting = self.hunting();
        let to = s.player - pos;
        let flat = Vec2::new(to.x, to.z).length();
        let close = hunting && flat < self.species.reach() && to.y.abs() < 1.6;
        let target = if hunting { self.chase(s, flat) } else { self.wander(s, rng) };

        let mut input = MoveInput::default();
        if let Some(goal) = target
            && !(close && flat < self.species.reach() * 0.75)
        {
            let d = goal - self.body.pos;
            let run = Vec2::new(d.x, d.z).length();
            if run > 0.2 || (self.species == Species::Fly && d.length() > 0.3) {
                self.body.yaw = (-d.x).atan2(-d.z);
                if self.species == Species::Fly {
                    self.body.pitch = d.y.atan2(run).clamp(-1.4, 1.4);
                }
                input.dir = Vec2::Y;
            }
        } else if close {
            // Square up to what they're hitting.
            self.body.yaw = (-to.x).atan2(-to.z);
        }
        let settings = match self.species {
            Species::Walker => PlayerSettings { walk_speed: cfg.walker_speed, ..default() },
            Species::Fly => PlayerSettings { fly_speed: cfg.fly_speed, ..default() },
        };
        player::step(&mut self.body, s.world, &settings, input, dt);

        // Getting nowhere: walkers try another way, flies try higher.
        if input.dir != Vec2::ZERO {
            self.effort += dt;
        }
        if self.check <= 0.0 {
            let moved = self.body.pos.distance(self.progress);
            if self.effort > 0.6 && moved < 0.5 {
                if self.species == Species::Fly && s.open_sky {
                    self.climb = (self.climb + 2.5).min(30.0);
                    if !hunting && let Some(p) = self.route.get_mut(self.next) {
                        p.y += 2.5;
                    }
                } else {
                    self.route.clear();
                }
                self.replan = 0.0;
            }
            self.check = 1.0;
            self.effort = 0.0;
            self.progress = self.body.pos;
        }

        if !close {
            // A moment's wind-up after arriving, to give a chance to react.
            self.cooldown = self.cooldown.max(0.4);
        } else if self.cooldown <= 0.0 && s.world.clear(self.body.pos, s.player) {
            self.cooldown = self.species.cooldown();
            out.hit = Some((self.species.damage() * cfg.strength, Vec3::new(to.x, 0.0, to.z).normalize_or_zero()));
        }

        if self.body.pos.y < s.level.fall_limit() {
            self.body.pos = self.home;
            self.body.vel = Vec3::ZERO;
            self.route.clear();
            self.cell = None;
        }
        out
    }

    /// Where to go while hunting.
    fn chase(&mut self, s: &mut Senses, flat: f32) -> Option<Vec3> {
        // Flies go for the face, where they can be seen (and shot).
        let face = match self.species {
            Species::Walker => s.player,
            Species::Fly => s.eye - Vec3::Y * 0.3,
        };
        if self.sees {
            self.climb = 0.0;
            self.route.clear();
            return Some(face);
        }
        if self.species == Species::Fly && s.open_sky && self.climb < 30.0 {
            // Over whatever is in the way: up above the player, then down.
            if flat < 1.5 {
                return Some(face);
            }
            let high = (s.player.y + 3.0 + self.climb).max(self.body.pos.y);
            return Some(Vec3::new(s.player.x, high, s.player.z));
        }
        // Through the maze to the player's cell.
        if self.replan <= 0.0 || self.route.is_empty() {
            self.replan = 1.0;
            self.route.clear();
            self.next = 0;
            if let (Some(from), Some(to)) = (self.cell, s.player_cell) {
                let path = s.level.path(from, to);
                let lift = self.lift(s);
                self.route = s.level.route_points(&path).into_iter().skip(1).map(|p| p + lift).collect();
            }
        }
        self.follow().or(Some(s.player))
    }

    /// Where to go while wandering (None: stay put).
    fn wander(&mut self, s: &mut Senses, rng: &mut Rng) -> Option<Vec3> {
        if let Some(p) = self.follow() {
            return Some(p);
        }
        if !self.route.is_empty() {
            // Arrived: a breather before moving on.
            self.route.clear();
            self.rest = match self.species {
                Species::Walker => rand(rng, 0.3, 2.0),
                Species::Fly => rand(rng, 0.0, 0.6),
            };
        }
        if self.rest > 0.0 {
            return None;
        }
        let cell = self.cell?;
        let lift = self.lift(s);
        if self.species == Species::Fly && s.open_sky {
            // Anywhere nearby, over walls or not.
            let near = s.level.cells_near(self.body.pos, 25.0);
            if near.len() > 1 {
                let c = near[rng.below(near.len())];
                let p = s.level.cell_floor(c) + Vec3::new(rand(rng, -1.0, 1.0), 0.0, rand(rng, -1.0, 1.0));
                self.route = vec![p + Vec3::Y * (lift.y + rand(rng, 0.0, 3.0))];
                self.next = 0;
                return self.follow();
            }
        }
        let mut options = s.level.neighbours(cell);
        if self.species == Species::Walker {
            // Shafts and steep slopes are no good on foot.
            let here = s.level.cell_floor(cell);
            options.retain(|nb| {
                let d = s.level.cell_floor(*nb) - here;
                d.y.abs() <= 0.9 * Vec2::new(d.x, d.z).length()
            });
        }
        if options.len() > 1
            && let Some(back) = self.came_from
        {
            options.retain(|nb| *nb != back);
        }
        if options.is_empty() {
            self.rest = 1.0;
            return None;
        }
        let nb = options[rng.below(options.len())];
        self.came_from = Some(cell);
        self.route = s.level.route_points(&[cell, nb]).into_iter().skip(1).map(|p| p + lift).collect();
        self.next = 0;
        self.follow()
    }

    fn lift(&self, s: &Senses) -> Vec3 {
        match self.species {
            Species::Walker => Vec3::ZERO,
            Species::Fly => Vec3::Y * s.hover,
        }
    }

    /// The next point of the route not reached yet.
    fn follow(&mut self) -> Option<Vec3> {
        while let Some(&p) = self.route.get(self.next) {
            let d = p - self.body.pos;
            let reached = match self.species {
                Species::Walker => Vec2::new(d.x, d.z).length() < 0.6,
                Species::Fly => d.length() < 0.9,
            };
            if !reached {
                return Some(p);
            }
            self.next += 1;
        }
        None
    }
}

// ---------------------------------------------------------------------------
// ECS side

#[derive(Component)]
pub struct Enemy {
    pub brain: Brain,
    /// The billboard showing it (a child, so a 3D model can stand in).
    pub sprite: Entity,
    /// Time left of the swing after hitting the player.
    pub swing: f32,
    frame: usize,
    anim: f32,
    /// Far-away enemies think every fourth frame; this staggers them.
    lod: u32,
    saved: f32,
    /// A fly's looping buzz, and whether it's the hunting one.
    buzz: Option<(Entity, bool)>,
}

#[derive(Component)]
struct Buzz;

/// The billboard of an [`Enemy`].
#[derive(Component)]
pub struct EnemySprite;

/// Enemy updates; combat runs after them.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnemySet;

#[derive(Resource)]
pub struct EnemyAssets {
    /// Per species.
    quad: [Handle<Mesh>; 2],
    /// Per species: two frames of moving, and hurt.
    looks: [[Handle<StandardMaterial>; 3]; 2],
    spotted: [Handle<AudioSource>; 2],
    pub hurt: [Handle<AudioSource>; 2],
    /// Flies: idle, hunting.
    buzz: [Handle<AudioSource>; 2],
}

/// Randomness for the enemies, reseeded with each world.
#[derive(Resource)]
pub struct EnemyRng(pub Rng);

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(EnemySettings::default())
            .insert_resource(EnemyRng(Rng::new(1)))
            .add_systems(Startup, load)
            .add_systems(
                Update,
                (populate.run_if(resource_exists_and_changed::<CurrentWorld>), think, animate)
                    .chain()
                    .after(PlayerSet)
                    .in_set(EnemySet),
            )
            .add_systems(Update, pause_buzz);
    }
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut look = |path: &'static str| {
        let image = server
            .load_builder()
            .with_settings(|s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest())
            .load(path);
        materials.add(StandardMaterial {
            base_color_texture: Some(image),
            alpha_mode: AlphaMode::Mask(0.5),
            unlit: true,
            double_sided: true,
            cull_mode: None,
            ..default()
        })
    };
    let looks = [
        [look("entities/walker_1.png"), look("entities/walker_2.png"), look("entities/walker_hurt.png")],
        [look("entities/fly_1.png"), look("entities/fly_2.png"), look("entities/fly_hurt.png")],
    ];
    let sfx = |name: &str| server.load(format!("sfx/{name}.ogg"));
    commands.insert_resource(EnemyAssets {
        quad: [meshes.add(Rectangle::new(1.8, 1.8)), meshes.add(Rectangle::new(0.95, 0.95))],
        looks,
        spotted: [sfx("walker_target"), sfx("fly_target")],
        hurt: [sfx("walker_hurt"), sfx("fly_hurt")],
        buzz: [sfx("fly_idle"), sfx("fly_pursuit")],
    });
}

/// A one-off sound at `pos`.
pub fn sound_at(handle: &Handle<AudioSource>, pos: Vec3, volume: f32) -> impl Bundle {
    (
        AudioPlayer::new(handle.clone()),
        PlaybackSettings::DESPAWN.with_spatial(true).with_volume(Volume::Linear(volume)),
        Transform::from_translation(pos),
    )
}

fn buzz(commands: &mut Commands, assets: &EnemyAssets, parent: Entity, hunting: bool) -> Entity {
    let child = commands
        .spawn((
            Buzz,
            AudioPlayer::new(assets.buzz[hunting as usize].clone()),
            PlaybackSettings::LOOP.with_spatial(true).with_volume(Volume::Linear(if hunting { 0.9 } else { 0.55 })),
            Transform::default(),
        ))
        .id();
    commands.entity(parent).add_child(child);
    child
}

pub fn spawn(commands: &mut Commands, assets: &EnemyAssets, species: Species, pos: Vec3, toughness: f32, rng: &mut Rng) -> Entity {
    let k = species as usize;
    let brain = Brain::new(species, pos, toughness, rng);
    let lod = rng.below(4) as u32;
    let entity = commands.spawn((MazeEntity, Transform::from_translation(pos), Visibility::default())).id();
    let sprite = commands
        .spawn((EnemySprite, Mesh3d(assets.quad[k].clone()), MeshMaterial3d(assets.looks[k][0].clone()), ChildOf(entity)))
        .id();
    let sound = (species == Species::Fly).then(|| (buzz(commands, assets, entity, false), false));
    let anim = rand(rng, 0.0, 1.0);
    commands.entity(entity).insert(Enemy { brain, sprite, swing: 0.0, frame: 0, anim, lod, saved: 0.0, buzz: sound });
    entity
}

/// Scatter the enemies through a newly generated world, away from the start.
fn populate(
    mut commands: Commands,
    current: Res<CurrentWorld>,
    settings: Res<EnemySettings>,
    assets: Res<EnemyAssets>,
    mut rng: ResMut<EnemyRng>,
) {
    rng.0 = Rng::new(current.settings.seed ^ 0x0E4E_31E5);
    let cells = current.spawn_cells();
    if cells.is_empty() {
        return;
    }
    let rng = &mut rng.0;
    for (species, count) in [(Species::Walker, settings.walkers), (Species::Fly, settings.flies)] {
        for _ in 0..count {
            let c = cells[rng.below(cells.len())];
            let jitter = Vec3::new(rand(rng, -0.8, 0.8), 0.0, rand(rng, -0.8, 0.8));
            let pos = match species {
                Species::Walker => current.cell_eye(c) - Vec3::Y * player::EYE,
                Species::Fly => current.cell_eye(c) + Vec3::Y * rand(rng, 0.0, 1.0),
            };
            spawn(&mut commands, &assets, species, pos + jitter, settings.toughness, rng);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn think(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<EnemySettings>,
    current: Option<Res<CurrentWorld>>,
    tracker: Res<CellTracker>,
    mut world: ResMut<CollisionWorld>,
    mut player: ResMut<Player>,
    mut combat: ResMut<crate::combat::Combat>,
    mut rng: ResMut<EnemyRng>,
    assets: Res<EnemyAssets>,
    mut enemies: Query<(Entity, &mut Enemy, &mut Transform)>,
    mut frame: Local<u32>,
) {
    let Some(current) = current else { return };
    if !game.playing() {
        return;
    }
    *frame = frame.wrapping_add(1);
    let dt = time.delta_secs().min(0.05);
    let mut senses = Senses::new(&mut world, &current, &player, tracker.cell);
    let mut push = Vec3::ZERO;
    for (entity, mut enemy, mut tf) in &mut enemies {
        enemy.saved += dt;
        let far = enemy.brain.body.pos.distance_squared(senses.player) > 70.0 * 70.0;
        if far && !(*frame + enemy.lod).is_multiple_of(4) {
            continue;
        }
        let step = enemy.saved.min(0.1);
        enemy.saved = 0.0;
        let k = enemy.brain.species as usize;
        let out = enemy.brain.think(&mut senses, &settings, &mut rng.0, step);
        let pos = enemy.brain.body.pos;
        if out.spotted {
            commands.spawn(sound_at(&assets.spotted[k], pos, 0.9));
        }
        if let Some((damage, dir)) = out.hit {
            combat.hurt(damage);
            push += dir;
            enemy.swing = 0.35;
        }
        // Flies change their tune when they start or stop hunting, and go
        // quiet when they die.
        let hunting = enemy.brain.hunting();
        if let Some((sound, was)) = enemy.buzz {
            if !enemy.brain.alive() {
                commands.entity(sound).despawn();
                enemy.buzz = None;
            } else if was != hunting {
                commands.entity(sound).despawn();
                enemy.buzz = Some((buzz(&mut commands, &assets, entity, hunting), hunting));
            }
        }
        tf.translation = pos;
    }
    if push != Vec3::ZERO {
        player.vel += push.normalize() * 5.0;
    }

    // Keep enemies from piling into each other or the player.
    let bodies: Vec<(Entity, Vec3)> =
        enemies.iter().filter(|(_, e, _)| e.brain.alive()).map(|(id, e, _)| (id, e.brain.body.pos)).collect();
    let mut moves = vec![Vec3::ZERO; bodies.len()];
    for i in 0..bodies.len() {
        for j in i + 1..bodies.len() {
            let d = bodies[j].1 - bodies[i].1;
            let flat = Vec2::new(d.x, d.z);
            let dist = flat.length();
            if dist < 0.75 && d.y.abs() < 1.2 {
                let dir = if dist > 1e-4 { flat / dist } else { Vec2::X };
                let shove = Vec3::new(dir.x, 0.0, dir.y) * ((0.75 - dist) * 0.5);
                moves[i] -= shove;
                moves[j] += shove;
            }
        }
        // Out of the player's way too. Moving them rather than the player
        // keeps the camera out of walls; their own step sorts out collisions.
        let d = bodies[i].1 - player.pos;
        let flat = Vec2::new(d.x, d.z);
        let dist = flat.length();
        if dist < 0.75 && dist > 1e-4 && d.y.abs() < 1.4 {
            let dir = flat / dist;
            moves[i] += Vec3::new(dir.x, 0.0, dir.y) * (0.75 - dist);
        }
    }
    for ((id, _), m) in bodies.iter().zip(moves) {
        if m != Vec3::ZERO
            && let Ok((_, mut e, mut tf)) = enemies.get_mut(*id)
        {
            e.brain.body.pos += m;
            tf.translation = e.brain.body.pos;
        }
    }
}

/// Sprites: face the camera, flap or step, flinch, splat.
fn animate(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<EnemyAssets>,
    cameras: Query<&Transform, (With<MainCamera>, Without<EnemySprite>)>,
    mut enemies: Query<(Entity, &mut Enemy)>,
    mut sprites: Query<(&mut Transform, &mut MeshMaterial3d<StandardMaterial>), With<EnemySprite>>,
) {
    let Ok(camera) = cameras.single() else { return };
    let (yaw, _, _) = camera.rotation.to_euler(EulerRot::YXZ);
    let dt = time.delta_secs();
    for (entity, mut enemy) in &mut enemies {
        enemy.swing = (enemy.swing - dt).max(0.0);
        let b = &enemy.brain;
        if b.gone() {
            commands.entity(entity).despawn();
            continue;
        }
        let Ok((mut tf, mut material)) = sprites.get_mut(enemy.sprite) else { continue };
        let species = b.species;
        let moving = Vec2::new(b.body.vel.x, b.body.vel.z).length() > 0.3;
        let flinch = b.hurt > 0.0 || !b.alive();
        let splat = (!b.alive()).then(|| 1.0 + 0.6 * (1.0 - b.dying / 0.6).clamp(0.0, 1.0));
        enemy.anim += dt;
        let frame = match (flinch, species) {
            (true, _) => 2,
            (false, Species::Walker) if moving => (enemy.anim * 4.5) as usize % 2,
            (false, Species::Walker) => 0,
            (false, Species::Fly) => (enemy.anim * 9.0) as usize % 2,
        };
        if frame != enemy.frame {
            material.0 = assets.looks[species as usize][frame].clone();
            enemy.frame = frame;
        }
        tf.rotation = match species {
            Species::Walker => Quat::from_rotation_y(yaw),
            Species::Fly => camera.rotation,
        };
        tf.scale = Vec3::splat(splat.unwrap_or(1.0));
    }
}

/// Buzzing stops while the game is paused.
fn pause_buzz(game: Res<GameState>, sinks: Query<&SpatialAudioSink, With<Buzz>>) {
    for sink in &sinks {
        match (game.playing(), sink.is_paused()) {
            (true, true) => sink.play(),
            (false, false) => sink.pause(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::{self, BuildParams};
    use crate::geometry::{self, Tiling};
    use crate::maze::Maze;
    use crate::player::{HALF, RADIUS};
    use crate::{Level, MazeSettings};

    const DT: f32 = 1.0 / 60.0;

    fn maze_world(ceiling: bool, seed: u64) -> (CurrentWorld, CollisionWorld) {
        let s = MazeSettings { tiling: Tiling::Square, size_2d: [8, 8], cell_size_2d: 4.0, ceiling, seed, braid: 0.0, ..default() };
        let maze = Maze::generate(geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
        let bp: BuildParams = s.build_params();
        let built = build::build(&maze, &bp);
        let world = CollisionWorld::new(built.collision, 2.0);
        (CurrentWorld { level: Level::Maze { maze, build: bp, polygons: (0, 0) }, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 }, world)
    }

    fn standing(current: &CurrentWorld, cell: u32) -> Player {
        let mut p = Player::default();
        let c = current.cell_floor(cell);
        p.pos = Vec3::new(c.x, HALF + RADIUS, c.z);
        p
    }

    /// Run `brain` against a player standing in `player_cell` for up to
    /// `seconds`: when it first hit, and the highest it got.
    fn run(current: &CurrentWorld, world: &mut CollisionWorld, brain: &mut Brain, player_cell: u32, seconds: f32) -> (Option<f32>, f32) {
        let player = standing(current, player_cell);
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(3);
        let mut top = brain.body.pos.y;
        let mut t = 0.0;
        while t < seconds {
            let mut senses = Senses::new(world, current, &player, Some(player_cell));
            let out = brain.think(&mut senses, &cfg, &mut rng, DT);
            top = top.max(brain.body.pos.y);
            if out.hit.is_some() {
                return (Some(t), top);
            }
            t += DT;
        }
        (None, top)
    }

    /// Adjacent cells with a passage (open) or a wall (closed) between them,
    /// and how many cells apart they are through the maze.
    fn neighbours(current: &CurrentWorld, open: bool) -> Vec<(u32, u32, usize)> {
        let maze = current.maze().unwrap();
        maze.geo
            .links
            .iter()
            .enumerate()
            .filter(|(l, _)| maze.open[*l] == open)
            .map(|(_, link)| (link.cells[0], link.cells[1], maze.path(link.cells[0], link.cells[1]).len()))
            .collect()
    }

    #[test]
    fn walkers_see_down_passages_but_not_through_walls() {
        let (current, mut world) = maze_world(false, 4);
        let mut rng = Rng::new(1);
        let check = |world: &mut CollisionWorld, (a, b, _): (u32, u32, usize), rng: &mut Rng| {
            let mut brain = Brain::new(Species::Walker, standing(&current, a).pos, 1.0, rng);
            let d = current.cell_floor(b) - current.cell_floor(a);
            brain.body.yaw = (-d.x).atan2(-d.z);
            brain.can_see(world, standing(&current, b).eye(), 30.0)
        };
        for pair in neighbours(&current, true).into_iter().take(10) {
            assert!(check(&mut world, pair, &mut rng), "can't see through the passage {pair:?}");
        }
        for pair in neighbours(&current, false).into_iter().take(10) {
            assert!(!check(&mut world, pair, &mut rng), "sees through the wall {pair:?}");
        }
    }

    /// Cells 6 to 9 passages apart with no view from one to the other, so a
    /// chase has to go round corners.
    fn round_the_corner(current: &CurrentWorld, world: &mut CollisionWorld) -> Vec<(u32, u32)> {
        let maze = current.maze().unwrap();
        let mut pairs = Vec::new();
        for a in 0..maze.geo.cells.len() as u32 {
            let (dist, _) = maze.bfs(a);
            for (b, d) in dist.iter().enumerate() {
                let (pa, pb) = (standing(current, a), standing(current, b as u32));
                if (6..=9).contains(d) && !world.clear(pa.eye(), pb.eye()) {
                    pairs.push((a, b as u32));
                }
            }
        }
        pairs
    }

    #[test]
    fn walkers_chase_round_corners() {
        for ceiling in [false, true] {
            let (current, mut world) = maze_world(ceiling, 2);
            let pairs = round_the_corner(&current, &mut world);
            let mut rng = Rng::new(9);
            for &(from, to) in pairs.iter().step_by(pairs.len() / 12 + 1) {
                // Spotted the player, who then went out of sight.
                let mut brain = Brain::new(Species::Walker, standing(&current, from).pos, 1.0, &mut rng);
                brain.alert();
                let (hit, _) = run(&current, &mut world, &mut brain, to, 12.0);
                assert!(hit.is_some(), "ceiling {ceiling}: never caught the player from {from} to {to}");
            }
        }
    }

    #[test]
    fn walkers_left_alone_wander_about() {
        let (current, mut world) = maze_world(false, 6);
        let maze = current.maze().unwrap();
        let mut rng = Rng::new(2);
        let start = standing(&current, maze.start).pos;
        let mut brain = Brain::new(Species::Walker, start, 1.0, &mut rng);
        let far = maze.goal;
        let cfg = EnemySettings { sight: 0.5, ..default() };
        let player = standing(&current, far);
        let mut cells = std::collections::HashSet::new();
        for _ in 0..(30.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, Some(far));
            brain.think(&mut senses, &cfg, &mut rng, DT);
            cells.extend(brain.cell);
            assert!(brain.body.pos.y > -1.0, "fell out of the maze");
        }
        assert_eq!(brain.mind, Mind::Wander);
        assert!(cells.len() >= 4, "only visited {} cells", cells.len());
    }

    #[test]
    fn flies_go_over_walls_under_open_sky() {
        let (current, mut world) = maze_world(false, 5);
        // Either side of a wall, far apart through the maze.
        let (a, b, cells) = neighbours(&current, false).into_iter().max_by_key(|n| n.2).unwrap();
        assert!(cells > 8);
        let mut rng = Rng::new(4);
        let mut brain = Brain::new(Species::Fly, current.cell_eye(a), 1.0, &mut rng);
        let (hit, top) = run(&current, &mut world, &mut brain, b, 10.0);
        assert!(hit.is_some_and(|t| t < 8.0), "took {hit:?} s to cross one wall");
        assert!(top > 3.0, "never rose over the 3 m walls (top {top})");
    }

    #[test]
    fn flies_find_the_way_under_a_ceiling() {
        let (current, mut world) = maze_world(true, 5);
        let pairs = round_the_corner(&current, &mut world);
        let mut rng = Rng::new(4);
        for &(from, to) in pairs.iter().step_by(pairs.len() / 12 + 1) {
            let mut brain = Brain::new(Species::Fly, current.cell_eye(from), 1.0, &mut rng);
            brain.alert();
            let (hit, top) = run(&current, &mut world, &mut brain, to, 12.0);
            assert!(hit.is_some(), "never reached the player from {from} to {to}");
            assert!(top < 3.0, "went through the ceiling (top {top})");
        }
    }

    #[test]
    fn wounds_kill() {
        let mut rng = Rng::new(1);
        let mut brain = Brain::new(Species::Fly, Vec3::ZERO, 1.0, &mut rng);
        assert!(!brain.wound(25.0) && brain.hunting() && brain.alive());
        assert!(brain.wound(25.0) && !brain.alive() && !brain.gone());
        assert!(!brain.wound(25.0), "died twice");
    }
}
