//! The player's side of the fight: health, weapons, ammunition and dying.
//!
//! The scroll wheel or the number keys (and -, =, backspace and `\`) pick what's in hand:
//! nothing, the pistol, the javelin ([`crate::javelin`]), energy balls
//! ([`crate::energy`]), the shotgun, the machine gun, the railgun, rockets
//! and grenades ([`crate::explosives`]), the gravity gun
//! ([`crate::gravity`]), the sword ([`crate::sword`]), the bow
//! ([`crate::bow`]), the hammer (swung as the sword is) or the ball and
//! chain cannon ([`crate::chain`]), of those the player carries: at first the pistol and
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
//! bow, the hammer and the ball and chain use up ammunition ([`Arsenal`]): so much to start with, more in
//! the boxes lying about the world and dropped by enemies
//! ([`crate::pickups`]), unless the settings say it never runs out.
//!
//! Weapons are drawn as sprites at the bottom of the screen or as 3D models
//! ([`crate::models`]); in third person the body holds them. Shots wake up
//! enemies nearby. Dying puts the player back at the start with full health.

use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;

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
    Chain,
}

impl Weapon {
    pub const ALL: [Weapon; 14] = [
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
        Weapon::Chain,
    ];
    /// The number keys: the first for empty hands, then one for each
    /// weapon carried, in the order they were picked up.
    pub const KEYS: [KeyCode; 14] = [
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
        KeyCode::Backslash,
    ];

    /// What's on each of [`Weapon::KEYS`], for the bar.
    pub const KEY_NAMES: [&'static str; 14] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=", "←", "\\"];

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
            Weapon::Chain => "Ball and chain cannon",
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
            Weapon::Chain => "Chain",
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
            Weapon::Chain => "Fires an iron ball on a chain; right click winds the chain in, drawing you to the ball (or, both ways, the two together)",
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
    /// back energy balls, picks things up, winds the chain in), rather than
    /// spawn.
    pub fn uses_right_click(self) -> bool {
        matches!(self, Weapon::Javelin | Weapon::Energy | Weapon::Gravity | Weapon::Chain)
    }

    /// Its clip, if it has one (with reloading on): how many rounds it
    /// holds, how long reloading takes (s; loaded a round at a time, how
    /// long each takes).
    pub fn clip(self) -> Option<Clip> {
        let clip = |size, time, one_by_one| Some(Clip { size, time, one_by_one });
        match self {
            Weapon::Gun => clip(12, 1.1, false),
            Weapon::Smg => clip(40, 1.9, false),
            Weapon::Shotgun => clip(6, 0.45, true),
            Weapon::Rail => clip(4, 2.2, false),
            Weapon::Rocket => clip(4, 2.4, false),
            Weapon::Grenade => clip(6, 2.4, false),
            _ => None,
        }
    }

    /// What it uses up, a round a shot.
    pub fn ammo(self) -> Option<Ammo> {
        match self {
            Weapon::Gun | Weapon::Smg => Some(Ammo::Bullets),
            Weapon::Shotgun => Some(Ammo::Shells),
            Weapon::Rail => Some(Ammo::Cells),
            Weapon::Rocket => Some(Ammo::Rockets),
            Weapon::Grenade => Some(Ammo::Grenades),
            Weapon::Empty | Weapon::Javelin | Weapon::Energy | Weapon::Gravity | Weapon::Sword | Weapon::Bow | Weapon::Hammer | Weapon::Chain => None,
        }
    }

    /// Aimed with middle click: how many times as big aiming makes what's
    /// ahead look, as `s` has it (the railgun through its scope, the rest
    /// down their sights). None for those that aren't aimed: empty hands,
    /// the blades, and the gravity gun (whose middle click freezes).
    pub fn zoom(self, s: &PlayerSettings) -> Option<f32> {
        match self {
            Weapon::Rail => Some(s.scope_zoom),
            Weapon::Gun | Weapon::Shotgun | Weapon::Smg | Weapon::Rocket | Weapon::Grenade | Weapon::Energy | Weapon::Bow | Weapon::Javelin | Weapon::Chain => {
                Some(s.aim_zoom)
            }
            Weapon::Empty | Weapon::Gravity | Weapon::Sword | Weapon::Hammer => None,
        }
    }

    /// Aimed down its sights (the guns and launchers): brought into the
    /// middle of the view as it's aimed. (The others aimed only zoom.)
    pub fn sighted(self) -> bool {
        matches!(self, Weapon::Gun | Weapon::Shotgun | Weapon::Smg | Weapon::Rail | Weapon::Rocket | Weapon::Grenade)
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

/// A weapon's clip ([`Weapon::clip`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clip {
    pub size: u32,
    pub time: f32,
    pub one_by_one: bool,
}

/// Whether a weapon can fire now ([`Arsenal::spend`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fire {
    /// It fires (a round's gone).
    Go,
    /// Not yet: reloading (or about to, its clip empty).
    Wait,
    /// Nothing left to fire: a click.
    Dry,
}

/// How long before a reload's done its sound starts (s), so the clip
/// clacks home as it ends.
pub(crate) const RELOAD_SOUND: f32 = 0.33;

/// The ammunition in hand.
#[derive(Resource)]
pub struct Arsenal {
    /// Per [`Ammo`]: what's carried besides what's loaded (the reserve).
    pub ammo: [u32; 5],
    /// Per [`Weapon`]: what's loaded in its clip.
    pub clip: [u32; Weapon::ALL.len()],
    /// The weapon in hand is being reloaded: how long until it's done (the
    /// shotgun's: until the next shell's in).
    pub reloading: Option<f32>,
    /// How far down the weapon in hand is dipped for reloading (0 to 1,
    /// eased), for its animation.
    pub dip: f32,
    /// Said on the HUD for a moment (what was picked up, what's run out),
    /// and for how much longer.
    pub note: Option<(String, f32)>,
}

impl Default for Arsenal {
    fn default() -> Self {
        let clip = Weapon::ALL.map(|w| w.clip().map_or(0, |c| c.size));
        Arsenal { ammo: Ammo::ALL.map(|a| a.amounts().0), clip, reloading: None, dip: 0.0, note: None }
    }
}

impl Arsenal {
    /// How many rounds are left for `weapon` besides what's loaded (none:
    /// it doesn't use any).
    pub fn left(&self, weapon: Weapon) -> Option<u32> {
        weapon.ammo().map(|a| self.ammo[a as usize])
    }

