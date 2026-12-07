//! The gravity gun: for moving things about and putting them where they're
//! wanted. Right click picks up what's under the crosshair (a cube or
//! another prop, a vehicle, a creature), from a good way off, and it's
//! drawn in to hang in front of the view, following it round (through
//! nothing: walls and other things stop it, and falling too far behind
//! lets go of it); right
//! click again puts it down. Held, the wheel brings it nearer or moves it
//! further off, T with the mouse turns it about, G squares it up to the
//! view, and X (or the middle button) freezes it where it is (not a
//! creature): fixed in mid-air like part of the world, to stand on or build
//! with, until it's picked up or frozen-clicked again. Left click throws
//! what's held; with nothing held it shoves whatever is ahead. A creature
//! held does nothing for itself until it's let go of, and the heavy go
//! slowly (a car is many times a crate's weight).
//!
//! How far it reaches and how heavy a thing it moves at full speed are
//! settings, either without limit: then nothing's too far or too heavy, and
//! what's held is never torn away, however far it falls behind.
//!
//! Its sight goes on through the warps it goes into ([`sighted`]): what's
//! seen through one is picked up, frozen and shoved where it really is, and
//! what's held out past one hangs where the sight really is, out of the
//! other end, turned as going through turns it. A warp's end is itself
//! picked up by its frame or by its rim (near its edge: [`rim`]), or whole
//! if the sight goes in through its middle and finds nothing beyond to take;
//! held, it's square to the sight, and one that stays where it's put (most:
//! see [`crate::warps`]) is stopped dead and fixed again wherever it's let
//! go of, flat on what it's held against if it's near enough ([`snap`]). A
//! framed one made to fall is held as a prop is.
//!
//! Props going fast hurt whoever they hit ([`crush`]), whatever sent them
//! flying: this gun, a blast, a car.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::input::{Action, Keys};
use rapier3d::prelude::RigidBodyHandle;

use crate::collision::{CollisionWorld, Hit, closest_segment_box};
use crate::combat::{Combat, Weapon, WeaponSet};
use crate::physics::Physics;
use crate::procedural::warp::{self, Gate, Leg, Legs, Map, Warps};
use crate::props::{PhysicsSet, Prop, Props};
use crate::effects::{Burst, EffectGizmos, Effects};
use crate::enemies::{Creature, CreatureSet, Hitbox, Side, Species, Who, first_hit};
use crate::player::{AIM_HOLD, Player, PlayerSet};
use crate::sfx::{Cry, Sfx, Sound};
use crate::vehicles::Ride;
use crate::warps::{Warp, entity_of};
use crate::{GameState, PlayerSettings};

/// How far off it reaches, set to no limit (m).
const UNLIMITED: f32 = 5000.0;
/// How far in front of the eye something's held, beyond its own size: at
/// the nearest, and where it's drawn in to when it's picked up (at most)
/// (m). At the furthest, its reach.
const HOLD: (f32, f32) = (1.3, 3.5);
/// How quickly what's held comes to where it's held (1/s) and turns to how
/// it's held, and the fastest it's carried (m/s).
const PULL: f32 = 12.0;
const CARRY: f32 = 30.0;
/// Picked up further off than it's held (or sent nearer or further with
/// the wheel), it's brought there at this share of the fastest it can be
/// carried, so as not to fall behind and be let go.
const DRAW: f32 = 0.75;
/// How fast it throws a light cube, and shoves one (m/s).
const THROW: f32 = 26.0;
const SHOVE: f32 = 15.0;
/// What's held falling this far behind (m) is let go.
const LET_GO: f32 = 4.5;
/// Seconds between shoves.
const PERIOD: f32 = 0.5;
/// Put down, it keeps no more than this of its speed (m/s).
const GENTLE: f32 = 2.5;
/// A cube (or a vehicle) hurts what it hits going at least this fast
/// into it (m/s).
pub const CRUSH: f32 = 6.0;
/// A creature thrown (or hit, by a prop or a vehicle) at least this fast
/// (m/s) goes limp ([`crate::ragdoll`]).
pub const KNOCK_SPEED: f32 = 6.0;
/// A prop knocks down only whoever it hurts at least this much: something
/// light (a board off a crate, a splinter) going fast stings, and no more.
pub const KNOCK_HURT: f32 = 10.0;
/// A warp's end is taken hold of by its rim this share of its shorter side
/// in from its edge (and at least [`RIM_LEAST`] m in): through the rest of
/// it, the sight goes on through.
const RIM: f32 = 0.2;
const RIM_LEAST: f32 = 0.15;
/// A warp's end has no thickness: it's held this near (m) a wall the sight
/// meets, and put down this far off one ([`snap`]).
const FLAT: f32 = 0.02;
/// A warp's end that stays where it's put, let go of with its middle within
/// this far (m) of the plane of the wall the sight ends on, and turned
/// within this many degrees of lying flat on it, is put flat on it.
const SNAP: f32 = 0.3;
const SNAP_TILT: f32 = 25.0;

pub struct GravityPlugin;

impl Plugin for GravityPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Grip>()
            .add_systems(Update, wield.after(PlayerSet).after(CreatureSet).before(PhysicsSet))
            .add_systems(Update, (crush.after(PhysicsSet), show.after(WeaponSet)));
    }
}

/// What the gun holds, or could pick up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Prop(Entity),
    Vehicle(Entity),
    Creature(Entity),
    /// A warp's end ([`Warp`]).
    Warp(Entity),
}

impl Hold {
    pub fn entity(self) -> Entity {
        match self {
            Hold::Prop(e) | Hold::Vehicle(e) | Hold::Creature(e) | Hold::Warp(e) => e,
        }
    }

    /// What it is, in a word (for the harness's log).
    fn kind(self) -> &'static str {
        match self {
            Hold::Prop(_) => "prop",
            Hold::Vehicle(_) => "vehicle",
            Hold::Creature(_) => "creature",
            Hold::Warp(_) => "warp",
        }
    }
}

/// How the gun takes hold of a warp's end: by its frame's bars, by its rim
/// (near its edge: [`rim`]), or whole (the sight went in through its middle
/// and found nothing beyond it to take hold of).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Frame,
    Rim,
    Middle,
}

/// How heavy a creature is to the gun (kg): as heavy as a person for one
/// as tall, a statue (stone) much more.
pub fn weight(species: Species) -> f32 {
    let w = 80.0 * (species.size() / 1.8).powi(3);
    if species == Species::Statue { w * 4.0 } else { w }
}

/// The gravity gun's hold on things.
#[derive(Resource)]
pub struct Grip {
    held: Option<Hold>,
    /// How far in front of the eye it's held, and how it's turned, as seen
    /// by someone facing the way the holder does; and how far it's wanted
    /// (where it's being drawn to).
    distance: f32,
    want: f32,
    turn: Quat,
    /// How far what's held is from where it should be (0 to 1).
    strain: f32,
    /// Each button (throw, pick up, freeze) has been let go since it last
    /// did something (or play resumed).
    armed: [bool; 3],
    cooldown: f32,
    /// The mouse is turning what's held (T), not the view.
    pub turning: bool,
    /// What the crosshair's on that could be picked up; if it's a warp's
    /// end, how it'd be taken hold of; and the warp the sight goes into to
    /// reach it, if it's seen through one.
    target: Option<Hold>,
    by: Option<By>,
    via: Option<Entity>,
    /// From the holder's side of the warps the sight goes through to the
    /// side what's held is on, as it was last carried ([`Map::SAME`]: this
    /// side).
    space: Map,
    /// Where the warp's end held would be put if it were let go of now:
    /// flat on what it's held against ([`snap`]).
    snap: Option<(Vec3, Quat)>,
    /// The root of the ragdoll that a creature lying limp is held by, weightless while it's held: it has its
    /// weight again however the hold ends, though by then the creature may be dead and the ragdoll nobody's.
    limp: Option<RigidBodyHandle>,
}

impl Default for Grip {
    fn default() -> Self {
        Grip {
            held: None,
            distance: HOLD.1,
            want: HOLD.1,
            turn: Quat::IDENTITY,
            strain: 0.0,
            armed: [false; 3],
            cooldown: 0.0,
            turning: false,
            target: None,
            by: None,
            via: None,
            space: Map::SAME,
            snap: None,
            limp: None,
        }
    }
}

impl Grip {
    pub fn holding(&self) -> bool {
        self.held.is_some()
    }

    pub fn held(&self) -> Option<Entity> {
        self.held.map(Hold::entity)
    }

    pub fn strain(&self) -> f32 {
        self.strain
    }

    fn let_go(&mut self) {
        (self.held, self.strain, self.turning, self.space, self.snap, self.limp) = (None, 0.0, false, Map::SAME, None, None);
    }

    /// What it holds, and what it could pick up (a warp's end by its frame,
    /// its rim or its middle; seen through a warp), and where a warp's end
    /// held would be put down: for the harness's log.
    pub fn describe(&self) -> String {
        let kind = |h: Option<Hold>| h.map_or("none", Hold::kind);
        let through = if self.held.is_some() && !self.space.is_same() { " through" } else { "" };
        let by = self.by.map_or(String::new(), |b| format!(" by {b:?}"));
        let via = if self.via.is_some() { " via a warp" } else { "" };
        format!("held {}{through} target {}{by}{via} snap {:.2?}", kind(self.held), kind(self.target), self.snap.map(|s| s.0))
    }
}

/// What the settings let the gun do: how far it reaches (m), the heaviest
/// it moves at full speed (kg; infinite: anything), and whether what it
/// holds can be torn from it.
#[derive(Clone, Copy, Debug)]
pub struct Power {
    pub reach: f32,
    pub strength: f32,
    pub lets_go: bool,
}

impl Power {
    pub fn of(s: &PlayerSettings) -> Power {
        Power {
            reach: if s.gravity_unlimited_reach { UNLIMITED } else { s.gravity_reach },
            strength: if s.gravity_unlimited_strength { f32::INFINITY } else { s.gravity_strength },
            lets_go: !s.gravity_unlimited_strength,
        }
    }

    /// How much slower than a light one a cube of `mass` is moved.
    pub fn heft(&self, mass: f32) -> f32 {
        if self.strength.is_infinite() { 1.0 } else { (self.strength / mass.max(self.strength)).sqrt() }
    }

    /// The speed to give something of `mass` held at `pos` to bring it to
    /// `target`, which is itself moving at `follow`.
    pub fn carry(&self, pos: Vec3, target: Vec3, follow: Vec3, mass: f32) -> Vec3 {
        ((target - pos) * PULL).clamp_length_max(CARRY * self.heft(mass)) + follow
    }

    /// How far off something of `mass` is held after `dt`, brought from
    /// `distance` to `want` no faster than it can follow.
    pub fn draw(&self, distance: f32, want: f32, mass: f32, dt: f32) -> f32 {
        let most = CARRY * self.heft(mass) * DRAW * dt;
        distance + (want - distance).clamp(-most, most)
    }
}

impl Default for Power {
    fn default() -> Self {
        Power::of(&PlayerSettings::default())
    }
}

/// The spin to give something turned `rot` to turn it to `want`.
pub fn turn_to(rot: Quat, want: Quat) -> Vec3 {
    let d = want * rot.inverse();
    let d = if d.w < 0.0 { -d } else { d };
    let (axis, angle) = d.to_axis_angle();
    (axis * angle * PULL).clamp_length_max(12.0)
}

/// Where something `size` across is held: `distance` along the sight from
/// `eye` (on through the warps it goes into), but short of any wall in the
/// way.
fn hold_point(world: &mut CollisionWorld, eye: Vec3, dir: Vec3, distance: f32, size: f32) -> Aimed {
    along_sight(world, eye, dir, distance, distance + size * 0.5, size * 0.5, size * 0.5)
}

/// A point on a line of sight (the gun's, or the hands' reach) followed on
/// through the warps the line goes into ([`along_sight`]): where it really
/// is; the line's legs, out to as far as it was looked along; which of them
/// it's on; and the first wall the line met within that, if it met one (on
/// which leg, where, which way it faced).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Aimed {
    pub at: Vec3,
    pub legs: Legs,
    pub leg: usize,
    pub wall: Option<(usize, Vec3, Vec3)>,
}

impl Aimed {
    /// From the space the line starts in to the space of leg `k`.
    pub fn space(&self, k: usize) -> Map {
        self.legs[k].map
    }

    /// From the space the line starts in to the point's.
    pub fn map(&self) -> Map {
        self.space(self.leg)
    }

    /// Where something at `pos` is to be brought to be at the point, from
    /// its own side of the warps the line goes through (what's carried goes
    /// through one when its own middle crosses, a moment before or after the
    /// point does): of the point's images in the spaces of the line's legs,
    /// the one nearest it. And how far off that is, and which leg's space
    /// it's in. (With the line through no warps, the point itself.)
    pub fn nearest(&self, pos: Vec3) -> (Vec3, f32, usize) {
        let mut best = (self.at, pos.distance(self.at), self.leg);
        if self.legs.len() == 1 {
            return best;
        }
        let seen = self.map().inverse().point(self.at);
        for (k, leg) in self.legs.iter().enumerate().filter(|(k, _)| *k != self.leg) {
            let image = leg.map.point(seen);
            let off = pos.distance(image);
            if off < best.1 {
                best = (image, off, k);
            }
        }
        best
    }
}

