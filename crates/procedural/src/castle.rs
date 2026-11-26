//! A castle: a ward within curtain walls, a tower at each corner, a
//! gatehouse in the side towards the start and a keep at the back, with a
//! moat round it all. The start's out in the meadow, down the road from
//! the gate; the goal's on the keep's roof.
//!
//! The walls stand on a polygon of as many sides as asked for (as many as
//! fit: each has to be long enough for what's on it). Along the top of
//! each runs a walk, a parapet with merlons on its outer edge and a kerb on
//! its inner; at each end a ramp of steps goes up onto the tower there,
//! whose top is higher than the walk, battlements round it. The walk goes
//! on over the gatehouse, which stands out from the wall either side, a
//! passage through it (its portcullis up), a turret each side of the gate
//! and a bridge of planks over the moat before it. Flights of steps go up
//! from the ward to the walk on the two sides next to the gate's.
//!
//! In the ward: the keep, of so many storeys, to go into and up through to
//! its roof (as the city's buildings are: [`super::interior`]); a hall and
//! a store under pitched roofs, to go into too, where there's room for
//! them; a well, and crates stacked about (props, to knock over).
//!
//! The ground is flat, at height 0, but for the moat (a grid, its heights
//! all 0 elsewhere: the buildings stand on it as they do on a city's). The
//! nav graph is a grid of places over the meadow, another about the ward
//! (round what stands in it), the way in over the bridge and through the
//! gate, the walks, ramps and flights, and the ways about the buildings.

use std::f32::consts::{FRAC_PI_4, PI, SQRT_2, TAU};

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::city::{Lot, gable, put, raise};
use super::interior::{self, Finish, Shell};
use super::mesh::{Builder, Mat, TreeKind, Uv, Walls, at, cone, flat, mix, ngon, rand, scale, srgb, tree, vary};
use super::noise::perlin;
use super::structures::{self, Build, Stuff};
use super::terrain::{skirts, smoothstep};
use super::{NavGraph, World, finish, plural};
use crate::maze::Rng;

#[derive(Clone, Debug, PartialEq)]
pub struct CastleSettings {
    /// How far across the ward is, corner to corner (m).
    pub size: f32,
    /// How many sides its walls have, a tower at each corner (as many as
    /// are long enough, at that size).
    pub sides: u32,
    /// How high the walls are (m): the towers that much and a little more.
    pub walls: f32,
    /// Round towers (or square ones).
    pub round: bool,
    /// How many storeys the keep has.
    pub keep: u32,
    /// A moat round the walls, a bridge over it at the gate.
    pub moat: bool,
    /// How much stands in the ward besides the keep (a hall, a store, a
    /// well, crates): 0 to 1.
    pub ward: f32,
    /// Trees in the meadow round about: 0 to 1.
    pub trees: f32,
}

impl Default for CastleSettings {
    fn default() -> Self {
        Self { size: 90.0, sides: 6, walls: 9.0, round: true, keep: 4, moat: true, ward: 0.6, trees: 0.4 }
    }
}

/// How thick the curtain walls are, and how far out a tower's corners are
/// from its middle (m).
const THICK: f32 = 3.0;
const TOWER: f32 = 4.5;
/// How much higher than the walk the towers' tops are, and how long the
/// ramps up onto them (m).
const RISE: f32 = 4.0;
const RAMP: f32 = 5.5;
/// Parapets: how thick, how high, and how much higher their merlons; a
/// merlon's length and the gap to the next (m). The kerb on the walk's
/// inner edge: how thick, how high.
const PARAPET: (f32, f32, f32) = (0.5, 1.0, 0.8);
const MERLON: (f32, f32) = (1.3, 0.9);
const KERB: (f32, f32) = (0.3, 0.6);
/// The gate's passage: how wide, how high. The gatehouse: half its width
/// along the wall, and how far it stands out from each face of the wall.
const GATE: (f32, f32) = (4.4, 4.6);
const GATEHOUSE: (f32, f32) = (6.0, 2.0);
/// The moat: how far out from the wall its near bank is, how wide, how
/// deep, and how far down the water lies (m).
const MOAT: (f32, f32, f32, f32) = (4.0, 9.0, 2.6, 0.7);
/// Flights from the ward to the walk: how wide, how steep at the least
/// (rise over run) and at the most; their landings' length.
const FLIGHT: (f32, f32, f32) = (1.8, 0.65, 0.9);
const LANDING: f32 = 1.8;
/// A storey of the keep (m).
const STOREY: f32 = 4.2;
/// How far down the road from the gate the start is, and how far the
/// meadow goes on beyond the walls (m).
const APPROACH: f32 = 70.0;
const MEADOW: f32 = 95.0;
/// The ground's grid, the ward's places to stand and the meadow's (m
/// apart).
const CELL: f32 = 2.5;
const WARD: f32 = 4.5;
const FIELD: f32 = 10.0;

/// One side of something: from `a`, `long` along it, and which way is out.
#[derive(Clone, Copy)]
struct Side {
    a: Vec2,
    along: Vec2,
    out: Vec2,
    long: f32,
}

impl Side {
    /// From `a` to `b`, facing away from `inside`.
    fn new(a: Vec2, b: Vec2, inside: Vec2) -> Side {
        let along = (b - a).normalize_or(Vec2::X);
        let out = along.perp();
        Side { a, along, out: if out.dot((a + b) * 0.5 - inside) < 0.0 { -out } else { out }, long: a.distance(b) }
    }

    /// The point `t` along it, `c` out from its line.
    fn p(&self, t: f32, c: f32) -> Vec2 {
        self.a + self.along * t + self.out * c
    }
}

/// A block on a side: from `t.0` to `t.1` along it, `c.0` to `c.1` out
/// from its line, `y.0` to `y.1` up.
#[allow(clippy::too_many_arguments)]
fn block(b: &mut Builder, s: &Side, t: (f32, f32), c: (f32, f32), y: (f32, f32), mat: Mat, color: LinearRgba, solid: bool) {
    let (t, c) = ((t.0.min(t.1), t.0.max(t.1)), (c.0.min(c.1), c.0.max(c.1)));
    if t.1 - t.0 > 1e-3 && c.1 - c.0 > 1e-3 && y.1 - y.0 > 1e-3 {
        b.post(mat, s.p((t.0 + t.1) * 0.5, (c.0 + c.1) * 0.5), s.along, Vec2::new((t.1 - t.0) * 0.5, (c.1 - c.0) * 0.5), y.0, y.1, color, solid);
    }
}

