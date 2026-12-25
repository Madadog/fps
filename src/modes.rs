//! What a world is played as ([`Mode`], picked on the menu's Game mode page
//! for the next world made): reaching its goal, as ever, or one of three
//! fights between teams, in which there's no goal: where it would be is the
//! other team's base. (Or one of the minigames, each in a world of its own:
//! [`crate::minigames`].)
//!
//! The teams are blue (the allies: the player's, its base at the start) and
//! red (the enemies, at what would be the goal; the other way about, if the
//! settings say so: [`ModeSettings::reverse`]). Each has so many units
//! ([`ModeSettings::units`]), of the kinds the settings' mix shares them out
//! among ([`roster`]): some there from the start, the rest arriving at their
//! base one at a time, evenly over a while ([`arrivals`]). No other fighting
//! creatures are scattered through such a world (the wildlife is, as set).
//! Whatever is put down on a side from the spawn menu fights for it, and
//! counts for it. Those armed carry only what the settings let them
//! ([`ModeSettings::weapons`]). If units come back
//! ([`ModeSettings::respawn`]), each one killed arrives at its base again a
//! while after.
//!
//! A skirmish is over when a team is wiped out: none of it alive, none still
//! to come. The player comes back from the dead as ever while blue has
//! anyone left; with no one left, the player's death is blue's end. Units
//! with no one to fight march on the other base ([`Order`]), and from there
//! on whoever of the other team is nearest, wherever that is. With units
//! coming back, a team is beaten once it has lost as many as it has units
//! (whoever's still standing).
//!
//! In capture the flag each base has a flag. Whoever of the other team
//! touches it takes it, and scores by carrying it to their own base; killed
//! on the way, they drop it, where it lies until the other team takes it up
//! again, its own team touches it (and it's home at once), or it's lain
//! there [`RETURN`] seconds. The first team to so many points wins
//! ([`ModeSettings::points`]). Of a team's units, about one in three keeps to
//! its own flag (at the base while it's home, after it when it isn't); the
//! rest go for the other team's, or with whoever of theirs has it; the one
//! carrying it runs for home and fights no one.
//!
//! In king of the hill there's a hill halfway along the way between the
//! bases. A team holds it while any of it is on it and none of the other
//! team is; the first to have held it for so long, all told, wins
//! ([`ModeSettings::hold`]).
//!
//! The units of a team don't all go about it the same way ([`Role`], dealt
//! out in turn as they arrive): some go straight for where the game is,
//! some by a way round ([`ways_round`]), some meet up on the way and go on
//! together, some keep to their own base or hunt down whoever's nearest (a
//! skirmish), some stand in the other team's way to the hill. Walkers
//! drive there if there's a vehicle by them and it's far
//! ([`crate::enemies`]), and every base has some parked by it, if the
//! world has any ([`crate::vehicles`]); one wrecked is parked there again
//! a while after ([`ModeSettings::vehicles_after`]).
//!
//! The rules are plain code on what's alive and where ([`Match::referee`],
//! [`Match::orders`]), so tests can play them without the ECS; the systems
//! here bring the units in, tell the creatures where to go, and draw the
//! bases and the flags.

use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};

use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::combat::{Combat, Weapon};
use crate::enemies::{self, Brain, COLORS, Creature, CreatureAssets, CreatureRng, CreatureSet, EnemySettings, Order, Side, Species, Who};
use crate::maze::Rng;
use crate::player::{HALF, Player, RADIUS};
use crate::sfx::{Sfx, Sound};
use crate::{CellTracker, CurrentWorld, GameState, MazeAssets, MazeEntity};

/// The teams, by their places in [`Match::teams`]: blue is the player's.
pub const BLUE: usize = 0;
pub const RED: usize = 1;
/// Whose side each team's units are on.
pub const SIDES: [Side; 2] = [Side::Ally, Side::Enemy];
pub const NAMES: [&str; 2] = ["Blue", "Red"];

/// A flag's taken, or sent home, from within this far of it (m); it's
/// scored within this far of the middle of the carrier's base (m); dropped,
/// it goes home by itself after this long (s).
const TOUCH: f32 = 1.6;
const SCORE: f32 = 2.5;
pub const RETURN: f32 = 20.0;
/// A unit within this far of the other base (m) has got there: from then on
/// it goes for whoever's nearest.
const REACHED: f32 = 6.0;
/// How often the units are told where to go (s).
const ORDERS: f32 = 0.4;
/// How long a line of news stays up (s).
const NEWS: f32 = 4.0;
/// The hill reaches this far from its middle (m).
pub const HILL: f32 = 8.0;
/// One going by a way round has been by its point within this far of it
/// (m); it, or one bound for the rally point, gives that up after this long
/// (s).
const PASSED: f32 = 8.0;
const GIVE_UP: f32 = 75.0;
/// Those meeting at the rally point are there within this far of it (m);
/// they go on once there are this many of them (or all there are), or the
/// first there has waited this long (s).
const RALLIED: f32 = 8.0;
const RALLY: usize = 4;
const RALLY_WAIT: f32 = 15.0;
/// One keeping to its base goes out to whoever of the other team comes
/// within this far of it (m).
const DEFEND: f32 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    /// Get from the start to the goal.
    #[default]
    Goal,
    Skirmish,
    Flags,
    Hill,
    /// The minigames ([`crate::minigames`]): each in a world of its own.
    Chopsticks,
    Golf,
    Crates,
    Marbles,
    Demolition,
}

impl Mode {
    #[cfg(test)]
    pub const ALL: [Mode; 9] = [Mode::Goal, Mode::Skirmish, Mode::Flags, Mode::Hill, Mode::Chopsticks, Mode::Golf, Mode::Crates, Mode::Marbles, Mode::Demolition];
    /// The game modes, played in whatever world the World page makes; and
    /// the minigames.
    pub const GAMES: [Mode; 4] = [Mode::Goal, Mode::Skirmish, Mode::Flags, Mode::Hill];
    pub const MINIGAMES: [Mode; 5] = [Mode::Chopsticks, Mode::Golf, Mode::Crates, Mode::Marbles, Mode::Demolition];

    pub fn name(self) -> &'static str {
        match self {
            Mode::Goal => "Reach the goal",
            Mode::Skirmish => "Skirmish",
            Mode::Flags => "Capture the flag",
            Mode::Hill => "King of the hill",
            Mode::Chopsticks => "Chopsticks",
            Mode::Golf => "Rocket golf",
            Mode::Crates => "Raining crates",
            Mode::Marbles => "Marbles",
            Mode::Demolition => "Demolition",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Mode::Goal => "Find the way from the start to the goal.",
            Mode::Skirmish => {
                "Two teams fight until one is wiped out. Yours (blue) starts where you do; the red team's base is where the goal \
                 would be. You come back from the dead while any of your team are left or still to come; after that, your death \
                 is the end of it."
            }
            Mode::Flags => {
                "Each team has a flag at its base. Touch the red one to take it and carry it back to your base to score; killed, \
                 the carrier drops it. A dropped flag goes home when its own team touches it, or after 20 seconds. The first \
                 team to the points set here wins."
            }
            Mode::Hill => {
                "There's a hill halfway between the two bases. A team holds it while any of it stands on it and none of the other \
                 team does. The first team to have held it for the time set here, all told, wins."
            }
            Mode::Chopsticks => {
                "You're in a box in the desert with nothing in your hands. Its front is open to everything but you, and it's too \
                 thin to do more in than step left and right and jump. Walkers stand a way off and throw javelins: last until \
                 the time's up, or with no time limit, as long as you can."
            }
            Mode::Golf => {
                "Planetoids far apart, with no beams between them, and the goal on one of them. You can't walk or jump: you have a \
                 rocket launcher that never runs out, and its blasts throw you as hard as blasts can without hurting you. Reach \
                 the goal with as few rockets, and in as little time, as you can."
            }
            Mode::Crates => {
                "A small flat world, and crates raining on it from far above. One that touches the ground is gone at once; one \
                 that comes down on you hurts, by its size and its speed. Stay alive, and on the ground, until the time's up; or \
                 with no time limit, as long as you can."
            }
            Mode::Marbles => {
                "A hall with a slope along the foot of every wall, and tubes out of the walls all round. Great steel balls are \
                 shot out of the tubes, some of them at you, and roll and bounce about the hall. One that runs into you hurts, \
                 by its size and its speed: keep out of their way until the time's up; or with no time limit, as long as you can. \
                 Or in an alley, the tubes side by side at its far end and the balls rolled straight down it. Turrets under the \
                 ceiling, if you like, that shoot theirs at you."
            }
            Mode::Demolition => {
                "A building on open ground, and a handful of demolition charges to bring it down with. They stick where they land; \
                 set them off together, from well back, as often as you like. What holds the building up is only what reaches the \
                 ground: blow that out and all that's over it comes down. The more of it you bring down the better, then the fewer \
                 charges you do it with."
            }
        }
    }

    /// The one named `name` (goal, skirmish, flags or ctf, hill or koth; by
    /// its start, any case).
    pub fn named(name: &str) -> Option<Mode> {
        let name = name.to_lowercase();
        let known = [
            ("goal", Mode::Goal),
            ("skirmish", Mode::Skirmish),
            ("flags", Mode::Flags),
            ("ctf", Mode::Flags),
            ("capture", Mode::Flags),
            ("hill", Mode::Hill),
            ("king", Mode::Hill),
            ("koth", Mode::Hill),
            ("chopsticks", Mode::Chopsticks),
            ("golf", Mode::Golf),
            ("rocket", Mode::Golf),
            ("crates", Mode::Crates),
            ("raining", Mode::Crates),
            ("marbles", Mode::Marbles),
            ("demolition", Mode::Demolition),
        ];
        known.into_iter().find(|(n, _)| !name.is_empty() && n.starts_with(&name)).map(|(_, m)| m)
    }

    /// Played between two teams, with no goal.
    pub fn teams(self) -> bool {
        matches!(self, Mode::Skirmish | Mode::Flags | Mode::Hill)
    }

    /// One of the minigames ([`crate::minigames`]): in a world of its own,
    /// with nothing scattered through it.
    pub fn minigame(self) -> bool {
        Mode::MINIGAMES.contains(&self)
    }

    /// Won by reaching the world's goal.
    pub fn goal(self) -> bool {
        matches!(self, Mode::Goal | Mode::Golf)
    }
}