/// The point `distance` along the line from `from` along `dir` (a unit
/// vector), followed on through the warps it goes into, but `margin` short
/// of the first wall it meets within `reach` of `from` along it (and no
/// nearer `from` than `least`). The line's legs go on [`LET_GO`] beyond the
/// reach: what's held may be through a warp a little further on than the
/// point is (brought back through it, say), and further off it than that,
/// it's let go of anyway. With no warp on the line, exactly where it has
/// always been.
pub(crate) fn along_sight(world: &mut CollisionWorld, from: Vec3, dir: Vec3, distance: f32, reach: f32, margin: f32, least: f32) -> Aimed {
    let legs = world.warps.legs(from, from + dir * (reach + LET_GO));
    if legs.len() == 1 || legs[1].before >= reach {
        let hit = world.raycast_static(from, from + dir * reach);
        let room = hit.map_or(distance, |(t, _)| (t * reach - margin).max(least));
        let wall = hit.map(|(t, normal)| (0, from + dir * (t * reach), normal));
        return Aimed { at: from + dir * room.min(distance), legs, leg: 0, wall };
    }
    let (mut room, mut wall) = (distance, None);
    for (k, leg) in legs.iter().enumerate() {
        // (Walls only within the reach.)
        let left = reach - leg.before;
        if left <= 0.0 {
            break;
        }
        let to = if left < leg.length() { leg.from + leg.map.dir(dir) * left } else { leg.to };
        if let Some((t, normal)) = world.raycast_static(leg.from, to) {
            room = (leg.before + t * leg.from.distance(to) - margin).max(least);
            wall = Some((k, leg.from.lerp(to, t), normal));
            break;
        }
    }
    // (On the leg it's that far along.)
    let s = room.min(distance);
    let k = (1..legs.len()).rev().find(|&k| legs[k].before <= s).unwrap_or(0);
    let leg = legs[k];
    Aimed { at: leg.from + leg.map.dir(dir) * (s - leg.before).clamp(0.0, leg.length()), legs, leg: k, wall }
}

/// `v` (a direction, a speed) as it is in `space` (through the warps that
/// maps through): for [`Map::SAME`], to the last bit as it was.
pub(crate) fn dir_in(space: &Map, v: Vec3) -> Vec3 {
    if space.is_same() { v } else { space.dir(v) }
}

/// A turn `q` as it is in `space`: for [`Map::SAME`], to the last bit as it
/// was.
pub(crate) fn rot_in(space: &Map, q: Quat) -> Quat {
    if space.is_same() { q } else { space.rot(q) }
}

/// The warps as they'd be without the pair the end `id` is one of: a warp's
/// end never goes through its own pair, so the line it's held along isn't
/// followed through it (nor through its twin), and rays go through both as
/// if they weren't there.
fn without(warps: &Warps, id: u64) -> Warps {
    let Some(i) = warps.find(id) else { return warps.clone() };
    let twin = warps.gates()[i as usize].twin;
    let kept: Vec<u32> = (0..warps.gates().len() as u32).filter(|&k| k != i && k != twin).collect();
    let index = |old: u32| kept.binary_search(&old).map_or(Gate::NONE, |k| k as u32);
    let mut left = Warps::default();
    left.set(kept.iter().map(|&k| warps.gates()[k as usize]).map(|g| Gate { twin: index(g.twin), ..g }).collect());
    left
}

/// How far in from its edge (m) a warp's end `half` its size each way is
/// its rim: a fifth of its shorter side, at least [`RIM_LEAST`]. (A small
/// one is all rim.)
pub fn rim(half: Vec2) -> f32 {
    (half.min_element() * 2.0 * RIM).max(RIM_LEAST)
}

/// Whether `p`, on the end `gate`'s plane, is on its rim.
fn on_rim(gate: &Gate, p: Vec3) -> bool {
    let (l, band) = (gate.local(p), rim(gate.half));
    l.x.abs() > gate.half.x - band || l.y.abs() > gate.half.y - band
}

/// What the gun could take hold of on its sight: what it is, how (a warp's
/// end), how far along the sight (m), on which of its legs, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pick {
    pub hold: Hold,
    pub by: Option<By>,
    pub along: f32,
    pub leg: usize,
    pub at: Vec3,
}

/// What the gun's sight meets, followed on through the warps it goes into
/// ([`sighted`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sighted {
    pub legs: Legs,
    /// How far it reaches in all (m).
    pub reach: f32,
    /// What it's on that could be picked up.
    pub pick: Option<Pick>,
    /// Where it ends (against something, or at its reach): on which leg, how
    /// far along the sight in all (m), and what it hit there.
    pub leg: usize,
    pub end: f32,
    pub hit: Option<Hit>,
}

impl Sighted {
    /// How far the sight goes along leg `k` (m): to where the next starts,
    /// or the last to the sight's reach.
    pub fn span(&self, k: usize) -> f32 {
        match k + 1 < self.legs.len() {
            true => self.legs[k + 1].before - self.legs[k].before,
            false if self.legs.cut() => self.legs[k].length(),
            false => self.reach - self.legs[k].before,
        }
    }

    /// Which way the sight runs along leg `k`, if it ran along `dir` from
    /// the eye.
    pub fn dir(&self, k: usize, dir: Vec3) -> Vec3 {
        if k == 0 { dir } else { self.legs[k].map.dir(dir) }
    }

    /// Where it ends.
    pub fn at(&self, dir: Vec3) -> Vec3 {
        let leg = &self.legs[self.leg];
        leg.from + self.dir(self.leg, dir) * (self.end - leg.before)
    }
}

/// What the gun's sight from `eye` along `dir` meets within `reach`,
/// followed on through the open warps it goes into, each leg cast as a plain
/// ray: the nearest of the creatures' `hitboxes` on it; the box it ends on
/// (`boxed` says what that is: a prop, a vehicle, a warp's end by its
/// frame); a warp's end it crosses by its rim before either; or, failing all
/// those, the first warp's end it went in through the middle of (open, or
/// closed: then it went on straight through). With no warp on it, what it's
/// always found.
pub(crate) fn sighted(world: &mut CollisionWorld, eye: Vec3, dir: Vec3, reach: f32, hitboxes: &[Hitbox], boxed: impl Fn(&CollisionWorld, u32) -> Option<Hold>) -> Sighted {
    let legs = world.warps.legs(eye, eye + dir * reach);
    let mut seen = Sighted { legs, reach, pick: None, leg: 0, end: reach, hit: None };
    let mut middle: Option<Pick> = None;
    for k in 0..legs.len() {
        let (leg, d, span) = (legs[k], seen.dir(k, dir), seen.span(k));
        let hit = world.ray(leg.from, leg.to);
        let upto = hit.map_or(span, |h| h.t * span);
        let creature = first_hit(hitboxes, (Side::None, Who::Player), leg.from, d, upto);
        (seen.leg, seen.end, seen.hit) = (k, leg.before + upto, hit);
        if let Some(pick) = crossed(&world.warps, &leg, d, creature.map_or(upto, |(_, c)| c), k, &mut middle) {
            (seen.pick, seen.end, seen.hit) = (Some(pick), pick.along, None);
            return seen;
        }
        if let Some((Hitbox { who: Who::Creature(e), .. }, c)) = creature {
            seen.pick = Some(Pick { hold: Hold::Creature(e), by: None, along: leg.before + c, leg: k, at: leg.from + d * c });
            return seen;
        }
        if let Some(h) = hit {
            let thing = h.body.and_then(|b| boxed(world, b));
            let by = |hold: Hold| matches!(hold, Hold::Warp(_)).then_some(By::Frame);
            seen.pick = thing.map(|hold| Pick { hold, by: by(hold), along: leg.before + upto, leg: k, at: leg.at(h.t) }).or(middle);
            return seen;
        }
        // On through the end it went into, unless it went in by its rim.
        if let Some(g) = leg.gate.and_then(|i| world.warps.gate(i)) {
            let (at, along) = (leg.to, leg.before + span);
            let pick = entity_of(g).map(|e| Pick { hold: Hold::Warp(e), by: Some(By::Middle), along, leg: k, at });
            if on_rim(g, at) && let Some(pick) = pick {
                (seen.pick, seen.end, seen.hit) = (Some(Pick { by: Some(By::Rim), ..pick }), along, None);
                return seen;
            }
            middle = middle.or(pick);
        }
    }
    seen.pick = middle;
    seen
}

/// The ends that leg `k` of a sight (`leg`, running along `d`) crosses
/// short of `near` m along it, open or not, other than the one it ends by
/// going into: the first it crosses by its rim, taken hold of; the first it
/// crosses by its middle (a closed one, gone straight on through) kept in
/// `middle`, unless one's kept already.
fn crossed(warps: &Warps, leg: &Leg, d: Vec3, near: f32, k: usize, middle: &mut Option<Pick>) -> Option<Pick> {
    if warps.is_empty() {
        return None;
    }
    let (mut from, to) = (leg.from, leg.from + d * near);
    for _ in 0..8 {
        let (i, t) = warps.meet(from, to)?;
        if Some(i) == leg.gate {
            return None;
        }
        let g = warps.gate(i)?;
        let at = from.lerp(to, t);
        let pick = entity_of(g).map(|e| Pick { hold: Hold::Warp(e), by: Some(By::Middle), along: leg.before + leg.from.distance(at), leg: k, at });
        if on_rim(g, at) {
            return pick.map(|p| Pick { by: Some(By::Rim), ..p });
        }
        *middle = middle.or(pick);
        // (On from a hair past it.)
        from = at + d * 1e-3;
    }
    None
}

/// Where a warp's end that stays where it's put, at `pos` turned `rot` and
/// held where `aimed` is (on the side of the warps the sight goes through
/// that's leg `side`'s), goes if it's let go of now: flat on the wall the
/// sight ended on, [`FLAT`] off it and facing out of it, its length as near
/// the way it was as can be; if that wall's on the end's side of the warps,
/// faces the sight, is within [`SNAP`] of the end's middle (from its plane)
/// and is within [`SNAP_TILT`] of lying flat with it. Else nowhere: it stays
/// where it is.
fn snap(aimed: &Aimed, side: usize, pos: Vec3, rot: Quat) -> Option<(Vec3, Quat)> {
    let (k, hit, normal) = aimed.wall?;
    let off = normal.dot(pos - hit);
    let flat = (rot * Vec3::Z).dot(normal).abs() >= SNAP_TILT.to_radians().cos();
    if k != side || normal.dot(aimed.legs[k].dir()) >= 0.0 || off.abs() > SNAP || !flat {
        return None;
    }
    Some((pos - normal * (off - FLAT), warp::facing(normal, rot * Vec3::Y, rot * Vec3::X)))
}

/// A warp's end that stays where it's put, let go of: stopped dead and
/// fixed where it is, or where it's put down (`snapped`).
fn set_down(physics: &mut Physics, body: RigidBodyHandle, snapped: Option<(Vec3, Quat)>) {
    if let Some((at, rot)) = snapped {
        physics.set_motion(body, at, rot, Vec3::ZERO, Vec3::ZERO);
    }
    physics.freeze(body, true);
}

/// A warp's end shoved at `at` along `push`: knocked as a prop is, if it's
/// one that falls (one that stays where it's put stays put).
fn shove_warp(physics: &mut Physics, end: &Warp, at: Vec3, push: Vec3, power: &Power) {
    if !end.pair.falling() {
        return;
    }
    let mass = physics.world.bodies.get(end.body).map_or(30.0, |b| b.mass());
    physics.kick(end.body, at, push * (SHOVE * power.heft(mass) * mass));
}

/// The mouse, the wheel and the keys.
#[derive(SystemParam)]
pub struct Hands<'w> {
    keys: Keys<'w>,
}

