//! The minigames ([`Mode::minigame`]: picked on the menu's Game mode page
//! beside the game modes): each makes its own world, whatever the World
//! page says ([`tailored`], [`dress`]), with nothing scattered through it,
//! gives the player what they play it with for as long as it's the world
//! ([`Loadout`]: put back as it was with the next one), and keeps its own
//! rules ([`Play`]). What each one's best result has been is kept while
//! the game runs ([`Records`]).
//!
//! Chopsticks: the player, with nothing in hand, is in a box open at the
//! front, too thin to do more in than step left and right and jump (the
//! open front lets everything through but them: [`confine`]). Walkers
//! stand a way off in front of it, posted there ([`Brain::posted`]), and
//! throw javelins. It's won by living to the time limit; with no limit
//! it goes on until the player's killed, and how long they lasted is
//! kept. The land round the box is a desert, as low as terrain goes.
//!
//! Rocket golf: planetoids as far apart as they go, with no beams between
//! them; the goal is on one of them, anywhere, and the player has a rocket
//! launcher that never runs out, blasts that throw as hard as they can be
//! set to and don't hurt whoever fired them, and feet that neither walk
//! nor jump ([`crate::player::Player::rooted`]). Reaching the goal ends
//! it: the rockets fired and the time taken are kept. It opens with a look
//! at the goal from above it, the view then flying to the player's own
//! ([`crate::player::Player::cutscene`]; a click or Space skips it).
//!
//! Raining crates: on a small flat world, crates fall from far above, all
//! over it. One that touches the ground is gone at once
//! ([`Props::smash`]); one that lands on the player hurts by how big it
//! is and how fast it came ([`BLOW`]). It's won by living to the time
//! limit (or goes on until the player's killed, or falls off).

use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::combat::{Combat, Weapon};
use crate::enemies::{self, Brain, Creature, CreatureAssets, CreatureRng, CreatureSet, EnemySettings, Side, Species, Who};
use crate::maze::Rng;
use crate::modes::{Match, Mode, ModeSettings};
use crate::player::{HALF, Player, PlayerSet, RADIUS};
use crate::procedural::additions::{Addition, Plan};
use crate::procedural::{self, Biome, FlatSettings, Kind, Mat, PlanetoidSettings, Shell, TerrainSettings, TerrainStyle};
use crate::props::{PhysicsSet, Prop, PropAssets, Props};
use crate::sfx::{Sfx, Sound};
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
}

/// The minigames' settings (part of [`ModeSettings`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub chopsticks: Chopsticks,
    pub crates: Crates,
    /// Rocket golf opens with a look at the goal.
    pub intro: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            chopsticks: Chopsticks { width: 5.0, height: 3.0, timed: true, time: 60.0, walkers: 4, distance: 18.0 },
            crates: Crates { timed: true, time: 60.0, platform: 10.0, size: 1.0, density: 2.0 },
            intro: true,
        }
    }
}

impl Chopsticks {
    /// As the menu's sliders would have it.
    fn kept(self) -> Chopsticks {
        Chopsticks {
            width: self.width.clamp(1.5, 12.0),
            height: self.height.clamp(2.0, 6.0),
            time: self.time.clamp(5.0, 3600.0),
            walkers: self.walkers.clamp(1, 40),
            distance: self.distance.clamp(6.0, 40.0),
            ..self
        }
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
            for plan in cage.pieces() {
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
                w.collision.extend(built.collision);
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
        Mode::Crates => {
            if let Some(start) = w.nav.nearest(Vec3::ZERO) {
                w.start = start;
            }
        }
        _ => {}
    }
}

/// How a minigame came out: won or lost, after how long (s), with how
/// many rockets fired (rocket golf), and whether that's the best yet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outcome {
    pub won: bool,
    pub time: f32,
    pub rockets: u32,
    pub best: bool,
    /// Lost by falling off (raining crates).
    pub fell: bool,
}

/// The best results so far, while the game runs: the longest anyone's
/// lasted with no time limit (Chopsticks, raining crates), and the fewest
/// rockets to the goal (and the least time with that many).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Records {
    pub chopsticks: Option<f32>,
    pub crates: Option<f32>,
    pub golf: Option<(u32, f32)>,
}

impl Records {
    /// `time` lasted with no limit in `mode`: kept if it's the longest.
    fn lasted(&mut self, mode: Mode, time: f32) -> bool {
        let best = if mode == Mode::Chopsticks { &mut self.chopsticks } else { &mut self.crates };
        let better = best.is_none_or(|b| time > b);
        if better {
            *best = Some(time);
        }
        better
    }