/// How the next world made is played.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct ModeSettings {
    /// What the next world's played as; and the game mode last picked
    /// (not a minigame: what a world made from anywhere but a minigame's
    /// own page is played as, [`ModeSettings::real`]).
    pub mode: Mode,
    pub game: Mode,
    /// How many units each team has in all (blue, red).
    pub units: [u32; 2],
    /// The share of them there from the start; the rest arrive one at a
    /// time, evenly over so long (s).
    pub initial: f32,
    pub over: f32,
    /// What they are: each fighting kind's share of a team, as a weight.
    pub mix: [u32; Species::COUNT],
    /// The share of those that can carry a weapon that do.
    pub armed: f32,
    /// Capture the flag: the points that win.
    pub points: u32,
    /// King of the hill: how long a team has to hold it, all told (s).
    pub hold: f32,
    /// The teams' bases the other way about: blue's where the goal would
    /// be, red's at the start.
    pub reverse: bool,
    /// Units killed come back: each at its base again so long after (s).
    pub respawn: bool,
    pub respawn_after: f32,
    /// The vehicles parked by the bases come back: one wrecked (or gone)
    /// is parked there afresh so long after (s; 0: never).
    pub vehicles_after: f32,
    /// Which weapons the armed among them may carry (as
    /// [`enemies::ARMS`]; none: no one's armed).
    pub weapons: [bool; enemies::ARMS.len()],
    /// The minigames' own settings.
    pub mini: crate::minigames::Settings,
}

impl Default for ModeSettings {
    fn default() -> Self {
        let mut mix = [0; Species::COUNT];
        for (species, weight) in [(Species::Walker, 6), (Species::Fly, 1), (Species::Ghost, 1), (Species::Brute, 1), (Species::Bomber, 1), (Species::Hopper, 1)] {
            mix[species as usize] = weight;
        }
        Self {
            mode: Mode::Goal,
            game: Mode::Goal,
            units: [12, 12],
            initial: 0.5,
            over: 60.0,
            mix,
            armed: 0.5,
            points: 3,
            hold: 60.0,
            reverse: false,
            respawn: false,
            respawn_after: 5.0,
            vehicles_after: 120.0,
            weapons: [true; enemies::ARMS.len()],
            mini: crate::minigames::Settings::default(),
        }
    }
}

impl ModeSettings {
    /// A world's asked for that's not a minigame's own (the menu's
    /// Generate, a test world): it's played as the game mode last picked,
    /// whatever minigame has been since.
    pub fn real(&mut self) {
        if self.mode.minigame() {
            self.mode = self.game;
        }
    }
}

/// The `n` units of a team: of each fighting kind, its share by `mix`'s
/// weights (to the nearest whole unit that adds up: what's left over to
/// those furthest short of their share; walkers, if nothing has any weight),
/// in an order drawn from `rng`.
pub fn roster(n: u32, mix: &[u32; Species::COUNT], rng: &mut Rng) -> Vec<Species> {
    let kinds: Vec<(Species, u64)> = Species::ALL.into_iter().filter(|s| s.fights() && mix[*s as usize] > 0).map(|s| (s, mix[s as usize] as u64)).collect();
    let kinds = if kinds.is_empty() { vec![(Species::Walker, 1)] } else { kinds };
    let total: u64 = kinds.iter().map(|k| k.1).sum();
    let mut counts: Vec<u64> = kinds.iter().map(|(_, w)| n as u64 * w / total).collect();
    // (By what's left of each one's share, the most first; the same, the
    // earlier kind first.)
    let mut short: Vec<usize> = (0..kinds.len()).collect();
    short.sort_by_key(|k| std::cmp::Reverse(n as u64 * kinds[*k].1 % total));
    let left = n as u64 - counts.iter().sum::<u64>();
    for k in short.into_iter().take(left as usize) {
        counts[k] += 1;
    }
    let mut units: Vec<Species> = kinds.iter().zip(&counts).flat_map(|((s, _), c)| std::iter::repeat_n(*s, *c as usize)).collect();
    for k in (1..units.len()).rev() {
        units.swap(k, rng.below(k + 1));
    }
    units
}

/// When each of a team's `n` units appears (s into the game, in order): the
/// `initial` share of them (to the nearest unit) at once, the rest one at a
/// time, evenly, the last of them `over` seconds in.
pub fn arrivals(n: u32, initial: f32, over: f32) -> Vec<f32> {
    let first = ((n as f32 * initial.clamp(0.0, 1.0)).round() as u32).min(n);
    let later = n - first;
    (0..first).map(|_| 0.0).chain((1..=later).map(|k| over.max(0.0) * k as f32 / later as f32)).collect()
}

/// Where a flag is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Held {
    Home,
    Carried(Who),
    /// Lying where it was dropped, for so much longer (s).
    Dropped(f32),
}

/// A team's flag: where it is (as the middle of someone standing there),
/// and the cell that's in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flag {
    pub held: Held,
    pub at: Vec3,
    pub cell: Option<u32>,
}

impl Default for Flag {
    fn default() -> Self {
        Flag { held: Held::Home, at: Vec3::ZERO, cell: None }
    }
}

/// How a unit goes about the game while it has no one to fight (see
/// [`Match::orders`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Straight for where the game is: the other base, their flag, the
    /// hill.
    Assault,
    /// There by a way round first (which of [`Match::ways`]).
    Flank(usize),
    /// To its team's rally point first, to go on with the others who meet
    /// there.
    Rally,
    /// After whoever of the other team is nearest, wherever they are (a
    /// skirmish).
    Hunt,
    /// Keeping to its own base, out to whoever comes near it, while its
    /// team has anyone else in the field or to come (a skirmish).
    Defend,
    /// Standing in the other team's way to the hill: at their rally point.
    Screen,
}

/// The roles dealt out to a team's units as they arrive, in turn.
fn roles(mode: Mode) -> &'static [Role] {
    use Role::*;
    match mode {
        Mode::Goal | Mode::Chopsticks | Mode::Golf | Mode::Crates | Mode::Marbles | Mode::Demolition => &[Assault],
        Mode::Skirmish => &[Assault, Flank(0), Rally, Rally, Hunt, Assault, Flank(1), Rally, Defend, Assault],
        Mode::Flags => &[Assault, Flank(0), Assault, Flank(1), Rally, Rally],
        Mode::Hill => &[Assault, Assault, Flank(0), Screen, Assault, Rally, Flank(1), Assault, Rally, Screen],
    }
}

/// A unit's role, since when (s into the game), and whether it's done with
/// what comes first in it (been by its way round, gone on from the rally
/// point).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Duty {
    role: Role,
    since: f32,
    done: bool,
}

/// A place units are sent: where one's middle would be standing there, and
/// the cell that's in.
pub type Spot = (Vec3, Option<u32>);

#[derive(Clone, Debug, Default)]
pub struct Team {
    /// The cell its base is in, and those its units appear in (round it).
    pub base: u32,
    pub muster: Vec<u32>,
    /// Its units still to come: when (s into the game), and what.
    pub coming: VecDeque<(f32, Species)>,
    /// Its creatures alive now.
    pub alive: u32,
    /// How many units it was given, and how many of its creatures have
    /// been killed.
    pub size: u32,
    pub lost: u32,
    /// Flags captured.
    pub points: u32,
    /// Those of it that have been to the other base (a skirmish); those
    /// that keep to its own flag (capture the flag).
    reached: HashSet<Entity>,
    guards: HashSet<Entity>,
    /// Its creatures alive when last looked, and what each is; each one's
    /// part in the game, and how many have been given one; since when the
    /// first of those now at its rally point has waited (s into the game).
    roll: BTreeMap<Entity, Species>,
    duties: HashMap<Entity, Duty>,
    enrolled: u32,
    rallying: Option<f32>,
}

/// The hill (king of the hill): the cell it's in, where its middle is (as
/// someone standing there), who holds it, whether both teams are on it, and
/// how long each has held it (s).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hill {
    pub cell: u32,
    pub at: Vec3,
    pub holder: Option<usize>,
    pub contested: bool,
    pub held: [f32; 2],
}

/// Someone alive, for the rules: who, on which team, where (their middle)
/// and in which cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub who: Who,
    pub team: usize,
    pub pos: Vec3,
    pub cell: Option<u32>,
    /// What it is (none: the player).
    pub species: Option<Species>,
}

/// What just happened in the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A team's flag taken by someone, dropped, or home again.
    Taken(usize, Who),
    Dropped(usize),
    Returned(usize),
    /// The hill changed hands: who holds it now, and whether both teams
    /// are on it.
    Hill(Option<usize>, bool),
    /// A team scored, or won.
    Scored(usize),
    Won(usize),
}

/// The game being played in the current world.
#[derive(Resource, Clone, Debug, Default)]
pub struct Match {
    pub mode: Mode,
    /// How long it's been going (s; not while it's paused).
    pub clock: f32,
    pub teams: [Team; 2],
    /// Each team's flag (capture the flag), and the points that win.
    pub flags: [Flag; 2],
    pub goal: u32,
    pub winner: Option<usize>,
    /// The hill, and how long holding it wins (king of the hill).
    pub hill: Hill,
    pub hold: f32,
    /// How long after it's killed a unit's back (none: never).
    pub respawn: Option<f32>,
    /// Points by ways round from one base to the other, for those who go
    /// that way; each team's rally point, on the straight way.
    pub ways: Vec<Spot>,
    pub rally: [Spot; 2],
    /// The last thing that happened, in words, and how long it's shown (s).
    pub news: Option<(String, f32)>,
    armed: f32,
    weapons: [bool; enemies::ARMS.len()],
    /// Until the units are next told where to go (s); the player's deaths
    /// as last counted.
    orders: f32,
    deaths: u32,
}

/// Where someone stands in the middle of `cell`: their middle.
fn stood(current: &CurrentWorld, cell: u32) -> Vec3 {
    let floor = current.cell_floor(cell);
    match current.maze() {
        Some(m) if m.geo.dim == crate::geometry::Dim::Three => floor,
        _ => floor + current.up(floor) * (HALF + RADIUS),
    }
}

/// The cells a base's `n` units appear in: those next to it, on about the
/// same level and out of doors (the base's own, with none such), and for a
/// big team those beyond them, further and further out (to 40 m), until
/// there's a cell for every three of them.
fn muster(current: &CurrentWorld, base: u32, n: u32) -> Vec<u32> {
    let here = current.cell_floor(base);
    let up = current.up(here);
    let level = |c: u32, reach: f32| {
        let d = current.cell_floor(c) - here;
        let rise = d.dot(up);
        rise.abs() <= 0.5 * (d - up * rise).length() && d.length() < reach && !current.indoor(c)
    };
    let mut about: Vec<u32> = current.neighbours(base, 0.0).into_iter().filter(|c| level(*c, 16.0)).collect();
    let mut seen: HashSet<u32> = about.iter().copied().chain([base]).collect();
    let mut k = 0;
    while about.len() * 3 < n as usize && k < about.len() {
        for c in current.neighbours(about[k], 0.0) {
            if seen.insert(c) && level(c, 40.0) {
                about.push(c);
            }
        }
        k += 1;
    }
    if about.is_empty() { vec![base] } else { about }
}

