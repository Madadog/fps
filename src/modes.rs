//! What a world is played as ([`Mode`], picked on the menu's Game mode page
//! for the next world made): reaching its goal, as ever, or one of two
//! fights between teams, in which there's no goal: where it would be is the
//! other team's base.
//!
//! The teams are blue (the allies: the player's, its base at the start) and
//! red (the enemies, at what would be the goal). Each has so many units
//! ([`ModeSettings::units`]), of the kinds the settings' mix shares them out
//! among ([`roster`]): some there from the start, the rest arriving at their
//! base one at a time, evenly over a while ([`arrivals`]). No other fighting
//! creatures are scattered through such a world (the wildlife is, as set).
//! Whatever is put down on a side from the spawn menu fights for it, and
//! counts for it.
//!
//! A skirmish is over when a team is wiped out: none of it alive, none still
//! to come. The player comes back from the dead as ever while blue has
//! anyone left; with no one left, the player's death is blue's end. Units
//! with no one to fight march on the other base ([`Order`]), and from there
//! on whoever of the other team is nearest, wherever that is.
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
//! The rules are plain code on what's alive and where ([`Match::referee`],
//! [`Match::orders`]), so tests can play them without the ECS; the systems
//! here bring the units in, tell the creatures where to go, and draw the
//! bases and the flags.

use std::collections::{HashSet, VecDeque};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    /// Get from the start to the goal.
    #[default]
    Goal,
    Skirmish,
    Flags,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Goal, Mode::Skirmish, Mode::Flags];

    pub fn name(self) -> &'static str {
        match self {
            Mode::Goal => "Reach the goal",
            Mode::Skirmish => "Skirmish",
            Mode::Flags => "Capture the flag",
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
        }
    }

    /// The one named `name` (goal, skirmish, flags or ctf; by its start, any
    /// case).
    pub fn named(name: &str) -> Option<Mode> {
        let name = name.to_lowercase();
        let known = [("goal", Mode::Goal), ("skirmish", Mode::Skirmish), ("flags", Mode::Flags), ("ctf", Mode::Flags), ("capture", Mode::Flags)];
        known.into_iter().find(|(n, _)| !name.is_empty() && n.starts_with(&name)).map(|(_, m)| m)
    }

    /// Played between two teams, with no goal.
    pub fn teams(self) -> bool {
        self != Mode::Goal
    }
}

/// How the next world made is played.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct ModeSettings {
    pub mode: Mode,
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
}

impl Default for ModeSettings {
    fn default() -> Self {
        let mut mix = [0; Species::COUNT];
        for (species, weight) in [(Species::Walker, 6), (Species::Fly, 1), (Species::Ghost, 1), (Species::Brute, 1), (Species::Bomber, 1), (Species::Hopper, 1)] {
            mix[species as usize] = weight;
        }
        Self { mode: Mode::Goal, units: [12, 12], initial: 0.5, over: 60.0, mix, armed: 0.5, points: 3 }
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

#[derive(Clone, Debug, Default)]
pub struct Team {
    /// The cell its base is in, and those its units appear in (round it).
    pub base: u32,
    pub muster: Vec<u32>,
    /// Its units still to come: when (s into the game), and what.
    pub coming: VecDeque<(f32, Species)>,
    /// Its creatures alive now.
    pub alive: u32,
    /// Flags captured.
    pub points: u32,
    /// Those of it that have been to the other base (a skirmish); those
    /// that keep to its own flag (capture the flag).
    reached: HashSet<Entity>,
    guards: HashSet<Entity>,
}

/// Someone alive, for the rules: who, on which team, where (their middle)
/// and in which cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub who: Who,
    pub team: usize,
    pub pos: Vec3,
    pub cell: Option<u32>,
}

/// What just happened in the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A team's flag taken by someone, dropped, or home again.
    Taken(usize, Who),
    Dropped(usize),
    Returned(usize),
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
    /// The last thing that happened, in words, and how long it's shown (s).
    pub news: Option<(String, f32)>,
    armed: f32,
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

/// The cells a base's units appear in: those next to it, on about the same
/// level and out of doors (the base's own, with none such).
fn muster(current: &CurrentWorld, base: u32) -> Vec<u32> {
    let here = current.cell_floor(base);
    let up = current.up(here);
    let level = |c: &u32| {
        let d = current.cell_floor(*c) - here;
        let rise = d.dot(up);
        rise.abs() <= 0.5 * (d - up * rise).length() && d.length() < 16.0 && !current.indoor(*c)
    };
    let about: Vec<u32> = current.neighbours(base, 0.0).into_iter().filter(level).collect();
    if about.is_empty() { vec![base] } else { about }
}

impl Match {
    /// The game `settings` ask for in `current`, about to start: the teams'
    /// bases at its start and its goal, their units all still to come (the
    /// first of them at once).
    pub fn new(settings: &ModeSettings, current: &CurrentWorld) -> Match {
        let mut m = Match { mode: settings.mode, goal: settings.points.max(1), armed: settings.armed, ..default() };
        if !m.mode.teams() {
            return m;
        }
        for (team, base) in [current.start(), current.goal()].into_iter().enumerate() {
            // (The same seed for both: as many units, the same ones.)
            let mut rng = Rng::new(current.settings.seed ^ 0x7EA4_5EED);
            let n = settings.units[team];
            let coming = arrivals(n, settings.initial, settings.over).into_iter().zip(roster(n, &settings.mix, &mut rng)).collect();
            m.teams[team] = Team { base, muster: muster(current, base), coming, ..default() };
            m.flags[team] = Flag { held: Held::Home, at: stood(current, base), cell: Some(base) };
        }
        m
    }

