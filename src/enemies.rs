//! Creatures: the enemies scattered through the world, and more of them, or
//! allies, put down from the spawn menu. Walkers wander from cell to cell
//! until something to go after comes into view, then chase it, through the
//! maze when they can't see it. Flies buzz about, notice what's near (walls
//! or no walls) and, with open sky above, float over the walls to get at it.
//! Centipedes are a head and a string of segments going where it went; they
//! hunt like walkers, but crawl up walls (and over, and across ceilings) to
//! get past them, round anything narrow; and they come apart where a segment
//! is killed, each piece going on as a smaller centipede. Ghosts hunt like walkers too, but carry
//! energy balls ([`crate::energy`]) and keep their distance, backing off
//! from what they're after and circling it. Walkers and flies may carry a
//! gun, javelins or energy balls, and keep their distance to use them;
//! otherwise all hit in melee (centipedes bite).
//!
//! Enemies go after the player and the allies, allies after the enemies;
//! with none about, allies keep near the player. No one hurts their own side,
//! except those on no side: each in a colour of its own, they go for anyone.
//!
//! The thinking lives in [`Brain`]: plain code on top of the player's own
//! physics ([`player::step`]), so tests can run chases without the ECS. The
//! systems here add sprites, sounds and bookkeeping, and carry out attacks.

use std::collections::VecDeque;
use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::audio::{AudioSinkPlayback, SpatialAudioSink, Volume};
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::collision::{CollisionWorld, closest_segments};
use crate::combat::{self, Combat, Weapon};
use crate::cubes::Cubes;
use crate::effects::{Effects, Struck};
use crate::energy::{self, Ball, EnergyAssets, Reserve};
use crate::geometry::Dim;
use crate::javelin::{self, Owner, Throw};
use crate::maze::Rng;
use crate::models::{self, JavelinLook};
use crate::player::{self, HALF, MoveInput, MoveMode, Player, PlayerSet, RADIUS};
use crate::spawn::Spawned;
use crate::{CellTracker, CurrentWorld, GameState, MainCamera, MazeEntity, PlayerSettings};

/// Centipedes: how big each segment is (radius, m; it rests on the floor),
/// how far apart they follow each other (m), and how many there are to
/// start with unless asked for otherwise.
pub const SEGMENT: f32 = 0.28;
pub const SPACING: f32 = 0.52;
pub const LENGTH: usize = 10;
/// How far a centipede's head goes between the points of its trail (m).
const TRAIL_STEP: f32 = 0.08;

/// Creatures' guns: damage per shot, seconds between shots, how far off
/// their aim can be (radians) and how far they shoot from (m).
const GUN_DAMAGE: f32 = 8.0;
const GUN_PERIOD: f32 = 0.75;
const SPREAD: f32 = 0.035;
const GUN_RANGE: f32 = 40.0;
/// Creatures' javelins: damage, seconds between throws, how fast they're
/// thrown (m/s) and fall (m/s²), and how far they're thrown from (m).
const JAVELIN_DAMAGE: f32 = 30.0;
const JAVELIN_PERIOD: f32 = 2.2;
const THROW_SPEED: f32 = 24.0;
const THROW_GRAVITY: f32 = 12.0;
const THROW_RANGE: f32 = 26.0;
/// After a throw, how long until the next javelin is in hand (s).
const THROW_RELOAD: f32 = 1.0;
/// Creatures' energy balls: damage, seconds between throws, how fast they
/// fly (m/s) and how far they're thrown from (m); a new one every so often
/// (s), up to [`BALLS`].
const BALL_DAMAGE: f32 = 12.0;
const BALL_PERIOD: f32 = 0.55;
const BALL_SPEED: f32 = 20.0;
const BALL_RANGE: f32 = 30.0;
const BALL_EVERY: f32 = 0.7;
pub const BALLS: u32 = 5;
/// Ghosts keep between these distances from what they're after (m):
/// nearer, they back off; further (or out of sight), they close in;
/// between, they circle it, turning the other way every so often (s).
const KITE: (f32, f32) = (7.0, 13.0);
const TURN_ABOUT: (f32, f32) = (2.5, 5.0);
/// Armed, they come no nearer than this to what they're after (m), and
/// take this long to bring a weapon to bear on getting a clear view (s).
const STAND_OFF: f32 = 9.0;
const DRAW: f32 = 0.6;
/// Allies with nothing to fight set off after the player once this far
/// from them (m), and stop this near; more than [`HURRY`].0 m behind, they
/// go [`HURRY`].1 times their usual speed to keep up.
const FOLLOW: (f32, f32) = (4.5, 2.5);
const HURRY: (f32, f32) = (6.0, 1.7);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Walker = 0,
    Fly = 1,
    Centipede = 2,
    Ghost = 3,
}

impl Species {
    /// Full health (a centipede's, for each segment).
    fn health(self) -> f32 {
        match self {
            Species::Walker => 100.0,
            Species::Fly => 40.0,
            Species::Centipede => 35.0,
            Species::Ghost => 70.0,
        }
    }

    /// How close (between centres, sideways) they hit from.
    fn reach(self) -> f32 {
        match self {
            Species::Walker | Species::Ghost => 1.35,
            Species::Fly => 1.15,
            Species::Centipede => 1.2,
        }
    }

    fn damage(self) -> f32 {
        match self {
            Species::Walker => 10.0,
            Species::Fly => 5.0,
            Species::Centipede | Species::Ghost => 8.0,
        }
    }

    fn cooldown(self) -> f32 {
        match self {
            Species::Walker => 1.2,
            Species::Fly | Species::Ghost => 1.0,
            Species::Centipede => 0.8,
        }
    }

    /// What they carry unless given something else: ghosts, energy balls.
    fn weapon(self) -> Weapon {
        if self == Species::Ghost { Weapon::Energy } else { Weapon::Empty }
    }

    /// How long they keep hunting without noticing what they're after.
    fn patience(self) -> f32 {
        12.0
    }

    /// Walkers, flies and ghosts can carry a weapon; centipedes only bite.
    pub fn can_carry(self) -> bool {
        self != Species::Centipede
    }
}

/// Whose side a creature is on. The player is on the allies'. Those on no
/// side go for anyone: the player, enemies, allies and each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Side {
    #[default]
    Enemy = 0,
    Ally = 1,
    None = 2,
}

impl Side {
    pub const ALL: [Side; 3] = [Side::Enemy, Side::Ally, Side::None];

    pub fn name(self) -> &'static str {
        match self {
            Side::Enemy => "Enemy",
            Side::Ally => "Ally",
            Side::None => "None",
        }
    }

    /// Would one on this side fight one on `other`?
    pub fn hostile(self, other: Side) -> bool {
        self == Side::None || self != other
    }

    /// Against the player (so toughened and strengthened as enemies are).
    pub fn against_player(self) -> bool {
        self != Side::Ally
    }
}

/// Creatures' colours: the enemies' red (as their sprites are drawn), the
/// allies' blue, then those that creatures on no side are given at random.
pub const COLORS: [[u8; 3]; 10] = [
    [226, 64, 70],
    [92, 172, 255],
    [96, 206, 96],
    [238, 204, 64],
    [176, 104, 236],
    [246, 146, 52],
    [56, 214, 200],
    [242, 116, 192],
    [176, 232, 72],
    [200, 150, 96],
];

/// Someone in the fight: the player, or a creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Player,
    Creature(Entity),
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct EnemySettings {
    pub walkers: u32,
    pub flies: u32,
    pub centipedes: u32,
    pub ghosts: u32,
    /// How many segments the world's centipedes have.
    pub centipede_length: u32,
    pub walker_speed: f32,
    pub fly_speed: f32,
    pub centipede_speed: f32,
    pub ghost_speed: f32,
    /// How far walkers, centipedes and ghosts see.
    pub sight: f32,
    /// How near something has to be for flies to notice, through walls.
    pub hearing: f32,
    /// How many of the world's walkers and flies carry a gun or javelins (a
    /// share, 0 to 1).
    pub armed: f32,
    /// Health multiplier (enemies only).
    pub toughness: f32,
    /// Damage multiplier (enemies only).
    pub strength: f32,
}

impl Default for EnemySettings {
    fn default() -> Self {
        Self {
            walkers: 6,
            flies: 4,
            centipedes: 2,
            ghosts: 2,
            centipede_length: LENGTH as u32,
            walker_speed: 3.0,
            fly_speed: 4.0,
            centipede_speed: 3.5,
            ghost_speed: 3.5,
            sight: 30.0,
            hearing: 12.0,
            armed: 0.0,
            toughness: 1.0,
            strength: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mind {
    Wander,
    /// After someone; seconds since they were last noticed.
    Hunt(f32),
}

/// Someone a creature can notice, go after or follow.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub who: Who,
    pub side: Side,
    /// Where to go for and to aim at, where to see (their head), and how
    /// they're moving.
    pub pos: Vec3,
    pub head: Vec3,
    pub vel: Vec3,
    pub cell: Option<u32>,
}

impl Target {
    pub fn player(player: &Player, cell: Option<u32>) -> Target {
        Target { who: Who::Player, side: Side::Ally, pos: player.pos, head: player.eye(), vel: player.vel, cell }
    }
}

/// What a creature can tell about the world and who's in it.
pub struct Senses<'a> {
    pub world: &'a mut CollisionWorld,
    pub level: &'a CurrentWorld,
    /// Who's doing the sensing (among the targets), if it's there.
    pub me: Option<Who>,
    /// The player first (allies follow them), then the creatures.
    pub targets: Vec<Target>,
    /// Nothing overhead: flies can go over walls.
    pub open_sky: bool,
    /// How high flies keep above route points, which lie on the floor
    /// except in 3D mazes.
    pub hover: f32,
}

impl<'a> Senses<'a> {
    /// With no one about but the player.
    pub fn new(world: &'a mut CollisionWorld, level: &'a CurrentWorld, player: &Player, player_cell: Option<u32>) -> Self {
        let three = level.maze().is_some_and(|m| m.geo.dim == Dim::Three);
        Senses {
            world,
            level,
            me: None,
            targets: vec![Target::player(player, player_cell)],
            open_sky: !level.settings.enclosed(),
            hover: if three { 0.0 } else { 1.2 },
        }
    }

    fn find(&self, who: Who) -> Option<Target> {
        self.targets.iter().find(|t| t.who == who).copied()
    }
}

/// What a creature does to someone.
#[derive(Clone, Copy, Debug)]
pub enum Attack {
    /// Hits `who` up close for `damage`, knocking them along `push`.
    Melee { who: Who, damage: f32, push: Vec3 },
    /// Shoots from `from` (the muzzle) along `dir`.
    Shot { from: Vec3, dir: Vec3, damage: f32 },
    /// Throws a javelin.
    Throw { throw: Throw, damage: f32 },
    /// Throws an energy ball from `from` at `vel`.
    Ball { from: Vec3, vel: Vec3, damage: f32 },
    /// Calls back its energy balls.
    Recall,
}

/// What came of a moment's thought.
#[derive(Default, Debug)]
pub struct Outcome {
    /// Just noticed someone to go after.
    pub spotted: bool,
    pub attack: Option<Attack>,
}

/// One of a centipede's segments.
#[derive(Clone, Copy, Debug)]
pub struct Segment {
    pub pos: Vec3,
    /// Away from what it's crawling on (up, on a floor).
    pub up: Vec3,
    pub health: f32,
    /// Flinching from a hit.
    pub hurt: f32,
}

/// Something that can be hit: the player, or a creature (or one of a
/// centipede's segments), as a capsule from `a` to `b`, `r` thick.
#[derive(Clone, Copy, Debug)]
pub struct Hitbox {
    pub who: Who,
    /// Which of a centipede's segments.
    pub part: usize,
    pub side: Side,
    pub a: Vec3,
    pub b: Vec3,
    pub r: f32,
}

impl Hitbox {
    /// The player's body.
    pub fn player(p: &Player) -> Hitbox {
        let half = if p.mode == MoveMode::Walk { HALF } else { 0.0 };
        Hitbox { who: Who::Player, part: 0, side: Side::Ally, a: p.pos - Vec3::Y * half, b: p.pos + Vec3::Y * half, r: RADIUS }
    }

