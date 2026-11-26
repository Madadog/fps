//! A skate park: a slab of concrete with ramps round it, bowls sunk into it
//! and things to ride over and along standing on its floor, in a field of
//! grass with a car park beside it (the start). For the surfboard, a
//! motorcycle, or feet.
//!
//! The slab is a rectangle with its corners rounded. Across each end stands
//! a quarter pipe (a transition curving up from the floor to a deck), along
//! the back another or a bank, each as high as its side has it and running
//! into the next round the corners; the front is open, level with the
//! grass. Behind the decks the ground falls away as a grassy bank, the way
//! up onto them on foot.
//!
//! On the floor, each clear of the rest: a mini ramp (two transitions
//! facing each other across a flat, a deck behind each and a bank down its
//! back), a funbox (a flat top with banks down three sides and steps down
//! the fourth, a handrail down the steps and a ledge beside them), then
//! pyramids, spines (two transitions back to back), rollers and volcanoes
//! (round mounds with flat tops), as many as there's room for at the
//! density asked; and flat rails, ledges and pads to grind and to jump
//! onto. The bowls are one round pool or a few run together, as deep as the
//! ramps are high, with a channel sloping down into each from the floor:
//! the way in and out on foot.
//!
//! All of the ground is one height field ([`Park::height`]), fine over the
//! slab and its banks and coarse over the grass round about; only what
//! needs a sharp edge is built of boxes and bars on it (the steps drawn
//! over their slope, the rails and ledges, the coping along the lips of
//! the transitions, the lamps). The transitions stop a little short of
//! upright: a height field has no overhangs.
//!
//! The nav graph is a grid of places to stand where it's near enough
//! level, joined where the straight way is walked, and by one-way drops
//! from the decks and the lips (no higher than is safe) to the floor. The
//! goal's in the bottom of the first bowl, or as far off as can be walked.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy_color::{ColorToComponents, LinearRgba};
use bevy_math::{Vec2, Vec3};

use super::city::{Y_MARK, Y_PAVE, Y_ROAD, strip_decal};
use super::lighting::Lamp;
use super::mesh::{Builder, Mat, TEX, TreeKind, Uv, at, mix, rand, scale, srgb, tree, tube};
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
/// down a funbox, the back of a mini ramp, the channel into a bowl.
const BERM: f32 = 0.5;
const BANK: f32 = 0.55;
const STEPS: f32 = 0.5;
const BACK: f32 = 0.7;
const CHANNEL: (f32, f32) = (0.35, 1.7);
/// The sides of a mini ramp and the ends of a spine, all but upright (a
/// height field has no walls).
const SHEER: f32 = 3.0;
/// The fine grid's squares and the coarse one's (m): the coarse a whole
/// number of the fine.
const FINE: f32 = 0.4;
const COARSE: f32 = 4.0;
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
/// `high` (no higher than it can: a little short of its radius).
fn run(r: f32, high: f32) -> f32 {
    (r * r - (r - high.min(r * 0.97)).powi(2)).sqrt()
}

/// How high a transition is `u` m along from where it leaves the floor: a
/// circle's arc of radius `r`, up to `high`.
fn curve(u: f32, r: f32, high: f32) -> f32 {
    let u = u.clamp(0.0, run(r, high));
    (r - (r * r - u * u).sqrt()).min(high)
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
                let (u, run) = (q.x.abs() - flat, run(r, high));
                let profile = if u <= run { curve(u, r, high) } else { high - (u - run - DECK).max(0.0) * BACK };
                profile.min(SHEER * (wide - q.y.abs())).max(0.0)
            }
            Form::Funbox { top } => {
                let out = (q.abs() - top).max(Vec2::ZERO);
                (high - (out.x * if q.x > 0.0 { STEPS } else { BANK }).max(out.y * BANK * 1.2)).max(0.0)
            }
            Form::Pyramid { top } => (high - BANK * (q.abs() - top).max(Vec2::ZERO).max_element()).max(0.0),
            Form::Spine { long, r } => curve(run(r, high) - q.y.abs(), r, high).min(SHEER * (long - q.x.abs())).max(0.0),
            Form::Rollers { count, pitch, wide } => {
                let half = count as f32 * pitch * 0.5;
                if q.x.abs() > half { 0.0 } else { high * 0.5 * (1.0 - (TAU * (q.x + half) / pitch).cos()) * smoothstep(wide + 0.8, wide, q.y.abs()) }
            }
            Form::Volcano { top, r } => curve(run(r, high) + top - q.length(), r, high),
        }
    }
}