    /// How many are loaded in `weapon`'s clip (none: it has none).
    pub fn loaded(&self, weapon: Weapon) -> Option<u32> {
        weapon.clip().map(|_| self.clip[weapon as usize])
    }

    /// Fire `weapon` if it can (using up a round if it needs one, from its
    /// clip with `clips` on, else from what's carried; `unlimited`: what's
    /// carried never runs out). An empty clip with more to load waits for
    /// its reload; the shotgun, being loaded, fires the shells it has
    /// (cutting the reload short). Nothing left at all: a click, said so.
    pub fn spend(&mut self, weapon: Weapon, unlimited: bool, clips: bool) -> Fire {
        let Some(ammo) = weapon.ammo() else { return Fire::Go };
        let (k, a) = (weapon as usize, ammo as usize);
        let Some(clip) = weapon.clip().filter(|_| clips) else {
            if unlimited {
                return Fire::Go;
            }
            if self.ammo[a] == 0 {
                self.say(format!("Out of {}", ammo.name()));
                return Fire::Dry;
            }
            self.ammo[a] -= 1;
            return Fire::Go;
        };
        if self.reloading.is_some() {
            if !(clip.one_by_one && self.clip[k] > 0) {
                return Fire::Wait;
            }
            self.reloading = None;
        }
        if self.clip[k] == 0 {
            if self.ammo[a] == 0 && !unlimited {
                self.say(format!("Out of {}", ammo.name()));
                return Fire::Dry;
            }
            self.reload(weapon, unlimited);
            return Fire::Wait;
        }
        self.clip[k] -= 1;
        Fire::Go
    }

    /// Start reloading `weapon` (in hand), if its clip isn't full, there's
    /// more to load and it isn't already: whether it did.
    pub fn reload(&mut self, weapon: Weapon, unlimited: bool) -> bool {
        let (Some(clip), Some(ammo)) = (weapon.clip(), weapon.ammo()) else { return false };
        let more = unlimited || self.ammo[ammo as usize] > 0;
        if self.reloading.is_some() || self.clip[weapon as usize] >= clip.size || !more {
            return false;
        }
        self.reloading = Some(clip.time);
        true
    }

    /// Time going by for `weapon` in hand: a reload going on (the whole
    /// clip loaded at its end, or the shotgun's shells one by one until
    /// it's full or there are none left), or starting by itself with its
    /// clip empty and more to load. The sound to play, if any.
    pub fn tick(&mut self, weapon: Weapon, unlimited: bool, dt: f32) -> Option<Sound> {
        let (Some(clip), Some(ammo)) = (weapon.clip(), weapon.ammo()) else {
            self.reloading = None;
            return None;
        };
        let (k, a) = (weapon as usize, ammo as usize);
        if self.reloading.is_none() && self.clip[k] == 0 {
            self.reload(weapon, unlimited);
        }
        let left = self.reloading?;
        let now = left - dt;
        // (The whole clip's sound starts just before it's in.)
        let mut sound = (!clip.one_by_one && left > RELOAD_SOUND && now <= RELOAD_SOUND).then_some(Sound::Reload);
        if now > 0.0 {
            self.reloading = Some(now);
            return sound;
        }
        let room = clip.size - self.clip[k].min(clip.size);
        let moved = if clip.one_by_one { room.min(1) } else { room };
        let moved = if unlimited { moved } else { moved.min(self.ammo[a]) };
        self.clip[k] += moved;
        if !unlimited {
            self.ammo[a] -= moved;
        }
        self.reloading = None;
        if clip.one_by_one {
            sound = (moved > 0).then_some(Sound::ShellIn);
            let more = unlimited || self.ammo[a] > 0;
            if self.clip[k] < clip.size && more {
                self.reloading = Some(clip.time + now);
            }
        }
        sound
    }

    /// `n` more of `ammo`, as far as there's room: how many were taken.
    pub fn add(&mut self, ammo: Ammo, n: u32) -> u32 {
        let left = &mut self.ammo[ammo as usize];
        let taken = n.min(ammo.amounts().1.saturating_sub(*left));
        *left += taken;
        taken
    }

    /// At least what there is to start with, of everything, and every clip
    /// full (back to life).
    pub fn top_up(&mut self) {
        for a in Ammo::ALL {
            self.ammo[a as usize] = self.ammo[a as usize].max(a.amounts().0);
        }
        for w in Weapon::ALL {
            self.clip[w as usize] = self.clip[w as usize].max(w.clip().map_or(0, |c| c.size));
        }
        self.reloading = None;
    }