/// The cell `share` of the way along `path` (by how long it is), or the
/// one nearest that along it that's out of doors, if there's one near.
/// None: there's no way (no cell of it).
fn along(current: &CurrentWorld, path: &[u32], share: f32) -> Option<u32> {
    if path.is_empty() {
        return None;
    }
    let far: Vec<f32> = std::iter::once(0.0)
        .chain(path.windows(2).scan(0.0, |d, w| {
            *d += current.cell_floor(w[0]).distance(current.cell_floor(w[1]));
            Some(*d)
        }))
        .collect();
    let want = far.last()? * share;
    let k = far.iter().position(|d| *d >= want)?;
    let near = (0..=path.len() / 8).flat_map(|j| [k.checked_sub(j), Some(k + j).filter(|i| *i < path.len())]).flatten();
    Some(near.map(|i| path[i]).find(|c| !current.indoor(*c)).unwrap_or(path[k]))
}

/// The shortest way from `from` to `to` over `adj` (each cell's
/// neighbours, the cells at `at`), a step into or out of a cell so many
/// times as long as `cost` has it (none: no way).
fn way(adj: &[Vec<u32>], at: &[Vec3], cost: &[f32], from: u32, to: u32) -> Vec<u32> {
    #[derive(PartialEq)]
    struct Next(f32, u32);
    impl Eq for Next {}
    impl PartialOrd for Next {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for Next {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            other.0.total_cmp(&self.0).then(other.1.cmp(&self.1))
        }
    }
    let mut far = vec![f32::INFINITY; adj.len()];
    let mut back = vec![u32::MAX; adj.len()];
    let mut open = BinaryHeap::from([Next(0.0, from)]);
    far[from as usize] = 0.0;
    while let Some(Next(d, c)) = open.pop() {
        if c == to {
            break;
        }
        if d > far[c as usize] {
            continue;
        }
        for &n in &adj[c as usize] {
            let step = at[c as usize].distance(at[n as usize]).max(0.01) * 0.5 * (cost[c as usize] + cost[n as usize]);
            if d + step < far[n as usize] {
                (far[n as usize], back[n as usize]) = (d + step, c);
                open.push(Next(d + step, n));
            }
        }
    }
    if !far[to as usize].is_finite() {
        return Vec::new();
    }
    let mut path = vec![to];
    while let Some(&c) = path.last().filter(|c| **c != from) {
        path.push(back[c as usize]);
    }
    path.reverse();
    path
}

/// Up to two ways round from one end of `path` (the shortest way between
/// the bases) to the other, each as the cell of it furthest from the ways
/// found already: the shortest way with everything near the middle of
/// those made several times as long to cross. None where there's no other
/// way (a maze with one way through it), or none far enough from the first
/// to be worth the name; nor in a world too big to look through.
pub fn ways_round(current: &CurrentWorld, path: &[u32]) -> Vec<u32> {
    let n = current.cell_count();
    let (Some(&from), Some(&to)) = (path.first(), path.last()) else { return Vec::new() };
    if path.len() < 5 || n > 300_000 {
        return Vec::new();
    }
    let at: Vec<Vec3> = (0..n as u32).map(|c| current.cell_floor(c)).collect();
    let adj: Vec<Vec<u32>> = (0..n as u32).map(|c| current.neighbours(c, 0.0)).collect();
    let direct = at[from as usize].distance(at[to as usize]);
    let (wide, apart) = (0.2 * direct, (0.15 * direct).max(8.0));
    let middle = |path: &[u32]| path[path.len() / 5..path.len() - path.len() / 5].to_vec();
    let mut cost = vec![1.0; n];
    let mut taken: Vec<u32> = path.to_vec();
    let mut avoid = middle(path);
    let mut found = Vec::new();
    for _ in 0..2 {
        // Everything within reach of what's to be kept clear of: dearer.
        let mut open: VecDeque<(u32, f32)> = avoid.iter().map(|c| (*c, 0.0)).collect();
        let mut seen: HashSet<u32> = avoid.iter().copied().collect();
        while let Some((c, d)) = open.pop_front() {
            cost[c as usize] = 6.0;
            for &next in &adj[c as usize] {
                let d = d + at[c as usize].distance(at[next as usize]);
                if d < wide && seen.insert(next) {
                    open.push_back((next, d));
                }
            }
        }
        let round = way(&adj, &at, &cost, from, to);
        let off = |c: &u32| taken.iter().map(|t| at[*t as usize].distance_squared(at[*c as usize])).fold(f32::INFINITY, f32::min);
        let Some((cell, d)) = round.iter().map(|c| (*c, off(c))).max_by(|a, b| a.1.total_cmp(&b.1)) else { break };
        if d < apart * apart {
            break;
        }
        found.push(cell);
        avoid = middle(&round);
        taken.extend(round);
    }
    found
}

impl Match {
    /// The game `settings` ask for in `current`, about to start: the teams'
    /// bases at its start and its goal, their units all still to come (the
    /// first of them at once).
    pub fn new(settings: &ModeSettings, current: &CurrentWorld) -> Match {
        let mut m = Match {
            mode: settings.mode,
            goal: settings.points.max(1),
            armed: settings.armed,
            weapons: settings.weapons,
            hold: settings.hold.max(1.0),
            respawn: settings.respawn.then_some(settings.respawn_after.max(0.0)),
            ..default()
        };
        if !m.mode.teams() {
            return m;
        }
        let mut ends = [current.start(), current.goal()];
        if settings.reverse {
            ends.reverse();
        }
        for (team, base) in ends.into_iter().enumerate() {
            // (The same seed for both: as many units, the same ones.)
            let mut rng = Rng::new(current.settings.seed ^ 0x7EA4_5EED);
            let n = settings.units[team];
            let coming = arrivals(n, settings.initial, settings.over).into_iter().zip(roster(n, &settings.mix, &mut rng)).collect();
            m.teams[team] = Team { base, muster: muster(current, base, n), coming, size: n, ..default() };
            m.flags[team] = Flag { held: Held::Home, at: stood(current, base), cell: Some(base) };
        }
        // The hill and the rally points along the shortest way between the
        // bases (none: the bases themselves), and the ways round it. (Where
        // there's a way from red's to blue's and none back, with drops on it
        // that aren't climbed, along that one.)
        let mut path = current.path(ends[BLUE], ends[RED]);
        if path.is_empty() {
            path = current.path(ends[RED], ends[BLUE]);
            path.reverse();
        }
        let spot = |cell: u32| (stood(current, cell), Some(cell));
        let on = |share: f32, or: u32| along(current, &path, share).unwrap_or(or);
        let hill = on(0.5, ends[BLUE]);
        m.hill = Hill { cell: hill, at: stood(current, hill), ..default() };
        m.rally = [spot(on(0.3, ends[BLUE])), spot(on(0.7, ends[RED]))];
        m.ways = ways_round(current, &path).into_iter().map(spot).collect();
        m
    }

    /// Where the player starts, and comes back to life, in a game between
    /// teams: the cell of their team's base (none: the world's start, as
    /// ever).
    pub fn home(&self) -> Option<u32> {
        self.mode.teams().then_some(self.teams[BLUE].base)
    }

    /// Whether a team's out of a skirmish: no one alive and no one to come;
    /// or, with units coming back, as many killed as it has units.
    pub fn out(&self, team: usize) -> bool {
        match self.respawn {
            Some(_) => self.teams[team].lost >= self.teams[team].size,
            None => self.left(team) == 0,
        }
    }

    /// How many more of a team may be killed before it's out of a skirmish
    /// (units coming back).
    pub fn lives(&self, team: usize) -> u32 {
        self.teams[team].size.saturating_sub(self.teams[team].lost)
    }

    /// How many of a team are alive or still to come.
    pub fn left(&self, team: usize) -> u32 {
        self.teams[team].alive + self.teams[team].coming.len() as u32
    }

    /// Whether the player's been killed since this was last asked, going
    /// by how many times they have been in all (`deaths`). Not as the
    /// world's just made (`fresh`): the count may still be the last
    /// world's then (it's put back to nothing with the weapons, which may
    /// come after), and a death there is none in this game.
    fn died(&mut self, deaths: u32, fresh: bool) -> bool {
        let died = !fresh && deaths > self.deaths;
        self.deaths = deaths;
        died
    }

    /// The rules, a moment (`dt`) on, with `units` alive (the player among
    /// them, unless dead) and `fresh` more of each team just brought in;
    /// the bases at `bases`; the player having `died` just now; `lost`
    /// telling whether a place is off the world. What came of it.
    pub fn referee(&mut self, units: &[Unit], fresh: [u32; 2], bases: [Vec3; 2], died: bool, mut lost: impl FnMut(Vec3) -> bool, dt: f32) -> Vec<Event> {
        let mut events = Vec::new();
        if !self.mode.teams() {
            return events;
        }
        for (team, fresh) in fresh.into_iter().enumerate() {
            self.teams[team].alive = fresh + units.iter().filter(|u| u.team == team && u.who != Who::Player).count() as u32;
            // Those of it gone since last time are killed: counted, and
            // (if units come back) due at its base again in a while.
            let now: BTreeMap<Entity, Species> = units.iter().filter(|u| u.team == team).filter_map(|u| Some((u.who.creature()?, u.species?))).collect();
            let t = &mut self.teams[team];
            let fallen: Vec<Species> = t.roll.iter().filter(|(e, _)| !now.contains_key(e)).map(|(_, s)| *s).collect();
            t.roll = now;
            if self.winner.is_none() {
                t.lost += fallen.len() as u32;
                for species in fallen.into_iter().filter(|_| self.respawn.is_some()) {
                    let when = self.clock + self.respawn.unwrap_or(0.0);
                    let k = t.coming.partition_point(|c| c.0 <= when);
                    t.coming.insert(k, (when, species));
                }
            }
        }
        if self.winner.is_some() {
            return events;
        }
        if self.mode == Mode::Flags {
            for f in 0..2 {
                let other = 1 - f;
                let mut flag = self.flags[f];
                let home = Flag { held: Held::Home, at: bases[f], cell: Some(self.teams[f].base) };
                if flag.held == Held::Home {
                    flag = home;
                }
                if let Held::Carried(who) = flag.held {
                    match units.iter().find(|u| u.who == who && u.team == other) {
                        Some(u) if u.pos.distance(bases[other]) < SCORE => {
                            self.teams[other].points += 1;
                            flag = home;
                            events.push(Event::Scored(other));
                        }
                        Some(u) => (flag.at, flag.cell) = (u.pos, u.cell),
                        None => {
                            flag.held = Held::Dropped(RETURN);
                            events.push(Event::Dropped(f));
                        }
                    }
                }
                if let Held::Dropped(left) = &mut flag.held {
                    *left -= dt;
                    let back = units.iter().any(|u| u.team == f && u.pos.distance(flag.at) < TOUCH);
                    if *left <= 0.0 || back || lost(flag.at) {
                        flag = home;
                        events.push(Event::Returned(f));
                    }
                }
                if !matches!(flag.held, Held::Carried(_)) {
                    let near = |u: &&Unit| u.team == other && u.pos.distance(flag.at) < TOUCH;
                    if let Some(u) = units.iter().filter(near).min_by(|a, b| a.pos.distance(flag.at).total_cmp(&b.pos.distance(flag.at))) {
                        flag.held = Held::Carried(u.who);
                        events.push(Event::Taken(f, u.who));
                    }
                }
                self.flags[f] = flag;
            }
            self.winner = (0..2).find(|t| self.teams[*t].points >= self.goal);
        } else if self.mode == Mode::Hill {
            let on = |team: usize| units.iter().any(|u| u.team == team && u.pos.distance(self.hill.at) < HILL);
            let (blue, red) = (on(BLUE), on(RED));
            let holder = match (blue, red) {
                (true, false) => Some(BLUE),
                (false, true) => Some(RED),
                _ => None,
            };
            let contested = blue && red;
            if (holder, contested) != (self.hill.holder, self.hill.contested) {
                events.push(Event::Hill(holder, contested));
            }
            (self.hill.holder, self.hill.contested) = (holder, contested);
            if let Some(team) = holder {
                self.hill.held[team] += dt;
            }
            self.winner = (0..2).find(|t| self.hill.held[*t] >= self.hold);
        } else {
            let player = units.iter().any(|u| u.who == Who::Player);
            self.winner = if self.out(RED) {
                Some(BLUE)
            // (A player with no allies has lost none of them: they're
            // beaten when they're killed.)
            } else if self.out(BLUE) && (died || !player || (self.respawn.is_some() && self.teams[BLUE].size > 0)) {
                Some(RED)
            } else {
                None
            };
        }
        events.extend(self.winner.map(Event::Won));
        events
    }

