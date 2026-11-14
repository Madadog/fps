//! Worlds for testing the physics on: flat open ground, chequered every
//! 2 m (to see how far things go), with things built of props standing
//! ready ([`crate::structures`]), mostly asleep until something touches
//! them.
//!
//! Towers: a field of towers of blocks, of planks laid across each other
//! and of bricks laid like brickwork (and, if asked for, walls and
//! pyramids), varied in height, footprint, brick size and what they're
//! made of, in rows ahead of the start.
//!
//! A proving ground: a station for each thing worth trying the Physics
//! page's settings on: a pyramid of crates (stacking), a heap of crates
//! dropped as the world's made (settling and sleeping), a run of dominoes
//! (one knocking the next), a slope with a block of each stuff and balls
//! and wheels resting on it (friction and rolling, once woken), a bridge
//! of planks on hinges between two plinths (how stiff the joints are) and
//! a row of balls hanging on ropes (bouncing off each other).
//!
//! Either way the start is at the near edge, looking over it all, with
//! room beside it for the vehicles; a grid of places to walk goes round
//! what's built, the goal at its far side.

use bevy::color::LinearRgba;
use bevy::math::{Vec2, Vec3};

use super::mesh::{Builder, Mat, Uv, rand, scale, srgb};
use super::{NavGraph, World, finish, plural};
use crate::maze::Rng;
use crate::physics::{Shape, Stuff};
use crate::structures::{self, Build};

/// At most so many pieces in a world: past this, fewer towers.
pub const MOST: usize = 3000;
/// How far ahead of the start the first things stand (m), and how much
/// ground there is round them all.
const AHEAD: f32 = 16.0;
const MARGIN: f32 = 24.0;
/// The chequered tiles' size (m), and how far apart the places to walk are.
const TILE: f32 = 2.0;
const SPACING: f32 = 5.0;

#[derive(Clone, Debug, PartialEq)]
pub struct TowerSettings {
    /// How many (towers, and walls and pyramids among them if `walls`),
    /// and how tall the tallest is (m).
    pub count: u32,
    pub height: f32,
    /// How long a brick is (m); blocks and planks are as big to match,
    /// each tower a little bigger or smaller.
    pub brick: f32,
    /// What they're made of: all one stuff, or each its own (none).
    pub stuff: Option<Stuff>,
    pub walls: bool,
}

