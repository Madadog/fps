//! Ways round what's in the way, on foot. The creatures' routes
//! (`procedural::NavGraph`, or a maze's cells) know the world as it was
//! made, and only as finely as their nodes lie: a wall put up since, a
//! structure the graph's edges run past, a vehicle parked across the way
//! or anything between one standing off the graph and its first node isn't
//! in them. [`round`] finds the way round such a thing where it stands: a
//! search over the ground about it, in squares [`CELL`] across, each found
//! by a ray down from the one it's come to from (so up slopes and steps
//! and down drops no deeper than a creature walks off), from where one
//! stands to where it's going, as short as it finds within [`MOST`]
//! squares and [`REACH`] of where it began; then pulled straight wherever
//! there's room to walk the straight way.
//!
//! Only where down is the same everywhere (a world of planetoids has none
//! of this), and only so many a frame ([`allow`], [`allowed`]): a search
//! is a few thousand rays.

use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::player::{GROUND_Y, HALF, RADIUS};
use crate::procedural::body::SAFE_DROP;

/// How big the squares searched are (m).
pub const CELL: f32 = 1.0;
/// How many squares a search may come to, and how far from where it began
/// (m) it looks.
const MOST: usize = 5000;
pub const REACH: f32 = 70.0;
/// How much the way still to go counts over the way come (above 1, it
/// looks towards where it's going first: fewer squares, a way a little
/// longer than the shortest).
const EAGER: f32 = 1.6;
/// The most up for each metre across that's walked up as a slope (as steep
/// as [`GROUND_Y`] has it), the highest step that's jumped onto, and the
/// highest walked onto without jumping (m).
const SLOPE: f32 = 1.75;
const HOP: f32 = 1.0;
const STEP: f32 = 0.3;
/// How high over the ground the rays are that tell what's in the way of a
/// body's middle, and of its knees (m).
const MIDDLE: f32 = HALF + RADIUS;
const KNEE: f32 = 0.4;
/// And how high over it the ray that tells a slope from a step up (m).
const SHIN: f32 = 0.15;

thread_local! {
    /// How many searches may still be made on this thread ([`allow`]): any
    /// number, but while a frame's thinking counts them. (The thread's own:
    /// a frame's thinking is one system's run, all on one thread, and what
    /// another thread thinks meanwhile, as another test's creatures do,
    /// isn't that frame's.)
    static LEFT: Cell<i32> = const { Cell::new(i32::MAX) };
}

/// A frame's thinking: `n` searches may be made in it, on this thread, for
/// as long as what's returned is kept; after that any number again.
pub fn allow(n: i32) -> Counted {
    LEFT.set(n);
    Counted
}

/// The count [`allow`] began, which ends with it.
#[must_use]
pub struct Counted;

impl Drop for Counted {
    fn drop(&mut self) {
        LEFT.set(i32::MAX);
    }
}

/// Whether a search may be made now; it counts as made.
pub fn allowed() -> bool {
    let left = LEFT.get();
    if left == i32::MAX {
        return true;
    }
    if left > 0 {
        LEFT.set(left - 1);
    }
    left > 0
}

/// A square come to: the ground's height there, how far it's come, and the
/// square it came from.
#[derive(Clone, Copy)]
struct Square {
    ground: f32,
    come: f32,
    from: (i32, i32),
    done: bool,
}

/// One waiting to be looked on from: the nearest to there by its reckoning
/// first.
struct Waiting(f32, (i32, i32));