    /// Where each creature among `units` is to go when it has no one to
    /// fight (none: nowhere, as it pleases), each by its part in the game
    /// ([`Role`]: given in turn to those new among them).
    pub fn orders(&mut self, units: &[Unit], bases: [Vec3; 2]) -> Vec<(Entity, Option<Order>)> {
        let to = |at: Vec3, cell: Option<u32>, near: f32| Some(Order { at, cell, near, urgent: false, pass: false });
        let mut out = Vec::new();
        // Who keeps to their own flag: a third of each team's creatures
        // (of three or more), the same ones while they live, then whoever's
        // nearest their base.
        for team in [BLUE, RED].into_iter().filter(|_| self.mode == Mode::Flags) {
            let of: Vec<(Entity, f32)> = units.iter().filter(|u| u.team == team).filter_map(|u| Some((u.who.creature()?, u.pos.distance(bases[team])))).collect();
            let guards = &mut self.teams[team].guards;
            let all: HashSet<Entity> = of.iter().map(|o| o.0).collect();
            guards.retain(|g| all.contains(g));
            let want = of.len() / 3;
            let mut spare: Vec<(Entity, f32)> = of.iter().copied().filter(|(e, _)| !guards.contains(e) && self.flags[1 - team].held != Held::Carried(Who::Creature(*e))).collect();
            spare.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
            guards.extend(spare.into_iter().take(want.saturating_sub(guards.len())).map(|s| s.0));
            while guards.len() > want {
                let Some(g) = guards.iter().copied().max() else { break };
                guards.remove(&g);
            }
        }
        // Each one's part: those new given theirs, in turn; those who meet
        // at the rally point sent on once there are enough of them there,
        // or they've waited long enough.
        let (clock, ways, rally) = (self.clock, self.ways.clone(), self.rally);
        let cycle = roles(self.mode);
        let mut holding = [false; 2];
        for team in [BLUE, RED] {
            let of: Vec<(Entity, Vec3)> = units.iter().filter(|u| u.team == team).filter_map(|u| Some((u.who.creature()?, u.pos))).collect();
            let all: HashSet<Entity> = of.iter().map(|o| o.0).collect();
            let t = &mut self.teams[team];
            t.duties.retain(|e, _| all.contains(e));
            t.reached.retain(|e| all.contains(e));
            for (e, _) in &of {
                if !t.duties.contains_key(e) {
                    let role = match cycle[t.enrolled as usize % cycle.len()] {
                        Role::Flank(_) if ways.is_empty() => Role::Assault,
                        Role::Flank(k) => Role::Flank(k % ways.len()),
                        role => role,
                    };
                    t.enrolled += 1;
                    t.duties.insert(*e, Duty { role, since: clock, done: false });
                }
            }
            let waiting = t.duties.values().filter(|d| d.role == Role::Rally && !d.done).count();
            let there: Vec<Entity> = of.iter().filter(|(e, pos)| t.duties.get(e).is_some_and(|d| d.role == Role::Rally && !d.done) && pos.distance(rally[team].0) < RALLIED).map(|o| o.0).collect();
            match there.is_empty() {
                true => t.rallying = None,
                false => {
                    let since = *t.rallying.get_or_insert(clock);
                    if there.len() >= RALLY.min(waiting) || clock - since > RALLY_WAIT {
                        for e in there {
                            t.duties.entry(e).and_modify(|d| d.done = true);
                        }
                        t.rallying = None;
                    }
                }
            }
            // (Its base is kept while it has anyone else, or anyone to come.)
            holding[team] = !t.coming.is_empty() || t.duties.values().any(|d| d.role != Role::Defend);
        }
        for u in units {
            let Who::Creature(e) = u.who else { continue };
            let (mine, other) = (u.team, 1 - u.team);
            let (base, their_base) = (Some(self.teams[mine].base), Some(self.teams[other].base));
            let nearest = || units.iter().filter(|t| t.team == other).min_by(|a, b| a.pos.distance(u.pos).total_cmp(&b.pos.distance(u.pos)));
            // What comes first in its part, if it's not done with it: by
            // its way round, or to the rally point.
            let role = self.teams[mine].duties.get(&e).map_or(Role::Assault, |d| d.role);
            let first = self.teams[mine].duties.get_mut(&e).filter(|d| !d.done).and_then(|duty| {
                let (spot, by) = match duty.role {
                    Role::Flank(k) => (*ways.get(k)?, true),
                    Role::Rally => (rally[mine], false),
                    _ => return None,
                };
                if clock - duty.since > GIVE_UP || (by && u.pos.distance(spot.0) < PASSED) {
                    duty.done = true;
                    return None;
                }
                Some(Order { at: spot.0, cell: spot.1, near: if by { 1.0 } else { RALLIED * 0.5 }, urgent: false, pass: by })
            });
            let order = match self.mode {
                Mode::Goal | Mode::Chopsticks | Mode::Golf | Mode::Crates | Mode::Marbles | Mode::Demolition => None,
                Mode::Skirmish => {
                    if u.pos.distance(bases[other]) < REACHED {
                        self.teams[mine].reached.insert(e);
                    }
                    let reached = self.teams[mine].reached.contains(&e);
                    match (reached, first, role) {
                        (true, ..) | (_, None, Role::Hunt) => match nearest() {
                            Some(t) => to(t.pos, t.cell, 1.5),
                            None => to(bases[other], their_base, 3.0),
                        },
                        (_, Some(first), _) => Some(first),
                        (_, None, Role::Defend) if holding[mine] => {
                            let near = |t: &&Unit| t.team == other && t.pos.distance(bases[mine]) < DEFEND;
                            match units.iter().filter(near).min_by(|a, b| a.pos.distance(u.pos).total_cmp(&b.pos.distance(u.pos))) {
                                Some(t) => to(t.pos, t.cell, 1.5),
                                None => to(bases[mine], base, 6.0),
                            }
                        }
                        _ => to(bases[other], their_base, 3.0),
                    }
                }
                Mode::Flags => {
                    let (ours, theirs) = (self.flags[mine], self.flags[other]);
                    if theirs.held == Held::Carried(u.who) {
                        Some(Order { at: bases[mine], cell: base, near: 0.3, urgent: true, pass: false })
                    } else if self.teams[mine].guards.contains(&e) {
                        match ours.held {
                            Held::Home => to(bases[mine], base, 6.0),
                            Held::Dropped(_) => to(ours.at, ours.cell, 0.3),
                            Held::Carried(_) => to(ours.at, ours.cell, 1.5),
                        }
                    } else {
                        match (theirs.held, first) {
                            (Held::Carried(_), _) => to(theirs.at, theirs.cell, 4.0),
                            // (Round, or by the rally point, only for one
                            // that's at home.)
                            (Held::Home, Some(first)) => Some(first),
                            _ => to(theirs.at, theirs.cell, 0.3),
                        }
                    }
                }
                Mode::Hill => match (first, role) {
                    (Some(first), _) => Some(first),
                    (None, Role::Screen) => to(rally[other].0, rally[other].1, RALLIED * 0.5),
                    _ => to(self.hill.at, Some(self.hill.cell), HILL * 0.4),
                },
            };
            out.push((e, order));
        }
        out
    }

    /// How the game stands, in a line.
    pub fn standing(&self) -> String {
        let team = |t: usize| match self.mode {
            Mode::Flags => format!("{} {}", NAMES[t], self.teams[t].points),
            Mode::Hill => format!("{} {:.1} s ({}+{})", NAMES[t], self.hill.held[t], self.teams[t].alive, self.teams[t].coming.len()),
            _ if self.respawn.is_some() => format!("{} {}+{} lost {}/{}", NAMES[t], self.teams[t].alive, self.teams[t].coming.len(), self.teams[t].lost, self.teams[t].size),
            _ => format!("{} {}+{}", NAMES[t], self.teams[t].alive, self.teams[t].coming.len()),
        };
        let end = self.winner.map(|t| format!(", {} won", NAMES[t])).unwrap_or_default();
        let flags = if self.mode == Mode::Flags { format!(", flags {:?} at {:.1} / {:?} at {:.1}", self.flags[BLUE].held, self.flags[BLUE].at, self.flags[RED].held, self.flags[RED].at) } else { String::new() };
        let hill = if self.mode == Mode::Hill { format!(", hill at {:.1} held by {:?}{}", self.hill.at, self.hill.holder.map(|t| NAMES[t]), if self.hill.contested { " (contested)" } else { "" }) } else { String::new() };
        let news = self.news.as_ref().map(|n| format!(" ({})", n.0)).unwrap_or_default();
        format!("{:?}: {}, {}{end}{flags}{hill}{news}", self.mode, team(BLUE), team(RED))
    }
}

