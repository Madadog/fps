//! The minigames ([`Mode::minigame`]: picked on the menu's Game mode page
//! beside the game modes): each makes its own world, whatever the World
//! page says ([`tailored`], [`dress`]), with nothing scattered through it,
//! gives the player what they play it with for as long as it's the world,
//! and its own time of day, going round from the one the game starts with
//! ([`Loadout`]: put back as it was with the next one), and keeps its own
//! rules ([`Play`]). The best results at each are kept on boards
//! ([`Records`]), which are saved as they change and read back when the
//! game's next run.
//!
//! Chopsticks: the player, with nothing in hand, is in a box open at the
//! front, too thin to do more in than step left and right and jump (the
//! open front lets everything through but them: [`confine`]). Walkers
//! stand a way off in front of it, posted there ([`Brain::posted`]), and
//! throw javelins. It's won by living to the time limit; with no limit
//! it goes on until the player's killed, and how long they lasted is
//! kept (on a board of its own for each of the [`Preset`]s). The land round
//! the box is a desert, as low as terrain goes. A low fence along the open
//! front is there to be seen, no more. Whoever gets out of the box anyway
//! (flying through its walls) has the sky turn red on them, and javelins
//! and rockets come at them from all round, more and more of them. (The
//! others have the like for whoever leaves what they're played in, the
//! sky red as a warning each time.)
//!
//! Rocket golf: planetoids as far apart as they go, with no beams between
//! them; the goal is on one of them, anywhere, and the player has a rocket
//! launcher that never runs out, blasts that throw as hard as they can be
//! set to and don't hurt whoever fired them, and feet that neither walk
//! nor jump ([`crate::player::Player::rooted`]). Reaching the goal ends
//! it: the rockets fired and the time taken are kept. It opens with a look
//! at the goal from above it, the view then flying to the player's own
//! ([`crate::player::Player::cutscene`]; a click or Space skips it).
//! Whoever flies (or flies through walls) is blown up [`FLOWN`] metres on.
//!
//! Raining crates: on a small flat world, crates fall from far above, all
//! over it. One that touches the ground is gone at once
//! ([`Props::smash`]); one that lands on the player hurts by how big it
//! is and how fast it came ([`BLOW`]). It's won by living to the time
//! limit (or goes on until the player's killed, or falls off). Whoever
//! flies off the ground (past its edge, under it, or over where the
//! crates come from) is a crate themself [`CRATED`] seconds on, and falls
//! as one: it's their end when it's gone, off the bottom of the world
//! where props are, or on the ground as the others.
//!
//! Marbles: a hall (a flat world, walled and roofed) with a slope along
//! the foot of every wall and tubes out of the walls all round; great
//! steel balls are shot out of the tubes, some at the player, and roll
//! and bounce about the hall, back off the slopes. One that runs into
//! the player hurts by how big it is and how fast it came ([`ROLLED`]).
//! They're gone after a while, or stay (the settings say; no more than
//! so many at once: then the oldest goes). It's won by living to the
//! time limit, or goes on until the player's killed. For whoever's out
//! of the hall a great ball comes, through everything, faster and faster
//! ([`DOOM`]): its touch kills.
//!
//! Demolition: a building of pieces ([`crate::demolition`]: a few to pick
//! from) stands on open ground, and the player has so many demolition
//! charges ([`crate::charges`]) to bring it down with. It's over when the
//! last has gone off and what it did has been done ([`SETTLED`]), or
//! there's nothing left standing, or they say so (the key that reloads).
//! What counts is how much of it's gone, then how few charges that took,
//! then how little time; it's won with [`DOWN`] per cent of it down.
//! Whoever's killed has lost, whatever's come down: the blasts hurt the
//! one who set them off too. It's the one minigame in which the world
//! breaks ([`crate::destruction`]).

use bevy::prelude::*;

use crate::input::{Action, Keys};
use crate::charges::Charges;
use crate::collision::CollisionWorld;
use std::path::PathBuf;

use crate::combat::{Ammo, Arsenal, Combat, Weapon, WeaponSet};
use crate::demolition::{self, Design};
use crate::destruction::Wounds;
use crate::edit::{self, Edits};
use crate::enemies::{self, Brain, Creature, CreatureAssets, CreatureRng, CreatureSet, EnemySettings, Side, Species, Who};
use crate::effects::{Burst, Effects};
use crate::explosives::{self, ShellAssets, ShellKind};
use crate::javelin::{self, Throw};
use crate::maze::Rng;
use crate::models::JavelinLook;
use crate::modes::{Match, Mode, ModeSettings};
use crate::player::{HALF, MoveMode, Player, PlayerSet, RADIUS};
use crate::procedural::additions::{Addition, Plan};
use crate::procedural::{self, Biome, FlatSettings, Kind, Mat, PlanetoidSettings, Shell, Surface, TerrainSettings, TerrainStyle};
use crate::physics::{PhysicsSettings, Shape, Stuff};
use crate::props::{PhysicsSet, Prop, PropAssets, Props};
use crate::sfx::{Sfx, Sound};
use crate::sky::Sky;
use crate::{Category, CurrentWorld, GameState, Level, MazeSettings, PlayerSettings};

/// Chopsticks: how deep the box is inside (m), how thick its walls, and
/// how far its floor stands over the ground where it's put.
pub const DEPTH: f32 = 2.0 * RADIUS + 0.35;
const WALL: f32 = 0.25;
const LIFT: f32 = 0.6;
/// The walkers stand this far apart round the box (m), no further round
/// from straight ahead of it than this (radians): the rest in rows behind.
const APART: f32 = 2.4;
const ROUND: f32 = 0.9;
/// The first of them throws this long after it begins (s), the others
/// one by one over this long after that (about what one takes between
/// throws).
const READY: f32 = 2.0;
const EVERY: f32 = 2.2;
/// How high the fence along the box's open front is (m), and how far out
/// of the box (m) is out of it.
const FENCE: f32 = 0.9;
const SPARE: f32 = 0.3;
/// What comes at whoever's out of the box: from this far off (m); javelins
/// at this speed (m/s), this many a second at first, as many more for each
/// second they've been out, and no more than so many; rockets likewise;
/// how far wide of them a javelin may be aimed (m); and how much each
/// hurts.
const FROM: f32 = 28.0;
const JAVELINS: (f32, f32, f32, f32) = (45.0, 3.0, 2.5, 40.0);
const ROCKETS: (f32, f32, f32) = (0.5, 0.5, 6.0);
const WIDE: f32 = 1.0;
const HARM: (f32, f32) = (30.0, 40.0);
/// How long after a game's won or lost all stops, with how it came out
/// shown (s): whoever was killed has fallen a little by then, away from
/// what did it, not still standing as they were.
pub const PAUSE: f32 = 0.1;
/// Demolition's over this long after the last bite's been taken (s: what
/// was cut loose has come down by then), with nothing left to throw or
/// nothing left standing; and it's won with so much of the building brought
/// down (per cent).
const SETTLED: f32 = 3.2;
pub const DOWN: u32 = 80;
/// Rocket golf: how far apart the planetoids are (m: as far as the World
/// page's slider goes), how hard a blast throws (m/s: likewise), and how
/// long the opening looks at the goal, then takes to fly to the player's
/// view (s).
pub const GAP: f32 = 40.0;
pub const BLAST: f32 = 40.0;
const SHOWN: f32 = 2.6;
const FLIGHT: f32 = 1.8;
/// Raining crates: how far over the ground they appear (m), how fast one
/// has to be falling to hurt (m/s), and how much it hurts for each m/s of
/// that and each metre of its size.
const ABOVE: f32 = 55.0;
const FALLING: f32 = 3.0;
pub const BLOW: f32 = 4.0;
/// How far past the ground's edge their middles may come down (m: no
/// corner of it is safe).
pub const PAST: f32 = 0.5;
/// Marbles: a ball has to be coming at whoever it touches this fast to
/// hurt (m/s), and hurts so much for each m/s of that and each metre it's
/// across; it doesn't hurt the same one again for this long (s); how
/// much wider than a ball its tube is; how far to either side of straight
/// out of its tube one may be shot (the cosine of it); and how far off
/// its mark, shot at someone (m, for each 10 m off they are).
const ROLLING: f32 = 2.5;
pub const ROLLED: f32 = 5.0;
const AGAIN: f32 = 0.6;
const BORE: f32 = 1.12;
const SWEEP: f32 = 0.35;
const STRAY: f32 = 0.6;
/// Out of bounds. Rocket golf: how far whoever flies gets (m, in all:
/// each life's) before they're blown up.
pub const FLOWN: f32 = 5.0;
/// Raining crates: how long whoever's flown off the ground has, in all
/// (s), before they're a crate; and how far behind it and over it they
/// watch it from (m).
pub const CRATED: f32 = 3.0;
const WATCHED: (f32, f32) = (6.0, 1.5);
/// Marbles: the ball that comes for whoever's out of the hall: how big
/// across (m), from how far off (m), how fast at first (m/s) and how much
/// faster for each second they've been out, in all (m/s); and how long it
/// takes to come to its size, or to go once they're back in (s).
pub const DOOM: (f32, f32, f32, f32) = (9.0, 45.0, 5.0, 3.0);
const SWELL: f32 = 0.8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chopsticks {
    /// The box, inside: how wide and how high (m).
    pub width: f32,
    pub height: f32,
    /// Won by lasting `time` seconds; not `timed`, it goes on until the
    /// player's killed.
    pub timed: bool,
    pub time: f32,
    /// How many walkers throw, and from how far off (m).
    pub walkers: u32,
    pub distance: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crates {
    pub timed: bool,
    pub time: f32,
    /// How big the ground is each way, and a crate (m).
    pub platform: f32,
    pub size: f32,
    /// How many fall each second over every 10 m × 10 m of ground.
    pub density: f32,
    /// They break as crates do: in pieces that lie about a while, in the
    /// way (not: gone at once, their pieces only seen).
    pub fragments: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marbles {
    pub timed: bool,
    pub time: f32,
    /// The hall: how big each way, and how high (m); and how high the
    /// slope along the foot of its walls is (m; 0: none).
    pub arena: f32,
    pub height: f32,
    pub ramp: f32,
    /// How many tubes there are along each wall.
    pub tubes: u32,
    /// The balls: how big across (m), how fast they're shot out (m/s),
    /// how many a second, and the share of them shot at the player (the
    /// rest straight out of their tubes, or nearly).
    pub size: f32,
    pub speed: f32,
    pub rate: f32,
    pub aimed: f32,
    /// A ball's gone `persist` seconds after it's shot out (not: it
    /// stays); and there are never more than `most` at once (the oldest
    /// goes).
    pub vanish: bool,
    pub persist: f32,
    pub most: u32,
    /// The slope along the walls' feet is there at all (`ramp` high).
    pub ramped: bool,
    /// How the balls bounce off what they meet (0: not at all; 1: as fast
    /// as they came).
    pub bounce: f32,
    /// Turrets under the ceiling, each turning to whoever's below and
    /// shooting balls of their own at them: how many, how many balls a
    /// second between them, how fast (m/s) and how big across (m).
    pub turrets: bool,
    pub turret_count: u32,
    pub turret_rate: f32,
    pub turret_speed: f32,
    pub turret_size: f32,
    /// The alley, not the hall: `arena` long, one wall at its far end
    /// with the tubes side by side along its foot (as wide as they come
    /// to), the balls rolled straight down it and off its near end, where
    /// there's nothing; no slope. `sided`: walls along its sides, and a
    /// ceiling (not: a drop either side, and the sky).
    pub lane: bool,
    pub sided: bool,
}

impl Marbles {
    /// The least and the most of each (as the menu's sliders have them).
    pub const ARENA: (f32, f32) = (12.0, 60.0);
    pub const HEIGHT: (f32, f32) = (5.0, 20.0);
    pub const RAMP: (f32, f32) = (0.0, 4.0);
    pub const TUBES: (u32, u32) = (1, 8);
    pub const SIZE: (f32, f32) = (0.6, 3.0);
    pub const SPEED: (f32, f32) = (4.0, 40.0);
    pub const RATE: (f32, f32) = (0.2, 6.0);
    pub const PERSIST: (f32, f32) = (2.0, 60.0);
    pub const MOST: (u32, u32) = (5, 120);
    pub const BOUNCE: (f32, f32) = (0.0, 0.95);
    pub const TURRETS: (u32, u32) = (1, 8);
    pub const TURRET_RATE: (f32, f32) = (0.1, 4.0);
    pub const TURRET_SIZE: (f32, f32) = (0.4, 2.0);

    /// How high the slope along the walls' feet is (m): none, if it's not
    /// to be there, or in the alley.
    pub fn slope(&self) -> f32 {
        if self.ramped && !self.lane { self.ramp } else { 0.0 }
    }

    /// There's a ceiling: over the hall always, over the alley if it has
    /// walls along its sides.
    pub fn roofed(&self) -> bool {
        !self.lane || self.sided
    }

    /// The turrets are there: asked for, and with a ceiling to hang from.
    pub fn armed(&self) -> bool {
        self.turrets && self.roofed()
    }

    /// How far it is from one tube's middle to the next, side by side (m).
    fn pitch(&self) -> f32 {
        self.size * BORE + 2.0 * FlatSettings::TUBE_WALL
    }

    /// As the menu's sliders would have it; and what has to fit, made to:
    /// the slope no higher than a quarter of the hall is wide, the hall
    /// high enough for the tubes over the slope (and for the turrets'
    /// balls over whoever's under them), no more tubes along a wall than
    /// there's room for; the alley no narrower than a floor can be.
    fn kept(self) -> Marbles {
        let within = |v: f32, (lo, hi): (f32, f32)| v.clamp(lo, hi);
        let (arena, size) = (within(self.arena, Self::ARENA), within(self.size, Self::SIZE));
        let ramp = within(self.ramp, Self::RAMP).min(arena * 0.25);
        let turret_size = within(self.turret_size, Self::TURRET_SIZE);
        let sized = Marbles { arena, size, ramp, turret_size, ..self };
        let tubes = self.tubes.clamp(Self::TUBES.0, Self::TUBES.1);
        let (tubes, least) = match self.lane {
            true => (tubes.max((5.0 / sized.pitch()).ceil() as u32), size * BORE + 0.8),
            false => (tubes.min((arena / (1.5 * size)) as u32).max(1), sized.slope() + 1.3 * size + 1.5),
        };
        let least = if sized.armed() { least.max(2.0 * turret_size + 3.2) } else { least };
        Marbles {
            time: self.time.clamp(5.0, 3600.0),
            height: within(self.height, Self::HEIGHT).max(least),
            tubes,
            speed: within(self.speed, Self::SPEED),
            rate: within(self.rate, Self::RATE),
            aimed: self.aimed.clamp(0.0, 1.0),
            persist: within(self.persist, Self::PERSIST),
            most: self.most.clamp(Self::MOST.0, Self::MOST.1),
            bounce: within(self.bounce, Self::BOUNCE),
            turret_count: self.turret_count.clamp(Self::TURRETS.0, Self::TURRETS.1),
            turret_rate: within(self.turret_rate, Self::TURRET_RATE),
            turret_speed: within(self.turret_speed, Self::SPEED),
            ..sized
        }
    }

    /// The hall it's played in; or the alley.
    fn hall(self) -> FlatSettings {
        let made = FlatSettings { surface: procedural::Surface::Concrete, walls: true, height: self.height, tubes: self.tubes, bore: self.size * BORE, ..FlatSettings::default() };
        match self.lane {
            true => FlatSettings { width: self.tubes as f32 * self.pitch(), length: self.arena, ceiling: self.sided, lined: true, open: [!self.sided, !self.sided, false, true], ..made },
            false => FlatSettings { width: self.arena, length: self.arena, ceiling: true, skirt: self.slope(), ..made },
        }
    }

    /// Where the turrets turn: under the ceiling, far enough for a ball of
    /// theirs to be clear of it; round the hall's middle, or along the
    /// alley's.
    pub fn pivots(&self) -> Vec<Vec3> {
        if !self.armed() {
            return Vec::new();
        }
        let (n, y) = (self.turret_count, self.height - 0.5 * self.turret_size - 0.45);
        (0..n)
            .map(|k| match self.lane {
                true => Vec3::new(0.0, y, ((k as f32 + 0.5) / n as f32 - 0.5) * self.arena * 0.8),
                false => {
                    let turn = 0.4 + std::f32::consts::TAU * k as f32 / n as f32;
                    Vec3::new(turn.cos(), 0.0, turn.sin()) * (0.28 * self.arena) + Vec3::Y * y
                }
            })
            .collect()
    }
}

/// Which way a turret at `from` shoots a ball going `speed` to land it at
/// `target`, falling by `gee` on its way (as far over it as it falls in
/// the time it takes to get there, as near as a few goes at that come);
/// never up into the ceiling it hangs from.
pub fn lob(from: Vec3, target: Vec3, speed: f32, gee: f32) -> Vec3 {
    let speed = speed.max(0.1);
    let across = (target - from).with_y(0.0).length();
    let (mut t, mut way) = (from.distance(target) / speed, Vec3::NEG_Y);
    for _ in 0..6 {
        way = (target + Vec3::Y * (0.5 * gee * t * t) - from).normalize_or(Vec3::NEG_Y);
        way = Vec3::new(way.x, way.y.min(0.0), way.z).normalize_or(Vec3::NEG_Y);
        let level = speed * way.with_y(0.0).length();
        if level < 0.05 * speed {
            break;
        }
        t = across / level;
    }
    way
}

/// A turret's part that turns (it looks along its own -z).
#[derive(Component)]
struct Turret(usize);

/// A ball in play: its prop, how big across (m), how long since it was
/// shot out (s), how it was going a frame ago, and how long until it may
/// hurt again (s).
struct Marble {
    prop: Entity,
    size: f32,
    age: f32,
    vel: Vec3,
    spent: f32,
}

/// Which way a ball's shot out of a tube pointing `inward` at `mouth`:
/// at `target` if that's given (where whoever it's for will be), as near
/// as a tube can turn it; else straight out. `stray` (each -1 to 1) puts
/// it a little off, either way.
pub fn shot(mouth: Vec3, inward: Vec3, target: Option<Vec3>, stray: Vec3) -> Vec3 {
    let Some(target) = target else { return (inward + stray * 0.12).normalize_or(inward) };
    let far = mouth.distance(target);
    let way = (target + stray * (STRAY * far / 10.0) - mouth).normalize_or(inward);
    // (No further round than the tube lets it: turned back towards
    // straight out, if it's more.)
    if way.dot(inward) >= SWEEP {
        return way;
    }
    let across = (way - inward * way.dot(inward)).normalize_or_zero();
    (inward * SWEEP + across * (1.0 - SWEEP * SWEEP).sqrt()).normalize_or(inward)
}

/// How near the middle of a ball at `at` is to the upright line from
/// `foot` to `head`, and which way that is from the ball.
fn nearest(at: Vec3, foot: Vec3, head: Vec3) -> (f32, Vec3) {
    let along = head - foot;
    let t = ((at - foot).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
    let to = foot + along * t - at;
    (to.length(), to.normalize_or(Vec3::Y))
}

/// The minigames' settings (part of [`ModeSettings`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub chopsticks: Chopsticks,
    pub crates: Crates,
    pub marbles: Marbles,
    /// What Demolition's is to bring down.
    pub demolition: Design,
    /// Rocket golf opens with a look at the goal.
    pub intro: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            chopsticks: Chopsticks { width: 5.0, height: 3.0, timed: true, time: 60.0, walkers: 4, distance: 18.0 },
            crates: Crates { timed: true, time: 60.0, platform: 10.0, size: 1.0, density: 2.0, fragments: false },
            marbles: Marbles { timed: true, time: 60.0, arena: 24.0, height: 8.0, ramp: 2.0, tubes: 3, size: 1.6, speed: 14.0, rate: 1.0, aimed: 0.5, vanish: true, persist: 12.0, most: 40, ramped: true, bounce: 0.3, turrets: false, turret_count: 2, turret_rate: 0.5, turret_speed: 16.0, turret_size: 1.0, lane: false, sided: true },
            demolition: Design::default(),
            intro: true,
        }
    }
}