/// A low wall along a side, standing on `y`: from `t.0` to `t.1` but for
/// the `gaps`, `c.0` to `c.1` out from the side's line, `high`; with
/// merlons on it, if `merlons` says.
#[allow(clippy::too_many_arguments)]
fn parapet(b: &mut Builder, s: &Side, t: (f32, f32), c: (f32, f32), y: f32, high: f32, merlons: bool, gaps: &[(f32, f32)], stone: LinearRgba) {
    let mut gaps: Vec<(f32, f32)> = gaps.iter().map(|g| (g.0.min(g.1).max(t.0), g.0.max(g.1).min(t.1))).filter(|g| g.1 > g.0).collect();
    gaps.sort_by(|a, c| a.0.total_cmp(&c.0));
    let mut runs = Vec::new();
    let mut from = t.0;
    for (g0, g1) in gaps {
        if g0 > from {
            runs.push((from, g0));
        }
        from = from.max(g1);
    }
    runs.push((from, t.1));
    for (r0, r1) in runs.into_iter().filter(|r| r.1 - r.0 > 0.2) {
        block(b, s, (r0, r1), c, (y, y + high), Mat::Brick, stone, true);
        if merlons {
            // (As many as fit, evenly, each with its gap.)
            let count = ((r1 - r0) / (MERLON.0 + MERLON.1)).round().max(1.0);
            let pitch = (r1 - r0) / count;
            let half = pitch * 0.5 * MERLON.0 / (MERLON.0 + MERLON.1);
            for k in 0..count as usize {
                let mid = r0 + (k as f32 + 0.5) * pitch;
                block(b, s, (mid - half, mid + half), c, (y + high, y + high + PARAPET.2), Mat::Brick, stone, true);
            }
        }
    }
}

/// Steps on a side, from `t.0` along it at height `y.0` up to `t.1` at
/// `y.1`, `c.0` to `c.1` out from its line: drawn as steps, solid as a
/// slope (as every staircase is), and solid under them down to `y.0`; a
/// rail up each edge that `rails` says (the nearer the line first).
fn steps(b: &mut Builder, s: &Side, t: (f32, f32), c: (f32, f32), y: (f32, f32), rails: (bool, bool), stone: LinearRgba) {
    let (lo, hi) = (c.0.min(c.1), c.0.max(c.1));
    let p = |t: f32, c: f32, y: f32| at(s.p(t, c), y);
    let rise = y.1 - y.0;
    let onward = at(s.along, 0.0) * (t.1 - t.0).signum();
    b.collide(&[p(t.0, lo, y.0), p(t.0, hi, y.0), p(t.1, hi, y.1), p(t.1, lo, y.1)], Vec3::Y);
    let count = ((rise / 0.22).ceil() as usize).max(1);
    for k in 0..count {
        let f = |k: usize| k as f32 / count as f32;
        let (ta, tb) = (t.0 + (t.1 - t.0) * f(k), t.0 + (t.1 - t.0) * f(k + 1));
        let (ya, yb) = (y.0 + rise * f(k), y.0 + rise * f(k + 1));
        b.poly(Mat::Stone, &[p(ta, lo, ya), p(ta, hi, ya), p(ta, hi, yb), p(ta, lo, yb)], -onward, scale(stone, 0.78), Uv::World, false);
        b.poly(Mat::Stone, &[p(ta, lo, yb), p(ta, hi, yb), p(tb, hi, yb), p(tb, lo, yb)], Vec3::Y, scale(stone, 0.95), Uv::World, false);
    }
    // Its sides, and the end under its head.
    for (c, out) in [(lo, -at(s.out, 0.0)), (hi, at(s.out, 0.0))] {
        b.poly(Mat::Brick, &[p(t.0, c, y.0), p(t.1, c, y.0), p(t.1, c, y.1)], out, scale(stone, 0.9), Uv::World, true);
    }
    b.poly(Mat::Brick, &[p(t.1, lo, y.0), p(t.1, hi, y.0), p(t.1, hi, y.1), p(t.1, lo, y.1)], onward, scale(stone, 0.9), Uv::World, true);
    // The rails: slabs lying along the slope.
    let slope = p(t.1, 0.0, y.1) - p(t.0, 0.0, y.0);
    let up = at(s.out, 0.0).cross(slope).normalize_or(Vec3::Y);
    let up = if up.y < 0.0 { -up } else { up };
    for (on, c) in [(rails.0, lo + 0.12), (rails.1, hi - 0.12)] {
        if on {
            let mid = (p(t.0, c, y.0) + p(t.1, c, y.1)) * 0.5 + up * 0.5;
            b.obox(Mat::Brick, mid, slope * 0.5, up * 0.5, at(s.out, 0.0) * 0.12, stone, true);
        }
    }
}

/// A tower about `c`, from under the ground up to `top`: round (twelve
/// sided) or square, turned `turn`; battlements round its top, but for
/// where the ways onto it come, from `doors` (which way each is from its
/// middle).
fn tower(b: &mut Builder, c: Vec2, round: bool, turn: f32, top: f32, doors: &[Vec2], stone: LinearRgba) {
    let foot = if round { ngon(c, TOWER, 12, turn) } else { ngon(c, TOWER * SQRT_2, 4, turn + FRAC_PI_4) };
    b.prism(&foot, -1.5, top, Walls { mat: Mat::Brick, color: stone, foot: 0.75, facade: None }, Some((Mat::Stone, scale(stone, 0.9))), None, true);
    for k in 0..foot.len() {
        let side = Side::new(foot[k], foot[(k + 1) % foot.len()], c);
        // (Open where it's within a ramp's half width of the way to a door.)
        let gaps: Vec<(f32, f32)> = doors
            .iter()
            .filter(|d| (side.p(side.long * 0.5, 0.0) - c).dot(**d) > 0.0)
            .filter_map(|d| {
                let (off, turn) = ((side.a - c).perp_dot(*d), side.along.perp_dot(*d));
                let half = THICK * 0.5 + 0.1;
                if turn.abs() < 1e-4 {
                    return (off.abs() < half).then_some((0.0, side.long));
                }
                Some(((-half - off) / turn, (half - off) / turn))
            })
            .collect();
        parapet(b, &side, (0.0, side.long), (-PARAPET.0, 0.0), top, PARAPET.1, true, &gaps, stone);
    }
}

/// Whether `p` is in the convex outline `poly`, or within `by` of it.
fn within(poly: &[Vec2], p: Vec2, by: f32) -> bool {
    let n = poly.len();
    let middle = poly.iter().sum::<Vec2>() / n as f32;
    (0..n).all(|k| {
        let side = Side::new(poly[k], poly[(k + 1) % n], middle);
        (p - side.a).dot(side.out) <= by
    })
}