/// A bowl: one round pool or a few run together (each its middle and how
/// far out its lip is), so deep, its walls a transition of radius `r`; and
/// which way from the first's middle the channel into it goes.
#[derive(Clone, Debug)]
struct Bowl {
    rounds: Vec<(Vec2, f32)>,
    deep: f32,
    r: f32,
    way: Vec2,
}

impl Bowl {
    /// How far inside its lip `p` is (outside: below zero).
    fn inside(&self, p: Vec2) -> f32 {
        self.rounds.iter().map(|(c, r)| r - p.distance(*c)).fold(f32::MIN, f32::max)
    }

    /// The channel into it: from where along [`Bowl::way`] it leaves the
    /// bowl's flat bottom to where it comes up to the floor.
    fn channel(&self) -> (f32, f32) {
        let from = self.rounds[0].1 - run(self.r, self.deep);
        (from, from + self.deep / CHANNEL.0)
    }

    /// The ground at `p`, where it's the bowl's or its channel's: `floor`
    /// is what it would be otherwise.
    fn height(&self, p: Vec2, floor: f32) -> f32 {
        let inside = self.inside(p);
        let mut h = if inside > 0.0 { -self.deep + curve(run(self.r, self.deep) - inside, self.r, self.deep) } else { floor };
        // The channel: a slope from the bottom up to the floor, cut
        // through the wall and on into the floor beyond.
        let q = p - self.rounds[0].0;
        let (far, off) = (q.dot(self.way), q.dot(self.way.perp()).abs());
        let (from, to) = self.channel();
        if off < CHANNEL.1 && far > from && far < to + 0.5 {
            let slope = -self.deep * ((to - far) / (to - from)).clamp(0.0, 1.0);
            h += (slope.min(h) - h) * smoothstep(CHANNEL.1, CHANNEL.1 - 0.5, off);
        }
        h
    }

