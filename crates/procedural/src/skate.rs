//! A skate park: a slab of concrete with ramps round it, bowls sunk into it
//! and things to ride over and along standing on its floor, in a field of
//! grass with a car park beside it (the start). For the surfboard, a
//! motorcycle, or feet.
//!
//! The slab is a rectangle with its corners rounded. Across each end stands
//! a quarter pipe (a transition curving up from the floor until it's
//! upright, a little vert straight up, then a deck), along the back another
//! or a bank, each as high as its side has it and running into the next
//! round the corners; the front is open, level with the grass. Behind the
//! decks the ground falls away as a grassy bank, the way up onto them on
//! foot.
//!
//! On the floor, each clear of the rest: a mini ramp (two transitions
//! facing each other across a flat, a deck behind each and a bank down its
//! back, upright sides), a funbox (a flat top with banks down three sides
//! and steps down the fourth, a handrail down the steps and a ledge beside
//! them), then pyramids, spines (two transitions back to back), rollers and
//! volcanoes (round mounds with flat tops), as many as there's room for at
//! the density asked; and flat rails, ledges and pads to grind and to jump
//! onto. The bowls are one round pool or a few run together (the corners
//! where they meet rounded off), as deep as the ramps are high, their walls
//! upright at the lip, with a channel sloping down into each from the
//! floor: the way in and out on foot.
//!
//! [`Park::height`] says how high the ground is anywhere (for the places to
//! stand and the ways between them), and each thing is built as it says, of
//! corners laid along its own lines: round a transition's arc in even
//! turns, along the slab's edge and a bowl's lip, across a ramp from side
//! to side. So its lips, its decks' edges and its sides are as sharp as
//! they're meant to be, and nothing's cut across by a grid. The floor is
//! flat, a grid of squares (concrete on the slab, grass beyond), with a
//! hole round each bowl filled in up to its lip.
//!
//! The nav graph is a grid of places to stand where it's near enough
//! level, joined where the straight way is walked, and by one-way drops
//! from the decks and the lips (no higher than is safe) to the floor. The
//! goal's in the bottom of the first bowl, or as far off as can be walked.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy_color::{ColorToComponents, LinearRgba};
use bevy_math::{DVec2, Vec2, Vec3};

use super::city::{Y_MARK, Y_PAVE, Y_ROAD, strip_decal};
use super::lighting::Lamp;
use super::mesh::{Builder, Mat, TEX, TreeKind, Uv, at, flat, mix, rand, scale, srgb, tree, tube, world_uv};
use super::noise::perlin;
use super::terrain::smoothstep;
use super::{NavGraph, World, finish, plural};
use crate::body::SAFE_DROP;
use crate::maze::Rng;

#[derive(Clone, Debug, PartialEq)]
pub struct SkateSettings {
    /// How long the slab is (m): three fifths as wide.
    pub size: f32,
    /// How high the ramps round it and the mini ramp stand (m), and how
    /// deep the bowls are; the rest are lower in proportion.
    pub height: f32,
    /// Bowls sunk into its floor: how many.
    pub bowls: u32,
    /// How much stands on its floor (the mini ramp, funboxes, pyramids,
    /// spines, rollers, volcanoes): 0 to 1.
    pub obstacles: f32,
    /// Rails, ledges and pads: 0 to 1.
    pub rails: f32,
    /// Lamps on posts round it.
    pub lamps: bool,
}

impl Default for SkateSettings {
    fn default() -> Self {
        Self { size: 70.0, height: 2.2, bowls: 1, obstacles: 0.6, rails: 0.5, lamps: true }
    }
}

/// How deep the decks behind the transitions are (m).
const DECK: f32 = 2.0;
/// Slopes (rise over run): the grass behind the decks, a bank, the steps
/// down a funbox, the back of a mini ramp.
const BERM: f32 = 0.5;
const BANK: f32 = 0.55;
const STEPS: f32 = 0.5;
const BACK: f32 = 0.7;
/// The channel into a bowl: how steep it is (rise over run: no steeper
/// than places to stand are, [`LEVEL`]), and how wide where it comes
/// through the lip (m).
const CHANNEL: (f32, f32) = (0.35, 2.6);
/// How much of a quarter pipe's height (or a bowl's depth) is its arc, a
/// quarter circle up from the floor until it's upright: above that it goes
/// straight up, its vert, so whoever rides up it flies straight up and
/// comes back down into it.
const ARC: f32 = 0.92;
/// Where a bowl's pools meet, the corner's rounded off over about this
/// much (m).
const FILLET: f32 = 1.5;
/// The floor's squares and the coarse grass's beyond (m): the coarse a
/// whole number of the fine.
const FINE: f32 = 0.4;
const COARSE: f32 = 4.0;
/// A transition's arc is drawn with corners this far round it at most
/// (radians), and this far apart along it (m).
const TURN: f32 = 0.1;
const ALONG: f32 = 0.2;
/// The lamps: how high their posts are (m), and how strong their light
/// (as the lamps in buildings have it: [`Lamp::power`]).
const POST: f32 = 5.0;
const LIT: f32 = 12_000.0;
/// How far the grass goes on beyond the slab's banks (m).
const FIELD: f32 = 30.0;
/// Places to stand are this far apart (m), where the ground's no steeper
/// than this (as its normal's height); the straight way from one to the
/// next is walked if it's nowhere steeper than this (rise over run).
const SPACING: f32 = 2.5;
const LEVEL: f32 = 0.92;
const WALKED: f32 = 0.78;

/// How far a transition of radius `r` runs along the floor to come up
/// `high`: all of a quarter circle if that's no higher (the rest of the way
/// straight up), or as much of one as reaches `high`.
fn run(r: f32, high: f32) -> f32 {
    if high >= r { r } else { (r * r - (r - high).powi(2)).sqrt() }
}

/// How high a transition is `u` m along from where it leaves the floor: up
/// its arc, and from its end ([`run`]) all of `high`, the vert above the
/// arc and all.
fn curve(u: f32, r: f32, high: f32) -> f32 {
    if u >= run(r, high) { high } else { r - (r * r - u.max(0.0).powi(2)).sqrt() }
}

/// A transition's corners as it's drawn, from where it leaves the floor up
/// to its lip (as along, up): round its arc in even turns, then straight up
/// its vert if it has one.
fn arc(r: f32, high: f32) -> Vec<Vec2> {
    let turn = (run(r, high) / r).clamp(0.0, 1.0).asin();
    let n = ((turn / TURN).max(r * turn / ALONG).ceil() as usize).max(2);
    let mut corners: Vec<Vec2> = (0..=n).map(|k| turn * k as f32 / n as f32).map(|a| Vec2::new(r * a.sin(), r * (1.0 - a.cos()))).collect();
    if high > r + 1e-4 {
        corners.push(Vec2::new(r, high));
    }
    corners
}

/// What stands along a side of the slab.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Edge {
    Quarter,
    Bank,
    Open,
}

/// A side of the slab: what stands along it, and how high.
#[derive(Clone, Copy, Debug)]
struct Side {
    edge: Edge,
    high: f32,
}

/// What stands on the floor (their sizes in m, along and across).
#[derive(Clone, Copy, Debug)]
enum Form {
    /// A mini ramp: two transitions (radius `r`) facing each other across
    /// a flat (half so long), half so wide; a deck behind each, and a bank
    /// down its back.
    Ramp { wide: f32, flat: f32, r: f32 },
    /// A funbox: a flat top (half so big), steps down one end, banks down
    /// the other three sides.
    Funbox { top: Vec2 },
    /// A pyramid: banks down from a small flat top (half so big).
    Pyramid { top: Vec2 },
    /// A spine: two transitions back to back, half so long.
    Spine { long: f32, r: f32 },
    /// Rollers: so many bumps one after another, each so long; half so wide.
    Rollers { count: u32, pitch: f32, wide: f32 },
    /// A volcano: a round mound, its flat top so far across from the
    /// middle, a transition down all round.
    Volcano { top: f32, r: f32 },
}

/// Something standing on the floor: where, which way it runs, how high.
#[derive(Clone, Copy, Debug)]
struct Piece {
    at: Vec2,
    along: Vec2,
    high: f32,
    form: Form,
}

impl Piece {
    /// `p` in its own frame: along it, and across.
    fn local(&self, p: Vec2) -> Vec2 {
        Vec2::new((p - self.at).dot(self.along), (p - self.at).dot(self.along.perp()))
    }

    fn place(&self, q: Vec2) -> Vec2 {
        self.at + self.along * q.x + self.along.perp() * q.y
    }

    /// How far from its middle it reaches.
    fn reach(&self) -> f32 {
        let high = self.high;
        match self.form {
            Form::Ramp { wide, flat, r } => (flat + run(r, high) + DECK + high / BACK).hypot(wide),
            Form::Funbox { top } => (top.x + high / STEPS).hypot(top.y + high / (BANK * 1.2)),
            Form::Pyramid { top } => (top.x + high / BANK).hypot(top.y + high / BANK),
            Form::Spine { long, r } => long.hypot(run(r, high)),
            Form::Rollers { count, pitch, wide } => (count as f32 * pitch * 0.5).hypot(wide + 0.8),
            Form::Volcano { top, r } => top + run(r, high),
        }
    }

    /// How high it stands at `p`.
    fn height(&self, p: Vec2) -> f32 {
        let (q, high) = (self.local(p), self.high);
        match self.form {
            Form::Ramp { wide, flat, r } => {
                if q.y.abs() > wide {
                    return 0.0;
                }
                let (u, run) = (q.x.abs() - flat, run(r, high));
                if u <= run { curve(u, r, high) } else { (high - (u - run - DECK).max(0.0) * BACK).max(0.0) }
            }
            Form::Funbox { top } => {
                let out = (q.abs() - top).max(Vec2::ZERO);
                (high - (out.x * if q.x > 0.0 { STEPS } else { BANK }).max(out.y * BANK * 1.2)).max(0.0)
            }
            Form::Pyramid { top } => (high - BANK * (q.abs() - top).max(Vec2::ZERO).max_element()).max(0.0),
            Form::Spine { long, r } => {
                if q.x.abs() > long { 0.0 } else { curve(run(r, high) - q.y.abs(), r, high) }
            }
            Form::Rollers { count, pitch, wide } => {
                let half = count as f32 * pitch * 0.5;
                if q.x.abs() > half { 0.0 } else { high * 0.5 * (1.0 - (TAU * (q.x + half) / pitch).cos()) * smoothstep(wide + 0.8, wide, q.y.abs()) }
            }
            Form::Volcano { top, r } => curve(run(r, high) + top - q.length(), r, high),
        }
    }

    /// Whether `p` is on a funbox's steps (or by them, or under their
    /// handrail): they're drawn over the slope that's planned there.
    #[cfg(test)]
    fn steps(&self, p: Vec2) -> bool {
        let Form::Funbox { top } = self.form else { return false };
        let q = self.local(p);
        q.x > 0.0 && q.x < top.x + self.high / STEPS + 0.6 && q.y.abs() < top.y + 0.3
    }
}

/// How far from the first pool's middle the lip of pools run together is,
/// that way (an angle): as far as the furthest of them reaches, the
/// corners where two meet rounded off (by a smooth maximum of the two).
fn lip_of(rounds: &[(Vec2, f32)], angle: f32) -> f32 {
    let (c, u) = (rounds[0].0, Vec2::from_angle(angle));
    let mut out = rounds[0].1;
    for (o, radius) in &rounds[1..] {
        let (b, cc) = (u.dot(*o - c), (*o - c).length_squared() - radius * radius);
        let d = b * b - cc;
        if d > 0.0 {
            let exit = b + d.sqrt();
            let k = (FILLET - (exit - out).abs()).max(0.0);
            out = out.max(exit) + k * k / (4.0 * FILLET);
        }
    }
    out
}

fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Whether the segments `a`-`b` and `c`-`d` cross.
fn crosses(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let side = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p);
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

/// A bowl: one round pool or a few run together (each its middle and how
/// far out its lip is), so deep, its walls transitions of radius `r` (and
/// a little vert); its lip as it's drawn, and the channel into it.
#[derive(Clone, Debug)]
struct Bowl {
    rounds: Vec<(Vec2, f32)>,
    deep: f32,
    r: f32,
    /// Corners round its lip, each with which way's in from it (square to
    /// the lip): anticlockwise about the first pool's middle from where the
    /// channel's edge comes through one side, the wall's [`Bowl::wall`] of
    /// them round to the other, then on across the channel.
    lip: Vec<(Vec2, Vec2)>,
    wall: usize,
    /// The nearest the lip comes to the first pool's middle, and how far
    /// from it any of the bowl reaches.
    nearest: f32,
    reach: f32,
    /// The channel: which way it goes from the first pool's middle, how
    /// far either side of that it comes through the lip (an angle about
    /// the middle: the slope down the wall between is as far from the
    /// middle as the wall is), and how far out it's up to the floor (out
    /// beyond the lip, between upright sides square to the lip).
    way: Vec2,
    spread: f32,
    to: f32,
}