    pub fn say(&mut self, text: String) {
        self.note = Some((text, 2.0));
    }
}

/// How long the player's untouchable after coming back to life (s).
pub const GRACE: f32 = 3.0;

#[derive(Resource)]
pub struct Combat {
    pub health: f32,
    pub kills: u32,
    pub deaths: u32,
    /// Red flash after being hit, fading.
    pub flash: f32,
    /// Time left showing that the player died.
    pub died: f32,
    /// Untouchable for a moment after coming back to life ([`GRACE`]).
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
    /// The damage of the last moment ([`crate::enemies::BLOW`] seconds), as
    /// one blow, and how long that has left: more than
    /// [`crate::enemies::KNOCKED`] of full health knocks the player down.
    blow: (f32, f32),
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
            blow: (0.0, 0.0),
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
        self.blow = (if self.blow.1 > 0.0 { self.blow.0 } else { 0.0 } + damage, crate::enemies::BLOW);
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
        // And one with the ball out (none in its mouth).
        Weapon::Chain => fire("chain").into_iter().chain(["chain_out".to_string()]).collect(),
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
                (reset, javelin::reset, energy::reset, sword::reset, bow::reset, crate::chain::reset).run_if(resource_exists_and_changed::<CurrentWorld>),
                switch_weapon,
                reload,
                fire,
                javelin::wield,
                energy::wield,
                explosives::wield,
                sword::wield,
                bow::wield,
                crate::chain::wield,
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
        UiTransform::IDENTITY,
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
    // (Not lying limp, nor dead: what was in hand is put away meanwhile;
    // nor with the hands on a vehicle's own guns.)
    let armed = player.seat.is_some_and(|s| s.armed);
    if game.aiming() && player.sling.is_none() && !player.limp && !player.dead && !armed {
        if !grip.holding() {
            *wheel += match scroll.unit {
                MouseScrollUnit::Line => scroll.delta.y,
                MouseScrollUnit::Pixel => scroll.delta.y / SCROLL_STEP,
            };
        }
        let steps = wheel.trunc();
        if steps != 0.0 {
            *wheel -= steps;
            settings.weapon = settings.cycle(-steps as i32);
        }
        // 1 empty hands, then those carried in turn.
        for (k, key) in Weapon::KEYS.into_iter().enumerate() {
            if !keys.just_pressed(key) {
                continue;
            }
            let slot = settings.slots().nth(k);
            match slot {
                Some(weapon) => settings.weapon = weapon,
                None => arsenal.say(format!("Nothing on {}: carrying {}", Weapon::KEY_NAMES[k], settings.carried.len())),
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
        // (A reload under way is given up.)
        (arsenal.reloading, arsenal.dip) = (None, 0.0);
        if game.playing() {
            sfx.play(Sound::Switch);
        }
    }
}

/// With reloading on, R reloads the weapon in hand (if its clip isn't full
/// and there's more to load); a reload goes on, and one starts by itself
/// when a clip runs empty. The weapon dips out of the way while it's
/// reloaded.
fn reload(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut arsenal: ResMut<Arsenal>,
    mut sfx: ResMut<Sfx>,
) {
    let dt = if game.playing() { time.delta_secs() } else { 0.0 };
    let weapon = settings.weapon;
    if !settings.reloading {
        arsenal.reloading = None;
    } else {
        if game.aiming() && keys.just_pressed(KeyCode::KeyR) {
            arsenal.reload(weapon, settings.unlimited_ammo);
        }
        if let Some(sound) = arsenal.tick(weapon, settings.unlimited_ammo, dt) {
            sfx.play(sound);
        }
    }
    let down = arsenal.reloading.is_some() as u8 as f32;
    arsenal.dip += (down - arsenal.dip) * (1.0 - (-9.0 * dt).exp());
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
    let wall = world.ray_breaking(from, from + dir * RANGE, dir * 5.0);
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
/// `end`: a cube is knocked for `damage` (and takes it); a hole and sparks
/// are left.
fn strike_wall(cubes: &mut Props, effects: &mut Effects, end: Vec3, dir: Vec3, wall: crate::collision::Hit, damage: f32) {
    // The side seen (a 2D maze's floor is two-faced).
    let normal = if wall.normal.dot(dir) > 0.0 { -wall.normal } else { wall.normal };
    if let Some(cube) = wall.body {
        cubes.kick(cube, end, dir * (KNOCK * damage));
    }
    // A vehicle (boxes after the cubes'): sparks off it, no hole (it
    // may drive off), and it takes the shot, as a prop does.
    let vehicle = wall.body.is_some_and(|k| k as usize >= cubes.count());
    if let Some(k) = wall.body {
        cubes.harm(k, end, dir * 3.0, damage);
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
    let wall = world.ray_breaking(from, from + dir * RANGE, dir * 5.0);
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
        Weapon::Chain => Vec2::new(11.0, 6.5),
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
        models::gun_muzzle(weapon, fov, player.aimed())
    } else {
        // In line with where the sprite's muzzle shows on the screen: the
        // picture is a square [`GUN_SIZE`] of the window's height, standing
        // on the middle of its bottom edge (moved, aiming).
        let k = (fov.to_radians() * 0.5).tan();
        let px = sprite_muzzle(weapon);
        let moved = sprite_aim(weapon, player.aimed());
        let (x, y) = (((px.x - 16.0) / 32.0 * GUN_SIZE + moved.x) / 50.0, -1.0 + ((32.0 - px.y) / 32.0 * GUN_SIZE + moved.y) / 50.0);
        Vec3::new(x * k, y * k, -1.0) * 0.4
    };
    player.eye() + player.look_rotation() * at
}

/// How far up a sighted weapon's sprite comes, aimed (hundredths of the
/// window's height).
const SPRITE_RISE: f32 = 8.0;

/// How far `weapon`'s sprite is moved `aimed` of the way into aiming
/// (hundredths of the window's height, across and up): a sighted one with
/// its muzzle under the middle of the view, up a little.
fn sprite_aim(weapon: Weapon, aimed: f32) -> Vec2 {
    if !weapon.sighted() {
        return Vec2::ZERO;
    }
    Vec2::new(-(sprite_muzzle(weapon).x - 16.0) / 32.0 * GUN_SIZE, SPRITE_RISE) * aimed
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
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    (mut combat, mut arsenal): (ResMut<Combat>, ResMut<Arsenal>),
    mut world: ResMut<CollisionWorld>,
    mut cubes: ResMut<Props>,
    mut effects: ResMut<Effects>,
    (mut sfx, mut ragdolls): (ResMut<Sfx>, ResMut<crate::ragdoll::Ragdolls>),
    mut creatures: Query<(Entity, &mut Creature)>,
    mut rng: Local<Option<Rng>>,
) {
    let dt = time.delta_secs();
    combat.cooldown -= dt;
    combat.since_shot += dt;
    let weapon = settings.weapon;
    if !weapon.hitscan() || player.limp || player.dead {
        // The others see to their own triggers.
        return;
    }
    let held = mouse.pressed(MouseButton::Left) && game.aiming();
    if !combat.trigger(game.aiming(), held) {
        return;
    }
    let Some(burst) = burst(weapon, &settings, combat.bloom) else { return };
    match arsenal.spend(weapon, settings.unlimited_ammo, settings.reloading) {
        Fire::Go => {}
        Fire::Wait => return,
        Fire::Dry => {
            // A click, and the trigger has to be pulled again.
            sfx.play(Sound::DryFire);
            combat.armed = false;
            return;
        }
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
    let by = (Side::Ally.firing(settings.friendly_fire), Who::Player);
    let from = muzzle(&player, weapon, game.models, player.fov(settings.fov), eye + aim * 30.0);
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
        // (A ragdoll's part on its way nudged; a corpse torn apart by a
        // violent shot.)
        let violent = matches!(weapon, Weapon::Shotgun | Weapon::Rail);
        ragdolls.shot(eye, dir, end.distance(eye), burst.damage, violent);
        for h in hits {
            let Who::Creature(entity) = h.who else { continue };
            let Ok((_, mut c)) = creatures.get_mut(entity) else { continue };
            let times = c.brain.head_hit(h.part, eye, dir, settings.headshot);
            if times > 1.0 {
                sfx.play(Sound::Headshot);
            }
            // (Shotgun pellets and the rail tear apart what they kill.)
            if matches!(weapon, Weapon::Shotgun | Weapon::Rail) {
                c.brain.violent();
            }
            if c.brain.wound(h.part, burst.damage * times, Who::Player) {
                combat.kills += 1;
            }
            // (Where it landed: along the shot, nearest its middle.)
            let middle = (h.a + h.b) * 0.5;
            c.brain.struck(eye + dir * dir.dot(middle - eye).max(0.0), dir, burst.damage * times, Vec3::ZERO);
            if !cried.contains(&entity) {
                cried.push(entity);
                sfx.cry(c.brain.species, Cry::Hurt, c.brain.body.pos, 1.0);
            }
        }
    }
    // The railgun kicks: back along the shot, and off the ground a little
    // (so the shove carries) if it was stood on.
    if weapon == Weapon::Rail && settings.rail_kick > 0.0 && player.seat.is_none() {
        let lift = if player.grounded { player.up() * (settings.rail_kick * 0.25) } else { Vec3::ZERO };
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
    (current, world): (Option<Res<CurrentWorld>>, Option<ResMut<CollisionWorld>>),
    (mut sfx, game): (ResMut<Sfx>, Res<GameState>),
    mut creatures: Query<&mut Creature>,
) {
    let dt = time.delta_secs();
    combat.flash = (combat.flash - dt).max(0.0);
    combat.died = (combat.died - dt).max(0.0);
    combat.grace = (combat.grace - dt).max(0.0);
    combat.hurt_through(fall_damage(player.landed, &settings));
    // Fallen off the world (or got under the ground of a planetoid), with
    // the settings saying that kills (not flying through walls, nor dead
    // already): dead, at once.
    let off = current.as_ref().is_some_and(|c| player.pos.y < c.fall_limit()) || (player.seat.is_none() && world.is_some_and(|mut w| w.buried(player.pos)));
    if off && settings.out_of_bounds == crate::OutOfBounds::Kill && player.mode != crate::player::MoveMode::Noclip && !player.dead && combat.health > 0.0 {
        (combat.health, combat.hurt) = (0.0, true);
    }
    if combat.hurt {
        combat.hurt = false;
        sfx.play(if combat.health > 0.0 { Sound::Hurt } else { Sound::Death });
    }
    combat.health = combat.health.min(settings.health);
    // Lain dead long enough: back (safe a while from then).
    if player.dead && combat.died <= 0.0 {
        player.dead = false;
        combat.grace = GRACE;
        respawn(&mut player, current.as_deref(), &mut creatures);
        return;
    }
    if combat.health > 0.0 {
        // A blow of more than three quarters of full health (just now):
        // knocked down. (Its moment runs out after it's looked at, so a
        // frame longer than the moment doesn't let it pass.)
        if combat.blow.1 > 0.0 && combat.blow.0 > crate::enemies::KNOCKED * settings.health && !player.dead {
            (player.knocked, combat.blow.0) = (true, 0.0);
        }
        combat.blow.1 -= dt;
        return;
    }
    // Back to the start with full health (and enough to shoot with), and
    // the enemies' hunt is off. Any lurking at the start go back where they
    // came from. With 3D models (and not in a vehicle), the body lies dead
    // where it fell a while first, a ragdoll ([`crate::ragdoll`]).
    combat.deaths += 1;
    combat.died = 2.5;
    combat.health = settings.health;
    // (The blow that killed is spent: it doesn't knock down whoever comes
    // back.)
    combat.blow = (0.0, 0.0);
    // (Any reload's given up, every clip full again.)
    arsenal.top_up();
    // (Untouchable lying there, and a while after coming back.)
    if game.models && player.seat.is_none() && player.free.is_none() && !player.puppet {
        player.dead = true;
        // (What it was riding, or flying under, is let go of.)
        player.collapse();
        combat.grace = combat.died + GRACE;
        return;
    }
    combat.grace = GRACE;
    respawn(&mut player, current.as_deref(), &mut creatures);
}

/// Back to the start (standing as the world has up there), and the enemies'
/// hunt off: any lurking at the start go back where they came from.
fn respawn(player: &mut Player, current: Option<&CurrentWorld>, creatures: &mut Query<&mut Creature>) {
    let Some(current) = current else { return };
    let eye = current.cell_eye(current.start());
    player.frame = crate::procedural::pull::Frame::upright(current.up(eye));
    player.place(eye, current.start_facing());
    let start = player.pos;
    for mut c in creatures.iter_mut() {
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
        Weapon::Chain => (2.0, 3.8),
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
/// kick, the javelin's throwing and riding, the gravity gun's hold, the ball
/// and chain cannon's mouth empty while its ball's out, a bob while
/// walking, and coming up into view after a change.
#[allow(clippy::too_many_arguments)]
fn show_weapon(
    time: Res<Time>,
    game: Res<GameState>,
    combat: Res<Combat>,
    quiver: Res<Quiver>,
    grip: Res<Grip>,
    (swing, bow, chain): (Res<Swing>, Res<Bow>, Res<crate::chain::Chain>),
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    assets: Option<Res<WeaponAssets>>,
    (arsenal, hand): (Res<Arsenal>, Res<models::FirstPersonHand>),
    mut sprites: Query<(&mut Held, &mut ImageNode, &mut Node, &mut UiTransform, &mut Visibility)>,
) {
    let (Some(assets), Ok((mut held, mut image, mut node, mut turned, mut visibility))) = (assets, sprites.single_mut()) else { return };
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
                // The ball out: none in its mouth.
                0 if weapon == Weapon::Chain && chain.out() => 4,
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
    // (Still while the game's paused, as the models are.)
    let dt = if game.playing() { time.delta_secs() } else { 0.0 };
    held.time += dt;
    let speed = player.frame.flat(player.vel).length();
    held.bob += dt * speed * 1.3;
    // Ease the sway in and out rather than snapping.
    let target = if player.striding() { 1.0 } else { 0.0 };
    held.sway += (target - held.sway) * (1.0 - (-8.0 * dt).exp());
    let raise = (combat.since_switch / RAISE).min(1.0);
    let drop = drop.max((1.0 - raise).powi(2));
    let jitter = Vec2::new((held.time * 71.0).sin(), (held.time * 53.0).cos()) * 0.35 * shake;
    // Reloading: dipped down and tilted over (and out of the aim).
    let dip = arsenal.dip * arsenal.dip * (3.0 - 2.0 * arsenal.dip);
    // Aimed: moved over to the middle and up, and steadier.
    let moved = sprite_aim(weapon, player.aimed() * (1.0 - dip));
    let sway = held.sway * (1.0 - 0.75 * player.aimed());
    node.margin.left = Val::Vh(-GUN_SIZE / 2.0 + held.bob.sin() * 1.6 * sway + jitter.x + 4.0 * dip + moved.x);
    // (Dipped by a landing as the models are: see `models::sway`.)
    let landed = hand.dip() * LANDED;
    node.bottom = Val::Vh(-(held.bob * 2.0).cos().abs() * 1.2 * sway - kick - drop * GUN_SIZE + jitter.y - DIP * dip - landed + moved.y);
    let tilt = Rot2::radians(0.45 * dip);
    if turned.rotation != tilt {
        turned.rotation = tilt;
    }
}

/// How far the weapon sprite dips while reloading (a share of the window's
/// height, in hundredths).
const DIP: f32 = 9.0;
/// How far a landing dips it, for each metre the model in its place would
/// dip (hundredths of the window's height: the model's 0.17 m from the eye).
const LANDED: f32 = 320.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// What [`suffer`] needs: the player in a small maze, a frame of 1/60 s,
    /// with 3D models or not.
    fn suffering(models: bool) -> World {
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        w.insert_resource(Combat::default());
        w.insert_resource(Arsenal::default());
        w.insert_resource(PlayerSettings::default());
        let mut player = Player::default();
        player.pos = Vec3::new(30.0, 1.0, 30.0);
        w.insert_resource(player);
        let s = crate::MazeSettings { size_2d: [4, 4], ..default() };
        let maze = crate::maze::Maze::generate(crate::geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
        let bp = s.build_params();
        w.insert_resource(CurrentWorld { level: crate::Level::Maze { maze, build: bp, polygons: (0, 0) }, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 });
        w.insert_resource(Sfx::default());
        w.insert_resource(GameState { menu_open: false, models, ..default() });
        w
    }

    #[test]
    fn off_the_world_the_player_dies_only_if_the_settings_say_so() {
        // Fallen below the world: dead at once with the settings at kill
        // (not flying through walls); else not (put back, or falling on:
        // see `crate::player`).
        use bevy::ecs::system::RunSystemOnce;
        use crate::OutOfBounds;
        for oob in OutOfBounds::ALL {
            for noclip in [false, true] {
                let mut w = suffering(true);
                w.resource_mut::<PlayerSettings>().out_of_bounds = oob;
                let limit = w.resource::<CurrentWorld>().fall_limit();
                {
                    let mut p = w.resource_mut::<Player>();
                    p.pos.y = limit - 5.0;
                    if noclip {
                        p.mode = crate::player::MoveMode::Noclip;
                    }
                }
                w.run_system_once(suffer).unwrap();
                let killed = (w.resource::<Combat>().deaths, w.resource::<Player>().dead) == (1, true);
                assert_eq!(killed, oob == OutOfBounds::Kill && !noclip, "{oob:?}, noclip {noclip}");
                // (Dead, once.)
                w.run_system_once(suffer).unwrap();
                assert!(w.resource::<Combat>().deaths <= 1);
            }
        }
    }

    #[test]
    fn under_a_planetoids_ground_the_player_dies_as_if_off_the_world() {
        // Nothing falls off a world of planetoids, but inside one there's
        // no way back: with the settings at kill, that's death too (not
        // flying through walls, nor standing on its ground).
        use bevy::ecs::system::RunSystemOnce;
        use crate::OutOfBounds;
        use crate::procedural::{Kind, PlanetoidSettings, ProcSettings};
        let planetoids = PlanetoidSettings { count: 1, size: 16.0, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, ..default() };
        let made = crate::procedural::generate(&ProcSettings { kind: Kind::Planetoids, planetoids, ..default() }, 1).expect("a world of planetoids");
        for oob in OutOfBounds::ALL {
            for (out, noclip) in [(10.0, false), (10.0, true), (16.9, false)] {
                let mut w = suffering(true);
                w.resource_mut::<PlayerSettings>().out_of_bounds = oob;
                let mut world = CollisionWorld::new(made.collision.clone(), made.cell);
                world.pull = made.pull.clone();
                w.insert_resource(world);
                {
                    let mut p = w.resource_mut::<Player>();
                    p.pos = Vec3::new(0.6, 0.0, 0.8) * out;
                    if noclip {
                        p.mode = crate::player::MoveMode::Noclip;
                    }
                }
                w.run_system_once(suffer).unwrap();
                let killed = (w.resource::<Combat>().deaths, w.resource::<Player>().dead) == (1, true);
                assert_eq!(killed, oob == OutOfBounds::Kill && !noclip && out < 16.0, "{oob:?}, {out} m out, noclip {noclip}");
            }
        }
    }

    #[test]
    fn a_hard_blow_knocks_the_player_down_and_death_lies_a_while() {
        use bevy::ecs::system::RunSystemOnce;
        let world = suffering;
        // A blow of 70 of 100: no more than staggered; 80, knocked down;
        // however long the frame it comes in (a hitch of a fifth of a
        // second, or half of one, as much as the blow's moment).
        for frame in [1.0 / 60.0, 0.2, 0.5] {
            for (blow, knocked) in [(70.0, false), (80.0, true)] {
                let mut w = world(true);
                let mut time = Time::<()>::default();
                time.advance_by(std::time::Duration::from_secs_f32(frame));
                w.insert_resource(time);
                w.resource_mut::<Combat>().hurt(blow);
                w.run_system_once(suffer).unwrap();
                assert_eq!(w.resource::<Player>().knocked, knocked, "a blow of {blow} in a frame of {frame} s");
                // (And not again the frame after.)
                w.resource_mut::<Player>().knocked = false;
                w.run_system_once(suffer).unwrap();
                assert!(!w.resource::<Player>().knocked, "knocked down twice by a blow of {blow}");
            }
        }
        // Blows a moment apart are one blow, a long frame or not: two of 45
        // knock down; two of 45 further apart than that don't.
        for (apart, knocked) in [(0.1, true), (0.3, false)] {
            let mut w = world(true);
            w.resource_mut::<Combat>().hurt(45.0);
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(apart));
            w.insert_resource(time);
            w.run_system_once(suffer).unwrap();
            w.resource_mut::<Combat>().hurt(45.0);
            w.run_system_once(suffer).unwrap();
            assert_eq!(w.resource::<Player>().knocked, knocked, "two blows of 45, {apart} s apart");
        }
        // Killed, with 3D models: dead where it fell (to lie as a ragdoll)
        // until the time showing it's died is up; then back at the start.
        let mut w = world(true);
        w.resource_mut::<Combat>().hurt(150.0);
        w.run_system_once(suffer).unwrap();
        assert!(w.resource::<Player>().dead && w.resource::<Player>().pos == Vec3::new(30.0, 1.0, 30.0));
        let mut t = 0.0f32;
        while w.resource::<Player>().dead {
            w.run_system_once(suffer).unwrap();
            t += 1.0 / 60.0;
            assert!(t < 3.0, "never came back");
        }
        assert!((t - 2.5).abs() < 0.05, "back after {t} s");
        let start = w.resource::<CurrentWorld>().cell_eye(w.resource::<CurrentWorld>().start());
        assert!(w.resource::<Player>().eye().distance(start) < 0.01);
        // Untouchable all the while it lay there, and for the grace from
        // coming back.
        assert!((w.resource::<Combat>().grace - GRACE).abs() < 0.05, "{}", w.resource::<Combat>().grace);
        // Back on its feet: the blow that killed it doesn't knock it down
        // again.
        for _ in 0..30 {
            w.run_system_once(suffer).unwrap();
            let p = w.resource::<Player>();
            assert!(!p.knocked && !p.limp && !p.dead && !p.behind(), "down again after coming back");
        }
        // With pictures for the creatures: back at once, as before.
        let mut w = world(false);
        w.resource_mut::<Combat>().hurt(150.0);
        w.run_system_once(suffer).unwrap();
        assert!(!w.resource::<Player>().dead && w.resource::<Player>().eye().distance(start) < 0.01);
    }

    #[test]
    fn coming_back_to_life_on_a_planetoid_the_body_stands_as_up_is_at_the_start() {
        use bevy::ecs::system::RunSystemOnce;
        use crate::procedural::{Kind, ProcSettings};
        // Died standing on the side of one (along x): back at the start,
        // standing as the world has up there.
        let procedural = ProcSettings { kind: Kind::Planetoids, ..default() };
        let settings = crate::MazeSettings { category: crate::Category::Procedural, procedural, seed: 2, ..default() };
        let w = crate::procedural::generate(&settings.procedural, 2).expect("made");
        let current = CurrentWorld { level: crate::Level::Procedural(Box::new(w)), settings, generation_ms: 0.0, triangles: 0, vertices: 0 };
        let up = current.up(current.cell_eye(current.start()));
        let mut w = World::new();
        let mut player = Player::default();
        player.frame = crate::procedural::pull::Frame::upright(Vec3::X);
        w.insert_resource(player);
        w.insert_resource(current);
        w.run_system_once(|mut p: ResMut<Player>, c: Res<CurrentWorld>, mut q: Query<&mut Creature>| respawn(&mut p, Some(&c), &mut q)).unwrap();
        let frame = w.resource::<Player>().frame;
        assert!(frame.up().distance(up) < 1e-5 && up.distance(Vec3::X) > 0.1, "standing along {} where up is {up}", frame.up());
    }

    #[test]
    fn no_weapon_comes_up_lying_limp_or_dead() {
        use bevy::ecs::system::RunSystemOnce;
        for (limp, dead) in [(true, false), (false, true), (false, false)] {
            let mut w = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            w.insert_resource(time);
            w.insert_resource(AccumulatedMouseScroll::default());
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(Weapon::KEYS[1]);
            w.insert_resource(keys);
            w.insert_resource(GameState { menu_open: false, ..default() });
            let mut player = Player::default();
            (player.limp, player.dead) = (limp, dead);
            w.insert_resource(player);
            w.insert_resource(Grip::default());
            w.insert_resource(PlayerSettings { weapon: Weapon::Empty, ..default() });
            w.insert_resource(Combat::default());
            w.insert_resource(Arsenal::default());
            w.insert_resource(Sfx::default());
            w.run_system_once(switch_weapon).unwrap();
            let up = w.resource::<PlayerSettings>().weapon != Weapon::Empty;
            assert_eq!(up, !limp && !dead, "limp {limp} dead {dead}");
        }
    }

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
        // An ally in the way: passed through, to the fly; with friendly
        // fire on, hit.
        let ally = Hitbox { side: Side::Ally, ..walker(4, Vec3::new(1.5, 1.0, 0.0)) };
        let both = [ally, fly];
        for (friendly, hit) in [(false, who(2)), (true, who(4))] {
            let (_, h) = shoot(&mut world, &mut cubes, &mut effects, &both, (Side::Ally.firing(friendly), Who::Player), from, Vec3::X, 25.0);
            assert_eq!(h.map(|h| h.who), Some(hit), "friendly fire {friendly}");
        }
    }

    #[test]
    fn the_scroll_wheel_goes_round_the_weapons() {
        // Empty hands, then those carried in the order they were picked up:
        // at first, the pistol and the gravity gun.
        let mut s = PlayerSettings::default();
        let from = |s: &mut PlayerSettings, w: Weapon, steps: i32| {
            s.weapon = w;
            s.cycle(steps)
        };
        assert_eq!(from(&mut s, Weapon::Empty, 1), Weapon::Gun);
        assert_eq!(from(&mut s, Weapon::Gun, 1), Weapon::Gravity);
        assert_eq!(from(&mut s, Weapon::Gravity, 1), Weapon::Empty);
        assert_eq!(from(&mut s, Weapon::Gun, -2), Weapon::Gravity);
        assert_eq!(from(&mut s, Weapon::Gun, 3), Weapon::Gun);
        // Picked up later, later in the list, whatever its kind.
        assert!(s.give(Weapon::Sword) && s.give(Weapon::Javelin));
        assert_eq!(s.slots().collect::<Vec<_>>(), [Weapon::Empty, Weapon::Gun, Weapon::Gravity, Weapon::Sword, Weapon::Javelin]);
        assert_eq!(from(&mut s, Weapon::Gravity, 1), Weapon::Sword);
        assert_eq!(from(&mut s, Weapon::Javelin, 1), Weapon::Empty);
        assert_eq!(from(&mut s, Weapon::Empty, -1), Weapon::Javelin);
        assert_eq!(from(&mut s, Weapon::Gun, -12), Weapon::Javelin);
        // Nothing carried: empty hands, round and round.
        s.carried.clear();
        assert_eq!(from(&mut s, Weapon::Empty, 3), Weapon::Empty);
        assert_eq!(Weapon::named("energy"), Some(Weapon::Energy));
        assert_eq!(Weapon::named("JAV"), Some(Weapon::Javelin));
        assert_eq!(Weapon::named(""), None);
        // Each by the start of its name or its short one; a gun's the pistol.
        for w in Weapon::ALL {
            assert_eq!(Weapon::named(w.name()), Some(w));
            assert_eq!(Weapon::named(&w.short().to_lowercase()), Some(w));
        }
        assert_eq!([Weapon::named("gun"), Weapon::named("smg"), Weapon::named("rocket")], [Some(Weapon::Gun), Some(Weapon::Smg), Some(Weapon::Rocket)]);
        // A key for empty hands and for each that can be carried.
        assert_eq!(Weapon::KEYS.len(), 1 + crate::CARRY);
        assert_eq!(Weapon::KEY_NAMES.len(), Weapon::KEYS.len());
        assert!(Weapon::ALL.iter().enumerate().all(|(k, w)| *w as usize == k));
    }

    #[test]
    fn ammunition_runs_out_and_is_picked_up() {
        // With reloading off: a round a shot from what's carried.
        let mut a = Arsenal::default();
        let go = |a: &mut Arsenal, w: Weapon, unlimited: bool| a.spend(w, unlimited, false) == Fire::Go;
        assert_eq!(a.left(Weapon::Gun), Some(Ammo::Bullets.amounts().0));
        assert_eq!(a.left(Weapon::Javelin), None);
        // The pistol and the machine gun share their bullets.
        assert!(go(&mut a, Weapon::Gun, false) && go(&mut a, Weapon::Smg, false));
        assert_eq!(a.left(Weapon::Smg), Some(Ammo::Bullets.amounts().0 - 2));
        // The last rocket, then none: it says so, and can't shoot.
        a.ammo[Ammo::Rockets as usize] = 1;
        assert!(go(&mut a, Weapon::Rocket, false) && a.spend(Weapon::Rocket, false, false) == Fire::Dry);
        assert!(a.note.as_ref().is_some_and(|(n, _)| n == "Out of rockets"));
        // Unless it never runs out; and what uses none always can.
        assert!(go(&mut a, Weapon::Rocket, true) && go(&mut a, Weapon::Javelin, false) && go(&mut a, Weapon::Gravity, false));
        assert_eq!(a.left(Weapon::Rocket), Some(0));
        // Boxes fill it up, as far as can be carried.
        let (_, most, pack) = Ammo::Rockets.amounts();
        assert_eq!(a.add(Ammo::Rockets, pack), pack);
        a.ammo[Ammo::Rockets as usize] = most - 1;
        assert_eq!((a.add(Ammo::Rockets, pack), a.add(Ammo::Rockets, pack)), (1, 0));
        // Back to life with at least what there was to start with, and
        // every clip full.
        a.ammo = [0, 500, 0, 0, 0];
        a.clip[Weapon::Rail as usize] = 1;
        a.reloading = Some(1.0);
        a.top_up();
        assert_eq!(a.ammo, [80, 500, 8, 8, 8]);
        assert_eq!((a.loaded(Weapon::Rail), a.reloading), (Some(4), None));
        for ammo in Ammo::ALL {
            let (start, most, pack) = ammo.amounts();
            assert!(start <= most && pack <= start && Weapon::ALL.iter().any(|w| w.ammo() == Some(ammo)), "{ammo:?}");
        }
        // Every weapon that uses something has a clip, and none else.
        assert!(Weapon::ALL.iter().all(|w| w.ammo().is_some() == w.clip().is_some()));
    }

    /// Time going by for `w` in hand, `seconds` of it in steps of 1/60 s:
    /// the sounds it made.
    fn wait(a: &mut Arsenal, w: Weapon, unlimited: bool, seconds: f32) -> Vec<Sound> {
        (0..(seconds * 60.0).round() as usize).filter_map(|_| a.tick(w, unlimited, 1.0 / 60.0)).collect()
    }

    #[test]
    fn clips_empty_and_reload_from_what_is_carried() {
        let mut a = Arsenal::default();
        let gun = Weapon::Gun;
        let fire = |a: &mut Arsenal, w: Weapon| a.spend(w, false, true);
        // Full to start: a round a shot from the clip, none from the rest.
        assert_eq!((a.loaded(gun), a.left(gun)), (Some(12), Some(80)));
        assert_eq!(fire(&mut a, gun), Fire::Go);
        assert_eq!((a.loaded(gun), a.left(gun)), (Some(11), Some(80)));
        // R: reloading for its time, unable to fire, then full (taking only
        // what it needed); not again while it's full.
        assert!(a.reload(gun, false) && !a.reload(gun, false));
        assert_eq!(fire(&mut a, gun), Fire::Wait);
        let sounds = wait(&mut a, gun, false, 0.7);
        assert!(a.reloading.is_some() && sounds.is_empty());
        // (Its sound just before the end, so the clip clacks home as it's in.)
        assert_eq!(wait(&mut a, gun, false, 0.45), [Sound::Reload]);
        assert_eq!((a.loaded(gun), a.left(gun), a.reloading), (Some(12), Some(79), None));
        assert!(!a.reload(gun, false));
        // Emptied: it reloads by itself, right after the shot that did it,
        // with no click.
        for _ in 0..12 {
            assert_eq!(fire(&mut a, gun), Fire::Go);
        }
        assert_eq!(a.loaded(gun), Some(0));
        a.tick(gun, false, 1.0 / 60.0);
        assert!(a.reloading.is_some());
        assert_eq!(fire(&mut a, gun), Fire::Wait);
        wait(&mut a, gun, false, 1.2);
        assert_eq!((a.loaded(gun), a.left(gun)), (Some(12), Some(67)));
        // The machine gun shares the bullets, its clip its own.
        assert_eq!(a.loaded(Weapon::Smg), Some(40));
        // Not enough left to fill it: what there is.
        a.clip[gun as usize] = 0;
        a.ammo[Ammo::Bullets as usize] = 5;
        wait(&mut a, gun, false, 1.2);
        assert_eq!((a.loaded(gun), a.left(gun)), (Some(5), Some(0)));
        // None left at all: a click and "Out of", not a reload.
        a.clip[gun as usize] = 0;
        assert_eq!(fire(&mut a, gun), Fire::Dry);
        assert!(!a.reload(gun, false) && a.reloading.is_none());
        assert!(a.note.as_ref().is_some_and(|(n, _)| n == "Out of bullets"));
        // Never running out: the clip still empties and reloads, and what's
        // carried stays as it was.
        a.clip[gun as usize] = 1;
        assert_eq!(a.spend(gun, true, true), Fire::Go);
        assert_eq!(a.spend(gun, true, true), Fire::Wait);
        wait(&mut a, gun, true, 1.2);
        assert_eq!((a.loaded(gun), a.left(gun)), (Some(12), Some(0)));
    }

    #[test]
    fn the_shotgun_loads_shell_by_shell_and_fires_between() {
        let mut a = Arsenal::default();
        let shotgun = Weapon::Shotgun;
        a.clip[shotgun as usize] = 2;
        a.ammo[Ammo::Shells as usize] = 3;
        // A shell every 0.45 s, each with its sound.
        assert!(a.reload(shotgun, false));
        assert_eq!(wait(&mut a, shotgun, false, 0.47), [Sound::ShellIn]);
        assert_eq!((a.loaded(shotgun), a.left(shotgun)), (Some(3), Some(2)));
        assert!(a.reloading.is_some());
        // Firing with shells in it cuts the reload short.
        assert_eq!(a.spend(shotgun, false, true), Fire::Go);
        assert_eq!((a.loaded(shotgun), a.reloading), (Some(2), None));
        // Until it's out of shells to load (not full).
        assert!(a.reload(shotgun, false));
        assert_eq!(wait(&mut a, shotgun, false, 1.0), [Sound::ShellIn, Sound::ShellIn]);
        assert_eq!((a.loaded(shotgun), a.left(shotgun), a.reloading), (Some(4), Some(0), None));
        // Or until full.
        a.ammo[Ammo::Shells as usize] = 20;
        assert!(a.reload(shotgun, false));
        assert_eq!(wait(&mut a, shotgun, false, 2.0).len(), 2);
        assert_eq!((a.loaded(shotgun), a.left(shotgun), a.reloading), (Some(6), Some(18), None));
        // Empty and reloading, it can't fire till a shell's in.
        a.clip[shotgun as usize] = 0;
        assert_eq!(a.spend(shotgun, false, true), Fire::Wait);
        assert!(a.reloading.is_some() && a.spend(shotgun, false, true) == Fire::Wait);
        wait(&mut a, shotgun, false, 0.47);
        assert_eq!(a.spend(shotgun, false, true), Fire::Go);
    }

    #[test]
    fn changing_weapon_gives_up_a_reload() {
        // (As the systems do it: a reload belongs to the weapon in hand.)
        let mut a = Arsenal::default();
        a.clip[Weapon::Rail as usize] = 0;
        a.tick(Weapon::Rail, false, 0.1);
        assert!(a.reloading.is_some());
        // Something without a clip in hand: no reload.
        a.tick(Weapon::Sword, false, 0.1);
        assert!(a.reloading.is_none() && a.loaded(Weapon::Rail) == Some(0));
        // Back to it: it starts again, from the beginning.
        a.tick(Weapon::Rail, false, 0.1);
        assert!(a.reloading.is_some_and(|t| t > 2.0));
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
        // Each gun's frames run their course and come back to rest; each
        // picture's there.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fps");
        for w in Weapon::ALL {
            assert_eq!((fire_frame(w, 0.0), fire_frame(w, 5.0)), (1, 0), "{w:?}");
            assert!(frame_names(w).is_empty() != w.held(), "{w:?}");
            for name in frame_names(w) {
                assert!(dir.join(format!("{name}.png")).is_file(), "no picture {name} of {w:?}");
            }
        }
    }
}
