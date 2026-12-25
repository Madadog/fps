//! Creatures: the enemies scattered through the world (if the settings
//! have a new world made with them: [`EnemySettings::generate_enemies`];
//! the wildlife likewise), and more of them, or allies, put down from the
//! spawn menu. Walkers wander from cell to cell
//! until something to go after comes into view, then chase it, through the
//! maze when they can't see it. Flies buzz about, notice what's near (walls
//! or no walls) and, with open sky above, float over the walls to get at it.
//! Centipedes are a head and a string of segments going where it went; they
//! hunt like walkers, but crawl up walls (and over, and across ceilings) to
//! get past them, round anything narrow, and jump off them at what they're
//! after when it's below (dropping straight onto it from right overhead);
//! and they come apart where a segment is killed, each piece going on as a
//! smaller centipede. Ghosts hunt like
//! walkers too, but carry energy balls ([`crate::energy`]) and keep their
//! distance, backing off from what they're after and circling it.
//!
//! Brutes are big and slow, until they have a straight run at someone: then
//! they stamp, put their heads down and charge, throwing whoever's in the
//! way and stunning themselves on any wall they meet instead. Bombers run
//! straight at what they're after, light their fuse close by and blow up,
//! as they do when they're killed, each other included. A walker with
//! empty hands, after something it sees out of its reach, now and then
//! lifts a bomber of its side over its head and lobs it there; thrown (by
//! a walker or the player), a bomber goes off on whoever it's against that
//! it hits, or where it lands with any of them near enough to be caught in
//! it; else it comes down on its feet and carries on. Spitters barely
//! move: they lob globs in a high arc, over walls under an open sky, that
//! splash where they land. Hoppers go only in leaps, crouching first, and
//! come down on what they're after, over a wall if it's near enough.
//! Statues stand like stone while the player is looking at them (and are
//! as hard to hurt), and come quickly when they aren't; knocked down,
//! they lie as stone while looked at, and get up only once they aren't.
//!
//! Stalkers are a walker's body on a spider's legs, each built its own way
//! ([`Build`]: four to eight legs, an odd one behind, each its own length
//! and of two to four pieces): they hunt like walkers and crawl like
//! centipedes, up walls and over them ([`Species::crawls`]), jumping off
//! at what they're after if their hands are empty; armed, they stay where
//! they are, on a wall or a ceiling too, and shoot from there, turned on
//! their legs to face it. One that finds nothing under it takes hold of
//! what's within its legs' reach, else falls. Whatever its hands are at,
//! a leg strikes at whoever it's against that comes within its reach
//! ([`JAB`], [`Outcome::jab`]: an attack besides its own). It may be built
//! as a spider instead ([`Plan`]: its body low and level, its head in
//! front; or halfway, a walker's torso and head stood on a spider's body),
//! and its legs made longer or shorter ([`Build::spanned`]): the
//! spawn menu's body and leg span, the settings' for a new world's; short
//! legs let its body down ([`Build::drop`]).
//!
//! Walkers, stalkers, flies and ghosts may carry a weapon (a gun of some kind,
//! javelins, a bow, energy balls, rockets or grenades), and keep their
//! distance to use it; otherwise all hit in melee (centipedes bite), with a
//! sword or a hammer if they carry one (harder and further; a hammer's blow
//! throws who it hits), which they swing as the player swings one
//! ([`slash`]: the same arcs, through everyone in the blade's way, stopped
//! by walls). Ghosts that fight hand to hand come in for each blow and
//! back off again after it. A blow is wound up
//! first, for all to see and hear ([`Brain::melee`]): started as what it's
//! after comes into reach, or is about to (so running at or past one is no
//! way through), it falls on whoever's in reach in front of it when it
//! does; stepping back or aside in time dodges it.
//!
//! A shot (or a cut, or an arrow) through one's head does more
//! ([`Brain::headshot`]).
//!
//! Enemies go after the player and the allies, allies after the enemies;
//! with none about, allies keep near the player. No one hurts their own side,
//! except those on no side: each in a colour of its own, they go for anyone.
//! In a game between two teams ([`crate::modes`]) each is told where to go
//! while it has no one to fight ([`Order`], [`Brain::march`]): there rather
//! than wandering or keeping near the player, and, carrying a flag home,
//! there whoever it sees on the way.
//!
//! Walkers drive, if the settings say so ([`EnemySettings::drive`]): after
//! someone well off (or, an ally, the player gone well off or driving
//! away), with a vehicle free nearer them than that, they go to it, get in
//! by its side as the player does, and drive it there ([`crate::vehicles`]
//! steers it: [`crate::vehicles::Vehicle::autopilot`]): straight there
//! with no wall in the way, else by the way round wide enough for it
//! ([`Brain::drive_way`]), keeping clear of those they wouldn't go after.
//! On wheels they run down whoever they're after, round again for another
//! go and another; in the arthropod or the tank they stand off and fire its
//! guns at them; in the helicopter they land short of them. They get out near
//! whoever it is once they're on foot (the helicopter landed first, the
//! arthropod let down; not while running them down, nor at its guns),
//! having run them down a few times, or with nothing left to go after, or
//! the vehicle no good any more, or stuck. They ride along, too, in one
//! of their own side drives (or is on the way to), with a seat free
//! ([`Brain::think_riding`]); an ally with no one to fight gets in with the
//! player, stopped near it. Riding along, they get out once no one's
//! driving. In one, they're out of reach of most blows and shots (it takes
//! them), and a wreck throws them out.
//!
//! And there's wildlife, on nobody's side and after no one: turtles, which
//! amble about and pull into their shells when anything comes near; sheep,
//! which graze together and bolt from whatever frightens them; and pigeons,
//! which walk about slowly and peck in flocks and take off when approached,
//! to come down somewhere else. Shots hit them like anything else.
//!
//! Windows don't hide anyone: creatures see (and notice, and are watched)
//! through unbroken glass. Those armed shoot or throw through it, breaking
//! it; the rest go round by their usual way rather than at the glass.
//!
//! Those that walk stop short of a drop deeper than [`SAFE_DROP`], unless
//! their way goes down it on purpose (off the edge of an island onto the
//! next, down a shaft); falling off one, they keep their way and steer for
//! where it lands. They go straight at what they're after only with it
//! about level with them and ground underfoot all the way; seen across a
//! drop or round an island's rim, they go by their route. An ally that
//! falls off the world comes back by the player rather than where it
//! appeared.
//!
//! Their routes know the world as it was made, and no more finely than its
//! ways are laid. Those on foot look ahead as they go, and with something
//! solid walling the straight way to where they're heading (a wall put up
//! since, a structure the ways run past, one between it and the nearest of
//! them) they find the way round it over the ground where they are
//! ([`Brain::round`], [`crate::detour`]) and go by that until they're past.
//!
//! Where down isn't the same everywhere (a world of planetoids:
//! `procedural::pull`), each stands along the way up where it is, its
//! heading an angle in its body's frame ([`player::step`] keeps that
//! upright): it goes across its own ground, round a ball to what's over
//! its horizon rather than through it; about level with someone is as high
//! over the same ground; the ground curving away ahead is no drop; flies
//! keep their height over the ground going round; what's lobbed (a glob, a
//! hopper's leap, a thrown bomber) is aimed through the pull as it turns
//! on the way ([`lob`] there); and its model and pictures stand in its
//! frame (its entity turned so).
//!
//! Warps ([`crate::warps`]) are ways to see, shoot and walk through. A
//! creature sees through an open end what's out of its twin (one deep, in
//! range and in view where it seems to be, by the way along the line through
//! it), and not straight through one (what's seen there is what's through
//! it). What it's after, seen only through one, it goes after as it seems
//! to be there: walks at it, shoots and throws at it (straight, rather than
//! in an arc, through a pair that turns which way is down), and strikes it,
//! all through the warp. Its body goes through as the player's does, and
//! whatever it keeps in the world's axes goes with it ([`Brain::went_through`]).
//! A step ahead into an end is looked at out of the other end (one on a wall
//! with nothing behind it is no drop to stop at), and it heads for the part
//! of an end it fits through (one put up over a corner is partly in the wall
//! beside it). Flung through the air (thrown, blown, leaping), one smaller
//! than its body (a turtle, a bomber) flies as its own size, and goes
//! through an end where it's seen to go in ([`Brain::fly_flung`]).
//! Out of sight, it finds its way through them too: the nav graph has ways
//! through the warps that stand still (`procedural::NavGraph::links`, made
//! again as they change: [`link_warps`]), which its route follows into one
//! end and on from the other, and none of its own edges through an open
//! end. A maze has no graph to link: there, through warps by sight alone.
//!
//! In a city they go into buildings, up their stairs and out onto their
//! roofs by the ways laid through them (see `procedural::floorplan`),
//! but none too wide for a doorway goes through one ([`Species::girth`]: a
//! brute keeps to the corridors and the stairs). Flies under a roof go by
//! the routes, as under a maze's ceiling, as do those after someone under
//! one; by a building, it's something low in the way (the rail round a
//! stairwell) that sends one round by its route, not only a drop. None are
//! put down indoors at the start.
//!
//! The thinking lives in [`Brain`]: plain code on top of the player's own
//! physics ([`player::step`]), so tests can run chases without the ECS. The
//! systems here add sprites, sounds and bookkeeping, and carry out attacks.
//! Creatures further than [`FAR`] from the player think only every so many
//! frames ([`EnemySettings::far_think`]), staggered, catching up the time
//! they missed; between its thoughts each is drawn going evenly on to where
//! the last took its body ([`glide`]), its model posed every frame all the
//! same.

use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_4, PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::audio::{AudioSinkPlayback, SpatialAudioSink, Volume};
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use crate::collision::{CollisionWorld, Seen, closest_segments};
use crate::combat::{self, Combat, Weapon};
use crate::props::{Props, Went};
use crate::effects::{self, Debris, Effects, Gibs, Struck};
use crate::energy::{self, Ball, EnergyAssets, Reserve};
use crate::explosives::{self, Blast, Blasts, ShellAssets, ShellKind};
use crate::facing::{self, FacingLook, Way};
use crate::geometry::Dim;
use crate::javelin::{self, Owner, Throw};
use crate::maze::Rng;
use crate::models::{self, JavelinLook};
use crate::player::{self, gee, HALF, MoveInput, MoveMode, Player, PlayerSet, RADIUS, Seat, yaw_in};
use crate::procedural::pull::Frame;
use crate::procedural::warp::{Map, Passage, Warps};
use crate::sfx::{Cry, Pcm, Sfx, Sound};
use crate::spawn::Spawned;
use crate::vehicles::{Approach, Car, Goal, Kind};
use crate::{CellTracker, CurrentWorld, GameState, Level, MainCamera, MazeEntity, OutOfBounds, PlayerSettings};

/// Centipedes: how big each segment is (radius, m; it rests on the floor),
/// how far apart they follow each other (m), and how many there are to
/// start with unless asked for otherwise.
pub const SEGMENT: f32 = 0.28;
pub const SPACING: f32 = 0.52;
pub const LENGTH: usize = 10;
/// How far a centipede's head goes between the points of its trail (m).
const TRAIL_STEP: f32 = 0.08;
/// Those that walk won't step off an edge with more than this below (m).
pub use procedural::body::SAFE_DROP;
/// Damage within this long of each other (s) is one blow, for whether it
/// tears a creature apart or knocks it down.
pub const BLOW: f32 = 0.15;
/// The most hits a creature keeps at once to flinch from (a shotgun's
/// pellets), until its model takes them.
const FLINCHES: usize = 16;
/// Killed, it comes apart (rather than falling limp) when the blow was
/// violent ([`Brain::violent`]) and at least the first share of its full
/// health, or anything at least the second: blasts, the rail gun, a
/// shotgun up close, props and vehicles at speed tear a walker apart;
/// pistol and machine gun fire, arrows (a head shot too), energy balls
/// and blows leave it whole. Bombers, centipedes, flies, spitters and
/// statues always come apart.
pub const GIBS: (f32, f32) = (0.5, 1.5);

/// Sped up faster than this (m/s²) the way it's going by a joint pulling
/// it, it's being dragged (see [`Brain::pulled`]).
const DRAGGED: f32 = 4.0;
/// Surviving a blow of more than this share of its full health knocks it
/// down.
pub const KNOCKED: f32 = 0.75;
/// Going straight at what it's after brought it to an edge: it goes by its
/// route for so long instead (s).
const DETOUR: f32 = 2.5;
/// Going round what's solid in its way ([`Brain::round`]): how far ahead
/// it looks for something walling its way (m), how often it looks (s), and
/// how long it leaves off looking for a way round once none's found (s).
const AROUND: (f32, f32, f32) = (5.0, 0.3, 4.0);

/// A way round what's in the way ([`Brain::round`]): its points (none: no
/// such way) and the one being headed for, where it leads, the time until
/// the next look and until a way's looked for again after none was found;
/// and that it's got nowhere since it last looked.
#[derive(Clone, Default)]
struct Around {
    points: Vec<Vec3>,
    next: usize,
    to: Vec3,
    look: f32,
    rest: f32,
    stuck: bool,
}

impl Around {
    fn stuck(&mut self) {
        self.stuck = true;
    }
}
/// Walkers driving ([`EnemySettings::drive`]): after someone further off
/// than this (m; or, someone going faster than [`ON_FOOT`], further than
/// the third), they go for a vehicle free within the second (and nearer
/// than half the way there); in one, they get out within the third of
/// whoever it is, once they're on foot.
const DRIVE: (f32, f32, f32) = (20.0, 15.0, 10.0);
/// Going faster than this (m/s), someone's driving (or flying), not on foot.
const ON_FOOT: f32 = 6.0;
/// How long a walker keeps on its way to a vehicle before it gives up on
/// it (s); how long after giving up on one, or getting out of one, before
/// it goes for one again (s).
const MOUNT_TIME: f32 = 12.0;
const RIDE_WAIT: f32 = 8.0;
/// Driving: how wide a way it goes by round walls (m), and how near a point
/// on that way it's passed it (m); how far short of whoever it's after it
/// pulls up (m), and in the arthropod or the tank, its guns at them.
const ROAD: (f32, f32) = (2.6, 5.0);
const PULL_UP: (f32, f32) = (6.0, 14.0);

/// How far `p` is from the way through `points`.
fn along_way(points: &[Vec3], p: Vec3) -> f32 {
    points.windows(2).map(|w| closest_segments(w[0], w[1], p, p).0.distance(p)).fold(f32::INFINITY, f32::min)
}

/// A surface met looking straight down (its normal either way round), for
/// one whose frame is `f`, that can be walked on: not a wall, nor the steep
/// flank under an island.
fn walkable(f: Frame, normal: Vec3) -> bool {
    f.rise(normal).abs() > player::GROUND_Y
}

/// How far across the ground `d` goes, and how far up, in the frame `f` (in
/// a level world, as it always was: across x and z, and up y).
fn across(f: Frame, d: Vec3) -> (f32, f32) {
    if f.level() { (Vec2::new(d.x, d.z).length(), d.y) } else { (f.flat(d).length(), f.rise(d)) }
}

/// `v` with how much of it is upwards in the frame `f` set to `rise` (in a
/// level world, just its y).
fn with_rise(f: Frame, mut v: Vec3, rise: f32) -> Vec3 {
    if f.level() {
        v.y = rise;
    } else {
        v += f.up() * (rise - f.rise(v));
    }
    v
}

/// `at` held no lower than `lo` and no higher than `hi`, up in the frame
/// `f` (in a level world, its y).
fn held_between(f: Frame, at: Vec3, lo: f32, hi: f32) -> Vec3 {
    if f.level() { at.with_y(at.y.clamp(lo, hi)) } else { with_rise(f, at, f.rise(at).clamp(lo, hi)) }
}

/// A turn of `a` (radians) about the way up in `f`: what
/// `Quat::from_rotation_y(a)` is in a level world.
fn about_up(f: Frame, a: f32) -> Quat {
    if f.level() { Quat::from_rotation_y(a) } else { Quat::from_axis_angle(f.up(), a) }
}

/// How far `to` is above `from` (m), for whether one's about level with the
/// other: in a level world, by y. Where up isn't the same everywhere, how
/// much higher over the ground it is, if that's the same ground (round a
/// ball, the way it curves away between them is no rise or fall), or else
/// along the way up at `from`.
fn rise_to(world: &CollisionWorld, from: Vec3, to: Vec3) -> f32 {
    if world.pull.level() {
        return to.y - from.y;
    }
    let (a, b) = (world.pull.at(from), world.pull.at(to));
    if a.mass == b.mass { b.height - a.height } else { (to - from).dot(a.up) }
}

/// How far apart `from` and `to` are across the ground (m) and how far
/// `to` is above `from` ([`rise_to`]): in a level world across x and z, and
/// by y. Where up isn't the same everywhere, what of the straight way
/// between them isn't that rise: round a ball, about as far as it is round
/// it, never less the further round (as across its own ground would be,
/// past a quarter of the way).
fn apart(world: &CollisionWorld, from: Vec3, to: Vec3) -> (f32, f32) {
    let d = to - from;
    if world.pull.level() {
        return (Vec2::new(d.x, d.z).length(), d.y);
    }
    let rise = rise_to(world, from, to);
    ((d.length_squared() - rise * rise).max(0.0).sqrt(), rise)
}

/// [`lob`] in `world`, falling at `gravity` (on level ground) as its pull
/// has it all the way (in a level world, straight down, just as [`lob`]
/// has it).
fn lob_in(world: &CollisionWorld, from: Vec3, to: Vec3, gravity: f32, time: f32) -> Vec3 {
    if world.pull.level() {
        return lob(from, to, gravity, time);
    }
    // (As under the pull where it starts, to begin with. But a high lob's
    // long enough in the air for the way down to turn under it, round a
    // small ball, and land it metres off: so it's put right by where that
    // would have it after `time`, falling as things do, a frame at a time,
    // by how that goes with how it's sent, until it's there.)
    let time = time.max(1e-3);
    let steps = (time * 60.0).round().max(1.0) as usize;
    let h = time / steps as f32;
    let after = |vel: Vec3| {
        let (mut p, mut v) = (from, vel);
        for _ in 0..steps {
            v += effects::pulled(&world.pull, p, gravity) * h;
            p += v * h;
        }
        p
    };
    let mut vel = (to - from) / time + world.pull.up(from) * (0.5 * gravity * time);
    let mut at = after(vel);
    let nudge = 0.05;
    for _ in 0..6 {
        if at.distance(to) < 0.01 {
            break;
        }
        let by = Mat3::from_cols(after(vel + Vec3::X * nudge) - at, after(vel + Vec3::Y * nudge) - at, after(vel + Vec3::Z * nudge) - at) / nudge;
        let back = if by.determinant().abs() > 1e-9 { by.inverse() } else { Mat3::from_diagonal(Vec3::splat(1.0 / time)) };
        // (Half as far again, and again, if that's no nearer.)
        let step = back * (to - at);
        let Some((v, a)) = [1.0, 0.5, 0.25].into_iter().map(|k| vel + step * k).map(|v| (v, after(v))).find(|(_, a)| a.distance(to) < at.distance(to)) else { break };
        (vel, at) = (v, a);
    }
    vel
}

/// Where a leap (or a throw) from `from` that's to go `far` towards `to`
/// across the ground comes down: that far along the straight way there, in
/// a level world; where up isn't the same everywhere, that far over the
/// ground towards it, as high over it as `from` is (round a ball, not into
/// it).
fn along_ground(world: &CollisionWorld, from: Vec3, to: Vec3, far: f32) -> Vec3 {
    let d = to - from;
    if world.pull.level() {
        return from + d * (far / Vec2::new(d.x, d.z).length().max(1e-3));
    }
    let (height, steps) = (world.pull.height(from), (far / 0.5).ceil().max(1.0));
    let mut at = from;
    for _ in 0..steps as usize {
        let up = world.pull.up(at);
        let Some(way) = (to - at - up * (to - at).dot(up)).try_normalize() else { break };
        let next = at + way * (far / steps);
        let pull = world.pull.at(next);
        at = next - pull.up * (pull.height - height);
    }
    at
}

/// Whether something at `from` sees `to` (both real places), past glass,
/// and where it sees it: as [`CollisionWorld::sees`] has it, straight or
/// through one warp, but of the places it might seem to be only those
/// `wanted` lets count (in range, in view), each looked at before any ray
/// is cast for it. With no warps, straight or not at all, by the one ray
/// past glass as ever.
fn sighted(world: &mut CollisionWorld, from: Vec3, to: Vec3, wanted: impl Fn(Vec3) -> bool) -> Option<Seen> {
    if wanted(to) && world.warps.stop(from, to).is_none() && world.clear_past_glass(from, to) {
        return Some(Seen { at: to, via: None, map: Map::SAME, dist: from.distance(to) });
    }
    let mut best: Option<Seen> = None;
    for i in 0..world.warps.gates().len() as u32 {
        if !world.warps.open(i) {
            continue;
        }
        let image = world.warps.map(world.warps.gates()[i as usize].twin).point(to);
        let dist = from.distance(image);
        if best.is_some_and(|s| s.dist <= dist) || !wanted(image) {
            continue;
        }
        let Some(p) = world.warps.pass(from, image).filter(|p| p.gate == i) else { continue };
        let out = p.landed(p.at);
        if world.warps.stop(out, to).is_none() && world.clear_past_glass(from, p.at) && world.clear_past_glass(out, to) {
            best = Some(Seen { at: image, via: Some(i), map: p.map, dist });
        }
    }
    best
}

/// Nothing solid on the way from `from` to `to`: straight there, with no
/// open warp's end on the way (a plain ray stops at one, and so would see
/// nothing in the way of what's behind it), or, `to` being something's
/// image seen through the end `via` (by its place among the warps' ends),
/// into that end and on from the other to where it really is. Past glass,
/// if `glass`. With no warps, just [`CollisionWorld::clear`] (or past glass)
/// as ever.
fn clear_to(world: &mut CollisionWorld, from: Vec3, to: Vec3, via: Option<u32>, glass: bool) -> bool {
    let clear = |world: &mut CollisionWorld, a: Vec3, b: Vec3| if glass { world.clear_past_glass(a, b) } else { world.clear(a, b) };
    if world.warps.is_empty() {
        return clear(world, from, to);
    }
    let legs = world.warps.legs(from, to);
    let into = if legs.len() == 1 { None } else { legs.first().gate };
    legs.len() <= 2 && into == via && legs.iter().all(|l| clear(world, l.from, l.to))
}

/// Whether two warps' maps are the same move (but for rounding).
fn same_map(a: Map, b: Map) -> bool {
    a.shift.distance(b.shift) < 1e-2 && a.turn.dot(b.turn).abs() > 0.9999
}

/// A body (a centipede's, a bomber's in the air: those whose middles are
/// put where they go rather than stepped there) gone through a warp, its
/// middle having gone on to `to`: put out of the other end, going as it
/// would there, turned as it's turned (if `turned`: one that stands; a
/// centipede in a level world crawls by its own up instead), and the map
/// added to [`Player::warped`], as a body's own step does.
fn send_through(p: &mut Player, pass: &Passage, to: Vec3, turned: bool) {
    (p.pos, p.vel) = (pass.landed(to), pass.vel(p.vel));
    if turned {
        (p.frame, p.righting) = (pass.frame(p.frame), true);
    }
    (p.grounded, p.ground_body) = (false, None);
    p.warped = Some(p.warped.map_or(pass.map, |w| w.then(pass.map)));
}

/// Where a creature means to go: the points it goes through, and where on
/// the way it goes through a warp (the place among them of the first point
/// past each, which is where it comes out, in the space there, and the end
/// it goes into, by its [`crate::procedural::warp::Gate::id`]). Read as its
/// points; changed only as a whole, so the two always go together.
#[derive(Clone, Debug, Default)]
struct Route {
    points: Vec<Vec3>,
    through: Vec<(usize, u64)>,
}

impl std::ops::Deref for Route {
    type Target = Vec<Vec3>;
    fn deref(&self) -> &Vec<Vec3> {
        &self.points
    }
}

impl From<Vec<Vec3>> for Route {
    fn from(points: Vec<Vec3>) -> Route {
        Route { points, through: Vec::new() }
    }
}

impl Route {
    fn clear(&mut self) {
        self.points.clear();
        self.through.clear();
    }

    fn get_mut(&mut self, k: usize) -> Option<&mut Vec3> {
        self.points.get_mut(k)
    }

    /// `p` put in before point `k`.
    fn insert(&mut self, k: usize, p: Vec3) {
        self.points.insert(k, p);
        for t in &mut self.through {
            t.0 += (t.0 >= k) as usize;
        }
    }

    /// The first way through a warp after point `k`: the place of the first
    /// point past it, and the end gone into.
    fn crossing(&self, k: usize) -> Option<(usize, u64)> {
        self.through.iter().copied().find(|t| t.0 > k)
    }

    /// Whether point `k` is the one past a warp's end it heads for, the
    /// next being where it comes out.
    fn enters_warp(&self, k: usize) -> bool {
        !self.through.is_empty() && self.through.iter().any(|t| t.0 == k + 1)
    }

    /// Its points in pieces, each in the space it's in: parted where the way
    /// goes through a warp.
    fn pieces(&self) -> Vec<&[Vec3]> {
        let mut from = 0;
        let mut out: Vec<&[Vec3]> = self.through.iter().map(|t| t.0.min(self.points.len())).map(|k| &self.points[std::mem::replace(&mut from, k)..k]).collect();
        out.push(&self.points[from.min(self.points.len())..]);
        out
    }
}

/// Creatures further than this from the player (m) think only every so
/// many frames ([`EnemySettings::far_think`]), and so are posed.
pub const FAR: f32 = 70.0;
/// Creatures that jump: as high as the player does by default (m), no
/// sooner than this after the last jump (s), and leaping a gap, at least
/// this fast across (m/s).
const JUMP: f32 = 1.2;
const JUMP_REST: f32 = 0.5;
const RUNNING_LEAP: f32 = 5.0;
/// A centipede on a wall or a ceiling jumps off at what it's after when
/// that's below it: right underneath (within so far across, and so much
/// more for each metre down), or (off a wall) well below and no further
/// off than this; how fast at most (m/s); how long before it may again (s).
/// How near what it's after a crawler on the ground is, over the ground,
/// to climb whatever's in its way there, with that well above it (m).
const ABOVE: f32 = 1.5;
const HOP_UNDER: (f32, f32) = (1.5, 0.35);
const HOP_REACH: f32 = 8.0;
const HOP_SPEED: f32 = 10.0;
const DISMOUNT_REST: f32 = 2.5;

/// Creatures' bows: an arrow's damage, how long drawing the next takes
/// (s), how fast it leaves the string (m/s), how far they shoot from (m).
const BOW: (f32, f32, f32, f32) = (18.0, 1.8, 42.0, 38.0);
/// Creatures' swords and hammers, in place of their fists: what a blow
/// does, how much further it reaches (m), how long it takes to wind up
/// and between blows (s); the hammer's blow throws who it hits (m/s).
const SWORD: (f32, f32, f32, f32) = (22.0, 0.45, 0.45, 1.1);
const HAMMER: (f32, f32, f32, f32) = (18.0, 0.55, 0.65, 1.6);
const HAMMER_THROW: f32 = 13.0;

/// Creatures' guns: damage per shot, seconds between shots, how far off
/// their aim can be (radians) and how far they shoot from (m).
const GUN_DAMAGE: f32 = 8.0;
const GUN_PERIOD: f32 = 0.75;
const SPREAD: f32 = 0.035;
const GUN_RANGE: f32 = 40.0;
/// Their other guns, likewise, and how many pellets a shot: the shotgun,
/// the machine gun and the railgun.
const SHOTGUN: (f32, f32, f32, f32, u32) = (4.0, 1.6, 0.09, 18.0, 7);
const SMG: (f32, f32, f32, f32) = (4.0, 0.17, 0.06, 30.0);
const RAIL: (f32, f32, f32, f32) = (30.0, 3.2, 0.012, 60.0);
/// Their rockets and grenades: how much the blast hurts at its middle,
/// seconds between shots, how fast they fly (m/s; slower than the
/// player's, to be dodged) and how far they're shot from (m).
const ROCKET: (f32, f32, f32, f32) = (35.0, 3.2, 20.0, 32.0);
const GRENADE: (f32, f32, f32, f32) = (40.0, 2.8, 16.0, 22.0);
/// Creatures' javelins: damage, seconds between throws, how fast they're
/// thrown (m/s) and fall (m/s²), and how far they're thrown from (m).
const JAVELIN_DAMAGE: f32 = 30.0;
const JAVELIN_PERIOD: f32 = 2.2;
const THROW_SPEED: f32 = 24.0;
const THROW_GRAVITY: f32 = 12.0;
const THROW_RANGE: f32 = 26.0;
/// After a throw, how long until the next javelin is in hand (s).
const THROW_RELOAD: f32 = 1.0;
/// One posted where it stands ([`Brain::posted`]) sees at least this far (m).
pub const POSTED: f32 = 150.0;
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
/// One that fights hand to hand stays in for this long after a blow (s),
/// following it through, before it backs off again.
const FOLLOW_THROUGH: f32 = 0.3;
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
/// Brutes charge from between these distances (m), given a clear run:
/// after stamping this long (s), this fast (m/s), for this long at most
/// (s), turning no faster than this (rad/s); what they hit is hurt this
/// much and thrown this fast (m/s); a wall stuns them this long (s), and
/// they don't charge again for this long (s).
const CHARGE_FROM: (f32, f32) = (3.5, 18.0);
const WIND_UP: f32 = 0.8;
const CHARGE: (f32, f32, f32) = (11.0, 2.4, 0.5);
const RAM: (f32, f32) = (35.0, 13.0);
const STUN: f32 = 1.8;
const CHARGE_REST: f32 = 2.5;
/// A blow, as it falls, reaches this much further than the reach it's
/// wound up from (m): the step into it.
const LUNGE_REACH: f32 = 0.45;
/// Bombers light their fuse this near what they're after (m); it burns this
/// long (s); the blast reaches this far (m), hurts this much at its middle
/// and throws what's there this fast (m/s).
pub const FUSE: (f32, f32) = (2.4, 0.8);
const BOMB: (f32, f32, f32) = (4.2, 60.0, 12.0);
/// Spitters lob from this far (m), every so often (s); a glob hurts this
/// much where it lands, and flies about this fast along the ground (m/s),
/// in the air between these times (s: long enough to go up over a wall).
const SPIT: (f32, f32, f32) = (32.0, 2.4, 16.0);
const LOB: (f32, f32, f32) = (6.0, 1.6, 3.2);
/// Hoppers crouch this long before a leap (s), which carries them up to
/// this far (m); between leaps they wait (hunting, and not); landing on
/// someone hurts this much.
const CROUCH: f32 = 0.35;
const LEAP: f32 = 9.0;
const HOP_REST: ((f32, f32), (f32, f32)) = ((0.25, 0.6), (1.0, 3.0));
const POUNCE: f32 = 14.0;
/// Statues take this share of the hurt while they're stone (watched).
const STONE: f32 = 0.5;
/// Wildlife takes fright at anyone this near (m): turtles, sheep, pigeons;
/// and at anyone going faster than a walk within twice that. Sheep and
/// pigeons then flee for this long (s); turtles stay in for this long.
const FRIGHT: [f32; 3] = [2.5, 3.0, 4.5];
const FLEE: (f32, f32) = (3.0, 5.0);
/// How fast a pigeon walks about (m/s).
const PIGEON_WALK: f32 = 0.45;
const IN_SHELL: (f32, f32) = (4.0, 7.0);
/// In its shell, a turtle takes this share of the hurt.
const SHELL: f32 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Species {
    Walker = 0,
    Fly = 1,
    Centipede = 2,
    Ghost = 3,
    Brute = 4,
    Bomber = 5,
    Spitter = 6,
    Hopper = 7,
    Statue = 8,
    Turtle = 9,
    Sheep = 10,
    Pigeon = 11,
    Stalker = 12,
}

impl Species {
    pub const COUNT: usize = 13;
    pub const ALL: [Species; Species::COUNT] = [
        Species::Walker,
        Species::Fly,
        Species::Centipede,
        Species::Ghost,
        Species::Brute,
        Species::Bomber,
        Species::Spitter,
        Species::Hopper,
        Species::Statue,
        Species::Turtle,
        Species::Sheep,
        Species::Pigeon,
        Species::Stalker,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Species::Walker => "Walker",
            Species::Fly => "Fly",
            Species::Centipede => "Centipede",
            Species::Ghost => "Ghost",
            Species::Brute => "Brute",
            Species::Bomber => "Bomber",
            Species::Spitter => "Spitter",
            Species::Hopper => "Hopper",
            Species::Statue => "Statue",
            Species::Turtle => "Turtle",
            Species::Sheep => "Sheep",
            Species::Pigeon => "Pigeon",
            Species::Stalker => "Stalker",
        }
    }

    /// The one whose name starts with `name` (any case).
    pub fn named(name: &str) -> Option<Species> {
        let name = name.to_lowercase();
        Species::ALL.into_iter().find(|s| !name.is_empty() && s.name().to_lowercase().starts_with(&name))
    }

    /// What it does, in a line.
    pub fn about(self) -> &'static str {
        match self {
            Species::Walker => "sees what it's after, then chases it",
            Species::Fly => "hears what's near, flies over walls",
            Species::Centipede => "a head and its segments: kill one in the middle and it splits in two",
            Species::Ghost => "throws energy balls, keeping its distance",
            Species::Brute => "big and slow, until it charges: step aside and it stuns itself on the wall",
            Species::Bomber => "runs at you and blows up; shoot it first, well away from you",
            Species::Spitter => "hardly moves: lobs globs from afar, over walls",
            Species::Hopper => "leaps at you, over a wall if you're near enough",
            Species::Statue => "stone while you look at it; comes for you when you don't",
            Species::Turtle => "wildlife: pulls into its shell when anything comes near",
            Species::Sheep => "wildlife: grazes with the others, bolts from trouble",
            Species::Pigeon => "wildlife: pecks about in a flock, takes off when approached",
            Species::Stalker => "a walker's body (or a spider's) on a spider's legs, no two alike: up walls and over them, armed or not, its legs striking whoever comes near",
        }
    }

    /// What it does when it's driven and asked for its special move (none:
    /// it has none).
    pub fn special(self) -> Option<&'static str> {
        match self {
            Species::Brute => Some("charge"),
            Species::Hopper => Some("leap at the crosshair"),
            Species::Turtle => Some("into its shell, and out"),
            Species::Statue => Some("turn to stone, and back"),
            Species::Sheep => Some("bolt"),
            Species::Pigeon => Some("take off, and land"),
            Species::Bomber => Some("light the fuse"),
            Species::Ghost => Some("call back its energy balls"),
            _ => None,
        }
    }

    /// Full health (a centipede's, for each segment).
    fn health(self) -> f32 {
        match self {
            Species::Walker => 100.0,
            Species::Fly => 40.0,
            Species::Centipede => 35.0,
            Species::Ghost => 70.0,
            Species::Brute => 320.0,
            Species::Bomber => 30.0,
            Species::Spitter => 60.0,
            Species::Hopper => 55.0,
            Species::Statue => 160.0,
            Species::Turtle => 60.0,
            Species::Sheep => 40.0,
            Species::Pigeon => 8.0,
            Species::Stalker => 130.0,
        }
    }

    /// How close (between centres, sideways) they hit from.
    fn reach(self) -> f32 {
        match self {
            Species::Walker | Species::Ghost | Species::Statue => 1.35,
            Species::Stalker => 1.5,
            Species::Fly => 1.15,
            Species::Centipede | Species::Hopper => 1.2,
            Species::Brute => 1.7,
            _ => 1.0,
        }
    }

    /// How long it takes to wind up a blow (s): the warning there is.
    pub fn wind_up(self) -> f32 {
        match self {
            Species::Walker | Species::Stalker => 0.42,
            Species::Fly => 0.3,
            Species::Centipede | Species::Ghost => 0.35,
            Species::Brute => 0.55,
            Species::Statue => 0.25,
            _ => 0.4,
        }
    }

    /// How hard it steps (or darts) into a blow as it falls (m/s).
    fn lunge(self) -> f32 {
        match self {
            Species::Fly => 6.0,
            Species::Statue => 5.0,
            Species::Brute => 3.0,
            _ => 4.5,
        }
    }

    fn damage(self) -> f32 {
        match self {
            Species::Walker => 10.0,
            Species::Stalker => 12.0,
            Species::Fly => 5.0,
            Species::Centipede | Species::Ghost => 8.0,
            Species::Brute => 22.0,
            Species::Statue => 30.0,
            Species::Hopper => POUNCE,
            _ => 0.0,
        }
    }

    fn cooldown(self) -> f32 {
        match self {
            Species::Walker | Species::Stalker => 1.2,
            Species::Fly | Species::Ghost => 1.0,
            Species::Centipede => 0.8,
            Species::Brute | Species::Statue => 1.5,
            _ => 1.0,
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

    /// Walkers, flies, ghosts and stalkers can carry a weapon; the rest
    /// fight as they're made.
    pub fn can_carry(self) -> bool {
        matches!(self, Species::Walker | Species::Fly | Species::Ghost | Species::Stalker)
    }

    /// More than one of it, for the settings.
    pub fn plural(self) -> &'static str {
        match self {
            Species::Walker => "Walkers",
            Species::Fly => "Flies",
            Species::Centipede => "Centipedes",
            Species::Ghost => "Ghosts",
            Species::Brute => "Brutes",
            Species::Bomber => "Bombers",
            Species::Spitter => "Spitters",
            Species::Hopper => "Hoppers",
            Species::Statue => "Statues",
            Species::Turtle => "Turtles",
            Species::Sheep => "Sheep",
            Species::Pigeon => "Pigeons",
            Species::Stalker => "Stalkers",
        }
    }

    /// Jumps over what's low in its way, and across gaps, on foot
    /// ([`Brain::jump_ahead`]).
    pub fn jumps(self) -> bool {
        matches!(self, Species::Walker | Species::Brute | Species::Bomber | Species::Spitter | Species::Statue | Species::Sheep)
    }

    /// Gets into vehicles and drives them (shaped as the player is, it sits
    /// as they do).
    pub fn drives(self) -> bool {
        self == Species::Walker
    }

    /// Goes over whatever it's on, floor, wall or ceiling, rather than
    /// walking as a body stands ([`Brain::crawl`]).
    pub fn crawls(self) -> bool {
        matches!(self, Species::Centipede | Species::Stalker)
    }

    /// Takes sides and goes after others (not the wildlife).
    pub fn fights(self) -> bool {
        !matches!(self, Species::Turtle | Species::Sheep | Species::Pigeon)
    }

    /// Drawn in its side's colour (the rest look the same whoever they're
    /// with).
    pub fn tinted(self) -> bool {
        self.fights() && self != Species::Ghost
    }

    /// Its pictures, by name (`entities/<species>_<name>.png`): two of it
    /// moving, then the rest.
    pub fn frames(self) -> &'static [&'static str] {
        match self {
            Species::Walker | Species::Fly | Species::Stalker => &["1", "2", "hurt"],
            Species::Centipede => &["head_1", "head_2", "head_hurt"],
            Species::Ghost => &["1", "2"],
            Species::Brute => &["1", "2", "hurt", "charge"],
            Species::Bomber => &["1", "2", "hurt", "lit"],
            Species::Spitter => &["1", "2", "hurt", "spit"],
            Species::Hopper => &["1", "2", "hurt", "leap"],
            Species::Statue => &["1", "2", "hurt"],
            Species::Turtle => &["1", "2", "shell"],
            Species::Sheep => &["1", "2", "graze"],
            Species::Pigeon => &["1", "2", "fly_1", "fly_2"],
        }
    }

    /// Which of its pictures is of it hurt: its own, or (past the last of
    /// them) its first tinted red.
    pub fn hurt_frame(self) -> usize {
        self.frames().iter().position(|f| f.ends_with("hurt")).unwrap_or(self.frames().len())
    }

    /// How big its (square) picture is (m).
    pub fn size(self) -> f32 {
        match self {
            Species::Walker => 1.8,
            Species::Fly => 0.95,
            Species::Centipede => 0.9,
            Species::Ghost => 1.6,
            Species::Brute => 2.7,
            Species::Bomber => 1.0,
            Species::Spitter => 1.4,
            Species::Hopper => 1.3,
            Species::Statue => 2.1,
            Species::Turtle => 0.8,
            Species::Sheep => 1.3,
            Species::Pigeon => 0.5,
            Species::Stalker => 1.7,
        }
    }

    /// How wide a way it takes to get through (m): its hitbox across, less
    /// a little (a walker goes through a doorway, a brute doesn't).
    pub fn girth(self) -> f32 {
        let (_, _, r) = self.shape(Vec3::ZERO, false);
        2.0 * r - 0.15
    }

    /// How far above its body's middle its picture's middle is: the small
    /// ones stand on the floor, not in the middle of a body as tall as the
    /// player's.
    pub fn lift(self) -> f32 {
        match self {
            Species::Walker | Species::Fly | Species::Centipede | Species::Ghost | Species::Stalker => 0.0,
            ground => ground.size() * 0.5 - (HALF + RADIUS) - 0.02,
        }
    }

    /// How its picture turns to face whoever sees it: flies, centipedes and
    /// stalkers (up walls too) to face the way they look, the rest upright
    /// as they stand, turned about their up.
    pub fn facing(self) -> Way {
        if matches!(self, Species::Fly | Species::Centipede | Species::Stalker) { Way::Face } else { Way::Upright }
    }

    /// Seen from the side (and so turned to face the way it's going), not
    /// from the front.
    pub fn side_on(self) -> bool {
        !self.fights()
    }

    /// Where its head is, from its body's middle in its own frame (facing
    /// -z), and how big it is (m): where a hit counts as a headshot. None
    /// for those that are all head (flies) or have none to speak of
    /// (bombers, pigeons); a centipede's is its first segment.
    pub fn head(self) -> Option<(Vec3, f32)> {
        let up = |x: f32, y: f32, z: f32| Vec3::new(x, y - (HALF + RADIUS), z);
        match self {
            Species::Walker | Species::Stalker => Some((Vec3::new(0.0, 0.53, 0.0), 0.3)),
            Species::Ghost => Some((Vec3::new(0.0, 0.32, 0.0), 0.32)),
            Species::Brute => Some((up(0.0, 2.1, -0.12), 0.27)),
            Species::Spitter => Some((up(0.0, 0.85, 0.0), 0.27)),
            Species::Hopper => Some((up(0.0, 0.62, -0.12), 0.2)),
            Species::Statue => Some((up(0.0, 1.67, 0.0), 0.23)),
            Species::Turtle => Some((up(0.0, 0.23, -0.44), 0.11)),
            Species::Sheep => Some((up(0.0, 0.74, -0.62), 0.16)),
            Species::Fly | Species::Centipede | Species::Bomber | Species::Pigeon => None,
        }
    }

    /// What of it can be hit, given its body's middle `p` (off the ground:
    /// a pigeon flying): a capsule's ends and its thickness.
    pub fn shape(self, p: Vec3, flying: bool) -> (Vec3, Vec3, f32) {
        self.shape_along(p, Vec3::Y, flying)
    }

    /// [`Species::shape`] standing along `up` (its capsule along it).
    pub fn shape_along(self, p: Vec3, way_up: Vec3, flying: bool) -> (Vec3, Vec3, f32) {
        let up = |y: f32| p + way_up * (y - (HALF + RADIUS));
        match self {
            Species::Walker => (p - way_up * 0.55, p + way_up * 0.55, 0.45),
            // (Its body and its head, over the legs; they're thin.)
            Species::Stalker => (p - way_up * 0.3, p + way_up * 0.55, 0.45),
            Species::Ghost => (p - way_up * 0.45, p + way_up * 0.55, 0.4),
            Species::Fly | Species::Centipede => (p, p, 0.5),
            Species::Brute => (up(0.7), up(1.9), 0.65),
            Species::Bomber => (up(0.45), up(0.45), 0.42),
            Species::Spitter => (up(0.4), up(0.85), 0.48),
            Species::Hopper => (up(0.42), up(0.42), 0.46),
            Species::Statue => (up(0.5), up(1.6), 0.42),
            Species::Turtle => (up(0.25), up(0.25), 0.32),
            Species::Sheep => (up(0.55), up(0.6), 0.5),
            Species::Pigeon if flying => (p, p, 0.25),
            Species::Pigeon => (up(0.18), up(0.18), 0.22),
        }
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
    /// The wildlife: after no one, and no one's after it.
    Neutral = 3,
}

impl Side {
    /// Those a creature can be put on.
    pub const ALL: [Side; 3] = [Side::Enemy, Side::Ally, Side::None];

    pub fn name(self) -> &'static str {
        match self {
            Side::Enemy => "Enemy",
            Side::Ally => "Ally",
            Side::None => "None",
            Side::Neutral => "Neutral",
        }
    }

    /// Would one on this side go after one on `other`?
    pub fn hostile(self, other: Side) -> bool {
        self != Side::Neutral && other != Side::Neutral && (self == Side::None || self != other)
    }

    /// Do this side's shots and blasts hurt one on `other`? Those they'd
    /// go after, and the wildlife in the way.
    pub fn harms(self, other: Side) -> bool {
        other == Side::Neutral || self == Side::None || self != other
    }

    /// The side this side's shots, blasts, thrown things and blades are
    /// fired from, for whom they hurt ([`Side::harms`]): with friendly fire
    /// on ([`PlayerSettings::friendly_fire`]), that of those on no side
    /// (they hurt anyone), else its own.
    pub fn firing(self, friendly_fire: bool) -> Side {
        if friendly_fire { Side::None } else { self }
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

impl Who {
    /// The creature it is, if it's one.
    pub fn creature(self) -> Option<Entity> {
        match self {
            Who::Creature(e) => Some(e),
            Who::Player => None,
        }
    }
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct EnemySettings {
    /// Whether a new world has the fighting kinds in it (enemies), and the
    /// wildlife (neutrals: turtles, sheep, pigeons).
    pub generate_enemies: bool,
    pub generate_neutrals: bool,
    /// How many of each [`Species`] a new world has (if it has its kind at
    /// all), and how fast each goes (m/s; hoppers: how far they leap, as a
    /// share).
    pub count: [u32; Species::COUNT],
    pub speed: [f32; Species::COUNT],
    /// How many segments the world's centipedes have.
    pub centipede_length: u32,
    /// How the world's stalkers are built: their body plan, and how many
    /// times as long as drawn their legs are ([`LEG_SPAN`]).
    pub stalker_plan: Plan,
    pub stalker_span: f32,
    /// How far walkers, centipedes, ghosts and the rest see.
    pub sight: f32,
    /// How near something has to be for flies to notice, through walls.
    pub hearing: f32,
    /// One that notices someone to go after lets those of its side within
    /// this far of it know (m; walls or no walls; 0: no one), and they go
    /// after them too.
    pub alert: f32,
    /// How many of the world's walkers and flies carry a weapon (a share,
    /// 0 to 1).
    pub armed: f32,
    /// Health multiplier (enemies only).
    pub toughness: f32,
    /// Damage multiplier (enemies only).
    pub strength: f32,
    /// Creatures further than [`FAR`] from the player think (and their
    /// models are posed) only every this many frames (1: every frame).
    pub far_think: u32,
    /// Walkers get into vehicles and drive them, to go after someone far off
    /// (allies, to keep up with the player).
    pub drive: bool,
    /// Hard landings hurt creatures as they do the player (by the player's
    /// fall damage and safe fall: [`PlayerSettings::fall_damage`]).
    pub fall_damage: bool,
}

impl Default for EnemySettings {
    fn default() -> Self {
        Self {
            generate_enemies: false,
            generate_neutrals: true,
            count: [6, 4, 2, 2, 1, 2, 1, 2, 1, 2, 4, 6, 2],
            speed: [3.0, 4.0, 3.5, 3.5, 2.4, 5.5, 1.2, 1.0, 6.5, 0.6, 1.3, 7.0, 3.2],
            centipede_length: LENGTH as u32,
            stalker_plan: Plan::Upright,
            stalker_span: 1.0,
            sight: 30.0,
            hearing: 12.0,
            alert: 20.0,
            armed: 0.0,
            toughness: 1.0,
            strength: 1.0,
            far_think: 4,
            drive: true,
            fall_damage: false,
        }
    }
}

impl EnemySettings {
    pub fn speed(&self, species: Species) -> f32 {
        self.speed[species as usize]
    }

    /// How many of the fighting kinds a new world has.
    pub fn fighters(&self) -> u32 {
        Species::ALL.into_iter().filter(|s| s.fights()).map(|s| self.count[s as usize]).sum()
    }
}

/// Somewhere a creature's been told to go while it has no one to fight (a
/// team's unit: [`crate::modes`]): where its middle would be standing
/// there, the cell that's in, and how near is there (m). `urgent`: it goes
/// there whoever it sees on the way, and fights no one (carrying a flag
/// home). `pass`: it's a point on its way somewhere else, not to stop at
/// (driving, it doesn't get out there).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub at: Vec3,
    pub cell: Option<u32>,
    pub near: f32,
    pub urgent: bool,
    pub pass: bool,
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
    /// What it is (none: the player), and whether it has taken fright
    /// (wildlife: the others of its kind nearby do too).
    pub species: Option<Species>,
    pub afraid: bool,
    /// A bomber that may be picked up and thrown: living, not lit, not
    /// carried or flying.
    pub ready: bool,
}

impl Target {
    pub fn player(player: &Player, cell: Option<u32>) -> Target {
        let (pos, head, vel) = (player.pos, player.eye(), player.vel);
        Target { who: Who::Player, side: Side::Ally, pos, head, vel, cell, species: None, afraid: false, ready: false }
    }

    /// It as seen through a warp, `m` taking where it is to where it seems
    /// to be (its image): the same one, in the same cell.
    pub fn through(self, m: Map) -> Target {
        Target { pos: m.point(self.pos), head: m.point(self.head), vel: m.dir(self.vel), ..self }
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
    /// Nothing overhead in this world (no maze ceiling): flies can go over
    /// walls, but under a roof in it ([`CurrentWorld::covered`]).
    pub sky: bool,
    /// Nothing overhead where the one thinking is: [`Senses::sky`], and not
    /// under a roof (set as it starts thinking).
    pub open_sky: bool,
    /// How high flies keep above route points, which lie on the floor
    /// except in 3D mazes.
    pub hover: f32,
    /// What the player is looking at: from where, which way, and the cosine
    /// of how far off that anything still counts as looked at (none: no
    /// one's looking). Statues stand still under it.
    pub watch: Option<(Vec3, Vec3, f32)>,
    /// The vehicles, for walkers to drive.
    pub vehicles: Vec<Car>,
    /// What falling off the bottom of the world does to a creature.
    pub out_of_bounds: OutOfBounds,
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
            sky: !level.settings.enclosed(),
            open_sky: !level.settings.enclosed(),
            hover: if three { 0.0 } else { 1.2 },
            watch: None,
            vehicles: Vec::new(),
            out_of_bounds: OutOfBounds::Warp,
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
    /// Runs or lands on `who` for `damage`, throwing them at `throw`.
    Ram { who: Who, damage: f32, throw: Vec3 },
    /// A sword's (or a hammer's) blade through `who` (which segment, of a
    /// centipede) for `damage`: thrown at `throw`, knocked along `push`,
    /// the blade come from `line.0` pointing along `line.1`.
    Cut { who: Who, part: usize, damage: f32, throw: Vec3, push: Vec3, line: (Vec3, Vec3) },
    /// Shoots from `from` (the muzzle) along `dir` with `weapon` (a gun).
    Shot { from: Vec3, dir: Vec3, damage: f32, weapon: Weapon },
    /// Sends a rocket, a grenade or a glob off from `from` at `vel`.
    Shell { kind: ShellKind, from: Vec3, vel: Vec3, damage: f32 },
    /// Blows up where it is.
    Burst,
    /// Throws a javelin.
    Throw { throw: Throw, damage: f32 },
    /// Looses an arrow from `from` at `vel`.
    Arrow { from: Vec3, vel: Vec3, damage: f32 },
    /// Throws an energy ball from `from` at `vel`.
    Ball { from: Vec3, vel: Vec3, damage: f32 },
    /// Calls back its energy balls.
    Recall,
}

/// How the player drives a creature they've taken over: as they'd walk
/// (by where the camera looks, `yaw` and `pitch`: [`Brain::drive`]),
/// attacking (a click), its special move (a right click:
/// [`Species::special`]) and where the crosshair points (on a wall, or on
/// whoever's in front of it).
#[derive(Clone, Copy, Debug, Default)]
pub struct Pilot {
    pub input: MoveInput,
    pub yaw: f32,
    pub pitch: f32,
    pub attack: bool,
    pub special: bool,
    pub aim: Vec3,
}

/// What came of a moment's thought.
#[derive(Default, Debug)]
pub struct Outcome {
    /// Just noticed someone to go after.
    pub spotted: bool,
    /// Has someone it's after in view (or in earshot) as it looks about:
    /// who. Those of its side near it are told ([`Brain::told`]).
    pub noticed: Option<Who>,
    /// A walker lifting a bomber, throwing it (so fast), or dropping it.
    pub bomb: Option<(Who, Toss)>,
    /// A blow fell just now (whether it hit anyone or not).
    pub swung: bool,
    pub attack: Option<Attack>,
    /// A stalker's leg landing on someone ([`JAB`]), besides.
    pub jab: Option<Attack>,
    /// A noise it made.
    pub sound: Option<Sound>,
}

/// What a walker does with a bomber of its side ([`Brain::bombing`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Toss {
    Lift,
    Throw(Vec3),
    Drop,
}

/// A walker throwing a bomber: going to it, lifting it over its head,
/// turning and throwing it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bombing {
    Fetch,
    Lift,
    Throw,
}

/// Walkers throwing bombers: they do so at what they're after this far off
/// or more (m), with a bomber of their side this near (m); one time in so
/// many they think of it (and again so long after: s), and not again for so
/// long after a throw (s). Lifting it over the head takes so long (s), and
/// turning to throw it so long, letting go so far through that; it's held so
/// far over the walker's middle (m), and flies so long a way (s per m, and
/// at least, at most).
const BOMB_THROW: (f32, f32) = (5.0, 6.0);
const BOMB_CHANCE: (f32, f32, f32) = (3.0, 1.5, 8.0);
const BOMB_LIFT: f32 = 0.6;
const BOMB_TURN: (f32, f32) = (0.5, 0.3);
const BOMB_HELD: f32 = 1.15;
const BOMB_FLIGHT: (f32, f32, f32) = (0.09, 0.6, 1.5);

/// How a driven centipede was being steered ([`Brain::steer`]): forward,
/// on which face, where the camera looked and which keys were held when it
/// last changed, and how long it's kept on as it was going since going
/// onto another face, if it is.
#[derive(Clone, Copy, Debug, Default)]
struct Steering {
    fwd: Vec3,
    up: Vec3,
    look: Vec2,
    keys: Vec2,
    carry: Option<f32>,
}

/// Steering a centipede: how far towards up a wall looking straight at it
/// turns forward (for each unit of looking into it); how short forward can
/// get before it keeps the way it had; how far the camera turns (rad), or
/// how long (s), before going on over an edge gives way to steering again;
/// and how soon it may leap again (s).
const STEER_UP: f32 = 0.45;
const STEER_FLIP: f32 = 0.25;
const STEER_TURN: f32 = 0.15;
const STEER_CARRY: f32 = 0.3;
const PILOT_HOP: f32 = 0.6;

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

/// Stalkers' legs: how many one has (between these), how long each is from
/// hip to toe (m, between these: one length drawn for the creature, each
/// leg's then so far either side of it, as a share), and how many pieces
/// it's in (between these, so one fewer joints along it). Each piece is a
/// whole number of [`LEG_STEP`]s long, between [`LEG_PIECE`] (the models
/// have one mesh for each such length).
pub const LEGS: (usize, usize) = (4, 8);
pub const LEG_LONG: (f32, f32, f32) = (1.25, 1.9, 0.15);
pub const LEG_PIECES: (usize, usize) = (2, 4);
pub const LEG_STEP: f32 = 0.05;
pub const LEG_PIECE: (f32, f32) = (0.15, 1.9);
/// The least and most of that a piece is drawn with, before its legs are
/// made any longer or shorter ([`LEG_SPAN`]).
pub const LEG_DRAWN: (f32, f32) = (0.25, 0.9);
/// A stalker's hips: how far out from its middle, and how far out of what
/// it's on at its full height (m; as its model has them).
pub const HIP: (f32, f32) = (0.15, 0.6);
/// How much longer or shorter than they were drawn a stalker's legs can be
/// made ([`Build::spanned`]: the spawn menu's leg span), least and most.
pub const LEG_SPAN: (f32, f32) = (0.6, 2.0);
/// A stalker's strike with a leg, at whoever it's against that's within
/// the leg's reach, whatever its hands are doing: how long the leg's drawn
/// back before it lands (s), how long the whole of it takes (s), how long
/// until the next (s), and the harm it does.
pub const JAB: (f32, f32, f32, f32) = (0.24, 0.55, 1.3, 7.0);

/// A stalker's body plan: a walker's body upright on its legs; a
/// spider's, low and level between them, its head in front and its arms
/// either side of it; or halfway between the two: one body for the
/// spider's and the walker's torso, as thin as the walker's and leaning
/// up and forward from between its legs, a walker's head on the front of
/// it (where a spider's is).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Plan {
    #[default]
    Upright,
    Arachnid,
    Halfway,
}

impl Plan {
    pub const ALL: [Plan; 3] = [Plan::Upright, Plan::Arachnid, Plan::Halfway];

    pub fn name(self) -> &'static str {
        match self {
            Plan::Upright => "Upright",
            Plan::Arachnid => "Arachnid",
            Plan::Halfway => "Halfway",
        }
    }

    /// Where its head is from its body's middle, in the frame it faces in
    /// ([`Brain::turned`]), and how big round (as [`Species::head`]).
    pub fn head(self) -> (Vec3, f32) {
        match self {
            Plan::Upright => (Vec3::new(0.0, 0.53, 0.0), 0.3),
            Plan::Arachnid => (Vec3::new(0.0, -0.11, -0.36), 0.2),
            Plan::Halfway => (Vec3::new(0.0, 0.53 - Plan::HEAD_UP, 0.0) + Plan::FACE, 0.3),
        }
    }

    /// How far out of what it's on its eyes are from its body's middle.
    pub fn eye(self) -> f32 {
        match self {
            Plan::Upright => player::EYE,
            Plan::Arachnid => 0.0,
            Plan::Halfway => player::EYE - Plan::HEAD_UP + Plan::FACE.y,
        }
    }

    /// One built halfway: where its one thin body ends, from where it
    /// begins between its legs (where an upright one's torso does; in the
    /// frame it faces in), up and forward; where its shoulders are across
    /// it, a little short of that; and where the middle of its head is, on
    /// the front of it.
    pub const NECK: Vec3 = Vec3::new(0.0, 0.3, -0.5);
    pub const SHOULDERS: Vec3 = Vec3::new(0.0, 0.225, -0.359);
    pub const FACE: Vec3 = Vec3::new(0.0, 0.394, -0.676);
    /// How far over where its torso begins the middle of an upright one's
    /// head is.
    const HEAD_UP: f32 = 0.71;

    /// Its body low and level between its legs (a spider's, whatever
    /// stands on it).
    pub fn low(self) -> bool {
        self != Plan::Upright
    }
}

/// A stalker's leg striking ([`JAB`]): which leg, at whom, where they were
/// when last seen to, how long since it began, and whether it's landed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jab {
    pub leg: usize,
    pub who: Who,
    pub at: Vec3,
    pub t: f32,
    pub landed: bool,
}

/// One of a stalker's legs: where round its body it's jointed on (rad,
/// turning to its left from straight ahead), and how long each of its
/// pieces is, from the hip out (m).
#[derive(Clone, Debug, PartialEq)]
pub struct Leg {
    pub angle: f32,
    pub pieces: Vec<f32>,
}

impl Leg {
    /// How long it is, hip to toe, laid out straight (m).
    pub fn long(&self) -> f32 {
        self.pieces.iter().sum()
    }

    /// How far out from its body's middle its foot stands, at rest (m): the
    /// longer the leg, the wider.
    pub fn stance(&self) -> f32 {
        0.6 + 0.5 * (self.long() - LEG_LONG.0)
    }

    /// Which way out from its body's middle it goes, in its legs' frame
    /// (ahead is -z, its left -x).
    pub fn way(&self) -> Vec3 {
        Vec3::new(-self.angle.sin(), 0.0, -self.angle.cos())
    }
}

/// How a stalker is built, which no two are alike in: its legs, in order
/// round its body from the front left to the front right.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Build {
    pub plan: Plan,
    pub legs: Vec<Leg>,
}

impl Build {
    /// One drawn at random: so many legs ([`LEGS`], an odd one out at the
    /// back), spread down each side from near the front to near the back,
    /// each a little off its place; each so long ([`LEG_LONG`]) and in so
    /// many pieces ([`LEG_PIECES`]) of lengths of their own.
    pub fn random(rng: &mut Rng) -> Build {
        let n = LEGS.0 + rng.below(LEGS.1 - LEGS.0 + 1);
        let long = rand(rng, LEG_LONG.0, LEG_LONG.1);
        let mut angles: Vec<f32> = Vec::with_capacity(n);
        let side = n / 2;
        // (Down the left side from the front, the odd one at the back, up
        // the right side.)
        let (first, last) = (0.5, PI - if n % 2 == 1 { 0.75 } else { 0.5 });
        let at = |k: usize| if side == 1 { FRAC_PI_4 * 2.0 } else { first + (last - first) * k as f32 / (side - 1) as f32 };
        let gap = if side > 1 { (last - first) / (side - 1) as f32 } else { 1.0 };
        for k in 0..side {
            angles.push(at(k) + rand(rng, -0.22, 0.22) * gap);
        }
        if n % 2 == 1 {
            angles.push(PI + rand(rng, -0.15, 0.15));
        }
        for k in (0..side).rev() {
            angles.push(TAU - at(k) + rand(rng, -0.22, 0.22) * gap);
        }
        let legs = angles
            .into_iter()
            .map(|angle| {
                let pieces = LEG_PIECES.0 + rng.below(LEG_PIECES.1 - LEG_PIECES.0 + 1);
                let long = long * (1.0 + rand(rng, -LEG_LONG.2, LEG_LONG.2));
                let shares: Vec<f32> = (0..pieces).map(|_| rand(rng, 0.7, 1.3)).collect();
                let all: f32 = shares.iter().sum();
                let pieces = shares.iter().map(|s| ((long * s / all / LEG_STEP).round() * LEG_STEP).clamp(LEG_DRAWN.0, LEG_DRAWN.1)).collect();
                Leg { angle, pieces }
            })
            .collect();
        Build { plan: Plan::Upright, legs }
    }

    /// How far lower than a stalker's usual its body rides (m; its
    /// middle's kept [`HALF`] + [`RADIUS`] out of what it's on, and it's
    /// drawn, aims and is hit this much nearer): a spider's hangs low
    /// between its legs, and legs too short to hold it up let it down
    /// until they reach.
    pub fn drop(&self) -> f32 {
        let base = if self.plan.low() { 0.25 } else { 0.0 };
        // (How high its hips can be for every foot to stand where it
        // would, the leg not quite straight.)
        let held = self.legs.iter().map(|leg| ((0.9 * leg.long()).powi(2) - (leg.stance() - HIP.0).powi(2)).max(0.0).sqrt()).fold(f32::MAX, f32::min);
        (HIP.1 - held).clamp(base, 0.45)
    }

    /// It with its legs `span` times as long ([`LEG_SPAN`]), piece by
    /// piece, each still one of the lengths pieces come in.
    pub fn spanned(mut self, span: f32) -> Build {
        let span = span.clamp(LEG_SPAN.0, LEG_SPAN.1);
        for piece in self.legs.iter_mut().flat_map(|leg| &mut leg.pieces) {
            *piece = ((*piece * span / LEG_STEP).round() * LEG_STEP).clamp(LEG_PIECE.0, LEG_PIECE.1);
        }
        self
    }

    /// One for a picture of the kind: six legs of three pieces, alike on
    /// both sides.
    pub fn typical() -> Build {
        let legs = [0.55, 1.5, 2.5, TAU - 2.5, TAU - 1.5, TAU - 0.55].into_iter().map(|angle| Leg { angle, pieces: vec![0.5, 0.6, 0.45] }).collect();
        Build { plan: Plan::Upright, legs }
    }
}

/// A hit for a creature's model to flinch from ([`Brain::struck`],
/// [`Brain::blasted`]): a point on the line it came along, which way it
/// went, and how hard it was (its damage, as a share of the creature's
/// full health).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flinch {
    pub at: Vec3,
    pub dir: Vec3,
    pub share: f32,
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
        let (half, up) = (if p.mode == MoveMode::Walk { p.half() } else { 0.0 }, p.up());
        Hitbox { who: Who::Player, part: 0, side: Side::Ally, a: p.pos - up * half, b: p.pos + up * half, r: RADIUS }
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
        .filter(|h| h.who != by && side.harms(h.side))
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

/// How to throw something `speed` fast from `from` at `target` when it
/// can't get there: that way, as far as it goes (on the slope up or down to
/// it, the furthest throw is halfway between straight up and along it).
pub fn throw_toward(from: Vec3, target: Vec3, speed: f32) -> Vec3 {
    let d = target - from;
    let flat = Vec2::new(d.x, d.z);
    let angle = FRAC_PI_4 + 0.5 * d.y.atan2(flat.length());
    let across = flat.normalize_or(Vec2::NEG_Y) * angle.cos();
    Vec3::new(across.x, angle.sin(), across.y) * speed
}

/// [`aim_throw`] for a thrower whose frame is `f`: falling along its down,
/// the arc across its ground (in a level world, just as [`aim_throw`]).
pub fn aim_throw_in(f: Frame, from: Vec3, target: Vec3, vel: Vec3, speed: f32, gravity: f32) -> Option<Vec3> {
    if f.level() {
        return aim_throw(from, target, vel, speed, gravity);
    }
    aim_throw(Vec3::ZERO, f.local(target - from), f.local(vel), speed, gravity).map(|v| f.out(v))
}

/// [`throw_toward`] for a thrower whose frame is `f`.
pub fn throw_toward_in(f: Frame, from: Vec3, target: Vec3, speed: f32) -> Vec3 {
    if f.level() {
        return throw_toward(from, target, speed);
    }
    f.out(throw_toward(Vec3::ZERO, f.local(target - from), speed))
}

/// What the kinds with ways of their own are up to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Nothing special.
    Usual,
    /// A brute stamping before a charge (time left); charging (which way,
    /// for how much longer); stunned by a wall (time left).
    WindUp(f32),
    Charge(Vec3, f32),
    Stunned(f32),
    /// A bomber's fuse burning (time left).
    Fuse(f32),
    /// A hopper crouching before a leap (time left), and in the air.
    Crouch(f32),
    Leap,
    /// A statue being looked at.
    Stone,
    /// A turtle in its shell (time left).
    Shell(f32),
    /// Wildlife running (or flying) from where the fright came from, for
    /// how much longer.
    Flee(Vec3, f32),
    /// A pigeon on its way to somewhere to come down.
    Flight(Vec3),
}

/// A crawler at `h` (`SEGMENT` off what it's on, `u` out of it), going
/// along `f` by `step`, has nothing under it ahead: it's at an edge. Round
/// it, onto whatever face is there: feeling for one from points swung round
/// the edge, from beyond it to under it (so a wall's far side, however thin
/// the wall, or the underside of a floor). Where the head goes, the way out
/// of the face, and the way on along it; None if there's nothing there.
fn round_edge(world: &mut CollisionWorld, h: Vec3, u: Vec3, f: Vec3, step: f32) -> Option<(Vec3, Vec3, Vec3)> {
    let pivot = h - u * SEGMENT + f * (step * 0.5);
    let side = u.cross(f).normalize_or_zero();
    let reach = SEGMENT + step + 0.05;
    let mut was = h;
    for k in 1..=16 {
        let swing = PI * k as f32 / 16.0;
        let out = u * swing.cos() + f * swing.sin();
        let from = pivot + out * reach;
        // (Only from where it could get to, round the outside of the edge.)
        if !world.clear(was, from) {
            return None;
        }
        was = from;
        let Some(hit) = world.ray(from, pivot - out * 0.1) else { continue };
        let n = if hit.normal.dot(out) < 0.0 { -hit.normal } else { hit.normal };
        if n.dot(u) > 0.97 || n.dot(out) < 0.2 {
            continue;
        }
        let p = from.lerp(pivot - out * 0.1, hit.t) + n * SEGMENT;
        return Some((p, n, side.cross(n).normalize_or(-u)));
    }
    None
}

/// How to send something from `from`, falling at `gravity`, to be at `to`
/// after `time` seconds.
pub fn lob(from: Vec3, to: Vec3, gravity: f32, time: f32) -> Vec3 {
    let time = time.max(1e-3);
    (to - from) / time + Vec3::Y * (0.5 * gravity * time)
}

/// Whether a creature of `species` flying from `from` to `to` (its body's
/// middle) runs into anything on the way: rays from the ends of its body as
/// it is to the side of it facing the way it goes as it will be (its front,
/// and its top going up), so nothing is passed through; what it only
/// brushes beside it doesn't count.
fn swept_into(world: &mut CollisionWorld, species: Species, from: Vec3, to: Vec3) -> bool {
    let way = (to - from).normalize_or_zero();
    if way == Vec3::ZERO {
        return false;
    }
    let (a_up, b_up) = (world.pull.up(from), world.pull.up(to));
    let ((a, b, r), (a2, b2, _)) = (species.shape_along(from, a_up, false), species.shape_along(to, b_up, false));
    let sides = [way, Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z];
    let ends = if a == b { &[(a, a2)][..] } else { &[(a, a2), (b, b2)][..] };
    ends.iter().any(|&(start, end)| sides.iter().filter(|d| d.dot(way) > 0.2).any(|d| world.ray(start, end + *d * r).is_some()))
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
    route: Route,
    next: usize,
    came_from: Option<u32>,
    replan: f32,
    look: f32,
    /// Noticed what it's after at the last look (walkers and centipedes see
    /// it, flies hear it), and whether it's in plain view: seen, and with
    /// nothing in the way, or only through glass (`glass`), so it can be
    /// shot at but not gone straight at.
    aware: bool,
    sees: bool,
    glass: bool,
    /// Seen at the last look only through a warp: the end it was seen
    /// through (by its [`crate::procedural::warp::Gate::id`]), where what
    /// it's after is gone at, aimed at and hit as its image there.
    seen_through: Option<u64>,
    /// The warps its body went through this frame (their maps, composed),
    /// for what it carries over its head to go with it.
    went: Option<Map>,
    /// An ally on its way back to the player.
    following: bool,
    /// Where it's been told to go, with no one to fight ([`Order`]).
    pub order: Option<Order>,
    /// Posted where it stands ([`crate::minigames`]): it goes nowhere,
    /// sees a long way ([`POSTED`]) and throws from there at whatever it
    /// can reach.
    pub posted: bool,
    cooldown: f32,
    /// Flashing from a hit (s left).
    pub hurt: f32,
    /// Hits its model has yet to flinch from (taken as it's posed:
    /// [`crate::models`]).
    pub flinches: Vec<Flinch>,
    dead: bool,
    /// Time left showing the splat once dead.
    pub dying: f32,
    rest: f32,
    /// How much higher a fly tries to go to get over what's in its way.
    climb: f32,
    /// Progress checks: time to the next, and time spent trying to move.
    check: f32,
    effort: f32,
    /// Those standing in its way ([`in_the_way`]), as of the frame before;
    /// and whether it's after somewhere to be (so stands its ground among
    /// them, as does one hunting).
    crowd: Crowd,
    /// On foot in the way of a vehicle its own side is driving: which way
    /// it steps out of its way ([`Brain::make_way`]).
    aside: Option<Vec3>,
    bound: bool,
    progress: Vec3,
    /// Held back at the top of a drop this step; and, held back so going
    /// straight at what it's after, how long it goes by its route instead
    /// (s).
    at_edge: bool,
    detour: f32,
    /// Got nowhere on its last route: the next goes by the middle of the
    /// cell it's in first (caught on a bridge's posts coming at it from
    /// the side, say).
    by_middle: bool,
    /// Its way round what's solid between it and where it's going
    /// ([`Brain::round`]).
    around: Around,
    /// Until it may jump again (s); whether it's in the air from a jump of
    /// its own (and how fast it means to go across, leaping a gap); that it
    /// jumped just now (for the sound); whether something low's in its way
    /// (to try a jump before giving up on its way), and whether it did.
    leap: f32,
    leaping: Option<f32>,
    pub jumped: bool,
    /// A gap ahead it can leap (how fast), found this step.
    gap: Option<f32>,
    /// A driven centipede's steering, kept from step to step.
    steering: Steering,
    blocked_low: bool,
    tried_jump: bool,
    /// Hunting: the head of what it's after, to keep an eye on.
    pub focus: Option<Vec3>,
    /// Armed: what it's aiming at, and since it last fired or threw.
    pub aim: Option<Vec3>,
    pub since_attack: f32,
    /// A blow being wound up: how long until it falls (s).
    pub blow: Option<f32>,
    /// Its sword (or hammer) arm, swung as the player's is ([`slash`]).
    pub arm: crate::sword::Arm,
    /// A centipede's body, the head first, and where the head has been
    /// (latest first) for the rest to follow: each point of that, which way
    /// up was there, and whether the head went through a warp between it
    /// and the point before it (no way at all, from the one to the other).
    pub segments: Vec<Segment>,
    trail: VecDeque<(Vec3, Vec3, bool)>,
    /// A centipede or a stalker crawling (on floors, up walls, over
    /// ceilings): away from what it's on, the way it's headed along it, and
    /// whether it's let go and is falling.
    pub up: Vec3,
    pub ahead: Vec3,
    pub falling: bool,
    /// Until a centipede may jump off what it's on again (s).
    hop: f32,
    /// How a stalker's built ([`Build`]; none of the others have any).
    pub build: Build,
    /// A stalker's leg striking, and until the next may (s).
    pub jab: Option<Jab>,
    jab_rest: f32,
    /// Energy balls: those going round it and those out, and since it last
    /// called them back.
    pub reserve: Reserve,
    since_recall: f32,
    /// A ghost circling what it's after: which way round (1 or -1), and for
    /// how much longer.
    circle: f32,
    turn: f32,
    /// What it's up to, for the kinds with ways of their own.
    pub act: Act,
    /// Those a charge or a leap has hit already.
    struck: Vec<Who>,
    /// A bomber that has gone off.
    burst: bool,
    /// How it stands: a statue reaching out (0 to 1: it only changes when
    /// no one's looking); a spitter's mouth after spitting, a sheep's head
    /// down grazing.
    pub pose: f32,
    /// Until it next makes a noise of its own.
    noise: f32,
    /// In the gravity gun's hold: it doesn't move itself, or think.
    pub held: bool,
    /// A specimen, to be looked at ([`Brain::with_show`]): it stays where
    /// it is and does nothing, whatever's done to it.
    pub shown: bool,
    /// Held by a joint ([`crate::props`]): it goes about as it would, but
    /// doesn't go for a vehicle.
    pub tied: bool,
    /// Carried in someone's hands (the player's, or a walker's over its
    /// head): it neither thinks nor moves itself. A bomber thrown, flying
    /// until it lands or hits someone, when it goes off.
    pub carried: Option<Who>,
    pub lobbed: bool,
    /// A walker throwing a bomber: which, at what stage and how long it's
    /// been at it; until it may think of doing so again.
    bombing: Option<(Who, Bombing, f32)>,
    bomb_wait: f32,
    /// Its full health; the damage taken in the last [`BLOW`] seconds (a
    /// shotgun's pellets are one blow) and how long that has left; how
    /// long since something violent hit it (a blast, a rail, a shotgun, a
    /// prop or a vehicle at speed: [`Brain::violent`]).
    pub full: f32,
    recent: (f32, f32),
    violence: f32,
    /// Killed by a blow that tears it apart (else it falls limp, as a
    /// ragdoll, with 3D models: [`crate::ragdoll`]); hit hard enough to be
    /// knocked down, though it lives.
    pub gibbed: bool,
    pub knocked: bool,
    /// Limp, a ragdoll ([`crate::ragdoll`]): it neither thinks nor moves
    /// itself; its body goes where the ragdoll does. Just up from it, how
    /// long the ragdoll has yet to ease into its model (s).
    pub limp: bool,
    pub rising: f32,
    /// How the last blow landed (see [`Brain::struck`]): for a ragdoll it
    /// makes, or lands on.
    pub landed: Option<Landed>,
    /// A walker driving ([`EnemySettings::drive`]): the vehicle it's in
    /// (getting in, driving it or getting out: [`crate::vehicles`] moves its
    /// body meanwhile, sat in its seat as [`Player::seat`] says); the one
    /// it's on its way to get into, and for how long (s); in one, where it
    /// means to drive to and how (none: it stops) and whether it means to
    /// get out; until it may go for one again (s). Whether it's riding
    /// along in it (or on its way to) rather than driving it: then it only
    /// means to get out, once no one's driving it ([`Brain::think_riding`]).
    pub vehicle: Option<Entity>,
    pub mount: Option<Entity>,
    mount_time: f32,
    pub drive: Option<Goal>,
    pub alight: bool,
    ride_wait: f32,
    pub passenger: bool,
}

/// How a blow landed on a creature: how it pushes a ragdoll
/// ([`crate::ragdoll::Push`]), how much of that it's thrown already (added
/// to how it's going), and how long ago (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landed {
    pub push: crate::ragdoll::Push,
    pub added: Vec3,
    pub age: f32,
}

impl Landed {
    /// A blow landing at `at`, pushing a ragdoll `dv` (m/s, as for the whole
    /// body), `added` of it thrown already; after `was`, if that landed just
    /// now, as one blow with it (a shotgun's pellets push together).
    pub fn at(was: Option<Landed>, at: Vec3, dv: Vec3, added: Vec3) -> Landed {
        use crate::ragdoll::Push;
        let (dv, added) = match was {
            Some(Landed { push: Push::At { dv: before, .. }, added: then, age }) if age <= 0.0 => (before + dv, then + added),
            _ => (dv, added),
        };
        Landed { push: Push::At { at, dv }, added, age: 0.0 }
    }

    /// How hard a blow (its `damage`, going along `dir`) that throws what it
    /// hits `kick` pushes a ragdoll: by the kick, or if there's none, by the
    /// damage ([`crate::ragdoll::SHOT`]).
    pub fn push(dir: Vec3, damage: f32, kick: Vec3) -> Vec3 {
        use crate::ragdoll::SHOT;
        if kick != Vec3::ZERO { kick } else { dir.normalize_or_zero() * (damage * SHOT.0).min(SHOT.1) }
    }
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
            side: if species.fights() { Side::Enemy } else { Side::Neutral },
            colour: 0,
            weapon: Weapon::Empty,
            body,
            health: species.health() * toughness.max(0.05),
            mind: Mind::Wander,
            quarry: None,
            cell: None,
            home: pos,
            route: Route::default(),
            next: 0,
            came_from: None,
            replan: 0.0,
            look: rand(rng, 0.0, 0.2),
            aware: false,
            sees: false,
            glass: false,
            seen_through: None,
            went: None,
            following: false,
            order: None,
            posted: false,
            shown: false,
            cooldown: 0.0,
            hurt: 0.0,
            flinches: Vec::new(),
            dead: false,
            dying: 0.0,
            rest: rand(rng, 0.0, 1.0),
            climb: 0.0,
            check: 1.0,
            effort: 0.0,
            crowd: Crowd::default(),
            aside: None,
            bound: false,
            progress: pos,
            at_edge: false,
            detour: 0.0,
            by_middle: false,
            around: Around::default(),
            leap: 0.0,
            leaping: None,
            jumped: false,
            gap: None,
            steering: Steering::default(),
            blocked_low: false,
            tried_jump: false,
            focus: None,
            aim: None,
            since_attack: 10.0,
            blow: None,
            arm: default(),
            segments: Vec::new(),
            trail: VecDeque::new(),
            up: Vec3::Y,
            ahead,
            falling: false,
            hop: 0.0,
            build: Build::default(),
            jab: None,
            jab_rest: 0.0,
            reserve: Reserve::default(),
            since_recall: 10.0,
            circle: if rng.below(2) == 0 { 1.0 } else { -1.0 },
            turn: rand(rng, TURN_ABOUT.0, TURN_ABOUT.1),
            act: Act::Usual,
            struck: Vec::new(),
            burst: false,
            pose: 0.0,
            noise: rand(rng, 2.0, 12.0),
            held: false,
            tied: false,
            carried: None,
            lobbed: false,
            bombing: None,
            bomb_wait: 0.0,
            full: species.health() * toughness.max(0.05),
            recent: (0.0, 0.0),
            violence: 0.0,
            gibbed: false,
            knocked: false,
            limp: false,
            rising: 0.0,
            landed: None,
            vehicle: None,
            mount: None,
            mount_time: 0.0,
            drive: None,
            alight: false,
            ride_wait: 0.0,
            passenger: false,
        };
        let mut brain = brain.with_weapon(species.weapon()).with_length(LENGTH);
        // (Drawn last, and only for these: the others are made as they
        // always were from the same numbers.)
        if species == Species::Stalker {
            brain.build = Build::random(rng);
        }
        brain
    }

    /// On `side`, in its colour (one at random, on none). The wildlife
    /// stays on nobody's.
    pub fn with_side(mut self, side: Side) -> Brain {
        if !self.species.fights() {
            return self;
        }
        self.side = side;
        let wild = COLORS.len() - 2;
        self.colour = match side {
            Side::Enemy => 0,
            Side::Ally => 1,
            // Something it drew at random when it was made.
            Side::None | Side::Neutral => 2 + (self.rest * 7919.0) as usize % wild,
        };
        self
    }

    /// Carrying `weapon`, if it can (nothing: what its kind carries), energy
    /// balls with a full set going round.
    pub fn with_weapon(mut self, weapon: Weapon) -> Brain {
        if self.species.can_carry() {
            // (The gravity gun's not for them, nor charges.)
            self.weapon = if matches!(weapon, Weapon::Empty | Weapon::Gravity | Weapon::Charges | Weapon::Spawner) { self.species.weapon() } else { weapon };
        }
        self.reserve = if self.weapon == Weapon::Energy { Reserve::full(BALLS) } else { Reserve::default() };
        self
    }

    /// Posted where it stands ([`Brain::posted`]), its first throw no
    /// sooner than `wait` seconds from now.
    pub fn with_post(mut self, wait: f32) -> Brain {
        (self.posted, self.cooldown) = (true, wait);
        self
    }

    /// A specimen ([`Brain::shown`]), stood looking along `facing` (level),
    /// on no side.
    pub fn with_show(mut self, facing: Vec3) -> Brain {
        self.body.yaw = (-facing.x).atan2(-facing.z);
        self.body.heading = self.body.yaw;
        self.ahead = Quat::from_rotation_y(self.body.yaw) * Vec3::NEG_Z;
        // (On no side: the fighting kinds have no look as wildlife.)
        self.shown = true;
        self = self.with_side(Side::None);
        let segments = self.segments.len();
        if segments > 0 { self.with_length(segments) } else { self }
    }

    /// A stalker of that body plan, its legs `span` times as long as they
    /// were drawn ([`Build::spanned`]); anything else stays as it is.
    pub fn with_build(mut self, plan: Plan, span: f32) -> Brain {
        if self.species == Species::Stalker {
            self.build = Build { plan, ..std::mem::take(&mut self.build).spanned(span) };
        }
        self
    }

    /// A centipede `n` segments long, coiled up where it is (anything else
    /// stays as it is).
    pub fn with_length(mut self, n: usize) -> Brain {
        if self.species == Species::Centipede {
            // (Heading the way its body faces, in its frame.)
            if !self.body.frame.level() {
                self.ahead = self.body.frame.facing(self.body.yaw);
            }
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

    /// Back on its feet at `pos` facing `yaw` (in its body's frame, which
    /// the caller has stood upright for there) and going at `vel` (as it
    /// was limp: still falling, it falls on), after lying limp: its way
    /// planned afresh, any blow it was winding up forgotten.
    pub fn get_up(&mut self, pos: Vec3, yaw: f32, vel: Vec3) {
        (self.limp, self.knocked, self.blow, self.landed, self.bombing) = (false, false, None, None, None);
        (self.body.pos, self.body.vel, self.body.yaw) = (pos, vel, yaw);
        (self.up, self.falling) = (self.body.up(), true);
        self.route.clear();
        (self.replan, self.leaping) = (0.0, None);
    }

    /// Getting into `vehicle` (seated in it from the start, as `seat` has
    /// it, the way in on from where it stands): it drives it once it's in,
    /// or rides along in it, if `passenger`.
    pub fn got_in(&mut self, vehicle: Entity, seat: Seat, passenger: bool) {
        (self.vehicle, self.mount, self.drive, self.alight, self.passenger) = (Some(vehicle), None, None, false, passenger);
        (self.blow, self.aim, self.bombing) = (None, None, None);
        self.body.seat = Some(seat);
        self.route.clear();
    }

    /// Moved to another seat of the vehicle it's in (the player took its
    /// own, or changed places with it): from now on it drives, or rides
    /// along if `passenger`, where it's going thought out afresh.
    pub fn changed_seat(&mut self, passenger: bool) {
        (self.passenger, self.drive, self.alight) = (passenger, None, false);
    }

    /// Out of the vehicle it was in (got out, or thrown out): standing with
    /// its middle at `at`, facing `yaw` and going at `vel`, its way planned
    /// afresh; it doesn't go for another for a while.
    pub fn got_out(&mut self, at: Vec3, yaw: f32, vel: Vec3) {
        self.body.alight(at, yaw, vel);
        (self.body.yaw, self.body.pitch, self.body.heading) = (yaw, 0.0, yaw);
        (self.vehicle, self.drive, self.alight, self.ride_wait, self.passenger) = (None, None, false, RIDE_WAIT, false);
        self.route.clear();
        (self.replan, self.leaping) = (0.0, None);
        self.progress = at;
    }

    /// In a vehicle (getting in, driving or getting out).
    pub fn in_vehicle(&self) -> bool {
        self.vehicle.is_some()
    }

    /// A centipede lying limp: its segments where `points` (its ragdoll's,
    /// head first) are, its body over the head.
    pub fn lie(&mut self, points: &[Vec3]) {
        for (s, p) in self.segments.iter_mut().zip(points) {
            s.pos = *p;
        }
        if let Some(head) = points.first() {
            self.body.pos = *head + self.body.up() * (HALF + RADIUS - SEGMENT);
        }
    }

    /// A centipede back on its feet from lying limp with its segments at
    /// `points` (head first): its trail laid back along them, so it follows
    /// on from where they lie; fallen, as after being carried, until it
    /// finds its feet. (Up as its body's frame has it: the way up where it
    /// last crawled.) Going at `vel`, as it was limp.
    pub fn get_up_chain(&mut self, points: &[Vec3], vel: Vec3) {
        self.lie(points);
        self.trail.clear();
        let (f, up) = (self.body.frame, self.body.up());
        for w in points.windows(2) {
            let n = (w[0].distance(w[1]) / TRAIL_STEP).ceil().max(1.0) as usize;
            for k in 0..n {
                self.trail.push_back((w[0].lerp(w[1], k as f32 / n as f32), up, false));
            }
        }
        if let Some(&last) = points.last() {
            self.trail.push_back((last, up, false));
        }
        if let (Some(&head), Some(&next)) = (points.first(), points.get(1)) {
            let ahead = f.flat(head - next).normalize_or(self.ahead);
            (self.ahead, self.body.yaw) = (ahead, yaw_in(f, ahead));
        }
        (self.limp, self.knocked, self.blow, self.landed, self.bombing) = (false, false, None, None, None);
        (self.up, self.falling, self.body.vel) = (up, true, vel);
        self.route.clear();
        (self.replan, self.leaping) = (0.0, None);
    }

    /// What's about to hurt it is violent (a blast, a rail, a shotgun, a
    /// prop or a vehicle at speed): killed by it, it may come apart.
    pub fn violent(&mut self) {
        self.violence = BLOW;
    }

    /// Whether the blow that just killed it tears it apart (see [`GIBS`]).
    fn tears(&self) -> bool {
        let always = matches!(self.species, Species::Bomber | Species::Centipede | Species::Fly | Species::Statue | Species::Spitter | Species::Turtle);
        always || (self.violence > 0.0 && self.recent.0 >= GIBS.0 * self.full) || self.recent.0 >= GIBS.1 * self.full
    }

    pub fn hunting(&self) -> bool {
        matches!(self.mind, Mind::Hunt(_))
    }

    /// Carrying a weapon.
    pub fn armed(&self) -> bool {
        self.weapon != Weapon::Empty
    }

    /// Carrying something to shoot or throw (not a sword or a hammer,
    /// swung up close as fists are).
    pub fn shoots(&self) -> bool {
        !matches!(self.weapon, Weapon::Empty | Weapon::Sword | Weapon::Hammer | Weapon::Gravity | Weapon::Chain | Weapon::Charges | Weapon::Spawner)
    }

    /// How far off it shoots or throws what it carries from (m; 0: it
    /// doesn't).
    fn range(&self) -> f32 {
        match self.weapon {
            Weapon::Gun => GUN_RANGE,
            // (Posted: as far as a throw carries, all but.)
            Weapon::Javelin if self.posted => 0.95 * THROW_SPEED * THROW_SPEED / THROW_GRAVITY,
            Weapon::Javelin => THROW_RANGE,
            Weapon::Energy => BALL_RANGE,
            Weapon::Shotgun => SHOTGUN.3,
            Weapon::Smg => SMG.3,
            Weapon::Rail => RAIL.3,
            Weapon::Rocket => ROCKET.3,
            Weapon::Grenade => GRENADE.3,
            Weapon::Bow => BOW.3,
            Weapon::Empty | Weapon::Gravity | Weapon::Sword | Weapon::Hammer | Weapon::Chain | Weapon::Charges | Weapon::Spawner => 0.0,
        }
    }

    /// A sword or a hammer in hand: its blows are swings of that, as the
    /// player's are ([`slash`]).
    pub fn swings(&self) -> bool {
        self.weapon.swung() && self.holding()
    }

    /// How far its bow's drawn (0 to 1): as it brings it to bear, the
    /// string coming back over the time it takes to draw the next arrow.
    pub fn drawn(&self) -> f32 {
        match (self.weapon, self.aim) {
            (Weapon::Bow, Some(_)) => (1.0 - self.cooldown / BOW.1).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    /// Its blow (winding up, reach, damage, rest after): a sword's or a
    /// hammer's in hand, else its own.
    fn blow_of(&self) -> (f32, f32, f32, f32) {
        let own = (self.species.wind_up(), self.species.reach(), self.species.damage(), self.species.cooldown());
        match self.weapon {
            Weapon::Sword => (SWORD.2, own.1 + SWORD.1, SWORD.0, SWORD.3),
            Weapon::Hammer => (HAMMER.2, own.1 + HAMMER.1, HAMMER.0, HAMMER.3),
            _ => own,
        }
    }

    /// Has its weapon in hand: always a gun or a launcher, a javelin unless
    /// one was thrown just now (energy balls go round it instead).
    pub fn holding(&self) -> bool {
        // (Driving a vehicle, its hands are on the wheel, but for when
        // it's shooting from its seat.)
        if self.vehicle.is_some() && !self.passenger && self.aim.is_none() {
            return false;
        }
        self.in_hand()
    }

    /// [`Brain::holding`], whatever it's sitting in.
    fn in_hand(&self) -> bool {
        match self.weapon {
            Weapon::Javelin => self.since_attack > THROW_RELOAD,
            Weapon::Empty | Weapon::Energy => false,
            _ => true,
        }
    }

    /// Something's up (a gunshot nearby): hunt `who`, unless already after
    /// someone, which goes on. True if it wasn't hunting. (Wildlife takes
    /// fright instead.)
    pub fn alert(&mut self, who: Who) -> bool {
        if !self.species.fights() {
            self.startle(self.body.pos + self.body.frame.turned(self.body.yaw) * Vec3::NEG_Z);
            return false;
        }
        let fresh = !self.hunting();
        match fresh {
            true => self.hunt(who),
            false => self.mind = Mind::Hunt(0.0),
        }
        fresh
    }

    /// Told by one of its side near it that `who` is about
    /// ([`EnemySettings::alert`]): after them, unless it's after someone
    /// already, has somewhere to be whoever's about, or is in no state to
    /// (dead, limp, carried, wildlife). They're found by the usual ways,
    /// and forgotten in time if they never come into view.
    pub fn told(&mut self, who: Who) -> bool {
        let busy = self.hunting() || self.order.is_some_and(|o| o.urgent);
        let able = self.species.fights() && self.alive() && !self.limp && !self.held && self.carried.is_none();
        if busy || !able {
            return false;
        }
        self.hunt(who);
        true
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
        (self.up, self.falling) = (self.body.up(), false);
    }

    /// Back to wandering (or, for allies, to the player).
    pub fn calm(&mut self) {
        self.mind = Mind::Wander;
        self.quarry = None;
        self.route.clear();
        self.climb = 0.0;
        self.aware = false;
        (self.sees, self.glass, self.seen_through) = (false, false, None);
        self.focus = None;
        self.aim = None;
    }

    /// Take `damage` (on segment `part`, for a centipede) from `by`, and go
    /// after them. True if it killed it (a centipede: the segment; the
    /// centipede comes apart in [`Brain::split`]).
    pub fn wound(&mut self, part: usize, damage: f32, by: Who) -> bool {
        self.suffer(part, damage, Some(by))
    }

    /// Killed outright, by no one (fallen off the world): a centipede's
    /// every segment (it comes apart in [`Brain::split`]).
    pub fn kill(&mut self) {
        if self.dead {
            return;
        }
        if self.species == Species::Centipede {
            for s in &mut self.segments {
                s.health = 0.0;
            }
            return;
        }
        self.health = 0.0;
        self.die(if self.species == Species::Bomber { 0.12 } else { 0.6 });
    }

    /// Take `damage` (on segment `part`) from no one (a hard landing): as a
    /// wound, but it goes after no one, nor takes fright.
    pub fn harm(&mut self, part: usize, damage: f32) -> bool {
        self.suffer(part, damage, None)
    }

    fn suffer(&mut self, part: usize, damage: f32, by: Option<Who>) -> bool {
        if self.dead {
            return false;
        }
        // Stone and shell take most of it.
        let damage = match self.act {
            Act::Stone => damage * STONE,
            Act::Shell(_) => damage * SHELL,
            _ => damage,
        };
        match by {
            Some(by) if self.species.fights() => self.hunt(by),
            Some(_) => self.startle(self.body.pos + self.body.frame.turned(self.body.yaw) * Vec3::NEG_Z),
            None => {}
        }
        self.hurt = 0.18;
        // (One blow: what's come in the last moment, together.)
        self.recent = (if self.recent.1 > 0.0 { self.recent.0 } else { 0.0 } + damage, BLOW);
        if self.species == Species::Centipede {
            let Some(segment) = self.segments.get_mut(part).filter(|s| s.health > 0.0) else { return false };
            segment.health -= damage;
            segment.hurt = 0.18;
            return segment.health <= 0.0;
        }
        self.health -= damage;
        self.knocked |= self.health > 0.0 && self.recent.0 > KNOCKED * self.full;
        if self.health <= 0.0 {
            // (A bomber goes in its own blast.)
            self.die(if self.species == Species::Bomber { 0.12 } else { 0.6 });
            return true;
        }
        false
    }

    /// The blow just taken (its `damage`) landed at `at` going along `dir`,
    /// and threw it `kick` (m/s, added to how it's going): remembered for a
    /// ragdoll it makes or lands on, which takes the kick (or, if none, a
    /// push from the damage: [`crate::ragdoll::SHOT`]) at that point. Blows
    /// at once (a shotgun's pellets) push together.
    pub fn struck(&mut self, at: Vec3, dir: Vec3, damage: f32, kick: Vec3) {
        self.body.launch(kick);
        self.landed = Some(Landed::at(self.landed, at, Landed::push(dir, damage, kick), kick));
        self.flinch(at, dir.try_normalize().or(kick.try_normalize()), damage);
    }

    /// Caught by a blast at `at` reaching `radius` and throwing at `speed`
    /// at its middle, which threw it `launch`. It flinches from the side
    /// of it nearest the blast, as hard as the blow it's just taken.
    pub fn blasted(&mut self, at: Vec3, radius: f32, speed: f32, launch: Vec3) {
        self.body.launch(launch);
        self.landed = Some(Landed { push: crate::ragdoll::Push::Blast { at, radius, speed }, added: launch, age: 0.0 });
        let (a, b, r) = self.shape();
        let along = (b - a).dot(at - a) / (b - a).length_squared().max(1e-6);
        let near = a + (b - a) * along.clamp(0.0, 1.0);
        let side = near + (at - near).clamp_length_max(r);
        self.flinch(side, (side - at).try_normalize(), self.recent.0);
    }

    /// A hit for its model to flinch from: through `at` going `way` (none:
    /// in at it there from wherever `at` is, or from in front), `damage`
    /// hard. Not once it's dead.
    fn flinch(&mut self, at: Vec3, way: Option<Vec3>, damage: f32) {
        if self.dead || self.flinches.len() >= FLINCHES {
            return;
        }
        let ahead = self.body.frame.turned(self.body.yaw) * Vec3::NEG_Z;
        let dir = way.or((self.body.pos - at).try_normalize()).unwrap_or(-ahead);
        self.flinches.push(Flinch { at, dir, share: damage / self.full.max(1.0) });
    }

    /// Dead, its model going in `dying` seconds: torn apart or not as the
    /// death rule says ([`Brain::tears`]). Every way of dying comes here.
    fn die(&mut self, dying: f32) {
        (self.dead, self.dying, self.gibbed) = (true, dying, self.tears());
    }

    /// Wildlife taking fright at something at `from` (a car's horn, as
    /// well as what comes too near): a turtle pulls in, the rest run (or
    /// fly) from it.
    pub(crate) fn startle(&mut self, from: Vec3) {
        // What it drew last tells how long for.
        let long = (self.rest * 7.3).rem_euclid(1.0);
        match (self.species, self.act) {
            (Species::Turtle, Act::Shell(left)) => self.act = Act::Shell(left.max(IN_SHELL.0)),
            (Species::Turtle, _) => self.act = Act::Shell(IN_SHELL.0 + (IN_SHELL.1 - IN_SHELL.0) * long),
            (Species::Sheep | Species::Pigeon, Act::Flight(_)) => {}
            (Species::Sheep | Species::Pigeon, _) => self.act = Act::Flee(from, FLEE.0 + (FLEE.1 - FLEE.0) * long),
            _ => {}
        }
    }

    /// Afraid just now (wildlife: its fellows nearby take fright too).
    pub fn afraid(&self) -> bool {
        matches!(self.act, Act::Flee(..) | Act::Shell(_))
    }

    /// A turtle pulled into its shell.
    pub fn in_shell(&self) -> bool {
        self.species == Species::Turtle && matches!(self.act, Act::Shell(_))
    }

    /// A turtle lying limp in its shell (it's a ragdoll while it's in
    /// there: [`crate::models`] lays it down once it's pulled in, and it
    /// isn't up again until it's out): its time in there running out as it
    /// does standing, but not with anyone still near it.
    pub fn lie_in_shell(&mut self, s: &Senses, dt: f32) {
        let (Species::Turtle, Act::Shell(left)) = (self.species, self.act) else { return };
        let left = left.min(IN_SHELL.1) - dt;
        let pos = self.body.pos;
        let near = || s.targets.iter().any(|t| Some(t.who) != s.me && t.side != Side::Neutral && t.pos.distance(pos) < FRIGHT[0]);
        self.act = if left > 0.0 {
            Act::Shell(left)
        } else if near() {
            Act::Shell(1.0)
        } else {
            Act::Usual
        };
    }

    /// Where it sees from: a walker's or a ghost's eyes, a fly's middle, a
    /// centipede's head; the others' as high as they stand.
    pub fn eye(&self) -> Vec3 {
        match self.species {
            Species::Walker | Species::Ghost | Species::Statue => self.body.eye(),
            Species::Fly => self.body.pos,
            Species::Centipede => self.head_point() + self.up * 0.15,
            Species::Stalker => self.middle() + self.up * self.build.plan.eye(),
            Species::Brute => self.body.eye() + self.body.up() * 0.5,
            _ => self.body.pos + self.body.up() * (self.species.size() - (HALF + RADIUS) - 0.15),
        }
    }

    /// Its body as shots and blasts meet it ([`Species::shape_along`]): a
    /// stalker built as a spider's is low, between its legs.
    fn shape(&self) -> (Vec3, Vec3, f32) {
        let up = self.stood();
        match (self.species, self.build.plan) {
            (Species::Stalker, Plan::Arachnid) => (self.middle() - up * 0.1, self.middle() + up * 0.1, 0.45),
            // (From between its legs along its body to its neck.)
            (Species::Stalker, Plan::Halfway) => (self.middle(), self.middle() + self.turned() * (Plan::NECK - Vec3::Y * 0.18), 0.3),
            _ => self.species.shape_along(self.body.pos, up, self.body.mode == MoveMode::Fly),
        }
    }

    /// Its body's middle as it's drawn: a stalker's may ride low
    /// ([`Build::drop`]).
    pub fn middle(&self) -> Vec3 {
        self.body.pos - self.stood() * self.build.drop()
    }

    /// Where its head is from its middle, and how big ([`Species::head`];
    /// a stalker's as it's built: [`Plan::head`]).
    fn head(&self) -> Option<(Vec3, f32)> {
        match self.species {
            Species::Stalker => Some(self.build.plan.head()),
            species => species.head(),
        }
    }

    /// Which way its body stands: out of whatever a centipede or a stalker
    /// is on (a wall, a ceiling), else up as its body's frame has it.
    pub fn stood(&self) -> Vec3 {
        if self.species.crawls() { self.up } else { self.body.up() }
    }

    /// How a stalker's legs are turned in the world: standing out of what
    /// it's on, headed the way it goes along that.
    pub fn stance(&self) -> Quat {
        let up = self.up.normalize_or(Vec3::Y);
        let back = -(self.ahead - up * self.ahead.dot(up)).try_normalize().unwrap_or_else(|| up.any_orthonormal_vector());
        Quat::from_mat3(&Mat3::from_cols(up.cross(back), up, back))
    }

    /// How far a stalker's body is turned on its legs (rad, to its left)
    /// to face `at`: round the way out of what it's on.
    pub fn twist(&self, at: Vec3) -> f32 {
        let to = self.stance().inverse() * (at - self.body.pos);
        if Vec2::new(to.x, to.z).length() < 0.2 { 0.0 } else { (-to.x).atan2(-to.z) }
    }

    /// How its body's turned in the world, facing as it faces: a stalker's
    /// on its legs to face what it's aiming at or after, if anything
    /// ([`Brain::twist`]); the others' as they stand, about their up.
    pub fn turned(&self) -> Quat {
        match self.species {
            Species::Stalker => self.stance() * Quat::from_rotation_y(self.aim.or(self.focus).map_or(0.0, |at| self.twist(at))),
            _ => self.body.frame.turned(self.body.yaw),
        }
    }

    /// A centipede's head, down on what it's crawling on, under where its
    /// body would be if it stood up (a stalker's feet, likewise).
    fn head_point(&self) -> Vec3 {
        self.body.pos - self.up * (HALF + RADIUS - SEGMENT)
    }

    /// A centipede's head crawling towards `goal` (None: staying put) at
    /// `speed`: over whatever it's on and up onto whatever it meets (a wall
    /// from the floor, a ceiling from a wall), round edges and down the
    /// other side; it lets go only when there's nothing to hold on to.
    pub fn crawl(&mut self, world: &mut CollisionWorld, goal: Option<Vec3>, speed: f32, dt: f32) {
        self.crawl_as(world, goal, speed, dt, true);
    }

    /// As [`Brain::crawl`]; `climbs`: with what it's after on the other side
    /// of a wall it's on, it goes up (and over) by itself (not, driven: it
    /// goes where it's steered).
    fn crawl_as(&mut self, world: &mut CollisionWorld, goal: Option<Vec3>, speed: f32, dt: f32, climbs: bool) {
        // A hit's normal, the side facing back along `dir`.
        let facing = |n: Vec3, dir: Vec3| if n.dot(dir) > 0.0 { -n } else { n };
        let h = self.head_point();
        // (Which way up is where it is: what's a floor to it and what's a
        // wall, which way it falls.)
        let fu = world.pull.up(h);
        let (mut u, mut f, mut at) = (self.up, self.ahead, h);
        if self.falling {
            if world.pull.level() {
                self.body.vel.y = (self.body.vel.y - player::gee() * dt).max(-60.0);
            } else {
                let v = self.body.vel + world.pull.accel(h) * dt;
                self.body.vel = v + fu * (v.dot(fu).max(-60.0) - v.dot(fu));
            }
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
            // (Not with it higher up than itself: that's on top of the wall,
            // or will be met going towards it; taken for the other side on
            // either face of a thin wall, it went over and over the top.)
            let climb = (fu - u * u.dot(fu)).try_normalize().filter(|_| climbs && u.dot(fu) < 0.7 && d.dot(u) < -0.3 && d.dot(fu) < 0.0);
            let want = climb.or(along.try_normalize()).unwrap_or(f);
            // (Right behind it: it turns about to one side. Eased straight
            // from one to the other its heading would stay as it is, and
            // it'd go on away, up whatever wall's there and over.)
            // (Not for what's nearly where it is: which way that lies along
            // what it's on means little. To the side it's more to, if either.)
            let behind = f.dot(want) < -0.95 && along.length() > 1.0;
            let aside = u.cross(f).try_normalize().map(|s| if s.dot(want) < 0.0 { -s } else { s });
            let toward = aside.filter(|_| behind).unwrap_or(want);
            f = (f + (toward - f) * (1.0 - (-8.0 * dt).exp())).normalize_or(want);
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
            // (But up whatever what it's after is right above, on a wall
            // met slantwise or by its end, or on a post: that's the way to
            // it, and round it there's only round again.)
            let above = d.dot(fu) > 1.0 && along.length() < ABOVE;
            if blocked.is_some() && u.dot(fu) > 0.7 && !above && !(wide(world, 1.0) && wide(world, -1.0)) {
                // (That way round, if there's room.)
                let s = if d.dot(side) >= 0.0 { 1.0 } else { -1.0 };
                let round = [side * s, -side * s].into_iter().find(|w| world.clear(h, h + *w * (step + SEGMENT)));
                if let Some(way) = round {
                    f = way;
                    ahead = f * (step + SEGMENT);
                    blocked = None;
                }
            }
            let next = h + f * step;
            let mut rounded = false;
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
                // Off the edge: round it, onto whatever face is there.
                match round_edge(world, h, u, f, step) {
                    Some((p, n, way)) => (at, f, u, rounded) = (p, way, n, true),
                    None => {
                        (at, self.falling) = (next, true);
                        self.body.vel = f * speed;
                    }
                }
            }
            // Never through a surface: if that would be, it stays where it
            // was (and tries again). (Round an edge, it went round outside.)
            // Nor a stalker in under what its body won't fit beneath.
            let tall = self.species == Species::Stalker && !self.falling && !world.clear(at, at + u * (HALF + RADIUS + 0.3 - SEGMENT));
            if !self.falling && ((!rounded && !world.clear(h, at)) || tall) {
                (at, u, f) = (h, self.up, self.ahead);
            }
        } else if self.species == Species::Stalker && world.ray(h + u * 0.1, h - u * (SEGMENT + 0.5)).is_none() {
            // Standing on nothing (put down by a wall, or what it stood on
            // gone): it takes hold of whatever's nearest within its legs'
            // reach, else falls.
            let reach = HALF + RADIUS + 0.6;
            let held = [fu, Vec3::X, Vec3::Y, Vec3::Z]
                .into_iter()
                .flat_map(|d| [-d, d])
                .filter_map(|d| world.ray(self.body.pos, self.body.pos + d * reach).map(|hit| (hit.t, self.body.pos + d * (reach * hit.t), if hit.normal.dot(d) > 0.0 { -hit.normal } else { hit.normal })))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            match held {
                Some((_, p, n)) => (at, u) = (p + n * SEGMENT, n),
                None => self.falling = true,
            }
        }
        // Keep heading along the surface.
        self.ahead = (f - u * f.dot(u)).try_normalize().unwrap_or(f);
        self.up = u;
        if !self.falling {
            self.body.vel = (at - h) / dt.max(1e-4);
        }
        let (was, to) = (self.body.pos, at + u * (HALF + RADIUS - SEGMENT));
        // (Its middle through a warp on the way: through, as a body goes,
        // all at once; the rest of it follows the trail. Its body's frame is
        // the way up where it is, in a level world as ever.)
        let mut head = at;
        match world.warps.pass(was, to) {
            Some(pass) => {
                send_through(&mut self.body, &pass, to, false);
                // (Out where the floor's higher against the end than where
                // it went in: onto it, not left under it, where there's
                // nothing for it to find to crawl on, nor to land on.)
                let (up, down) = (pass.dir(u), HALF + RADIUS);
                if let Some(hit) = world.ray(self.body.pos, self.body.pos - up * down).filter(|_| !self.falling) {
                    self.body.pos += up * (down * (1.0 - hit.t));
                }
                head = self.body.pos;
            }
            None => self.body.pos = to,
        }
        self.body.grounded = !self.falling;
        // (Its body's frame upright where its head is, whatever it crawls
        // on, as a body's is where it stands: its heading's in that.)
        if !world.pull.level() {
            self.body.frame.snap(world.pull.up(head));
        }
        let frame = self.body.frame;
        if across(frame, self.ahead).0 > 0.2 {
            self.body.yaw = yaw_in(frame, self.ahead);
        }
    }

    /// A driven centipede: which way the keys take it along what it's on.
    /// Forward is where the camera looks, along the surface; squarely at a
    /// wall it's on, up it (looking well down, down it); right is to the
    /// camera's right. Near where forward would turn about, it keeps the
    /// way it had; and gone over an edge onto another face with a key held,
    /// it keeps going the way it was until the camera or the keys change or
    /// a moment's passed.
    fn steer(&mut self, c: &Pilot, dt: f32) -> Vec3 {
        // (The camera's yaw and pitch are in its body's frame, up its up.)
        let (u, frame) = (self.up, self.body.frame);
        let fu = frame.up();
        let look = frame.look(c.yaw, c.pitch) * Vec3::NEG_Z;
        let keys = c.input.dir;
        let raw = look - u * look.dot(u) + (fu - u * u.dot(fu)) * (STEER_UP * (-look.dot(u)).max(0.0));
        let st = &mut self.steering;
        let flat = |v: Vec3| (v - u * v.dot(u)).try_normalize();
        // (Near the turn, the way it had.)
        let fwd = match raw.try_normalize().filter(|_| raw.length() > STEER_FLIP) {
            Some(f) => f,
            None => flat(st.fwd).or(flat(self.ahead)).unwrap_or(self.ahead),
        };
        let camera_right = frame.turned(c.yaw) * Vec3::X;
        let right = fwd.cross(u);
        let right = if right.dot(camera_right) < 0.0 { -right } else { right };
        let mut way = fwd * keys.y + right * keys.x;
        // Onto another face, going: on as it was going, for now.
        let turned = (c.yaw - st.look.x).abs() + (c.pitch - st.look.y).abs() > STEER_TURN;
        if keys != Vec2::ZERO && st.up.dot(u) < 0.9 && st.up != Vec3::ZERO {
            st.carry = Some(0.0);
            st.look = Vec2::new(c.yaw, c.pitch);
            st.keys = keys;
        }
        if let Some(t) = &mut st.carry {
            *t += dt;
            if *t > STEER_CARRY || turned || keys != st.keys {
                st.carry = None;
            } else {
                way = flat(self.ahead).unwrap_or(way);
            }
        }
        if st.carry.is_none() {
            st.look = Vec2::new(c.yaw, c.pitch);
            st.keys = keys;
        }
        (st.fwd, st.up) = (fwd, u);
        way
    }

    /// A driven centipede leaps off what it's on: off a floor, on the way
    /// it's heading at its speed and up as a jump would; off a wall or a
    /// ceiling, away from it and on where the camera looks (to get across
    /// to another wall). It lands on whatever it hits ([`Brain::crawl`]).
    fn leap_off(&mut self, c: &Pilot, speed: f32) {
        let (look, fu) = (self.body.frame.look(c.yaw, c.pitch) * Vec3::NEG_Z, self.body.up());
        self.body.vel = if self.up.dot(fu) > 0.7 {
            self.ahead * speed + fu * (2.0 * gee() * JUMP).sqrt()
        } else {
            self.up * 4.0 + look * speed
        };
        (self.falling, self.hop) = (true, PILOT_HOP);
        self.steering = Steering::default();
    }

    /// A centipede on a wall or a ceiling, with `q` below it: how to jump
    /// off at it (its speed, pushing off what it's on and falling onto it),
    /// if it's right underneath, or well below and near enough (off a wall),
    /// and nothing's in the way; and not again too soon.
    fn dismount(&self, world: &mut CollisionWorld, q: &Target) -> Option<Vec3> {
        // ("Below" and "a floor" by the way up where it is.)
        let f = self.body.frame;
        let fu = f.up();
        if self.falling || self.hop > 0.0 || self.up.dot(fu) > 0.7 {
            return None;
        }
        let h = self.head_point();
        // (At its feet.)
        let to = q.pos - world.pull.up(q.pos) * 0.6;
        let d = to - h;
        let (flat, rise) = across(f, d);
        let drop = -rise;
        let under = drop > 1.2 && flat < HOP_UNDER.0 + HOP_UNDER.1 * drop;
        let below = drop > 2.0 && flat < HOP_REACH && self.up.dot(fu) > -0.3;
        let from = h + self.up * 0.3;
        if !(under || below) || !clear_to(world, from, to, self.via(world), false) {
            return None;
        }
        let time = (0.25 + flat / 9.0).clamp(0.3, 0.9);
        Some((lob_in(world, from, to, gee(), time) + self.up * 1.0).clamp_length_max(HOP_SPEED))
    }

    /// How many times as fast as the rest of its kind it goes: a centipede
    /// down to its head alone scuttles half as fast again.
    pub fn quickness(&self) -> f32 {
        if self.species == Species::Centipede && self.segments.len() == 1 { 1.5 } else { 1.0 }
    }

    /// How others see it.
    pub fn target(&self, who: Who) -> Target {
        let pos = match self.species {
            Species::Centipede => self.segments.first().map_or(self.head_point(), |s| s.pos),
            _ => self.body.pos,
        };
        let (side, head, vel, cell) = (self.side, self.eye(), self.body.vel, self.cell);
        Target { who, side, pos, head, vel, cell, species: Some(self.species), afraid: self.afraid(), ready: self.ready() }
    }

    /// A bomber that may be picked up and thrown: living, not lit, not
    /// carried or flying, nor held or lying limp.
    pub fn ready(&self) -> bool {
        let lit = matches!(self.act, Act::Fuse(_));
        self.species == Species::Bomber && self.alive() && !lit && self.carried.is_none() && !self.lobbed && !self.held && !self.limp
    }

    /// The bomber a walker has in its hands, if it has one.
    pub fn holding_bomb(&self) -> Option<Who> {
        self.bombing.filter(|(_, stage, _)| *stage != Bombing::Fetch).map(|(who, ..)| who)
    }

    /// A walker stops throwing a bomber (driven by the player, or knocked
    /// limp): the bomber, if it's in its hands, is dropped (it's let go of
    /// once it's no longer held: see `think`).
    pub fn stop_bombing(&mut self) -> Option<Who> {
        self.bombing.take().filter(|(_, stage, _)| *stage != Bombing::Fetch).map(|(who, ..)| who)
    }

    /// Where a walker holds a bomber's middle: lifted from in front of it
    /// to over its head, then thrown forward.
    pub fn hands_up(&self) -> Vec3 {
        let (lift, throw) = self.bombing_pose();
        let lift = lift * lift * (3.0 - 2.0 * lift);
        let (ahead, up) = (self.body.frame.turned(self.body.yaw) * Vec3::NEG_Z, self.body.up());
        let low = self.body.pos + ahead * 0.55 - up * 0.2;
        let high = self.body.pos + up * BOMB_HELD + ahead * 0.05;
        low.lerp(high, lift) + ahead * (0.45 * throw) - up * (0.25 * throw)
    }

    /// A walker throwing a bomber, for its model: how far its arms are up
    /// (0 to 1), and how far through the throw it is (0 to 1).
    pub fn bombing_pose(&self) -> (f32, f32) {
        match self.bombing {
            Some((_, Bombing::Lift, t)) => ((t / BOMB_LIFT).min(1.0), 0.0),
            Some((_, Bombing::Throw, t)) => (1.0, (t / BOMB_TURN.0).min(1.0)),
            _ => (0.0, 0.0),
        }
    }

    /// A walker with empty hands, after something it sees out of its reach,
    /// with a bomber of its side near it that's ready: on a chance, it goes
    /// to it, lifts it over its head, turns and throws it to land on what
    /// it's after. True while it's at it (it does nothing else). It drops it
    /// if it loses what it's after.
    fn bombs(&mut self, s: &mut Senses, cfg: &EnemySettings, rng: &mut Rng, quarry: Option<Target>, dt: f32, out: &mut Outcome) -> bool {
        self.bomb_wait -= dt;
        let pos = self.body.pos;
        let quarry = quarry.filter(|_| self.sees && self.weapon == Weapon::Empty);
        if let Some((who, stage, t)) = self.bombing {
            let bomber = s.find(who);
            let (Some(q), Some(bomber)) = (quarry, bomber) else {
                // (Lost what it was after, or the bomber's gone.)
                if stage != Bombing::Fetch {
                    out.bomb = Some((who, Toss::Drop));
                }
                self.bombing = None;
                return false;
            };
            let face = |b: &mut Brain| {
                let d = q.pos - b.body.pos;
                b.body.yaw = yaw_in(b.body.frame, d);
            };
            let t = t + dt;
            let f = self.body.frame;
            match stage {
                Bombing::Fetch => {
                    if !bomber.ready {
                        self.bombing = None;
                        return false;
                    }
                    if across(f, bomber.pos - pos).0 < 1.2 {
                        self.bombing = Some((who, Bombing::Lift, 0.0));
                        out.bomb = Some((who, Toss::Lift));
                        self.go(s.world, None, 0.0, dt);
                    } else {
                        self.bombing = Some((who, Bombing::Fetch, t));
                        self.go(s.world, Some(bomber.pos), cfg.speed(Species::Walker), dt);
                    }
                }
                Bombing::Lift => {
                    self.bombing = Some((who, if t >= BOMB_LIFT { Bombing::Throw } else { Bombing::Lift }, if t >= BOMB_LIFT { 0.0 } else { t }));
                    self.go(s.world, None, 0.0, dt);
                }
                Bombing::Throw => {
                    face(self);
                    self.go(s.world, None, 0.0, dt);
                    if t >= BOMB_TURN.1 {
                        // Lobbed to come down on it.
                        let from = self.hands_up();
                        let flat = apart(s.world, from, q.pos).0;
                        let time = (flat * BOMB_FLIGHT.0).clamp(BOMB_FLIGHT.1, BOMB_FLIGHT.2);
                        out.bomb = Some((who, Toss::Throw(lob_in(s.world, from, q.pos, player::gee(), time))));
                        out.swung = true;
                        self.bombing = None;
                        self.bomb_wait = BOMB_CHANCE.2;
                    } else {
                        self.bombing = Some((who, Bombing::Throw, t));
                    }
                }
            }
            return true;
        }
        // Thinking of it: one of its side's bombers near, what it's after
        // out of its reach.
        let Some(q) = quarry.filter(|q| apart(s.world, pos, q.pos).0 > BOMB_THROW.0) else { return false };
        if self.bomb_wait > 0.0 {
            return false;
        }
        let side = self.side;
        let mine = s.targets.iter().filter(|t| t.ready && t.side == side && t.pos.distance(pos) < BOMB_THROW.1);
        let Some(bomber) = mine.min_by(|a, b| a.pos.distance(pos).total_cmp(&b.pos.distance(pos))).copied() else { return false };
        self.bomb_wait = BOMB_CHANCE.1;
        let _ = q;
        if rand(rng, 0.0, BOMB_CHANCE.0) >= 1.0 {
            return false;
        }
        self.bombing = Some((bomber.who, Bombing::Fetch, 0.0));
        self.bombs(s, cfg, rng, quarry, 0.0, out)
    }

    /// What of it can be hit.
    pub fn hitboxes(&self, who: Who, out: &mut Vec<Hitbox>) {
        let side = self.side;
        if self.species == Species::Centipede {
            let living = self.segments.iter().enumerate().filter(|(_, s)| s.health > 0.0);
            out.extend(living.map(|(k, s)| Hitbox { who, part: k, side, a: s.pos, b: s.pos, r: SEGMENT * 1.2 }));
            return;
        }
        let (mut a, mut b, r) = self.shape();
        // (Lying limp, its body's kept where its ragdoll's root is, the
        // middle of what's seen, not as high over the ground as a body
        // standing: about that, or a small one's would be under the floor.)
        if self.limp {
            let off = self.body.pos - (a + b) * 0.5;
            (a, b) = (a + off, b + off);
        }
        out.push(Hitbox { who, part: 0, side, a, b, r });
    }

    /// A shot from `from` along `dir` that hit it (segment `part`, of a
    /// centipede) went through its head ([`Species::head`]; a turtle's
    /// isn't out in its shell).
    pub fn headshot(&self, part: usize, from: Vec3, dir: Vec3) -> bool {
        if self.species == Species::Centipede {
            return part == 0;
        }
        let Some((at, r)) = self.head().filter(|_| !matches!(self.act, Act::Shell(_))) else { return false };
        let head = self.middle() + self.turned() * at;
        let to = head - from;
        let along = to.dot(dir);
        along > 0.0 && (to - dir * along).length_squared() <= r * r
    }

    /// Where its head is, as a shot through it counts (its middle and how
    /// big round it is; none for those without, a turtle's in its shell).
    pub fn head_sphere(&self) -> Option<(Vec3, f32)> {
        let (at, r) = self.head().filter(|_| !matches!(self.act, Act::Shell(_)) && self.species != Species::Centipede)?;
        Some((self.middle() + self.turned() * at, r))
    }

    /// Whether it sees what it's after through a warp (at the last look).
    pub fn sees_through_warp(&self) -> bool {
        self.seen_through.is_some()
    }

    /// Whether its way goes through a warp yet.
    pub fn routed_through_warp(&self) -> bool {
        self.route.crossing(self.next.saturating_sub(1)).is_some()
    }

    /// The points it's on its way through (its route), in pieces, each in
    /// the space it's in: parted where it goes through a warp.
    pub fn route_pieces(&self) -> Vec<&[Vec3]> {
        self.route.pieces()
    }

    /// How much more a hit does for being a headshot (`times` as much), as
    /// [`Brain::headshot`] has it.
    pub fn head_hit(&self, part: usize, from: Vec3, dir: Vec3, times: f32) -> f32 {
        if self.headshot(part, from, dir) { times } else { 1.0 }
    }

    /// How far through winding up a blow it is (0 to 1; none: 0).
    pub fn winding(&self) -> f32 {
        self.blow.map_or(0.0, |left| (1.0 - left / self.blow_of().0).clamp(0.0, 1.0))
    }

    /// Enemies' blows hurt as hard as the settings say; allies' as they are.
    pub fn strength(&self, cfg: &EnemySettings) -> f32 {
        if self.side.against_player() { cfg.strength } else { 1.0 }
    }

    /// Sees `eye` (someone's head) from its own, ahead and to the sides;
    /// walls block, glass doesn't.
    #[cfg(test)]
    pub fn can_see(&self, world: &mut CollisionWorld, eye: Vec3, range: f32) -> bool {
        self.sight_of(world, eye, range).is_some()
    }

    /// [`Brain::can_see`], and where it sees it: straight, or through a
    /// warp (one deep), in range and in view where it seems to be, by the
    /// way along the line through the warp; not straight with an open end
    /// in the way (what's seen there is what's through it).
    pub fn sight_of(&self, world: &mut CollisionWorld, eye: Vec3, range: f32) -> Option<Seen> {
        let own = self.eye();
        // (Where the head looks: stood sideways on a skateboard, it's
        // turned round on the neck to look ahead along it.)
        let look = self.body.seat.map_or(0.0, |s| s.look);
        let (frame, ahead) = (self.body.frame, self.body.frame.turned(self.body.yaw + look) * Vec3::NEG_Z);
        // A 150° view, but anyone right next to them gets noticed. (Riding
        // along in a vehicle, with nothing to do but look about: all round.)
        let about = self.vehicle.is_some() && self.passenger;
        let in_view = |at: Vec3| {
            let to = at - own;
            let dist = to.length();
            dist <= range && (dist <= 2.5 || about || ahead.dot(frame.flat(to).normalize_or_zero()) >= 0.26)
        };
        sighted(world, own, eye, in_view)
    }

    /// Where it sees what it's after through ([`Brain::seen_through`]): that
    /// end's place among the warps' ends, while it's open.
    fn via(&self, world: &CollisionWorld) -> Option<u32> {
        let warps = &world.warps;
        self.seen_through.and_then(|id| warps.find(id)).filter(|i| warps.open(*i))
    }

    /// What it's after is seen through a warp that turns which way is down
    /// (one end on a floor, the other on a wall, say): what's thrown at it
    /// in an arc would fall another way once through.
    fn seen_turned(&self, world: &CollisionWorld) -> bool {
        self.via(world).is_some_and(|i| {
            let (warps, g) = (&world.warps, world.warps.gates()[i as usize]);
            warps.map(i).dir(world.pull.up(g.pos)).dot(world.pull.up(warps.gates()[g.twin as usize].pos)) < 0.98
        })
    }

    /// `t` as it sees it: where it is, or, if it was last seen through a
    /// warp, its image there (where it seems to be through the end as it is
    /// now: go there, aim there and hit there, and it's got to).
    fn as_seen(&mut self, world: &CollisionWorld, t: Target) -> Target {
        if self.seen_through.is_none() {
            return t;
        }
        match self.via(world) {
            Some(i) => t.through(world.warps.map(world.warps.gates()[i as usize].twin)),
            None => {
                self.seen_through = None;
                t
            }
        }
    }

    /// In plain view, with nothing between, not even glass: what it's after
    /// can be gone straight at.
    fn in_the_open(&self) -> bool {
        self.sees && !self.glass
    }

    /// The one on the other side it notices (walkers and centipedes by
    /// sight, flies by being near): the nearest, though it keeps after the
    /// one it's hunting unless another is a good deal nearer; and how it
    /// saw it, if it did (one seen through a warp is as near as the way
    /// through it).
    fn notice(&self, s: &mut Senses, cfg: &EnemySettings) -> Option<(Target, Option<Seen>)> {
        let pos = self.body.pos;
        let mut best: Option<(f32, Target, Option<Seen>)> = None;
        for t in s.targets.iter().filter(|t| self.side.hostile(t.side) && Some(t.who) != s.me) {
            let mut d = pos.distance(t.pos);
            let seen = match self.species {
                Species::Fly => None,
                // Spitters hear as well as see.
                Species::Spitter if d < cfg.hearing => None,
                _ => self.sight_of(s.world, t.head, if self.posted { cfg.sight.max(POSTED) } else { cfg.sight }),
            };
            let noticed = match self.species {
                Species::Fly => d < cfg.hearing,
                Species::Spitter => d < cfg.hearing || seen.is_some(),
                _ => seen.is_some(),
            };
            if let Some(seen) = seen.filter(|s| s.via.is_some()) {
                d = pos.distance(seen.map.inverse().point(t.pos));
            }
            if self.quarry == Some(t.who) {
                d *= 0.7;
            }
            if noticed && best.is_none_or(|(b, ..)| d < b) {
                best = Some((d, *t, seen));
            }
        }
        best.map(|(_, t, seen)| (t, seen))
    }

    pub fn think(&mut self, s: &mut Senses, cfg: &EnemySettings, rng: &mut Rng, dt: f32) -> Outcome {
        let mut out = Outcome::default();
        if self.dead {
            self.blow = None;
            self.dying -= dt;
            // A bomber killed goes off all the same.
            if self.species == Species::Bomber && !self.burst {
                self.burst = true;
                out.attack = Some(Attack::Burst);
            }
            return out;
        }
        self.aside = self.make_way(s);
        // (Moved through a warp since it last thought, by a joint pulling
        // it, say: what it keeps goes with it.)
        self.moved(&s.world.warps);
        for t in [&mut self.cooldown, &mut self.hurt, &mut self.look, &mut self.replan, &mut self.rest, &mut self.check, &mut self.noise, &mut self.hop, &mut self.leap, &mut self.detour, &mut self.ride_wait, &mut self.around.look, &mut self.around.rest] {
            *t -= dt;
        }
        (self.recent.1, self.violence) = (self.recent.1 - dt, self.violence - dt);
        for segment in &mut self.segments {
            segment.hurt -= dt;
        }
        self.since_attack += dt;
        self.since_recall += dt;
        if self.weapon == Weapon::Energy {
            self.reserve.gather(dt, BALL_EVERY, BALLS);
        }
        let pos = self.body.pos;
        self.cell = s.level.locate(pos, self.cell, s.world).or(self.cell);
        s.open_sky = s.sky && !self.cell.is_some_and(|c| s.level.covered(c));
        if !self.species.fights() {
            self.live_wild(s, cfg, rng, dt, &mut out);
            self.fallen(s);
            return out;
        }

        // Look about now and then (not with somewhere to be whoever's about).
        let urgent = self.order.is_some_and(|o| o.urgent);
        if self.look <= 0.0 && !urgent {
            self.look = rand(rng, 0.15, 0.25);
            let noticed = self.notice(s, cfg);
            self.aware = noticed.is_some();
            (self.sees, self.glass, self.seen_through) = (false, false, None);
            if let Some((t, seen)) = noticed {
                // (Seen through a window, it's in view, but not to be gone
                // straight at. Seen through a warp, it's gone at and aimed at
                // where it seems to be, through it.)
                let (from, to) = if self.species == Species::Fly { (pos, t.pos) } else { (self.eye(), t.head) };
                let seen = match self.species {
                    Species::Fly | Species::Spitter => sighted(s.world, from, to, |_| true),
                    _ => seen,
                };
                self.sees = match self.species {
                    Species::Fly | Species::Spitter => seen.is_some(),
                    _ => true,
                };
                let via = seen.and_then(|seen| seen.via);
                self.seen_through = via.map(|i| s.world.warps.gates()[i as usize].id);
                self.glass = self.sees
                    && !match (via, seen) {
                        (Some(_), Some(seen)) => clear_to(s.world, from, seen.at, via, false),
                        _ => s.world.clear(from, to),
                    };
                out.spotted = !self.hunting();
                out.noticed = Some(t.who);
                self.hunt(t.who);
            }
        }
        if let Mind::Hunt(unseen) = &mut self.mind {
            *unseen = if self.aware { 0.0 } else { *unseen + dt };
            if *unseen > self.species.patience() {
                self.calm();
            }
        }
        // What it was after may be gone (killed), or on its own side (hurt
        // by friendly fire: it doesn't turn on them).
        let quarry = self.quarry.filter(|_| self.hunting() && !urgent).and_then(|who| s.find(who)).filter(|q| self.side.hostile(q.side));
        if self.hunting() && quarry.is_none() {
            self.calm();
            self.look = 0.0;
        }
        // (Seen through a warp: where it seems to be, through it.)
        let quarry = quarry.map(|q| self.as_seen(s.world, q));
        if quarry.is_none() || self.shoots() || !matches!(self.act, Act::Usual | Act::Stone) {
            self.blow = None;
        }
        self.focus = quarry.map(|q| q.head);
        self.jabs(s, cfg, false, dt, &mut out);
        // In a vehicle: driving it, or riding along (it carries the body).
        if self.vehicle.is_some() {
            match self.passenger {
                true => self.think_riding(s, cfg),
                false => self.think_driving(s, cfg, quarry),
            }
            self.fight_from_seat(s, cfg, rng, quarry, dt, &mut out);
            return out;
        }
        if self.species == Species::Walker && self.bombs(s, cfg, rng, quarry, dt, &mut out) {
            self.fallen(s);
            return out;
        }
        match self.species {
            Species::Brute => self.think_brute(s, cfg, rng, quarry, dt, &mut out),
            Species::Bomber => self.think_bomber(s, cfg, rng, quarry, dt, &mut out),
            Species::Spitter => self.think_spitter(s, cfg, rng, quarry, dt, &mut out),
            Species::Hopper => self.think_hopper(s, cfg, rng, quarry, dt, &mut out),
            Species::Statue => self.think_statue(s, cfg, quarry, dt, &mut out),
            _ => self.think_plain(s, cfg, rng, quarry, dt, &mut out),
        }
        self.moved(&s.world.warps);
        self.fallen(s);
        out
    }

    /// Driven by the player ([`crate::possess`]) rather than thinking for
    /// itself: going where the keys say and turning to go that way, as the
    /// player's own body does in third person ([`Brain::drive`]); on a
    /// click, attacking as its kind does, at the crosshair: shooting or
    /// throwing what it carries there, spitting there, lighting its fuse (a
    /// bomber), or winding up a blow (a bite) that falls on whoever's in
    /// front of it when it does ([`Brain::pilot_attack`]), turning to where
    /// the camera looks meanwhile. A right click does its kind's special
    /// move ([`Brain::special`]), which it carries through as it would of
    /// itself.
    pub fn pilot(&mut self, s: &mut Senses, cfg: &EnemySettings, rng: &mut Rng, c: &Pilot, dt: f32) -> Outcome {
        if self.dead || matches!(self.act, Act::Fuse(_)) {
            return self.think(s, cfg, rng, dt);
        }
        let mut out = Outcome::default();
        self.moved(&s.world.warps);
        // (Driven, it does nothing of its own: a bomber it was lifting is
        // dropped.)
        if let Some(bomber) = self.stop_bombing() {
            out.bomb = Some((bomber, Toss::Drop));
        }
        for t in [&mut self.cooldown, &mut self.hurt, &mut self.look, &mut self.replan, &mut self.rest, &mut self.check, &mut self.noise, &mut self.hop, &mut self.leap, &mut self.detour, &mut self.around.look, &mut self.around.rest] {
            *t -= dt;
        }
        (self.recent.1, self.violence) = (self.recent.1 - dt, self.violence - dt);
        for segment in &mut self.segments {
            segment.hurt -= dt;
        }
        self.since_attack += dt;
        self.since_recall += dt;
        if self.weapon == Weapon::Energy {
            self.reserve.gather(dt, BALL_EVERY, BALLS);
        }
        self.cell = s.level.locate(self.body.pos, self.cell, s.world).or(self.cell);
        s.open_sky = s.sky && !self.cell.is_some_and(|c| s.level.covered(c));
        (self.mind, self.quarry, self.focus, self.seen_through) = (Mind::Wander, None, None, None);
        self.route.clear();
        // (Not on its way to a vehicle of its own accord.)
        self.mount = None;
        self.jabs(s, cfg, true, dt, &mut out);
        if c.special {
            self.special(c, &mut out);
            if matches!(self.act, Act::Fuse(_)) {
                self.fallen(s);
                return out;
            }
        }
        // (Doing something of its own, it isn't winding up a blow.)
        if self.act != Act::Usual {
            self.blow = None;
        }
        let speed = cfg.speed(self.species).max(1.0) * self.quickness() * if c.input.sprint { 1.6 } else { 1.0 };
        // Where the camera looks, level (across its body's ground: the
        // camera's yaw is in its frame); how fast it turns.
        let f = self.body.frame;
        let ahead = f.facing(c.yaw);
        let still = PlayerSettings::default();
        let turn = PI / still.turn_time;
        let pos = self.body.pos;
        // (Whoever's in the way of a charge or a leap: anyone but itself and
        // the body of whoever's driving it.)
        let in_the_way = |me: &Brain, s: &Senses, reach: f32| {
            let near = |t: &&Target| {
                let (flat, rise) = across(f, t.pos - pos);
                flat < reach && rise.abs() < 1.8
            };
            s.targets.iter().filter(|t| t.who != Who::Player && Some(t.who) != s.me && !me.struck.contains(&t.who)).find(near).copied()
        };
        match self.act {
            Act::WindUp(left) => {
                // Stamping, turning to where the camera looks; then off the
                // way it faces.
                self.turn_to(c.yaw, turn, dt);
                self.go(s.world, None, speed, dt);
                self.act = if left > dt {
                    Act::WindUp(left - dt)
                } else {
                    self.struck.clear();
                    out.sound = Some(Sound::Stomp);
                    Act::Charge(self.body.frame.turned(self.body.yaw) * Vec3::NEG_Z, CHARGE.1)
                };
            }
            Act::Charge(dir, left) => {
                // Turning a little to where the camera looks, no more. (On
                // across its ground as that turns under it, round a ball.)
                let dir = if f.level() { dir } else { f.flat(dir).normalize_or(dir) };
                let off = dir.angle_between(ahead);
                let dir = if off > 1e-3 { dir.lerp(ahead, (CHARGE.2 * dt / off).min(1.0)).normalize_or(dir) } else { dir };
                // (Through glass.)
                s.world.smash(&[pos, pos + f.up() * 0.6], dir * CHARGE.0, dt, RADIUS + 0.4, 0.0);
                // (Through a warp, on the way that turned it.)
                self.act = Act::Charge(dir, left);
                self.go(s.world, Some(pos + dir * 4.0), CHARGE.0, dt);
                let dir = if let Act::Charge(d, _) = self.act { d } else { dir };
                let moved = across(f, self.body.pos - pos).0;
                if let Some(t) = in_the_way(self, s, Species::Brute.reach()) {
                    self.struck.push(t.who);
                    let throw = (dir + f.up() * 0.45).normalize() * RAM.1;
                    out.attack = Some(Attack::Ram { who: t.who, damage: RAM.0 * self.strength(cfg), throw });
                }
                let walled = CHARGE.1 - left > 0.25 && moved < 0.35 * CHARGE.0 * dt;
                self.act = if walled {
                    out.sound = Some(Sound::Crash);
                    Act::Stunned(STUN)
                } else if left > dt {
                    Act::Charge(dir, left - dt)
                } else {
                    Act::Usual
                };
                if !matches!(self.act, Act::Charge(..)) {
                    self.cooldown = CHARGE_REST;
                    self.body.vel *= 0.3;
                }
            }
            Act::Stunned(left) => {
                self.go(s.world, None, speed, dt);
                self.act = if left > dt { Act::Stunned(left - dt) } else { Act::Usual };
            }
            Act::Crouch(left) => {
                self.step_body(s.world, &still, MoveInput::default(), dt);
                let goal = self.aim.unwrap_or(pos + ahead * LEAP);
                // Turning to where it'll leap.
                let to = goal - pos;
                if across(f, to).0 > 0.3 {
                    self.turn_to(yaw_in(f, to), turn, dt);
                }
                if left > dt {
                    self.act = Act::Crouch(left - dt);
                } else {
                    // Off: as far as a leap goes that way, no further than there.
                    let flat = apart(s.world, pos, goal).0;
                    let far = flat.min(LEAP * cfg.speed(Species::Hopper));
                    let land = along_ground(s.world, pos, goal, far);
                    self.body.vel = lob_in(s.world, pos, land, gee(), 0.45 + far / 14.0);
                    (self.body.grounded, self.body.coast) = (false, true);
                    self.struck.clear();
                    (self.act, self.aim) = (Act::Leap, None);
                    out.sound = Some(Sound::Leap);
                }
            }
            Act::Leap => {
                self.step_body(s.world, &still, MoveInput::default(), dt);
                if let Some(t) = in_the_way(self, s, Species::Hopper.reach()) {
                    self.struck.push(t.who);
                    let f = self.body.frame;
                    let along = f.flat(self.body.vel).normalize_or_zero();
                    out.attack = Some(Attack::Ram { who: t.who, damage: POUNCE * self.strength(cfg), throw: along * 5.0 + f.up() * 2.0 });
                }
                if self.leap_over() {
                    (self.act, self.body.vel) = (Act::Usual, Vec3::ZERO);
                }
            }
            Act::Shell(_) | Act::Stone => {
                // Stays put (falling, if there's nothing under it) until
                // asked out of it.
                self.step_body(s.world, &still, MoveInput::default(), dt);
            }
            Act::Flee(from, left) if self.species == Species::Sheep => {
                // Bolting: much faster, the way it's steered (or on the way
                // it faces).
                let settings = PlayerSettings { walk_speed: speed * 3.0, ..default() };
                self.drive(s.world, &settings, c, true, dt);
                self.act = if left > dt { Act::Flee(from, left - dt) } else { Act::Usual };
            }
            _ => {
                self.act = Act::Usual;
                // A click: it turns to where the camera looks, and keeps to
                // that for a moment.
                if c.attack {
                    self.body.aim_hold = player::AIM_HOLD;
                }
                if self.species.crawls() {
                    // Space: off what it's on, in a leap.
                    if c.input.jump && !self.falling && self.hop <= 0.0 {
                        self.leap_off(c, speed);
                        out.sound = Some(Sound::Leap);
                    }
                    let way = self.steer(c, dt);
                    let goal = (way.length() > 0.1).then(|| self.head_point() + way.normalize() * 2.0);
                    self.crawl_as(s.world, goal, speed, dt, false);
                    self.moved(&s.world.warps);
                    self.lay_segments();
                } else {
                    let settings = PlayerSettings { walk_speed: speed, fly_speed: speed, ..default() };
                    self.drive(s.world, &settings, c, false, dt);
                }
                // A blow wound up falls once it's ready, on whoever's in
                // reach in front of it just then.
                match self.blow {
                    Some(left) if left > dt => self.blow = Some(left - dt),
                    Some(_) => {
                        self.blow = None;
                        self.strike(s, cfg, true, &mut out);
                    }
                    None if c.attack && self.cooldown <= 0.0 => self.pilot_attack(s, cfg, rng, c, &mut out),
                    None => {}
                }
                // Armed, its weapon's up at the crosshair while it attacks.
                if self.shoots() {
                    self.aim = (self.body.aim_hold > 0.0).then_some(c.aim);
                }
            }
        }
        self.moved(&s.world.warps);
        self.fallen(s);
        out
    }

    /// Driven on foot, swimming or on the wing, as the player's own body is
    /// in third person ([`player::step`]): the keys go by where the camera
    /// looks (`c.yaw`), and it turns towards where they point, no faster
    /// than its turn time allows, and runs the way it faces; standing still,
    /// it keeps facing as it was (a flier faces the way it flies). Just
    /// after a click ([`player::AIM_HOLD`]), and winding up a blow, it turns
    /// to where the camera looks instead, going where the keys say
    /// meanwhile. `onward`: with no keys held, it goes on the way it faces
    /// (a sheep bolting).
    fn drive(&mut self, world: &mut CollisionWorld, settings: &PlayerSettings, c: &Pilot, onward: bool, dt: f32) {
        let aiming = self.body.aim_hold > 0.0 || self.blow.is_some();
        let b = &mut self.body;
        let (facing, flying, mut input) = (b.yaw, b.mode == MoveMode::Fly, c.input);
        let still = input.dir == Vec2::ZERO;
        b.heading = facing;
        if aiming {
            // (Going where the keys say by the camera, said from the way it
            // faces.)
            player::turn_towards(b, c.yaw, PI / settings.turn_time.max(0.01), dt);
            let way = Quat::from_rotation_y(c.yaw - b.heading) * Vec3::new(input.dir.x, 0.0, -input.dir.y);
            input.dir = Vec2::new(way.x, -way.z);
            (b.yaw, b.third_person) = (b.heading, false);
        } else {
            if onward && still {
                input.dir = Vec2::Y;
            }
            // (Standing still, the camera's way is its own.)
            let keep = still && (onward || flying);
            (b.yaw, b.third_person) = (if keep { facing } else { c.yaw }, true);
        }
        b.pitch = c.pitch;
        self.step_body(world, settings, input, dt);
        let b = &mut self.body;
        (b.yaw, b.third_person) = (b.heading, false);
        // A flier tips the way it flies (or looks, attacking).
        let (flat, rise) = across(b.frame, b.vel);
        b.pitch = match flying {
            true if aiming => c.pitch,
            true if b.vel.length() > 0.5 => rise.atan2(flat).clamp(-1.4, 1.4),
            _ => 0.0,
        };
    }

    /// Turns towards `yaw`, no faster than `rate` (rad/s), as a driven body
    /// does ([`player::turn_towards`]).
    fn turn_to(&mut self, yaw: f32, rate: f32, dt: f32) {
        self.body.heading = self.body.yaw;
        player::turn_towards(&mut self.body, yaw, rate, dt);
        self.body.yaw = self.body.heading;
    }

    /// Its kind's special move, asked for by whoever's driving it (a right
    /// click): a brute charges (stamping first, turning to where the camera
    /// looks), a hopper leaps at the crosshair, a turtle pulls into its
    /// shell (or comes out), a statue turns to stone (or back), a sheep
    /// bolts, a pigeon takes off (or comes down), a bomber lights its fuse, a
    /// ghost calls back its energy balls. The rest have none
    /// ([`Species::special`]).
    fn special(&mut self, c: &Pilot, out: &mut Outcome) {
        match (self.species, self.act) {
            (Species::Brute, Act::Usual) if self.cooldown <= 0.0 => {
                // (Half the stamping it does of itself.)
                self.act = Act::WindUp(WIND_UP * 0.5);
            }
            (Species::Hopper, Act::Usual) if self.body.grounded || self.body.swimming => (self.act, self.aim) = (Act::Crouch(CROUCH), Some(c.aim)),
            (Species::Turtle, Act::Shell(_)) => self.act = Act::Usual,
            (Species::Turtle, _) => {
                self.act = Act::Shell(f32::INFINITY);
                out.sound = Some(Sound::Shell);
            }
            (Species::Statue, Act::Stone) => self.act = Act::Usual,
            (Species::Statue, _) => self.act = Act::Stone,
            (Species::Sheep, Act::Usual) => {
                // (As if from behind it.)
                let behind = self.body.frame.turned(self.body.yaw) * Vec3::Z;
                self.act = Act::Flee(self.body.pos + behind * 4.0, FLEE.0);
                out.sound = Some(Sound::Baa);
            }
            (Species::Pigeon, _) => {
                let flying = self.body.mode == MoveMode::Fly;
                self.body.mode = if flying { MoveMode::Walk } else { MoveMode::Fly };
                if !flying {
                    let f = self.body.frame;
                    self.body.vel = with_rise(f, self.body.vel, f.rise(self.body.vel).max(3.0));
                    self.body.grounded = false;
                }
                out.sound = Some(Sound::Flap);
            }
            (Species::Bomber, _) => {
                self.act = Act::Fuse(FUSE.1);
                out.sound = Some(Sound::Fuse);
            }
            _ if self.weapon == Weapon::Energy && self.reserve.out > 0 => {
                self.since_recall = 0.0;
                out.attack = Some(Attack::Recall);
            }
            _ => {}
        }
    }

    /// Driven, a click: attacking as its kind does, at the crosshair. What
    /// it carries is shot there (whatever's in the way) or thrown there (as
    /// far as it goes that way, if that's out of reach); a spitter spits
    /// there; a bomber lights its fuse; the rest wind up a blow (with a
    /// sword or a hammer, if they carry one), as they do of themselves
    /// ([`Brain::melee`]), whether or not there's anyone there: it falls on
    /// whoever's in reach in front of it when it does, but itself.
    fn pilot_attack(&mut self, s: &mut Senses, cfg: &EnemySettings, rng: &mut Rng, c: &Pilot, out: &mut Outcome) {
        // Where the crosshair points, a little short of the surface.
        let from = self.eye();
        let at = c.aim - (c.aim - from).normalize_or_zero() * 0.1;
        let q = Target { who: Who::Player, side: Side::None, pos: at, head: at, vel: Vec3::ZERO, cell: None, species: None, afraid: false, ready: false };
        match self.species {
            Species::Bomber => {
                self.act = Act::Fuse(FUSE.1);
                out.sound = Some(Sound::Fuse);
            }
            Species::Spitter => {
                let from = self.eye() + self.body.up() * 0.2;
                let time = (apart(s.world, from, at).0 / LOB.0).clamp(0.4, LOB.2);
                self.cooldown = SPIT.1;
                (self.since_attack, self.pose) = (0.0, 1.0);
                out.sound = Some(Sound::Spit);
                let vel = lob_in(s.world, from, at, explosives::GLOB.0, time);
                out.attack = Some(Attack::Shell { kind: ShellKind::Glob, from, vel, damage: SPIT.2 * self.strength(cfg) });
            }
            _ if self.shoots() => {
                self.aim = Some(at);
                out.attack = self.fire(s.world, &q, cfg, rng, true);
            }
            _ => {
                self.blow = Some(self.blow_of().0);
                out.sound = Some(Sound::WindUp);
                if self.swings() {
                    self.arm.raise();
                }
            }
        }
    }

    /// After its body's moved: if that took it through a warp (or more than
    /// one: [`Player::warped`]), what it keeps goes through too
    /// ([`Brain::went_through`]); the map, if it did.
    fn moved(&mut self, warps: &Warps) -> Option<Map> {
        let m = self.body.warped.take()?;
        self.went_through(warps, m);
        Some(m)
    }

    /// Its body's gone through a warp, `m` taking where it was to where it
    /// is: what it keeps in the world's axes goes through too, or is let go
    /// of to be worked out afresh. Its route goes on from where it comes
    /// out, if that was its way (else it's planned again: it's somewhere
    /// else now); how far it's got, where it's aiming and looking, the hits
    /// it has yet to flinch from, the blow it last took, which way it's
    /// charging or running from, a driven centipede's steering and a
    /// driver's goal, through; its cell found again; what it's after looked
    /// for again (straight, now, or not), not as last seen through a warp;
    /// a pigeon's place to come down picked again. A centipede's trail parts
    /// here: the segments behind its head follow it up to the warp, and on
    /// from the other end. (Where it lives stays where it is.)
    fn went_through(&mut self, warps: &Warps, m: Map) {
        // (Its way, if it went in by the face its way does: it comes out on
        // the side where its way goes on from. In by the other face of an
        // end stood in the open, the same warp, it's on the other side.)
        let out = |k: usize, i: u32| {
            let twin = &warps.gates()[warps.gates()[i as usize].twin as usize];
            self.route.get(k).is_none_or(|p| twin.front(*p) * twin.front(self.body.pos) > 0.0)
        };
        let by = self.route.crossing(self.next).filter(|(k, id)| warps.find(*id).is_some_and(|i| same_map(warps.map(i), m) && out(*k, i)));
        match by {
            Some((k, _)) => {
                self.next = k;
                self.route.through.retain(|t| t.0 > k);
            }
            None => {
                self.route.clear();
                self.replan = 0.0;
            }
        }
        self.progress = m.point(self.progress);
        (self.aim, self.focus) = (self.aim.map(|p| m.point(p)), self.focus.map(|p| m.point(p)));
        self.act = match self.act {
            Act::Charge(dir, left) => Act::Charge(m.dir(dir), left),
            Act::Flee(from, left) => Act::Flee(m.point(from), left),
            Act::Flight(_) => Act::Usual,
            act => act,
        };
        for f in &mut self.flinches {
            (f.at, f.dir) = (m.point(f.at), m.dir(f.dir));
        }
        if let Some(landed) = &mut self.landed {
            landed.push = match landed.push {
                crate::ragdoll::Push::At { at, dv } => crate::ragdoll::Push::At { at: m.point(at), dv: m.dir(dv) },
                crate::ragdoll::Push::Blast { at, radius, speed } => crate::ragdoll::Push::Blast { at: m.point(at), radius, speed },
            };
            landed.added = m.dir(landed.added);
        }
        (self.up, self.ahead) = (m.dir(self.up), m.dir(self.ahead));
        (self.steering.fwd, self.steering.up) = (m.dir(self.steering.fwd), m.dir(self.steering.up));
        self.drive = self.drive.map(|g| Goal { at: m.point(g.at), vel: m.dir(g.vel), ..g });
        if let Some(last) = self.trail.front_mut() {
            last.2 = true;
        }
        (self.cell, self.seen_through, self.look) = (None, None, 0.0);
        self.went = Some(self.went.map_or(m, |w| w.then(m)));
    }

    /// Moved about by someone else, in the gravity gun's hold or in
    /// someone's hands: however fast it goes, it isn't walking.
    pub fn borne(&self) -> bool {
        self.held || self.carried.is_some()
    }

    /// Carried by the gravity gun at `vel`: through nothing, sliding along
    /// what it meets, its own legs (or wings) idle.
    pub fn carry(&mut self, world: &mut CollisionWorld, vel: Vec3, dt: f32) {
        self.held = true;
        self.route.clear();
        player::carry(&mut self.body, world, vel, dt);
        self.moved(&world.warps);
        if self.species.crawls() {
            (self.falling, self.up) = (true, self.body.up());
            self.lay_segments();
        }
    }

    /// Carried by hand ([`crate::hands`]) through a warp: put out of the
    /// other end where it's held, `m` taking where it was to there. Turned and
    /// going as going through turns things, and what it keeps goes through
    /// too ([`Brain::went_through`]), as if it had stepped through.
    pub fn carried_through(&mut self, warps: &Warps, m: Map) {
        (self.body.frame, self.body.vel) = (m.frame(self.body.frame), m.dir(self.body.vel));
        self.went_through(warps, m);
    }

    /// Let go of by the gravity gun, going at `vel` (thrown, or put down).
    pub fn release(&mut self, vel: Vec3) {
        self.held = false;
        self.body.vel = Vec3::ZERO;
        self.body.launch(vel);
        self.body.vel = vel;
    }

    /// Thrown from the gravity gun's hold at `vel`: let go of so, the throw
    /// (from how it was carried) landing on its middle (a ragdoll it makes
    /// takes it there, the rest following through the joints).
    pub fn thrown(&mut self, vel: Vec3) {
        let carried = self.body.vel;
        self.release(vel);
        let push = crate::ragdoll::Push::At { at: self.body.pos, dv: vel - carried };
        self.landed = Some(Landed { push, added: vel - carried, age: 0.0 });
    }

    /// Moved `by` to keep it out of others' way: a centipede only as far as
    /// it doesn't go into what it's on (or anything else). Not over a
    /// warp's end, which it would have to go through (its own steps take
    /// it through, should it be going that way).
    pub fn shove(&mut self, world: &mut CollisionWorld, by: Vec3) {
        if world.warps.pass(self.body.pos, self.body.pos + by).is_some() {
            return;
        }
        if self.species.crawls() && !self.falling {
            let h = self.head_point();
            let along = by - self.up * by.dot(self.up);
            if !world.clear(h, h + along + along.normalize_or_zero() * SEGMENT) {
                return;
            }
            self.body.pos += along;
            return;
        }
        self.body.pos += by;
    }

    /// Pulled `by` by a joint holding it ([`crate::props`]), and sped up
    /// `dv` as it was: through nothing, sliding along what it meets; off its
    /// feet if that's enough (a centipede off what it's crawling on, else
    /// pulled only along it). Knocked down ([`Brain::knocked`]) yanked hard,
    /// or dragged along faster than it would go (sped up the way it's going,
    /// going that fast: not held back, nor swung round on a rope).
    pub fn pulled(&mut self, world: &mut CollisionWorld, by: Vec3, dv: Vec3, dt: f32) {
        let going = self.body.vel + dv;
        let dragged = dv.dot(going.normalize_or_zero()) > DRAGGED * dt && going.length() >= crate::gravity::KNOCK_SPEED;
        self.knocked |= dv.length() >= crate::gravity::KNOCK_SPEED || dragged;
        if !self.species.crawls() {
            player::pulled(&mut self.body, world, by, dv, dt);
            self.moved(&world.warps);
            return;
        }
        if !self.falling && (dv.dot(self.up) > 1.0 || dv.length() > 6.0) {
            (self.falling, self.up) = (true, self.body.up());
        }
        let by = if self.falling {
            self.body.vel += dv;
            by
        } else {
            by - self.up * by.dot(self.up)
        };
        let h = self.head_point();
        if world.clear(h, h + by + by.normalize_or_zero() * SEGMENT) {
            let to = self.body.pos + by;
            // (Pulled through a warp: through it, head and all.)
            match world.warps.pass(self.body.pos, to) {
                Some(pass) => send_through(&mut self.body, &pass, to, !world.pull.level()),
                None => self.body.pos = to,
            }
            self.moved(&world.warps);
        }
        self.lay_segments();
    }

    /// Off the bottom of the world (or under the ground of a planetoid,
    /// [`CurrentWorld::lost`]): back where it appeared; an ally, by
    /// the player instead (at the middle of where they are), so as not to
    /// be left behind for good. Or, as the settings say, dead, or left to
    /// fall.
    fn fallen(&mut self, s: &mut Senses) {
        let off = s.level.lost(self.body.pos, s.world);
        if off && s.out_of_bounds == OutOfBounds::Kill {
            self.kill();
        }
        if off && s.out_of_bounds == OutOfBounds::Warp {
            self.reset_body();
            if self.side == Side::Ally
                && let Some(cell) = s.targets.first().and_then(|t| t.cell)
            {
                let floor = s.level.cell_floor(cell);
                self.body.pos = floor + s.level.up(floor) * (HALF + RADIUS + 0.05);
            }
            // (Upright where it's put.)
            self.body.frame.snap(s.world.pull.up(self.body.pos));
            self.up = self.body.up();
            self.route.clear();
            self.cell = None;
            self.act = Act::Usual;
        }
    }

    /// Walkers, flies, centipedes and ghosts: after `quarry` (or wandering,
    /// or keeping up with the player), hitting it up close or shooting it
    /// from a distance.
    fn think_plain(&mut self, s: &mut Senses, cfg: &EnemySettings, rng: &mut Rng, quarry: Option<Target>, dt: f32, out: &mut Outcome) {
        let pos = self.body.pos;
        let hunting = quarry.is_some();
        let f = self.heading_frame(s.world);
        let (to, (flat, rise)) = match quarry {
            Some(q) => (q.pos - pos, across(f, q.pos - pos)),
            None => (Vec3::ZERO, (f32::INFINITY, 0.0)),
        };
        let reach = self.species.reach();
        let close = flat < reach && rise.abs() < 1.6;
        // Armed, with it in plain view: keep a distance and shoot (or throw).
        let shooting = hunting && self.sees && to.length() < self.range();
        // Ghosts keep their distance from what they're after while they see
        // it. (But one that fights hand to hand, with a sword, a hammer or
        // nothing, has to come within reach to: once it has a blow ready it
        // goes in for it, and keeps its distance again only when that's
        // fallen (and followed through), until the next is ready.)
        let going_in = !self.shoots() && (self.cooldown <= 0.0 || self.blow.is_some() || self.since_attack < FOLLOW_THROUGH);
        let kiting = self.species == Species::Ghost && hunting && self.sees && to.length() < KITE.1 && !going_in;
        // (A walker after someone far off: to a vehicle near it first.)
        let car = if self.posted { None } else { self.go_for_vehicle(s, cfg, quarry, dt) };
        let target = match quarry {
            _ if self.posted => None,
            _ if car.is_some() => car,
            Some(_) if kiting || (shooting && to.length() < STAND_OFF) => None,
            Some(q) => self.chase(s, &q, self.in_the_open(), flat),
            None => self.idle_goal(s, rng),
        };

        let mut input = MoveInput::default();
        self.bound = target.is_some();
        if let Some(goal) = target
            && !(close && !self.shoots() && flat < reach * 0.75)
        {
            let goal = self.round(s.world, goal);
            let goal = self.way_into(s.world, goal);
            if self.head_for(s.world, goal, self.species == Species::Fly) {
                input.dir = Vec2::Y;
            }
        } else if close || shooting || kiting {
            // Square up to what they're hitting (or shooting at).
            self.body.yaw = yaw_in(f, to);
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
        let speed = cfg.speed(self.species) * self.quickness() * pace;
        let settings = PlayerSettings { walk_speed: speed, fly_speed: speed, ..default() };
        let went = if self.species.crawls() {
            // Off a wall or a ceiling at what it's after, below (one with
            // something to shoot it with stays up there and does).
            if let Some(vel) = quarry.filter(|_| !self.shoots()).and_then(|q| self.dismount(s.world, &q)) {
                (self.falling, self.body.vel, self.hop) = (true, vel, DISMOUNT_REST);
                out.sound = Some(Sound::Leap);
            }
            let goal = target.filter(|_| input.dir != Vec2::ZERO);
            self.crawl(s.world, goal, settings.walk_speed, dt);
            let went = self.moved(&s.world.warps);
            self.lay_segments();
            // (A stalker's body turns on its legs to what it's after: that's
            // the way it faces, to see and to strike.)
            if let Some(q) = quarry.filter(|_| self.species == Species::Stalker)
                && across(f, q.pos - self.body.pos).0 > 0.2
            {
                self.body.yaw = yaw_in(f, q.pos - self.body.pos);
            }
            went
        } else {
            let mut held = self.round_crowd(s.world, &mut input);
            if self.step_aside(s.world, &mut input) {
                held = 1.0;
            }
            self.wary(s.world, &mut input);
            let speed = self.jump_ahead(s.world, &mut input, settings.walk_speed, dt) * held;
            let settings = PlayerSettings { walk_speed: speed, fly_speed: settings.fly_speed * held, ..settings };
            self.step_body(s.world, &settings, input, dt);
            self.moved(&s.world.warps)
        };
        // (Gone through a warp: what it's after is where it is from there.)
        let quarry = match went {
            Some(m) => quarry.map(|q| q.through(m)),
            None => quarry,
        };

        // Getting nowhere: walkers try another way, flies try higher.
        if input.dir != Vec2::ZERO {
            self.effort += dt;
        }
        if self.check <= 0.0 {
            let moved = self.body.pos.distance(self.progress);
            // (Something low in the way: a jump at it first.)
            let hop = self.effort > 0.6 && moved < 0.5 && self.try_jump();
            if self.effort > 0.6 && moved < 0.5 && !hop {
                if self.species == Species::Fly && s.open_sky {
                    self.climb = (self.climb + 2.5).min(30.0);
                    if !hunting && let Some(p) = self.route.get_mut(self.next) {
                        *p += s.world.pull.up(*p) * 2.5;
                    }
                } else {
                    self.route.clear();
                    self.by_middle = true;
                    self.around.stuck();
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
            Some(q) if self.shoots() => {
                if shooting {
                    self.aim = Some(q.pos);
                    if self.cooldown <= 0.0 {
                        out.attack = self.fire(s.world, &q, cfg, rng, false);
                    }
                } else {
                    // A moment to bring it to bear once there's a clear view.
                    self.cooldown = self.cooldown.max(DRAW);
                }
            }
            Some(q) => self.melee(s, &q, cfg, dt, out),
            None => {}
        }
        // Energy balls out: called back once it has none left to throw, or
        // nothing to throw them at (and not again straight away).
        let spent = self.reserve.balls == 0 || !hunting;
        let settled = self.since_recall > 1.5 && self.since_attack > 0.6;
        if self.weapon == Weapon::Energy && self.reserve.out > 0 && spent && settled && out.attack.is_none() {
            self.since_recall = 0.0;
            out.attack = Some(Attack::Recall);
        }

    }

    /// Who a walker would drive after, if it drove: what it's after; or,
    /// with no one to fight, where it's been told to go ([`Order`]: as
    /// someone standing there); or, an ally with neither, the player.
    fn drive_after(&self, s: &Senses, quarry: Option<Target>) -> Option<Target> {
        match (quarry, self.order) {
            (Some(q), _) => Some(q),
            (None, Some(o)) => Some(Target { who: Who::Player, side: self.side, pos: o.at, head: o.at, vel: Vec3::ZERO, cell: o.cell, species: None, afraid: false, ready: false }),
            (None, None) if self.side == Side::Ally => s.targets.first().copied(),
            (None, None) => None,
        }
    }

    /// A walker after someone well off (or driving off), with a vehicle
    /// near it and nearer than half the way there (any near it, after
    /// someone driving off: [`DRIVE`]) that it may drive (free, no one in
    /// it but its own side) or ride along in (one of its own side driving
    /// it, or on the way to, and a seat free for it): on its way to it, to
    /// get in by the door on the nearer side (round its end first, from
    /// before or behind it); where to walk to. An ally with no one to fight
    /// goes to ride along in whatever the player's driving near it, while
    /// it stands. It gives up on one taken meanwhile, or after a while
    /// getting nowhere, and goes for none for a while after.
    fn go_for_vehicle(&mut self, s: &Senses, cfg: &EnemySettings, quarry: Option<Target>, dt: f32) -> Option<Vec3> {
        let able = cfg.drive && self.species.drives() && self.bombing.is_none() && self.act == Act::Usual && !self.tied;
        let pos = self.body.pos;
        let me = s.me.and_then(|w| match w {
            Who::Creature(e) => Some(e),
            Who::Player => None,
        });
        // (Those it would ride with: its own side, the player an ally's.)
        let friend = |who: Who| Some(who) == s.me || (self.side != Side::None && s.find(who).is_some_and(|t| t.side == self.side));
        let welcome = |c: &Car| c.aboard.iter().copied().chain(c.claimed.map(Who::Creature)).all(friend);
        let drive = |c: &&Car| c.free && c.claimed.is_none_or(|by| Some(by) == me) && welcome(c);
        let ride = |c: &&Car| {
            let driven = c.driver.is_some() || c.claimed.is_some_and(|by| Some(by) != me);
            driven && c.room > c.riders.iter().filter(|r| Some(**r) != me).count() && welcome(c)
        };
        let join = (self.side == Side::Ally && quarry.is_none() && self.order.is_none())
            .then(|| s.vehicles.iter().filter(ride).find(|c| c.driver == Some(Who::Player) && c.pos.distance(pos) < DRIVE.1))
            .flatten();
        let goal = self.drive_after(s, quarry).filter(|g| {
            let d = apart(s.world, pos, g.pos).0;
            d > DRIVE.0 || (g.vel.length() > ON_FOOT && d > DRIVE.2)
        });
        if !able || (goal.is_none() && join.is_none()) {
            (self.mount, self.passenger) = (None, false);
            return None;
        }
        if let Some(e) = self.mount {
            self.mount_time += dt;
            let fits = |c: &&Car| if self.passenger { ride(c) } else { drive(c) };
            match s.vehicles.iter().filter(fits).find(|c| c.entity == e) {
                Some(c) if self.mount_time < MOUNT_TIME => return Some(c.way_in(pos, self.passenger)),
                _ => {
                    (self.mount, self.passenger) = (None, false);
                    self.ride_wait = RIDE_WAIT;
                    return None;
                }
            }
        }
        if self.ride_wait > 0.0 || !self.body.grounded {
            return None;
        }
        let car = match join {
            Some(car) => car,
            None => {
                // (Nearer than half the way to them; any in reach, if
                // they're driving off.)
                let goal = goal?;
                let far = if goal.vel.length() > ON_FOOT { f32::INFINITY } else { goal.pos.distance(pos) };
                let near = s.vehicles.iter().filter(|c| drive(c) || ride(c)).map(|c| (c, c.pos.distance(pos)));
                near.filter(|(_, d)| *d < DRIVE.1 && *d < far * 0.5).min_by(|a, b| a.1.total_cmp(&b.1))?.0
            }
        };
        (self.mount, self.mount_time, self.passenger) = (Some(car.entity), 0.0, !drive(&car));
        Some(car.way_in(pos, self.passenger))
    }

    /// In a vehicle's seat, it fights on with what it carries: shoots or
    /// throws at what it's after while that's in plain view and in range
    /// (as on foot, a moment to bring it to bear first), where there's a way
    /// out of the vehicle for the shot ([`Brain::fire`]); with a sword or a
    /// hammer, swings at whoever comes within its reach. Not at the
    /// arthropod's guns or the tank's (its hands are on those:
    /// [`crate::vehicles`]), nor
    /// with nothing in hand (there's no lunging from a seat).
    fn fight_from_seat(&mut self, s: &mut Senses, cfg: &EnemySettings, rng: &mut Rng, quarry: Option<Target>, dt: f32, out: &mut Outcome) {
        self.aim = None;
        let car = self.vehicle.and_then(|e| s.vehicles.iter().find(|c| c.entity == e));
        let gunner = !self.passenger && car.is_some_and(|c| c.kind.armed());
        let Some(q) = quarry.filter(|_| !gunner && self.in_hand()) else { return };
        if self.shoots() {
            if self.sees && self.body.pos.distance(q.pos) < self.range() {
                self.aim = Some(q.pos);
                if self.cooldown <= 0.0 {
                    out.attack = self.fire(s.world, &q, cfg, rng, false);
                }
            } else {
                self.cooldown = self.cooldown.max(DRAW);
            }
        } else if self.weapon.swung() && self.passenger {
            self.melee(s, &q, cfg, dt, out);
        }
    }

    /// Riding along in a vehicle someone else drives (it carries the body):
    /// it means to get out once no one's driving it nor on their way to
    /// (they've got out, or gone), or it's no good any more (wrecked,
    /// burning, on its roof, drowned) or gone.
    fn think_riding(&mut self, s: &Senses, cfg: &EnemySettings) {
        let car = self.vehicle.and_then(|e| s.vehicles.iter().find(|c| c.entity == e));
        self.drive = None;
        self.alight = !cfg.drive || car.is_none_or(|c| !c.fit || (c.driver.is_none() && c.claimed.is_none()));
    }

    /// Driving a vehicle (it carries the body): after what it's after (an
    /// ally with no one to fight, after the player), straight there with
    /// nothing in the way, else by the way round wide enough for it
    /// ([`Brain::drive_way`]); the helicopter straight there over it all. On
    /// wheels it runs down what it's after; in the arthropod or the tank it
    /// stands off, its guns at them ([`crate::vehicles`]); else it stops short
    /// of them. It gets out near them once they're on foot (not while running
    /// them down, nor at guns like those); with nothing to go after; or with
    /// the vehicle no good any more (wrecked, burning, on its roof,
    /// drowned) or gone.
    fn think_driving(&mut self, s: &mut Senses, cfg: &EnemySettings, quarry: Option<Target>) {
        // (Seen through a warp too narrow to drive through: after where it
        // really is, by the ways round.)
        let narrow = self.via(s.world).is_some_and(|i| 2.0 * s.world.warps.gates()[i as usize].half.min_element() < ROAD.0);
        let quarry = match quarry {
            Some(q) if narrow => s.find(q.who).or(Some(q)),
            q => q,
        };
        let car = self.vehicle.and_then(|e| s.vehicles.iter().find(|c| c.entity == e)).cloned();
        let kind = car.as_ref().map(|c| c.kind);
        let pos = self.body.pos;
        let goal = self.drive_after(s, quarry);
        let (flies, guns, hunting) = (kind == Some(Kind::Helicopter), kind.is_some_and(Kind::armed), quarry.is_some());
        let ram = hunting && !flies && !guns;
        // (The helicopter comes down further off: its rotor's wide.)
        let reach = if flies { DRIVE.2 * 2.0 } else { DRIVE.2 };
        let near = goal.is_some_and(|g| apart(s.world, pos, g.pos).0 < reach && g.vel.length() < ON_FOOT);
        // (Told to go by somewhere on its way elsewhere: on past it.)
        let by = !hunting && self.order.is_some_and(|o| o.pass);
        let stays = ram || (guns && hunting) || by;
        self.alight = !cfg.drive || goal.is_none() || car.as_ref().is_none_or(|c| !c.fit) || (near && !stays);
        let short = if guns && hunting { PULL_UP.1 } else { PULL_UP.0 };
        self.drive = goal.map(|g| match (!flies).then(|| self.drive_way(s, &g)).flatten() {
            Some(at) => Goal { at, vel: Vec3::ZERO, how: Approach::Pass },
            None if by => Goal { at: g.pos, vel: Vec3::ZERO, how: Approach::Pass },
            None => Goal { at: g.pos, vel: g.vel, how: if ram { Approach::Ram } else { Approach::Stop(short) } },
        });
    }

    /// The next point on its way to `t`, driving, if it can't drive straight
    /// there (a wall in the way, as high as it sits): along the way through
    /// the world wide enough for a vehicle ([`ROAD`]; none through a
    /// building: then straight there, round what's in the way as it can),
    /// as far on along it as can be seen from here, past those it's come to
    /// (that it can see on from).
    fn drive_way(&mut self, s: &mut Senses, t: &Target) -> Option<Vec3> {
        let (from, f) = (self.body.pos, self.body.frame);
        let lift = f.up() * 0.6;
        if s.world.raycast_static(from, t.pos + lift).is_none() {
            self.route.clear();
            return None;
        }
        if self.replan <= 0.0 || self.route.is_empty() {
            (self.replan, self.next) = (1.5, 0);
            self.route.clear();
            if let (Some(a), Some(b)) = (self.cell, t.cell) {
                let path = s.level.path_for(a, b, ROAD.0);
                if !path.iter().any(|c| s.level.indoor(*c)) {
                    let (points, through) = s.level.route_through(&path, ROAD.0);
                    self.route = Route { points, through };
                }
            }
        }
        // (Past one it's come to, if it can see on to the next; then on to
        // the furthest of the next few it can see: not past a warp's end on
        // the way, beyond which they're elsewhere.)
        let end = self.route.crossing(self.next).map_or(self.route.len(), |(k, _)| k);
        let mut seen = |k: usize| s.world.raycast_static(from, self.route[k] + lift).is_none();
        while self.next + 1 < end && f.local(self.route[self.next]).xz().distance(f.local(from).xz()) < ROAD.1 && seen(self.next + 1) {
            self.next += 1;
        }
        let mut k = self.next;
        while k + 1 < end && k < self.next + 4 && seen(k + 1) {
            k += 1;
        }
        self.route.get(k).copied()
    }

    /// The frame its heading's reckoned in as it goes: on foot, stood upright
    /// where it is (as [`player::step`] has it); flying, its body's own.
    fn heading_frame(&self, world: &CollisionWorld) -> Frame {
        if self.body.mode == MoveMode::Walk { player::upright(&self.body, world) } else { self.body.frame }
    }

    /// Turned to head for `goal` (and `flying`, tipped up or down at it), if
    /// it's far enough off to go for: whether it is. Across its own ground:
    /// round a ball, along it to what's over the horizon rather than
    /// through it; flying, rising or falling by how much higher over the
    /// ground that is, so going round one it keeps its height over it.
    fn head_for(&mut self, world: &CollisionWorld, goal: Vec3, flying: bool) -> bool {
        let d = goal - self.body.pos;
        let f = if flying { self.body.frame } else { self.heading_frame(world) };
        let (run, rise) = across(f, d);
        if run > 0.2 || (flying && d.length() > 0.3) {
            self.body.yaw = yaw_in(f, d);
            if flying {
                let rise = if world.pull.level() { rise } else { rise_to(world, self.body.pos, goal) };
                self.body.pitch = rise.atan2(run).clamp(-1.4, 1.4);
            }
            return true;
        }
        false
    }

    /// Where to head for to get to `goal` on foot, with something solid in
    /// the straight way there that its route knows nothing of (a wall the
    /// world's ways run past or that's been put up since, a structure, a
    /// vehicle parked across the way; or it stands off the ways, the
    /// nearest of them the other side of something): the next point of a
    /// way round it ([`crate::detour::round`]), found when it looks, now and
    /// then, and sees its way walled within [`AROUND`].0 m, or has got
    /// nowhere; kept to while it's going where it was (within a share of
    /// how far that is), until it's there or has a clear walk straight
    /// there; looked for again if what it's found is walled in turn. With
    /// no way found it does as it did, and doesn't look again for
    /// [`AROUND`].2 s. Else `goal` itself: as for those that don't walk
    /// (flying, crawling), where down isn't the same everywhere, in the
    /// air, and through a warp's end (what's beyond is elsewhere).
    fn round(&mut self, world: &mut CollisionWorld, goal: Vec3) -> Vec3 {
        let b = &self.body;
        let pos = b.pos;
        // (Nor charging: that's straight on, into whatever's there.)
        let afoot = b.mode == MoveMode::Walk && world.pull.level() && !self.species.crawls() && self.leaping.is_none() && !self.falling && !matches!(self.act, Act::Charge(..));
        if !afoot || world.warps.stop(pos, goal).is_some() {
            self.around.points.clear();
            return goal;
        }
        let flat = |a: Vec3, c: Vec3| Vec2::new(a.x - c.x, a.z - c.z).length();
        if !self.around.points.is_empty() {
            let a = &mut self.around;
            if flat(goal, a.to) > 1.5 + 0.2 * flat(goal, pos) {
                a.points.clear();
            } else {
                while a.points.get(a.next).is_some_and(|p| flat(*p, pos) < 0.6 && (p.y - pos.y).abs() < 2.0) {
                    a.next += 1;
                }
                if a.next >= a.points.len() {
                    a.points.clear();
                }
            }
        }
        if self.around.look <= 0.0 && b.grounded {
            self.around.look = AROUND.1;
            let following = !self.around.points.is_empty();
            let stuck = std::mem::take(&mut self.around.stuck);
            let find = if following {
                // (There's a clear walk straight there now: no more of it.
                // Or the way found is walled itself: another.)
                if flat(goal, pos) < 30.0 && world.clear(pos, goal + Vec3::Y * (pos.y - goal.y).clamp(0.0, 1.0)) && self.ground_toward(world, goal) {
                    self.around.points.clear();
                    false
                } else {
                    crate::detour::walled(world, pos, self.around.points[self.around.next], AROUND.0 * if stuck { 3.0 } else { 1.0 })
                }
            } else {
                // (Got nowhere: it looks further ahead for what's stopping it.)
                self.around.rest <= 0.0 && !self.blocked_low && crate::detour::walled(world, pos, goal, AROUND.0 * if stuck { 3.0 } else { 1.0 })
            };
            if find && crate::detour::allowed() {
                let who = crate::detour::Walker { girth: self.species.girth(), jumps: self.species.jumps() };
                match crate::detour::round(world, who, pos, goal, true) {
                    Some(points) => self.around = Around { points, to: goal, look: AROUND.1, ..default() },
                    None => self.around = Around { rest: AROUND.2, look: AROUND.1, ..default() },
                }
            } else if find {
                // (Too many looking at once: its turn next time.)
                self.around.stuck = stuck;
                self.around.look = 0.0;
            }
        }
        self.around.points.get(self.around.next).copied().unwrap_or(goal)
    }

    /// Where to head for to get to `goal`, if the straight way there goes
    /// into a warp's end: through the part of the end its body fits
    /// through, clear of a wall that pokes out in front of the end, at this
    /// end or at the other (one put up over a corner, part of it in the wall
    /// beside it, which only what's through the rest of it can get past).
    /// Where the way meets the end, if that's in that part; else the
    /// nearest place across the end that is, and on in there. Else (or if
    /// there's no such part) `goal` itself.
    fn way_into(&self, world: &mut CollisionWorld, goal: Vec3) -> Vec3 {
        if world.warps.is_empty() {
            return goal;
        }
        let Some(pass) = world.warps.pass(self.body.pos, goal) else { return goal };
        let (near, far) = (*pass.entrance(), *pass.exit());
        let at = near.local(pass.at);
        // (Across each end a little out of it, on the side it goes in by
        // and so comes out by, as high as its way meets the end: how far
        // its middle can go each way, its body clear of a wall there. What's
        // to one side at this end is to the other at the far one.)
        let r = RADIUS + 0.05;
        let out = if pass.front { r } else { -r };
        let (mut lo, mut hi) = (r - near.half.x, near.half.x - r);
        for (end, turn) in [(near, 1.0), (far, -1.0)] {
            let from = end.out(Vec3::new(0.0, at.y, out));
            for way in [1.0f32, -1.0] {
                let long = end.half.x + r;
                if let Some(hit) = world.ray(from, end.out(Vec3::new(way * long, at.y, out))) {
                    let room = hit.t * long - r;
                    if way * turn > 0.0 { hi = hi.min(room) } else { lo = lo.max(-room) }
                }
            }
        }
        if lo > hi || (lo..=hi).contains(&at.x) {
            return goal;
        }
        near.out(Vec3::new(at.x.clamp(lo, hi), at.y, -2.0 * out))
    }

    /// On foot, in the way of a vehicle coming that one of its own side's
    /// driving (or anyone not against it: within [`GIVE_WAY`] seconds of
    /// here as it's going, its path as wide as it is and a bit passing over
    /// where this stands): the way to step out of its way, across its path
    /// to the nearer side.
    fn make_way(&self, s: &Senses) -> Option<Vec3> {
        let b = &self.body;
        if self.vehicle.is_some() || self.borne() || b.mode != MoveMode::Walk || !b.grounded || b.seat.is_some() {
            return None;
        }
        let (pos, up) = (b.pos, b.up());
        let mut soonest: Option<(f32, Vec3)> = None;
        for car in &s.vehicles {
            let Some(driver) = car.driver.filter(|d| Some(*d) != s.me) else { continue };
            if s.find(driver).is_some_and(|t| self.side.hostile(t.side)) {
                continue;
            }
            let vel = car.vel - up * car.vel.dot(up);
            let speed = vel.length();
            if speed < GIVE_WAY.1 {
                continue;
            }
            let (dir, rel) = (vel / speed, pos - car.pos);
            let (along, rise) = (rel.dot(dir), rel.dot(up));
            let side = dir.cross(up);
            let across = rel.dot(side);
            let wide = car.kind.spec().boxes[0].half.x + GIVE_WAY.2;
            if along < -1.0 || along > speed * GIVE_WAY.0 + 4.0 || across.abs() > wide || rise.abs() > 3.0 {
                continue;
            }
            let when = along.max(0.0) / speed;
            if soonest.is_none_or(|(t, _)| when < t) {
                soonest = Some((when, side * if across < 0.0 { -1.0 } else { 1.0 }));
            }
        }
        soonest.map(|(_, way)| way)
    }

    /// Stepping out of the way of a vehicle ([`Brain::make_way`]), whatever
    /// it meant to do: `input` that way (still facing as it was). Whether
    /// it is.
    fn step_aside(&self, world: &CollisionWorld, input: &mut MoveInput) -> bool {
        let Some(way) = self.aside else { return false };
        let f = self.heading_frame(world);
        let ((sin, cos), local) = (self.body.yaw.sin_cos(), f.local(way));
        input.dir = Vec2::new(local.dot(Vec3::new(cos, 0.0, -sin)), local.dot(Vec3::new(-sin, 0.0, -cos))).normalize_or_zero();
        true
    }

    /// Walking along `input`, not into those standing in its way
    /// ([`Brain::crowd`]): `input` turned to go round them (still facing
    /// as it was), or none, with them all round the way ahead; and how much
    /// of its speed it goes at (slower, close up to them).
    fn round_crowd(&self, world: &CollisionWorld, input: &mut MoveInput) -> f32 {
        if input.dir == Vec2::ZERO {
            return 1.0;
        }
        let f = self.heading_frame(world);
        let way = self.heading(f, input);
        let wish = self.crowd.round(way);
        if wish == way {
            return 1.0;
        }
        let ((sin, cos), local, pace) = (self.body.yaw.sin_cos(), f.local(wish), wish.length());
        input.dir = if pace < 0.05 { Vec2::ZERO } else { Vec2::new(local.dot(Vec3::new(cos, 0.0, -sin)), local.dot(Vec3::new(-sin, 0.0, -cos))) };
        pace
    }

    /// Walk (or fly) towards `goal` (none: stay put) at `speed`. True if
    /// it's trying to get somewhere.
    fn go(&mut self, world: &mut CollisionWorld, goal: Option<Vec3>, speed: f32, dt: f32) -> bool {
        let mut input = MoveInput::default();
        self.bound = goal.is_some();
        let mut pace = 1.0;
        if let Some(goal) = goal.map(|g| self.round(world, g)).map(|g| self.way_into(world, g))
            && self.head_for(world, goal, self.body.mode == MoveMode::Fly)
        {
            input.dir = Vec2::Y;
            pace = self.round_crowd(world, &mut input);
        }
        if self.step_aside(world, &mut input) {
            pace = 1.0;
        }
        self.wary(world, &mut input);
        let (speed, fly_speed) = (self.jump_ahead(world, &mut input, speed, dt) * pace, speed * pace);
        let settings = PlayerSettings { walk_speed: speed, fly_speed, ..default() };
        self.step_body(world, &settings, input, dt);
        self.moved(&world.warps);
        if input.dir != Vec2::ZERO {
            self.effort += dt;
        }
        input.dir != Vec2::ZERO
    }

    /// Its body's step ([`player::step`]); or, flung off its feet, a step of
    /// its flight ([`Brain::fly_flung`]).
    fn step_body(&mut self, world: &mut CollisionWorld, settings: &PlayerSettings, input: MoveInput, dt: f32) {
        if !self.flung(world) {
            player::step(&mut self.body, world, settings, input, dt);
            return;
        }
        self.fly_flung(world, dt);
    }

    /// Flung off its feet (thrown, blown, knocked flying, or a hopper's
    /// leap: coasting through the air) where there are warps, one smaller
    /// than the body it stands in (one whose picture stands at the body's
    /// foot: [`Species::lift`]), which flies as itself ([`Brain::fly_flung`]).
    fn flung(&self, world: &CollisionWorld) -> bool {
        let b = &self.body;
        let flying = b.mode == MoveMode::Walk && b.coast && !b.grounded && b.seat.is_none() && b.pos.y > world.water;
        !world.warps.is_empty() && flying && self.species.lift() < 0.0
    }

    /// A step of a flight ([`Brain::flung`]) as only as tall as it is: from
    /// its body's foot up to the top of its picture, falling as the pull has
    /// it, sliding along what it meets, and going through a warp's end when
    /// the middle of that (about where its picture's middle is) goes
    /// through, not the body's own: so a turtle thrown into an end on a wall
    /// goes through where it's seen to go in, and isn't stopped by the wall
    /// over the end, which only the top of a body as tall as the player's
    /// would meet. Down on something it could stand on, it's done (its body
    /// as ever from its next step, standing where it came down), unless
    /// that body's middle would then be across a warp's end from where it
    /// really is (just out of one that turned it, still coming upright).
    fn fly_flung(&mut self, world: &mut CollisionWorld, dt: f32) {
        let b = &mut self.body;
        // (Its foot where the body's is: the flight's middle that far down
        // the body, its length the rest of it, all of it as the body's
        // crouched, for the step.)
        let tall = (self.species.size() - 2.0 * RADIUS).clamp(0.0, 2.0 * HALF);
        let low = HALF - tall * 0.5;
        let middle = b.pos - b.up() * low;
        let vel = b.vel + world.pull.accel(middle) * dt;
        let falling = -player::upright(b, world).rise(vel);
        let crouch = b.crouch;
        (b.pos, b.crouch) = (middle, low);
        player::carry(b, world, vel, dt);
        let f = player::upright(b, world);
        let down = b.contacts().iter().any(|c| f.rise(c.normal) > player::GROUND_Y);
        let pos = b.pos + b.up() * low;
        let across = world.warps.pass(b.pos, pos).is_some() && b.righting;
        (b.pos, b.crouch, b.coast) = (pos, crouch, true);
        if down && !across {
            (b.coast, b.landed) = (false, falling.max(0.0));
        }
    }

    /// The level way it's walking, from `input` (across the ground of `f`,
    /// the frame its heading's in).
    fn heading(&self, f: Frame, input: &MoveInput) -> Vec3 {
        let (sin, cos) = self.body.yaw.sin_cos();
        f.out((Vec3::new(cos, 0.0, -sin) * input.dir.x + Vec3::new(-sin, 0.0, -cos) * input.dir.y).normalize_or_zero())
    }

    /// It may jump now: a kind that does, on foot and on the ground, not
    /// too soon after the last, and not while charging (nor a statue turned
    /// to stone, nor a turtle in its shell).
    fn can_jump(&self) -> bool {
        let b = &self.body;
        let busy = matches!(self.act, Act::Charge(..) | Act::Stone | Act::Shell(_) | Act::Stunned(_) | Act::WindUp(_));
        self.species.jumps() && b.mode == MoveMode::Walk && b.grounded && self.leap <= 0.0 && !busy && !self.held
    }

    /// Something low in its way along `way` within `reach` (a kerb, a low
    /// wall, a crate), with room above it and overhead to hop over. Ground
    /// rising no more steeply than can be walked up (a ramp, a hill, stairs,
    /// which are ramps underfoot) isn't in the way.
    fn low_ahead(&self, world: &mut CollisionWorld, way: Vec3, reach: f32) -> bool {
        let b = &self.body;
        // (Heights along the way up where it stands.)
        let f = self.heading_frame(world);
        let feet = f.rise(b.pos) - HALF - RADIUS;
        let (shin, knee) = (with_rise(f, b.pos, feet + 0.25), with_rise(f, b.pos, feet + 1.15));
        let head = b.pos + f.up() * (HALF + RADIUS);
        // (The side faced, whichever way round the surface is.)
        let steep = world.ray(shin, shin + way * reach).is_some_and(|hit| f.rise(hit.normal).abs() < player::GROUND_Y);
        steep && world.clear(knee, knee + way * (reach + 0.3)) && world.clear(head, head + f.up() * 1.2)
    }

    /// Across a gap along `way` (going at `speed`, at the top of a drop
    /// [`Brain::wary`] found): somewhere to land, if its jump can carry it
    /// there as a running leap ([`RUNNING_LEAP`]) with a clear way through the air:
    /// ground from a metre out, no more than 0.5 m higher and no further
    /// down than [`SAFE_DROP`], within 85% of the reach. How fast it leaps.
    fn landing(&self, world: &mut CollisionWorld, way: Vec3, speed: f32) -> Option<f32> {
        let b = &self.body;
        // (Heights along the way up where it stands.)
        let f = self.heading_frame(world);
        let feet = f.rise(b.pos) - HALF - RADIUS;
        let run = speed.max(RUNNING_LEAP);
        let up = (2.0 * gee() * JUMP).sqrt();
        // How long until it's come down to `rise` above where it left.
        let flight = |rise: f32| (up * up - 2.0 * gee() * rise).max(0.0).sqrt().mul_add(1.0, up) / gee();
        let furthest = 0.85 * run * flight(-SAFE_DROP);
        // Where it'll jump from: as near the edge as it gets (where there's
        // no ground just in front of it).
        let under = |world: &mut CollisionWorld, x: f32| {
            let p = b.pos + way * x;
            !world.clear(with_rise(f, p, feet + 0.3), with_rise(f, p, feet - 0.4))
        };
        let mut edge = 0.0;
        while edge < 3.0 && under(world, edge + 0.2) {
            edge += 0.1;
        }
        let from = b.pos + way * edge;
        let mut d = 1.0;
        while d <= furthest {
            let p = from + way * d;
            let (top, bottom) = (with_rise(f, p, feet + 0.6), with_rise(f, p, feet - SAFE_DROP));
            if let Some(hit) = world.raycast(top, bottom).filter(|h| walkable(f, h.1)) {
                let rise = f.rise(top) + (f.rise(bottom) - f.rise(top)) * hit.0 - feet;
                let reach = 0.85 * run * flight(rise);
                if rise <= 0.5 && d <= reach && up * up >= 2.0 * gee() * rise {
                    // The way through the air, its middle (and head) along
                    // the arc.
                    let at = |x: f32| {
                        let t = x / run;
                        from + way * x + f.up() * (up * t - 0.5 * gee() * t * t)
                    };
                    let steps = 5;
                    let clear = (0..steps).all(|k| {
                        let (x0, x1) = (d * k as f32 / steps as f32, d * (k + 1) as f32 / steps as f32);
                        world.clear(at(x0), at(x1)) && world.clear(at(x0) + f.up() * HALF, at(x1) + f.up() * HALF)
                    });
                    return clear.then_some(run);
                }
                // (Ground, but out of reach or too high: nowhere further on.)
                return None;
            }
            d += 0.4;
        }
        None
    }

    /// On foot, going somewhere: jumps what's low in its way, and across a
    /// gap [`Brain::wary`] found a landing over (once at its edge, at a
    /// run). In the air from its own jump, it keeps going as it meant to;
    /// down again, it's done. The speed to go at.
    fn jump_ahead(&mut self, world: &mut CollisionWorld, input: &mut MoveInput, speed: f32, dt: f32) -> f32 {
        if self.body.grounded && self.leaping.is_some_and(|_| self.leap < JUMP_REST - 0.1) {
            self.leaping = None;
        }
        if let Some(run) = self.leaping {
            return speed.max(run);
        }
        let f = self.heading_frame(world);
        let way = self.heading(f, input);
        if input.dir == Vec2::ZERO || way == Vec3::ZERO || !self.species.jumps() || self.body.mode != MoveMode::Walk {
            self.blocked_low = false;
            return speed;
        }
        let going = across(f, self.body.vel).0;
        let reach = RADIUS + 0.5 + going * 0.15;
        self.blocked_low = self.low_ahead(world, way, RADIUS + 0.9);
        let jump = |me: &mut Brain, input: &mut MoveInput, run: f32| {
            (input.up, input.jump) = (true, true);
            (me.leap, me.leaping, me.jumped) = (JUMP_REST, Some(run), true);
        };
        if !self.can_jump() {
            return speed;
        }
        if let Some(run) = self.gap {
            // At the edge: off, at a run.
            let b = &self.body;
            let feet = f.rise(b.pos) - HALF - RADIUS;
            let front = b.pos + way * (0.2 + going * dt * 2.0);
            if world.clear(with_rise(f, front, feet + 0.3), with_rise(f, front, feet - 0.4)) {
                // (Across the ground that fast, as fast up or down as it was.)
                self.body.vel = with_rise(f, way * run, f.rise(self.body.vel));
                jump(self, input, run);
                return speed.max(run);
            }
            return speed;
        }
        if self.low_ahead(world, way, reach) {
            jump(self, input, going.max(speed));
        }
        speed
    }

    /// On foot, at the top of a drop: walking on along `input` would take
    /// it over an edge with more than [`SAFE_DROP`] below (and no water to
    /// land in), and its route doesn't go down there on purpose; then it
    /// stays where it is ([`Brain::at_edge`]).
    fn wary(&mut self, world: &mut CollisionWorld, input: &mut MoveInput) {
        self.at_edge = false;
        self.gap = None;
        let b = &self.body;
        let leaps = matches!(self.species, Species::Centipede | Species::Hopper);
        if input.dir == Vec2::ZERO || b.mode != MoveMode::Walk || !b.grounded || leaps {
            return;
        }
        // (Down is down where it stands: round a ball, the ground curving
        // away ahead is no drop.)
        let f = self.heading_frame(world);
        let way = self.heading(f, input);
        let speed = across(f, b.vel).0;
        let probe = b.pos + way * (RADIUS + 0.35 + speed * 0.12);
        // (Into a warp's end on the way, what's a step ahead is out of the
        // other end: the wall that stops it, or the ground there, looked for
        // there, not straight on behind the end, which may be the wall it
        // hangs on or nothing at all; and how far down that ground may be is
        // reckoned along the way up there, as it'll stand once it's out.)
        let ahead = world.ray_through(b.pos, probe);
        if ahead.hit.is_some() {
            // A wall in the way stops it anyway.
            return;
        }
        let feet = f.rise(b.pos) - HALF - RADIUS;
        let through = ahead.legs.passed() > 0;
        let (probe, there, deepest) = match through {
            false => (probe, f, feet - SAFE_DROP),
            true => {
                let there = Frame::upright(world.pull.up(ahead.at));
                (ahead.at, there, there.rise(ahead.at) - (HALF + RADIUS + SAFE_DROP))
            }
        };
        // (Ground to walk on, not the steep flank under an island's rim.)
        let ground = world.ray(probe, with_rise(there, probe, deepest)).is_some_and(|h| walkable(there, h.normal)) || world.water > deepest;
        // (A drop's way goes to the edge, a step out past it and down: the
        // next three points tell. Lower, round a ball, is lower over its
        // ground.)
        let lower = |p: Vec3| if f.level() { p.y < feet - 1.0 } else { rise_to(world, b.pos, p) < -(HALF + RADIUS) - 1.0 };
        // (Not those past a warp's end on the way: they're elsewhere.)
        let end = self.route.crossing(self.next).map_or(self.route.len(), |(k, _)| k);
        let meant = self.route.get(self.next..end).is_some_and(|r| r.iter().take(3).any(|p| lower(*p)));
        // (Nor's a warp's end lying on the floor a drop, if it's going into
        // it: its way goes in there, or what it's after is seen through it.)
        let into = |world: &CollisionWorld| {
            let pass = world.warps.pass(probe, with_rise(there, probe, deepest));
            let id = pass.map(|p| world.warps.gates()[p.gate as usize].id);
            id.is_some_and(|id| self.seen_through == Some(id) || self.route.crossing(self.next).is_some_and(|(k, g)| g == id && k <= self.next + 3))
        };
        let meant = meant || (!ground && !world.warps.is_empty() && into(world));
        // Somewhere to land across it: on, to jump at the edge (not across
        // what's out of a warp's end: it's elsewhere).
        self.gap = (!ground && !meant && !through && self.can_jump()).then(|| self.landing(world, way, speed)).flatten();
        if !ground && !meant && self.gap.is_none() {
            input.dir = Vec2::ZERO;
            self.at_edge = true;
        }
    }

    /// Now and then: has it been trying to move and got nowhere? Then its
    /// route is dropped, to find another (unless there's something low in
    /// its way it hasn't tried jumping yet: it jumps).
    fn stuck(&mut self) -> bool {
        if self.check > 0.0 {
            return false;
        }
        let stuck = self.effort > 0.6 && self.body.pos.distance(self.progress) < 0.5;
        (self.check, self.effort, self.progress) = (1.0, 0.0, self.body.pos);
        if stuck && self.try_jump() {
            return false;
        }
        if stuck {
            self.route.clear();
            (self.replan, self.by_middle) = (0.0, true);
            self.around.stuck();
        }
        stuck
    }

    /// Stuck, with something low in the way: one jump at it (the next step
    /// jumps). False if it's tried that already (or can't).
    fn try_jump(&mut self) -> bool {
        if !self.blocked_low {
            self.tried_jump = false;
            return false;
        }
        if self.tried_jump || !self.species.jumps() || !self.body.grounded {
            return false;
        }
        self.tried_jump = true;
        self.leap = 0.0;
        true
    }

    /// Where to go with no one to fight: where it's been told to, if
    /// anywhere; after the player, on their side; wandering, otherwise.
    fn idle_goal(&mut self, s: &mut Senses, rng: &mut Rng) -> Option<Vec3> {
        if self.order.is_some() {
            return self.march(s);
        }
        if self.side == Side::Ally { self.keep_up(s) } else { self.wander(s, rng) }
    }

    /// On its way to where it's been told to go ([`Order`]: none, or there
    /// already: staying put): straight there in plain view, else by its
    /// route, as after someone.
    fn march(&mut self, s: &mut Senses) -> Option<Vec3> {
        let o = self.order?;
        let (flat, rise) = apart(s.world, self.body.pos, o.at);
        if flat < o.near && rise.abs() < 2.5 {
            self.route.clear();
            return None;
        }
        let sees = flat < 40.0 && s.world.warps.stop(self.eye(), o.at).is_none() && s.world.clear(self.eye(), o.at);
        let there = Target { who: Who::Player, side: self.side, pos: o.at, head: o.at, vel: Vec3::ZERO, cell: o.cell, species: None, afraid: false, ready: false };
        self.chase(s, &there, sees, flat)
    }

    /// Those it would go for (but those in `struck`) within `reach` of it,
    /// sideways: the first.
    fn in_the_way(&self, s: &Senses, reach: f32) -> Option<Target> {
        let (pos, f) = (self.body.pos, self.body.frame);
        let near = |t: &&Target| {
            let (flat, rise) = across(f, t.pos - pos);
            flat < reach && rise.abs() < 1.8
        };
        let fair = |t: &&Target| self.side.hostile(t.side) && Some(t.who) != s.me && !self.struck.contains(&t.who);
        s.targets.iter().filter(fair).find(near).copied()
    }

    /// Melee, choreographed. Going after `q`, up close or about to be
    /// (where the two will be once a blow's wound up, as they're going), it
    /// winds one up: that shows, and is heard. Then it falls on whoever it
    /// goes for that's within reach in front of it just then, `q` or not,
    /// as it steps into it. A step back or aside in time dodges it; running
    /// past it doesn't, nor does coming at it.
    fn melee(&mut self, s: &mut Senses, q: &Target, cfg: &EnemySettings, dt: f32, out: &mut Outcome) {
        let (pos, f) = (self.body.pos, self.body.frame);
        if let Some(left) = self.blow {
            let to = q.pos - pos;
            if across(f, to).0 > 0.3 {
                self.body.yaw = yaw_in(f, to);
            }
            if left > dt {
                self.blow = Some(left - dt);
                return;
            }
            self.blow = None;
            self.strike(s, cfg, false, out);
            return;
        }
        if self.cooldown > 0.0 {
            return;
        }
        let (wind, reach, ..) = self.blow_of();
        let reach = reach + LUNGE_REACH;
        let near = |d: Vec3| {
            let (flat, rise) = across(f, d);
            flat < reach && rise.abs() < 1.6
        };
        let now = q.pos - pos;
        let then = now + (q.vel - self.body.vel) * wind;
        // (Through the warp it's seen through, if it is.)
        if (near(now) || near(then)) && clear_to(s.world, pos, q.pos, self.via(s.world), false) {
            self.blow = Some(wind);
            out.sound = Some(Sound::WindUp);
            if self.swings() {
                self.arm.raise();
            }
        }
    }

    /// A wound-up blow falls: on the nearest it goes for within reach and
    /// in front of it (and in sight), as it steps into the blow; driven
    /// (`anyone`), on the nearest of anyone there but itself, whatever side
    /// they're on.
    fn strike(&mut self, s: &mut Senses, cfg: &EnemySettings, anyone: bool, out: &mut Outcome) {
        let (pos, f) = (self.body.pos, self.body.frame);
        let ahead = f.turned(self.body.yaw) * Vec3::NEG_Z;
        let (_, reach, damage, rest) = self.blow_of();
        self.cooldown = rest;
        self.since_attack = 0.0;
        self.body.vel += ahead * self.species.lunge();
        out.swung = true;
        // (A sword or a hammer: swung, as the player swings one, and it
        // cuts whoever its blade goes through: [`slash`].)
        if self.swings() {
            self.arm.cut(anyone);
            return;
        }
        let reach = reach + LUNGE_REACH;
        let flat = |t: &Target| f.flat(t.pos - pos);
        // (What it's after where it seems to be, if that's through a warp:
        // the blow lands through it.)
        let via = self.via(s.world);
        let image = via.map(|i| s.world.warps.map(s.world.warps.gates()[i as usize].twin));
        let seen = |t: &Target| match image {
            Some(m) if Some(t.who) == self.quarry => (t.through(m), via),
            _ => (*t, None),
        };
        let hit = s
            .targets
            .iter()
            .map(seen)
            .filter(|(t, _)| (anyone || self.side.hostile(t.side)) && Some(t.who) != s.me && f.rise(t.pos - pos).abs() < 1.6)
            .filter(|(t, _)| flat(t).length() < reach && flat(t).normalize_or(ahead).dot(ahead) > 0.2)
            .min_by(|a, b| flat(&a.0).length().total_cmp(&flat(&b.0).length()));
        if let Some((t, via)) = hit
            && clear_to(s.world, pos, t.pos, via, false)
        {
            out.attack = Some(self.blow_at(t.who, damage * self.strength(cfg), flat(&t).normalize_or(ahead)));
        }
    }

    /// A stalker's legs strike of themselves ([`JAB`]) at whoever it's
    /// against that comes within their reach, with the leg nearest that
    /// way, while it's after someone (or `always`: driven by the player):
    /// nothing to do with what its hands are at, which goes on as it was.
    fn jabs(&mut self, s: &mut Senses, cfg: &EnemySettings, always: bool, dt: f32, out: &mut Outcome) {
        if self.species != Species::Stalker {
            return;
        }
        self.jab_rest -= dt;
        if self.falling || self.limp || self.vehicle.is_some() || self.borne() {
            self.jab = None;
            return;
        }
        let (pos, stance) = (self.body.pos, self.stance());
        // How far short of `at` each leg's reach is, from its hip (as the
        // model has them, near enough), someone's body being so big round.
        let hips = HALF + RADIUS - HIP.1 + self.build.drop();
        let short = |leg: &Leg, at: Vec3| (at - (pos + stance * (leg.way() * HIP.0 - Vec3::Y * hips))).length() - 0.4 - 0.92 * leg.long();
        if let Some(mut jab) = self.jab {
            jab.t += dt;
            let target = s.find(jab.who).filter(|t| self.side.hostile(t.side));
            if !jab.landed {
                jab.at = target.map_or(jab.at, |t| t.pos);
                if jab.t >= JAB.0 {
                    jab.landed = true;
                    let leg = &self.build.legs[jab.leg];
                    if let Some(t) = target.filter(|t| short(leg, t.pos) < 0.15 && s.world.clear(pos, t.pos)) {
                        out.jab = Some(Attack::Melee { who: t.who, damage: JAB.3 * self.strength(cfg), push: (t.pos - pos).normalize_or_zero() * 0.6 });
                    }
                }
            }
            self.jab = (jab.t < JAB.1).then_some(jab);
            if self.jab.is_none() {
                self.jab_rest = JAB.2;
            }
            return;
        }
        if self.jab_rest > 0.0 || !(always || self.hunting()) {
            return;
        }
        let near = s
            .targets
            .iter()
            .filter(|t| Some(t.who) != s.me && self.side.hostile(t.side))
            .filter_map(|t| {
                let way = (stance.inverse() * (t.pos - pos)).normalize_or_zero();
                let leg = (0..self.build.legs.len()).max_by(|a, b| self.build.legs[*a].way().dot(way).total_cmp(&self.build.legs[*b].way().dot(way)))?;
                (short(&self.build.legs[leg], t.pos) < 0.0).then_some((leg, t.who, t.pos))
            })
            .min_by(|a, b| a.2.distance_squared(pos).total_cmp(&b.2.distance_squared(pos)));
        if let Some((leg, who, at)) = near.filter(|n| s.world.clear(pos, n.2)) {
            self.jab = Some(Jab { leg, who, at, t: 0.0, landed: false });
        }
    }

    /// A blow landing on `who` (pushed along `way`): a hammer's throws
    /// them, up and away.
    fn blow_at(&self, who: Who, damage: f32, way: Vec3) -> Attack {
        match self.weapon {
            Weapon::Hammer => Attack::Ram { who, damage, throw: (way + self.body.up() * 0.45).normalize() * HAMMER_THROW },
            _ => Attack::Melee { who, damage, push: way },
        }
    }

    /// A brute: plodding after `quarry` until it has a clear, level run at
    /// it; then stamping, and charging: straight on (it can't turn much),
    /// through whoever's in the way, into the wall if they've stepped aside.
    fn think_brute(&mut self, s: &mut Senses, cfg: &EnemySettings, rng: &mut Rng, quarry: Option<Target>, dt: f32, out: &mut Outcome) {
        let speed = cfg.speed(Species::Brute);
        let (pos, f) = (self.body.pos, self.heading_frame(s.world));
        match self.act {
            Act::Stunned(left) => {
                self.go(s.world, None, speed, dt);
                self.act = if left > dt { Act::Stunned(left - dt) } else { Act::Usual };
            }
            Act::WindUp(left) => {
                let Some(q) = quarry else {
                    self.act = Act::Usual;
                    return;
                };
                let to = q.pos - pos;
                self.body.yaw = yaw_in(f, to);
                self.go(s.world, None, speed, dt);
                self.act = if left > dt {
                    Act::WindUp(left - dt)
                } else {
                    self.struck.clear();
                    out.sound = Some(Sound::Stomp);
                    Act::Charge(f.flat(to).normalize_or(f.out(Vec3::NEG_Z)), CHARGE.1)
                };
            }
            Act::Charge(dir, left) => {
                // Turning a little towards it, no more. (On across its ground
                // as that turns under it, round a ball.)
                let dir = if f.level() { dir } else { f.flat(dir).normalize_or(dir) };
                let want = quarry.map_or(dir, |q| f.flat(q.pos - pos).normalize_or(dir));
                let off = dir.angle_between(want);
                let dir = if off > 1e-3 { dir.lerp(want, (CHARGE.2 * dt / off).min(1.0)).normalize_or(dir) } else { dir };
                // (Through glass.)
                s.world.smash(&[pos, pos + f.up() * 0.6], dir * CHARGE.0, dt, RADIUS + 0.4, 0.0);
                // (Through a warp, on the way that turned it.)
                self.act = Act::Charge(dir, left);
                self.go(s.world, Some(pos + dir * 4.0), CHARGE.0, dt);
                let dir = if let Act::Charge(d, _) = self.act { d } else { dir };
                let moved = across(f, self.body.pos - pos).0;
                if let Some(t) = self.in_the_way(s, Species::Brute.reach()) {
                    self.struck.push(t.who);
                    let throw = (dir + f.up() * 0.45).normalize() * RAM.1;
                    out.attack = Some(Attack::Ram { who: t.who, damage: RAM.0 * self.strength(cfg), throw });
                }
                // Into a wall, it's stunned; at the top of a drop, it pulls
                // up; else it runs its course.
                let walled = CHARGE.1 - left > 0.25 && moved < 0.35 * CHARGE.0 * dt;
                self.act = if self.at_edge {
                    Act::Usual
                } else if walled {
                    out.sound = Some(Sound::Crash);
                    Act::Stunned(STUN)
                } else if left > dt {
                    Act::Charge(dir, left - dt)
                } else {
                    Act::Usual
                };
                if !matches!(self.act, Act::Charge(..)) {
                    self.cooldown = CHARGE_REST;
                    self.body.vel *= 0.3;
                }
            }
            _ => {
                let goal = match quarry {
                    Some(q) => {
                        let to = q.pos - pos;
                        // (A level run: about as high over the same ground.)
                        let (flat, rise) = apart(s.world, pos, q.pos);
                        let run = self.in_the_open() && (CHARGE_FROM.0..CHARGE_FROM.1).contains(&flat) && rise.abs() < 1.5;
                        if run && self.blow.is_none() && self.cooldown <= 0.0 && clear_to(s.world, pos, q.pos, self.via(s.world), false) {
                            self.act = Act::WindUp(WIND_UP);
                            None
                        } else {
                            self.melee(s, &q, cfg, dt, out);
                            if flat < Species::Brute.reach() * 0.75 && rise.abs() < 1.8 {
                                self.body.yaw = yaw_in(f, to);
                                None
                            } else {
                                self.chase(s, &q, self.in_the_open(), flat)
                            }
                        }
                    }
                    None => self.idle_goal(s, rng),
                };
                self.go(s.world, goal, speed, dt);
                self.stuck();
            }
        }
    }

    /// A bomber: straight at `quarry`; near it, the fuse is lit, and it goes
    /// off (still running at it).
    fn think_bomber(&mut self, s: &mut Senses, cfg: &EnemySettings, rng: &mut Rng, quarry: Option<Target>, dt: f32, out: &mut Outcome) {
        let speed = cfg.speed(Species::Bomber);
        let pos = self.body.pos;
        // Thrown: flying until it meets something, or hits someone it's
        // against. It goes off on them, or where it meets something with
        // any of them near enough to be caught in it (nothing in the way);
        // else it drops from a ceiling or a wall, and, down on its feet,
        // carries on.
        if self.lobbed {
            // (Falling as the pull has it where it is, its frame coming
            // round to the way up there as a body's does in the air.)
            let up = s.world.pull.up(pos);
            if s.world.pull.level() {
                self.body.vel.y -= player::gee() * dt;
            } else {
                self.body.vel += s.world.pull.accel(pos) * dt;
                player::keep_upright(&mut self.body, s.world, 0.0, dt);
            }
            let next = pos + self.body.vel * dt;
            // (Where there are warps, it goes through one by its own middle,
            // where it's seen to go in, not by the body's, which is higher,
            // and comes down where its own middle is over the ground; so
            // thrown into the top of an end on a wall, it goes in, not over
            // the end into the wall.)
            let mid = if s.world.warps.is_empty() { pos } else { Species::Bomber.shape_along(pos, up, false).0 };
            let (mid_next, over) = (next + (mid - pos), pos - mid);
            // (Its foot as far below its middle as a creature's own; and
            // the whole of it swept on its way, so going up it meets a
            // ceiling rather than passing through.)
            let landed = s.world.ray(mid, next - up * (HALF + RADIUS)).is_some();
            let met = landed || swept_into(s.world, Species::Bomber, pos, next);
            let side = self.side;
            let mut foes = s.targets.iter().filter(|t| t.side != side && side.hostile(t.side));
            let hit = foes.clone().any(|t| t.pos.distance(next) < 1.1);
            let near = met && foes.any(|t| t.pos.distance(pos) < BOMB.0 && s.world.clear(pos, t.pos));
            if hit || near {
                self.die(0.12);
                self.burst = true;
                out.attack = Some(Attack::Burst);
            } else if landed {
                self.lobbed = false;
            } else if met {
                self.body.vel = up * self.body.vel.dot(up).min(0.0);
            } else {
                // (Into a warp on the way: on out of the other end.)
                match s.world.warps.pass(mid, mid_next) {
                    Some(pass) => {
                        send_through(&mut self.body, &pass, mid_next, true);
                        self.body.pos += pass.dir(over);
                    }
                    None => self.body.pos = next,
                }
                self.moved(&s.world.warps);
            }
            return;
        }
        if let Act::Fuse(left) = self.act {
            self.go(s.world, quarry.map(|q| q.pos), speed * 0.6, dt);
            if left > dt {
                self.act = Act::Fuse(left - dt);
            } else {
                self.die(0.12);
                self.burst = true;
                out.attack = Some(Attack::Burst);
            }
            return;
        }
        let goal = match quarry {
            Some(q) => {
                let to = q.pos - pos;
                if self.in_the_open() && to.length() < FUSE.0 {
                    self.act = Act::Fuse(FUSE.1);
                    out.sound = Some(Sound::Fuse);
                }
                self.chase(s, &q, self.in_the_open(), across(self.heading_frame(s.world), to).0)
            }
            None => self.idle_goal(s, rng),
        };
        self.go(s.world, goal, speed, dt);
        self.stuck();
    }

    /// A spitter: creeping about until `quarry` is in range, then staying
    /// put and lobbing globs at it: high, over whatever's between, under an
    /// open sky; flat, and only at what it sees, under a roof.
    fn think_spitter(&mut self, s: &mut Senses, cfg: &EnemySettings, rng: &mut Rng, quarry: Option<Target>, dt: f32, out: &mut Outcome) {
        let speed = cfg.speed(Species::Spitter);
        let pos = self.body.pos;
        self.pose = (self.pose - dt / 0.5).max(0.0);
        self.aim = None;
        let Some(q) = quarry.filter(|q| q.pos.distance(pos) < SPIT.0 && (self.sees || s.open_sky)) else {
            let goal = match quarry {
                Some(q) => self.chase(s, &q, self.in_the_open(), across(self.heading_frame(s.world), q.pos - pos).0),
                None => self.idle_goal(s, rng),
            };
            self.go(s.world, goal, speed, dt);
            self.stuck();
            self.cooldown = self.cooldown.max(DRAW);
            return;
        };
        let to = q.pos - pos;
        self.body.yaw = yaw_in(self.heading_frame(s.world), to);
        self.go(s.world, None, speed, dt);
        self.aim = Some(q.pos);
        if self.cooldown > 0.0 {
            return;
        }
        // From its mouth, to land where it will be by then (less surely if
        // it can't be seen): at its feet, scattered across its ground.
        let from = self.eye() + self.body.up() * 0.2;
        let flat = apart(s.world, pos, q.pos).0;
        // (Flat, through a warp that turns which way is down.)
        let high = s.open_sky && !self.seen_turned(s.world);
        let time = if high { (flat / LOB.0).clamp(LOB.1, LOB.2) } else { (flat / 20.0).clamp(0.3, 0.9) };
        let off = if self.sees { 0.5 } else { 2.0 };
        let there = Frame::upright(s.world.pull.up(q.pos));
        let feet = q.pos - there.up() * (HALF + RADIUS - 0.1);
        let at = feet + q.vel * (time * 0.6) + there.out(Vec3::new(rand(rng, -off, off), 0.0, rand(rng, -off, off)));
        self.cooldown = SPIT.1 * rand(rng, 0.85, 1.15);
        self.since_attack = 0.0;
        self.pose = 1.0;
        out.sound = Some(Sound::Spit);
        let vel = lob_in(s.world, from, at, explosives::GLOB.0, time);
        out.attack = Some(Attack::Shell { kind: ShellKind::Glob, from, vel, damage: SPIT.2 * self.strength(cfg) });
    }

    /// A hopper's leap done: down on the ground, or into water (coming
    /// down: one begun afloat is in the water yet as it starts). Still in
    /// the air, it goes on as it was going (the water it left takes that
    /// from a body: [`Player::coast`]).
    fn leap_over(&mut self) -> bool {
        let b = &mut self.body;
        let done = b.grounded || (b.swimming && b.frame.rise(b.vel) <= 0.0);
        b.coast |= !done;
        done
    }

    /// A hopper: it goes only in leaps. On the ground it waits a moment,
    /// crouches, and is off: at `quarry` if it's within a leap (over a wall,
    /// under an open sky), else along the way to it; in the air it comes
    /// down on whoever it's after.
    fn think_hopper(&mut self, s: &mut Senses, cfg: &EnemySettings, rng: &mut Rng, quarry: Option<Target>, dt: f32, out: &mut Outcome) {
        let reach = LEAP * cfg.speed(Species::Hopper);
        let still = PlayerSettings::default();
        self.step_body(s.world, &still, MoveInput::default(), dt);
        // (Gone through a warp, leaping: what it's after is where it is from
        // there.)
        let quarry = match self.moved(&s.world.warps) {
            Some(m) => quarry.map(|q| q.through(m)),
            None => quarry,
        };
        let pos = self.body.pos;
        match self.act {
            Act::Leap => {
                if let Some(t) = self.in_the_way(s, Species::Hopper.reach()) {
                    self.struck.push(t.who);
                    let f = self.body.frame;
                    let along = f.flat(self.body.vel).normalize_or_zero();
                    let throw = along * 5.0 + f.up() * 2.0;
                    out.attack = Some(Attack::Ram { who: t.who, damage: POUNCE * self.strength(cfg), throw });
                }
                if self.leap_over() {
                    self.act = Act::Usual;
                    let rest = if quarry.is_some() { HOP_REST.0 } else { HOP_REST.1 };
                    self.rest = rand(rng, rest.0, rest.1);
                    self.body.vel = Vec3::ZERO;
                }
            }
            Act::Crouch(left) => {
                let Some(goal) = self.aim else {
                    self.act = Act::Usual;
                    return;
                };
                let to = goal - pos;
                let flat = apart(s.world, pos, goal).0;
                self.body.yaw = yaw_in(self.heading_frame(s.world), to);
                if left > dt {
                    self.act = Act::Crouch(left - dt);
                    return;
                }
                // Off: as far as a leap goes that way, no further than there
                // (over the ground, round a ball).
                let far = flat.min(reach);
                let land = along_ground(s.world, pos, goal, far);
                self.body.vel = lob_in(s.world, pos, land, gee(), 0.45 + far / 14.0);
                (self.body.grounded, self.body.coast) = (false, true);
                self.struck.clear();
                (self.act, self.aim) = (Act::Leap, None);
                out.sound = Some(Sound::Leap);
            }
            _ => {
                // (Afloat, it leaps as from the ground: out of the water, if
                // the bank's within a leap, or on across it.)
                let afloat = self.body.swimming;
                if self.rest > 0.0 || !(self.body.grounded || afloat) {
                    return;
                }
                let goal = match quarry {
                    Some(q) => {
                        let flat = apart(s.world, pos, q.pos).0;
                        // Within a leap, straight at it (where it will be).
                        match flat < reach && (self.in_the_open() || s.open_sky) {
                            true => Some(q.pos + q.vel * 0.4),
                            false => self.chase(s, &q, self.in_the_open(), flat),
                        }
                    }
                    None => self.idle_goal(s, rng),
                };
                // (With nowhere to be, it doesn't stay in the water: off
                // towards where it was last on its feet, or any way at all.)
                let goal = goal.or_else(|| {
                    let any = self.body.frame.out(Quat::from_rotation_y(rand(rng, 0.0, TAU)) * Vec3::NEG_Z) * reach;
                    afloat.then(|| self.cell.map_or(pos + any, |c| s.level.cell_floor(c)))
                });
                match goal {
                    Some(goal) => (self.act, self.aim) = (Act::Crouch(CROUCH), Some(goal)),
                    None => self.rest = 0.5,
                }
            }
        }
    }

    /// Whether the player's looking at it: its head in view and not too far
    /// off, and it or its feet in sight.
    fn watched(&self, s: &mut Senses) -> bool {
        let (pos, head) = (self.body.pos, self.eye());
        let Some((eye, dir, cos)) = s.watch else { return false };
        let in_view = |at: Vec3| {
            let to = at - eye;
            to.length() < 90.0 && to.normalize_or(dir).dot(dir) > cos
        };
        if s.world.warps.is_empty() {
            return in_view(head) && (s.world.clear_past_glass(eye, head) || s.world.clear_past_glass(eye, pos));
        }
        // (Looked at through a warp, it's looked at; not with one between,
        // showing what's through it instead.)
        sighted(s.world, eye, head, in_view).is_some() || sighted(s.world, eye, pos, in_view).is_some()
    }

    /// A statue lying limp: stone while the player's looking at it (as hard
    /// to hurt, and it doesn't get up), not when they aren't.
    pub fn lie_watched(&mut self, s: &mut Senses) {
        if self.species == Species::Statue && self.alive() {
            self.act = if self.watched(s) { Act::Stone } else { Act::Usual };
        }
    }

    /// Stone (a statue being watched).
    pub fn stone(&self) -> bool {
        self.act == Act::Stone
    }

    /// A statue: stone while the player's looking at it; when they aren't,
    /// quickly after `quarry`, and a heavy blow when it gets there.
    fn think_statue(&mut self, s: &mut Senses, cfg: &EnemySettings, quarry: Option<Target>, dt: f32, out: &mut Outcome) {
        let speed = cfg.speed(Species::Statue);
        let pos = self.body.pos;
        if self.watched(s) {
            // (It still falls, if there's nothing under it.)
            self.act = Act::Stone;
            player::step(&mut self.body, s.world, &PlayerSettings::default(), MoveInput::default(), dt);
            self.moved(&s.world.warps);
            return;
        }
        self.act = Act::Usual;
        let goal = match quarry {
            Some(q) => {
                let to = q.pos - pos;
                let f = self.heading_frame(s.world);
                let (flat, rise) = across(f, to);
                // Reaching for it, close to.
                self.pose = if to.length() < 7.0 { 1.0 } else { 0.0 };
                self.melee(s, &q, cfg, dt, out);
                if flat < Species::Statue.reach() * 0.75 && rise.abs() < 1.6 {
                    self.body.yaw = yaw_in(f, to);
                    None
                } else {
                    self.chase(s, &q, self.in_the_open(), flat)
                }
            }
            None => {
                self.pose = 0.0;
                if self.order.is_some() {
                    self.march(s)
                } else if self.side == Side::Ally {
                    self.keep_up(s)
                } else {
                    None
                }
            }
        };
        if self.go(s.world, goal, speed, dt) && self.noise <= 0.0 {
            self.noise = 0.6;
            out.sound = Some(Sound::Scrape);
        }
        self.stuck();
    }

    /// The wildlife: ambling about (sheep near the other sheep), stopping
    /// to graze or peck; taking fright at anyone too near, or coming fast,
    /// or at another of its kind that has: a turtle into its shell, a sheep
    /// off the other way, a pigeon into the air and away to somewhere else.
    fn live_wild(&mut self, s: &mut Senses, cfg: &EnemySettings, rng: &mut Rng, dt: f32, out: &mut Outcome) {
        let species = self.species;
        let speed = cfg.speed(species);
        let pos = self.body.pos;
        let near = FRIGHT[(species as usize - Species::Turtle as usize).min(2)];
        if self.look <= 0.0 {
            self.look = rand(rng, 0.15, 0.3);
            let others = s.targets.iter().filter(|t| Some(t.who) != s.me);
            let fright = others.filter_map(|t| {
                let d = t.pos.distance(pos);
                match t.side {
                    // One of its own, afraid: off the way that one's going.
                    Side::Neutral => (species != Species::Turtle && t.species == Some(species) && t.afraid && d < 7.0)
                        .then(|| pos - t.vel.normalize_or(Vec3::X) * 4.0),
                    _ => (d < near || (d < 2.0 * near && t.vel.length() > 3.5)).then_some(t.pos),
                }
            });
            if let Some(from) = fright.min_by(|a, b| a.distance(pos).total_cmp(&b.distance(pos))) {
                let was = self.afraid() || matches!(self.act, Act::Flight(_));
                self.startle(from);
                if !was {
                    out.sound = Some(match species {
                        Species::Turtle => Sound::Shell,
                        Species::Sheep => Sound::Baa,
                        _ => Sound::Flap,
                    });
                }
            }
        }
        match (species, self.act) {
            (Species::Turtle, Act::Shell(left)) => {
                self.go(s.world, None, speed, dt);
                // (Put in it for good by whoever was driving it: out in a while.)
                let left = left.min(IN_SHELL.1);
                self.act = if left > dt { Act::Shell(left - dt) } else { Act::Usual };
                self.route.clear();
            }
            (Species::Sheep, Act::Flee(from, left)) => {
                // Away from it, round whatever's in the way (across its
                // ground).
                let f = self.heading_frame(s.world);
                let away = f.flat(pos - from).normalize_or(f.out(Vec3::X));
                let ways = [0.0f32, 0.7, -0.7, 1.4, -1.4].map(|a| about_up(f, a) * away);
                let way = ways.into_iter().find(|w| s.world.clear(pos, pos + *w * 1.6)).unwrap_or(away);
                self.go(s.world, Some(pos + way * 4.0), speed * 4.0, dt);
                // (Through a warp, from where the fright is from there.)
                let from = if let Act::Flee(from, _) = self.act { from } else { from };
                self.act = if left > dt { Act::Flee(from, left - dt) } else { Act::Usual };
                self.route.clear();
                self.pose = 0.0;
            }
            (Species::Pigeon, Act::Flee(from, _)) => {
                // Up and off, to come down somewhere else.
                (self.body.mode, self.body.grounded) = (MoveMode::Fly, false);
                let f = self.body.frame;
                self.body.vel = with_rise(f, self.body.vel, f.rise(self.body.vel).max(3.0));
                self.act = Act::Flight(self.perch(s, rng, from));
                (self.check, self.effort, self.progress) = (1.0, 0.0, pos);
            }
            (Species::Pigeon, Act::Usual) if self.body.mode == MoveMode::Fly => {
                // Left in the air by whoever was driving it: down somewhere.
                self.act = Act::Flight(self.perch(s, rng, pos));
                (self.check, self.effort, self.progress) = (1.0, 0.0, pos);
            }
            (Species::Pigeon, Act::Flight(to)) => {
                // High over it, then down onto it.
                let d = to - pos;
                let flat = across(self.body.frame, d).0;
                let high = if s.open_sky { 5.0 } else { 0.5 };
                let goal = if flat > 3.0 { to + s.world.pull.up(to) * high } else { to };
                self.go(s.world, Some(goal), speed, dt);
                if d.length() < 0.7 || self.stuck() {
                    (self.body.mode, self.act) = (MoveMode::Walk, Act::Usual);
                    self.rest = rand(rng, 0.5, 2.0);
                    self.route.clear();
                }
            }
            _ => {
                self.act = Act::Usual;
                let goal = self.amble(s, rng);
                // (A pigeon walks, slowly: it flies when it's in a hurry.)
                let pace = if species == Species::Pigeon { PIGEON_WALK } else { speed };
                self.go(s.world, goal, pace, dt);
                // Head down between walks.
                self.pose = if goal.is_none() { 1.0 } else { 0.0 };
                if self.noise <= 0.0 {
                    self.noise = rand(rng, 8.0, 25.0);
                    out.sound = match species {
                        Species::Sheep => Some(Sound::Baa),
                        Species::Pigeon => Some(Sound::Coo),
                        _ => None,
                    };
                }
            }
        }
    }

    /// Wildlife's next few steps (none: staying where it is for now): some
    /// way that's clear, with ground to stand on; sheep and pigeons towards
    /// the others of their kind, when they've strayed.
    fn amble(&mut self, s: &mut Senses, rng: &mut Rng) -> Option<Vec3> {
        if let Some(p) = self.next_point() {
            return Some(p);
        }
        if !self.route.is_empty() {
            self.route.clear();
            self.rest = rand(rng, 2.0, 7.0);
        }
        if self.rest > 0.0 {
            return None;
        }
        let (pos, f) = (self.body.pos, self.heading_frame(s.world));
        let fellows = s.targets.iter().filter(|t| t.species == Some(self.species) && Some(t.who) != s.me && t.pos.distance(pos) < 14.0);
        let (sum, n) = fellows.fold((Vec3::ZERO, 0.0), |(sum, n), t| (sum + t.pos, n + 1.0));
        let home = (n > 0.0 && self.species != Species::Turtle).then(|| f.flat(sum / n - pos).clamp_length_max(3.0));
        // (Across its own ground, and down to ground under there.)
        for _ in 0..4 {
            let a = rand(rng, 0.0, TAU);
            let way = f.out(Vec3::new(a.cos(), 0.0, a.sin())) * rand(rng, 1.0, 3.5) + home.unwrap_or(Vec3::ZERO) * 0.6;
            let to = pos + way;
            if s.world.clear(pos, to) && s.world.ray(to, to - f.up() * 2.5).is_some() {
                (self.route, self.next) = (Route::from(vec![to]), 0);
                return self.next_point();
            }
        }
        self.rest = 1.0;
        None
    }

    /// Where a pigeon frightened from `from` flies to: the middle of a cell
    /// some way off (the furthest from the fright of a few picked at
    /// random), standing height above its floor.
    fn perch(&self, s: &mut Senses, rng: &mut Rng, from: Vec3) -> Vec3 {
        let pos = self.body.pos;
        let cells = match (s.open_sky, self.cell) {
            (true, _) => s.level.cells_near(pos, 30.0),
            (false, Some(cell)) => s.level.neighbours(cell, self.species.girth()),
            (false, None) => Vec::new(),
        };
        let spot = |c: u32, rng: &mut Rng| {
            let eye = s.level.cell_eye(c);
            let there = Frame::upright(s.level.up(eye));
            eye - there.up() * player::EYE + there.out(Vec3::new(rand(rng, -1.0, 1.0), 0.0, rand(rng, -1.0, 1.0)))
        };
        let picks = (0..if cells.is_empty() { 0 } else { 5 }).map(|_| spot(cells[rng.below(cells.len())], rng));
        let best = picks.max_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
        best.unwrap_or(pos + (pos - from).normalize_or(Vec3::X) * 6.0)
    }

    /// Shoot or throw at `q`, if there's a clear shot. Driven (`driven`, `q`
    /// where the crosshair points), always, but for want of energy balls:
    /// a shot goes from the muzzle to there whatever's in the way, and a
    /// throw that can't reach it goes that way as far as it can
    /// ([`throw_toward`]).
    fn fire(&mut self, world: &mut CollisionWorld, q: &Target, cfg: &EnemySettings, rng: &mut Rng, driven: bool) -> Option<Attack> {
        // (Thrown at `to` this fast, falling so: as far as it goes, driven.
        // Falling along the way down where it stands, which is near enough
        // over the ways things are thrown.)
        let f = self.body.frame;
        // (At what's seen through a warp, through it: straight there, if the
        // warp turns which way is down, so that an arc would bend another
        // way once through it.)
        let via = if driven { None } else { self.via(world) };
        let turns = !driven && self.seen_turned(world);
        // (From a seat: only where there's a way out of the vehicle for it,
        // with at most a pane of its glass in the way, which the first shot
        // breaks. The rest of what it's in would only take the shot.)
        if self.vehicle.is_some() && !driven {
            let seat = world.inside.clone();
            if world.shell_ray(&seat, self.eye(), q.pos).is_some_and(|h| !h.glass) {
                return None;
            }
        }
        let throw = |from: Vec3, to: Vec3, speed: f32, gravity: f32| match turns {
            true => Some((to - from).normalize_or(f.out(Vec3::NEG_Z)) * speed),
            false => aim_throw_in(f, from, to, q.vel, speed, gravity).or_else(|| driven.then(|| throw_toward_in(f, from, to, speed))),
        };
        // (Their feet, aimed at: below their middles, as the way up is there.)
        let below = world.pull.up(q.pos) * 0.6;
        let strength = self.strength(cfg);
        let (attack, period) = match self.weapon {
            Weapon::Gun | Weapon::Shotgun | Weapon::Smg | Weapon::Rail => {
                let (damage, period, spread) = match self.weapon {
                    Weapon::Gun => (GUN_DAMAGE, GUN_PERIOD, SPREAD),
                    // (Its pellets scatter of themselves.)
                    Weapon::Shotgun => (SHOTGUN.0, SHOTGUN.1, SPREAD),
                    Weapon::Smg => (SMG.0, SMG.1, SMG.2),
                    _ => (RAIL.0, RAIL.1, RAIL.2),
                };
                let from = self.muzzle(q.pos);
                // (Through glass, which the shot breaks; through the warp it's
                // seen through.)
                if !driven && !clear_to(world, from, q.pos, via, true) {
                    return None;
                }
                let dir = wobble((q.pos - from).normalize_or(Vec3::NEG_Z), spread, rng);
                (Attack::Shot { from, dir, damage: damage * strength, weapon: self.weapon }, period)
            }
            Weapon::Rocket => {
                // At its feet, where it will be (driven, at the crosshair).
                let from = self.muzzle(q.pos);
                let at = if driven { q.pos } else { q.pos + q.vel * (0.7 * from.distance(q.pos) / ROCKET.2) - below };
                if !driven && !clear_to(world, from, q.pos, via, true) {
                    return None;
                }
                let vel = wobble((at - from).normalize_or(Vec3::NEG_Z), SPREAD, rng) * ROCKET.2;
                (Attack::Shell { kind: ShellKind::Rocket, from, vel, damage: ROCKET.0 * strength }, ROCKET.1)
            }
            Weapon::Grenade => {
                let from = self.hand(q.pos);
                let at = if driven { q.pos } else { q.pos - below };
                let vel = throw(from, at, GRENADE.2, explosives::GRENADE.1)?;
                let vel = wobble(vel / GRENADE.2, SPREAD, rng) * GRENADE.2;
                (Attack::Shell { kind: ShellKind::Grenade, from, vel, damage: GRENADE.0 * strength }, GRENADE.1)
            }
            Weapon::Javelin => {
                let origin = self.hand(q.pos);
                let vel = throw(origin, q.pos, THROW_SPEED, THROW_GRAVITY)?;
                let vel = wobble(vel / THROW_SPEED, SPREAD, rng) * THROW_SPEED;
                let throw = Throw { origin, vel, gravity: THROW_GRAVITY };
                (Attack::Throw { throw, damage: JAVELIN_DAMAGE * strength }, JAVELIN_PERIOD)
            }
            Weapon::Energy => {
                // The ball going round nearest that way, at where it will be
                // (they go round it in its frame).
                let pos = self.body.pos;
                let from = match f.level() {
                    true => energy::throw_from(self.species, pos, q.pos),
                    false => pos + f.out(energy::throw_from(self.species, Vec3::ZERO, f.local(q.pos - pos))),
                };
                let at = q.pos + q.vel * (from.distance(q.pos) / BALL_SPEED);
                if (!driven && !clear_to(world, from, q.pos, via, true)) || !self.reserve.take() {
                    return None;
                }
                let vel = wobble((at - from).normalize_or(Vec3::NEG_Z), SPREAD, rng) * BALL_SPEED;
                (Attack::Ball { from, vel, damage: BALL_DAMAGE * strength }, BALL_PERIOD)
            }
            Weapon::Bow => {
                // Leading it, as an arrow falls.
                let from = self.hand(q.pos);
                let vel = throw(from, q.pos, BOW.2, crate::bow::FALL)?;
                let vel = wobble(vel / BOW.2, SPREAD, rng) * BOW.2;
                (Attack::Arrow { from, vel, damage: BOW.0 * strength }, BOW.1)
            }
            Weapon::Empty | Weapon::Gravity | Weapon::Sword | Weapon::Hammer | Weapon::Chain | Weapon::Charges | Weapon::Spawner => return None,
        };
        self.cooldown = period * rand(rng, 0.85, 1.15);
        self.since_attack = 0.0;
        Some(attack)
    }

    /// Where what it shoots or throws at `target` from a vehicle's seat
    /// leaves it: a little out from its eye, that way.
    fn out_of_seat(&self, target: Vec3) -> Vec3 {
        let eye = self.eye();
        eye + (target - eye).normalize_or_zero() * 0.3
    }

    /// Where its gun's muzzle is, held up at `target`.
    pub fn muzzle(&self, target: Vec3) -> Vec3 {
        let (f, yaw) = (self.body.frame, self.body.yaw);
        // (From a vehicle's seat: brought up to its eye, to shoot out over
        // the door, whichever way that is.)
        if self.vehicle.is_some() {
            return self.out_of_seat(target);
        }
        match self.species {
            Species::Walker => models::walker_muzzle(self.body.pos, f.turned(yaw), target, self.weapon),
            Species::Stalker => {
                let turn = self.stance() * Quat::from_rotation_y(self.twist(target));
                models::walker_muzzle(self.middle() + turn * models::stalker_arms(self.build.plan), turn, target, self.weapon)
            }
            species => models::float_muzzle(self.body.pos, f.0, models::float_hold(species, yaw), target, self.weapon),
        }
    }

    /// Where it holds a javelin to throw at `target`.
    fn hand(&self, target: Vec3) -> Vec3 {
        let (f, yaw) = (self.body.frame, self.body.yaw);
        if self.vehicle.is_some() {
            return self.out_of_seat(target);
        }
        match self.species {
            Species::Walker => models::walker_hand(self.body.pos, f.turned(yaw), target),
            Species::Stalker => {
                let turn = self.stance() * Quat::from_rotation_y(self.twist(target));
                models::walker_hand(self.middle() + turn * models::stalker_arms(self.build.plan), turn, target)
            }
            species => self.body.pos + f.out(models::float_hold(species, yaw)),
        }
    }

    /// A ghost's way about what it's after (`to` it), keeping its distance:
    /// backing off when it's too near, else circling it, whichever way is
    /// clear of walls (and not into `player`, if given) nearest that. As
    /// input, facing it.
    fn kite(&mut self, world: &mut CollisionWorld, to: Vec3, player: Option<Vec3>) -> Vec2 {
        // (All of it in its own frame: across its ground.)
        let f = self.body.frame;
        let to = f.local(to);
        let toward = Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::NEG_Z);
        let around = Vec3::new(-toward.z, 0.0, toward.x) * self.circle;
        let want = if Vec2::new(to.x, to.z).length() < KITE.0 { (around * 0.5 - toward).normalize() } else { around };
        let from = self.body.pos;
        let room = |at: Vec3| player.is_none_or(|p| at.distance(p) > 2.5 || at.distance(p) > from.distance(p));
        let clear = [0.0f32, 0.6, -0.6, 1.2, -1.2, 1.8, -1.8, 2.4, -2.4]
            .into_iter()
            .map(|a| Quat::from_rotation_y(a * self.circle) * want)
            .find(|way| room(from + f.out(*way) * 1.5) && world.clear(from, from + f.out(*way) * 1.5));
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
            Species::Fly => t.head - s.world.pull.up(t.head) * 0.3,
            _ => t.pos,
        };
        // (Seen, but well above or below, across a drop say, or seen while
        // falling past them: no going straight there on foot. Round a ball,
        // as high over it as it is: level with it.)
        let level = self.body.mode != MoveMode::Walk || (self.body.grounded && rise_to(s.world, self.body.pos, t.pos).abs() < 1.5);
        // Going straight at it, it came to an edge (it's across a gap, or
        // the straight way cuts a corner over a drop), or, in or on a
        // building, there's something low in the way it sees over (the rail
        // round a stairwell): by its route for a while instead.
        let building = self.body.mode == MoveMode::Walk && [self.cell, t.cell].into_iter().flatten().any(|c| s.level.indoor(c));
        if sees && level && (self.at_edge || !self.ground_toward(s.world, t.pos) || (building && !s.world.clear(self.body.pos, t.pos))) {
            self.detour = DETOUR;
        }
        if sees && level && self.detour <= 0.0 {
            self.climb = 0.0;
            self.route.clear();
            return Some(face);
        }
        // (Not after someone under a roof: by the routes in to them.)
        let roofed = t.cell.is_some_and(|c| s.level.covered(c));
        if self.species == Species::Fly && s.open_sky && !roofed && self.climb < 30.0 {
            // Over whatever is in the way: up above them, then down.
            if flat < 1.5 {
                return Some(face);
            }
            if s.world.pull.level() {
                let high = (t.pos.y + 3.0 + self.climb).max(self.body.pos.y);
                return Some(Vec3::new(t.pos.x, high, t.pos.z));
            }
            // (Over them along the way up there, no lower than it is now.)
            let high = (3.0 + self.climb).max(rise_to(s.world, t.pos, self.body.pos));
            return Some(t.pos + s.world.pull.up(t.pos) * high);
        }
        // Through the maze to their cell (not while in the air from a jump,
        // or falling: off a drop, it holds its course for where it lands).
        let aloft = self.body.mode == MoveMode::Walk && !self.body.grounded && !self.route.is_empty();
        if (self.replan <= 0.0 || self.route.is_empty()) && self.leaping.is_none() && !aloft {
            self.replan = 1.0;
            self.route.clear();
            self.next = 0;
            if let (Some(from), Some(to)) = (self.cell, t.cell) {
                let path = s.level.path_for(from, to, self.species.girth());
                self.plan(s, &path);
                // In the same cell, but not on ground it can walk straight
                // over to them on (out along a path from an island): along
                // the way out of it they're on.
                if from == to && !self.ground_toward(s.world, t.pos)
                    && let Some(nb) = s.level.neighbours(to, self.species.girth()).into_iter().min_by(|a, b| {
                        let off = |nb: &u32| along_way(&s.level.route_points(&[to, *nb]), t.pos);
                        off(a).total_cmp(&off(b))
                    })
                    && along_way(&s.level.route_points(&[to, nb]), t.pos) < 2.0
                {
                    self.plan(s, &[to, nb]);
                }
            }
        }
        self.next_point().or(Some(t.pos))
    }

    /// Walking straight towards `to`, ground underfoot all the way over the
    /// next few metres, rising or no more than a little lower (no ledge down
    /// onto a narrow path, no corner cut over a drop). Walkers only; anyone
    /// else, always. (Where up isn't the same everywhere, only to someone
    /// on the same ground: see [`Brain::ground_over_toward`].)
    fn ground_toward(&self, world: &mut CollisionWorld, to: Vec3) -> bool {
        self.ground_toward_on(world, to, true)
    }

    /// [`Brain::ground_toward`] a point of its way, which may go on onto
    /// other ground (from a ball up onto a beam's foot, or off its other end
    /// onto the next ball).
    fn way_toward(&self, world: &mut CollisionWorld, to: Vec3) -> bool {
        self.ground_toward_on(world, to, false)
    }

    /// [`Brain::ground_toward`], to `to` on the same ground only, if
    /// `same`, where up isn't the same everywhere.
    fn ground_toward_on(&self, world: &mut CollisionWorld, to: Vec3, same: bool) -> bool {
        let b = &self.body;
        if b.mode != MoveMode::Walk {
            return true;
        }
        if !world.pull.level() {
            return self.ground_over_toward(world, to, same);
        }
        let feet = b.pos.y - HALF - RADIUS;
        let flat = Vec2::new(to.x - b.pos.x, to.z - b.pos.z);
        let (dist, way) = (flat.length(), flat.normalize_or_zero());
        // (As far as a warp's end on the way, if there's one: going at
        // what's seen through it, what's under the way beyond is elsewhere.)
        let dist = world.warps.stop(b.pos, to).map_or(dist, |t| dist * t);
        (1..=6).map(|k| k as f32).take_while(|d| *d < dist).all(|d| {
            let p = Vec2::new(b.pos.x, b.pos.z) + way * d;
            let (top, bottom) = (Vec3::new(p.x, feet + 0.8 + d, p.y), Vec3::new(p.x, feet - 1.2, p.y));
            world.ray(top, bottom).is_some_and(|h| walkable(Frame::LEVEL, h.normal)) || world.water > bottom.y
        })
    }

    /// [`Brain::ground_toward`] where up isn't the same everywhere: `to` on
    /// the same ground, if `same` (not on a beam, nor on another planetoid
    /// across a gap); and a metre at a time over it towards there, each
    /// step as high over it as where it stands and looked down at along the
    /// way up there (round a ball, the ground curving away under the
    /// straight way there is no drop), the ground found no more than a
    /// little lower than that, or higher, and each step getting it on
    /// towards there (not round under it, it being well round the far
    /// side).
    fn ground_over_toward(&self, world: &mut CollisionWorld, to: Vec3, same: bool) -> bool {
        let b = &self.body;
        let pull = world.pull.at(b.pos);
        if same && world.pull.at(to).mass != pull.mass {
            return false;
        }
        let mut f = player::upright(b, world);
        let dist = across(f, to - b.pos).0;
        let dist = world.warps.stop(b.pos, to).map_or(dist, |t| dist * t);
        let mut at = b.pos;
        for d in (1..=6).map(|k| k as f32).take_while(|d| *d < dist) {
            let Some(way) = f.flat(to - at).try_normalize() else { break };
            let there = world.pull.at(at + way);
            let next = at + way - there.up * (there.height - pull.height);
            if to.distance(next) > to.distance(at) - 0.5 {
                return false;
            }
            at = next;
            f.snap(there.up);
            let feet = at - f.up() * (HALF + RADIUS);
            let (top, bottom) = (feet + f.up() * (0.8 + d), feet - f.up() * 1.2);
            if !world.ray(top, bottom).is_some_and(|h| walkable(f, h.normal)) {
                return false;
            }
        }
        true
    }

    /// The route along `path` (cells, from the one it's in): from where it
    /// stands to the way out of its cell, not back to the cell's middle
    /// first, unless that's off an edge (an island's rim curving between
    /// where it came on and where it goes off), or there's something in the
    /// way and the middle's close by (the rail round a stairwell it's coming
    /// up), or it got nowhere on its last route; and not back to points
    /// it's already past.
    fn plan(&mut self, s: &mut Senses, path: &[u32]) {
        // (Lifted along the way up at each point.)
        let lift = self.lift(s);
        let field = &s.world.pull;
        let lifted = |p: Vec3| p + field.up(p) * lift;
        // (Through warps, if that's the way: where it comes out of each.)
        let (points, through) = s.level.route_through(path, self.species.girth());
        self.route = Route { points: points.iter().skip(1).map(|p| lifted(*p)).collect(), through: through.into_iter().map(|(k, id)| (k - 1, id)).collect() };
        let middle = points.first().map(|p| lifted(*p));
        self.next = 0;
        self.skip_passed();
        if self.next == 0
            && let (Some(&first), Some(middle)) = (self.route.first(), middle)
            && (std::mem::take(&mut self.by_middle)
                || !self.way_toward(s.world, first)
                || (points[0].distance(self.body.pos) < 3.0 && !s.world.clear(self.body.pos, first)))
        {
            self.route.insert(0, middle);
        }
    }

    /// A fresh route may start behind it, at points it's already gone past
    /// (stepping off a drop's edge, the point on the edge it walked over):
    /// on from the first it isn't past yet, along the way to the next one
    /// (on that stretch of it, not off to one side).
    fn skip_passed(&mut self) {
        // (Across its own ground: the world's x and z, in a level world.)
        let f = self.body.frame;
        let flat = |p: Vec3| f.local(p).xz();
        let at = flat(self.body.pos);
        // (Not past a warp's end: what's beyond is elsewhere.)
        while !self.route.enters_warp(self.next)
            && let (Some(a), Some(b)) = (self.route.get(self.next), self.route.get(self.next + 1))
        {
            let along = flat(*b) - flat(*a);
            let off = at - flat(*a);
            let len = along.length();
            if len < 1e-3 || off.dot(along) <= 0.0 || off.perp_dot(along / len).abs() > 1.0 {
                break;
            }
            self.next += 1;
        }
    }

    /// Allies with no one to fight keep near the player: they set off after
    /// them once they're far or out of sight, and stop near (None: stay).
    fn keep_up(&mut self, s: &mut Senses) -> Option<Vec3> {
        let leader = s.targets[0];
        // (Seen through a warp, after where they seem to be there: through
        // it after them.)
        let seen = s.world.sees_with(self.eye(), leader.head, |world, a, b| world.clear(a, b));
        let sees = seen.is_some();
        let leader = match seen.filter(|seen| seen.via.is_some()) {
            Some(seen) => leader.through(seen.map.inverse()),
            None => leader,
        };
        let d = leader.pos - self.body.pos;
        let (flat, rise) = across(self.body.frame, d);
        let near = if self.following { FOLLOW.1 } else { FOLLOW.0 };
        if sees && flat < near && rise.abs() < 2.5 {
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
                // (A little aside across the ground there, and over it.)
                let floor = s.level.cell_floor(c);
                let there = Frame::upright(s.level.up(floor));
                let p = floor + there.out(Vec3::new(rand(rng, -1.0, 1.0), 0.0, rand(rng, -1.0, 1.0)));
                self.route = Route::from(vec![p + there.up() * (lift + rand(rng, 0.0, 3.0))]);
                self.next = 0;
                return self.next_point();
            }
        }
        let mut options = s.level.neighbours(cell, self.species.girth());
        if self.species != Species::Fly {
            // Shafts and steep slopes are no good on foot (round a ball,
            // the way it curves is neither).
            let here = s.level.cell_floor(cell);
            let world = &*s.world;
            options.retain(|nb| {
                let (flat, rise) = apart(world, here, s.level.cell_floor(*nb));
                rise.abs() <= 0.9 * flat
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
        self.plan(s, &[cell, nb]);
        self.next_point()
    }

    /// How high over route points it keeps (m: flies hover).
    fn lift(&self, s: &Senses) -> f32 {
        match self.species {
            Species::Fly => s.hover,
            _ => 0.0,
        }
    }

    /// The next point of the route not reached yet. (Reached across its
    /// own ground and, where up isn't the same everywhere, not far above or
    /// below either: round a small ball, the far side of it isn't across
    /// the ground from here.)
    fn next_point(&mut self) -> Option<Vec3> {
        let f = self.body.frame;
        while let Some(&p) = self.route.get(self.next) {
            // (Never the point past a warp's end it's heading for: going
            // through takes it on to where it comes out first.)
            if self.route.enters_warp(self.next) {
                return Some(p);
            }
            let d = p - self.body.pos;
            let reached = match self.species {
                Species::Fly => d.length() < 0.9,
                _ if f.level() => Vec2::new(d.x, d.z).length() < 0.6,
                _ => {
                    let (flat, rise) = across(f, d);
                    flat < 0.6 && rise.abs() < 2.0
                }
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
        if self.species != Species::Centipede {
            return;
        }
        let head = self.head_point();
        if self.trail.front().is_none_or(|(p, ..)| p.distance(head) > TRAIL_STEP) {
            self.trail.push_front((head, self.up, false));
        }
        let n = self.segments.len();
        if n == 0 {
            return;
        }
        (self.segments[0].pos, self.segments[0].up) = (head, self.up);
        let (mut k, mut gone, mut from, mut used) = (1, 0.0, (head, self.up), 0);
        for (i, &(p, up, through)) in self.trail.iter().enumerate() {
            if k >= n {
                break;
            }
            // (No way at all from one side of a warp to the other.)
            let len = if through { 0.0 } else { from.0.distance(p) };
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
            self.die(0.0);
        }
        rest.split(|s| s.health <= 0.0).filter(|run| !run.is_empty()).map(|run| self.piece(run, rng)).collect()
    }

    /// A centipede of `run`, segments that were behind this one's head: on
    /// the same side, after the same one, the way they were going.
    fn piece(&self, run: &[Segment], rng: &mut Rng) -> Brain {
        let (head, up) = (run[0].pos, run[0].up);
        let mut b = Brain::new(Species::Centipede, head + up * (HALF + RADIUS - SEGMENT), 1.0, rng);
        (b.up, b.body.frame) = (up, self.body.frame);
        (b.side, b.colour, b.health) = (self.side, self.colour, self.health);
        (b.mind, b.quarry, b.cell) = (self.mind, self.quarry, self.cell);
        (b.aware, b.sees, b.glass) = (self.aware, self.sees, self.glass);
        b.segments = run.to_vec();
        // (Parted where they're further apart than they could be, those
        // either side of a warp.)
        b.trail = run.windows(2).map(|w| (w[1].pos, w[1].up, w[0].pos.distance(w[1].pos) > SPACING * 3.0)).collect();
        if let Some(behind) = run.get(1) {
            b.ahead = (head - behind.pos - up * (head - behind.pos).dot(up)).normalize_or(self.ahead);
        }
        b.body.yaw = match run.get(1) {
            Some(behind) if self.body.frame.level() => (behind.pos.x - head.x).atan2(behind.pos.z - head.z),
            Some(behind) => self.body.frame.yaw(head - behind.pos),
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
    /// A centipede's segments lost just now (by where they were along it),
    /// for its model to tear apart.
    pub lost: Vec<usize>,
    /// Killed, its picture's been torn apart.
    torn: bool,
    /// The billboards showing it, children of it so a 3D model can stand in:
    /// one, or one for each of a centipede's segments.
    pub sprites: Vec<Entity>,
    /// Time left of the swing after hitting someone.
    pub swing: f32,
    /// Which frame each sprite shows.
    frames: Vec<usize>,
    anim: f32,
    /// Far-away creatures think every so many frames
    /// ([`EnemySettings::far_think`]); this staggers them (any number, so
    /// any rate splits them evenly).
    lod: u32,
    saved: f32,
    /// Further than [`FAR`] from the player, and whether it thought this
    /// frame.
    pub far: bool,
    pub thought: bool,
    /// Where it's drawn (its entity's place): where its body is, but far
    /// off, thinking only now and then, on its even way to there between
    /// one thought and the next ([`glide`]).
    shown: Vec3,
    /// A fly's looping buzz, and whether it's the hunting one.
    buzz: Option<(Entity, bool)>,
    /// Drawn side-on: turned about to go left.
    flip: bool,
}

#[cfg(test)]
impl Creature {
    /// A creature that goes by `brain`, with nothing drawn for it.
    pub fn bare(brain: Brain) -> Creature {
        let (lost, sprites, frames) = (Vec::new(), Vec::new(), Vec::new());
        Creature { brain, lost, torn: false, sprites, swing: 0.0, frames, anim: 0.0, lod: 0, saved: 0.0, far: false, thought: true, shown: Vec3::INFINITY, buzz: None, flip: false }
    }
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
    quad: Vec<Handle<Mesh>>,
    /// Per colour, then species, its pictures (see [`Species::frames`]) and
    /// then one of it hurt, if it has none of its own (each turning to face
    /// whoever sees it: see [`crate::facing`]).
    looks: Vec<Vec<Vec<Handle<FacingLook>>>>,
    /// Per colour: the segments of a centipede behind the head.
    segment: Vec<[Handle<FacingLook>; 3]>,
    /// Flies: idle, hunting. (Creatures' cries are with the other sounds:
    /// [`Sfx::cry`].)
    buzz: [Handle<Pcm>; 2],
    /// A picture's pieces, for tearing it apart ([`PIECES`]); and which of
    /// each one's have something drawn in them: per species, its pictures,
    /// then a centipede's segments'.
    pieces: Vec<Handle<Mesh>>,
    drawn: Vec<Vec<u64>>,
    segment_drawn: Vec<u64>,
}

/// How many pieces across (and down) a creature's picture comes apart into
/// when it's killed.
const PIECES: usize = 8;

/// Piece (`i` across, `j` down) of a picture 1 m across, showing that part
/// of it.
fn piece_mesh(i: usize, j: usize) -> Mesh {
    let n = PIECES as f32;
    let h = 0.5 / n;
    let (u0, u1, v0, v1) = (i as f32 / n, (i + 1) as f32 / n, j as f32 / n, (j + 1) as f32 / n);
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[-h, h, 0.0], [h, h, 0.0], [h, -h, 0.0], [-h, -h, 0.0]])
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![crate::textures::sprite_normal(); 4])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[u0, v0], [u1, v0], [u1, v1], [u0, v1]])
        .with_inserted_indices(Indices::U32(vec![0, 3, 2, 0, 2, 1]))
}

/// Which of a picture's pieces (bit `i + PIECES * j`) have something drawn
/// in them: a quarter of their pixels, at least.
fn drawn(png: &[u8]) -> u64 {
    let image = sprite_image(png, 0);
    let (w, h) = (image.width() as usize, image.height() as usize);
    let Some(data) = image.data.as_ref().filter(|d| d.len() >= w * h * 4) else { return u64::MAX };
    let mut mask = 0;
    for k in 0..PIECES * PIECES {
        let (i, j) = (k % PIECES, k / PIECES);
        let (xs, ys) = (i * w / PIECES..(i + 1) * w / PIECES, j * h / PIECES..(j + 1) * h / PIECES);
        let solid = ys.clone().flat_map(|y| xs.clone().map(move |x| (x, y))).filter(|&(x, y)| data[(y * w + x) * 4 + 3] > 127).count();
        if solid * 4 >= xs.len() * ys.len() {
            mask |= 1 << k;
        }
    }
    mask
}

/// A creature's picture (`look`, `size` across, the `drawn` ones of its
/// pieces) at `centre`, turned by `rot` (and flipped, if so), torn into its
/// pieces, flying apart (and on as fast as `vel`), up as `frame` (its
/// creature's) has it.
#[allow(clippy::too_many_arguments)]
fn tear_picture(
    commands: &mut Commands,
    gibs: &mut Gibs,
    assets: &CreatureAssets,
    look: &Handle<FacingLook>,
    drawn: u64,
    (centre, rot, flip): (Vec3, Quat, bool),
    (size, frame): (f32, Frame),
    vel: Vec3,
    rng: &mut Rng,
) {
    let n = PIECES as f32;
    let mirror = if flip { -1.0 } else { 1.0 };
    for k in (0..PIECES * PIECES).filter(|k| drawn >> k & 1 == 1) {
        let (i, j) = (k % PIECES, k / PIECES);
        let x = ((i as f32 + 0.5) / n - 0.5) * size * mirror;
        let y = (0.5 - (j as f32 + 0.5) / n) * size;
        let off = rot * Vec3::new(x, y, 0.0);
        let out = off.normalize_or(frame.up()) * rand(rng, 1.5, 4.0);
        let v = vel * 0.5 + out + frame.out(Vec3::new(rand(rng, -1.0, 1.0), rand(rng, 1.0, 3.0), rand(rng, -1.0, 1.0)));
        let debris = Debris::new(v, Vec3::Z * rand(rng, -12.0, 12.0), size / (2.0 * n), rand(rng, 1.4, 2.6), true);
        let look = (Mesh3d(assets.pieces[k].clone()), MeshMaterial3d(look.clone()), Way::Spin.tag());
        effects::tear_off_parts(commands, gibs, (Some(look), None::<()>), Transform::from_scale(Vec3::new(size * mirror, size, 1.0)), (centre + off, rot), debris);
    }
}

/// Randomness for the creatures, reseeded with each world.
#[derive(Resource)]
pub struct CreatureRng(pub Rng);

/// Attacks made this frame, carried out once everyone has moved: by whom,
/// for which side.
#[derive(Resource, Default)]
pub struct Attacks(pub(crate) Vec<(Entity, Side, Attack)>);

impl Attacks {
    /// An attack by `by` (on `side`) for this frame's to be carried out
    /// with: from a vehicle it's driving, say (the arthropod's guns).
    pub fn push(&mut self, by: Entity, side: Side, attack: Attack) {
        self.0.push((by, side, attack));
    }
}

pub struct CreaturePlugin;

impl Plugin for CreaturePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(EnemySettings::default())
            .insert_resource(CreatureRng(Rng::new(1)))
            .init_resource::<Attacks>()
            .init_resource::<WarpLinks>()
            .add_systems(Startup, load)
            .add_systems(Update, link_warps.after(crate::warps::WarpSet))
            .add_systems(
                Update,
                (populate.run_if(resource_exists_and_changed::<CurrentWorld>), think, slash, attack, animate)
                    .chain()
                    .after(PlayerSet)
                    .in_set(CreatureSet),
            )
            .add_systems(Update, pause_buzz);
    }
}

/// The creatures' pictures as drawn (in `assets/entities`), compiled in so
/// they can be recoloured for each side as they're loaded.
macro_rules! pictures {
    ($($file:literal),*) => {
        &[$(include_bytes!(concat!("../assets/entities/", $file, ".png")) as &[u8]),*]
    };
}

/// Per [`Species`], in the order of its [`Species::frames`].
const SPRITES: [&[&[u8]]; Species::COUNT] = [
    pictures!("walker_1", "walker_2", "walker_hurt"),
    pictures!("fly_1", "fly_2", "fly_hurt"),
    pictures!("centipede_head_1", "centipede_head_2", "centipede_head_hurt"),
    pictures!("ghost_1", "ghost_2"),
    pictures!("brute_1", "brute_2", "brute_hurt", "brute_charge"),
    pictures!("bomber_1", "bomber_2", "bomber_hurt", "bomber_lit"),
    pictures!("spitter_1", "spitter_2", "spitter_hurt", "spitter_spit"),
    pictures!("hopper_1", "hopper_2", "hopper_hurt", "hopper_leap"),
    pictures!("statue_1", "statue_2", "statue_hurt"),
    pictures!("turtle_1", "turtle_2", "turtle_shell"),
    pictures!("sheep_1", "sheep_2", "sheep_graze"),
    pictures!("pigeon_1", "pigeon_2", "pigeon_fly_1", "pigeon_fly_2"),
    pictures!("stalker_1", "stalker_2", "stalker_hurt"),
];

/// The segments of a centipede behind its head: its legs one way, the
/// other, and hurt.
const SEGMENTS: &[&[u8]] = pictures!("centipede_segment_1", "centipede_segment_2", "centipede_segment_hurt");

/// A creature's picture (a PNG) in colour `colour` (of [`COLORS`]): what's
/// drawn in the enemies' red becomes that side's colour, as bright (allies'
/// blue, and so on); anything else in it (eyes, sparks, stone) stays.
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
            if !reddish([px[0], px[1], px[2]]) {
                continue;
            }
            let l = luma([px[0], px[1], px[2]]) / base;
            for (c, to) in px.iter_mut().zip(COLORS[colour]) {
                *c = (to as f32 * l).min(255.0) as u8;
            }
        }
    }
    image
}

/// A shade of the enemies' red (which is what's recoloured for the others).
fn reddish([r, g, b]: [u8; 3]) -> bool {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    r > 24.0 && g < 0.48 * r && b < 0.52 * r
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FacingLook>>,
    mut images: ResMut<Assets<Image>>,
) {
    let sprite = |image, tint| facing::look(crate::textures::sprite_material(image, tint));
    let red = Color::srgb(1.0, 0.35, 0.35);
    // A species' pictures in a colour; those without one of it hurt get
    // their first, reddened.
    let mut frames = |species: Species, pngs: &[&[u8]], colour: usize| -> Vec<Handle<FacingLook>> {
        let pictures: Vec<Handle<Image>> = pngs.iter().map(|png| images.add(sprite_image(png, colour))).collect();
        let mut looks: Vec<_> = pictures.iter().map(|image| materials.add(sprite(image.clone(), Color::WHITE))).collect();
        if species.hurt_frame() >= pngs.len() {
            looks.push(materials.add(sprite(pictures[0].clone(), red)));
        }
        looks
    };
    // Those that look the same on every side are made once.
    let plain: Vec<Option<Vec<Handle<FacingLook>>>> =
        Species::ALL.iter().map(|s| (!s.tinted()).then(|| frames(*s, SPRITES[*s as usize], 0))).collect();
    let looks = (0..COLORS.len())
        .map(|colour| {
            let of = |s: Species| plain[s as usize].clone().unwrap_or_else(|| frames(s, SPRITES[s as usize], colour));
            Species::ALL.into_iter().map(of).collect()
        })
        .collect();
    let segment = (0..COLORS.len())
        .map(|colour| {
            let looks = frames(Species::Centipede, SEGMENTS, colour);
            [looks[0].clone(), looks[1].clone(), looks[2].clone()]
        })
        .collect();
    commands.insert_resource(CreatureAssets {
        quad: Species::ALL.iter().map(|s| meshes.add(crate::textures::sprite_quad(s.size()))).collect(),
        looks,
        segment,
        buzz: [server.load("sfx/fly_idle.ogg"), server.load("sfx/fly_pursuit.ogg")],
        pieces: (0..PIECES * PIECES).map(|k| meshes.add(piece_mesh(k % PIECES, k / PIECES))).collect(),
        drawn: SPRITES.iter().map(|pngs| pngs.iter().map(|png| drawn(png)).collect()).collect(),
        segment_drawn: SEGMENTS.iter().map(|png| drawn(png)).collect(),
    });
}

/// How loud a fly buzzes: idle, hunting (9 dB down on how they were made).
const BUZZ: [f32; 2] = [0.55 * 0.355, 0.9 * 0.355];

fn buzz(commands: &mut Commands, assets: &CreatureAssets, parent: Entity, hunting: bool) -> Entity {
    let child = commands
        .spawn((
            Buzz,
            AudioPlayer(assets.buzz[hunting as usize].clone()),
            PlaybackSettings::LOOP.with_spatial(true).with_volume(Volume::Linear(BUZZ[hunting as usize])),
            Transform::default(),
        ))
        .id();
    commands.entity(parent).add_child(child);
    child
}

/// Put a creature thinking with `brain` into the world.
pub fn spawn(commands: &mut Commands, assets: &CreatureAssets, brain: Brain, rng: &mut Rng) -> Entity {
    let (side, k) = (brain.colour, brain.species as usize);
    let (pos, frame) = (brain.body.pos, brain.body.frame);
    // (Standing along its body's up: what's on it is in its frame.)
    let entity = commands.spawn((MazeEntity, Transform::from_translation(pos).with_rotation(frame.0), Visibility::default())).id();
    let at: Vec<Vec3> = match brain.species {
        Species::Centipede => brain.segments.iter().map(|s| frame.local(s.pos - pos)).collect(),
        _ => vec![Vec3::ZERO],
    };
    let lift = Vec3::Y * brain.species.lift();
    let sprites = at
        .iter()
        .enumerate()
        .map(|(i, at)| {
            let look = if i == 0 { &assets.looks[side][k][0] } else { &assets.segment[side][0] };
            let sprite = (CreatureSprite, Mesh3d(assets.quad[k].clone()), MeshMaterial3d(look.clone()), brain.species.facing().tag());
            commands.spawn((sprite, Transform::from_translation(*at + lift), ChildOf(entity))).id()
        })
        .collect();
    // (Divisible by every rate from 1 to 16, so the stagger's even at each.)
    let (anim, lod) = (rand(rng, 0.0, 1.0), rng.below(720_720) as u32);
    let frames = vec![0; at.len()];
    let (lost, torn, saved, buzz, flip) = (Vec::new(), false, 0.0, None, false);
    let creature = Creature { brain, lost, torn, sprites, swing: 0.0, frames, anim, lod, saved, far: false, thought: true, shown: Vec3::INFINITY, buzz, flip };
    commands.entity(entity).insert(creature);
    entity
}

/// What an armed creature may carry, and how often it's each (so many
/// times in their sum): mostly a pistol or javelins, sometimes something
/// worse.
pub const ARMS: [(Weapon, usize); 10] = [
    (Weapon::Gun, 30),
    (Weapon::Javelin, 22),
    (Weapon::Smg, 14),
    (Weapon::Shotgun, 14),
    (Weapon::Bow, 10),
    (Weapon::Sword, 10),
    (Weapon::Grenade, 8),
    (Weapon::Rocket, 7),
    (Weapon::Hammer, 6),
    (Weapon::Rail, 5),
];

/// What an armed enemy carries: one of [`ARMS`].
pub(crate) fn arms(rng: &mut Rng) -> Weapon {
    arms_of(rng, &[true; ARMS.len()])
}

/// One of [`ARMS`], of those `allowed` (as often as each is among them;
/// empty hands, with none allowed).
pub(crate) fn arms_of(rng: &mut Rng, allowed: &[bool; ARMS.len()]) -> Weapon {
    let of = || ARMS.iter().zip(allowed).filter(|(_, on)| **on).map(|(arm, _)| *arm);
    let all: usize = of().map(|o| o.1).sum();
    if all == 0 {
        return Weapon::Empty;
    }
    let mut k = rng.below(all);
    for (weapon, odds) in of() {
        if k < odds {
            return weapon;
        }
        k -= odds;
    }
    Weapon::Empty
}

/// Where one of `species` put down in the cell `home` stands, and how: a
/// little aside from its middle across the ground (up to `spread` m each
/// way), upright as up is there.
pub fn footing(current: &CurrentWorld, home: u32, species: Species, spread: f32, rng: &mut Rng) -> (Vec3, Frame) {
    let (eye, frame) = (current.cell_eye(home), Frame::upright(current.up(current.cell_eye(home))));
    let jitter = frame.out(Vec3::new(rand(rng, -spread, spread), 0.0, rand(rng, -spread, spread)));
    let pos = match species {
        Species::Fly => eye + current.up(eye) * rand(rng, 0.0, 1.0),
        _ => eye - current.up(eye) * player::EYE,
    };
    // (Where up isn't the same everywhere, as high over the ground there as
    // it would be here, and upright there: round a small ball, or off the
    // edge of a block, the ground's turned.)
    match &current.level {
        Level::Procedural(w) if !w.pull.level() => {
            let (height, pull) = (w.pull.height(pos), w.pull.at(pos + jitter));
            (pos + jitter - pull.up * (pull.height - height), Frame::upright(pull.up))
        }
        _ => (pos + jitter, frame),
    }
}

/// Scatter the creatures through a newly generated world: the enemies away
/// from the start, the wildlife anywhere (sheep and pigeons in little
/// flocks). Played between two teams ([`crate::modes`]), the fighting kinds
/// are the teams' alone: none are scattered.
fn populate(
    mut commands: Commands,
    current: Res<CurrentWorld>,
    settings: Res<EnemySettings>,
    assets: Res<CreatureAssets>,
    mut rng: ResMut<CreatureRng>,
    teams: Option<Res<crate::modes::Match>>,
) {
    rng.0 = Rng::new(current.settings.seed ^ 0x0E4E_31E5);
    let cells = current.spawn_cells();
    if cells.is_empty() {
        return;
    }
    let anywhere = current.outdoor_cells();
    let rng = &mut rng.0;
    let s = &*settings;
    // (Only the kinds switched on.)
    // (A minigame has what it puts there itself, and no more.)
    if teams.as_ref().is_some_and(|m| m.mode.minigame()) || current.tutorial().is_some() {
        return;
    }
    let teams = teams.is_some_and(|m| m.mode.teams());
    let on = |species: Species| if species.fights() { s.generate_enemies && !teams } else { s.generate_neutrals };
    for species in Species::ALL.into_iter().filter(|s| on(*s)) {
        // Where the flock is, for those that go about in one.
        let flock = if matches!(species, Species::Sheep | Species::Pigeon) { 4 } else { 1 };
        let mut home = 0;
        for k in 0..s.count[species as usize] {
            let cells = if species.fights() { &cells } else { &anywhere };
            if k % flock == 0 {
                home = cells[rng.below(cells.len())];
            }
            // (Standing the way up is there, a little aside across the
            // ground.)
            let (pos, frame) = footing(&current, home, species, if flock > 1 { 0.8 * 1.6 } else { 0.8 }, rng);
            // Some armed (ghosts all are, with their own).
            let weapon = if rand(rng, 0.0, 1.0) < s.armed { arms(rng) } else { Weapon::Empty };
            let brain = Brain::new(species, pos, s.toughness, rng).with_weapon(weapon);
            spawn(&mut commands, &assets, crate::spawn::standing(brain.with_length(s.centipede_length as usize).with_build(s.stalker_plan, s.stalker_span), frame), rng);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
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
    (mut sfx, player_settings, possession): (ResMut<Sfx>, Res<PlayerSettings>, Res<crate::possess::Possession>),
    (rides, cubes, grip): (Query<(Entity, &crate::vehicles::Ride)>, Res<Props>, Option<Res<crate::gravity::Grip>>),
    balls: Query<&Ball>,
    mut creatures: Query<(Entity, &mut Creature, &mut Transform)>,
    mut frame: Local<u32>,
) {
    let Some(current) = current else { return };
    if !game.simulating() {
        return;
    }
    *frame = frame.wrapping_add(1);
    let dt = time.delta_secs().min(0.05);
    let _counted = crate::detour::allow(2);
    let mut senses = Senses::new(&mut world, &current, &player, tracker.cell);
    // What the player's looking at: a little more than what's on the screen.
    let (eye, dir) = player.sight();
    senses.watch = Some((eye, dir, (player.fov(player_settings.fov).to_radians() * 0.68).cos()));
    senses.out_of_bounds = player_settings.out_of_bounds;
    let living = creatures.iter().filter(|(_, c, _)| c.brain.alive());
    senses.targets.extend(living.map(|(e, c, _)| c.brain.target(Who::Creature(e))));
    // The vehicles (those creatures are on their way to, claimed).
    let claimed: Vec<(Entity, Entity, bool)> = creatures.iter().filter_map(|(e, c, _)| c.brain.mount.map(|v| (v, e, c.brain.passenger))).collect();
    senses.vehicles = crate::vehicles::cars(rides.iter(), &cubes, grip.and_then(|g| g.held()), &claimed);
    let mut tosses: Vec<(Entity, Who, Toss)> = Vec::new();
    let mut noticed: Vec<(Side, Vec3, Who)> = Vec::new();
    for (entity, mut c, mut tf) in &mut creatures {
        senses.me = Some(Who::Creature(entity));
        // (Gone through a warp in the simulation's steps last frame, lying
        // limp as its ragdoll went through, or in a vehicle that went
        // through: what it keeps goes with it.)
        c.brain.went = None;
        for (went, pass) in &cubes.warped {
            let mine = match went {
                Went::Ragdoll(Some(crate::ragdoll::Owner::Creature(e))) => *e == entity,
                Went::Vehicle(v) => c.brain.vehicle == Some(*v),
                _ => false,
            };
            if mine {
                c.brain.went_through(&senses.world.warps, pass.map);
            }
        }
        // (In a vehicle, it sees out of it: not its own boxes.)
        let inside = c.brain.vehicle.and_then(|e| senses.vehicles.iter().find(|v| v.entity == e)).map(|v| v.boxes.clone());
        senses.world.inside = inside.unwrap_or(0..0);
        if c.brain.weapon == Weapon::Energy {
            c.brain.reserve.out = balls.iter().filter(|b| b.owned_by(Who::Creature(entity))).count() as u32;
        }
        c.saved += dt;
        let piloted = possession.creature == Some(entity);
        // (The gravity gun moves what it holds.)
        if (c.brain.held || c.brain.shown || c.brain.limp || c.brain.carried.is_some()) && c.brain.alive() && !piloted {
            (c.saved, c.far, c.thought) = (0.0, false, true);
            // (No step's taken: what the last one pressed against isn't
            // shoved or weighed down meanwhile.)
            c.brain.body.touches.clear();
            // (A hit's flash still fades; a statue lying limp is stone
            // while it's watched.)
            c.brain.hurt = (c.brain.hurt - dt).max(0.0);
            if c.brain.limp {
                c.brain.lie_watched(&mut senses);
                c.brain.lie_in_shell(&senses, dt);
            }
            (tf.translation, tf.rotation) = (c.brain.body.pos, c.brain.body.frame.0);
            continue;
        }
        // Far off, every so many frames, staggered.
        let far = !piloted && c.brain.body.pos.distance_squared(player.pos) > FAR * FAR;
        (c.far, c.thought) = (far, !far || thinks_now(*frame, c.lod, settings.far_think));
        if !c.thought {
            continue;
        }
        // (Making up all the time since it last thought, in steps its
        // body can take.)
        let mut left = std::mem::take(&mut c.saved);
        while left > 0.0 {
            let step = left.min(THINK_STEP);
            left -= step;
            let out = match piloted {
                true => c.brain.pilot(&mut senses, &settings, &mut rng.0, &possession.controls, step),
                false => c.brain.think(&mut senses, &settings, &mut rng.0, step),
            };
            let pos = c.brain.body.pos;
            if out.spotted {
                sfx.cry(c.brain.species, Cry::Spot, pos, 0.9);
            }
            if let Some(who) = out.noticed.filter(|_| c.brain.side != Side::None && settings.alert > 0.0) {
                noticed.push((c.brain.side, pos, who));
            }
            if let Some(sound) = out.sound {
                sfx.at(sound, pos);
            }
            // (A quiet hop.)
            if std::mem::take(&mut c.brain.jumped) {
                sfx.cue(Sound::Jump, Some(pos), 0.5, 1.15);
            }
            if let Some(attack) = out.attack {
                if matches!(attack, Attack::Melee { .. }) {
                    c.swing = 0.35;
                }
                attacks.0.push((entity, c.brain.side, attack));
            }
            if let Some(jab) = out.jab {
                attacks.0.push((entity, c.brain.side, jab));
            }
            if let Some((bomber, toss)) = out.bomb {
                tosses.push((entity, bomber, toss));
            }
            // (A blow that hit nothing swings all the same.)
            if out.swung {
                c.swing = 0.35;
            }
            // A hard landing hurts, as the player's does, if the settings
            // say so (a centipede's every segment).
            let landed = std::mem::take(&mut c.brain.body.landed);
            let hurt = if settings.fall_damage { combat::fall_damage(landed, &player_settings) } else { 0.0 };
            if hurt > 0.0 && c.brain.alive() {
                let parts = if c.brain.species == Species::Centipede { c.brain.segments.len() } else { 1 };
                for part in 0..parts {
                    c.brain.harm(part, hurt);
                }
                sfx.cry(c.brain.species, Cry::Hurt, pos, 1.0);
            }
        }
        let pos = c.brain.body.pos;
        // Flies buzz while they can be heard (a little farther once they
        // are), change their tune when they start or stop hunting, and go
        // quiet when they die.
        if c.brain.species == Species::Fly {
            let hunting = c.brain.hunting();
            let loud = BUZZ[hunting as usize] * if c.buzz.is_some() { 2.0 } else { 1.0 };
            let heard = c.brain.alive() && sfx.audible(loud, pos);
            if let Some((sound, was)) = c.buzz
                && (!heard || was != hunting)
            {
                commands.entity(sound).despawn();
                c.buzz = None;
            }
            if heard && c.buzz.is_none() {
                c.buzz = Some((buzz(&mut commands, &assets, entity, hunting), hunting));
            }
        }
        // (Standing along its body's up: its model and pictures are in its
        // frame.)
        (tf.translation, tf.rotation) = (pos, c.brain.body.frame.0);
    }
    senses.world.inside = 0..0;

    // Whoever noticed someone lets those of its side near it know.
    if !noticed.is_empty() {
        let near = settings.alert * settings.alert;
        for (_, mut c, _) in &mut creatures {
            let b = &mut c.brain;
            if b.hunting() || !b.species.fights() {
                continue;
            }
            let pos = b.body.pos;
            if let Some((.., who)) = noticed.iter().filter(|n| n.0 == b.side && n.1.distance_squared(pos) < near).min_by(|a, b| a.1.distance_squared(pos).total_cmp(&b.1.distance_squared(pos))) {
                b.told(*who);
            }
        }
    }

    // Bombers lifted, thrown and dropped by walkers; those carried kept
    // over their heads (dropped if their walker's no longer at it).
    for (walker, bomber, toss) in tosses {
        let Who::Creature(b) = bomber else { continue };
        let taken = creatures.get(b).is_ok_and(|(_, c, _)| c.brain.ready());
        let Ok((_, mut c, _)) = creatures.get_mut(b) else { continue };
        let brain = &mut c.brain;
        match toss {
            Toss::Lift if taken => brain.carried = Some(Who::Creature(walker)),
            Toss::Lift => {
                if let Ok((_, mut w, _)) = creatures.get_mut(walker) {
                    w.brain.bombing = None;
                }
            }
            Toss::Throw(vel) if brain.carried == Some(Who::Creature(walker)) => {
                (brain.carried, brain.lobbed, brain.body.vel) = (None, true, vel);
            }
            Toss::Drop if brain.carried == Some(Who::Creature(walker)) => (brain.carried, brain.body.vel) = (None, Vec3::ZERO),
            _ => {}
        }
    }
    // (Held standing as its walker stands.)
    let carriers: Vec<(Entity, Option<(Vec3, Frame, Option<Map>)>)> = creatures
        .iter()
        .filter_map(|(e, c, _)| match c.brain.carried {
            Some(Who::Creature(w)) => {
                let held = creatures.get(w).ok().filter(|(_, wc, _)| wc.brain.alive() && !wc.brain.limp && wc.brain.holding_bomb() == Some(Who::Creature(e)));
                let at = |wc: &Creature| (wc.brain.hands_up() - wc.brain.body.up() * Species::Bomber.lift(), wc.brain.body.frame, wc.brain.went);
                Some((e, held.map(|(_, wc, _)| at(wc))))
            }
            _ => None,
        })
        .collect();
    for (e, at) in carriers {
        if let Ok((_, mut c, mut tf)) = creatures.get_mut(e) {
            match at {
                Some((at, frame, went)) => {
                    // (Its walker gone through a warp, it's gone with it.)
                    if let Some(m) = went {
                        c.brain.went_through(&world.warps, m);
                    }
                    (c.brain.body.pos, c.brain.body.vel, c.brain.body.frame) = (at, Vec3::ZERO, frame);
                }
                None => c.brain.carried = None,
            }
            (tf.translation, tf.rotation) = (c.brain.body.pos, c.brain.body.frame.0);
        }
    }

    // Keep creatures from piling into each other or the player (not those
    // in vehicles: where they sit's the vehicle's affair).
    let afoot = |c: &Creature| c.brain.alive() && !c.brain.limp && c.brain.carried.is_none() && !c.brain.in_vehicle();
    let bodies: Vec<(Entity, Vec3, Vec3)> = creatures.iter().filter(|(_, c, _)| afoot(c)).map(|(id, c, _)| (id, c.brain.body.pos, c.brain.body.up())).collect();
    // (Where up isn't the same everywhere, across the ground where each is.)
    let moves = match world.pull.level() {
        true => keep_apart(&bodies.iter().map(|b| b.1).collect::<Vec<_>>(), player.pos),
        false => keep_apart_round(&bodies.iter().map(|b| (b.1, b.2)).collect::<Vec<_>>(), (player.pos, player.up())),
    };
    for ((id, ..), m) in bodies.iter().zip(moves) {
        if m != Vec3::ZERO
            && let Ok((_, mut c, mut tf)) = creatures.get_mut(*id)
        {
            c.brain.shove(&mut world, m);
            (tf.translation, tf.rotation) = (c.brain.body.pos, c.brain.body.frame.0);
        }
    }
    // Who's in whose way now, for each one's next step: it goes round them
    // rather than into them, to be moved back out of them again.
    let standing: Vec<(Entity, Vec3, Vec3, bool)> =
        creatures.iter().filter(|(_, c, _)| afoot(c)).map(|(id, c, _)| (id, c.brain.body.pos, c.brain.body.up(), c.brain.bound || c.brain.hunting())).collect();
    let crowds = in_the_way(&standing.iter().map(|b| (b.1, b.2, b.3)).collect::<Vec<_>>(), (player.pos, player.up()));
    for ((id, ..), crowd) in standing.iter().zip(crowds) {
        if let Ok((_, mut c, _)) = creatures.get_mut(*id) {
            c.brain.crowd = crowd;
        }
    }
    // Where each is drawn: where it is; one far off, thinking every so many
    // frames, on its way there over the frames until it thinks again.
    for (_, mut c, mut tf) in &mut creatures {
        let left = if c.far { frames_left(*frame, c.lod, settings.far_think) } else { 1 };
        c.shown = glide(c.shown, c.brain.body.pos, left);
        if tf.translation != c.shown {
            tf.translation = c.shown;
        }
    }
}

/// How near (m across the ground) another's middle may be before it's in the
/// way: a little beyond where the two are moved apart ([`keep_apart`]), and
/// more in the way the nearer it is, wholly so at that.
const IN_WAY: (f32, f32) = (0.8, 0.95);
/// One on foot makes way for a vehicle its side's driving that'd be on it
/// within this long (s), going at least this fast (m/s), its path taken
/// for this much wider than it is each side (m).
const GIVE_WAY: (f32, f32, f32) = (2.0, 2.0, 1.0);

/// Those standing in a creature's way: the way to each (across the ground,
/// as long as it's in the way: 0 to 1), the most in the way of them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Crowd {
    ways: [Vec3; 6],
}

impl Crowd {
    fn add(&mut self, way: Vec3) {
        let least = self.ways.iter_mut().min_by(|a, b| a.length_squared().total_cmp(&b.length_squared())).expect("some");
        if way.length_squared() > least.length_squared() {
            *least = way;
        }
    }

    /// Heading along `way` (a unit long), the way to go instead: no more
    /// towards each of them than it leaves room for (none, right up
    /// against it), so along past it, slower; or nowhere, with them all
    /// round the way ahead.
    fn round(&self, way: Vec3) -> Vec3 {
        let mut wish = way;
        for _ in 0..4 {
            for w in self.ways {
                let Some((n, k)) = Some(w.length()).filter(|k| *k > 0.0).map(|k| (w / k, k.min(1.0))) else { continue };
                let over = wish.dot(n) - (1.0 - k);
                if over > 0.0 {
                    wish -= n * over;
                }
            }
        }
        // (Still into one of them, between several: nowhere.)
        let into = self.ways.iter().any(|w| w.length() >= 1.0 && wish.dot(*w) > 0.02);
        if into { Vec3::ZERO } else { wish }
    }
}

/// For each of `bodies` (where it is, the way up there, and whether it
/// stands its ground: one with somewhere to be, or someone to fight), those
/// standing their ground near enough to be in its way ([`IN_WAY`]; within
/// 1.2 m up or down), and the player (at `player`, the way up there), who
/// they're moved out of the way of. One with nowhere to be is in no one's
/// way: it's walked into and moved aside ([`keep_apart`]).
fn in_the_way(bodies: &[(Vec3, Vec3, bool)], player: (Vec3, Vec3)) -> Vec<Crowd> {
    const CUBE: f32 = 1.5;
    let cube = |p: Vec3| (p / CUBE).floor().clamp(Vec3::splat(-1e9), Vec3::splat(1e9)).as_ivec3();
    let mut cubes: std::collections::HashMap<IVec3, Vec<usize>> = std::collections::HashMap::new();
    for (k, (p, ..)) in bodies.iter().enumerate() {
        cubes.entry(cube(*p)).or_default().push(k);
    }
    let mut crowds = vec![Crowd::default(); bodies.len()];
    for (k, &(at, up, _)) in bodies.iter().enumerate() {
        let mut near = |(other, other_up): (Vec3, Vec3), high: f32| {
            let up = (up + other_up).normalize_or(up);
            let d = other - at;
            let (flat, rise) = (d - up * d.dot(up), d.dot(up));
            let dist = flat.length();
            if dist < IN_WAY.1 && dist > 1e-4 && rise.abs() < high {
                crowds[k].add(flat / dist * ((IN_WAY.1 - dist) / (IN_WAY.1 - IN_WAY.0)).min(1.0));
            }
        };
        near(player, 1.4);
        let c = cube(at);
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    let Some(those) = cubes.get(&(c + IVec3::new(x, y, z))) else { continue };
                    for &m in those.iter().filter(|m| **m != k && bodies[**m].2) {
                        near((bodies[m].0, bodies[m].1), 1.2);
                    }
                }
            }
        }
    }
    crowds
}

/// Ways through the warps for the creatures to find their way by
/// ([`procedural::NavGraph::links`]): for each end, where it was first seen
/// standing where it is and how long it's stood there since (s); the
/// ends the ways were last made for, as they were then (by their ids, with
/// whether each was open); and what's solid as last seen
/// ([`crate::edit::Edits::changes`]), how long it's been so (s), and as it
/// was when the ways were last made.
#[derive(Resource, Default)]
struct WarpLinks {
    still: Vec<(u64, Vec3, Quat, f32)>,
    made: Vec<(u64, Vec3, Quat, Vec2, bool)>,
    solid: (u32, f32),
    built: u32,
}

/// A warp's end that's stood this long (s) is linked into the nav graph;
/// moved further than this (m), or turned further (rad), it's moving.
const STILL: (f32, f32, f32) = (0.5, 0.05, 0.02);

/// The ways through the warps in the nav graph made again whenever the
/// warps' ends change (put up, taken down, opened, closed, moved more than
/// a little, a pair altered), of those that have stood still a moment
/// ([`STILL`]: one carried or falling has none till then); gone with them.
/// And again once what's solid has changed and then been left alone as long
/// (the ground raised under an end, a wall put up in front of one, a
/// building built again with its nodes: not at every touch of a brush).
/// None in a maze (it has no graph), where creatures go after what they see
/// through a warp by sight alone.
fn link_warps(time: Res<Time>, current: Option<ResMut<CurrentWorld>>, mut world: ResMut<CollisionWorld>, edits: Option<Res<crate::edit::Edits>>, mut state: ResMut<WarpLinks>) {
    let Some(mut current) = current else { return };
    if current.is_changed() {
        // (A new world: none made for it yet.)
        *state = WarpLinks::default();
    }
    let dt = time.delta_secs();
    let changes = edits.map_or(0, |e| e.changes());
    state.solid = if changes == state.solid.0 { (changes, state.solid.1 + dt) } else { (changes, 0.0) };
    if world.warps.is_empty() && state.still.is_empty() && state.made.is_empty() {
        state.built = changes;
        return;
    }
    let warps = &world.warps;
    let was = std::mem::take(&mut state.still);
    state.still = warps
        .gates()
        .iter()
        .map(|g| match was.iter().find(|s| s.0 == g.id) {
            Some(&(id, at, rot, t)) if at.distance(g.pos) < STILL.1 && rot.angle_between(g.rot) < STILL.2 => (id, at, rot, t + dt),
            _ => (g.id, g.pos, g.rot, 0.0),
        })
        .collect();
    let ready = |i: u32| state.still.get(i as usize).is_some_and(|s| s.3 >= STILL.0);
    let linked = |i: u32| ready(i) && ready(warps.gates()[i as usize].twin);
    let made: Vec<(u64, Vec3, Quat, Vec2, bool)> =
        (0..warps.gates().len() as u32).filter(|i| linked(*i)).map(|i| (state.still[i as usize].0, state.still[i as usize].1, state.still[i as usize].2, warps.gates()[i as usize].half, warps.open(i))).collect();
    let ids: Vec<bool> = (0..warps.gates().len() as u32).map(linked).collect();
    // (What's solid, left alone since it changed: not in the middle of a
    // stroke.)
    let settled = state.solid.1 >= STILL.0;
    if made == state.made && (state.built == changes || !settled) {
        return;
    }
    if settled {
        state.built = changes;
    }
    let Level::Procedural(w) = &mut current.bypass_change_detection().level else {
        state.made = made;
        return;
    };
    let (links, cut) = w.nav.warp_links(&mut world, |i| ids.get(i as usize).copied().unwrap_or(false));
    w.nav.set_links(links, cut);
    state.made = made;
}

/// The longest a creature's thought covers at once (s): one far off,
/// thinking every so many frames, makes up the time between in steps of
/// this.
const THINK_STEP: f32 = 0.1;

/// Whether a far creature staggered by `lod` thinks on `frame`, thinking
/// every `every` frames.
fn thinks_now(frame: u32, lod: u32, every: u32) -> bool {
    frame.wrapping_add(lod).is_multiple_of(every.max(1))
}

/// How many frames a far creature staggered by `lod` has, this one
/// counted, until the one before it next thinks (its last with what it
/// thought last: one, thinking every frame).
fn frames_left(frame: u32, lod: u32, every: u32) -> u32 {
    let every = every.max(1);
    every - frame.wrapping_add(lod) % every
}

/// The furthest a creature drawn on its way to where it is may be from
/// there (m): further (it's just been put somewhere, or gone through a
/// warp), it's drawn there at once.
const GLIDE: f32 = 3.0;

/// Where a creature drawn at `shown` is drawn this frame, its body at `to`
/// and `left` frames (this one counted) for getting there: an even share
/// of the way, so that it's there on the last, its body having gone all
/// the way at once when it thought. (Evenly from wherever it's drawn: its
/// body moved meanwhile, pushed out of someone's way, it's still there on
/// the last.)
fn glide(shown: Vec3, to: Vec3, left: u32) -> Vec3 {
    // (Drawn nowhere yet, it's not near.)
    let near = shown.distance_squared(to) < GLIDE * GLIDE;
    if left <= 1 || !near {
        return to;
    }
    shown + (to - shown) / left as f32
}

/// How far to move each of `bodies` to keep them from piling into each
/// other or the player (at `player`): those of a pair nearer than 0.75 m
/// across (and within 1.2 m up or down) are pushed apart, half the overlap
/// each; and each is pushed out of the player's way. Moving them rather
/// than the player keeps the camera out of walls; their own steps sort out
/// collisions.
///
/// Each looks only at those in the metre squares about its own, and adds
/// up its pushes in the order going over every pair would (those before it,
/// then those after it, then the player's), so they come out the same to
/// the last bit.
fn keep_apart(bodies: &[Vec3], player: Vec3) -> Vec<Vec3> {
    // Which square, as a number that sorts them by x, then z.
    let key = |x: i32, z: i32| ((x as u32 ^ 1 << 31) as u64) << 32 | (z as u32 ^ 1 << 31) as u64;
    let square = |p: Vec3| (p.x.floor().clamp(-1e9, 1e9) as i32, p.z.floor().clamp(-1e9, 1e9) as i32);
    let mut order: Vec<(u64, usize)> = bodies.iter().enumerate().map(|(k, p)| (key(square(*p).0, square(*p).1), k)).collect();
    order.sort_unstable();
    let push = |i: usize, j: usize| {
        let d = bodies[j] - bodies[i];
        let flat = Vec2::new(d.x, d.z);
        let dist = flat.length();
        (dist < 0.75 && d.y.abs() < 1.2).then(|| {
            let dir = if dist > 1e-4 { flat / dist } else { Vec2::X };
            Vec3::new(dir.x, 0.0, dir.y) * ((0.75 - dist) * 0.5)
        })
    };
    let mut near = Vec::new();
    let mut moves = vec![Vec3::ZERO; bodies.len()];
    // Going through them by square, those in the three rows of squares about
    // each (the row before, its own, the one after) come later in the order
    // as it goes on: where each row's run starts and ends only moves on.
    let mut runs = [(0, 0); 3];
    for &(_, k) in &order {
        let p = bodies[k];
        let (x, z) = square(p);
        near.clear();
        for (run, x) in runs.iter_mut().zip(x - 1..=x + 1) {
            let (from, to) = (key(x, z - 1), key(x, z + 1));
            while run.0 < order.len() && order[run.0].0 < from {
                run.0 += 1;
            }
            run.1 = run.1.max(run.0);
            while run.1 < order.len() && order[run.1].0 <= to {
                run.1 += 1;
            }
            near.extend(order[run.0..run.1].iter().map(|o| o.1).filter(|m| *m != k));
        }
        near.sort_unstable();
        for &m in &near {
            if m < k
                && let Some(shove) = push(m, k)
            {
                moves[k] += shove;
            } else if m > k
                && let Some(shove) = push(k, m)
            {
                moves[k] -= shove;
            }
        }
        let d = p - player;
        let flat = Vec2::new(d.x, d.z);
        let dist = flat.length();
        if dist < 0.75 && dist > 1e-4 && d.y.abs() < 1.4 {
            let dir = flat / dist;
            moves[k] += Vec3::new(dir.x, 0.0, dir.y) * (0.75 - dist);
        }
    }
    moves
}

/// [`keep_apart`] where up isn't the same everywhere: each of `bodies`
/// where it is and the way up there, the player likewise (`player`). A
/// pair are pushed apart across the ground between them (square to the
/// way up halfway between them), as near across and as near above or below
/// each other as on level ground; and each out of the player's way. Each
/// looks only at those in the cubes about its own, adding up its pushes in
/// the order going over every pair would.
fn keep_apart_round(bodies: &[(Vec3, Vec3)], (player, player_up): (Vec3, Vec3)) -> Vec<Vec3> {
    // (Big enough that any pair near enough to push is in cubes side by
    // side.)
    const CUBE: f32 = 1.5;
    let cube = |p: Vec3| (p / CUBE).floor().clamp(Vec3::splat(-1e9), Vec3::splat(1e9)).as_ivec3();
    let mut cubes: std::collections::HashMap<IVec3, Vec<usize>> = std::collections::HashMap::new();
    for (k, (p, _)) in bodies.iter().enumerate() {
        cubes.entry(cube(*p)).or_default().push(k);
    }
    // Across the ground from `a` to `b` (each where it is, and its up), and
    // how far up or down: by the way up halfway between.
    let split = |(a, ua): (Vec3, Vec3), (b, ub): (Vec3, Vec3)| {
        let up = (ua + ub).normalize_or(ua);
        let d = b - a;
        (d - up * d.dot(up), d.dot(up), up)
    };
    // How far `j` is pushed off `i` (and `i` the other way).
    let push = |i: usize, j: usize| {
        let (flat, rise, up) = split(bodies[i], bodies[j]);
        let dist = flat.length();
        (dist < 0.75 && rise.abs() < 1.2).then(|| {
            let dir = if dist > 1e-4 { flat / dist } else { up.any_orthonormal_vector() };
            dir * ((0.75 - dist) * 0.5)
        })
    };
    let mut moves = vec![Vec3::ZERO; bodies.len()];
    let mut near = Vec::new();
    for (k, &body) in bodies.iter().enumerate() {
        near.clear();
        let at = cube(body.0);
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    if let Some(those) = cubes.get(&(at + IVec3::new(x, y, z))) {
                        near.extend(those.iter().copied().filter(|m| *m != k));
                    }
                }
            }
        }
        near.sort_unstable();
        for &m in &near {
            if m < k
                && let Some(shove) = push(m, k)
            {
                moves[k] += shove;
            } else if m > k
                && let Some(shove) = push(k, m)
            {
                moves[k] -= shove;
            }
        }
        let (flat, rise, _) = split((player, player_up), body);
        let dist = flat.length();
        if dist < 0.75 && dist > 1e-4 && rise.abs() < 1.4 {
            moves[k] += flat / dist * (0.75 - dist);
        }
    }
    moves
}

/// This frame's attacks, now that everyone has moved: blows land, shots fly
/// (and stop at the first one not on the shooter's side they meet, or a
/// wall), javelins, energy balls, rockets, grenades and globs are sent off,
/// balls are called back, and bombers go off.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn attack(
    mut commands: Commands,
    mut attacks: ResMut<Attacks>,
    mut world: ResMut<CollisionWorld>,
    mut player: ResMut<Player>,
    mut combat: ResMut<Combat>,
    mut effects: ResMut<Effects>,
    mut cubes: ResMut<Props>,
    (settings, player_settings): (Res<EnemySettings>, Res<PlayerSettings>),
    (look, energy_assets, shell_assets): (Option<Res<JavelinLook>>, Option<Res<EnergyAssets>>, Option<Res<ShellAssets>>),
    arrow_look: Option<Res<crate::models::ArrowLook>>,
    (mut blasts, mut sfx, mut rng): (ResMut<Blasts>, ResMut<Sfx>, ResMut<CreatureRng>),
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
    // Those hit this frame: whom (and where, of a centipede), how hard, by
    // whom, and how they're thrown.
    // (Shots: where along the way, for where they land.)
    let mut hits: Vec<((Who, usize), f32, Entity, Vec3, Option<(Vec3, Vec3)>)> = Vec::new();
    let mut push = Vec3::ZERO;
    for (by, side, attack) in std::mem::take(&mut attacks.0) {
        let owner = |damage: f32| Owner { by: Who::Creature(by), side, damage };
        // (Sent off from a hand or a muzzle through a warp it stands at:
        // from the other end, going as it would through it.)
        let middle = creatures.get(by).ok().map(|(_, c)| c.brain.body.pos);
        let sent = |world: &CollisionWorld, from: Vec3, vel: Vec3| match middle {
            Some(m) => combat::sent_from(&world.warps, m, from, vel),
            None => (from, vel),
        };
        match attack {
            Attack::Melee { who, damage, push: shove } => {
                if who == Who::Player {
                    push += shove;
                }
                // (Coming in level from a little under its eyes.)
                let from = creatures.get(by).map(|(_, c)| c.brain.eye() - c.brain.body.up() * 0.2).ok();
                hits.push(((who, 0), damage, by, shove * 3.0, from.map(|f| (f, shove))));
            }
            Attack::Ram { who, damage, throw } => hits.push(((who, 0), damage, by, throw, None)),
            Attack::Cut { who, part, damage, throw, push: shove, line } => {
                if who == Who::Player {
                    push += shove;
                }
                hits.push(((who, part), damage, by, throw, Some(line)));
            }
            Attack::Shot { from, dir, damage, weapon } => {
                let (from, dir) = match middle.map(|m| world.warps.legs(m, from)) {
                    Some(legs) if legs.len() > 1 => (legs.last().to, legs.last().map.dir(dir)),
                    _ => (from, dir),
                };
                let (sound, pellets, spread) = match weapon {
                    Weapon::Shotgun => (Sound::ShotgunFire, SHOTGUN.4, SHOTGUN.2),
                    Weapon::Smg => (Sound::SmgFire, 1, 0.0),
                    Weapon::Rail => (Sound::RailFire, 1, 0.0),
                    _ => (Sound::GunFire, 1, 0.0),
                };
                sfx.cue(sound, Some(from), 0.9, 1.0);
                let by_side = (side.firing(player_settings.friendly_fire), Who::Creature(by));
                // (Through a creature's head, it does more: along the line
                // the shot came in along, the far one through a warp.)
                let head = |h: &Hitbox, (from, dir): (Vec3, Vec3)| match h.who {
                    Who::Creature(e) => creatures.get(e).map_or(1.0, |(_, c)| c.brain.head_hit(h.part, from, dir, player_settings.headshot)),
                    Who::Player => 1.0,
                };
                for _ in 0..pellets {
                    let dir = combat::scatter(dir, spread, &mut rng.0);
                    if weapon == Weapon::Rail {
                        let (shot, through) = combat::shoot_through(&mut world, &mut cubes, &mut effects, &boxes, by_side, from, dir, damage);
                        effects.beam_along(shot.drawn(from));
                        hits.extend(through.into_iter().map(|(h, line)| ((h.who, h.part), damage * head(&h, line), by, Vec3::ZERO, Some(line))));
                    } else {
                        let (shot, hit) = combat::shoot(&mut world, &mut cubes, &mut effects, &boxes, by_side, from, dir, damage);
                        effects.tracer_along(shot.drawn(from));
                        hits.extend(hit.map(|h| ((h.who, h.part), damage * head(&h, shot.line()), by, Vec3::ZERO, Some(shot.line()))));
                    }
                }
            }
            Attack::Arrow { from, vel, damage } => {
                let (from, vel) = sent(&world, from, vel);
                if let Some(look) = &arrow_look {
                    crate::bow::launch(&mut commands, look, from, vel, owner(damage));
                    sfx.cue(Sound::BowLoose, Some(from), 0.8, 1.05);
                }
            }
            Attack::Throw { throw, damage } => {
                let (origin, vel) = sent(&world, throw.origin, throw.vel);
                let throw = Throw { origin, vel, ..throw };
                if let Some(look) = &look {
                    javelin::launch(&mut commands, look, throw, owner(damage));
                    sfx.at(Sound::JavelinThrow, throw.origin);
                }
            }
            Attack::Ball { from, vel, damage } => {
                let (from, vel) = sent(&world, from, vel);
                if let Some(assets) = &energy_assets {
                    energy::launch(&mut commands, assets, from, vel, owner(damage));
                    sfx.at(Sound::EnergyThrow, from);
                }
            }
            Attack::Shell { kind, from, vel, damage } => {
                let (from, vel) = sent(&world, from, vel);
                if let Some(assets) = &shell_assets {
                    explosives::launch(&mut commands, assets, kind, from, vel, owner(damage));
                    match kind {
                        ShellKind::Rocket => sfx.at(Sound::RocketFire, from),
                        ShellKind::Grenade => sfx.at(Sound::GrenadeFire, from),
                        ShellKind::Glob => {}
                        ShellKind::Cannon => crate::vehicles::cannon_heard(&mut sfx, Some(from)),
                    }
                }
            }
            Attack::Recall => {
                for mut ball in balls.iter_mut().filter(|b| b.owned_by(Who::Creature(by))) {
                    ball.call_back();
                }
            }
            Attack::Burst => {
                // Where it stood: everyone near, its own kind too (but an
                // ally's spares the player's side).
                let Ok((_, c)) = creatures.get(by) else { continue };
                let strength = if side.against_player() { settings.strength } else { 1.0 };
                blasts.0.push(Blast {
                    at: c.brain.body.pos - c.brain.body.up() * 0.3,
                    radius: BOMB.0,
                    damage: BOMB.1 * strength,
                    push: BOMB.2,
                    by: Who::Creature(by),
                    spares: (side == Side::Ally && !player_settings.friendly_fire).then_some(Side::Ally),
                    splat: false,
                });
            }
        }
    }
    for ((who, part), damage, by, throw, line) in hits {
        match who {
            Who::Player => {
                combat.hurt(damage);
                // (Upwards as the player stands.)
                let f = player.frame;
                let lifts = f.rise(throw) > 0.0;
                let thrown = if lifts { throw } else { Vec3::ZERO };
                player.launch(thrown);
                // (Where it landed, for a ragdoll it lays down: as on a
                // creature, along the shot or the blow nearest the body's
                // middle, no higher or lower than the body.)
                let middle = player.pos;
                let (at, dir) = match line {
                    Some((from, dir)) => (from + dir * dir.dot(middle - from).max(0.0), dir),
                    None => (middle, throw.normalize_or_zero()),
                };
                let reach = if player.mode == MoveMode::Walk { player.half() } else { 0.0 } + RADIUS;
                let at = held_between(f, at, f.rise(middle) - reach, f.rise(middle) + reach);
                player.struck(at, Landed::push(dir, damage, throw), thrown);
                // (A blow, not a shot.)
                if throw != Vec3::ZERO {
                    sfx.cue(Sound::Punch, None, if lifts { 1.3 } else { 1.0 }, 1.0);
                }
            }
            Who::Creature(e) => {
                if let Ok((_, mut c)) = creatures.get_mut(e) {
                    let b = &mut c.brain;
                    b.wound(part, damage, Who::Creature(by));
                    // (Where it landed: along the shot or the blow nearest
                    // its middle, no higher or lower than it is, a
                    // centipede's segments aside; else at its middle.)
                    let middle = b.body.pos;
                    let (at, dir) = match line {
                        Some((from, dir)) => (from + dir * dir.dot(middle - from).max(0.0), dir),
                        None => (middle, throw.normalize_or_zero()),
                    };
                    let f = b.body.frame;
                    let (low, high, r) = b.species.shape_along(middle, f.up(), b.body.mode == MoveMode::Fly);
                    let at = if b.species == Species::Centipede { at } else { held_between(f, at, f.rise(low) - r, f.rise(high) + r) };
                    b.struck(at, dir, damage, throw);
                    sfx.cry(b.species, Cry::Hurt, b.body.pos, 1.0);
                }
            }
        }
    }
    if push != Vec3::ZERO {
        player.vel += push.normalize() * 5.0;
    }
}

/// How hard a sword in a creature's hand throws whoever it cuts (m/s).
const SWORD_THROW: f32 = 3.0;

/// Creatures' swords and hammers, swung as the player swings them
/// ([`crate::sword::Arm`]): raised while the blow's wound up (the swing
/// picked then: across, from whichever side has room; from overhead; a
/// stab), aimed at what it's after; when the blow falls the blade sweeps
/// its arc out from the eye, as wide as the player's does, through whoever
/// it harms (each once: through the head, harder), crates knocked aside
/// and a wall stopping it. A blow let go of (knocked down, into a vehicle,
/// its quarry lost) springs back to rest.
#[allow(clippy::too_many_arguments)]
fn slash(
    time: Res<Time>,
    game: Res<GameState>,
    (settings, player_settings): (Res<EnemySettings>, Res<PlayerSettings>),
    mut world: ResMut<CollisionWorld>,
    mut cubes: ResMut<Props>,
    (mut effects, mut sfx): (ResMut<Effects>, ResMut<Sfx>),
    player: Res<Player>,
    mut attacks: ResMut<Attacks>,
    mut creatures: Query<(Entity, &mut Creature)>,
) {
    use crate::sword::{Stage, Wielder};
    if !game.simulating() {
        return;
    }
    let dt = time.delta_secs().min(0.1);
    let busy = |c: &Creature| c.brain.arm.stage != Stage::Rest || c.brain.arm.swing.out();
    let swinging: Vec<Entity> = creatures.iter().filter(|(_, c)| busy(c)).map(|(e, _)| e).collect();
    if swinging.is_empty() {
        return;
    }
    let mut boxes: Option<Vec<Hitbox>> = None;
    let arc = player_settings.sword_arc.to_radians();
    for e in swinging {
        let Ok((_, mut c)) = creatures.get_mut(e) else { continue };
        let b = &mut c.brain;
        // (Its mind gave the blow up, or it can't go on with it.)
        let given_up = b.arm.stage == Stage::Raise && b.blow.is_none();
        if given_up || !b.alive() || b.limp || !b.swings() {
            b.arm.drop();
        }
        // Aimed at what it's after, as far up or down as an arm goes.
        let (eye, f) = (b.eye(), b.body.frame);
        if b.arm.stage != Stage::Rest {
            let to = b.focus.map_or(Vec3::ZERO, |at| at - eye);
            let level = f.flat(to).length();
            b.arm.pitch = if level > 0.2 { f.rise(to).atan2(level).clamp(-1.1, 1.1) } else { 0.0 };
        }
        let look = f.look(b.body.yaw, b.arm.pitch);
        let (wind, reach, damage, _) = b.blow_of();
        let (reach, weapon) = (reach + LUNGE_REACH, b.weapon);
        // (In a vehicle: its swing's picked as if it weren't in one, and
        // what comes of the blade meeting it is [`crate::sword::sweep`]'s
        // to say.)
        let seat = b.vehicle.and_then(|v| cubes.boxes_of(v));
        world.inside = seat.clone().unwrap_or(0..0);
        let (begun, cutting) = b.arm.go(&mut world, &cubes, (eye, look), weapon, wind, arc, reach, dt);
        world.inside = 0..0;
        let hammer = weapon == Weapon::Hammer;
        if begun {
            sfx.cue(Sound::SwordSwing, Some(eye), 0.9, if hammer { 0.62 } else { 1.0 });
        }
        if !cutting {
            continue;
        }
        let (side, anyone, strength) = (b.side, b.arm.anyone, b.strength(&settings));
        let mut swing = std::mem::take(&mut b.arm.swing);
        let boxes = boxes.get_or_insert_with(|| {
            let mut boxes = vec![Hitbox::player(&player)];
            for (e, c) in &creatures {
                if c.brain.alive() {
                    c.brain.hitboxes(Who::Creature(e), &mut boxes);
                }
            }
            boxes
        });
        let from = side.firing(player_settings.friendly_fire);
        let harmed: Vec<Hitbox> = boxes.iter().filter(|h| h.who != Who::Creature(e) && (anyone || from.harms(h.side))).copied().collect();
        let by = Wielder { eye, look, frame: f, reach, force: 1.0, hammer, damage, seat: seat.clone() };
        for cut in crate::sword::sweep(&mut swing, &by, &mut world, &mut cubes, &mut effects, &mut sfx, &harmed) {
            let h = cut.hit;
            let times = match h.who {
                Who::Creature(other) => creatures.get(other).map_or(1.0, |(_, c)| c.brain.head_hit(h.part, cut.from, cut.dir, player_settings.headshot)),
                Who::Player => 1.0,
            };
            let (throw, push) = match hammer {
                true => ((cut.throw + f.up() * 0.45).normalize_or(cut.throw) * HAMMER_THROW, Vec3::ZERO),
                false => (cut.throw * SWORD_THROW, cut.throw),
            };
            attacks.0.push((e, side, Attack::Cut { who: h.who, part: h.part, damage: damage * strength * times, throw, push, line: (cut.from, cut.dir) }));
            sfx.at(if hammer { Sound::HammerHit } else { Sound::SwordHit }, cut.at);
            effects.impact(cut.at, -cut.dir, cut.sweep, crate::effects::Struck::Creature(h.side), false);
        }
        if let Ok((_, mut c)) = creatures.get_mut(e) {
            c.brain.arm.swing = swing;
        }
    }
}

/// Centipedes that lost segments come apart (see [`Brain::split`]), with a
/// splash where each one was; the pieces go on as centipedes of their own
/// (still counted as spawned, if the one they came from was).
#[allow(clippy::too_many_arguments)]
pub fn split_centipedes(
    mut commands: Commands,
    game: Res<GameState>,
    assets: Option<Res<CreatureAssets>>,
    mut rng: ResMut<CreatureRng>,
    (mut effects, mut gibs): (ResMut<Effects>, ResMut<Gibs>),
    mut creatures: Query<(&mut Creature, Option<&Spawned>)>,
    sprites: Query<(&Transform, &MeshMaterial3d<FacingLook>), With<CreatureSprite>>,
) {
    let Some(assets) = assets else { return };
    for (mut c, spawned) in &mut creatures {
        let c = &mut *c;
        // (Lying limp, it gets up first, and its model's posed where it
        // lies: see [`crate::ragdoll`].)
        if c.brain.species != Species::Centipede || !c.brain.alive() || c.brain.limp || c.brain.rising > 0.0 {
            continue;
        }
        c.lost.clear();
        let side = c.brain.side;
        for (k, segment) in c.brain.segments.iter().enumerate().filter(|(_, s)| s.health <= 0.0) {
            c.lost.push(k);
            // (Up and down; where up isn't the same everywhere, off what it
            // was on.)
            let up = if c.brain.body.frame.level() { Vec3::Y } else { segment.up };
            for (normal, dir) in [(up, -up), (-up, up)] {
                effects.impact(segment.pos, normal, dir, Struck::Creature(side), false);
            }
            // Its picture torn apart (with sprites shown; its model's done
            // in [`crate::models`]). (Turned as it's drawn in the world: its
            // creature stands in its body's frame.)
            if let Some((tf, look)) = c.sprites.get(k).and_then(|s| sprites.get(*s).ok()).filter(|_| !game.models) {
                let frame = c.frames.get(k).copied().unwrap_or(0);
                let drawn = if k == 0 { &assets.drawn[Species::Centipede as usize] } else { &assets.segment_drawn };
                let mask = drawn.get(frame).copied().unwrap_or(drawn[0]);
                let size = Species::Centipede.size();
                let turn = c.brain.body.frame.0 * tf.rotation;
                tear_picture(&mut commands, &mut gibs, &assets, &look.0, mask, (segment.pos, turn, false), (size, c.brain.body.frame), Vec3::ZERO, &mut rng.0);
            }
        }
        if c.lost.is_empty() {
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

/// Which of its pictures a creature shows (see [`Species::frames`]): its
/// two of moving, going or not; hurt (or dead, or stunned); or what it's up
/// to.
fn frame(b: &Brain, anim: f32, moving: bool) -> usize {
    let hurt = b.species.hurt_frame();
    if b.hurt > 0.0 || !b.alive() {
        return hurt;
    }
    let step = |rate: f32| (anim * rate) as usize % 2;
    let going = |rate: f32| if moving { step(rate) } else { 0 };
    match (b.species, b.act) {
        (Species::Walker, _) => going(4.5),
        (Species::Stalker, _) => going(7.0),
        // The tail flicking.
        (Species::Ghost, _) => step(3.0),
        (Species::Fly, _) => step(9.0),
        (Species::Centipede, _) => 0,
        (Species::Brute, Act::Charge(..)) => 3,
        // Stamping.
        (Species::Brute, Act::WindUp(_)) => step(11.0),
        (Species::Brute, Act::Stunned(_)) => hurt,
        (Species::Brute, _) => going(3.0),
        // Flashing as the fuse burns.
        (Species::Bomber, Act::Fuse(_)) => [3, 0][step(16.0)],
        (Species::Bomber, _) => going(9.0),
        (Species::Spitter, _) if b.pose > 0.3 => 3,
        (Species::Spitter, _) => step(1.6),
        (Species::Hopper, Act::Leap) => 3,
        (Species::Hopper, Act::Crouch(_)) => 1,
        (Species::Hopper, _) => 0,
        // Reaching out, close to (as it was when last no one looked).
        (Species::Statue, _) => (b.pose > 0.5) as usize,
        (Species::Turtle, Act::Shell(_)) => 2,
        (Species::Turtle, _) => going(3.0),
        (Species::Sheep, _) if moving => step(6.0),
        (Species::Sheep, _) => [0, 2][(b.pose > 0.5) as usize],
        (Species::Pigeon, _) if b.body.mode == MoveMode::Fly => 2 + step(12.0),
        (Species::Pigeon, _) if moving => step(8.0),
        // Pecking.
        (Species::Pigeon, _) => (b.pose > 0.5 && step(2.5) == 1) as usize,
    }
}

/// Sprites: face the camera, flap or step, flinch, and killed, come apart
/// (with sprites shown); a centipede's where its segments are, their legs
/// going; those drawn side-on turned the way they're going.
fn animate(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    (assets, mut gibs): (Res<CreatureAssets>, ResMut<Gibs>),
    cameras: Query<&Transform, (With<MainCamera>, Without<CreatureSprite>)>,
    mut creatures: Query<(Entity, &mut Creature)>,
    mut sprites: Query<(&mut Transform, &mut MeshMaterial3d<FacingLook>), With<CreatureSprite>>,
) {
    let Ok(camera) = cameras.single() else { return };
    let (yaw, _, _) = camera.rotation.to_euler(EulerRot::YXZ);
    // (Still, while the simulation's paused.)
    let dt = if game.simulating() { time.delta_secs() } else { 0.0 };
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
        let f = b.body.frame;
        // (Up walls too, one that goes up them.)
        let moving = if species.crawls() { b.body.vel.length() } else { across(f, b.body.vel).0 } > 0.3 && !b.borne();
        // (Its pictures are in its frame, which it stands in: facing the
        // camera, as the camera's turned in that; standing up along its up,
        // turned about it to face the camera.)
        let (camera_turn, yaw) = match f.level() {
            true => (camera.rotation, yaw),
            false => {
                let turn = f.0.inverse() * camera.rotation;
                (turn, turn.to_euler(EulerRot::YXZ).0)
            }
        };
        if species == Species::Centipede {
            // Up walls too.
            let moving = b.body.vel.length() > 0.3 && !b.borne();
            for (k, (&sprite, segment)) in c.sprites.iter().zip(&b.segments).enumerate() {
                let Ok((mut tf, mut material)) = sprites.get_mut(sprite) else { continue };
                // The legs ripple down the body.
                let frame = match (segment.hurt > 0.0, moving) {
                    (true, _) => 2,
                    (false, true) => (c.anim * 7.0 + k as f32 * 0.5) as usize % 2,
                    (false, false) => 0,
                };
                if frame != c.frames[k] {
                    let looks = if k == 0 { &assets.looks[side][Species::Centipede as usize][..] } else { &assets.segment[side][..] };
                    material.0 = looks[frame].clone();
                    c.frames[k] = frame;
                }
                tf.translation = f.local(segment.pos - b.body.pos);
                tf.rotation = camera_turn;
            }
            continue;
        }
        let Some(Ok((mut tf, mut material))) = c.sprites.first().map(|s| sprites.get_mut(*s)) else { continue };
        let frame = frame(b, c.anim, moving);
        if frame != c.frames[0] {
            material.0 = assets.looks[side][species as usize][frame].clone();
            c.frames[0] = frame;
        }
        tf.rotation = match species {
            Species::Fly | Species::Stalker => camera_turn,
            _ => Quat::from_rotation_y(yaw),
        };
        // Killed: torn into pieces at once, flying apart (a bomber's, in its
        // own blast, harder), the picture gone. (Its model comes apart in its
        // own way: [`crate::models`].)
        if !b.alive() {
            if !c.torn && !game.models {
                c.torn = true;
                let drawn = &assets.drawn[species as usize];
                let mask = drawn.get(c.frames[0]).copied().unwrap_or(drawn[0]);
                let at = (b.body.pos + f.out(tf.translation), f.0 * tf.rotation, c.flip);
                let vel = b.body.vel + if species == Species::Bomber { f.up() * 4.0 } else { Vec3::ZERO };
                let mut rng = Rng::new(entity.to_bits());
                tear_picture(&mut commands, &mut gibs, &assets, &material.0, mask, at, (species.size(), f), vel, &mut rng);
            }
            if c.torn {
                tf.scale = Vec3::splat(1e-4);
                continue;
            }
        }
        // A bomber swelling as its fuse burns.
        let size = match b.act {
            Act::Fuse(left) if b.alive() => 1.0 + 0.3 * (1.0 - left / FUSE.1) + 0.06 * (40.0 * c.anim).sin(),
            _ => 1.0,
        };
        // Drawn facing right: turned about when it's going left, as seen
        // from here (and left alone going towards or away).
        if species.side_on() {
            let across = (b.body.frame.turned(b.body.yaw) * Vec3::NEG_Z).dot(camera.rotation * Vec3::X);
            if across.abs() > 0.25 {
                c.flip = across < 0.0;
            }
        }
        // Winding up a blow: drawing itself up, shaking as it's about to
        // fall; the blow: lunging at it, squashed.
        let (wind, blow) = (b.winding(), (c.swing / 0.35).clamp(0.0, 1.0));
        let shake = if wind > 0.6 { 0.03 * (60.0 * c.anim).sin() } else { 0.0 };
        let stretch = Vec2::new(1.0 - 0.1 * wind + 0.14 * blow + shake, 1.0 + 0.18 * wind - 0.12 * blow);
        tf.scale = Vec3::new(if c.flip { -size } else { size } * stretch.x, size * stretch.y, size);
        let ahead = Quat::from_rotation_y(b.body.yaw) * Vec3::NEG_Z;
        let float = match species {
            // Ghosts float.
            Species::Ghost => 0.06 * (2.2 * c.anim).sin(),
            _ => 0.0,
        };
        tf.translation = ahead * (0.3 * blow) + Vec3::Y * (species.lift() + float + species.size() * 0.09 * (stretch.y - 1.0));
        // In a vehicle: smaller, about its eyes (its head and shoulders seen
        // over the door).
        if b.in_vehicle() && b.alive() {
            tf.scale *= 0.55;
            tf.translation = Vec3::Y * (player::EYE - 0.3);
        }
    }
}

/// Buzzing stops while the game is paused.
fn pause_buzz(game: Res<GameState>, sinks: Query<&SpatialAudioSink, With<Buzz>>) {
    for sink in &sinks {
        match (game.simulating(), sink.is_paused()) {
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

    #[test]
    fn pictures_come_apart_where_something_is_drawn() {
        // Every picture has pieces with something in them, and empty ones
        // (round its edges) that aren't torn off as pieces of nothing.
        for (species, pngs) in Species::ALL.iter().zip(SPRITES) {
            for png in pngs.iter().chain(SEGMENTS) {
                let mask = drawn(png);
                assert!(mask != 0 && mask != u64::MAX, "{species:?}: {mask:064b}");
                assert!(mask.count_ones() >= 4, "{species:?}: {mask:064b}");
            }
        }
    }

    #[test]
    fn each_kind_of_picture_turns_to_face_whoever_sees_it_its_own_way_and_so_do_its_pieces() {
        // Flies and centipedes face the way a camera looks; the rest stand
        // along their up, turned about it; torn apart, the pieces spin as
        // they face it (see `crate::facing`).
        let assets = CreatureAssets {
            quad: vec![Handle::default(); Species::COUNT],
            looks: vec![vec![vec![Handle::default(); 8]; Species::COUNT]; COLORS.len()],
            segment: vec![std::array::from_fn(|_| Handle::default()); COLORS.len()],
            buzz: [Handle::default(), Handle::default()],
            pieces: vec![Handle::default(); PIECES * PIECES],
            drawn: Vec::new(),
            segment_drawn: Vec::new(),
        };
        let mut w = World::new();
        let made: Vec<(Species, Entity)> = {
            let (mut commands, mut rng) = (w.commands(), Rng::new(5));
            Species::ALL.iter().map(|&s| (s, spawn(&mut commands, &assets, Brain::new(s, Vec3::ZERO, 1.0, &mut Rng::new(4)), &mut rng))).collect()
        };
        w.flush();
        let tag = |w: &World, e: Entity| w.get::<bevy::mesh::MeshTag>(e).cloned();
        for (species, e) in made {
            let sprites = w.get::<Creature>(e).expect("a creature").sprites.clone();
            assert!(!sprites.is_empty() && sprites.iter().all(|&s| tag(&w, s) == Some(species.facing().tag())), "{species:?}");
        }
        assert!(Species::Fly.facing() == Way::Face && Species::Centipede.facing() == Way::Face && Species::Walker.facing() == Way::Upright);
        let mut gibs = Gibs::new(100);
        {
            let mut commands = w.commands();
            let at = (Vec3::ZERO, Quat::IDENTITY, false);
            tear_picture(&mut commands, &mut gibs, &assets, &Handle::default(), 0b1011, at, (1.0, Frame::LEVEL), Vec3::ZERO, &mut Rng::new(6));
        }
        w.flush();
        let pieces: Vec<Entity> = w.query_filtered::<Entity, With<Mesh3d>>().iter(&w).filter(|&e| w.get::<ChildOf>(e).is_some_and(|c| w.get::<Debris>(c.parent()).is_some())).collect();
        assert!(pieces.len() == 3 && pieces.iter().all(|&p| tag(&w, p) == Some(Way::Spin.tag())), "{pieces:?}");
    }

    fn melee(out: &Outcome) -> bool {
        matches!(out.attack, Some(Attack::Melee { .. }))
    }

    #[test]
    fn shots_through_the_head_are_headshots() {
        let mut rng = Rng::new(1);
        let eye = Vec3::new(0.0, 1.45, 0.0);
        let aim = |at: Vec3| (at - eye).normalize();
        // A walker 5 m off: its head, not its chest (nor just past its head).
        let walker = Brain::new(Species::Walker, Vec3::new(0.0, HALF + RADIUS, -5.0), 1.0, &mut rng);
        let middle = walker.body.pos;
        assert!(walker.headshot(0, eye, aim(middle + Vec3::Y * 0.55)));
        assert!(!walker.headshot(0, eye, aim(middle - Vec3::Y * 0.25)));
        assert!(!walker.headshot(0, eye, aim(middle + Vec3::new(0.5, 0.55, 0.0))));
        assert_eq!(walker.head_hit(0, eye, aim(middle + Vec3::Y * 0.55), 1.5), 1.5);
        assert_eq!(walker.head_hit(0, eye, aim(middle), 1.5), 1.0);
        // Nor from behind the shooter.
        assert!(!walker.headshot(0, eye, -aim(middle + Vec3::Y * 0.55)));
        // A turtle's head is out in front, but not in its shell.
        let mut turtle = Brain::new(Species::Turtle, Vec3::new(0.0, HALF + RADIUS, -5.0), 1.0, &mut rng);
        turtle.body.yaw = 0.0;
        let head = turtle.body.pos + Vec3::new(0.0, -0.62, -0.44);
        assert!(turtle.headshot(0, eye, aim(head)));
        turtle.act = Act::Shell(5.0);
        assert!(!turtle.headshot(0, eye, aim(head)));
        // A centipede's is its first segment, whatever the line.
        let centipede = Brain::new(Species::Centipede, Vec3::new(0.0, HALF + RADIUS, -5.0), 1.0, &mut rng);
        assert!(centipede.headshot(0, eye, Vec3::X) && !centipede.headshot(3, eye, aim(middle)));
    }

    /// A walker in the middle of `a` after the player, who comes from the
    /// middle of `b` at `speed` and stops `short` of it; once the walker
    /// starts winding up, the player goes back the way they came at
    /// `back` (none: stays). How far apart they were when it began winding
    /// up, and whether it hit them.
    fn come_at_a_walker(back: Option<f32>, speed: f32, short: f32) -> (Option<f32>, bool) {
        let (current, mut world) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(9);
        let (a, b, _) = neighbours(&current, true)[0];
        let mut walker = Brain::new(Species::Walker, standing(&current, a).pos, 1.0, &mut rng);
        walker.alert(Who::Player);
        let mut player = standing(&current, b);
        let way = Vec3::new(walker.body.pos.x - player.pos.x, 0.0, walker.body.pos.z - player.pos.z).normalize();
        let (mut began, mut retreating) = (None, false);
        for _ in 0..(3.0 / DT) as usize {
            let gap = Vec2::new(walker.body.pos.x - player.pos.x, walker.body.pos.z - player.pos.z).length();
            player.vel = match (retreating, back) {
                (true, Some(back)) => -way * back,
                _ if gap > short => way * speed,
                _ => Vec3::ZERO,
            };
            player.pos += player.vel * DT;
            let mut senses = Senses::new(&mut world, &current, &player, Some(b));
            let out = walker.think(&mut senses, &cfg, &mut rng, DT);
            if walker.blow.is_some() && began.is_none() {
                began = Some(gap);
                retreating = true;
            }
            if melee(&out) {
                return (began, true);
            }
            if out.swung {
                return (began, false);
            }
        }
        (began, false)
    }

    #[test]
    fn blows_are_wound_up_ahead_and_fall_on_whoever_is_there() {
        let reach = Species::Walker.reach();
        // Sprinting at it: it winds up before they're in reach, and the blow
        // lands as they get there.
        let (began, hit) = come_at_a_walker(None, 9.0, 0.6);
        assert!(began.is_some_and(|gap| gap > reach + 1.0) && hit, "wound up {began:?} away, hit {hit}");
        // Walking up to it and stepping straight back as it winds up: the
        // blow falls on no one.
        let (began, hit) = come_at_a_walker(Some(6.0), 2.0, 1.0);
        assert!(began.is_some() && !hit, "wound up {began:?} away, hit {hit}");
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
        let (pos, head) = (p.pos, p.eye());
        Target { who, side, pos, head, vel: Vec3::ZERO, cell: Some(cell), species: Some(Species::Walker), afraid: false, ready: false }
    }

    #[test]
    fn one_with_an_order_goes_there_on_either_side_and_only_the_urgent_pass_up_a_fight() {
        let (current, mut world) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let (start, goal) = (current.start(), current.goal());
        let there = standing(&current, goal).pos;
        // (The player well out of it.)
        let mut player = standing(&current, start);
        player.pos.y += 500.0;
        for side in [Side::Ally, Side::Enemy] {
            let mut rng = Rng::new(5);
            let mut b = Brain::new(Species::Walker, standing(&current, start).pos, 1.0, &mut rng).with_side(side);
            b.order = Some(Order { at: there, cell: Some(goal), near: 1.0, urgent: false, pass: false });
            // Through the maze to where it's told, and it stays there.
            let mut t = 0.0;
            while b.body.pos.distance(there) > 1.2 || t < 5.0 {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                b.think(&mut senses, &cfg, &mut rng, DT);
                t += DT;
                assert!(t < 200.0, "{side:?}: got to {} on the way to {there}", b.body.pos);
            }
            for _ in 0..(3.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                b.think(&mut senses, &cfg, &mut rng, DT);
            }
            assert!(b.body.pos.distance(there) < 1.2 && !b.hunting(), "{side:?}: wandered off to {}", b.body.pos);
        }
        // Someone to fight in view on the way: it goes for them, unless
        // it's to get there whoever's about.
        let (a, b, _) = neighbours(&current, true).into_iter().find(|n| n.0 == start || n.1 == start).unwrap();
        let enemy = creature_at(&current, if a == start { b } else { a }, Side::Enemy, 7);
        for urgent in [false, true] {
            let mut rng = Rng::new(5);
            let mut b = Brain::new(Species::Walker, standing(&current, start).pos, 1.0, &mut rng).with_side(Side::Ally);
            b.order = Some(Order { at: there, cell: Some(goal), near: 1.0, urgent, pass: false });
            let d = enemy.pos - b.body.pos;
            b.body.yaw = (-d.x).atan2(-d.z);
            let mut fought = false;
            for _ in 0..(4.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                senses.targets.push(enemy);
                let out = b.think(&mut senses, &cfg, &mut rng, DT);
                fought |= b.hunting() || out.attack.is_some() || out.spotted;
            }
            assert_eq!(fought, !urgent, "urgent {urgent}: hunting {:?}", b.quarry);
        }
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
    fn off_the_world_a_creature_is_put_back_killed_or_left_as_the_settings_say() {
        let (current, mut world) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let player = standing(&current, 0);
        let home = standing(&current, 5).pos;
        for oob in OutOfBounds::ALL {
            let mut rng = Rng::new(5);
            let mut b = Brain::new(Species::Walker, home, 1.0, &mut rng);
            b.body.pos.y = current.fall_limit() - 5.0;
            let mut senses = Senses::new(&mut world, &current, &player, Some(0));
            senses.out_of_bounds = oob;
            b.think(&mut senses, &cfg, &mut rng, DT);
            let back = b.body.pos.distance(home) < 0.5;
            let want = match oob {
                OutOfBounds::Warp => (true, true),
                OutOfBounds::Kill => (false, false),
                OutOfBounds::Nothing => (false, true),
            };
            assert_eq!((back, b.alive()), want, "{oob:?}: at {}, alive {}", b.body.pos, b.alive());
        }
        // A centipede killed so: every segment.
        let mut rng = Rng::new(5);
        let mut c = Brain::new(Species::Centipede, home, 1.0, &mut rng);
        c.kill();
        assert!(c.segments.iter().all(|s| s.health <= 0.0) && c.split(&mut rng).is_empty() && !c.alive());
    }

    #[test]
    fn hurt_by_its_own_side_a_creature_doesnt_turn_on_them() {
        // An ally shot by the player (friendly fire), an enemy by another
        // enemy: hurt, but neither goes after the one that hurt it (not for
        // a moment). Hurt by a fall, a creature goes after no one.
        let (current, mut world) = maze_world(false, 2);
        let pairs = round_the_corner(&current, &mut world);
        let (from, to) = pairs[pairs.len() / 2];
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(5);
        let player = standing(&current, to);
        let mut ally = Brain::new(Species::Walker, standing(&current, from).pos, 1.0, &mut rng).with_side(Side::Ally);
        ally.wound(0, 10.0, Who::Player);
        for _ in 0..(20.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, Some(to));
            let out = ally.think(&mut senses, &cfg, &mut rng, DT);
            assert!(out.attack.is_none() && !ally.hunting(), "an ally shot by the player turned on them");
        }
        assert!(ally.health < ally.full);
        let other = creature_at(&current, to, Side::Enemy, 7);
        let mut enemy = Brain::new(Species::Walker, standing(&current, from).pos, 1.0, &mut rng);
        enemy.wound(0, 10.0, other.who);
        for _ in 0..(20.0 / DT) as usize {
            // (The player out of the way.)
            let mut senses = Senses::new(&mut world, &current, &standing(&current, pairs[0].0), Some(pairs[0].0));
            senses.targets.push(other);
            let attack = enemy.think(&mut senses, &cfg, &mut rng, DT).attack;
            let after = enemy.quarry.filter(|_| enemy.hunting());
            assert!(after != Some(other.who) && !matches!(attack, Some(Attack::Melee { who, .. }) if who == other.who), "an enemy hurt by another turned on it");
        }
        let mut fallen = Brain::new(Species::Walker, standing(&current, from).pos, 1.0, &mut rng);
        assert!(!fallen.harm(0, 10.0) && !fallen.hunting() && fallen.health < fallen.full);
    }

    /// A floating-islands world laid out as `layout`, from `seed`.
    fn islands_world(layout: crate::procedural::IslandLayout, seed: u64) -> (CurrentWorld, CollisionWorld) {
        use crate::procedural::{IslandSettings, Kind, ProcSettings};
        let procedural = ProcSettings { kind: Kind::Islands, islands: IslandSettings { layout, ..default() }, ..default() };
        let settings = MazeSettings { category: crate::Category::Procedural, procedural, seed, ..default() };
        let mut w = crate::procedural::generate(&settings.procedural, seed).expect("an islands world");
        let world = CollisionWorld::with_panes(std::mem::take(&mut w.collision), std::mem::take(&mut w.panes), w.cell);
        (CurrentWorld { level: Level::Procedural(Box::new(w)), settings, generation_ms: 0.0, triangles: 0, vertices: 0 }, world)
    }

    /// How a run across islands went: how far along the player's way it got
    /// (and whether to the end), and for the ally and the enemy, how often
    /// each fell off the world, how long each stood at an edge, how far each
    /// ended up from the player, and how long each was more than 15 m off.
    #[derive(Debug, Default)]
    struct IslandRun {
        reached: usize,
        of: usize,
        fell: [u32; 2],
        at_edge: [f32; 2],
        apart: [f32; 2],
        behind: [f32; 2],
    }

    /// The player walking the islands' way from the start to the goal (off
    /// each drop as the way goes), an ally walker following and an enemy
    /// walker after them, for at most `seconds`.
    fn island_run(current: &CurrentWorld, world: &mut CollisionWorld, seconds: f32, seed: u64) -> IslandRun {
        let cfg = EnemySettings::default();
        let settings = PlayerSettings::default();
        let mut rng = Rng::new(seed);
        let route = current.route_points(&current.path_to_goal(current.start()));
        let start = current.cell_floor(current.start());
        let mut player = Player::default();
        player.pos = start + Vec3::Y * (HALF + RADIUS + 0.05);
        let mut ally = Brain::new(Species::Walker, start + Vec3::new(1.5, HALF + RADIUS + 0.05, 1.0), 1.0, &mut rng).with_side(Side::Ally);
        let mut enemy = Brain::new(Species::Walker, start + Vec3::new(-1.5, HALF + RADIUS + 0.05, 2.5), 1.0, &mut rng);
        enemy.alert(Who::Player);
        let mut run = IslandRun { of: route.len(), ..default() };
        let mut next = 1;
        for _ in 0..(seconds / DT) as usize {
            // The player: at the next point of the way, on to the one after
            // (or, fallen past it off a drop, likewise).
            let feet = player.pos.y - HALF - RADIUS;
            while let Some(p) = route.get(next)
                && (Vec2::new(p.x - player.pos.x, p.z - player.pos.z).length() < 0.6 || (!player.grounded && feet < p.y - 1.5))
            {
                next += 1;
            }
            run.reached = next.min(route.len());
            if next >= route.len() && player.grounded {
                break;
            }
            let aim = route.get(next).copied().unwrap_or(player.pos);
            let d = aim - player.pos;
            player.yaw = (-d.x).atan2(-d.z);
            let input = MoveInput { dir: if Vec2::new(d.x, d.z).length() > 0.1 { Vec2::Y } else { Vec2::ZERO }, ..default() };
            player::step(&mut player, world, &settings, input, DT);
            assert!(player.pos.y > current.fall_limit(), "the player fell off the world (the test's way is wrong): towards {aim} (point {next} of {}), last {:?}", route.len(), route.get(next.saturating_sub(2)..next));
            let cell = current.locate(player.pos, None, world);
            // (Each on its own: the two would only fight each other.)
            for (k, b) in [&mut ally, &mut enemy].into_iter().enumerate() {
                let was = b.body.pos;
                let mut senses = Senses::new(world, current, &player, cell);
                senses.me = Some(Who::Creature(Entity::from_raw_u32(k as u32 + 1).unwrap()));
                b.think(&mut senses, &cfg, &mut rng, DT);
                if b.body.pos.distance(was) > 5.0 {
                    run.fell[k] += 1;
                }
                if b.at_edge {
                    run.at_edge[k] += DT;
                }
                let apart = b.body.pos.distance(player.pos);
                run.apart[k] = apart;
                if apart > 15.0 {
                    run.behind[k] += DT;
                }
            }
        }
        run
    }

    #[test]
    fn allies_follow_the_player_across_islands() {
        use crate::procedural::IslandLayout;
        // Down a descent (off each drop the way goes): the ally keeps up,
        // never falling, never left at an edge; the enemy never falls
        // either (it may lose track of the player, quicker than it, and
        // give up the hunt, as it would anywhere).
        for seed in 1..=4 {
            let (current, mut world) = islands_world(IslandLayout::Descent, seed);
            let run = island_run(&current, &mut world, 90.0, seed);
            assert!(run.reached > run.of * 3 / 4, "descent {seed}: the player only got {} of {} along: {run:?}", run.reached, run.of);
            assert!(run.fell == [0, 0] && run.at_edge[0] < 1.0 && run.at_edge[1] < 3.0, "descent {seed}: {run:?}");
            assert!(run.apart[0] < 20.0 && run.behind[0] < 15.0, "descent {seed}: the ally fell behind: {run:?}");
        }
        // Across a cluster, over bridges, stairs and stepping stones, to the
        // goal: the ally ends up with the player (one that slips off an
        // island comes back by them), and the enemy never falls.
        for seed in 1..=6 {
            let (current, mut world) = islands_world(IslandLayout::Cluster, seed);
            let run = island_run(&current, &mut world, 90.0, seed);
            assert_eq!(run.reached, run.of, "cluster {seed}: the player didn't get to the goal: {run:?}");
            assert!(run.fell[1] == 0 && run.at_edge[0] < 3.0, "cluster {seed}: {run:?}");
            assert!(run.apart[0] < 25.0 && run.behind[0] < 40.0, "cluster {seed}: the ally fell behind: {run:?}");
        }
    }

    /// A city as generated from `seed` (its buildings gone into), and its
    /// collision world.
    fn city_world(seed: u64) -> (CurrentWorld, CollisionWorld) {
        use crate::procedural::{Kind, ProcSettings};
        let procedural = ProcSettings { kind: Kind::City, ..default() };
        let settings = MazeSettings { category: crate::Category::Procedural, procedural, seed, ..default() };
        let mut w = crate::procedural::generate(&settings.procedural, seed).expect("a city");
        let world = CollisionWorld::with_panes(std::mem::take(&mut w.collision), std::mem::take(&mut w.panes), w.cell);
        (CurrentWorld { level: Level::Procedural(Box::new(w)), settings, generation_ms: 0.0, triangles: 0, vertices: 0 }, world)
    }

    fn nav(current: &CurrentWorld) -> &crate::procedural::NavGraph {
        match &current.level {
            Level::Procedural(w) => &w.nav,
            _ => unreachable!(),
        }
    }

    /// Someone standing at node `cell`, on its floor (whatever storey).
    fn on_node(current: &CurrentWorld, cell: u32) -> Player {
        let mut p = Player::default();
        p.pos = current.cell_floor(cell) + Vec3::Y * (HALF + RADIUS + 0.02);
        p
    }

    /// Of the nodes `of`, a few (each in a different place, 40 m apart)
    /// with a node out on the street `near` m away across that something
    /// `girth` wide can find its way to and from, and those nodes.
    fn pairs(current: &CurrentWorld, of: &[u32], near: (f32, f32), girth: f32) -> Vec<(u32, u32)> {
        let nav = nav(current);
        let mut found: Vec<(u32, u32)> = Vec::new();
        for &k in of {
            let p = nav.nodes[k as usize];
            if found.len() == 4 || found.iter().any(|(f, _)| nav.nodes[*f as usize].xz().distance(p.xz()) < 40.0) {
                continue;
            }
            let street = nav.near(p, near.1 * 1.5).into_iter().find(|&o| {
                let flat = p.xz().distance(nav.nodes[o as usize].xz());
                !nav.indoor[o as usize] && (near.0..near.1).contains(&flat) && !nav.path_for(o, k, girth).is_empty() && !nav.path_for(k, o, girth).is_empty()
            });
            found.extend(street.map(|o| (k, o)));
        }
        assert!(found.len() >= 3, "only {} such places", found.len());
        found
    }

    /// `brain` thinking for up to `seconds` with the player standing at
    /// `cell`, hearing them every few seconds (as it would gunfire): when it
    /// first hit them (none: never).
    fn chase_at(current: &CurrentWorld, world: &mut CollisionWorld, brain: &mut Brain, cell: u32, seconds: f32) -> Option<f32> {
        let player = on_node(current, cell);
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(3);
        for k in 0..(seconds / DT) as usize {
            if k % 240 == 0 {
                brain.alert(Who::Player);
            }
            let mut senses = Senses::new(world, current, &player, Some(cell));
            if melee(&brain.think(&mut senses, &cfg, &mut rng, DT)) {
                return Some(k as f32 * DT);
            }
        }
        None
    }

    /// The waves world (its floor running as the test goes) and its
    /// collision world.
    fn waves_world(seed: u64, waves: crate::procedural::WaveSettings) -> (CurrentWorld, CollisionWorld) {
        use crate::procedural::{Kind, ProcSettings};
        let procedural = ProcSettings { kind: Kind::Waves, waves, ..default() };
        let settings = MazeSettings { category: crate::Category::Procedural, procedural, seed, ..default() };
        let mut w = crate::procedural::generate(&settings.procedural, seed).expect("waves");
        let floor = w.floor.as_ref().map(crate::swell::floor_tris);
        let world = CollisionWorld::with_floor(std::mem::take(&mut w.collision), Vec::new(), w.cell, floor);
        (CurrentWorld { level: Level::Procedural(Box::new(w)), settings, generation_ms: 0.0, triangles: 0, vertices: 0 }, world)
    }

    #[test]
    fn walkers_go_by_their_routes_over_the_waves() {
        // A walker after the player far across the waves as they roll (out
        // of its sight: by the routes from node to node), planning a route
        // about once a second, as it does anywhere, and getting there; not
        // planning afresh every few frames, nor stuck, for want of a clear
        // way to points under the crests.
        let (current, mut world) = waves_world(3, crate::procedural::WaveSettings { amplitude: 3.0, ..default() });
        let floor = current.floor().unwrap().clone();
        let cfg = EnemySettings { sight: 0.3, ..default() };
        let mut rng = Rng::new(5);
        let start = current.cell_floor(current.start()) + Vec3::Y * (HALF + RADIUS + 0.05);
        let mut brain = Brain::new(Species::Walker, start, 1.0, &mut rng);
        brain.alert(Who::Player);
        // (Some 55 m off.)
        let goal = (0..current.cell_count() as u32).min_by(|a, b| {
            let off = |c: &u32| (current.cell_floor(*c).distance(start + Vec3::new(40.0, 0.0, 40.0)) * 100.0) as i64;
            off(a).cmp(&off(b))
        }).unwrap();
        let (mut t, mut heights, mut plans, mut last) = (0.0, Vec::new(), 0, brain.replan);
        let mut reached = None;
        for k in 0..(60.0 / DT) as usize {
            t += DT;
            floor.set_now(t);
            floor.heights(t, &mut heights);
            world.move_floor(&heights);
            if k % 240 == 0 {
                brain.alert(Who::Player);
            }
            let player = on_node(&current, goal);
            let mut senses = Senses::new(&mut world, &current, &player, Some(goal));
            let outcome = brain.think(&mut senses, &cfg, &mut rng, DT);
            if brain.replan > last + 0.5 {
                plans += 1;
            }
            last = brain.replan;
            if melee(&outcome) || brain.body.pos.distance(player.pos) < 2.5 {
                reached = Some(t);
                break;
            }
        }
        let took = reached.unwrap_or_else(|| panic!("never got there: at {} after {plans} routes", brain.body.pos));
        assert!((plans as f32) < took * 1.3 + 2.0, "{plans} routes planned in {took} s");
    }

    #[test]
    fn walkers_go_into_buildings_up_their_stairs_and_out_again() {
        let (current, mut world) = city_world(4);
        let nav = nav(&current);
        let girth = Species::Walker.girth();
        let mut rng = Rng::new(7);
        // A room three floors up (each storey 2.8 to 3.6 m), and a street a
        // way off: the walker after the player finds its way in and up.
        let rooms: Vec<u32> = (0..nav.nodes.len() as u32).filter(|k| nav.covered[*k as usize] && (8.3..11.0).contains(&nav.nodes[*k as usize].y)).collect();
        for (room, street) in pairs(&current, &rooms, (25.0, 40.0), girth) {
            let mut walker = Brain::new(Species::Walker, on_node(&current, street).pos, 1.0, &mut rng);
            walker.alert(Who::Player);
            let hit = chase_at(&current, &mut world, &mut walker, room, 60.0);
            assert!(hit.is_some(), "never got from {} up to {}: ended at {}", nav.nodes[street as usize], nav.nodes[room as usize], walker.body.pos);
        }
        // Those on the first floor up, after the player out in the street.
        let upstairs: Vec<u32> = (0..nav.nodes.len() as u32).filter(|k| nav.covered[*k as usize] && (2.7..3.7).contains(&nav.nodes[*k as usize].y)).collect();
        for (inside, out) in pairs(&current, &upstairs, (15.0, 30.0), girth) {
            let mut walker = Brain::new(Species::Walker, on_node(&current, inside).pos, 1.0, &mut rng);
            walker.alert(Who::Player);
            let hit = chase_at(&current, &mut world, &mut walker, out, 60.0);
            assert!(hit.is_some(), "never got out from {} to {}: ended at {}", nav.nodes[inside as usize], nav.nodes[out as usize], walker.body.pos);
        }
    }

    #[test]
    fn allies_follow_the_player_up_onto_a_roof() {
        let (current, mut world) = city_world(4);
        let nav = nav(&current);
        let girth = Species::Walker.girth();
        let mut rng = Rng::new(8);
        // On a roof (indoors, not under one, a storey or more up), not at
        // the head of the stairs (where it'd stop short, on them).
        let stairs = |k: u32| nav.adj[k as usize].iter().any(|(e, _)| !nav.edges[*e as usize].via.is_empty());
        let roofs: Vec<u32> =
            (0..nav.nodes.len() as u32).filter(|k| nav.indoor[*k as usize] && !nav.covered[*k as usize] && nav.nodes[*k as usize].y > 5.0 && !stairs(*k)).collect();
        for (roof, street) in pairs(&current, &roofs, (15.0, 30.0), girth) {
            let player = on_node(&current, roof);
            let cfg = EnemySettings::default();
            let mut ally = Brain::new(Species::Walker, on_node(&current, street).pos, 1.0, &mut rng).with_side(Side::Ally);
            for _ in 0..(60.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, Some(roof));
                ally.think(&mut senses, &cfg, &mut rng, DT);
            }
            let d = ally.body.pos - player.pos;
            assert!(Vec2::new(d.x, d.z).length() < FOLLOW.0 + 1.0 && d.y.abs() < 1.0, "the ally ended up {d} from the player on the roof at {}", player.pos);
        }
    }

    #[test]
    fn whoever_is_in_a_building_is_placed_on_their_own_floor() {
        // Standing anywhere in a building (a little way from its nodes):
        // placed at a node on that floor in plain sight, not the nearest
        // through a wall or a floor; out in the street by a building, at
        // none inside it through its wall.
        let (current, mut world) = city_world(4);
        let nav = nav(&current);
        let lift = Vec3::Y * (HALF + RADIUS);
        let mut rng = Rng::new(5);
        // (Where there's a floor to stand on, and room, about a node.)
        let spot = |world: &mut CollisionWorld, k: u32, rng: &mut Rng| {
            let p = nav.nodes[k as usize] + Vec3::new(rand(rng, -2.5, 2.5), 0.0, rand(rng, -2.5, 2.5));
            let hit = world.ray(p + Vec3::Y, p - Vec3::Y * 0.3).filter(|h| h.normal.y > 0.99)?;
            let feet = p + Vec3::Y * (1.0 - 1.3 * hit.t);
            ((feet.y - p.y).abs() < 0.05 && !world.inside_solid(feet + lift) && !world.inside_solid(feet + Vec3::Y * 0.4)).then_some(feet)
        };
        let (mut wrong, mut of) = (Vec::new(), 0);
        for k in (0..nav.nodes.len() as u32).filter(|k| nav.covered[*k as usize]).step_by(11) {
            let Some(feet) = spot(&mut world, k, &mut rng).filter(|f| world.ray(*f + lift, *f + Vec3::Y * 5.0).is_some()) else { continue };
            // (Not somewhere none are in sight: a storey no stairs go up to.)
            let mut sees = nav.near(feet, 6.0).into_iter().filter(|n| (nav.nodes[*n as usize].y - feet.y).abs() < 0.1);
            if !sees.any(|n| world.clear(feet + lift, nav.nodes[n as usize] + lift)) {
                continue;
            }
            let at = current.locate(feet + lift, None, &mut world).unwrap();
            let q = nav.nodes[at as usize];
            of += 1;
            if (q.y - feet.y).abs() > 0.1 || !world.clear(feet + lift, q + lift) {
                wrong.push((feet, q));
            }
        }
        assert!(of > 500 && wrong.is_empty(), "{} of {of} placed wrong, as (at, node) {:?}", wrong.len(), &wrong[..wrong.len().min(6)]);
        let (mut inside, mut of) = (Vec::new(), 0);
        let doors = (0..nav.nodes.len() as u32).filter(|k| nav.indoor[*k as usize] && !nav.covered[*k as usize] && nav.nodes[*k as usize].y < 0.5);
        for k in doors {
            let Some(feet) = spot(&mut world, k, &mut rng).filter(|f| world.ray(*f + lift, *f + Vec3::Y * 30.0).is_none()) else { continue };
            let at = current.locate(feet + lift, None, &mut world).unwrap();
            of += 1;
            // (One just inside a door it's in front of will do.)
            if nav.covered[at as usize] && !world.clear(feet + lift, nav.nodes[at as usize] + lift) {
                inside.push((feet, nav.nodes[at as usize]));
            }
        }
        assert!(of > 100 && inside.is_empty(), "{} of {of} in the street placed in a building through its wall, as (at, node) {:?}", inside.len(), &inside[..inside.len().min(6)]);
    }

    #[test]
    #[ignore]
    fn how_long_thinking_takes_in_the_city() {
        // The city preset, 60 walkers from where they'd be put after the
        // player (at the start, or upstairs in a building near it), hearing
        // them every two seconds: how long their thinking takes a frame.
        let mut w = crate::procedural::Preset::City.generate().unwrap();
        let settings = MazeSettings { category: crate::Category::Preset, preset: crate::procedural::Preset::City, ..default() };
        let mut world = CollisionWorld::with_panes(std::mem::take(&mut w.collision), std::mem::take(&mut w.panes), w.cell);
        let current = CurrentWorld { level: Level::Procedural(Box::new(w)), settings, generation_ms: 0.0, triangles: 0, vertices: 0 };
        let cfg = EnemySettings::default();
        let start = current.start();
        let here = current.cell_floor(start);
        let upstairs = (0..current.cell_count() as u32).filter(|c| current.cell_floor(*c).y > 3.0).min_by(|a, b| current.cell_floor(*a).distance(here).total_cmp(&current.cell_floor(*b).distance(here)));
        for (label, at) in [("at the start", Some(start)), ("upstairs nearby", upstairs)] {
            let Some(at) = at else { continue };
            let mut rng = Rng::new(1);
            let cells = current.spawn_cells();
            let mut brains: Vec<Brain> = (0..60).map(|_| Brain::new(Species::Walker, current.cell_eye(cells[rng.below(cells.len())]) - Vec3::Y * player::EYE, 1.0, &mut rng)).collect();
            let mut player = Player::default();
            player.pos = current.cell_floor(at) + Vec3::Y * (HALF + RADIUS + 0.02);
            let t = bevy::platform::time::Instant::now();
            for frame in 0..1200 {
                for b in &mut brains {
                    if frame % 120 == 0 {
                        b.alert(Who::Player);
                    }
                    let mut senses = Senses::new(&mut world, &current, &player, Some(at));
                    b.think(&mut senses, &cfg, &mut rng, DT);
                }
            }
            eprintln!("{label} ({}): {:.3} ms a frame", current.cell_floor(at), t.elapsed().as_secs_f32() * 1000.0 / 1200.0);
        }
    }

    #[test]
    fn nothing_starts_out_indoors() {
        // The start, the goal, where creatures and boxes are put: all out
        // of doors, though most of a city's nodes are in its buildings.
        let (current, _) = city_world(4);
        let nav = nav(&current);
        assert!(nav.indoor.iter().filter(|i| **i).count() * 2 > nav.nodes.len());
        assert!(!current.indoor(current.start()) && !current.indoor(current.goal()));
        let (spawn, outdoors) = (current.spawn_cells(), current.outdoor_cells());
        assert!(!spawn.is_empty() && spawn.iter().all(|c| !current.indoor(*c)));
        assert!(!outdoors.is_empty() && outdoors.iter().all(|c| !current.indoor(*c)));
    }

    #[test]
    fn flies_under_a_roof_go_by_the_routes() {
        // A fly out in the street after the player in a room upstairs: in
        // by the door and up the stairs, never up over the roof; and in
        // there, it's under a roof (no going over the walls).
        let (current, mut world) = city_world(4);
        let nav = nav(&current);
        let mut rng = Rng::new(9);
        let rooms: Vec<u32> = (0..nav.nodes.len() as u32).filter(|k| nav.covered[*k as usize] && (2.7..3.7).contains(&nav.nodes[*k as usize].y)).collect();
        for (room, street) in pairs(&current, &rooms, (15.0, 30.0), Species::Fly.girth()).into_iter().take(3) {
            let mut fly = Brain::new(Species::Fly, current.cell_eye(street), 1.0, &mut rng);
            fly.alert(Who::Player);
            let player = on_node(&current, room);
            let cfg = EnemySettings::default();
            let (mut top, mut hit, mut roofed) = (0.0f32, false, false);
            for k in 0..(40.0 / DT) as usize {
                if k % 240 == 0 {
                    fly.alert(Who::Player);
                }
                let mut senses = Senses::new(&mut world, &current, &player, Some(room));
                hit = melee(&fly.think(&mut senses, &cfg, &mut rng, DT));
                top = top.max(fly.body.pos.y);
                roofed |= fly.cell.is_some_and(|c| nav.covered[c as usize]) && !senses.open_sky;
                if hit {
                    break;
                }
            }
            let floor = nav.nodes[room as usize].y;
            assert!(hit && roofed, "never got from {} to {} (hit {hit}, under a roof {roofed}): ended at {}", nav.nodes[street as usize], nav.nodes[room as usize], fly.body.pos);
            assert!(top < floor + 4.0, "went up to {top} on the way to the floor at {floor}");
        }
    }

    #[test]
    fn brutes_dont_plan_through_doorways() {
        // A doorway's a metre wide: a brute's way to a room round the back
        // of a building goes no way a walker's can't, and no way narrower
        // than it is.
        let (current, _) = city_world(4);
        let nav = nav(&current);
        let (walker, brute) = (Species::Walker.girth(), Species::Brute.girth());
        assert!(walker < 1.0 && brute > 1.0, "a walker {walker} m, a brute {brute} m");
        let start = current.start();
        let (mut narrow, mut kept_out) = (0, 0);
        for k in (0..nav.nodes.len() as u32).filter(|k| nav.covered[*k as usize]).step_by(97) {
            let path = nav.path_for(start, k, brute);
            for pair in path.windows(2) {
                let wide = nav.adj[pair[0] as usize].iter().filter(|(_, nb)| *nb == pair[1]).map(|(e, _)| nav.edges[*e as usize].width).fold(0.0, f32::max);
                assert!(wide >= brute, "through a way {wide} m wide");
            }
            if path.is_empty() {
                kept_out += 1;
                narrow += !nav.path_for(start, k, walker).is_empty() as usize;
            }
        }
        assert!(kept_out > 0 && narrow == kept_out, "{kept_out} rooms a brute can't get to, {narrow} of them a walker can");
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

    /// A sedan standing at `at` facing -z, as creatures see it: free to be
    /// got into.
    fn car_at(at: Vec3, id: u32) -> Car {
        let entity = Entity::from_raw_u32(id).unwrap();
        Car { entity, kind: Kind::Sedan, pos: Vec3::new(at.x, 0.0, at.z), rot: Quat::IDENTITY, up: Vec3::Y, fit: true, free: true, claimed: None, driver: None, aboard: Vec::new(), room: 0, riders: Vec::new(), boxes: 0..0, vel: Vec3::ZERO }
    }

    /// `seconds` of `brain` thinking, the player at `player` and `cars`
    /// about (each as `cars` has it then, given the time so far).
    fn think_with_cars(brain: &mut Brain, cfg: &EnemySettings, player: &Player, cars: &dyn Fn(f32) -> Vec<Car>, seconds: f32) {
        think_among(brain, cfg, player, &[], cars, seconds);
    }

    /// The same, `others` about too (seen as `brain` sees them).
    fn think_among(brain: &mut Brain, cfg: &EnemySettings, player: &Player, others: &[Target], cars: &dyn Fn(f32) -> Vec<Car>, seconds: f32) {
        let (current, _) = maze_world(false, 2);
        let mut world = floor();
        let mut rng = Rng::new(4);
        for k in 0..(seconds / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, player, None);
            senses.targets.extend_from_slice(others);
            senses.vehicles = cars(k as f32 * DT);
            brain.think(&mut senses, cfg, &mut rng, DT);
        }
    }

    #[test]
    fn those_on_foot_step_out_of_the_way_of_a_vehicle_their_side_is_driving() {
        let cfg = EnemySettings { sight: 0.0, ..default() };
        let mut far = Player::default();
        far.pos = Vec3::new(300.0, HALF + RADIUS, 300.0);
        let stood = |side: Side, x: f32| Brain::new(Species::Walker, Vec3::new(x, HALF + RADIUS, 0.0), 1.0, &mut Rng::new(1)).with_side(side);
        // The player driving at an ally standing a little left of its path,
        // 15 m ahead: off to the left of it, till it's clear; an enemy
        // stays where it is (to be run down), and so does anyone with the
        // car standing, going the other way, going by well to one side, or
        // too far off yet.
        let coming = |vel: Vec3, at: Vec3| Car { free: false, driver: Some(Who::Player), aboard: vec![Who::Player], vel, ..car_at(at, 7) };
        let car = coming(Vec3::NEG_Z * 12.0, Vec3::new(0.0, 0.0, 15.0));
        let mut ally = stood(Side::Ally, -0.4);
        think_with_cars(&mut ally, &cfg, &far, &|_| vec![car.clone()], 1.0);
        assert!(ally.body.pos.x < -1.8, "an ally at {}", ally.body.pos);
        let x = ally.body.pos.x;
        think_with_cars(&mut ally, &cfg, &far, &|_| vec![car.clone()], 1.0);
        assert!(ally.aside.is_none() && ally.body.pos.x < x + 1.0, "clear of it, at {}", ally.body.pos);
        let mut right = stood(Side::Ally, 0.4);
        think_with_cars(&mut right, &cfg, &far, &|_| vec![car.clone()], 1.0);
        assert!(right.body.pos.x > 1.8, "one to its right at {}", right.body.pos);
        let still = [
            ("an enemy", Side::Enemy, car.clone()),
            ("standing", Side::Ally, coming(Vec3::ZERO, Vec3::new(0.0, 0.0, 15.0))),
            ("going away", Side::Ally, coming(Vec3::Z * 12.0, Vec3::new(0.0, 0.0, 15.0))),
            ("going by", Side::Ally, coming(Vec3::NEG_Z * 12.0, Vec3::new(4.0, 0.0, 15.0))),
            ("far off", Side::Ally, coming(Vec3::NEG_Z * 12.0, Vec3::new(0.0, 0.0, 60.0))),
        ];
        for (name, side, car) in still {
            let mut b = stood(side, -0.4);
            think_with_cars(&mut b, &cfg, &far, &|_| vec![car.clone()], DT);
            assert!(b.aside.is_none(), "{name}: at {}", b.body.pos);
        }
    }

    #[test]
    fn walkers_go_for_a_vehicle_near_them_to_go_after_someone_far_off() {
        let cfg = EnemySettings { sight: 100.0, ..default() };
        let walker = |at: Vec3, side: Side| {
            let mut b = Brain::new(Species::Walker, Vec3::new(at.x, HALF + RADIUS, at.z), 1.0, &mut Rng::new(1)).with_side(side);
            b.body.yaw = 0.0;
            b
        };
        let car = car_at(Vec3::new(5.0, 0.0, 0.0), 77);
        let way = car.way_in(Vec3::new(0.0, HALF + RADIUS, 0.0), false);
        // After the player 60 m off, a sedan free 5 m away: to it, by the
        // door on its near side.
        let far = player_at(Vec3::new(0.0, 0.0, -60.0));
        let mut b = walker(Vec3::ZERO, Side::Enemy);
        b.alert(Who::Player);
        think_with_cars(&mut b, &cfg, &far, &|_| vec![car.clone()], 2.5);
        assert!(b.mount == Some(car.entity) && b.body.pos.xz().distance(way.xz()) < 1.0, "going for {:?}, at {} (the way in {way})", b.mount, b.body.pos);
        assert!(way.x < car.pos.x - 1.0, "the way in {way}");
        // Not if it's taken meanwhile: it gives up on it, and on any for a
        // while (though that one's free again).
        let mut b = walker(Vec3::ZERO, Side::Enemy);
        b.alert(Who::Player);
        think_with_cars(&mut b, &cfg, &far, &|t| vec![Car { free: t < 1.0, ..car.clone() }], 1.5);
        assert!(b.mount.is_none() && b.ride_wait > 0.0);
        think_with_cars(&mut b, &cfg, &far, &|_| vec![car.clone()], 1.5);
        assert!(b.mount.is_none() && b.body.pos.z < -2.0, "at {}", b.body.pos);
        // Not with the setting off, nor after someone near, nor for a
        // vehicle taken, claimed by another, too far off, or further than
        // half the way to them: straight after them on foot.
        let (near, off) = (player_at(Vec3::new(0.0, 0.0, -15.0)), player_at(Vec3::new(0.0, 0.0, -25.0)));
        let other = Some(Entity::from_raw_u32(5).unwrap());
        let cases = [
            (EnemySettings { drive: false, ..cfg.clone() }, &far, car.clone()),
            (cfg.clone(), &near, car.clone()),
            (cfg.clone(), &far, Car { free: false, ..car.clone() }),
            (cfg.clone(), &far, Car { claimed: other, ..car.clone() }),
            (cfg.clone(), &far, car_at(Vec3::new(18.0, 0.0, 0.0), 77)),
            (cfg.clone(), &off, car_at(Vec3::new(0.0, 0.0, 13.0), 77)),
        ];
        for (k, (cfg, player, car)) in cases.into_iter().enumerate() {
            let mut b = walker(Vec3::ZERO, Side::Enemy);
            b.alert(Who::Player);
            think_with_cars(&mut b, &cfg, player, &|_| vec![car.clone()], 1.0);
            assert!(b.mount.is_none() && b.body.pos.z < -2.0, "case {k}: going for {:?}, at {}", b.mount, b.body.pos);
        }
        // An ally with no one to fight, the player gone well off: by car too.
        let mut b = walker(Vec3::ZERO, Side::Ally);
        think_with_cars(&mut b, &cfg, &far, &|_| vec![car.clone()], 1.0);
        assert_eq!(b.mount, Some(car.entity));
    }

    #[test]
    fn a_walker_with_somewhere_far_to_be_drives_there_and_on_past_a_point_on_its_way() {
        let cfg = EnemySettings::default();
        // (The player out of sight: no one to fight.)
        let away = player_at(Vec3::new(0.0, 0.0, 150.0));
        let car = car_at(Vec3::new(5.0, 0.0, 0.0), 77);
        let at = |z: f32| Vec3::new(0.0, HALF + RADIUS, z);
        let order = |z: f32, pass: bool| Some(Order { at: at(z), cell: None, near: 1.0, urgent: false, pass });
        for side in [Side::Enemy, Side::Ally] {
            let walker = |order: Option<Order>| {
                let mut b = Brain::new(Species::Walker, at(0.0), 1.0, &mut Rng::new(1)).with_side(side);
                (b.body.yaw, b.order) = (0.0, order);
                b
            };
            // Told to go 80 m off, a sedan free 5 m away: to it. Told to go
            // 15 m: on foot.
            let mut b = walker(order(-80.0, false));
            think_with_cars(&mut b, &cfg, &away, &|_| vec![car.clone()], 1.0);
            assert_eq!(b.mount, Some(car.entity), "{side:?}");
            let mut b = walker(order(-15.0, false));
            think_with_cars(&mut b, &cfg, &away, &|_| vec![car.clone()], 1.0);
            assert!(b.mount.is_none() && b.body.pos.z < -2.0, "{side:?}: going for {:?}, at {}", b.mount, b.body.pos);
            // In it: there, to stop short of it, and out once near; by a
            // point on its way elsewhere, on past it without getting out.
            let driving = |order: Option<Order>| {
                let mut b = walker(order);
                b.got_in(car.entity, crate::vehicles::Vehicle::new(car.kind, Vec3::ZERO, Quat::IDENTITY).seat(), false);
                think_with_cars(&mut b, &cfg, &away, &|_| vec![car.clone()], 0.5);
                b
            };
            let b = driving(order(-80.0, false));
            assert!(b.drive == Some(Goal { at: at(-80.0), vel: Vec3::ZERO, how: Approach::Stop(PULL_UP.0) }) && !b.alight, "{side:?}: {:?}", b.drive);
            assert!(driving(order(-6.0, false)).alight, "{side:?}");
            let b = driving(order(-6.0, true));
            assert!(b.drive == Some(Goal { at: at(-6.0), vel: Vec3::ZERO, how: Approach::Pass }) && !b.alight, "{side:?}: {:?}", b.drive);
        }
    }

    #[test]
    fn one_told_of_someone_goes_after_them_unless_its_busy_or_cant() {
        let mut rng = Rng::new(2);
        let at = Vec3::new(0.0, HALF + RADIUS, 0.0);
        let mut b = Brain::new(Species::Walker, at, 1.0, &mut rng);
        assert!(b.told(Who::Player) && b.hunting() && b.quarry == Some(Who::Player));
        // After someone already: it keeps after them.
        assert!(!b.told(Who::Creature(Entity::from_raw_u32(9).unwrap())) && b.quarry == Some(Who::Player));
        // Not with somewhere to be whoever's about; nor the wildlife; nor
        // the dead.
        let mut b = Brain::new(Species::Walker, at, 1.0, &mut rng);
        b.order = Some(Order { at, cell: None, near: 1.0, urgent: true, pass: false });
        assert!(!b.told(Who::Player) && !b.hunting());
        let mut sheep = Brain::new(Species::Sheep, at, 1.0, &mut rng);
        assert!(!sheep.told(Who::Player) && !sheep.hunting());
        let mut b = Brain::new(Species::Walker, at, 1.0, &mut rng);
        b.kill();
        assert!(!b.told(Who::Player) && !b.hunting());
    }

    #[test]
    fn the_armed_carry_only_what_theyre_allowed() {
        let mut rng = Rng::new(3);
        let mut allowed = [false; ARMS.len()];
        assert!((0..50).all(|_| arms_of(&mut rng, &allowed) == Weapon::Empty));
        (allowed[1], allowed[9]) = (true, true);
        let got: Vec<Weapon> = (0..300).map(|_| arms_of(&mut rng, &allowed)).collect();
        assert!(got.iter().all(|w| *w == ARMS[1].0 || *w == ARMS[9].0) && got.contains(&ARMS[1].0) && got.contains(&ARMS[9].0));
        // (The less often carried, the less often.)
        assert!(got.iter().filter(|w| **w == ARMS[1].0).count() > 2 * got.iter().filter(|w| **w == ARMS[9].0).count());
        let got: Vec<Weapon> = (0..3000).map(|_| arms(&mut rng)).collect();
        assert!(ARMS.iter().all(|(w, _)| got.contains(w)));
    }

    #[test]
    fn a_turtle_killed_comes_apart_and_one_limp_in_its_shell_stays_in_while_anyones_near() {
        let mut rng = Rng::new(3);
        let (current, mut world) = maze_world(false, 2);
        let near = standing(&current, current.start());
        let mut far = standing(&current, current.start());
        far.pos.y += 500.0;
        // However little kills it, it's in pieces.
        let mut turtle = Brain::new(Species::Turtle, near.pos, 1.0, &mut rng);
        let health = turtle.health;
        assert!(turtle.wound(0, health + 1.0, Who::Player) && turtle.gibbed);
        // In its shell (lying limp, so not thinking): in while someone's by
        // it, however long; out a while after they've gone.
        let mut turtle = Brain::new(Species::Turtle, near.pos, 1.0, &mut rng);
        turtle.act = Act::Shell(0.5);
        for _ in 0..(10.0 / DT) as usize {
            turtle.lie_in_shell(&Senses::new(&mut world, &current, &near, None), DT);
        }
        assert!(turtle.in_shell(), "{:?}", turtle.act);
        for _ in 0..(2.0 / DT) as usize {
            turtle.lie_in_shell(&Senses::new(&mut world, &current, &far, None), DT);
        }
        assert!(!turtle.in_shell() && turtle.act == Act::Usual, "{:?}", turtle.act);
    }

    /// A walker driving `car` (an enemy after the player, or an ally with
    /// no one to fight), after half a second's thought, the player as
    /// `player` has them.
    fn driver(player: &Player, car: &Car, side: Side) -> Brain {
        let cfg = EnemySettings { sight: 100.0, ..default() };
        let mut b = Brain::new(Species::Walker, Vec3::new(0.0, 1.2, 0.0), 1.0, &mut Rng::new(1)).with_side(side);
        b.got_in(car.entity, crate::vehicles::Vehicle::new(car.kind, Vec3::ZERO, Quat::IDENTITY).seat(), false);
        if side == Side::Enemy {
            b.alert(Who::Player);
        }
        let cars = [car.clone()];
        think_with_cars(&mut b, &cfg, player, &|_| cars.to_vec(), 0.5);
        b
    }

    #[test]
    fn lying_limp_a_small_creature_is_hit_where_its_ragdoll_lies() {
        // A turtle standing: its body's middle is as high as anyone's, and
        // what's hit of it is down at the floor under that. Lying limp, its
        // body's kept at its ragdoll's root, on the floor: what's hit is
        // about that, not as far under it again (under the floor).
        let mut turtle = Brain::new(Species::Turtle, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut Rng::new(1));
        let mut boxes = Vec::new();
        turtle.hitboxes(Who::Player, &mut boxes);
        assert!(boxes[0].a.y > 0.1 && boxes[0].a.y < 0.4, "standing, hit at {}", boxes[0].a);
        (turtle.limp, turtle.body.pos) = (true, Vec3::new(0.0, 0.2, 0.0));
        boxes.clear();
        turtle.hitboxes(Who::Player, &mut boxes);
        assert!(boxes[0].a.distance(turtle.body.pos) < 1e-4 && boxes[0].b.distance(turtle.body.pos) < 1e-4, "limp, hit at {}", boxes[0].a);
        // (A walker's is about its middle either way.)
        let mut walker = Brain::new(Species::Walker, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut Rng::new(1));
        let mut standing = Vec::new();
        walker.hitboxes(Who::Player, &mut standing);
        walker.limp = true;
        boxes.clear();
        walker.hitboxes(Who::Player, &mut boxes);
        assert!(boxes[0].a.distance(standing[0].a) < 1e-5 && boxes[0].b.distance(standing[0].b) < 1e-5);
    }

    #[test]
    fn walkers_ride_along_with_their_own_side_and_get_out_once_no_one_drives() {
        let cfg = EnemySettings { sight: 100.0, ..default() };
        let walker = |side: Side| {
            let mut b = Brain::new(Species::Walker, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut Rng::new(1)).with_side(side);
            b.body.yaw = 0.0;
            b
        };
        let (far, near) = (player_at(Vec3::new(0.0, 0.0, -60.0)), player_at(Vec3::new(0.0, 0.0, -8.0)));
        let car = car_at(Vec3::new(5.0, 0.0, 0.0), 77);
        // The player driving a sedan 5 m from an ally with no one to fight,
        // stood still with seats free: in with them, though they're near (to
        // the back doors).
        let mine = Car { free: false, driver: Some(Who::Player), aboard: vec![Who::Player], room: 3, ..car.clone() };
        let mut b = walker(Side::Ally);
        think_with_cars(&mut b, &cfg, &near, &|_| vec![mine.clone()], 1.0);
        assert!(b.mount == Some(car.entity) && b.passenger, "going for {:?}, to ride {}", b.mount, b.passenger);
        let (back, front) = (mine.way_in(Vec3::new(0.0, HALF + RADIUS, 0.0), true), mine.way_in(Vec3::new(0.0, HALF + RADIUS, 0.0), false));
        assert!(back.z > front.z + 0.8, "to {back}, not {front}");
        // Not with no seat free; not an enemy (the player's no friend of
        // theirs), after the player far off: it's on foot.
        for (side, room) in [(Side::Ally, 0), (Side::Enemy, 3)] {
            let mut b = walker(side);
            if side == Side::Enemy {
                b.alert(Who::Player);
            }
            think_with_cars(&mut b, &cfg, &far, &|_| vec![Car { room, ..mine.clone() }], 1.0);
            assert!(b.mount.is_none() && !b.passenger, "{side:?}, {room} free: going for {:?}", b.mount);
        }
        // An enemy after the player far off: along in a sedan another enemy
        // drives, or is on the way to (not one of the allies'), with a seat
        // for it; in its driver's seat, of one that's free.
        let other = |side: Side| {
            let o = Brain::new(Species::Walker, Vec3::new(4.0, HALF + RADIUS, 2.0), 1.0, &mut Rng::new(3)).with_side(side);
            o.target(Who::Creature(Entity::from_raw_u32(9).unwrap()))
        };
        let them = Entity::from_raw_u32(9).unwrap();
        let driven = Car { free: false, driver: Some(Who::Creature(them)), aboard: vec![Who::Creature(them)], room: 1, ..car.clone() };
        let claimed = Car { claimed: Some(them), room: 1, ..car.clone() };
        for (k, (side, car, rides)) in [(Side::Enemy, driven.clone(), Some(true)), (Side::Enemy, claimed, Some(true)), (Side::Ally, driven, None), (Side::Enemy, car.clone(), Some(false))].into_iter().enumerate() {
            let mut b = walker(Side::Enemy);
            b.alert(Who::Player);
            think_among(&mut b, &cfg, &far, &[other(side)], &|_| vec![car.clone()], 1.0);
            assert_eq!(b.mount.map(|_| b.passenger), rides, "case {k}");
        }
        // In one, riding along: staying while someone drives it (or is on
        // the way to), out once no one is, or it's no good any more.
        for (k, (car, out)) in [
            (Car { driver: Some(Who::Player), ..car.clone() }, false),
            (Car { claimed: Some(them), ..car.clone() }, false),
            (car.clone(), true),
            (Car { driver: Some(Who::Player), fit: false, ..car.clone() }, true),
        ]
        .into_iter()
        .enumerate()
        {
            let mut b = walker(Side::Ally);
            b.got_in(car.entity, crate::vehicles::Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY).seat_at(1), true);
            think_with_cars(&mut b, &cfg, &near, &|_| vec![car.clone()], 0.2);
            assert!(b.alight == out && b.drive.is_none(), "case {k}: out {}", b.alight);
        }
    }

    #[test]
    fn the_armed_shoot_from_a_vehicles_seat_where_theres_a_way_out_for_the_shot() {
        // A walker with a gun riding in a sedan, the player 12 m off to its
        // right in plain view. The car's shell between them: nothing (an
        // open side), and it shoots; a pane of glass, and it shoots (the
        // shot's to break it); a panel, and it holds its fire.
        use crate::collision::{Obb, Shell, ShellPart};
        let (current, _) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let mut player = Player::default();
        player.pos = Vec3::new(12.0, HALF + RADIUS, 0.0);
        let car = Car { driver: Some(Who::Creature(Entity::from_raw_u32(5).unwrap())), free: false, boxes: 0..1, ..car_at(Vec3::ZERO, 77) };
        let sheet = |glass: bool| {
            let c = |y: f32, z: f32| Vec3::new(0.9, y, z);
            let tris = std::sync::Arc::new(vec![[c(0.0, -3.0), c(0.0, 3.0), c(3.0, 3.0)], [c(0.0, -3.0), c(3.0, 3.0), c(3.0, -3.0)]]);
            ShellPart { piece: 0, glass, tris, lo: c(0.0, -3.0), hi: c(3.0, 3.0), pivot: Vec3::ZERO, turn: Quat::IDENTITY }
        };
        for (parts, shoots) in [(vec![], true), (vec![sheet(true)], true), (vec![sheet(false)], false)] {
            let mut world = floor();
            world.boxes_mut().push(Obb { pos: Vec3::Y, rot: Quat::IDENTITY, half: Vec3::new(1.0, 1.0, 2.2), vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 900.0, form: default() });
            world.shells = vec![Shell { tag: 1, boxes: 0..1, pos: Vec3::ZERO, rot: Quat::IDENTITY, parts }];
            let mut rng = Rng::new(8);
            let mut b = Brain::new(Species::Walker, Vec3::new(0.3, 1.0, 0.0), 1.0, &mut rng).with_weapon(Weapon::Gun);
            b.got_in(car.entity, crate::vehicles::Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY).seat_at(1), true);
            b.alert(Who::Player);
            let mut attack = None;
            for _ in 0..(3.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                senses.vehicles = vec![car.clone()];
                senses.world.inside = 0..1;
                attack = attack.or(b.think(&mut senses, &cfg, &mut rng, DT).attack);
            }
            assert!(b.vehicle.is_some() && b.holding());
            match (shoots, attack) {
                (true, Some(Attack::Shot { from, dir, .. })) => {
                    // (From up by its eye, at them.)
                    assert!(from.distance(b.eye()) < 0.5 && dir.angle_between(player.pos - from) < SPREAD * 2.0, "from {from} along {dir}");
                }
                (false, None) => {}
                (_, other) => panic!("to shoot: {shoots}; {other:?}"),
            }
        }
    }

    #[test]
    fn walkers_in_a_vehicle_drive_after_whoever_it_is_and_get_out_near_them_on_foot() {
        let car = car_at(Vec3::new(0.0, 0.0, 0.0), 77);
        let of = |kind: Kind| Car { kind, ..car.clone() };
        let (far, mut near) = (player_at(Vec3::new(0.0, 0.0, -60.0)), player_at(Vec3::new(0.0, 0.0, -8.0)));
        let goal = |at: &Player, how: Approach| Some(Goal { at: at.pos, vel: at.vel, how });
        // On wheels, after the player: running them down, far or near, on
        // foot or not (the body left where the vehicle has it).
        let b = driver(&far, &car, Side::Enemy);
        assert!(b.drive == goal(&far, Approach::Ram) && !b.alight && b.body.pos == Vec3::new(0.0, 1.2, 0.0), "{:?} {}", b.drive, b.alight);
        let b = driver(&near, &car, Side::Enemy);
        assert!(b.drive == goal(&near, Approach::Ram) && !b.alight, "{:?}", b.drive);
        // In the arthropod or the tank: standing off, its guns at them. In
        // the helicopter: down short of them, and out once near.
        for kind in [Kind::Arthropod, Kind::Tank] {
            let b = driver(&near, &of(kind), Side::Enemy);
            assert!(b.drive == goal(&near, Approach::Stop(PULL_UP.1)) && !b.alight, "{kind:?}: {:?}", b.drive);
        }
        let b = driver(&far, &of(Kind::Helicopter), Side::Enemy);
        assert!(b.drive == goal(&far, Approach::Stop(PULL_UP.0)) && !b.alight, "{:?}", b.drive);
        assert!(driver(&player_at(Vec3::new(0.0, 0.0, -15.0)), &of(Kind::Helicopter), Side::Enemy).alight);
        // An ally keeping up with the player: up to them, out near them on
        // foot; after them still while they're driving off.
        let b = driver(&far, &car, Side::Ally);
        assert!(b.drive == goal(&far, Approach::Stop(PULL_UP.0)) && !b.alight, "{:?}", b.drive);
        assert!(driver(&near, &car, Side::Ally).alight);
        near.vel = Vec3::NEG_Z * 15.0;
        assert!(!driver(&near, &car, Side::Ally).alight);
        // The vehicle no good any more: out.
        assert!(driver(&far, &Car { fit: false, ..car.clone() }, Side::Enemy).alight);
        // With no one to go after (an enemy): out.
        let mut b = driver(&far, &car, Side::Enemy);
        b.calm();
        let cars = [car.clone()];
        think_with_cars(&mut b, &EnemySettings { sight: 0.5, ..default() }, &far, &|_| cars.to_vec(), 0.2);
        assert!(b.alight && b.drive.is_none());
    }

    #[test]
    fn walkers_driving_go_round_walls_by_the_way_through() {
        // Round a corner of a maze from the player: not straight at them
        // (into the wall), but to a point on the way there it can see.
        let (current, mut world) = maze_world(false, 2);
        let pairs = round_the_corner(&current, &mut world);
        let cfg = EnemySettings { sight: 100.0, ..default() };
        let mut rng = Rng::new(4);
        for &(from, to) in pairs.iter().step_by(pairs.len() / 6 + 1) {
            let player = standing(&current, to);
            let at = standing(&current, from).pos;
            let car = car_at(at, 77);
            let mut b = Brain::new(Species::Walker, at, 1.0, &mut rng);
            b.got_in(car.entity, crate::vehicles::Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY).seat(), false);
            b.alert(Who::Player);
            let mut senses = Senses::new(&mut world, &current, &player, Some(to));
            senses.vehicles = vec![car];
            b.think(&mut senses, &cfg, &mut rng, DT);
            let goal = b.drive.expect("going somewhere");
            assert!(goal.how == Approach::Pass && goal.at.xz().distance(player.pos.xz()) > 1.0, "{from} to {to}: {goal:?}");
            assert!(world.raycast_static(at, goal.at + Vec3::Y * 0.6).is_none(), "{from} to {to}: {} out of sight of {at}", goal.at);
        }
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
    fn a_walker_posted_stays_where_it_is_and_throws_from_far_off() {
        // 35 m from the player, further than walkers see or throw from: one
        // posted there notices them without being told, waits as long as
        // it's to, then throws from where it stands, and the javelin
        // comes down on them; one not posted hasn't noticed them at all.
        let (current, _) = maze_world(false, 2);
        let mut world = floor();
        let cfg = EnemySettings::default();
        let mut player = Player::default();
        player.pos = Vec3::new(2.0, HALF + RADIUS, 2.0);
        for posted in [true, false] {
            let mut rng = Rng::new(8);
            let from = player.pos + Vec3::X * 35.0;
            let mut brain = Brain::new(Species::Walker, from, 1.0, &mut rng).with_weapon(Weapon::Javelin);
            if posted {
                brain = brain.with_post(1.5);
            }
            brain.body.yaw = FRAC_PI_2;
            let mut thrown = None;
            for k in 0..(6.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                if let Some(Attack::Throw { throw, .. }) = brain.think(&mut senses, &cfg, &mut rng, DT).attack {
                    thrown = Some((k as f32 * DT, throw));
                    break;
                }
            }
            let moved = Vec2::new(brain.body.pos.x - from.x, brain.body.pos.z - from.z).length();
            match (posted, thrown) {
                (true, Some((after, throw))) => {
                    assert!(moved < 0.05 && after >= 1.5, "moved {moved} m, threw after {after} s");
                    let miss = (0..800).map(|k| throw.pos(k as f32 * 0.005).distance(player.pos)).fold(f32::INFINITY, f32::min);
                    assert!(miss < 2.0, "the javelin missed by {miss} m");
                }
                (false, None) => assert!(!brain.hunting()),
                other => panic!("posted {posted}: {:?}", other.1.map(|t| t.0)),
            }
        }
    }

    /// The floor with a window across it: a pane 6 m wide and 3 m high
    /// across x = 10.
    fn window() -> CollisionWorld {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-200.0, -200.0), at(200.0, -200.0), at(200.0, 200.0), at(-200.0, 200.0));
        let pane = crate::procedural::Pane { centre: Vec3::new(10.0, 1.5, 0.0), along: Vec3::Z * 3.0, up: Vec3::Y * 1.5, normal: Vec3::X };
        CollisionWorld::with_panes(vec![[a, c, b], [a, d, c]], vec![pane], 2.0)
    }

    #[test]
    fn armed_creatures_shoot_through_windows() {
        // The player 8 m one side of the window, an armed walker (or ghost)
        // 8 m the other: it sees them through it, and shoots or throws
        // whatever it carries; and what it sends off goes through the glass
        // to them, breaking it (shots straight, the rest along their arcs,
        // which may go over it).
        let (current, _) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let mut player = Player::default();
        player.pos = Vec3::new(2.0, HALF + RADIUS, 0.0);
        let weapons = [Weapon::Gun, Weapon::Shotgun, Weapon::Smg, Weapon::Rail, Weapon::Rocket, Weapon::Grenade, Weapon::Javelin, Weapon::Bow, Weapon::Energy];
        for weapon in weapons {
            let mut world = window();
            let mut rng = Rng::new(4);
            let species = if weapon == Weapon::Energy { Species::Ghost } else { Species::Walker };
            let mut brain = Brain::new(species, Vec3::new(18.0, HALF + RADIUS, 0.0), 1.0, &mut rng).with_weapon(weapon);
            brain.body.yaw = FRAC_PI_2;
            let mut attack = None;
            for _ in 0..(4.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                if let Some(a) = brain.think(&mut senses, &cfg, &mut rng, DT).attack {
                    attack = Some(a);
                    break;
                }
            }
            assert!(brain.sees && brain.glass, "{weapon:?}: sees {} glass {}", brain.sees, brain.glass);
            assert!(!world.pane_broken(0), "{weapon:?}: broke the glass getting there");
            // Where it goes: a line, or an arc falling so (sampled finely).
            let (from, vel, fall) = match attack {
                Some(Attack::Shot { from, dir, .. }) => (from, dir * 400.0, 0.0),
                Some(Attack::Shell { kind: ShellKind::Rocket, from, vel, .. } | Attack::Ball { from, vel, .. }) => (from, vel, 0.0),
                Some(Attack::Shell { kind: ShellKind::Grenade, from, vel, .. }) => (from, vel, explosives::GRENADE.1),
                Some(Attack::Throw { throw, .. }) => (throw.origin, throw.vel, throw.gravity),
                Some(Attack::Arrow { from, vel, .. }) => (from, vel, crate::bow::FALL),
                other => panic!("{weapon:?}: {other:?}"),
            };
            // (As near as its spread lets it come, the machine gun's widest.)
            let at = |t: f32| from + vel * t - Vec3::Y * (0.5 * fall * t * t);
            let mut nearest = f32::INFINITY;
            for k in 0..800 {
                let (a, b) = (at(k as f32 * 0.0025), at((k + 1) as f32 * 0.0025));
                let wall = world.ray_breaking(a, b, b - a);
                let end = wall.map_or(b, |w| a.lerp(b, w.t));
                nearest = nearest.min(closest_segments(a, end, player.pos, player.pos).0.distance(player.pos));
                if wall.is_some() || end.x < player.pos.x - 1.0 {
                    break;
                }
            }
            // (An arc may go over the window instead.)
            let broke = world.pane_broken(0);
            assert!(nearest < 1.2 && (broke || fall > 0.0), "{weapon:?}: came within {nearest} m, broke the glass {broke}");
        }
    }

    #[test]
    fn melee_creatures_go_round_windows() {
        // The player right behind the window: a walker on the other side sees
        // them, but neither winds up a blow through the glass nor goes
        // straight at it (round the end of it, a pane standing by itself:
        // `Brain::round`), and the glass stays whole.
        let (current, _) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let mut player = Player::default();
        player.pos = Vec3::new(9.4, HALF + RADIUS, 0.0);
        let mut world = window();
        let mut rng = Rng::new(4);
        let mut brain = Brain::new(Species::Walker, Vec3::new(12.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        brain.body.yaw = FRAC_PI_2;
        for _ in 0..(3.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            let out = brain.think(&mut senses, &cfg, &mut rng, DT);
            let beyond = brain.body.pos.x > 10.0 + RADIUS;
            assert!(!beyond || (!matches!(out.attack, Some(Attack::Melee { .. })) && brain.blow.is_none()), "a blow through the glass");
            assert!(brain.body.pos.x < 9.5 || brain.body.pos.x > 10.0 + RADIUS - 0.05 || brain.body.pos.z.abs() > 3.0, "through the glass at {}", brain.body.pos);
            if !beyond {
                break;
            }
        }
        assert!(brain.body.pos.x <= 10.0 + RADIUS, "still behind the glass at {}", brain.body.pos);
        // (Behind it again, where it began.)
        let mut brain = Brain::new(Species::Walker, Vec3::new(12.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        brain.body.yaw = FRAC_PI_2;
        for _ in 0..(0.5 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            brain.think(&mut senses, &cfg, &mut rng, DT);
        }
        assert!(brain.hunting() && brain.sees && !brain.in_the_open(), "hunting {} sees {}", brain.hunting(), brain.sees);
        assert!(!world.pane_broken(0));
        // With the window broken, it's in the open: straight at them.
        world.break_pane(0, Vec3::new(10.0, 1.5, 0.0), Vec3::NEG_X);
        brain.look = 0.0;
        let mut senses = Senses::new(&mut world, &current, &player, None);
        brain.think(&mut senses, &cfg, &mut rng, DT);
        assert!(brain.in_the_open());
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
        // One with a sword (or a hammer, or nothing) has to come within
        // reach to use it: it goes in, strikes, and keeps its distance only
        // until its next blow's ready.
        for weapon in [Weapon::Sword, Weapon::Hammer] {
            let mut ghost = Brain::new(Species::Ghost, player.pos + Vec3::X * 10.0, 1.0, &mut rng).with_weapon(weapon);
            ghost.body.yaw = FRAC_PI_2;
            ghost.alert(Who::Player);
            let (mut blows, mut nearest, mut furthest_since) = (0, f32::INFINITY, 0.0f32);
            for _ in 0..(12.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                let out = ghost.think(&mut senses, &cfg, &mut rng, DT);
                let d = ghost.body.pos.distance(player.pos);
                if out.swung {
                    blows += 1;
                    assert!(d < ghost.blow_of().1 + LUNGE_REACH + 1.0, "{weapon:?}: swung from {d} m off");
                }
                nearest = nearest.min(d);
                if blows > 0 {
                    furthest_since = furthest_since.max(d);
                }
            }
            assert!(blows >= 3, "{weapon:?}: only {blows} blows in 12 s, nearest {nearest} m");
            assert!(furthest_since > 3.0, "{weapon:?}: stayed within {furthest_since} m after a blow");
        }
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

    /// A player standing at `at` on the floor.
    fn player_at(at: Vec3) -> Player {
        let mut p = Player::default();
        p.pos = Vec3::new(at.x, HALF + RADIUS, at.z);
        p
    }

    /// The floor, and a wall 4 m high across x = `x`, 40 m wide.
    fn floor_and_wall(x: f32) -> CollisionWorld {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-200.0, -200.0), at(200.0, -200.0), at(200.0, 200.0), at(-200.0, 200.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        tris.extend(block(Vec3::new(x, 0.0, -20.0), Vec3::new(x + 0.4, 4.0, 20.0)));
        CollisionWorld::new(tris, 2.0)
    }

    /// The two searches a frame is allowed are counted while that frame is thought through, and only then. (The
    /// count was the whole program's and was left where a frame ended, so once any test had run [`think`], one
    /// calling `Brain::think` itself was allowed none: the test below failed whenever it ran after such a one.)
    #[test]
    fn searches_for_a_way_round_are_counted_only_while_a_frame_is_thought_through() {
        use bevy::ecs::system::RunSystemOnce;
        // Five walkers alike, 3 m apart, after a player beyond the wall in front of them all: the frame the first
        // of them has a way round it, two have.
        let mut app = ragdoll_app(Vec3::new(20.0, HALF + RADIUS, 12.0));
        app.insert_resource(floor_and_wall(12.0));
        let five: Vec<Entity> = (0..5).map(|k| put(&mut app, Species::Walker, Vec3::new(6.0, HALF + RADIUS, 3.0 * k as f32))).collect();
        app.world_mut().flush();
        for &e in &five {
            app.world_mut().get_mut::<Creature>(e).unwrap().brain.alert(Who::Player);
        }
        let found = |app: &App| five.iter().filter(|&&e| !app.world().get::<Creature>(e).unwrap().brain.around.points.is_empty()).count();
        let frames = (0..600).find(|_| {
            app.update();
            found(&app) > 0
        });
        assert!(frames.is_some(), "none looked for a way round");
        assert_eq!(found(&app), 2, "ways found in the one frame");
        // (Thought through on this thread, as the frames above may not have been.)
        app.world_mut().run_system_once(think).unwrap();
        assert!((0..5).all(|_| crate::detour::allowed()), "the frame's count outlasted it");
    }

    #[test]
    fn those_on_foot_go_round_a_wall_their_routes_know_nothing_of() {
        // A wall 40 m wide and 4 m high between a creature and the player,
        // 8 m beyond it, in a world whose ways have no such wall: after
        // them, each kind that walks goes round its end rather than
        // walking into it (within a little of the time the way round
        // takes it); those told to go somewhere beyond it likewise. One
        // that crawls goes over it instead, and never looks for a way.
        let (current, _) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let player = player_at(Vec3::new(20.0, 0.0, 12.0));
        for species in [Species::Walker, Species::Brute, Species::Bomber, Species::Statue, Species::Centipede] {
            let mut world = floor_and_wall(12.0);
            let mut rng = Rng::new(7);
            let mut brain = Brain::new(species, Vec3::new(6.0, HALF + RADIUS, 12.0), 1.0, &mut rng);
            brain.body.yaw = -FRAC_PI_2;
            brain.alert(Who::Player);
            // (By the end at z = 20: 8 m along the wall and as far back,
            // and across to them.)
            let way = 6.0 + 2.0 * 9.0 + 8.0;
            let allowed = way / cfg.speed(species) * 1.6 + 3.0;
            let mut took = None;
            let mut sought = false;
            for k in 0..(allowed / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                brain.think(&mut senses, &cfg, &mut rng, DT);
                sought |= !brain.around.points.is_empty();
                if brain.body.pos.x > 12.4 + RADIUS {
                    took = Some(k as f32 * DT);
                    break;
                }
            }
            assert!(took.is_some(), "{species:?} still at {} after {allowed} s", brain.body.pos);
            assert_eq!(sought, !species.crawls(), "{species:?}");
        }
    }

    /// Drives `b` one frame with `c`, with `targets` about too (and the
    /// player well off): what came of it.
    fn pilot_step(b: &mut Brain, world: &mut CollisionWorld, c: &Pilot, targets: &[Target]) -> Outcome {
        let (current, _) = maze_world(false, 2);
        let (cfg, mut rng) = (EnemySettings::default(), Rng::new(3));
        let player = player_at(Vec3::new(0.0, 0.0, 30.0));
        let mut senses = Senses::new(world, &current, &player, None);
        senses.targets.extend_from_slice(targets);
        b.pilot(&mut senses, &cfg, &mut rng, c, DT)
    }

    /// An ally walker on the floor at the middle, facing north.
    fn walker_here() -> Brain {
        Brain::new(Species::Walker, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut Rng::new(1)).with_side(Side::Ally)
    }

    /// One standing at `at` (on the floor) on `side`, to be hit.
    fn someone(at: Vec3, side: Side, id: u32) -> Target {
        let (who, pos) = (Who::Creature(Entity::from_raw_u32(id).unwrap()), Vec3::new(at.x, HALF + RADIUS, at.z));
        Target { who, side, pos, head: pos + Vec3::Y * 0.6, vel: Vec3::ZERO, cell: None, species: Some(Species::Walker), afraid: false, ready: false }
    }

    #[test]
    fn driven_creatures_turn_to_go_where_the_keys_say_not_where_the_camera_looks() {
        let mut world = floor();
        let keys = |x: f32, y: f32| MoveInput { dir: Vec2::new(x, y), ..default() };
        // Facing north (-z), the camera looking north too. D: it turns to
        // its right (east), no faster than its turn, and goes that way; the
        // camera stays as it was.
        let mut walker = walker_here();
        walker.body.yaw = 0.0;
        let right = Pilot { input: keys(1.0, 0.0), yaw: 0.0, ..default() };
        pilot_step(&mut walker, &mut world, &right, &[]);
        let first = walker.body.yaw;
        let most = PI / PlayerSettings::default().turn_time * DT;
        assert!(first < 0.0 && first > -most - 1e-3, "turned {first} in a frame");
        for _ in 0..60 {
            pilot_step(&mut walker, &mut world, &right, &[]);
        }
        let (p, yaw) = (walker.body.pos, walker.body.yaw);
        assert!((yaw + FRAC_PI_2).abs() < 0.05 && p.x > 2.0 && p.z.abs() < 0.5, "facing {yaw}, at {p}");
        // The keys let go and the camera swung round to look west: it keeps
        // facing east, and stops.
        let west = Pilot { yaw: FRAC_PI_2, ..default() };
        for _ in 0..30 {
            pilot_step(&mut walker, &mut world, &west, &[]);
        }
        assert!((walker.body.yaw + FRAC_PI_2).abs() < 0.05, "turned to {}", walker.body.yaw);
        // W now: it turns about, to go west.
        let x = walker.body.pos.x;
        for _ in 0..60 {
            pilot_step(&mut walker, &mut world, &Pilot { input: keys(0.0, 1.0), ..west }, &[]);
        }
        let (p, yaw) = (walker.body.pos, walker.body.yaw);
        assert!((yaw - FRAC_PI_2).abs() < 0.05 && p.x < x - 1.0, "facing {yaw}, at {p}");
        // A fly faces the way it flies too, and keeps that hovering, the
        // camera looking elsewhere.
        let mut fly = Brain::new(Species::Fly, Vec3::new(0.0, 3.0, 10.0), 1.0, &mut Rng::new(2)).with_side(Side::Ally);
        fly.body.yaw = 0.0;
        for _ in 0..60 {
            pilot_step(&mut fly, &mut world, &right, &[]);
        }
        let (p, yaw) = (fly.body.pos, fly.body.yaw);
        assert!((yaw + FRAC_PI_2).abs() < 0.1 && p.x > 2.0, "facing {yaw}, at {p}");
        for _ in 0..60 {
            pilot_step(&mut fly, &mut world, &west, &[]);
        }
        assert!((fly.body.yaw + FRAC_PI_2).abs() < 0.1, "turned to {}", fly.body.yaw);
    }

    #[test]
    fn driven_creatures_wind_up_blows_turning_to_where_the_camera_looks() {
        let mut world = floor();
        let wind = Species::Walker.wind_up();
        let north = Pilot { yaw: 0.0, ..default() };
        let click = Pilot { attack: true, ..north };
        // Facing east, the camera looking north, `targets` about: a click,
        // then up to a second more. What came of it, frame by frame.
        let swing = |targets: &[Target], world: &mut CollisionWorld| {
            let mut walker = walker_here();
            walker.body.yaw = -FRAC_PI_2;
            let mut outs = vec![pilot_step(&mut walker, world, &click, targets)];
            assert!(walker.blow.is_some(), "no blow wound up");
            outs.extend((0..60).map(|_| pilot_step(&mut walker, world, &north, targets)));
            (walker, outs)
        };
        // With nobody about: wound up (heard) on the click, falling (a swing
        // at nothing) once it's wound up, by then facing where the camera
        // looks; and for a moment after, it still does.
        let (walker, outs) = swing(&[], &mut world);
        assert!(outs[0].sound == Some(Sound::WindUp) && !outs[0].swung && outs[0].attack.is_none(), "{:?}", outs[0]);
        let fell = outs.iter().position(|o| o.swung).expect("never swung");
        assert!((fell as f32 * DT - wind).abs() < 2.0 * DT, "fell {fell} frames after the click");
        assert!(outs.iter().all(|o| o.attack.is_none()) && walker.body.yaw.abs() < 0.05, "facing {}", walker.body.yaw);
        // Someone where the camera looks (north) is hit as it falls, not
        // before, whatever side they're on; someone where it faced at the
        // click (east) isn't.
        for side in [Side::Enemy, Side::Ally, Side::None] {
            let north_of = someone(Vec3::new(0.0, 0.0, -1.3), side, 7);
            let east_of = someone(Vec3::new(1.3, 0.0, 0.0), side, 8);
            let (_, outs) = swing(&[north_of, east_of], &mut world);
            let hit: Vec<(usize, Who)> = outs.iter().enumerate().filter_map(|(k, o)| match o.attack {
                Some(Attack::Melee { who, .. }) => Some((k, who)),
                _ => None,
            }).collect();
            assert!(hit.len() == 1 && hit[0].1 == north_of.who && outs[hit[0].0].swung, "{side:?}: {hit:?}");
            assert!((hit[0].0 as f32 * DT - wind).abs() < 2.0 * DT, "{side:?}: hit {} frames after the click", hit[0].0);
        }
        // Let go of mid-wind-up (thinking for itself, nothing about), or
        // killed: no blow left hanging.
        let mut walker = walker_here();
        pilot_step(&mut walker, &mut world, &click, &[]);
        let (current, _) = maze_world(false, 2);
        let player = player_at(Vec3::new(0.0, 0.0, 30.0));
        let (cfg, mut rng) = (EnemySettings::default(), Rng::new(3));
        let mut swung = false;
        for _ in 0..60 {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            swung |= walker.think(&mut senses, &cfg, &mut rng, DT).swung;
        }
        assert!(walker.blow.is_none() && !swung, "{:?}", walker.blow);
        let mut walker = walker_here();
        pilot_step(&mut walker, &mut world, &click, &[]);
        walker.wound(0, 1000.0, Who::Player);
        assert!(!pilot_step(&mut walker, &mut world, &north, &[]).swung && walker.blow.is_none());
    }

    #[test]
    fn driven_creatures_use_what_they_carry_wherever_the_crosshair_is() {
        let mut world = floor_and_wall(40.0);
        let start = Vec3::new(0.0, HALF + RADIUS, 0.0);
        // The crosshair on the wall 40 m east, or on the sky over it, as far
        // as it reaches (150 m off).
        let wall = Vec3::new(40.0, 2.0, 0.0);
        let sky = start + Vec3::new(0.87, 0.5, 0.0) * 150.0;
        let weapons = [
            Weapon::Gun,
            Weapon::Shotgun,
            Weapon::Smg,
            Weapon::Rail,
            Weapon::Rocket,
            Weapon::Grenade,
            Weapon::Javelin,
            Weapon::Bow,
            Weapon::Energy,
            Weapon::Sword,
            Weapon::Hammer,
        ];
        // Toward `aim` from `from`: along the line (shots), or over the
        // ground (throws).
        let off = |from: Vec3, way: Vec3, aim: Vec3| way.angle_between(aim - from);
        let level = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
        for (weapon, aim) in weapons.into_iter().flat_map(|w| [(w, wall), (w, sky)]) {
            // Facing away (west), the camera looking east at it.
            let mut b = Brain::new(Species::Walker, start, 1.0, &mut Rng::new(4)).with_side(Side::Ally).with_weapon(weapon);
            b.body.yaw = FRAC_PI_2;
            let east = Pilot { yaw: -FRAC_PI_2, aim, ..default() };
            let mut outs = vec![pilot_step(&mut b, &mut world, &Pilot { attack: true, ..east }, &[])];
            outs.extend((0..60).map(|_| pilot_step(&mut b, &mut world, &east, &[])));
            let what = format!("{weapon:?} at {aim}");
            if matches!(weapon, Weapon::Sword | Weapon::Hammer) {
                // Wound up, then swung.
                let fell = outs.iter().position(|o| o.swung).unwrap_or_else(|| panic!("{what}: never swung"));
                assert!(outs[0].sound == Some(Sound::WindUp) && (fell as f32 * DT - b.blow_of().0).abs() < 2.0 * DT, "{what}: swung after {fell} frames");
                continue;
            }
            // Shot or thrown on the click.
            let attack = outs[0].attack.unwrap_or_else(|| panic!("{what}: nothing on the click"));
            assert!(outs[1..].iter().all(|o| o.attack.is_none()), "{what}: more than one");
            // How far off from straight at it, and how near it the arc comes
            // (throws it can reach), or how steeply it went (those it can't).
            let thrown = |from: Vec3, vel: Vec3, gravity: f32| {
                let flight = Throw { origin: from, vel, gravity };
                let near = (0..2000).map(|k| flight.pos(k as f32 * 0.005).distance(aim)).fold(f32::INFINITY, f32::min);
                match aim_throw(from, aim, Vec3::ZERO, vel.length(), gravity) {
                    Some(_) => assert!(near < 3.0, "{what}: came down {near} m off"),
                    None => {
                        let want = throw_toward(from, aim, vel.length());
                        assert!(vel.angle_between(want) < 0.1, "{what}: thrown at {vel}, not {want}");
                    }
                }
                off(level(from), level(vel), level(aim))
            };
            let miss = match (weapon, attack) {
                (Weapon::Gun | Weapon::Shotgun | Weapon::Smg | Weapon::Rail, Attack::Shot { from, dir, weapon: w, .. }) if w == weapon => off(from, dir, aim),
                (Weapon::Rocket, Attack::Shell { kind: ShellKind::Rocket, from, vel, .. }) => off(from, vel, aim),
                (Weapon::Energy, Attack::Ball { from, vel, .. }) => off(from, vel, aim),
                (Weapon::Grenade, Attack::Shell { kind: ShellKind::Grenade, from, vel, .. }) => thrown(from, vel, explosives::GRENADE.1),
                (Weapon::Javelin, Attack::Throw { throw, .. }) => thrown(throw.origin, throw.vel, throw.gravity),
                (Weapon::Bow, Attack::Arrow { from, vel, .. }) => thrown(from, vel, crate::bow::FALL),
                (_, other) => panic!("{what}: {other:?}"),
            };
            assert!(miss < 0.12, "{what}: {miss} rad off");
        }
    }

    #[test]
    fn driven_creatures_do_their_kinds_special_moves() {
        let (current, _) = maze_world(false, 2);
        let mut world = floor_and_wall(14.0);
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(5);
        let player = player_at(Vec3::new(0.0, 0.0, 30.0));
        let foe = |at: Vec3| Target { who: Who::Creature(Entity::from_raw_u32(7).unwrap()), side: Side::Enemy, pos: at, head: at + Vec3::Y * 0.6, vel: Vec3::ZERO, cell: None, species: Some(Species::Walker), afraid: false, ready: false };
        // Driven for `seconds`, `first` the first frame and `then` after,
        // with `targets` about: what came of it.
        let mut drive = |b: &mut Brain, first: Pilot, then: Pilot, seconds: f32, targets: &[Target]| {
            let mut outs = Vec::new();
            for k in 0..(seconds / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                senses.targets.extend_from_slice(targets);
                outs.push(b.pilot(&mut senses, &cfg, &mut rng, if k == 0 { &first } else { &then }, DT));
            }
            outs
        };
        let stand = |x: f32, z: f32| Vec3::new(x, HALF + RADIUS, z);
        let east = Pilot { yaw: -FRAC_PI_2, ..default() };
        let click = Pilot { special: true, ..east };
        // A brute charges the way it faces, running down what's in its way,
        // into the wall, which stuns it.
        let mut brute = Brain::new(Species::Brute, stand(0.0, 0.0), 1.0, &mut Rng::new(1)).with_side(Side::Ally);
        brute.body.yaw = -FRAC_PI_2;
        let outs = drive(&mut brute, click, east, 2.5, &[foe(stand(5.0, 0.0))]);
        assert!(outs.iter().any(|o| matches!(o.attack, Some(Attack::Ram { .. }))), "nothing rammed");
        assert!(brute.body.pos.x > 11.0 && matches!(brute.act, Act::Stunned(_)), "at {} {:?}", brute.body.pos, brute.act);
        // A hopper leaps at the crosshair.
        let mut hopper = Brain::new(Species::Hopper, stand(0.0, -10.0), 1.0, &mut Rng::new(2));
        drive(&mut hopper, east, east, 0.2, &[]);
        drive(&mut hopper, Pilot { aim: stand(7.0, -10.0), ..click }, east, 1.5, &[]);
        assert!(hopper.body.pos.distance(stand(7.0, -10.0)) < 1.0 && hopper.act == Act::Usual, "at {}", hopper.body.pos);
        // A turtle pulls into its shell and stays there, driven or not,
        // taking little hurt; again, and it's out and goes.
        let ahead = Pilot { input: MoveInput { dir: Vec2::Y, ..default() }, ..east };
        let mut turtle = Brain::new(Species::Turtle, stand(0.0, 10.0), 1.0, &mut Rng::new(3));
        drive(&mut turtle, Pilot { special: true, ..ahead }, ahead, 1.0, &[]);
        let health = turtle.health;
        turtle.wound(0, 10.0, Who::Player);
        assert!(matches!(turtle.act, Act::Shell(_)) && turtle.body.pos.x < 0.1 && health - turtle.health < 2.0, "at {} {:?}", turtle.body.pos, turtle.act);
        drive(&mut turtle, Pilot { special: true, ..ahead }, ahead, 1.0, &[]);
        assert!(turtle.act == Act::Usual && turtle.body.pos.x > 0.5, "at {} {:?}", turtle.body.pos, turtle.act);
        // A statue turns to stone (and back).
        let mut statue = Brain::new(Species::Statue, stand(0.0, 20.0), 1.0, &mut Rng::new(4));
        drive(&mut statue, Pilot { special: true, ..ahead }, ahead, 0.5, &[]);
        assert!(statue.act == Act::Stone && statue.body.pos.x < 0.1, "at {} {:?}", statue.body.pos, statue.act);
        drive(&mut statue, Pilot { special: true, ..ahead }, ahead, 0.5, &[]);
        assert!(statue.act == Act::Usual && statue.body.pos.x > 0.2, "at {} {:?}", statue.body.pos, statue.act);
        // A pigeon takes off, and climbs with Space.
        let up = Pilot { input: MoveInput { up: true, ..default() }, ..east };
        let mut pigeon = Brain::new(Species::Pigeon, stand(0.0, -20.0), 1.0, &mut Rng::new(5));
        drive(&mut pigeon, Pilot { special: true, ..up }, up, 1.0, &[]);
        assert!(pigeon.body.mode == MoveMode::Fly && pigeon.body.pos.y > HALF + RADIUS + 2.0, "at {}", pigeon.body.pos);
    }

    /// A room 10 m across and `high` high (from x, z = -5 to 5), walled,
    /// floored and ceilinged with boxes.
    fn room(high: f32) -> CollisionWorld {
        let mut tris = Vec::new();
        let at = Vec3::new;
        tris.extend(block(at(-6.0, -0.5, -6.0), at(6.0, 0.0, 6.0)));
        tris.extend(block(at(-6.0, high, -6.0), at(6.0, high + 0.5, 6.0)));
        tris.extend(block(at(5.0, 0.0, -6.0), at(5.5, high, 6.0)));
        tris.extend(block(at(-5.5, 0.0, -6.0), at(-5.0, high, 6.0)));
        tris.extend(block(at(-5.0, 0.0, 5.0), at(5.0, high, 5.5)));
        tris.extend(block(at(-5.0, 0.0, -5.5), at(5.0, high, -5.0)));
        CollisionWorld::new(tris, 1.0)
    }

    /// A centipede of four with its head at `head`, on what's `up` from
    /// it (away from it), heading along `ahead`.
    fn crawler_at(head: Vec3, up: Vec3, ahead: Vec3) -> Brain {
        let mut rng = Rng::new(9);
        let mut c = Brain::new(Species::Centipede, head + up * (HALF + RADIUS - SEGMENT), 1.0, &mut rng).with_length(4).with_side(Side::Ally);
        (c.up, c.ahead) = (up, ahead);
        c.body.pos = head + up * (HALF + RADIUS - SEGMENT);
        c.lay_segments();
        c
    }

    /// Drive `c` with `pilot` for `seconds`: the head's way, step by step.
    fn drive(c: &mut Brain, world: &mut CollisionWorld, pilot: &Pilot, seconds: f32) -> Vec<Vec3> {
        let (current, _) = maze_world(false, 2);
        let (cfg, mut rng) = (EnemySettings::default(), Rng::new(3));
        let player = player_at(Vec3::new(0.0, 0.0, 30.0));
        (0..(seconds / DT) as usize)
            .map(|_| {
                let mut senses = Senses::new(world, &current, &player, None);
                c.pilot(&mut senses, &cfg, &mut rng, pilot, DT);
                c.head_point()
            })
            .collect()
    }

    #[test]
    fn driven_centipedes_climb_where_the_camera_looks() {
        // On the floor, facing the wall at x = 5 (the camera level, facing
        // it too), W: across and up it, and on up it.
        let mut world = room(8.0);
        let w = Pilot { input: MoveInput { dir: Vec2::Y, ..default() }, yaw: -FRAC_PI_2, ..default() };
        let mut c = crawler_at(Vec3::new(0.0, SEGMENT, 0.0), Vec3::Y, Vec3::X);
        let way = drive(&mut c, &mut world, &w, 2.4);
        let h = c.head_point();
        assert!(c.up.x < -0.9 && h.y > 1.5, "not up the wall: head at {h}, up {}", c.up);
        let more = drive(&mut c, &mut world, &w, 0.6);
        assert!(more.last().unwrap().y > h.y + 1.0 && c.up.x < -0.9, "stopped climbing at {}", more.last().unwrap());
        assert!(way.iter().chain(&more).all(|p| p.x < 5.0), "into the wall");
        // On the wall, D: along it to the camera's right (+z), still on it.
        let d = Pilot { input: MoveInput { dir: Vec2::X, ..default() }, ..w };
        let before = c.head_point();
        drive(&mut c, &mut world, &d, 0.8);
        let after = c.head_point();
        // (It turns over a moment, so it's up a little further first.)
        assert!(after.z > before.z + 1.5 && (after.y - before.y).abs() < 1.0 && c.up.x < -0.9, "D went from {before} to {after}");
        // Looking well down at it, W: down it.
        let down = Pilot { pitch: -0.9, ..w };
        drive(&mut c, &mut world, &down, 0.6);
        assert!(c.head_point().y < after.y - 1.0, "didn't come down: {}", c.head_point());
    }

    #[test]
    fn driven_centipedes_go_the_way_the_camera_faces_on_the_ceiling_and_leap() {
        // On the ceiling, the camera level facing +z: W goes that way.
        let mut world = room(3.0);
        let w = Pilot { input: MoveInput { dir: Vec2::Y, ..default() }, yaw: PI, ..default() };
        let mut c = crawler_at(Vec3::new(0.0, 3.0 - SEGMENT, -2.0), Vec3::NEG_Y, Vec3::Z);
        drive(&mut c, &mut world, &w, 0.6);
        let h = c.head_point();
        assert!(h.z > -0.5 && c.up.y < -0.9 && (h.y - (3.0 - SEGMENT)).abs() < 0.1, "on the ceiling at {h}, up {}", c.up);
        // Space there: it drops, and lands on the floor.
        let jump = Pilot { input: MoveInput { jump: true, ..default() }, ..w };
        drive(&mut c, &mut world, &jump, DT);
        assert!(c.falling, "didn't let go");
        drive(&mut c, &mut world, &Pilot { input: MoveInput::default(), ..w }, 1.0);
        assert!(!c.falling && c.up.y > 0.9 && c.head_point().y < 0.5, "came down at {}, up {}", c.head_point(), c.up);
        // On the floor: up and along, and down again further on.
        let start = c.head_point();
        drive(&mut c, &mut world, &jump, DT);
        let way = drive(&mut c, &mut world, &Pilot { input: MoveInput::default(), ..w }, 1.0);
        let top = way.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        let end = c.head_point();
        assert!(top > start.y + 0.8 && !c.falling && end.y < 0.5 && end.distance(start) > 1.0, "leapt from {start} to {end}, as high as {top}");
    }

    #[test]
    fn a_centipede_down_to_its_head_goes_half_as_fast_again() {
        // Driven ahead across the floor for a second: the head alone gets
        // half as far again as a centipede of four.
        let w = Pilot { input: MoveInput { dir: Vec2::Y, ..default() }, yaw: -FRAC_PI_2, ..default() };
        let mut world = room(4.0);
        let gone = |n: usize, world: &mut CollisionWorld| {
            let mut c = crawler_at(Vec3::new(-4.0, SEGMENT, 0.0), Vec3::Y, Vec3::X);
            c.segments.truncate(n);
            let start = c.head_point();
            drive(&mut c, world, &w, 1.0);
            c.head_point().x - start.x
        };
        let (one, four) = (gone(1, &mut world), gone(4, &mut world));
        assert!((one / four - 1.5).abs() < 0.08, "{one} against {four}");
        // (And left to itself, likewise: its speed's its kind's, half again.)
        let mut rng = Rng::new(1);
        let lone = Brain::new(Species::Centipede, Vec3::ZERO, 1.0, &mut rng).with_length(1);
        assert_eq!((lone.quickness(), Brain::new(Species::Centipede, Vec3::ZERO, 1.0, &mut rng).with_length(3).quickness()), (1.5, 1.0));
    }

    #[test]
    fn walkers_stop_at_the_top_of_cliffs() {
        // A plateau 6 m high, 16 m across; the player well off on the
        // ground below, in plain view.
        let (current, _) = maze_world(false, 2);
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-200.0, -200.0), at(200.0, -200.0), at(200.0, 200.0), at(-200.0, 200.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        tris.extend(block(Vec3::new(-8.0, 0.0, -8.0), Vec3::new(8.0, 6.0, 8.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        let cfg = EnemySettings { sight: 100.0, ..default() };
        let player = player_at(Vec3::new(60.0, 0.0, 0.0));
        let top = 6.0 + HALF + RADIUS;
        for species in [Species::Walker, Species::Brute, Species::Bomber, Species::Ghost, Species::Sheep] {
            let mut rng = Rng::new(11);
            let mut brain = Brain::new(species, Vec3::new(0.0, top, 0.0), 1.0, &mut rng);
            brain.body.yaw = -FRAC_PI_2;
            if species.fights() {
                brain.alert(Who::Player);
            } else {
                brain.startle(Vec3::new(-3.0, top, 0.0));
            }
            let mut furthest = 0.0f32;
            for _ in 0..(8.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                brain.think(&mut senses, &cfg, &mut rng, DT);
                furthest = furthest.max(brain.body.pos.x);
            }
            let p = brain.body.pos;
            assert!(p.y > 6.0, "{species:?} went over the edge, to {p}");
            assert!(furthest > 5.5, "{species:?} only got to x = {furthest}");
        }
    }

    /// A walker after the player, in plain view across `tris` (and the
    /// ground far below), starting at `from` facing +x, for `seconds`: where
    /// it got to, and how far along x at most.
    fn chase(tris: Vec<[Vec3; 3]>, from: Vec3, player: Vec3, seconds: f32) -> (Vec3, f32) {
        let (current, _) = maze_world(false, 2);
        let mut world = CollisionWorld::new(tris, 2.0);
        let cfg = EnemySettings { sight: 100.0, ..default() };
        let mut target = Player::default();
        target.pos = player;
        let mut rng = Rng::new(11);
        let mut brain = Brain::new(Species::Walker, from, 1.0, &mut rng);
        brain.body.yaw = -FRAC_PI_2;
        brain.alert(Who::Player);
        let mut furthest = from.x;
        for _ in 0..(seconds / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &target, None);
            brain.think(&mut senses, &cfg, &mut rng, DT);
            furthest = furthest.max(brain.body.pos.x);
        }
        (brain.body.pos, furthest)
    }

    /// Two ledges 4 m up (the first from x = -10 to 0, the second from
    /// `gap` on) over ground far below, and the ground.
    fn ledges(gap: f32) -> Vec<[Vec3; 3]> {
        let at = |x: f32, z: f32| Vec3::new(x, -20.0, z);
        let (a, b, c, d) = (at(-200.0, -200.0), at(200.0, -200.0), at(200.0, 200.0), at(-200.0, 200.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        tris.extend(block(Vec3::new(-10.0, -20.0, -10.0), Vec3::new(0.0, 4.0, 10.0)));
        tris.extend(block(Vec3::new(gap, -20.0, -10.0), Vec3::new(gap + 20.0, 4.0, 10.0)));
        tris
    }

    #[test]
    fn a_centipede_turns_about_for_what_is_right_behind_it() {
        // Heading straight away from where it's going, a wall 2 m ahead:
        // it turns round on the floor (it went on, up the wall and over).
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-50.0, 0.0, -50.0), at(50.0, 0.0, -50.0), at(50.0, 0.0, 50.0), at(-50.0, 0.0, 50.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        tris.extend(block(at(-20.0, 0.0, -2.4), at(20.0, 3.0, -2.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        let mut rng = Rng::new(3);
        let mut c = Brain::new(Species::Centipede, at(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        c.ahead = Vec3::NEG_Z;
        let goal = at(0.0, 0.0, 8.0);
        for _ in 0..(3.0 / DT) as usize {
            c.crawl(&mut world, Some(goal), 3.5, DT);
            assert!(c.up.y > 0.9, "up the wall at {}", c.head_point());
        }
        assert!(c.head_point().distance(goal) < 1.5, "at {}", c.head_point());
    }

    #[test]
    fn centipedes_get_up_to_someone_on_top_of_a_wall() {
        // Someone stood on a wall 3 m high (thin as a maze's or thick, short
        // or long; at its middle, 0.3 m from its end, 1.2 m from it), and a
        // centipede on the ground from every side, from beyond its end and
        // from right at its foot: within reach of them in a few seconds.
        // (Under them it went round and round on the ground: the wall met
        // slantwise, or by its end, was taken for a post to go round.)
        let (current, _) = maze_world(false, 2);
        // (Off where the maze's cells are: no routes, as in the open.)
        let o = Vec3::new(-300.0, 0.0, -300.0);
        let at = |x: f32, z: f32| o + Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-200.0, -200.0), at(200.0, -200.0), at(200.0, 200.0), at(-200.0, 200.0));
        let cfg = EnemySettings { sight: 100.0, ..default() };
        for thick in [0.1f32, 0.3, 0.6, 1.2] {
            for long in [4.0f32, 12.0] {
                for zp in [0.0, long / 2.0 - 0.3, long / 2.0 - 1.2] {
                    for from in [(-5.0f32, 0.0f32), (-5.0, 3.0), (5.0, -2.0), (-2.0, -long / 2.0 - 3.0), (0.1, long / 2.0 + 4.0), (-1.0, 1.0), (6.0, 6.0), (-0.6, 0.2)] {
                        let mut tris = vec![[a, c, b], [a, d, c]];
                        tris.extend(block(o + Vec3::new(0.0, 0.0, -long / 2.0), o + Vec3::new(thick, 3.0, long / 2.0)));
                        let mut world = CollisionWorld::new(tris, 2.0);
                        let mut target = Player::default();
                        target.pos = o + Vec3::new(thick / 2.0, 3.0 + HALF + RADIUS, zp);
                        let feet = target.pos - Vec3::Y * (HALF + RADIUS);
                        let mut rng = Rng::new(11);
                        let mut brain = Brain::new(Species::Centipede, o + Vec3::new(from.0, HALF + RADIUS, from.1), 1.0, &mut rng);
                        brain.alert(Who::Player);
                        let mut nearest = f32::MAX;
                        for _ in 0..(8.0 / DT) as usize {
                            let mut senses = Senses::new(&mut world, &current, &target, None);
                            brain.think(&mut senses, &cfg, &mut rng, DT);
                            nearest = nearest.min(brain.head_point().distance(feet));
                        }
                        let ends = brain.head_point() - o;
                        assert!(nearest < 1.0, "a wall {thick} thick and {long} long, them {zp} along, from {from:?}: no nearer than {nearest}, ends at {ends}");
                    }
                }
            }
        }
    }

    #[test]
    fn walkers_leap_gaps_they_can_clear_and_no_others() {
        let top = 4.0 + HALF + RADIUS;
        // Two metres across: over, and on to the player.
        let (p, _) = chase(ledges(2.0), Vec3::new(-6.0, top, 0.0), Vec3::new(14.0, top, 0.0), 6.0);
        assert!(p.x > 4.0 && p.y > 4.0, "didn't get across: at {p}");
        // Six: it stays at the edge.
        let (p, furthest) = chase(ledges(6.0), Vec3::new(-6.0, top, 0.0), Vec3::new(14.0, top, 0.0), 6.0);
        assert!(p.y > 4.0 && furthest < 0.5 && furthest > -2.0, "went for it: at {p}, as far as {furthest}");
    }

    #[test]
    fn walkers_hop_low_walls_but_not_high_ones() {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-200.0, -200.0), at(200.0, -200.0), at(200.0, 200.0), at(-200.0, 200.0));
        let wall = |h: f32| {
            let mut tris = vec![[a, c, b], [a, d, c]];
            tris.extend(block(Vec3::new(3.0, 0.0, -30.0), Vec3::new(3.4, h, 30.0)));
            tris
        };
        let ground = HALF + RADIUS;
        // Knee high: over it.
        let (p, _) = chase(wall(0.8), Vec3::new(0.0, ground, 0.0), Vec3::new(12.0, ground, 0.0), 5.0);
        assert!(p.x > 5.0, "didn't get over 0.8 m: at {p}");
        // Over its head: not (no way round, either).
        let (p, furthest) = chase(wall(2.5), Vec3::new(0.0, ground, 0.0), Vec3::new(12.0, ground, 0.0), 5.0);
        assert!(furthest < 3.0, "got over 2.5 m: at {p}");
    }

    #[test]
    fn walkers_walk_up_ramps_and_hills_without_jumping() {
        // Ground rising along x as `height` says, 60 m across, from x = 0
        // to 30: walking up after the player at the top, it never jumps.
        let surface = |height: &dyn Fn(f32) -> f32| {
            let at = |x: f32, z: f32| Vec3::new(x, height(x), z);
            let mut tris = Vec::new();
            let xs: Vec<f32> = (-40..=120).map(|k| k as f32 * 0.25).collect();
            for x in xs.windows(2) {
                let (a, b, c, d) = (at(x[0], -30.0), at(x[1], -30.0), at(x[1], 30.0), at(x[0], 30.0));
                tris.extend([[a, c, b], [a, d, c]]);
            }
            tris
        };
        let ground = HALF + RADIUS;
        // Ramps of so many degrees from x = 2 to 12, or (none) hills 2.4 m
        // high, 10 m apart.
        for (label, degrees) in [("15°", Some(15f32)), ("30°", Some(30.0)), ("45°", Some(45.0)), ("hills", None)] {
            let height = move |x: f32| match degrees {
                Some(d) => (x.clamp(2.0, 12.0) - 2.0) * d.to_radians().tan(),
                None => 1.2 * (1.0 - (x.clamp(0.0, 30.0) * TAU / 10.0).cos()),
            };
            let (current, _) = maze_world(false, 2);
            let mut world = CollisionWorld::new(surface(&height), 2.0);
            let cfg = EnemySettings { sight: 100.0, ..default() };
            let mut target = Player::default();
            target.pos = Vec3::new(28.0, height(28.0) + ground, 0.0);
            let mut rng = Rng::new(11);
            let mut brain = Brain::new(Species::Walker, Vec3::new(0.0, height(0.0) + ground, 0.0), 1.0, &mut rng);
            brain.body.yaw = -FRAC_PI_2;
            brain.alert(Who::Player);
            let mut jumps = 0;
            for _ in 0..(12.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &target, None);
                brain.think(&mut senses, &cfg, &mut rng, DT);
                jumps += std::mem::take(&mut brain.jumped) as u32;
            }
            let p = brain.body.pos;
            assert!(p.x > 24.0, "{label}: only got to {p}");
            assert_eq!(jumps, 0, "{label}: jumped {jumps} times on the way");
        }
    }

    #[test]
    fn brutes_charge_and_stun_themselves_on_walls() {
        let (current, _) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(4);
        // A clear run at the player, 10 m off: it stamps, then charges, and
        // throws them.
        let mut world = floor();
        let player = player_at(Vec3::new(10.0, 0.0, 0.0));
        let mut brute = Brain::new(Species::Brute, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        brute.body.yaw = -FRAC_PI_2;
        brute.alert(Who::Player);
        let (mut stamped, mut fastest, mut rammed, mut t) = (0.0, 0.0f32, None, 0.0);
        while t < 5.0 && rammed.is_none() {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            let out = brute.think(&mut senses, &cfg, &mut rng, DT);
            if matches!(brute.act, Act::WindUp(_)) {
                stamped += DT;
                assert!(brute.body.vel.length() < 0.5, "moved while stamping");
            }
            fastest = fastest.max(brute.body.vel.length());
            if let Some(Attack::Ram { who, damage, throw }) = out.attack {
                rammed = Some((who, damage, throw));
            }
            t += DT;
        }
        let (who, damage, throw) = rammed.expect("never rammed the player");
        assert!(who == Who::Player && damage >= 30.0 && throw.x > 5.0 && throw.y > 3.0, "{damage} {throw}");
        assert!((0.6..1.0).contains(&stamped) && fastest > 9.0, "stamped {stamped} s, fastest {fastest}");
        // They step aside (behind it now): it can't turn, runs on into the
        // wall and is stunned there; then it's up again.
        let mut world = floor_and_wall(12.0);
        let mut brute = Brain::new(Species::Brute, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        brute.body.yaw = -FRAC_PI_2;
        brute.alert(Who::Player);
        let (mut player, mut crashed, mut stunned, mut hit) = (player_at(Vec3::new(8.0, 0.0, 0.0)), false, 0.0, false);
        for _ in 0..(8.0 / DT) as usize {
            if matches!(brute.act, Act::Charge(..)) && brute.body.pos.x > 3.0 {
                player = player_at(Vec3::new(8.0, 0.0, 7.0));
            }
            let mut senses = Senses::new(&mut world, &current, &player, None);
            let out = brute.think(&mut senses, &cfg, &mut rng, DT);
            crashed |= out.sound == Some(Sound::Crash);
            hit |= out.attack.is_some() && stunned == 0.0;
            if matches!(brute.act, Act::Stunned(_)) {
                stunned += DT;
                assert!(brute.body.pos.x > 10.5 && brute.body.pos.x < 12.0, "stunned at {}", brute.body.pos);
            }
        }
        assert!(crashed && !hit && (STUN - 0.1..STUN + 0.1).contains(&stunned), "crashed {crashed}, hit {hit}, stunned {stunned} s");
        assert!(brute.act != Act::Stone && brute.alive());
    }

    #[test]
    fn bombers_blow_up_by_what_theyre_after_or_when_killed() {
        let (current, _) = maze_world(false, 2);
        let mut world = floor();
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(4);
        let player = player_at(Vec3::new(9.0, 0.0, 0.0));
        let mut bomber = Brain::new(Species::Bomber, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        bomber.body.yaw = -FRAC_PI_2;
        bomber.alert(Who::Player);
        let (mut lit, mut burst, mut t) = (None, None, 0.0);
        while t < 6.0 && burst.is_none() {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            let out = bomber.think(&mut senses, &cfg, &mut rng, DT);
            if out.sound == Some(Sound::Fuse) {
                lit = Some((t, bomber.body.pos.distance(player.pos)));
            }
            if matches!(out.attack, Some(Attack::Burst)) {
                burst = Some((t, bomber.body.pos.distance(player.pos)));
            }
            t += DT;
        }
        let ((lit_at, lit_from), (burst_at, burst_from)) = (lit.expect("never lit"), burst.expect("never went off"));
        assert!(lit_from < FUSE.0 + 0.2 && (burst_at - lit_at - FUSE.1).abs() < 0.05, "lit {lit_from} m off at {lit_at}, burst at {burst_at}");
        assert!(burst_from < BOMB.0 * 0.5 && !bomber.alive(), "went off {burst_from} m away");
        // (In pieces, as every bomber's death is: not lying as a corpse.)
        assert!(bomber.gibbed);
        // Just the once.
        let mut senses = Senses::new(&mut world, &current, &player, None);
        assert!(bomber.think(&mut senses, &cfg, &mut rng, DT).attack.is_none());
        // Shot dead, it goes off all the same (once).
        let mut bomber = Brain::new(Species::Bomber, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        assert!(bomber.wound(0, 100.0, Who::Player));
        let mut bursts = 0;
        for _ in 0..10 {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            bursts += matches!(bomber.think(&mut senses, &cfg, &mut rng, DT).attack, Some(Attack::Burst)) as u32;
        }
        assert_eq!(bursts, 1);
        assert!(bomber.gone(), "still showing after its blast");
    }

    #[test]
    fn spitters_lob_over_walls_onto_what_theyre_after() {
        // Under an open sky, with a 4 m wall between: it hears them, and its
        // globs go over the wall and come down by them.
        let (current, _) = maze_world(false, 2);
        let mut world = floor_and_wall(5.0);
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(4);
        let player = player_at(Vec3::new(10.0, 0.0, 1.0));
        let mut spitter = Brain::new(Species::Spitter, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        let start = spitter.body.pos;
        let mut lobs = Vec::new();
        for _ in 0..(8.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            match spitter.think(&mut senses, &cfg, &mut rng, DT).attack {
                Some(Attack::Shell { kind: ShellKind::Glob, from, vel, damage }) => lobs.push((from, vel, damage)),
                Some(other) => panic!("{other:?}"),
                None => {}
            }
        }
        assert!((2..=4).contains(&lobs.len()), "{} lobs in 8 s", lobs.len());
        assert!(spitter.body.pos.distance(start) < 0.5 && spitter.hunting(), "wandered off to {}", spitter.body.pos);
        for (from, vel, damage) in lobs {
            let at = |t: f32| from + vel * t - Vec3::Y * (0.5 * explosives::GLOB.0 * t * t);
            // Over the wall (it's at x = 5), and down within the splash of them.
            let over = (0..400).map(|k| at(k as f32 * 0.01)).find(|p| p.x >= 5.2).expect("never got to the wall");
            let down = (0..400).map(|k| at(k as f32 * 0.01)).find(|p| p.y <= 0.1 && p.x > 1.0).expect("never came down");
            assert!(over.y > 4.2, "into the wall at {over}");
            assert!(Vec2::new(down.x - player.pos.x, down.z - player.pos.z).length() < explosives::GLOB.1 + 1.0, "landed at {down}");
            assert!(damage > 5.0);
        }
        // Under a roof it only spits at what it can see.
        let (roofed, _) = maze_world(true, 2);
        let mut spitter = Brain::new(Species::Spitter, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        for _ in 0..(5.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &roofed, &player, None);
            assert!(spitter.think(&mut senses, &cfg, &mut rng, DT).attack.is_none(), "spat through the wall");
        }
    }

    #[test]
    fn hoppers_leap_out_of_water() {
        // A pool 3 m deep and 8 m across in a floor: a hopper afloat in the
        // middle of it, after someone on the bank, is out of it in a leap
        // or two (it used to float there for good: it leapt only off the
        // ground); and so is one with no one to go for.
        let (current, _) = maze_world(false, 2);
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| [[a, b, c], [a, c, d]];
        let mut tris = Vec::new();
        tris.extend(quad(at(-4.0, -3.0, -50.0), at(-4.0, -3.0, 50.0), at(4.0, -3.0, 50.0), at(4.0, -3.0, -50.0)));
        for side in [-1.0f32, 1.0] {
            let (near, far) = (4.0 * side, 200.0 * side);
            tris.extend(quad(at(near.min(far), 0.0, -50.0), at(near.min(far), 0.0, 50.0), at(near.max(far), 0.0, 50.0), at(near.max(far), 0.0, -50.0)));
            let wall = quad(at(near, -3.0, -50.0), at(near, -3.0, 50.0), at(near, 0.0, 50.0), at(near, 0.0, -50.0));
            tris.extend(wall.map(|[a, b, c]| if side > 0.0 { [a, b, c] } else { [a, c, b] }));
        }
        let cfg = EnemySettings::default();
        for alerted in [true, false] {
            let mut world = CollisionWorld::new(tris.clone(), 2.0);
            world.water = -0.3;
            let mut rng = Rng::new(4);
            let player = player_at(Vec3::new(12.0, 0.0, 0.0));
            let mut hopper = Brain::new(Species::Hopper, Vec3::new(0.0, -0.7, 0.0), 1.0, &mut rng);
            let (mut swam, mut out_at) = (false, None);
            for k in 0..1200 {
                if alerted {
                    hopper.alert(Who::Player);
                }
                let mut senses = Senses::new(&mut world, &current, &player, None);
                hopper.think(&mut senses, &cfg, &mut rng, DT);
                swam |= hopper.body.swimming;
                if hopper.body.grounded && hopper.body.pos.y > 0.5 {
                    out_at = Some(k);
                    break;
                }
            }
            assert!(swam, "alerted {alerted}: never in the water");
            assert!(out_at.is_some(), "alerted {alerted}: still in the water at {} ({:?})", hopper.body.pos, hopper.act);
        }
    }

    #[test]
    fn hoppers_go_in_leaps_and_land_on_what_theyre_after() {
        let (current, _) = maze_world(false, 2);
        let mut world = floor();
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(4);
        let player = player_at(Vec3::new(14.0, 0.0, 0.0));
        let mut hopper = Brain::new(Species::Hopper, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        hopper.body.yaw = -FRAC_PI_2;
        hopper.alert(Who::Player);
        let (mut leaps, mut top, mut landed, mut hit, mut t) = (0, 0.0f32, None, None, 0.0);
        while t < 8.0 && hit.is_none() {
            let was = hopper.act;
            let before = hopper.body.pos;
            let mut senses = Senses::new(&mut world, &current, &player, None);
            let out = hopper.think(&mut senses, &cfg, &mut rng, DT);
            if hopper.act == Act::Leap && was != Act::Leap {
                leaps += 1;
                assert!(matches!(was, Act::Crouch(_)), "leapt without crouching, from {was:?}");
            }
            if hopper.act != Act::Leap && was != Act::Leap {
                // On the ground it stays where it came down.
                assert!(hopper.body.pos.distance(before) < 0.05, "walked from {before} to {}", hopper.body.pos);
            }
            if was == Act::Leap && hopper.act != Act::Leap {
                landed = landed.or(Some(hopper.body.pos));
            }
            top = top.max(hopper.body.pos.y - HALF - RADIUS);
            if let Some(Attack::Ram { who, damage, .. }) = out.attack {
                hit = Some((who, damage, hopper.act));
            }
            t += DT;
        }
        let (who, damage, act) = hit.expect("never landed on the player");
        assert!(who == Who::Player && damage > 5.0 && act == Act::Leap, "{damage} {act:?}");
        // Two leaps to get there (14 m, 9 m a leap), the first as far as a leap goes.
        assert!(leaps == 2 && top > 1.5, "{leaps} leaps, up to {top} m");
        assert!(landed.is_some_and(|p| (p.x - LEAP).abs() < 1.0), "first came down at {landed:?}");
    }

    #[test]
    fn statues_stand_like_stone_while_theyre_looked_at() {
        let (current, _) = maze_world(false, 2);
        let mut world = floor();
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(4);
        let player = player_at(Vec3::new(12.0, 0.0, 0.0));
        let mut statue = Brain::new(Species::Statue, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        statue.body.yaw = -FRAC_PI_2;
        statue.alert(Who::Player);
        let start = statue.body.pos;
        // Looked at (the player facing it): it doesn't stir, and stone takes
        // half the hurt.
        let watch = Some((player.eye(), Vec3::NEG_X, 0.55));
        for _ in 0..(3.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            senses.watch = watch;
            let out = statue.think(&mut senses, &cfg, &mut rng, DT);
            assert!(out.attack.is_none() && out.sound.is_none());
        }
        assert!(statue.body.pos.distance(start) < 0.02 && statue.act == Act::Stone && statue.pose == 0.0, "at {}", statue.body.pos);
        let before = statue.health;
        statue.wound(0, 40.0, Who::Player);
        assert!((before - statue.health - 40.0 * STONE).abs() < 1e-3);
        // Looked away from: it comes, quickly, scraping, and strikes; closer
        // to, it's reaching out.
        let away = Some((player.eye(), Vec3::X, 0.55));
        let (mut struck, mut scraped, mut t) = (None, false, 0.0);
        while t < 5.0 && struck.is_none() {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            senses.watch = away;
            let out = statue.think(&mut senses, &cfg, &mut rng, DT);
            scraped |= out.sound == Some(Sound::Scrape);
            if let Some(Attack::Melee { who, damage, .. }) = out.attack {
                struck = Some((who, damage, t));
            }
            t += DT;
        }
        let (who, damage, when) = struck.expect("never got to the player");
        assert!(who == Who::Player && damage >= 25.0 && when < 3.0 && scraped && statue.pose == 1.0, "{damage} after {when} s");
        // Turned on again half way: stone again, where it is, arms out.
        let mut statue = Brain::new(Species::Statue, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        statue.alert(Who::Player);
        for k in 0..(2.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            senses.watch = if k < 55 { away } else { watch };
            statue.think(&mut senses, &cfg, &mut rng, DT);
        }
        assert!((3.0..9.0).contains(&statue.body.pos.x) && statue.body.vel.length() < 0.2 && statue.pose == 1.0, "at {}", statue.body.pos);
    }

    #[test]
    fn wildlife_minds_its_own_business_and_takes_fright() {
        let (current, _) = maze_world(false, 2);
        let mut world = floor();
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(4);
        let home = Vec3::new(0.0, HALF + RADIUS, 0.0);
        // No one near: they amble about a little, attack no one, hunt no one.
        let far = player_at(Vec3::new(60.0, 0.0, 0.0));
        for species in [Species::Turtle, Species::Sheep, Species::Pigeon] {
            let mut b = Brain::new(species, home, 1.0, &mut rng).with_side(Side::Enemy).with_weapon(Weapon::Gun);
            assert!(b.side == Side::Neutral && !b.armed() && !species.fights());
            let mut moved = 0.0f32;
            for _ in 0..(20.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &far, None);
                let out = b.think(&mut senses, &cfg, &mut rng, DT);
                assert!(out.attack.is_none() && !out.spotted && !b.hunting() && b.act == Act::Usual, "{species:?}: {:?}", b.act);
                moved = moved.max(b.body.pos.distance(home));
            }
            assert!((0.3..12.0).contains(&moved), "{species:?} strayed {moved} m");
        }
        // Someone comes up to them.
        let near = player_at(Vec3::new(2.0, 0.0, 0.0));
        // A turtle pulls in (hardly hurt in there), and comes out in its own time.
        let mut turtle = Brain::new(Species::Turtle, home, 1.0, &mut rng);
        let mut heard = false;
        for _ in 0..30 {
            let mut senses = Senses::new(&mut world, &current, &near, None);
            heard |= turtle.think(&mut senses, &cfg, &mut rng, DT).sound == Some(Sound::Shell);
        }
        let (at, health) = (turtle.body.pos, turtle.health);
        assert!(matches!(turtle.act, Act::Shell(_)) && heard && turtle.afraid());
        turtle.wound(0, 50.0, Who::Player);
        assert!((health - turtle.health - 50.0 * SHELL).abs() < 1e-3 && turtle.alive());
        let mut out_again = None;
        for k in 0..(12.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &far, None);
            turtle.think(&mut senses, &cfg, &mut rng, DT);
            if turtle.act == Act::Usual && out_again.is_none() {
                out_again = Some(k as f32 * DT);
                assert!(turtle.body.pos.distance(at) < 0.05, "moved in its shell");
            }
        }
        assert!(out_again.is_some_and(|t| (IN_SHELL.0 - 0.6..IN_SHELL.1 + 0.1).contains(&t)), "out after {out_again:?}");
        // A sheep bolts the other way, bleating; then stops.
        let mut sheep = Brain::new(Species::Sheep, home, 1.0, &mut rng);
        let mut bleated = false;
        for _ in 0..(2.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &near, None);
            bleated |= sheep.think(&mut senses, &cfg, &mut rng, DT).sound == Some(Sound::Baa);
        }
        assert!(sheep.body.pos.x < -5.0 && bleated, "at {}", sheep.body.pos);
        for _ in 0..(8.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &far, None);
            sheep.think(&mut senses, &cfg, &mut rng, DT);
        }
        assert!(sheep.act == Act::Usual && sheep.body.vel.length() < 2.0);
        // Its fellows take fright with it, though no one's near them.
        let mut other = Brain::new(Species::Sheep, home + Vec3::Z * 3.0, 1.0, &mut rng);
        let mut scared = Brain::new(Species::Sheep, home, 1.0, &mut rng);
        scared.startle(Vec3::new(2.0, 0.85, 0.0));
        scared.body.vel = Vec3::NEG_X * 5.0;
        let who = Who::Creature(Entity::from_raw_u32(7).unwrap());
        for _ in 0..30 {
            let mut senses = Senses::new(&mut world, &current, &far, None);
            senses.targets.push(scared.target(who));
            other.think(&mut senses, &cfg, &mut rng, DT);
        }
        assert!(matches!(other.act, Act::Flee(..)) && other.body.vel.x < -1.0, "{:?} going {}", other.act, other.body.vel);
        // A pigeon takes off, flies somewhere else, and comes down there.
        let mut pigeon = Brain::new(Species::Pigeon, home, 1.0, &mut rng);
        let (mut flapped, mut top, mut flew) = (false, 0.0f32, 0.0);
        for _ in 0..(20.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &near, None);
            flapped |= pigeon.think(&mut senses, &cfg, &mut rng, DT).sound == Some(Sound::Flap);
            if pigeon.body.mode == MoveMode::Fly {
                flew += DT;
                top = top.max(pigeon.body.pos.y);
            }
        }
        assert!(flapped && top > 3.0 && flew > 1.0 && flew < 15.0, "flew {flew} s up to {top} m");
        assert!(pigeon.body.mode == MoveMode::Walk && pigeon.body.pos.distance(near.pos) > 6.0, "came down at {}", pigeon.body.pos);
        assert!(pigeon.body.pos.y < HALF + RADIUS + 0.3 && pigeon.act == Act::Usual);
    }

    #[test]
    fn no_ones_after_the_wildlife_but_shots_hit_it() {
        for side in [Side::Enemy, Side::Ally, Side::None] {
            assert!(!side.hostile(Side::Neutral) && !Side::Neutral.hostile(side) && side.harms(Side::Neutral));
        }
        assert!(Side::Enemy.hostile(Side::Ally) && Side::None.hostile(Side::None) && !Side::Enemy.hostile(Side::Enemy));
        assert!(Side::Enemy.harms(Side::Ally) && !Side::Ally.harms(Side::Ally) && Side::None.harms(Side::None));
        // A walker with a sheep right in front of it (and no one else in
        // sight) goes on wandering.
        let (current, _) = maze_world(false, 2);
        let mut world = floor();
        let cfg = EnemySettings::default();
        let mut rng = Rng::new(4);
        let far = player_at(Vec3::new(150.0, 0.0, 0.0));
        let mut walker = Brain::new(Species::Walker, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        walker.body.yaw = -FRAC_PI_2;
        let sheep = Brain::new(Species::Sheep, Vec3::new(3.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        let who = Who::Creature(Entity::from_raw_u32(9).unwrap());
        for _ in 0..120 {
            let mut senses = Senses::new(&mut world, &current, &far, None);
            senses.targets.push(sheep.target(who));
            let out = walker.think(&mut senses, &cfg, &mut rng, DT);
            assert!(!walker.hunting() && out.attack.is_none());
        }
        // The player's shot stops at the sheep; an enemy's too.
        let mut boxes = Vec::new();
        sheep.hitboxes(who, &mut boxes);
        let from = Vec3::new(0.0, 0.6, 0.0);
        for by in [(Side::Ally, Who::Player), (Side::Enemy, Who::Creature(Entity::from_raw_u32(3).unwrap()))] {
            assert_eq!(first_hit(&boxes, by, from, Vec3::X, 50.0).map(|h| h.0.who), Some(who));
        }
    }

    #[test]
    fn every_species_has_its_pictures_and_its_side_shows() {
        let sounds = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sfx");
        for species in Species::ALL {
            let (pngs, names) = (SPRITES[species as usize], species.frames());
            assert_eq!(pngs.len(), names.len(), "{species:?}");
            assert!(species.hurt_frame() <= names.len() && names.len() >= 2);
            assert_eq!(species as usize, Species::ALL.iter().position(|s| *s == species).unwrap());
            assert_eq!(Species::named(&species.name().to_lowercase()), Some(species));
            for cry in ["target", "hurt"] {
                let file = format!("{}_{cry}.ogg", species.name().to_lowercase());
                assert!(sounds.join(&file).is_file(), "no assets/sfx/{file}");
            }
            for (png, name) in pngs.iter().zip(names) {
                let enemy = sprite_image(png, 0);
                assert_eq!((enemy.width(), enemy.height()), (32, 32), "{species:?} {name}");
                let ally = sprite_image(png, 1);
                let count = |image: &Image, test: fn([u8; 3]) -> bool| {
                    let data = image.data.as_ref().unwrap();
                    data.as_chunks::<4>().0.iter().filter(|px| px[3] > 0 && test([px[0], px[1], px[2]])).count()
                };
                let (red, left) = (count(&enemy, reddish), count(&ally, reddish));
                // (Counting the red that's see-through too: it's recoloured all the same.)
                let all_red = enemy.data.as_ref().unwrap().as_chunks::<4>().0.iter().filter(|px| reddish([px[0], px[1], px[2]])).count();
                // Those that take sides are drawn in the enemies' red, and
                // none of it is left for an ally; the rest have none.
                match species.tinted() {
                    true => assert!(red > 3 && left == 0, "{species:?} {name}: {red} red pixels, {left} left for an ally"),
                    false => assert_eq!(red, 0, "{species:?} {name} has red in it"),
                }
                // What isn't red stays as drawn.
                let same = |a: &Image, b: &Image| {
                    let (a, b) = (a.data.as_ref().unwrap().as_chunks::<4>().0, b.data.as_ref().unwrap().as_chunks::<4>().0);
                    a.iter().zip(b).filter(|(p, q)| p == q).count()
                };
                assert_eq!(same(&enemy, &ally), 32 * 32 - all_red, "{species:?} {name}");
            }
        }
        assert_eq!(SEGMENTS.len(), 3);
        assert!(reddish(COLORS[0]) && !reddish([190, 190, 190]) && !reddish([255, 225, 158]) && !reddish(COLORS[1]));
    }

    #[test]
    fn armed_creatures_use_every_gun_and_launcher() {
        let (current, _) = maze_world(false, 2);
        let mut world = floor();
        let cfg = EnemySettings::default();
        let player = player_at(Vec3::new(2.0, 0.0, 2.0));
        for weapon in [Weapon::Shotgun, Weapon::Smg, Weapon::Rail, Weapon::Rocket, Weapon::Grenade] {
            let mut rng = Rng::new(8);
            let mut brain = Brain::new(Species::Walker, player.pos + Vec3::X * 15.0, 1.0, &mut rng).with_weapon(weapon);
            assert!(brain.armed() && brain.holding(), "{weapon:?}");
            brain.body.yaw = FRAC_PI_2;
            brain.alert(Who::Player);
            let mut attack = None;
            for _ in 0..(5.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                if let Some(a) = brain.think(&mut senses, &cfg, &mut rng, DT).attack {
                    attack = Some(a);
                    break;
                }
            }
            match (weapon, attack) {
                (_, Some(Attack::Shot { from, dir, weapon: with, .. })) if weapon.hitscan() => {
                    assert!(with == weapon && dir.angle_between((player.pos - from).normalize()) < 0.15, "{weapon:?}");
                }
                (Weapon::Rocket, Some(Attack::Shell { kind: ShellKind::Rocket, from, vel, .. })) => {
                    assert!(vel.angle_between(player.pos - from) < 0.15 && (vel.length() - ROCKET.2).abs() < 0.1);
                }
                (Weapon::Grenade, Some(Attack::Shell { kind: ShellKind::Grenade, from, vel, .. })) => {
                    // It comes down near them.
                    let at = |t: f32| from + vel * t - Vec3::Y * (0.5 * explosives::GRENADE.1 * t * t);
                    let miss = (0..300).map(|k| at(k as f32 * 0.01).distance(player.pos)).fold(f32::INFINITY, f32::min);
                    assert!(miss < 1.8, "the grenade missed by {miss} m");
                }
                other => panic!("{weapon:?}: {other:?}"),
            }
        }
        // The gravity gun's not for them.
        let mut rng = Rng::new(8);
        assert_eq!(Brain::new(Species::Walker, player.pos, 1.0, &mut rng).with_weapon(Weapon::Gravity).weapon, Weapon::Empty);
        assert_eq!(Brain::new(Species::Brute, player.pos, 1.0, &mut rng).with_weapon(Weapon::Rocket).weapon, Weapon::Empty);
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
    fn stalkers_are_built_differently_within_their_bounds() {
        let mut rng = Rng::new(5);
        let builds: Vec<Build> = (0..200).map(|_| Brain::new(Species::Stalker, Vec3::ZERO, 1.0, &mut rng).build).collect();
        let mut counts = std::collections::BTreeSet::new();
        let mut joints = std::collections::BTreeSet::new();
        let (mut short, mut long) = (f32::MAX, 0.0f32);
        for b in &builds {
            assert!((LEGS.0..=LEGS.1).contains(&b.legs.len()), "{} legs", b.legs.len());
            counts.insert(b.legs.len());
            for leg in &b.legs {
                assert!((LEG_PIECES.0..=LEG_PIECES.1).contains(&leg.pieces.len()), "{} pieces", leg.pieces.len());
                assert!(leg.pieces.iter().all(|p| (LEG_DRAWN.0 - 1e-3..=LEG_DRAWN.1 + 1e-3).contains(p)), "pieces {:?}", leg.pieces);
                // Long enough to stand on: its foot's place at rest within its reach.
                let reach = Vec2::new(leg.stance(), HALF + RADIUS).length();
                assert!(leg.long() > reach + 0.05, "a leg {} long to reach {reach}", leg.long());
                joints.insert(leg.pieces.len());
                (short, long) = (short.min(leg.long()), long.max(leg.long()));
            }
            // Legs all the way round, none on top of another.
            let mut angles: Vec<f32> = b.legs.iter().map(|l| l.angle.rem_euclid(std::f32::consts::TAU)).collect();
            angles.sort_by(f32::total_cmp);
            assert!(angles.windows(2).all(|w| w[1] - w[0] > 0.2), "legs at {angles:?}");
        }
        assert_eq!(counts.len(), LEGS.1 - LEGS.0 + 1, "leg counts seen: {counts:?}");
        assert_eq!(joints.len(), LEG_PIECES.1 - LEG_PIECES.0 + 1, "pieces seen: {joints:?}");
        assert!(long - short > 0.4, "legs from {short} to {long}");
        // No one else is built at all, nor draws from the dice for it.
        let (mut a, mut b) = (Rng::new(4), Rng::new(4));
        assert!(Brain::new(Species::Walker, Vec3::ZERO, 1.0, &mut a).build.legs.is_empty());
        Brain::new(Species::Walker, Vec3::ZERO, 1.0, &mut b);
        assert_eq!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn stalkers_climb_walls_and_take_hold_of_one_they_are_put_by() {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-50.0, 0.0, -50.0), at(50.0, 0.0, -50.0), at(50.0, 0.0, 50.0), at(-50.0, 0.0, 50.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        // A wall 3 m high across the way, and a block 2.5 m high beyond.
        tris.extend(block(at(-20.0, 0.0, 4.0), at(20.0, 3.0, 4.4)));
        tris.extend(block(at(-3.0, 0.0, 12.0), at(3.0, 2.5, 18.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        let mut rng = Rng::new(3);
        let mut c = Brain::new(Species::Stalker, at(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        for (goal, top) in [(at(0.0, 0.0, 9.0), 3.0), (at(0.0, 2.5, 15.0), 2.5)] {
            let mut highest = 0.0f32;
            let mut t = 0.0;
            while c.head_point().distance(goal) > SEGMENT + 0.6 {
                c.crawl(&mut world, Some(goal), 3.2, DT);
                let foot = c.head_point();
                highest = highest.max(foot.y);
                t += DT;
                assert!(t < 20.0, "stuck at {foot} (up {}) on the way to {goal}", c.up);
                assert!(!c.falling, "let go at {foot}");
                assert!(world.ray(foot, foot - c.up * (SEGMENT + 0.1)).is_some(), "floating at {foot} (up {})", c.up);
                // Its body out from what it's on, and its eye further.
                assert!((c.body.pos - foot).dot(c.up) > 0.5 && (c.eye() - c.body.pos).dot(c.up) > 0.3);
            }
            assert!(highest > top, "only got {highest} up on the way to {goal}");
        }
        assert!(c.up.y > 0.99 && c.stood().y > 0.99);
        // Put in the air by the wall, it takes hold of it; out in the open,
        // it falls to the floor and stands there.
        for (pos, up) in [(at(0.0, 2.0, 4.0 - 1.0), Vec3::NEG_Z), (at(8.0, 2.5, -8.0), Vec3::Y)] {
            let mut c = Brain::new(Species::Stalker, pos, 1.0, &mut rng);
            for _ in 0..120 {
                c.crawl(&mut world, None, 3.2, DT);
            }
            let foot = c.head_point();
            assert!(!c.falling && c.up.dot(up) > 0.99, "from {pos}: up {} at {foot}", c.up);
            assert!(world.ray(foot, foot - c.up * (SEGMENT + 0.1)).is_some(), "from {pos}: floating at {foot}");
        }
    }

    #[test]
    fn a_stalker_after_someone_goes_over_the_wall_between_them() {
        // The player 9 m off beyond a wall 3 m high and 40 m wide: it goes
        // up and over it of its own accord (leaping off its far side at
        // them), and is standing by them, striking, in a few seconds.
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-50.0, 0.0, -50.0), at(50.0, 0.0, -50.0), at(50.0, 0.0, 50.0), at(-50.0, 0.0, 50.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        tris.extend(block(at(-20.0, 0.0, 4.0), at(20.0, 3.0, 4.4)));
        let mut world = CollisionWorld::new(tris, 2.0);
        let (current, _) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let mut player = Player::default();
        player.pos = at(0.0, HALF + RADIUS, 9.0);
        let mut rng = Rng::new(8);
        let mut b = Brain::new(Species::Stalker, at(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        b.alert(Who::Player);
        let (mut highest, mut sideways, mut struck) = (0.0f32, 0.0f32, false);
        for _ in 0..(12.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            struck |= matches!(b.think(&mut senses, &cfg, &mut rng, DT).attack, Some(Attack::Melee { who: Who::Player, .. }));
            highest = highest.max(b.head_point().y);
            sideways = sideways.max(b.up.z.abs());
        }
        assert!(highest > 2.9 && sideways > 0.9, "got {highest} up, leaning {sideways}");
        assert!(struck && !b.falling && b.body.pos.distance(player.pos) < 2.5 && b.up.y > 0.9, "at {} (up {}), struck {struck}", b.body.pos, b.up);
    }

    #[test]
    fn a_stalkers_legs_strike_whoever_is_in_reach_while_its_hands_go_on_shooting() {
        let (current, _) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let mut player = Player::default();
        player.pos = Vec3::new(0.0, HALF + RADIUS, 1.5);
        // How many shots and leg strikes in six seconds, and the harm the strikes did.
        let run = |mut b: Brain, player: &Player| {
            let mut world = floor();
            let mut rng = Rng::new(8);
            let (mut shots, mut jabs, mut harm) = (0, 0, 0.0);
            for _ in 0..(6.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, player, None);
                let out = b.think(&mut senses, &cfg, &mut rng, DT);
                shots += matches!(out.attack, Some(Attack::Shot { .. })) as usize;
                if let Some(Attack::Melee { who: Who::Player, damage, .. }) = out.jab {
                    (jabs, harm) = (jabs + 1, harm + damage);
                }
                // (Stood where it is: only what it does is looked at.)
                (b.body.pos, b.body.vel) = (Vec3::new(0.0, HALF + RADIUS, 0.0), Vec3::ZERO);
            }
            (shots, jabs, harm)
        };
        let stalker = |weapon: Weapon| {
            let mut b = Brain::new(Species::Stalker, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut Rng::new(8)).with_weapon(weapon);
            b.alert(Who::Player);
            b
        };
        let (shots, jabs, harm) = run(stalker(Weapon::Gun), &player);
        assert!(jabs >= 3 && jabs <= (6.0 / (JAB.1 + JAB.2)) as usize + 1, "{jabs} strikes");
        assert!((harm - jabs as f32 * JAB.3).abs() < 1e-3);
        // As many shots as one whose legs keep still gets off.
        let mut still = stalker(Weapon::Gun);
        still.jab_rest = 100.0;
        let (alone, none, _) = run(still, &player);
        assert!(shots >= 3 && shots == alone && none == 0, "{shots} shots striking, {alone} not ({none} strikes)");
        // Out of its legs' reach, or not after anyone: none. With longer legs, it reaches.
        let mut far = Player::default();
        far.pos = Vec3::new(0.0, HALF + RADIUS, 3.2);
        assert_eq!(run(stalker(Weapon::Gun), &far).1, 0);
        assert!(run(stalker(Weapon::Gun).with_build(Plan::Upright, 2.0), &far).1 >= 3);
        let calm = Brain::new(Species::Stalker, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut Rng::new(8)).with_side(Side::Ally);
        assert_eq!(run(calm, &player), (0, 0, 0.0));
        // Unarmed, its blows fall as well as its legs'.
        let mut b = stalker(Weapon::Empty);
        let mut world = floor();
        let (mut blows, mut jabs) = (0, 0);
        for _ in 0..(6.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            let out = b.think(&mut senses, &cfg, &mut Rng::new(1), DT);
            blows += matches!(out.attack, Some(Attack::Melee { .. })) as usize;
            jabs += out.jab.is_some() as usize;
        }
        assert!(blows >= 2 && jabs >= 2, "{blows} blows, {jabs} strikes");
    }

    #[test]
    fn stalkers_are_built_as_spiders_and_with_longer_or_shorter_legs_when_asked() {
        let mut rng = Rng::new(6);
        let mut lowered = 0;
        for seed in 0..60 {
            // (The same one each time it's made.)
            let made = || Brain::new(Species::Stalker, Vec3::new(0.0, HALF + RADIUS, 0.0), 1.0, &mut Rng::new(seed));
            let b = made();
            let long = |b: &Brain| b.build.legs.iter().map(Leg::long).sum::<f32>();
            assert!(b.build.plan == Plan::Upright && b.build.drop() == 0.0);
            for span in [LEG_SPAN.0, 1.0, 1.5, LEG_SPAN.1] {
                let c = made().with_build(Plan::Arachnid, span);
                assert_eq!(c.build.plan, Plan::Arachnid);
                assert!((long(&c) / long(&b) - span).abs() < 0.08, "legs {} times as long for {span}", long(&c) / long(&b));
                assert!(c.build.legs.iter().flat_map(|l| &l.pieces).all(|p| (LEG_PIECE.0 - 1e-3..=LEG_PIECE.1 + 1e-3).contains(p)));
                // Low between its legs, which reach the ground from there.
                let drop = c.build.drop();
                assert!((0.25..=0.45).contains(&drop), "{drop} lower at {span}");
                for leg in &c.build.legs {
                    let reach = Vec2::new(leg.stance() - HIP.0, HIP.1 - drop).length();
                    assert!(leg.long() > reach + 0.02, "a leg {} long to reach {reach} at {span}", leg.long());
                }
                // Its head, eye and what shots meet lower than one upright's, out in front.
                let (head, _) = c.head_sphere().unwrap();
                let (upright, _) = b.head_sphere().unwrap();
                let ahead = c.turned() * Vec3::NEG_Z;
                assert!(head.y < upright.y - 0.5 && (head - c.body.pos).dot(ahead) > 0.3 && c.eye().y < b.eye().y - 0.5, "head at {head}");
                let mut boxes = Vec::new();
                c.hitboxes(Who::Player, &mut boxes);
                assert!(boxes[0].b.y + boxes[0].r < 1.2 && boxes[0].a.y - boxes[0].r > 0.0, "{:?}", boxes[0]);
                assert!(c.headshot(0, head + ahead * 5.0, -ahead) && !c.headshot(0, upright + ahead * 5.0, -ahead));
            }
            // Short legs let an upright one down too; the rest stay as they were.
            let short = made().with_build(Plan::Upright, LEG_SPAN.0);
            let drop = short.build.drop();
            assert!((short.middle().y - (b.middle().y - drop)).abs() < 1e-4);
            for leg in &short.build.legs {
                // (No leg stretched quite straight to stand.)
                let reach = Vec2::new(leg.stance() - HIP.0, HIP.1 - drop).length();
                assert!(0.9 * leg.long() > reach - 1e-3 || drop == 0.45, "a leg {} long to reach {reach}, {drop} lower", leg.long());
            }
            lowered += (drop > 0.01) as usize;
        }
        assert!(lowered > 5, "{lowered} let down by short legs");
        let walker = Brain::new(Species::Walker, Vec3::ZERO, 1.0, &mut rng).with_build(Plan::Arachnid, 2.0);
        assert!(walker.build == Build::default());
    }

    #[test]
    fn an_armed_stalker_shoots_from_the_wall_its_on() {
        // On a wall 4 m up, the player out on the floor in plain view: it
        // stays up there and shoots, from a hand that's out from the wall
        // on the side its body is.
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-50.0, 0.0, -50.0), at(50.0, 0.0, -50.0), at(50.0, 0.0, 50.0), at(-50.0, 0.0, 50.0));
        let mut tris = vec![[a, c, b], [a, d, c]];
        tris.extend(block(at(20.0, 0.0, -10.0), at(20.4, 8.0, 10.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        let (current, _) = maze_world(false, 2);
        let cfg = EnemySettings::default();
        let mut player = Player::default();
        player.pos = at(8.0, HALF + RADIUS, 1.0);
        let mut rng = Rng::new(8);
        let mut b = Brain::new(Species::Stalker, at(20.0 - (HALF + RADIUS), 4.0, 0.0), 1.0, &mut rng).with_weapon(Weapon::Gun);
        (b.up, b.ahead) = (Vec3::NEG_X, Vec3::Y);
        b.alert(Who::Player);
        let mut shot = None;
        for _ in 0..(4.0 / DT) as usize {
            let mut senses = Senses::new(&mut world, &current, &player, None);
            let attack = b.think(&mut senses, &cfg, &mut rng, DT).attack;
            assert!(!b.falling && b.up.x < -0.9, "off the wall at {}", b.body.pos);
            if let Some(attack) = attack {
                shot = Some(attack);
                break;
            }
        }
        let shot = shot.expect("it shoots");
        assert!(matches!(shot, Attack::Shot { .. }), "{shot:?}");
        let muzzle = b.muzzle(player.pos);
        assert!(muzzle.x < 20.0 - 0.3 && muzzle.distance(b.body.pos) < 1.2, "muzzle at {muzzle}, body at {}", b.body.pos);
        // Turned on its legs to face what it shoots at.
        let facing = b.turned() * Vec3::NEG_Z;
        let to = (player.pos - b.body.pos).normalize();
        assert!(facing.dot((to - b.up * to.dot(b.up)).normalize()) > 0.8, "facing {facing}");
    }

    #[test]
    fn centipedes_jump_off_ceilings_and_walls_onto_what_they_are_after() {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-50.0, 0.0, -50.0), at(50.0, 0.0, -50.0), at(50.0, 0.0, 50.0), at(-50.0, 0.0, 50.0));
        // A ceiling 4 m up over one part, a wall 6 m high by another.
        let mut tris = vec![[a, c, b], [a, d, c]];
        tris.extend(block(at(-10.0, 4.0, -10.0), at(10.0, 4.2, 10.0)));
        tris.extend(block(at(20.0, 0.0, -10.0), at(20.4, 6.0, 10.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        let mut rng = Rng::new(3);
        let player = |pos: Vec3| Target {
            who: Who::Player,
            side: Side::Ally,
            pos,
            head: pos,
            vel: Vec3::ZERO,
            cell: None,
            species: None,
            afraid: false,
            ready: false,
        };
        // On the ceiling, the player right underneath; on the wall, the
        // player a few metres off its foot.
        for (head, up, quarry) in
            [(at(0.0, 4.0 - SEGMENT, 0.0), Vec3::NEG_Y, at(0.8, HALF + RADIUS, 0.5)), (at(20.0 - SEGMENT, 4.5, 0.0), Vec3::NEG_X, at(15.0, HALF + RADIUS, 1.0))]
        {
            let mut c = Brain::new(Species::Centipede, at(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
            c.up = up;
            c.body.pos = head + up * (HALF + RADIUS - SEGMENT);
            assert!(c.dismount(&mut world, &player(at(30.0, HALF + RADIUS, 30.0))).is_none(), "jumped at nothing below");
            let vel = c.dismount(&mut world, &player(quarry)).expect("jumps");
            (c.falling, c.body.vel, c.hop) = (true, vel, DISMOUNT_REST);
            let mut t = 0.0;
            while c.falling {
                c.crawl(&mut world, None, 3.5, DT);
                t += DT;
                assert!(t < 3.0, "still falling at {}", c.head_point());
            }
            let landed = c.head_point();
            let off = Vec2::new(landed.x - quarry.x, landed.z - quarry.z).length();
            assert!(c.up.y > 0.9 && landed.y < 0.5 && off < 1.5, "from {head}: landed at {landed} (up {}), {off} m off", c.up);
            // Not straight away again.
            assert!(c.dismount(&mut world, &player(quarry)).is_none());
        }
    }

    #[test]
    fn centipedes_hold_on_round_thin_edges_and_keep_out_of_walls() {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (a, b, c, d) = (at(-50.0, 0.0, -50.0), at(50.0, 0.0, -50.0), at(50.0, 0.0, 50.0), at(-50.0, 0.0, 50.0));
        // A wall a hand's width thick, to go over; a slab two fingers thick
        // up in the air, to go round the edge of and along under.
        let mut tris = vec![[a, c, b], [a, d, c]];
        tris.extend(block(at(-20.0, 0.0, 4.0), at(20.0, 3.0, 4.1)));
        tris.extend(block(at(17.0, 1.95, -3.0), at(23.0, 2.0, 3.0)));
        let mut world = CollisionWorld::new(tris, 2.0);
        let crawl = |c: &mut Brain, world: &mut CollisionWorld, goal: Vec3| {
            let mut t = 0.0;
            while c.head_point().distance(goal) > SEGMENT + 0.4 {
                c.crawl(world, Some(goal), 3.5, DT);
                c.lay_segments();
                let head = c.head_point();
                t += DT;
                assert!(t < 20.0, "stuck at {head} (up {}) on the way to {goal}", c.up);
                assert!(!c.falling, "let go at {head} (up {}) on the way to {goal}", c.up);
                assert!(world.ray(head, head - c.up * (SEGMENT + 0.1)).is_some(), "floating at {head} (up {})", c.up);
            }
        };
        let mut rng = Rng::new(3);
        let mut c = Brain::new(Species::Centipede, at(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        c.ahead = Vec3::Z;
        crawl(&mut c, &mut world, at(0.0, 0.0, 9.0));
        // On top of the slab, over its edge and back along under it.
        let mut c = Brain::new(Species::Centipede, at(20.0, 2.0 + HALF + RADIUS, -2.0), 1.0, &mut rng);
        c.ahead = Vec3::Z;
        crawl(&mut c, &mut world, at(20.0, 1.45, 1.5));
        assert!(c.up.y < -0.99, "not under the slab: up {}", c.up);
        // Shoved towards the wall it's on, it stays out of it.
        let mut c = Brain::new(Species::Centipede, at(0.0, HALF + RADIUS, 0.0), 1.0, &mut rng);
        c.ahead = Vec3::Z;
        while c.up.z > -0.9 {
            c.crawl(&mut world, Some(at(0.0, 2.0, 9.0)), 3.5, DT);
        }
        for _ in 0..30 {
            c.shove(&mut world, Vec3::Z * 0.3);
        }
        assert!(c.head_point().z < 4.0 - SEGMENT + 0.05, "shoved into the wall to {}", c.head_point());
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

    /// An app with the creatures' thinking, their models' rigging and
    /// posing, the physics' step and the ragdolls' upkeep, a frame of
    /// 1/60 s at a time, on a floor 400 m across, the player at `player`.
    fn ragdoll_app(player: Vec3) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(DT)));
        let (current, _) = maze_world(false, 2);
        let mut physics = crate::props::Props::default();
        let tris = floor().triangles().to_vec();
        physics.physics.set_world(&tris);
        let mut me = Player::default();
        me.pos = player;
        let assets = CreatureAssets {
            quad: vec![Handle::default(); Species::COUNT],
            looks: vec![vec![vec![Handle::default(); 8]; Species::COUNT]; COLORS.len()],
            segment: vec![std::array::from_fn(|_| Handle::default()); COLORS.len()],
            buzz: [Handle::default(), Handle::default()],
            pieces: Vec::new(),
            drawn: Vec::new(),
            segment_drawn: Vec::new(),
        };
        app.insert_resource(GameState { menu_open: false, ..default() })
            .insert_resource(EnemySettings::default())
            .insert_resource(current)
            .insert_resource(CellTracker::default())
            .insert_resource(floor())
            .insert_resource(me)
            .insert_resource(CreatureRng(Rng::new(3)))
            .insert_resource(assets)
            .insert_resource(Attacks::default())
            .insert_resource(Sfx::default())
            .insert_resource(PlayerSettings::default())
            .insert_resource(crate::possess::Possession::default())
            .insert_resource(Gibs::default())
            .insert_resource(physics)
            .insert_resource(crate::ragdoll::Ragdolls::default())
            .insert_resource(Effects::default())
            .add_systems(Startup, models::load)
            .add_systems(
                Update,
                (
                    think,
                    |mut props: ResMut<Props>| props.physics.step(DT),
                    crate::ragdoll::follow,
                    split_centipedes,
                    models::rig_new_creatures,
                    // (The parts' bounds, as the renderer would find them.)
                    bevy::camera::visibility::calculate_bounds,
                    models::animate_creatures,
                )
                    .chain(),
            );
        app.update();
        app
    }

    #[test]
    fn creatures_swing_swords_and_hammers_as_the_player_does() {
        use crate::sword::{Kind, Stage};
        let ground = HALF + RADIUS;
        for weapon in [Weapon::Sword, Weapon::Hammer] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins).insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(DT)));
            let (current, _) = maze_world(false, 2);
            let mut me = Player::default();
            me.pos = Vec3::new(0.0, ground, 0.0);
            let assets = CreatureAssets {
                quad: vec![Handle::default(); Species::COUNT],
                looks: vec![vec![vec![Handle::default(); 8]; Species::COUNT]; COLORS.len()],
                segment: vec![std::array::from_fn(|_| Handle::default()); COLORS.len()],
                buzz: [Handle::default(), Handle::default()],
                pieces: Vec::new(),
                drawn: Vec::new(),
                segment_drawn: Vec::new(),
            };
            app.insert_resource(GameState { menu_open: false, ..default() })
                .insert_resource(EnemySettings::default())
                .insert_resource(current)
                .insert_resource(CellTracker::default())
                .insert_resource(floor())
                .insert_resource(me)
                .insert_resource(CreatureRng(Rng::new(3)))
                .insert_resource(assets)
                .insert_resource(Attacks::default())
                .insert_resource(Sfx::default())
                .insert_resource(PlayerSettings::default())
                .insert_resource(crate::possess::Possession::default())
                .insert_resource(Props::default())
                .insert_resource(crate::combat::Combat::default())
                .insert_resource(Effects::default())
                .insert_resource(Blasts::default())
                .insert_resource(Gibs::default())
                .add_systems(Update, (think, slash, attack).chain());
            // An enemy walker with it, the player in front of it and an ally
            // (who just stands there) beside the player, both in its reach.
            let mut rng = Rng::new(9);
            let mut put = |app: &mut App, brain: Brain| {
                app.world_mut().resource_scope(|world, assets: Mut<CreatureAssets>| {
                    let mut commands = world.commands();
                    spawn(&mut commands, &assets, brain, &mut rng)
                })
            };
            let mut enemy = Brain::new(Species::Walker, Vec3::new(0.0, ground, 1.7), 1.0, &mut Rng::new(1)).with_weapon(weapon);
            enemy.alert(Who::Player);
            let enemy = put(&mut app, enemy);
            let friend = put(&mut app, Brain::new(Species::Walker, Vec3::new(0.9, ground, 0.3), 1.0, &mut Rng::new(2)).with_side(Side::Ally));
            let (mut raised, mut cut, mut kinds) = (0, 0, Vec::new());
            let (mut hurt, mut friend_hurt) = (None, None);
            let health = |app: &App, e: Entity| app.world().get::<Creature>(e).map_or(0.0, |c| c.brain.health);
            let (whole, friend_whole) = (app.world().resource::<crate::combat::Combat>().health, health(&app, friend));
            for frame in 0..(4.0 / DT) as usize {
                // (Neither moves: the blows are all that's looked at.)
                let w = app.world_mut();
                w.resource_mut::<Player>().pos = Vec3::new(0.0, ground, 0.0);
                w.resource_mut::<Player>().vel = Vec3::ZERO;
                if let Some(mut c) = w.get_mut::<Creature>(friend) {
                    (c.brain.body.pos, c.brain.body.vel) = (Vec3::new(0.9, ground, 0.3), Vec3::ZERO);
                }
                app.update();
                let c = app.world().get::<Creature>(enemy).expect("the walker");
                let arm = &c.brain.arm;
                match arm.stage {
                    Stage::Raise => raised += 1,
                    Stage::Cut => cut += 1,
                    Stage::Rest => {}
                }
                if arm.stage != Stage::Rest && !kinds.contains(&arm.swing.kind) {
                    kinds.push(arm.swing.kind);
                }
                if hurt.is_none() && app.world().resource::<crate::combat::Combat>().health < whole {
                    hurt = Some(frame);
                }
                if friend_hurt.is_none() && health(&app, friend) < friend_whole {
                    friend_hurt = Some(frame);
                }
                if hurt.is_some() && friend_hurt.is_some() {
                    break;
                }
            }
            // Raised as long as its blow takes to wind up, then cutting, in
            // the open from one side to the other; and the one swing went
            // through both of them.
            let wind = if weapon == Weapon::Sword { SWORD.2 } else { HAMMER.2 };
            assert!(raised as f32 * DT > 0.8 * wind && cut >= 2, "{weapon:?}: raised {raised} frames, cutting {cut}");
            assert_eq!(kinds, [Kind::Across], "{weapon:?}");
            let (Some(a), Some(b)) = (hurt, friend_hurt) else { panic!("{weapon:?}: the player hurt at {hurt:?}, the ally at {friend_hurt:?}") };
            assert!((a as f32 - b as f32).abs() * DT < 0.2, "{weapon:?}: hurt {} s apart", (a as f32 - b as f32).abs() * DT);
            // One blow's worth each, and no more.
            let lost = whole - app.world().resource::<crate::combat::Combat>().health;
            let blow = if weapon == Weapon::Sword { SWORD.0 } else { HAMMER.0 };
            assert!((lost - blow).abs() < 0.5, "{weapon:?}: the player lost {lost}");
        }
    }

    #[test]
    fn new_worlds_have_enemies_and_wildlife_as_switched() {
        use bevy::ecs::system::RunSystemOnce;
        // By default the wildlife and no enemies; switched, either or both.
        for (enemies, neutrals) in [(false, true), (true, true), (true, false), (false, false)] {
            let mut app = ragdoll_app(Vec3::new(30.0, HALF + RADIUS, 0.0));
            let w = app.world_mut();
            {
                let mut s = w.resource_mut::<EnemySettings>();
                if (enemies, neutrals) != (false, true) {
                    (s.generate_enemies, s.generate_neutrals) = (enemies, neutrals);
                }
            }
            w.run_system_once(populate).unwrap();
            let mut q = w.query::<&Creature>();
            let (fighting, wild) = q.iter(w).fold((0, 0), |(f, n), c| if c.brain.species.fights() { (f + 1, n) } else { (f, n + 1) });
            assert_eq!((fighting > 0, wild > 0), (enemies, neutrals), "{fighting} enemies, {wild} wildlife");
        }
    }

    /// A creature of `species` put down in `app` at `at`.    /// A creature of `species` put down in `app` at `at`.
    fn put(app: &mut App, species: Species, at: Vec3) -> Entity {
        let mut rng = Rng::new(9);
        let brain = Brain::new(species, at, 1.0, &mut rng);
        let world = app.world_mut();
        world.resource_scope(|world, assets: Mut<CreatureAssets>| {
            let mut commands = world.commands();
            spawn(&mut commands, &assets, brain, &mut rng)
        })
    }

    fn brain(app: &App, e: Entity) -> &Brain {
        &app.world().get::<Creature>(e).expect("the creature").brain
    }

    #[test]
    fn hard_landings_hurt_creatures_if_the_settings_say_so() {
        // A walker dropped from 25 m, another from 2 m: with fall damage on,
        // the first's hurt as the player would be, the second not at all;
        // off (as it's always been), neither.
        for on in [false, true] {
            let mut app = ragdoll_app(Vec3::new(60.0, HALF + RADIUS, 0.0));
            app.world_mut().resource_mut::<EnemySettings>().fall_damage = on;
            let high = put(&mut app, Species::Walker, Vec3::new(0.0, 25.0, 0.0));
            let low = put(&mut app, Species::Walker, Vec3::new(5.0, 2.0 + HALF + RADIUS, 0.0));
            for _ in 0..150 {
                app.update();
            }
            let hurt = |e: Entity| brain(&app, e).full - brain(&app, e).health;
            assert!(brain(&app, high).body.grounded, "still falling");
            let settings = PlayerSettings::default();
            let want = if on { (25.0 - (HALF + RADIUS) - settings.safe_fall) * settings.fall_damage } else { 0.0 };
            assert!((hurt(high) - want).abs() < 4.0 && hurt(low) == 0.0, "fall damage {on}: hurt {} (not {want}) and {}", hurt(high), hurt(low));
        }
    }

    #[test]
    fn a_lobbed_bomber_goes_off_under_a_ceiling_not_through_it() {
        // Thrown up at a slab 3 m over the floor (indoors, at the player
        // down a corridor): it meets the slab and goes off under it, not on
        // the floor above (or, if the player's not near enough there to be
        // caught in it, where it drops to). With the player too far off to
        // be caught in it, it comes down under the slab, whole, and stands.
        let (current, _) = maze_world(false, 2);
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let slab = |y: f32| [[at(-20.0, y, -20.0), at(20.0, y, 20.0), at(20.0, y, -20.0)], [at(-20.0, y, -20.0), at(-20.0, y, 20.0), at(20.0, y, 20.0)]];
        let mut world = CollisionWorld::new([slab(0.0), slab(3.0)].concat(), 2.0);
        let (cfg, mut rng) = (EnemySettings::default(), Rng::new(3));
        for near in [true, false] {
            let mut player = Player::default();
            player.pos = if near { Vec3::new(4.0, HALF + RADIUS, 0.0) } else { Vec3::new(15.0, HALF + RADIUS, 15.0) };
            for up in [6.0, 11.0, 16.0] {
                let mut b = Brain::new(Species::Bomber, Vec3::new(0.0, 1.6, 0.0), 1.0, &mut rng);
                (b.lobbed, b.body.vel) = (true, Vec3::new(3.0, up, 0.0));
                let mut top = b.body.pos.y;
                for _ in 0..180 {
                    let mut senses = Senses::new(&mut world, &current, &player, None);
                    b.think(&mut senses, &cfg, &mut rng, DT);
                    top = top.max(b.body.pos.y);
                    if !b.alive() {
                        break;
                    }
                }
                let p = b.body.pos;
                assert!(top < 3.0 && p.y < 3.0, "near {near}, thrown up at {up} m/s: at {p} (highest {top})");
                match near {
                    true => assert!(!b.alive(), "thrown up at {up} m/s: never went off"),
                    false => assert!(b.alive() && !b.lobbed && b.body.grounded && p.y < HALF + RADIUS + 0.1, "thrown up at {up} m/s: at {p}"),
                }
            }
        }
    }

    #[test]
    fn a_thrown_bomber_goes_off_only_with_someone_its_against_near() {
        // Lobbed onto open floor: with an enemy of its by where it lands (an
        // ally of its own, or wildlife, no matter), it goes off; with none,
        // it lands on its feet, ready to be thrown again, and carries on.
        let (current, _) = maze_world(false, 2);
        let mut world = floor();
        let (cfg, mut rng) = (EnemySettings::default(), Rng::new(5));
        let who = |k: u32| Who::Creature(Entity::from_raw_u32(k).unwrap());
        let other = |k: u32, side: Side, at: Vec3| Target {
            who: who(k),
            side,
            pos: at,
            head: at + Vec3::Y * 0.6,
            vel: Vec3::ZERO,
            cell: None,
            species: Some(Species::Walker),
            afraid: false,
            ready: false,
        };
        let mut player = Player::default();
        player.pos = Vec3::new(0.0, HALF + RADIUS, 40.0);
        // Thrown along x from 1.6 m up, with one other (of a side) a little
        // past where it lands (none: where it landed with none about).
        let mut landing = None;
        let cases = [(None, false), (Some(Side::Enemy), false), (Some(Side::Neutral), false), (Some(Side::Ally), true), (Some(Side::None), true)];
        for (side, goes) in cases {
            let mut b = Brain::new(Species::Bomber, Vec3::new(0.0, 1.6, 0.0), 1.0, &mut rng);
            (b.lobbed, b.body.vel) = (true, Vec3::new(4.0, 3.0, 0.0));
            let mut landed = None;
            let by = landing.unwrap_or(Vec3::ZERO) + Vec3::new(2.5, 0.0, 1.0);
            for _ in 0..120 {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                senses.targets.extend(side.map(|s| other(2, s, by)));
                senses.me = Some(who(1));
                let was = b.lobbed;
                b.think(&mut senses, &cfg, &mut rng, DT);
                if was && (!b.lobbed || !b.alive()) {
                    landed = Some(b.body.pos);
                }
                if !b.alive() {
                    break;
                }
            }
            let at = landed.expect("never came down");
            let first = *landing.get_or_insert(at);
            assert!(at.x > 1.0 && at.distance(first) < 0.05, "{side:?}: came down at {at}, not {first}");
            match goes {
                true => assert!(!b.alive(), "{side:?}: never went off"),
                false => assert!(b.alive() && b.body.grounded && b.ready(), "{side:?}: at {}", b.body.pos),
            }
        }
    }

    #[test]
    fn a_walker_throws_a_bomber_of_its_side_at_what_it_cant_reach() {
        // A walker with empty hands, a bomber of its side by it, and an enemy
        // 12 m off (none of them walking): it lifts the bomber over its head
        // and lobs it, and the bomber goes off by the enemy.
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(0.0, ground, 60.0));
        for species in [Species::Walker, Species::Bomber] {
            app.world_mut().resource_mut::<EnemySettings>().speed[species as usize] = 0.0;
        }
        let walker = put(&mut app, Species::Walker, Vec3::new(0.0, ground, 0.0));
        let bomber = put(&mut app, Species::Bomber, Vec3::new(0.9, ground, 0.0));
        let enemy = put(&mut app, Species::Walker, Vec3::new(12.0, ground, 0.0));
        app.update();
        for e in [walker, bomber] {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            c.brain.side = Side::Ally;
            // (After the enemy, as it would be once it saw it.)
            if e == walker {
                c.brain.hunt(Who::Creature(enemy));
            }
        }
        let (mut t, mut lifted, mut went) = (0.0, false, None);
        while t < 25.0 && went.is_none() {
            app.update();
            t += DT;
            let b = brain(&app, bomber);
            lifted |= b.carried == Some(Who::Creature(walker)) && b.body.pos.y > ground + 0.8;
            if !b.alive() {
                went = Some(b.body.pos);
            }
        }
        let at = went.expect("the bomber never went off");
        let foe = brain(&app, enemy).body.pos;
        assert!(lifted, "never lifted over its head");
        assert!(Vec2::new(at.x - foe.x, at.z - foe.z).length() < 3.0, "went off at {at}, the enemy at {foe}");
    }

    #[test]
    fn a_walker_driven_or_knocked_limp_mid_lift_drops_the_bomber() {
        // A walker lifting a bomber over its head: driven by the player, or
        // knocked limp, it drops it and is done with it (not pinned over its
        // head, nor mimed on getting up).
        for how in ["driven", "limp"] {
            let ground = HALF + RADIUS;
            let mut app = ragdoll_app(Vec3::new(0.0, ground, 60.0));
            for species in [Species::Walker, Species::Bomber] {
                app.world_mut().resource_mut::<EnemySettings>().speed[species as usize] = 0.0;
            }
            app.world_mut().resource_mut::<PlayerSettings>().ragdolls = true;
            let walker = put(&mut app, Species::Walker, Vec3::new(0.0, ground, 0.0));
            let bomber = put(&mut app, Species::Bomber, Vec3::new(0.9, ground, 0.0));
            let enemy = put(&mut app, Species::Walker, Vec3::new(12.0, ground, 0.0));
            app.update();
            for e in [walker, bomber] {
                let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
                c.brain.side = Side::Ally;
                if e == walker {
                    c.brain.hunt(Who::Creature(enemy));
                }
            }
            let mut t = 0.0;
            while t < 25.0 && brain(&app, bomber).carried.is_none() {
                app.update();
                t += DT;
            }
            assert_eq!(brain(&app, bomber).carried, Some(Who::Creature(walker)), "{how}: never lifted");
            match how {
                "driven" => app.world_mut().resource_mut::<crate::possess::Possession>().creature = Some(walker),
                _ => app.world_mut().get_mut::<Creature>(walker).unwrap().brain.knocked = true,
            }
            for _ in 0..3 {
                app.update();
            }
            let w = brain(&app, walker);
            assert!(brain(&app, bomber).carried.is_none() && w.holding_bomb().is_none(), "{how}: still holding it");
            assert_eq!(w.bombing_pose(), (0.0, 0.0), "{how}");
            if how == "limp" {
                assert!(w.limp, "never went limp");
                let mut t = 0.0;
                while t < crate::ragdoll::LIMP + 2.0 && (brain(&app, walker).limp || brain(&app, walker).rising > 0.0) {
                    app.update();
                    t += DT;
                }
                let w = brain(&app, walker);
                assert!(!w.limp && w.bombing_pose() == (0.0, 0.0), "up again, miming the throw: {:?}", w.bombing_pose());
            }
        }
    }

    #[test]
    fn a_creature_killed_standing_still_crumples() {
        // Killed where it stood by a blow that pushes it nowhere: two
        // seconds later it's down, its highest part (a walker's head) near
        // the floor.
        for species in [Species::Walker, Species::Brute, Species::Hopper, Species::Sheep, Species::Ghost, Species::Stalker] {
            let ground = HALF + RADIUS;
            let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
            // (Standing quite still first.)
            app.world_mut().resource_mut::<EnemySettings>().speed[species as usize] = 0.0;
            let e = put(&mut app, species, Vec3::new(0.0, ground, 0.0));
            for _ in 0..60 {
                app.update();
            }
            {
                let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
                let full = c.brain.full;
                c.brain.body.vel = Vec3::ZERO;
                assert!(c.brain.wound(0, full, Who::Player));
                assert!(!c.brain.gibbed);
            }
            let mut first = None;
            for _ in 0..120 {
                app.update();
                let bodies = app.world().resource::<crate::ragdoll::Ragdolls>().bodies();
                let physics = &app.world().resource::<Props>().physics;
                let top = bodies.iter().flatten().filter_map(|b| physics.pose(*b)).map(|(p, _)| p.y).fold(f32::MIN, f32::max);
                first = first.or(Some(top));
            }
            let bodies = app.world().resource::<crate::ragdoll::Ragdolls>().bodies();
            assert_eq!(bodies.len(), 1, "{species:?}: no corpse");
            let physics = &app.world().resource::<Props>().physics;
            let top = bodies[0].iter().filter_map(|b| physics.pose(*b)).map(|(p, _)| p.y).fold(f32::MIN, f32::max);
            eprintln!("{species:?}: highest part from {first:?} to {top}");
            assert!(top < 0.5, "{species:?}: still standing, its highest part {top} m up");
        }
    }

    /// A walker put down in `app` at the middle (the player 30 m off),
    /// stood still a second.
    fn still_walker(app: &mut App) -> Entity {
        let ground = HALF + RADIUS;
        app.world_mut().resource_mut::<EnemySettings>().speed[Species::Walker as usize] = 0.0;
        let e = put(app, Species::Walker, Vec3::new(0.0, ground, 0.0));
        for _ in 0..60 {
            app.update();
        }
        e
    }

    /// Each body of the first ragdoll in `app`: where it is, how fast it's
    /// going and turning, how heavy it is.
    fn ragdoll_bodies(app: &App) -> Vec<(Vec3, Vec3, Vec3, f32)> {
        let r = app.world().resource::<crate::ragdoll::Ragdolls>();
        let physics = &app.world().resource::<Props>().physics;
        let (bodies, masses) = (r.bodies(), r.masses());
        bodies[0]
            .iter()
            .zip(&masses[0])
            .map(|(b, m)| {
                let body = &physics.world.bodies[*b];
                (body.translation(), body.linvel(), body.angvel(), *m)
            })
            .collect()
    }

    #[test]
    fn a_creature_flinches_from_a_hit_where_it_lands() {
        // Two walkers standing alike, one of them struck (not hard enough
        // to knock it down): where a point fixed to its part `k` (a
        // walker's head 2, right shin 11) is, as its model's posed.
        let ground = HALF + RADIUS;
        let twins = || {
            let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
            let e = still_walker(&mut app);
            (app, e)
        };
        let at = |app: &App, e: Entity, k: usize, p: Vec3| {
            let part = app.world().get::<models::Rig>(e).expect("a model").parts()[k];
            app.world().get::<GlobalTransform>(part).expect("posed").transform_point(p)
        };
        let (crown, foot) = ((2, Vec3::Y * 0.3), (11, Vec3::Y * -0.34));
        for (hit, k, high) in [(crown, 2, 0.55), (foot, 11, -0.68)] {
            let ((mut struck, e), (mut still, _)) = (twins(), twins());
            let b = brain(&struck, e);
            let turn = Quat::from_rotation_y(b.body.yaw);
            let (ahead, right) = (turn * Vec3::NEG_Z, turn * Vec3::X);
            // From in front, at the head (or the right shin).
            let side = if k == 11 { right * 0.1 } else { Vec3::ZERO };
            let point = b.body.pos + Vec3::Y * high + side;
            struck.world_mut().get_mut::<Creature>(e).unwrap().brain.struck(point, -ahead, 25.0, Vec3::ZERO);
            let apart = |struck: &App, still: &App, (k, p): (usize, Vec3)| at(struck, e, k, p) - at(still, e, k, p);
            for _ in 0..4 {
                struck.update();
                still.update();
            }
            // That part's thrown back, at once; the head hardly moves with
            // a shin, nor the feet with the head.
            let other = if k == 11 { crown } else { foot };
            let (back, moved) = (apart(&struck, &still, hit).dot(-ahead), apart(&struck, &still, other).length());
            assert!(back > 0.04 && moved < 0.03, "part {k}: back {back} m, the other end {moved} m");
            assert!(brain(&struck, e).alive() && !brain(&struck, e).limp);
            // A second on, it stands as the other does.
            for _ in 0..60 {
                struck.update();
                still.update();
            }
            assert!(apart(&struck, &still, hit).length() < 2e-3, "part {k}: {}", apart(&struck, &still, hit));
        }
    }

    #[test]
    fn a_creature_that_takes_no_step_presses_against_nothing() {
        // Knocked down as it shoved a crate along, or taken off one by the
        // gravity gun: no step's taken for it lying limp or held, and what
        // its last one pressed against was left as it was, the crate shoved
        // and weighed down every frame after (`props::simulate`), wherever
        // it had got to.
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
        let e = still_walker(&mut app);
        let press = |app: &mut App| {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            let at = c.brain.body.pos;
            let shove = crate::player::Touch { body: 3, point: at + Vec3::X * RADIUS, normal: Vec3::NEG_X, speed: 3.0, through: None };
            let stood = crate::player::Touch { body: 4, point: at - Vec3::Y * ground, normal: Vec3::Y, speed: 0.0, through: None };
            c.brain.body.touches = vec![shove, stood];
        };
        // (On its feet, each step's list is its own.)
        press(&mut app);
        app.update();
        assert!(brain(&app, e).body.touches.is_empty(), "afoot: {:?}", brain(&app, e).body.touches);
        // Held.
        press(&mut app);
        app.world_mut().get_mut::<Creature>(e).unwrap().brain.held = true;
        app.update();
        assert!(brain(&app, e).body.touches.is_empty(), "held: {:?}", brain(&app, e).body.touches);
        app.world_mut().get_mut::<Creature>(e).unwrap().brain.held = false;
        // Laid down by a blow.
        let head = brain(&app, e).body.pos + Vec3::Y * 0.6;
        {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            c.brain.struck(head, Vec3::X, 20.0, Vec3::X * 8.0);
            c.brain.knocked = true;
        }
        app.update();
        assert!(brain(&app, e).limp);
        press(&mut app);
        app.update();
        assert!(brain(&app, e).limp && brain(&app, e).body.touches.is_empty(), "limp: {:?}", brain(&app, e).body.touches);
    }

    #[test]
    fn a_blow_that_lays_a_creature_down_lands_where_it_hit() {
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
        let e = still_walker(&mut app);
        // Struck in the head from the side, thrown 8 m/s.
        let head = brain(&app, e).body.pos + Vec3::Y * 0.6;
        {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            c.brain.struck(head, Vec3::X, 20.0, Vec3::X * 8.0);
            c.brain.knocked = true;
        }
        app.update();
        assert!(brain(&app, e).limp);
        let bodies = ragdoll_bodies(&app);
        let total: f32 = bodies.iter().map(|b| b.3).sum();
        let momentum: Vec3 = bodies.iter().map(|b| b.1 * b.3).sum();
        // As much as the knock gave the whole of it (going as it was before:
        // standing), the head's part going fastest, set turning; the feet
        // not going yet.
        assert!((momentum / total - Vec3::X * 8.0).length() < 0.8, "{}", momentum / total);
        let nearest = bodies.iter().min_by(|a, b| a.0.distance(head).total_cmp(&b.0.distance(head))).unwrap();
        let lowest = bodies.iter().min_by(|a, b| a.0.y.total_cmp(&b.0.y)).unwrap();
        assert!(nearest.1.x > 8.0 && lowest.1.length() < 1.0, "head {} feet {}", nearest.1, lowest.1);
        // A blast below to one side: the parts nearer it thrown harder.
        let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
        let e = still_walker(&mut app);
        let at = brain(&app, e).body.pos + Vec3::new(-1.5, -0.9, 0.0);
        {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            let push = crate::explosives::thrown(at, c.brain.body.pos) * 12.0 * crate::explosives::felt(1.75, 5.0);
            c.brain.blasted(at, 5.0, 12.0, push);
            c.brain.knocked = true;
        }
        app.update();
        let bodies = ragdoll_bodies(&app);
        let near = bodies.iter().min_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at))).unwrap();
        let far = bodies.iter().max_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at))).unwrap();
        assert!(near.1.length() > far.1.length() + 1.0, "near {} far {}", near.1, far.1);
    }

    #[test]
    fn thrown_from_the_hold_the_throw_goes_into_its_middle() {
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
        let e = still_walker(&mut app);
        {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            c.brain.held = true;
            c.brain.body.vel = Vec3::Y * 0.5;
            c.brain.thrown(Vec3::NEG_Z * 12.0);
            c.brain.knocked = true;
        }
        app.update();
        let bodies = ragdoll_bodies(&app);
        let middle = brain(&app, e).body.pos;
        let held = bodies.iter().min_by(|a, b| a.0.distance(middle).total_cmp(&b.0.distance(middle))).unwrap();
        let lowest = bodies.iter().min_by(|a, b| a.0.y.total_cmp(&b.0.y)).unwrap();
        assert!(held.1.z < -12.0 && lowest.1.z > -1.0, "held {} feet {}", held.1, lowest.1);
    }

    #[test]
    fn killed_lying_limp_it_comes_apart_as_it_would_standing() {
        // A bomber (its ball bursting in its own blast) and a statue (every
        // part shattering), killed standing and killed lying limp: as many
        // pieces either way, thrown as hard, from round where it was; no
        // ragdoll left.
        let ground = HALF + RADIUS;
        for species in [Species::Bomber, Species::Statue] {
            let torn = [false, true].map(|limp| {
                let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
                app.world_mut().resource_mut::<EnemySettings>().speed[species as usize] = 0.0;
                let e = put(&mut app, species, Vec3::new(0.0, ground, 0.0));
                for _ in 0..60 {
                    app.update();
                }
                if limp {
                    app.world_mut().get_mut::<Creature>(e).unwrap().brain.knocked = true;
                    for _ in 0..30 {
                        app.update();
                    }
                    assert!(brain(&app, e).limp, "{species:?} didn't go limp");
                }
                let at = brain(&app, e).body.pos;
                app.world_mut().get_mut::<Creature>(e).unwrap().brain.wound(0, 1000.0, Who::Player);
                app.update();
                app.update();
                assert_eq!(app.world().resource::<crate::ragdoll::Ragdolls>().count(), 0, "{species:?} limp {limp}: a ragdoll left");
                // (Loose in the simulation, each a body of its own.)
                let mut q = app.world_mut().query::<(&crate::ragdoll::Gib, &Transform)>();
                let physics = &app.world().resource::<Props>().physics;
                let speed = |g: &crate::ragdoll::Gib| physics.world.bodies.get(g.body).map_or(0.0, |b| b.linvel().length());
                let pieces: Vec<(f32, f32)> = q.iter(app.world()).map(|(g, t)| (speed(g), t.translation.distance(at))).collect();
                assert!(pieces.iter().all(|p| p.1 < 1.5), "{species:?} limp {limp}: pieces far from {at}: {pieces:?}");
                (pieces.len(), pieces.iter().map(|p| p.0).sum::<f32>() / pieces.len().max(1) as f32)
            });
            let [(standing, fast), (lying, flung)] = torn;
            assert!(standing > 8 && lying == standing, "{species:?}: {standing} pieces standing, {lying} lying limp");
            assert!((flung / fast - 1.0).abs() < 0.3, "{species:?}: thrown at {fast} m/s standing, {flung} lying limp");
        }
    }

    #[test]
    fn ragdolls_come_apart_as_the_death_rule_says() {
        let ground = HALF + RADIUS;
        let debris = |app: &mut App| app.world_mut().query::<&crate::ragdoll::Gib>().iter(app.world()).count();
        // Limp, then killed by a tearing blow: in pieces from where it lies,
        // no ragdoll left, no bodies but the pieces' own.
        let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
        let e = still_walker(&mut app);
        let bodies_before = app.world().resource::<Props>().physics.world.bodies.len();
        app.world_mut().get_mut::<Creature>(e).unwrap().brain.knocked = true;
        for _ in 0..30 {
            app.update();
        }
        assert!(brain(&app, e).limp);
        let lying = brain(&app, e).body.pos;
        {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            c.brain.violent();
            c.brain.wound(0, 1000.0, Who::Player);
            assert!(c.brain.gibbed);
        }
        app.update();
        app.update();
        assert_eq!(app.world().resource::<crate::ragdoll::Ragdolls>().count(), 0);
        let mut q = app.world_mut().query::<(&crate::ragdoll::Gib, &Transform)>();
        let pieces: Vec<Vec3> = q.iter(app.world()).map(|(_, t)| t.translation).collect();
        assert!(app.world().resource::<Props>().physics.world.bodies.len() <= bodies_before + 1 + pieces.len());
        assert!(pieces.len() >= 8 && pieces.iter().all(|p| p.distance(lying) < 2.5), "{} pieces round {lying}: {pieces:?}", pieces.len());
        // A corpse: a weak blast far off shoves it; a strong one near tears
        // it apart. A pistol shot nudges the part it hits; the rail tears.
        for (case, far) in [(0, true), (1, false), (2, true), (3, false)] {
            let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
            let e = still_walker(&mut app);
            let full = brain(&app, e).full;
            app.world_mut().get_mut::<Creature>(e).unwrap().brain.wound(0, full, Who::Player);
            for _ in 0..90 {
                app.update();
            }
            assert_eq!(app.world().resource::<crate::ragdoll::Ragdolls>().count(), 1);
            let lying = ragdoll_bodies(&app);
            let middle = lying.iter().map(|b| b.0).sum::<Vec3>() / lying.len() as f32;
            let before = debris(&mut app);
            {
                let mut r = app.world_mut().resource_mut::<crate::ragdoll::Ragdolls>();
                match case {
                    0 => r.blast(middle + Vec3::new(-4.0, 0.2, 0.0), 5.0, 100.0, 12.0),
                    1 => r.blast(middle + Vec3::new(-0.5, 0.2, 0.0), 5.0, 100.0, 12.0),
                    _ => r.shot(middle + Vec3::new(-5.0, 0.15, 0.0), Vec3::X, 20.0, 25.0, case == 3),
                }
            }
            app.update();
            let left = app.world().resource::<crate::ragdoll::Ragdolls>().count();
            if far {
                let moved = ragdoll_bodies(&app);
                let fastest = moved.iter().map(|b| b.1.x).fold(f32::MIN, f32::max);
                assert!(left == 1 && fastest > 0.5, "case {case}: not pushed ({fastest})");
            } else {
                assert!(left == 0 && debris(&mut app) > before + 5, "case {case}: not torn apart");
            }
        }
    }

    #[test]
    fn a_dead_hopper_shuts_its_eyes() {
        // Killed, lying as a corpse: its eyes dull and flattened to slits.
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
        app.world_mut().resource_mut::<EnemySettings>().speed[Species::Hopper as usize] = 0.0;
        let e = put(&mut app, Species::Hopper, Vec3::new(0.0, ground, 0.0));
        for _ in 0..30 {
            app.update();
        }
        let full = brain(&app, e).full;
        app.world_mut().get_mut::<Creature>(e).unwrap().brain.wound(0, full, Who::Player);
        app.update();
        app.update();
        let shut = app.world().resource::<models::ModelAssets>().shut.clone();
        let pieces = app.world().resource::<crate::ragdoll::Ragdolls>().pieces();
        let eyes: Vec<Vec3> = pieces
            .iter()
            .filter(|p| app.world().get::<MeshMaterial3d<StandardMaterial>>(**p).is_some_and(|m| m.0 == shut))
            .filter_map(|p| app.world().get::<Transform>(*p).map(|t| t.scale))
            .collect();
        assert!(!eyes.is_empty() && eyes.iter().all(|s| s.y < s.x * 0.5), "{eyes:?}");
    }

    #[test]
    fn a_ragdoll_wears_its_own_colours_and_flashes_when_hurt() {
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
        let e = still_walker(&mut app);
        // Knocked while flashing from a hit: its parts in their own colours.
        {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            c.brain.wound(0, 5.0, Who::Player);
        }
        app.update();
        app.world_mut().get_mut::<Creature>(e).unwrap().brain.knocked = true;
        app.update();
        app.update();
        let hurt = app.world().resource::<models::ModelAssets>().hurt.clone();
        let materials = |app: &mut App| {
            let pieces = app.world().resource::<crate::ragdoll::Ragdolls>().pieces_of(crate::ragdoll::Owner::Creature(e));
            pieces.iter().filter_map(|(p, _)| app.world().get::<MeshMaterial3d<StandardMaterial>>(*p).map(|m| m.0.clone())).collect::<Vec<_>>()
        };
        assert!(brain(&app, e).limp);
        assert!(!materials(&mut app).contains(&hurt), "flashing still");
        // Hurt lying there: it flashes, then stops.
        app.world_mut().get_mut::<Creature>(e).unwrap().brain.wound(0, 5.0, Who::Player);
        app.update();
        app.update();
        assert!(materials(&mut app).contains(&hurt), "not flashing");
        for _ in 0..20 {
            app.update();
        }
        assert!(!materials(&mut app).contains(&hurt), "flashing on");
    }

    #[test]
    fn far_creatures_are_drawn_going_evenly_between_their_thoughts() {
        // A walker far off, told to go somewhere, thinking every 8th frame:
        // its body goes eight frames' way at once, every eighth frame; its
        // entity (what's drawn) goes about a frame's way each frame, never
        // further from its body than what it went in one thought, and is
        // with it on the frame before each. Near, it's where its body is.
        assert_eq!((0..8).map(|f| frames_left(f, 3, 4)).collect::<Vec<_>>(), [1, 4, 3, 2, 1, 4, 3, 2]);
        assert_eq!(glide(Vec3::ZERO, Vec3::X * 2.0, 4), Vec3::X * 0.5);
        assert_eq!(glide(Vec3::ZERO, Vec3::X * 2.0, 1), Vec3::X * 2.0);
        assert_eq!(glide(Vec3::ZERO, Vec3::X * 40.0, 4), Vec3::X * 40.0);
        let ground = HALF + RADIUS;
        for far in [true, false] {
            let mut app = ragdoll_app(Vec3::new(if far { 150.0 } else { 20.0 }, ground, 60.0));
            app.world_mut().resource_mut::<EnemySettings>().far_think = 8;
            let e = put(&mut app, Species::Walker, Vec3::new(0.0, ground, 0.0));
            app.world_mut().get_mut::<Creature>(e).unwrap().brain.order = Some(Order { at: Vec3::new(-60.0, ground, 0.0), cell: None, near: 1.0, urgent: true, pass: false });
            for _ in 0..40 {
                app.update();
            }
            let at = |app: &App| (app.world().get::<Transform>(e).unwrap().translation, brain(app, e).body.pos);
            let (mut drawn, mut body) = at(&app);
            let (mut steps, mut jumps, mut together, mut apart) = (vec![], vec![], 0, 0.0f32);
            for _ in 0..64 {
                app.update();
                let (d, b) = at(&app);
                steps.push(d.distance(drawn));
                jumps.push(b.distance(body));
                together += (d.distance(b) < 1e-4) as usize;
                apart = apart.max(d.distance(b));
                (drawn, body) = (d, b);
            }
            let speed = jumps.iter().sum::<f32>() / 64.0;
            assert!(speed > 0.02, "not going: {speed}");
            let most = steps.iter().copied().fold(0.0, f32::max);
            let least = steps.iter().copied().fold(f32::MAX, f32::min);
            if far {
                assert_eq!(jumps.iter().filter(|j| **j > 1e-4).count(), 8, "{jumps:?}");
                assert!(least > speed * 0.6 && most < speed * 1.5, "from {least} to {most} a frame, {speed} on the whole: {steps:?}");
                assert!(together == 8 && apart < speed * 8.5, "together {together} times, {apart} apart at most");
            } else {
                assert!(together == 64 && jumps.iter().all(|j| *j > 1e-4));
            }
        }
    }

    #[test]
    fn far_creatures_keep_time_however_seldom_they_think() {
        // A bomber far off with its fuse lit for a second: gone off a second
        // later, thinking every frame or every 16th.
        for every in [1, 16] {
            let ground = HALF + RADIUS;
            let mut app = ragdoll_app(Vec3::new(120.0, ground, 0.0));
            app.world_mut().resource_mut::<EnemySettings>().far_think = every;
            let e = put(&mut app, Species::Bomber, Vec3::new(0.0, ground, 0.0));
            app.update();
            app.world_mut().get_mut::<Creature>(e).unwrap().brain.act = Act::Fuse(1.0);
            let mut t = 0.0;
            while brain(&app, e).alive() {
                app.update();
                t += DT;
                assert!(t < 1.6, "every {every}: still alive after {t:.2} s");
            }
            assert!(t > 0.9, "every {every}: off after {t:.2} s");
        }
    }

    #[test]
    fn with_pictures_a_knock_is_forgotten() {
        // Knocked with 3D models off: no ragdoll, and the knock doesn't wait
        // for the models to come on.
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(12.0, ground, 0.0));
        app.world_mut().resource_mut::<GameState>().models = false;
        let e = put(&mut app, Species::Walker, Vec3::new(0.0, ground, 0.0));
        for _ in 0..10 {
            app.update();
        }
        app.world_mut().get_mut::<Creature>(e).unwrap().brain.knocked = true;
        app.update();
        assert!(!brain(&app, e).knocked && !brain(&app, e).limp);
        app.world_mut().resource_mut::<GameState>().models = true;
        for _ in 0..3 {
            app.update();
        }
        assert!(!brain(&app, e).limp && app.world().resource::<crate::ragdoll::Ragdolls>().count() == 0);
    }

    #[test]
    fn a_knocked_walker_lies_limp_then_gets_up_and_goes_on() {
        // An enemy walker after the player 12 m off: knocked flying, it goes
        // limp, lands, lies still, gets up standing on the floor, eases
        // back into its model (the ragdoll gone after), and goes on after
        // the player.
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(12.0, ground, 0.0));
        let e = put(&mut app, Species::Walker, Vec3::new(0.0, ground, 0.0));
        for _ in 0..10 {
            app.update();
        }
        {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            c.brain.alert(Who::Player);
            (c.brain.knocked, c.brain.body.vel) = (true, Vec3::new(-6.0, 3.0, 0.0));
        }
        app.update();
        assert!(brain(&app, e).limp, "didn't go limp");
        assert_eq!(app.world().resource::<crate::ragdoll::Ragdolls>().count(), 1);
        let mut t = 0.0;
        while brain(&app, e).limp {
            app.update();
            t += DT;
            assert!(t < crate::ragdoll::LIMP + 1.0, "never got up");
        }
        let b = brain(&app, e);
        assert!(t > 1.0 && (b.body.pos.y - ground).abs() < 0.3, "up after {t:.2} s at {}", b.body.pos);
        let down = b.body.pos;
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(app.world().resource::<crate::ragdoll::Ragdolls>().count(), 0, "the ragdoll's still there");
        for _ in 0..120 {
            app.update();
        }
        let b = brain(&app, e);
        assert!(b.alive() && !b.limp && b.hunting(), "not after the player");
        assert!(b.body.pos.x > down.x + 2.0, "didn't go on: from {down} to {}", b.body.pos);
    }

    #[test]
    fn killed_flying_limp_it_flies_on_as_it_was_and_takes_the_blow_that_killed_it() {
        // Knocked flying, then killed in the air by a blow that doesn't tear
        // it apart, throwing it sideways: the same ragdoll flies on (a
        // corpse now) as it was going, and the blow lands on it too, though
        // the ragdoll's made a corpse before the blow's passed on to it.
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
        let e = put(&mut app, Species::Walker, Vec3::new(0.0, ground, 0.0));
        for _ in 0..10 {
            app.update();
        }
        {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            (c.brain.knocked, c.brain.body.vel) = (true, Vec3::new(-10.0, 6.0, 0.0));
        }
        // (Each body: which, how fast, how heavy.)
        let going = |app: &App| -> Vec<(rapier3d::prelude::RigidBodyHandle, Vec3, f32)> {
            let (r, props) = (app.world().resource::<crate::ragdoll::Ragdolls>(), app.world().resource::<Props>());
            let (bodies, masses) = (r.bodies().concat(), r.masses().concat());
            bodies.iter().zip(masses).map(|(b, m)| (*b, props.physics.velocity_at(*b, props.physics.pose(*b).unwrap().0), m)).collect()
        };
        let momentum = |g: &[(rapier3d::prelude::RigidBodyHandle, Vec3, f32)]| g.iter().map(|(_, v, m)| *v * *m).sum::<Vec3>() / g.iter().map(|g| g.2).sum::<f32>();
        for _ in 0..3 {
            app.update();
        }
        let before = going(&app);
        assert!(brain(&app, e).limp && momentum(&before).x < -5.0, "not flying limp: {}", momentum(&before));
        {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            let (h, at) = (c.brain.health, c.brain.body.pos);
            c.brain.wound(0, h + 1.0, Who::Player);
            c.brain.struck(at, Vec3::Z, h + 1.0, Vec3::Z * 8.0);
            assert!(!c.brain.alive() && !c.brain.gibbed);
        }
        app.update();
        let after = going(&app);
        let ids = |g: &[(rapier3d::prelude::RigidBodyHandle, Vec3, f32)]| g.iter().map(|g| g.0).collect::<Vec<_>>();
        assert_eq!(ids(&after), ids(&before), "a new ragdoll");
        let (was, now) = (momentum(&before), momentum(&after));
        assert!((now.x - was.x).abs() < 2.0 && now.z > 6.0, "going {was} before, {now} after");
    }

    #[test]
    fn falling_off_the_world_to_its_death_it_falls_on_as_fast() {
        // Falling fast off the bottom of the world, with the settings saying
        // that kills: its corpse falls on as fast as it fell, and faster (no
        // limit on how fast a ragdoll goes down there, with nothing to go
        // through).
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
        app.world_mut().resource_mut::<PlayerSettings>().out_of_bounds = OutOfBounds::Kill;
        let limit = app.world().resource::<CurrentWorld>().fall_limit();
        let e = put(&mut app, Species::Walker, Vec3::new(0.0, limit + 2.0, 0.0));
        app.world_mut().get_mut::<Creature>(e).unwrap().brain.body.vel = Vec3::new(4.0, -40.0, 0.0);
        let mut fell = Vec3::ZERO;
        while brain(&app, e).alive() {
            fell = brain(&app, e).body.vel;
            app.update();
        }
        for _ in 0..10 {
            app.update();
        }
        let (r, props) = (app.world().resource::<crate::ragdoll::Ragdolls>(), app.world().resource::<Props>());
        let going: Vec<Vec3> = r.bodies().concat().iter().map(|b| props.physics.velocity_at(*b, props.physics.pose(*b).unwrap().0)).collect();
        assert!(!going.is_empty() && going.iter().all(|v| v.y < fell.y), "fell at {fell} before, its parts going {going:?} after");
    }

    #[test]
    fn lying_limp_it_falls_off_the_world_as_the_settings_say_as_fast() {
        // A walker knocked limp and falling fast off the bottom of the
        // world: with the settings saying that kills, it dies lying limp,
        // the same ragdoll falling on (a corpse) as fast as it fell, and
        // faster; saying it falls on, it lies on falling, alive; saying
        // it's put back, it's back where it appeared.
        let ground = HALF + RADIUS;
        for oob in OutOfBounds::ALL {
            let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
            app.world_mut().resource_mut::<PlayerSettings>().out_of_bounds = oob;
            let limit = app.world().resource::<CurrentWorld>().fall_limit();
            let e = put(&mut app, Species::Walker, Vec3::new(0.0, limit + 15.0, 0.0));
            for _ in 0..3 {
                app.update();
            }
            {
                let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
                (c.brain.knocked, c.brain.body.vel) = (true, Vec3::new(3.0, -20.0, 0.0));
            }
            app.update();
            assert!(brain(&app, e).limp, "{oob:?}: not limp");
            let bodies = app.world().resource::<crate::ragdoll::Ragdolls>().bodies();
            let mut fell = Vec3::ZERO;
            for _ in 0..40 {
                fell = brain(&app, e).body.vel;
                app.update();
            }
            let b = brain(&app, e);
            let (r, props) = (app.world().resource::<crate::ragdoll::Ragdolls>(), app.world().resource::<Props>());
            match oob {
                OutOfBounds::Warp => assert!(b.alive() && !b.limp && b.body.pos.y > limit, "{oob:?}: at {}", b.body.pos),
                _ => {
                    assert!(b.alive() == (oob == OutOfBounds::Nothing) && b.body.pos.y < limit, "{oob:?}: alive {} at {}", b.alive(), b.body.pos);
                    assert_eq!(r.bodies(), bodies, "{oob:?}: not the same ragdoll");
                    let now = props.physics.velocity_at(bodies[0][0], props.physics.pose(bodies[0][0]).unwrap().0);
                    assert!(fell.y < -25.0 && now.y < fell.y, "{oob:?}: fell at {fell}, going {now} after");
                }
            }
        }
    }

    #[test]
    fn knocked_falling_fast_a_walker_is_laid_where_it_is_not_a_frame_behind() {
        // Knocked limp in the air going down at 30 m/s: its ragdoll's laid
        // where its body is now (its root as far from the body as one laid
        // going slowly), not where it was drawn the frame before, half a
        // metre up. (Killed so, likewise: the same shift.)
        let offset = |down: f32| {
            let mut app = ragdoll_app(Vec3::new(30.0, HALF + RADIUS, 0.0));
            let e = put(&mut app, Species::Walker, Vec3::new(0.0, 60.0, 0.0));
            for _ in 0..5 {
                app.update();
            }
            {
                let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
                (c.brain.body.vel, c.brain.knocked) = (Vec3::Y * -down, true);
            }
            app.update();
            assert!(brain(&app, e).limp);
            let (r, props) = (app.world().resource::<crate::ragdoll::Ragdolls>(), app.world().resource::<Props>());
            props.physics.pose(r.bodies()[0][0]).unwrap().0 - brain(&app, e).body.pos
        };
        let (slow, fast) = (offset(1.0), offset(30.0));
        assert!(slow.distance(fast) < 0.1, "its root {fast} from the body going fast, {slow} going slowly");
    }

    #[test]
    fn knocked_or_killed_as_it_gets_up_a_walker_falls_from_there() {
        // Up from lying limp, its ragdoll halfway eased into its model, then
        // knocked again (or killed): one ragdoll, laid from where the old one
        // was drawn; and once the old one would have eased into the model,
        // still the one, the model still hidden.
        use crate::ragdoll::{LIMP, RISE, Ragdolls};
        for how in ["knocked", "killed"] {
            let ground = HALF + RADIUS;
            let mut app = ragdoll_app(Vec3::new(30.0, ground, 0.0));
            let e = still_walker(&mut app);
            app.world_mut().get_mut::<Creature>(e).unwrap().brain.knocked = true;
            app.update();
            assert!(brain(&app, e).limp, "{how}: didn't go limp");
            let mut t = 0.0;
            while brain(&app, e).limp {
                app.update();
                t += DT;
                assert!(t < LIMP + 1.0, "{how}: never got up");
            }
            for _ in 0..(RISE * 0.6 / DT) as usize {
                app.update();
            }
            // (Each piece's mesh's middle: a corpse's eyes are shut about it.)
            let at = |app: &App| -> (Vec<Entity>, Vec<(Transform, Vec3)>) {
                let pieces = app.world().resource::<Ragdolls>().pieces();
                let middle = |p: Entity| app.world().get::<bevy::camera::primitives::Aabb>(p).map_or(Vec3::ZERO, |a| Vec3::from(a.center));
                let at = pieces.iter().map(|p| (app.world().get::<Transform>(*p).copied().unwrap_or_default(), middle(*p))).collect();
                (pieces, at)
            };
            assert_eq!(app.world().resource::<Ragdolls>().count(), 1, "{how}: not getting up");
            match how {
                "knocked" => app.world_mut().get_mut::<Creature>(e).unwrap().brain.knocked = true,
                _ => {
                    let full = brain(&app, e).full;
                    app.world_mut().get_mut::<Creature>(e).unwrap().brain.wound(0, full, Who::Player);
                }
            }
            // (A frame's easing between: as far as it goes in a frame.)
            let (old, rising) = at(&app);
            app.update();
            assert_eq!(app.world().resource::<Ragdolls>().count(), 1, "{how}: two ragdolls");
            let (new, laid) = at(&app);
            assert!(new.iter().all(|p| !old.contains(p)), "{how}: not laid again");
            assert_eq!(laid.len(), rising.len(), "{how}: pieces");
            let far = rising.iter().zip(&laid).map(|((a, m), (b, _))| a.transform_point(*m).distance(b.transform_point(*m))).fold(0.0, f32::max);
            assert!(far < 0.1, "{how}: laid {far:.2} m from where it was drawn");
            for _ in 0..(RISE / DT) as usize + 10 {
                app.update();
            }
            assert_eq!(app.world().resource::<Ragdolls>().count(), 1, "{how}: the ragdoll's gone");
            assert_eq!(app.world().resource::<Ragdolls>().pieces().len(), laid.len(), "{how}: pieces");
            let mut roots = app.world_mut().query_filtered::<&Visibility, With<models::RigRoot>>();
            assert!(roots.iter(app.world()).all(|v| *v == Visibility::Hidden), "{how}: the model's shown");
        }
    }

    #[test]
    fn a_knocked_centipede_gets_up_where_its_segments_lie() {
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(20.0, ground, 0.0));
        let e = put(&mut app, Species::Centipede, Vec3::new(0.0, ground, 0.0));
        for _ in 0..30 {
            app.update();
        }
        {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            (c.brain.knocked, c.brain.body.vel) = (true, Vec3::new(0.0, 4.0, 3.0));
        }
        app.update();
        assert!(brain(&app, e).limp, "didn't go limp");
        let mut lying = Vec::new();
        let mut t = 0.0;
        while brain(&app, e).limp {
            lying = brain(&app, e).segments.iter().map(|s| s.pos).collect();
            app.update();
            t += DT;
            assert!(t < crate::ragdoll::LIMP + 1.0, "never got up");
        }
        // Its segments where they lay, and still a chain.
        let up: Vec<Vec3> = brain(&app, e).segments.iter().map(|s| s.pos).collect();
        for (k, (a, b)) in lying.iter().zip(&up).enumerate() {
            assert!(a.distance(*b) < 0.3, "segment {k} jumped from {a} to {b}");
        }
        for w in up.windows(2) {
            assert!(w[0].distance(w[1]) < SPACING * 1.6, "segments {} apart", w[0].distance(w[1]));
        }
    }

    /// A centipede that got up while pictures were shown in place of models (M pressed as it lay) comes apart where
    /// a segment's killed, like any other. (How long it's getting up for is counted down where its model's posed,
    /// which with pictures is never: it was getting up for as long as they were shown, and one getting up isn't
    /// split.)
    #[test]
    fn a_centipede_that_got_up_with_pictures_shown_still_comes_apart() {
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(20.0, ground, 0.0));
        let e = put(&mut app, Species::Centipede, Vec3::new(0.0, ground, 0.0));
        for _ in 0..30 {
            app.update();
        }
        app.world_mut().get_mut::<Creature>(e).unwrap().brain.knocked = true;
        app.update();
        assert!(brain(&app, e).limp, "didn't go limp");
        app.world_mut().resource_mut::<GameState>().models = false;
        // (A segment's picture with nothing drawn in it: nothing of it to tear.)
        app.world_mut().resource_mut::<CreatureAssets>().segment_drawn = vec![0];
        let mut t = 0.0;
        while brain(&app, e).limp {
            app.update();
            t += DT;
            assert!(t < crate::ragdoll::LIMP + 1.0, "never got up");
        }
        for _ in 0..120 {
            app.update();
        }
        let whole = brain(&app, e).segments.len();
        assert!(app.world_mut().get_mut::<Creature>(e).unwrap().brain.wound(4, 1000.0, Who::Player));
        app.update();
        assert_eq!((whole, brain(&app, e).segments.len()), (10, 4), "segments before and after");
    }

    #[test]
    fn a_limp_centipede_wriggles_its_legs() {
        // Lying limp, each leg keeps turning against its segment, the
        // segments' other parts (fangs, eyes) staying as they are on them;
        // up again, it crawls on as before.
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(20.0, ground, 0.0));
        let e = put(&mut app, Species::Centipede, Vec3::new(0.0, ground, 0.0));
        for _ in 0..30 {
            app.update();
        }
        app.world_mut().get_mut::<Creature>(e).unwrap().brain.knocked = true;
        app.update();
        assert!(brain(&app, e).limp, "didn't go limp");
        // Each piece riding on a segment's body, turned against the first
        // piece on it (the segment itself).
        let turns = |app: &App| -> Vec<Quat> {
            let pieces = app.world().resource::<crate::ragdoll::Ragdolls>().piece_bodies();
            let turn = |e: Entity| app.world().get::<Transform>(e).unwrap().rotation;
            let firsts: Vec<_> = pieces.iter().enumerate().filter(|(k, p)| pieces[..*k].iter().all(|q| q.1 != p.1)).map(|(_, p)| *p).collect();
            let riders = pieces.iter().filter(|p| !firsts.contains(p));
            riders.map(|p| turn(firsts.iter().find(|f| f.1 == p.1).unwrap().0).inverse() * turn(p.0)).collect()
        };
        let mut most: Vec<f32> = Vec::new();
        let start = turns(&app);
        for _ in 0..30 {
            app.update();
            let now = turns(&app);
            most.resize(now.len(), 0.0);
            for (m, (a, b)) in most.iter_mut().zip(now.iter().zip(&start)) {
                *m = m.max(a.angle_between(*b));
            }
        }
        assert!(brain(&app, e).limp, "got up");
        // (Its legs, two a segment, and the head's fangs and eyes.)
        let segments = brain(&app, e).segments.len();
        assert_eq!(most.len(), 2 * segments + 3, "pieces on the segments: {most:?}");
        let wriggling = most.iter().filter(|m| **m > 0.3 && **m < 1.5).count();
        let still = most.iter().filter(|m| **m < 0.01).count();
        assert!(wriggling == 2 * segments && still == 3, "{wriggling} legs wriggling, {still} parts still: {most:?}");
        let mut t = 0.0;
        while brain(&app, e).limp {
            app.update();
            t += DT;
            assert!(t < crate::ragdoll::LIMP + 1.0, "never got up");
        }
    }

    #[test]
    fn a_statue_knocked_down_lies_as_stone_while_its_watched() {
        // Knocked down with the player looking at it: it lies as stone (as
        // hard to hurt) well past when it would have got up; looked away
        // from, it's up at once.
        let ground = HALF + RADIUS;
        let mut app = ragdoll_app(Vec3::new(8.0, ground, 0.0));
        app.world_mut().resource_mut::<Player>().yaw = FRAC_PI_2;
        app.world_mut().resource_mut::<EnemySettings>().speed[Species::Statue as usize] = 0.0;
        let e = put(&mut app, Species::Statue, Vec3::new(0.0, ground, 0.0));
        for _ in 0..30 {
            app.update();
        }
        assert!(brain(&app, e).stone(), "not stone looked at");
        app.world_mut().get_mut::<Creature>(e).unwrap().brain.knocked = true;
        let mut t = 0.0;
        while t < crate::ragdoll::LIMP + 2.0 {
            app.update();
            t += DT;
            let b = brain(&app, e);
            assert!(b.limp && b.stone(), "up after {t} s, looked at");
        }
        {
            let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
            let before = c.brain.health;
            c.brain.wound(0, 40.0, Who::Player);
            assert!((before - c.brain.health - 40.0 * STONE).abs() < 1e-3, "hurt {}", before - c.brain.health);
        }
        app.world_mut().resource_mut::<Player>().yaw = -FRAC_PI_2;
        let mut t = 0.0;
        while brain(&app, e).limp {
            app.update();
            t += DT;
            assert!(t < 0.25, "still lying {t} s after it was looked away from");
        }
        assert!(!brain(&app, e).stone());
    }

    #[test]
    fn a_limp_centipede_shot_apart_comes_apart_as_it_would_standing() {
        // Lying limp, a middle segment shot dead: up at once, then in two
        // (the back run a centipede of its own); its head shot dead: up,
        // dead and in pieces, the rest crawling off. No ragdoll left.
        for (shot, front, back) in [(4usize, Some(4usize), 5usize), (0, None, 9)] {
            let ground = HALF + RADIUS;
            let mut app = ragdoll_app(Vec3::new(20.0, ground, 0.0));
            let e = put(&mut app, Species::Centipede, Vec3::new(0.0, ground, 0.0));
            for _ in 0..30 {
                app.update();
            }
            assert_eq!(brain(&app, e).segments.len(), 10);
            app.world_mut().get_mut::<Creature>(e).unwrap().brain.knocked = true;
            app.update();
            for _ in 0..20 {
                app.update();
            }
            assert!(brain(&app, e).limp, "didn't go limp");
            app.world_mut().get_mut::<Creature>(e).unwrap().brain.wound(shot, 1000.0, Who::Player);
            for _ in 0..10 {
                app.update();
            }
            assert_eq!(app.world().resource::<crate::ragdoll::Ragdolls>().count(), 0, "shot {shot}: the ragdoll's still there");
            let mut q = app.world_mut().query::<&Creature>();
            let living: Vec<usize> = q.iter(app.world()).filter(|c| c.brain.alive()).map(|c| c.brain.segments.len()).collect();
            match front {
                Some(n) => assert!(living.contains(&n) && living.contains(&back), "shot {shot}: {living:?}"),
                None => assert!(!brain(&app, e).alive() && living == [back], "shot {shot}: {living:?}"),
            }
            assert!(q.iter(app.world()).all(|c| !c.brain.limp));
        }
    }

    #[test]
    fn what_kills_a_creature_decides_if_it_falls_limp_or_comes_apart() {
        let mut rng = Rng::new(2);
        // Blows (damage, violent?) a moment apart, until it's dead: whether
        // it came apart.
        let mut dies = |species: Species, blows: &[(f32, bool)]| {
            let mut b = Brain::new(species, Vec3::ZERO, 1.0, &mut rng);
            for &(damage, violent) in blows {
                b.recent.1 = 0.0;
                if violent {
                    b.violent();
                }
                b.wound(0, damage, Who::Player);
            }
            assert!(!b.alive(), "{species:?} {blows:?}: still alive");
            b.gibbed
        };
        let walker = Species::Walker;
        // Pistol shots, arrows (a head shot too), a sword: limp.
        assert!(!dies(walker, &[(25.0, false); 4]));
        assert!(!dies(walker, &[(90.0, false), (90.0, false)]));
        assert!(!dies(walker, &[(135.0, false)]));
        assert!(!dies(walker, &[(55.0, false), (55.0, false)]));
        // A rocket's blast, the rail gun, a shotgun's pellets all at once up
        // close: apart. Finished off by a blast that's only a scratch: limp.
        assert!(dies(walker, &[(90.0, true), (90.0, true)]));
        assert!(dies(walker, &[(130.0, true)]));
        assert!(dies(walker, &[(63.0, false), (63.0, true)]));
        assert!(!dies(walker, &[(80.0, false), (30.0, true)]));
        // Bombers, flies, spitters and statues always come apart.
        for species in [Species::Bomber, Species::Fly, Species::Spitter, Species::Statue] {
            assert!(dies(species, &[(500.0, false)]), "{species:?}");
        }
        // Surviving a blow of more than three quarters of its health knocks
        // it down; less doesn't.
        let mut b = Brain::new(walker, Vec3::ZERO, 1.0, &mut rng);
        b.wound(0, 70.0, Who::Player);
        assert!(!b.knocked);
        let mut b = Brain::new(walker, Vec3::ZERO, 1.0, &mut rng);
        b.wound(0, 80.0, Who::Player);
        assert!(b.knocked && b.alive());
    }

    #[test]
    fn far_creatures_think_evenly_at_any_rate() {
        // Staggered as spawning draws them, at each rate from every frame to
        // every 16th: each thinks once in each run of that many frames, and
        // each frame about as many of them think as any other.
        let mut rng = Rng::new(3);
        let lods: Vec<u32> = (0..4000).map(|_| rng.below(720_720) as u32).collect();
        for every in 1..=16u32 {
            let mut counts = vec![0u32; lods.len()];
            for frame in 1000..1000 + every {
                let thinking = lods.iter().enumerate().filter(|(_, lod)| thinks_now(frame, **lod, every)).map(|(k, _)| k).collect::<Vec<_>>();
                let fair = lods.len() as f32 / every as f32;
                assert!((thinking.len() as f32 - fair).abs() < 0.2 * fair + 10.0, "every {every}: {} on frame {frame}", thinking.len());
                for k in thinking {
                    counts[k] += 1;
                }
            }
            assert!(counts.iter().all(|n| *n == 1), "every {every}: some thought twice or not at all");
        }
    }

    #[test]
    fn a_crowd_round_who_it_is_after_stands_still() {
        // Forty walkers after the player among them (enemies), and forty
        // allies keeping up with the player flying over their heads, where
        // none can get: once they've gathered as near as they can, each
        // stands where it is, facing as it was, rather than walking into
        // the rest and being moved back out of them every frame.
        let ground = HALF + RADIUS;
        for allies in [false, true] {
            let mut app = ragdoll_app(Vec3::new(0.0, ground + if allies { 6.0 } else { 0.0 }, 0.0));
            let mut rng = Rng::new(4);
            let all: Vec<Entity> = (0..40)
                .map(|_| {
                    let (a, r) = (rand(&mut rng, 0.0, TAU), rand(&mut rng, 3.0, 9.0));
                    let e = put(&mut app, Species::Walker, Vec3::new(a.cos() * r, ground, a.sin() * r));
                    let mut c = app.world_mut().get_mut::<Creature>(e).unwrap();
                    (c.brain.side, c.brain.aware) = (if allies { Side::Ally } else { Side::Enemy }, true);
                    e
                })
                .collect();
            for _ in 0..600 {
                app.update();
            }
            let at = |app: &App| all.iter().map(|e| (brain(app, *e).body.pos, brain(app, *e).body.yaw)).collect::<Vec<_>>();
            let from = at(&app);
            let mut was = from.clone();
            let (mut walked, mut turned) = (vec![0.0f32; all.len()], vec![0.0f32; all.len()]);
            for _ in 0..120 {
                app.update();
                let now = at(&app);
                for k in 0..all.len() {
                    walked[k] += now[k].0.distance(was[k].0);
                    turned[k] = turned[k].max((now[k].1 - was[k].1).sin().abs());
                }
                was = now;
            }
            // (Not every enemy has noticed the player, and some are still
            // on their way: those walk on, as they should. To and fro is
            // what none should go.)
            let near = was.iter().filter(|p| Vec2::new(p.0.x, p.0.z).length() < 4.0).count();
            assert!(near >= if allies { 40 } else { 20 }, "allies {allies}: only {near} gathered");
            let net = |k: usize| was[k].0.distance(from[k].0);
            let wasted: f32 = (0..all.len()).map(|k| walked[k] - net(k)).sum();
            let spun = (0..all.len()).filter(|k| net(*k) < 0.05).map(|k| turned[k]).fold(0.0, f32::max);
            // (Enemies at the player lunge as they strike, and are moved
            // back out: a few metres between them, where walking into each
            // other all the while was near two hundred.)
            let most = if allies { 0.5 } else { 15.0 };
            assert!(wasted < most && spun < 0.05, "allies {allies}: {wasted} m to and fro between them in 2 s, turned {spun}");
        }
    }

    #[test]
    fn those_in_the_way_are_gone_round_or_waited_behind() {
        let up = Vec3::Y;
        // One right up against another ahead that stands its ground: no
        // nearer; one ahead and to the side: along past it; two ahead, one
        // each side: nowhere. Behind, or out of reach, or with nowhere to
        // be: not in the way at all.
        let ways = |others: &[(Vec3, bool)]| {
            let mut bodies = vec![(Vec3::ZERO, up, true)];
            bodies.extend(others.iter().map(|(p, firm)| (*p, up, *firm)));
            in_the_way(&bodies, (Vec3::Z * 50.0, up))[0].round(Vec3::X)
        };
        assert_eq!(ways(&[(Vec3::X * 0.75, true)]), Vec3::ZERO);
        let past = ways(&[(Vec3::new(0.5, 0.0, 0.5), true)]);
        assert!(past.x > 0.3 && past.z < -0.3 && past.dot(Vec3::new(1.0, 0.0, 1.0)).abs() < 1e-4, "{past}");
        assert_eq!(ways(&[(Vec3::new(0.5, 0.0, 0.5), true), (Vec3::new(0.5, 0.0, -0.5), true)]), Vec3::ZERO);
        for other in [(Vec3::X * -0.75, true), (Vec3::X * 1.0, true), (Vec3::X * 0.75, false), (Vec3::new(0.75, 1.5, 0.0), true)] {
            assert_eq!(ways(&[other]), Vec3::X, "{other:?}");
        }
        // Nearly in reach: slower towards it.
        let near = ways(&[(Vec3::X * 0.9, true)]);
        assert!(near.x > 0.5 && near.x < 0.8 && near.z == 0.0, "{near}");
    }

    #[test]
    fn crowds_keep_apart_as_if_every_pair_were_looked_at() {
        // Every pair, the player last for each: what the grid's way must
        // come to, to the last bit.
        let every_pair = |bodies: &[Vec3], player: Vec3| {
            let mut moves = vec![Vec3::ZERO; bodies.len()];
            for i in 0..bodies.len() {
                for j in i + 1..bodies.len() {
                    let d = bodies[j] - bodies[i];
                    let flat = Vec2::new(d.x, d.z);
                    let dist = flat.length();
                    if dist < 0.75 && d.y.abs() < 1.2 {
                        let dir = if dist > 1e-4 { flat / dist } else { Vec2::X };
                        let shove = Vec3::new(dir.x, 0.0, dir.y) * ((0.75 - dist) * 0.5);
                        moves[i] -= shove;
                        moves[j] += shove;
                    }
                }
                let d = bodies[i] - player;
                let flat = Vec2::new(d.x, d.z);
                let dist = flat.length();
                if dist < 0.75 && dist > 1e-4 && d.y.abs() < 1.4 {
                    let dir = flat / dist;
                    moves[i] += Vec3::new(dir.x, 0.0, dir.y) * (0.75 - dist);
                }
            }
            moves
        };
        let mut rng = Rng::new(8);
        for round in 0..300 {
            // Crowds packed tight, loose, on top of each other and far off,
            // some exactly where others are.
            let (n, spread) = (1 + rng.below(160), [0.5, 2.0, 6.0, 30.0][round % 4]);
            let far = Vec3::new(rand(&mut rng, -900.0, 900.0), rand(&mut rng, -50.0, 50.0), rand(&mut rng, -900.0, 900.0)) * (round % 3) as f32;
            let mut bodies: Vec<Vec3> = (0..n)
                .map(|_| far + Vec3::new(rand(&mut rng, -spread, spread), rand(&mut rng, -2.0, 2.0), rand(&mut rng, -spread, spread)))
                .collect();
            for k in 0..n / 8 {
                bodies[k * 3 % n] = bodies[k * 5 % n];
            }
            let player = bodies[rng.below(n)] + Vec3::new(rand(&mut rng, -0.5, 0.5), 0.0, rand(&mut rng, -0.5, 0.5));
            let bits = |v: Vec<Vec3>| v.iter().map(|m| m.to_array().map(f32::to_bits)).collect::<Vec<_>>();
            assert_eq!(bits(keep_apart(&bodies, player)), bits(every_pair(&bodies, player)), "round {round}");
        }
    }

    /// Creatures on worlds whose masses pull ([`crate::procedural::pull`]):
    /// round balls, along beams from one to the next, inside a shell.
    mod round {
        use super::*;
        use crate::procedural::{Kind, PlanetoidSettings, ProcSettings, Shell};

        /// A world of planetoids as the game makes one, and its collision
        /// world with its pull.
        fn planetoids(s: PlanetoidSettings, seed: u64) -> (CurrentWorld, CollisionWorld) {
            let procedural = ProcSettings { kind: Kind::Planetoids, planetoids: s, ..default() };
            let settings = MazeSettings { category: crate::Category::Procedural, procedural, seed, ..default() };
            let mut w = crate::procedural::generate(&settings.procedural, seed).expect("a world of planetoids");
            let mut world = CollisionWorld::with_panes(std::mem::take(&mut w.collision), std::mem::take(&mut w.panes), w.cell);
            world.pull = w.pull.clone();
            (CurrentWorld { level: Level::Procedural(Box::new(w)), settings, generation_ms: 0.0, triangles: 0, vertices: 0 }, world)
        }

        /// Smooth round planetoids, as many as asked, `size` round.
        fn smooth(count: u32, size: f32) -> PlanetoidSettings {
            PlanetoidSettings { count, size, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, ..default() }
        }

        /// One smooth ball of radius `r` at the middle of the world.
        fn ball(r: f32) -> (CurrentWorld, CollisionWorld) {
            planetoids(PlanetoidSettings { bridges: false, ..smooth(1, r) }, 1)
        }

        /// A point of the ground `out` from the middle of a ball of radius
        /// `r` there.
        fn on_ball(r: f32, out: Vec3) -> Vec3 {
            out.normalize() * r
        }

        /// One of `species` standing on the ground at `at` (its frame upright
        /// there, as the spawn menu puts one), facing along `facing`.
        fn standing_at(world: &CollisionWorld, species: Species, at: Vec3, facing: Vec3, side: Side) -> Brain {
            let up = world.pull.up(at);
            let mut b = Brain::new(species, at + up * (HALF + RADIUS + 0.02), 1.0, &mut Rng::new(5)).with_side(side);
            let frame = Frame::upright(up);
            b.body.yaw = frame.yaw(facing);
            crate::spawn::standing(b.with_length(4), frame)
        }

        /// The player standing on the ground at `at`, upright there.
        fn player_on(world: &CollisionWorld, at: Vec3) -> Player {
            let up = world.pull.up(at);
            let mut p = Player::default();
            p.frame.snap(up);
            p.place(at + up * (HALF + RADIUS + EYE_HEIGHT), up.any_orthonormal_vector());
            p
        }

        const EYE_HEIGHT: f32 = player::EYE + 0.02;

        /// How far its body's middle is over the ground under it (the
        /// nearest smooth surface), less how far it is standing.
        fn off_the_ground(world: &CollisionWorld, b: &Brain) -> f32 {
            world.pull.height(b.body.pos) - (HALF + RADIUS)
        }

        /// How `brain`'s time after the player (standing at `player`) went:
        /// how long it took until `done`, the longest it was off its feet, the
        /// furthest it was off the ground (its body's middle over where it'd
        /// stand), whether it was ever held back at an edge, and whether it
        /// was ever turned more than a little from the way up where it was.
        #[derive(Debug, Default)]
        struct Run {
            took: Option<f32>,
            aloft: f32,
            off: f32,
            at_edge: bool,
            tilted: f32,
        }

        /// `brain` thinking for `seconds` at most with the player standing at
        /// `player` (and `others` about), until `done`.
        fn run(current: &CurrentWorld, world: &mut CollisionWorld, brain: &mut Brain, player: &Player, others: &[Target], seconds: f32, mut done: impl FnMut(&Brain, &Outcome) -> bool) -> Run {
            let cfg = EnemySettings { sight: 40.0, ..default() };
            let mut rng = Rng::new(7);
            let cell = current.locate(player.pos, None, world);
            let (mut r, mut aloft) = (Run::default(), 0.0);
            for k in 0..(seconds / DT) as usize {
                let mut senses = Senses::new(world, current, player, cell);
                senses.targets.extend_from_slice(others);
                senses.me = Some(Who::Creature(Entity::from_raw_u32(99).unwrap()));
                let out = brain.think(&mut senses, &cfg, &mut rng, DT);
                aloft = if brain.body.grounded || brain.body.mode == MoveMode::Fly { 0.0 } else { aloft + DT };
                r.aloft = r.aloft.max(aloft);
                r.off = r.off.max(off_the_ground(world, brain));
                r.at_edge |= brain.at_edge;
                if brain.body.mode == MoveMode::Walk && brain.body.grounded {
                    r.tilted = r.tilted.max(brain.body.up().angle_between(world.pull.up(brain.body.pos)));
                }
                if done(brain, &out) {
                    r.took = Some(k as f32 * DT);
                    break;
                }
            }
            r
        }

        /// A blow (or a ram) landed on the player.
        fn hit_the_player(out: &Outcome) -> bool {
            matches!(out.attack, Some(Attack::Melee { who: Who::Player, .. } | Attack::Ram { who: Who::Player, .. }))
        }

        #[test]
        fn a_creature_got_under_a_planetoids_ground_is_as_one_fallen_off_the_world() {
            // Nothing falls off the bottom of a world of planetoids; but one
            // that's got inside a ball (pulled to its middle, with no way
            // out) is put back where it appeared, upright there, or killed,
            // or left, as the settings have it for those off the world. One
            // standing on the ground is left alone whatever they say.
            let (current, mut world) = ball(16.0);
            let at = on_ball(16.0, Vec3::new(1.0, 0.3, -0.2));
            let player = player_on(&world, on_ball(16.0, Vec3::NEG_X));
            let cfg = EnemySettings::default();
            for oob in OutOfBounds::ALL {
                for inside in [false, true] {
                    let mut b = standing_at(&world, Species::Walker, at, Vec3::Y, Side::Enemy);
                    let home = b.body.pos;
                    if inside {
                        b.body.pos = at * 0.5;
                    }
                    let mut senses = Senses::new(&mut world, &current, &player, None);
                    senses.out_of_bounds = oob;
                    b.think(&mut senses, &cfg, &mut Rng::new(5), DT);
                    let back = b.body.pos.distance(home) < 0.5 && b.body.up().angle_between(world.pull.up(home)) < 0.01;
                    let want = match oob {
                        _ if !inside => (true, true),
                        OutOfBounds::Warp => (true, true),
                        OutOfBounds::Kill => (false, false),
                        OutOfBounds::Nothing => (false, true),
                    };
                    assert_eq!((back, b.alive()), want, "{oob:?}, inside {inside}: at {}, alive {}", b.body.pos, b.alive());
                }
            }
        }

        #[test]
        fn on_a_ball_a_walker_goes_round_it_after_someone_a_quarter_of_the_way_round() {
            // On a ball 16 m round, from well up its side to someone a
            // quarter of the way round from there (out of sight below the
            // horizon): it goes round by its way over the ball's nodes, on
            // its feet all the way, upright, never taking the ball curving
            // away ahead of it for a drop, and hits them.
            let r = 16.0;
            let (current, mut world) = ball(r);
            let from = Vec3::new(0.3, 1.0, -0.5).normalize();
            let to = from.cross(Vec3::X).normalize();
            let player = player_on(&world, on_ball(r, to));
            let mut b = standing_at(&world, Species::Walker, on_ball(r, from), Vec3::X, Side::Enemy);
            b.alert(Who::Player);
            let run = run(&current, &mut world, &mut b, &player, &[], 30.0, |_, out| hit_the_player(out));
            let took = run.took.unwrap_or_else(|| panic!("never got to them: at {} ({:?})", b.body.pos, run));
            // (A quarter of the way round at its pace, give or take.)
            assert!(took < (r * FRAC_PI_2) / EnemySettings::default().speed(Species::Walker) * 1.6, "took {took:.1} s: {run:?}");
            assert!(run.aloft < 0.3 && run.off < 0.3 && !run.at_edge && run.tilted < 0.05, "{run:?}");
        }

        #[test]
        fn on_a_small_ball_a_walker_wandering_never_takes_the_curve_for_a_drop() {
            // A ball 7 m round, the ground curving away fast: wandering over
            // it from node to node, it's never held back at an "edge", never
            // off its feet, and gets well round it.
            let r = 7.0;
            let (current, mut world) = ball(r);
            let player = player_on(&world, on_ball(r, Vec3::NEG_Y));
            let start = on_ball(r, Vec3::new(0.2, 1.0, 0.1));
            let mut b = standing_at(&world, Species::Walker, start, Vec3::Z, Side::Ally);
            b.side = Side::Enemy;
            let (mut furthest, mut moved) = (0.0f32, 0.0);
            let mut last = b.body.pos;
            let run = run(&current, &mut world, &mut b, &player, &[], 40.0, |b, _| {
                furthest = furthest.max(b.body.pos.angle_between(start));
                moved += b.body.pos.distance(last);
                last = b.body.pos;
                false
            });
            assert!(!run.at_edge && run.aloft < 0.3 && run.off < 0.3, "{run:?}");
            assert!(furthest > 1.0 && moved > 20.0, "only got {furthest} rad round, {moved} m in all");
        }

        #[test]
        fn walkers_follow_their_route_along_a_beam_to_the_next_planetoid() {
            // Two balls 12 m round and the beam between them: from the far
            // side of the first (out of sight), after someone on the far side
            // of the second; along the beam, off it onto the second, round to
            // them.
            for seed in 0..3 {
                let (current, mut world) = planetoids(PlanetoidSettings { gap: 10.0, ..smooth(2, 12.0) }, seed);
                let masses = world.pull.masses().to_vec();
                let (a, b) = (masses[0], masses[1]);
                let along = (b.at - a.at).normalize();
                let side = along.any_orthonormal_vector();
                let there = b.at + (side - along).normalize() * b.radius;
                let player = player_on(&world, there);
                let mut w = standing_at(&world, Species::Walker, a.at + (side - along).normalize() * a.radius, side, Side::Enemy);
                w.alert(Who::Player);
                let run = run(&current, &mut world, &mut w, &player, &[], 60.0, |_, out| hit_the_player(out));
                assert!(run.took.is_some(), "seed {seed}: never got there: at {} ({run:?})", w.body.pos);
                assert!(world.pull.at(w.body.pos).mass == Some(1) && run.aloft < 0.5 && run.off < 0.6, "seed {seed}: {run:?}");
            }
        }

        #[test]
        fn inside_a_hollow_sphere_a_walker_walks_the_wall_after_someone() {
            // Stood on the inside of a shell 40 m round, after someone 60°
            // further round it, up its wall: round there on its feet,
            // upright on the curve of it, and hits them.
            let s = PlanetoidSettings { shell: Shell::Sphere, shell_radius: 40.0, shell_bumps: 0.0, bridges: false, ..smooth(1, 8.0) };
            let (current, mut world) = planetoids(s, 0);
            let at = |a: f32| Vec3::new(a.sin(), -a.cos(), 0.0) * 40.0;
            let player = player_on(&world, at(1.05));
            let mut b = standing_at(&world, Species::Walker, at(0.0), Vec3::X, Side::Enemy);
            b.alert(Who::Player);
            let run = run(&current, &mut world, &mut b, &player, &[], 40.0, |_, out| hit_the_player(out));
            assert!(run.took.is_some(), "never got there: at {} ({run:?})", b.body.pos);
            assert!(run.aloft < 0.3 && run.off < 0.3 && !run.at_edge && run.tilted < 0.05, "{run:?}");
        }

        #[test]
        fn a_fly_keeps_its_height_over_a_ball_going_round_it() {
            // Wandering over a ball 12 m round, and then after someone on
            // the far side of it: always a little over the ground (as high
            // as it hovers over its way, and a few metres more), never down
            // on it nor off into space; and it gets to them.
            let r = 12.0;
            let (current, mut world) = ball(r);
            let player = player_on(&world, on_ball(r, Vec3::NEG_Y));
            let start = on_ball(r, Vec3::Y) + Vec3::Y * 1.5;
            let mut b = Brain::new(Species::Fly, start, 1.0, &mut Rng::new(5));
            let field = world.pull.clone();
            // (How low and high over the ground, and how far round.)
            let mut seen = (f32::INFINITY, 0.0f32, 0.0f32);
            let watch = |b: &Brain, (low, high, round): &mut (f32, f32, f32)| {
                let h = field.height(b.body.pos);
                (*low, *high, *round) = (low.min(h), high.max(h), round.max(b.body.pos.angle_between(Vec3::Y)));
            };
            // (Far off from them: out of hearing.)
            let mut away = player_on(&world, on_ball(r, Vec3::NEG_Y));
            away.pos += Vec3::NEG_Y * 200.0;
            let mut rng = Rng::new(3);
            for _ in 0..(20.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &away, None);
                b.think(&mut senses, &EnemySettings::default(), &mut rng, DT);
                watch(&b, &mut seen);
            }
            let (low, high, round) = seen;
            assert!(low > 0.4 && high < 7.0 && round > 0.8, "wandering: from {low} to {high} m over the ground, {round} rad round");
            b.alert(Who::Player);
            let run = run(&current, &mut world, &mut b, &player, &[], 30.0, |b, out| {
                watch(b, &mut seen);
                hit_the_player(out)
            });
            let (low, high, _) = seen;
            assert!(run.took.is_some() && low > 0.4 && high < 8.0, "after them: from {low} to {high} m over the ground ({run:?}), at {}", b.body.pos);
        }

        /// Where a glob (or anything falling as hard as `gravity` does on
        /// level ground) sent from `from` at `vel` first meets `world`, flying
        /// as a glob does, by the pull ([`crate::explosives`]).
        fn comes_down(world: &mut CollisionWorld, from: Vec3, vel: Vec3, gravity: f32) -> Vec3 {
            let (mut p, mut v) = (from, vel);
            for _ in 0..(8.0 / DT) as usize {
                v += crate::effects::pulled(&world.pull, p, gravity) * DT;
                if let Some(hit) = world.ray(p, p + v * DT) {
                    return p + v * DT * hit.t;
                }
                p += v * DT;
            }
            panic!("never came down: at {p}");
        }

        #[test]
        fn a_spitters_glob_comes_down_where_its_aimed_on_the_side_of_a_ball() {
            // On the side of a ball 14 m round, at someone 6 m to 16 m round
            // it (standing still, in plain view or over the horizon): the
            // glob's lobbed high and comes down at their feet.
            let r = 14.0;
            let (current, mut world) = ball(r);
            let from = Vec3::new(1.0, 0.2, 0.3).normalize();
            for far in [6.0, 10.0, 16.0] {
                let way = from.cross(Vec3::Y).normalize();
                let to = Quat::from_axis_angle(way, far / r) * from;
                let player = player_on(&world, on_ball(r, to));
                let mut b = standing_at(&world, Species::Spitter, on_ball(r, from), to - from, Side::Enemy);
                b.alert(Who::Player);
                let mut shot = None;
                run(&current, &mut world, &mut b, &player, &[], 6.0, |_, out| {
                    shot = match out.attack {
                        Some(Attack::Shell { kind: ShellKind::Glob, from, vel, .. }) => Some((from, vel)),
                        _ => None,
                    };
                    shot.is_some()
                });
                let (at, vel) = shot.unwrap_or_else(|| panic!("{far} m round: never spat"));
                let landed = comes_down(&mut world, at, vel, explosives::GLOB.0);
                let feet = on_ball(r, to);
                // (Aimed within half a metre of them either way, seen; two,
                // not.)
                assert!(landed.distance(feet) < 3.3, "{far} m round: came down {} m from their feet, at {landed}", landed.distance(feet));
            }
        }

        #[test]
        fn lobs_come_down_where_theyre_aimed_round_a_ball() {
            // From a little over the side of a ball 14 m round (as high as a
            // spitter's mouth, a walker's hands with a bomber over its head),
            // at ground 3 m to 24 m round it, in as long as a spitter's glob
            // or a thrown bomber takes: down near it, falling by the pull all
            // the way.
            let r = 14.0;
            let (_, mut world) = ball(r);
            let start = Vec3::new(0.2, 0.4, 1.0).normalize();
            for (high, gravity) in [(1.45, explosives::GLOB.0), (2.0, gee())] {
                for far in [3.0, 6.0, 10.0, 16.0, 24.0] {
                    let way = start.cross(Vec3::Y).normalize();
                    // (The ground as it's made there, not the smooth ball.)
                    let out = Quat::from_axis_angle(way, far / r) * start;
                    let to = world.ray(out * (r + 2.0), out * (r - 2.0)).map(|hit| out * (r + 2.0 - 4.0 * hit.t)).expect("ground");
                    let from = on_ball(r, start) + start * high;
                    let time = if gravity == gee() { (far * BOMB_FLIGHT.0).clamp(BOMB_FLIGHT.1, BOMB_FLIGHT.2) } else { (far / LOB.0).clamp(LOB.1, LOB.2) };
                    let vel = lob_in(&world, from, to, gravity, time);
                    let landed = comes_down(&mut world, from, vel, gravity);
                    assert!(landed.distance(to) < 0.15, "falling at {gravity}, {far} m round: came down {} m off", landed.distance(to));
                }
            }
        }

        #[test]
        fn a_hoppers_leap_comes_down_on_what_its_after_on_the_side_of_a_ball() {
            // On the side of a ball 14 m round, at someone 4 m to 8 m round
            // it: it crouches, leaps (its body flying by the pull) and comes
            // down on them.
            let r = 14.0;
            let (current, mut world) = ball(r);
            let from = Vec3::new(-0.4, 0.1, 1.0).normalize();
            for far in [4.0, 6.0, 8.0] {
                let way = from.cross(Vec3::X).normalize();
                let to = Quat::from_axis_angle(way, far / r) * from;
                let player = player_on(&world, on_ball(r, to));
                let mut b = standing_at(&world, Species::Hopper, on_ball(r, from), to - from, Side::Enemy);
                b.alert(Who::Player);
                let (mut leapt, mut nearest) = (false, f32::INFINITY);
                let run = run(&current, &mut world, &mut b, &player, &[], 4.0, |b, out| {
                    leapt |= b.act == Act::Leap;
                    if leapt {
                        nearest = nearest.min(b.body.pos.distance(player.pos));
                    }
                    hit_the_player(out)
                });
                assert!(leapt && run.took.is_some(), "{far} m round: came no nearer than {nearest} m ({run:?})");
            }
        }

        #[test]
        fn a_centipede_crawls_round_a_ball_after_someone_its_segments_on_the_ground() {
            // On a ball 12 m round, after someone a quarter of the way round:
            // over the ground to them, its head and every segment down on it
            // all the way, its body's frame upright where its head is.
            let r = 12.0;
            let (current, mut world) = ball(r);
            let from = Vec3::new(0.0, 1.0, 0.4).normalize();
            let to = from.cross(Vec3::Z).normalize();
            let player = player_on(&world, on_ball(r, to));
            let mut c = standing_at(&world, Species::Centipede, on_ball(r, from), Vec3::X, Side::Enemy);
            c.alert(Who::Player);
            let (mut off, mut tilted) = (0.0f32, 0.0f32);
            let field = world.pull.clone();
            let run = run(&current, &mut world, &mut c, &player, &[], 30.0, |c, out| {
                for s in &c.segments {
                    off = off.max((field.height(s.pos) - SEGMENT).abs());
                }
                tilted = tilted.max(c.body.up().angle_between(field.up(c.head_point())));
                hit_the_player(out)
            });
            assert!(run.took.is_some(), "never got there: head at {} ({run:?})", c.head_point());
            assert!(off < 0.25 && tilted < 0.02 && c.up.dot(c.body.up()) > 0.95, "a segment {off} m off the ground, its frame {tilted} rad off");
        }

        #[test]
        fn every_kind_that_fights_gets_at_someone_round_a_ball() {
            // On a ball 16 m round, each kind after someone 7 m round it from
            // where it starts: it gets to them and does what it does (hits,
            // rams, leaps on, blows up by, spits at, shoots or throws at
            // them), keeping to the ground as it goes (but for leaping).
            let r = 16.0;
            let (current, mut world) = ball(r);
            let from = Vec3::new(0.5, 1.0, -0.2).normalize();
            let way = from.cross(Vec3::Z).normalize();
            let to = Quat::from_axis_angle(way, 7.0 / r) * from;
            let player = player_on(&world, on_ball(r, to));
            for species in Species::ALL.into_iter().filter(|s| s.fights()) {
                for weapon in [Weapon::Empty, Weapon::Gun, Weapon::Javelin].into_iter().filter(|w| *w == Weapon::Empty || species.can_carry()) {
                    let mut b = standing_at(&world, species, on_ball(r, from), to - from, Side::Enemy).with_weapon(weapon);
                    if species == Species::Fly {
                        b.body.mode = MoveMode::Fly;
                    }
                    b.alert(Who::Player);
                    let run = run(&current, &mut world, &mut b, &player, &[], 25.0, |b, out| {
                        // (A statue only comes when no one's looking.)
                        let attacked = out.attack.is_some_and(|a| !matches!(a, Attack::Recall));
                        attacked && (b.species != Species::Bomber || out.attack.is_some_and(|a| matches!(a, Attack::Burst)))
                    });
                    let label = format!("{species:?} with {weapon:?}");
                    assert!(run.took.is_some(), "{label}: never got at them: at {} ({run:?})", b.body.pos);
                    let leaps = matches!(species, Species::Hopper | Species::Fly | Species::Ghost);
                    assert!(leaps || (run.aloft < 1.0 && run.off < 1.5), "{label}: {run:?}");
                }
            }
        }

        #[test]
        fn wildlife_ambles_about_a_ball_without_drifting_off_it() {
            // Turtles, sheep and pigeons left to themselves on a ball 12 m
            // round for a minute: always on its ground (a pigeon, walking
            // about), never drifting off it, and about it, not stood still.
            let r = 12.0;
            let (current, mut world) = ball(r);
            let mut away = player_on(&world, on_ball(r, Vec3::NEG_Y));
            away.pos += Vec3::NEG_Y * 300.0;
            for species in [Species::Turtle, Species::Sheep, Species::Pigeon] {
                let start = on_ball(r, Vec3::new(0.3, 1.0, 0.0));
                let mut b = standing_at(&world, species, start, Vec3::X, Side::Neutral);
                let (mut moved, mut last) = (0.0, b.body.pos);
                let run = run(&current, &mut world, &mut b, &away, &[], 60.0, |b, _| {
                    moved += b.body.pos.distance(last);
                    last = b.body.pos;
                    false
                });
                assert!(run.aloft < 0.3 && run.off < 0.3 && run.tilted < 0.05 && b.body.mode == MoveMode::Walk, "{species:?}: {run:?}");
                assert!(moved > 4.0, "{species:?}: only went {moved} m");
            }
        }

        #[test]
        fn frightened_pigeons_fly_off_round_a_ball_and_come_down_on_it() {
            // Someone coming fast at a pigeon on a ball 16 m round: it takes
            // off, flies a way round the ball over it, and comes down on
            // its ground again, standing.
            let r = 16.0;
            let (current, mut world) = ball(r);
            let at = on_ball(r, Vec3::new(0.0, 1.0, 0.3));
            let mut b = standing_at(&world, Species::Pigeon, at, Vec3::X, Side::Neutral);
            let mut player = player_on(&world, at + b.body.frame.out(Vec3::X) * 1.5);
            player.vel = b.body.frame.out(Vec3::NEG_X) * 5.0;
            let field = world.pull.clone();
            let (mut flew, mut lowest) = (false, f32::INFINITY);
            let run = run(&current, &mut world, &mut b, &player, &[], 20.0, |b, _| {
                flew |= b.body.mode == MoveMode::Fly;
                if b.body.mode == MoveMode::Fly && b.body.pos.distance(at) > 2.0 {
                    lowest = lowest.min(field.height(b.body.pos));
                }
                flew && b.body.mode == MoveMode::Walk && b.body.grounded
            });
            assert!(flew && run.took.is_some(), "never came down: at {} ({run:?})", b.body.pos);
            assert!(lowest > 0.3, "flew as low as {lowest} m over the ground");
            assert!(b.body.pos.distance(at) > 3.0 && off_the_ground(&world, &b).abs() < 0.3, "came down at {}", b.body.pos);
        }

        #[test]
        fn driven_on_a_ball_a_creature_goes_where_the_keys_say_across_its_ground() {
            // On the side of a ball 12 m round, driven with W, the camera
            // looking the way it faces (its yaw in the creature's frame, as
            // the view's is while driving one): a walker, a sheep and a
            // centipede each go on round the ball the way they faced, over
            // its ground, on it all the way.
            let r = 12.0;
            let (current, mut world) = ball(r);
            let (cfg, mut rng) = (EnemySettings::default(), Rng::new(3));
            let mut away = Player::default();
            away.pos = Vec3::splat(500.0);
            for species in [Species::Walker, Species::Sheep, Species::Centipede] {
                let start = on_ball(r, Vec3::Z);
                let mut b = standing_at(&world, species, start, Vec3::Y, Side::Ally);
                // (Its frame turned about its up, as after going a long way
                // round, its heading in it turned back to face as it did.)
                b.body.frame = Frame(Quat::from_axis_angle(b.body.up(), 1.0) * b.body.frame.0);
                b.body.yaw -= 1.0;
                let c = Pilot { input: MoveInput { dir: Vec2::Y, ..default() }, yaw: b.body.yaw, ..default() };
                let mut off = 0.0f32;
                for _ in 0..(3.0 / DT) as usize {
                    let mut senses = Senses::new(&mut world, &current, &away, None);
                    b.pilot(&mut senses, &cfg, &mut rng, &c, DT);
                    let at = if species == Species::Centipede { b.head_point() } else { b.body.pos };
                    let stands = if species == Species::Centipede { SEGMENT } else { HALF + RADIUS };
                    off = off.max((world.pull.height(at) - stands).abs());
                }
                let at = b.body.pos.normalize();
                // (Up the ball from its side, along it, not off sideways: a
                // sheep, at a sheep's pace.)
                assert!(at.y > 0.25 && at.x.abs() < 0.1 && off < 0.15, "{species:?}: went to {} ({off} off the ground at most)", b.body.pos);
                // Turned from there with the camera a third of a right angle
                // to its left: it goes that way.
                let (from, f) = (b.body.pos, b.body.frame);
                let c = Pilot { yaw: b.body.yaw + 0.5, ..c };
                for _ in 0..(1.5 / DT) as usize {
                    let mut senses = Senses::new(&mut world, &current, &away, None);
                    b.pilot(&mut senses, &cfg, &mut rng, &c, DT);
                }
                let (went, want) = (f.flat(b.body.pos - from).normalize(), f.facing(c.yaw));
                assert!(went.dot(want) > 0.9, "{species:?}: went along {went}, not {want}");
            }
        }

        #[test]
        fn round_a_ball_a_way_point_under_the_far_side_isnt_reached_from_over_it() {
            // On top of a ball 3 m round, its way's next point right under
            // it on the far side: across its own ground that's no way off,
            // but it's not there.
            let r = 3.0;
            let (_, world) = ball(r);
            let mut b = standing_at(&world, Species::Walker, on_ball(r, Vec3::new(0.0, 1.0, 0.1)), Vec3::X, Side::Enemy);
            let under = on_ball(r, Vec3::new(0.0, -1.0, -0.1)) + Vec3::NEG_Y * 0.3;
            (b.route, b.next) = (Route::from(vec![under]), 0);
            assert_eq!(b.next_point(), Some(under));
            // Over a point near it, it is.
            let near = on_ball(r, Vec3::new(0.0, 1.0, 0.1)) * 1.1;
            (b.route, b.next) = (Route::from(vec![near, under]), 0);
            assert_eq!((b.next_point(), b.next), (Some(under), 1));
        }

        #[test]
        fn round_a_ball_there_is_ground_on_the_way_over_it_but_none_across_a_gap() {
            // Two balls 12 m round, 6 m apart, no beam between: from the top
            // of the first, ground all the way over it to someone 6 m round
            // it (the curve away is no drop), but none to someone on the
            // near side of the other, across the gap.
            let (_, mut world) = planetoids(PlanetoidSettings { gap: 6.0, bridges: false, ..smooth(2, 12.0) }, 1);
            let masses = world.pull.masses().to_vec();
            let (a, b) = (masses[0], masses[1]);
            let along = (b.at - a.at).normalize();
            let side = along.any_orthonormal_vector();
            let from = a.at + (along + side).normalize() * a.radius;
            let w = standing_at(&world, Species::Walker, from, along, Side::Enemy);
            let round = a.at + Quat::from_axis_angle(side.cross(along).normalize(), -6.0 / a.radius) * (from - a.at) + (from - a.at).normalize() * (HALF + RADIUS);
            assert!(w.ground_toward(&mut world, round), "no ground on the way to {round} over the ball");
            let over = b.at - along * (b.radius - 0.1) + side * 2.0 + (-along) * (HALF + RADIUS);
            assert!(!w.ground_toward(&mut world, over), "ground across the gap to {over}");
        }

        #[test]
        fn creatures_on_a_ball_keep_apart_across_its_ground() {
            // Two walkers pressed together on the side of a ball, one a
            // little above the other in the world's axes: pushed apart
            // across the ground there, neither into it nor off it; and out
            // of the player's way likewise.
            let up = Vec3::new(1.0, 0.2, 0.0).normalize();
            let at = up * 16.85;
            let across = up.cross(Vec3::Z).normalize();
            let bodies = [(at, up), (at + across * 0.2, up)];
            let moves = keep_apart_round(&bodies, (at - across * 0.3, up));
            for (k, m) in moves.iter().enumerate() {
                assert!(m.length() > 0.05 && m.dot(up).abs() < 1e-4, "{k}: pushed {m}");
            }
            assert!(moves[1].dot(across) > 0.0 && moves[0].dot(across) > 0.0, "{moves:?}");
            // Right on top of each other, they still go apart.
            let moves = keep_apart_round(&[(at, up), (at, up)], (Vec3::ZERO, Vec3::Y));
            assert!(moves[0].dot(moves[1]) < 0.0 && moves[0].length() > 0.3, "{moves:?}");
            // Far round the ball from each other, nothing.
            assert_eq!(keep_apart_round(&[(at, up), (-at, -up)], (Vec3::ZERO, Vec3::Y)), vec![Vec3::ZERO; 2]);
        }

        #[test]
        fn creatures_on_planetoids_think_fight_and_are_drawn_standing_along_their_up() {
            // A world of planetoids populated as the game does it, enemies
            // and all, everyone thinking (the player standing at the start,
            // to be gone after), their attacks carried out and their
            // pictures shown, for five seconds: each one drawn standing in
            // its body's frame (in its entity's turn), its picture standing
            // along its up and turned about it to the camera (a fly's
            // facing it).
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, TransformPlugin, AssetPlugin::default()))
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>()
                .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(DT)));
            let (current, world) = planetoids(PlanetoidSettings { count: 4, ..default() }, 6);
            let start = current.cell_eye(current.start());
            let mut me = Player::default();
            me.frame.snap(world.pull.up(start));
            me.place(start, me.frame.out(Vec3::NEG_Z));
            let assets = CreatureAssets {
                quad: vec![Handle::default(); Species::COUNT],
                looks: vec![vec![vec![Handle::default(); 8]; Species::COUNT]; COLORS.len()],
                segment: vec![std::array::from_fn(|_| Handle::default()); COLORS.len()],
                buzz: [Handle::default(), Handle::default()],
                pieces: Vec::new(),
                drawn: Vec::new(),
                segment_drawn: Vec::new(),
            };
            let camera = Transform::from_translation(me.eye()).with_rotation(me.look_rotation());
            app.world_mut().spawn((MainCamera, camera));
            // (And two sheep put down on the same spot by the start, to be
            // kept apart across the ground.)
            let pair = {
                let (pos, f) = (me.pos + me.frame.out(Vec3::new(4.0, 0.0, 0.0)), me.frame);
                let w = app.world_mut();
                let mut rng = Rng::new(4);
                let assets = CreatureAssets {
                    quad: vec![Handle::default(); Species::COUNT],
                    looks: vec![vec![vec![Handle::default(); 8]; Species::COUNT]; COLORS.len()],
                    segment: vec![std::array::from_fn(|_| Handle::default()); COLORS.len()],
                    buzz: [Handle::default(), Handle::default()],
                    pieces: Vec::new(),
                    drawn: Vec::new(),
                    segment_drawn: Vec::new(),
                };
                let mut commands = w.commands();
                let mut put = || spawn(&mut commands, &assets, crate::spawn::standing(Brain::new(Species::Sheep, pos, 1.0, &mut Rng::new(4)), f), &mut rng);
                let pair = [put(), put()];
                w.flush();
                pair
            };
            app.insert_resource(GameState { menu_open: false, ..default() })
                .insert_resource(EnemySettings { generate_enemies: true, ..default() })
                .insert_resource(current)
                .insert_resource(CellTracker::default())
                .insert_resource(world)
                .insert_resource(me)
                .insert_resource(CreatureRng(Rng::new(3)))
                .insert_resource(assets)
                .insert_resource(Attacks::default())
                .insert_resource(Sfx::default())
                .insert_resource(PlayerSettings::default())
                .insert_resource(crate::possess::Possession::default())
                .insert_resource(Props::default())
                .insert_resource(crate::combat::Combat::default())
                .insert_resource(Effects::default())
                .insert_resource(Blasts::default())
                .insert_resource(Gibs::default())
                .add_systems(Startup, populate)
                .add_systems(Update, (think, attack, animate).chain());
            app.update();
            let at = |app: &App, e: Entity| app.world().get::<Creature>(e).map(|c| (c.brain.body.pos, c.brain.body.up())).expect("a sheep");
            let ((a, up), (b, _)) = (at(&app, pair[0]), at(&app, pair[1]));
            assert!((b - a).reject_from(up).length() > 0.5 && (b - a).dot(up).abs() < 0.05, "the sheep {} apart across the ground, {} up", (b - a).reject_from(up).length(), (b - a).dot(up));
            for _ in 0..(5.0 / DT) as usize {
                app.update();
            }
            let w = app.world_mut();
            let field = w.resource::<CollisionWorld>().pull.clone();
            let camera = w.query_filtered::<&Transform, With<MainCamera>>().single(w).expect("the camera").rotation;
            let mut creatures = w.query::<(&Creature, &Transform)>();
            let sprites: Vec<(Entity, Transform)> = w.query_filtered::<(Entity, &Transform), With<CreatureSprite>>().iter(w).map(|(e, t)| (e, *t)).collect();
            let mut seen = 0;
            for (c, tf) in creatures.iter(w) {
                let b = &c.brain;
                if !b.alive() || b.limp {
                    continue;
                }
                seen += 1;
                let label = format!("a {:?} at {}", b.species, b.body.pos);
                // (One far off is drawn on its way to where its body is.)
                let drawn = tf.translation == b.body.pos || (c.far && tf.translation.distance(b.body.pos) < 0.5);
                assert!(tf.rotation == b.body.frame.0 && drawn, "{label}: its entity's at {} turned {}", tf.translation, tf.rotation);
                let most = if b.body.mode == MoveMode::Fly { 0.2 } else { 0.06 };
                assert!(b.body.up().angle_between(field.up(b.body.pos)) < most, "{label}: tilted, up {}", b.body.up());
                let Some((_, picture)) = c.sprites.first().and_then(|s| sprites.iter().find(|(e, _)| e == s)) else { continue };
                let drawn = tf.rotation * picture.rotation;
                if b.species.facing() == Way::Face && b.species != Species::Centipede {
                    assert!(drawn.angle_between(camera) < 1e-3, "{label}: its picture doesn't face the camera");
                } else if b.species != Species::Centipede {
                    assert!((drawn * Vec3::Y).angle_between(b.body.up()) < 1e-3, "{label}: its picture stands along {}", drawn * Vec3::Y);
                    let facing = b.body.frame.flat(drawn * Vec3::Z).normalize();
                    let towards = b.body.frame.flat(camera * Vec3::Z).normalize_or(facing);
                    assert!(facing.angle_between(towards) < 1e-2, "{label}: its picture faces {facing}, not {towards}");
                }
            }
            assert!(seen > 20, "only {seen} about");
        }

        /// The creatures a new world of planetoids is populated with (all
        /// of each kind there can be), as they're put down (each checked to
        /// be drawn standing in its body's frame).
        fn populated(s: PlanetoidSettings, seed: u64) -> Vec<Brain> {
            use bevy::ecs::system::RunSystemOnce;
            let (current, _) = planetoids(s, seed);
            let mut w = World::new();
            let assets = CreatureAssets {
                quad: vec![Handle::default(); Species::COUNT],
                looks: vec![vec![vec![Handle::default(); 8]; Species::COUNT]; COLORS.len()],
                segment: vec![std::array::from_fn(|_| Handle::default()); COLORS.len()],
                buzz: [Handle::default(), Handle::default()],
                pieces: Vec::new(),
                drawn: Vec::new(),
                segment_drawn: Vec::new(),
            };
            w.insert_resource(current);
            w.insert_resource(EnemySettings { generate_enemies: true, ..default() });
            w.insert_resource(assets);
            w.insert_resource(CreatureRng(Rng::new(1)));
            w.run_system_once(populate).unwrap();
            let mut q = w.query::<(&mut Creature, &Transform)>();
            let mut brains = Vec::new();
            for (mut c, tf) in q.iter_mut(&mut w) {
                assert_eq!(tf.rotation, c.brain.body.frame.0, "{:?} not drawn standing in its frame", c.brain.species);
                let blank = Brain::new(Species::Turtle, Vec3::ZERO, 1.0, &mut Rng::new(1));
                brains.push(std::mem::replace(&mut c.brain, blank));
            }
            brains
        }

        #[test]
        fn a_world_of_planetoids_is_populated_with_creatures_standing_on_its_ground() {
            // As the game makes one (bumps, trees, blocks and all), with
            // enemies and wildlife: every one of them upright where it's
            // put, on the ground (flies a little over it), a centipede's
            // segments on it; and left to think a while (the player far
            // off), they stay on it, upright.
            for (shell, seed) in [(Shell::None, 3), (Shell::Sphere, 4)] {
                let s = PlanetoidSettings { count: 5, shell, shell_radius: 70.0, ..default() };
                let (current, mut world) = planetoids(s.clone(), seed);
                let mut brains = populated(s, seed);
                assert!(brains.len() > 30, "only {}", brains.len());
                // (How far down to the ground from `at`, along `up`.)
                let down = |world: &mut CollisionWorld, at: Vec3, up: Vec3| world.ray(at + up * 0.5, at - up * 9.5).map_or(f32::INFINITY, |h| h.t * 10.0 - 0.5);
                let check = |world: &mut CollisionWorld, b: &Brain, when: &str| {
                    let up = world.pull.up(b.body.pos);
                    let label = format!("{shell:?}, {when}: a {:?} at {}", b.species, b.body.pos);
                    let most = if b.body.mode == MoveMode::Fly { 0.15 } else { 0.05 };
                    assert!(b.body.up().angle_between(up) < most, "{label} tilted, up {} not {up}", b.body.up());
                    // (A fly may be over a gap between planetoids, going
                    // from one to another: how high over the nearest.)
                    let h = if b.species == Species::Fly { world.pull.height(b.body.pos) } else { down(world, b.body.pos, b.body.up()) };
                    let (lo, hi) = match b.species {
                        Species::Fly => (0.3, 12.0),
                        Species::Centipede => (HALF + RADIUS - 0.2, HALF + RADIUS + 0.2),
                        // (Put down a little aside, over hills as over level
                        // ground, a little over or under it to find its feet.)
                        _ if when == "put down" => (HALF + RADIUS - 0.3, HALF + RADIUS + 0.3),
                        _ if b.body.grounded => (HALF + RADIUS - 0.1, HALF + RADIUS + 0.1),
                        _ => (0.0, 5.0),
                    };
                    assert!(h > lo && h < hi, "{label} {h} m over the ground");
                    for s in &b.segments {
                        let h = down(world, s.pos, s.up);
                        assert!((h - SEGMENT).abs() < 0.15, "{label}: a segment at {} {h} m off what it's on", s.pos);
                    }
                };
                for b in &brains {
                    check(&mut world, b, "put down");
                }
                let mut away = Player::default();
                away.pos = Vec3::splat(5000.0);
                let mut rng = Rng::new(2);
                for _ in 0..(8.0 / DT) as usize {
                    for b in &mut brains {
                        let mut senses = Senses::new(&mut world, &current, &away, None);
                        b.think(&mut senses, &EnemySettings::default(), &mut rng, DT);
                    }
                }
                for b in &brains {
                    check(&mut world, b, "after 8 s");
                }
            }
        }
    }

    mod through_warps {
        use super::*;
        use crate::procedural::warp::{Gate, facing};

        /// An end stood like a door 5 m north of the middle, its front facing
        /// south (towards a walker there); its twin 30 m east of the middle,
        /// its front facing east. Both as big as a doorway.
        const A: Vec3 = Vec3::new(0.0, 1.1, -5.0);
        const B: Vec3 = Vec3::new(30.0, 1.1, 0.0);
        const DOOR: Vec2 = Vec2::new(0.7, 1.1);

        /// Two ends stood like doors at `a` and `b`, `half` as big each way,
        /// their fronts facing `fa` and `fb`; the first open, or not (the
        /// second end of a one-way pair).
        fn pair(a: Vec3, fa: Vec3, b: Vec3, fb: Vec3, half: Vec2, open: bool) -> Warps {
            let end = |at: Vec3, front: Vec3, id: u64| Gate { id, ..Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), half) };
            Warps::with_pairs(&[(Gate { open, ..end(a, fa, 1) }, end(b, fb, 2))])
        }

        /// In at `A` from the south, out of `B` going east.
        fn doorway() -> Warps {
            pair(A, Vec3::Z, B, Vec3::X, DOOR, true)
        }

        /// A walker standing at `at` (across: on the floor), facing north.
        fn walker_at(at: Vec3, weapon: Weapon) -> Brain {
            let mut b = Brain::new(Species::Walker, Vec3::new(at.x, HALF + RADIUS, at.z), 1.0, &mut Rng::new(1)).with_weapon(weapon);
            b.body.yaw = 0.0;
            b
        }

        /// The floor 400 m across, `walls` on it (blocks, from one corner to
        /// the other), and `warps`.
        fn floor_with(walls: &[(Vec3, Vec3)], warps: Warps) -> CollisionWorld {
            let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
            let (a, b, c, d) = (at(-200.0, -200.0), at(200.0, -200.0), at(200.0, 200.0), at(-200.0, 200.0));
            let mut tris = vec![[a, c, b], [a, d, c]];
            for (lo, hi) in walls {
                tris.extend(block(*lo, *hi));
            }
            let mut world = CollisionWorld::new(tris, 2.0);
            world.warps = warps;
            world
        }

        #[test]
        fn a_walker_sees_the_player_through_a_warp_only_when_the_way_through_is_open_and_clear() {
            // The player 6 m out of the far end's front, 36 m off to the
            // walker's side: seen through the near one, 11 m off that way.
            let player = player_at(B + Vec3::X * 6.0);
            let (current, _) = maze_world(false, 2);
            let noticed = |world: &mut CollisionWorld| {
                let b = walker_at(Vec3::ZERO, Weapon::Empty);
                let mut senses = Senses::new(world, &current, &player, None);
                b.notice(&mut senses, &EnemySettings::default()).map(|(t, seen)| (t.who, seen.and_then(|s| s.via), seen.map_or(0.0, |s| s.dist)))
            };
            let seen = noticed(&mut floor_with(&[], doorway()));
            assert!(seen.is_some_and(|(who, via, dist)| who == Who::Player && via == Some(0) && (dist - 11.0).abs() < 0.1), "{seen:?}");
            // Not with the far end turned to face away (the player's behind
            // it), nor with a wall across the way to the near end or out of
            // the far one, nor with the near end closed (a one-way pair's
            // second end), nor with no warps at all.
            let near_wall = (Vec3::new(-3.0, 0.0, -2.6), Vec3::new(3.0, 3.0, -2.2));
            let far_wall = (Vec3::new(32.8, 0.0, -3.0), Vec3::new(33.2, 3.0, 3.0));
            let mut worlds = [
                floor_with(&[], pair(A, Vec3::Z, B, Vec3::NEG_X, DOOR, true)),
                floor_with(&[near_wall], doorway()),
                floor_with(&[far_wall], doorway()),
                floor_with(&[], pair(A, Vec3::Z, B, Vec3::X, DOOR, false)),
                floor_with(&[], Warps::default()),
            ];
            for (k, world) in worlds.iter_mut().enumerate() {
                let seen = noticed(world);
                assert!(seen.is_none(), "case {k}: {seen:?}");
            }
            // Thinking, it goes after them, as seen through it.
            let mut world = floor_with(&[], doorway());
            let mut b = walker_at(Vec3::ZERO, Weapon::Empty);
            for _ in 0..20 {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                b.think(&mut senses, &EnemySettings::default(), &mut Rng::new(2), DT);
            }
            assert!(b.hunting() && b.sees && b.seen_through == Some(1) && b.focus.is_some_and(|f| f.z < A.z - 5.0), "{:?} {:?}", b.seen_through, b.focus);
        }

        #[test]
        fn a_walker_isnt_fooled_into_seeing_straight_through_an_open_end() {
            // The player 10 m straight ahead, an end stood across the way
            // halfway (its twin far off, looking out at nothing): what's seen
            // there is what's through it, not the player.
            let player = player_at(Vec3::new(0.0, 0.0, -10.0));
            let sees = |warps: Warps| walker_at(Vec3::ZERO, Weapon::Empty).sight_of(&mut floor_with(&[], warps), player.eye(), 30.0);
            let far = Vec3::new(100.0, 1.1, 100.0);
            assert_eq!(sees(pair(A, Vec3::Z, far, Vec3::X, DOOR, true)), None);
            // Closed, it's as if it weren't there; stood to one side of the
            // way, it's in no one's way; with none, as ever.
            let straight = |seen: Option<Seen>| seen.is_some_and(|s| s.via.is_none() && s.at == player.eye());
            assert!(straight(sees(pair(A, Vec3::Z, far, Vec3::X, DOOR, false))));
            assert!(straight(sees(pair(A + Vec3::X * 3.0, Vec3::Z, far, Vec3::X, DOOR, true))));
            assert!(straight(sees(Warps::default())));
            // Nor does a blow fall on them through it.
            let (current, _) = maze_world(false, 2);
            let mut world = floor_with(&[], pair(A + Vec3::Z * 4.4, Vec3::Z, far, Vec3::X, DOOR, true));
            let near = player_at(Vec3::new(0.0, 0.0, -1.2));
            let mut b = walker_at(Vec3::ZERO, Weapon::Empty);
            b.alert(Who::Player);
            for _ in 0..(1.5 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &near, None);
                let out = b.think(&mut senses, &EnemySettings::default(), &mut Rng::new(2), DT);
                assert!(!melee(&out), "a blow through the end, from {}", b.body.pos);
            }
        }

        #[test]
        fn armed_walkers_shoot_and_throw_at_the_player_through_a_warp() {
            // The player 6 m out of the far end: a gun's shot goes on out of
            // it straight at them; an arrow's arc and a javelin's (the pair
            // keeping down as down) come down on them.
            let (current, _) = maze_world(false, 2);
            let player = player_at(B + Vec3::X * 6.0);
            let hitbox = Hitbox::player(&player);
            for weapon in [Weapon::Gun, Weapon::Bow, Weapon::Javelin] {
                let mut world = floor_with(&[], doorway());
                let mut rng = Rng::new(8);
                let mut b = walker_at(Vec3::ZERO, weapon);
                let mut attack = None;
                for _ in 0..(4.0 / DT) as usize {
                    let mut senses = Senses::new(&mut world, &current, &player, None);
                    if let Some(a) = b.think(&mut senses, &EnemySettings::default(), &mut rng, DT).attack {
                        attack = Some(a);
                        break;
                    }
                }
                assert!(b.body.pos.z > A.z && b.seen_through.is_some(), "{weapon:?}: at {}", b.body.pos);
                let (from, vel, fall) = match attack {
                    Some(Attack::Shot { from, dir, .. }) => {
                        let legs = world.warps.legs(from, from + dir * 60.0);
                        let off = legs.last().dir().angle_between(player.pos - legs.last().from);
                        assert!(legs.len() == 2 && off < SPREAD * 2.0, "{weapon:?}: {} legs, {off:.3} rad off", legs.len());
                        continue;
                    }
                    Some(Attack::Throw { throw, .. }) => (throw.origin, throw.vel, throw.gravity),
                    Some(Attack::Arrow { from, vel, .. }) => (from, vel, crate::bow::FALL),
                    other => panic!("{weapon:?}: {other:?}"),
                };
                // Its arc, finely, followed through the warp.
                let (mut p, mut v, mut nearest, h) = (from, vel, f32::INFINITY, 0.002);
                for _ in 0..3000 {
                    v.y -= fall * h;
                    let mut next = p + v * h;
                    if let Some(pass) = world.warps.pass(p, next) {
                        (next, v) = (pass.landed(next), pass.vel(v));
                    }
                    let (on, body) = closest_segments(p, next, hitbox.a, hitbox.b);
                    nearest = nearest.min(on.distance(body) - hitbox.r);
                    p = next;
                    if p.y < 0.0 {
                        break;
                    }
                }
                assert!(nearest < 1.0, "{weapon:?}: came within {nearest} m");
            }
        }

        #[test]
        fn a_walker_chases_the_player_through_a_doorway_pair_and_comes_out_after_them() {
            let (current, _) = maze_world(false, 2);
            let mut world = floor_with(&[], doorway());
            let player = player_at(B + Vec3::X * 8.0);
            let mut rng = Rng::new(3);
            let mut b = walker_at(Vec3::ZERO, Weapon::Empty);
            let (mut through, mut hit) = (None, false);
            for k in 0..(8.0 / DT) as usize {
                let was = b.body.pos;
                let mut senses = Senses::new(&mut world, &current, &player, None);
                let out = b.think(&mut senses, &EnemySettings::default(), &mut rng, DT);
                if b.body.pos.distance(was) > 5.0 {
                    through = Some(k);
                    // What it keeps of where it's going and how it's got on
                    // is on this side now.
                    let near = |p: &Vec3| p.distance(b.body.pos) < 15.0;
                    assert!(b.route.iter().all(near) && b.progress.distance(b.body.pos) < 4.0 && b.focus.is_none_or(|f| near(&f)), "{:?} {} {:?}", b.route, b.progress, b.focus);
                }
                if melee(&out) {
                    hit = true;
                    break;
                }
            }
            assert!(through.is_some() && hit && b.hunting(), "through at {through:?}, hit {hit}, at {}", b.body.pos);
            assert!(b.body.pos.x > B.x && b.body.pos.distance(player.pos) < 2.5 && b.seen_through.is_none(), "at {}", b.body.pos);
        }

        #[test]
        fn a_walker_goes_into_an_end_on_a_wall_with_nothing_behind_it_but_not_one_that_lets_out_over_a_drop() {
            // The near end flat on a wall at the back edge of the floor, with
            // nothing behind the wall (as on a maze's outer wall); the player
            // seen through it, out of the far end. A step ahead, past the
            // end, is out of the far end: on the floor there, it goes in and
            // out after them, not held at the top of a drop that's behind the
            // wall; with no floor out of the far end, it stays.
            let (current, _) = maze_world(false, 2);
            let player = player_at(B + Vec3::X * 8.0);
            let run = |east: f32| {
                let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
                let (a, b, c, d) = (at(-200.0, -5.45), at(east, -5.45), at(east, 200.0), at(-200.0, 200.0));
                let mut tris = vec![[a, c, b], [a, d, c]];
                tris.extend(block(Vec3::new(-3.0, 0.0, -5.45), Vec3::new(3.0, 3.0, A.z - 0.03)));
                let mut world = CollisionWorld::new(tris, 2.0);
                world.warps = doorway();
                let (mut rng, mut b, mut through) = (Rng::new(3), walker_at(Vec3::ZERO, Weapon::Empty), None);
                for k in 0..(6.0 / DT) as usize {
                    let was = b.body.pos;
                    let mut senses = Senses::new(&mut world, &current, &player, None);
                    b.think(&mut senses, &EnemySettings::default(), &mut rng, DT);
                    if b.body.pos.distance(was) > 5.0 {
                        through = through.or(Some(k as f32 * DT));
                    }
                }
                (through, b.body.pos, b.at_edge)
            };
            let (through, at, _) = run(200.0);
            assert!(through.is_some_and(|t| t < 3.0) && at.x > B.x && at.distance(player.pos) < 2.5, "went through at {through:?} s, got to {at}");
            let (through, at, edge) = run(B.x);
            assert!(through.is_none() && at.z > A.z && at.z < A.z + 1.0 && edge, "went through at {through:?} s, got to {at}, at the edge {edge}");
        }

        #[test]
        fn small_creatures_thrown_into_an_end_on_a_wall_go_through_where_theyre_seen_to_go_in() {
            // The near end flat on a wall 3 m high, its foot on the floor: a
            // turtle (flung) or a bomber (lobbed) thrown in level, all of it
            // through the end's upper part, the middle of a body as tall as
            // the player's in its place (whose top would meet the wall over
            // the end; a bomber's, over the end itself), goes through, comes
            // down out of the far end and stands there. Thrown at the wall
            // beside the end, it bounces off it, this side.
            let (current, _) = maze_world(false, 2);
            let player = player_at(Vec3::new(-40.0, 0.0, 40.0));
            let throw = |species: Species, x: f32, high: f32| {
                let mut world = floor_with(&[(Vec3::new(-3.0, 0.0, A.z - 0.45), Vec3::new(3.0, 3.0, A.z - 0.03))], doorway());
                let mut t = Brain::new(species, Vec3::new(x, high, -2.0), 1.0, &mut Rng::new(1));
                match species {
                    Species::Bomber => (t.lobbed, t.body.vel) = (true, Vec3::new(0.0, 0.0, -11.0)),
                    _ => {
                        t.act = Act::Shell(5.0);
                        t.body.launch(Vec3::new(0.0, 0.0, -11.0));
                    }
                }
                let (mut rng, mut through) = (Rng::new(2), None);
                for _ in 0..(3.0 / DT) as usize {
                    let was = t.body.pos;
                    let mut senses = Senses::new(&mut world, &current, &player, None);
                    t.think(&mut senses, &EnemySettings::default(), &mut rng, DT);
                    if t.body.pos.distance(was) > 5.0 {
                        through = through.or(Some((was, t.body.vel)));
                    }
                }
                (through, t.body.pos, t.body.grounded && !t.lobbed && t.alive())
            };
            // (Its body's middle at the end: the turtle's 0.5 m under the
            // top of it, the bomber's 0.2 m over it.)
            for (species, high, middle) in [(Species::Turtle, 2.77, 1.8), (Species::Bomber, 3.22, 2.2)] {
                let (through, at, standing) = throw(species, 0.0, high);
                let (was, vel) = through.unwrap_or_else(|| panic!("{species:?}: not through, down at {at}"));
                assert!(was.y > middle && vel.x > 10.0 && at.x > B.x + 2.0 && standing && (at.y - (HALF + RADIUS)).abs() < 0.02, "{species:?}: in at {was}, out going {vel}, down at {at}");
                let (through, at, _) = throw(species, 1.6, high);
                assert!(through.is_none() && at.z > A.z, "{species:?}: through at {through:?}, down at {at}");
            }
        }

        #[test]
        fn a_brute_charges_through_a_warp_at_someone_seen_through_it() {
            // 9 m short of the near end, the player 6 m out of the far one:
            // a straight run at them through it, and on out of the far end
            // the way the warp turned it, into them.
            let (current, _) = maze_world(false, 2);
            let mut world = floor_with(&[], doorway());
            let player = player_at(B + Vec3::X * 6.0);
            let mut rng = Rng::new(3);
            let mut b = Brain::new(Species::Brute, Vec3::new(0.0, HALF + RADIUS, 4.0), 1.0, &mut rng);
            b.body.yaw = 0.0;
            for _ in 0..(6.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                if let Some(Attack::Ram { who, throw, .. }) = b.think(&mut senses, &EnemySettings::default(), &mut rng, DT).attack {
                    assert!(who == Who::Player && b.body.pos.x > B.x && throw.x > 0.0, "{who:?} from {}, thrown {throw}", b.body.pos);
                    return;
                }
            }
            panic!("no charge got to them: at {}, {:?}", b.body.pos, b.act);
        }

        #[test]
        fn a_blow_lands_on_someone_standing_just_through_a_warp() {
            // The walker half a metre short of the near end, the player 0.4
            // m out of the far one: 0.9 m off it, through the warp.
            let (current, _) = maze_world(false, 2);
            let mut world = floor_with(&[], doorway());
            let player = player_at(B + Vec3::X * 0.4);
            let mut rng = Rng::new(3);
            let mut b = walker_at(A + Vec3::Z * 0.5, Weapon::Empty);
            for _ in 0..(3.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                if let Some(Attack::Melee { who, .. }) = b.think(&mut senses, &EnemySettings::default(), &mut rng, DT).attack {
                    assert!(who == Who::Player && b.body.pos.z > A.z, "on {who:?} from {}", b.body.pos);
                    return;
                }
            }
            panic!("no blow landed: at {}, hunting {}, seen through {:?}", b.body.pos, b.hunting(), b.seen_through);
        }

        #[test]
        fn a_centipede_crawls_through_a_warp_and_comes_out_whole() {
            // After the player 12 m out of the far end: its head goes
            // through, and each segment after it, those yet to go through
            // following on behind on this side (none strung out between).
            let (current, _) = maze_world(false, 2);
            let mut world = floor_with(&[], doorway());
            let player = player_at(B + Vec3::X * 12.0);
            let mut rng = Rng::new(3);
            let mut c = Brain::new(Species::Centipede, Vec3::new(0.0, HALF + RADIUS, 2.0), 1.0, &mut rng);
            (c.body.yaw, c.ahead) = (0.0, Vec3::NEG_Z);
            c.alert(Who::Player);
            // (This side of the near end, or out of the far one: not on the
            // way between.)
            let near = |p: Vec3| p.x.abs() < 8.0 && p.z > A.z - 0.6 && p.z < 8.0;
            let far = |p: Vec3| p.x > B.x - 0.6 && p.x < B.x + 14.0 && p.z.abs() < 8.0;
            let (mut parted, mut out) = (false, false);
            for _ in 0..(10.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                c.think(&mut senses, &EnemySettings::default(), &mut rng, DT);
                for s in &c.segments {
                    assert!(s.pos.y < 0.8 && (near(s.pos) || far(s.pos)), "a segment at {}", s.pos);
                }
                for w in c.segments.windows(2) {
                    let d = w[0].pos.distance(w[1].pos);
                    assert!(d < SPACING * 1.6 || (far(w[0].pos) && near(w[1].pos)), "segments {d} m apart, at {} and {}", w[0].pos, w[1].pos);
                }
                parted |= far(c.segments[0].pos) && c.segments.last().is_some_and(|s| near(s.pos));
                if parted && c.segments.iter().all(|s| far(s.pos)) {
                    out = true;
                    break;
                }
            }
            assert!(parted && out && c.segments.len() == LENGTH, "parted {parted}, out {out}: head at {}", c.segments[0].pos);
        }

        #[test]
        fn a_centipede_comes_out_onto_the_floor_where_its_higher_against_the_far_end() {
            // The near end hung with its foot 0.45 m over the floor, the far
            // one stood on it: what crawls in along the floor comes out, by
            // the map, that far under the floor there. It's put on it: not
            // left under it to fall out of the world.
            let (current, _) = maze_world(false, 2);
            let mut world = floor_with(&[], pair(A + Vec3::Y * 0.45, Vec3::Z, B, Vec3::X, DOOR, true));
            let player = player_at(B + Vec3::X * 12.0);
            let mut rng = Rng::new(3);
            let mut c = Brain::new(Species::Centipede, Vec3::new(0.0, HALF + RADIUS, 2.0), 1.0, &mut rng);
            (c.body.yaw, c.ahead) = (0.0, Vec3::NEG_Z);
            c.alert(Who::Player);
            let far = |p: Vec3| p.x > B.x - 0.6 && p.x < B.x + 14.0 && p.z.abs() < 8.0;
            let mut out = false;
            for _ in 0..(10.0 / DT) as usize {
                let mut senses = Senses::new(&mut world, &current, &player, None);
                c.think(&mut senses, &EnemySettings::default(), &mut rng, DT);
                assert!(!c.falling && c.segments.iter().all(|s| s.pos.y > 0.0 && s.pos.y < 0.8), "falling {}, segments at {:?}", c.falling, c.segments.iter().map(|s| s.pos).collect::<Vec<_>>());
                if c.segments.iter().all(|s| far(s.pos)) {
                    out = true;
                    break;
                }
            }
            assert!(out && (c.body.pos.y - (HALF + RADIUS)).abs() < 0.05, "out {out}: its middle at {}", c.body.pos);
        }

        /// A field, a procedural world (the floor, `walls` on it, `warps`):
        /// its nav a grid of nodes 2 m apart, over x from -15 to 15 and z
        /// from -24 to 24, each joined to the next where nothing's in the
        /// way, and the ways through the warps.
        fn field(walls: &[(Vec3, Vec3)], warps: Warps) -> (CurrentWorld, CollisionWorld) {
            use crate::procedural::{Kind, NavGraph, ProcSettings, TerrainSettings};
            let procedural = ProcSettings { kind: Kind::Terrain, terrain: TerrainSettings { size: 64.0, trees: 0.0, ..default() }, ..default() };
            let settings = MazeSettings { category: crate::Category::Procedural, procedural, seed: 1, ..default() };
            let mut w = crate::procedural::generate(&settings.procedural, 1).expect("a field");
            let mut world = floor_with(walls, warps);
            let mut nav = NavGraph::default();
            let (nx, nz) = (16, 25);
            let at = |i: usize, j: usize| Vec3::new(-15.0 + 2.0 * i as f32, 0.0, -24.0 + 2.0 * j as f32);
            for j in 0..nz {
                for i in 0..nx {
                    nav.add_node(at(i, j));
                }
            }
            let lift = Vec3::Y * (HALF + RADIUS);
            for j in 0..nz {
                for i in 0..nx {
                    for (i2, j2) in [(i + 1, j), (i, j + 1)].into_iter().filter(|(i2, j2)| *i2 < nx && *j2 < nz) {
                        if world.clear(at(i, j) + lift, at(i2, j2) + lift) {
                            nav.add_edge((j * nx + i) as u32, (j2 * nx + i2) as u32, Vec::new());
                        }
                    }
                }
            }
            (w.min, w.max, w.fall) = (Vec3::new(-200.0, -1.0, -200.0), Vec3::new(200.0, 10.0, 200.0), None);
            w.nav = nav;
            let mut current = CurrentWorld { level: Level::Procedural(Box::new(w)), settings, generation_ms: 0.0, triangles: 0, vertices: 0 };
            relink(&mut current, &mut world);
            (current, world)
        }

        /// The ways through the warps of `world` made again.
        fn relink(current: &mut CurrentWorld, world: &mut CollisionWorld) {
            if let Level::Procedural(w) = &mut current.level {
                let (links, cut) = w.nav.warp_links(world, |_| true);
                w.nav.set_links(links, cut);
            }
        }

        /// A wall 4 m high, 24 m long north to south across the middle of
        /// the field.
        const WALL: (Vec3, Vec3) = (Vec3::new(-0.2, 0.0, -12.0), Vec3::new(0.2, 4.0, 12.0));

        /// A walker at `from` after the player standing at `to`, out of its
        /// sight (by its routes), for at most `seconds`: when it went through
        /// a warp (moved from one place to another at once: s), where it got
        /// to (once it's by them, or it hit them), how long it stood held at
        /// the top of a drop (s), and whether it jumped.
        fn route_run(current: &CurrentWorld, world: &mut CollisionWorld, from: Vec3, to: Vec3, seconds: f32) -> (Option<f32>, Vec3, f32, bool) {
            let player = player_at(to);
            let cell = current.locate(player.pos, None, world);
            let cfg = EnemySettings { sight: 0.3, ..default() };
            let (mut rng, mut b, mut through, mut edge) = (Rng::new(5), walker_at(from, Weapon::Empty), None, 0.0);
            for k in 0..(seconds / DT) as usize {
                if k % 120 == 0 {
                    b.alert(Who::Player);
                }
                let was = b.body.pos;
                let mut senses = Senses::new(world, current, &player, cell);
                let out = b.think(&mut senses, &cfg, &mut rng, DT);
                if b.body.pos.distance(was) > 3.0 {
                    // (On along its way from where it comes out, the wall's
                    // far side, there: not still heading into the warp.)
                    through = through.or(Some(k as f32 * DT));
                    assert!(!b.route.enters_warp(b.next) && b.route.get(b.next).is_none_or(|p| p.x > 0.0), "heading for {:?}", b.route.get(b.next));
                }
                edge += if b.at_edge { DT } else { 0.0 };
                if melee(&out) || b.body.pos.distance(player.pos) < 1.5 {
                    break;
                }
            }
            (through, b.body.pos, edge, b.jumped)
        }

        /// Whether a walker at `from` after the player at `to` (out of sight)
        /// plans its way through a warp.
        fn plans_through(current: &CurrentWorld, world: &mut CollisionWorld, from: Vec3, to: Vec3) -> bool {
            let player = player_at(to);
            let cell = current.locate(player.pos, None, world);
            let mut b = walker_at(from, Weapon::Empty);
            b.alert(Who::Player);
            let mut senses = Senses::new(world, current, &player, cell);
            b.think(&mut senses, &EnemySettings { sight: 0.3, ..default() }, &mut Rng::new(1), DT);
            !b.route.through.is_empty()
        }

        #[test]
        fn a_walker_goes_through_the_part_of_an_end_it_fits_through() {
            // The near end hung on a wall with its foot 0.35 m up it (a sill,
            // jumped), the far end stood in the open with a block in front of
            // the part of it to one side, as one put up over a corner has the
            // wall beside it there: the player seen through it, straight
            // through its middle, it goes for the part it fits through, and
            // out after them, not into the block, jump after jump.
            let (current, _) = maze_world(false, 2);
            let wall = (Vec3::new(-3.0, 0.0, A.z - 0.45), Vec3::new(3.0, 3.0, A.z - 0.03));
            let block = (Vec3::new(B.x, 0.0, -0.75), Vec3::new(B.x + 0.6, 2.4, -0.2));
            let mut world = floor_with(&[wall, block], pair(A + Vec3::Y * 0.35, Vec3::Z, B, Vec3::X, DOOR, true));
            let player = player_at(B + Vec3::X * 8.0);
            let (mut rng, mut b, mut through) = (Rng::new(3), walker_at(Vec3::ZERO, Weapon::Empty), None);
            for k in 0..(8.0 / DT) as usize {
                let was = b.body.pos;
                let mut senses = Senses::new(&mut world, &current, &player, None);
                b.think(&mut senses, &EnemySettings::default(), &mut rng, DT);
                if b.body.pos.distance(was) > 5.0 {
                    through = through.or(Some((k as f32 * DT, b.body.pos)));
                }
            }
            let (_, out) = through.unwrap_or_else(|| panic!("not through: at {}", b.body.pos));
            assert!(out.z > -0.2 + RADIUS - 0.01 && b.body.pos.distance(player.pos) < 2.5, "out at {out}, got to {}", b.body.pos);
        }

        #[test]
        fn a_walker_just_in_front_of_an_end_whose_way_is_in_by_its_back_goes_round_to_it() {
            // An end stood in the open west of the wall, facing west, the
            // walker 0.2 m in front of it (the nearest node 0.4 m behind it);
            // its twin east of the wall, facing east, with a block in front
            // of it: the only way through is in by the first one's back and
            // out of the other's. Round to its back and through, not stood
            // still in front of it where its way goes on from the far side.
            let near = Gate { id: 1, ..Gate::new(Vec3::new(-1.4, 1.1, 6.0), facing(Vec3::NEG_X, Vec3::Y, Vec3::NEG_Z), DOOR) };
            let far = Gate { id: 2, ..Gate::new(Vec3::new(3.0, 1.1, 6.0), facing(Vec3::X, Vec3::Y, Vec3::NEG_Z), DOOR) };
            let block = (Vec3::new(3.3, 0.0, 4.5), Vec3::new(4.5, 3.0, 7.5));
            let (current, mut world) = field(&[WALL, block], Warps::with_pairs(&[(near, far)]));
            let (through, at, ..) = route_run(&current, &mut world, Vec3::new(-1.6, 0.0, 6.0), Vec3::new(1.0, 0.0, 9.0), 12.0);
            assert!(through.is_some() && at.x > 0.5 && at.distance(Vec3::new(1.0, HALF + RADIUS, 9.0)) < 2.5, "went through at {through:?} s, got to {at}");
        }

        #[test]
        fn a_creature_by_a_warps_end_is_at_a_node_its_own_side_of_it() {
            // An end stood across the way 0.3 m in front of it, the nearest
            // node 0.5 m the far side of the end: what's straight on through
            // it is somewhere else; it's at the nearest node its own side.
            let end = |open: bool| pair(Vec3::new(1.0, 1.1, -0.5), Vec3::Z, Vec3::new(14.0, 1.1, 20.0), Vec3::X, DOOR, open);
            let at = Vec3::new(1.0, HALF + RADIUS, -0.8);
            for (open, node) in [(true, Vec3::new(1.0, 0.0, -2.0)), (false, Vec3::new(1.0, 0.0, 0.0))] {
                let (current, mut world) = field(&[], end(open));
                let k = current.locate(at, None, &mut world).expect("a node");
                assert!(nav(&current).nodes[k as usize].distance(node) < 1e-3, "open {open}: at {}", nav(&current).nodes[k as usize]);
            }
        }

        #[test]
        fn gone_into_an_end_in_the_open_by_the_face_its_way_doesnt_it_finds_its_way_again() {
            // Its way in by the back of an end stood in the open (lined up
            // behind it, a point past it in front, out of the back of the
            // other end): gone in by the front instead, the same warp but out
            // of the other end's front, it's not on its way; by the back, it
            // is, and goes on from where it comes out.
            let warps = pair(A, Vec3::Z, B, Vec3::X, DOOR, true);
            let feet = |p: Vec3| p.with_y(0.0);
            let route = Route { points: vec![feet(A - Vec3::Z * 1.0), feet(A + Vec3::Z * 1.2), feet(B - Vec3::X * 1.0), Vec3::new(20.0, 0.0, 0.0)], through: vec![(2, 1)] };
            let m = warps.map(0);
            for (out, on) in [(B + Vec3::X * 0.3, false), (B - Vec3::X * 0.3, true)] {
                let mut b = walker_at(Vec3::ZERO, Weapon::Empty);
                (b.route, b.next) = (route.clone(), 1);
                b.body.pos = out.with_y(HALF + RADIUS);
                b.went_through(&warps, m);
                match on {
                    true => assert!(b.next == 2 && b.route.len() == 4, "next {}", b.next),
                    false => assert!(b.route.is_empty(), "{:?}", b.route),
                }
            }
        }

        #[test]
        fn walkers_find_their_way_through_a_warp_round_a_wall_when_thats_shorter() {
            let (from, to) = (Vec3::new(-3.0, 0.0, 0.0), Vec3::new(3.0, 0.0, 0.0));
            // A pair 6 m along the wall, one each side of it, facing away
            // from it: through it, not 34 m round the end of the wall.
            let ends = |half: Vec2| pair(Vec3::new(-2.0, 1.1, 6.0), Vec3::NEG_X, Vec3::new(2.0, 1.1, 6.0), Vec3::X, half, true);
            let (current, mut world) = field(&[WALL], ends(DOOR));
            assert!(plans_through(&current, &mut world, from, to), "links {:?}", nav(&current).links);
            let (through, at, ..) = route_run(&current, &mut world, from, to, 12.0);
            assert!(through.is_some_and(|t| t < 5.0) && at.x > 0.5 && at.distance(to) < 2.5, "went through at {through:?} s, got to {at}");
            // Gone (the ways through it made again without it): round.
            let mut current = current;
            world.warps = Warps::default();
            relink(&mut current, &mut world);
            assert!(nav(&current).links.is_empty() && !plans_through(&current, &mut world, from, to));
            // Round, too, with the pair too narrow for it, or far off down
            // the field each way, so going through it would be further.
            let (current, mut world) = field(&[WALL], ends(Vec2::new(0.3, 1.1)));
            assert!(!nav(&current).links.is_empty() && !plans_through(&current, &mut world, from, to));
            let far = pair(Vec3::new(-14.0, 1.1, 22.0), Vec3::NEG_X, Vec3::new(14.0, 1.1, -22.0), Vec3::X, DOOR, true);
            let (current, mut world) = field(&[WALL], far);
            assert!(!nav(&current).links.is_empty() && !plans_through(&current, &mut world, from, to));
        }

        #[test]
        fn the_ways_through_warps_are_made_for_ends_that_stand_still_and_again_once_the_world_about_them_has_changed() {
            use bevy::ecs::schedule::Schedule;
            let ends = |z: f32| pair(Vec3::new(-2.0, 1.1, z), Vec3::NEG_X, Vec3::new(2.0, 1.1, z), Vec3::X, DOOR, true);
            let (mut current, world) = field(&[WALL], ends(6.0));
            if let Level::Procedural(w) = &mut current.level {
                w.nav.set_links(Vec::new(), Vec::new());
            }
            let mut w = World::new();
            w.insert_resource(current);
            w.insert_resource(world);
            w.insert_resource(Time::<()>::default());
            w.init_resource::<WarpLinks>();
            w.init_resource::<crate::edit::Edits>();
            let mut schedule = Schedule::default();
            schedule.add_systems(link_warps);
            // (A frame, a tenth of a second long: the ways there are after.)
            let mut frame = |w: &mut World| {
                w.resource_mut::<Time>().advance_by(std::time::Duration::from_millis(100));
                schedule.run(w);
                nav(w.resource::<CurrentWorld>()).links.len()
            };
            // Just put up: none till they've stood a moment; then in by
            // either face of each.
            assert_eq!((0..3).map(|_| frame(&mut w)).max(), Some(0));
            assert_eq!((0..5).map(|_| frame(&mut w)).last(), Some(4));
            // Carried along: none while it moves, nor till it's stood again.
            for k in 1..=5 {
                w.resource_mut::<CollisionWorld>().warps = ends(6.0 + 0.2 * k as f32);
                assert_eq!(frame(&mut w), 0, "moved {k} times");
            }
            assert_eq!((0..3).map(|_| frame(&mut w)).max(), Some(0));
            assert_eq!((0..5).map(|_| frame(&mut w)).last(), Some(4));
            // A block put up against the front of the west end, the brush
            // still at work on it for a while after: the ways as they were
            // till it's been left alone a moment, then only those in by the
            // ends' backs, between them and the wall.
            let tris = block(Vec3::new(-3.4, 0.0, 6.0), Vec3::new(-2.6, 3.0, 8.0));
            w.resource_mut::<CollisionWorld>().add_triangles(&tris, 0);
            for _ in 0..8 {
                w.resource_mut::<crate::edit::Edits>().unsettle(&tris);
                assert_eq!(frame(&mut w), 4);
            }
            assert_eq!((0..3).map(|_| frame(&mut w)).min(), Some(4));
            assert_eq!((0..5).map(|_| frame(&mut w)).last(), Some(2));
            let links = &nav(w.resource::<CurrentWorld>()).links;
            assert!(links.iter().all(|l| l.into[0].x.abs() < 2.0 && l.out.x.abs() < 2.0), "{links:?}");
        }

        #[test]
        fn a_walker_walks_into_a_warp_lying_on_the_floor_that_its_way_goes_through() {
            // A hole in the floor the walker's side of the wall that lets out
            // of an end stood the other side: not an edge to stop at.
            let hole = Gate { id: 1, ..Gate::new(Vec3::new(-3.0, 0.005, 6.0), facing(Vec3::Y, Vec3::Y, Vec3::NEG_Z), DOOR) };
            let door = Gate { id: 2, ..Gate::new(Vec3::new(2.0, 1.1, 6.0), facing(Vec3::X, Vec3::Y, Vec3::NEG_Z), DOOR) };
            let (current, mut world) = field(&[WALL], Warps::with_pairs(&[(hole, door)]));
            assert!(nav(&current).links.iter().any(|l| l.gate == 1), "{:?}", nav(&current).links);
            let (from, to) = (Vec3::new(-3.0, 0.0, 0.0), Vec3::new(3.0, 0.0, 0.0));
            assert!(plans_through(&current, &mut world, from, to));
            // (Straight in: not held at its edge, nor leaping it.)
            let (through, at, edge, jumped) = route_run(&current, &mut world, from, to, 12.0);
            assert!(through.is_some_and(|t| t < 4.0) && at.x > 0.5 && at.distance(to) < 2.5, "went through at {through:?} s, got to {at}");
            assert!(edge < 0.1 && !jumped, "held at its edge {edge} s, jumped {jumped}");
        }
    }
}