impl Default for TowerSettings {
    fn default() -> Self {
        Self { count: 12, height: 8.0, brick: 1.0, stuff: None, walls: true }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProvingSettings {
    /// Crates in the heap dropped as the world's made, and from how high
    /// (m, above the ground).
    pub heap: u32,
    pub drop: f32,
    /// Crates along the bottom of the pyramid; dominoes in the run.
    pub rows: u32,
    pub dominoes: u32,
}

impl Default for ProvingSettings {
    fn default() -> Self {
        Self { heap: 60, drop: 1.0, rows: 8, dominoes: 40 }
    }
}

/// A square of the ground (x and z) that something stands on.
type Footprint = (Vec2, Vec2);

/// Flat ground from `lo` to `hi` (x and z) at height 0, chequered, with
/// sides down to a base; a grid of places to walk over it, round
/// `blocked`; the start at the origin, looking along -z, and the goal at
/// the far side. The world, with `build` standing on it.
fn ground(mut b: Builder, lo: Vec2, hi: Vec2, blocked: &[Footprint], build: Build, summary: String, details: String) -> World {
    let (light, dark) = (srgb(0.66, 0.68, 0.7), srgb(0.55, 0.57, 0.6));
    let p = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    // Drawn tile by tile; solid as two triangles (fewer for the physics).
    let (nx, nz) = (((hi.x - lo.x) / TILE).ceil() as i32, ((hi.y - lo.y) / TILE).ceil() as i32);
    for i in 0..nx {
        for j in 0..nz {
            let (x0, z0) = (lo.x + i as f32 * TILE, lo.y + j as f32 * TILE);
            let (x1, z1) = ((x0 + TILE).min(hi.x), (z0 + TILE).min(hi.y));
            let color = if (i + j) % 2 == 0 { light } else { dark };
            b.poly(Mat::Plain, &[p(x0, z0), p(x0, z1), p(x1, z1), p(x1, z0)], Vec3::Y, color, Uv::World, false);
        }
    }
    b.collide(&[p(lo.x, lo.y), p(lo.x, hi.y), p(hi.x, hi.y), p(hi.x, lo.y)], Vec3::Y);
    let base = -2.0;
    let side = scale(dark, 0.7);
    let corners = [p(lo.x, lo.y), p(hi.x, lo.y), p(hi.x, hi.y), p(lo.x, hi.y)];
    for k in 0..4 {
        let (a, c) = (corners[k], corners[(k + 1) % 4]);
        let out = (a + c) * 0.5 - Vec3::new((lo.x + hi.x) * 0.5, 0.0, (lo.y + hi.y) * 0.5);
        b.poly(Mat::Stone, &[a, c, c + Vec3::Y * base, a + Vec3::Y * base], out, side, Uv::World, true);
    }
    let bottom = [p(lo.x, lo.y), p(hi.x, lo.y), p(hi.x, hi.y), p(lo.x, hi.y)].map(|v| v + Vec3::Y * base);
    b.poly(Mat::Stone, &bottom, Vec3::NEG_Y, side, Uv::World, true);

    // Places to walk, a grid of them, but not where things stand (nor
    // between two across them).
    let free = |q: Vec2| !blocked.iter().any(|(l, h)| q.cmpge(*l - 1.0).all() && q.cmple(*h + 1.0).all());
    let (mx, mz) = (((hi.x - lo.x - 2.0) / SPACING) as i32, ((hi.y - lo.y - 2.0) / SPACING) as i32);
    let mut nav = NavGraph::default();
    let mut id = vec![u32::MAX; ((mx + 1) * (mz + 1)) as usize];
    // (Lined up on the origin, the start.)
    let first = Vec2::new(lo.x + 1.0 + (-lo.x - 1.0).rem_euclid(SPACING), lo.y + 1.0 + (-lo.y - 1.0).rem_euclid(SPACING));
    let point = |i: i32, j: i32| first + Vec2::new(i as f32, j as f32) * SPACING;
    for j in 0..=mz {
        for i in 0..=mx {
            let q = point(i, j);
            if q.x <= hi.x - 1.0 && q.y <= hi.y - 1.0 && free(q) {
                id[(j * (mx + 1) + i) as usize] = nav.add_node(Vec3::new(q.x, 0.0, q.y));
            }
        }
    }
    for j in 0..=mz {
        for i in 0..=mx {
            let from = id[(j * (mx + 1) + i) as usize];
            for (di, dj) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                let (ni, nj) = (i + di, j + dj);
                if from == u32::MAX || ni < 0 || ni > mx || nj > mz {
                    continue;
                }
                let to = id[(nj * (mx + 1) + ni) as usize];
                if to != u32::MAX && free((point(i, j) + point(ni, nj)) * 0.5) {
                    nav.add_edge(from, to, Vec::new());
                }
            }
        }
    }
    let start = nav.nearest(Vec3::ZERO).unwrap_or(0);
    // The goal at the far side, in the middle.
    let far = Vec3::new(0.0, 0.0, lo.y);
    let (dist, _) = nav.dijkstra(start);
    let goal = (0..nav.nodes.len() as u32)
        .filter(|&k| dist[k as usize].is_finite() && k != start)
        .min_by(|&a, &c| nav.nodes[a as usize].distance(far).total_cmp(&nav.nodes[c as usize].distance(far)));
    let mut w = finish(b, nav, start, goal, summary, details);
    w.facing = Vec3::NEG_Z;
    w.max.y = w.max.y.max(build.top());
    w.build = build;
    w
}

/// Turned so its long side faces the start, more or less.
fn yaw(rng: &mut Rng) -> f32 {
    rand(rng, -0.4, 0.4)
}

/// A field of towers (and walls and pyramids) in rows ahead of the start.
pub fn towers(s: &TowerSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x70_3E25);
    let count = s.count.clamp(1, 40);
    let tall = s.height.clamp(2.0, 24.0);
    let long = s.brick.clamp(0.4, 2.0);
    // Rows across, further apart the taller they are (but some towers can
    // still bring others down).
    let across = ((count as f32 * 1.6).sqrt().ceil() as u32).clamp(1, count);
    let plot = (tall * 0.7).max(10.0) + long * 2.0;
    let mut build = Build::default();
    let mut blocked: Vec<Footprint> = Vec::new();
    let mut made = [0usize; 5];
    let mut left_out = 0;
    for k in 0..count {
        let (i, j) = (k % across, k / across);
        let jitter = Vec2::new(rand(&mut rng, -0.15, 0.15), rand(&mut rng, -0.15, 0.15)) * plot;
        let at = Vec3::new((i as f32 - (across as f32 - 1.0) * 0.5) * plot + jitter.x, 0.0, -(AHEAD + plot * (j as f32 + 0.5)) + jitter.y);
        let stuff = s.stuff.unwrap_or_else(|| Stuff::ALL[rng.below(Stuff::ALL.len())]);
        let size = long * rand(&mut rng, 0.75, 1.25);
        let high = tall * rand(&mut rng, 0.45, 1.0);
        let turn = yaw(&mut rng);
        let kind = rng.below(if s.walls { 5 } else { 3 });
        let piece = match kind {
            0 => {
                let block = size * 0.6;
                structures::stack(at, 1 + rng.below(2) as u32, (high / block).round().max(1.0) as u32, block, stuff, turn)
            }
            1 => structures::crisscross(at, (high / (size * 1.5 * 0.18)).round().max(1.0) as u32, size * 1.5, stuff, turn),
            2 => structures::brick_tower(at, 2 + rng.below(3) as u32, (high / structures::brick(size).y).round().max(1.0) as u32, size, stuff, turn),
            3 => {
                let courses = (high * 0.5 / structures::brick(size).y).round().max(1.0) as u32;
                structures::wall(at, 4 + rng.below(6) as u32, courses, size, stuff, turn)
            }
            _ => structures::pyramid(at, 3 + rng.below(4) as u32, size * 0.7, stuff, turn),
        };
        if build.pieces.len() + piece.pieces.len() > MOST {
            left_out += 1;
            continue;
        }
        made[kind] += 1;
        blocked.push(piece.footprint());
        build.add(piece);
    }
    let (lo, hi) = bounds(&blocked);
    let names = [("tower", "towers"), ("tower", "towers"), ("tower", "towers"), ("wall", "walls"), ("pyramid", "pyramids")];
    let mut parts: Vec<String> = Vec::new();
    let towers = made[0] + made[1] + made[2];
    for (n, (one, many)) in [(towers, names[0]), (made[3], names[3]), (made[4], names[4])] {
        if n > 0 {
            parts.push(plural(n, one, many));
        }
    }
    let summary = format!("{} · {} pieces", parts.join(", "), build.pieces.len());
    let mut details = format!("{} of {} pieces, up to {tall:.0} m", parts.join(", "), build.pieces.len());
    if left_out > 0 {
        details += &format!(" ({left_out} more would be over {MOST} pieces)");
    }
    Ok(ground(Builder::default(), lo, hi, &blocked, build, summary, details))
}