impl Bowl {
    /// The pools run together, so deep, with the channel into them going
    /// `way` from the first: if it can be, its walls nowhere running into
    /// each other and the channel coming through the first pool's own lip.
    fn new(rounds: Vec<(Vec2, f32)>, deep: f32, r: f32, way: Vec2) -> Option<Bowl> {
        let (c, first) = rounds[0];
        let to = first - r + deep / CHANNEL.0;
        let spread = (CHANNEL.1 * 0.5 / first).min(0.9).asin();
        let a0 = way.to_angle();
        // (Clear of the corners where the others meet it.)
        if (0..=8).any(|k| (lip_of(&rounds, a0 - spread - 0.12 + (2.0 * spread + 0.24) * k as f32 / 8.0) - first).abs() > 1e-5) {
            return None;
        }
        let far = rounds.iter().map(|(o, radius)| o.distance(c) + radius).fold(0.0, f32::max) + FILLET;
        let corner = |a: f32| {
            let (u, out) = (Vec2::from_angle(a), lip_of(&rounds, a));
            let slope = (lip_of(&rounds, a + 1e-3) - lip_of(&rounds, a - 1e-3)) / 2e-3;
            (c + u * out, -(u * out - u.perp() * slope).normalize())
        };
        let each = |span: f32| ((span * far / 0.3).ceil() as usize).max(4);
        let (wall, across) = (each(TAU - 2.0 * spread), each(2.0 * spread));
        let mut lip: Vec<(Vec2, Vec2)> = (0..=wall).map(|k| corner(a0 + spread + (TAU - 2.0 * spread) * k as f32 / wall as f32)).collect();
        lip.extend((1..across).map(|k| corner(a0 - spread + 2.0 * spread * k as f32 / across as f32)));
        // Its walls' feet, all round: each stretch of them going the way
        // the lip over it goes (where they don't, the walls would fold),
        // and none crossing another.
        let n = lip.len();
        let feet: Vec<Vec2> = lip.iter().map(|(p, i)| *p + *i * r).collect();
        for k in 0..n {
            let j = (k + 1) % n;
            if (feet[j] - feet[k]).dot(lip[j].0 - lip[k].0) <= 0.0 {
                return None;
            }
        }
        for k in 0..n {
            for j in k + 2..n {
                if (k != 0 || j != n - 1) && crosses(feet[k], feet[k + 1], feet[j], feet[(j + 1) % n]) {
                    return None;
                }
            }
        }
        let nearest = lip.iter().map(|(p, _)| p.distance(c)).fold(f32::MAX, f32::min);
        let reach = lip.iter().map(|(p, _)| p.distance(c)).fold(to, f32::max) + 0.5;
        Some(Bowl { rounds, deep, r, lip, wall, nearest, reach, way, spread, to })
    }

    fn middle(&self) -> Vec2 {
        self.rounds[0].0
    }

    /// How far from the first pool's middle the foot of its wall is: where
    /// the channel leaves the bottom.
    fn foot(&self) -> f32 {
        self.rounds[0].1 - self.r
    }

    /// How far in from the lip the channel's slope crosses the wall (the
    /// slope's above it nearer the foot, and cut into it nearer the lip).
    fn crossing(&self) -> f32 {
        let c = CHANNEL.0;
        self.r - 2.0 * self.r * c / (1.0 + c * c)
    }

    /// How high the channel is `w` in from the first pool's lip (out
    /// beyond it, below zero): straight up from the bottom to the floor.
    fn slope(&self, w: f32) -> f32 {
        let share = ((self.to - self.rounds[0].1 + w) / (self.to - self.foot())).clamp(0.0, 1.0);
        if share < 1e-6 { 0.0 } else { -self.deep * share }
    }

    /// How far inside its lip `p` is (outside: below zero).
    fn inside(&self, p: Vec2) -> f32 {
        let q = p - self.middle();
        let t = q.length();
        if t < self.nearest - self.r - 0.5 {
            return self.nearest - t;
        }
        let n = self.lip.len();
        let d = (0..n).map(|k| segment_distance(p, self.lip[k].0, self.lip[(k + 1) % n].0)).fold(f32::MAX, f32::min);
        if t <= lip_of(&self.rounds, q.to_angle()) { d } else { -d }
    }

    /// The ground at `p`, where it's the bowl's or its channel's: `floor`
    /// is what it would be otherwise.
    fn height(&self, p: Vec2, floor: f32) -> f32 {
        let (q, first) = (p - self.middle(), self.rounds[0].1);
        let t = q.length();
        if t >= self.foot() && t <= first && q.dot(self.way) >= t * self.spread.cos() {
            return self.slope(first - t);
        }
        // (Out beyond the lip, on up the same slope from it.)
        let (along, aside) = (q.dot(self.way), q.dot(self.way.perp()));
        if t > first && aside.abs() <= first * self.spread.sin() {
            let lip = (first * first - aside * aside).sqrt();
            if along >= lip && along <= lip + self.to - first {
                let h = self.slope(0.0) + CHANNEL.0 * (along - lip);
                return if h > -1e-6 { 0.0 } else { h };
            }
        }
        let w = self.inside(p);
        if w <= 0.0 { floor } else { -self.deep + curve(self.r - w, self.r, self.deep) }
    }
}

/// A rail to grind, or a ledge or a pad to jump onto: its middle, which
/// way it runs, half its length and half its width, and how high.
#[derive(Clone, Copy, Debug)]
struct Bar {
    at: Vec2,
    along: Vec2,
    half: Vec2,
    high: f32,
    rail: bool,
}

impl Bar {
    /// Whether `p` is on it, or within `by` of it.
    fn holds(&self, p: Vec2, by: f32) -> bool {
        let q = Vec2::new((p - self.at).dot(self.along), (p - self.at).dot(self.along.perp())).abs();
        q.x <= self.half.x + by && q.y <= self.half.y + by
    }
}

/// The park, planned: the slab (half its size, its corners' radius), what
/// stands along each side (the ends towards -x and +x, the back towards
/// -z, the front towards +z), and what's on the floor and sunk into it.
#[derive(Clone, Debug)]
struct Park {
    half: Vec2,
    corner: f32,
    sides: [Side; 4],
    pieces: Vec<Piece>,
    bowls: Vec<Bowl>,
    bars: Vec<Bar>,
}

/// How high a ramp round the slab stands `inside` its edge, as high as
/// `high` and `quarter` so much a quarter pipe (the rest a bank): the grass
/// falling away behind its deck, the deck, then its vert and transition
/// (or the bank) down to the floor.
fn ramp(inside: f32, high: f32, quarter: f32) -> f32 {
    if inside <= DECK {
        return (high + inside.min(0.0) * BERM).max(0.0);
    }
    let (w, r) = (inside - DECK, high * ARC);
    quarter * curve(r - w, r, high) + (1.0 - quarter) * (high - w * BANK).max(0.0)
}

impl Park {
    /// How far inside the slab's edge `p` is (outside: below zero).
    fn inside(&self, p: Vec2) -> f32 {
        let q = p.abs() - (self.half - Vec2::splat(self.corner));
        self.corner - q.max(Vec2::ZERO).length() - q.max_element().min(0.0)
    }

    /// Where `p` is as the ramps round the slab have it: how far inside the
    /// edge, and what stands there (how high, and how much a quarter pipe
    /// rather than a bank). Round a corner, the end runs into the back or
    /// the front by how far round it's come; into the open front, lower
    /// and lower.
    fn station(&self, p: Vec2) -> (f32, f32, f32) {
        let q = p.abs() - (self.half - Vec2::splat(self.corner));
        let share = if q.x > 0.0 && q.y > 0.0 { smoothstep(0.0, 1.0, q.y.atan2(q.x) / FRAC_PI_2) } else if q.x >= q.y { 0.0 } else { 1.0 };
        let (end, side) = (self.sides[(p.x > 0.0) as usize], self.sides[2 + (p.y > 0.0) as usize]);
        let kind = |s: Side, other: Side| match s.edge {
            Edge::Quarter => 1.0,
            Edge::Bank => 0.0,
            Edge::Open => (other.edge == Edge::Quarter) as u8 as f32,
        };
        let high = end.high * (1.0 - share) + side.high * share;
        (self.inside(p), high, kind(end, side) * (1.0 - share) + kind(side, end) * share)
    }

    /// How far in from the slab's edge a side's ramp reaches.
    fn margin(&self, side: Side) -> f32 {
        match side.edge {
            Edge::Quarter => DECK + side.high * ARC,
            Edge::Bank => DECK + side.high / BANK,
            Edge::Open => 0.0,
        }
    }

    /// How high the ramps round the slab stand at `p` (and the grass
    /// behind them): none, on the floor.
    fn rim(&self, p: Vec2) -> f32 {
        let (inside, high, quarter) = self.station(p);
        ramp(inside, high, quarter)
    }

    /// The ground's height at `p`.
    fn height(&self, p: Vec2) -> f32 {
        let mut h = self.rim(p);
        for piece in &self.pieces {
            if piece.at.distance_squared(p) < piece.reach().powi(2) {
                h = h.max(piece.height(p));
            }
        }
        for bowl in &self.bowls {
            if bowl.middle().distance_squared(p) < bowl.reach.powi(2) {
                h = bowl.height(p, h);
            }
        }
        h
    }

    /// Which way is up from the ground at `p`.
    fn normal(&self, p: Vec2) -> Vec3 {
        let e = FINE * 0.5;
        Vec3::new(self.height(p - Vec2::X * e) - self.height(p + Vec2::X * e), 2.0 * e, self.height(p - Vec2::Y * e) - self.height(p + Vec2::Y * e)).normalize()
    }

    /// Places round the slab's edge, each with which way's in from it:
    /// round each corner in even turns, and along the sides between.
    fn round(&self) -> Vec<(Vec2, Vec2)> {
        let inner = self.half - Vec2::splat(self.corner);
        let signs = [Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0), Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0)];
        let bend = ((FRAC_PI_2 * self.corner / 0.4).ceil() as usize).max(8);
        let mut out = Vec::new();
        for k in 0..4 {
            let centre = inner * signs[k];
            for j in 0..bend {
                let out_dir = Vec2::from_angle(FRAC_PI_2 * (k as f32 + j as f32 / bend as f32));
                out.push((centre + out_dir * self.corner, -out_dir));
            }
            let dir = Vec2::from_angle(FRAC_PI_2 * (k + 1) as f32);
            let (from, to) = (centre + dir * self.corner, inner * signs[(k + 1) % 4] + dir * self.corner);
            let steps = (from.distance(to) / 2.0).ceil().max(1.0) as usize;
            out.extend((0..steps).map(|j| (from.lerp(to, j as f32 / steps as f32), -dir)));
        }
        out
    }

    /// Where the lamps' posts stand: at the corners of the slab, the
    /// middle of its back and on the deck at each end.
    fn posts(&self) -> Vec<Vec2> {
        let (half, corner) = (self.half, self.corner);
        [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (-1.0, 0.0), (1.0, 0.0)]
            .map(|(x, z)| if z == 0.0 { Vec2::new(x * (half.x - 1.0), 0.0) } else { Vec2::new(x * (half.x - corner * 0.3), z * (half.y - corner * 0.3 + 0.8)) })
            .to_vec()
    }
}