/// An event in words, as the player's told it.
fn news(event: Event) -> String {
    let yours = |team: usize| if team == BLUE { "Your" } else { "The red" };
    let theirs = |team: usize| if team == BLUE { "your" } else { "the red" };
    match event {
        Event::Taken(RED, Who::Player) => "You have the red flag: take it to your base".into(),
        Event::Taken(team, _) if team == BLUE => "Red has your flag".into(),
        Event::Taken(..) => "Blue has the red flag".into(),
        Event::Dropped(team) => format!("{} flag is dropped", yours(team)),
        Event::Returned(team) => format!("{} flag is back at its base", yours(team)),
        Event::Hill(Some(BLUE), _) => "Your team holds the hill".into(),
        Event::Hill(Some(_), _) => "Red holds the hill".into(),
        Event::Hill(None, true) => "The hill is contested".into(),
        Event::Hill(None, false) => "No one holds the hill".into(),
        Event::Scored(team) => format!("{} captured {} flag", NAMES[team], theirs(1 - team)),
        Event::Won(team) => format!("{} wins", NAMES[team]),
    }
}

/// What's drawn of the game: a base's pad on the ground, its beam into the
/// sky (so tall), a team's flag.
#[derive(Component)]
enum Mark {
    Pad(usize),
    Beam(usize, f32),
    Flag(usize),
    /// The hill's pad, its beam (so tall), and a post on its rim.
    Hill,
    HillBeam(f32),
    Post,
}

/// What the hill's marks are drawn in, by who holds it: no one, blue, red;
/// the pad and the posts, then the beam.
#[derive(Resource)]
struct HillPaint {
    solid: [Handle<StandardMaterial>; 3],
    beam: [Handle<StandardMaterial>; 3],
}

pub struct ModePlugin;

impl Plugin for ModePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ModeSettings>()
            .init_resource::<Match>()
            .add_systems(Update, (mark_bases.run_if(resource_exists_and_changed::<CurrentWorld>), run, show).chain().after(CreatureSet));
    }
}

/// A team's colour.
fn colour(team: usize) -> Color {
    let [r, g, b] = COLORS[if team == BLUE { 1 } else { 0 }];
    Color::srgb_u8(r, g, b)
}

/// The bases of a new world played between teams, marked: a pad of each
/// team's colour, lit, a beam over it under an open sky (as over a goal),
/// and its flag, if that's the game; and the hill, if that is: a pad in its
/// middle, posts round its rim (on the ground there) and a beam, all in the
/// colour of whoever holds it ([`show`]).
fn mark_bases(
    mut commands: Commands,
    current: Res<CurrentWorld>,
    rules: Res<Match>,
    assets: Res<MazeAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    world: Option<ResMut<CollisionWorld>>,
) {
    if !rules.mode.teams() {
        return;
    }
    if rules.mode == Mode::Hill {
        let shades = [Color::srgb(0.85, 0.85, 0.8), colour(BLUE), colour(RED)];
        let solid = shades.map(|shade| materials.add(StandardMaterial { base_color: shade, emissive: shade.to_linear() * 1.5, ..default() }));
        let beam = shades.map(|shade| materials.add(StandardMaterial { base_color: shade.with_alpha(0.3), alpha_mode: AlphaMode::Add, unlit: true, fog_enabled: false, ..default() }));
        let floor = current.cell_floor(rules.hill.cell);
        let up = current.up(floor);
        let stood = if current.level() { Quat::IDENTITY } else { Quat::from_rotation_arc(Vec3::Y, up) };
        commands.spawn((MazeEntity, Mark::Hill, Mesh3d(meshes.add(Cylinder::new(1.5, 0.06))), MeshMaterial3d(solid[0].clone()), Transform::default()));
        let post = meshes.add(Cylinder::new(0.06, 1.4));
        let mut world = world;
        for k in 0..16 {
            let out = stood * Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / 16.0) * Vec3::X * HILL;
            // (On the ground there, if there's any near the hill's level.)
            let (top, bottom) = (floor + out + up * 6.0, floor + out - up * 6.0);
            let ground = world.as_mut().and_then(|w| w.raycast_static(top, bottom)).map_or(floor + out, |(t, _)| top.lerp(bottom, t));
            commands.spawn((MazeEntity, Mark::Post, Mesh3d(post.clone()), MeshMaterial3d(solid[0].clone()), Transform::from_translation(ground + up * 0.7).with_rotation(stood)));
        }
        if !current.settings.enclosed() {
            let height = (current.bounds().1.y - floor.y + 60.0).max(120.0);
            commands.spawn((
                MazeEntity,
                Mark::HillBeam(height),
                bevy::light::NotShadowCaster,
                Mesh3d(assets.beacon_mesh.clone()),
                MeshMaterial3d(beam[0].clone()),
                Transform::from_scale(Vec3::new(1.0, height, 1.0)),
            ));
        }
        commands.insert_resource(HillPaint { solid, beam });
    }
    let pad = meshes.add(Cylinder::new(1.5, 0.06));
    let pole = meshes.add(Cylinder::new(0.035, 2.4));
    let cloth = meshes.add(Cuboid::new(0.8, 0.5, 0.025));
    let wood = materials.add(StandardMaterial { base_color: Color::srgb(0.75, 0.72, 0.65), perceptual_roughness: 0.7, ..default() });
    for team in [BLUE, RED] {
        let shade = colour(team);
        let glow = shade.to_linear() * 1.5;
        let lit = materials.add(StandardMaterial { base_color: shade, emissive: glow, ..default() });
        let light = PointLight { color: shade, intensity: 150_000.0, range: 14.0, shadow_maps_enabled: false, ..default() };
        commands.spawn((MazeEntity, Mark::Pad(team), Mesh3d(pad.clone()), MeshMaterial3d(lit.clone()), Transform::default(), children![(light, Transform::from_xyz(0.0, 1.3, 0.0))]));
        if !current.settings.enclosed() {
            let base = current.cell_floor(rules.teams[team].base);
            let height = (current.bounds().1.y - base.y + 60.0).max(120.0);
            let beam = materials.add(StandardMaterial { base_color: shade.with_alpha(0.3), alpha_mode: AlphaMode::Add, unlit: true, fog_enabled: false, ..default() });
            commands.spawn((
                MazeEntity,
                Mark::Beam(team, height),
                bevy::light::NotShadowCaster,
                Mesh3d(assets.beacon_mesh.clone()),
                MeshMaterial3d(beam),
                Transform::from_scale(Vec3::new(1.0, height, 1.0)),
            ));
        }
        if rules.mode == Mode::Flags {
            commands.spawn((
                MazeEntity,
                Mark::Flag(team),
                Transform::default(),
                Visibility::default(),
                children![
                    (Mesh3d(pole.clone()), MeshMaterial3d(wood.clone()), Transform::from_xyz(0.0, 1.2, 0.0)),
                    (Mesh3d(cloth.clone()), MeshMaterial3d(lit), Transform::from_xyz(0.42, 2.1, 0.0)),
                ],
            ));
        }
    }
}

/// A unit of `team` brought in at its base: `species`, armed or not as the
/// settings have it, standing somewhere round the base.
#[allow(clippy::too_many_arguments)]
fn enlist(commands: &mut Commands, assets: &CreatureAssets, current: &CurrentWorld, cfg: &EnemySettings, rules: &Match, team: usize, species: Species, rng: &mut Rng) -> Entity {
    let cells = &rules.teams[team].muster;
    // (A brute where there's room for it: the base itself.)
    let cell = if species == Species::Brute { rules.teams[team].base } else { cells[rng.below(cells.len())] };
    let (pos, frame) = enemies::footing(current, cell, species, 0.8, rng);
    let armed = (rng.below(1000) as f32) < rules.armed * 1000.0;
    let weapon = if armed { enemies::arms_of(rng, &rules.weapons) } else { Weapon::Empty };
    // (Toughened as enemies are, if they are.)
    let toughness = if SIDES[team].against_player() { cfg.toughness } else { 1.0 };
    let brain = Brain::new(species, pos, toughness, rng).with_side(SIDES[team]).with_weapon(weapon).with_length(cfg.centipede_length as usize).with_build(cfg.stalker_plan, cfg.stalker_span);
    enemies::spawn(commands, assets, crate::spawn::standing(brain, frame), rng)
}

/// The game going on: units arriving, the rules kept, the creatures told
/// where to go.
#[allow(clippy::too_many_arguments)]
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut game: ResMut<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut rules: ResMut<Match>,
    (player, tracker, combat): (Res<Player>, Res<CellTracker>, Res<Combat>),
    (assets, mut rng, cfg): (Res<CreatureAssets>, ResMut<CreatureRng>, Res<EnemySettings>),
    mut sfx: ResMut<Sfx>,
    mut world: ResMut<CollisionWorld>,
    mut creatures: Query<(Entity, &mut Creature)>,
) {
    let Some(current) = current else { return };
    if !rules.mode.teams() || !game.simulating() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let rules = &mut *rules;
    rules.clock += dt;
    if let Some((_, left)) = &mut rules.news {
        *left -= dt;
    }
    rules.news = rules.news.take().filter(|n| n.1 > 0.0);
    // Those due, in.
    let mut fresh = [0; 2];
    for team in [BLUE, RED] {
        while rules.teams[team].coming.front().is_some_and(|c| c.0 <= rules.clock) {
            let Some((_, species)) = rules.teams[team].coming.pop_front() else { break };
            enlist(&mut commands, &assets, &current, &cfg, rules, team, species, &mut rng.0);
            fresh[team] += 1;
        }
    }
    let mut units: Vec<Unit> = Vec::new();
    if !player.dead {
        units.push(Unit { who: Who::Player, team: BLUE, pos: player.pos, cell: tracker.cell, species: None });
    }
    for (e, c) in &creatures {
        let b = &c.brain;
        if let Some(team) = SIDES.iter().position(|s| *s == b.side).filter(|_| b.alive()) {
            units.push(Unit { who: Who::Creature(e), team, pos: b.body.pos, cell: b.cell, species: Some(b.species) });
        }
    }
    let bases = [BLUE, RED].map(|t| stood(&current, rules.teams[t].base));
    rules.hill.at = stood(&current, rules.hill.cell);
    let died = rules.died(combat.deaths, current.is_changed());
    let events = rules.referee(&units, fresh, bases, died, |p| current.lost(p, &mut world), dt);
    for event in &events {
        match *event {
            Event::Won(team) => {
                (game.won, game.win_dialog) = (Some(game.elapsed), true);
                // (Lost: the same tune, slow and low.)
                sfx.cue(Sound::Win, None, 1.0, if team == BLUE { 1.0 } else { 0.6 });
            }
            Event::Scored(_) => sfx.play(Sound::PickupHealth),
            _ => sfx.play(Sound::PickupAmmo),
        }
        rules.news = Some((news(*event), NEWS));
    }
    rules.orders -= dt;
    if rules.orders <= 0.0 || !events.is_empty() {
        rules.orders = ORDERS;
        for (e, order) in rules.orders(&units, bases) {
            if let Ok((_, mut c)) = creatures.get_mut(e) {
                c.brain.order = order;
            }
        }
    }
}