impl Chopsticks {
    /// The least and the most of each (as the menu's sliders have them).
    pub const WIDTH: (f32, f32) = (1.5, 12.0);
    pub const HEIGHT: (f32, f32) = (2.0, 6.0);
    pub const WALKERS: (u32, u32) = (1, 40);
    pub const DISTANCE: (f32, f32) = (6.0, 40.0);

    /// As the menu's sliders would have it.
    fn kept(self) -> Chopsticks {
        Chopsticks {
            width: self.width.clamp(Self::WIDTH.0, Self::WIDTH.1),
            height: self.height.clamp(Self::HEIGHT.0, Self::HEIGHT.1),
            time: self.time.clamp(5.0, 3600.0),
            walkers: self.walkers.clamp(Self::WALKERS.0, Self::WALKERS.1),
            distance: self.distance.clamp(Self::DISTANCE.0, Self::DISTANCE.1),
            ..self
        }
    }
}

/// Chopsticks with no time limit, set up one of a few ways: each has a
/// board of its own ([`Board`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Standard,
    Hard,
    Grudge,
    Impossible,
}

impl Preset {
    pub const ALL: [Preset; 4] = [Preset::Standard, Preset::Hard, Preset::Grudge, Preset::Impossible];

    pub fn name(self) -> &'static str {
        match self {
            Preset::Standard => "Standard",
            Preset::Hard => "Hard",
            Preset::Grudge => "The Grudge",
            Preset::Impossible => "Impossible",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Preset::Standard => "The settings it starts with: four walkers, 18 m off, a box 5 m wide and 3 m high",
            Preset::Hard => "Eight walkers; a box as wide as they go and as low",
            Preset::Grudge => "One walker, as near as they stand, and a box as small as they go",
            Preset::Impossible => "As many walkers as there can be, as near as they stand; a box as big as they go",
        }
    }

    /// Chopsticks as it has it (with no time limit).
    pub fn settings(self) -> Chopsticks {
        type C = Chopsticks;
        let usual = Chopsticks { timed: false, ..Settings::default().chopsticks };
        match self {
            Preset::Standard => usual,
            Preset::Hard => Chopsticks { walkers: 8, height: C::HEIGHT.0, width: C::WIDTH.1, ..usual },
            Preset::Grudge => Chopsticks { walkers: 1, distance: C::DISTANCE.0, width: C::WIDTH.0, height: C::HEIGHT.0, ..usual },
            Preset::Impossible => Chopsticks { walkers: C::WALKERS.1, distance: C::DISTANCE.0, width: C::WIDTH.1, height: C::HEIGHT.1, ..usual },
        }
    }

    /// Which of them `c` is (none: it has a time limit, or isn't any of
    /// them).
    pub fn of(c: &Chopsticks) -> Option<Preset> {
        Preset::ALL.into_iter().find(|p| !c.timed && Chopsticks { time: c.time, ..p.settings() } == *c)
    }
}

impl Crates {
    fn kept(self) -> Crates {
        Crates {
            time: self.time.clamp(5.0, 3600.0),
            platform: self.platform.clamp(5.0, 20.0),
            size: self.size.clamp(0.3, 3.0),
            density: self.density.clamp(0.1, 8.0),
            ..self
        }
    }
}

/// The world a minigame is played in, whatever `s` asks for (with its
/// seed); none for anything else.
pub fn tailored(mode: &ModeSettings, s: &MazeSettings) -> Option<MazeSettings> {
    if !mode.mode.minigame() {
        return None;
    }
    let mut t = s.clone();
    t.category = Category::Procedural;
    let p = &mut t.procedural;
    p.vehicles = false;
    match mode.mode {
        Mode::Chopsticks => {
            let c = mode.mini.chopsticks.kept();
            p.kind = Kind::Terrain;
            // (As low as the World page's slider goes; no tree between
            // the walkers and the box.)
            p.terrain = TerrainSettings {
                style: TerrainStyle::Hills,
                biome: Biome::Desert,
                size: 224.0,
                height: 5.0,
                roughness: 0.4,
                feature: 120.0,
                water: 0.0,
                trees: 0.7,
                glade: c.distance + 0.5 * c.width + 8.0,
            };
        }
        Mode::Golf => {
            p.kind = Kind::Planetoids;
            p.planetoids = PlanetoidSettings { bridges: false, gap: GAP, shell: Shell::None, ..PlanetoidSettings::default() };
        }
        Mode::Crates => {
            let c = mode.mini.crates.kept();
            p.kind = Kind::Flat;
            p.flat = FlatSettings { width: c.platform, length: c.platform, walls: false, ceiling: false, ..FlatSettings::default() };
        }
        Mode::Marbles => {
            p.kind = Kind::Flat;
            p.flat = mode.mini.marbles.kept().hall();
        }
        Mode::Demolition => {
            p.kind = Kind::Flat;
            p.flat = FlatSettings { width: demolition::GROUND, length: demolition::GROUND, surface: Surface::Grass, walls: false, ceiling: false, ..FlatSettings::default() };
        }
        _ => {}
    }
    Some(t)
}

/// The box of Chopsticks: the middle of its floor, which way its open
/// front faces and which way is across it (level, both), and how wide and
/// high it is inside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cage {
    pub floor: Vec3,
    pub front: Vec3,
    pub across: Vec3,
    pub width: f32,
    pub height: f32,
}

impl Cage {
    /// The pieces it's built of: its floor (down into the ground), its
    /// back and sides, and its roof.
    fn pieces(&self) -> Vec<Plan> {
        let yaw = (-self.across.z).atan2(self.across.x);
        let (wide, deep) = (self.width + 2.0 * WALL, DEPTH + WALL);
        let piece = |kind: Addition, mat: Mat, size: Vec3, thick: f32, base: Vec3, yaw: f32| Plan { kind, mat, size, thick, base, yaw, tilt: Quat::IDENTITY };
        // (The floor and the roof reach from the back wall's outside to
        // the open front.)
        let slab = self.floor - self.front * (0.5 * WALL);
        let sunk = LIFT + 2.0;
        vec![
            piece(Addition::Floor, Mat::Stone, Vec3::new(wide, 0.0, deep), sunk, slab - Vec3::Y * sunk, yaw),
            piece(Addition::Wall, Mat::Planks, Vec3::new(wide, self.height, 0.0), WALL, self.floor - self.front * (0.5 * DEPTH + 0.5 * WALL), yaw),
            piece(Addition::Wall, Mat::Planks, Vec3::new(DEPTH, self.height, 0.0), WALL, self.floor + self.across * (0.5 * self.width + 0.5 * WALL), yaw + std::f32::consts::FRAC_PI_2),
            piece(Addition::Wall, Mat::Planks, Vec3::new(DEPTH, self.height, 0.0), WALL, self.floor - self.across * (0.5 * self.width + 0.5 * WALL), yaw + std::f32::consts::FRAC_PI_2),
            piece(Addition::Floor, Mat::Planks, Vec3::new(wide, 0.0, deep), WALL, slab + Vec3::Y * self.height, yaw),
        ]
    }

    /// The low fence along its open front (on the edge of its floor).
    fn fence(&self) -> Plan {
        let yaw = (-self.across.z).atan2(self.across.x);
        let base = self.floor + self.front * (0.5 * DEPTH - 0.06);
        Plan { kind: Addition::Fence, mat: Mat::Planks, size: Vec3::new(self.width, FENCE, 0.0), thick: 0.0, base, yaw, tilt: Quat::IDENTITY }
    }

    /// Whether `pos` (a body's middle) is in it, or as good as.
    pub fn holds(&self, pos: Vec3) -> bool {
        let by = pos - self.floor;
        by.dot(self.across).abs() < 0.5 * self.width + SPARE && by.dot(self.front).abs() < 0.5 * DEPTH + SPARE && by.y > -SPARE && by.y < self.height + SPARE
    }

    /// `pos` (a body's middle, going at `vel`) kept from going out of the
    /// open front: where it may be, and how it may go on.
    pub fn keep(&self, pos: Vec3, vel: Vec3) -> (Vec3, Vec3) {
        let (out, most) = ((pos - self.floor).dot(self.front), 0.5 * DEPTH - RADIUS);
        if out <= most {
            return (pos, vel);
        }
        (pos - self.front * (out - most), vel - self.front * vel.dot(self.front).max(0.0))
    }

    /// Where the walkers stand, `n` of them `far` from it: on arcs round
    /// its front, the first that far off, [`APART`] apart (level with its
    /// floor: the ground's found under them).
    pub fn posts(&self, n: u32, far: f32) -> Vec<Vec3> {
        let mut posts = Vec::new();
        let mut row = 0;
        while (posts.len() as u32) < n {
            let out = far + row as f32 * APART;
            let fit = ((2.0 * ROUND * out / APART).floor() as u32 + 1).max(1);
            let here = fit.min(n - posts.len() as u32);
            for k in 0..here {
                let angle = (k as f32 - 0.5 * (here - 1) as f32) * APART / out;
                posts.push(self.floor + (self.front * angle.cos() + self.across * angle.sin()) * out);
            }
            row += 1;
        }
        posts
    }
}

/// The box of the Chopsticks played in `w`, as `c` has it: at its start,
/// its front the way that faces.
pub fn cage(w: &procedural::World, c: &Chopsticks) -> Cage {
    let front = Vec3::new(w.facing.x, 0.0, w.facing.z).normalize_or(Vec3::NEG_Z);
    Cage { floor: w.nav.nodes[w.start as usize], front, across: front.cross(Vec3::Y), width: c.width, height: c.height }
}