/// The park planned: its slab and sides, then the bowls, what stands on
/// the floor and the rails and ledges, each put where it's clear of what's
/// there already.
fn plan(s: &SkateSettings, rng: &mut Rng) -> Park {
    let long = s.size.clamp(36.0, 160.0);
    let high = s.height.clamp(0.8, 3.6);
    let half = Vec2::new(long * 0.5, long * 0.3);
    let back = if rng.chance(0.5) { Edge::Quarter } else { Edge::Bank };
    let sides = [
        Side { edge: Edge::Quarter, high: high * rand(rng, 0.8, 1.0) },
        Side { edge: Edge::Quarter, high },
        Side { edge: back, high: high * rand(rng, 0.6, 0.85) },
        Side { edge: Edge::Open, high: 0.0 },
    ];
    // (The corners rounded wide enough that the ramps round them, coming
    // in from the edge, don't run into each other.)
    let corner = (half.y * 0.4).clamp(3.0, 8.0).max(DECK + high / BANK + 0.3).min(half.y - 0.5);
    let mut park = Park { half, corner, sides, pieces: Vec::new(), bowls: Vec::new(), bars: Vec::new() };
    // The floor that's flat: clear of the ramps round it, and of the open
    // front's edge.
    let lo = Vec2::new(-half.x + park.margin(sides[0]), -half.y + park.margin(sides[2])) + Vec2::splat(1.2);
    let hi = Vec2::new(half.x - park.margin(sides[1]), half.y) - Vec2::splat(1.2);
    let middle = (lo + hi) * 0.5;
    // (What's been put down, as rounds: nothing goes within one. Nor
    // where the floor isn't flat all round it: the ends' ramps come round
    // the slab's corners.)
    let mut taken: Vec<(Vec2, f32)> = Vec::new();
    let slab = park.clone();
    let level = move |p: Vec2, reach: f32| (0..8).map(|k| p + Vec2::from_angle(TAU * k as f32 / 8.0) * (reach + 0.5)).all(|q| slab.rim(q) == 0.0 && slab.inside(q) > 0.0);
    let spot = |rng: &mut Rng, reach: f32, gap: f32, taken: &[(Vec2, f32)]| {
        if hi.x - lo.x < 2.0 * reach || hi.y - lo.y < 2.0 * reach {
            return None;
        }
        (0..60).map(|_| Vec2::new(rand(rng, lo.x + reach, hi.x - reach), rand(rng, lo.y + reach, hi.y - reach))).find(|p| level(*p, reach) && taken.iter().all(|(o, r)| o.distance(*p) > r + reach + gap))
    };

    // The bowls: a round pool, or two or three run together, a channel
    // into the first from towards the middle of the floor.
    let deep = high.clamp(1.2, 3.0);
    let r = deep * ARC;
    for _ in 0..s.bowls.min(3) {
        let first = r + rand(rng, 2.0, 3.6);
        let mut rounds = vec![(Vec2::ZERO, first)];
        let turn = rand(rng, 0.0, TAU);
        for k in 0..rng.below(3) {
            let more = first * rand(rng, 0.75, 1.0);
            rounds.push((Vec2::from_angle(turn + k as f32 * rand(rng, 1.6, 2.4)) * (first * 0.85), more));
        }
        let reach = rounds.iter().map(|(o, radius)| o.length() + radius).fold(first - r + deep / CHANNEL.0, f32::max) + 0.5 + FILLET * 0.25;
        let Some(c) = spot(rng, reach, 2.0, &taken) else { continue };
        // (The channel comes in from the side the middle's on, or near
        // it, through the first pool's own lip. Should there be no way for
        // it, or should the walls run into each other, the last pool's let
        // go.)
        let towards = (middle - c).normalize_or(Vec2::X);
        let ways: Vec<Vec2> = (0..8).map(|k| Vec2::from_angle(k as f32 * 0.4 * if k % 2 == 0 { 1.0 } else { -1.0 }).rotate(towards)).collect();
        let bowl = (1..=rounds.len()).rev().find_map(|count| {
            let placed: Vec<(Vec2, f32)> = rounds[..count].iter().map(|(o, radius)| (*o + c, *radius)).collect();
            ways.iter().find_map(|way| Bowl::new(placed.clone(), deep, r, *way))
        });
        let Some(bowl) = bowl else { continue };
        taken.push((c, bowl.reach));
        park.bowls.push(bowl);
    }

    // What stands on the floor: the mini ramp first, then a funbox, then
    // whatever comes; as many as the floor has room for, at the density
    // asked.
    let room = (hi - lo).max(Vec2::ZERO).element_product();
    let want = (s.obstacles.clamp(0.0, 1.0) * room / 190.0).round() as usize;
    for k in 0..want.min(16) {
        let form = match if k < 2 { k } else { 2 + rng.below(5) } {
            0 => Form::Ramp { wide: rand(rng, 3.0, 4.0), flat: rand(rng, 1.6, 2.4), r: high * ARC },
            1 | 6 => Form::Funbox { top: Vec2::new(rand(rng, 2.0, 3.0), rand(rng, 1.5, 2.2)) },
            2 => Form::Pyramid { top: Vec2::splat(rand(rng, 0.8, 1.4)) },
            3 => Form::Spine { long: rand(rng, 2.5, 4.0), r: (high * 0.7).max(1.8) },
            4 => Form::Rollers { count: 2 + rng.below(3) as u32, pitch: rand(rng, 2.8, 3.6), wide: rand(rng, 1.4, 2.0) },
            _ => Form::Volcano { top: rand(rng, 0.7, 1.2), r: (high * 0.6).max(1.8) },
        };
        let tall = match form {
            Form::Ramp { .. } => high,
            Form::Funbox { .. } => (high * 0.4).clamp(0.6, 1.2),
            Form::Pyramid { .. } => (high * 0.5).clamp(0.7, 1.5),
            Form::Spine { .. } => (high * 0.6).clamp(0.8, 1.7),
            Form::Rollers { .. } => (high * 0.3).clamp(0.4, 0.9),
            Form::Volcano { .. } => (high * 0.45).clamp(0.6, 1.4),
        };
        // (Along the slab or across it, a little askew.)
        let along = Vec2::from_angle(rng.below(2) as f32 * FRAC_PI_2 + rand(rng, -0.2, 0.2));
        let mut piece = Piece { at: Vec2::ZERO, along, high: tall, form };
        let Some(c) = spot(rng, piece.reach(), 1.6, &taken) else { continue };
        piece.at = c;
        taken.push((c, piece.reach()));
        park.pieces.push(piece);
    }

    // Rails, ledges and pads, about the floor that's left.
    let want = (s.rails.clamp(0.0, 1.0) * room / 160.0).round() as usize;
    for _ in 0..want.min(20) {
        let (half, tall, rail) = match rng.below(3) {
            0 => (Vec2::new(rand(rng, 2.0, 3.6), 0.04), rand(rng, 0.32, 0.55), true),
            1 => (Vec2::new(rand(rng, 1.6, 3.0), rand(rng, 0.25, 0.4)), rand(rng, 0.3, 0.5), false),
            _ => (Vec2::new(rand(rng, 1.8, 2.6), rand(rng, 0.9, 1.3)), rand(rng, 0.15, 0.25), false),
        };
        let along = Vec2::from_angle(rng.below(2) as f32 * FRAC_PI_2 + rand(rng, -0.3, 0.3));
        let Some(c) = spot(rng, half.length(), 1.2, &taken) else { continue };
        taken.push((c, half.length()));
        park.bars.push(Bar { at: c, along, half, high: tall, rail });
    }
    park
}

/// Triangles covering a polygon with holes in it (none, or some), as
/// triples of its corners counted along `outer` and then along each hole
/// in turn: each hole joined to the outline by a cut from its corner
/// furthest along x, then ears cut off the whole until it's gone. Either
/// way round; triangles left out where none can be found.
fn triangulate(outer: &[Vec2], holes: &[&[Vec2]]) -> Vec<[usize; 3]> {
    let mut pts: Vec<DVec2> = outer.iter().map(|p| p.as_dvec2()).collect();
    let area = |ring: &[usize], pts: &[DVec2]| (0..ring.len()).map(|k| pts[ring[k]].perp_dot(pts[ring[(k + 1) % ring.len()]])).sum::<f64>();
    let mut ring: Vec<usize> = (0..outer.len()).collect();
    if area(&ring, &pts) < 0.0 {
        ring.reverse();
    }
    let mut cuts: Vec<Vec<usize>> = Vec::new();
    for hole in holes {
        let from = pts.len();
        pts.extend(hole.iter().map(|p| p.as_dvec2()));
        let mut h: Vec<usize> = (from..pts.len()).collect();
        if area(&h, &pts) > 0.0 {
            h.reverse();
        }
        cuts.push(h);
    }
    let furthest = |h: &[usize], pts: &[DVec2]| h.iter().map(|k| pts[*k].x).fold(f64::MIN, f64::max);
    cuts.sort_by(|a, b| furthest(b, &pts).total_cmp(&furthest(a, &pts)));
    // (Whether the corner at `k` of a ring turns the outline's way: not
    // straight on, as near as the corners were given.)
    let convex = |ring: &[usize], k: usize, pts: &[DVec2]| {
        let n = ring.len();
        let (a, b, c) = (pts[ring[(k + n - 1) % n]], pts[ring[k]], pts[ring[(k + 1) % n]]);
        (b - a).perp_dot(c - b) > 1e-5 * (b - a).length() * (c - b).length()
    };
    let within = |p: DVec2, a: DVec2, b: DVec2, c: DVec2| (b - a).perp_dot(p - a) >= -1e-12 && (c - b).perp_dot(p - b) >= -1e-12 && (a - c).perp_dot(p - c) >= -1e-12;
    for h in cuts {
        let m = (0..h.len()).max_by(|a, b| pts[h[*a]].x.total_cmp(&pts[h[*b]].x)).unwrap_or(0);
        let mp = pts[h[m]];
        // The nearest edge of the outline along +x from it, and the
        // corner of that edge further along; or, if any corner that turns
        // back is in the way, the one of those nearest the line.
        let mut best: Option<(f64, usize)> = None;
        for k in 0..ring.len() {
            let (a, c) = (pts[ring[k]], pts[ring[(k + 1) % ring.len()]]);
            if (a.y <= mp.y) == (c.y <= mp.y) {
                continue;
            }
            let x = a.x + (mp.y - a.y) * (c.x - a.x) / (c.y - a.y);
            if x >= mp.x && best.is_none_or(|(bx, _)| x < bx) {
                best = Some((x, k));
            }
        }
        let Some((hx, k)) = best else { continue };
        let (ka, kc) = (k, (k + 1) % ring.len());
        let mut pick = if pts[ring[ka]].x > pts[ring[kc]].x { ka } else { kc };
        let (hit, p0) = (DVec2::new(hx, mp.y), pts[ring[pick]]);
        let mut narrowest = f64::MAX;
        for j in 0..ring.len() {
            let v = pts[ring[j]];
            if j == pick || v == p0 || convex(&ring, j, &pts) || !within(v, mp, hit, p0) && !within(v, mp, p0, hit) {
                continue;
            }
            let angle = (v.y - mp.y).abs().atan2(v.x - mp.x);
            if angle < narrowest {
                (narrowest, pick) = (angle, j);
            }
        }
        let mut joined = ring[..=pick].to_vec();
        joined.extend((0..=h.len()).map(|i| h[(m + i) % h.len()]));
        joined.push(ring[pick]);
        joined.extend_from_slice(&ring[pick + 1..]);
        ring = joined;
    }
    let mut tris = Vec::new();
    let (mut k, mut misses) = (0, 0);
    while ring.len() > 3 {
        let n = ring.len();
        k %= n;
        let (ia, ib, ic) = (ring[(k + n - 1) % n], ring[k], ring[(k + 1) % n]);
        let (a, b, c) = (pts[ia], pts[ib], pts[ic]);
        let ear = convex(&ring, k, &pts)
            && ring.iter().all(|j| {
                let v = pts[*j];
                v == a || v == b || v == c || !within(v, a, b, c)
            });
        if ear {
            tris.push([ia, ib, ic]);
            ring.remove(k);
            k = (k + n - 2) % (n - 1);
            misses = 0;
        } else {
            k += 1;
            misses += 1;
            if misses > n {
                break;
            }
        }
    }
    if ring.len() == 3 {
        tris.push([ring[0], ring[1], ring[2]]);
    }
    tris
}

/// A patch of surface: `rows` of corners, each as long, joined into quads
/// (those `keep` keeps, by row and column), each split along its shorter
/// diagonal and wound to face the way `want` gives for it; smooth shaded
/// over the patch (its edges are creases), coloured and given texture
/// coordinates corner by corner; solid. Quads with no area (where a row
/// runs into the next) are left out.
#[allow(clippy::too_many_arguments)]
fn patch(
    b: &mut Builder,
    mat: Mat,
    rows: &[Vec<Vec3>],
    uvs: &[Vec<Vec2>],
    color: &dyn Fn(Vec3) -> LinearRgba,
    want: &dyn Fn(usize, usize) -> Vec3,
    keep: &dyn Fn(usize, usize) -> bool,
) {
    let (nr, nc) = (rows.len(), rows.first().map_or(0, Vec::len));
    if nr < 2 || nc < 2 {
        return;
    }
    let mut tris: Vec<[(usize, usize); 3]> = Vec::new();
    let mut normals = vec![vec![Vec3::ZERO; nc]; nr];
    let p = |(i, j): (usize, usize)| rows[i][j];
    for i in 0..nr - 1 {
        for j in 0..nc - 1 {
            if !keep(i, j) {
                continue;
            }
            let (a, e, c, d) = ((i, j), (i, j + 1), (i + 1, j), (i + 1, j + 1));
            let split = if p(a).distance_squared(p(d)) <= p(e).distance_squared(p(c)) { [[a, e, d], [a, d, c]] } else { [[a, e, c], [e, d, c]] };
            let want = want(i, j);
            for mut t in split {
                let mut n = (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]));
                if n.length_squared() < 1e-12 {
                    continue;
                }
                if n.dot(want) < 0.0 {
                    t.swap(1, 2);
                    n = -n;
                }
                for (i, j) in t {
                    normals[i][j] += n;
                }
                tris.push(t);
            }
        }
    }
    let buf = &mut b.bufs[mat as usize];
    let mut index = vec![vec![u32::MAX; nc]; nr];
    for t in &tris {
        for &(i, j) in t {
            if index[i][j] == u32::MAX {
                index[i][j] = buf.positions.len() as u32;
                buf.positions.push(rows[i][j].to_array());
                buf.normals.push(normals[i][j].normalize_or(Vec3::Y).to_array());
                buf.uvs.push(uvs[i][j].to_array());
                buf.colors.push(color(rows[i][j]).to_f32_array());
            }
            buf.indices.push(index[i][j]);
        }
        b.collision.push(t.map(p));
    }
}

