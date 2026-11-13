//! The player's side of the fight: health, weapons, ammunition and dying.
//!
//! The scroll wheel or the number keys (and -, = and backspace) pick what's in hand:
//! nothing, the pistol, the javelin ([`crate::javelin`]), energy balls
//! ([`crate::energy`]), the shotgun, the machine gun, the railgun, rockets
//! and grenades ([`crate::explosives`]), the gravity gun
//! ([`crate::gravity`]), the sword ([`crate::sword`]), the bow
//! ([`crate::bow`]) or the hammer (swung as the sword is), of those the player carries: at first the pistol and
//! the gravity gun; the settings add more, and so does walking over one
//! spawned from the menu ([`crate::pickups`]). The guns are hitscan along
//! the crosshair, stopped by walls, cubes (which they knock about) and
//! enemies, but not allies, and leave a line along the shot and a hole and
//! a burst of sparks where it hits ([`crate::effects`]): the pistol one
//! steady shot at a time, the shotgun a spread of pellets, the machine gun
//! a stream that wanders the longer it's held, the railgun one beam through
//! everyone in its way, kicking the player back. Armed creatures' guns work
//! the same way ([`shoot`]). Through a creature's head, a hit does more (a
//! setting: [`crate::enemies::Brain::headshot`]), whatever it was.
//!
//! All but the javelin, the energy balls, the gravity gun, the sword, the
//! bow and the hammer use up ammunition ([`Arsenal`]): so much to start with, more in
//! the boxes lying about the world and dropped by enemies
//! ([`crate::pickups`]), unless the settings say it never runs out.
//!
//! Weapons are drawn as sprites at the bottom of the screen or as 3D models
//! ([`crate::models`]); in third person the body holds them. Shots wake up
//! enemies nearby. Dying puts the player back at the start with full health.

use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};

use crate::collision::CollisionWorld;
use crate::props::{Props, PhysicsSet};
use crate::effects::{Effects, Struck};
use crate::enemies::{self, Creature, CreatureSet, Hitbox, Side, Who, first_hit};
use crate::energy;
use crate::explosives;
use crate::gravity::Grip;
use crate::bow::{self, Bow};
use crate::javelin::{self, Quiver};
use crate::sword::{self, Swing};
use crate::maze::Rng;
use crate::models;
use crate::player::{AIM_HOLD, Player};
use crate::sfx::{Cry, Sfx, Sound};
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
/// The shotgun: how many pellets a shot, how widely they spread (radians)
/// and how long until the next (s).
pub const PELLETS: u32 = 9;
const SHOTGUN: (f32, f32) = (0.07, 0.85);
/// The machine gun: shots a second; how far off its aim is to start with
/// (radians), how much more with each shot, up to how much, and how quickly
/// it steadies (radians a second).
const SMG_RATE: f32 = 12.0;
const BLOOM: (f32, f32, f32, f32) = (0.008, 0.005, 0.045, 0.09);
/// The railgun: seconds between shots.
const RAIL_PERIOD: f32 = 1.4;

/// What's in hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Weapon {
    Empty,
    #[default]
    Gun,
    Javelin,
    Energy,
    Shotgun,
    Smg,
    Rail,
    Rocket,
    Grenade,
    Gravity,
    Sword,
    Bow,
    Hammer,
}