/// A world just made for a minigame, made ready for it: the box built in
/// the middle of the desert, the start in it; the goal on another
/// planetoid; the start in the middle of the platform.
pub fn dress(mode: &ModeSettings, w: &mut procedural::World, seed: u64) {
    match mode.mode {
        Mode::Chopsticks => {
            let c = mode.mini.chopsticks.kept();
            let middle = (w.min + w.max) * 0.5;
            let Some(start) = w.nav.nearest(middle) else { return };
            // (The start's where someone in the box stands: on its floor.)
            w.nav.nodes[start as usize].y += LIFT;
            (w.start, w.facing) = (start, Vec3::NEG_Z);
            let cage = cage(w, &c);
            // (The fence is only seen: nothing's stopped by it.)
            let pieces = cage.pieces().into_iter().map(|p| (p, true)).chain([(cage.fence(), false)]);
            for (plan, solid) in pieces {
                let built = plan.build();
                for (mat, part) in built.meshes {
                    let buf = &mut w.meshes[mat as usize];
                    let from = buf.positions.len() as u32;
                    buf.positions.extend(part.positions);
                    buf.normals.extend(part.normals);
                    buf.uvs.extend(part.uvs);
                    buf.colors.extend(part.colors);
                    buf.indices.extend(part.indices.into_iter().map(|i| i + from));
                }
                if solid {
                    w.collision.extend(built.collision);
                }
            }
            w.max.y = w.max.y.max(cage.floor.y + cage.height + WALL);
            w.summary = format!("a box {:.0} m wide in the desert", c.width);
        }
        Mode::Golf => {
            // Somewhere that can't be walked to from the start: on another
            // planetoid (if there is one).
            let (dist, _) = w.nav.dijkstra(w.start);
            let far: Vec<u32> = (0..w.nav.nodes.len() as u32).filter(|k| !dist[*k as usize].is_finite()).collect();
            if far.is_empty() {
                return;
            }
            let mut rng = Rng::new(seed ^ 0x601F_601F);
            w.goal = far[rng.below(far.len())];
            let (from, to) = (w.nav.nodes[w.start as usize], w.nav.nodes[w.goal as usize]);
            w.route = from.distance(to);
            // (Looking towards it, across the ground the start's on.)
            let up = w.pull.up(from);
            w.facing = ((to - from) - up * (to - from).dot(up)).normalize_or(w.facing);
        }
        // (The alley's is where a flat world's always is: at its near
        // end, looking down it.)
        Mode::Crates | Mode::Marbles if !(mode.mode == Mode::Marbles && mode.mini.marbles.lane) => {
            if let Some(start) = w.nav.nearest(Vec3::ZERO) {
                w.start = start;
            }
        }
        // (The building's in the middle, put up once the game's begun: far
        // enough back from it to see all of it.)
        Mode::Demolition => {
            if let Some(start) = w.nav.nearest(Vec3::Z * demolition::OFF) {
                (w.start, w.facing) = (start, Vec3::NEG_Z);
            }
        }
        _ => {}
    }
}

/// How a minigame came out: won or lost, after how long (s), with how
/// many rockets fired (rocket golf) or charges thrown (demolition), how
/// much was brought down (demolition, per cent), and where that put it on
/// its board (0: the best yet; none: not on it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outcome {
    pub won: bool,
    pub time: f32,
    pub rockets: u32,
    pub down: u32,
    pub place: Option<usize>,
    /// Lost by falling off (raining crates).
    pub fell: bool,
    /// Lost out of bounds: to what comes for whoever leaves (or, at
    /// demolition, killed: nothing else kills there but the charges).
    pub cursed: bool,
}

/// A board of best results: one for each of Chopsticks' [`Preset`]s, one
/// for Chopsticks with no time limit set up any other way, one for raining
/// crates with no time limit, rocket golf's, one for marbles with no time
/// limit, and one for each [`Design`] demolition has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Board {
    Standard,
    Hard,
    Grudge,
    Impossible,
    Chopsticks,
    Crates,
    Golf,
    Marbles,
    Alley,
    Tower,
    Chimney,
    CarPark,
    Keep,
}

impl Board {
    pub const ALL: [Board; 13] = [
        Board::Standard,
        Board::Hard,
        Board::Grudge,
        Board::Impossible,
        Board::Chopsticks,
        Board::Crates,
        Board::Golf,
        Board::Marbles,
        Board::Alley,
        Board::Tower,
        Board::Chimney,
        Board::CarPark,
        Board::Keep,
    ];

    /// What it's called where they're saved.
    fn key(self) -> &'static str {
        match self {
            Board::Standard => "standard",
            Board::Hard => "hard",
            Board::Grudge => "grudge",
            Board::Impossible => "impossible",
            Board::Chopsticks => "chopsticks",
            Board::Crates => "crates",
            Board::Golf => "golf",
            Board::Marbles => "marbles",
            Board::Alley => "alley",
            Board::Tower => "tower",
            Board::Chimney => "chimney",
            Board::CarPark => "carpark",
            Board::Keep => "keep",
        }
    }

    /// Chopsticks' board for `c` (none: it has a time limit).
    pub fn chopsticks(c: &Chopsticks) -> Option<Board> {
        (!c.timed).then(|| match Preset::of(c) {
            Some(Preset::Standard) => Board::Standard,
            Some(Preset::Hard) => Board::Hard,
            Some(Preset::Grudge) => Board::Grudge,
            Some(Preset::Impossible) => Board::Impossible,
            None => Board::Chopsticks,
        })
    }

    /// Whether `a` goes above `b` on it: fewer rockets to the goal, or as
    /// many in less time; more brought down, or as much with fewer charges,
    /// or in less time; on the others, lasting longer.
    fn better(self, a: Entry, b: Entry) -> bool {
        match self {
            Board::Golf => a.rockets < b.rockets || (a.rockets == b.rockets && a.time < b.time),
            Board::Tower | Board::Chimney | Board::CarPark | Board::Keep => b.down.cmp(&a.down).then(a.rockets.cmp(&b.rockets)).then(a.time.total_cmp(&b.time)).is_lt(),
            _ => a.time > b.time,
        }
    }
}

/// A result on a board: how long it took, or was lasted (s); with how
/// many rockets (rocket golf) or charges (demolition); and how much was
/// brought down (demolition, per cent).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Entry {
    pub time: f32,
    pub rockets: u32,
    pub down: u32,
}

/// The boards, the best first on each, [`Records::KEPT`] at most: saved to
/// `file` as they change (none: kept while the game runs, no longer).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Records {
    boards: [Vec<Entry>; Board::ALL.len()],
    file: Option<PathBuf>,
}

impl Records {
    pub const KEPT: usize = 10;

    /// Where they're saved: with the user's own data, as the system has
    /// it (or wherever `MAZE_RECORDS` says). None: nowhere to be found.
    pub fn home() -> Option<PathBuf> {
        let var = |key: &str| std::env::var_os(key).filter(|v| !v.is_empty()).map(PathBuf::from);
        if let Some(file) = var("MAZE_RECORDS") {
            return Some(file);
        }
        // (In a browser, the name they're kept under in its store.)
        if cfg!(target_arch = "wasm32") {
            return Some(PathBuf::from("maze/leaderboards.txt"));
        }
        let data = if cfg!(windows) {
            var("APPDATA")
        } else if cfg!(target_os = "macos") {
            var("HOME").map(|h| h.join("Library").join("Application Support"))
        } else {
            var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local").join("share")))
        };
        data.map(|d| d.join("maze").join("leaderboards.txt"))
    }

    /// Those saved in `file` (none yet, if it's not there or can't be
    /// read), and saved there from now on.
    pub fn kept_in(file: PathBuf) -> Records {
        let boards = saved(&file).map(|text| Records::read(&text)).unwrap_or_default();
        Records { boards, file: Some(file) }
    }

    /// As saved: a line for each result, its board's name, its time, its
    /// rockets and, if anything was, how much was brought down, each
    /// board's in order.
    fn written(&self) -> String {
        let mut text = String::new();
        for board in Board::ALL {
            for e in self.board(board) {
                let down = if e.down > 0 { format!(" {}", e.down) } else { String::new() };
                text += &format!("{} {} {}{down}\n", board.key(), e.time, e.rockets);
            }
        }
        text
    }

    /// The boards `text` holds ([`Records::written`]): what can't be made
    /// out is left out, and each is put in order.
    fn read(text: &str) -> [Vec<Entry>; Board::ALL.len()] {
        let mut read = Records::default();
        for line in text.lines() {
            let mut words = line.split_whitespace();
            let (Some(key), Some(time), Some(rockets)) = (words.next(), words.next(), words.next()) else { continue };
            let (Some(board), Ok(time), Ok(rockets)) = (Board::ALL.into_iter().find(|b| b.key() == key), time.parse::<f32>(), rockets.parse::<u32>()) else { continue };
            let down = words.next().and_then(|w| w.parse::<u32>().ok()).unwrap_or(0).min(100);
            if time.is_finite() && time >= 0.0 {
                read.place(board, Entry { time, rockets, down });
            }
        }
        read.boards
    }

    /// Every board with as many results as it keeps, as long as they come
    /// (to see what room they take).
    #[cfg(test)]
    pub fn full() -> Records {
        let mut full = Records::default();
        for board in Board::ALL {
            full.boards[board as usize] = vec![Entry { time: 3599.9, rockets: 1234, down: 100 }; Records::KEPT];
        }
        full
    }

    /// `board`'s results, the best first.
    pub fn board(&self, board: Board) -> &[Entry] {
        &self.boards[board as usize]
    }

    pub fn best(&self, board: Board) -> Option<Entry> {
        self.board(board).first().copied()
    }

    /// `entry` put on `board` where it belongs (after any as good), if
    /// that's among those kept: where.
    fn place(&mut self, board: Board, entry: Entry) -> Option<usize> {
        let list = &mut self.boards[board as usize];
        let at = list.iter().position(|e| board.better(entry, *e)).unwrap_or(list.len());
        if at >= Records::KEPT {
            return None;
        }
        list.insert(at, entry);
        list.truncate(Records::KEPT);
        Some(at)
    }

    /// [`Records::place`], and the boards saved if that changed them.
    fn enter(&mut self, board: Board, entry: Entry) -> Option<usize> {
        let at = self.place(board, entry)?;
        if let Some(file) = &self.file
            && let Err(why) = save(file, &self.written())
        {
            warn!("the leaderboards can't be saved to {}: {why}", file.display());
        }
        Some(at)
    }
}

/// What's saved in `file`, if it's there and can be read.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn saved(file: &std::path::Path) -> Option<String> {
    std::fs::read_to_string(file).ok()
}

/// `text` saved in `file`, whole or not at all: written beside it, then put
/// in its place.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save(file: &std::path::Path, text: &str) -> std::io::Result<()> {
    let beside = file.with_extension("new");
    file.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&beside, text)).and_then(|_| std::fs::rename(&beside, file))
}

/// (In a browser: its store for the page, `file` the name there.)
#[cfg(target_arch = "wasm32")]
pub(crate) fn saved(file: &std::path::Path) -> Option<String> {
    crate::web::kept(&file.to_string_lossy())
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn save(file: &std::path::Path, text: &str) -> Result<(), String> {
    crate::web::keep(&file.to_string_lossy(), text)
}

/// The settings a minigame's played with are its own (as the game comes:
/// [`fair`]), the same for everyone: these are the player's, as they were,
/// put back with the next world.
#[derive(Clone, Debug, PartialEq)]
struct Loadout {
    player: PlayerSettings,
    physics: PhysicsSettings,
    enemies: EnemySettings,
}

impl Loadout {
    fn of(s: &PlayerSettings, physics: &PhysicsSettings, enemies: &EnemySettings) -> Loadout {
        Loadout { player: s.clone(), physics: *physics, enemies: enemies.clone() }
    }

    /// (How things look is as it is now: that was the player's to change
    /// meanwhile.)
    fn put_back(self, s: &mut PlayerSettings, physics: &mut PhysicsSettings, enemies: &mut EnemySettings) {
        let now = std::mem::replace(s, self.player);
        s.looks_from(&now);
        (*physics, *enemies) = (self.physics, self.enemies);
    }

    /// What of the settings makes a game what it is, as they are now: a
    /// game in which these change isn't the one it began as.
    fn rules(s: &PlayerSettings, physics: &PhysicsSettings, enemies: &EnemySettings) -> Loadout {
        Loadout { player: s.rules(), physics: *physics, enemies: enemies.clone() }
    }
}

/// The settings a minigame begins with: the game's own, as it comes, but
/// for how things look.
fn fair(s: &mut PlayerSettings, physics: &mut PhysicsSettings, enemies: &mut EnemySettings) {
    (*s, *physics, *enemies) = (s.fair(), PhysicsSettings::default(), EnemySettings::default());
}

/// What the player plays `mode` with: nothing in hand; or a rocket
/// launcher alone, never empty, its blasts as hard as they go and harmless
/// to them (as landings are: they come down from a long way up); or
/// demolition charges alone, and a world that breaks. And the time of day,
/// its own.
fn equip(mode: Mode, s: &mut PlayerSettings) {
    // (Every one begins at the time of day the game starts with, and the
    // time goes round from there, a day as long as it is then.)
    let usual = PlayerSettings::default();
    (s.time_of_day, s.day_cycle, s.day_length) = (usual.time_of_day, true, usual.day_length);
    match mode {
        Mode::Golf => {
            (s.carried, s.weapon) = (vec![Weapon::Rocket], Weapon::Rocket);
            (s.blast_push, s.self_damage, s.unlimited_ammo, s.fall_damage) = (BLAST, 0.0, true, 0.0);
        }
        Mode::Demolition => {
            (s.carried, s.weapon) = (vec![Weapon::Charges], Weapon::Charges);
            (s.destruction, s.break_ground, s.break_built, s.collapse) = (true, true, true, true);
        }
        _ => (s.carried, s.weapon) = (Vec::new(), Weapon::Empty),
    }
}

/// The minigame being played in the current world (none: `mode` is
/// [`Mode::Goal`]).
#[derive(Resource, Default)]
pub struct Play {
    pub mode: Mode,
    /// How long it's to be lasted (s; none: until the player's killed).
    pub limit: Option<f32>,
    pub over: Option<Outcome>,
    /// Over, and how long until all stops for it to be shown (s).
    ending: Option<f32>,
    /// Rocket golf's opening: how long it's been going (s).
    pub intro: Option<f32>,
    pub cage: Option<Cage>,
    /// The board its result goes on (none: it's played to a time limit).
    pub board: Option<Board>,
    /// How long the player's been out of bounds, in all (s: out of
    /// Chopsticks' box, off Raining crates' ground flying, out of
    /// Marbles' hall), and how many javelins and rockets Chopsticks owes
    /// them for it (part of one).
    pub out: f32,
    barrage: (f32, f32),
    /// Rocket golf: how far they've flown this life (m), and where they
    /// were, flying, a frame ago.
    pub flown: f32,
    last: Option<Vec3>,
    /// Raining crates: the crate the player's been turned into, and how
    /// long ago (s).
    crated: Option<(Entity, f32)>,
    /// Marbles: the ball after whoever's out of the hall: where it is,
    /// how it's turned (it rolls), and how much of its size it's come to.
    doom: Option<(Entity, Vec3, Quat, f32)>,
    chopsticks: Option<Chopsticks>,
    crates: Option<Crates>,
    marbles: Option<Marbles>,
    pub demolition: Option<Demolition>,
    /// The balls in play, the oldest first; and how many the turrets are
    /// owed (part of one).
    rolling: Vec<Marble>,
    lobbed: f32,
    /// What it began with of the settings that make it what it is, and
    /// the player's health as last seen.
    rules: Option<Box<Loadout>>,
    health: Option<f32>,
    /// The crates in the air, and how big each is; how many are owed
    /// (part of one); where they come from.
    falling: Vec<(Entity, f32)>,
    owed: f32,
    rng: Option<Rng>,
    /// Until the walkers are next reminded who they're after (s).
    remind: f32,
    loadout: Option<Loadout>,
}

/// A game of Demolition: what's to come down; how much of it there was
/// (m³: 0, before it's up), and how much of that's gone (0 to 1); how
/// many bites had been taken out of the world when that was last reckoned;
/// how long it's been with nothing going on (s), and whether it may be
/// called done now; and that it's done.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Demolition {
    pub design: Design,
    whole: f32,
    pub gone: f32,
    taken: u32,
    quiet: f32,
    pub idle: bool,
    done: bool,
}