/// A flat polygon (with holes in it, or not), drawn and solid: its corners
/// in its own plane (`flat`, to lay its triangles out by) and `place`d
/// where they are; facing `want`, with one normal for all of it.
fn fill(b: &mut Builder, mat: Mat, flat: &[Vec2], holes: &[&[Vec2]], place: &dyn Fn(Vec2) -> Vec3, want: Vec3, color: &dyn Fn(Vec3) -> LinearRgba) {
    let corners: Vec<Vec3> = flat.iter().chain(holes.iter().flat_map(|h| h.iter())).map(|c| place(*c)).collect();
    let mut normal = Vec3::ZERO;
    let mut kept = Vec::new();
    for [a, c, d] in triangulate(flat, holes) {
        let n = (corners[c] - corners[a]).cross(corners[d] - corners[a]);
        if n.length_squared() < 1e-12 {
            continue;
        }
        let flip = n.dot(want) < 0.0;
        normal += if flip { -n } else { n };
        kept.push(if flip { [a, d, c] } else { [a, c, d] });
    }
    let normal = normal.normalize_or(want.normalize_or(Vec3::Y));
    let buf = &mut b.bufs[mat as usize];
    let base = buf.positions.len() as u32;
    for p in &corners {
        buf.positions.push(p.to_array());
        buf.normals.push(normal.to_array());
        buf.uvs.push(world_uv(*p, normal));
        buf.colors.push(color(*p).to_f32_array());
    }
    for t in &kept {
        buf.indices.extend(t.map(|k| base + k as u32));
        b.collision.push(t.map(|k| corners[k]));
    }
}

/// Something of one section stood on the floor (a mini ramp's end, a
/// spine): its section's corners (across, along `side`, and up; from left
/// to right, what's solid under them), drawn `long` either way along
/// `along` from `middle`, with upright ends. Smooth over each of `runs` of
/// corners, creased between them.
fn extrude(b: &mut Builder, middle: Vec2, along: Vec2, side: Vec2, long: f32, runs: &[Vec<Vec2>], color: &dyn Fn(Vec3) -> LinearRgba) {
    let m = (2.0 * long).ceil().max(1.0) as usize;
    let place = |c: Vec2, s: f32| at(middle + side * c.x + along * s, c.y);
    let ss: Vec<f32> = (0..=m).map(|j| -long + 2.0 * long * j as f32 / m as f32).collect();
    let mut v = 0.0;
    for corners in runs.iter().filter(|corners| corners.len() >= 2) {
        let rows: Vec<Vec<Vec3>> = corners.iter().map(|c| ss.iter().map(|s| place(*c, *s)).collect()).collect();
        let uvs: Vec<Vec<Vec2>> = corners
            .iter()
            .enumerate()
            .map(|(k, c)| {
                v += if k > 0 { c.distance(corners[k - 1]) } else { 0.0 };
                ss.iter().map(|s| Vec2::new(*s, v) / TEX).collect()
            })
            .collect();
        let want = |k: usize, _: usize| {
            let d = corners[k + 1] - corners[k];
            at(side * -d.y, 0.0) + Vec3::Y * d.x
        };
        patch(b, Mat::Concrete, &rows, &uvs, color, &want, &|_, _| true);
    }
    // The ends: upright, all of the section down to the floor.
    let mut section: Vec<Vec2> = Vec::new();
    for c in runs.iter().flatten() {
        if section.last() != Some(c) {
            section.push(*c);
        }
    }
    let (Some(first), Some(last)) = (section.first().copied(), section.last().copied()) else { return };
    if last.y > 1e-4 {
        section.push(Vec2::new(last.x, 0.0));
    }
    if first.y > 1e-4 {
        section.push(Vec2::new(first.x, 0.0));
    }
    for s in [-long, long] {
        fill(b, Mat::Concrete, &section, &[], &|c| place(c, s), at(along * s.signum(), 0.0), color);
    }
}

/// A piece with a flat top (half so big) and planes down from each side
/// (as steep as `slope` has them: towards +x, -x, then across +y, -y, as
/// its frame has them), drawn and solid.
fn frustum(b: &mut Builder, piece: &Piece, top: Vec2, slope: [f32; 4], color: &dyn Fn(Vec3) -> LinearRgba) {
    let high = piece.high;
    let t = |x: f32, y: f32| at(piece.place(Vec2::new(x * top.x, y * top.y)), high);
    let f = |x: f32, y: f32| {
        let fx = if x > 0.0 { top.x + high / slope[0] } else { -(top.x + high / slope[1]) };
        let fy = if y > 0.0 { top.y + high / slope[2] } else { -(top.y + high / slope[3]) };
        at(piece.place(Vec2::new(fx, fy)), 0.0)
    };
    let (ax, ay) = (at(piece.along, 0.0), at(piece.along.perp(), 0.0));
    let faces = [
        ([t(1.0, -1.0), t(1.0, 1.0), f(1.0, 1.0), f(1.0, -1.0)], ax + Vec3::Y),
        ([t(-1.0, 1.0), t(-1.0, -1.0), f(-1.0, -1.0), f(-1.0, 1.0)], Vec3::Y - ax),
        ([t(1.0, 1.0), t(-1.0, 1.0), f(-1.0, 1.0), f(1.0, 1.0)], ay + Vec3::Y),
        ([t(-1.0, -1.0), t(1.0, -1.0), f(1.0, -1.0), f(-1.0, -1.0)], Vec3::Y - ay),
        ([t(1.0, 1.0), t(-1.0, 1.0), t(-1.0, -1.0), t(1.0, -1.0)], Vec3::Y),
    ];
    for (pts, want) in faces {
        b.poly_colors(Mat::Concrete, &pts, want, &pts.map(color), Uv::World, true);
    }
}

/// A grid of the floor, `nx` by `nz` corners (row by row along x), flat:
/// of its squares, those `of` picks, drawn with `mat`, and solid.
fn sheet(b: &mut Builder, mat: Mat, (nx, nz): (usize, usize), pos: &[Vec3], colors: &[LinearRgba], of: impl Fn(usize, usize) -> bool) {
    let buf = &mut b.bufs[mat as usize];
    let mut index = vec![u32::MAX; pos.len()];
    for j in 0..nz - 1 {
        for i in 0..nx - 1 {
            if !of(i, j) {
                continue;
            }
            let v = |di: usize, dj: usize| (j + dj) * nx + i + di;
            let (a, e, c, d) = (v(0, 0), v(1, 0), v(0, 1), v(1, 1));
            for t in [[a, c, d], [a, d, e]] {
                for k in t {
                    if index[k] == u32::MAX {
                        index[k] = buf.positions.len() as u32;
                        buf.positions.push(pos[k].to_array());
                        buf.normals.push([0.0, 1.0, 0.0]);
                        buf.uvs.push([pos[k].x / TEX, pos[k].z / TEX]);
                        buf.colors.push(colors[k].to_f32_array());
                    }
                    buf.indices.push(index[k]);
                }
                b.collision.push(t.map(|k| pos[k]));
            }
        }
    }
}

/// Lengths along a line of corners, from its first.
fn lengths(line: impl Iterator<Item = Vec3>) -> Vec<f32> {
    let mut last: Option<Vec3> = None;
    let mut total = 0.0;
    line.map(|p| {
        total += last.map_or(0.0, |q| q.distance(p));
        last = Some(p);
        total
    })
    .collect()
}