    /// How many of a team are alive or still to come.
    pub fn left(&self, team: usize) -> u32 {
        self.teams[team].alive + self.teams[team].coming.len() as u32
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
        } else {
            let out = |t: usize| self.left(t) == 0;
            let player = units.iter().any(|u| u.who == Who::Player);
            self.winner = if out(RED) {
                Some(BLUE)
            } else if out(BLUE) && (died || !player) {
                Some(RED)
            } else {
                None
            };
        }
        events.extend(self.winner.map(Event::Won));
        events
    }

    /// Where each creature among `units` is to go when it has no one to
    /// fight (none: nowhere, as it pleases).
    pub fn orders(&mut self, units: &[Unit], bases: [Vec3; 2]) -> Vec<(Entity, Option<Order>)> {
        let to = |at: Vec3, cell: Option<u32>, near: f32| Some(Order { at, cell, near, urgent: false });
        let mut out = Vec::new();
        // Who keeps to their own flag: a third of each team's creatures
        // (of three or more), the same ones while they live, then whoever's
        // nearest their base.
        for team in [BLUE, RED].into_iter().filter(|_| self.mode == Mode::Flags) {
            let of: Vec<(Entity, f32)> = units.iter().filter(|u| u.team == team).filter_map(|u| Some((u.who.creature()?, u.pos.distance(bases[team])))).collect();
            let guards = &mut self.teams[team].guards;
            guards.retain(|g| of.iter().any(|(e, _)| e == g));
            let want = of.len() / 3;
            let mut spare: Vec<(Entity, f32)> = of.iter().copied().filter(|(e, _)| !guards.contains(e) && self.flags[1 - team].held != Held::Carried(Who::Creature(*e))).collect();
            spare.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
            guards.extend(spare.into_iter().take(want.saturating_sub(guards.len())).map(|s| s.0));
            while guards.len() > want {
                let Some(g) = guards.iter().copied().max() else { break };
                guards.remove(&g);
            }
        }
        for u in units {
            let Who::Creature(e) = u.who else { continue };
            let (mine, other) = (u.team, 1 - u.team);
            let (base, their_base) = (Some(self.teams[mine].base), Some(self.teams[other].base));
            let order = match self.mode {
                Mode::Goal => None,
                Mode::Skirmish => {
                    if u.pos.distance(bases[other]) < REACHED {
                        self.teams[mine].reached.insert(e);
                    }
                    let nearest = || units.iter().filter(|t| t.team == other).min_by(|a, b| a.pos.distance(u.pos).total_cmp(&b.pos.distance(u.pos)));
                    match self.teams[mine].reached.contains(&e).then(nearest).flatten() {
                        Some(t) => to(t.pos, t.cell, 1.5),
                        None => to(bases[other], their_base, 3.0),
                    }
                }
                Mode::Flags => {
                    let (ours, theirs) = (self.flags[mine], self.flags[other]);
                    if theirs.held == Held::Carried(u.who) {
                        Some(Order { at: bases[mine], cell: base, near: 0.3, urgent: true })
                    } else if self.teams[mine].guards.contains(&e) {
                        match ours.held {
                            Held::Home => to(bases[mine], base, 6.0),
                            Held::Dropped(_) => to(ours.at, ours.cell, 0.3),
                            Held::Carried(_) => to(ours.at, ours.cell, 1.5),
                        }
                    } else {
                        match theirs.held {
                            Held::Carried(_) => to(theirs.at, theirs.cell, 4.0),
                            _ => to(theirs.at, theirs.cell, 0.3),
                        }
                    }
                }
            };
            out.push((e, order));
        }
        out
    }