impl Demolition {
    /// How much of it's been brought down, per cent.
    pub fn down(&self) -> u32 {
        (self.gone * 100.0 + 0.5) as u32
    }
}

impl Play {
    /// How long is left of `elapsed` seconds' play (none: there's no
    /// limit).
    pub fn left(&self, elapsed: f32) -> Option<f32> {
        self.limit.map(|limit| (limit - elapsed).max(0.0))
    }

    /// One line on how it stands (for the scripted screenshots' log).
    pub fn standing(&self, elapsed: f32, rockets: u32) -> String {
        let state = match self.over {
            Some(o) => format!("{} at {:.1} s{}", if o.won { "won" } else { "lost" }, o.time, o.place.map_or(String::new(), |p| format!(" (place {})", p + 1))),
            None if self.intro.is_some() => "opening".to_string(),
            None => match self.left(elapsed) {
                Some(left) => format!("{left:.1} s left"),
                None => format!("{elapsed:.1} s"),
            },
        };
        let out = if self.out > 0.0 { format!(", out {:.1} s", self.out) } else { String::new() };
        let out = if self.flown > 0.0 { format!("{out}, flown {:.1} m", self.flown) } else { out };
        let down = self.demolition.map_or(String::new(), |d| format!(", {} {}% down", d.design.name(), d.down()));
        format!("{:?}: {state}, {} falling, {rockets} rockets{out}{down}", self.mode, self.falling.len() + self.rolling.len())
    }
}

pub struct MinigamePlugin;

impl Plugin for MinigamePlugin {
    fn build(&self, app: &mut App) {
        // (The boards as they were left, but in a scripted run: that
        // keeps its own, unless it's told where.)
        let scripted = cfg!(test) || (std::env::var_os("MAZE_SCREENSHOT").is_some() && std::env::var_os("MAZE_RECORDS").is_none());
        let records = Records::home().filter(|_| !scripted).map_or_else(Records::default, Records::kept_in);
        // (A new world's game begins before the player's tallies are put
        // back to nothing for it, `combat::reset`, and with what it lends
        // already in hand then; it's looked at after: the last world's
        // deaths aren't this one's.)
        app.init_resource::<Play>()
            .insert_resource(records)
            .add_systems(Update, confine.in_set(PlayerSet).after(crate::player::movement).before(crate::player::update_camera))
            .add_systems(Update, restore.after(crate::global_keys).before(crate::regenerate))
            .add_systems(Update, begin.run_if(resource_exists_and_changed::<CurrentWorld>).after(crate::regenerate).before(WeaponSet))
            .add_systems(Update, demolish.run_if(|play: Res<Play>| play.demolition.is_some()).after(begin).after(edit::work).after(WeaponSet).before(run))
            .add_systems(Update, run.after(begin).after(WeaponSet).after(CreatureSet).after(PhysicsSet));
    }
}

/// A new world's asked for: the player's own settings back as they were
/// before it's made, if this one is a minigame's.
fn restore(game: Res<GameState>, mut play: ResMut<Play>, mut settings: ResMut<PlayerSettings>, mut physics: ResMut<PhysicsSettings>, mut cfg: ResMut<EnemySettings>) {
    if !game.regenerate || play.loadout.is_none() {
        return;
    }
    if let Some(loadout) = play.loadout.take() {
        loadout.put_back(&mut settings, &mut physics, &mut cfg);
    }
}

/// A new world: the player's own things back as they were, if the last
/// was a minigame's; and if this one is, what it's played with in their
/// place, and its game set going (the walkers at their posts).
#[allow(clippy::too_many_arguments)]
fn begin(
    mut commands: Commands,
    current: Res<CurrentWorld>,
    rules: Res<Match>,
    mode: Res<ModeSettings>,
    mut play: ResMut<Play>,
    mut settings: ResMut<PlayerSettings>,
    mut player: ResMut<Player>,
    (assets, mut rng, mut cfg, mut physics): (Res<CreatureAssets>, ResMut<CreatureRng>, ResMut<EnemySettings>, ResMut<PhysicsSettings>),
    (mut world, mut sky, mut game): (ResMut<CollisionWorld>, ResMut<Sky>, ResMut<GameState>),
    (looks, mut meshes): (Option<Res<PropAssets>>, ResMut<Assets<Mesh>>),
) {
    if let Some(loadout) = play.loadout.take() {
        loadout.put_back(&mut settings, &mut physics, &mut cfg);
    }
    (player.rooted, player.cutscene, player.hunted, player.crated, sky.alarm) = (false, None, false, false, 0.0);
    *play = Play { mode: rules.mode, ..default() };
    if !rules.mode.minigame() {
        play.mode = Mode::Goal;
        return;
    }
    // Everyone plays it with the same: the settings as the game comes, on
    // foot (and what's flown before it began isn't held against it).
    play.loadout = Some(Loadout::of(&settings, &physics, &cfg));
    fair(&mut settings, &mut physics, &mut cfg);
    equip(rules.mode, &mut settings);
    play.rules = Some(Box::new(Loadout::rules(&settings, &physics, &cfg)));
    player.mode = MoveMode::Walk;
    (game.used_noclip, game.used_fly) = (false, false);
    play.rng = Some(Rng::new(current.settings.seed ^ 0x03C4_A7E5));
    let Level::Procedural(w) = &current.level else { return };
    match rules.mode {
        Mode::Chopsticks => {
            let c = mode.mini.chopsticks.kept();
            let cage = cage(w, &c);
            (play.cage, play.chopsticks, play.limit, play.board) = (Some(cage), Some(c), c.timed.then_some(c.time), Board::chopsticks(&c));
            let posts = cage.posts(c.walkers, c.distance);
            let n = posts.len();
            for (k, post) in posts.into_iter().enumerate() {
                // (On the ground there.)
                let (top, bottom) = (post + Vec3::Y * 30.0, post - Vec3::Y * 30.0);
                let ground = world.raycast_static(top, bottom).map_or(post - Vec3::Y * LIFT, |(t, _)| top.lerp(bottom, t));
                let brain = Brain::new(Species::Walker, ground + Vec3::Y * (HALF + RADIUS), cfg.toughness, &mut rng.0).with_side(Side::Enemy).with_weapon(Weapon::Javelin);
                // (Not all at once: the first after a moment, the rest one
                // by one over the time it takes one to throw again.)
                let brain = brain.with_post(READY + EVERY * k as f32 / n as f32);
                let mut brain = brain;
                let to = cage.floor - ground;
                brain.body.yaw = (-to.x).atan2(-to.z);
                enemies::spawn(&mut commands, &assets, brain, &mut rng.0);
            }
        }
        Mode::Golf => {
            player.rooted = true;
            (play.intro, play.board) = (mode.mini.intro.then_some(0.0), Some(Board::Golf));
        }
        Mode::Crates => {
            let c = mode.mini.crates.kept();
            (play.crates, play.limit, play.board) = (Some(c), c.timed.then_some(c.time), (!c.timed).then_some(Board::Crates));
        }
        Mode::Marbles => {
            let c = mode.mini.marbles.kept();
            let board = if c.lane { Board::Alley } else { Board::Marbles };
            (play.marbles, play.limit, play.board) = (Some(c), c.timed.then_some(c.time), (!c.timed).then_some(board));
            // The turrets: a stem down from the ceiling, and on it what
            // turns, a ball with a barrel out of it.
            let Some(looks) = looks else { return };
            let (r, steel) = (0.5 * c.turret_size, looks.look(Stuff::Steel, false));
            let (housing, barrel) = (meshes.add(Sphere::new(1.3 * r + 0.1).mesh().ico(3).unwrap()), meshes.add(Cylinder::new(BORE * r + 0.09, 2.2 * r)));
            for (k, pivot) in c.pivots().into_iter().enumerate() {
                let stem = meshes.add(Cylinder::new(0.14 + 0.2 * r, c.height - pivot.y));
                commands.spawn((crate::MazeEntity, Mesh3d(stem), MeshMaterial3d(steel.clone()), Transform::from_translation(pivot.with_y(0.5 * (c.height + pivot.y)))));
                let turns = commands.spawn((crate::MazeEntity, Turret(k), Mesh3d(housing.clone()), MeshMaterial3d(steel.clone()), Transform::from_translation(pivot).looking_to(Vec3::NEG_Y, Vec3::Z))).id();
                let along = Transform::from_translation(Vec3::NEG_Z * (1.3 * r)).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
                commands.spawn((Mesh3d(barrel.clone()), MeshMaterial3d(steel.clone()), along, ChildOf(turns)));
            }
        }
        Mode::Demolition => {
            let design = mode.mini.demolition;
            (play.demolition, play.board) = (Some(Demolition { design, ..default() }), Some(design.board()));
        }
        _ => {}
    }
}

/// Demolition: the building put up and its charges handed over as the game
/// begins (once the last world's pieces have been forgotten, and what the
/// player carries is as a new world has it), and how much of it's gone
/// reckoned as bites are taken out of it; until it's done.
#[allow(clippy::too_many_arguments)]
fn demolish(
    mut commands: Commands,
    time: Res<Time>,
    keys: Keys,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    current: Option<Res<CurrentWorld>>,
    mut play: ResMut<Play>,
    mut arsenal: ResMut<Arsenal>,
    (charges, wounds): (Res<Charges>, Res<Wounds>),
    (mut world, mut edits, mut meshes): (ResMut<CollisionWorld>, ResMut<Edits>, ResMut<Assets<Mesh>>),
    assets: Option<Res<crate::MazeAssets>>,
) {
    let over = play.over.is_some();
    let Some(d) = play.demolition.as_mut().filter(|_| !over) else { return };
    if current.is_none_or(|c| c.is_changed()) {
        return;
    }
    let given = d.design.charges();
    if d.whole <= 0.0 {
        let Some(assets) = assets else { return };
        for plan in d.design.pieces(Vec3::ZERO) {
            edit::put_up(&mut edits, plan, &mut world, &assets, &mut commands, &mut meshes);
        }
        arsenal.ammo[Ammo::Charges as usize] = given;
        d.whole = demolition::standing(&world, Vec3::ZERO);
        return;
    }
    if !game.simulating() {
        return;
    }
    // (No more than were given, whatever's been put down and picked up.)
    let left = given.saturating_sub(charges.thrown);
    if arsenal.ammo[Ammo::Charges as usize] > left {
        arsenal.ammo[Ammo::Charges as usize] = left;
    }
    if d.taken != wounds.taken {
        (d.taken, d.quiet) = (wounds.taken, 0.0);
        d.gone = (1.0 - demolition::standing(&world, Vec3::ZERO) / d.whole).clamp(0.0, 1.0);
    }
    let busy = charges.out > 0 || wounds.waiting();
    d.quiet = if busy { 0.0 } else { d.quiet + time.delta_secs().min(0.05) };
    let spent = left == 0 && !settings.unlimited_ammo;
    d.idle = charges.thrown > 0 && !busy;
    let called = d.idle && game.aiming() && keys.just_pressed(Action::Reload);
    d.done = called || (spent || d.down() >= 100) && d.quiet > SETTLED;
}

/// Chopsticks: the player kept in the box, whose open front stops nothing
/// else (nor them, flying through walls). Not as a new world's made: the
/// box is still the last one's then, wherever that was.
fn confine(play: Res<Play>, mut player: ResMut<Player>, current: Option<Res<CurrentWorld>>) {
    if current.is_none_or(|c| c.is_changed()) || player.mode == MoveMode::Noclip {
        return;
    }
    let Some(cage) = play.cage.filter(|_| play.mode == Mode::Chopsticks) else { return };
    let (pos, vel) = cage.keep(player.pos, player.vel);
    if pos != player.pos {
        (player.pos, player.vel) = (pos, vel);
    }
}

/// Where rocket golf's opening has the view `t` seconds in: over the goal
/// looking down at it, going slowly round; then from there to `own` (the
/// player's own view), eased. None once it's over.
pub fn opening(t: f32, goal: Vec3, up: Vec3, own: (Vec3, Quat)) -> Option<(Vec3, Quat)> {
    if t >= SHOWN + FLIGHT {
        return None;
    }
    let side = up.any_orthonormal_vector();
    let round = Quat::from_axis_angle(up, 0.25 * t.min(SHOWN));
    let at = goal + up * 13.0 + round * side * 17.0;
    let shown = (at, Transform::from_translation(at).looking_at(goal, up).rotation);
    if t <= SHOWN {
        return Some(shown);
    }
    let s = (t - SHOWN) / FLIGHT;
    let s = s * s * (3.0 - 2.0 * s);
    Some((shown.0.lerp(own.0, s), shown.1.slerp(own.1, s)))
}

/// Whether a box at `at` turned `rot`, `half` its size each way, comes
/// within `near` of the upright line from `foot` to `head`.
fn touches(at: Vec3, rot: Quat, half: Vec3, foot: Vec3, head: Vec3, near: f32) -> bool {
    (0..=4).any(|k| {
        let p = rot.inverse() * (foot.lerp(head, k as f32 / 4.0) - at);
        (p - p.clamp(-half, half)).length() < near
    })
}