impl Weapon {
    pub const ALL: [Weapon; 13] = [
        Weapon::Empty,
        Weapon::Gun,
        Weapon::Javelin,
        Weapon::Energy,
        Weapon::Shotgun,
        Weapon::Smg,
        Weapon::Rail,
        Weapon::Rocket,
        Weapon::Grenade,
        Weapon::Gravity,
        Weapon::Sword,
        Weapon::Bow,
        Weapon::Hammer,
    ];
    /// The keys picking each, in the order of [`Weapon::ALL`].
    pub const KEYS: [KeyCode; 13] = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
        KeyCode::Digit0,
        KeyCode::Minus,
        KeyCode::Equal,
        KeyCode::Backspace,
    ];

    /// What's on its key (in the order of [`Weapon::ALL`]), for the bar.
    pub const KEY_NAMES: [&'static str; 13] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=", "←"];

    pub fn name(self) -> &'static str {
        match self {
            Weapon::Empty => "Empty",
            Weapon::Gun => "Pistol",
            Weapon::Javelin => "Javelin",
            Weapon::Energy => "Energy balls",
            Weapon::Shotgun => "Shotgun",
            Weapon::Smg => "Machine gun",
            Weapon::Rail => "Railgun",
            Weapon::Rocket => "Rocket launcher",
            Weapon::Grenade => "Grenade launcher",
            Weapon::Gravity => "Gravity gun",
            Weapon::Sword => "Sword",
            Weapon::Bow => "Bow",
            Weapon::Hammer => "Hammer",
        }
    }

    /// A word for it, for where there's little room.
    pub fn short(self) -> &'static str {
        match self {
            Weapon::Empty => "Empty",
            Weapon::Gun => "Pistol",
            Weapon::Javelin => "Javelin",
            Weapon::Energy => "Energy",
            Weapon::Shotgun => "Shotgun",
            Weapon::Smg => "MG",
            Weapon::Rail => "Rail",
            Weapon::Rocket => "Rockets",
            Weapon::Grenade => "Grenades",
            Weapon::Gravity => "Gravity",
            Weapon::Sword => "Sword",
            Weapon::Bow => "Bow",
            Weapon::Hammer => "Hammer",
        }
    }

    /// What it does, in a line.
    pub fn about(self) -> &'static str {
        match self {
            Weapon::Empty => "Nothing in hand: right click spawns",
            Weapon::Gun => "One steady shot at a time",
            Weapon::Javelin => "Thrown in an arc, through everyone in its way; right click rides one",
            Weapon::Energy => "Balls that gather round you; right click calls back those thrown",
            Weapon::Shotgun => "A spread of pellets: deadly up close, knocks crates flying",
            Weapon::Smg => "A stream of bullets that wanders the longer you hold it",
            Weapon::Rail => "One beam, slow to come again, through everyone in line",
            Weapon::Rocket => "Flies straight and blows up: at your feet, it throws you into the air",
            Weapon::Grenade => "Lobbed, bouncing, blowing up after a moment or on whoever it hits",
            Weapon::Gravity => "Right click picks up a crate, a creature or a vehicle and puts it down; left click throws it, or shoves what's ahead",
            Weapon::Sword => "Swung from side to side (hold to keep swinging): cuts everyone in reach in front of you; from a vehicle, the faster the harder",
            Weapon::Bow => "Hold to draw, let go to shoot: the further drawn, the faster and harder the arrow",
            Weapon::Hammer => "Swung as the sword is, but knocks whoever it hits ten times as far",
        }
    }

    /// The one whose name (or short name; any case) starts with `name`; a
    /// "gun" is the pistol.
    pub fn named(name: &str) -> Option<Weapon> {
        let name = name.to_lowercase();
        let starts = |n: &str| !name.is_empty() && n.to_lowercase().starts_with(&name);
        let known = Weapon::ALL.into_iter().find(|w| starts(w.name())).or(Weapon::ALL.into_iter().find(|w| starts(w.short())));
        known.or((name == "gun").then_some(Weapon::Gun)).or((name == "smg").then_some(Weapon::Smg))
    }

    /// Right click does something with it in hand (rides the javelin, calls
    /// back energy balls, picks things up), rather than spawn.
    pub fn uses_right_click(self) -> bool {
        matches!(self, Weapon::Javelin | Weapon::Energy | Weapon::Gravity)
    }

    /// `steps` further along the list (back if negative), round and round,
    /// counting only those `kept` (empty hands always are).
    pub fn cycle(self, steps: i32, kept: impl Fn(Weapon) -> bool) -> Weapon {
        let n = Weapon::ALL.len() as i32;
        let mut i = self as i32;
        for _ in 0..steps.unsigned_abs() {
            for _ in 0..n {
                i = (i + steps.signum()).rem_euclid(n);
                if i == 0 || kept(Weapon::ALL[i as usize]) {
                    break;
                }
            }
        }
        Weapon::ALL[i as usize]
    }

    /// What it uses up, a round a shot.
    pub fn ammo(self) -> Option<Ammo> {
        match self {
            Weapon::Gun | Weapon::Smg => Some(Ammo::Bullets),
            Weapon::Shotgun => Some(Ammo::Shells),
            Weapon::Rail => Some(Ammo::Cells),
            Weapon::Rocket => Some(Ammo::Rockets),
            Weapon::Grenade => Some(Ammo::Grenades),
            Weapon::Empty | Weapon::Javelin | Weapon::Energy | Weapon::Gravity | Weapon::Sword | Weapon::Bow | Weapon::Hammer => None,
        }
    }

    /// Shot along the crosshair, hitting at once (the guns).
    pub fn hitscan(self) -> bool {
        matches!(self, Weapon::Gun | Weapon::Shotgun | Weapon::Smg | Weapon::Rail)
    }

    /// Swung across in front, cutting or knocking whoever's in reach
    /// ([`crate::sword`]).
    pub fn swung(self) -> bool {
        matches!(self, Weapon::Sword | Weapon::Hammer)
    }

    /// Held in a fist and pointed (so drawn as the gun is, in hand).
    pub fn held(self) -> bool {
        !matches!(self, Weapon::Empty | Weapon::Energy)
    }
}

/// What the weapons use up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ammo {
    Bullets,
    Shells,
    Cells,
    Rockets,
    Grenades,
}

impl Ammo {
    pub const ALL: [Ammo; 5] = [Ammo::Bullets, Ammo::Shells, Ammo::Cells, Ammo::Rockets, Ammo::Grenades];

    pub fn name(self) -> &'static str {
        match self {
            Ammo::Bullets => "bullets",
            Ammo::Shells => "shells",
            Ammo::Cells => "cells",
            Ammo::Rockets => "rockets",
            Ammo::Grenades => "grenades",
        }
    }

    /// How much there is to start with, how much can be carried, and how
    /// much is in a box of it.
    pub fn amounts(self) -> (u32, u32, u32) {
        match self {
            Ammo::Bullets => (80, 300, 40),
            Ammo::Shells => (16, 60, 8),
            Ammo::Cells => (8, 30, 4),
            Ammo::Rockets => (8, 30, 4),
            Ammo::Grenades => (8, 30, 4),
        }
    }
}

/// The ammunition in hand.
#[derive(Resource)]
pub struct Arsenal {
    /// Per [`Ammo`].
    pub ammo: [u32; 5],
    /// Said on the HUD for a moment (what was picked up, what's run out),
    /// and for how much longer.
    pub note: Option<(String, f32)>,
}

impl Default for Arsenal {
    fn default() -> Self {
        Arsenal { ammo: Ammo::ALL.map(|a| a.amounts().0), note: None }
    }
}

impl Arsenal {
    /// How many rounds are left for `weapon` (none: it doesn't use any).
    pub fn left(&self, weapon: Weapon) -> Option<u32> {
        weapon.ammo().map(|a| self.ammo[a as usize])
    }

    /// Use up a round for `weapon`, if it needs one and there is one
    /// (`unlimited`: there always is). False if it can't shoot.
    pub fn spend(&mut self, weapon: Weapon, unlimited: bool) -> bool {
        let Some(ammo) = weapon.ammo().filter(|_| !unlimited) else { return true };
        let left = &mut self.ammo[ammo as usize];
        if *left == 0 {
            self.say(format!("Out of {}", ammo.name()));
            return false;
        }
        *left -= 1;
        true
    }