    /// The goal reached with `rockets` in `time`: kept if that's fewer, or
    /// as many in less time.
    fn holed(&mut self, rockets: u32, time: f32) -> bool {
        let better = self.golf.is_none_or(|(r, t)| rockets < r || (rockets == r && time < t));
        if better {
            self.golf = Some((rockets, time));
        }
        better
    }
}

/// What of the player's own settings a minigame changes, as they were:
/// put back with the next world.
#[derive(Clone, Debug, PartialEq)]
struct Loadout {
    carried: Vec<Weapon>,
    weapon: Weapon,
    blast_push: f32,
    self_damage: f32,
    unlimited_ammo: bool,
    fall_damage: f32,
}

impl Loadout {
    fn of(s: &PlayerSettings) -> Loadout {
        Loadout { carried: s.carried.clone(), weapon: s.weapon, blast_push: s.blast_push, self_damage: s.self_damage, unlimited_ammo: s.unlimited_ammo, fall_damage: s.fall_damage }
    }

    fn put_back(self, s: &mut PlayerSettings) {
        (s.carried, s.weapon, s.blast_push, s.self_damage, s.unlimited_ammo, s.fall_damage) = (self.carried, self.weapon, self.blast_push, self.self_damage, self.unlimited_ammo, self.fall_damage);
    }
}

/// What the player plays `mode` with: nothing in hand; or a rocket
/// launcher alone, never empty, its blasts as hard as they go and harmless
/// to them (as landings are: they come down from a long way up).
fn equip(mode: Mode, s: &mut PlayerSettings) {
    match mode {
        Mode::Golf => {
            (s.carried, s.weapon) = (vec![Weapon::Rocket], Weapon::Rocket);
            (s.blast_push, s.self_damage, s.unlimited_ammo, s.fall_damage) = (BLAST, 0.0, true, 0.0);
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
    /// Rocket golf's opening: how long it's been going (s).
    pub intro: Option<f32>,
    pub cage: Option<Cage>,
    chopsticks: Option<Chopsticks>,
    crates: Option<Crates>,
    /// The crates in the air, and how big each is; how many are owed
    /// (part of one); where they come from.
    falling: Vec<(Entity, f32)>,
    owed: f32,
    rng: Option<Rng>,
    /// Until the walkers are next reminded who they're after (s).
    remind: f32,
    loadout: Option<Loadout>,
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
            Some(o) => format!("{} at {:.1} s{}", if o.won { "won" } else { "lost" }, o.time, if o.best { " (best)" } else { "" }),
            None if self.intro.is_some() => "opening".to_string(),
            None => match self.left(elapsed) {
                Some(left) => format!("{left:.1} s left"),
                None => format!("{elapsed:.1} s"),
            },
        };
        format!("{:?}: {state}, {} falling, {rockets} rockets", self.mode, self.falling.len())
    }
}

pub struct MinigamePlugin;

impl Plugin for MinigamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Play>()
            .init_resource::<Records>()
            .add_systems(Update, confine.in_set(PlayerSet).after(crate::player::movement).before(crate::player::update_camera))
            .add_systems(Update, (begin.run_if(resource_exists_and_changed::<CurrentWorld>), run).chain().after(CreatureSet).after(PhysicsSet));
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
    (assets, mut rng, cfg): (Res<CreatureAssets>, ResMut<CreatureRng>, Res<EnemySettings>),
    mut world: ResMut<CollisionWorld>,
) {
    if let Some(loadout) = play.loadout.take() {
        loadout.put_back(&mut settings);
    }
    (player.rooted, player.cutscene) = (false, None);
    *play = Play { mode: rules.mode, ..default() };
    if !rules.mode.minigame() {
        play.mode = Mode::Goal;
        return;
    }
    play.loadout = Some(Loadout::of(&settings));
    equip(rules.mode, &mut settings);
    play.rng = Some(Rng::new(current.settings.seed ^ 0x03C4_A7E5));
    let Level::Procedural(w) = &current.level else { return };
    match rules.mode {
        Mode::Chopsticks => {
            let c = mode.mini.chopsticks.kept();
            let cage = cage(w, &c);
            (play.cage, play.chopsticks, play.limit) = (Some(cage), Some(c), c.timed.then_some(c.time));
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
            play.intro = mode.mini.intro.then_some(0.0);
        }
        Mode::Crates => {
            let c = mode.mini.crates.kept();
            (play.crates, play.limit) = (Some(c), c.timed.then_some(c.time));
        }
        _ => {}
    }
}