/// The gravity gun in hand, each frame before the cubes take their step.
#[allow(clippy::too_many_arguments)]
pub fn wield(
    time: Res<Time>,
    hands: Hands,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut player: ResMut<Player>,
    mut grip: ResMut<Grip>,
    mut combat: ResMut<Combat>,
    mut world: ResMut<CollisionWorld>,
    mut state: ResMut<Props>,
    mut effects: ResMut<Effects>,
    mut sfx: ResMut<Sfx>,
    (props, warps): (Query<&Prop>, Query<&Warp>),
    mut creatures: Query<(Entity, &mut Creature)>,
    (mut rides, ragdolls): (Query<(Entity, &mut Ride)>, Res<crate::ragdoll::Ragdolls>),
) {
    let dt = time.delta_secs();
    let power = Power::of(&settings);
    let g = &mut *grip;
    g.cooldown -= dt;
    (g.target, g.by, g.via) = (None, None, None);
    // What's held went (with the world, or was removed, or died)?
    let gone = match g.held {
        Some(Hold::Prop(e)) => props.get(e).is_err(),
        Some(Hold::Vehicle(e)) => rides.get(e).is_err(),
        Some(Hold::Creature(e)) => creatures.get(e).is_ok_and(|(_, c)| !c.brain.alive()) || creatures.get(e).is_err(),
        Some(Hold::Warp(e)) => warps.get(e).is_err(),
        None => false,
    };
    if gone {
        if let Some(Hold::Creature(e)) = g.held
            && let Ok((_, mut c)) = creatures.get_mut(e)
        {
            c.brain.held = false;
        }
        // (Killed lying limp in the hold, it leaves a corpse, which falls.)
        if let Some(b) = g.limp.and_then(|h| state.physics.world.bodies.get_mut(h)) {
            b.set_gravity_scale(1.0, true);
        }
        g.let_go();
    }
    if !game.playing() {
        g.turning = false;
        return;
    }
    // Its body in the simulation, if it has one, and how big it is (a
    // warp's end, its longer side).
    let body = |hold: Hold, rides: &Query<(Entity, &mut Ride)>| -> Option<(Option<RigidBodyHandle>, f32)> {
        match hold {
            Hold::Prop(e) => props.get(e).ok().map(|p| (Some(p.body), p.shape.size())),
            Hold::Vehicle(e) => rides.get(e).ok().map(|(_, r)| (r.v.body, r.v.size())),
            // (A creature lying limp is held by its ragdoll's root, as a
            // prop is.)
            Hold::Creature(e) => creatures.get(e).ok().map(|(_, c)| (ragdolls.root_of(crate::ragdoll::Owner::Creature(e)).filter(|_| c.brain.limp), c.brain.species.size())),
            Hold::Warp(e) => warps.get(e).ok().map(|w| (Some(w.body), w.pair.limited().size.max_element())),
        }
    };
    // (A warp's end that stays where it's put, unless it's held.)
    let fixed = |hold: Hold| matches!(hold, Hold::Warp(e) if warps.get(e).is_ok_and(|w| !w.pair.falling()));
    let in_hand = settings.weapon == Weapon::Gravity && player.seat.is_none();
    if !in_hand {
        // Put away: what it held is put down.
        match g.held {
            Some(Hold::Creature(e)) => {
                if let Ok((_, mut c)) = creatures.get_mut(e) {
                    let vel = c.brain.body.vel.clamp_length_max(GENTLE);
                    c.brain.release(vel);
                }
                // (Lying limp, it falls where it's let go of.)
                if let Some(b) = g.limp.and_then(|h| state.physics.world.bodies.get_mut(h)) {
                    b.set_gravity_scale(1.0, true);
                }
            }
            Some(hold) if fixed(hold) => {
                if let Some(h) = body(hold, &rides).and_then(|(b, _)| b) {
                    set_down(&mut state.physics, h, g.snap);
                }
            }
            Some(hold) => {
                if let Some(h) = body(hold, &rides).and_then(|(b, _)| b)
                    && let Some(b) = state.physics.world.bodies.get_mut(h)
                {
                    b.set_gravity_scale(1.0, true);
                    let vel = b.linvel().clamp_length_max(GENTLE);
                    state.set_going(h, vel);
                }
            }
            None => {}
        }
        g.let_go();
        g.armed = [false; 3];
        return;
    }
    let aiming = game.aiming();
    let down = [
        hands.keys.pressed(Action::Fire),
        hands.keys.pressed(Action::Alt),
        hands.keys.pressed(Action::Aim) || hands.keys.pressed(Action::Freeze),
    ];
    let mut clicked = [false; 3];
    for k in 0..3 {
        if !aiming {
            g.armed[k] = false;
        } else if !down[k] {
            g.armed[k] = true;
        } else if g.armed[k] {
            (clicked[k], g.armed[k]) = (true, false);
        }
    }
    let [throw, grab, freeze] = clicked;
    let (eye, dir) = player.sight();
    // (Facing as the holder does, in its own frame: held on the side of a
    // planet, it's turned as it would be standing on top. A warp's end square
    // to the sight, as a sheet's held up to be looked at.)
    let facing = |hold: Hold| match hold {
        Hold::Warp(_) => player.frame.look(player.yaw, player.pitch),
        _ => player.frame.turned(player.yaw),
    };

    if let Some(hold) = g.held {
        let Some((handle, size)) = body(hold, &rides) else { return };
        let mass = match handle {
            Some(h) => state.physics.world.bodies.get(h).map_or(0.0, |b| b.mass()),
            None => creatures.get(hold.entity()).map_or(0.0, |(_, c)| weight(c.brain.species)),
        };
        // Standing on it would be flying.
        let under = player.ground_body.filter(|_| player.grounded).and_then(|k| world.boxes().get(k as usize).copied());
        let underfoot = match hold {
            Hold::Prop(e) => player.ground_body.is_some() && player.ground_body == state.index(e),
            Hold::Vehicle(e) => under.is_some_and(|u| rides.get(e).is_ok_and(|(_, r)| r.v.boxes().any(|b| b.pos.distance(u.pos) < 0.01))),
            Hold::Creature(_) => false,
            Hold::Warp(e) => player.ground_body.is_some_and(|k| state.warp(k) == Some(e)),
        };
        let facing = facing(hold);
        // Nearer and further with the wheel; turned with T and the mouse;
        // squared up with G.
        let steps = hands.keys.steps(Action::Further, Action::Nearer);
        // (Further off, the wheel goes further at a time.)
        let step = 0.5 * (g.want / 10.0).max(1.0);
        g.want = (g.want + steps * step).clamp(size * 0.87 + HOLD.0, (size + power.reach * 0.6).max(size * 0.87 + HOLD.0));
        g.distance = power.draw(g.distance, g.want, mass, dt);
        g.turning = aiming && hands.keys.pressed(Action::Turn);
        if g.turning {
            let s = settings.sensitivity * 0.004;
            let turn = hands.keys.look();
            let by = Quat::from_rotation_y(turn.x * s) * Quat::from_rotation_x(turn.y * s);
            g.turn = (by * g.turn).normalize();
        }
        if hands.keys.just_pressed(Action::Square) {
            g.turn = Quat::IDENTITY;
        }
        // Where it's held: along the sight, on through the warps it goes
        // into, short of walls. (A warp's end, which has no thickness, right
        // up to a wall; and never through its own pair.)
        let end = match hold {
            Hold::Warp(e) => warps.get(e).ok().copied(),
            _ => None,
        };
        let aimed = match end {
            Some(_) => {
                let all = std::mem::take(&mut world.warps);
                world.warps = without(&all, hold.entity().to_bits());
                let aimed = along_sight(&mut world, eye, dir, g.distance, g.distance + SNAP, FLAT, FLAT);
                world.warps = all;
                aimed
            }
            None => hold_point(&mut world, eye, dir, g.distance, size),
        };
        let Some(handle) = handle else {
            // A creature: carried through the world as it would walk; turned
            // (T), it goes limp, to be held by its ragdoll from then on; it
            // can't be frozen (that puts it down).
            let Ok((_, mut c)) = creatures.get_mut(hold.entity()) else { return };
            c.brain.knocked |= g.turning;
            let pos = c.brain.body.pos;
            // (From its own side of the warps the sight goes through.)
            let (target, behind, side) = aimed.nearest(pos);
            g.space = aimed.space(side);
            let space = g.space;
            g.strain = (behind / LET_GO).min(1.0);
            let torn = power.lets_go && behind > LET_GO;
            if throw {
                c.brain.thrown(dir_in(&space, dir) * (THROW * power.heft(mass)) + dir_in(&space, player.vel));
                // (Thrown hard, it goes limp.)
                c.brain.knocked |= c.brain.body.vel.length() >= KNOCK_SPEED;
                g.let_go();
                g.cooldown = PERIOD;
                combat.since_shot = 0.0;
                sfx.play(Sound::GravityPunt);
                player.aim_hold = AIM_HOLD;
            } else if grab || freeze || torn {
                let vel = c.brain.body.vel.clamp_length_max(GENTLE);
                c.brain.release(vel);
                g.let_go();
                sfx.play(Sound::GravityDrop);
            } else {
                let vel = power.carry(pos, target, dir_in(&space, player.vel), mass);
                c.brain.carry(&mut world, vel, dt);
            }
            return;
        };
        // A warp's end that stays where it's put: carried weightless, and
        // wherever it's let go of (put down, thrown, frozen, torn away),
        // stopped dead and fixed there again; flat on what it's held against
        // if it's near enough.
        if end.is_some_and(|w| !w.pair.falling()) {
            let Some((pos, rot)) = state.physics.pose(handle) else { return };
            let (target, behind, side) = aimed.nearest(pos);
            g.space = aimed.space(side);
            let space = g.space;
            g.strain = (behind / LET_GO).min(1.0);
            g.snap = snap(&aimed, side, pos, rot);
            let torn = power.lets_go && behind > LET_GO;
            if throw || grab || freeze || torn || underfoot {
                set_down(&mut state.physics, handle, g.snap);
                g.let_go();
                sfx.play(if freeze { Sound::GravityFreeze } else { Sound::GravityDrop });
            } else if let Some(b) = state.physics.world.bodies.get_mut(handle) {
                b.set_gravity_scale(0.0, true);
                b.set_linvel(power.carry(pos, target, dir_in(&space, player.vel), mass), true);
                b.set_angvel(turn_to(rot, rot_in(&space, facing * g.turn)), true);
            }
            return;
        }
        // (A limp creature isn't frozen, just put down.)
        let limp = matches!(hold, Hold::Creature(_));
        let (freeze, grab) = if limp { (false, grab || freeze) } else { (freeze, grab) };
        if freeze {
            state.physics.freeze(handle, true);
        }
        let Some(body) = state.physics.world.bodies.get_mut(handle) else { return };
        let (pos, rot) = (body.translation(), *body.rotation());
        // (A vehicle's held by its middle.)
        let pos = if matches!(hold, Hold::Vehicle(_)) { body.center_of_mass() } else { pos };
        // (From its own side of the warps the sight goes through.)
        let (target, behind, side) = aimed.nearest(pos);
        g.space = aimed.space(side);
        let space = g.space;
        g.strain = (behind / LET_GO).min(1.0);
        let torn = power.lets_go && behind > LET_GO;
        // Weightless while it's held.
        g.limp = limp.then_some(handle);
        body.set_gravity_scale(if throw || freeze || grab || torn || underfoot { 1.0 } else { 0.0 }, true);
        if throw {
            state.set_going(handle, dir_in(&space, dir) * (THROW * power.heft(mass)) + dir_in(&space, player.vel));
            g.let_go();
            g.cooldown = PERIOD;
            combat.since_shot = 0.0;
            sfx.play(Sound::GravityPunt);
            player.aim_hold = AIM_HOLD;
        } else if freeze {
            g.let_go();
            sfx.play(Sound::GravityFreeze);
        } else if grab || torn || underfoot {
            let vel = body.linvel().clamp_length_max(GENTLE);
            body.set_angvel(body.angvel().clamp_length_max(1.0), true);
            state.set_going(handle, vel);
            g.let_go();
            sfx.play(Sound::GravityDrop);
        } else {
            // Carried: to where it's held, turned as it's held.
            body.set_linvel(power.carry(pos, target, dir_in(&space, player.vel), mass), true);
            body.set_angvel(turn_to(rot, rot_in(&space, facing * g.turn)), true);
        }
        // Let go of, a limp creature's no longer held.
        if limp && g.held.is_none() && let Ok((_, mut c)) = creatures.get_mut(hold.entity()) {
            c.brain.held = false;
        }
        return;
    }

    // Nothing held: what's the crosshair on? The nearest creature in the
    // sight, or what the sight ends on (a prop, a vehicle, a warp's frame),
    // or a warp's end by its rim, followed on through the warps it goes
    // into.
    g.turning = false;
    let mut boxes = Vec::new();
    for (entity, c) in &creatures {
        if c.brain.alive() {
            c.brain.hitboxes(Who::Creature(entity), &mut boxes);
        }
    }
    for h in &mut boxes {
        h.r += 0.25;
    }
    let vehicle = |world: &CollisionWorld, k: u32| {
        let hit = world.boxes().get(k as usize)?;
        rides.iter().find(|(_, r)| r.v.boxes().any(|b| b.pos.distance(hit.pos) < 0.01)).map(|(e, _)| e)
    };
    let boxed = |world: &CollisionWorld, k: u32| match state.warp(k) {
        Some(e) => Some(Hold::Warp(e)),
        None if (k as usize) < state.count() => state.entity(k).map(Hold::Prop),
        None => vehicle(world, k).map(Hold::Vehicle),
    };
    let seen = sighted(&mut world, eye, dir, power.reach, &boxes, boxed);
    let aimed = seen.pick;
    (g.target, g.by) = (aimed.map(|p| p.hold), aimed.and_then(|p| p.by));
    g.via = aimed.filter(|p| p.leg > 0).and_then(|_| seen.legs[0].gate).and_then(|i| world.warps.gate(i)).and_then(entity_of);
    if let Some(pick) = aimed
        && let Some((handle, size)) = body(pick.hold, &rides)
    {
        let (hold, near) = (pick.hold, pick.along);
        if grab {
            if let Some(handle) = handle {
                state.physics.freeze(handle, false);
                // (A warp's end that stays put is weightless from the first.)
                if fixed(hold)
                    && let Some(b) = state.physics.world.bodies.get_mut(handle)
                {
                    b.set_gravity_scale(0.0, true);
                }
            }
            let rot = handle.and_then(|h| state.physics.pose(h)).map_or(Quat::IDENTITY, |p| p.1);
            // Where it is (a vehicle by its middle), to be drawn in from.
            let pos = match handle.and_then(|h| state.physics.world.bodies.get(h)) {
                Some(b) if matches!(hold, Hold::Vehicle(_)) => b.center_of_mass(),
                Some(b) => b.translation(),
                None => creatures.get(hold.entity()).map_or(eye + dir * near, |(_, c)| c.brain.body.pos),
            };
            if let Hold::Creature(e) = hold
                && let Ok((_, mut c)) = creatures.get_mut(e)
            {
                c.brain.held = true;
            }
            // (Seen through warps: where it's seen to be, and turned as it's
            // seen.)
            g.space = seen.legs[pick.leg].map;
            let (pos, rot) = match g.space.is_same() {
                true => (pos, rot),
                false => (g.space.inverse().point(pos), g.space.inverse().rot(rot)),
            };
            g.held = Some(hold);
            g.want = near.clamp(size * 0.87 + HOLD.0, size + HOLD.1);
            g.distance = (pos - eye).dot(dir).max(size * 0.87 + HOLD.0);
            g.turn = facing(hold).inverse() * rot;
            sfx.play(Sound::GravityGrab);
            return;
        }
        if freeze && let Some(handle) = handle {
            // (A warp's end that stays put is fixed already.)
            if !fixed(hold) {
                let on = !state.physics.frozen(handle);
                state.physics.freeze(handle, on);
                sfx.play(Sound::GravityFreeze);
            }
            return;
        }
    }
    if !(throw && g.cooldown <= 0.0) {
        return;
    }
    // A shove for whatever's ahead: a warp's end by its frame or its rim, the
    // nearest creature, or the cube or vehicle the sight ends on.
    g.cooldown = PERIOD;
    combat.since_shot = 0.0;
    player.aim_hold = AIM_HOLD;
    sfx.play(Sound::GravityPunt);
    if let Some(Pick { hold: Hold::Warp(e), by: Some(By::Frame | By::Rim), at, leg, .. }) = aimed {
        let d = seen.dir(leg, dir);
        effects.burst(Burst::Zap, at, -d);
        if let Ok(end) = warps.get(e) {
            let up = world.pull.up(at);
            shove_warp(&mut state.physics, end, at, d + up * 0.15, &power);
        }
        return;
    }
    for k in 0..=seen.leg {
        let (leg, d) = (seen.legs[k], seen.dir(k, dir));
        let upto = if k < seen.leg { seen.span(k) } else { seen.end - leg.before };
        let within = upto.min(power.reach * 0.6 - leg.before);
        if k > 0 && within <= 0.0 {
            break;
        }
        if let Some((h, along)) = first_hit(&boxes, (Side::None, Who::Player), leg.from, d, within)
            && let Who::Creature(entity) = h.who
            && let Ok((_, mut c)) = creatures.get_mut(entity)
        {
            let b = &mut c.brain;
            if b.wound(h.part, 6.0, Who::Player) {
                combat.kills += 1;
            }
            // (Where the crosshair is on it; lifted off its feet, up as it
            // stands.)
            let (up, at) = (b.body.up(), leg.from + d * along);
            b.struck(at, d, 6.0, d * SHOVE + up * 4.0);
            // (Sent flying, it goes limp.)
            b.knocked |= b.body.vel.length() >= KNOCK_SPEED;
            effects.burst(Burst::Zap, at, -d);
            return;
        }
    }
    let Some(wall) = seen.hit else { return };
    let (at, d) = (seen.at(dir), seen.dir(seen.leg, dir));
    effects.burst(Burst::Zap, at, -d);
    // (With a little lift, off the ground it's on: up as it is there.)
    let up = world.pull.up(at);
    if let Some(end) = wall.body.and_then(|k| state.warp(k)).and_then(|e| warps.get(e).ok()) {
        shove_warp(&mut state.physics, end, at, d + up * 0.15, &power);
        return;
    }
    match wall.body {
        Some(k) if (k as usize) < state.count() => {
            let mass = world.boxes().get(k as usize).map_or(30.0, |b| b.mass);
            state.kick(k, at, (d + up * 0.15) * (SHOVE * power.heft(mass) * mass));
        }
        Some(k) => {
            // A vehicle: the one whose box that is.
            if let Some(e) = vehicle(&world, k)
                && let Ok((_, mut ride)) = rides.get_mut(e)
            {
                let mass = ride.v.spec().mass();
                ride.v.knock(at, (d + up * 0.2) * (SHOVE * 0.6 * power.heft(mass)));
            }
        }
        None => {}
    }
}