    /// How far along the segment `from → to` it hits this, if it does.
    pub fn along(&self, from: Vec3, to: Vec3) -> Option<f32> {
        let (on_ray, on_body) = closest_segments(from, to, self.a, self.b);
        let d = on_ray.distance(on_body);
        (d <= self.r).then(|| ((on_ray - from).length() - (self.r * self.r - d * d).sqrt()).max(0.0))
    }
}

/// The first of `boxes` that a shot by `by`, on `side`, from `from` along
/// `dir` hits within `reach` (not themselves, nor anyone on their side,
/// unless that's none), and how far off.
pub fn first_hit(boxes: &[Hitbox], (side, by): (Side, Who), from: Vec3, dir: Vec3, reach: f32) -> Option<(Hitbox, f32)> {
    // Run on past the reach, so bodies only just beyond it aren't met
    // side-on at its end.
    let to = from + dir * (reach + 1.0);
    boxes
        .iter()
        .filter(|h| h.who != by && side.hostile(h.side))
        .filter_map(|h| h.along(from, to).filter(|t| *t <= reach).map(|t| (*h, t)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

fn rand(rng: &mut Rng, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32
}

/// `dir` (a unit vector) turned a random little way, up to about `spread`
/// radians.
fn wobble(dir: Vec3, spread: f32, rng: &mut Rng) -> Vec3 {
    let off = Vec3::new(rand(rng, -1.0, 1.0), rand(rng, -1.0, 1.0), rand(rng, -1.0, 1.0)) * spread;
    (dir + off - dir * off.dot(dir)).normalize_or(dir)
}

/// How to throw something `speed` fast from `from`, falling at `gravity`,
/// to hit `target` moving at `vel`: the velocity for the flatter of the two
/// arcs, aimed where it will be. None if it's out of reach.
pub fn aim_throw(from: Vec3, target: Vec3, vel: Vec3, speed: f32, gravity: f32) -> Option<Vec3> {
    let mut at = target;
    let mut throw = None;
    for _ in 0..3 {
        let d = at - from;
        let flat = Vec2::new(d.x, d.z);
        let x = flat.length();
        let v2 = speed * speed;
        let angle = if gravity <= 1e-3 || x < 1e-3 {
            d.y.atan2(x)
        } else {
            let disc = v2 * v2 - gravity * (gravity * x * x + 2.0 * d.y * v2);
            if disc < 0.0 {
                return None;
            }
            ((v2 - disc.sqrt()) / (gravity * x)).atan()
        };
        let across = flat.normalize_or(Vec2::NEG_Y) * angle.cos();
        throw = Some(Vec3::new(across.x, angle.sin(), across.y) * speed);
        // Where it will be by the time this gets there.
        at = target + vel * (x / (speed * angle.cos()).max(1e-3));
    }
    throw
}

/// One creature's state and behaviour.
pub struct Brain {
    pub species: Species,
    pub side: Side,
    /// Which of [`COLORS`] it is.
    pub colour: usize,
    /// What it carries (walkers and flies).
    pub weapon: Weapon,
    /// Moves with the player's physics: walkers and centipedes (their heads)
    /// walk, flies fly.
    pub body: Player,
    /// Health left (a centipede's segments each have their own; this is
    /// what each starts with).
    pub health: f32,
    pub mind: Mind,
    /// Who it's after, while hunting.
    pub quarry: Option<Who>,
    pub cell: Option<u32>,
    /// Where it appeared, to come back to after falling off the world.
    home: Vec3,
    /// Points to go through, and the one being headed for.
    route: Vec<Vec3>,
    next: usize,
    came_from: Option<u32>,
    replan: f32,
    look: f32,
    /// Noticed what it's after at the last look (walkers and centipedes see
    /// it, flies hear it), and whether it's in plain view.
    aware: bool,
    sees: bool,
    /// An ally on its way back to the player.
    following: bool,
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
    /// Hunting: the head of what it's after, to keep an eye on.
    pub focus: Option<Vec3>,
    /// Armed: what it's aiming at, and since it last fired or threw.
    pub aim: Option<Vec3>,
    pub since_attack: f32,
    /// A centipede's body, the head first, and where the head has been
    /// (latest first) for the rest to follow.
    pub segments: Vec<Segment>,
    trail: VecDeque<(Vec3, Vec3)>,
    /// A centipede crawling (on floors, up walls, over ceilings): away from
    /// what it's on, the way it's headed along it, and whether it's let go
    /// and is falling.
    pub up: Vec3,
    ahead: Vec3,
    falling: bool,
    /// Energy balls: those going round it and those out, and since it last
    /// called them back.
    pub reserve: Reserve,
    since_recall: f32,
    /// A ghost circling what it's after: which way round (1 or -1), and for
    /// how much longer.
    circle: f32,
    turn: f32,
}

impl Brain {
    /// An enemy carrying what its kind does (a centipede [`LENGTH`] long).
    pub fn new(species: Species, pos: Vec3, toughness: f32, rng: &mut Rng) -> Brain {
        let mut body = Player::default();
        body.pos = pos;
        body.mode = if species == Species::Fly { MoveMode::Fly } else { MoveMode::Walk };
        body.yaw = rand(rng, 0.0, TAU);
        let ahead = Quat::from_rotation_y(body.yaw) * Vec3::NEG_Z;
        let brain = Brain {
            species,
            side: Side::Enemy,
            colour: 0,
            weapon: Weapon::Empty,
            body,
            health: species.health() * toughness.max(0.05),
            mind: Mind::Wander,
            quarry: None,
            cell: None,
            home: pos,
            route: Vec::new(),
            next: 0,
            came_from: None,
            replan: 0.0,
            look: rand(rng, 0.0, 0.2),
            aware: false,
            sees: false,
            following: false,
            cooldown: 0.0,
            hurt: 0.0,
            dead: false,
            dying: 0.0,
            rest: rand(rng, 0.0, 1.0),
            climb: 0.0,
            check: 1.0,
            effort: 0.0,
            progress: pos,
            focus: None,
            aim: None,
            since_attack: 10.0,
            segments: Vec::new(),
            trail: VecDeque::new(),
            up: Vec3::Y,
            ahead,
            falling: false,
            reserve: Reserve::default(),
            since_recall: 10.0,
            circle: if rng.below(2) == 0 { 1.0 } else { -1.0 },
            turn: rand(rng, TURN_ABOUT.0, TURN_ABOUT.1),
        };
        brain.with_weapon(species.weapon()).with_length(LENGTH)
    }

    /// On `side`, in its colour (one at random, on none).
    pub fn with_side(mut self, side: Side) -> Brain {
        self.side = side;
        let wild = COLORS.len() - 2;
        self.colour = match side {
            Side::Enemy => 0,
            Side::Ally => 1,
            // Something it drew at random when it was made.
            Side::None => 2 + (self.rest * 7919.0) as usize % wild,
        };
        self
    }

    /// Carrying `weapon`, if it can (nothing: what its kind carries), energy
    /// balls with a full set going round.
    pub fn with_weapon(mut self, weapon: Weapon) -> Brain {
        if self.species.can_carry() {
            self.weapon = if weapon == Weapon::Empty { self.species.weapon() } else { weapon };
        }
        self.reserve = if self.weapon == Weapon::Energy { Reserve::full(BALLS) } else { Reserve::default() };
        self
    }

    /// A centipede `n` segments long, coiled up where it is (anything else
    /// stays as it is).
    pub fn with_length(mut self, n: usize) -> Brain {
        if self.species == Species::Centipede {
            let segment = Segment { pos: self.head_point(), up: self.up, health: self.health, hurt: 0.0 };
            self.segments = vec![segment; n.max(1)];
            self.trail.clear();
        }
        self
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

    /// Carrying something to shoot or throw.
    pub fn armed(&self) -> bool {
        self.weapon != Weapon::Empty
    }

    /// Has its weapon in hand: always the gun, a javelin unless one was
    /// thrown just now (energy balls go round it instead).
    pub fn holding(&self) -> bool {
        match self.weapon {
            Weapon::Gun => true,
            Weapon::Javelin => self.since_attack > THROW_RELOAD,
            Weapon::Empty | Weapon::Energy => false,
        }
    }

    /// Something's up (a gunshot nearby): hunt `who`, unless already after
    /// someone, which goes on. True if it wasn't hunting.
    pub fn alert(&mut self, who: Who) -> bool {
        let fresh = !self.hunting();
        match fresh {
            true => self.hunt(who),
            false => self.mind = Mind::Hunt(0.0),
        }
        fresh
    }

    /// Go after `who`.
    fn hunt(&mut self, who: Who) {
        if !self.hunting() || self.quarry != Some(who) {
            self.route.clear();
            self.replan = 0.0;
        }
        self.mind = Mind::Hunt(0.0);
        self.quarry = Some(who);
        self.following = false;
    }

    /// Back to where it appeared, wandering (so the player doesn't come
    /// back to life in its arms).
    pub fn send_home(&mut self) {
        self.reset_body();
        self.cell = None;
        self.calm();
    }

    /// Standing where it appeared, on its feet.
    fn reset_body(&mut self) {
        self.body.pos = self.home;
        self.body.vel = Vec3::ZERO;
        self.trail.clear();
        (self.up, self.falling) = (Vec3::Y, false);
    }

    /// Back to wandering (or, for allies, to the player).
    pub fn calm(&mut self) {
        self.mind = Mind::Wander;
        self.quarry = None;
        self.route.clear();
        self.climb = 0.0;
        self.aware = false;
        self.sees = false;
        self.focus = None;
        self.aim = None;
    }

    /// Take `damage` (on segment `part`, for a centipede) from `by`, and go
    /// after them. True if it killed it (a centipede: the segment; the
    /// centipede comes apart in [`Brain::split`]).
    pub fn wound(&mut self, part: usize, damage: f32, by: Who) -> bool {
        if self.dead {
            return false;
        }
        self.hunt(by);
        self.hurt = 0.18;
        if self.species == Species::Centipede {
            let Some(segment) = self.segments.get_mut(part).filter(|s| s.health > 0.0) else { return false };
            segment.health -= damage;
            segment.hurt = 0.18;
            return segment.health <= 0.0;
        }
        self.health -= damage;
        if self.health <= 0.0 {
            self.dead = true;
            self.dying = 0.6;
            return true;
        }
        false
    }

    /// Where it sees from: a walker's or a ghost's eyes, a fly's middle, a
    /// centipede's head.
    pub fn eye(&self) -> Vec3 {
        match self.species {
            Species::Walker | Species::Ghost => self.body.eye(),
            Species::Fly => self.body.pos,
            Species::Centipede => self.head_point() + self.up * 0.15,
        }
    }

    /// A centipede's head, down on what it's crawling on, under where its
    /// body would be if it stood up.
    fn head_point(&self) -> Vec3 {
        self.body.pos - self.up * (HALF + RADIUS - SEGMENT)
    }

    /// A centipede's head crawling towards `goal` (None: staying put) at
    /// `speed`: over whatever it's on and up onto whatever it meets (a wall
    /// from the floor, a ceiling from a wall), round edges and down the
    /// other side; it lets go only when there's nothing to hold on to.
    pub fn crawl(&mut self, world: &mut CollisionWorld, goal: Option<Vec3>, speed: f32, dt: f32) {
        // A hit's normal, the side facing back along `dir`.
        let facing = |n: Vec3, dir: Vec3| if n.dot(dir) > 0.0 { -n } else { n };
        let h = self.head_point();
        let (mut u, mut f, mut at) = (self.up, self.ahead, h);
        if self.falling {
            self.body.vel.y = (self.body.vel.y - player::GRAVITY * dt).max(-60.0);
            let go = self.body.vel * dt;
            let reach = go + go.normalize_or_zero() * SEGMENT;
            match world.ray(h, h + reach) {
                Some(hit) => {
                    let n = facing(hit.normal, reach);
                    (at, u, self.falling) = (h + reach * hit.t + n * SEGMENT, n, false);
                    self.body.vel = Vec3::ZERO;
                }
                None => at = h + go,
            }
        } else if let Some(goal) = goal {
            // Along the surface towards it; on a wall with it on the other
            // side, up (and over).
            let d = goal - h;
            let along = d - u * d.dot(u);
            let climb = (Vec3::Y - u * u.y).try_normalize().filter(|_| u.y < 0.7 && d.dot(u) < -0.3);
            let want = climb.or(along.try_normalize()).unwrap_or(f);
            f = (f + (want - f) * (1.0 - (-8.0 * dt).exp())).normalize_or(want);
            let step = speed * dt;
            let mut ahead = f * (step + SEGMENT);
            let mut blocked = world.ray(h, h + ahead).filter(|hit| facing(hit.normal, ahead).dot(u) < 0.7);
            // From the floor, only up something wide (a wall, not a post or a
            // tree): round anything narrow, the side nearer the goal.
            let side = u.cross(f).normalize_or_zero();
            let wide = |world: &mut CollisionWorld, s: f32| {
                let from = h + side * (0.7 * s);
                world.ray(from, from + f * (step + SEGMENT + 0.6)).is_some()
            };
            if blocked.is_some() && u.y > 0.7 && !(wide(world, 1.0) && wide(world, -1.0)) {
                let s = if d.dot(side) >= 0.0 { 1.0 } else { -1.0 };
                f = side * s;
                ahead = f * (step + SEGMENT);
                blocked = None;
            }
            let next = h + f * step;
            if let Some(hit) = blocked {
                // Into a wall (or a ceiling): onto it, going on the way it was.
                let n = facing(hit.normal, ahead);
                (at, f, u) = (h + ahead * hit.t + n * SEGMENT, u, n);
            } else if let Some(hit) = world.ray(next + u * 0.1, next - u * (SEGMENT + 0.5)) {
                // Following what it's on, over bumps and slopes.
                let n = facing(hit.normal, -u);
                at = next + u * 0.1 - u * ((SEGMENT + 0.6) * hit.t) + n * SEGMENT;
                u = n;
            } else {
                // Off the edge: round it, onto the face below.
                let under = next - u * (SEGMENT + 0.3);
                let back = -f * (step + SEGMENT + 0.5);
                match world.ray(under, under + back) {
                    Some(hit) => {
                        let n = facing(hit.normal, back);
                        (at, f, u) = (under + back * hit.t + n * SEGMENT, -u, n);
                    }
                    None => {
                        (at, self.falling) = (next, true);
                        self.body.vel = f * speed;
                    }
                }
            }
        }
        // Keep heading along the surface.
        self.ahead = (f - u * f.dot(u)).try_normalize().unwrap_or(f);
        self.up = u;
        if !self.falling {
            self.body.vel = (at - h) / dt.max(1e-4);
        }
        self.body.pos = at + u * (HALF + RADIUS - SEGMENT);
        self.body.grounded = !self.falling;
        if Vec2::new(self.ahead.x, self.ahead.z).length() > 0.2 {
            self.body.yaw = (-self.ahead.x).atan2(-self.ahead.z);
        }
    }

    /// How others see it.
    pub fn target(&self, who: Who) -> Target {
        let pos = match self.species {
            Species::Centipede => self.segments.first().map_or(self.head_point(), |s| s.pos),
            _ => self.body.pos,
        };
        Target { who, side: self.side, pos, head: self.eye(), vel: self.body.vel, cell: self.cell }
    }

    /// What of it can be hit.
    pub fn hitboxes(&self, who: Who, out: &mut Vec<Hitbox>) {
        let (side, p) = (self.side, self.body.pos);
        match self.species {
            Species::Walker => out.push(Hitbox { who, part: 0, side, a: p - Vec3::Y * 0.55, b: p + Vec3::Y * 0.55, r: 0.45 }),
            Species::Ghost => out.push(Hitbox { who, part: 0, side, a: p - Vec3::Y * 0.45, b: p + Vec3::Y * 0.55, r: 0.4 }),
            Species::Fly => out.push(Hitbox { who, part: 0, side, a: p, b: p, r: 0.5 }),
            Species::Centipede => {
                let living = self.segments.iter().enumerate().filter(|(_, s)| s.health > 0.0);
                out.extend(living.map(|(k, s)| Hitbox { who, part: k, side, a: s.pos, b: s.pos, r: SEGMENT * 1.2 }));
            }
        }
    }

    /// Enemies' blows hurt as hard as the settings say; allies' as they are.
    fn strength(&self, cfg: &EnemySettings) -> f32 {
        if self.side.against_player() { cfg.strength } else { 1.0 }
    }

    /// Sees `eye` (someone's head) from its own, ahead and to the sides;
    /// walls block.
    pub fn can_see(&self, world: &mut CollisionWorld, eye: Vec3, range: f32) -> bool {
        let own = self.eye();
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

    /// The one on the other side it notices (walkers and centipedes by
    /// sight, flies by being near): the nearest, though it keeps after the
    /// one it's hunting unless another is a good deal nearer.
    fn notice(&self, s: &mut Senses, cfg: &EnemySettings) -> Option<Target> {
        let pos = self.body.pos;
        let mut best: Option<(f32, Target)> = None;
        for t in s.targets.iter().filter(|t| self.side.hostile(t.side) && Some(t.who) != s.me) {
            let mut d = pos.distance(t.pos);
            let noticed = match self.species {
                Species::Fly => d < cfg.hearing,
                _ => self.can_see(s.world, t.head, cfg.sight),
            };
            if self.quarry == Some(t.who) {
                d *= 0.7;
            }
            if noticed && best.is_none_or(|(b, _)| d < b) {
                best = Some((d, *t));
            }
        }
        best.map(|(_, t)| t)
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
        for segment in &mut self.segments {
            segment.hurt -= dt;
        }
        self.since_attack += dt;
        self.since_recall += dt;
        if self.weapon == Weapon::Energy {
            self.reserve.gather(dt, BALL_EVERY, BALLS);
        }
        let pos = self.body.pos;
        self.cell = s.level.locate(pos, self.cell).or(self.cell);

        // Look about now and then.
        if self.look <= 0.0 {
            self.look = rand(rng, 0.15, 0.25);
            let noticed = self.notice(s, cfg);
            self.aware = noticed.is_some();
            self.sees = false;
            if let Some(t) = noticed {
                self.sees = self.species != Species::Fly || s.world.clear(pos, t.pos);
                out.spotted = !self.hunting();
                self.hunt(t.who);
            }
        }
        if let Mind::Hunt(unseen) = &mut self.mind {
            *unseen = if self.aware { 0.0 } else { *unseen + dt };
            if *unseen > self.species.patience() {
                self.calm();
            }
        }
        // What it was after may be gone (killed).
        let quarry = self.quarry.filter(|_| self.hunting()).and_then(|who| s.find(who));
        if self.hunting() && quarry.is_none() {
            self.calm();
            self.look = 0.0;
        }
        self.focus = quarry.map(|q| q.head);

        let hunting = quarry.is_some();
        let (to, flat) = match quarry {
            Some(q) => (q.pos - pos, Vec2::new(q.pos.x - pos.x, q.pos.z - pos.z).length()),
            None => (Vec3::ZERO, f32::INFINITY),
        };
        let reach = self.species.reach();
        let close = flat < reach && to.y.abs() < 1.6;
        // Armed, with it in plain view: keep a distance and shoot (or throw).
        let range = match self.weapon {
            Weapon::Gun => GUN_RANGE,
            Weapon::Javelin => THROW_RANGE,
            Weapon::Energy => BALL_RANGE,
            Weapon::Empty => 0.0,
        };
        let shooting = hunting && self.sees && to.length() < range;
        // Ghosts keep their distance from what they're after while they see it.
        let kiting = self.species == Species::Ghost && hunting && self.sees && to.length() < KITE.1;
        let target = match quarry {
            Some(_) if kiting || (shooting && to.length() < STAND_OFF) => None,
            Some(q) => self.chase(s, &q, self.sees, flat),
            None if self.side == Side::Ally => self.keep_up(s),
            None => self.wander(s, rng),
        };

        let mut input = MoveInput::default();
        if let Some(goal) = target
            && !(close && !self.armed() && flat < reach * 0.75)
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
        } else if close || shooting || kiting {
            // Square up to what they're hitting (or shooting at).
            self.body.yaw = (-to.x).atan2(-to.z);
        }
        if kiting {
            self.turn -= dt;
            if self.turn <= 0.0 {
                self.circle = -self.circle;
                self.turn = rand(rng, TURN_ABOUT.0, TURN_ABOUT.1);
            }
            // Allies don't back into the player.
            let player = (self.side == Side::Ally).then(|| s.targets[0].pos);
            input.dir = self.kite(s.world, to, player);
        }
        let behind = self.following && s.targets[0].pos.distance(self.body.pos) > HURRY.0;
        let pace = if behind { HURRY.1 } else { 1.0 };
        let settings = match self.species {
            Species::Walker => PlayerSettings { walk_speed: cfg.walker_speed * pace, ..default() },
            Species::Fly => PlayerSettings { fly_speed: cfg.fly_speed * pace, ..default() },
            Species::Centipede => PlayerSettings { walk_speed: cfg.centipede_speed * pace, ..default() },
            Species::Ghost => PlayerSettings { walk_speed: cfg.ghost_speed * pace, ..default() },
        };
        if self.species == Species::Centipede {
            let goal = target.filter(|_| input.dir != Vec2::ZERO);
            self.crawl(s.world, goal, settings.walk_speed, dt);
            self.lay_segments();
        } else {
            player::step(&mut self.body, s.world, &settings, input, dt);
        }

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
                // Backed into a corner: round the other way.
                self.circle = -self.circle;
                self.replan = 0.0;
            }
            self.check = 1.0;
            self.effort = 0.0;
            self.progress = self.body.pos;
        }

        self.aim = None;
        match quarry {
            Some(q) if self.armed() => {
                if shooting {
                    self.aim = Some(q.pos);
                    if self.cooldown <= 0.0 {
                        out.attack = self.fire(s.world, &q, cfg, rng);
                    }
                } else {
                    // A moment to bring it to bear once there's a clear view.
                    self.cooldown = self.cooldown.max(DRAW);
                }
            }
            Some(q) if close => {
                if self.cooldown <= 0.0 && s.world.clear(self.body.pos, q.pos) {
                    self.cooldown = self.species.cooldown();
                    self.since_attack = 0.0;
                    let (damage, push) = (self.species.damage() * self.strength(cfg), Vec3::new(to.x, 0.0, to.z));
                    out.attack = Some(Attack::Melee { who: q.who, damage, push: push.normalize_or_zero() });
                }
            }
            // A moment's wind-up after arriving, to give a chance to react.
            _ => self.cooldown = self.cooldown.max(0.4),
        }
        // Energy balls out: called back once it has none left to throw, or
        // nothing to throw them at (and not again straight away).
        let spent = self.reserve.balls == 0 || !hunting;
        let settled = self.since_recall > 1.5 && self.since_attack > 0.6;
        if self.weapon == Weapon::Energy && self.reserve.out > 0 && spent && settled && out.attack.is_none() {
            self.since_recall = 0.0;
            out.attack = Some(Attack::Recall);
        }

        if self.body.pos.y < s.level.fall_limit() {
            self.reset_body();
            self.route.clear();
            self.cell = None;
        }
        out
    }

    /// Shoot or throw at `q`, if there's a clear shot.
    fn fire(&mut self, world: &mut CollisionWorld, q: &Target, cfg: &EnemySettings, rng: &mut Rng) -> Option<Attack> {
        let strength = self.strength(cfg);
        let (attack, period) = match self.weapon {
            Weapon::Gun => {
                let from = self.muzzle(q.pos);
                if !world.clear(from, q.pos) {
                    return None;
                }
                let dir = wobble((q.pos - from).normalize_or(Vec3::NEG_Z), SPREAD, rng);
                (Attack::Shot { from, dir, damage: GUN_DAMAGE * strength }, GUN_PERIOD)
            }
            Weapon::Javelin => {
                let origin = self.hand(q.pos);
                let vel = aim_throw(origin, q.pos, q.vel, THROW_SPEED, THROW_GRAVITY)?;
                let vel = wobble(vel / THROW_SPEED, SPREAD, rng) * THROW_SPEED;
                let throw = Throw { origin, vel, gravity: THROW_GRAVITY };
                (Attack::Throw { throw, damage: JAVELIN_DAMAGE * strength }, JAVELIN_PERIOD)
            }
            Weapon::Energy => {
                // The ball going round nearest that way, at where it will be.
                let from = energy::throw_from(self.species, self.body.pos, q.pos);
                let at = q.pos + q.vel * (from.distance(q.pos) / BALL_SPEED);
                if !world.clear(from, q.pos) || !self.reserve.take() {
                    return None;
                }
                let vel = wobble((at - from).normalize_or(Vec3::NEG_Z), SPREAD, rng) * BALL_SPEED;
                (Attack::Ball { from, vel, damage: BALL_DAMAGE * strength }, BALL_PERIOD)
            }
            Weapon::Empty => return None,
        };
        self.cooldown = period * rand(rng, 0.85, 1.15);
        self.since_attack = 0.0;
        Some(attack)
    }

    /// Where its gun's muzzle is, held up at `target`.
    pub fn muzzle(&self, target: Vec3) -> Vec3 {
        match self.species {
            Species::Walker => models::walker_muzzle(self.body.pos, self.body.yaw, target),
            species => models::float_muzzle(self.body.pos, models::float_hold(species, self.body.yaw), target),
        }
    }

    /// Where it holds a javelin to throw at `target`.
    fn hand(&self, target: Vec3) -> Vec3 {
        match self.species {
            Species::Walker => models::walker_hand(self.body.pos, self.body.yaw, target),
            species => self.body.pos + models::float_hold(species, self.body.yaw),
        }
    }

    /// A ghost's way about what it's after (`to` it), keeping its distance:
    /// backing off when it's too near, else circling it, whichever way is
    /// clear of walls (and not into `player`, if given) nearest that. As
    /// input, facing it.
    fn kite(&mut self, world: &mut CollisionWorld, to: Vec3, player: Option<Vec3>) -> Vec2 {
        let toward = Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::NEG_Z);
        let around = Vec3::new(-toward.z, 0.0, toward.x) * self.circle;
        let want = if Vec2::new(to.x, to.z).length() < KITE.0 { (around * 0.5 - toward).normalize() } else { around };
        let from = self.body.pos;
        let room = |at: Vec3| player.is_none_or(|p| at.distance(p) > 2.5 || at.distance(p) > from.distance(p));
        let clear = [0.0f32, 0.6, -0.6, 1.2, -1.2, 1.8, -1.8, 2.4, -2.4]
            .into_iter()
            .map(|a| Quat::from_rotation_y(a * self.circle) * want)
            .find(|way| room(from + *way * 1.5) && world.clear(from, from + *way * 1.5));
        let Some(way) = clear else {
            // Hemmed in: try the other way round.
            self.circle = -self.circle;
            return Vec2::ZERO;
        };
        let local = Quat::from_rotation_y(-self.body.yaw) * way;
        Vec2::new(local.x, -local.z)
    }

    /// Where to go after `t`: straight at it in plain view (`sees`), over
    /// whatever is in the way (flies under open sky), or through the maze.
    fn chase(&mut self, s: &mut Senses, t: &Target, sees: bool, flat: f32) -> Option<Vec3> {
        // Flies go for the face, where they can be seen (and shot).
        let face = match self.species {
            Species::Fly => t.head - Vec3::Y * 0.3,
            _ => t.pos,
        };
        if sees {
            self.climb = 0.0;
            self.route.clear();
            return Some(face);
        }
        if self.species == Species::Fly && s.open_sky && self.climb < 30.0 {
            // Over whatever is in the way: up above them, then down.
            if flat < 1.5 {
                return Some(face);
            }
            let high = (t.pos.y + 3.0 + self.climb).max(self.body.pos.y);
            return Some(Vec3::new(t.pos.x, high, t.pos.z));
        }
        // Through the maze to their cell.
        if self.replan <= 0.0 || self.route.is_empty() {
            self.replan = 1.0;
            self.route.clear();
            self.next = 0;
            if let (Some(from), Some(to)) = (self.cell, t.cell) {
                let path = s.level.path(from, to);
                let lift = self.lift(s);
                self.route = s.level.route_points(&path).into_iter().skip(1).map(|p| p + lift).collect();
            }
        }
        self.next_point().or(Some(t.pos))
    }

    /// Allies with no one to fight keep near the player: they set off after
    /// them once they're far or out of sight, and stop near (None: stay).
    fn keep_up(&mut self, s: &mut Senses) -> Option<Vec3> {
        let leader = s.targets[0];
        let d = leader.pos - self.body.pos;
        let flat = Vec2::new(d.x, d.z).length();
        let sees = s.world.clear(self.eye(), leader.head);
        let near = if self.following { FOLLOW.1 } else { FOLLOW.0 };
        if sees && flat < near && d.y.abs() < 2.5 {
            self.following = false;
            self.route.clear();
            return None;
        }
        self.following = true;
        self.chase(s, &leader, sees, flat)
    }

    /// Where to go while wandering (None: stay put).
    fn wander(&mut self, s: &mut Senses, rng: &mut Rng) -> Option<Vec3> {
        if let Some(p) = self.next_point() {
            return Some(p);
        }
        if !self.route.is_empty() {
            // Arrived: a breather before moving on.
            self.route.clear();
            self.rest = match self.species {
                Species::Fly => rand(rng, 0.0, 0.6),
                _ => rand(rng, 0.3, 2.0),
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
                return self.next_point();
            }
        }
        let mut options = s.level.neighbours(cell);
        if self.species != Species::Fly {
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
        self.next_point()
    }

    fn lift(&self, s: &Senses) -> Vec3 {
        match self.species {
            Species::Fly => Vec3::Y * s.hover,
            _ => Vec3::ZERO,
        }
    }

    /// The next point of the route not reached yet.
    fn next_point(&mut self) -> Option<Vec3> {
        while let Some(&p) = self.route.get(self.next) {
            let d = p - self.body.pos;
            let reached = match self.species {
                Species::Fly => d.length() < 0.9,
                _ => Vec2::new(d.x, d.z).length() < 0.6,
            };
            if !reached {
                return Some(p);
            }
            self.next += 1;
        }
        None
    }

    /// A centipede's segments, strung out [`SPACING`] apart behind the head
    /// along where it has been (those there isn't trail enough for yet still
    /// coiled up at its end).
    fn lay_segments(&mut self) {
        let head = self.head_point();
        if self.trail.front().is_none_or(|(p, _)| p.distance(head) > TRAIL_STEP) {
            self.trail.push_front((head, self.up));
        }
        let n = self.segments.len();
        if n == 0 {
            return;
        }
        (self.segments[0].pos, self.segments[0].up) = (head, self.up);
        let (mut k, mut gone, mut from, mut used) = (1, 0.0, (head, self.up), 0);
        for (i, &(p, up)) in self.trail.iter().enumerate() {
            if k >= n {
                break;
            }
            let len = from.0.distance(p);
            while k < n && gone + len >= k as f32 * SPACING {
                let f = if len > 1e-6 { (k as f32 * SPACING - gone) / len } else { 1.0 };
                self.segments[k].pos = from.0.lerp(p, f);
                self.segments[k].up = from.1.lerp(up, f).normalize_or(Vec3::Y);
                k += 1;
            }
            (gone, from, used) = (gone + len, (p, up), i + 1);
        }
        for segment in &mut self.segments[k..] {
            (segment.pos, segment.up) = from;
        }
        // A little more than the body needs.
        self.trail.truncate(used + 2);
    }

    /// A centipede with dead segments comes apart: it keeps those in front of
    /// the first dead one (none, if that's the head: then it's dead), and
    /// each run of living ones behind goes on as a centipede of its own,
    /// returned.
    pub fn split(&mut self, rng: &mut Rng) -> Vec<Brain> {
        let Some(first) = self.segments.iter().position(|s| s.health <= 0.0) else { return Vec::new() };
        let rest = self.segments.split_off(first);
        if self.segments.is_empty() {
            self.dead = true;
            self.dying = 0.0;
        }
        rest.split(|s| s.health <= 0.0).filter(|run| !run.is_empty()).map(|run| self.piece(run, rng)).collect()
    }

    /// A centipede of `run`, segments that were behind this one's head: on
    /// the same side, after the same one, the way they were going.
    fn piece(&self, run: &[Segment], rng: &mut Rng) -> Brain {
        let (head, up) = (run[0].pos, run[0].up);
        let mut b = Brain::new(Species::Centipede, head + up * (HALF + RADIUS - SEGMENT), 1.0, rng);
        b.up = up;
        (b.side, b.colour, b.health) = (self.side, self.colour, self.health);
        (b.mind, b.quarry, b.cell) = (self.mind, self.quarry, self.cell);
        (b.aware, b.sees) = (self.aware, self.sees);
        b.segments = run.to_vec();
        b.trail = run[1..].iter().map(|s| (s.pos, s.up)).collect();
        if let Some(behind) = run.get(1) {
            b.ahead = (head - behind.pos - up * (head - behind.pos).dot(up)).normalize_or(self.ahead);
        }
        b.body.yaw = match run.get(1) {
            Some(behind) => (behind.pos.x - head.x).atan2(behind.pos.z - head.z),
            None => self.body.yaw,
        };
        b
    }
}

// ---------------------------------------------------------------------------
// ECS side

#[derive(Component)]
pub struct Creature {
    pub brain: Brain,
    /// The billboards showing it, children of it so a 3D model can stand in:
    /// one, or one for each of a centipede's segments.
    pub sprites: Vec<Entity>,
    /// Time left of the swing after hitting someone.
    pub swing: f32,
    /// Which frame each sprite shows.
    frames: Vec<usize>,
    anim: f32,
    /// Far-away creatures think every fourth frame; this staggers them.
    lod: u32,
    saved: f32,
    /// A fly's looping buzz, and whether it's the hunting one.
    buzz: Option<(Entity, bool)>,
}

#[derive(Component)]
struct Buzz;

/// A billboard of a [`Creature`].
#[derive(Component)]
pub struct CreatureSprite;

/// Creature updates, attacks included; the cubes, then the player's weapons,
/// come after them.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CreatureSet;

#[derive(Resource)]
pub struct CreatureAssets {
    /// Per species.
    quad: [Handle<Mesh>; 4],
    /// Per colour, then species: two frames of moving, and hurt (a
    /// centipede's head; a ghost's frames tinted red, its drawing having
    /// no other).
    looks: Vec<[[Handle<StandardMaterial>; 3]; 4]>,
    /// Per colour: the segments of a centipede behind the head.
    segment: Vec<[Handle<StandardMaterial>; 3]>,
    /// Walkers', flies' (centipedes sound like walkers, higher; ghosts,
    /// lower).
    spotted: [Handle<AudioSource>; 2],
    hurt: [Handle<AudioSource>; 2],
    /// Flies: idle, hunting.
    buzz: [Handle<AudioSource>; 2],
    gun: Handle<AudioSource>,
}

impl CreatureAssets {
    /// A creature of `species` crying out as it's hurt at `pos`.
    pub fn hurt_sound(&self, species: Species, pos: Vec3) -> impl Bundle {
        cry(&self.hurt, species, pos, 1.0)
    }
}

/// Randomness for the creatures, reseeded with each world.
#[derive(Resource)]
pub struct CreatureRng(pub Rng);

/// Attacks made this frame, carried out once everyone has moved: by whom,
/// for which side.
#[derive(Resource, Default)]
struct Attacks(Vec<(Entity, Side, Attack)>);

pub struct CreaturePlugin;

impl Plugin for CreaturePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(EnemySettings::default())
            .insert_resource(CreatureRng(Rng::new(1)))
            .init_resource::<Attacks>()
            .add_systems(Startup, load)
            .add_systems(
                Update,
                (populate.run_if(resource_exists_and_changed::<CurrentWorld>), think, attack, animate)
                    .chain()
                    .after(PlayerSet)
                    .in_set(CreatureSet),
            )
            .add_systems(Update, pause_buzz);
    }
}

/// Walkers' and flies' sprites as drawn: two frames of moving, and hurt.
const SPRITES: [[&[u8]; 3]; 2] = [
    [
        include_bytes!("../assets/entities/walker_1.png"),
        include_bytes!("../assets/entities/walker_2.png"),
        include_bytes!("../assets/entities/walker_hurt.png"),
    ],
    [
        include_bytes!("../assets/entities/fly_1.png"),
        include_bytes!("../assets/entities/fly_2.png"),
        include_bytes!("../assets/entities/fly_hurt.png"),
    ],
];

/// A ghost's sprites as drawn: two frames of its tail flicking.
const GHOST: [&[u8]; 2] =
    [include_bytes!("../assets/entities/ghost_1.png"), include_bytes!("../assets/entities/ghost_2.png")];

/// A walker's or a fly's sprite (a PNG) in colour `colour` (of [`COLORS`]):
/// allies' are blue, as bright as the enemies' red, and so on.
fn sprite_image(png: &[u8], colour: usize) -> Image {
    let mut image = Image::from_buffer(
        png,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::nearest(),
        RenderAssetUsages::default(),
    )
    .expect("creature sprites are PNGs");
    let rgba = image.texture_descriptor.format == TextureFormat::Rgba8UnormSrgb;
    if colour != 0
        && rgba
        && let Some(data) = &mut image.data
    {
        let luma = |c: [u8; 3]| 0.3 * c[0] as f32 + 0.59 * c[1] as f32 + 0.11 * c[2] as f32;
        let base = luma(COLORS[0]);
        for px in data.as_chunks_mut::<4>().0 {
            let l = luma([px[0], px[1], px[2]]) / base;
            for (c, to) in px.iter_mut().zip(COLORS[colour]) {
                *c = (to as f32 * l).min(255.0) as u8;
            }
        }
    }
    image
}

/// A 32×32 sprite in `color` wherever `inside` says (x right and y down, in
/// pixels), clear elsewhere.
fn drawn(color: [u8; 3], inside: impl Fn(f32, f32) -> bool) -> Image {
    let mut data = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32 {
        for x in 0..32 {
            let on = inside(x as f32 + 0.5, y as f32 + 0.5);
            data.extend(if on { [color[0], color[1], color[2], 255] } else { [0; 4] });
        }
    }
    let size = Extent3d { width: 32, height: 32, depth_or_array_layers: 1 };
    let mut image =
        Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
    image.sampler = ImageSampler::nearest();
    image
}

/// Within `w` of the line from `a` to `b`.
fn on_line(x: f32, y: f32, a: (f32, f32), b: (f32, f32), w: f32) -> bool {
    let (p, a, b) = (Vec2::new(x, y), Vec2::from(a), Vec2::from(b));
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + ab * t) <= w
}