    /// How far from the first pool's middle any of it reaches.
    fn reach(&self) -> f32 {
        let c = self.rounds[0].0;
        self.rounds.iter().map(|(o, r)| o.distance(c) + r).fold(self.channel().1 + 1.5, f32::max)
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
/// -z, the front towards +z) with the transitions' radius, and what's on
/// the floor and sunk into it.
#[derive(Clone, Debug)]
struct Park {
    half: Vec2,
    corner: f32,
    sides: [Side; 4],
    r: f32,
    pieces: Vec<Piece>,
    bowls: Vec<Bowl>,
    bars: Vec<Bar>,
}

impl Park {
    /// How far inside the slab's edge `p` is (outside: below zero).
    fn inside(&self, p: Vec2) -> f32 {
        let q = p.abs() - (self.half - Vec2::splat(self.corner));
        self.corner - q.max(Vec2::ZERO).length() - q.max_element().min(0.0)
    }

    /// The sides `p` is by (an end and the back or the front), and how
    /// much it's by the second rather than the first: round a corner, the
    /// one runs into the other.
    fn by(&self, p: Vec2) -> (Side, Side, f32) {
        let q = p.abs() - (self.half - Vec2::splat(self.corner));
        (self.sides[(p.x > 0.0) as usize], self.sides[2 + (p.y > 0.0) as usize], smoothstep(-self.corner, self.corner, q.y - q.x))
    }

    /// How high a side's ramp stands `inside` the slab's edge: its deck,
    /// then down to the floor; outside the edge, the grass falling away.
    fn ramp(&self, side: Side, inside: f32) -> f32 {
        let Side { edge, high } = side;
        if edge == Edge::Open {
            return 0.0;
        }
        if inside < DECK {
            return (high + inside.min(0.0) * BERM).max(0.0);
        }
        match edge {
            Edge::Quarter => curve(DECK + run(self.r, high) - inside, self.r, high),
            _ => (high - (inside - DECK) * BANK).max(0.0),
        }
    }

    /// How far in from the slab's edge the ramps reach at the most.
    fn margin(&self, side: Side) -> f32 {
        match side.edge {
            Edge::Quarter => DECK + run(self.r, side.high),
            Edge::Bank => DECK + side.high / BANK,
            Edge::Open => 0.0,
        }
    }

    /// How high the ramps round the slab stand at `p` (and the grass
    /// behind them): none, on the floor.
    fn rim(&self, p: Vec2) -> f32 {
        let inside = self.inside(p);
        let (end, side, share) = self.by(p);
        self.ramp(end, inside) * (1.0 - share) + self.ramp(side, inside) * share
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
            if bowl.rounds[0].0.distance_squared(p) < bowl.reach().powi(2) {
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

    /// The height of a transition's lip at `p` on the line where the decks
    /// begin, if there's one there (not a bank, nor nothing).
    fn lip(&self, p: Vec2) -> Option<f32> {
        let (end, side, share) = self.by(p);
        let quarter = |s: Side| if s.edge == Edge::Quarter { 1.0 } else { 0.0 };
        let high = self.ramp(end, DECK) * (1.0 - share) + self.ramp(side, DECK) * share;
        (quarter(end) * (1.0 - share) + quarter(side) * share > 0.6 && high > 0.5).then_some(high)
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
    let mut park = Park { half, corner: (half.y * 0.4).clamp(3.0, 8.0), sides, r: (high * 1.12).max(2.0), pieces: Vec::new(), bowls: Vec::new(), bars: Vec::new() };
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
    let r = (deep * 1.12).max(2.2);
    for _ in 0..s.bowls.min(3) {
        let first = run(r, deep) + rand(rng, 2.0, 3.6);
        let mut rounds = vec![(Vec2::ZERO, first)];
        let turn = rand(rng, 0.0, TAU);
        for k in 0..rng.below(3) {
            let more = first * rand(rng, 0.75, 1.0);
            rounds.push((Vec2::from_angle(turn + k as f32 * rand(rng, 1.6, 2.4)) * (first * 0.85), more));
        }
        let mut bowl = Bowl { rounds, deep, r, way: Vec2::X };
        let Some(c) = spot(rng, bowl.reach(), 2.0, &taken) else { continue };
        // (The channel comes in from the side the middle's on, clear of
        // the other pools.)
        let towards = (middle - c).normalize_or(Vec2::X);
        let clear = |way: Vec2| bowl.rounds[1..].iter().all(|(o, r)| o.dot(way) < r * 0.3 || o.dot(way.perp()).abs() > r + CHANNEL.1 + 0.5);
        let Some(way) = (0..8).map(|k| Vec2::from_angle(k as f32 * 0.4 * if k % 2 == 0 { 1.0 } else { -1.0 }).rotate(towards)).find(|w| clear(*w)) else { continue };
        bowl.way = way;
        for round in &mut bowl.rounds {
            round.0 += c;
        }
        taken.push((c, bowl.reach()));
        park.bowls.push(bowl);
    }

    // What stands on the floor: the mini ramp first, then a funbox, then
    // whatever comes; as many as the floor has room for, at the density
    // asked.
    let room = (hi - lo).max(Vec2::ZERO).element_product();
    let want = (s.obstacles.clamp(0.0, 1.0) * room / 190.0).round() as usize;
    for k in 0..want.min(16) {
        let form = match if k < 2 { k } else { 2 + rng.below(5) } {
            0 => Form::Ramp { wide: rand(rng, 3.0, 4.0), flat: rand(rng, 1.6, 2.4), r: (high * 1.15).max(2.2) },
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

/// A grid of ground, `nx` by `nz` corners (row by row along x), smooth
/// shaded, each square split along its flatter diagonal: of its squares,
/// those `of` picks, drawn with `mat`, and solid.
fn sheet(b: &mut Builder, mat: Mat, (nx, nz): (usize, usize), pos: &[Vec3], normals: &[Vec3], colors: &[LinearRgba], of: impl Fn(usize, usize) -> bool) {
    let buf = &mut b.bufs[mat as usize];
    let mut index = vec![u32::MAX; pos.len()];
    for j in 0..nz - 1 {
        for i in 0..nx - 1 {
            if !of(i, j) {
                continue;
            }
            let v = |di: usize, dj: usize| (j + dj) * nx + i + di;
            let (a, e, c, d) = (v(0, 0), v(1, 0), v(0, 1), v(1, 1));
            let tris = if (pos[a].y - pos[d].y).abs() <= (pos[e].y - pos[c].y).abs() { [[a, c, d], [a, d, e]] } else { [[a, c, e], [e, c, d]] };
            for t in tris {
                for k in t {
                    if index[k] == u32::MAX {
                        index[k] = buf.positions.len() as u32;
                        buf.positions.push(pos[k].to_array());
                        buf.normals.push(normals[k].to_array());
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

pub fn generate(s: &SkateSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x005C_A7E0);
    let nseed = rng.next_u64() as u32;
    let park = plan(s, &mut rng);
    let half = park.half;
    let tallest = park.sides.iter().map(|side| side.high).fold(0.0, f32::max);
    let deepest = park.bowls.iter().map(|bowl| bowl.deep).fold(0.0, f32::max);
    let paint = [srgb(0.78, 0.2, 0.16), srgb(0.16, 0.36, 0.72), srgb(0.86, 0.66, 0.14), srgb(0.2, 0.55, 0.3)][rng.below(4)];
    let steel = srgb(0.72, 0.74, 0.77);

    // The ground: fine over the slab and the banks behind its decks (a
    // whole number of the coarse grid's squares), concrete where it's the
    // slab's and grass beyond its edge.
    let mut b = Builder::default();
    let fine = ((half + Vec2::splat(tallest / BERM + 2.0)) / COARSE).ceil() * COARSE;
    let (nx, nz) = ((2.0 * fine.x / FINE).round() as usize + 1, (2.0 * fine.y / FINE).round() as usize + 1);
    let concrete = srgb(0.66, 0.66, 0.64);
    let grass = |p: Vec2| mix(srgb(0.36, 0.56, 0.26), srgb(0.5, 0.62, 0.3), 0.5 + perlin(p / 34.0, nseed) + 0.4 * perlin(p / 8.0, nseed ^ 7));
    // (Each thing on the floor poured of its own concrete, a little warmer
    // or cooler; the bowls paler.)
    let tones: Vec<LinearRgba> = park.pieces.iter().map(|_| [srgb(0.72, 0.68, 0.61), srgb(0.6, 0.64, 0.69), srgb(0.7, 0.7, 0.68), mix(concrete, paint, 0.25)][rng.below(4)]).collect();
    // A corner near an edge that's to be drawn sharp (the slab's, where
    // concrete meets grass; a bowl's lip) is moved onto it, so the edge
    // runs along the grid's lines rather than across its squares.
    let onto = |p: Vec2, inside: &dyn Fn(Vec2) -> f32| {
        let d = inside(p);
        let e = 0.05;
        let up = Vec2::new(inside(p + Vec2::X * e) - inside(p - Vec2::X * e), inside(p + Vec2::Y * e) - inside(p - Vec2::Y * e)).normalize_or_zero();
        if d.abs() < FINE * 0.45 { p - up * d } else { p }
    };
    let (mut pos, mut normals, mut colors, mut slab) = (Vec::with_capacity(nx * nz), Vec::with_capacity(nx * nz), Vec::with_capacity(nx * nz), Vec::with_capacity(nx * nz));
    for j in 0..nz {
        for i in 0..nx {
            let mut p = onto(Vec2::new(i as f32, j as f32) * FINE - fine, &|p| park.inside(p));
            for bowl in &park.bowls {
                // (Not where the channel comes through the lip.)
                let q = p - bowl.rounds[0].0;
                if q.dot(bowl.way) < 0.0 || q.dot(bowl.way.perp()).abs() > CHANNEL.1 + FINE {
                    p = onto(p, &|p| bowl.inside(p));
                }
            }
            let y = park.height(p);
            let on_slab = park.inside(p) >= -1e-3;
            // (Concrete: mottled, as it was poured.)
            let mut poured = concrete;
            for (piece, tone) in park.pieces.iter().zip(&tones) {
                poured = mix(poured, *tone, smoothstep(0.0, 0.08, piece.height(p)));
            }
            poured = mix(poured, srgb(0.66, 0.78, 0.84), smoothstep(-0.05, -0.6, y) * 0.75);
            poured = scale(poured, 0.94 + 0.1 * perlin(p / 6.0, nseed ^ 0x31) + 0.04 * perlin(p / 1.3, nseed ^ 0x32));
            pos.push(at(p, y));
            normals.push(park.normal(p));
            colors.push(if on_slab { poured } else { grass(p) });
            slab.push(on_slab);
        }
    }
    // (A square's concrete if it's all on the slab: its edge runs along the
    // corners moved onto it.)
    let on_slab = |i: usize, j: usize| [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].into_iter().all(|(i, j)| slab[j * nx + i]);
    sheet(&mut b, Mat::Concrete, (nx, nz), &pos, &normals, &colors, on_slab);
    sheet(&mut b, Mat::Plain, (nx, nz), &pos, &normals, &colors, |i, j| !on_slab(i, j));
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
    let round = [Vec2::new(-far, -far), Vec2::new(far, -far), Vec2::new(far, far), Vec2::new(-far, far)];
    for k in 0..4 {
        let (p, q) = (round[k], round[(k + 1) % 4]);
        b.poly_colors(Mat::Stone, &[at(p, 0.0), at(q, 0.0), at(q, base), at(p, base)], at(p + q, 0.0), &[soil, soil, scale(soil, 0.6), scale(soil, 0.6)], Uv::World, true);
    }
    b.poly(Mat::Stone, &round.map(|p| at(p, base)), Vec3::NEG_Y, scale(soil, 0.5), Uv::World, true);

    // The coping: a steel bar along the lip of every transition (the
    // ramps round the slab, the mini ramps, the spines, the bowls).
    let coping = |b: &mut Builder, line: &[Option<Vec3>]| {
        for w in line.windows(2) {
            if let (Some(p), Some(q)) = (w[0], w[1]) {
                tube(b, Mat::Plain, p + Vec3::Y * 0.02, q + Vec3::Y * 0.02, (0.045, 0.045), 6, steel, false);
            }
        }
    };
    // (Round the slab, on the line where the decks begin: a quarter turn
    // at each corner, straight between them.)
    let bend = (park.corner - DECK).max(0.05);
    let ring: Vec<Vec2> = (0..4)
        .flat_map(|quarter| {
            let sign = [Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0), Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0)][quarter];
            let centre = (half - Vec2::splat(DECK + bend)) * sign;
            (0..=8).map(move |k| centre + Vec2::from_angle(FRAC_PI_2 * (quarter as f32 + k as f32 / 8.0)) * bend)
        })
        .collect();
    let mut lips: Vec<Option<Vec3>> = Vec::new();
    for k in 0..ring.len() {
        let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
        let steps = (p.distance(q) / 0.6).ceil().max(1.0) as usize;
        lips.extend((0..steps).map(|j| p.lerp(q, j as f32 / steps as f32)).map(|m| park.lip(m).map(|y| at(m, y))));
    }
    lips.push(lips[0]);
    coping(&mut b, &lips);
    for piece in &park.pieces {
        let lines: Vec<[Vec2; 2]> = match piece.form {
            Form::Ramp { wide, flat, r } => [-1.0, 1.0].map(|end| [Vec2::new(end * (flat + run(r, piece.high)), -wide), Vec2::new(end * (flat + run(r, piece.high)), wide)]).to_vec(),
            Form::Spine { long, .. } => vec![[Vec2::new(-long, 0.0), Vec2::new(long, 0.0)]],
            _ => Vec::new(),
        };
        for [p, q] in lines {
            coping(&mut b, &[Some(at(piece.place(p), piece.high)), Some(at(piece.place(q), piece.high))]);
        }
    }
    for bowl in &park.bowls {
        for (k, (c, r)) in bowl.rounds.iter().enumerate() {
            let steps = (TAU * r / 0.6).ceil() as usize;
            let line: Vec<Option<Vec3>> = (0..=steps)
                .map(|j| *c + Vec2::from_angle(TAU * j as f32 / steps as f32) * *r)
                .map(|p| {
                    // (Not inside another pool, nor across the channel.)
                    let others = bowl.rounds.iter().enumerate().any(|(o, (oc, or))| o != k && p.distance(*oc) < *or);
                    let q = p - bowl.rounds[0].0;
                    let channel = q.dot(bowl.way) > 0.0 && q.dot(bowl.way.perp()).abs() < CHANNEL.1;
                    (!others && !channel).then_some(at(p, 0.0))
                })
                .collect();
            coping(&mut b, &line);
        }
    }

    // A funbox's steps, drawn over their slope (which is what's solid),
    // with a handrail down the middle of them and a ledge down one side
    // (both in the way of whoever walks there, as the rails and ledges
    // about the floor are).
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

    // Lamps on posts: at the corners of the slab, the middle of its back
    // and on the deck at each end; lit at any hour. (Real lights, for the
    // game to put on those nearest the eye: strong enough to show under
    // the moon, each over a few metres about its post.)
    let mut posts: Vec<Vec2> = Vec::new();
    let mut lamps: Vec<Lamp> = Vec::new();
    if s.lamps {
        for (x, z) in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (-1.0, 0.0), (1.0, 0.0)] {
            let p = if z == 0.0 { Vec2::new(x * (half.x - 1.0), 0.0) } else { Vec2::new(x * (half.x - park.corner * 0.3), z * (half.y - park.corner * 0.3 + 0.8)) };
            let foot = at(p, park.height(p));
            let head = foot + Vec3::Y * POST - at(p.normalize_or_zero(), 0.0) * 1.2;
            tube(&mut b, Mat::Plain, foot - Vec3::Y * 0.3, foot + Vec3::Y * POST, (0.09, 0.06), 6, scale(steel, 0.6), true);
            tube(&mut b, Mat::Plain, foot + Vec3::Y * POST, head, (0.05, 0.05), 6, scale(steel, 0.6), false);
            b.obox(Mat::Lamp, head - Vec3::Y * 0.08, Vec3::X * 0.3, Vec3::Y * 0.06, Vec3::Z * 0.3, LinearRgba::rgb(1.0, 0.96, 0.88), false);
            lamps.push(Lamp { at: head - Vec3::Y * 0.3, color: [1.0, 0.93, 0.8], power: LIT, space: 0 });
            posts.push(p);
        }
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
    let Some(start) = nav.nearest(at(start_at, 0.0)) else { return Err("Nowhere to stand".into()) };
    // The goal: the bottom of the first bowl (if it's walked to), or as
    // far off as there is to walk.
    let (dist, _) = nav.dijkstra(start);
    let goal = park.bowls.first().and_then(|bowl| nav.nearest(at(bowl.rounds[0].0, -bowl.deep))).filter(|k| dist[*k as usize].is_finite() && nav.nodes[*k as usize].y < -0.5);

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
    fn a_transition_is_an_arc_from_the_floor_up_to_its_lip() {
        let (r, high) = (2.4, 2.0);
        let far = run(r, high);
        assert!(curve(0.0, r, high) == 0.0 && (curve(far, r, high) - high).abs() < 1e-4 && curve(far + 5.0, r, high) == curve(far, r, high));
        // Level where it leaves the floor, steep at the lip, never down.
        let heights: Vec<f32> = (0..=200).map(|k| curve(far * k as f32 / 200.0, r, high)).collect();
        assert!(heights.windows(2).all(|w| w[1] >= w[0]));
        assert!(curve(0.3, r, high) < 0.03 && high - curve(far - 0.1, r, high) > 0.2, "{} {}", curve(0.3, r, high), curve(far - 0.1, r, high));
        // (Every point of it is its radius from the arc's middle.)
        for u in [0.5, 1.2, 2.0] {
            assert!((Vec2::new(u, r - curve(u, r, high)).length() - r).abs() < 1e-4);
        }
        // Asked higher than its radius, it stops a little short of upright.
        assert!(run(r, 9.0) < r && run(r, 9.0) > r * 0.99);
    }

    #[test]
    fn what_stands_on_the_floor_is_clear_of_the_rest_and_of_the_ramps() {
        for seed in 0..6 {
            let s = SkateSettings { size: 110.0, bowls: 3, obstacles: 1.0, rails: 1.0, ..SkateSettings::default() };
            let park = planned(&s, seed);
            // (Each as a round: where, and how far it reaches.)
            let mut rounds: Vec<(Vec2, f32)> = park.bowls.iter().map(|b| (b.rounds[0].0, b.reach())).collect();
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
            let bowl = &park.bowls[0];
            let deep = height.clamp(1.2, 3.0);
            assert!((ground(bowl.rounds[0].0) + deep).abs() < 0.02 && bowl.deep == deep, "{height}: the bowl's bottom is at {}", ground(bowl.rounds[0].0));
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
        assert!(tall.nav.edges.iter().all(|e| (tall.nav.nodes[e.a as usize].y - tall.nav.nodes[e.b as usize].y).abs() <= SAFE_DROP));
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