/// A building to go into, in the ward: `w` along its front by `dep`, its
/// front's middle at `front`, facing `facing`; of so many storeys of
/// `storey`. Its shell, and the outline it stands on.
fn shell(front: Vec2, facing: Vec2, (w, dep): (f32, f32), storeys: usize, storey: f32, stone: LinearRgba) -> (Shell, Vec<Vec2>) {
    let side = facing.perp();
    let o = front + side * (w * 0.5);
    let shell = Shell {
        o,
        d: -side,
        n: -facing,
        w,
        dep,
        storeys,
        storey,
        base: 0.0,
        outside: Walls { mat: Mat::Brick, color: stone, foot: 0.75, facade: None },
        glazing: None,
        plaster: srgb(0.8, 0.76, 0.68),
        floor: (Mat::Planks, srgb(0.5, 0.38, 0.26)),
        finish: Finish::PLAIN,
        flat_roof: Some((Mat::Stone, scale(stone, 0.85))),
        door_side: 0,
        wide_door: false,
        stairs: true,
    };
    (shell, vec![o, o - side * w, o - side * w - facing * dep, o - facing * dep])
}

pub fn generate(s: &CastleSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x0CA5_71E0);
    let nseed = rng.next_u64() as u32;
    let radius = s.size.clamp(60.0, 220.0) * 0.5;
    // As many sides as asked, if each is long enough for its ramps and (the
    // gate's) the gatehouse between them; fewer, if not.
    let round = s.round;
    // (How far out from its middle a tower reaches at the most: a square
    // one's corners are further than its faces.)
    let reach = if round { TOWER } else { TOWER * SQRT_2 };
    let least = 2.0 * (reach + RAMP + 1.5 + GATEHOUSE.0);
    let sides = (4..=s.sides.clamp(4, 8) as usize).rev().find(|n| 2.0 * radius * (PI / *n as f32).sin() * 0.94 >= least).unwrap_or(4);
    let stone = vary(srgb(0.7, 0.67, 0.61), &mut rng, 0.05);
    let livery = [srgb(0.72, 0.16, 0.14), srgb(0.16, 0.3, 0.7), srgb(0.14, 0.5, 0.26), srgb(0.8, 0.62, 0.14)][rng.below(4)];

    // The ward's corners: round the middle, the gate's side square on to
    // +z (its two corners as they'd be; the rest a little in or out).
    let step = TAU / sides as f32;
    let corners: Vec<Vec2> = (0..sides)
        .map(|k| {
            let out = if k <= 1 { 1.0 } else { rand(&mut rng, 0.94, 1.06) };
            Vec2::from_angle(PI * 0.5 + step * 0.5 - step * k as f32) * (radius * out)
        })
        .collect();
    let walls: Vec<Side> = (0..sides).map(|k| Side::new(corners[k], corners[(k + 1) % sides], Vec2::ZERO)).collect();
    // How far inside the walls' lines a point is (outside: how far out,
    // below zero), and how far the nearest wall is from it out there.
    let depth = |p: Vec2| walls.iter().map(|w| -(p - w.a).dot(w.out)).fold(f32::MAX, f32::min);
    let outside = |p: Vec2| walls.iter().map(|w| p.distance(w.p((p - w.a).dot(w.along).clamp(0.0, w.long), 0.0))).fold(f32::MAX, f32::min);
    let inner = walls.iter().map(|w| w.a.dot(w.out)).fold(f32::MAX, f32::min) - THICK * 0.5;
    // The walls as high as asked, if the flights up to them fit their sides.
    let shortest = walls.iter().map(|w| w.long).fold(f32::MAX, f32::min);
    let high = s.walls.clamp(5.0, 18.0).min(FLIGHT.2 * (shortest - 2.0 * reach - RAMP - LANDING - 3.0));
    let top = high + RISE;
    let gate = walls[0];
    let mid = gate.long * 0.5;
    let moat = s.moat;
    let (near, far) = (THICK * 0.5 + MOAT.0, THICK * 0.5 + MOAT.0 + MOAT.1);

    // The ground: flat, the moat dug round the walls; grass, the ward's
    // earth trodden bare, the road's too.
    let mut b = Builder::default();
    let span = radius + MEADOW;
    let cells = (2.0 * span / CELL).round() as usize;
    let n = cells + 1;
    let ground = |p: Vec2| {
        if !moat || depth(p) > 0.0 {
            return 0.0;
        }
        let d = outside(p);
        -MOAT.2 * smoothstep(near, near + 2.5, d) * smoothstep(far, far - 2.5, d)
    };
    let (mut pos, mut normals, mut colors) = (Vec::with_capacity(n * n), Vec::with_capacity(n * n), Vec::with_capacity(n * n));
    let road = |p: Vec2| smoothstep(3.4, 2.2, p.x.abs()) * if p.y > 0.0 && p.y < gate.a.y + APPROACH + 6.0 { 1.0 } else { 0.0 };
    for j in 0..n {
        for i in 0..n {
            let p = Vec2::new(i as f32, j as f32) * CELL - Vec2::splat(span);
            let y = ground(p);
            let e = CELL * 0.5;
            let nrm = Vec3::new(ground(p - Vec2::X * e) - ground(p + Vec2::X * e), 2.0 * e, ground(p - Vec2::Y * e) - ground(p + Vec2::Y * e)).normalize();
            let patch = perlin(p / 38.0, nseed) + 0.4 * perlin(p / 9.0, nseed ^ 7);
            let grass = mix(srgb(0.36, 0.56, 0.26), srgb(0.5, 0.62, 0.3), 0.5 + patch);
            let earth = mix(srgb(0.56, 0.47, 0.34), srgb(0.48, 0.42, 0.32), 0.5 + patch);
            let mut c = mix(grass, earth, smoothstep(-1.0, 1.5, depth(p)).max(road(p)));
            c = mix(c, srgb(0.36, 0.33, 0.27), smoothstep(-0.1, -0.8, y));
            pos.push(at(p, y));
            normals.push(nrm);
            colors.push(c);
        }
    }
    b.grid(Mat::Plain, n, &pos, &normals, &colors, true);
    skirts(&mut b, n, &pos, -6.0, srgb(0.42, 0.32, 0.22));
    if moat {
        let far = radius * 1.06 + far + 4.0;
        let sheet = [Vec3::new(-far, -MOAT.3, -far), Vec3::new(far, -MOAT.3, -far), Vec3::new(far, -MOAT.3, far), Vec3::new(-far, -MOAT.3, far)];
        b.poly(Mat::Water, &sheet, Vec3::Y, LinearRgba::WHITE, Uv::World, false);
    }

    // The towers, the walls between them and what's on the walls.
    let mut nav = NavGraph::default();
    let on_towers: Vec<u32> = corners.iter().map(|c| nav.add_node(at(*c, top))).collect();
    // (What stands in the ward, for its places to go round.)
    let mut stands: Vec<Vec<Vec2>> = Vec::new();
    let mut feet: Vec<u32> = Vec::new();
    for (k, c) in corners.iter().enumerate() {
        let doors = [walls[k].along, -walls[(k + sides - 1) % sides].along];
        tower(&mut b, *c, round, walls[k].along.to_angle(), top, &doors, scale(stone, 0.97));
        // (Some fly the colours.)
        if k % 2 == 0 {
            let pole = *c + (walls[k].out + walls[(k + sides - 1) % sides].out).normalize_or(Vec2::X) * (TOWER - 1.2);
            b.post(Mat::Plain, pole, Vec2::X, Vec2::splat(0.07), top, top + 7.0, srgb(0.3, 0.26, 0.2), true);
            let (head, fly) = (at(pole, top + 6.9), Vec3::new(2.6, 0.0, 0.0));
            for want in [Vec3::Z, Vec3::NEG_Z] {
                b.poly(Mat::Plain, &[head, head + fly - Vec3::Y * 0.8, head - Vec3::Y * 1.6], want, livery, Uv::World, false);
            }
        }
    }
    for (k, w) in walls.iter().enumerate() {
        let gated = k == 0;
        let (t0, t1) = (TOWER - 0.6, w.long - TOWER + 0.6);
        let (walk0, walk1) = (reach + 0.1 + RAMP, w.long - reach - 0.1 - RAMP);
        let (g0, g1) = (mid - GATEHOUSE.0, mid + GATEHOUSE.0);
        // The wall itself (either side of the gatehouse, on the gate's).
        for (from, to) in if gated { vec![(t0, g0), (g1, t1)] } else { vec![(t0, t1)] } {
            block(&mut b, w, (from, to), (-THICK * 0.5, THICK * 0.5), (-1.5, high), Mat::Brick, stone, true);
        }
        // A flight up to the walk from the ward, on the sides next to the
        // gate's: its foot towards the gate, a landing at its head.
        let flight = (k == 1 || k == sides - 1).then(|| {
            let way = if k == 1 { 1.0 } else { -1.0 };
            let foot = if k == 1 { reach + 1.5 } else { w.long - reach - 1.5 };
            let end = if k == 1 { walk1 - 0.5 } else { walk0 + 0.5 };
            let run = (high / FLIGHT.1).min((end - foot).abs() - LANDING);
            let head = foot + way * run;
            (foot, head, head + way * LANDING)
        });
        if let Some((foot, head, end)) = flight {
            let (c0, c1) = (-THICK * 0.5 - FLIGHT.0, -THICK * 0.5);
            steps(&mut b, w, (foot, head), (c0, c1), (0.0, high), (true, false), stone);
            block(&mut b, w, (head, end), (c0, c1), (-0.5, high), Mat::Brick, stone, true);
            block(&mut b, w, (head, end), (c0, c0 + 0.24), (high, high + PARAPET.1), Mat::Brick, stone, true);
            block(&mut b, w, (end, end - 0.24 * (end - head).signum()), (c0, c1), (high, high + PARAPET.1), Mat::Brick, stone, true);
            stands.push(vec![w.p(foot, c0), w.p(end, c0), w.p(end, c1), w.p(foot, c1)]);
        }
        // The walk: its parapet and kerb where it's level, a ramp up onto
        // the tower at each end.
        let landing = flight.map(|(_, head, end)| (head.min(end), head.max(end)));
        let mut outer = Vec::new();
        let mut kerb: Vec<(f32, f32)> = landing.into_iter().collect();
        if gated {
            outer.push((g0, g1));
            kerb.push((g0, g1));
        }
        parapet(&mut b, w, (walk0, walk1), (THICK * 0.5 - PARAPET.0, THICK * 0.5), high, PARAPET.1, true, &outer, stone);
        parapet(&mut b, w, (walk0, walk1), (-THICK * 0.5, -THICK * 0.5 + KERB.0), high, KERB.1, false, &kerb, stone);
        // (Each comes up to the tower's height clear of the tower, a
        // block as high between the two, railed: a face of the tower
        // standing over the last steps would be one step too many.)
        for (foot, head, into) in [(walk0, reach + 0.1, TOWER - 0.6), (walk1, w.long - reach - 0.1, w.long - TOWER + 0.6)] {
            steps(&mut b, w, (foot, head), (-THICK * 0.5, THICK * 0.5), (high, top), (true, true), stone);
            block(&mut b, w, (head, into), (-THICK * 0.5, THICK * 0.5), (high, top), Mat::Brick, stone, true);
            for c in [-THICK * 0.5, THICK * 0.5 - 0.24] {
                block(&mut b, w, (head, into), (c, c + 0.24), (top, top + PARAPET.1), Mat::Brick, stone, true);
            }
        }
        // The ways along it: from tower to tower, a place every so far
        // (and one at the flight's head).
        let mut stops: Vec<f32> = vec![walk0 + 0.6, walk1 - 0.6];
        let hops = (((walk1 - walk0 - 1.2) / 7.0).ceil() as usize).max(1);
        stops.extend((1..hops).map(|j| walk0 + 0.6 + (walk1 - walk0 - 1.2) * j as f32 / hops as f32));
        if let Some((lo, hi)) = landing {
            stops.retain(|t| (t - (lo + hi) * 0.5).abs() > 1.5);
            stops.push((lo + hi) * 0.5);
        }
        stops.sort_by(f32::total_cmp);
        // (Down the ramp from the one tower, and up the ramp onto the other.)
        let ramps = [[at(w.p(reach + 0.1, 0.0), top), at(w.p(walk0, 0.0), high)], [at(w.p(walk1, 0.0), high), at(w.p(w.long - reach - 0.1, 0.0), top)]];
        let mut prev = on_towers[k];
        for (j, t) in stops.iter().enumerate() {
            let here = nav.add_node(at(w.p(*t, 0.0), high));
            nav.add_narrow(prev, here, if j == 0 { ramps[0].to_vec() } else { Vec::new() }, THICK - PARAPET.0 - KERB.0);
            prev = here;
            if let Some((lo, hi)) = landing.filter(|(lo, hi)| (t - (lo + hi) * 0.5).abs() < 1e-3) {
                // (Down the flight to the ward.)
                let (foot, _, _) = flight.unwrap();
                let c = -THICK * 0.5 - FLIGHT.0 * 0.5;
                let on_landing = nav.add_node(at(w.p((lo + hi) * 0.5, c), high));
                let at_foot = nav.add_node(at(w.p(foot - 1.3 * (lo - foot).signum(), c), 0.0));
                nav.add_narrow(here, on_landing, Vec::new(), LANDING);
                nav.add_narrow(on_landing, at_foot, vec![at(w.p(if (lo - foot).abs() < (hi - foot).abs() { lo } else { hi }, c), high), at(w.p(foot, c), 0.0)], FLIGHT.0);
                feet.push(at_foot);
            }
        }
        nav.add_narrow(prev, on_towers[(k + 1) % sides], ramps[1].to_vec(), THICK - PARAPET.0 - KERB.0);
    }

    // The gatehouse: a pier either side of the passage and the wall over
    // it, standing out from the curtain; the walk goes on over its top.
    let (g0, g1) = (mid - GATEHOUSE.0, mid + GATEHOUSE.0);
    let (in_face, out_face) = (-THICK * 0.5 - GATEHOUSE.1, THICK * 0.5 + GATEHOUSE.1);
    for (from, to) in [(g0, mid - GATE.0 * 0.5), (mid + GATE.0 * 0.5, g1)] {
        block(&mut b, &gate, (from, to), (in_face, out_face), (-1.5, high), Mat::Brick, scale(stone, 0.96), true);
    }
    block(&mut b, &gate, (mid - GATE.0 * 0.5, mid + GATE.0 * 0.5), (in_face, out_face), (GATE.1, high), Mat::Brick, scale(stone, 0.96), true);
    parapet(&mut b, &gate, (g0, g1), (out_face - PARAPET.0, out_face), high, PARAPET.1, true, &[], stone);
    parapet(&mut b, &gate, (g0, g1), (in_face, in_face + KERB.0), high, KERB.1, false, &[], stone);
    for end in [g0, g1 - PARAPET.0] {
        block(&mut b, &gate, (end, end + PARAPET.0), (THICK * 0.5 - PARAPET.0, out_face - PARAPET.0), (high, high + PARAPET.1), Mat::Brick, stone, true);
        block(&mut b, &gate, (end, end + KERB.0), (in_face + KERB.0, -THICK * 0.5), (high, high + KERB.1), Mat::Brick, stone, true);
    }
    stands.push(vec![gate.p(g0, in_face), gate.p(g1, in_face), gate.p(g1, out_face), gate.p(g0, out_face)]);
    // A turret each side of the gate, roofed in the colours; the
    // portcullis, drawn up; a banner over the gate.
    for way in [-1.0, 1.0] {
        let c = gate.p(mid + way * (GATE.0 * 0.5 + 2.0), out_face + 0.3);
        b.prism(&ngon(c, 1.9, 10, 0.0), -1.5, high + 3.6, Walls { mat: Mat::Brick, color: scale(stone, 0.97), foot: 0.75, facade: None }, None, None, true);
        cone(&mut b, at(c, high + 3.6), 3.4, 2.5, 10, livery, true);
    }
    let bars = srgb(0.2, 0.2, 0.22);
    for k in 0..=8 {
        let t = mid - GATE.0 * 0.5 + GATE.0 * k as f32 / 8.0;
        block(&mut b, &gate, (t - 0.05, t + 0.05), (out_face - 0.9, out_face - 0.8), (GATE.1 - 1.3, GATE.1), Mat::Plain, bars, false);
    }
    for y in [GATE.1 - 1.2, GATE.1 - 0.6] {
        block(&mut b, &gate, (mid - GATE.0 * 0.5, mid + GATE.0 * 0.5), (out_face - 0.9, out_face - 0.8), (y, y + 0.1), Mat::Plain, bars, false);
    }
    let banner = [(mid - 1.1, high - 0.4), (mid + 1.1, high - 0.4), (mid + 1.1, GATE.1 + 0.9), (mid, GATE.1 + 0.3), (mid - 1.1, GATE.1 + 0.9)];
    b.poly(Mat::Plain, &banner.map(|(t, y)| at(gate.p(t, out_face + 0.03), y)), at(gate.out, 0.0), livery, Uv::World, false);

    // The bridge over the moat, before the gate: planks on two piers, a
    // rail each side.
    let planks = srgb(0.52, 0.39, 0.26);
    if moat {
        let (from, to) = (out_face - 0.2, far + 1.6);
        block(&mut b, &gate, (mid - GATE.0 * 0.5, mid + GATE.0 * 0.5), (from, to), (-0.3, 0.03), Mat::Planks, planks, true);
        for c in [near + 2.6, far - 2.6] {
            block(&mut b, &gate, (mid - GATE.0 * 0.5, mid + GATE.0 * 0.5), (c - 0.4, c + 0.4), (-MOAT.2 - 0.6, -0.3), Mat::Stone, scale(stone, 0.8), true);
        }
        for t in [mid - GATE.0 * 0.5 + 0.1, mid + GATE.0 * 0.5 - 0.1] {
            block(&mut b, &gate, (t - 0.07, t + 0.07), (near - 0.6, to), (0.9, 1.05), Mat::Planks, scale(planks, 0.8), true);
            for k in 0..=5 {
                let c = near - 0.6 + (to - near + 0.6) * k as f32 / 5.0;
                block(&mut b, &gate, (t - 0.08, t + 0.08), (c - 0.08, c + 0.08), (0.0, 1.05), Mat::Planks, scale(planks, 0.8), true);
            }
        }
    }

    // In the ward. The keep, at the back, its door towards the gate: to go
    // into and up through; battlements round its top, standing out from
    // its walls, and the colours flying over them.
    let storeys = s.keep.clamp(1, 8) as usize;
    let wide = (inner * 0.4).clamp(11.0, 16.0);
    let keep_at = Vec2::new(0.0, -(inner - wide * 0.5 - 6.0).min(inner * 0.42));
    let (keep, outline) = shell(keep_at + Vec2::Y * (wide * 0.5), Vec2::Y, (wide, wide), storeys, STOREY, scale(stone, 1.04));
    let roof = storeys as f32 * STOREY;
    let mark = b.mark();
    let planned = interior::plan(&keep, &mut rng);
    let mut rooms = planned.census().0;
    put(&mut b, planned);
    for k in 0..4 {
        let side = Side::new(outline[k], outline[(k + 1) % 4], keep_at);
        block(&mut b, &side, (-PARAPET.0, side.long + PARAPET.0), (0.0, PARAPET.0), (roof - 0.9, roof + 0.2), Mat::Brick, stone, true);
        parapet(&mut b, &side, (-PARAPET.0, side.long + PARAPET.0), (0.0, PARAPET.0), roof + 0.2, PARAPET.1, true, &[], stone);
    }
    let pole = outline[2] + (outline[2] - keep_at).normalize() * 0.25;
    b.post(Mat::Plain, pole, Vec2::X, Vec2::splat(0.09), roof, roof + 11.0, srgb(0.3, 0.26, 0.2), true);
    let (head, fly) = (at(pole, roof + 10.8), Vec3::new(4.2, 0.0, 0.0));
    for want in [Vec3::Z, Vec3::NEG_Z] {
        b.poly(Mat::Plain, &[head, head + fly, head + fly - Vec3::Y * 2.6, head - Vec3::Y * 2.6], want, livery, Uv::World, false);
    }
    raise(&mut b, mark);
    let keep_plot = outline.clone();
    stands.push(outline);
    // A hall and a store, facing each other across the ward, where they
    // fit clear of the walls, the flights and the keep.
    let mut halls = 0;
    let fits = |outline: &[Vec2], stands: &[Vec<Vec2>]| {
        let clear = |a: &[Vec2], c: &[Vec2]| a.iter().all(|p| !within(c, *p, 2.4));
        outline.iter().all(|p| depth(*p) > THICK * 0.5 + 2.5 && corners.iter().all(|c| c.distance(*p) > reach + 2.5) && p.x.abs() > 5.0)
            && stands.iter().all(|other| clear(outline, other) && clear(other, outline))
    };
    for (want, facing, (w, dep), storey) in [(0.25, Vec2::X, ((inner * 0.55).clamp(12.0, 22.0), 9.0), 5.4), (0.55, Vec2::NEG_X, ((inner * 0.36).clamp(9.0, 13.0), 7.0), 3.6)] {
        if s.ward < want {
            continue;
        }
        // (As far to its side as it fits.)
        let found = (0..12).map(|k| -facing * (inner - dep - THICK - 2.0 - k as f32 * 1.5) + Vec2::Y * (inner * 0.12)).find_map(|front| {
            let (hall, outline) = shell(front, facing, (w, dep), 1, storey, scale(stone, 1.02));
            fits(&outline, &stands).then_some((hall, outline))
        });
        let Some((hall, outline)) = found else { continue };
        let mark = b.mark();
        let planned = interior::plan(&Shell { flat_roof: None, wide_door: w > 11.0, stairs: false, ..hall }, &mut rng);
        rooms += planned.census().0;
        put(&mut b, planned);
        gable(&mut b, Lot { o: hall.o, d: hall.d, n: hall.n, w, dep }, storey, vary(srgb(0.5, 0.3, 0.24), &mut rng, 0.06), scale(stone, 1.02));
        raise(&mut b, mark);
        stands.push(outline);
        halls += 1;
    }
    // A well, to one side of the way from the gate to the keep.
    if s.ward > 0.0 {
        let c = Vec2::new(inner * 0.22, inner * 0.3);
        let ring = ngon(c, 1.3, 10, 0.0);
        if fits(&ring, &stands) {
            b.prism(&ring, -0.2, 0.9, Walls::plain(Mat::Brick, scale(stone, 0.9)), Some((Mat::Plain, srgb(0.1, 0.14, 0.18))), None, true);
            for x in [-1.1, 1.1] {
                b.post(Mat::Planks, c + Vec2::X * x, Vec2::X, Vec2::splat(0.09), 0.9, 2.5, planks, true);
            }
            b.post(Mat::Planks, c, Vec2::X, Vec2::new(1.5, 0.9), 2.5, 2.62, scale(planks, 0.8), true);
            stands.push(ring);
        }
    }
    // Crates, stacked here and there (props).
    let mut build = Build::default();
    let mut stacks = 0;
    for _ in 0..(s.ward.clamp(0.0, 1.0) * 9.0) as usize * 4 {
        if stacks >= (s.ward.clamp(0.0, 1.0) * 9.0) as usize {
            break;
        }
        let p = Vec2::from_angle(rand(&mut rng, 0.0, TAU)) * (inner * rand(&mut rng, 0.25, 0.8));
        let size = rand(&mut rng, 0.7, 1.1);
        let (across, up) = (1 + rng.below(2) as u32, 1 + rng.below(3) as u32);
        let half = across as f32 * size * 0.75 + 0.2;
        let square = ngon(p, half * 1.42, 4, FRAC_PI_4);
        if !fits(&square, &stands) {
            continue;
        }
        build.add(structures::stack(at(p, 0.0), across, up, size, Stuff::Crate, rand(&mut rng, -0.3, 0.3)));
        stands.push(square);
        stacks += 1;
    }

    // Places to stand about the ward: a grid, round what stands in it,
    // each joined to those next to it that it's a clear way to.
    // (Clear of the walls, the towers and what stands there by `by`.)
    let room = |p: Vec2, by: f32| depth(p) > THICK * 0.5 + by && corners.iter().all(|c| c.distance(p) > reach + by) && !stands.iter().any(|o| within(o, p, by));
    let free = |p: Vec2| room(p, 1.2);
    let clear = |p: Vec2, q: Vec2, by: f32| (0..=(p.distance(q) / 0.8) as usize).all(|k| room(p.lerp(q, (k as f32 * 0.8 / p.distance(q).max(0.01)).min(1.0)), by));
    let across = (inner / WARD) as i32 + 1;
    let slot = |i: i32, j: i32| ((j + across) * (2 * across + 1) + i + across) as usize;
    let mut in_ward = vec![u32::MAX; ((2 * across + 1) * (2 * across + 1)) as usize];
    for j in -across..=across {
        for i in -across..=across {
            let p = Vec2::new(i as f32, j as f32) * WARD;
            if free(p) {
                in_ward[slot(i, j)] = nav.add_node(at(p, 0.0));
            }
        }
    }
    for j in -across..=across {
        for i in -across..=across {
            for (di, dj) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                let (ni, nj) = (i + di, j + dj);
                if ni < -across || ni > across || nj > across {
                    continue;
                }
                let (from, to) = (in_ward[slot(i, j)], in_ward[slot(ni, nj)]);
                if from != u32::MAX && to != u32::MAX && clear(Vec2::new(i as f32, j as f32) * WARD, Vec2::new(ni as f32, nj as f32) * WARD, 1.2) {
                    nav.add_edge(from, to, Vec::new());
                }
            }
        }
    }
    // (And to them, what comes down into the ward: the flights' feet, and
    // the way in.)
    let join = |nav: &mut NavGraph, k: u32, width: f32| {
        let p = flat(nav.nodes[k as usize]);
        let about = (p / WARD).round();
        for j in -2..=2 {
            for i in -2..=2 {
                let (a, c) = (about.x as i32 + i, about.y as i32 + j);
                if a.abs() > across || c.abs() > across || in_ward[slot(a, c)] == u32::MAX {
                    continue;
                }
                let q = Vec2::new(a as f32, c as f32) * WARD;
                if p.distance(q) < WARD * 1.6 && clear(p, q, 0.5) {
                    nav.add_narrow(k, in_ward[slot(a, c)], Vec::new(), width);
                }
            }
        }
    };
    for k in feet {
        join(&mut nav, k, FLIGHT.0);
    }
    // The way in: from the road, over the bridge, through the gate.
    let gate_at = gate.p(mid, 0.0);
    let inside = nav.add_node(at(gate_at + Vec2::NEG_Y * (GATEHOUSE.1 + THICK * 0.5 + 2.6), 0.0));
    join(&mut nav, inside, GATE.0);
    let passage = nav.add_node(at(gate_at, 0.0));
    nav.add_narrow(inside, passage, Vec::new(), GATE.0);

    // The meadow: a grid of places round the castle, the road down its
    // middle from the gate; the start on it.
    let keep_off = if moat { far + 3.0 } else { reach + 3.0 };
    let out = ((span - 4.0) / FIELD) as i32;
    let slot = |i: i32, j: i32| ((j + out) * (2 * out + 1) + i + out) as usize;
    let mut in_field = vec![u32::MAX; ((2 * out + 1) * (2 * out + 1)) as usize];
    for j in -out..=out {
        for i in -out..=out {
            let p = Vec2::new(i as f32, j as f32) * FIELD;
            if depth(p) < 0.0 && outside(p) > keep_off {
                in_field[slot(i, j)] = nav.add_node(at(p, 0.0));
            }
        }
    }
    for j in -out..=out {
        for i in -out..=out {
            for (di, dj) in [(1, 0), (0, 1)] {
                let (ni, nj) = (i + di, j + dj);
                let p = (Vec2::new(i as f32, j as f32) + Vec2::new(di as f32, dj as f32) * 0.5) * FIELD;
                if ni <= out && nj <= out && in_field[slot(i, j)] != u32::MAX && in_field[slot(ni, nj)] != u32::MAX && outside(p) > keep_off - 1.0 {
                    nav.add_edge(in_field[slot(i, j)], in_field[slot(ni, nj)], Vec::new());
                }
            }
        }
    }
    let on_road = |z: f32| in_field[slot(0, ((z / FIELD).round() as i32).clamp(-out, out))];
    let (first, start) = (on_road(gate_at.y + keep_off + FIELD * 0.5), on_road(gate_at.y + APPROACH));
    if first == u32::MAX || start == u32::MAX {
        return Err("No room for the road to the gate".into());
    }
    nav.add_narrow(passage, first, Vec::new(), GATE.0);

    // Trees about the meadow, clear of the road, the moat and the ways.
    let mut trees = 0;
    if s.trees > 0.0 {
        for j in -out..out {
            for i in -out..out {
                let p = (Vec2::new(i as f32, j as f32) + Vec2::new(rand(&mut rng, 0.25, 0.75), rand(&mut rng, 0.25, 0.75))) * FIELD;
                let clump = (0.5 + 1.5 * perlin(p / 60.0, nseed ^ 0x99)).clamp(0.0, 1.0);
                if !rng.chance(s.trees * 0.6 * clump) || depth(p) > 0.0 || outside(p) < keep_off + 6.0 || (p.x.abs() < 14.0 && p.y > 0.0) {
                    continue;
                }
                let kind = if rng.chance(0.75) { TreeKind::Round } else { TreeKind::Conifer };
                tree(&mut b, at(p, 0.0), rand(&mut rng, 5.0, 10.0), kind, &mut rng);
                trees += 1;
            }
        }
    }

    // The ways about the buildings, joined to the ward's; the goal on the
    // keep's roof (or, with no way up there, before its door).
    super::floorplan::merge(&mut nav, &mut b);
    let roofed = (0..nav.nodes.len() as u32).filter(|k| {
        let p = nav.nodes[*k as usize];
        (p.y - roof).abs() < 0.4 && within(&keep_plot, flat(p), 0.5)
    });
    let goal = roofed.min_by(|a, c| nav.nodes[*a as usize].distance(at(keep_at, roof)).total_cmp(&nav.nodes[*c as usize].distance(at(keep_at, roof))));
    let goal = goal.or_else(|| nav.nearest_outdoors(at(keep_at + Vec2::Y * (wide * 0.5 + 3.0), 0.0)));

    let summary = format!("{} towers", sides);
    let mut details = format!("{} towers · walls {high:.0} m high · a keep of {}", sides, plural(storeys, "storey", "storeys"));
    if moat {
        details += " · a moat";
    }
    for (count, one, many) in [(halls, "hall", "halls"), (rooms, "room", "rooms"), (stacks, "stack of crates", "stacks of crates"), (trees, "tree", "trees")] {
        if count > 0 {
            details += &format!(" · {}", plural(count, one, many));
        }
    }
    let mut world = finish(b, nav, start, goal, summary, details);
    world.water = moat.then_some(-MOAT.3);
    world.max.y = world.max.y.max(build.top());
    world.build = build;
    Ok(world)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;

    fn solid(w: &World) -> CollisionWorld {
        CollisionWorld::new(w.collision.clone(), w.cell)
    }

    /// The gate's middle, on the ground.
    fn gate(s: &CastleSettings, sides: u32) -> Vec3 {
        Vec3::new(0.0, 0.0, s.size * 0.5 * (PI / sides as f32).cos())
    }

    #[test]
    fn the_walls_are_shut_all_round_but_at_the_gate() {
        for (sides, round, moat) in [(6, true, true), (4, false, false), (8, true, true)] {
            let s = CastleSettings { size: 120.0, sides, round, moat, trees: 0.0, ..CastleSettings::default() };
            let w = generate(&s, 3).unwrap();
            let mut world = solid(&w);
            // Looking in from the meadow at any height a body's at, from
            // all round: there's a wall before the ward's reached.
            for k in 0..48 {
                let way = Vec2::from_angle(TAU * k as f32 / 48.0);
                for up in [0.6, 1.5, s.walls - 0.5] {
                    let (from, to) = (at(way * 130.0, up), at(way * (s.size * 0.5 * (PI / sides as f32).cos() - THICK - GATEHOUSE.1 - 1.0), up));
                    let through = k == 12 && up < GATE.1;
                    assert_eq!(world.clear(from, to), through, "{sides} sides: looking in from {from}");
                }
            }
            // And the way to the goal goes in at the gate.
            let gate = gate(&s, sides);
            let path = w.nav.path(w.start, w.goal);
            assert!(path.iter().any(|k| w.nav.nodes[*k as usize].distance(gate) < 0.5), "{sides} sides: not in at the gate");
        }
    }

    #[test]
    fn the_goal_is_on_the_keeps_roof() {
        for (keep, seed) in [(1, 0), (4, 1), (8, 2)] {
            let s = CastleSettings { keep, ..CastleSettings::default() };
            let w = generate(&s, seed).unwrap();
            let (start, goal) = (w.nav.nodes[w.start as usize], w.nav.nodes[w.goal as usize]);
            assert!((goal.y - keep as f32 * STOREY).abs() < 0.3 && flat(goal).length() < s.size * 0.4, "{keep} storeys: the goal's at {goal}");
            assert!(start.y == 0.0 && start.z > s.size * 0.5 + 50.0 && w.park, "the start's at {start}");
            // (Up through the keep: a flight a storey, and one onto the roof.)
            let path = w.nav.path(w.start, w.goal);
            let indoors = path.iter().filter(|k| w.nav.indoor[**k as usize]).count();
            assert!(indoors > keep as usize * 2 && w.route > 120.0, "{keep} storeys: {indoors} places indoors on the way, {} m", w.route);
            assert!(w.built.len() >= 2 && w.lamps.len() > keep as usize, "{} buildings, {} lamps", w.built.len(), w.lamps.len());
        }
    }

    #[test]
    fn the_walk_goes_round_the_walls_from_tower_to_tower() {
        for (sides, walls) in [(6, 9.0), (4, 5.0), (7, 18.0)] {
            let s = CastleSettings { size: 110.0, sides, walls, ..CastleSettings::default() };
            let w = generate(&s, 1).unwrap();
            let (dist, _) = w.nav.dijkstra(w.start);
            let at_height = |y: f32| (0..w.nav.nodes.len()).filter(|k| (w.nav.nodes[*k].y - y).abs() < 0.01 && !w.nav.indoor[*k]).collect::<Vec<_>>();
            let (towers, walk) = (at_height(walls + RISE), at_height(walls));
            assert_eq!(towers.len(), sides as usize, "{sides} sides");
            assert!(walk.len() >= sides as usize * 2 + 2, "{sides} sides: {} places on the walk", walk.len());
            assert!(towers.iter().chain(&walk).all(|k| dist[*k].is_finite()), "{sides} sides: the walk's not reached");
            // Each tower's top is stood on, its battlements round it; and
            // from one to the next it's along the walk, not down and up.
            let mut world = solid(&w);
            for (j, k) in towers.iter().enumerate() {
                let p = w.nav.nodes[*k];
                let down = world.raycast_static(p + Vec3::Y, p - Vec3::Y).map(|hit| hit.0 * 2.0);
                assert!(down.is_some_and(|d| (d - 1.0).abs() < 0.01), "{sides} sides: tower {j}'s top: {down:?}");
                let next = towers[(j + 1) % towers.len()];
                let along = w.nav.path(*k as u32, next as u32);
                assert!(along.iter().all(|n| w.nav.nodes[*n as usize].y > walls - 0.01), "{sides} sides: from tower {j} to the next goes down off the walls");
            }
        }
    }

    #[test]
    fn it_has_as_many_sides_as_fit() {
        for (size, sides, towers) in [(60.0, 8, 4), (90.0, 6, 6), (90.0, 8, 7), (200.0, 8, 8), (200.0, 5, 5)] {
            let w = generate(&CastleSettings { size, sides, ..CastleSettings::default() }, 2).unwrap();
            assert_eq!(w.summary, format!("{towers} towers"), "{size} m, {sides} sides asked");
        }
    }

    #[test]
    fn the_moat_is_swum_and_its_bridge_walked() {
        let s = CastleSettings::default();
        let gate = gate(&s, 6);
        let ground = |world: &mut CollisionWorld, p: Vec3| world.raycast_static(p + Vec3::Y * 2.0, p - Vec3::Y * 8.0).map(|hit| 2.0 - hit.0 * 10.0);
        let w = generate(&s, 4).unwrap();
        let mut world = solid(&w);
        // Deep enough to swim, beside the bridge and round the back; the
        // bridge's deck level with the ground either end of it.
        let mid = THICK * 0.5 + MOAT.0 + MOAT.1 * 0.5;
        assert_eq!(w.water, Some(-MOAT.3));
        let beside = ground(&mut world, gate + Vec3::new(8.0, 0.0, mid)).unwrap();
        let behind = (30..80).filter_map(|z| ground(&mut world, Vec3::new(0.0, 0.0, -(z as f32)))).fold(f32::MAX, f32::min);
        assert!((beside + MOAT.2).abs() < 0.3 && (behind + MOAT.2).abs() < 0.3, "the moat's bed is at {beside} by the bridge, {behind} round the back");
        for along in [0.0, mid, THICK * 0.5 + MOAT.0 + MOAT.1 + 1.0] {
            let deck = ground(&mut world, gate + Vec3::Z * along).unwrap();
            assert!((0.0..0.05).contains(&deck), "the way in is at {deck}, {along} m out from the gate");
        }
        // Without it: dry ground, flat, right up to the walls.
        let dry = generate(&CastleSettings { moat: false, ..s }, 4).unwrap();
        let mut world = solid(&dry);
        assert!(dry.water.is_none() && ground(&mut world, gate + Vec3::new(8.0, 0.0, mid)).unwrap().abs() < 1e-3);
    }

    #[test]
    fn what_stands_in_the_ward_is_as_much_as_asked() {
        // Bare: the keep alone. Full: a hall and a store to go into too, a
        // well, and crates to knock over, none of it in the way through.
        let bare = generate(&CastleSettings { ward: 0.0, ..CastleSettings::default() }, 5).unwrap();
        let full = generate(&CastleSettings { ward: 1.0, size: 120.0, ..CastleSettings::default() }, 5).unwrap();
        assert!(bare.built.len() == 1 && bare.build.pieces.is_empty());
        assert!(full.built.len() == 3 && full.build.pieces.len() >= 9, "{} buildings, {} crates", full.built.len(), full.build.pieces.len());
        let mut world = solid(&full);
        for e in full.nav.edges.iter().filter(|e| !full.nav.indoor[e.a as usize] && !full.nav.indoor[e.b as usize]) {
            let line: Vec<Vec3> = std::iter::once(full.nav.nodes[e.a as usize]).chain(e.via.iter().copied()).chain([full.nav.nodes[e.b as usize]]).collect();
            for leg in line.windows(2) {
                assert!(world.clear(leg[0] + Vec3::Y * 0.9, leg[1] + Vec3::Y * 0.9), "something's in the way from {} to {}", leg[0], leg[1]);
            }
            for piece in &full.build.pieces {
                let off = flat(piece.pos).distance(flat(line[0]).lerp(flat(*line.last().unwrap()), 0.5));
                assert!(line[0].y > 1.0 || off > piece.extent().x.max(piece.extent().z) + 0.3, "a crate in the way at {}", piece.pos);
            }
        }
    }
}