/// How hard a cube (or a vehicle) of `mass` hurts something it closes on
/// at `closing` m/s (nothing, slower than [`CRUSH`]).
pub fn blow(closing: f32, mass: f32) -> f32 {
    if closing < CRUSH {
        return 0.0;
    }
    ((closing - 4.0) * 2.0 * (mass / 30.0).powf(0.4)).min(200.0)
}

/// Whether a prop closing at `closing` m/s on someone it hurts `dealt` by
/// that knocks them down: fast enough ([`KNOCK_SPEED`]), and hard enough
/// ([`KNOCK_HURT`]).
pub fn knocks_down(closing: f32, dealt: f32) -> bool {
    closing >= KNOCK_SPEED && dealt >= KNOCK_HURT
}

/// Props going fast hurt whoever they hit, and are slowed by it. (Not the
/// player by the one in the gravity gun's hold, nor by one that's being
/// stood on, nor by the ball on the end of their own chain.)
#[allow(clippy::too_many_arguments)]
pub fn crush(
    time: Res<Time>,
    game: Res<GameState>,
    world: Res<CollisionWorld>,
    mut state: ResMut<Props>,
    mut player: ResMut<Player>,
    (grip, chain): (Res<Grip>, Res<crate::chain::Chain>),
    mut combat: ResMut<Combat>,
    mut effects: ResMut<Effects>,
    mut sfx: ResMut<Sfx>,
    mut creatures: Query<(Entity, &mut Creature)>,
    mut recent: Local<Vec<(Entity, Who, f32)>>,
) {
    if !game.simulating() {
        return;
    }
    let dt = time.delta_secs();
    recent.retain_mut(|r| {
        r.2 -= dt;
        r.2 > 0.0
    });
    let count = state.count().min(world.boxes().len());
    if !world.boxes()[..count].iter().any(|b| b.vel.length() >= CRUSH) {
        return;
    }
    let mut boxes = Vec::new();
    if player.seat.is_none() {
        boxes.push((Hitbox::player(&player), player.vel));
    }
    for (entity, c) in &creatures {
        if c.brain.alive() {
            let from = boxes.len();
            let mut own = Vec::new();
            c.brain.hitboxes(Who::Creature(entity), &mut own);
            boxes.extend(own.into_iter().map(|h| (h, c.brain.body.vel)));
            debug_assert!(boxes.len() >= from);
        }
    }
    for (k, &obb) in world.boxes()[..count].iter().enumerate() {
        let Some(cube) = state.entity(k as u32).filter(|_| obb.vel.length() >= CRUSH) else { continue };
        for (h, vel) in &boxes {
            let (on_body, on_cube) = closest_segment_box(h.a, h.b, &obb);
            if on_body.distance(on_cube) > h.r + 0.1 || recent.iter().any(|r| r.0 == cube && r.1 == h.who) {
                continue;
            }
            let towards = ((h.a + h.b) * 0.5 - obb.pos).normalize_or(Vec3::Y);
            let closing = (obb.point_velocity(on_cube) - *vel).dot(towards);
            let damage = blow(closing, obb.mass);
            if damage <= 0.0 {
                continue;
            }
            match h.who {
                Who::Player => {
                    if grip.held() == Some(cube) || player.ground_body == Some(k as u32) || chain.ball == Some(cube) {
                        continue;
                    }
                    combat.hurt(damage * 0.5);
                    // (Hit hard by it: knocked down, the ragdoll pushed as a
                    // creature's would be, where it struck; off its feet, up
                    // as it stands.)
                    player.knocked |= knocks_down(closing, damage * 0.5);
                    let up = player.up();
                    player.struck(on_body, towards * (closing * 0.5) + up * 2.0, Vec3::ZERO);
                }
                Who::Creature(entity) => {
                    let Ok((_, mut c)) = creatures.get_mut(entity) else { continue };
                    let b = &mut c.brain;
                    b.violent();
                    if b.wound(h.part, damage, Who::Player) {
                        combat.kills += 1;
                    }
                    let up = b.body.up();
                    b.struck(on_body, towards, damage, towards * (closing * 0.5) + up * 2.0);
                    // (Hit hard by it, and alive: knocked down.)
                    b.knocked |= knocks_down(closing, damage);
                    effects.impact(on_cube, towards, towards, crate::effects::Struck::Creature(h.side), false);
                    sfx.cry(b.species, Cry::Hurt, b.body.pos, 1.0);
                }
            }
            recent.push((cube, h.who, 0.5));
            sfx.cue(state.stuff(k as u32).map_or(Sound::Thud, Sound::thud), Some(on_cube), (closing / 15.0).clamp(0.4, 1.3), 1.0);
            state.kick(k as u32, on_cube, -towards * (closing * 0.6 * obb.mass.min(80.0)));
        }
    }
}

/// What the gravity gun shows: a wavering beam to what it holds (on
/// through the warps the sight goes through to it), and an outline round
/// what it could pick up. A warp's end is outlined round its edge: its bars
/// too, taken by its frame; and the inside of its rim, taken by its rim. One
/// gone into to reach what's picked up is outlined faintly, and so is where
/// a warp's end held would be put down if it were let go of now.
#[allow(clippy::too_many_arguments)]
pub fn show(
    mut gizmos: Gizmos<EffectGizmos>,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    grip: Res<Grip>,
    state: Res<Props>,
    props: Query<&Prop>,
    rides: Query<&Ride>,
    creatures: Query<&Creature>,
    (warps, world): (Query<&Warp>, Res<CollisionWorld>),
) {
    if settings.weapon != Weapon::Gravity || !game.playing() {
        return;
    }
    let glow = Color::srgba(0.55, 0.9, 1.0, 0.8);
    let faint = Color::srgba(0.55, 0.9, 1.0, 0.18);
    let eye = player.sight().0;
    // A warp's end: what it is, where it is and how it's turned.
    let end = |e: Entity| -> Option<(Warp, Vec3, Quat)> {
        let w = *warps.get(e).ok()?;
        let (pos, rot) = state.physics.pose(w.body)?;
        Some((w, pos, rot))
    };
    // Its outline, in `color` (a warp's end as it's taken: `by`), and where
    // its middle is.
    let outline = |gizmos: &mut Gizmos<EffectGizmos>, hold: Hold, color: Color, by: Option<By>| -> Option<Vec3> {
        let mut draw = |body: &crate::collision::Obb| match body.form {
            crate::collision::Form::Ball(r) => {
                gizmos.sphere(Isometry3d::from_translation(body.pos), r * 1.01, color);
            }
            _ => gizmos.cube(Transform { translation: body.pos, rotation: body.rot, scale: body.half * 2.02 }, color),
        };
        match hold {
            Hold::Prop(e) => {
                let p = props.get(e).ok()?;
                let body = state.physics.solid(p.body, p.shape)?;
                draw(&body);
                Some(body.pos)
            }
            Hold::Vehicle(e) => {
                let v = &rides.get(e).ok()?.v;
                v.boxes().for_each(|b| draw(&b));
                Some(v.pos + v.rot * Vec3::Y * (v.spec().boxes[0].at.y))
            }
            Hold::Creature(e) => {
                let c = creatures.get(e).ok()?;
                let mut boxes = Vec::new();
                c.brain.hitboxes(Who::Creature(e), &mut boxes);
                for h in &boxes {
                    let (mid, along) = ((h.a + h.b) * 0.5, h.b - h.a);
                    let rot = Quat::from_rotation_arc(Vec3::Y, along.normalize_or(Vec3::Y));
                    gizmos.primitive_3d(&Capsule3d::new(h.r * 1.05, along.length()), Isometry3d::new(mid, rot), color);
                }
                Some(c.brain.body.pos)
            }
            Hold::Warp(e) => {
                let (w, pos, rot) = end(e)?;
                let half = w.pair.half();
                rectangle(gizmos, pos, rot, half, color, eye);
                if by == Some(By::Rim) {
                    rectangle(gizmos, pos, rot, (half - Vec2::splat(rim(half))).max(Vec2::ZERO), color, eye);
                }
                if let Some(thick) = w.pair.bars().filter(|_| !matches!(by, Some(By::Rim | By::Middle))) {
                    for (middle, h) in warp::bars(half, thick) {
                        gizmos.cube(Transform { translation: pos + rot * middle, rotation: rot, scale: h * 2.02 }, color);
                    }
                }
                Some(pos)
            }
        }
    };
    if let Some(hold) = grip.held
        && let Some(middle) = outline(&mut gizmos, hold, glow, None)
    {
        // From the gun to it, in a few wavering pieces: to where it's seen,
        // through the warps the sight goes through to it.
        let (_, dir) = player.sight();
        let seen = if grip.space.is_same() { middle } else { grip.space.inverse().point(middle) };
        let from = crate::combat::muzzle(&player, Weapon::Gravity, game.models, player.fov(settings.fov), seen);
        let t = time.elapsed_secs();
        // (Wavering across it and up and down, as the holder stands.)
        let up = player.up();
        let across = dir.cross(up).normalize_or(player.frame.out(Vec3::X));
        let pieces = 8;
        // (Not followed through the warp's end that's held itself.)
        let legs = if matches!(hold, Hold::Warp(_)) || grip.space.is_same() { None } else { Some(world.warps.legs(from, seen)) };
        match legs.filter(|l| l.len() > 1) {
            None => {
                let at = |k: usize| {
                    let f = k as f32 / pieces as f32;
                    let wave = (f * std::f32::consts::PI).sin() * 0.06 * (1.0 + 2.0 * grip.strain);
                    from.lerp(seen, f) + (across * (t * 23.0 + f * 9.0).sin() + up * (t * 17.0 + f * 7.0).cos()) * wave
                };
                for k in 0..pieces {
                    gizmos.line(at(k), at(k + 1), glow);
                }
            }
            Some(legs) => {
                let total = legs.iter().map(Leg::length).sum::<f32>().max(1e-3);
                for leg in &legs {
                    let n = ((pieces as f32 * leg.length() / total).ceil() as usize).max(1);
                    let (across, up) = (leg.map.dir(across), leg.map.dir(up));
                    let at = |j: usize| {
                        let f = (leg.before + leg.length() * j as f32 / n as f32) / total;
                        let wave = (f * std::f32::consts::PI).sin() * 0.06 * (1.0 + 2.0 * grip.strain);
                        leg.at(j as f32 / n as f32) + (across * (t * 23.0 + f * 9.0).sin() + up * (t * 17.0 + f * 7.0).cos()) * wave
                    };
                    for j in 0..n {
                        gizmos.line(at(j), at(j + 1), glow);
                    }
                }
            }
        }
        // Where the warp's end held would be put down, and from each of its
        // corners to where it'd go (seen round it, held in front of it).
        if let (Hold::Warp(e), Some((at, rot))) = (hold, grip.snap)
            && let Some((w, pos, held)) = end(e)
        {
            rectangle(&mut gizmos, at, rot, w.pair.half(), faint, eye);
            let put = Gate::new(at, rot, w.pair.half()).corners();
            for corner in Gate::new(pos, held, w.pair.half()).corners() {
                let to = put.into_iter().min_by(|a, b| a.distance_squared(corner).total_cmp(&b.distance_squared(corner))).unwrap_or(corner);
                gizmos.line(corner, to, faint);
            }
        }
    } else if let Some(hold) = grip.target {
        let body = match hold {
            Hold::Prop(e) => props.get(e).ok().map(|p| p.body),
            Hold::Vehicle(e) => rides.get(e).ok().and_then(|r| r.v.body),
            Hold::Creature(_) => None,
            // (One that stays where it's put is fixed: not shown frozen.)
            Hold::Warp(e) => warps.get(e).ok().filter(|w| w.pair.falling()).map(|w| w.body),
        };
        let frozen = body.is_some_and(|b| state.physics.frozen(b));
        outline(&mut gizmos, hold, if frozen { Color::srgba(0.6, 0.75, 1.0, 0.5) } else { Color::srgba(0.55, 0.9, 1.0, 0.3) }, grip.by);
        // (Seen through a warp: that one, faintly.)
        if let Some((w, pos, rot)) = grip.via.and_then(end) {
            rectangle(&mut gizmos, pos, rot, w.pair.half(), faint, eye);
        }
    }
}