    /// `n` more of `ammo`, as far as there's room: how many were taken.
    pub fn add(&mut self, ammo: Ammo, n: u32) -> u32 {
        let left = &mut self.ammo[ammo as usize];
        let taken = n.min(ammo.amounts().1.saturating_sub(*left));
        *left += taken;
        taken
    }

    /// At least what there is to start with, of everything (back to life).
    pub fn top_up(&mut self) {
        for a in Ammo::ALL {
            self.ammo[a as usize] = self.ammo[a as usize].max(a.amounts().0);
        }
    }

    pub fn say(&mut self, text: String) {
        self.note = Some((text, 2.0));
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
    /// Since the last shot, for the weapons' animations.
    pub since_shot: f32,
    /// What was in hand last frame, and how long ago that changed.
    pub weapon: Weapon,
    pub since_switch: f32,
    /// How far the machine gun's aim has wandered (radians).
    pub bloom: f32,
    pub(crate) cooldown: f32,
    /// The trigger has been let go since play resumed (or the gun came out),
    /// so the click that closes the menu doesn't fire.
    pub(crate) armed: bool,
    hurt: bool,
    /// In a vehicle, the share of blows and shots it takes for its driver
    /// (0 on foot), and how much it's taken so far this frame (for
    /// [`crate::vehicles`] to wear it by).
    pub cover: f32,
    pub covered: f32,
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
            bloom: 0.0,
            cooldown: 0.0,
            armed: false,
            hurt: false,
            cover: 0.0,
            covered: 0.0,
        }
    }
}

impl Combat {
    /// Hurt by a blow or a shot: in a vehicle, it takes its share
    /// ([`Combat::cover`]).
    pub fn hurt(&mut self, damage: f32) {
        let covered = damage.max(0.0) * self.cover;
        self.covered += covered;
        self.hurt_through(damage - covered);
    }

    /// Hurt by what a vehicle doesn't keep off (a fall, a crash, a blast,
    /// each reckoned with already).
    pub fn hurt_through(&mut self, damage: f32) {
        if damage <= 0.0 || self.health <= 0.0 || self.grace > 0.0 {
            return;
        }
        self.health -= damage;
        self.flash = 0.5;
        self.hurt = true;
    }

    /// The trigger: true when `weapon` (in hand, and `held` down) fires now.
    /// The click that closes the menu or comes with the weapon doesn't
    /// count: it has to be let go first.
    pub fn trigger(&mut self, aiming: bool, held: bool) -> bool {
        if !aiming {
            self.armed = false;
            return false;
        }
        self.armed |= !held;
        held && self.armed && self.cooldown <= 0.0
    }
}

#[derive(Resource)]
struct WeaponAssets {
    /// Per [`Weapon`], its pictures in hand: at rest first, then firing
    /// (none: nothing's drawn in hand).
    frames: Vec<Vec<Handle<Image>>>,
}

/// The pictures of `weapon` in hand, by name (`fps/<name>.png`).
fn frame_names(weapon: Weapon) -> Vec<String> {
    let fire = |stem: &str| ["idle", "fire_1", "fire_2", "fire_3"].iter().map(|f| format!("{stem}_{f}")).collect::<Vec<_>>();
    match weapon {
        Weapon::Empty | Weapon::Energy => Vec::new(),
        Weapon::Gun => fire("gun"),
        // In hand, three of throwing it (the hand empty), four of riding one.
        Weapon::Javelin => ["idle", "throw_1", "throw_2", "throw_3", "slingshot_1", "slingshot_2", "slingshot_3", "slingshot_4"]
            .iter()
            .map(|f| format!("javelin_{f}"))
            .collect(),
        Weapon::Shotgun => fire("shotgun"),
        Weapon::Smg => fire("smg"),
        Weapon::Rail => fire("rail"),
        Weapon::Rocket => fire("rocket"),
        Weapon::Grenade => fire("grenade"),
        // And two of it holding something.
        Weapon::Gravity => fire("gravity").into_iter().chain(["gravity_hold_1".to_string(), "gravity_hold_2".to_string()]).collect(),
        // At rest, then three of a swing across.
        Weapon::Sword => ["idle", "swing_1", "swing_2", "swing_3"].iter().map(|f| format!("sword_{f}")).collect(),
        Weapon::Hammer => ["idle", "swing_1", "swing_2", "swing_3"].iter().map(|f| format!("hammer_{f}")).collect(),
        // An arrow on the string, drawn back a third, two thirds and all
        // the way; then let go, the string empty.
        Weapon::Bow => ["idle", "draw_1", "draw_2", "draw_3", "loose"].iter().map(|f| format!("bow_{f}")).collect(),
    }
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
        app.init_resource::<Combat>()
            .init_resource::<Arsenal>()
            .init_resource::<Swing>()
            .init_resource::<Bow>()
            .add_systems(Startup, setup)
            .add_systems(Update, (sword::trail, bow::guide).after(WeaponSet))
            .add_systems(
            Update,
            (
                (reset, javelin::reset, energy::reset, sword::reset, bow::reset).run_if(resource_exists_and_changed::<CurrentWorld>),
                switch_weapon,
                fire,
                javelin::wield,
                energy::wield,
                explosives::wield,
                sword::wield,
                bow::wield,
                javelin::fly,
                energy::fly,
                explosives::fly,
                bow::fly,
                explosives::detonate,
                enemies::split_centipedes,
                suffer,
                show_weapon,
            )
                .chain()
                .in_set(WeaponSet)
                .after(CreatureSet)
                .after(PhysicsSet),
        );
    }
}