impl PartialEq for Waiting {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for Waiting {}
impl PartialOrd for Waiting {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Waiting {
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.total_cmp(&self.0)
    }
}

/// Who's walking: how wide (m), and whether it jumps what's low.
#[derive(Clone, Copy)]
pub struct Walker {
    pub girth: f32,
    pub jumps: bool,
}

fn middle((i, j): (i32, i32), ground: f32) -> Vec3 {
    Vec3::new((i as f32 + 0.5) * CELL, ground, (j as f32 + 0.5) * CELL)
}

/// The ground at `p` (x and z), come to from ground at `from`: the first
/// that can be stood on under as high as could be climbed to from there
/// over `run` m, no further down than is walked off.
fn ground(world: &mut CollisionWorld, p: Vec3, from: f32, run: f32) -> Option<f32> {
    let (top, bottom) = (from + (SLOPE * run).max(HOP) + 0.1, from - SAFE_DROP);
    let hit = world.ray(Vec3::new(p.x, top, p.z), Vec3::new(p.x, bottom, p.z))?;
    (hit.normal.y > GROUND_Y).then_some(top + (bottom - top) * hit.t)
}

/// Whether `who` walks straight from `a` to `b` (points on the ground a
/// square or so apart): nothing in the way of its middle, the rise one
/// it walks up, steps onto or jumps onto, the drop one it walks off.
fn step(world: &mut CollisionWorld, who: Walker, a: Vec3, b: Vec3) -> bool {
    let run = Vec2::new(b.x - a.x, b.z - a.z).length();
    let rise = b.y - a.y;
    if rise > SLOPE * run + 0.1 {
        return false;
    }
    // (Down off a ledge: out level over its edge, the ray down having found
    // the way down from there.)
    let over = Vec3::new(b.x, a.y.max(b.y), b.z);
    if !world.clear(a + Vec3::Y * MIDDLE, over + Vec3::Y * MIDDLE) {
        return false;
    }
    // (A rise it isn't over at a step or a jump is a slope only with
    // nothing in the way of its knees: else it's the side of something.)
    let onto = if who.jumps { HOP } else { STEP };
    // (And level ground with something low across it, a rail, stops what
    // doesn't jump.)
    if rise > onto {
        return world.clear(a + Vec3::Y * SHIN, b + Vec3::Y * SHIN);
    }
    rise < -onto || who.jumps || world.clear(a + Vec3::Y * KNEE, b + Vec3::Y * KNEE)
}

/// Room for `who` to stand at `p` (on the ground): nothing within half its
/// width of its middle, either way along x or z.
fn room(world: &mut CollisionWorld, who: Walker, p: Vec3) -> bool {
    let m = p + Vec3::Y * MIDDLE;
    let r = who.girth * 0.5 + 0.05;
    [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].into_iter().all(|d| world.clear(m, m + d * r))
}

/// Whether `who` walks the straight way from `a` to `b` (on the ground,
/// any way apart): its middle and both its sides clear all the way, and
/// ground under it every metre, near the straight line between the two.
fn straight(world: &mut CollisionWorld, who: Walker, a: Vec3, b: Vec3) -> bool {
    let flat = Vec2::new(b.x - a.x, b.z - a.z);
    let run = flat.length();
    if run < 1e-3 {
        return true;
    }
    let side = Vec3::new(-flat.y, 0.0, flat.x) / run * (who.girth * 0.5 + 0.05);
    let up = Vec3::Y * MIDDLE;
    if [Vec3::ZERO, side, -side].into_iter().any(|s| !world.clear(a + up + s, b + up + s)) {
        return false;
    }
    let n = run.ceil() as usize;
    let mut last = a.y;
    (1..n).all(|k| {
        let p = a.lerp(b, k as f32 / n as f32);
        let found = world.ray(p + Vec3::Y * 0.8, p - Vec3::Y * 0.8).filter(|h| h.normal.y > GROUND_Y).map(|h| p.y + 0.8 - 1.6 * h.t);
        found.is_some_and(|y| {
            let even = (y - last).abs() <= STEP;
            last = y;
            even
        })
    })
}

/// The way on foot for `who` from `from` to `to` (both a body's middle, or
/// thereabouts: `to` within 2.5 m of the ground it's over) round what's
/// solid between: the points to go by, each a body's middle over the
/// ground, the last of them at `to` (as near as a square is). None if
/// there's no way found (none there, or none short enough to find); if
/// `nearly`, the way to the nearest it got to there instead, if that's a
/// good deal nearer than `from` is.
pub fn round(world: &mut CollisionWorld, who: Walker, from: Vec3, to: Vec3, nearly: bool) -> Option<Vec<Vec3>> {
    let square = |p: Vec3| ((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32);
    let feet = from.y - MIDDLE;
    let start_ground = ground(world, from, feet + 0.3 - HOP, 0.0).unwrap_or(feet);
    let start = Vec3::new(from.x, start_ground, from.z);
    let goal = square(to);
    let left = |p: Vec3| Vec2::new(to.x - p.x, to.z - p.z).length();
    let there = |c: (i32, i32), g: f32| c == goal && (to.y - g) > -1.0 && (to.y - g) < 2.5;

    // (The start is where it stands, not its square's middle, which may be
    // in the wall it's up against: a square of its own, off the grid.)
    const START: (i32, i32) = (i32::MIN, i32::MIN);
    let mut squares: HashMap<(i32, i32), Square> = HashMap::new();
    let mut waiting = BinaryHeap::new();
    squares.insert(START, Square { ground: start_ground, come: 0.0, from: START, done: false });
    waiting.push(Waiting(left(start) * EAGER, START));
    let (mut best, mut found) = ((left(start), START), None);
    let mut looked = 0;
    while let Some(Waiting(_, c)) = waiting.pop() {
        let Some(sq) = squares.get_mut(&c) else { continue };
        if std::mem::replace(&mut sq.done, true) {
            continue;
        }
        let sq = *sq;
        let at = if c == START { start } else { middle(c, sq.ground) };
        if c != START && there(c, sq.ground) {
            found = Some(c);
            break;
        }
        if c != START && left(at) < best.0 {
            best = (left(at), c);
        }
        looked += 1;
        if looked > MOST {
            break;
        }
        let (ci, cj) = if c == START { square(start) } else { c };
        let about: &[(i32, i32)] = if c == START {
            &[(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)]
        } else {
            &[(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)]
        };
        for &(di, dj) in about {
            let n = (ci + di, cj + dj);
            let flat = middle(n, 0.0);
            let run = Vec2::new(flat.x - at.x, flat.z - at.z).length();
            if run < 0.05 || Vec2::new(flat.x - from.x, flat.z - from.z).length() > REACH {
                continue;
            }
            let known = squares.get(&n).copied();
            if known.is_some_and(|k| k.done || k.come <= sq.come + run) {
                continue;
            }
            let g = match known {
                Some(k) => k.ground,
                None => match ground(world, flat, sq.ground, run) {
                    Some(g) if room(world, who, middle(n, g)) || there(n, g) => g,
                    _ => continue,
                },
            };
            let p = middle(n, g);
            if g - sq.ground < -SAFE_DROP || !step(world, who, at, p) {
                continue;
            }
            // (Not cutting a corner: across a diagonal, both the squares
            // beside the way stood on too, about as high.)
            if c != START && di != 0 && dj != 0 {
                let beside = |world: &mut CollisionWorld, squares: &HashMap<(i32, i32), Square>, s: (i32, i32)| {
                    let g = squares.get(&s).map(|k| k.ground).or_else(|| ground(world, middle(s, 0.0), sq.ground, CELL));
                    g.is_some_and(|g| (g - sq.ground).abs() <= SLOPE * CELL && step(world, who, at, middle(s, g)))
                };
                if !beside(world, &squares, (ci + di, cj)) || !beside(world, &squares, (ci, cj + dj)) {
                    continue;
                }
            }
            let come = sq.come + (p - at).length();
            squares.insert(n, Square { ground: g, come, from: c, done: false });
            waiting.push(Waiting(come + left(p) * EAGER, n));
        }
    }
    let end = match found {
        Some(c) => c,
        None if nearly && best.1 != START && best.0 < left(start) - 3.0 => best.1,
        None => return None,
    };
    // Back along where each was come to from, then pulled straight: from
    // each point kept, on to the last that's walked straight to.
    let mut way = vec![];
    let mut c = end;
    while c != START {
        let sq = squares[&c];
        way.push(middle(c, sq.ground));
        c = sq.from;
    }
    way.push(start);
    way.reverse();
    let mut kept = vec![];
    let mut k = 0;
    while k + 1 < way.len() {
        let mut next = k + 1;
        while next + 1 < way.len() && straight(world, who, way[k], way[next + 1]) {
            next += 1;
        }
        kept.push(way[next] + Vec3::Y * MIDDLE);
        k = next;
    }
    Some(kept)
}

/// Whether something solid stands in `who`'s way, going from `from` (its
/// body's middle) straight towards `to`, within `reach` m: something too
/// steep to walk up, as high as its middle, with nothing as near where
/// it's going as that.
pub fn walled(world: &mut CollisionWorld, from: Vec3, to: Vec3, reach: f32) -> bool {
    let flat = Vec3::new(to.x - from.x, 0.0, to.z - from.z);
    let run = flat.length();
    if run < 0.8 {
        return false;
    }
    let far = run.min(reach);
    // (Along the ground's own slope towards there, no steeper than is
    // walked: level, it would run into every hillside.)
    // (Somewhere a little lower is as likely a point on the ground it stands
    // on as anything below it: level.)
    let dy = to.y - from.y;
    let rise = if (-1.2..0.0).contains(&dy) { 0.0 } else { (dy / run).clamp(-1.0, 1.0) };
    let end = from + (flat / run + Vec3::Y * rise) * far;
    world.ray(from, end).is_some_and(|h| h.normal.y.abs() < GROUND_Y && h.t * far < run - 0.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A floor 80 m square about the origin, and walls on it: each from a
    /// to b (x, z), 4 m high, 0.5 m thick.
    fn yard(walls: &[(Vec2, Vec2)]) -> CollisionWorld {
        let mut tris = vec![];
        let quad = |tris: &mut Vec<[Vec3; 3]>, p: [Vec3; 4]| {
            tris.push([p[0], p[1], p[2]]);
            tris.push([p[0], p[2], p[3]]);
        };
        let f = 40.0;
        quad(&mut tris, [Vec3::new(-f, 0.0, -f), Vec3::new(-f, 0.0, f), Vec3::new(f, 0.0, f), Vec3::new(f, 0.0, -f)]);
        for (a, b) in walls {
            let along = (*b - *a).normalize();
            let side = along.perp() * 0.25;
            let c = [*a - side, *b - side, *b + side, *a + side].map(|p| Vec3::new(p.x, 0.0, p.y));
            for k in 0..4 {
                let (p, q) = (c[k], c[(k + 1) % 4]);
                quad(&mut tris, [p, q, q + Vec3::Y * 4.0, p + Vec3::Y * 4.0]);
            }
            quad(&mut tris, c.map(|p| p + Vec3::Y * 4.0));
        }
        CollisionWorld::new(tris, 4.0)
    }

    const WHO: Walker = Walker { girth: 0.6, jumps: true };

    fn length(from: Vec3, way: &[Vec3]) -> f32 {
        std::iter::once(from).chain(way.iter().copied()).collect::<Vec<_>>().windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    #[test]
    fn the_way_round_a_wall_goes_by_its_end_and_is_walked_all_along() {
        let mut world = yard(&[(Vec2::new(-10.0, 0.0), Vec2::new(6.0, 0.0))]);
        let (from, to) = (Vec3::new(0.3, MIDDLE, -1.0), Vec3::new(0.0, MIDDLE, 8.0));
        assert!(walled(&mut world, from, to, 6.0));
        let way = round(&mut world, WHO, from, to, false).expect("a way round");
        assert!(way.last().unwrap().distance(to) < 1.5, "{way:?}");
        // By the nearer end (6 m off, not 10), a little longer than the
        // shortest way there is, and in few points.
        let shortest = Vec2::new(5.7, 1.0).length() + Vec2::new(6.0, 8.0).length();
        assert!(length(from, &way) < shortest * 1.25, "{} against {shortest}: {way:?}", length(from, &way));
        assert!(way.iter().any(|p| p.x > 6.0) && way.len() <= 6, "{way:?}");
        // Each leg clear at its middle.
        let all: Vec<Vec3> = std::iter::once(from).chain(way.iter().copied()).collect();
        for w in all.windows(2) {
            assert!(world.clear(w[0], w[1]), "{w:?}");
        }
        // Nothing in the way: nothing to go round.
        assert!(!walled(&mut world, from, Vec3::new(8.0, MIDDLE, -1.0), 6.0));
    }

    #[test]
    fn into_a_walled_yard_by_its_gate_and_nowhere_with_none() {
        let s = 8.0;
        let mut walls = vec![
            (Vec2::new(-s, -s), Vec2::new(s, -s)),
            (Vec2::new(-s, -s), Vec2::new(-s, s)),
            (Vec2::new(s, -s), Vec2::new(s, s)),
            (Vec2::new(-s, s), Vec2::new(-2.0, s)),
            (Vec2::new(2.0, s), Vec2::new(s, s)),
        ];
        let (from, to) = (Vec3::new(0.2, MIDDLE, -12.0), Vec3::new(0.0, MIDDLE, 0.0));
        let mut world = yard(&walls);
        let way = round(&mut world, WHO, from, to, false).expect("a way in");
        assert!(way.iter().any(|p| p.z > s && p.x.abs() < 2.0), "not by the gate: {way:?}");
        // The gate walled up: no way, and none nearly there either (the
        // nearest it gets is no nearer than a few metres).
        walls.push((Vec2::new(-2.0, s), Vec2::new(2.0, s)));
        let mut world = yard(&walls);
        assert!(round(&mut world, WHO, from, to, false).is_none());
        // From further off, nearly there is the wall's foot.
        let far = Vec3::new(0.2, MIDDLE, -30.0);
        let way = round(&mut world, WHO, far, to, true).expect("nearly");
        assert!(way.last().unwrap().z < -s && way.last().unwrap().z > -s - 2.5, "{way:?}");
    }

    /// A frame's count is of the searches made in that frame's thinking, on
    /// its thread, and ends with it. (It was the whole program's and never
    /// ended: whatever asked after a frame had been thought through, or on
    /// another thread during one, was held to what that frame had left.)
    #[test]
    fn a_frames_count_of_searches_is_its_threads_own_and_ends_with_it() {
        assert!((0..5).all(|_| allowed()), "no one counting");
        let frame = allow(2);
        assert!(std::thread::spawn(|| (0..5).all(|_| allowed())).join().unwrap(), "another thread's held to this one's");
        assert_eq!([allowed(), allowed(), allowed(), allowed()], [true, true, false, false]);
        drop(frame);
        assert!((0..5).all(|_| allowed()), "still counting after the frame");
    }

    #[test]
    fn a_step_too_high_is_gone_round_and_a_low_one_over() {
        // A block 2.5 m square in the way: 0.6 m high it's hopped onto, 2 m
        // high gone round.
        for (high, over) in [(0.6, true), (2.0, false)] {
            let mut world = yard(&[]);
            let c = [Vec3::new(-1.25, 0.0, 2.2), Vec3::new(-1.25, 0.0, 4.8), Vec3::new(1.25, 0.0, 4.8), Vec3::new(1.25, 0.0, 2.2)];
            let mut tris = vec![];
            for k in 0..4 {
                let (p, q) = (c[k], c[(k + 1) % 4]);
                tris.push([p, q, q + Vec3::Y * high]);
                tris.push([p, q + Vec3::Y * high, p + Vec3::Y * high]);
            }
            let top = c.map(|p| p + Vec3::Y * high);
            tris.push([top[0], top[1], top[2]]);
            tris.push([top[0], top[2], top[3]]);
            world.add_triangles(&tris, 0);
            let (from, to) = (Vec3::new(0.0, MIDDLE, 0.0), Vec3::new(0.0, MIDDLE, 8.0));
            let way = round(&mut world, WHO, from, to, false).expect("a way");
            let went_over = way.iter().all(|p| p.x.abs() < 1.25);
            assert_eq!(went_over, over, "{high} m: {way:?}");
            // One that doesn't jump goes round either.
            let way = round(&mut world, Walker { jumps: false, ..WHO }, from, to, false).expect("a way");
            assert!(way.iter().any(|p| p.x.abs() > 1.25), "{high} m, no jumping: {way:?}");
        }
    }
}