/// The edge of a rectangle `half` its size each way, at `pos` turned `rot`
/// (in its own x and y), a centimetre out of its plane towards `eye`: a
/// warp's surface is drawn a shade nearer than it is (see
/// [`crate::warps`]), and would hide lines in its plane.
fn rectangle(gizmos: &mut Gizmos<EffectGizmos>, pos: Vec3, rot: Quat, half: Vec2, color: Color, eye: Vec3) {
    let normal = rot * Vec3::Z;
    let lift = normal * (0.01 * normal.dot(eye - pos).signum());
    let corners = Gate::new(pos + lift, rot, half).corners();
    for k in 0..4 {
        gizmos.line(corners[k], corners[(k + 1) % 4], color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{Physics, Shape, Stuff};
    use rapier3d::prelude::RigidBodyHandle;

    const DT: f32 = 1.0 / 60.0;

    fn floor() -> CollisionWorld {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-100.0, -100.0), at(100.0, -100.0), at(100.0, 100.0), at(-100.0, 100.0));
        // A wall across z = -6, 4 m high.
        let w = |x: f32, y: f32| Vec3::new(x, y, -6.0);
        let (e, f, g, h) = (w(-50.0, 0.0), w(50.0, 0.0), w(50.0, 4.0), w(-50.0, 4.0));
        CollisionWorld::new(vec![[a, c, b], [a, d, c], [e, f, g], [e, g, h]], 2.0)
    }

    /// Carry `body` towards `target` for `seconds`, as the gun does.
    fn carried(physics: &mut Physics, body: RigidBodyHandle, target: Vec3, want: Quat, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            let b = &mut physics.world.bodies[body];
            let (pos, rot, mass) = (b.translation(), *b.rotation(), b.mass());
            b.set_gravity_scale(0.0, true);
            b.set_linvel(Power::default().carry(pos, target, Vec3::ZERO, mass), true);
            b.set_angvel(turn_to(rot, want), true);
            physics.step(DT);
        }
    }

    #[test]
    fn held_crates_come_to_hand_and_stay_there() {
        let mut physics = Physics::new();
        physics.set_world(floor().triangles());
        let crate_at = |physics: &mut Physics, pos: Vec3, size: f32| physics.add(Shape::Box(Vec3::splat(size)), Stuff::Crate, pos, Quat::IDENTITY);
        let at = |physics: &Physics, b: RigidBodyHandle| physics.pose(b).map_or(Vec3::NAN, |p| p.0);
        let body = crate_at(&mut physics, Vec3::new(3.0, 0.5, -3.0), 1.0);
        // Up off the floor to where it's held, turned as asked, and it
        // stays: weightless, not sagging or wandering.
        let target = Vec3::new(0.0, 1.8, -3.0);
        let want = Quat::from_rotation_y(0.6) * Quat::from_rotation_x(0.3);
        carried(&mut physics, body, target, want, 1.5);
        let turned = physics.pose(body).map_or(10.0, |p| p.1.angle_between(want));
        assert!(at(&physics, body).distance(target) < 0.03 && turned < 0.03, "at {} turned {turned}", at(&physics, body));
        let was = at(&physics, body);
        carried(&mut physics, body, target, want, 1.0);
        assert!(at(&physics, body).distance(was) < 0.01, "drifted to {}", at(&physics, body));
        // Asked to go through the wall, it stops against it.
        carried(&mut physics, body, Vec3::new(0.0, 1.8, -9.0), want, 1.5);
        assert!(at(&physics, body).z > -6.0 + 0.4, "through the wall at {}", at(&physics, body));
        // A heavy one comes slower.
        let heavy = crate_at(&mut physics, Vec3::new(20.0, 1.5, 20.0), 3.0);
        let light = crate_at(&mut physics, Vec3::new(20.0, 0.5, 30.0), 1.0);
        carried(&mut physics, heavy, Vec3::new(40.0, 5.0, 20.0), Quat::IDENTITY, 0.5);
        let heavy = at(&physics, heavy);
        carried(&mut physics, light, Vec3::new(40.0, 5.0, 30.0), Quat::IDENTITY, 0.5);
        let light = at(&physics, light);
        assert!(heavy.x < light.x - 3.0 && heavy.x > 22.0, "heavy at {heavy}, light at {light}");
    }

    #[test]
    fn creatures_and_vehicles_are_held_too() {
        // A walker comes up off the floor to where it's held and hangs there,
        // as a crate does, doing nothing for itself; against the wall, no
        // further.
        let mut world = floor();
        let mut rng = crate::maze::Rng::new(3);
        let mut walker = crate::enemies::Brain::new(Species::Walker, Vec3::new(3.0, 0.86, -2.0), 1.0, &mut rng);
        let hold = |b: &mut crate::enemies::Brain, world: &mut CollisionWorld, target: Vec3, seconds: f32| {
            for _ in 0..(seconds / DT) as usize {
                let vel = Power::default().carry(b.body.pos, target, Vec3::ZERO, weight(b.species));
                b.carry(world, vel, DT);
            }
        };
        let target = Vec3::new(0.0, 2.5, -2.0);
        hold(&mut walker, &mut world, target, 1.5);
        assert!(walker.held && walker.body.pos.distance(target) < 0.05, "at {}", walker.body.pos);
        hold(&mut walker, &mut world, Vec3::new(0.0, 2.5, -9.0), 1.5);
        assert!(walker.body.pos.z > -6.0 + crate::player::RADIUS - 0.01, "through the wall at {}", walker.body.pos);
        walker.release(Vec3::NEG_X * 10.0);
        assert!(!walker.held && walker.body.coast && walker.body.vel.x < -9.0);
        // A car comes too, slower than a crate.
        let mut physics = Physics::new();
        physics.set_world(floor().triangles());
        let mut car = crate::vehicles::Vehicle::new(crate::vehicles::Kind::Sedan, Vec3::new(20.0, 0.0, 20.0), Quat::IDENTITY);
        car.enter(&mut physics);
        let cube = physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, Vec3::new(20.0, 0.5, 30.0), Quat::IDENTITY);
        let body = car.body.expect("in it");
        // (Its weight's worked out at the first step.)
        physics.step(DT);
        carried(&mut physics, body, Vec3::new(40.0, 5.0, 20.0), Quat::IDENTITY, 0.5);
        carried(&mut physics, cube, Vec3::new(40.0, 5.0, 30.0), Quat::IDENTITY, 0.5);
        let (car, cube) = (physics.pose(body).expect("there").0, physics.pose(cube).expect("there").0);
        assert!(car.x < cube.x - 3.0 && car.x > 21.0 && car.y > 0.5, "the car at {car}, the crate at {cube}");
    }

    #[test]
    fn crates_picked_up_far_off_are_drawn_in_not_let_go() {
        // Picked up from well beyond where they're held, a light crate and a
        // heavy (slow) stone one come to hand, never falling far enough
        // behind the hold to be let go of on the way.
        let (eye, dir, power) = (Vec3::new(0.0, 1.5, 0.0), Vec3::X, Power::default());
        for (far, stuff, seconds) in [(18.0, Stuff::Crate, 2.0), (60.0, Stuff::Crate, 4.0), (30.0, Stuff::Stone, 8.0)] {
            let mut physics = Physics::new();
            physics.set_world(floor().triangles());
            let body = physics.add(Shape::Box(Vec3::ONE), stuff, Vec3::new(far, 0.5, 0.0), Quat::IDENTITY);
            let size = Shape::Box(Vec3::ONE).size();
            // (As the gun picks it up: held where it is, wanted near.)
            let nearest = size * 0.87 + HOLD.0;
            let want = (far - 0.5).clamp(nearest, size + HOLD.1);
            let mut distance = (physics.world.bodies[body].translation() - eye).dot(dir).max(nearest);
            let mut worst = 0.0f32;
            for _ in 0..(seconds / DT) as usize {
                let b = &mut physics.world.bodies[body];
                let (pos, mass) = (b.translation(), b.mass());
                distance = power.draw(distance, want, mass, DT);
                let target = hold_point(&mut floor(), eye, dir, distance, size).at;
                worst = worst.max(pos.distance(target));
                b.set_gravity_scale(0.0, true);
                b.set_linvel(power.carry(pos, target, Vec3::ZERO, mass), true);
                physics.step(DT);
            }
            let at = physics.pose(body).expect("there").0;
            assert!(worst < LET_GO * 0.7, "{stuff:?} from {far} m: {worst} m behind");
            assert!(at.distance(eye + dir * want) < 0.1, "{stuff:?} from {far} m: at {at}");
        }
    }

    #[test]
    fn on_the_side_of_a_ball_what_is_held_hangs_weightless_turned_as_the_holder_faces() {
        // Standing on the side of a ball 10 m round (up along x), holding a
        // crate turned a little: it's carried to in front of the view and
        // hangs there weightless, turned as it would be held by someone
        // facing that way on level ground (by the holder's own frame, not
        // the world's axes). Let go, it falls to the ball, not down.
        use crate::procedural::pull::{Field, Frame, Mass};
        use bevy::ecs::system::RunSystemOnce;
        use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
        let r = 10.0;
        let tris = crate::physics::tests::globe(Vec3::ZERO, r, 48, false);
        let field = Field::new(vec![Mass::ball(Vec3::ZERO, r)]);
        let mut player = Player::default();
        (player.frame, player.yaw, player.pos) = (Frame::upright(Vec3::X), 0.4, Vec3::X * (r + 0.85));
        let (eye, dir) = player.sight();
        // (Picked up a little way off where it's held.)
        let mut props = Props::default();
        props.physics.set_world(&tris);
        props.physics.set_field(field.clone());
        let body = props.physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, eye + dir * 3.0 + Vec3::new(-0.6, 0.4, 0.5), Quat::from_rotation_arc(Vec3::Y, Vec3::X));
        let mut world = CollisionWorld::new(tris, 2.0);
        world.pull = field;
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(DT));
        w.insert_resource(time);
        w.init_resource::<ButtonInput<KeyCode>>();
        w.init_resource::<ButtonInput<MouseButton>>();
        w.init_resource::<AccumulatedMouseMotion>();
        w.init_resource::<AccumulatedMouseScroll>();
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Gravity, ..default() });
        w.insert_resource(player);
        w.insert_resource(Combat::default());
        w.insert_resource(world);
        w.insert_resource(props);
        w.insert_resource(Effects::default());
        w.insert_resource(Sfx::default());
        w.insert_resource(crate::ragdoll::Ragdolls::default());
        w.insert_resource(crate::chain::Chain::default());
        let e = w.spawn(Prop { body, shape: Shape::Box(Vec3::ONE), stuff: Stuff::Crate, health: 100.0 }).id();
        let turn = Quat::from_rotation_x(0.5);
        w.insert_resource(Grip { held: Some(Hold::Prop(e)), distance: 3.0, want: 3.0, turn, armed: [true; 3], ..default() });
        let pose = |w: &World| w.resource::<Props>().physics.pose(body).expect("there");
        for _ in 0..90 {
            w.run_system_once(wield).unwrap();
            w.resource_mut::<Props>().physics.step(DT);
        }
        let p = w.resource::<Player>();
        let (eye, dir) = p.sight();
        let (want, level) = (p.frame.turned(p.yaw) * turn, Quat::from_rotation_y(p.yaw) * turn);
        let (at, rot) = pose(&w);
        assert!(at.distance(eye + dir * 3.0) < 0.05, "held at {at}, not {}", eye + dir * 3.0);
        assert!(rot.angle_between(want) < 0.03 && rot.angle_between(level) > 0.5, "turned {rot}, not {want}");
        let was = at;
        for _ in 0..30 {
            w.run_system_once(wield).unwrap();
            w.resource_mut::<Props>().physics.step(DT);
        }
        assert!(pose(&w).0.distance(was) < 0.01, "sagged to {}", pose(&w).0);
        // Put away: let go of gently, its weight back.
        w.resource_mut::<PlayerSettings>().weapon = Weapon::Empty;
        w.run_system_once(wield).unwrap();
        for _ in 0..150 {
            w.resource_mut::<Props>().physics.step(DT);
        }
        let (at, _) = pose(&w);
        assert!((at.length() - (r + 0.5)).abs() < 0.05 && at.normalize().dot(was.normalize()) > 0.99, "let go, fell to {at}");
        w.run_system_once(crush).unwrap();
    }

    #[test]
    fn held_things_stop_short_of_walls() {
        let mut world = floor();
        let eye = Vec3::new(0.0, 1.5, 0.0);
        // In the open: as far as asked; at the wall: this side of it.
        assert!(hold_point(&mut world, eye, Vec3::X, 5.0, 1.0).at.distance(Vec3::new(5.0, 1.5, 0.0)) < 1e-4);
        let at = hold_point(&mut world, eye, Vec3::NEG_Z, 9.0, 1.0).at;
        assert!((at.z + 5.5).abs() < 1e-3, "{at}");
        // Right up against it: no nearer than its own size.
        let at = hold_point(&mut world, Vec3::new(0.0, 1.5, -5.8), Vec3::NEG_Z, 3.0, 1.0).at;
        assert!((at.z + 6.3).abs() < 1e-3, "{at}");
    }

    #[test]
    fn fast_cubes_hurt_and_slow_ones_dont() {
        assert_eq!(blow(3.0, 30.0), 0.0);
        assert_eq!(blow(CRUSH - 0.01, 3000.0), 0.0);
        // A crate thrown by the gun: a good knock. Heavier, harder; never
        // beyond all measure.
        let thrown = blow(THROW, 30.0);
        assert!((35.0..60.0).contains(&thrown), "{thrown}");
        assert!(blow(12.0, 240.0) > blow(12.0, 30.0) * 2.0 && blow(50.0, 5000.0) <= 200.0);
        // It knocks down whoever it hurts enough, going fast enough: the
        // crate thrown does; a board off one (half a kilo) going as fast
        // doesn't, nor a crate that only just hurts, nor anything slow.
        assert!(knocks_down(THROW, thrown) && !knocks_down(THROW, blow(THROW, 0.5)), "a board: {}", blow(THROW, 0.5));
        assert!(!knocks_down(7.0, blow(7.0, 30.0)) && !knocks_down(KNOCK_SPEED - 0.1, 50.0) && knocks_down(KNOCK_SPEED, KNOCK_HURT));
        // Light ones go at full speed; heavy ones less.
        let power = Power::default();
        assert_eq!(power.heft(30.0), 1.0);
        assert!((power.heft(600.0) - 0.5).abs() < 1e-6);
        // Without limit: anything at full speed.
        let settings = PlayerSettings { gravity_unlimited_strength: true, ..default() };
        assert_eq!(Power::of(&settings).heft(1e6), 1.0);
        assert!(!Power::of(&settings).lets_go && power.lets_go);
    }

    /// So many things for the tests to be: entities of a world of their own.
    fn things<const N: usize>() -> [Entity; N] {
        let mut w = World::new();
        std::array::from_fn(|_| w.spawn_empty().id())
    }

    /// A warp's end as big as most, the end `id`, stood like a door at `at`,
    /// its front facing `front`.
    fn door(at: Vec3, front: Vec3, id: Entity) -> Gate {
        Gate { id: id.to_bits(), ..Gate::new(at, warp::facing(front, Vec3::Y, Vec3::NEG_Z), Vec2::new(0.7, 1.1)) }
    }

    /// A box `half` its size each way at `at`, as a crate's is.
    fn solid(at: Vec3, half: Vec3) -> crate::collision::Obb {
        crate::collision::Obb { pos: at, rot: Quat::IDENTITY, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form: crate::collision::Form::Cuboid }
    }

    #[test]
    fn the_sight_takes_a_warps_end_by_its_rim_or_its_frame_and_reaches_on_through_its_middle() {
        // A doorway 3 m ahead facing the eye, its other end 20 m east facing
        // the same way: what goes into the one comes out of the other going
        // back south. A crate 2 m out of that, a little east of its middle,
        // and a bar of a frame round the first end's east edge.
        let [a, b, c, d, cube] = things();
        let eye = Vec3::new(0.0, 1.5, 0.0);
        let mut world = floor();
        world.warps = Warps::with_pairs(&[(door(Vec3::new(0.0, 1.5, -3.0), Vec3::Z, a), door(Vec3::new(20.0, 1.5, -3.0), Vec3::Z, b))]);
        world.boxes_mut().extend([solid(Vec3::new(20.4, 1.5, -1.0), Vec3::splat(0.5)), solid(Vec3::new(0.73, 1.5, -3.0), Vec3::new(0.03, 1.16, 0.03))]);
        let boxed = |_: &CollisionWorld, k: u32| [Hold::Prop(cube), Hold::Warp(a)].get(k as usize).copied();
        let look = |world: &mut CollisionWorld, to: Vec3| sighted(world, eye, (to - eye).normalize(), 20.0, &[], boxed).pick;
        // Through its middle: the crate, out of the other end.
        let p = look(&mut world, Vec3::new(0.0, 1.5, -3.0)).expect("the crate");
        assert!(p.hold == Hold::Prop(cube) && p.by.is_none() && p.leg == 1 && (p.along - 4.5).abs() < 0.01, "{p:?}");
        assert!(p.at.distance(Vec3::new(20.0, 1.5, -1.5)) < 0.01, "{p:?}");
        // Near its edge: the end itself, by its rim (a fifth of its width in);
        // at its top, likewise.
        let p = look(&mut world, Vec3::new(0.6, 1.5, -3.0)).expect("the rim");
        assert!(p.hold == Hold::Warp(a) && p.by == Some(By::Rim) && p.leg == 0 && (p.along - eye.distance(Vec3::new(0.6, 1.5, -3.0))).abs() < 0.01, "{p:?}");
        assert!(look(&mut world, Vec3::new(0.0, 2.45, -3.0)).is_some_and(|p| p.hold == Hold::Warp(a) && p.by == Some(By::Rim)));
        // Through its middle where there's nothing beyond (in east of the
        // middle, out west of the other's, past the crate): the end itself.
        let p = look(&mut world, Vec3::new(0.3, 1.5, -3.0)).expect("the end");
        assert!(p.hold == Hold::Warp(a) && p.by == Some(By::Middle) && p.leg == 0, "{p:?}");
        // On its frame: the end, by that.
        let p = look(&mut world, Vec3::new(0.73, 1.5, -3.0)).expect("the frame");
        assert!(p.hold == Hold::Warp(a) && p.by == Some(By::Frame), "{p:?}");
        // A closed end is gone straight through: by its middle, what's behind
        // it, or, with nothing behind it but the wall, the end itself; by its
        // rim, the end.
        let mut one_way = floor();
        one_way.warps = Warps::with_pairs(&[(door(Vec3::new(20.0, 1.5, 5.0), Vec3::Z, c), Gate { open: false, ..door(Vec3::new(0.0, 1.5, -3.0), Vec3::Z, d) })]);
        one_way.boxes_mut().push(solid(Vec3::new(0.0, 1.0, -4.5), Vec3::splat(0.5)));
        let p = look(&mut one_way, Vec3::new(0.0, 1.2, -3.0)).expect("the crate");
        assert!(p.hold == Hold::Prop(cube) && p.leg == 0 && (p.along - Vec3::new(0.0, -0.4, -4.0).length()).abs() < 0.01, "{p:?}");
        let p = look(&mut one_way, Vec3::new(0.0, 2.0, -3.0)).expect("the end");
        assert!(p.hold == Hold::Warp(d) && p.by == Some(By::Middle), "{p:?}");
        assert!(look(&mut one_way, Vec3::new(0.0, 2.45, -3.0)).is_some_and(|p| p.hold == Hold::Warp(d) && p.by == Some(By::Rim)));
        // With no warps: the crate straight ahead, as ever.
        let mut plain = floor();
        plain.boxes_mut().push(solid(Vec3::new(0.0, 1.5, -4.5), Vec3::splat(0.5)));
        let seen = sighted(&mut plain, eye, Vec3::NEG_Z, 20.0, &[], boxed);
        assert!(seen.legs.len() == 1 && seen.pick.is_some_and(|p| p.hold == Hold::Prop(cube) && p.along == seen.end) && (seen.end - 4.0).abs() < 1e-4);
    }

    #[test]
    fn held_out_into_a_warp_a_crate_hangs_out_of_the_other_end_and_is_brought_there_from_its_own_side() {
        // A doorway 3 m ahead facing the eye; its other end 20 m east, facing
        // north 2 m short of the wall across z = -6: what goes into the one
        // comes out of the other going on north, towards the wall.
        let [a, b] = things();
        let (eye, dir) = (Vec3::new(0.0, 1.5, 0.0), Vec3::NEG_Z);
        let mut world = floor();
        world.warps = Warps::with_pairs(&[(door(Vec3::new(0.0, 1.5, -3.0), Vec3::Z, a), door(Vec3::new(20.0, 1.5, -4.0), Vec3::NEG_Z, b))]);
        // Held 4 m out: a metre out of the other end (and the millimetre
        // what comes out of an end is put clear of it).
        let held = hold_point(&mut world, eye, dir, 4.0, 1.0);
        assert!(held.leg == 1 && held.at.distance(Vec3::new(20.0, 1.5, -5.0)) < 2e-3 && held.wall.is_none(), "{held:?}");
        // 5 m out: the wall's 2 m out of the other end, so short of that, by
        // half its size.
        let held = hold_point(&mut world, eye, dir, 5.0, 1.0);
        assert!(held.leg == 1 && held.at.distance(Vec3::new(20.0, 1.5, -5.5)) < 2e-3 && held.wall.is_some_and(|w| w.0 == 1), "{held:?}");
        // Just this side of the doorway with the point 10 cm out of the
        // other end: brought to the point's image 10 cm into the doorway, not
        // to the point 20 m off. Once it's through, to the point itself.
        let held = hold_point(&mut world, eye, dir, 3.1, 1.0);
        let (to, behind, side) = held.nearest(Vec3::new(0.0, 1.5, -2.95));
        assert!(side == 0 && to.distance(Vec3::new(0.0, 1.5, -3.1)) < 2e-3 && (behind - 0.15).abs() < 2e-3, "{to} {behind}");
        let (to, behind, side) = held.nearest(Vec3::new(20.0, 1.5, -4.2));
        assert!(side == 1 && to == held.at && (behind - 0.1).abs() < 2e-3, "{to} {behind}");
        // Wound in to 2 m, 4 m this side of the doorway: what's still just
        // out of the other end is brought back into it (its image 4 m in, a
        // little nearer than it may be let go); stepped well back, the line
        // goes nowhere near the doorway, and what's left on the far side is
        // as far off as it is.
        let held = hold_point(&mut world, eye + Vec3::Z * 3.0, dir, 2.0, 1.0);
        let (to, behind, side) = held.nearest(Vec3::new(20.0, 1.5, -4.2));
        assert!(held.leg == 0 && side == 1 && to.distance(Vec3::new(20.0, 1.5, 0.0)) < 2e-3 && behind < LET_GO, "{to} {behind}");
        let held = hold_point(&mut world, eye + Vec3::Z * 6.0, dir, 2.0, 1.0);
        assert!(held.legs.len() == 1 && held.nearest(Vec3::new(20.0, 1.5, -4.2)).1 > 19.0);
        // Out of an end facing east, going east: so its speed, and how it's
        // turned (what faced north faces east).
        let mut turned = floor();
        turned.warps = Warps::with_pairs(&[(door(Vec3::new(0.0, 1.5, -3.0), Vec3::Z, a), door(Vec3::new(20.0, 1.5, 3.0), Vec3::X, b))]);
        let held = hold_point(&mut turned, eye, dir, 4.0, 1.0);
        let space = held.map();
        assert!(held.at.distance(Vec3::new(21.0, 1.5, 3.0)) < 2e-3, "{held:?}");
        assert!(dir_in(&space, dir).distance(Vec3::X) < 1e-5 && (rot_in(&space, Quat::IDENTITY) * Vec3::NEG_Z).distance(Vec3::X) < 1e-5);
        // With no warps: one leg, and brought to the point itself, as ever.
        let mut plain = floor();
        let (slant, far) = (hold_point(&mut plain, eye, Vec3::new(0.3, -0.1, -1.0).normalize(), 4.0, 1.0), hold_point(&mut plain, eye, dir, 9.0, 1.0));
        assert!(slant.legs.len() == 1 && slant.nearest(Vec3::ONE) == (slant.at, Vec3::ONE.distance(slant.at), 0) && slant.map().is_same());
        assert!(far.at.distance(eye + dir * (6.0 - 0.5)) < 1e-4 && far.wall.is_some_and(|w| w.0 == 0 && w.2 == Vec3::Z), "{far:?}");
        assert!(dir_in(&Map::SAME, Vec3::new(-0.0, 1e-30, 3.0)).to_array().map(f32::to_bits) == [(-0.0f32).to_bits(), 1e-30f32.to_bits(), 3.0f32.to_bits()]);
    }

    #[test]
    fn a_warps_end_held_is_never_followed_through_its_own_pair() {
        let [a, b, c, d] = things();
        let first = (door(Vec3::new(0.0, 1.5, -3.0), Vec3::Z, a), door(Vec3::new(20.0, 1.5, -3.0), Vec3::Z, b));
        let warps = Warps::with_pairs(&[first, (door(Vec3::new(0.0, 1.5, 3.0), Vec3::NEG_Z, c), door(Vec3::new(-20.0, 1.5, 3.0), Vec3::NEG_Z, d))]);
        // Held by either end of the first pair: only the second's left, each
        // of its ends the other's twin; lines through the first pair's ends
        // go straight on.
        let (from, north, south) = (Vec3::new(0.0, 1.5, 0.0), Vec3::new(0.0, 1.5, -6.0), Vec3::new(0.0, 1.5, 6.0));
        assert!(warps.legs(from, north).len() == 2 && warps.legs(from, south).len() == 2);
        for held in [a, b] {
            let left = without(&warps, held.to_bits());
            let gates = left.gates();
            assert!(gates.len() == 2 && gates[0].id == c.to_bits() && gates[0].twin == 1 && gates[1].twin == 0 && left.open(0) && left.open(1));
            assert!(left.legs(from, north).len() == 1 && left.legs(from, south).len() == 2);
        }
        // Held by neither: all of them.
        assert_eq!(without(&warps, Entity::PLACEHOLDER.to_bits()).gates(), warps.gates());
    }

    #[test]
    fn a_warps_end_let_go_near_a_wall_and_nearly_flat_with_it_is_put_flat_on_it() {
        use std::f32::consts::PI;
        // The wall across z = -6 faces south; held 10 cm off it, turned a
        // little off flat with it, its length a little off up.
        let mut world = floor();
        let (eye, dir) = (Vec3::new(0.0, 1.5, -4.0), Vec3::NEG_Z);
        let aimed = along_sight(&mut world, eye, dir, 1.9, 1.9 + SNAP, FLAT, FLAT);
        let tilted = |deg: f32| Quat::from_rotation_y(deg.to_radians()) * Quat::from_rotation_z(0.1);
        let pos = Vec3::new(0.2, 1.4, -5.9);
        let (at, rot) = snap(&aimed, 0, pos, tilted(10.0)).expect("put on the wall");
        assert!(at.distance(Vec3::new(0.2, 1.4, -6.0 + FLAT)) < 1e-4 && (rot * Vec3::Z).distance(Vec3::Z) < 1e-5, "{at} {rot}");
        assert!((rot * Vec3::Y).distance((tilted(10.0) * Vec3::Y).with_z(0.0).normalize()) < 1e-4, "{}", rot * Vec3::Y);
        // Held with its back to the open: still put with its front out.
        let (_, rot) = snap(&aimed, 0, pos, Quat::from_rotation_y(PI - 0.1)).expect("put on the wall");
        assert!((rot * Vec3::Z).distance(Vec3::Z) < 1e-5);
        // Within a hand of it, yes; too far off it, or turned too far from
        // flat with it, it stays where it's let go.
        assert!(snap(&aimed, 0, Vec3::new(0.2, 1.4, -5.75), tilted(20.0)).is_some());
        assert!(snap(&aimed, 0, Vec3::new(0.2, 1.4, -5.65), tilted(10.0)).is_none());
        assert!(snap(&aimed, 0, pos, tilted(30.0)).is_none());
        // Nor onto a wall on another side of the warps from it, nor one whose
        // back the sight's on.
        assert!(snap(&aimed, 1, pos, tilted(10.0)).is_none());
        let behind = along_sight(&mut world, Vec3::new(0.0, 1.5, -8.0), Vec3::Z, 1.9, 1.9 + SNAP, FLAT, FLAT);
        assert!(behind.wall.is_some() && snap(&behind, 0, Vec3::new(0.0, 1.5, -6.1), Quat::IDENTITY).is_none());
        // Looking down, laid on the floor: on it, face up.
        let down = along_sight(&mut world, Vec3::new(3.0, 1.5, 0.0), Vec3::NEG_Y, 1.5, 1.5 + SNAP, FLAT, FLAT);
        assert!((down.at.y - FLAT).abs() < 1e-4, "{}", down.at);
        let lying = warp::facing(Vec3::Y, Vec3::Y, Vec3::NEG_Z) * Quat::from_rotation_x(0.2);
        let (at, rot) = snap(&down, 0, down.at + Vec3::new(0.1, 0.05, 0.0), lying).expect("on the floor");
        assert!(at.distance(Vec3::new(3.1, FLAT, 0.0)) < 1e-4 && (rot * Vec3::Z).distance(Vec3::Y) < 1e-5, "{at} {rot}");
    }

    /// A world with what the gun's, the props' and the warps' systems need,
    /// the game going, a floor at nought and a wall 8 m north (20 m long,
    /// 4 m high, facing south); the player standing in the middle of the
    /// floor facing north, the gravity gun in hand.
    fn range() -> World {
        use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b, c, d) = (at(-100.0, -100.0), at(100.0, -100.0), at(100.0, 100.0), at(-100.0, 100.0));
        let wall = |x: f32, y: f32| Vec3::new(x, y, -8.0);
        let (e, f, g, h) = (wall(-10.0, 0.0), wall(10.0, 0.0), wall(10.0, 4.0), wall(-10.0, 4.0));
        let tris = vec![[a, c, b], [a, d, c], [e, f, g], [e, g, h]];
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(DT));
        w.insert_resource(time);
        w.init_resource::<ButtonInput<KeyCode>>();
        w.init_resource::<ButtonInput<MouseButton>>();
        w.init_resource::<AccumulatedMouseMotion>();
        w.init_resource::<AccumulatedMouseScroll>();
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings { weapon: Weapon::Gravity, ..default() });
        let mut player = Player::default();
        (player.pos, player.mode) = (Vec3::new(0.0, crate::player::HALF + crate::player::RADIUS, 0.0), crate::player::MoveMode::Walk);
        w.insert_resource(player);
        w.insert_resource(Combat::default());
        w.insert_resource(CollisionWorld::new(tris.clone(), 2.0));
        w.insert_resource(Grip { armed: [true; 3], ..default() });
        w.insert_resource(Sfx::default());
        w.insert_resource(Effects::default());
        w.insert_resource(crate::effects::Gibs::default());
        w.insert_resource(crate::physics::PhysicsSettings::default());
        w.insert_resource(crate::props::PhysicsReadout::default());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        w.insert_resource(crate::props::PropAssets::blank());
        w.insert_resource(crate::warps::WarpLooks::blank());
        w.insert_resource(crate::vehicles::Driving::default());
        w.insert_resource(crate::warps::Ends::default());
        w.insert_resource(crate::ragdoll::Ragdolls::default());
        w.insert_resource(crate::chain::Chain::default());
        let mut props = Props::default();
        props.physics.set_world(&tris);
        w.insert_resource(props);
        w
    }

    /// A frame: the gun, the simulation's step (which takes what crossed an
    /// open end out of the other), the warps' ends set.
    fn frame(w: &mut World) {
        use bevy::ecs::system::RunSystemOnce;
        w.run_system_once(wield).unwrap();
        w.run_system_once(crate::props::simulate).unwrap();
        w.run_system_once(crate::vehicles::register).unwrap();
        w.run_system_once(crate::warps::sync).unwrap();
    }

    /// `button` pressed for a frame, then let go of for one.
    fn click(w: &mut World, button: MouseButton) {
        w.resource_mut::<ButtonInput<MouseButton>>().press(button);
        frame(w);
        w.resource_mut::<ButtonInput<MouseButton>>().release(button);
        frame(w);
    }

    /// `key` pressed for a frame, then let go of for one.
    fn tap(w: &mut World, key: KeyCode) {
        w.resource_mut::<ButtonInput<KeyCode>>().press(key);
        frame(w);
        w.resource_mut::<ButtonInput<KeyCode>>().release(key);
        frame(w);
    }

    /// A pair made as `pair` says, its ends at `a` and `b`.
    fn pair(w: &mut World, pair: crate::warps::Pair, a: (Vec3, Quat), b: (Vec3, Quat)) -> [Entity; 2] {
        use bevy::ecs::system::RunSystemOnce;
        w.run_system_once(move |mut commands: Commands, looks: Res<crate::warps::WarpLooks>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
            crate::warps::spawn_pair(&mut commands, &looks, &mut meshes, &mut props, pair, a, b)
        })
        .unwrap()
    }

    /// A crate a metre across at `at`, fixed there in mid-air.
    fn hung(w: &mut World, at: Vec3) -> Entity {
        use bevy::ecs::system::RunSystemOnce;
        w.run_system_once(move |mut commands: Commands, assets: Res<crate::props::PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
            let e = crate::props::spawn(&mut commands, &assets, &mut meshes, &mut props, Shape::Box(Vec3::ONE), Stuff::Crate, at, Quat::IDENTITY);
            props.fix(e);
            e
        })
        .unwrap()
    }

    /// Stood like a door at `at`, facing `front`.
    fn stood(at: Vec3, front: Vec3) -> (Vec3, Quat) {
        (at, warp::facing(front, Vec3::Y, Vec3::NEG_Z))
    }

    /// Where body `b` is and how it's turned.
    fn pose(w: &World, b: RigidBodyHandle) -> (Vec3, Quat) {
        w.resource::<Props>().physics.pose(b).expect("there")
    }

    #[test]
    fn a_warps_end_that_stays_put_is_taken_by_its_rim_carried_and_left_fixed_where_its_let_go() {
        let mut w = range();
        let eye = w.resource::<Player>().sight().0;
        // A doorway 4 m north, its middle 0.6 m west of the sight: the sight
        // crosses it on its rim.
        let [a, _] = pair(&mut w, crate::warps::Pair::default(), stood(eye + Vec3::new(-0.6, 0.0, -4.0), Vec3::Z), stood(Vec3::new(8.0, 1.2, 0.0), Vec3::NEG_X));
        // (The ends are in the collision world once the first frame's done.)
        frame(&mut w);
        frame(&mut w);
        let grip = w.resource::<Grip>();
        assert!(grip.target == Some(Hold::Warp(a)) && grip.by == Some(By::Rim), "{}", grip.describe());
        let body = w.get::<Warp>(a).unwrap().body;
        click(&mut w, MouseButton::Right);
        assert!(w.resource::<Grip>().held == Some(Hold::Warp(a)) && !w.resource::<Props>().physics.frozen(body));
        // Drawn onto the sight 4 m out, square to it, and kept there
        // weightless; the view turned to the west and down, it follows round,
        // still square to it.
        for (yaw, pitch) in [(0.0, 0.0), (0.6, -0.3)] {
            (w.resource_mut::<Player>().yaw, w.resource_mut::<Player>().pitch) = (yaw, pitch);
            for _ in 0..60 {
                frame(&mut w);
            }
            let (eye, dir) = w.resource::<Player>().sight();
            let (at, rot) = pose(&w, body);
            assert!(at.distance(eye + dir * 4.0) < 0.02 && (rot * Vec3::Z).dot(-dir) > 0.999, "{yaw}: at {at} facing {}", rot * Vec3::Z);
        }
        // Let go of: stopped dead and fixed again, and a second later not a
        // hair lower, nor is its end in the collision world.
        click(&mut w, MouseButton::Right);
        let put = pose(&w, body);
        assert!(w.resource::<Grip>().held.is_none() && w.resource::<Props>().physics.frozen(body));
        for _ in 0..60 {
            frame(&mut w);
        }
        let gate = |w: &World| w.resource::<CollisionWorld>().warps.gates()[w.resource::<crate::warps::Ends>().gate(a).unwrap() as usize];
        assert!(pose(&w, body) == put && gate(&w).pos == put.0 && !gate(&w).moved(), "{:?} {put:?}", pose(&w, body));
        // Frozen with X, or shoved, it's as it was: it stays put anyway.
        assert!(w.resource::<Grip>().target == Some(Hold::Warp(a)), "{}", w.resource::<Grip>().describe());
        tap(&mut w, KeyCode::KeyX);
        click(&mut w, MouseButton::Left);
        for _ in 0..30 {
            frame(&mut w);
        }
        assert!(pose(&w, body) == put && w.resource::<Props>().physics.frozen(body));
        // Picked up again and thrown, it's only let go of; picked up and
        // the gun put away, likewise: fixed where it is each time.
        for away in [false, true] {
            click(&mut w, MouseButton::Right);
            w.resource_mut::<Player>().yaw -= 0.3;
            for _ in 0..20 {
                frame(&mut w);
            }
            assert!(w.resource::<Grip>().held == Some(Hold::Warp(a)) && !w.resource::<Props>().physics.frozen(body));
            match away {
                false => click(&mut w, MouseButton::Left),
                true => {
                    w.resource_mut::<PlayerSettings>().weapon = Weapon::Empty;
                    frame(&mut w);
                }
            }
            let put = pose(&w, body);
            assert!(w.resource::<Grip>().held.is_none() && w.resource::<Props>().physics.frozen(body), "{away}");
            for _ in 0..30 {
                frame(&mut w);
            }
            assert!(pose(&w, body) == put, "{away}");
            w.resource_mut::<PlayerSettings>().weapon = Weapon::Gravity;
            frame(&mut w);
        }
    }

    #[test]
    fn a_warps_end_pushed_out_to_a_wall_stops_at_it_and_is_put_flat_on_it() {
        use bevy::input::mouse::AccumulatedMouseScroll;
        let mut w = range();
        let eye = w.resource::<Player>().sight().0;
        // Taken by its rim 4 m out, sent out further than the wall 8 m
        // north with the wheel: held a hair this side of it, never through
        // it (it's nothing to stop it but where it's held), and let go of,
        // put flat on it facing out, 2 cm off it.
        let [a, _] = pair(&mut w, crate::warps::Pair::default(), stood(eye + Vec3::new(-0.6, 0.0, -4.0), Vec3::Z), stood(Vec3::new(8.0, 1.2, 0.0), Vec3::NEG_X));
        frame(&mut w);
        frame(&mut w);
        click(&mut w, MouseButton::Right);
        let body = w.get::<Warp>(a).unwrap().body;
        w.resource_mut::<AccumulatedMouseScroll>().delta.y = 10.0;
        frame(&mut w);
        w.resource_mut::<AccumulatedMouseScroll>().delta.y = 0.0;
        for _ in 0..60 {
            frame(&mut w);
            assert!(pose(&w, body).0.z > -8.0, "through the wall at {}", pose(&w, body).0);
        }
        let (held, snap) = (pose(&w, body).0, w.resource::<Grip>().snap);
        assert!((held.z + 8.0 - FLAT).abs() < 0.02 && snap.is_some_and(|(at, _)| (at.z + 8.0 - FLAT).abs() < 1e-4), "held at {held}, {snap:?}");
        click(&mut w, MouseButton::Right);
        let (at, rot) = pose(&w, body);
        assert!(w.resource::<Props>().physics.frozen(body) && (at.z + 8.0 - FLAT).abs() < 1e-4 && (rot * Vec3::Z).distance(Vec3::Z) < 1e-4, "{at} {rot}");
        assert!(at.distance(Vec3::new(held.x, held.y, at.z)) < 1e-3);
    }

    #[test]
    fn a_framed_warps_end_is_shoved_on_its_frame_if_it_falls_and_not_if_it_stays_put() {
        for falls in [true, false] {
            let mut w = range();
            let eye = w.resource::<Player>().sight().0;
            // Lying on the floor 4 m north, its length north-south; the sight
            // on the bar at its near end.
            let framed = crate::warps::Pair { frame: true, falls, ..default() };
            let thick = framed.bars().unwrap();
            let at = Vec3::new(0.0, thick * 0.5, -4.0);
            let [a, _] = pair(&mut w, framed, (at, warp::facing(Vec3::Y, Vec3::Y, Vec3::NEG_Z)), stood(Vec3::new(8.0, 1.3, 0.0), Vec3::NEG_X));
            let bar = at + Vec3::Z * (framed.half().y + thick * 0.5);
            w.resource_mut::<Player>().pitch = -((eye.y - bar.y) / (eye.z - bar.z)).atan();
            for _ in 0..30 {
                frame(&mut w);
            }
            let grip = w.resource::<Grip>();
            assert!(grip.target == Some(Hold::Warp(a)) && grip.by == Some(By::Frame), "{falls}: {}", grip.describe());
            let body = w.get::<Warp>(a).unwrap().body;
            let was = pose(&w, body);
            w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
            frame(&mut w);
            let vel = w.resource::<Props>().physics.world.bodies[body].linvel();
            match falls {
                true => assert!(vel.z < -2.0, "only {vel}"),
                false => assert!(vel == Vec3::ZERO && pose(&w, body) == was, "{vel}"),
            }
        }
    }

    #[test]
    fn a_framed_warps_end_that_falls_is_dropped_to_fall_and_frozen_with_x_to_hang() {
        for x in [false, true] {
            let mut w = range();
            let eye = w.resource::<Player>().sight().0;
            let falls = crate::warps::Pair { frame: true, falls: true, ..default() };
            let [a, _] = pair(&mut w, falls, stood(eye + Vec3::new(0.0, 0.0, -4.0), Vec3::Z), stood(Vec3::new(8.0, 3.0, 0.0), Vec3::NEG_X));
            frame(&mut w);
            frame(&mut w);
            // (Through its middle, with nothing beyond: the end itself.)
            assert!(w.resource::<Grip>().target == Some(Hold::Warp(a)) && w.resource::<Grip>().by == Some(By::Middle), "{}", w.resource::<Grip>().describe());
            click(&mut w, MouseButton::Right);
            let body = w.get::<Warp>(a).unwrap().body;
            for _ in 0..60 {
                frame(&mut w);
            }
            let (eye, dir) = w.resource::<Player>().sight();
            assert!(pose(&w, body).0.distance(eye + dir * 4.0) < 0.05, "{x}: held at {}", pose(&w, body).0);
            let held = pose(&w, body).0;
            if x {
                // Frozen in mid-air, it hangs there; X again, and it falls.
                tap(&mut w, KeyCode::KeyX);
                assert!(w.resource::<Grip>().held.is_none() && w.resource::<Props>().physics.frozen(body));
                let hung = pose(&w, body);
                for _ in 0..60 {
                    frame(&mut w);
                }
                assert!(pose(&w, body) == hung, "{:?}", pose(&w, body));
                tap(&mut w, KeyCode::KeyX);
                assert!(!w.resource::<Props>().physics.frozen(body));
            } else {
                click(&mut w, MouseButton::Right);
                assert!(w.resource::<Grip>().held.is_none() && !w.resource::<Props>().physics.frozen(body));
            }
            // (To stand on its bottom bar, its middle half its length and
            // that bar's thickness up.)
            for _ in 0..90 {
                frame(&mut w);
            }
            let standing = falls.half().y + falls.bars().unwrap();
            assert!(held.y > standing + 0.2 && pose(&w, body).0.y < standing + 0.02, "{x}: fell from {held} to {}", pose(&w, body).0);
        }
    }

    #[test]
    fn a_crate_beyond_a_warp_is_picked_up_through_it_carried_back_and_forth_through_it_and_thrown_on_through() {
        let mut w = range();
        let eye = w.resource::<Player>().sight().0;
        // A doorway 3 m north; its other end 20 m east facing the same way
        // (out of it, going south); a crate hanging 2.5 m out of that.
        let [a, _] = pair(&mut w, crate::warps::Pair::default(), stood(eye + Vec3::new(0.0, 0.0, -3.0), Vec3::Z), stood(eye + Vec3::new(20.0, 0.0, -3.0), Vec3::Z));
        let cube = hung(&mut w, eye + Vec3::new(20.0, 0.0, -0.5));
        frame(&mut w);
        frame(&mut w);
        let grip = w.resource::<Grip>();
        assert!(grip.target == Some(Hold::Prop(cube)) && grip.via == Some(a), "{}", grip.describe());
        let body = w.get::<Prop>(cube).unwrap().body;
        click(&mut w, MouseButton::Right);
        assert!(w.resource::<Grip>().held == Some(Hold::Prop(cube)) && !w.resource::<Grip>().space.is_same());
        // Drawn in to be held 4.5 m along the sight: 1.5 m out of the other
        // end.
        for _ in 0..90 {
            frame(&mut w);
        }
        assert!(pose(&w, body).0.distance(eye + Vec3::new(20.0, 0.0, -1.5)) < 0.05, "held at {}", pose(&w, body).0);
        // Stepped back 3 m and forward again: brought back through to this
        // side, and out through it again, never let go of. (Moved without
        // the gun knowing how fast, as turning the view moves what's held:
        // it trails a little, so it's a moment on the other side from where
        // it's held each time it goes through.)
        let (mut this_side, mut far_side) = (0, 0);
        for step in [0.03, -0.03] {
            for _ in 0..100 {
                w.resource_mut::<Player>().pos.z += step;
                frame(&mut w);
                assert!(w.resource::<Grip>().held == Some(Hold::Prop(cube)), "let go of at {}", pose(&w, body).0);
                if pose(&w, body).0.x < 10.0 { this_side += 1 } else { far_side += 1 }
            }
        }
        for _ in 0..30 {
            frame(&mut w);
        }
        assert!(this_side > 40 && far_side > 40 && pose(&w, body).0.distance(eye + Vec3::new(20.0, 0.0, -1.5)) < 0.05, "{this_side} {far_side} {}", pose(&w, body).0);
        // Thrown: on out of the other end, the way it was thrown in.
        w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
        frame(&mut w);
        let vel = w.resource::<Props>().physics.world.bodies[body].linvel();
        assert!(w.resource::<Grip>().held.is_none() && vel.z > THROW * 0.9 && vel.x.abs() < 0.5, "thrown at {vel}");
    }

    #[test]
    fn walking_through_a_doorway_carrying_a_crate_keeps_hold_of_it() {
        let mut w = range();
        let eye = w.resource::<Player>().sight().0;
        // A doorway 3 m north whose other end is 27 m further on, facing on
        // north: walked into, come out of that going on north. A crate
        // hanging 2 m ahead.
        let [a, b] = pair(&mut w, crate::warps::Pair::default(), stood(eye + Vec3::new(0.0, 0.0, -3.0), Vec3::Z), stood(eye + Vec3::new(0.0, 0.0, -30.0), Vec3::NEG_Z));
        let cube = hung(&mut w, eye + Vec3::new(0.0, 0.0, -2.0));
        frame(&mut w);
        frame(&mut w);
        click(&mut w, MouseButton::Right);
        let body = w.get::<Prop>(cube).unwrap().body;
        assert_eq!(w.resource::<Grip>().held, Some(Hold::Prop(cube)));
        let held = w.resource::<Grip>().distance;
        // Walked on 4.5 m: the crate goes through first, then the walker (who
        // is put out of the other end here as the player's own going through
        // will put them).
        let mut through = false;
        for _ in 0..150 {
            let was = w.resource::<Player>().pos;
            let now = was - Vec3::Z * 0.03;
            let gone = w.resource::<CollisionWorld>().warps.pass(was, now);
            let mut p = w.resource_mut::<Player>();
            (p.pos, p.vel) = (now, Vec3::NEG_Z * 1.8);
            if let Some(gone) = gone {
                (p.pos, p.vel, p.frame) = (gone.landed(now), gone.vel(p.vel), gone.frame(p.frame));
                through = true;
            }
            frame(&mut w);
            assert!(w.resource::<Grip>().held == Some(Hold::Prop(cube)), "let go of at {}", pose(&w, body).0);
        }
        w.resource_mut::<Player>().vel = Vec3::ZERO;
        for _ in 0..30 {
            frame(&mut w);
        }
        let (eye, dir) = w.resource::<Player>().sight();
        assert!(through && w.get::<Warp>(b).is_some() && eye.z < -30.0 && pose(&w, body).0.distance(eye + dir * held) < 0.05, "{eye} {}", pose(&w, body).0);
        let _ = a;
    }

    /// A walker lying limp at `pos`, its ragdoll a trunk alone: the creature and the ragdoll's root.
    fn limp(w: &mut World, pos: Vec3) -> (Entity, RigidBodyHandle) {
        use bevy::ecs::system::RunSystemOnce;
        use crate::enemies::{Brain, Species};
        use crate::ragdoll::{Build, Hang, Lay, Limb, Owner, Ragdolls, SWING};
        let mut brain = Brain::new(Species::Walker, pos, 1.0, &mut crate::maze::Rng::new(1));
        brain.limp = true;
        let who = w.spawn(Creature::bare(brain)).id();
        let made = w
            .run_system_once(move |mut commands: Commands, mut props: ResMut<Props>, mut ragdolls: ResMut<Ragdolls>| {
                let trunk = Limb {
                    look: (Mesh3d(Handle::default()), MeshMaterial3d(Handle::default())),
                    global: GlobalTransform::from(Transform::from_translation(pos)),
                    centre: Vec3::ZERO,
                    half: Vec3::new(0.2, 0.3, 0.12),
                    parent: None,
                    fixed: false,
                    hang: Hang::Ball(SWING),
                    at: pos,
                    part: None,
                    dead: None,
                    apart: Vec::new(),
                };
                let lay = Lay { limbs: vec![trunk], mass: 75.0, vel: Vec3::ZERO, push: None, thrown: Vec3::ZERO, build: Build::Jointed, owner: Some(Owner::Creature(who)), rig: None, chain: false, full: 100.0 };
                crate::ragdoll::lay(&mut commands, &mut props.physics, &mut ragdolls, &mut crate::effects::Gibs::new(400), lay)
            })
            .unwrap();
        assert!(made);
        (who, w.resource::<Ragdolls>().root_of(Owner::Creature(who)).expect("a root"))
    }

    #[test]
    fn a_limp_creature_the_gun_lets_go_of_by_being_put_away_or_by_its_dying_has_its_weight_again() {
        // A walker lying limp is held by its ragdoll's root, weightless while it's held. With the gun put away
        // (another weapon taken) or the walker killed in the hold (found dead by the gun first, or by the
        // ragdolls first, which make a corpse of it that's nobody's), it was let go of with the root still
        // weightless: it hung in the air where it had been held, or drifted off, for as long as it lay there.
        use bevy::ecs::system::RunSystemOnce;
        for ended in ["put away", "killed", "a corpse"] {
            let mut w = range();
            let (who, root) = limp(&mut w, Vec3::new(0.0, 1.6, -3.0));
            let mut grip = w.resource_mut::<Grip>();
            (grip.held, grip.distance, grip.want) = (Some(Hold::Creature(who)), 3.0, 3.0);
            for _ in 0..10 {
                frame(&mut w);
            }
            let scale = |w: &World| w.resource::<Props>().physics.world.bodies[root].gravity_scale();
            assert!(w.resource::<Grip>().held == Some(Hold::Creature(who)) && scale(&w) == 0.0 && pose(&w, root).0.y > 1.0, "{ended}: held at {}", pose(&w, root).0);
            match ended {
                "put away" => w.resource_mut::<PlayerSettings>().weapon = Weapon::Empty,
                _ => w.get_mut::<Creature>(who).unwrap().brain.kill(),
            }
            if ended == "a corpse" {
                w.run_system_once(crate::ragdoll::follow).unwrap();
            }
            frame(&mut w);
            assert!(w.resource::<Grip>().held.is_none(), "{ended}: still held");
            assert_eq!(scale(&w), 1.0, "{ended}: let go of weightless");
            for _ in 0..60 {
                frame(&mut w);
            }
            assert!(pose(&w, root).0.y < 0.5, "{ended}: it hangs at {}", pose(&w, root).0);
        }
    }
}