pub fn generate(s: &SkateSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x005C_A7E0);
    let nseed = rng.next_u64() as u32;
    let park = plan(s, &mut rng);
    let half = park.half;
    let tallest = park.sides.iter().map(|side| side.high).fold(0.0, f32::max);
    let deepest = park.bowls.iter().map(|bowl| bowl.deep).fold(0.0, f32::max);
    let paint = [srgb(0.78, 0.2, 0.16), srgb(0.16, 0.36, 0.72), srgb(0.86, 0.66, 0.14), srgb(0.2, 0.55, 0.3)][rng.below(4)];
    let steel = srgb(0.72, 0.74, 0.77);

    // Colours: concrete mottled as it was poured, paler down in the bowls
    // (each thing on the floor poured of its own, a little warmer or
    // cooler); grass.
    let mut b = Builder::default();
    let concrete = srgb(0.66, 0.66, 0.64);
    let grass = |p: Vec2| mix(srgb(0.36, 0.56, 0.26), srgb(0.5, 0.62, 0.3), 0.5 + perlin(p / 34.0, nseed) + 0.4 * perlin(p / 8.0, nseed ^ 7));
    let poured = |p: Vec3, tone: LinearRgba| {
        let c = mix(tone, srgb(0.66, 0.78, 0.84), smoothstep(-0.05, -0.6, p.y) * 0.75);
        scale(c, 0.94 + 0.1 * perlin(flat(p) / 6.0, nseed ^ 0x31) + 0.04 * perlin(flat(p) / 1.3, nseed ^ 0x32))
    };
    let tones: Vec<LinearRgba> = park.pieces.iter().map(|_| [srgb(0.72, 0.68, 0.61), srgb(0.6, 0.64, 0.69), srgb(0.7, 0.7, 0.68), mix(concrete, paint, 0.25)][rng.below(4)]).collect();
    let plain = |p: Vec3| poured(p, concrete);

    // The floor: a grid of flat squares over the slab and the banks behind
    // its decks (a whole number of the coarse grid's squares), concrete
    // where it's the slab's and grass beyond its edge; but for where the
    // ramps round it stand over it, and a rectangle round each bowl,
    // filled in from its edge to the bowl's lip (and the channel's).
    let fine = ((half + Vec2::splat(tallest / BERM + 2.0)) / COARSE).ceil() * COARSE;
    let (nx, nz) = ((2.0 * fine.x / FINE).round() as usize + 1, (2.0 * fine.y / FINE).round() as usize + 1);
    // (A corner near the slab's edge, where concrete meets grass, is moved
    // onto it, so the edge runs along the grid's lines rather than across
    // its squares.)
    let onto = |p: Vec2| {
        let d = park.inside(p);
        let e = 0.05;
        let up = Vec2::new(park.inside(p + Vec2::X * e) - park.inside(p - Vec2::X * e), park.inside(p + Vec2::Y * e) - park.inside(p - Vec2::Y * e)).normalize_or_zero();
        if d.abs() < FINE * 0.45 { p - up * d } else { p }
    };
    let (mut pos, mut colors, mut slab, mut under) = (Vec::with_capacity(nx * nz), Vec::with_capacity(nx * nz), Vec::with_capacity(nx * nz), Vec::with_capacity(nx * nz));
    for j in 0..nz {
        for i in 0..nx {
            let p = onto(Vec2::new(i as f32, j as f32) * FINE - fine);
            let on_slab = park.inside(p) >= -1e-3;
            pos.push(at(p, 0.0));
            colors.push(if on_slab { plain(at(p, 0.0)) } else { grass(p) });
            slab.push(on_slab);
            under.push(park.rim(p) > 0.005);
        }
    }
    // (Each bowl's hole: round its lip, then out along the channel's edge,
    // across its end and back. Bowls whose rectangles meet share one.)
    let holes: Vec<Vec<Vec2>> = park
        .bowls
        .iter()
        .map(|bowl| {
            let mut hole: Vec<Vec2> = bowl.lip[..=bowl.wall].iter().map(|(p, _)| *p).collect();
            hole.extend((bowl.wall..bowl.lip.len()).chain([0]).map(|k| bowl.lip[k].0 + bowl.way * (bowl.to - bowl.rounds[0].1)));
            hole
        })
        .collect();
    // (Of the grid's corners, from one to the one across, and which holes.)
    type Rect = ((usize, usize), (usize, usize), Vec<usize>);
    let mut rects: Vec<Rect> = Vec::new();
    for (k, hole) in holes.iter().enumerate() {
        let (lo, hi) = hole.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let lo = ((lo - Vec2::splat(0.3) + fine) / FINE).floor().max(Vec2::ZERO);
        let hi = ((hi + Vec2::splat(0.3) + fine) / FINE).ceil().min(Vec2::new(nx as f32 - 1.0, nz as f32 - 1.0));
        let mut rect = ((lo.x as usize, lo.y as usize), (hi.x as usize, hi.y as usize), vec![k]);
        while let Some(o) = rects.iter().position(|(a, c, _)| a.0 <= rect.1.0 && rect.0.0 <= c.0 && a.1 <= rect.1.1 && rect.0.1 <= c.1) {
            let (a, c, more) = rects.remove(o);
            rect = ((a.0.min(rect.0.0), a.1.min(rect.0.1)), (c.0.max(rect.1.0), c.1.max(rect.1.1)), [rect.2, more].concat());
        }
        rects.push(rect);
    }
    let in_rect = |i: usize, j: usize| rects.iter().any(|(a, c, _)| i >= a.0 && i < c.0 && j >= a.1 && j < c.1);
    let corners = |i: usize, j: usize| [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].map(|(i, j)| j * nx + i);
    let on_slab = |i: usize, j: usize| corners(i, j).into_iter().all(|k| slab[k]);
    let shown = |i: usize, j: usize| !in_rect(i, j) && !corners(i, j).into_iter().all(|k| under[k]);
    sheet(&mut b, Mat::Concrete, (nx, nz), &pos, &colors, |i, j| shown(i, j) && on_slab(i, j));
    sheet(&mut b, Mat::Plain, (nx, nz), &pos, &colors, |i, j| shown(i, j) && !on_slab(i, j));
    for (a, c, of) in &rects {
        let edge: Vec<Vec2> = (a.0..c.0)
            .map(|i| (i, a.1))
            .chain((a.1..c.1).map(|j| (c.0, j)))
            .chain((a.0 + 1..=c.0).rev().map(|i| (i, c.1)))
            .chain((a.1 + 1..=c.1).rev().map(|j| (a.0, j)))
            .map(|(i, j)| flat(pos[j * nx + i]))
            .collect();
        let inner: Vec<&[Vec2]> = of.iter().map(|k| holes[*k].as_slice()).collect();
        fill(&mut b, Mat::Concrete, &edge, &inner, &|p| at(p, 0.0), Vec3::Y, &plain);
    }
    // The grass round about, coarse and flat; sides down to a base under
    // it all.
    let far = ((fine.max_element() + FIELD) / COARSE).ceil() * COARSE;
    let cells = (2.0 * far / COARSE).round() as i32;
    for j in 0..cells {
        for i in 0..cells {
            let lo = Vec2::new(i as f32, j as f32) * COARSE - Vec2::splat(far);
            let mid = lo + Vec2::splat(COARSE * 0.5);
            if mid.x.abs() < fine.x && mid.y.abs() < fine.y {
                continue;
            }
            let corners = [lo, lo + Vec2::Y * COARSE, lo + Vec2::splat(COARSE), lo + Vec2::X * COARSE];
            b.poly_colors(Mat::Plain, &corners.map(|p| at(p, 0.0)), Vec3::Y, &corners.map(grass), Uv::World, true);
        }
    }
    let base = -deepest - 3.0;
    let soil = srgb(0.42, 0.32, 0.22);
    let square = [Vec2::new(-far, -far), Vec2::new(far, -far), Vec2::new(far, far), Vec2::new(-far, far)];
    for k in 0..4 {
        let (p, q) = (square[k], square[(k + 1) % 4]);
        b.poly_colors(Mat::Stone, &[at(p, 0.0), at(q, 0.0), at(q, base), at(p, base)], at(p + q, 0.0), &[soil, soil, scale(soil, 0.6), scale(soil, 0.6)], Uv::World, true);
    }
    b.poly(Mat::Stone, &square.map(|p| at(p, base)), Vec3::NEG_Y, scale(soil, 0.5), Uv::World, true);

    // The coping: a steel bar along the lip of every transition, standing
    // a little proud of the deck and of the vert below it.
    let coping = |b: &mut Builder, line: &[Option<(Vec3, Vec2)>]| {
        for w in line.windows(2) {
            if let (Some((p, i)), Some((q, j))) = (w[0], w[1]) {
                let (p, q) = (p + at(i, 0.0) * 0.02 + Vec3::Y * 0.005, q + at(j, 0.0) * 0.02 + Vec3::Y * 0.005);
                tube(b, Mat::Plain, p, q, (0.045, 0.045), 6, steel, false);
            }
        }
    };

    // The ramps round the slab: a section across them at each place round
    // its edge (the grass behind, the deck, the vert and the transition or
    // the bank down to the floor), joined into a band round it all.
    let places = park.round();
    let arcs = ((FRAC_PI_2 / TURN).max(tallest * ARC * FRAC_PI_2 / ALONG).ceil() as usize).max(2);
    let sections: Vec<Vec<Vec3>> = places
        .iter()
        .map(|(p, inward)| {
            let (_, high, quarter) = park.station(*p);
            let r = high * ARC;
            let mut section = vec![(-high / BERM, 0.0), (0.0, high), (DECK, high), (DECK, quarter * r + (1.0 - quarter) * high)];
            section.extend((1..=arcs).map(|k| {
                let a = FRAC_PI_2 * k as f32 / arcs as f32;
                let w = if k == arcs { r } else { r * (1.0 - a.cos()) };
                let on_arc = if k == arcs { 0.0 } else { r * (1.0 - a.sin()) };
                (DECK + w, quarter * on_arc + (1.0 - quarter) * (high - w * BANK).max(0.0))
            }));
            section.push((DECK + r.max(high / BANK), 0.0));
            section.into_iter().map(|(d, h)| at(*p + *inward * d, h)).collect()
        })
        .collect();
    // (Rows across it, each round it all and back to where it began.)
    let count = places.len();
    let rows: Vec<Vec<Vec3>> = (0..sections[0].len()).map(|k| (0..=count).map(|j| sections[j % count][k]).collect()).collect();
    let around = lengths(rows[2].iter().copied());
    let down: Vec<Vec<f32>> = (0..=count).map(|j| lengths(sections[j % count].iter().copied())).collect();
    let uvs: Vec<Vec<Vec2>> = (0..rows.len()).map(|k| (0..=count).map(|j| Vec2::new(around[j], down[j][k]) / TEX).collect()).collect();
    let want = |_: usize, j: usize| Vec3::Y + at(places[j % count].1, 0.0);
    let band = &rows;
    let raised = |k0: usize| move |i: usize, j: usize| [band[k0 + i][j], band[k0 + i][j + 1], band[k0 + i + 1][j], band[k0 + i + 1][j + 1]].iter().any(|p| p.y > 1e-4);
    let grassy = |p: Vec3| grass(flat(p));
    patch(&mut b, Mat::Plain, &rows[0..2], &uvs[0..2], &grassy, &want, &raised(0));
    for (from, to) in [(1, 2), (2, 3), (3, rows.len() - 1)] {
        patch(&mut b, Mat::Concrete, &rows[from..=to], &uvs[from..=to], &plain, &want, &raised(from));
    }
    // (Its coping, where it's a quarter pipe that's high enough.)
    let lips: Vec<Option<(Vec3, Vec2)>> = (0..=count)
        .map(|j| {
            let (p, inward) = places[j % count];
            let (_, high, quarter) = park.station(p);
            (quarter > 0.6 && high > 0.5).then_some((rows[2][j], inward))
        })
        .collect();
    coping(&mut b, &lips);

    // What stands on the floor, each of its own concrete.
    for (piece, tone) in park.pieces.iter().zip(&tones) {
        let color = |p: Vec3| poured(p, *tone);
        let high = piece.high;
        match piece.form {
            Form::Ramp { wide, flat, r } => {
                // Each end, from the flat out: its transition (and vert),
                // deck and back; its coping along the lip.
                let span = run(r, high);
                let corners = arc(r, high);
                let arc_top = corners.len() - if high > r + 1e-4 { 2 } else { 1 };
                for end in [-1.0, 1.0] {
                    let mut runs: Vec<Vec<Vec2>> = vec![
                        corners[..=arc_top].to_vec(),
                        corners[arc_top..].to_vec(),
                        vec![Vec2::new(span, high), Vec2::new(span + DECK, high)],
                        vec![Vec2::new(span + DECK, high), Vec2::new(span + DECK + high / BACK, 0.0)],
                    ];
                    for line in &mut runs {
                        for c in line.iter_mut() {
                            *c = Vec2::new(end * (flat + c.x), c.y);
                        }
                        if end < 0.0 {
                            line.reverse();
                        }
                    }
                    if end < 0.0 {
                        runs.reverse();
                    }
                    extrude(&mut b, piece.at, piece.along.perp(), piece.along, wide, &runs, &color);
                    let lip = |y: f32| Some((at(piece.place(Vec2::new(end * (flat + span), y)), high), -piece.along * end));
                    coping(&mut b, &[lip(-wide), lip(wide)]);
                }
            }
            Form::Spine { long, r } => {
                // Its two transitions back to back, the coping along the
                // ridge where they meet.
                let span = run(r, high);
                let corners = arc(r, high);
                let left: Vec<Vec2> = corners.iter().map(|c| Vec2::new(c.x - span, c.y)).collect();
                let right: Vec<Vec2> = corners.iter().rev().map(|c| Vec2::new(span - c.x, c.y)).collect();
                extrude(&mut b, piece.at, piece.along, piece.along.perp(), long, &[left, right], &color);
                let ridge = |x: f32| Some((at(piece.place(Vec2::new(x, 0.0)), high - 0.02), Vec2::ZERO));
                coping(&mut b, &[ridge(-long), ridge(long)]);
            }
            Form::Funbox { top } => frustum(&mut b, piece, top, [STEPS, BANK, BANK * 1.2, BANK * 1.2], &color),
            Form::Pyramid { top } => frustum(&mut b, piece, top, [BANK; 4], &color),
            Form::Rollers { count, pitch, wide } => {
                let (half, across) = (count as f32 * pitch * 0.5, wide + 0.8);
                let (mx, my) = ((2.0 * half / (pitch / 12.0)).ceil() as usize, (2.0 * across / 0.2).ceil() as usize);
                let local = |i: usize, j: usize| Vec2::new(-half + 2.0 * half * j as f32 / mx as f32, -across + 2.0 * across * i as f32 / my as f32);
                let rows: Vec<Vec<Vec3>> = (0..=my).map(|i| (0..=mx).map(|j| piece.place(local(i, j))).map(|p| at(p, piece.height(p))).collect()).collect();
                let uvs: Vec<Vec<Vec2>> = (0..=my).map(|i| (0..=mx).map(|j| local(i, j) / TEX).collect()).collect();
                let up = |i: usize, j: usize| [rows[i][j], rows[i][j + 1], rows[i + 1][j], rows[i + 1][j + 1]].iter().any(|p| p.y > 1e-4);
                patch(&mut b, Mat::Concrete, &rows, &uvs, &color, &|_, _| Vec3::Y, &up);
            }
            Form::Volcano { top, r } => {
                // Round it, the transition up from the floor to the flat
                // top's edge (from the edge out, as it's drawn).
                let span = run(r, high);
                let section: Vec<Vec2> = arc(r, high).iter().rev().map(|c| Vec2::new(top + span - c.x, c.y)).collect();
                let n = ((TAU * (top + span) / 0.35).ceil() as usize).max(24);
                let out = |j: usize| Vec2::from_angle(TAU * j as f32 / n as f32);
                let rows: Vec<Vec<Vec3>> = section.iter().map(|c| (0..=n).map(|j| at(piece.at + out(j) * c.x, c.y)).collect()).collect();
                let down = lengths(section.iter().map(|c| at(*c, 0.0)));
                let uvs: Vec<Vec<Vec2>> = down.iter().map(|v| (0..=n).map(|j| Vec2::new(TAU * (top + span) * j as f32 / n as f32, *v) / TEX).collect()).collect();
                let want = |k: usize, j: usize| {
                    let d = section[k + 1] - section[k];
                    at(out(j), 0.0) * -d.y + Vec3::Y * d.x
                };
                patch(&mut b, Mat::Concrete, &rows, &uvs, &color, &want, &|_, _| true);
                let disc: Vec<Vec3> = rows[0][..n].to_vec();
                let shades: Vec<LinearRgba> = disc.iter().map(|p| color(*p)).collect();
                b.poly_colors(Mat::Concrete, &disc, Vec3::Y, &shades, Uv::World, true);
            }
        }
    }

    // The bowls: each one's wall round from one side of the channel to the
    // other (its vert, then its arc down to the bottom, in even turns and
    // where the channel's slope crosses it), the bottom, the channel's
    // slope and its sides, and the coping round the lip.
    for bowl in &park.bowls {
        let (deep, r, first) = (bowl.deep, bowl.r, bowl.rounds[0].1);
        let n = ((FRAC_PI_2 / TURN).max(r * FRAC_PI_2 / ALONG).ceil() as usize).max(2);
        let cross = (1.0 - bowl.crossing() / r).clamp(-1.0, 1.0).acos();
        let mut turns: Vec<f32> = (0..=n).map(|k| FRAC_PI_2 * k as f32 / n as f32).collect();
        if turns.iter().all(|a| (a - cross).abs() > 1e-3) {
            turns.push(cross);
            turns.sort_by(f32::total_cmp);
        }
        let crossing = 1 + turns.iter().enumerate().min_by(|a, b| (a.1 - cross).abs().total_cmp(&(b.1 - cross).abs())).map_or(0, |(k, _)| k);
        // (As in from the lip, and up; the last at the bottom.)
        let mut section = vec![Vec2::ZERO];
        section.extend(turns.iter().enumerate().map(|(k, a)| if k == turns.len() - 1 { Vec2::new(r, -deep) } else { Vec2::new(r * (1.0 - a.cos()), -deep + r * (1.0 - a.sin())) }));
        let rows: Vec<Vec<Vec3>> = section.iter().map(|c| (0..=bowl.wall).map(|j| at(bowl.lip[j].0 + bowl.lip[j].1 * c.x, c.y)).collect()).collect();
        let around = lengths(rows[0].iter().copied());
        let down = lengths(section.iter().map(|c| at(*c, 0.0)));
        let uvs: Vec<Vec<Vec2>> = down.iter().map(|v| around.iter().map(|u| Vec2::new(*u, *v) / TEX).collect()).collect();
        let want = |_: usize, j: usize| Vec3::Y + at(bowl.lip[j].1, 0.0);
        patch(&mut b, Mat::Concrete, &rows[0..=1], &uvs[0..=1], &plain, &want, &|_, _| true);
        patch(&mut b, Mat::Concrete, &rows[1..], &uvs[1..], &plain, &want, &|_, _| true);
        let lip: Vec<Option<(Vec3, Vec2)>> = (0..=bowl.wall).map(|j| Some((rows[0][j], bowl.lip[j].1))).collect();
        coping(&mut b, &lip);
        // The bottom, round the feet of the walls all round.
        let feet: Vec<Vec2> = bowl.lip.iter().map(|(p, i)| *p + *i * r).collect();
        fill(&mut b, Mat::Concrete, &feet, &[], &|p| at(p, -deep), Vec3::Y, &plain);
        // The channel's slope: across it from one side to the other, out
        // from the foot of the wall to the lip (as in from the lip), at the
        // wall's own corners on its way; then on out beyond the lip till
        // it's up to the floor.
        let mut ins: Vec<f32> = section.iter().rev().map(|c| c.x).collect();
        ins.dedup();
        let height_in = |w: f32| if w == section[crossing].x { section[crossing].y } else { bowl.slope(w) };
        let across: Vec<usize> = (bowl.wall..bowl.lip.len()).chain([0]).collect();
        let long = bowl.to - first;
        let mut rows: Vec<Vec<Vec3>> = ins.iter().map(|w| across.iter().map(|j| at(bowl.lip[*j].0 + bowl.lip[*j].1 * *w, height_in(*w))).collect()).collect();
        rows.push(across.iter().map(|j| at(bowl.lip[*j].0 + bowl.way * long, 0.0)).collect());
        let uvs: Vec<Vec<Vec2>> = rows.iter().map(|row| row.iter().map(|p| flat(*p) / TEX).collect()).collect();
        patch(&mut b, Mat::Concrete, &rows, &uvs, &plain, &|_, _| Vec3::Y, &|_, _| true);
        // Its sides, upright. Through the wall, between the wall and the
        // slope: nearer the foot the slope's the higher, a side facing out
        // of the channel; nearer the lip the wall is, a side facing into it
        // (as out from the lip, and up). Out beyond the lip, between the
        // floor and the slope (as out along the channel, and up).
        for (j, toward) in [(bowl.wall, 1.0), (0, -1.0)] {
            let into = at(-bowl.lip[j].1.perp() * toward, 0.0);
            let place = |c: Vec2| at(bowl.lip[j].0 + bowl.lip[j].1 * -c.x, c.y);
            let wall: Vec<Vec2> = section[1..].iter().rev().map(|c| Vec2::new(-c.x, c.y)).collect();
            let slope: Vec<Vec2> = ins.iter().map(|w| Vec2::new(-*w, height_in(*w))).collect();
            let at_crossing = |line: &[Vec2]| line.iter().position(|c| c.x == -section[crossing].x).unwrap_or(0);
            let (wx, sx) = (at_crossing(&wall), at_crossing(&slope));
            let near: Vec<Vec2> = wall[..=wx].iter().chain(slope[1..sx].iter().rev()).copied().collect();
            let beyond: Vec<Vec2> = wall[wx..].iter().chain(slope[sx + 1..].iter().rev()).copied().collect();
            fill(&mut b, Mat::Concrete, &near, &[], &place, -into, &plain);
            fill(&mut b, Mat::Concrete, &beyond, &[], &place, into, &plain);
            let out = [Vec2::ZERO, Vec2::new(long, 0.0), Vec2::new(0.0, height_in(0.0)), Vec2::new(0.0, section[1].y)];
            fill(&mut b, Mat::Concrete, &out, &[], &|c| at(bowl.lip[j].0 + bowl.way * c.x, c.y), at(bowl.way.perp() * toward, 0.0), &plain);
        }
    }

    // A funbox's steps, drawn over their slope (which is what's solid),
    // closed at their sides, with a handrail down the middle of them and a
    // ledge down one side (both in the way of whoever walks there, as the
    // rails and ledges about the floor are).
    let mut fixed: Vec<Bar> = park.bars.clone();
    for piece in &park.pieces {
        let Form::Funbox { top } = piece.form else { continue };
        let high = piece.high;
        let count = (high / 0.18).round().max(1.0) as usize;
        let (rise, tread) = (high / count as f32, high / STEPS / count as f32);
        let across = at(piece.along.perp(), 0.0) * top.y;
        let p = |x: f32, y: f32| at(piece.place(Vec2::new(x, 0.0)), y);
        for k in 0..count {
            let (x0, x1, y) = (top.x + k as f32 * tread, top.x + (k + 1) as f32 * tread, high - k as f32 * rise);
            b.poly(Mat::Concrete, &[p(x0, y) - across, p(x0, y) + across, p(x1, y) + across, p(x1, y) - across], Vec3::Y, scale(concrete, 1.04), Uv::World, false);
            b.poly(Mat::Concrete, &[p(x1, y) - across, p(x1, y) + across, p(x1, y - rise) + across, p(x1, y - rise) - across], at(piece.along, 0.0), scale(concrete, 0.8), Uv::World, false);
            for side in [-1.0, 1.0] {
                let by = across * side;
                b.poly(Mat::Concrete, &[p(x0, y) + by, p(x1, y) + by, p(x1, y - rise) + by], by, scale(concrete, 0.9), Uv::World, false);
            }
        }
        let (head, foot) = (p(top.x - 0.9, high), p(top.x + high / STEPS + 0.3, 0.0));
        let knee = p(top.x, high);
        for (from, to) in [(head, knee), (knee, foot)] {
            tube(&mut b, Mat::Plain, from + Vec3::Y * 0.8, to + Vec3::Y * 0.8, (0.035, 0.035), 6, paint, true);
        }
        for post in [head, knee, foot] {
            tube(&mut b, Mat::Plain, post, post + Vec3::Y * 0.8, (0.03, 0.03), 6, paint, true);
        }
        let side = across * 0.82;
        let (up, down) = (p(top.x, high + 0.18) + side, p(top.x + high / STEPS, 0.18) + side);
        let slope = (down - up) * 0.5;
        let lift = slope.cross(at(piece.along.perp(), 0.0)).normalize_or(Vec3::Y);
        b.obox(Mat::Concrete, (up + down) * 0.5, slope, lift * if lift.y < 0.0 { -0.22 } else { 0.22 }, at(piece.along.perp(), 0.0) * 0.25, scale(paint, 0.9), true);
        let run = high / STEPS;
        fixed.push(Bar { at: piece.place(Vec2::new(top.x + (run - 0.6) * 0.5, 0.0)), along: piece.along, half: Vec2::new((run + 1.2) * 0.5, 0.05), high: 0.8, rail: true });
        fixed.push(Bar { at: piece.place(Vec2::new(top.x + run * 0.5, top.y * 0.82)), along: piece.along, half: Vec2::new(run * 0.5, 0.25), high: 0.4, rail: false });
    }

    // The rails, ledges and pads.
    for bar in &park.bars {
        let (y, along, across) = (park.height(bar.at), at(bar.along, 0.0), at(bar.along.perp(), 0.0));
        let middle = at(bar.at, y);
        if bar.rail {
            let (p, q) = (middle - along * bar.half.x, middle + along * bar.half.x);
            tube(&mut b, Mat::Plain, p + Vec3::Y * bar.high, q + Vec3::Y * bar.high, (0.04, 0.04), 8, paint, true);
            for post in [p + along * 0.15, middle, q - along * 0.15] {
                tube(&mut b, Mat::Plain, post - Vec3::Y * 0.1, post + Vec3::Y * bar.high, (0.035, 0.035), 6, scale(paint, 0.85), true);
            }
            continue;
        }
        b.post(Mat::Concrete, bar.at, bar.along, bar.half, y - 0.15, y + bar.high, scale(concrete, 0.9), true);
        // (Steel along its edges, for grinding.)
        for edge in [-1.0, 1.0] {
            let line = middle + across * (edge * bar.half.y) + Vec3::Y * bar.high;
            tube(&mut b, Mat::Plain, line - along * bar.half.x, line + along * bar.half.x, (0.03, 0.03), 4, if edge > 0.0 { paint } else { steel }, false);
        }
    }

    // The car park before the open front, a path from it to the slab; the
    // start's on the path.
    let front = half.y;
    let (lot, deep) = (Vec2::new(0.0, fine.y + 12.0), Vec2::new(13.0, 7.5));
    let asphalt = srgb(0.3, 0.3, 0.32);
    strip_decal(&mut b, Mat::Plain, lot - Vec2::X * deep.x, lot + Vec2::X * deep.x, deep.y, Y_ROAD, asphalt);
    for k in -5..=5 {
        let x = k as f32 * 2.6;
        for way in [-1.0, 1.0] {
            strip_decal(&mut b, Mat::Plain, lot + Vec2::new(x, way * 2.4), lot + Vec2::new(x, way * deep.y), 0.06, Y_MARK, srgb(0.9, 0.9, 0.88));
        }
    }
    strip_decal(&mut b, Mat::Stone, Vec2::new(0.0, front), lot - Vec2::Y * deep.y, 1.6, Y_PAVE, srgb(0.66, 0.64, 0.6));
    let start_at = Vec2::new(0.0, (front + lot.y - deep.y) * 0.5);

    // Lamps on posts, lit at any hour. (Real lights, for the game to put
    // on those nearest the eye: strong enough to show under the moon, each
    // over a few metres about its post.)
    let posts: Vec<Vec2> = if s.lamps { park.posts() } else { Vec::new() };
    let mut lamps: Vec<Lamp> = Vec::new();
    for p in &posts {
        let foot = at(*p, park.height(*p));
        let head = foot + Vec3::Y * POST - at(p.normalize_or_zero(), 0.0) * 1.2;
        tube(&mut b, Mat::Plain, foot - Vec3::Y * 0.3, foot + Vec3::Y * POST, (0.09, 0.06), 6, scale(steel, 0.6), true);
        tube(&mut b, Mat::Plain, foot + Vec3::Y * POST, head, (0.05, 0.05), 6, scale(steel, 0.6), false);
        b.obox(Mat::Lamp, head - Vec3::Y * 0.08, Vec3::X * 0.3, Vec3::Y * 0.06, Vec3::Z * 0.3, LinearRgba::rgb(1.0, 0.96, 0.88), false);
        lamps.push(Lamp { at: head - Vec3::Y * 0.3, color: [1.0, 0.93, 0.8], power: LIT, space: 0 });
    }

    // Trees about the field, clear of the slab's banks, the car park and
    // the path.
    let mut trees: Vec<Vec2> = Vec::new();
    for _ in 0..(far * far / 110.0) as usize {
        let p = Vec2::new(rand(&mut rng, -far + 3.0, far - 3.0), rand(&mut rng, -far + 3.0, far - 3.0));
        let on_lot = (p - lot).abs().cmple(deep + Vec2::splat(4.0)).all() || (p.x.abs() < 5.0 && p.y > 0.0);
        if (p.x.abs() < fine.x + 3.0 && p.y.abs() < fine.y + 3.0) || on_lot || trees.iter().any(|t| t.distance(p) < 5.0) {
            continue;
        }
        let kind = if rng.chance(0.7) { TreeKind::Round } else { TreeKind::Conifer };
        tree(&mut b, at(p, 0.0), rand(&mut rng, 5.0, 9.0), kind, &mut rng);
        trees.push(p);
    }

    // Places to stand: a grid of them where the ground's near enough
    // level and nothing stands; each joined to those about it that it's a
    // straight walk to, or a drop that's safe.
    let clear = |p: Vec2| !fixed.iter().any(|bar| bar.holds(p, 0.5)) && posts.iter().chain(&trees).all(|o| o.distance(p) > 0.9);
    let across = ((far - 2.0) / SPACING) as i32;
    let slot = |i: i32, j: i32| ((j + across) * (2 * across + 1) + i + across) as usize;
    let spot = |i: i32, j: i32| Vec2::new(i as f32, j as f32) * SPACING;
    let mut nav = NavGraph::default();
    let mut id = vec![u32::MAX; ((2 * across + 1) * (2 * across + 1)) as usize];
    for j in -across..=across {
        for i in -across..=across {
            let p = spot(i, j);
            if park.normal(p).y >= LEVEL && clear(p) {
                id[slot(i, j)] = nav.add_node(at(p, park.height(p)));
            }
        }
    }
    // How the straight way from `p` to `q` goes: walked (nowhere too
    // steep), or a drop from the higher (nothing between them higher than
    // it), or neither.
    let way = |p: Vec2, q: Vec2| {
        let steps = (p.distance(q) / 0.25).ceil().max(1.0) as usize;
        let heights: Vec<f32> = (0..=steps).map(|k| park.height(p.lerp(q, k as f32 / steps as f32))).collect();
        let open = (1..steps).all(|k| clear(p.lerp(q, k as f32 / steps as f32)));
        let steepest = heights.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max) / (p.distance(q) / steps as f32);
        let (from, to) = (heights[0], heights[steps]);
        let top = heights.iter().copied().fold(f32::MIN, f32::max);
        (open && steepest <= WALKED, open && (from - to).abs() > 0.3 && (from - to).abs() <= SAFE_DROP - 0.2 && top <= from.max(to) + 0.05)
    };
    for j in -across..=across {
        for i in -across..=across {
            let here = id[slot(i, j)];
            if here == u32::MAX {
                continue;
            }
            // (Those next to it; and those two off, where the one between
            // is no place to stand: across a bank, down off a deck.)
            for (di, dj) in [(1, 0), (0, 1), (1, 1), (-1, 1), (2, 0), (0, 2), (2, 2), (-2, 2), (2, 1), (1, 2), (-1, 2), (-2, 1)] {
                let (ni, nj) = (i + di, j + dj);
                if ni.abs() > across || nj > across || id[slot(ni, nj)] == u32::MAX {
                    continue;
                }
                let between: &[(i32, i32)] = match (di, dj) {
                    (2, 0) => &[(1, 0)],
                    (0, 2) => &[(0, 1)],
                    (2, 2) => &[(1, 1)],
                    (-2, 2) => &[(-1, 1)],
                    (2, 1) => &[(1, 0), (1, 1)],
                    (1, 2) => &[(0, 1), (1, 1)],
                    (-1, 2) => &[(0, 1), (-1, 1)],
                    (-2, 1) => &[(-1, 0), (-1, 1)],
                    _ => &[],
                };
                if between.iter().any(|(mi, mj)| id[slot(i + mi, j + mj)] != u32::MAX) {
                    continue;
                }
                let there = id[slot(ni, nj)];
                let (walked, drop) = way(spot(i, j), spot(ni, nj));
                if walked {
                    nav.add_edge(here, there, Vec::new());
                } else if drop {
                    let down = nav.nodes[here as usize].y > nav.nodes[there as usize].y;
                    nav.add_drop(if down { here } else { there }, if down { there } else { here }, Vec::new());
                }
            }
        }
    }
    // Down each bowl's channel, a line of places of its own (the grid's
    // needn't fall in it): from the bottom out to the floor beyond, each
    // joined to the next, and the ends to the grid's places about them.
    for bowl in &park.bowls {
        let (from, to) = (bowl.foot() - 1.5, bowl.to + 1.0);
        let steps = ((to - from) / 1.25).ceil() as usize;
        let line: Vec<u32> = (0..=steps)
            .map(|k| bowl.middle() + bowl.way * (from + (to - from) * k as f32 / steps as f32))
            .filter(|p| clear(*p))
            .map(|p| nav.add_node(at(p, park.height(p))))
            .collect();
        let place = |nav: &NavGraph, k: u32| flat(nav.nodes[k as usize]);
        for w in line.windows(2) {
            if way(place(&nav, w[0]), place(&nav, w[1])).0 {
                nav.add_edge(w[0], w[1], Vec::new());
            }
        }
        for end in [line.first(), line.last()].into_iter().flatten() {
            let p = place(&nav, *end);
            let (ci, cj) = ((p.x / SPACING).round() as i32, (p.y / SPACING).round() as i32);
            for (i, j) in (ci - 2..=ci + 2).flat_map(|i| (cj - 2..=cj + 2).map(move |j| (i, j))) {
                if i.abs() > across || j.abs() > across || id[slot(i, j)] == u32::MAX || spot(i, j).distance(p) > 3.6 {
                    continue;
                }
                if way(p, spot(i, j)).0 {
                    nav.add_edge(*end, id[slot(i, j)], Vec::new());
                }
            }
        }
    }
    let Some(start) = nav.nearest(at(start_at, 0.0)) else { return Err("Nowhere to stand".into()) };
    // The goal: the bottom of the first bowl (if it's walked to), or as
    // far off as there is to walk.
    let (dist, _) = nav.dijkstra(start);
    let goal = park.bowls.first().and_then(|bowl| nav.nearest(at(bowl.middle(), -bowl.deep))).filter(|k| dist[*k as usize].is_finite() && nav.nodes[*k as usize].y < -0.5);

    let summary = format!("{:.0} m long", half.x * 2.0);
    let mut details = format!("{:.0} by {:.0} m · ramps {tallest:.1} m high", half.x * 2.0, half.y * 2.0);
    for (count, one, many) in [(park.bowls.len(), "bowl", "bowls"), (park.pieces.len(), "thing to ride over", "things to ride over"), (park.bars.len(), "rail or ledge", "rails and ledges")] {
        if count > 0 {
            details += &format!(" · {}", plural(count, one, many));
        }
    }
    let mut world = finish(b, nav, start, goal, summary, details);
    world.lamps.extend(lamps);
    Ok(world)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;

    fn planned(s: &SkateSettings, seed: u64) -> Park {
        let mut rng = Rng::new(seed ^ 0x005C_A7E0);
        rng.next_u64();
        plan(s, &mut rng)
    }

    #[test]
    fn a_transition_is_an_arc_from_the_floor_up_to_upright_then_its_vert() {
        // As high as its radius and more: a quarter circle, then straight
        // up to its lip.
        let (r, high) = (2.0, 2.2);
        assert!(run(r, high) == r && curve(0.0, r, high) == 0.0 && curve(r, r, high) == high && curve(r + 5.0, r, high) == high);
        assert!((curve(r - 1e-3, r, high) - r).abs() < 0.07, "{}", curve(r - 1e-3, r, high));
        let heights: Vec<f32> = (0..=200).map(|k| curve(r * k as f32 / 200.0, r, high)).collect();
        assert!(heights.windows(2).all(|w| w[1] >= w[0]));
        // (Every point of the arc is its radius from the arc's middle.)
        for u in [0.5, 1.2, 1.9] {
            assert!((Vec2::new(u, r - curve(u, r, high)).length() - r).abs() < 1e-4);
        }
        let corners = arc(r, high);
        assert!(corners[0] == Vec2::ZERO && (corners[corners.len() - 2] - Vec2::new(r, r)).length() < 1e-5 && corners[corners.len() - 1] == Vec2::new(r, high));
        assert!(corners.windows(2).take(corners.len() - 2).all(|w| w[0].distance(w[1]) <= ALONG + 1e-4), "corners too far apart");
        // Lower than its radius, it stops short of upright, at its lip.
        let (r, high) = (2.4, 1.2);
        assert!(run(r, high) < r && (curve(run(r, high), r, high) - high).abs() < 1e-5);
        let corners = arc(r, high);
        assert!((corners[corners.len() - 1] - Vec2::new(run(r, high), high)).length() < 1e-4);
    }

    #[test]
    fn triangles_cover_a_polygon_and_leave_its_holes_open() {
        // A square with a round hole in it, a notch out of the hole (as a
        // bowl's with its channel): the triangles' area is the square's
        // less the hole's, and none is over the hole.
        let side = |k: usize| k as f32 * 0.5;
        let square: Vec<Vec2> = (0..40)
            .map(|k| Vec2::new(side(k), 0.0))
            .chain((0..40).map(|k| Vec2::new(20.0, side(k))))
            .chain((0..40).map(|k| Vec2::new(20.0 - side(k), 20.0)))
            .chain((0..40).map(|k| Vec2::new(0.0, 20.0 - side(k))))
            .collect();
        let middle = Vec2::splat(10.0);
        let mut hole: Vec<Vec2> = (0..60).map(|k| middle + Vec2::from_angle(0.3 + 5.68 * k as f32 / 59.0) * 6.0).collect();
        hole.extend([Vec2::new(17.0, 9.0), Vec2::new(17.0, 12.0)]);
        let tris = triangulate(&square, &[&hole]);
        let all: Vec<Vec2> = square.iter().chain(&hole).copied().collect();
        let area = |t: &[usize; 3]| 0.5 * (all[t[1]] - all[t[0]]).perp_dot(all[t[2]] - all[t[0]]).abs();
        let hole_area = 0.5 * (0..hole.len()).map(|k| hole[k].perp_dot(hole[(k + 1) % hole.len()])).sum::<f32>().abs();
        let total: f32 = tris.iter().map(area).sum();
        assert!((total - (400.0 - hole_area)).abs() < 0.01, "{total} against {}", 400.0 - hole_area);
        for t in &tris {
            let mid = (all[t[0]] + all[t[1]] + all[t[2]]) / 3.0;
            assert!(mid.distance(middle) > 5.0, "a triangle over the hole at {mid}");
        }
    }

    #[test]
    fn what_stands_on_the_floor_is_clear_of_the_rest_and_of_the_ramps() {
        for seed in 0..6 {
            let s = SkateSettings { size: 110.0, bowls: 3, obstacles: 1.0, rails: 1.0, ..SkateSettings::default() };
            let park = planned(&s, seed);
            // (Each as a round: where, and how far it reaches.)
            let mut rounds: Vec<(Vec2, f32)> = park.bowls.iter().map(|b| (b.middle(), b.reach)).collect();
            rounds.extend(park.pieces.iter().map(|p| (p.at, p.reach())));
            rounds.extend(park.bars.iter().map(|b| (b.at, b.half.length())));
            assert!(park.bowls.len() >= 2 && park.pieces.len() >= 8 && park.bars.len() >= 8, "seed {seed}: {} bowls, {} pieces, {} bars", park.bowls.len(), park.pieces.len(), park.bars.len());
            for (k, (p, r)) in rounds.iter().enumerate() {
                assert!(rounds[..k].iter().all(|(o, q)| o.distance(*p) > r + q), "seed {seed}: number {k} runs into another");
                // (On the flat floor: the ramps round the slab don't reach it.)
                for turn in 0..8 {
                    let edge = *p + Vec2::from_angle(TAU * turn as f32 / 8.0) * (r + 0.3);
                    assert!(park.rim(edge) == 0.0 && park.inside(edge) > 0.0, "seed {seed}: number {k} is on a ramp at {edge}");
                }
            }
            // The mini ramp first, then a funbox; and the ground at each
            // one's middle is its own.
            assert!(matches!(park.pieces[0].form, Form::Ramp { .. }) && matches!(park.pieces[1].form, Form::Funbox { .. }));
            for piece in &park.pieces {
                let own = piece.height(piece.at + piece.along * 0.01);
                assert!((park.height(piece.at + piece.along * 0.01) - own).abs() < 1e-5 && own >= 0.0);
                // (Nothing of it beyond its reach.)
                assert!((0..16).all(|turn| piece.height(piece.at + Vec2::from_angle(TAU * turn as f32 / 16.0) * (piece.reach() + 0.05)) == 0.0), "seed {seed}: {:?} reaches further", piece.form);
            }
            // A bowl's channel comes up to the floor inside its reach, and
            // its lip is where it says.
            for bowl in &park.bowls {
                let end = bowl.middle() + bowl.way * (bowl.to - 0.05);
                assert!(bowl.height(end, 0.0) > -0.05 && bowl.height(end, 0.0) < 0.0 && bowl.to < bowl.reach);
                assert!(bowl.lip.iter().all(|(p, i)| bowl.inside(*p).abs() < 1e-3 && bowl.inside(*p + *i * 0.2) > 0.19), "seed {seed}: a lip that isn't one");
            }
        }
    }

    #[test]
    fn the_ramps_stand_as_high_as_asked_and_the_bowls_go_as_deep() {
        for (height, seed) in [(2.2, 0), (1.0, 1), (3.6, 2)] {
            let s = SkateSettings { height, size: 90.0, ..SkateSettings::default() };
            let (park, w) = (planned(&s, seed), generate(&s, seed).unwrap());
            let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
            let mut ground = |p: Vec2| world.raycast_static(at(p, 12.0), at(p, -12.0)).map(|hit| 12.0 - hit.0 * 24.0).unwrap();
            // The deck across the far end, the floor, the bottom of the
            // bowl: as planned, and as built.
            let deck = Vec2::new(park.half.x - 1.0, 3.0);
            assert!((park.height(deck) - height).abs() < 1e-4 && (ground(deck) - height).abs() < 0.02, "{height}: the deck's at {}", ground(deck));
            // Its lip's upright: just in from the deck, the top of the
            // transition's arc, its vert lower than the deck.
            let vert = Vec2::new(park.half.x - DECK - 0.002, 3.0);
            assert!(park.height(vert) < height * ARC && (ground(vert) - park.height(vert)).abs() < 0.06, "{height}: just under the lip's at {}", ground(vert));
            let bowl = &park.bowls[0];
            let deep = height.clamp(1.2, 3.0);
            assert!((ground(bowl.middle()) + deep).abs() < 0.02 && bowl.deep == deep, "{height}: the bowl's bottom is at {}", ground(bowl.middle()));
            // The front's open: level from the grass onto the slab. Behind
            // the decks the grass falls away to the field.
            for z in [park.half.y - 3.0, park.half.y, park.half.y + 3.0] {
                assert!(ground(Vec2::new(0.3, z)).abs() < 0.02, "{height}: the front's {} up at {z}", ground(Vec2::new(0.3, z)));
            }
            let behind = [1.0, 2.0 * height + 1.0].map(|out| ground(Vec2::new(park.half.x + out, 0.0)));
            assert!(behind[0] < height && behind[0] > height - 1.0 && behind[1].abs() < 0.02, "{height}: behind the deck {behind:?}");
            // The goal's in the bowl, and it's walked to and back from.
            let goal = w.nav.nodes[w.goal as usize];
            assert!((goal.y + deep).abs() < 0.05 && bowl.inside(Vec2::new(goal.x, goal.z)) > 0.0, "{height}: the goal's at {goal}");
            assert!(!w.nav.path(w.start, w.goal).is_empty() && !w.nav.path(w.goal, w.start).is_empty(), "{height}: no way into the bowl, or none out");
        }
    }

    /// Points over the park where it's to be built as planned, each with
    /// how near it's to be (more on a slope): on a grid over the slab and
    /// its banks, but for those by an upright face (where the ground's two
    /// heights at once) or by a bowl's lip, and those under what's laid
    /// over the plan (the rails, ledges and pads, the funboxes' steps, the
    /// lamps).
    fn checked(park: &Park, by: f32) -> Vec<(Vec2, f32)> {
        let reach = park.half + Vec2::splat(4.0);
        let n = (2.0 * reach / by).ceil();
        let posts = park.posts();
        let mut out = Vec::new();
        for j in 0..n.y as usize {
            for i in 0..n.x as usize {
                let p = Vec2::new(i as f32 * by + 0.013, j as f32 * by + 0.007) - reach;
                let h = park.height(p);
                let steep = (0..8).map(|k| (park.height(p + Vec2::from_angle(TAU * k as f32 / 8.0) * 0.06) - h).abs()).fold(0.0, f32::max) / 0.06;
                let laid = park.bars.iter().any(|bar| bar.holds(p, 0.3))
                    || park.pieces.iter().any(|piece| piece.steps(p))
                    || park.bowls.iter().any(|bowl| bowl.inside(p).abs() < 0.08)
                    || posts.iter().any(|o| o.distance(p) < 0.3);
                if steep < 4.0 && !laid {
                    out.push((p, 0.03 + 0.03 * steep));
                }
            }
        }
        out
    }

    #[test]
    fn the_ground_is_built_as_planned_with_nothing_missing() {
        // Down onto the solid ground, and onto the concrete as it's drawn,
        // all over the slab and its banks: they're as high as planned (as
        // near as their corners allow, on a slope), with no hole to fall
        // through and nothing standing up through them.
        let big = SkateSettings { size: 110.0, height: 3.6, bowls: 3, obstacles: 1.0, ..SkateSettings::default() };
        let small = SkateSettings { size: 40.0, height: 1.0, bowls: 2, ..SkateSettings::default() };
        for (s, seed) in [(SkateSettings::default(), 1), (big, 2), (small, 3)] {
            let (park, w) = (planned(&s, seed), generate(&s, seed).unwrap());
            let mut solid = CollisionWorld::new(w.collision.clone(), w.cell);
            let buf = &w.meshes[Mat::Concrete as usize];
            let corner = |i: u32| Vec3::from_array(buf.positions[i as usize]);
            let drawn: Vec<[Vec3; 3]> = buf.indices.as_chunks::<3>().0.iter().map(|t| t.map(corner)).collect();
            let mut seen = CollisionWorld::new(drawn, w.cell);
            let mut misses = Vec::new();
            for (p, within) in checked(&park, 0.23) {
                let h = park.height(p);
                let solid_at = solid.raycast_static(at(p, 12.0), at(p, -12.0)).map(|hit| 12.0 - hit.0 * 24.0);
                if solid_at.is_none_or(|y| (y - h).abs() > within) {
                    misses.push(format!("solid at {p}: {solid_at:?}, not {h}"));
                }
                if park.inside(p) > 0.3 {
                    let seen_at = seen.raycast_static(at(p, 12.0), at(p, -12.0)).map(|hit| 12.0 - hit.0 * 24.0);
                    if seen_at.is_none_or(|y| (y - h).abs() > within) {
                        misses.push(format!("drawn at {p}: {seen_at:?}, not {h}"));
                    }
                }
            }
            assert!(misses.is_empty(), "seed {seed}: {} of them, the first:\n{}", misses.len(), misses[..misses.len().min(12)].join("\n"));
            // And nothing solid that's a sliver.
            assert!(w.collision.iter().all(|[a, b, c]| (*b - *a).cross(*c - *a).length() > 1e-7), "seed {seed}: a triangle with no area");
        }
    }

    #[test]
    fn nothing_is_missing_in_front_of_whats_solid() {
        // Along the ground and a little over it, every way: wherever the
        // way runs into what's planned solid (an upright side, a vert, a
        // transition, a bank), there's a face to meet it, solid and drawn.
        let big = SkateSettings { size: 110.0, height: 3.6, bowls: 3, obstacles: 1.0, ..SkateSettings::default() };
        for (s, seed) in [(SkateSettings::default(), 1), (big, 2)] {
            let (park, w) = (planned(&s, seed), generate(&s, seed).unwrap());
            let mut solid = CollisionWorld::new(w.collision.clone(), w.cell);
            let drawn: Vec<[Vec3; 3]> = [Mat::Concrete, Mat::Plain]
                .iter()
                .flat_map(|m| {
                    let buf = &w.meshes[*m as usize];
                    buf.indices.as_chunks::<3>().0.iter().map(|t| t.map(|i| Vec3::from_array(buf.positions[i as usize]))).collect::<Vec<_>>()
                })
                .collect();
            let mut seen = CollisionWorld::new(drawn, w.cell);
            let (posts, reach) = (park.posts(), park.half + Vec2::splat(4.0));
            let laid = |q: Vec2| park.bars.iter().any(|bar| bar.holds(q, 0.3)) || park.pieces.iter().any(|piece| piece.steps(q)) || posts.iter().any(|o| o.distance(q) < 0.3);
            let mut rng = Rng::new(7);
            let (mut misses, mut met) = (Vec::new(), 0);
            for _ in 0..8000 {
                let p = Vec2::new(rand(&mut rng, -reach.x, reach.x), rand(&mut rng, -reach.y, reach.y));
                let (h, dir) = (park.height(p), Vec2::from_angle(rand(&mut rng, 0.0, TAU)));
                let y = h + rand(&mut rng, 0.05, 1.5);
                // (From where the ground's of one height, to where the way
                // runs into it; not through what's laid over the plan.)
                if (0..8).any(|k| (park.height(p + Vec2::from_angle(TAU * k as f32 / 8.0) * 0.05) - h).abs() > 0.05) {
                    continue;
                }
                let Some(into) = (1..400).map(|k| k as f32 * 0.02).find(|d| park.height(p + dir * *d) > y) else { continue };
                if (0..=(into / 0.1) as usize).any(|k| laid(p + dir * (k as f32 * 0.1))) {
                    continue;
                }
                met += 1;
                for (world, what) in [(&mut solid, "solid"), (&mut seen, "drawn")] {
                    let hit = world.raycast_static(at(p, y), at(p + dir * (into + 0.1), y)).map(|hit| hit.0 * (into + 0.1));
                    if hit.is_none_or(|d| d > into + 0.05) {
                        misses.push(format!("{what}: from {p} {y} towards {dir}, in at {into}: met at {hit:?}"));
                    }
                }
            }
            assert!(met > 1000 && misses.is_empty(), "seed {seed}: {} of {met}, the first:\n{}", misses.len(), misses[..misses.len().min(12)].join("\n"));
        }
    }

    #[test]
    fn its_faces_face_out_of_whats_solid() {
        // Every face of the concrete that's drawn faces up, or (an upright
        // one, or near it) faces where the ground's lower: seen from in
        // front it's drawn, and from behind (where it's hidden) it isn't.
        for (s, seed) in [(SkateSettings::default(), 1), (SkateSettings { size: 110.0, height: 3.6, bowls: 3, obstacles: 1.0, ..SkateSettings::default() }, 2)] {
            let (park, w) = (planned(&s, seed), generate(&s, seed).unwrap());
            let buf = &w.meshes[Mat::Concrete as usize];
            let corner = |i: u32| Vec3::from_array(buf.positions[i as usize]);
            let mut wrong = Vec::new();
            for t in buf.indices.as_chunks::<3>().0 {
                let [a, b, c] = t.map(corner);
                let Some(n) = (b - a).cross(c - a).try_normalize() else { continue };
                let mid = (a + b + c) / 3.0;
                let p = flat(mid);
                if park.bars.iter().any(|bar| bar.holds(p, 0.3)) || park.pieces.iter().any(|piece| piece.steps(p)) {
                    continue;
                }
                // (An upright sliver's normal comes out a little off level.)
                if n.y < -0.02 {
                    wrong.push(format!("facing down at {mid}: {a} {b} {c} {n}"));
                } else if n.y < 0.5 {
                    let out = flat(n).normalize() * 0.04;
                    let (front, behind) = (park.height(p + out), park.height(p - out));
                    if front > mid.y + 0.03 || behind < mid.y - 0.03 {
                        wrong.push(format!("facing the wrong way at {mid}: {front} in front, {behind} behind"));
                    }
                }
            }
            assert!(wrong.is_empty(), "seed {seed}: {} faces, the first:\n{}", wrong.len(), wrong[..wrong.len().min(12)].join("\n"));
        }
    }

    #[test]
    fn decks_and_lips_are_dropped_from_where_its_safe() {
        let s = SkateSettings::default();
        let w = generate(&s, 3).unwrap();
        // One-way ways: each down, by more than a step and no more than is
        // safe; some of them into the bowl, some off the decks.
        let back = |a: u32, b: u32| w.nav.adj[b as usize].iter().any(|(_, n)| *n == a);
        let drops: Vec<(Vec3, Vec3)> = w.nav.edges.iter().filter(|e| !back(e.a, e.b)).map(|e| (w.nav.nodes[e.a as usize], w.nav.nodes[e.b as usize])).collect();
        assert!(drops.iter().all(|(a, c)| a.y - c.y > 0.3 && a.y - c.y <= SAFE_DROP), "a drop that isn't one");
        assert!(drops.iter().any(|(a, c)| a.y.abs() < 0.05 && c.y < -1.5) && drops.iter().any(|(a, c)| a.y > 1.5 && c.y.abs() < 0.05), "{} drops", drops.len());
        // Too high to be safe, there are none: the tallest ramps' decks
        // are walked up to from behind, and not dropped from.
        let tall = generate(&SkateSettings { height: 3.6, bowls: 0, obstacles: 0.0, ..s }, 3).unwrap();
        let back = |a: u32, b: u32| tall.nav.adj[b as usize].iter().any(|(_, n)| *n == a);
        let ends = |e: &crate::NavEdge| (tall.nav.nodes[e.a as usize], tall.nav.nodes[e.b as usize]);
        let steep: Vec<(Vec3, Vec3)> = tall.nav.edges.iter().filter(|e| !back(e.a, e.b)).map(ends).filter(|(a, c)| a.y - c.y > SAFE_DROP).collect();
        assert!(steep.is_empty(), "dropped from too high: {steep:?}");
        let (dist, _) = tall.nav.dijkstra(tall.start);
        assert!((0..tall.nav.nodes.len()).any(|k| tall.nav.nodes[k].y > 3.0 && dist[k].is_finite()), "the decks aren't walked up to");
    }

    #[test]
    fn it_has_a_car_park_and_lamps_if_asked() {
        let s = SkateSettings::default();
        let lit = generate(&s, 1).unwrap();
        let dark = generate(&SkateSettings { lamps: false, ..s.clone() }, 1).unwrap();
        // The start between the slab's open front and the car park, on
        // level ground; asphalt and its lines laid over the grass.
        let start = lit.nav.nodes[lit.start as usize];
        assert!(start.y == 0.0 && start.z > s.size * 0.3 && start.z < s.size * 0.3 + 12.0 && lit.park, "the start's at {start}");
        assert!(lit.decals.len() > 40 && lit.decals.iter().flatten().all(|p| p.y > 0.0 && p.y < 0.1));
        // Lamps: real lights for the game to put on those nearest the eye,
        // their heads lit; none without.
        assert!(lit.lamps.len() == 7 && lit.lamps.iter().all(|l| l.at.y > 4.0 && l.power > 0.0) && lit.lightmap.is_none());
        assert!(dark.lamps.is_empty() && dark.meshes[Mat::Lamp as usize].indices.is_empty() && !lit.meshes[Mat::Lamp as usize].indices.is_empty());
    }

    #[test]
    fn the_biggest_park_stays_inside_the_budget() {
        let s = SkateSettings { size: 160.0, height: 3.6, bowls: 3, obstacles: 1.0, rails: 1.0, lamps: true };
        let w = generate(&s, 2).unwrap();
        let tris: usize = w.meshes.iter().map(|m| m.indices.len() / 3).sum();
        assert!(tris < 450_000 && w.nav.nodes.len() < 12_000, "{tris} triangles, {} places", w.nav.nodes.len());
    }
}