/// The bases and the flags drawn where they are: on the ground as it is
/// now, a flag standing at its base (turning slowly), over whoever carries
/// it, or where it was dropped. (One the player carries isn't drawn from
/// their own eyes: it would be in their face.)
#[allow(clippy::type_complexity)]
fn show(
    time: Res<Time>,
    current: Option<Res<CurrentWorld>>,
    rules: Res<Match>,
    player: Res<Player>,
    paint: Option<Res<HillPaint>>,
    mut marks: Query<(&Mark, &mut Transform, &mut Visibility, Option<&mut MeshMaterial3d<StandardMaterial>>)>,
) {
    let Some(current) = current else { return };
    if !rules.mode.teams() {
        return;
    }
    let upright = |at: Vec3| if current.level() { Quat::IDENTITY } else { Quat::from_rotation_arc(Vec3::Y, current.up(at)) };
    // (The hill's in the colour of whoever holds it.)
    let held = rules.hill.holder.map_or(0, |team| team + 1);
    for (mark, mut tf, mut seen, material) in &mut marks {
        if let (Mark::Hill | Mark::HillBeam(_) | Mark::Post, Some(paint), Some(mut material)) = (mark, &paint, material) {
            let want = if matches!(mark, Mark::HillBeam(_)) { &paint.beam[held] } else { &paint.solid[held] };
            if material.0 != *want {
                material.0 = want.clone();
            }
        }
        match *mark {
            Mark::Hill => {
                let floor = current.cell_floor(rules.hill.cell);
                (tf.translation, tf.rotation) = (floor + current.up(floor) * 0.03, upright(floor));
            }
            Mark::HillBeam(height) => {
                let floor = current.cell_floor(rules.hill.cell);
                (tf.translation, tf.rotation) = (floor + current.up(floor) * (height / 2.0), upright(floor));
            }
            Mark::Post => {}
            Mark::Pad(team) => {
                let floor = current.cell_floor(rules.teams[team].base);
                (tf.translation, tf.rotation) = (floor + current.up(floor) * 0.03, upright(floor));
            }
            Mark::Beam(team, height) => {
                let floor = current.cell_floor(rules.teams[team].base);
                (tf.translation, tf.rotation) = (floor + current.up(floor) * (height / 2.0), upright(floor));
            }
            Mark::Flag(team) => {
                let flag = rules.flags[team];
                let up = current.up(flag.at);
                // (At its base, by the edge of the pad: not where whoever
                // comes back to life there stands.)
                let aside = if flag.held == Held::Home { upright(flag.at) * Vec3::X * 1.3 } else { Vec3::ZERO };
                let (at, turn) = match flag.held {
                    Held::Carried(_) => (flag.at, 0.0),
                    _ => (flag.at - up * (HALF + RADIUS) + aside, time.elapsed_secs() * 0.8),
                };
                (tf.translation, tf.rotation) = (at, upright(flag.at) * Quat::from_rotation_y(turn));
                let hidden = flag.held == Held::Carried(Who::Player) && !player.third_person;
                *seen = if hidden { Visibility::Hidden } else { Visibility::Inherited };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn who(k: u32) -> Who {
        Who::Creature(Entity::from_raw_u32(k).unwrap())
    }

    fn unit(k: u32, team: usize, pos: Vec3) -> Unit {
        Unit { who: who(k), team, pos, cell: None, species: Some(Species::Walker) }
    }

    const BASES: [Vec3; 2] = [Vec3::new(0.0, 1.0, 0.0), Vec3::new(40.0, 1.0, 0.0)];

    fn game(mode: Mode) -> Match {
        let mut m = Match { mode, goal: 2, ..default() };
        for t in 0..2 {
            m.teams[t].base = t as u32;
            m.flags[t] = Flag { held: Held::Home, at: BASES[t], cell: Some(t as u32) };
        }
        m
    }

    #[test]
    fn a_team_is_its_kinds_by_their_weights_and_as_many_as_asked_for() {
        let mut mix = [0; Species::COUNT];
        (mix[Species::Walker as usize], mix[Species::Fly as usize], mix[Species::Brute as usize]) = (6, 1, 1);
        // (Wildlife has no place in one, whatever its weight.)
        mix[Species::Sheep as usize] = 50;
        let count = |units: &[Species], s: Species| units.iter().filter(|u| **u == s).count();
        let units = roster(16, &mix, &mut Rng::new(1));
        assert_eq!((units.len(), count(&units, Species::Walker), count(&units, Species::Fly), count(&units, Species::Brute)), (16, 12, 2, 2));
        // What doesn't divide goes to those furthest short: 7 of 6:1:1 is
        // 5.25, 0.875, 0.875.
        let units = roster(7, &mix, &mut Rng::new(1));
        assert_eq!((units.len(), count(&units, Species::Walker), count(&units, Species::Fly), count(&units, Species::Brute)), (7, 5, 1, 1));
        // The same seed, the same team; with no weights at all, walkers.
        assert_eq!(roster(16, &mix, &mut Rng::new(5)), roster(16, &mix, &mut Rng::new(5)));
        assert_ne!(roster(16, &mix, &mut Rng::new(5)), roster(16, &mix, &mut Rng::new(6)));
        assert_eq!(roster(3, &[0; Species::COUNT], &mut Rng::new(1)), vec![Species::Walker; 3]);
        assert!(roster(0, &mix, &mut Rng::new(1)).is_empty());
    }

    #[test]
    fn some_units_are_there_at_the_start_and_the_rest_come_evenly() {
        assert_eq!(arrivals(6, 0.5, 60.0), vec![0.0, 0.0, 0.0, 20.0, 40.0, 60.0]);
        assert_eq!(arrivals(4, 1.0, 60.0), vec![0.0; 4]);
        assert_eq!(arrivals(2, 0.0, 10.0), vec![5.0, 10.0]);
        assert!(arrivals(0, 0.5, 60.0).is_empty());
    }

    #[test]
    fn a_skirmish_ends_when_a_team_has_no_one_alive_or_to_come() {
        let player = Unit { who: Who::Player, team: BLUE, pos: BASES[BLUE], cell: None, species: None };
        let (blue, red) = (unit(1, BLUE, BASES[BLUE]), unit(2, RED, BASES[RED]));
        let mut m = game(Mode::Skirmish);
        m.teams[RED].coming.push_back((30.0, Species::Walker));
        // Red's last one alive is dead, but there's another to come.
        assert!(m.referee(&[player, blue], [0, 0], BASES, false, |_| false, 0.1).is_empty() && m.winner.is_none());
        // Brought in this moment, it counts though no one sees it yet.
        m.teams[RED].coming.clear();
        assert!(m.referee(&[player, blue], [0, 1], BASES, false, |_| false, 0.1).is_empty());
        assert_eq!(m.teams[RED].alive, 1);
        assert_eq!(m.referee(&[player, blue], [0, 0], BASES, false, |_| false, 0.1), vec![Event::Won(BLUE)]);
        assert_eq!(m.winner, Some(BLUE));
        // Blue with no units left goes on while the player lives: their
        // death ends it (dying with units left doesn't).
        let mut m = game(Mode::Skirmish);
        assert!(m.referee(&[player, blue, red], [0, 0], BASES, true, |_| false, 0.1).is_empty());
        assert!(m.referee(&[player, red], [0, 0], BASES, false, |_| false, 0.1).is_empty());
        assert_eq!(m.referee(&[player, red], [0, 0], BASES, true, |_| false, 0.1), vec![Event::Won(RED)]);
        // (Lying dead already as the last of them falls: the same.)
        let mut m = game(Mode::Skirmish);
        assert_eq!(m.referee(&[red], [0, 0], BASES, false, |_| false, 0.1), vec![Event::Won(RED)]);
    }

    #[test]
    fn a_death_in_the_last_world_doesnt_lose_a_skirmish_fought_alone_in_the_next() {
        // Killed in one world (a skirmish lost alone, say), then a new one
        // made: in the frame it's made the player's deaths are still the
        // last world's, one more than this game had counted, and that was
        // taken for a death in it. Alone against red that's the end: every
        // such skirmish after the first one lost was lost as it began.
        let player = Unit { who: Who::Player, team: BLUE, pos: BASES[BLUE], cell: None, species: None };
        let red = unit(2, RED, BASES[RED]);
        let mut m = game(Mode::Skirmish);
        let died = m.died(1, true);
        assert!(!died && m.referee(&[player, red], [0, 0], BASES, died, |_| false, 0.1).is_empty());
        // (The count's put back to nothing for the new world: no death either.)
        let died = m.died(0, false);
        assert!(!died && m.referee(&[player, red], [0, 0], BASES, died, |_| false, 0.1).is_empty());
        // Killed in this one: that's the end of it.
        let died = m.died(1, false);
        assert!(died && !m.died(1, false));
        assert_eq!(m.referee(&[red], [0, 0], BASES, died, |_| false, 0.1), vec![Event::Won(RED)]);
    }

    #[test]
    fn a_flag_is_taken_carried_home_for_a_point_dropped_and_returned() {
        let mut m = game(Mode::Flags);
        let step = |m: &mut Match, units: &[Unit]| m.referee(units, [0, 0], BASES, false, |_| false, 0.1);
        let mid = Vec3::new(20.0, 1.0, 0.0);
        // Its own team at it doesn't take it; the other team does.
        assert!(step(&mut m, &[unit(2, RED, BASES[RED])]).is_empty());
        assert_eq!(step(&mut m, &[unit(1, BLUE, BASES[RED] + Vec3::X)]), vec![Event::Taken(RED, who(1))]);
        // It goes where its carrier goes, and scores at their base.
        assert!(step(&mut m, &[unit(1, BLUE, mid)]).is_empty());
        assert_eq!((m.flags[RED].held, m.flags[RED].at), (Held::Carried(who(1)), mid));
        assert_eq!(step(&mut m, &[unit(1, BLUE, BASES[BLUE] + Vec3::Z)]), vec![Event::Scored(BLUE)]);
        assert_eq!((m.teams[BLUE].points, m.flags[RED].held, m.flags[RED].at), (1, Held::Home, BASES[RED]));
        // Taken again, its carrier killed: it lies where they were, until
        // one of its own team gets to it.
        step(&mut m, &[unit(1, BLUE, BASES[RED])]);
        step(&mut m, &[unit(1, BLUE, mid)]);
        assert_eq!(step(&mut m, &[unit(2, RED, BASES[RED])]), vec![Event::Dropped(RED)]);
        assert!(matches!(m.flags[RED].held, Held::Dropped(_)) && m.flags[RED].at == mid);
        assert_eq!(step(&mut m, &[unit(2, RED, mid + Vec3::X)]), vec![Event::Returned(RED)]);
        assert_eq!(m.flags[RED].at, BASES[RED]);
        // Dropped and left, it's home after a while; dropped off the world,
        // at once.
        step(&mut m, &[unit(1, BLUE, BASES[RED])]);
        step(&mut m, &[]);
        let mut waited = 0.0;
        while m.flags[RED].held != Held::Home {
            step(&mut m, &[]);
            waited += 0.1;
            assert!(waited < RETURN + 1.0, "never went home");
        }
        assert!(waited > RETURN - 1.0, "home after only {waited} s");
        step(&mut m, &[unit(1, BLUE, BASES[RED])]);
        step(&mut m, &[]);
        assert_eq!(m.referee(&[], [0, 0], BASES, false, |_| true, 0.1), vec![Event::Returned(RED)]);
        // A dropped flag is the other team's to take up again where it lies.
        step(&mut m, &[unit(1, BLUE, BASES[RED])]);
        step(&mut m, &[unit(1, BLUE, mid)]);
        step(&mut m, &[]);
        assert_eq!(step(&mut m, &[unit(3, BLUE, mid)]), vec![Event::Taken(RED, who(3))]);
        // The second point wins it; nothing more happens after.
        assert_eq!(step(&mut m, &[unit(3, BLUE, BASES[BLUE])]), vec![Event::Scored(BLUE), Event::Won(BLUE)]);
        assert!(step(&mut m, &[unit(3, BLUE, BASES[RED])]).is_empty() && m.flags[RED].held == Held::Home);
        // The player takes and scores as anyone on blue does; red, likewise.
        let mut m = game(Mode::Flags);
        let player = |pos: Vec3| Unit { who: Who::Player, team: BLUE, pos, cell: None, species: None };
        assert_eq!(step(&mut m, &[player(BASES[RED]), unit(2, RED, BASES[BLUE])]), vec![Event::Taken(BLUE, who(2)), Event::Taken(RED, Who::Player)]);
        assert_eq!(step(&mut m, &[player(BASES[BLUE]), unit(2, RED, BASES[RED])]), vec![Event::Scored(RED), Event::Scored(BLUE)]);
        assert_eq!((m.teams[BLUE].points, m.teams[RED].points), (1, 1));
    }

    #[test]
    fn units_are_sent_to_the_other_base_then_after_whoever_is_nearest() {
        let mut m = game(Mode::Skirmish);
        let far = unit(9, RED, Vec3::new(40.0, 1.0, 30.0));
        let order = |m: &mut Match, units: &[Unit]| m.orders(units, BASES)[0].1.expect("an order");
        let me = |pos: Vec3| unit(1, BLUE, pos);
        assert_eq!(order(&mut m, &[me(BASES[BLUE]), far]).at, BASES[RED]);
        // At the other base, and from then on: after the nearest of them.
        assert_eq!(order(&mut m, &[me(BASES[RED] + Vec3::X), far]).at, far.pos);
        assert_eq!(order(&mut m, &[me(BASES[BLUE]), far]).at, far.pos);
        // (No one of them about: at their base, for those to come.)
        assert_eq!(order(&mut m, &[me(BASES[BLUE])]).at, BASES[RED]);
        // Red comes for the player as for any of blue; the player gets no
        // orders.
        let player = Unit { who: Who::Player, team: BLUE, pos: Vec3::new(3.0, 1.0, 0.0), cell: None, species: None };
        let orders = m.orders(&[player, unit(2, RED, BASES[BLUE])], BASES);
        assert_eq!((orders.len(), orders[0].1.map(|o| o.at)), (1, Some(player.pos)));
    }

    #[test]
    fn a_flag_carrier_runs_home_and_the_rest_guard_or_go_for_the_other_flag() {
        let mut m = game(Mode::Flags);
        // (One in three keeps to their own flag: the one nearest it. Two
        // have no one to spare.)
        let (guard, raider) = (3, 4);
        let at = Vec3::new(10.0, 1.0, 5.0);
        let orders = m.orders(&[unit(raider, BLUE, at), unit(5, BLUE, at)], BASES);
        assert!(orders.iter().all(|o| o.1.is_some_and(|o| o.at == BASES[RED])), "{orders:?}");
        let orders = m.orders(&[unit(guard, BLUE, at - Vec3::X), unit(raider, BLUE, at), unit(5, BLUE, at)], BASES);
        let order = |k: usize| orders[k].1.expect("an order");
        assert!(order(0).at == BASES[BLUE] && order(0).near > 3.0, "{:?}", order(0));
        assert!(order(1).at == BASES[RED] && order(1).near < 1.0 && !order(1).urgent, "{:?}", order(1));
        // With the red flag: home, whoever's about. The guard goes after
        // blue's own once it's taken.
        m.flags[RED] = Flag { held: Held::Carried(who(raider)), at, cell: None };
        m.flags[BLUE] = Flag { held: Held::Carried(who(8)), at: at * 2.0, cell: None };
        let orders = m.orders(&[unit(guard, BLUE, at), unit(raider, BLUE, at), unit(7, BLUE, at)], BASES);
        let order = |k: usize| orders[k].1.expect("an order");
        assert_eq!(order(0).at, at * 2.0);
        assert!(order(1).at == BASES[BLUE] && order(1).urgent, "{:?}", order(1));
        // (Another raider keeps with the one carrying it.)
        assert!(order(2).at == at && order(2).near > 2.0, "{:?}", order(2));
    }

    #[test]
    fn the_hill_is_held_by_a_team_alone_on_it_and_holding_it_long_enough_wins() {
        let mut m = game(Mode::Hill);
        (m.hill.at, m.hold) = (Vec3::new(20.0, 1.0, 0.0), 2.0);
        let step = |m: &mut Match, units: &[Unit]| m.referee(units, [0, 0], BASES, false, |_| false, 0.5);
        let (on, off) = (m.hill.at + Vec3::X * 3.0, m.hill.at + Vec3::X * (HILL + 1.0));
        // No one on it: no one's. One team on it: theirs, and the time
        // counts for them.
        assert!(step(&mut m, &[unit(1, BLUE, off), unit(2, RED, BASES[RED])]).is_empty() && m.hill.holder.is_none());
        assert_eq!(step(&mut m, &[unit(1, BLUE, on), unit(2, RED, off)]), vec![Event::Hill(Some(BLUE), false)]);
        assert!(step(&mut m, &[unit(1, BLUE, on)]).is_empty());
        assert_eq!(m.hill.held, [1.0, 0.0]);
        // Both on it: contested, and no one's time counts.
        assert_eq!(step(&mut m, &[unit(1, BLUE, on), unit(2, RED, on)]), vec![Event::Hill(None, true)]);
        assert_eq!(m.hill.held, [1.0, 0.0]);
        // Red alone; then the player alone, who holds it for blue as anyone
        // of it does: long enough in all, and blue's won.
        let player = Unit { who: Who::Player, team: BLUE, pos: on, cell: None, species: None };
        assert_eq!(step(&mut m, &[unit(2, RED, on)]), vec![Event::Hill(Some(RED), false)]);
        assert_eq!(step(&mut m, &[player]), vec![Event::Hill(Some(BLUE), false)]);
        assert_eq!(step(&mut m, &[player]), vec![Event::Won(BLUE)]);
        assert_eq!((m.winner, m.hill.held), (Some(BLUE), [2.0, 0.5]));
    }

    #[test]
    fn units_killed_come_back_if_theyre_to_and_a_skirmish_is_then_lost_by_units_killed() {
        let step = |m: &mut Match, units: &[Unit]| m.referee(units, [0, 0], BASES, false, |_| false, 0.1);
        let (a, b, c, d) = (unit(1, BLUE, BASES[BLUE]), unit(2, BLUE, BASES[BLUE]), unit(3, RED, BASES[RED]), unit(4, RED, BASES[RED]));
        let mut m = game(Mode::Skirmish);
        (m.respawn, m.clock) = (Some(5.0), 10.0);
        (m.teams[BLUE].size, m.teams[RED].size) = (2, 2);
        // (One due later already: the one killed comes in before it.)
        m.teams[RED].coming.push_back((40.0, Species::Fly));
        assert!(step(&mut m, &[a, b, c, d]).is_empty());
        // One of red's killed: counted, and due at its base again 5 s on.
        assert!(step(&mut m, &[a, b, c]).is_empty());
        assert_eq!((m.teams[RED].lost, m.lives(RED)), (1, 1));
        assert_eq!(m.teams[RED].coming, VecDeque::from([(15.0, Species::Walker), (40.0, Species::Fly)]));
        // Back, and another killed: red's lost as many as it has units, and
        // is beaten, whoever's standing.
        assert!(step(&mut m, &[a, b, c, unit(5, RED, BASES[RED])]).is_empty());
        assert_eq!(step(&mut m, &[a, b, unit(5, RED, BASES[RED])]), vec![Event::Won(BLUE)]);
        // Blue, likewise, the player alive or not.
        let player = Unit { who: Who::Player, team: BLUE, pos: BASES[BLUE], cell: None, species: None };
        let mut m = game(Mode::Skirmish);
        m.respawn = Some(5.0);
        (m.teams[BLUE].size, m.teams[RED].size) = (1, 2);
        assert!(step(&mut m, &[player, a, c]).is_empty());
        assert_eq!(step(&mut m, &[player, c]), vec![Event::Won(RED)]);
        // A player with no allies is in it until they're killed, units
        // coming back or not.
        for respawn in [Some(5.0), None] {
            let mut m = game(Mode::Skirmish);
            m.respawn = respawn;
            (m.teams[BLUE].size, m.teams[RED].size) = (0, 2);
            assert!(step(&mut m, &[player, c, d]).is_empty(), "{respawn:?}");
            assert_eq!(m.referee(&[c, d], [0, 0], BASES, true, |_| false, 0.1), vec![Event::Won(RED)], "{respawn:?}");
        }
        // With no one coming back, no one does, and a team's in it until
        // it's all gone.
        let mut m = game(Mode::Skirmish);
        (m.teams[BLUE].size, m.teams[RED].size) = (2, 2);
        assert!(step(&mut m, &[a, c, d]).is_empty());
        assert!(step(&mut m, &[a, c]).is_empty());
        assert!(m.teams[RED].lost == 1 && m.teams[RED].coming.is_empty());
        assert_eq!(step(&mut m, &[a]), vec![Event::Won(BLUE)]);
    }

    #[test]
    fn the_units_of_a_team_go_about_a_skirmish_in_different_ways() {
        let (round, rally, home) = (Vec3::new(20.0, 1.0, 30.0), Vec3::new(12.0, 1.0, 0.0), BASES[BLUE]);
        let fresh = || {
            let mut m = game(Mode::Skirmish);
            m.ways = vec![(round, None)];
            m.rally = [(rally, None), (Vec3::new(28.0, 1.0, 0.0), None)];
            m
        };
        let orders = |m: &mut Match, blue: &[Unit], red: &[Unit]| -> Vec<Order> {
            let all: Vec<Unit> = blue.iter().chain(red).copied().collect();
            m.orders(&all, BASES).into_iter().take(blue.len()).map(|o| o.1.expect("an order")).collect()
        };
        let mut m = fresh();
        let mut blue: Vec<Unit> = (1..=10).map(|k| unit(k, BLUE, home)).collect();
        let foe = unit(20, RED, Vec3::new(40.0, 1.0, 25.0));
        // In turn: straight for the other base; round by another way (the
        // only one there is, for both that go round); to the rally point;
        // after whoever's nearest; keeping to their own base.
        let o = orders(&mut m, &blue, &[foe]);
        assert!(o[0].at == BASES[RED] && o[5].at == BASES[RED] && o[9].at == BASES[RED], "{o:?}");
        assert!(o[1].at == round && o[1].pass && o[6].at == round, "{o:?}");
        assert!(o[2].at == rally && o[3].at == rally && o[7].at == rally && !o[2].pass, "{o:?}");
        assert_eq!(o[4].at, foe.pos);
        assert!(o[8].at == home && o[8].near > 3.0, "{:?}", o[8]);
        // Been by the point on the way round: on to their base. One at the
        // rally point waits there for the others.
        (blue[1].pos, blue[2].pos) = (round + Vec3::X * 2.0, rally);
        let o = orders(&mut m, &blue, &[foe]);
        assert!(o[1].at == BASES[RED] && !o[1].pass && o[2].at == rally && o[6].at == round, "{o:?}");
        // All three there: on together.
        (blue[3].pos, blue[7].pos) = (rally + Vec3::Z, rally - Vec3::Z);
        let o = orders(&mut m, &blue, &[foe]);
        assert!([2, 3, 7].iter().all(|k| o[*k].at == BASES[RED]), "{o:?}");
        // Someone of the other team near the base: the one keeping it goes
        // out to them. Left the only one of its team: for their base, as
        // the rest did.
        let near = unit(21, RED, home + Vec3::X * 10.0);
        assert_eq!(orders(&mut m, &blue, &[foe, near])[8].at, near.pos);
        assert_eq!(orders(&mut m, &blue[8..9], &[foe])[0].at, BASES[RED]);
        // One at the rally point with another still on the way waits only
        // so long; and one a long time getting to its point on the way
        // round gives it up.
        let mut m = fresh();
        let mut blue: Vec<Unit> = (1..=4).map(|k| unit(k, BLUE, home)).collect();
        blue[2].pos = rally;
        assert!(orders(&mut m, &blue, &[foe])[2].at == rally);
        m.clock += RALLY_WAIT - 1.0;
        assert!(orders(&mut m, &blue, &[foe])[2].at == rally);
        m.clock += 2.0;
        let o = orders(&mut m, &blue, &[foe]);
        assert!(o[2].at == BASES[RED] && o[3].at == rally && o[1].at == round, "{o:?}");
        m.clock += GIVE_UP;
        let o = orders(&mut m, &blue, &[foe]);
        assert!(o[1].at == BASES[RED] && o[3].at == BASES[RED], "{o:?}");
        // With no way round, those who'd go by one go straight.
        let mut m = game(Mode::Skirmish);
        assert_eq!(orders(&mut m, &blue, &[foe])[1].at, BASES[RED]);
    }

    #[test]
    fn units_go_for_the_hill_or_stand_in_the_other_teams_way_to_it() {
        let mut m = game(Mode::Hill);
        m.hill.at = Vec3::new(20.0, 1.0, 0.0);
        m.rally = [(Vec3::new(12.0, 1.0, 0.0), None), (Vec3::new(28.0, 1.0, 0.0), None)];
        m.ways = vec![(Vec3::new(20.0, 1.0, 30.0), None)];
        let units: Vec<Unit> = (1..=6).map(|k| unit(k, BLUE, BASES[BLUE])).chain((11..=14).map(|k| unit(k, RED, BASES[RED]))).collect();
        let o: Vec<Order> = m.orders(&units, BASES).into_iter().map(|o| o.1.expect("an order")).collect();
        // Blue: two for the hill (to well inside it), one round, one in
        // red's way (their rally point), one for the hill, one to rally.
        assert!(o[0].at == m.hill.at && o[1].at == m.hill.at && o[4].at == m.hill.at && o[0].near < HILL, "{o:?}");
        assert!(o[2].at == m.ways[0].0 && o[3].at == m.rally[RED].0 && o[5].at == m.rally[BLUE].0, "{o:?}");
        // Red's fourth: in blue's way.
        assert_eq!(o[9].at, m.rally[BLUE].0);
    }

    /// A world for a game to be made in.
    fn world(kind: Option<procedural::Kind>, seed: u64) -> CurrentWorld {
        use crate::{Category, Level, MazeSettings};
        match kind {
            Some(kind) => {
                let procedural = procedural::ProcSettings { kind, ..default() };
                let settings = MazeSettings { category: Category::Procedural, procedural, seed, ..default() };
                let w = procedural::generate(&settings.procedural, seed).expect("a world");
                CurrentWorld { level: Level::Procedural(Box::new(w)), settings, generation_ms: 0.0, triangles: 0, vertices: 0 }
            }
            None => {
                let s = MazeSettings { size_2d: [8, 8], cell_size_2d: 4.0, seed, braid: 0.0, ..default() };
                let maze = crate::maze::Maze::generate(crate::geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
                CurrentWorld { level: Level::Maze { maze, build: s.build_params(), polygons: (0, 0) }, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 }
            }
        }
    }

    #[test]
    fn a_game_has_its_bases_at_the_ends_its_hill_between_them_and_ways_round_where_there_are_any() {
        // Open ground: blue at the start, red where the goal would be; the
        // other way about, reversed, the player's home with blue.
        let current = world(Some(procedural::Kind::Terrain), 3);
        let (start, goal) = (current.start(), current.goal());
        let at = |c: u32| current.cell_floor(c);
        let settings = ModeSettings { mode: Mode::Hill, units: [300, 4], ..default() };
        let m = Match::new(&settings, &current);
        assert_eq!((m.teams[BLUE].base, m.teams[RED].base, m.home()), (start, goal, Some(start)));
        let back = Match::new(&ModeSettings { reverse: true, ..settings.clone() }, &current);
        assert_eq!((back.teams[BLUE].base, back.teams[RED].base, back.home()), (goal, start, Some(goal)));
        assert_eq!(Match::new(&ModeSettings::default(), &current).home(), None);
        // The hill about halfway; each team's rally point on its own side of
        // it; about the same hill, reversed, the rally points the other way
        // about.
        let direct = at(start).distance(at(goal));
        let (a, b) = (at(m.hill.cell).distance(at(start)), at(m.hill.cell).distance(at(goal)));
        assert!((a - b).abs() < 0.25 * direct && a < 0.75 * direct, "the hill {a} m from the start and {b} from the goal, {direct} m apart");
        let rally = |m: &Match, team: usize| m.rally[team].1.expect("a cell");
        assert!(at(rally(&m, BLUE)).distance(at(start)) < a && at(rally(&m, RED)).distance(at(goal)) < b);
        let same = |p: u32, q: u32| at(p).distance(at(q)) < 0.1 * direct;
        assert!(same(back.hill.cell, m.hill.cell) && same(rally(&back, BLUE), rally(&m, RED)) && same(rally(&back, RED), rally(&m, BLUE)));
        // Ways round, each well off the straight way and off the other.
        let path = current.path(start, goal);
        let off = |c: u32, from: &[u32]| from.iter().map(|p| at(*p).distance(at(c))).fold(f32::INFINITY, f32::min);
        let ways: Vec<u32> = m.ways.iter().map(|w| w.1.expect("a cell")).collect();
        assert_eq!(ways.len(), 2, "ways round at {ways:?}");
        assert!(ways.iter().all(|w| off(*w, &path) > 0.15 * direct) && at(ways[0]).distance(at(ways[1])) > 0.15 * direct, "{ways:?}, the bases {direct} m apart");
        // A big team's put down over more cells than a small one.
        assert!(m.teams[BLUE].muster.len() > 2 * m.teams[RED].muster.len(), "{} cells for 300, {} for 4", m.teams[BLUE].muster.len(), m.teams[RED].muster.len());
        assert!(m.teams[BLUE].muster.iter().all(|c| *c != start && at(*c).distance(at(start)) < 40.0));
        // A maze with one way through it has no way round.
        let current = world(None, 2);
        let m = Match::new(&settings, &current);
        assert!(m.ways.is_empty() && m.hill.cell != current.start() && m.hill.cell != current.goal());
    }

    #[test]
    fn a_game_is_made_with_its_bases_swapped_where_theres_no_way_back_from_the_goal() {
        // Pillars in the air, with drops on the way across that aren't
        // climbed again: a way from the start to the goal, none back. With
        // the bases swapped the way from blue's to red's was looked for,
        // there was none, and making the game fell over looking halfway
        // along it for the hill.
        let current = (1..=6).map(|seed| world(Some(procedural::Kind::Columns), seed)).find(|c| c.path(c.goal(), c.start()).is_empty()).expect("pillars with no way back");
        let (start, goal) = (current.start(), current.goal());
        assert!(current.path(start, goal).len() > 4);
        let settings = ModeSettings { mode: Mode::Hill, ..default() };
        let (m, back) = (Match::new(&settings, &current), Match::new(&ModeSettings { reverse: true, ..settings.clone() }, &current));
        assert_eq!((back.teams[BLUE].base, back.teams[RED].base), (goal, start));
        // The hill's between the bases all the same, where it is the usual
        // way about, and each team's rally point is on its own side of it.
        assert!(back.hill.cell != start && back.hill.cell != goal);
        let at = |c: u32| current.cell_floor(c);
        let near = |p: u32, q: u32| at(p).distance(at(q)) < 0.15 * at(start).distance(at(goal));
        let rally = |m: &Match, team: usize| m.rally[team].1.expect("a cell");
        assert!(near(back.hill.cell, m.hill.cell) && near(rally(&back, BLUE), rally(&m, RED)) && near(rally(&back, RED), rally(&m, BLUE)));
        // With no way either way, the bases themselves.
        assert_eq!(along(&current, &[], 0.5), None);
    }
}