/// A centipede's sprite, its `head` or a segment behind, in `color`: its
/// pair of legs one way (frame 0) or the other (1), or a splat (2, hurt).
fn centipede_sprite(head: bool, frame: usize, color: [u8; 3]) -> Image {
    drawn(color, |x, y| {
        let (dx, dy) = (x - 16.0, y - 16.0);
        if frame == 2 {
            // Spattered: a blob with ragged points.
            let a = dy.atan2(dx);
            let r = 6.5 + 5.5 * (4.5 * a + 0.7).sin().abs().powf(3.0) + 1.5 * (7.0 * a).cos();
            return dx.hypot(dy) <= r;
        }
        let body = (dx / 9.5).powi(2) + ((dy + if head { 1.0 } else { 0.0 }) / 8.0).powi(2) <= 1.0;
        // Legs out to each side and down, knees up on one side and down on
        // the other, then the other way about.
        let legs = [-1.0f32, 1.0].into_iter().any(|side| {
            let up = if (side > 0.0) == (frame == 0) { -2.5 } else { 1.5 };
            let (hip, knee) = ((16.0 + 7.0 * side, 18.0), (16.0 + 12.5 * side, 16.5 + up));
            let foot = (16.0 + 14.5 * side, 25.0 + up * 0.4);
            on_line(x, y, hip, knee, 1.1) || on_line(x, y, knee, foot, 0.9)
        });
        if !head {
            return body || legs;
        }
        let eyes = [-3.5f32, 3.5].into_iter().any(|ex| Vec2::new(dx - ex, dy + 2.5).length() < 1.7);
        let feelers = [-1.0f32, 1.0].into_iter().any(|side| {
            let (root, bend, tip) = ((16.0 + 3.5 * side, 8.5), (16.0 + 7.0 * side, 4.0), (16.0 + 10.5 * side, 2.0));
            on_line(x, y, root, bend, 0.8) || on_line(x, y, bend, tip, 0.7)
        });
        let jaws = [-1.0f32, 1.0].into_iter().any(|side| {
            on_line(x, y, (16.0 + 4.5 * side, 21.0), (16.0 + 2.0 * side, 26.5), 1.1)
        });
        (body && !eyes) || legs || feelers || jaws
    })
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let sprite = |image: Handle<Image>, tint: Color| StandardMaterial {
        base_color: tint,
        base_color_texture: Some(image),
        alpha_mode: AlphaMode::Mask(0.5),
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    // Ghosts as they're drawn, either side (so no telling them apart), red
    // when hurt.
    let [one, two] = GHOST.map(|png| images.add(sprite_image(png, 0)));
    let ghost = [(&one, Color::WHITE), (&two, Color::WHITE), (&one, Color::srgb(1.0, 0.35, 0.35))]
        .map(|(image, tint)| materials.add(sprite(image.clone(), tint)));
    let mut look = |image: Image| materials.add(sprite(images.add(image), Color::WHITE));
    let looks = (0..COLORS.len())
        .map(|colour| {
            let [walker, fly] = SPRITES.map(|frames| frames.map(|png| look(sprite_image(png, colour))));
            let head = [0, 1, 2].map(|frame| look(centipede_sprite(true, frame, COLORS[colour])));
            [walker, fly, head, ghost.clone()]
        })
        .collect();
    let segment = (0..COLORS.len()).map(|c| [0, 1, 2].map(|frame| look(centipede_sprite(false, frame, COLORS[c])))).collect();
    let sfx = |name: &str| server.load(format!("sfx/{name}.ogg"));
    commands.insert_resource(CreatureAssets {
        quad: [1.8, 0.95, 0.9, 1.6].map(|size| meshes.add(Rectangle::new(size, size))),
        looks,
        segment,
        spotted: [sfx("walker_target"), sfx("fly_target")],
        hurt: [sfx("walker_hurt"), sfx("fly_hurt")],
        buzz: [sfx("fly_idle"), sfx("fly_pursuit")],
        gun: sfx("gun_fire"),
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

/// A creature of `species` crying out at `pos`: one of `sounds` (walkers',
/// flies'; centipedes squeak like walkers, ghosts moan like them).
fn cry(sounds: &[Handle<AudioSource>; 2], species: Species, pos: Vec3, volume: f32) -> impl Bundle {
    let (k, speed) = match species {
        Species::Walker => (0, 1.0),
        Species::Fly => (1, 1.0),
        Species::Centipede => (0, 1.7),
        Species::Ghost => (0, 0.7),
    };
    (
        AudioPlayer::new(sounds[k].clone()),
        PlaybackSettings::DESPAWN.with_spatial(true).with_volume(Volume::Linear(volume)).with_speed(speed),
        Transform::from_translation(pos),
    )
}

fn buzz(commands: &mut Commands, assets: &CreatureAssets, parent: Entity, hunting: bool) -> Entity {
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

/// Put a creature thinking with `brain` into the world.
pub fn spawn(commands: &mut Commands, assets: &CreatureAssets, brain: Brain, rng: &mut Rng) -> Entity {
    let (side, k) = (brain.colour, brain.species as usize);
    let pos = brain.body.pos;
    let entity = commands.spawn((MazeEntity, Transform::from_translation(pos), Visibility::default())).id();
    let at: Vec<Vec3> = match brain.species {
        Species::Centipede => brain.segments.iter().map(|s| s.pos - pos).collect(),
        _ => vec![Vec3::ZERO],
    };
    let sprites = at
        .iter()
        .enumerate()
        .map(|(i, at)| {
            let look = if i == 0 { &assets.looks[side][k][0] } else { &assets.segment[side][0] };
            let sprite = (CreatureSprite, Mesh3d(assets.quad[k].clone()), MeshMaterial3d(look.clone()));
            commands.spawn((sprite, Transform::from_translation(*at), ChildOf(entity))).id()
        })
        .collect();
    let sound = (brain.species == Species::Fly).then(|| (buzz(commands, assets, entity, false), false));
    let (anim, lod) = (rand(rng, 0.0, 1.0), rng.below(4) as u32);
    let frames = vec![0; at.len()];
    commands.entity(entity).insert(Creature { brain, sprites, swing: 0.0, frames, anim, lod, saved: 0.0, buzz: sound });
    entity
}

/// Scatter the enemies through a newly generated world, away from the start.
fn populate(
    mut commands: Commands,
    current: Res<CurrentWorld>,
    settings: Res<EnemySettings>,
    assets: Res<CreatureAssets>,
    mut rng: ResMut<CreatureRng>,
) {
    rng.0 = Rng::new(current.settings.seed ^ 0x0E4E_31E5);
    let cells = current.spawn_cells();
    if cells.is_empty() {
        return;
    }
    let rng = &mut rng.0;
    let s = &*settings;
    let kinds = [(Species::Walker, s.walkers), (Species::Fly, s.flies), (Species::Centipede, s.centipedes)];
    for (species, count) in kinds.into_iter().chain([(Species::Ghost, s.ghosts)]) {
        for _ in 0..count {
            let c = cells[rng.below(cells.len())];
            let jitter = Vec3::new(rand(rng, -0.8, 0.8), 0.0, rand(rng, -0.8, 0.8));
            let pos = match species {
                Species::Fly => current.cell_eye(c) + Vec3::Y * rand(rng, 0.0, 1.0),
                _ => current.cell_eye(c) - Vec3::Y * player::EYE,
            };
            // Some armed (ghosts all are, with their own).
            let weapon = match rand(rng, 0.0, 1.0) < s.armed {
                true if rng.below(2) == 0 => Weapon::Gun,
                true => Weapon::Javelin,
                false => Weapon::Empty,
            };
            let brain = Brain::new(species, pos + jitter, s.toughness, rng).with_weapon(weapon);
            spawn(&mut commands, &assets, brain.with_length(s.centipede_length as usize), rng);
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
    player: Res<Player>,
    mut rng: ResMut<CreatureRng>,
    assets: Res<CreatureAssets>,
    mut attacks: ResMut<Attacks>,
    balls: Query<&Ball>,
    mut creatures: Query<(Entity, &mut Creature, &mut Transform)>,
    mut frame: Local<u32>,
) {
    let Some(current) = current else { return };
    if !game.playing() {
        return;
    }
    *frame = frame.wrapping_add(1);
    let dt = time.delta_secs().min(0.05);
    let mut senses = Senses::new(&mut world, &current, &player, tracker.cell);
    let living = creatures.iter().filter(|(_, c, _)| c.brain.alive());
    senses.targets.extend(living.map(|(e, c, _)| c.brain.target(Who::Creature(e))));
    for (entity, mut c, mut tf) in &mut creatures {
        senses.me = Some(Who::Creature(entity));
        if c.brain.weapon == Weapon::Energy {
            c.brain.reserve.out = balls.iter().filter(|b| b.owned_by(Who::Creature(entity))).count() as u32;
        }
        c.saved += dt;
        let far = c.brain.body.pos.distance_squared(player.pos) > 70.0 * 70.0;
        if far && !(*frame + c.lod).is_multiple_of(4) {
            continue;
        }
        let step = c.saved.min(0.1);
        c.saved = 0.0;
        let out = c.brain.think(&mut senses, &settings, &mut rng.0, step);
        let pos = c.brain.body.pos;
        if out.spotted {
            commands.spawn(cry(&assets.spotted, c.brain.species, pos, 0.9));
        }
        if let Some(attack) = out.attack {
            if matches!(attack, Attack::Melee { .. }) {
                c.swing = 0.35;
            }
            attacks.0.push((entity, c.brain.side, attack));
        }
        // Flies change their tune when they start or stop hunting, and go
        // quiet when they die.
        let hunting = c.brain.hunting();
        if let Some((sound, was)) = c.buzz {
            if !c.brain.alive() {
                commands.entity(sound).despawn();
                c.buzz = None;
            } else if was != hunting {
                commands.entity(sound).despawn();
                c.buzz = Some((buzz(&mut commands, &assets, entity, hunting), hunting));
            }
        }
        tf.translation = pos;
    }

    // Keep creatures from piling into each other or the player.
    let bodies: Vec<(Entity, Vec3)> =
        creatures.iter().filter(|(_, c, _)| c.brain.alive()).map(|(id, c, _)| (id, c.brain.body.pos)).collect();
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
            && let Ok((_, mut c, mut tf)) = creatures.get_mut(*id)
        {
            c.brain.body.pos += m;
            tf.translation = c.brain.body.pos;
        }
    }
}

/// This frame's attacks, now that everyone has moved: blows land, shots fly
/// (and stop at the first one not on the shooter's side they meet, or a
/// wall), javelins and energy balls are thrown, and balls called back.
#[allow(clippy::too_many_arguments)]
fn attack(
    mut commands: Commands,
    mut attacks: ResMut<Attacks>,
    mut world: ResMut<CollisionWorld>,
    mut player: ResMut<Player>,
    mut combat: ResMut<Combat>,
    mut effects: ResMut<Effects>,
    mut cubes: ResMut<Cubes>,
    assets: Res<CreatureAssets>,
    look: Option<Res<JavelinLook>>,
    energy_assets: Option<Res<EnergyAssets>>,
    mut balls: Query<&mut Ball>,
    mut creatures: Query<(Entity, &mut Creature)>,
) {
    if attacks.0.is_empty() {
        return;
    }
    let mut boxes = vec![Hitbox::player(&player)];
    for (e, c) in &creatures {
        if c.brain.alive() {
            c.brain.hitboxes(Who::Creature(e), &mut boxes);
        }
    }
    let mut push = Vec3::ZERO;
    for (by, side, attack) in std::mem::take(&mut attacks.0) {
        let (hit, damage, shove) = match attack {
            Attack::Melee { who, damage, push } => ((who, 0), damage, Some(push)),
            Attack::Shot { from, dir, damage } => {
                commands.spawn(sound_at(&assets.gun, from, 0.55));
                let by_side = (side, Who::Creature(by));
                let (end, hit) = combat::shoot(&mut world, &mut cubes, &mut effects, &boxes, by_side, from, dir, damage);
                effects.tracer(from, end);
                let Some(h) = hit else { continue };
                ((h.who, h.part), damage, None)
            }
            Attack::Throw { throw, damage } => {
                if let Some(look) = &look {
                    javelin::launch(&mut commands, look, throw, Owner { by: Who::Creature(by), side, damage });
                }
                continue;
            }
            Attack::Ball { from, vel, damage } => {
                if let Some(assets) = &energy_assets {
                    energy::launch(&mut commands, assets, from, vel, Owner { by: Who::Creature(by), side, damage });
                }
                continue;
            }
            Attack::Recall => {
                for mut ball in balls.iter_mut().filter(|b| b.owned_by(Who::Creature(by))) {
                    ball.call_back();
                }
                continue;
            }
        };
        match hit {
            (Who::Player, _) => {
                combat.hurt(damage);
                push += shove.unwrap_or(Vec3::ZERO);
            }
            (Who::Creature(e), part) => {
                if let Ok((_, mut c)) = creatures.get_mut(e) {
                    let b = &mut c.brain;
                    b.wound(part, damage, Who::Creature(by));
                    b.body.vel += shove.unwrap_or(Vec3::ZERO) * 3.0;
                    commands.spawn(assets.hurt_sound(b.species, b.body.pos));
                }
            }
        }
    }
    if push != Vec3::ZERO {
        player.vel += push.normalize() * 5.0;
    }
}

/// Centipedes that lost segments come apart (see [`Brain::split`]), with a
/// splash where each one was; the pieces go on as centipedes of their own
/// (still counted as spawned, if the one they came from was).
pub fn split_centipedes(
    mut commands: Commands,
    assets: Option<Res<CreatureAssets>>,
    mut rng: ResMut<CreatureRng>,
    mut effects: ResMut<Effects>,
    mut creatures: Query<(&mut Creature, Option<&Spawned>)>,
) {
    let Some(assets) = assets else { return };
    for (mut c, spawned) in &mut creatures {
        let c = &mut *c;
        if c.brain.species != Species::Centipede || !c.brain.alive() {
            continue;
        }
        let side = c.brain.side;
        let mut lost = false;
        for segment in c.brain.segments.iter().filter(|s| s.health <= 0.0) {
            lost = true;
            for (normal, dir) in [(Vec3::Y, Vec3::NEG_Y), (Vec3::NEG_Y, Vec3::Y)] {
                effects.impact(segment.pos, normal, dir, Struck::Creature(side), false);
            }
        }
        if !lost {
            continue;
        }
        for piece in c.brain.split(&mut rng.0) {
            let e = spawn(&mut commands, &assets, piece, &mut rng.0);
            if let Some(s) = spawned {
                commands.entity(e).insert(Spawned(s.0));
            }
        }
        let keep = c.brain.segments.len();
        for sprite in c.sprites.drain(keep.min(c.sprites.len())..) {
            commands.entity(sprite).despawn();
        }
        c.frames.truncate(keep);
    }
}

/// Sprites: face the camera, flap or step, flinch, splat; a centipede's
/// where its segments are, their legs going.
fn animate(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<CreatureAssets>,
    cameras: Query<&Transform, (With<MainCamera>, Without<CreatureSprite>)>,
    mut creatures: Query<(Entity, &mut Creature)>,
    mut sprites: Query<(&mut Transform, &mut MeshMaterial3d<StandardMaterial>), With<CreatureSprite>>,
) {
    let Ok(camera) = cameras.single() else { return };
    let (yaw, _, _) = camera.rotation.to_euler(EulerRot::YXZ);
    let dt = time.delta_secs();
    for (entity, mut c) in &mut creatures {
        let c = &mut *c;
        c.swing = (c.swing - dt).max(0.0);
        let b = &c.brain;
        if b.gone() {
            commands.entity(entity).despawn();
            continue;
        }
        c.anim += dt;
        let (side, species) = (b.colour, b.species);
        let moving = Vec2::new(b.body.vel.x, b.body.vel.z).length() > 0.3;
        if species == Species::Centipede {
            // Up walls too.
            let moving = b.body.vel.length() > 0.3;
            for (k, (&sprite, segment)) in c.sprites.iter().zip(&b.segments).enumerate() {
                let Ok((mut tf, mut material)) = sprites.get_mut(sprite) else { continue };
                // The legs ripple down the body.
                let frame = match (segment.hurt > 0.0, moving) {
                    (true, _) => 2,
                    (false, true) => (c.anim * 7.0 + k as f32 * 0.5) as usize % 2,
                    (false, false) => 0,
                };
                if frame != c.frames[k] {
                    let looks = if k == 0 { &assets.looks[side][2] } else { &assets.segment[side] };
                    material.0 = looks[frame].clone();
                    c.frames[k] = frame;
                }
                tf.translation = segment.pos - b.body.pos;
                tf.rotation = camera.rotation;
            }
            continue;
        }
        let Some(Ok((mut tf, mut material))) = c.sprites.first().map(|s| sprites.get_mut(*s)) else { continue };
        let flinch = b.hurt > 0.0 || !b.alive();
        let splat = (!b.alive()).then(|| 1.0 + 0.6 * (1.0 - b.dying / 0.6).clamp(0.0, 1.0));
        let frame = match (flinch, species) {
            (true, _) => 2,
            (false, Species::Walker) if moving => (c.anim * 4.5) as usize % 2,
            (false, Species::Walker) => 0,
            // The tail flicking.
            (false, Species::Ghost) => (c.anim * 3.0) as usize % 2,
            (false, _) => (c.anim * 9.0) as usize % 2,
        };
        if frame != c.frames[0] {
            material.0 = assets.looks[side][species as usize][frame].clone();
            c.frames[0] = frame;
        }
        tf.rotation = match species {
            Species::Walker | Species::Ghost => Quat::from_rotation_y(yaw),
            _ => camera.rotation,
        };
        tf.scale = Vec3::splat(splat.unwrap_or(1.0));
        // Ghosts float.
        if species == Species::Ghost {
            tf.translation.y = 0.06 * (2.2 * c.anim).sin();
        }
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
    use std::f32::consts::{FRAC_PI_2, PI};

    use super::*;
    use crate::build::{self, BuildParams};
    use crate::geometry::{self, Tiling};
    use crate::maze::Maze;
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

    fn melee(out: &Outcome) -> bool {
        matches!(out.attack, Some(Attack::Melee { .. }))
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
            if melee(&out) {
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
                brain.alert(Who::Player);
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
            brain.alert(Who::Player);
            let (hit, top) = run(&current, &mut world, &mut brain, to, 12.0);
            assert!(hit.is_some(), "never reached the player from {from} to {to}");
            assert!(top < 3.0, "went through the ceiling (top {top})");
        }
    }

    #[test]
    fn wounds_kill() {
        let mut rng = Rng::new(1);
        let mut brain = Brain::new(Species::Fly, Vec3::ZERO, 1.0, &mut rng);
        assert!(!brain.wound(0, 25.0, Who::Player) && brain.hunting() && brain.alive());
        assert_eq!(brain.quarry, Some(Who::Player));
        assert!(brain.wound(0, 25.0, Who::Player) && !brain.alive() && !brain.gone());
        assert!(!brain.wound(0, 25.0, Who::Player), "died twice");
    }

    /// Someone standing in `cell` on `side`, as a creature would be seen.
    fn creature_at(current: &CurrentWorld, cell: u32, side: Side, id: u32) -> Target {
        let p = standing(current, cell);
        let who = Who::Creature(Entity::from_raw_u32(id).unwrap());
        Target { who, side, pos: p.pos, head: p.eye(), vel: Vec3::ZERO, cell: Some(cell) }
    }

    #[test]
    fn allies_keep_near_the_player_and_go_for_enemies() {
        let (current, mut world) = maze_world(false, 2);
        let pairs = round_the_corner(&current, &mut world);
        let (from, to) = pairs[pairs.len() / 2];
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(5);
        let player = standing(&current, to);
        // Out of sight of the player, it finds its way to them and stops
        // close by, without attacking them.
        let mut ally = Brain::new(Species::Walker, standing(&current, from).pos, 1.0, &mut rng).with_side(Side::Ally);
        for _ in 0..(20.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, Some(to));
            let out = ally.think(&mut senses, &cfg, &mut rng, DT);
            assert!(out.attack.is_none(), "an ally attacked the player");
        }
        let d = ally.body.pos - player.pos;
        assert!(Vec2::new(d.x, d.z).length() < FOLLOW.0, "ended up {d} from the player");
        assert!(!ally.hunting());
        // An enemy in view: it goes for that and hits it.
        let (a, b, _) = neighbours(&current, true).into_iter().find(|n| n.0 == to || n.1 == to).unwrap();
        let there = if a == to { b } else { a };
        let enemy = creature_at(&current, there, Side::Enemy, 7);
        let d = enemy.pos - ally.body.pos;
        ally.body.yaw = (-d.x).atan2(-d.z);
        let mut struck = false;
        for _ in 0..(10.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, Some(to));
            senses.targets.push(enemy);
            let out = ally.think(&mut senses, &cfg, &mut rng, DT);
            if let Some(Attack::Melee { who, .. }) = out.attack {
                assert_eq!(who, enemy.who, "hit the wrong one");
                struck = true;
                break;
            }
        }
        assert!(struck, "never went for the enemy (hunting {:?})", ally.quarry);
    }

    #[test]
    fn enemies_go_for_the_nearest_of_the_player_and_allies() {
        let (current, mut world) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(6);
        // After the player, a cell off, it comes across an ally close by (and
        // another enemy, closer still, which is no one to go after).
        let (a, b, _) = neighbours(&current, true)[3];
        let player = standing(&current, b);
        let start = standing(&current, a).pos;
        let across = (player.pos - start).normalize();
        let near = |k: u32, side: Side, at: Vec3| {
            Target { pos: at, head: at + Vec3::Y * player::EYE, ..creature_at(&current, a, side, k) }
        };
        let ally = near(3, Side::Ally, start + across.cross(Vec3::Y) * 1.6);
        let friend = near(4, Side::Enemy, start - across.cross(Vec3::Y) * 1.0);
        let mut enemy = Brain::new(Species::Walker, start, 1.0, &mut rng);
        enemy.alert(Who::Player);
        let mut hit = None;
        for _ in 0..(8.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, Some(b));
            senses.targets.extend([ally, friend]);
            if let Some(Attack::Melee { who, .. }) = enemy.think(&mut senses, &cfg, &mut rng, DT).attack {
                hit = Some(who);
                break;
            }
        }
        assert_eq!(hit, Some(ally.who));
    }

    #[test]
    fn those_on_no_side_go_for_anyone_but_themselves() {
        let (current, mut world) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(6);
        // Out of the player's sight, another on no side and an enemy close
        // by: it goes for the nearest, whichever side, and never itself.
        let (a, b, _) = neighbours(&current, true)[3];
        let player = standing(&current, b);
        let start = standing(&current, a).pos;
        let across = (player.pos - start).normalize().cross(Vec3::Y);
        let at = |k: u32, side: Side, pos: Vec3| {
            Target { pos, head: pos + Vec3::Y * player::EYE, ..creature_at(&current, a, side, k) }
        };
        let me = at(5, Side::None, start);
        let other = at(3, Side::None, start + across * 1.4);
        let enemy = at(4, Side::Enemy, start - across * 2.5);
        let mut wild = Brain::new(Species::Walker, start, 1.0, &mut rng).with_side(Side::None);
        assert!((2..COLORS.len()).contains(&wild.colour));
        let mut hits = Vec::new();
        for _ in 0..(8.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, Some(b));
            senses.targets.extend([me, other, enemy]);
            senses.me = Some(me.who);
            if let Some(Attack::Melee { who, .. }) = wild.think(&mut senses, &cfg, &mut rng, DT).attack {
                hits.push(who);
            }
        }
        assert_eq!(hits.first(), Some(&other.who), "{hits:?}");
        assert!(!hits.contains(&me.who));
        // Its shots pass through itself, and stop at anyone else.
        let p = |x: f32| Vec3::new(x, 1.0, 0.0);
        let boxes = [me, other].map(|t| Hitbox { who: t.who, part: 0, side: Side::None, a: p(0.0), b: p(0.0), r: 0.5 });
        let boxes = [boxes[0], Hitbox { a: p(4.0), b: p(4.0), ..boxes[1] }];
        assert_eq!(first_hit(&boxes, (Side::None, me.who), p(0.0), Vec3::X, 50.0).map(|h| h.0.who), Some(other.who));
    }

    /// Nothing but a floor, 400 m across: everyone in view of everyone.
    fn floor() -> CollisionWorld {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-200.0, -200.0), at(200.0, -200.0), at(200.0, 200.0), at(-200.0, 200.0));
        CollisionWorld::new(vec![[a, c, b], [a, d, c]], 2.0)
    }

    #[test]
    fn armed_creatures_shoot_from_a_distance() {
        let (current, _) = maze_world(false, 2);
        let mut world = floor();
        let cfg = EnemySettings::default();
        let mut player = Player::default();
        player.pos = Vec3::new(2.0, HALF + RADIUS, 2.0);
        for weapon in [Weapon::Gun, Weapon::Javelin] {
            let mut rng = Rng::new(8);
            let mut brain = Brain::new(Species::Walker, player.pos + Vec3::X * 20.0, 1.0, &mut rng).with_weapon(weapon);
            brain.body.yaw = FRAC_PI_2;
            brain.alert(Who::Player);
            let mut attack = None;
            for _ in 0..(4.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                if let Some(a) = brain.think(&mut senses, &cfg, &mut rng, DT).attack {
                    attack = Some(a);
                    break;
                }
            }
            let gap = brain.body.pos.distance(player.pos);
            assert!(gap > STAND_OFF - 1.0, "{weapon:?}: came up to {gap} m");
            match (weapon, attack) {
                (Weapon::Gun, Some(Attack::Shot { from, dir, .. })) => {
                    let off = dir.angle_between((player.pos - from).normalize());
                    assert!(off < SPREAD * 2.0, "shot {off:.3} rad off");
                }
                (Weapon::Javelin, Some(Attack::Throw { throw, .. })) => {
                    // It comes down within reach of them.
                    let miss = (0..300).map(|k| throw.pos(k as f32 * 0.005).distance(player.pos));
                    let miss = miss.fold(f32::INFINITY, f32::min);
                    assert!(miss < 1.5, "the javelin missed by {miss} m");
                }
                other => panic!("{weapon:?}: {other:?}"),
            }
        }
        // Up close, an armed one stands off.
        let mut rng = Rng::new(8);
        let mut brain = Brain::new(Species::Walker, player.pos + Vec3::X * 6.0, 1.0, &mut rng).with_weapon(Weapon::Gun);
        brain.alert(Who::Player);
        for _ in 0..(3.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            brain.think(&mut senses, &cfg, &mut rng, DT);
        }
        assert!(brain.body.pos.distance(player.pos) > 5.5, "came up to {}", brain.body.pos.distance(player.pos));
    }

    #[test]
    fn ghosts_keep_their_distance_and_throw_energy_balls() {
        let (current, _) = maze_world(false, 2);
        let mut world = floor();
        let cfg = EnemySettings::default();
        let mut player = Player::default();
        player.pos = Vec3::new(2.0, HALF + RADIUS, 2.0);
        let mut rng = Rng::new(5);
        // Ghosts carry energy balls unless given something else; others don't.
        let ghost = Brain::new(Species::Ghost, player.pos, 1.0, &mut rng);
        assert_eq!((ghost.weapon, ghost.reserve.balls), (Weapon::Energy, BALLS));
        assert_eq!(ghost.with_weapon(Weapon::Gun).weapon, Weapon::Gun);
        assert_eq!(Brain::new(Species::Walker, player.pos, 1.0, &mut rng).weapon, Weapon::Empty);
        // Too close to start with: it backs off, then circles, throwing.
        let mut ghost = Brain::new(Species::Ghost, player.pos + Vec3::X * 3.0, 1.0, &mut rng);
        ghost.body.yaw = FRAC_PI_2;
        ghost.alert(Who::Player);
        let (mut thrown, mut range, mut round, mut last) = (0, (f32::INFINITY, 0.0f32), 0.0, None::<f32>);
        for k in 0..(10.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            match ghost.think(&mut senses, &cfg, &mut rng, DT).attack {
                Some(Attack::Ball { from, vel, .. }) => {
                    thrown += 1;
                    let off = vel.angle_between(player.pos - from);
                    assert!(off < SPREAD * 2.0, "threw {off:.3} rad off");
                }
                Some(other) => panic!("{other:?}"),
                None => {}
            }
            // Each one hits, and is spent.
            ghost.reserve.out = 0;
            let d = ghost.body.pos - player.pos;
            if k > (2.5 / DT) as usize {
                range = (range.0.min(d.length()), range.1.max(d.length()));
                // How far round the player it has gone.
                let angle = d.z.atan2(d.x);
                if let Some(last) = last {
                    round += ((angle - last + PI).rem_euclid(TAU) - PI).abs();
                }
                last = Some(angle);
            }
        }
        assert!(range.0 > KITE.0 - 1.0 && range.1 < KITE.1 + 1.0, "kept {range:?} m off");
        assert!(round > 1.0, "only went {round:.2} rad round");
        assert!(thrown >= BALLS as usize + 5, "threw {thrown}");
        // With none left and some out, it calls them back.
        (ghost.reserve.balls, ghost.reserve.out) = (0, 3);
        let mut recalled = false;
        for _ in 0..(2.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            recalled |= matches!(ghost.think(&mut senses, &cfg, &mut rng, DT).attack, Some(Attack::Recall));
        }
        assert!(recalled, "never called its balls back");
    }

    #[test]
    fn throws_are_aimed_to_land_on_target() {
        let from = Vec3::new(0.0, 1.5, 0.0);
        for (target, vel) in [
            (Vec3::new(15.0, 1.0, 4.0), Vec3::ZERO),
            (Vec3::new(-8.0, 4.0, 2.0), Vec3::ZERO),
            (Vec3::new(10.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 5.0)),
        ] {
            let v = aim_throw(from, target, vel, 24.0, 12.0).expect("in reach");
            assert!((v.length() - 24.0).abs() < 1e-3);
            let throw = Throw { origin: from, vel: v, gravity: 12.0 };
            // Where the target is when the throw is nearest it.
            let (miss, _) = (0..300)
                .map(|k| k as f32 * 0.005)
                .map(|t| (throw.pos(t).distance(target + vel * t), t))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap();
            assert!(miss < 0.15, "missed {target} by {miss}");
        }
        assert!(aim_throw(from, Vec3::new(200.0, 0.0, 0.0), Vec3::ZERO, 24.0, 12.0).is_none(), "too far to reach");
    }

    #[test]
    fn centipedes_follow_their_heads() {
        let mut rng = Rng::new(3);
        let mut c = Brain::new(Species::Centipede, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        assert_eq!(c.segments.len(), LENGTH);
        // Coiled up where it starts.
        c.lay_segments();
        assert!(c.segments.iter().all(|s| s.pos.distance(Vec3::new(0.0, SEGMENT, 0.0)) < 1e-5));
        // Along, round a corner, and along: strung out a segment's spacing
        // apart (a little closer across the corner), on the floor, on the way
        // it went.
        let path = |d: f32| if d < 4.0 { Vec3::new(0.0, 0.0, -d) } else { Vec3::new(d - 4.0, 0.0, -4.0) };
        for k in 1..=200 {
            c.body.pos = path(k as f32 * 0.04) + Vec3::Y * (HALF + RADIUS);
            c.lay_segments();
        }
        assert!(c.segments[0].pos.distance(Vec3::new(4.0, SEGMENT, -4.0)) < 1e-4, "the head at {}", c.segments[0].pos);
        for (k, pair) in c.segments.windows(2).enumerate() {
            let gap = pair[0].pos.distance(pair[1].pos);
            assert!(gap > SPACING * 0.7 && gap < SPACING + 1e-3, "segments {k} and {} {gap} m apart", k + 1);
        }
        for s in &c.segments {
            let on_path = (s.pos.x.abs() < 1e-3 && s.pos.z <= 1e-3) || (s.pos.z + 4.0).abs() < 1e-3;
            assert!(on_path && (s.pos.y - SEGMENT).abs() < 1e-4, "a segment off the way at {}", s.pos);
        }
        assert!(c.trail.len() < 120, "the trail grows ({} points)", c.trail.len());
    }

    #[test]
    fn centipedes_hunt_like_walkers() {
        let (current, mut world) = maze_world(false, 2);
        let pairs = round_the_corner(&current, &mut world);
        let mut rng = Rng::new(9);
        let (from, to) = pairs[pairs.len() / 3];
        let mut c = Brain::new(Species::Centipede, standing(&current, from).pos, 1.0, &mut rng);
        c.alert(Who::Player);
        let (hit, _) = run(&current, &mut world, &mut c, to, 15.0);
        assert!(hit.is_some(), "never caught the player from {from} to {to}");
    }

    /// A closed box from `lo` to `hi`, its faces wound outwards.
    fn block(lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
        let c = |x: usize, y: usize, z: usize| Vec3::new([lo.x, hi.x][x], [lo.y, hi.y][y], [lo.z, hi.z][z]);
        let quads = [
            [c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)],
            [c(1, 0, 0), c(1, 1, 0), c(1, 1, 1), c(1, 0, 1)],
            [c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)],
            [c(0, 1, 0), c(0, 1, 1), c(1, 1, 1), c(1, 1, 0)],
            [c(0, 0, 0), c(0, 1, 0), c(1, 1, 0), c(1, 0, 0)],
            [c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)],
        ];
        quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect()
    }

    #[test]
    fn centipedes_climb_walls() {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-50.0, 0.0, -50.0), at(50.0, 0.0, -50.0), at(50.0, 0.0, 50.0), at(-50.0, 0.0, 50.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        // A post in the way (to go round), a wall 3 m high across it (to go
        // over), and a block 2.5 m high beyond (to get up onto).
        tris.extend(block(at(-0.2, 0.0, 1.8), at(0.2, 3.0, 2.2)));
        tris.extend(block(at(-20.0, 0.0, 4.0), at(20.0, 3.0, 4.4)));
        tris.extend(block(at(-3.0, 0.0, 12.0), at(3.0, 2.5, 18.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        let mut rng = Rng::new(3);
        let mut c = Brain::new(Species::Centipede, at(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        for (goal, top) in [(at(0.0, 0.0, 9.0), 3.0), (at(0.0, 2.5, 15.0), 2.5)] {
            let mut highest = 0.0f32;
            let mut t = 0.0;
            while c.head_point().distance(goal) > SEGMENT + 0.6 {
                c.crawl(&mut world, Some(goal), 3.5, DT);
                c.lay_segments();
                let head = c.head_point();
                highest = highest.max(head.y);
                t += DT;
                assert!(t < 20.0, "stuck at {head} (up {}) on the way to {goal}", c.up);
                assert!(!c.falling, "let go at {head}");
                // Always on something: just above a surface under it.
                let under = world.ray(head, head - c.up * (SEGMENT + 0.1));
                assert!(under.is_some(), "floating at {head} (up {})", c.up);
                assert!(head.z > 3.0 || head.y < 0.5, "up the post at {head}");
            }
            assert!(highest > top, "only got {highest} up on the way to {goal}");
        }
        // Standing on top of the block, the right way up; the body following.
        assert!(c.up.y > 0.99 && c.segments.iter().all(|s| s.up.length() > 0.99));
    }

    #[test]
    fn killing_segments_splits_centipedes() {
        let mut rng = Rng::new(3);
        let line = |rng: &mut Rng| {
            let mut c = Brain::new(Species::Centipede, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, rng);
            for (k, s) in c.segments.iter_mut().enumerate() {
                s.pos = Vec3::new(0.0, SEGMENT, k as f32 * SPACING);
            }
            c
        };
        let lengths = |c: &Brain, pieces: &[Brain]| {
            (c.segments.len(), pieces.iter().map(|p| p.segments.len()).collect::<Vec<_>>())
        };
        let kill = |c: &mut Brain, k: usize| assert!(c.wound(k, 1000.0, Who::Player));
        // In the middle: two centipedes, the back one heading the same way,
        // its head where the segment after the dead one was.
        let mut c = line(&mut rng);
        kill(&mut c, 4);
        let pieces = c.split(&mut rng);
        assert_eq!(lengths(&c, &pieces), (4, vec![5]));
        let back = &pieces[0];
        assert!(back.segments[0].pos.distance(Vec3::new(0.0, SEGMENT, 5.0 * SPACING)) < 1e-4);
        assert!((back.body.pos.y - (HALF + RADIUS)).abs() < 1e-4 && back.hunting() && back.alive());
        assert!((Quat::from_rotation_y(back.body.yaw) * Vec3::NEG_Z).distance(Vec3::NEG_Z) < 1e-4);
        // Two at once, three pieces; the tail, just shorter; twice in a row,
        // the second time nothing.
        let mut c = line(&mut rng);
        kill(&mut c, 2);
        kill(&mut c, 6);
        assert!(!c.wound(6, 10.0, Who::Player), "a dead segment died again");
        let pieces = c.split(&mut rng);
        assert_eq!(lengths(&c, &pieces), (2, vec![3, 3]));
        let mut c = line(&mut rng);
        kill(&mut c, 9);
        let pieces = c.split(&mut rng);
        assert_eq!(lengths(&c, &pieces), (9, vec![]));
        assert!(c.split(&mut rng).is_empty() && c.alive());
        // The head: the rest goes on without it.
        let mut c = line(&mut rng);
        kill(&mut c, 0);
        let pieces = c.split(&mut rng);
        assert_eq!(lengths(&c, &pieces), (0, vec![9]));
        assert!(!c.alive() && c.gone());
        // Hitting each segment.
        let mut boxes = Vec::new();
        pieces[0].hitboxes(Who::Player, &mut boxes);
        assert_eq!(boxes.iter().map(|b| b.part).collect::<Vec<_>>(), (0..9).collect::<Vec<_>>());
    }

    #[test]
    fn shots_hit_the_first_one_on_the_other_side() {
        let p = |x: f32, z: f32| Vec3::new(x, 1.0, z);
        let who = |k: u32| Who::Creature(Entity::from_raw_u32(k).unwrap());
        let walker = |k, side, at: Vec3| {
            Hitbox { who: who(k), part: 0, side, a: at - Vec3::Y * 0.55, b: at + Vec3::Y * 0.55, r: 0.45 }
        };
        let boxes = [walker(1, Side::Ally, p(3.0, 0.0)), walker(2, Side::Enemy, p(6.0, 0.1)), walker(3, Side::Enemy, p(9.0, 0.0))];
        // The player's shot goes through the ally to the nearest enemy.
        let hit = first_hit(&boxes, (Side::Ally, Who::Player), p(0.0, 0.0), Vec3::X, 50.0);
        assert_eq!(hit.map(|h| h.0.who), Some(who(2)));
        assert!(hit.is_some_and(|(_, t)| (t - 5.55).abs() < 0.05));
        // An enemy's hits the ally; not one beyond its reach (a wall).
        assert_eq!(first_hit(&boxes, (Side::Enemy, who(9)), p(0.0, 0.0), Vec3::X, 50.0).map(|h| h.0.who), Some(who(1)));
        assert!(first_hit(&boxes, (Side::Ally, Who::Player), p(0.0, 0.0), Vec3::X, 5.0).is_none());
        // Aimed at a walker's head, it still hits.
        let head = (p(6.0, 0.1) + Vec3::Y * 0.75 - p(0.0, 0.0)).normalize();
        assert_eq!(first_hit(&boxes[1..2], (Side::Ally, Who::Player), p(0.0, 0.0), head, 50.0).map(|h| h.0.who), Some(who(2)));
    }
}