    /// How the game stands, in a line.
    pub fn standing(&self) -> String {
        let team = |t: usize| match self.mode {
            Mode::Flags => format!("{} {}", NAMES[t], self.teams[t].points),
            _ => format!("{} {}+{}", NAMES[t], self.teams[t].alive, self.teams[t].coming.len()),
        };
        let end = self.winner.map(|t| format!(", {} won", NAMES[t])).unwrap_or_default();
        let flags = if self.mode == Mode::Flags { format!(", flags {:?} at {:.1} / {:?} at {:.1}", self.flags[BLUE].held, self.flags[BLUE].at, self.flags[RED].held, self.flags[RED].at) } else { String::new() };
        let news = self.news.as_ref().map(|n| format!(" ({})", n.0)).unwrap_or_default();
        format!("{:?}: {}, {}{end}{flags}{news}", self.mode, team(BLUE), team(RED))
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
/// and its flag, if that's the game.
fn mark_bases(
    mut commands: Commands,
    current: Res<CurrentWorld>,
    rules: Res<Match>,
    assets: Res<MazeAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !rules.mode.teams() {
        return;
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
    let weapon = if armed { enemies::arms(rng) } else { Weapon::Empty };
    // (Toughened as enemies are, if they are.)
    let toughness = if SIDES[team].against_player() { cfg.toughness } else { 1.0 };
    let brain = Brain::new(species, pos, toughness, rng).with_side(SIDES[team]).with_weapon(weapon).with_length(cfg.centipede_length as usize);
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
        units.push(Unit { who: Who::Player, team: BLUE, pos: player.pos, cell: tracker.cell });
    }
    for (e, c) in &creatures {
        let b = &c.brain;
        if let Some(team) = SIDES.iter().position(|s| *s == b.side).filter(|_| b.alive()) {
            units.push(Unit { who: Who::Creature(e), team, pos: b.body.pos, cell: b.cell });
        }
    }
    let bases = [BLUE, RED].map(|t| stood(&current, rules.teams[t].base));
    let died = combat.deaths > rules.deaths;
    rules.deaths = combat.deaths;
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
fn show(time: Res<Time>, current: Option<Res<CurrentWorld>>, rules: Res<Match>, player: Res<Player>, mut marks: Query<(&Mark, &mut Transform, &mut Visibility)>) {
    let Some(current) = current else { return };
    if !rules.mode.teams() {
        return;
    }
    let upright = |at: Vec3| if current.level() { Quat::IDENTITY } else { Quat::from_rotation_arc(Vec3::Y, current.up(at)) };
    for (mark, mut tf, mut seen) in &mut marks {
        match *mark {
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
        Unit { who: who(k), team, pos, cell: None }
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
        let player = Unit { who: Who::Player, team: BLUE, pos: BASES[BLUE], cell: None };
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
        let player = |pos: Vec3| Unit { who: Who::Player, team: BLUE, pos, cell: None };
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
        let player = Unit { who: Who::Player, team: BLUE, pos: Vec3::new(3.0, 1.0, 0.0), cell: None };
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
}