/// Chopsticks: the player kept in the box, whose open front stops nothing
/// else.
fn confine(play: Res<Play>, mut player: ResMut<Player>) {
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
    (keys, mouse): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>),
    mut game: ResMut<GameState>,
    current: Option<Res<CurrentWorld>>,
    (mut play, mut records): (ResMut<Play>, ResMut<Records>),
    (mut player, mut combat, mut settings): (ResMut<Player>, ResMut<Combat>, ResMut<PlayerSettings>),
    (mut props, assets, mut meshes): (ResMut<Props>, Option<Res<PropAssets>>, ResMut<Assets<Mesh>>),
    mut sfx: ResMut<Sfx>,
    mut creatures: Query<&mut Creature>,
    boxes: Query<&Prop>,
) {
    let Some(current) = current else { return };
    let play = &mut *play;
    if !play.mode.minigame() {
        return;
    }
    // The opening (it goes on behind nothing: not with a menu up).
    if let Some(t) = play.intro {
        let skip = keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Enter) || mouse.just_pressed(MouseButton::Left);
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
        if let (None, Some(time)) = (play.over, game.won) {
            let best = records.holed(combat.rockets, time);
            play.over = Some(Outcome { won: true, time, rockets: combat.rockets, best, fell: false });
        }
        return;
    }
    if !game.simulating() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    if play.over.is_none() {
        // (Any death at all: a new world's count starts at nothing, though
        // it may not have been put back yet as this began, so the count
        // then is nothing to go by.)
        let died = combat.deaths > 0;
        let mut over = None;
        let (mode, fell) = (play.mode, play.mode == Mode::Crates && player.pos.y < -4.0);
        if died || fell {
            // (With no limit, however long it was is what counts.)
            let best = play.limit.is_none() && records.lasted(mode, elapsed);
            over = Some(Outcome { won: false, time: elapsed, rockets: 0, best, fell: fell && !died });
        } else if play.limit.is_some_and(|limit| elapsed >= limit) {
            over = Some(Outcome { won: true, time: elapsed, rockets: 0, best: false, fell: false });
        }
        if let Some(outcome) = over {
            play.over = Some(outcome);
            (game.won, game.win_dialog) = (Some(elapsed), true);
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
            return;
        }
    }
    if play.over.is_some() {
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
        }
        Mode::Crates => {
            let (Some(c), Some(assets)) = (play.crates, assets) else { return };
            let rng = play.rng.get_or_insert_with(|| Rng::new(1));
            let unit = |rng: &mut Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
            // More of them, over all of the ground.
            play.owed += c.density * c.platform * c.platform / 100.0 * dt;
            while play.owed >= 1.0 {
                play.owed -= 1.0;
                let reach = (0.5 * (c.platform - c.size)).max(0.0);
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
                let hit = speed > FALLING && !player.dead && (touches(at, rot, half, foot, head, RADIUS + 0.06) || touches(at + vel * dt, rot, half, foot, head, RADIUS + 0.06));
                if hit {
                    combat.hurt(BLOW * speed * size);
                    player.vel += Vec3::new(vel.x, 0.0, vel.z) * 0.3;
                }
                if hit || at.y - low < 0.04 || at.y < -1.0 {
                    props.smash(e, vel * 0.2);
                } else {
                    kept.push((e, size));
                }
            }
            play.falling = kept;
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
        for (game, kind) in [(Mode::Chopsticks, Kind::Terrain), (Mode::Golf, Kind::Planetoids), (Mode::Crates, Kind::Flat)] {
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
                }
                Mode::Golf => {
                    // No beams, the planetoids far apart, and the goal on another one than the start.
                    assert!(!t.procedural.planetoids.bridges && t.procedural.planetoids.gap == GAP);
                    assert!(w.nav.path(w.start, w.goal).len() < 2 && start.distance(goal) > GAP, "the goal {} from the start", start.distance(goal));
                }
                _ => {
                    assert!(t.procedural.flat.width == 10.0 && t.procedural.flat.length == 10.0);
                    assert!(start.length() < 2.6 && w.max.x - w.min.x < 10.5, "{start}");
                }
            }
        }
    }

    #[test]
    fn the_best_results_are_kept() {
        let mut r = Records::default();
        assert!(r.lasted(Mode::Chopsticks, 30.0) && !r.lasted(Mode::Chopsticks, 20.0) && r.lasted(Mode::Chopsticks, 31.0));
        assert!(r.lasted(Mode::Crates, 5.0) && r.chopsticks == Some(31.0) && r.crates == Some(5.0));
        assert!(r.holed(9, 80.0) && !r.holed(10, 20.0) && !r.holed(9, 90.0) && r.holed(9, 70.0) && r.holed(4, 300.0));
        assert_eq!(r.golf, Some((4, 300.0)));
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
}