/// The ground under everything that stands on it (and the start), with a
/// margin all round.
fn bounds(blocked: &[Footprint]) -> (Vec2, Vec2) {
    let (mut lo, mut hi) = (Vec2::new(-AHEAD, -AHEAD), Vec2::new(AHEAD, 0.0));
    for (l, h) in blocked {
        (lo, hi) = (lo.min(*l), hi.max(*h));
    }
    (lo - MARGIN, hi + MARGIN)
}

/// A wedge of the world's from `lo` to `hi` (x and z) rising from the ground
/// at `hi.y`'s side to `height` at `lo.y`'s (away from the start): its slope,
/// sides and back.
fn ramp(b: &mut Builder, lo: Vec2, hi: Vec2, height: f32, color: LinearRgba) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let (foot0, foot1, top0, top1) = (p(lo.x, 0.0, hi.y), p(hi.x, 0.0, hi.y), p(lo.x, height, lo.y), p(hi.x, height, lo.y));
    let (back0, back1) = (p(lo.x, 0.0, lo.y), p(hi.x, 0.0, lo.y));
    b.poly(Mat::Stone, &[foot0, foot1, top1, top0], Vec3::new(0.0, 1.0, 1.0), color, Uv::World, true);
    b.poly(Mat::Stone, &[back0, top0, top1, back1], Vec3::NEG_Z, scale(color, 0.8), Uv::World, true);
    b.poly(Mat::Stone, &[foot0, top0, back0], Vec3::NEG_X, scale(color, 0.85), Uv::World, true);
    b.poly(Mat::Stone, &[foot1, back1, top1], Vec3::X, scale(color, 0.85), Uv::World, true);
}