/// The minigame going on: its opening, its crates, its walkers, and how
/// it ends.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn run(
    mut commands: Commands,
    time: Res<Time>,
    (keys, enter): (Keys, Option<Res<ButtonInput<KeyCode>>>),
    mut game: ResMut<GameState>,
    current: Option<Res<CurrentWorld>>,
    (mut play, mut records): (ResMut<Play>, ResMut<Records>),
    (mut player, mut combat, mut settings): (ResMut<Player>, ResMut<Combat>, ResMut<PlayerSettings>),
    (mut props, assets, mut meshes): (ResMut<Props>, Option<Res<PropAssets>>, ResMut<Assets<Mesh>>),
    (physics, cfg, mut turrets): (Res<PhysicsSettings>, Res<EnemySettings>, Query<(&Turret, &mut Transform)>),
    (mut sfx, mut sky, mut effects): (ResMut<Sfx>, ResMut<Sky>, ResMut<Effects>),
    (mut world, look, shells, thrown): (ResMut<CollisionWorld>, Option<Res<JavelinLook>>, Option<Res<ShellAssets>>, Option<Res<Charges>>),
    mut creatures: Query<&mut Creature>,
    boxes: Query<&Prop>,
) {
    let Some(current) = current else { return };
    let play = &mut *play;
    if !play.mode.minigame() {
        return;
    }
    // It's the game it began as only with the settings it began with, and
    // no health that wasn't there.
    if play.over.is_none() {
        if !game.used_settings && play.rules.as_deref().is_some_and(|rules| *rules != Loadout::rules(&settings, &physics, &cfg)) {
            game.used_settings = true;
        }
        // (Back to life is the round's end, not health got back.)
        if !game.used_heal && combat.deaths == 0 && play.health.is_some_and(|was| combat.health > was + 0.01) {
            game.used_heal = true;
        }
        // (Nor with the simulation paused: whoever plays goes about all the
        // while, out from under what's stopped in the air.)
        if !game.used_pause && game.frozen && game.playing() {
            game.used_pause = true;
        }
        play.health = Some(combat.health);
    }
    // The opening (it goes on behind nothing: not with a menu up).
    if let Some(t) = play.intro {
        let skip = keys.just_pressed(Action::Jump) || keys.just_pressed(Action::Fire) || keys.tapped() || enter.is_some_and(|k| k.just_pressed(KeyCode::Enter));
        let t = if game.playing() { t + time.delta_secs() } else { t };
        let goal = current.goal_position();
        let (eye, _) = player.sight();
        let view = if skip && t > 0.2 { None } else { opening(t, goal, current.up(goal), (eye, player.own_look())) };
        (player.cutscene, play.intro) = (view, view.map(|_| t));
        // (Nothing's fired meanwhile.)
        let hand = if view.is_some() { Weapon::Empty } else { Weapon::Rocket };
        if settings.weapon != hand {
            settings.weapon = hand;
        }
        return;
    }
    let elapsed = game.elapsed;
    // Rocket golf's end: the goal reached (the game's own clock says so,
    // and stops there with its dialog up).
    if play.mode == Mode::Golf {
        // Flying (or flying through walls) isn't the game: the sky goes
        // red, and so far on they're blown up.
        if game.simulating() && game.won.is_none() {
            let flying = player.mode != MoveMode::Walk && !player.dead;
            sky.alarm = (sky.alarm + if flying { 2.0 } else { -1.0 } * time.delta_secs().min(0.05)).clamp(0.0, 1.0);
            player.hunted = flying;
            if let (true, Some(last)) = (flying, play.last) {
                play.flown += player.pos.distance(last);
            }
            play.last = flying.then_some(player.pos);
            if player.dead {
                play.flown = 0.0;
            }
            if play.flown > FLOWN {
                // (Where they come back isn't flown to.)
                (play.flown, play.last) = (0.0, None);
                effects.blast(player.pos, 5.0, false);
                sfx.cue(Sound::Explosion, Some(player.pos), 1.0, 1.0);
                combat.kill();
            }
        }
        if let (None, Some(time)) = (play.over, game.won) {
            let place = play.board.filter(|_| game.helped().is_none()).and_then(|b| records.enter(b, Entry { time, rockets: combat.rockets, down: 0 }));
            play.over = Some(Outcome { won: true, time, rockets: combat.rockets, down: 0, place, fell: false, cursed: false });
        }
        return;
    }
    if !game.simulating() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    if play.over.is_none() {
        // (Any death at all: a new world's count starts at nothing.)
        let died = combat.deaths > 0;
        let mut over = None;
        // (Fallen, not flown down there: that has its own end.)
        let fell = (play.mode == Mode::Crates || play.marbles.is_some_and(|c| c.lane)) && player.pos.y < -4.0 && player.mode == MoveMode::Walk;
        if let Some(d) = play.demolition.filter(|d| died || d.done) {
            // (Killed, it's nothing, however much came down.)
            let (down, rockets) = (d.down(), thrown.map_or(0, |c| c.thrown));
            let place = play.board.filter(|_| !died && game.helped().is_none()).and_then(|b| records.enter(b, Entry { time: elapsed, rockets, down }));
            over = Some(Outcome { won: !died && down >= DOWN, time: elapsed, rockets, down, place, fell: false, cursed: died });
        } else if died || fell {
            // (With no limit, however long it was is what counts; not
            // for whoever flew, or used the spawn menu.)
            let place = play.board.filter(|_| game.helped().is_none()).and_then(|b| records.enter(b, Entry { time: elapsed, ..default() }));
            over = Some(Outcome { won: false, time: elapsed, rockets: 0, down: 0, place, fell: fell && !died, cursed: player.hunted });
        } else if play.limit.is_some_and(|limit| elapsed >= limit) {
            over = Some(Outcome { won: true, time: elapsed, rockets: 0, down: 0, place: None, fell: false, cursed: false });
        }
        if let Some(outcome) = over {
            // (Its end's shown a moment on: [`PAUSE`].)
            (play.over, play.ending) = (Some(outcome), Some(PAUSE));
            // (Lost: the same tune, slow and low.)
            sfx.cue(Sound::Win, None, 1.0, if outcome.won { 1.0 } else { 0.6 });
            // The walkers stand down, and what's in the air is gone.
            for mut c in &mut creatures {
                if c.brain.posted {
                    c.brain.side = Side::None;
                    c.brain.calm();
                }
            }
            for (e, _) in play.falling.drain(..) {
                props.smash(e, Vec3::ZERO);
            }
            // (The balls roll on to a stop, where they are.)
            play.rolling.clear();
            (player.hunted, player.crated, player.cutscene, play.crated) = (false, false, None, None);
            return;
        }
    }
    if play.over.is_some() {
        // Over: all stops, with how it came out shown, a moment after.
        if let Some(left) = play.ending {
            let left = left - time.delta_secs();
            play.ending = (left > 0.0).then_some(left);
            if left <= 0.0 {
                (game.won, game.win_dialog) = (play.over.map(|o| o.time), true);
            }
        }
        return;
    }
    match play.mode {
        Mode::Chopsticks => {
            // (They never lose track of who's in the box.)
            play.remind -= dt;
            if play.remind <= 0.0 {
                play.remind = 1.0;
                for mut c in &mut creatures {
                    if c.brain.posted && !c.brain.hunting() {
                        c.brain.told(Who::Player);
                    }
                }
            }
            // Out of the box (through its walls, flying): the sky goes
            // red, and javelins and rockets come at them from all round,
            // the more the longer they've been out.
            let out = play.cage.is_some_and(|cage| !cage.holds(player.pos)) && !player.dead;
            sky.alarm = (sky.alarm + if out { 2.0 } else { -1.0 } * dt).clamp(0.0, 1.0);
            player.hunted = out;
            if !out {
                return;
            }
            play.out += dt;
            let rng = play.rng.get_or_insert_with(|| Rng::new(1));
            let unit = |rng: &mut Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
            // (From somewhere all round with nothing between it and them:
            // the other way, if the ground's in this one.)
            let from = |rng: &mut Rng, world: &mut CollisionWorld| {
                let (y, turn) = (2.0 * unit(rng) - 1.0, unit(rng) * std::f32::consts::TAU);
                let way = Vec3::new((1.0 - y * y).sqrt() * turn.cos(), y, (1.0 - y * y).sqrt() * turn.sin());
                [way, -way].into_iter().map(|w| player.pos + w * FROM).find(|at| world.raycast_static(player.pos, *at).is_none())
            };
            let owner = |damage: f32| javelin::Owner { by: Who::Creature(Entity::PLACEHOLDER), side: Side::Enemy, damage };
            play.barrage.0 += (JAVELINS.1 + JAVELINS.2 * play.out).min(JAVELINS.3) * dt;
            play.barrage.1 += (ROCKETS.0 + ROCKETS.1 * play.out).min(ROCKETS.2) * dt;
            while play.barrage.0 >= 1.0 {
                play.barrage.0 -= 1.0;
                let (Some(origin), Some(look)) = (from(rng, &mut world), &look) else { continue };
                // (At where they'll be, more or less.)
                let wide = Vec3::new(unit(rng) - 0.5, unit(rng) - 0.5, unit(rng) - 0.5) * (2.0 * WIDE);
                let at = player.pos + player.vel * (FROM / JAVELINS.0) + wide;
                let throw = Throw { origin, vel: (at - origin).normalize_or(Vec3::NEG_Y) * JAVELINS.0, gravity: 0.0 };
                javelin::launch(&mut commands, look, throw, owner(HARM.0));
            }
            while play.barrage.1 >= 1.0 {
                play.barrage.1 -= 1.0;
                let (Some(origin), Some(shells)) = (from(rng, &mut world), &shells) else { continue };
                let at = player.pos + player.vel * (FROM / explosives::ROCKET.0);
                explosives::launch(&mut commands, shells, ShellKind::Rocket, origin, (at - origin).normalize_or(Vec3::NEG_Y) * explosives::ROCKET.0, owner(HARM.1));
            }
        }
        Mode::Crates => {
            let (Some(c), Some(assets)) = (play.crates, assets) else { return };
            // Flown off the ground (past its edge, under it, or over where
            // the crates come from): the sky goes red, and after a while
            // of that they're a crate themself, falling as one, seen from
            // behind it.
            let off = player.pos.x.abs().max(player.pos.z.abs()) > 0.5 * c.platform + SPARE || player.pos.y < -0.5 || player.pos.y > ABOVE;
            let out = play.crated.is_some() || (off && player.mode != MoveMode::Walk && !player.dead);
            sky.alarm = (sky.alarm + if out { 2.0 } else { -1.0 } * dt).clamp(0.0, 1.0);
            player.hunted = out;
            if out && play.crated.is_none() {
                play.out += dt;
                if play.out >= CRATED {
                    let turned = Quat::from_rotation_y(player.heading);
                    let e = crate::props::launch(&mut commands, &assets, &mut meshes, &mut props, Shape::Box(Vec3::splat(c.size)), Stuff::Crate, (player.pos, turned), player.vel);
                    (play.crated, player.crated) = (Some((e, 0.0)), true);
                    effects.burst(Burst::Zap, player.pos, Vec3::Y);
                    sfx.cue(Sound::GravityFreeze, None, 1.0, 0.7);
                }
            }
            if let Some((e, age)) = play.crated {
                let pose = boxes.get(e).ok().and_then(|prop| props.physics.pose(prop.body).map(|(at, rot)| (at, rot, props.physics.velocity_at(prop.body, at))));
                let mut gone = pose.is_none() && age > 0.25;
                if let Some((at, rot, vel)) = pose {
                    // (Where it is, in nothing's way; no lower than where
                    // the world would put them back on it.)
                    (player.pos, player.vel, player.mode) = (at.with_y(at.y.max(current.fall_limit() + 1.0)), Vec3::ZERO, MoveMode::Noclip);
                    let look = player.own_look();
                    player.cutscene = Some((at + look * Vec3::Z * WATCHED.0 + Vec3::Y * WATCHED.1, look));
                    // (Down on the ground: gone, as any of them.)
                    let half = 0.5 * c.size;
                    let low = half * ((rot * Vec3::X).y.abs() + (rot * Vec3::Y).y.abs() + (rot * Vec3::Z).y.abs());
                    if at.x.abs().max(at.z.abs()) < 0.5 * (c.platform + c.size) && at.y - low < 0.04 && at.y > -half {
                        props.smash(e, vel * 0.2);
                        gone = true;
                    }
                }
                play.crated = Some((e, age + dt));
                // Gone (off the bottom of the world, with the props that
                // fall there): that's their end.
                if gone {
                    (play.crated, player.crated, player.cutscene) = (None, false, None);
                    combat.kill();
                }
            }
            let rng = play.rng.get_or_insert_with(|| Rng::new(1));
            let unit = |rng: &mut Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
            // More of them, over all of the ground.
            play.owed += c.density * c.platform * c.platform / 100.0 * dt;
            while play.owed >= 1.0 {
                play.owed -= 1.0;
                let reach = 0.5 * c.platform + PAST;
                let at = Vec3::new((2.0 * unit(rng) - 1.0) * reach, ABOVE + 6.0 * unit(rng), (2.0 * unit(rng) - 1.0) * reach);
                let turned = Quat::from_euler(EulerRot::YXZ, unit(rng) * std::f32::consts::TAU, (unit(rng) - 0.5) * 0.6, (unit(rng) - 0.5) * 0.6);
                let e = crate::props::spawn_crate(&mut commands, &assets, &mut meshes, &mut props, at, turned, c.size);
                play.falling.push((e, c.size));
            }
            // Those that have come down: on the ground, gone; on the
            // player, a blow (and gone).
            let (foot, head) = (player.pos - player.up() * (player.half() + RADIUS), player.pos + player.up() * (player.half() + RADIUS));
            let mut kept = Vec::with_capacity(play.falling.len());
            for (e, size) in std::mem::take(&mut play.falling) {
                // (Just made: not in the simulation yet.)
                let Ok(prop) = boxes.get(e) else {
                    kept.push((e, size));
                    continue;
                };
                let Some((at, rot)) = props.physics.pose(prop.body) else { continue };
                let vel = props.physics.velocity_at(prop.body, at);
                let half = Vec3::splat(0.5 * size);
                // (How far its lowest corner is under its middle.)
                let low = half.x * (rot * Vec3::X).y.abs() + half.y * (rot * Vec3::Y).y.abs() + half.z * (rot * Vec3::Z).y.abs();
                let speed = -vel.y;
                let hit = speed > FALLING && !player.dead && !player.crated && (touches(at, rot, half, foot, head, RADIUS + 0.06) || touches(at + vel * dt, rot, half, foot, head, RADIUS + 0.06));
                if hit {
                    combat.hurt(BLOW * speed * size);
                    player.vel += Vec3::new(vel.x, 0.0, vel.z) * 0.3;
                }
                // (Down: on the ground, or with pieces lying about, come
                // to rest on those. Past the edge, it falls on.)
                let over = at.x.abs().max(at.z.abs()) < 0.5 * (c.platform + size);
                let down = (over && at.y - low < 0.04) || (c.fragments && at.y < ABOVE - 5.0 && speed.abs() < 1.0);
                if down && c.fragments {
                    props.shatter(e, vel * 0.2);
                } else if hit || down || at.y < -1.0 {
                    props.smash(e, vel * 0.2);
                } else {
                    kept.push((e, size));
                }
            }
            play.falling = kept;
        }
        Mode::Marbles => {
            let (Some(c), Some(assets)) = (play.marbles, assets) else { return };
            let rng = play.rng.get_or_insert_with(|| Rng::new(1));
            let unit = |rng: &mut Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
            // Out of the hall (through its walls, flying; off the open
            // alley, flying: whoever walks off that falls): the sky goes
            // red, and a great ball comes for them through everything,
            // the faster the longer they've been out. Its touch kills.
            // Back in, it goes.
            let flat = &current.settings.procedural.flat;
            let p = player.pos;
            let outside = p.x.abs() > 0.5 * flat.width + SPARE || p.z.abs() > 0.5 * flat.length + SPARE || p.y < -0.5 || p.y > flat.height + SPARE;
            let out = outside && (player.mode != MoveMode::Walk || flat.enclosed()) && !player.dead;
            sky.alarm = (sky.alarm + if out { 2.0 } else { -1.0 } * dt).clamp(0.0, 1.0);
            player.hunted = out;
            if out {
                play.out += dt;
            }
            if out && play.doom.is_none() {
                // (From somewhere round them, a little over them.)
                let turn = unit(rng) * std::f32::consts::TAU;
                let from = p + Vec3::new(turn.cos(), 0.15 + 0.4 * unit(rng), turn.sin()).normalize() * DOOM.1;
                let ball = meshes.add(Sphere::new(0.5 * DOOM.0).mesh().ico(4).unwrap());
                let e = commands.spawn((crate::MazeEntity, Mesh3d(ball), MeshMaterial3d(assets.look(Stuff::Steel, false)), Transform::from_translation(from).with_scale(Vec3::splat(0.001)))).id();
                play.doom = Some((e, from, Quat::IDENTITY, 0.0));
                sfx.cue(Sound::GravityPunt, None, 1.0, 0.35);
            }
            if let Some((e, at, turned, size)) = play.doom {
                let size = (size + if out { dt } else { -dt } / SWELL).clamp(0.0, 1.0);
                let (to, far) = ((p - at).normalize_or_zero(), p.distance(at));
                let step = if out { ((DOOM.2 + DOOM.3 * play.out) * dt).min(far) } else { 0.0 };
                // (Rolling the way it goes.)
                let turned = (Quat::from_axis_angle(Vec3::Y.cross(to).normalize_or(Vec3::X), step / (0.5 * DOOM.0)) * turned).normalize();
                let at = at + to * step;
                let (foot, head) = (p - player.up() * player.half(), p + player.up() * player.half());
                if out && nearest(at, foot, head).0 < 0.5 * DOOM.0 * size + RADIUS {
                    combat.kill();
                    sfx.cue(Sound::HammerHit, None, 1.0, 0.6);
                }
                if size <= 0.0 {
                    commands.entity(e).try_despawn();
                    play.doom = None;
                } else {
                    commands.entity(e).try_insert(Transform { translation: at, rotation: turned, scale: Vec3::splat(size.max(0.001)) });
                    play.doom = Some((e, at, turned, size));
                }
            }
            let radius = 0.5 * c.size;
            let mut shoot = |play_rolling: &mut Vec<Marble>, size: f32, from: Vec3, vel: Vec3, rng: &mut Rng| {
                let turned = Quat::from_euler(EulerRot::YXZ, unit(rng) * std::f32::consts::TAU, unit(rng) * std::f32::consts::TAU, 0.0);
                let prop = crate::props::launch(&mut commands, &assets, &mut meshes, &mut props, Shape::Ball(0.5 * size), Stuff::Steel, (from, turned), vel);
                props.set_bounce(prop, c.bounce);
                play_rolling.push(Marble { prop, size, age: 0.0, vel, spent: 0.0 });
                sfx.cue(Sound::GravityPunt, Some(from), 0.8, (1.1 - 0.15 * size).clamp(0.6, 1.0) + 0.1 * unit(rng));
            };
            // More of them, out of whichever tube: at where the player
            // will be when it gets there, or straight out (down the
            // alley, always: rolled along its floor).
            let (mouths, reach) = match &current.level {
                Level::Procedural(_) => (current.settings.procedural.flat.mouths(), current.settings.procedural.flat.reach()),
                _ => (Vec::new(), 0.0),
            };
            play.owed += c.rate * dt;
            while play.owed >= 1.0 && !mouths.is_empty() {
                play.owed -= 1.0;
                let (mouth, inward) = mouths[rng.below(mouths.len())];
                // (From inside its tube, against the wall behind it: all
                // of it this side of the wall, however big it is.)
                let from = mouth - inward * (reach - radius - 0.05);
                let vel = if c.lane {
                    inward * c.speed
                } else {
                    let stray = Vec3::new(unit(rng), unit(rng), unit(rng)) * 2.0 - Vec3::ONE;
                    let target = (unit(rng) < c.aimed && !player.dead).then(|| player.pos + player.vel * (mouth.distance(player.pos) / c.speed));
                    shot(mouth, inward, target, stray) * c.speed
                };
                let from = if c.lane { from.with_y(radius + 0.02) } else { from };
                shoot(&mut play.rolling, c.size, from, vel, rng);
                effects.burst(Burst::Dust, mouth, inward);
            }
            // The turrets: each turned to where a ball of its would have
            // to go to land on the player; one of them shoots.
            let pivots = c.pivots();
            let aim = |pivot: Vec3| {
                let target = player.pos + player.vel * (pivot.distance(player.pos) / c.turret_speed);
                lob(pivot, target, c.turret_speed, crate::player::gee())
            };
            for (turret, mut tf) in &mut turrets {
                let Some(pivot) = pivots.get(turret.0) else { continue };
                let way = aim(*pivot);
                let to = Transform::IDENTITY.looking_to(way, if way.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y }).rotation;
                tf.rotation = tf.rotation.slerp(to, 1.0 - (-10.0 * dt).exp());
            }
            if !pivots.is_empty() && !player.dead {
                play.lobbed += c.turret_rate * dt;
            }
            while play.lobbed >= 1.0 && !pivots.is_empty() {
                play.lobbed -= 1.0;
                let pivot = pivots[rng.below(pivots.len())];
                let way = aim(pivot);
                shoot(&mut play.rolling, c.turret_size, pivot + way * (0.3 * c.turret_size), way * c.turret_speed, rng);
            }
            // Those in play: one that runs into the player hurts (and
            // knocks them on); one that's had its time goes, as does the
            // oldest of more than there may be.
            let (foot, head) = (player.pos - player.up() * player.half(), player.pos + player.up() * player.half());
            let over = play.rolling.len().saturating_sub(c.most as usize);
            let mut kept = Vec::with_capacity(play.rolling.len());
            for (k, mut m) in std::mem::take(&mut play.rolling).into_iter().enumerate() {
                // (Just made: not in the simulation yet.)
                let Ok(prop) = boxes.get(m.prop) else {
                    kept.push(m);
                    continue;
                };
                let Some((at, _)) = props.physics.pose(prop.body) else { continue };
                let vel = props.physics.velocity_at(prop.body, at);
                (m.age, m.spent) = (m.age + dt, m.spent - dt);
                // (Off the end of the alley, and well down: gone.)
                if at.y < -12.0 {
                    commands.entity(m.prop).despawn();
                    continue;
                }
                let radius = 0.5 * m.size;
                if k < over || (c.vanish && m.age >= c.persist) {
                    commands.entity(m.prop).despawn();
                    effects.burst(Burst::Sparks, at, Vec3::Y);
                    continue;
                }
                // (As it was going before it met them, if it has: the
                // simulation's turned it back by now.)
                let (gap, to) = nearest(at, foot, head);
                let closing = (vel - player.vel).dot(to).max((m.vel - player.vel).dot(to));
                if m.spent <= 0.0 && !player.dead && gap < radius + RADIUS + 0.12 && closing > ROLLING {
                    combat.hurt(ROLLED * closing * m.size);
                    // (Thrown on ahead of it, clear of it.)
                    let up = player.up();
                    player.vel += to * closing + up * 2.0;
                    m.spent = AGAIN;
                }
                m.vel = vel;
                kept.push(m);
            }
            play.rolling = kept;
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_keeps_a_body_in_at_its_open_front_only() {
        let cage = Cage { floor: Vec3::new(10.0, 2.0, -4.0), front: Vec3::NEG_Z, across: Vec3::NEG_Z.cross(Vec3::Y), width: 5.0, height: 3.0 };
        let most = 0.5 * DEPTH - RADIUS;
        // Inside, going any way: left be.
        let inside = cage.floor + Vec3::new(1.5, 0.85, 0.0);
        assert_eq!(cage.keep(inside, Vec3::new(3.0, 2.0, -1.0)), (inside, Vec3::new(3.0, 2.0, -1.0)));
        // Stepping out of the front: back to it, going on across and up as it was.
        let (pos, vel) = cage.keep(inside + Vec3::NEG_Z * 0.5, Vec3::new(3.0, 2.0, -4.0));
        assert!((pos - (inside + Vec3::NEG_Z * most)).length() < 1e-5 && vel == Vec3::new(3.0, 2.0, 0.0), "{pos} {vel}");
        // (And coming back in isn't stopped.)
        let (_, vel) = cage.keep(inside + Vec3::NEG_Z * 0.5, Vec3::new(0.0, 0.0, 2.0));
        assert_eq!(vel, Vec3::new(0.0, 0.0, 2.0));
        // It's too thin to walk about in: less than a step each way.
        assert!(most < 0.2);
    }

    #[test]
    fn a_minigame_keeps_its_own_time_of_day_and_gives_the_players_back() {
        let usual = PlayerSettings::default();
        let own = PlayerSettings { time_of_day: 2.5, day_cycle: false, day_length: 90.0, ..default() };
        for mode in Mode::MINIGAMES {
            let mut s = own.clone();
            let (mut physics, mut cfg) = (PhysicsSettings::default(), EnemySettings::default());
            let lent = Loadout::of(&s, &physics, &cfg);
            equip(mode, &mut s);
            // It begins at the time the game starts with, going round.
            assert!(s.time_of_day == usual.time_of_day && s.day_cycle && s.day_length == usual.day_length, "{mode:?}");
            // (It's gone on a while, and been changed.)
            (s.time_of_day, s.day_cycle) = (17.0, false);
            lent.put_back(&mut s, &mut physics, &mut cfg);
            assert!(s.time_of_day == 2.5 && !s.day_cycle && s.day_length == 90.0 && s.carried == own.carried && s.weapon == own.weapon, "{mode:?}");
        }
    }

    #[test]
    fn the_last_worlds_box_keeps_no_one_in_as_a_new_world_is_made() {
        let s = MazeSettings { size_2d: [4, 4], ..default() };
        let maze = crate::maze::Maze::generate(crate::geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
        let current = CurrentWorld { level: Level::Maze { maze, build: s.build_params(), polygons: (0, 0) }, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 };
        // A round of Chopsticks was played far from where the next world starts: its box is still the one known.
        let cage = Cage { floor: Vec3::new(112.0, 5.0, 112.0), front: Vec3::NEG_Z, across: Vec3::NEG_Z.cross(Vec3::Y), width: 5.0, height: 3.0 };
        let mut w = World::new();
        w.insert_resource(Play { mode: Mode::Chopsticks, cage: Some(cage), ..default() });
        w.insert_resource(Player::default());
        w.insert_resource(current);
        let start = Vec3::new(0.0, 1.0, 0.0);
        // (One system run again and again, as in the game: it knows what's changed since it last ran.)
        let confine = w.register_system(confine);
        let kept = |w: &mut World, mode: MoveMode| {
            (w.resource_mut::<Player>().pos, w.resource_mut::<Player>().mode) = (start, mode);
            w.run_system(confine).unwrap();
            w.resource::<Player>().pos
        };
        // The new world just made, the player put at its start: left there.
        assert_eq!(kept(&mut w, MoveMode::Walk), start);
        // (Were it the box's own world still, they'd be brought back to its front; but not flying through walls.)
        assert!((kept(&mut w, MoveMode::Walk).z - (112.0 - (0.5 * DEPTH - RADIUS))).abs() < 1e-4);
        assert_eq!(kept(&mut w, MoveMode::Noclip), start);
    }

    #[test]
    fn the_walkers_stand_as_far_off_as_asked_in_front_of_the_box_and_apart() {
        let cage = Cage { floor: Vec3::ZERO, front: Vec3::NEG_Z, across: Vec3::NEG_Z.cross(Vec3::Y), width: 5.0, height: 3.0 };
        for (n, far) in [(1, 8.0), (4, 18.0), (9, 6.0), (40, 12.0), (40, 40.0)] {
            let posts = cage.posts(n, far);
            assert_eq!(posts.len(), n as usize);
            for (k, p) in posts.iter().enumerate() {
                let out = p.length();
                assert!(out > far - 1e-3 && p.dot(cage.front) > 0.5 * out, "{n} at {far}: one at {p}");
                assert!(posts[..k].iter().all(|q| q.distance(*p) > 0.9 * APART.min(far)), "{n} at {far}: two together at {p}");
            }
            // (The first row's as far off as asked, all of it.)
            assert!((posts[0].length() - far).abs() < 1e-3);
        }
    }

    #[test]
    fn each_minigame_gets_its_own_world_whatever_is_asked_for() {
        let asked = MazeSettings::default();
        let mut mode = ModeSettings::default();
        assert!(tailored(&mode, &asked).is_none());
        for (game, kind) in [(Mode::Chopsticks, Kind::Terrain), (Mode::Golf, Kind::Planetoids), (Mode::Crates, Kind::Flat), (Mode::Marbles, Kind::Flat)] {
            mode.mode = game;
            let t = tailored(&mode, &asked).expect("a world of its own");
            assert!(t.category == Category::Procedural && t.procedural.kind == kind && !t.procedural.vehicles && t.seed == asked.seed);
            let mut w = procedural::generate(&t.procedural, 7).expect("its world");
            let (corners, solid) = (w.meshes.iter().map(|m| m.positions.len()).sum::<usize>(), w.collision.len());
            dress(&mode, &mut w, 7);
            let (start, goal) = (w.nav.nodes[w.start as usize], w.nav.nodes[w.goal as usize]);
            match game {
                Mode::Chopsticks => {
                    // A desert as low as they go, with cacti, none of them between the box and the walkers.
                    let c = mode.mini.chopsticks;
                    assert!(t.procedural.terrain.biome == Biome::Desert && t.procedural.terrain.height == 5.0 && w.trees.len() > 20);
                    assert!(w.trees.iter().all(|tree| tree.base.distance(start) > c.distance + 5.0));
                    // The box: built (drawn and solid), a floor under the start and a roof over it, open in front.
                    assert!(w.meshes.iter().map(|m| m.positions.len()).sum::<usize>() > corners && w.collision.len() > solid);
                    let cage = cage(&w, &c);
                    let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
                    let chest = start + Vec3::Y * 0.9;
                    let hit = |world: &mut CollisionWorld, way: Vec3, far: f32| world.raycast_static(chest, chest + way * far).map(|(t, _)| t * far);
                    assert!(hit(&mut world, Vec3::NEG_Y, 3.0).is_some_and(|d| (d - 0.9).abs() < 0.01));
                    assert!(hit(&mut world, Vec3::Y, 9.0).is_some_and(|d| (d - (c.height - 0.9)).abs() < 0.01));
                    assert!(hit(&mut world, -cage.front, 3.0).is_some_and(|d| (d - 0.5 * DEPTH).abs() < 0.01));
                    for side in [cage.across, -cage.across] {
                        assert!(hit(&mut world, side, 9.0).is_some_and(|d| (d - 0.5 * c.width).abs() < 0.01));
                    }
                    assert!(hit(&mut world, cage.front, c.distance).is_none(), "something in front of the box");
                    // (Not even its fence, which is there: low, along the front, and only seen.)
                    let knee = start + Vec3::Y * 0.4;
                    assert!(world.raycast_static(knee, knee + cage.front * 3.0).is_none());
                    let fence = cage.fence().build();
                    assert!(!fence.meshes.is_empty() && cage.fence().half().x == 0.5 * c.width && w.collision.len() == solid + cage.pieces().iter().map(|p| p.build().collision.len()).sum::<usize>());
                }
                Mode::Golf => {
                    // No beams, the planetoids far apart, and the goal on another one than the start.
                    assert!(!t.procedural.planetoids.bridges && t.procedural.planetoids.gap == GAP);
                    assert!(w.nav.path(w.start, w.goal).len() < 2 && start.distance(goal) > GAP, "the goal {} from the start", start.distance(goal));
                }
                Mode::Marbles => {
                    // A hall: walled and roofed, a slope along its walls' feet, tubes out of them a ball goes through; the start in its middle.
                    let (c, flat) = (mode.mini.marbles, &t.procedural.flat);
                    assert!(flat.enclosed() && flat.width == c.arena && flat.length == c.arena && flat.height == c.height && flat.skirt == c.ramp && flat.bore > c.size);
                    assert_eq!(flat.mouths().len(), 4 * c.tubes as usize);
                    assert!(start.length() < 3.0 && start.y == 0.0, "{start}");
                    let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
                    let up = |world: &mut CollisionWorld, x: f32| world.raycast_static(Vec3::new(x, 5.0, 0.0), Vec3::new(x, -1.0, 0.0)).map(|(t, _)| 5.0 - 6.0 * t);
                    assert!(up(&mut world, 0.0).is_some_and(|y| y.abs() < 1e-3) && up(&mut world, 0.5 * c.arena - 0.5).is_some_and(|y| (y - (c.ramp - 0.5)).abs() < 1e-3));
                }
                _ => {
                    assert!(t.procedural.flat.width == 10.0 && t.procedural.flat.length == 10.0);
                    assert!(start.length() < 2.6 && w.max.x - w.min.x < 10.5, "{start}");
                }
            }
        }
    }

    #[test]
    fn the_best_results_are_kept_in_order_on_each_board() {
        let mut r = Records::default();
        let lasted = |time: f32| Entry { time, ..default() };
        // Lasting longer is better: each goes where it belongs.
        assert_eq!([30.0, 20.0, 31.0, 25.0].map(|t| r.enter(Board::Standard, lasted(t))), [Some(0), Some(1), Some(0), Some(2)]);
        assert_eq!(r.board(Board::Standard).iter().map(|e| e.time).collect::<Vec<_>>(), [31.0, 30.0, 25.0, 20.0]);
        // The boards are apart.
        assert!(r.enter(Board::Hard, lasted(5.0)) == Some(0) && r.best(Board::Grudge).is_none() && r.best(Board::Crates).is_none());
        // Golf: fewer rockets, or as many sooner.
        let holed = |rockets: u32, time: f32| Entry { time, rockets, down: 0 };
        assert_eq!([holed(9, 80.0), holed(10, 20.0), holed(9, 90.0), holed(9, 70.0), holed(4, 300.0)].map(|e| r.enter(Board::Golf, e)), [Some(0), Some(1), Some(1), Some(0), Some(0)]);
        assert_eq!(r.best(Board::Golf), Some(holed(4, 300.0)));
        // No more than so many are kept: the worst goes, and one worse than all of a full board isn't put on it.
        for k in 0..Records::KEPT {
            r.enter(Board::Crates, lasted(10.0 + k as f32));
        }
        assert!(r.enter(Board::Crates, lasted(3.0)).is_none() && r.enter(Board::Crates, lasted(15.5)) == Some(4));
        assert!(r.board(Board::Crates).len() == Records::KEPT && r.board(Board::Crates).last() == Some(&lasted(11.0)));
    }

    #[test]
    fn the_boards_are_saved_and_read_back() {
        let dir = std::env::temp_dir().join(format!("maze-records-{}", std::process::id()));
        let file = dir.join("deep").join("leaderboards.txt");
        // Nothing saved yet: none, and no harm.
        let mut r = Records::kept_in(file.clone());
        assert!(Board::ALL.into_iter().all(|b| r.board(b).is_empty()));
        r.enter(Board::Grudge, Entry { time: 12.25, rockets: 0, down: 0 });
        r.enter(Board::Grudge, Entry { time: 80.5, rockets: 0, down: 0 });
        r.enter(Board::Golf, Entry { time: 61.0, rockets: 7, down: 0 });
        r.enter(Board::Chopsticks, Entry { time: 3.0, rockets: 0, down: 0 });
        // Read back as they were (by the next run of the game).
        let back = Records::kept_in(file.clone());
        assert_eq!(back, r);
        assert_eq!(back.board(Board::Grudge), [Entry { time: 80.5, ..default() }, Entry { time: 12.25, ..default() }]);
        // What can't be made out is left out; the rest is put in order.
        let read = Records::read("grudge 5 0\nnonsense\ngrudge 9.5 0\nwho 1 2\ngolf x 3\ngolf 30 2\ncrates -1 0\ncrates NaN 0\n");
        assert_eq!(read[Board::Grudge as usize], [Entry { time: 9.5, ..default() }, Entry { time: 5.0, ..default() }]);
        assert!(read[Board::Golf as usize] == [Entry { time: 30.0, rockets: 2, down: 0 }] && read[Board::Crates as usize].is_empty());
        // With nowhere to save them, they're kept all the same.
        let mut unsaved = Records::default();
        assert_eq!(unsaved.enter(Board::Hard, Entry { time: 1.0, rockets: 0, down: 0 }), Some(0));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn each_preset_is_chopsticks_with_no_time_limit_and_has_its_own_board() {
        type C = Chopsticks;
        let usual = Settings::default().chopsticks;
        assert_eq!(Preset::Standard.settings(), Chopsticks { timed: false, ..usual });
        let (hard, grudge, impossible) = (Preset::Hard.settings(), Preset::Grudge.settings(), Preset::Impossible.settings());
        assert!(hard.walkers == 8 && hard.height == C::HEIGHT.0 && hard.width == C::WIDTH.1 && hard.distance == usual.distance);
        assert!(grudge.walkers == 1 && grudge.distance == C::DISTANCE.0 && grudge.width == C::WIDTH.0 && grudge.height == C::HEIGHT.0);
        assert!(impossible.walkers == C::WALKERS.1 && impossible.distance == C::DISTANCE.0 && impossible.width == C::WIDTH.1 && impossible.height == C::HEIGHT.1);
        let boards = [Board::Standard, Board::Hard, Board::Grudge, Board::Impossible];
        for (p, board) in Preset::ALL.into_iter().zip(boards) {
            let c = p.settings();
            // (As the sliders would leave it; whatever the time not used says.)
            assert!(!c.timed && c.kept() == c && Preset::of(&c) == Some(p) && Preset::of(&Chopsticks { time: 300.0, ..c }) == Some(p));
            assert_eq!(Board::chopsticks(&c), Some(board));
            // To a time limit there's no board; set up any other way, the one for the rest.
            assert_eq!(Board::chopsticks(&Chopsticks { timed: true, ..c }), None);
            assert_eq!(Board::chopsticks(&Chopsticks { walkers: 3, ..c }), Some(Board::Chopsticks));
        }
    }

    #[test]
    fn out_of_the_box_is_through_any_side_of_it() {
        let cage = Cage { floor: Vec3::new(10.0, 2.0, -4.0), front: Vec3::NEG_Z, across: Vec3::NEG_Z.cross(Vec3::Y), width: 5.0, height: 3.0 };
        let stood = cage.floor + Vec3::Y * (HALF + RADIUS);
        // Anywhere a body can stand or jump to in it: in.
        for by in [Vec3::ZERO, cage.across * (2.5 - RADIUS), -cage.across * (2.5 - RADIUS), Vec3::Y * (3.0 - 2.0 * (HALF + RADIUS)), cage.front * (0.5 * DEPTH - RADIUS), -cage.front * (0.5 * DEPTH - RADIUS)] {
            assert!(cage.holds(stood + by), "{by}");
        }
        // Through a side, the back, the front, the roof or the floor: out.
        for by in [cage.across * 3.0, -cage.across * 3.0, -cage.front * 1.0, cage.front * 1.0, Vec3::Y * 3.0, -Vec3::Y * 1.5] {
            assert!(!cage.holds(stood + by), "{by}");
        }
    }

    #[test]
    fn the_opening_looks_at_the_goal_then_comes_to_the_players_view() {
        let (goal, up) = (Vec3::new(50.0, 20.0, -30.0), Vec3::new(0.0, 0.6, 0.8));
        let own = (Vec3::new(1.0, 2.0, 3.0), Quat::from_rotation_y(1.0));
        for t in [0.0, 1.0, SHOWN] {
            let (at, turned) = opening(t, goal, up, own).expect("still showing the goal");
            // Above it, a way off, looking straight at it.
            assert!((at - goal).dot(up) > 10.0 && at.distance(goal) < 30.0);
            assert!((turned * Vec3::NEG_Z).dot((goal - at).normalize()) > 0.999);
        }
        let (at, turned) = opening(SHOWN + FLIGHT - 1e-3, goal, up, own).expect("nearly there");
        assert!(at.distance(own.0) < 0.1 && turned.angle_between(own.1) < 0.01);
        assert!(opening(SHOWN + FLIGHT, goal, up, own).is_none());
    }

    #[test]
    fn a_crate_touches_whoever_it_comes_down_on() {
        let (foot, head) = (Vec3::ZERO, Vec3::Y * 1.7);
        let half = Vec3::splat(0.5);
        assert!(touches(Vec3::new(0.2, 2.3, 0.1), Quat::IDENTITY, half, foot, head, 0.4));
        assert!(!touches(Vec3::new(0.2, 2.7, 0.1), Quat::IDENTITY, half, foot, head, 0.4));
        assert!(!touches(Vec3::new(1.0, 1.0, 0.0), Quat::IDENTITY, half, foot, head, 0.4));
        // (Turned corner on, it reaches further.)
        assert!(touches(Vec3::new(1.0, 1.0, 0.0), Quat::from_rotation_y(std::f32::consts::FRAC_PI_4), half, foot, head, 0.4));
    }

    #[test]
    fn marbles_settings_are_made_to_fit_the_hall() {
        type M = Marbles;
        let usual = Settings::default().marbles;
        // As it starts, it's as the sliders have it: nothing to change.
        assert_eq!(usual.kept(), usual);
        // Great balls in a low hall: the hall's as high as the tubes need over the slope, and there are no more tubes than there's room for.
        let tight = Marbles { arena: M::ARENA.0, height: M::HEIGHT.0, ramp: M::RAMP.1, size: M::SIZE.1, tubes: M::TUBES.1, ..usual }.kept();
        assert!(tight.ramp == 3.0 && tight.height > tight.ramp + tight.size + 1.0 && tight.tubes == 2, "{tight:?}");
        let hall = tight.hall();
        let mouths = hall.mouths();
        assert_eq!(mouths.len(), 8);
        // (Each tube whole between the slope and the ceiling, and clear of the next one along.)
        let wide = 0.5 * hall.bore;
        assert!(mouths.iter().all(|(m, _)| m.y - wide > tight.ramp && m.y + wide < tight.height));
        assert!(mouths[0].0.distance(mouths[1].0) > hall.bore + 0.3);
        // With no time limit it has a board of its own, saved by its name.
        assert!(Board::ALL.contains(&Board::Marbles) && Board::Marbles.key() == "marbles");
    }

    #[test]
    fn a_ball_is_shot_at_its_mark_as_far_round_as_its_tube_turns() {
        let (mouth, inward) = (Vec3::new(-12.0, 3.0, 0.0), Vec3::X);
        // Straight out, more or less, with no one to aim at.
        assert!(shot(mouth, inward, None, Vec3::ZERO) == inward && shot(mouth, inward, None, Vec3::new(1.0, -1.0, 1.0)).dot(inward) > 0.97);
        // At whoever's in front of it: straight at them (a little off, with some stray).
        let target = Vec3::new(0.0, 0.85, 5.0);
        let way = shot(mouth, inward, Some(target), Vec3::ZERO);
        assert!((way - (target - mouth).normalize()).length() < 1e-5 && (way.length() - 1.0).abs() < 1e-5);
        let off = shot(mouth, inward, Some(target), Vec3::new(1.0, 0.0, -1.0));
        assert!(off.dot(way) > 0.99 && off != way);
        // At someone right along its own wall: only as far round as a tube turns, towards them.
        let beside = shot(mouth, inward, Some(Vec3::new(-11.5, 0.85, 11.0)), Vec3::ZERO);
        assert!((beside.dot(inward) - SWEEP).abs() < 1e-4 && beside.z > 0.8 && (beside.length() - 1.0).abs() < 1e-5, "{beside}");
    }

    #[test]
    fn a_ball_is_as_near_as_its_middle_is_to_whoever_stands_there() {
        let (foot, head) = (Vec3::new(1.0, 0.25, 0.0), Vec3::new(1.0, 1.45, 0.0));
        // Beside them, level with their middle: straight across. Over their head: from above. On the floor by their feet: to their feet.
        let (gap, to) = nearest(Vec3::new(3.0, 0.8, 0.0), foot, head);
        assert!((gap - 2.0).abs() < 1e-5 && to == Vec3::NEG_X);
        let (gap, to) = nearest(Vec3::new(1.0, 2.45, 0.0), foot, head);
        assert!((gap - 1.0).abs() < 1e-5 && to == Vec3::NEG_Y);
        let (gap, _) = nearest(Vec3::new(1.0, 0.0, 0.6), foot, head);
        assert!((gap - 0.65).abs() < 1e-4);
    }

    #[test]
    fn a_minigame_is_played_with_the_settings_the_game_comes_with_and_gives_the_players_back() {
        // The player's own: faster, higher, tougher, heavier-handed; a wide view, a red sky; light gravity, feeble creatures.
        let mut own = PlayerSettings { walk_speed: 11.0, jump_height: 4.0, health: 500.0, dash: !PlayerSettings::default().dash, fov: 110.0, sensitivity: 0.4, ..default() };
        own.sky.cloud_color = [1.0, 0.2, 0.2];
        let own_physics = PhysicsSettings { gravity: 5.0, ..default() };
        let own_cfg = EnemySettings { toughness: 0.2, sight: 3.0, ..default() };
        for mode in Mode::MINIGAMES {
            let (mut s, mut physics, mut cfg) = (own.clone(), own_physics, own_cfg.clone());
            let lent = Loadout::of(&s, &physics, &cfg);
            fair(&mut s, &mut physics, &mut cfg);
            equip(mode, &mut s);
            // As the game comes, all that makes it easier or harder; how it looks, the player's still.
            let usual = PlayerSettings::default();
            assert!(s.walk_speed == usual.walk_speed && s.jump_height == usual.jump_height && s.health == 100.0 && s.dash == usual.dash, "{mode:?}");
            assert!(physics == PhysicsSettings::default() && cfg == EnemySettings::default());
            assert!(s.fov == 110.0 && s.sensitivity == 0.4 && s.sky.cloud_color == [1.0, 0.2, 0.2]);
            // What it began with is what it's held to: the time going round, what's in hand and how it looks change nothing...
            let rules = Loadout::rules(&s, &physics, &cfg);
            (s.time_of_day, s.weapon, s.fov, s.sky.stars, s.show_wireframe) = (3.0, Weapon::Empty, 70.0, 9, true);
            assert!(rules == Loadout::rules(&s, &physics, &cfg), "{mode:?}");
            // ...but how fast the player goes does, or how hard things fall, or how well the walkers see, or what's carried.
            let changed: [fn(&mut PlayerSettings, &mut PhysicsSettings, &mut EnemySettings); 5] =
                [|s, _, _| s.walk_speed += 0.5, |s, _, _| s.health = 150.0, |_, p, _| p.gravity -= 1.0, |_, _, c| c.sight *= 0.5, |s, _, _| s.carried.push(Weapon::Rail)];
            for change in changed {
                let (mut s, mut physics, mut cfg) = (s.clone(), physics, cfg.clone());
                change(&mut s, &mut physics, &mut cfg);
                assert!(rules != Loadout::rules(&s, &physics, &cfg), "{mode:?}");
            }
            // The next world: the player's own back, but for how things look, which is as they left it.
            lent.put_back(&mut s, &mut physics, &mut cfg);
            assert!(s.walk_speed == 11.0 && s.jump_height == 4.0 && s.health == 500.0 && s.dash == own.dash && s.carried == own.carried && s.weapon == own.weapon, "{mode:?}");
            assert!(physics == own_physics && cfg == own_cfg && s.fov == 70.0 && s.sky.stars == 9 && s.show_wireframe);
        }
    }

    #[test]
    fn the_alley_is_as_wide_as_its_tubes_with_no_room_between_them() {
        let usual = Settings::default().marbles;
        for (size, sided) in [(0.6, true), (1.6, true), (3.0, false)] {
            let c = Marbles { lane: true, sided, size, arena: 40.0, tubes: 2, turrets: true, ..usual }.kept();
            let hall = c.hall();
            // One wall at the far end, open at the near one; its sides walled and roofed, or neither.
            assert!(hall.open == [!sided, !sided, false, true] && hall.ceiling == sided && hall.skirt == 0.0 && hall.length == 40.0 && !hall.enclosed());
            assert!(hall.width >= 5.0 && (hall.width - c.tubes as f32 * c.pitch()).abs() < 1e-4, "{size}: {} wide", hall.width);
            // The tubes side by side out of the far wall, pointing down the alley, a ball in each lying on the floor.
            let mouths = hall.mouths();
            assert_eq!(mouths.len(), c.tubes as usize);
            assert!(mouths.iter().all(|(m, inward)| *inward == Vec3::Z && m.z < -16.0 && m.y < 0.6 * size));
            // No one fits between two balls rolling side by side, nor between the outermost and the edge.
            let gap = mouths[1].0.x - mouths[0].0.x - size;
            let edge = mouths[0].0.x - 0.5 * size + 0.5 * hall.width;
            assert!(gap < 2.0 * RADIUS && edge < RADIUS, "{size}: {gap} between, {edge} at the edge");
            // (A ball starts all this side of the wall, in its tube.)
            assert!(hall.reach() >= size + 0.05);
            // Turrets only where there's a ceiling to hang them from: along its middle, clear of the ceiling and of whoever's under them.
            let pivots = c.pivots();
            assert_eq!(pivots.len(), if sided { c.turret_count as usize } else { 0 });
            assert!(pivots.iter().all(|p| p.x == 0.0 && p.z.abs() < 20.0 && c.height - p.y > 0.5 * c.turret_size + 0.3 && p.y - 0.5 * c.turret_size > 2.0));
        }
        // It has a board of its own.
        assert!(Board::ALL.contains(&Board::Alley) && Board::Alley.key() == "alley");
    }

    #[test]
    fn the_halls_slope_can_be_left_out_and_its_turrets_hang_round_its_middle() {
        let usual = Settings::default().marbles;
        assert!(usual.ramped && usual.kept().hall().skirt == usual.ramp);
        let flat = Marbles { ramped: false, ..usual }.kept();
        assert!(flat.hall().skirt == 0.0 && flat.ramp == usual.ramp && flat.hall().enclosed());
        // (However big the balls, they start in their tubes on this side of the wall.)
        for size in [0.6, 1.6, 3.0] {
            let c = Marbles { size, ..usual }.kept();
            assert!(c.hall().reach() >= size + 0.05, "{size}");
        }
        assert!(usual.pivots().is_empty());
        let c = Marbles { turrets: true, turret_count: 5, turret_size: 2.0, height: 5.0, ..usual }.kept();
        let pivots = c.pivots();
        assert!(pivots.len() == 5 && c.height >= 7.0);
        for (k, p) in pivots.iter().enumerate() {
            assert!(p.xz().length() < 0.35 * c.arena && p.xz().length() > 0.2 * c.arena && c.height - p.y > 1.3 && p.y > 4.0, "{p}");
            assert!(pivots[..k].iter().all(|q| q.distance(*p) > 2.0));
        }
    }

    #[test]
    fn a_turret_lobs_its_ball_to_come_down_on_its_mark() {
        let (from, gee) = (Vec3::new(2.0, 9.0, -3.0), 22.0);
        for (target, speed) in [(Vec3::new(8.0, 0.85, 4.0), 16.0), (Vec3::new(2.0, 0.85, -3.0), 10.0), (Vec3::new(-6.0, 0.85, -1.0), 30.0)] {
            let way = lob(from, target, speed, gee);
            assert!((way.length() - 1.0).abs() < 1e-5 && way.y <= 0.0);
            // (Flown: where it is as it comes down to the mark's height.)
            let (mut p, mut v, dt) = (from, way * speed, 1.0 / 240.0);
            while p.y > target.y {
                v.y -= gee * dt;
                p += v * dt;
            }
            assert!(p.distance(target) < 1.6, "at {target} going {speed}: down at {p}");
        }
        // Never up into the ceiling, however far off and slow.
        assert!(lob(from, Vec3::new(40.0, 0.85, 0.0), 6.0, gee).y == 0.0);
    }

    #[test]
    fn a_minigame_played_with_the_simulation_paused_is_kept_off_its_leaderboard() {
        // K stops the crates, the balls and the walkers while whoever plays
        // goes about: they walked out from under what was stopped in the
        // air, or over to the goal with nothing coming, and the time they
        // lasted or took went on the board as any other.
        let s = MazeSettings { size_2d: [3, 3], ..default() };
        let maze = crate::maze::Maze::generate(crate::geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
        let mut w = World::new();
        w.insert_resource(CurrentWorld { level: Level::Maze { maze, build: s.build_params(), polygons: (0, 0) }, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 });
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        w.insert_resource(time);
        w.insert_resource(Assets::<Mesh>::default());
        w.init_resource::<Player>();
        w.init_resource::<PlayerSettings>();
        w.init_resource::<PhysicsSettings>();
        w.init_resource::<EnemySettings>();
        w.init_resource::<Props>();
        w.init_resource::<Sfx>();
        w.init_resource::<Sky>();
        w.init_resource::<Effects>();
        w.init_resource::<CollisionWorld>();
        let run = w.register_system(run);
        // (A game of `mode` played a frame as `first` has it, if it has,
        // then ended, and a frame paused after that: what's said of it,
        // and where it came on its board, which was empty.)
        let mut ended = |mode: Mode, first: Option<GameState>| {
            w.insert_resource(Play { mode, board: Some(Board::Crates), ..default() });
            w.insert_resource(Records::default());
            w.insert_resource(Combat::default());
            let played = first.is_some();
            w.insert_resource(first.unwrap_or_default());
            if played {
                w.run_system(run).unwrap();
            }
            // (Golf's end is the goal reached; the others', the player's.)
            let mut game = w.resource_mut::<GameState>();
            (game.menu_open, game.frozen, game.won) = (false, false, (mode == Mode::Golf).then_some(5.0));
            w.resource_mut::<Combat>().deaths = 1;
            w.run_system(run).unwrap();
            w.resource_mut::<GameState>().frozen = true;
            w.run_system(run).unwrap();
            (w.resource::<GameState>().helped(), w.resource::<Play>().over.unwrap().place, w.resource::<Records>().board(Board::Crates).len())
        };
        let paused = |menu_open: bool| Some(GameState { menu_open, frozen: true, ..default() });
        for mode in Mode::MINIGAMES {
            // Never paused, or only once it was over: on the board.
            assert_eq!(ended(mode, None), (None, Some(0), 1), "{mode:?}");
            // Paused for a frame of it: not, and the dialog says why.
            assert_eq!(ended(mode, paused(false)), (Some("with the simulation paused".to_string()), None, 0), "{mode:?}");
            // (Under the menu nobody goes about, whatever K's set to.)
            assert_eq!(ended(mode, paused(true)), (None, Some(0), 1), "{mode:?}");
        }
        // To a goal there's no board to keep it off: nothing's held against it.
        w.insert_resource(Play::default());
        w.insert_resource(GameState { menu_open: false, frozen: true, ..default() });
        w.run_system(run).unwrap();
        assert!(!w.resource::<GameState>().used_pause);
    }

    /// A game of Demolition with `design` to bring down, up on its ground.
    struct Works {
        yard: crate::demolition::tests::Yard,
        demolish: bevy::ecs::system::SystemId,
        run: bevy::ecs::system::SystemId,
    }

    impl Works {
        fn begun(design: Design) -> Works {
            let mut yard = crate::demolition::tests::bare();
            let w = &mut yard.site.w;
            let mut settings = PlayerSettings::default().fair();
            equip(Mode::Demolition, &mut settings);
            w.insert_resource(settings);
            w.insert_resource(Play { mode: Mode::Demolition, board: Some(design.board()), demolition: Some(Demolition { design, ..default() }), ..default() });
            w.init_resource::<Records>();
            w.init_resource::<Combat>();
            w.init_resource::<Arsenal>();
            w.init_resource::<Charges>();
            w.init_resource::<PhysicsSettings>();
            w.init_resource::<EnemySettings>();
            w.init_resource::<Sky>();
            let (demolish, run) = (w.register_system(demolish), w.register_system(run));
            let mut works = Works { yard, demolish, run };
            works.frames(4);
            works
        }

        fn frames(&mut self, n: usize) {
            for _ in 0..n {
                self.yard.site.w.run_system(self.demolish).unwrap();
                self.yard.site.w.run_system(self.run).unwrap();
                self.yard.site.frames(1);
            }
        }

        fn w(&mut self) -> &mut World {
            &mut self.yard.site.w
        }

        /// So many charges thrown, and gone off as `stuck` has them.
        fn throw(&mut self, n: u32, stuck: &[(Vec3, Vec3)]) {
            self.w().resource_mut::<Charges>().thrown += n;
            self.yard.blow(stuck);
        }

        fn over(&mut self) -> Option<Outcome> {
            self.w().resource::<Play>().over
        }
    }

    #[test]
    fn demolition_is_won_by_what_comes_down_and_fewer_charges_for_as_much_is_better() {
        let design = Design::Tower;
        let way = crate::demolition::tests::worked_out(design, 1.0);
        let mut works = Works::begun(design);
        // It's up, with its charges to hand and nothing counted yet.
        assert_eq!(works.w().resource::<Arsenal>().ammo[Ammo::Charges as usize], design.charges());
        assert!(works.w().resource::<Play>().demolition.is_some_and(|d| d.whole > 50.0 && d.down() == 0));
        works.frames(400);
        assert!(works.over().is_none(), "over with nothing thrown");
        // All of it down: it's over by itself, a moment on, whatever's left
        // to throw.
        works.throw(way.len() as u32, &way);
        works.frames(100);
        assert!(works.over().is_none(), "over before it's come down");
        works.frames(130);
        let best = works.over().expect("all down");
        assert!(best.won && best.down >= 95 && best.rockets == way.len() as u32 && best.place == Some(0), "{best:?}");
        // As much with one more: under it on the board. Nothing down, all
        // thrown: lost, but on the board, at the bottom of it.
        let records = works.w().remove_resource::<Records>().unwrap();
        let mut again = Works::begun(design);
        again.w().insert_resource(records);
        again.throw(way.len() as u32 + 1, &way);
        again.frames(230);
        assert_eq!(again.over().map(|o| (o.won, o.place)), Some((true, Some(1))));
        let records = again.w().remove_resource::<Records>().unwrap();
        let mut wasted = Works::begun(design);
        wasted.w().insert_resource(records);
        wasted.throw(design.charges(), &way[..1]);
        wasted.frames(100);
        assert!(wasted.over().is_none(), "over before it's settled");
        wasted.frames(130);
        let worst = wasted.over().expect("nothing left to throw");
        assert!(!worst.won && worst.down < DOWN && worst.place == Some(2), "{worst:?}");
    }

    #[test]
    fn demolition_goes_on_while_a_charge_is_out_and_ends_when_its_called_or_whoever_plays_is_killed() {
        let design = Design::Chimney;
        // All thrown, one of them still out: not over, however long.
        let mut works = Works::begun(design);
        works.throw(design.charges(), &[]);
        works.w().resource_mut::<Charges>().out = 1;
        works.frames(400);
        assert!(works.over().is_none());
        // Killed by it: lost, and not on the board.
        works.w().resource_mut::<Combat>().deaths = 1;
        works.frames(1);
        assert_eq!(works.over().map(|o| (o.won, o.cursed, o.place)), Some((false, true, None)));
        // Called done: with some gone and some left to throw, at once; but
        // not with nothing thrown.
        let mut works = Works::begun(design);
        let call = |works: &mut Works| {
            works.w().insert_resource(ButtonInput::<KeyCode>::default());
            works.w().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyR);
            works.frames(1);
            works.w().resource_mut::<ButtonInput<KeyCode>>().clear();
            works.frames(2);
        };
        call(&mut works);
        assert!(works.over().is_none());
        works.throw(1, &crate::demolition::tests::worked_out(design, 1.0)[..1]);
        works.frames(5);
        call(&mut works);
        assert!(works.over().is_some_and(|o| !o.won && o.down > 0 && o.rockets == 1 && o.place == Some(0)), "{:?}", works.over());
        // No more than were given, whatever's picked up.
        let mut works = Works::begun(design);
        works.throw(2, &[]);
        works.w().resource_mut::<Arsenal>().ammo[Ammo::Charges as usize] = 20;
        works.frames(1);
        assert_eq!(works.w().resource::<Arsenal>().ammo[Ammo::Charges as usize], design.charges() - 2);
    }

    #[test]
    fn demolitions_boards_go_by_how_much_came_down_and_are_saved_with_it() {
        let mut r = Records::default();
        let result = |down: u32, rockets: u32, time: f32| Entry { time, rockets, down };
        for e in [result(80, 3, 20.0), result(97, 4, 50.0), result(97, 3, 60.0), result(97, 3, 40.0), result(12, 1, 5.0)] {
            r.place(Board::Keep, e);
        }
        assert_eq!(r.board(Board::Keep), [result(97, 3, 40.0), result(97, 3, 60.0), result(97, 4, 50.0), result(80, 3, 20.0), result(12, 1, 5.0)]);
        assert!(Records::read(&r.written()) == r.boards);
        // One saved before there was anything to bring down reads as it did.
        assert_eq!(Records::read("golf 30 2\nkeep 9 4 250\n")[Board::Keep as usize], [result(100, 4, 9.0)]);
        // Every design has a board of its own.
        for (k, design) in Design::ALL.into_iter().enumerate() {
            assert!(Design::ALL[..k].iter().all(|d| d.board() != design.board()));
        }
    }

    #[test]
    fn demolition_stands_on_open_ground_and_breaks_with_its_own_settings_fair() {
        let mode = ModeSettings { mode: Mode::Demolition, ..default() };
        let t = tailored(&mode, &MazeSettings::default()).expect("a world of its own");
        let mut w = procedural::generate(&t.procedural, 7).expect("its world");
        dress(&mode, &mut w, 7);
        let start = w.nav.nodes[w.start as usize];
        assert!((start.xz() - Vec2::Y * demolition::OFF).length() < 3.0 && w.facing == Vec3::NEG_Z && start.y.abs() < 0.1, "{start} facing {}", w.facing);
        assert!(w.collision.iter().flatten().all(|p| p.y < 0.1), "something in the way");
        let (mut s, mut physics, mut cfg) = (PlayerSettings { destruction: false, crater: 3.0, charge_damage: 400.0, ..default() }, PhysicsSettings::default(), EnemySettings::default());
        fair(&mut s, &mut physics, &mut cfg);
        equip(Mode::Demolition, &mut s);
        let usual = PlayerSettings::default();
        assert!(s.destruction && s.break_built && s.collapse && s.crater == usual.crater && s.charge_damage == usual.charge_damage && s.carried == [Weapon::Charges]);
        // (Bigger craters, mid-game, are a change of the rules.)
        let rules = s.rules();
        s.crater = 2.0;
        assert!(rules != s.rules());
    }
}