fn setup(mut commands: Commands, server: Res<AssetServer>) {
    let image = |name: String| -> Handle<Image> {
        let nearest = |s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest();
        server.load_builder().with_settings(nearest).load(format!("fps/{name}.png"))
    };
    let frames: Vec<Vec<Handle<Image>>> = Weapon::ALL.iter().map(|w| frame_names(*w).into_iter().map(image).collect()).collect();
    commands.spawn((
        Held { bob: 0.0, sway: 0.0, time: 0.0 },
        ImageNode::new(frames[Weapon::Gun as usize][0].clone()),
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
    commands.insert_resource(WeaponAssets { frames });
}

/// A new world: full health, fresh tallies, the ammunition there is to
/// start with.
fn reset(mut combat: ResMut<Combat>, mut arsenal: ResMut<Arsenal>, settings: Res<PlayerSettings>) {
    *combat = Combat { health: settings.health, weapon: settings.weapon, ..default() };
    *arsenal = Arsenal::default();
}

/// The scroll wheel goes through the weapons: down to the next, up to the
/// one before; the number keys pick one. Not while riding a javelin (it's
/// in hand), nor while the gravity gun holds something (the wheel moves
/// that nearer and further).
#[allow(clippy::too_many_arguments)]
fn switch_weapon(
    time: Res<Time>,
    scroll: Res<AccumulatedMouseScroll>,
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<GameState>,
    player: Res<Player>,
    grip: Res<Grip>,
    mut settings: ResMut<PlayerSettings>,
    mut combat: ResMut<Combat>,
    mut arsenal: ResMut<Arsenal>,
    mut sfx: ResMut<Sfx>,
    mut wheel: Local<f32>,
) {
    let dt = time.delta_secs();
    combat.since_switch += dt;
    combat.bloom = (combat.bloom - BLOOM.3 * dt).max(0.0);
    if let Some((_, left)) = &mut arsenal.note {
        *left -= dt;
        if *left <= 0.0 {
            arsenal.note = None;
        }
    }
    if game.aiming() && player.sling.is_none() {
        if !grip.holding() {
            *wheel += match scroll.unit {
                MouseScrollUnit::Line => scroll.delta.y,
                MouseScrollUnit::Pixel => scroll.delta.y / SCROLL_STEP,
            };
        }
        let steps = wheel.trunc();
        if steps != 0.0 {
            *wheel -= steps;
            let next = settings.weapon.cycle(-steps as i32, |w| settings.carries(w));
            settings.weapon = next;
        }
        for (key, weapon) in Weapon::KEYS.into_iter().zip(Weapon::ALL) {
            if !keys.just_pressed(key) {
                continue;
            }
            if settings.carries(weapon) {
                settings.weapon = weapon;
            } else {
                arsenal.say(format!("No {}: spawn one (Q) or turn it on in the settings", weapon.name().to_lowercase()));
            }
        }
    } else {
        *wheel = 0.0;
    }
    // Put away in the settings: back to empty hands.
    if !settings.carries(settings.weapon) {
        settings.weapon = Weapon::Empty;
    }
    // Changed here or in the menu: the new one comes up, and the trigger
    // has to be let go first.
    if settings.weapon != combat.weapon {
        combat.weapon = settings.weapon;
        combat.since_switch = 0.0;
        combat.since_shot = 10.0;
        combat.armed = false;
        if game.playing() {
            sfx.play(Sound::Switch);
        }
    }
}

/// A gunshot by `by`, on `side`, from `from` along `dir`: it stops at the
/// first of `boxes` it would hurt (see [`first_hit`]), or at the world,
/// knocking a cube for `damage`;
/// where it hits it leaves a hole and a burst of sparks, or a splash off a
/// creature. Where it ends, and whom it hit.
#[allow(clippy::too_many_arguments)]
pub fn shoot(
    world: &mut CollisionWorld,
    cubes: &mut Props,
    effects: &mut Effects,
    boxes: &[Hitbox],
    side: (Side, Who),
    from: Vec3,
    dir: Vec3,
    damage: f32,
) -> (Vec3, Option<Hitbox>) {
    let wall = world.ray(from, from + dir * RANGE);
    let reach = wall.map_or(RANGE, |w| w.t * RANGE);
    let hit = first_hit(boxes, side, from, dir, reach);
    let end = from + dir * hit.map_or(reach, |(_, t)| t);
    match (hit, wall) {
        (Some((h, _)), _) if h.who != Who::Player => effects.impact(end, -dir, dir, Struck::Creature(h.side), false),
        (Some(_), _) => {}
        (None, Some(wall)) => strike_wall(cubes, effects, end, dir, wall, damage),
        (None, None) => {}
    }
    (end, hit.map(|(h, _)| h))
}

/// A shot going along `dir` hit the world (or a cube, or a vehicle) at
/// `end`: a cube is knocked for `damage`; a hole and sparks are left.
fn strike_wall(cubes: &mut Props, effects: &mut Effects, end: Vec3, dir: Vec3, wall: crate::collision::Hit, damage: f32) {
    // The side seen (a 2D maze's floor is two-faced).
    let normal = if wall.normal.dot(dir) > 0.0 { -wall.normal } else { wall.normal };
    if let Some(cube) = wall.body {
        cubes.kick(cube, end, dir * (KNOCK * damage));
    }
    // A vehicle (boxes after the cubes'): sparks off it, no hole (it
    // may drive off), and it takes the shot.
    let vehicle = wall.body.is_some_and(|k| k as usize >= cubes.count());
    if let Some(k) = wall.body.filter(|_| vehicle) {
        cubes.dent(k, end, damage);
    }
    let struck = wall.body.filter(|_| !vehicle).map_or(Struck::Wall, Struck::Prop);
    effects.impact(end, normal, dir, struck, !vehicle);
}

/// A shot like [`shoot`]'s that goes on through everyone it would hurt, as
/// far as the world: where it ends, and all it hit, nearest first.
#[allow(clippy::too_many_arguments)]
pub fn shoot_through(
    world: &mut CollisionWorld,
    cubes: &mut Props,
    effects: &mut Effects,
    boxes: &[Hitbox],
    (side, by): (Side, Who),
    from: Vec3,
    dir: Vec3,
    damage: f32,
) -> (Vec3, Vec<Hitbox>) {
    let wall = world.ray(from, from + dir * RANGE);
    let reach = wall.map_or(RANGE, |w| w.t * RANGE);
    let to = from + dir * (reach + 1.0);
    let harmed = boxes.iter().filter(|h| h.who != by && side.harms(h.side));
    let mut hits: Vec<(Hitbox, f32)> = harmed.filter_map(|h| h.along(from, to).filter(|t| *t <= reach).map(|t| (*h, t))).collect();
    hits.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (h, t) in &hits {
        if h.who != Who::Player {
            effects.impact(from + dir * *t, -dir, dir, Struck::Creature(h.side), false);
        }
    }
    let end = from + dir * reach;
    if let Some(wall) = wall {
        strike_wall(cubes, effects, end, dir, wall, damage);
    }
    (end, hits.into_iter().map(|(h, _)| h).collect())
}

/// `dir` turned a random way by up to `spread` radians (evenly over the
/// cone's end).
pub fn scatter(dir: Vec3, spread: f32, rng: &mut Rng) -> Vec3 {
    if spread <= 0.0 {
        return dir;
    }
    let unit = |rng: &mut Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
    let (r, a) = (spread * unit(rng).sqrt(), std::f32::consts::TAU * unit(rng));
    let side = dir.any_orthonormal_vector();
    (dir + (side * a.cos() + dir.cross(side) * a.sin()) * r.tan()).normalize_or(dir)
}

/// Where the muzzle of `weapon` shows in its picture as it fires, in the
/// picture's pixels (32 across, from its top left).
fn sprite_muzzle(weapon: Weapon) -> Vec2 {
    match weapon {
        Weapon::Shotgun => Vec2::new(15.3, 9.3),
        Weapon::Smg => Vec2::new(18.3, 12.6),
        Weapon::Rail => Vec2::new(13.2, 7.6),
        Weapon::Rocket => Vec2::new(15.2, 9.2),
        Weapon::Grenade => Vec2::new(18.3, 13.5),
        Weapon::Gravity => Vec2::new(19.2, 15.6),
        _ => Vec2::new(25.0, 15.0),
    }
}

/// Where `weapon` on show has its muzzle, for the line along a shot at
/// `target`: the sprite's or the model's in first person (at rest), or the
/// body's held up at the target in third person.
pub fn muzzle(player: &Player, weapon: Weapon, models: bool, fov: f32, target: Vec3) -> Vec3 {
    if player.third_person {
        return models::avatar_muzzle(player, target, weapon);
    }
    let at = if models {
        models::gun_muzzle(weapon, fov)
    } else {
        // In line with where the sprite's muzzle shows on the screen: the
        // picture is a square [`GUN_SIZE`] of the window's height, standing
        // on the middle of its bottom edge.
        let k = (fov.to_radians() * 0.5).tan();
        let px = sprite_muzzle(weapon);
        let (x, y) = ((px.x - 16.0) / 32.0 * GUN_SIZE / 50.0, -1.0 + (32.0 - px.y) / 32.0 * GUN_SIZE / 50.0);
        Vec3::new(x * k, y * k, -1.0) * 0.4
    };
    player.eye() + player.look_rotation() * at
}

/// How a gun shoots: how many pellets at once, how widely they scatter
/// (radians), what each does, and how long until the next shot (s).
struct Burst {
    pellets: u32,
    spread: f32,
    damage: f32,
    period: f32,
    sound: Sound,
}

fn burst(weapon: Weapon, s: &PlayerSettings, bloom: f32) -> Option<Burst> {
    let burst = |pellets, spread, damage, period, sound| Some(Burst { pellets, spread, damage, period, sound });
    match weapon {
        Weapon::Gun => burst(1, 0.0, s.gun_damage, 1.0 / s.fire_rate.max(0.1), Sound::GunFire),
        Weapon::Shotgun => burst(PELLETS, SHOTGUN.0, s.shotgun_damage, SHOTGUN.1, Sound::ShotgunFire),
        Weapon::Smg => burst(1, BLOOM.0 + bloom, s.smg_damage, 1.0 / SMG_RATE, Sound::SmgFire),
        Weapon::Rail => burst(1, 0.0, s.rail_damage, RAIL_PERIOD, Sound::RailFire),
        _ => None,
    }
}

/// The guns: the pistol, the shotgun, the machine gun and the railgun.
#[allow(clippy::too_many_arguments)]
fn fire(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    cursor: Single<&CursorOptions>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    (mut combat, mut arsenal): (ResMut<Combat>, ResMut<Arsenal>),
    mut world: ResMut<CollisionWorld>,
    mut cubes: ResMut<Props>,
    mut effects: ResMut<Effects>,
    mut sfx: ResMut<Sfx>,
    mut creatures: Query<(Entity, &mut Creature)>,
    mut rng: Local<Option<Rng>>,
) {
    let dt = time.delta_secs();
    combat.cooldown -= dt;
    combat.since_shot += dt;
    let weapon = settings.weapon;
    if !weapon.hitscan() {
        // The others see to their own triggers.
        return;
    }
    let held = mouse.pressed(MouseButton::Left) && cursor.grab_mode != CursorGrabMode::None;
    if !combat.trigger(game.aiming(), held) {
        return;
    }
    let Some(burst) = burst(weapon, &settings, combat.bloom) else { return };
    if !arsenal.spend(weapon, settings.unlimited_ammo) {
        // A click, and the trigger has to be pulled again.
        sfx.play(Sound::DryFire);
        combat.armed = false;
        return;
    }
    combat.cooldown = burst.period;
    combat.since_shot = 0.0;
    combat.bloom = (combat.bloom + BLOOM.1).min(BLOOM.2);
    sfx.play(burst.sound);
    player.aim_hold = AIM_HOLD;

    // Through allies, into the first enemy (or whatever else is in the way).
    let (eye, aim) = player.sight();
    let mut boxes = Vec::new();
    for (entity, c) in &creatures {
        if c.brain.alive() {
            c.brain.hitboxes(Who::Creature(entity), &mut boxes);
        }
    }
    let rng = rng.get_or_insert_with(|| Rng::new(0x5CA7_7E12));
    let by = (Side::Ally, Who::Player);
    let from = muzzle(&player, weapon, game.models, settings.fov, eye + aim * 30.0);
    let mut cried = Vec::new();
    for _ in 0..burst.pellets {
        let dir = scatter(aim, burst.spread, rng);
        let (end, hits) = match weapon {
            Weapon::Rail => {
                let (end, hits) = shoot_through(&mut world, &mut cubes, &mut effects, &boxes, by, eye, dir, burst.damage);
                effects.beam(from, end);
                (end, hits)
            }
            _ => {
                let (end, hit) = shoot(&mut world, &mut cubes, &mut effects, &boxes, by, eye, dir, burst.damage);
                effects.tracer(from, end);
                (end, hit.into_iter().collect())
            }
        };
        if hits.is_empty() && end.distance(eye) < RANGE - 1.0 {
            sfx.cue(Sound::Ricochet, Some(end), 1.0, 0.9 + 0.3 * (rng.next_u64() % 100) as f32 / 100.0);
        }
        for h in hits {
            let Who::Creature(entity) = h.who else { continue };
            let Ok((_, mut c)) = creatures.get_mut(entity) else { continue };
            let times = c.brain.head_hit(h.part, eye, dir, settings.headshot);
            if times > 1.0 {
                sfx.play(Sound::Headshot);
            }
            if c.brain.wound(h.part, burst.damage * times, Who::Player) {
                combat.kills += 1;
            }
            if !cried.contains(&entity) {
                cried.push(entity);
                sfx.cry(c.brain.species, Cry::Hurt, c.brain.body.pos, 1.0);
            }
        }
    }
    // The railgun kicks: back along the shot, and off the ground a little
    // (so the shove carries) if it was stood on.
    if weapon == Weapon::Rail && settings.rail_kick > 0.0 && player.seat.is_none() {
        let lift = if player.grounded { Vec3::Y * (settings.rail_kick * 0.25) } else { Vec3::ZERO };
        player.launch(-aim * settings.rail_kick + lift);
    }
    alert(&mut creatures, player.pos);
}

/// Enemies within earshot of a shot at `pos` come for the player.
pub fn alert(creatures: &mut Query<(Entity, &mut Creature)>, pos: Vec3) {
    for (_, mut c) in creatures {
        let b = &mut c.brain;
        if b.side.against_player() && b.alive() && b.body.pos.distance(pos) < EARSHOT {
            b.alert(Who::Player);
        }
    }
}

/// What landing at `speed` (m/s, straight down) does: nothing from up to
/// the safe height, then so much for each metre more it fell.
pub fn fall_damage(speed: f32, settings: &PlayerSettings) -> f32 {
    let height = speed * speed / (2.0 * crate::player::GRAVITY);
    (height - settings.safe_fall).max(0.0) * settings.fall_damage
}

/// Getting hurt (by blows, shots and falls), and dying.
#[allow(clippy::too_many_arguments)]
fn suffer(
    time: Res<Time>,
    mut combat: ResMut<Combat>,
    mut arsenal: ResMut<Arsenal>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    current: Option<Res<CurrentWorld>>,
    mut sfx: ResMut<Sfx>,
    mut creatures: Query<&mut Creature>,
) {
    let dt = time.delta_secs();
    combat.flash = (combat.flash - dt).max(0.0);
    combat.died = (combat.died - dt).max(0.0);
    combat.grace = (combat.grace - dt).max(0.0);
    combat.hurt_through(fall_damage(player.landed, &settings));
    if combat.hurt {
        combat.hurt = false;
        sfx.play(if combat.health > 0.0 { Sound::Hurt } else { Sound::Death });
    }
    combat.health = combat.health.min(settings.health);
    if combat.health > 0.0 {
        return;
    }
    // Back to the start with full health (and enough to shoot with), and
    // the enemies' hunt is off. Any lurking at the start go back where they
    // came from.
    combat.deaths += 1;
    combat.died = 2.5;
    combat.grace = 3.0;
    combat.health = settings.health;
    arsenal.top_up();
    let Some(current) = current else { return };
    player.place(current.cell_eye(current.start()), current.start_facing());
    let start = player.pos;
    for mut c in &mut creatures {
        let b = &mut c.brain;
        if b.side == Side::Ally {
            continue;
        }
        if b.body.pos.distance(start) < 15.0 {
            b.send_home();
        } else {
            b.calm();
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

/// How a gun's picture goes through a shot: how long its three frames of
/// firing take, as against the pistol's, and how far the shot kicks it
/// down (a share of the window's height, in hundredths).
pub fn recoil(weapon: Weapon) -> (f32, f32) {
    match weapon {
        Weapon::Shotgun => (2.2, 4.5),
        Weapon::Smg => (0.45, 0.9),
        Weapon::Rail => (2.6, 3.0),
        Weapon::Rocket => (2.2, 4.0),
        Weapon::Grenade => (1.8, 3.2),
        Weapon::Gravity => (1.6, 2.0),
        _ => (1.0, 1.5),
    }
}

/// Which of a gun's pictures shows `t` seconds after a shot (at rest: 0).
fn fire_frame(weapon: Weapon, t: f32) -> usize {
    let t = t / recoil(weapon).0;
    if t < 0.05 {
        1
    } else if t < 0.1 {
        2
    } else if t < 0.17 {
        3
    } else {
        0
    }
}

/// The weapon at the bottom of the screen: the guns' firing frames and
/// kick, the javelin's throwing and riding, the gravity gun's hold, a bob
/// while walking, and coming up into view after a change.
#[allow(clippy::too_many_arguments)]
fn show_weapon(
    time: Res<Time>,
    game: Res<GameState>,
    combat: Res<Combat>,
    quiver: Res<Quiver>,
    grip: Res<Grip>,
    (swing, bow): (Res<Swing>, Res<Bow>),
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    assets: Option<Res<WeaponAssets>>,
    mut sprites: Query<(&mut Held, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    let (Some(assets), Ok((mut held, mut image, mut node, mut visibility))) = (assets, sprites.single_mut()) else { return };
    // Energy balls go round you instead.
    let weapon = settings.weapon;
    let frames = &assets.frames[weapon as usize];
    let shown = !frames.is_empty() && !game.models && !player.third_person;
    visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    if !shown {
        return;
    }
    let t = combat.since_shot;
    let (frame, drop, kick, shake) = match weapon {
        Weapon::Javelin => {
            let (frame, drop, shake) = javelin_look(&quiver);
            (frame, drop, 0.0, shake)
        }
        // Raised, across the middle, followed through; then back up.
        Weapon::Sword | Weapon::Hammer => {
            let u = Swing::progress(swing.t);
            let frame = if !swing.swinging() { 0 } else if u <= 0.0 { 1 } else if u < 0.5 { 2 } else { 3 };
            (frame, 0.0, 0.0, 0.0)
        }
        // Drawn back a third, two thirds, all the way (trembling a little);
        // the string empty after a shot, until the next arrow's on.
        Weapon::Bow => {
            let frame = if !bow.nocked() { 4 } else if bow.draw <= 0.0 { 0 } else { 1 + ((bow.draw * 3.0) as usize).min(2) };
            (frame, 0.0, 0.0, if bow.draw >= 1.0 { 0.35 } else { 0.0 })
        }
        _ => {
            let (pace, kick) = recoil(weapon);
            let kicked = 0.08 * pace;
            let frame = match fire_frame(weapon, t) {
                // Holding something: its glow flickering.
                0 if weapon == Weapon::Gravity && grip.holding() => 4 + (held.time * 9.0) as usize % 2,
                frame => frame,
            };
            let shake = if weapon == Weapon::Gravity && grip.holding() { 0.25 + 0.5 * grip.strain() } else { 0.0 };
            (frame, 0.0, if t < kicked { kick * (1.0 - t / kicked) } else { 0.0 }, shake)
        }
    };
    let frame = &frames[frame.min(frames.len() - 1)];
    if image.image != *frame {
        image.image = frame.clone();
    }
    let dt = time.delta_secs();
    held.time += dt;
    let speed = Vec2::new(player.vel.x, player.vel.z).length();
    held.bob += dt * speed * 1.3;
    // Ease the sway in and out rather than snapping.
    let target = if player.striding() { 1.0 } else { 0.0 };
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
        let who = |k: u32| Who::Creature(Entity::from_raw_u32(k).unwrap());
        let body = |k, a: Vec3, b: Vec3, r| Hitbox { who: who(k), part: 0, side: Side::Enemy, a, b, r };
        let walker = |k, at: Vec3| body(k, at - Vec3::Y * 0.55, at + Vec3::Y * 0.55, 0.45);
        let fly = body(2, Vec3::new(3.0, 1.5, 0.2), Vec3::new(3.0, 1.5, 0.2), 0.5);
        let boxes = [walker(1, Vec3::new(8.0, 1.0, 0.0)), fly, walker(3, Vec3::new(2.0, 1.0, 3.0))];
        let (mut cubes, mut effects) = (Props::default(), Effects::default());
        // The railgun's shot goes on through them all, as far as the wall.
        let line = [walker(1, Vec3::new(2.0, 1.0, 0.0)), walker(2, Vec3::new(4.0, 1.0, 0.2)), walker(3, Vec3::new(8.0, 1.0, 0.0))];
        let (end, hits) = shoot_through(&mut world, &mut cubes, &mut effects, &line, (Side::Ally, Who::Player), from, Vec3::X, 100.0);
        assert!((end.x - 5.0).abs() < 1e-3 && hits.iter().map(|h| h.who).collect::<Vec<_>>() == [who(1), who(2)], "{end} {hits:?}");
        let mut shot = |boxes: &[Hitbox], from: Vec3, dir: Vec3| {
            let (end, hit) = shoot(&mut world, &mut cubes, &mut effects, boxes, (Side::Ally, Who::Player), from, dir, 25.0);
            (end, hit.map(|h| h.who))
        };
        // Through the fly, not the walker behind the wall or the one to the side.
        assert_eq!(shot(&boxes, from, Vec3::X).1, Some(who(2)));
        // The walker behind the wall is safe even with nothing else about:
        // the shot stops at the wall.
        let (end, hit) = shot(&boxes[..1], from, Vec3::X);
        assert!(hit.is_none() && (end.x - 5.0).abs() < 1e-3, "{end} {hit:?}");
        // Over the wall it isn't.
        let up = Vec3::new(8.0, 1.0, 0.0) - Vec3::new(0.0, 9.0, 0.0);
        assert_eq!(shot(&boxes[..1], Vec3::new(0.0, 9.0, 0.0), up.normalize()).1, Some(who(1)));
        // A walker is tall: aiming at its head still hits.
        let head = Vec3::new(2.0, 1.75, 3.0) - from;
        assert_eq!(shot(&boxes[2..], from, head.normalize()).1, Some(who(3)));
    }

    #[test]
    fn the_scroll_wheel_goes_round_the_weapons() {
        let all = |_| true;
        assert_eq!(Weapon::Empty.cycle(1, all), Weapon::Gun);
        assert_eq!(Weapon::Gun.cycle(1, all), Weapon::Javelin);
        assert_eq!(Weapon::Javelin.cycle(1, all), Weapon::Energy);
        assert_eq!(Weapon::Energy.cycle(1, all), Weapon::Shotgun);
        assert_eq!(Weapon::Gravity.cycle(1, all), Weapon::Sword);
        assert_eq!(Weapon::Bow.cycle(1, all), Weapon::Hammer);
        assert_eq!(Weapon::Hammer.cycle(1, all), Weapon::Empty);
        assert_eq!(Weapon::Empty.cycle(-1, all), Weapon::Hammer);
        assert_eq!(Weapon::Gun.cycle(-14, all), Weapon::Empty);
        assert_eq!(Weapon::Javelin.cycle(13, all), Weapon::Javelin);
        // Only those carried: at first, the pistol and the gravity gun.
        let settings = PlayerSettings::default();
        let carried = |w| settings.carries(w);
        assert_eq!(Weapon::Empty.cycle(1, carried), Weapon::Gun);
        assert_eq!(Weapon::Gun.cycle(1, carried), Weapon::Gravity);
        assert_eq!(Weapon::Gravity.cycle(1, carried), Weapon::Empty);
        assert_eq!(Weapon::Gun.cycle(-2, carried), Weapon::Gravity);
        assert_eq!(Weapon::Gun.cycle(3, carried), Weapon::Gun);
        assert_eq!(Weapon::Javelin.cycle(1, |_| false), Weapon::Empty);
        assert_eq!(Weapon::named("energy"), Some(Weapon::Energy));
        assert_eq!(Weapon::named("JAV"), Some(Weapon::Javelin));
        assert_eq!(Weapon::named(""), None);
        // Each by the start of its name or its short one; a gun's the pistol.
        for w in Weapon::ALL {
            assert_eq!(Weapon::named(w.name()), Some(w));
            assert_eq!(Weapon::named(&w.short().to_lowercase()), Some(w));
        }
        assert_eq!([Weapon::named("gun"), Weapon::named("smg"), Weapon::named("rocket")], [Some(Weapon::Gun), Some(Weapon::Smg), Some(Weapon::Rocket)]);
        assert_eq!(Weapon::KEYS.len(), Weapon::ALL.len());
        assert!(Weapon::ALL.iter().enumerate().all(|(k, w)| *w as usize == k));
    }

    #[test]
    fn ammunition_runs_out_and_is_picked_up() {
        let mut a = Arsenal::default();
        assert_eq!(a.left(Weapon::Gun), Some(Ammo::Bullets.amounts().0));
        assert_eq!(a.left(Weapon::Javelin), None);
        // The pistol and the machine gun share their bullets.
        assert!(a.spend(Weapon::Gun, false) && a.spend(Weapon::Smg, false));
        assert_eq!(a.left(Weapon::Smg), Some(Ammo::Bullets.amounts().0 - 2));
        // The last rocket, then none: it says so, and can't shoot.
        a.ammo[Ammo::Rockets as usize] = 1;
        assert!(a.spend(Weapon::Rocket, false) && !a.spend(Weapon::Rocket, false));
        assert!(a.note.as_ref().is_some_and(|(n, _)| n == "Out of rockets"));
        // Unless it never runs out; and what uses none always can.
        assert!(a.spend(Weapon::Rocket, true) && a.spend(Weapon::Javelin, false) && a.spend(Weapon::Gravity, false));
        assert_eq!(a.left(Weapon::Rocket), Some(0));
        // Boxes fill it up, as far as can be carried.
        let (_, most, pack) = Ammo::Rockets.amounts();
        assert_eq!(a.add(Ammo::Rockets, pack), pack);
        a.ammo[Ammo::Rockets as usize] = most - 1;
        assert_eq!((a.add(Ammo::Rockets, pack), a.add(Ammo::Rockets, pack)), (1, 0));
        // Back to life with at least what there was to start with.
        a.ammo = [0, 500, 0, 0, 0];
        a.top_up();
        assert_eq!(a.ammo, [80, 500, 8, 8, 8]);
        for ammo in Ammo::ALL {
            let (start, most, pack) = ammo.amounts();
            assert!(start <= most && pack <= start && Weapon::ALL.iter().any(|w| w.ammo() == Some(ammo)), "{ammo:?}");
        }
    }

    #[test]
    fn pellets_scatter_within_their_spread() {
        let mut rng = Rng::new(7);
        let aim = Vec3::new(0.3, -0.2, -1.0).normalize();
        assert_eq!(scatter(aim, 0.0, &mut rng), aim);
        let (mut widest, mut mean) = (0.0f32, Vec3::ZERO);
        for _ in 0..400 {
            let dir = scatter(aim, 0.07, &mut rng);
            assert!((dir.length() - 1.0).abs() < 1e-5);
            widest = widest.max(dir.angle_between(aim));
            mean += dir;
        }
        // Out to the edge of the cone, no further, and all round the aim.
        assert!((0.06..=0.0701).contains(&widest), "widest {widest}");
        assert!(mean.normalize().angle_between(aim) < 0.006, "leaning {}", mean.normalize().angle_between(aim));
    }

    #[test]
    fn the_trigger_has_to_be_let_go_first() {
        let mut c = Combat::default();
        // Held as the weapon comes out (or the menu closes): nothing, until
        // it's let go and pulled again.
        assert!(!c.trigger(true, true) && !c.trigger(true, true));
        assert!(!c.trigger(true, false) && c.trigger(true, true));
        // Not while it's cooling down; nor with the menu up, after which it
        // has to be let go again.
        c.cooldown = 0.2;
        assert!(!c.trigger(true, true));
        c.cooldown = 0.0;
        assert!(c.trigger(true, true) && !c.trigger(false, true) && !c.trigger(true, true));
        // Each gun's frames run their course and come back to rest.
        for w in Weapon::ALL {
            assert_eq!((fire_frame(w, 0.0), fire_frame(w, 5.0)), (1, 0), "{w:?}");
            assert!(frame_names(w).is_empty() != w.held(), "{w:?}");
        }
    }
}