/// A station for each thing worth testing, in two rows ahead of the start.
pub fn proving(s: &ProvingSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x9_0F1E);
    let mut b = Builder::default();
    let mut build = Build::default();
    let mut blocked: Vec<Footprint> = Vec::new();
    let concrete = srgb(0.72, 0.7, 0.66);
    // A station's pieces, what they stand on kept clear of the way.
    fn station(build: &mut Build, blocked: &mut Vec<Footprint>, piece: Build) {
        if !piece.pieces.is_empty() {
            blocked.push(piece.footprint());
        }
        build.add(piece);
    }
    let (near, far) = (-(AHEAD + 6.0), -(AHEAD + 30.0));

    // Front left: a pyramid of crates, a crate fewer each row up.
    let rows = s.rows.clamp(2, 14);
    station(&mut build, &mut blocked, structures::triangle(Vec3::new(-24.0, 0.0, near), rows, 1.0, Stuff::Crate, 0.0));

    // Front middle: a heap of crates, dropped as the world's made.
    let heap = s.heap.min(300);
    let drop = s.drop.clamp(0.0, 20.0);
    let dropped = structures::heap(Vec3::new(0.0, 0.0, near), heap, 1.0, drop, Stuff::Crate, &mut rng);
    station(&mut build, &mut blocked, dropped);

    // Front right: dominoes from near the start away, swinging side to
    // side.
    let dominoes = s.dominoes.min(150);
    let run = structures::dominoes(Vec3::new(22.0, 0.0, -(AHEAD - 6.0)), dominoes, Vec3::new(0.12, 1.0, 0.5), 0.55, 0.5, Stuff::Wood, 0.0);
    station(&mut build, &mut blocked, run);

    // Back left: a slope at 30°, a block of each stuff and things to roll
    // resting on it.
    let (slope, width, rise) = (30f32.to_radians(), 17.0, 4.5);
    let deep = rise / slope.tan();
    let (lo, hi) = (Vec2::new(-24.0 - width * 0.5, far - deep * 0.5), Vec2::new(-24.0 + width * 0.5, far + deep * 0.5));
    ramp(&mut b, lo, hi, rise, concrete);
    blocked.push((lo, hi));
    let up = Vec3::new(0.0, slope.cos(), slope.sin());
    let down = Vec3::new(0.0, -slope.sin(), slope.cos());
    let on = Vec3::new(-24.0, rise * 0.55, hi.y - deep * 0.55);
    let mut things: Vec<(Shape, Stuff)> = Stuff::ALL.iter().map(|s| (Shape::Box(Vec3::splat(0.8)), *s)).collect();
    let rolling = [(Shape::Ball(0.4), Stuff::Rubber), (Shape::Ball(0.4), Stuff::Steel), (Shape::Cylinder(0.4, 0.9), Stuff::Wood)];
    things.extend(rolling.into_iter().chain([(Shape::Capsule(0.3, 0.8), Stuff::Stone)]));
    station(&mut build, &mut Vec::new(), structures::on_slope(on, up, down, &things, 1.45));

    // Back middle: two plinths with a bridge of planks between them, and a
    // way up onto each.
    let (gap, plinth, high) = (12.0, 4.0, 3.0);
    for side in [-1.0f32, 1.0] {
        let x0 = side * gap * 0.5;
        let x1 = side * (gap * 0.5 + plinth);
        let (l, h) = (Vec2::new(x0.min(x1), far - 2.0), Vec2::new(x0.max(x1), far + 2.0));
        b.obox(Mat::Stone, Vec3::new((x0 + x1) * 0.5, high * 0.5, far), Vec3::X * plinth * 0.5, Vec3::Y * high * 0.5, Vec3::Z * 2.0, concrete, true);
        // The way up: a slope from the outer side.
        let (o0, o1) = (x1, x1 + side * 8.0);
        let q = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (fa, fb, ta, tb) = (q(o1, 0.0, far - 1.5), q(o1, 0.0, far + 1.5), q(o0, high, far - 1.5), q(o0, high, far + 1.5));
        b.poly(Mat::Stone, &[fa, fb, tb, ta], Vec3::new(side, 1.0, 0.0), scale(concrete, 0.95), Uv::World, true);
        b.poly(Mat::Stone, &[fa, ta, q(o0, 0.0, far - 1.5)], Vec3::NEG_Z, scale(concrete, 0.85), Uv::World, true);
        b.poly(Mat::Stone, &[fb, q(o0, 0.0, far + 1.5), tb], Vec3::Z, scale(concrete, 0.85), Uv::World, true);
        blocked.push((l.min(Vec2::new(o0.min(o1), far - 1.5)), h.max(Vec2::new(o0.max(o1), far + 1.5))));
    }
    let span = structures::bridge(Vec3::new(-gap * 0.5, high, far), Vec3::new(gap * 0.5, high, far), 10, 1.6, 0.12, Stuff::Wood);
    station(&mut build, &mut blocked, span);

    // Back right: a frame with balls hanging from it in a row, touching.
    let (balls, radius, beam) = (6, 0.35, 5.0);
    let half = balls as f32 * radius + 1.0;
    let timber = srgb(0.55, 0.42, 0.3);
    for side in [-1.0f32, 1.0] {
        let post = Vec3::new(24.0 + side * half, beam * 0.5, far);
        b.obox(Mat::Planks, post, Vec3::X * 0.15, Vec3::Y * beam * 0.5, Vec3::Z * 0.15, timber, true);
    }
    b.obox(Mat::Planks, Vec3::new(24.0, beam + 0.15, far), Vec3::X * (half + 0.15), Vec3::Y * 0.15, Vec3::Z * 0.15, timber, true);
    blocked.push((Vec2::new(24.0 - half - 0.2, far - 0.6), Vec2::new(24.0 + half + 0.2, far + 0.6)));
    station(&mut build, &mut Vec::new(), structures::pendulums(Vec3::new(24.0, beam, far), Vec3::X, balls, radius, 2.6, Stuff::Steel));

    let (lo, hi) = bounds(&blocked);
    let summary = format!("6 stations · {} pieces", build.pieces.len());
    let details = format!(
        "a pyramid of {} crates, a heap of {heap} dropped from {drop:.0} m, {}, a slope of {} things, a bridge of 10 planks, {balls} balls on ropes",
        rows * (rows + 1) / 2,
        plural(dominoes as usize, "domino", "dominoes"),
        things.len(),
    );
    Ok(ground(b, lo, hi, &blocked, build, summary, details))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{End, JointSettings, Physics};
    use rapier3d::prelude::RigidBodyHandle;

    /// The world's own props made in a simulation of it, as the game makes
    /// them (before its ground, which is made off to the side): their bodies.
    fn simulate(w: &World) -> (Physics, Vec<RigidBodyHandle>) {
        let mut physics = Physics::new();
        let bodies: Vec<RigidBodyHandle> = w.build.pieces.iter().map(|p| physics.add_built(p.shape, p.stuff, p.pos, p.rot, p.asleep)).collect();
        for l in &w.build.links {
            let end = |t: structures::Tie| End { body: t.piece.map_or(physics.ground, |k| bodies[k]), point: t.point, normal: t.normal };
            let (a, b) = (end(l.a), end(l.b));
            physics.join_built(l.kind, a, b, &JointSettings::default()).expect("joined");
        }
        physics.set_world(&w.collision);
        physics.settle();
        (physics, bodies)
    }

    fn run(physics: &mut Physics, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            physics.step(1.0 / 60.0);
        }
    }

    fn at(physics: &Physics, h: RigidBodyHandle) -> Vec3 {
        physics.pose(h).map_or(Vec3::NAN, |p| p.0)
    }

    #[test]
    fn towers_stand_asleep_until_knocked_down() {
        let ice = TowerSettings { count: 6, height: 14.0, brick: 0.6, stuff: Some(Stuff::Ice), walls: false };
        for (seed, s) in [(1, TowerSettings::default()), (2, ice)] {
            let w = towers(&s, seed).expect("made");
            let (mut physics, bodies) = simulate(&w);
            assert!(w.build.pieces.iter().all(|p| p.asleep) && !w.build.pieces.is_empty());
            run(&mut physics, 4.0);
            // Untouched, every piece is where it was put (but for the
            // centimetre or so it came down as it settled), asleep.
            assert_eq!(physics.world.islands.num_active_bodies(), 0, "seed {seed}");
            for (k, (p, h)) in w.build.pieces.iter().zip(&bodies).enumerate() {
                let b = &physics.world.bodies[*h];
                assert!(b.is_sleeping() && at(&physics, *h).distance(p.pos) < 0.03, "seed {seed}: piece {k} at {} from {}", at(&physics, *h), p.pos);
            }
            // The bottom third of the tallest blown out sideways: its top
            // comes down, and only it (and what it falls on) wakes. (Not so
            // with towers of ice: what flies off one brings the others down.)
            let top = (0..bodies.len()).max_by(|a, b| w.build.pieces[*a].pos.y.total_cmp(&w.build.pieces[*b].pos.y)).unwrap();
            let (tower, high) = (w.build.pieces[top].pos, w.build.pieces[top].pos.y);
            let near = |p: Vec3| Vec2::new(p.x - tower.x, p.z - tower.z).length() < 4.0;
            for (k, p) in w.build.pieces.iter().enumerate().filter(|(_, p)| near(p.pos) && p.pos.y < high / 3.0) {
                let m = physics.world.bodies[bodies[k]].mass().max(1.0);
                physics.kick(bodies[k], p.pos, Vec3::X * m * 10.0);
            }
            run(&mut physics, 5.0);
            let fell = high - at(&physics, bodies[top]).y;
            assert!(fell > 1.0, "seed {seed}: the top of the tallest only came down {fell} m");
            let (awake, asleep) = physics.awake();
            assert!(s.stuff == Some(Stuff::Ice) || asleep > bodies.len() / 2, "seed {seed}: {awake} awake, {asleep} asleep");
        }
    }

    #[test]
    fn the_proving_ground_stands_ready_and_its_tests_go_as_they_should() {
        let w = proving(&ProvingSettings::default(), 5).expect("made");
        let (mut physics, bodies) = simulate(&w);
        let pieces = &w.build.pieces;
        run(&mut physics, 6.0);
        // What's built to stand is where it was put, asleep; the heap has
        // landed (none fell through the ground or rolled off far).
        for (k, (p, h)) in pieces.iter().zip(&bodies).enumerate() {
            let now = at(&physics, *h);
            if p.asleep {
                // (What's on the slope a few centimetres down it.)
                assert!(physics.world.bodies[*h].is_sleeping() && now.distance(p.pos) < 0.06, "piece {k} at {now} from {}", p.pos);
            } else {
                let near = Vec2::new(now.x - p.pos.x, now.z - p.pos.z).length() < 12.0;
                assert!(now.y > 0.0 && now.y < 6.0 && near, "heap crate {k} at {now} from {}", p.pos);
            }
        }
        // Everything woken: ice and steel slide down the slope, the rest of
        // the blocks hold; the balls and the wheel roll off it.
        physics.rouse(true);
        run(&mut physics, 3.0);
        for (k, p) in pieces.iter().enumerate().filter(|(_, p)| p.pos.y > 1.0 && p.pos.x < -10.0 && p.pos.z < -30.0) {
            let moved = at(&physics, bodies[k]).distance(p.pos);
            let goes = matches!(p.shape, Shape::Ball(_) | Shape::Cylinder(..) | Shape::Capsule(..)) || matches!(p.stuff, Stuff::Ice | Stuff::Steel);
            assert!(if goes { moved > 1.0 } else { moved < 0.1 }, "{:?} {:?} on the slope moved {moved} m", p.stuff, p.shape);
        }
        // The first domino knocked over away from the start knocks over
        // the last.
        let dominoes: Vec<usize> = (0..pieces.len()).filter(|k| matches!(pieces[*k].shape, Shape::Box(s) if s.y == 1.0 && s.z < 0.2)).collect();
        assert_eq!(dominoes.len(), 40);
        let first = pieces[dominoes[0]];
        let m = physics.world.bodies[bodies[dominoes[0]]].mass();
        physics.kick(bodies[dominoes[0]], first.pos + Vec3::Y * 0.45, first.rot * Vec3::NEG_Z * m * 3.0);
        run(&mut physics, 12.0);
        let last = bodies[*dominoes.last().unwrap()];
        let up = physics.pose(last).unwrap().1 * Vec3::Y;
        assert!(up.y < 0.7, "the last domino's still up ({up})");
    }
}





