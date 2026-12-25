//! Taking bites out of a world (the game's `destruction`, and the spawn
//! menu's "Cut"): a crater blown in the ground, a hole through a wall, a
//! doorway cut in one, and whatever's left hanging in the air by it found.
//!
//! The world is only surfaces: triangles that face open space, closed round
//! whatever's solid. Taking what's in a ball of them away leaves a hole
//! into nothing, the backs of the far side's faces (which aren't drawn) to
//! be seen through it. So what's taken out here is a solid, a convex one
//! with flat sides (a [`Bite`]), and it's done in two halves:
//!
//! - Each triangle that reaches into the bite is cut along where the bite's
//!   sides cross it, just there, and what's inside goes ([`bitten`]). What's
//!   left of it is cut up in as few triangles as its outline takes. Two
//!   triangles side by side are cut at the same point of the edge they
//!   share, to the bit, so no gap opens between them.
//! - The bite's own sides, wherever they pass through what was solid, are
//!   the new surface there, facing into the bite ([`insides`]): the
//!   crater's bowl, the edges of the hole through a wall. Which parts of a
//!   side those are is found by the outlines the cut triangles left on it:
//!   the side is divided along them, and each part is solid or not by how
//!   many surfaces are crossed on the way to it from a point of the bite
//!   that's known to be in the open. That needs nothing but the triangles
//!   the bite reached, whatever the rest of the world is like, and does no
//!   worse than a small mistake where a world's surfaces aren't quite
//!   closed or lie through one another.
//!
//! What's solid may be several things at once (the world's own, pieces put
//! up, buildings), one through another. Each triangle says whose it is, and
//! each part of the new surface goes to one of those it's inside.
//!
//! The bites blasts make are lumps with some twenty corners, a little out
//! of true each time ([`Bite::blast`]): wide and shallow in the ground, so
//! they can be walked out of; as deep as they're wide in a wall. No two are
//! alike, which is as well: a side that lay just along a surface already
//! there (the last bite's, taken again) would be neither through it nor
//! clear of it.
//!
//! What a bite leaves hanging is found by going from triangle to triangle
//! that touch, from those round the bite outwards ([`adrift`]): away to the
//! farthest first, so that for what's part of the ground, which is nearly
//! everything, it's soon seen to go on.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

use bevy_math::{DVec2, DVec3, Quat, Vec3};

use crate::build::MeshBuf;
use crate::collision::closest_segment_triangle;

/// One of a bite's sides: the way it faces (out of the bite), how far
/// along that it is, and its corners, counterclockwise from outside.
#[derive(Clone, Debug)]
struct Side {
    normal: DVec3,
    off: f64,
    corners: Vec<DVec3>,
}

impl Side {
    /// The side through three of its corners or more; none, if they've no
    /// area to speak of.
    fn through(corners: Vec<DVec3>) -> Option<Side> {
        let mut n = DVec3::ZERO;
        for k in 1..corners.len().saturating_sub(1) {
            n += (corners[k] - corners[0]).cross(corners[k + 1] - corners[0]);
        }
        let normal = (n.length() > 1e-7).then(|| n.normalize())?;
        let off = corners.iter().map(|c| c.dot(normal)).sum::<f64>() / corners.len() as f64;
        Some(Side { normal, off, corners })
    }

    /// How far `p` is out past it (below zero: on the bite's side of it).
    fn past(&self, p: DVec3) -> f64 {
        p.dot(self.normal) - self.off
    }
}

/// A convex solid with flat sides, to be taken out of the world.
#[derive(Clone, Debug)]
pub struct Bite {
    /// About where its middle is: for one a blast made, on the surface it
    /// was made in.
    pub at: Vec3,
    sides: Vec<Side>,
    pub lo: Vec3,
    pub hi: Vec3,
}

/// A small run of numbers from 0 to 1, the same ones for the same `seed`.
fn numbers(seed: u64) -> impl FnMut() -> f32 {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
    move || {
        state ^= state >> 29;
        state = state.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        state ^= state >> 32;
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        (state >> 40) as f32 / (1u64 << 24) as f32
    }
}

impl Bite {
    /// The least solid that holds all of `points`. None if they're all but
    /// flat.
    fn round(at: Vec3, points: &[Vec3]) -> Option<Bite> {
        // (About its middle, where numbers are finer.)
        let near: Vec<parry3d::math::Vector3> = points.iter().map(|p| (*p - at).to_array().into()).collect();
        let (corners, faces) = parry3d::transformation::try_convex_hull(&near).ok()?;
        let corner = |i: u32| {
            let c: [f32; 3] = corners[i as usize].into();
            (Vec3::from_array(c) + at).as_dvec3()
        };
        let sides = faces.iter().filter_map(|f| Side::through(f.map(corner).to_vec())).collect();
        Bite::of(at, sides)
    }

    fn of(at: Vec3, sides: Vec<Side>) -> Option<Bite> {
        if sides.len() < 4 || sides.len() > MOST {
            return None;
        }
        let corners = sides.iter().flat_map(|s| &s.corners).map(|c| c.as_vec3());
        let (lo, hi) = corners.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        Some(Bite { at, sides, lo, hi })
    }

    /// What a blast at `at` on a surface that faces `up` takes out of it: a
    /// lump `radius` round at the surface, `deep` times that down into it,
    /// and domed over it (what stands there goes with it). A little out of
    /// true, as `seed` has it.
    pub fn blast(at: Vec3, up: Vec3, radius: f32, deep: f32, seed: u64) -> Option<Bite> {
        let mut rand = numbers(seed);
        let across = up.any_orthonormal_vector();
        let along = up.cross(across);
        // (Rings of corners, from the top down: how many, how wide, how
        // high; of the radius, and below the surface, of the depth.)
        const RINGS: [(usize, f32, f32); 5] = [(1, 0.0, 0.85), (4, 0.72, 0.6), (8, 1.0, 0.04), (5, 0.66, -0.62), (3, 0.26, -1.0)];
        let mut points = Vec::new();
        for (n, wide, high) in RINGS {
            let turn = rand();
            for k in 0..n {
                let a = (k as f32 + turn + 0.35 * (rand() - 0.5)) / n as f32 * std::f32::consts::TAU;
                let r = radius * wide * (0.9 + 0.2 * rand());
                let h = radius * high * (0.92 + 0.16 * rand()) * if high < 0.0 { deep } else { 1.0 };
                points.push(at + (across * a.cos() + along * a.sin()) * r + up * h);
            }
        }
        Bite::round(at, &points)
    }

    /// A ball of `radius` about `at` (as near as fifty flat sides or so
    /// come to one).
    pub fn ball(at: Vec3, radius: f32, seed: u64) -> Option<Bite> {
        let mut rand = numbers(seed);
        const CORNERS: usize = 32;
        let (turn, tilt) = (rand() * std::f32::consts::TAU, Quat::from_rotation_x(rand()) * Quat::from_rotation_z(rand()));
        // (Spread evenly over it, along a spiral from its top to its foot.)
        let points: Vec<Vec3> = (0..CORNERS)
            .map(|k| {
                let y = 1.0 - (2 * k + 1) as f32 / CORNERS as f32;
                let (a, r) = (turn + k as f32 * 2.399_963_1, (1.0 - y * y).sqrt());
                at + tilt * Vec3::new(a.cos() * r, y, a.sin() * r) * radius * 1.03
            })
            .collect();
        Bite::round(at, &points)
    }

    /// A block about `at`, turned as `rot` says, reaching `half` along each
    /// of its axes.
    pub fn block(at: Vec3, rot: Quat, half: Vec3) -> Option<Bite> {
        let corner = |k: usize| (at + rot * (half * Vec3::new([-1.0, 1.0][k & 1], [-1.0, 1.0][(k >> 1) & 1], [-1.0, 1.0][k >> 2]))).as_dvec3();
        const FACES: [[usize; 4]; 6] = [[1, 3, 7, 5], [0, 4, 6, 2], [2, 6, 7, 3], [0, 1, 5, 4], [4, 5, 7, 6], [0, 2, 3, 1]];
        let sides = FACES.iter().filter_map(|f| Side::through(f.iter().map(|k| corner(*k)).collect())).collect();
        Bite::of(at, sides).filter(|b| b.sides.len() == 6)
    }

    /// A round shaft about `at`, along the y of `rot`: `half.x` in radius,
    /// `half.y` either way along it.
    pub fn shaft(at: Vec3, rot: Quat, half: Vec3) -> Option<Bite> {
        const ROUND: usize = 16;
        let corner = |k: usize, y: f32| {
            let a = (k % ROUND) as f32 / ROUND as f32 * std::f32::consts::TAU;
            (at + rot * Vec3::new(a.cos() * half.x, y * half.y, a.sin() * half.z)).as_dvec3()
        };
        let mut sides: Vec<Option<Side>> = (0..ROUND).map(|k| Side::through(vec![corner(k, -1.0), corner(k, 1.0), corner(k + 1, 1.0), corner(k + 1, -1.0)])).collect();
        sides.push(Side::through((0..ROUND).rev().map(|k| corner(k, 1.0)).collect()));
        sides.push(Side::through((0..ROUND).map(|k| corner(k, -1.0)).collect()));
        Bite::of(at, sides.into_iter().flatten().collect()).filter(|b| b.sides.len() == ROUND + 2)
    }

    /// What of it is on the side of the plane through `at` that `way`
    /// points to. None, if that's nothing.
    pub fn kept_to(self, at: Vec3, way: Vec3) -> Option<Bite> {
        let (n, off) = (-way.as_dvec3(), (-way).as_dvec3().dot(at.as_dvec3()));
        let past = |p: DVec3| p.dot(n) - off;
        if self.sides.iter().flat_map(|s| &s.corners).all(|c| past(*c) <= 0.0) {
            return Some(self);
        }
        let mut rim: Vec<DVec3> = Vec::new();
        let mut sides: Vec<Side> = Vec::new();
        for side in &self.sides {
            let mut left = Vec::new();
            for (k, a) in side.corners.iter().enumerate() {
                let b = side.corners[(k + 1) % side.corners.len()];
                if past(*a) <= 0.0 {
                    left.push(*a);
                }
                if (past(*a) <= 0.0) != (past(b) <= 0.0) {
                    let p = crossing(*a, b, &past);
                    left.push(p);
                    if !rim.iter().any(|r| r.distance_squared(p) < 1e-10) {
                        rim.push(p);
                    }
                }
            }
            if left.len() >= 3 {
                sides.extend(Side::through(left));
            }
        }
        if rim.len() < 3 {
            return None;
        }
        // The new side: round where the others were cut.
        let middle = rim.iter().sum::<DVec3>() / rim.len() as f64;
        let u = n.any_orthonormal_vector();
        let v = n.cross(u);
        let round = |p: &DVec3| (*p - middle).dot(v).atan2((*p - middle).dot(u));
        rim.sort_by(|a, b| round(a).total_cmp(&round(b)));
        sides.extend(Side::through(rim));
        Bite::of(self.at, sides)
    }

    /// Whether anything that reaches from `lo` to `hi` could be in it.
    pub fn near(&self, lo: Vec3, hi: Vec3) -> bool {
        lo.cmple(self.hi).all() && hi.cmpge(self.lo).all()
    }

    /// Whether `p` is in it.
    pub fn holds(&self, p: Vec3) -> bool {
        self.sides.iter().all(|s| s.past(p.as_dvec3()) <= 0.0)
    }

    /// Which way its side number `side` faces (out of it), and the middle
    /// of it.
    pub fn side(&self, side: usize) -> (Vec3, Vec3) {
        let s = &self.sides[side];
        (s.normal.as_vec3(), (s.corners.iter().sum::<DVec3>() / s.corners.len() as f64).as_vec3())
    }

    /// Its sides' edges, for drawing it: each from where to where. (Each of
    /// them twice over, once for each side that meets there.)
    pub fn edges(&self) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        self.sides.iter().flat_map(|s| (0..s.corners.len()).map(|k| (s.corners[k].as_vec3(), s.corners[(k + 1) % s.corners.len()].as_vec3())))
    }
}

/// A bite has no more sides than this.
const MOST: usize = 120;

/// Where the edge from `a` to `b` crosses where `past` is nothing: the same
/// to the bit whichever end's given first.
fn crossing(a: DVec3, b: DVec3, past: &impl Fn(DVec3) -> f64) -> DVec3 {
    let (a, b) = if (a.x, a.y, a.z) <= (b.x, b.y, b.z) { (a, b) } else { (b, a) };
    let (da, db) = (past(a), past(b));
    a + (b - a) * (da / (da - db)).clamp(0.0, 1.0)
}

/// What an edge of what's cut out of a triangle lies along: one of the
/// triangle's own edges, or one of the bite's sides.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Along {
    Edge(u8),
    Side(u8),
}

/// A corner of what's cut out of a triangle: where it is, how much of it is
/// each of the triangle's corners', and what the edge from it to the next
/// lies along.
#[derive(Clone, Copy, Debug)]
struct Corner {
    p: DVec3,
    share: DVec3,
    next: Along,
}

/// What's left of a triangle that a bite has been taken out of: its corners
/// (the triangle's own three first, whether or not they're used; how much
/// of each of those each is), the triangles between them, and where the
/// bite's sides cut it (which side, and from where to where, what's solid
/// on the left, seen from outside the bite).
#[derive(Clone, Debug)]
pub struct Left {
    pub corners: Vec<(Vec3, [f32; 3])>,
    pub parts: Vec<[usize; 3]>,
    pub cuts: Vec<(usize, Vec3, Vec3)>,
}

impl Left {
    pub fn triangles(&self) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        self.parts.iter().map(|t| t.map(|k| self.corners[k].0))
    }
}

/// The triangle `t` with `bite` taken out of it. None if it's no smaller
/// for it: all but clear of it, or too thin to say.
pub fn bitten(t: &[Vec3; 3], bite: &Bite) -> Option<Left> {
    if !bite.near(t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2])) {
        return None;
    }
    let d = t.map(|p| p.as_dvec3());
    // (Clear of it, if it's all past any one side: most are.)
    if bite.sides.iter().any(|s| d.iter().all(|p| s.past(*p) >= 0.0)) {
        return None;
    }
    let gone = within(&d, bite)?;
    let area = gone.windows(2).fold(DVec3::ZERO, |n, w| n + (w[0].p - gone[0].p).cross(w[1].p - gone[0].p)).length();
    if area < 1e-9 {
        return None;
    }
    // Where each corner of what goes is: just where the triangle's own
    // corner is; just where a side crosses its edge, which the triangle
    // over that edge finds the same; or inside it.
    let mut corners: Vec<(Vec3, [f32; 3])> = (0..3).map(|k| (t[k], DVec3::AXES[k].as_vec3().to_array())).collect();
    let n = gone.len();
    let mut ids = Vec::with_capacity(n);
    for k in 0..n {
        let c = &gone[k];
        let id = match (gone[(k + n - 1) % n].next, c.next) {
            (Along::Edge(_), Along::Edge(b)) => b as usize,
            (Along::Edge(e), Along::Side(s)) | (Along::Side(s), Along::Edge(e)) => {
                let (a, b) = (d[e as usize], d[(e as usize + 1) % 3]);
                let p = crossing(a, b, &|p| bite.sides[s as usize].past(p));
                corners.push((p.as_vec3(), c.share.as_vec3().to_array()));
                corners.len() - 1
            }
            _ => {
                corners.push((c.p.as_vec3(), c.share.as_vec3().to_array()));
                corners.len() - 1
            }
        };
        ids.push(id);
    }
    let cuts = (0..n)
        .filter_map(|k| match gone[k].next {
            Along::Side(s) => Some((s as usize, corners[ids[k]].0, corners[ids[(k + 1) % n]].0)),
            _ => None,
        })
        .filter(|(_, a, b)| a.distance_squared(*b) > 1e-10)
        .collect();
    // Where they are for cutting up what's left: by their shares, in which
    // the triangle is the same one always.
    let flat: Vec<DVec2> = corners.iter().map(|(_, w)| DVec2::new(w[1] as f64, w[2] as f64)).collect();
    let mut parts = Vec::new();
    let place: Vec<Vec3> = corners.iter().map(|c| c.0).collect();
    let edges = (0..n).filter(|k| matches!(gone[*k].next, Along::Edge(_))).count();
    if edges == 0 {
        // All of it inside the triangle: a hole.
        let hole: Vec<usize> = ids.iter().rev().copied().collect();
        fill(bridged(&[0, 1, 2], &hole, &flat), &flat, &place, &mut parts);
    } else {
        // Each run of its edges that the bite cut, from one of the
        // triangle's edges to another, closes off a part of the triangle:
        // that run backwards, and round the triangle from its start to its
        // end.
        for k in 0..n {
            let (Along::Edge(from), Along::Side(_)) = (gone[(k + n - 1) % n].next, gone[k].next) else { continue };
            let mut run = vec![ids[k]];
            let mut j = k;
            let to = loop {
                j = (j + 1) % n;
                run.push(ids[j]);
                if let Along::Edge(to) = gone[j].next {
                    break to;
                }
            };
            let round = match (to + 3 - from) % 3 {
                0 => 3,
                r => r,
            };
            let mut outline: Vec<usize> = run.into_iter().rev().collect();
            // (From the run's start on round the triangle's own corners.)
            outline.extend((1..=round as usize).map(|c| (from as usize + c) % 3));
            outline.dedup();
            if outline.first() == outline.last() {
                outline.pop();
            }
            fill(outline, &flat, &place, &mut parts);
        }
    }
    Some(Left { corners, parts, cuts })
}

/// What of the triangle `t` is in `bite`: its corners, in the triangle's
/// own order. None if nothing is.
fn within(t: &[DVec3; 3], bite: &Bite) -> Option<Vec<Corner>> {
    let mut left: Vec<Corner> = (0..3).map(|k| Corner { p: t[k], share: DVec3::AXES[k], next: Along::Edge(k as u8) }).collect();
    let mut next: Vec<Corner> = Vec::with_capacity(12);
    for (s, side) in bite.sides.iter().enumerate() {
        let past: Vec<f64> = left.iter().map(|c| side.past(c.p)).collect();
        if past.iter().all(|d| *d <= 0.0) {
            continue;
        }
        next.clear();
        for k in 0..left.len() {
            let j = (k + 1) % left.len();
            let (a, b) = (left[k], left[j]);
            let (da, db) = (past[k], past[j]);
            if da <= 0.0 {
                next.push(a);
            }
            if (da <= 0.0) != (db <= 0.0) {
                let f = da / (da - db);
                // (Out through it: along this side from here. In: on
                // along the edge it came by.)
                let along = if da <= 0.0 { Along::Side(s as u8) } else { a.next };
                next.push(Corner { p: a.p.lerp(b.p, f), share: a.share.lerp(b.share, f), next: along });
            }
        }
        // (Not two corners at one place: an edge of no length says nothing.)
        let mut k = 0;
        while next.len() >= 3 && k < next.len() {
            let j = (k + 1) % next.len();
            if next[k].p.distance_squared(next[j].p) < 1e-14 {
                next.remove(k);
            } else {
                k += 1;
            }
        }
        if next.len() < 3 {
            return None;
        }
        std::mem::swap(&mut left, &mut next);
    }
    Some(left)
}

/// Twice the area of `a`, `b`, `c`: above zero, counterclockwise.
fn turn(a: DVec2, b: DVec2, c: DVec2) -> f64 {
    (b - a).perp_dot(c - a)
}

/// Whether the stretches from `a` to `b` and from `c` to `d` cross, or lie
/// along one another.
fn cross(a: DVec2, b: DVec2, c: DVec2, d: DVec2) -> bool {
    let (p, q, r, s) = (turn(a, b, c), turn(a, b, d), turn(c, d, a), turn(c, d, b));
    p * q <= 0.0 && r * s <= 0.0 && !(p == 0.0 && q == 0.0 && (a.max(b).cmplt(c.min(d)).any() || c.max(d).cmplt(a.min(b)).any()))
}

/// An outline with a hole in it as one outline: in along a line from a
/// corner of the outline to one of the hole's, round the hole, and back out.
fn bridged(outer: &[usize], hole: &[usize], at: &[DVec2]) -> Vec<usize> {
    let mut ways: Vec<(f64, usize, usize)> = (0..outer.len()).flat_map(|i| (0..hole.len()).map(move |j| (i, j))).map(|(i, j)| (at[outer[i]].distance_squared(at[hole[j]]), i, j)).collect();
    ways.sort_by(|a, b| a.0.total_cmp(&b.0));
    let clear = |i: usize, j: usize| {
        let (a, b) = (outer[i], hole[j]);
        [outer, hole].iter().all(|ring| {
            (0..ring.len()).all(|k| {
                let (c, d) = (ring[k], ring[(k + 1) % ring.len()]);
                [a, b].contains(&c) || [a, b].contains(&d) || !cross(at[a], at[b], at[c], at[d])
            })
        })
    };
    let (i, j) = ways.iter().find(|(_, i, j)| clear(*i, *j)).or(ways.first()).map_or((0, 0), |(_, i, j)| (*i, *j));
    let mut out: Vec<usize> = outer[i..].iter().chain(&outer[..=i]).copied().collect();
    out.extend(hole[j..].iter().chain(&hole[..=j]));
    out
}

/// The inside of an outline (counterclockwise; corners by number, `at` says
/// where across and `place` where in the world) as triangles, into `out`:
/// a corner cut off at a time, the best shaped there is each time.
fn fill(mut outline: Vec<usize>, at: &[DVec2], place: &[Vec3], out: &mut Vec<[usize; 3]>) {
    let shape = |t: [usize; 3]| {
        let [a, b, c] = t.map(|k| place[k]);
        let longest = a.distance_squared(b).max(b.distance_squared(c)).max(c.distance_squared(a));
        (b - a).cross(c - a).length() / longest.max(1e-12)
    };
    let mut area: f64 = (0..outline.len()).map(|k| at[outline[k]].perp_dot(at[outline[(k + 1) % outline.len()]])).sum();
    while outline.len() > 3 {
        let n = outline.len();
        let mut best: Option<(f32, usize)> = None;
        for k in 0..n {
            let t = [outline[(k + n - 1) % n], outline[k], outline[(k + 1) % n]];
            let [a, b, c] = t.map(|i| at[i]);
            // (Nor one that'd leave the rest all along one line: a corner in
            // the middle of a straight edge has to go with something.)
            let off = turn(a, b, c);
            if off <= 1e-12 || area - off <= 1e-12 {
                continue;
            }
            let good = shape(t);
            if best.is_some_and(|(than, _)| good <= than) {
                continue;
            }
            let free = outline.iter().all(|&i| {
                let p = at[i];
                t.contains(&i) || t.iter().any(|j| at[*j] == p) || turn(a, b, p) < 0.0 || turn(b, c, p) < 0.0 || turn(c, a, p) < -1e-13
            });
            if free {
                best = Some((good, k));
            }
        }
        match best {
            Some((_, k)) => {
                let t = [outline[(k + n - 1) % n], outline[k], outline[(k + 1) % n]];
                area -= turn(at[t[0]], at[t[1]], at[t[2]]);
                out.push(t);
                outline.remove(k);
            }
            // (None to be had: what's left has no area to speak of, or runs
            // through itself by a hair. Its flattest corner goes.)
            None => {
                let flat = |k: usize| turn(at[outline[(k + n - 1) % n]], at[outline[k]], at[outline[(k + 1) % n]]).abs();
                let k = (0..n).min_by(|a, b| flat(*a).total_cmp(&flat(*b))).unwrap_or(0);
                outline.remove(k);
            }
        }
    }
    if let [a, b, c] = outline[..]
        && turn(at[a], at[b], at[c]) > 1e-12
    {
        out.push([a, b, c]);
    }
}

/// What's drawn of the world in `buf` with `bite` taken out of it: whether
/// anything went. (What's new is as what it was cut from was there.)
pub fn bite_mesh(buf: &mut MeshBuf, bite: &Bite) -> bool {
    let mut indices: Vec<u32> = Vec::new();
    let mut any = false;
    let lit = buf.lightmapped();
    for k in 0..buf.indices.len() / 3 {
        let t = [buf.indices[3 * k], buf.indices[3 * k + 1], buf.indices[3 * k + 2]];
        let left = (t[0] != t[1]).then(|| bitten(&t.map(|i| Vec3::from_array(buf.positions[i as usize])), bite)).flatten();
        let Some(left) = left else {
            if any {
                indices.extend(t);
            }
            continue;
        };
        if !any {
            any = true;
            indices.extend(&buf.indices[..3 * k]);
        }
        let mut new: Vec<Option<u32>> = (0..left.corners.len()).map(|c| (c < 3).then(|| t[c])).collect();
        for c in left.parts.iter().flatten() {
            let i = *new[*c].get_or_insert_with(|| {
                let (p, w) = left.corners[*c];
                let t = t.map(|i| i as usize);
                let mix = |a: [f32; 4], b: [f32; 4], c: [f32; 4]| std::array::from_fn::<f32, 4, _>(|j| a[j] * w[0] + b[j] * w[1] + c[j] * w[2]);
                let two = |v: [f32; 2]| [v[0], v[1], 0.0, 0.0];
                let three = |v: [f32; 3]| [v[0], v[1], v[2], 0.0];
                let n = mix(three(buf.normals[t[0]]), three(buf.normals[t[1]]), three(buf.normals[t[2]]));
                let n = Vec3::new(n[0], n[1], n[2]).try_normalize().map_or(buf.normals[t[0]], |n| n.to_array());
                let uv = mix(two(buf.uvs[t[0]]), two(buf.uvs[t[1]]), two(buf.uvs[t[2]]));
                let color = mix(buf.colors[t[0]], buf.colors[t[1]], buf.colors[t[2]]);
                buf.positions.push(p.to_array());
                buf.normals.push(n);
                buf.uvs.push([uv[0], uv[1]]);
                buf.colors.push(color);
                if lit {
                    let uv1 = mix(two(buf.uv1[t[0]]), two(buf.uv1[t[1]]), two(buf.uv1[t[2]]));
                    buf.uv1.push([uv1[0], uv1[1]]);
                }
                buf.positions.len() as u32 - 1
            });
            indices.push(i);
        }
    }
    if any {
        buf.indices = indices;
    }
    any
}

/// Whether going from `from` to `to` crosses the triangle `t`: 1 into what
/// it's the surface of, -1 out of it, 0 not at all. Two triangles that
/// share an edge are never both crossed at it, nor neither.
fn crosses(from: DVec3, to: DVec3, t: &[DVec3; 3]) -> i32 {
    let n = (t[1] - t[0]).cross(t[2] - t[0]);
    let (a, b) = ((from - t[0]).dot(n), (to - t[0]).dot(n));
    if (a > 0.0) == (b > 0.0) {
        return 0;
    }
    let way = to - from;
    // (Which side of an edge it passes: worked out the same way whichever
    // end of the edge comes first.)
    let side = |p: DVec3, q: DVec3| {
        let turned = (p.x, p.y, p.z) > (q.x, q.y, q.z);
        let (p, q) = if turned { (q, p) } else { (p, q) };
        ((p - from).cross(q - from).dot(way) > 0.0) != turned
    };
    let s = side(t[0], t[1]);
    if side(t[1], t[2]) != s || side(t[2], t[0]) != s {
        return 0;
    }
    if a > 0.0 { 1 } else { -1 }
}

/// How many times over `p` is inside what the closed surface `tris` is the
/// surface of.
pub fn inside<'a>(p: Vec3, tris: impl IntoIterator<Item = &'a [Vec3; 3]>) -> i32 {
    // (Off along no way anything's likely to be square to.)
    let from = p.as_dvec3();
    let to = from + DVec3::new(0.0371, 1.0, 0.0193) * 1e4;
    -tris.into_iter().map(|t| crosses(from, to, &t.map(|p| p.as_dvec3()))).sum::<i32>()
}

/// Which of those solid a part of a bite's side is inside ([`insides`]), or
/// parts of it differ (each then dealt with).
#[derive(Clone, Copy, PartialEq)]
enum Held {
    By(Option<u32>),
    Mixed,
}

/// The parts of a bite's sides that were inside something solid: the new
/// surface where it was taken out, facing into the bite, each with whose
/// it is and which of the bite's sides it's of.
///
/// `cut` is every triangle the bite cut anything out of ([`bitten`]), as it
/// was, with whose it is; `cuts` where, on which side ([`Left::cuts`]).
/// `open` is a point in the bite that's known to be in the open but for
/// what's said to be there: `there` has each owner that `open` is inside of
/// (and how many times over; below zero for one that's inside out, its
/// solid all of space but some).
pub fn insides(bite: &Bite, cut: &[([Vec3; 3], u32)], cuts: &[(usize, Vec3, Vec3)], open: Vec3, there: &[(u32, i32)]) -> Vec<(u32, usize, [Vec3; 3])> {
    let mut owners: Vec<u32> = cut.iter().map(|c| c.1).chain(there.iter().map(|t| t.0)).collect();
    owners.sort_unstable();
    owners.dedup();
    let tris: Vec<([DVec3; 3], usize)> = cut.iter().map(|(t, o)| (t.map(|p| p.as_dvec3()), owners.binary_search(o).unwrap_or(0))).collect();
    let already: Vec<i32> = owners.iter().map(|o| there.iter().find(|t| t.0 == *o).map_or(0, |t| t.1)).collect();
    // (From the open point and two more close about it, and what most of
    // the three say: a way that grazes something can be told wrong.)
    let from = [DVec3::ZERO, DVec3::new(0.0031, 0.0017, -0.0023), DVec3::new(-0.0027, 0.0011, 0.0029)].map(|d| open.as_dvec3() + d);
    let holder = |p: DVec3| {
        let ask = |from: DVec3| {
            let mut count = already.clone();
            for (t, o) in &tris {
                count[*o] += crosses(from, p, t);
            }
            count.iter().position(|c| *c > 0).map(|k| owners[k])
        };
        let (a, b) = (ask(from[0]), ask(from[1]));
        if a == b { a } else { ask(from[2]) }
    };
    let mut by_side: HashMap<usize, Vec<(DVec3, DVec3)>> = HashMap::new();
    for (s, a, b) in cuts {
        by_side.entry(*s).or_default().push((a.as_dvec3(), b.as_dvec3()));
    }
    let mut parts: Vec<(usize, u32, Vec<DVec3>)> = Vec::new();
    for (s, side) in bite.sides.iter().enumerate() {
        let mut lines = by_side.remove(&s).unwrap_or_default();
        // (Longest first: fewer parts.)
        lines.sort_by(|a, b| b.0.distance_squared(b.1).total_cmp(&a.0.distance_squared(a.1)));
        let mut found = Vec::new();
        if let Held::By(Some(o)) = divide(side, side.corners.clone(), &lines, &holder, &mut found) {
            found.push((o, side.corners.clone()));
        }
        parts.extend(found.into_iter().map(|(o, p)| (s, o, p)));
    }
    // Their corners, each just where a cut ends if it's by one: so that
    // this meets what's left of the triangles.
    let ends: Vec<Vec3> = cuts.iter().flat_map(|c| [c.1, c.2]).collect();
    let snap = |p: DVec3| {
        let p = p.as_vec3();
        let near = ends.iter().map(|e| (e.distance_squared(p), *e)).min_by(|a, b| a.0.total_cmp(&b.0));
        near.filter(|(d, _)| *d < 2.5e-6).map_or(p, |(_, e)| e)
    };
    let mut parts: Vec<(usize, u32, Vec<Vec3>)> = parts.into_iter().map(|(s, o, p)| (s, o, p.into_iter().map(snap).collect())).collect();
    // And a corner of one that's along another's edge is a corner of that
    // too, so nothing shows between them.
    let mut all: Vec<Vec3> = parts.iter().flat_map(|p| p.2.iter().copied()).chain(ends).collect();
    all.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)).then(a.z.total_cmp(&b.z)));
    all.dedup();
    let mut out = Vec::new();
    for (s, o, corners) in &mut parts {
        let mut outline: Vec<Vec3> = Vec::new();
        for k in 0..corners.len() {
            let (a, b) = (corners[k], corners[(k + 1) % corners.len()]);
            if a == b {
                continue;
            }
            outline.push(a);
            let (lo, hi, long) = (a.min(b) - 1e-3, a.max(b) + 1e-3, a.distance_squared(b));
            let from = all.partition_point(|p| p.x < lo.x);
            let mut on: Vec<(f32, Vec3)> = all[from..]
                .iter()
                .take_while(|p| p.x <= hi.x)
                .filter(|p| p.cmpge(lo).all() && p.cmple(hi).all() && !corners.contains(p))
                .filter_map(|p| {
                    let f = (*p - a).dot(b - a) / long;
                    ((0.0..1.0).contains(&f) && (a + (b - a) * f).distance_squared(*p) < 2.5e-7).then_some((f, *p))
                })
                .collect();
            on.sort_by(|a, b| a.0.total_cmp(&b.0));
            outline.extend(on.into_iter().map(|p| p.1));
        }
        if outline.len() < 3 {
            continue;
        }
        // (Across: the two axes the side faces least along.)
        let n = bite.sides[*s].normal;
        let (u, v) = (n.any_orthonormal_vector(), n.cross(n.any_orthonormal_vector()));
        let flat: Vec<DVec2> = outline.iter().map(|p| p.as_dvec3() - outline[0].as_dvec3()).map(|p| DVec2::new(p.dot(u), p.dot(v))).collect();
        let mut filled = Vec::new();
        fill((0..outline.len()).collect(), &flat, &outline, &mut filled);
        // (Facing in.)
        out.extend(filled.into_iter().map(|[a, b, c]| (*o, *s, [outline[a], outline[c], outline[b]])));
    }
    out
}

/// The part `part` of a bite's side divided along those of `lines` that go
/// through it, and each part found inside something (by `holder`, of a
/// point) put in `out`; if it's all one after all, who it's all inside of,
/// for whoever asked to put in whole.
fn divide(side: &Side, part: Vec<DVec3>, lines: &[(DVec3, DVec3)], holder: &impl Fn(DVec3) -> Option<u32>, out: &mut Vec<(u32, Vec<DVec3>)>) -> Held {
    // (By less than this either way, it's along the edge, not through it.)
    const HAIR: f64 = 3e-5;
    let middle = part.iter().sum::<DVec3>() / part.len() as f64;
    for (k, (a, b)) in lines.iter().enumerate() {
        let way = (*b - *a).normalize_or_zero();
        let left = side.normal.cross(way);
        let off: Vec<f64> = part.iter().map(|p| (*p - *a).dot(left)).collect();
        if !(off.iter().any(|d| *d > HAIR) && off.iter().any(|d| *d < -HAIR)) {
            continue;
        }
        // (Only if some of the line itself is in the part, and not just
        // more along the way it goes.)
        let (mut from, mut to) = (0.0f64, a.distance(*b));
        for j in 0..part.len() {
            let (p, q) = (part[j], part[(j + 1) % part.len()]);
            let out = (q - p).cross(side.normal).normalize_or_zero();
            let (d, along) = ((*a - p).dot(out), way.dot(out));
            if along.abs() < 1e-9 {
                if d > -HAIR {
                    to = from - 1.0;
                }
            } else if along > 0.0 {
                to = to.min(-d / along);
            } else {
                from = from.max(-d / along);
            }
        }
        if to - from < HAIR {
            continue;
        }
        let (mut one, mut other) = (Vec::with_capacity(part.len() + 1), Vec::with_capacity(part.len() + 1));
        for j in 0..part.len() {
            let i = (j + 1) % part.len();
            if off[j] >= -HAIR {
                one.push(part[j]);
            }
            if off[j] <= HAIR {
                other.push(part[j]);
            }
            if (off[j] > HAIR && off[i] < -HAIR) || (off[j] < -HAIR && off[i] > HAIR) {
                let p = part[j].lerp(part[i], off[j] / (off[j] - off[i]));
                one.push(p);
                other.push(p);
            }
        }
        if one.len() < 3 || other.len() < 3 {
            continue;
        }
        let rest = &lines[k + 1..];
        let held = [one, other].map(|part| (divide(side, part.clone(), rest, holder, out), part));
        if held[0].0 == held[1].0 && held[0].0 != Held::Mixed {
            return held[0].0;
        }
        for (held, part) in held {
            if let Held::By(Some(o)) = held {
                out.push((o, part));
            }
        }
        return Held::Mixed;
    }
    Held::By(holder(middle))
}

/// Corners of what's put back together nearer than this are one (m), and
/// lie in one plane or along one line if they're no further off it.
const WELD: f32 = 1e-4;
const FLAT: f64 = 3e-4;
/// A lot of triangles with more corners to its outline than this is left
/// as it is.
const CORNERS: usize = 72;

/// Triangles that lie flat together put back together, after a bite has
/// cut up what was there: each lot of `tris` that's one flat thing (what
/// goes with each triangle, `kind`, the same), in as few triangles as its
/// outline takes, holes and all. Which of `tris` each lot was, and what it
/// is from now on; only those that come out fewer.
///
/// `tris` are to be all of those with a corner where `inner` says: only
/// corners there are dropped (from the middle of a straight edge, if
/// they're that to everything with a corner there).
pub fn mend<K: PartialEq + Copy>(tris: &[([Vec3; 3], K)], inner: impl Fn(Vec3) -> bool) -> Vec<(Vec<usize>, Vec<[Vec3; 3]>)> {
    let mut welder = crate::mesher::Welder::new(WELD);
    let mut spots: Vec<DVec3> = Vec::new();
    let ids: Vec<[usize; 3]> = tris
        .iter()
        .map(|(t, _)| {
            t.map(|p| {
                let id = welder.id(p) as usize;
                if id == spots.len() {
                    spots.push(p.as_dvec3());
                }
                id
            })
        })
        .collect();
    let normals: Vec<DVec3> = ids.iter().map(|t| (spots[t[1]] - spots[t[0]]).cross(spots[t[2]] - spots[t[0]])).collect();
    let sizes: Vec<f64> = normals.iter().map(|n| n.length()).collect();
    let mut over: HashMap<(usize, usize), usize> = HashMap::with_capacity(3 * ids.len());
    for (k, t) in ids.iter().enumerate() {
        (0..3).for_each(|i| {
            over.insert((t[i], t[(i + 1) % 3]), k);
        });
    }
    // The lots: from the biggest triangle not in one yet, all that lie in
    // its plane from one to the next.
    let mut order: Vec<usize> = (0..ids.len()).collect();
    order.sort_by(|a, b| sizes[*b].total_cmp(&sizes[*a]));
    const NONE: usize = usize::MAX;
    let mut lot_of = vec![NONE; ids.len()];
    let mut lots: Vec<Vec<usize>> = Vec::new();
    for k in order {
        if lot_of[k] != NONE {
            continue;
        }
        lot_of[k] = lots.len();
        let mut lot = vec![k];
        if sizes[k] > 1e-7 {
            let (o, n) = (spots[ids[k][0]], normals[k] / sizes[k]);
            let mut next = 0;
            while next < lot.len() {
                let t = ids[lot[next]];
                next += 1;
                for i in 0..3 {
                    let Some(&j) = over.get(&(t[(i + 1) % 3], t[i])) else { continue };
                    let flat = lot_of[j] == NONE && tris[j].1 == tris[k].1 && (normals[j].dot(n) > 0.999 * sizes[j] || sizes[j] < 1e-6 && normals[j].dot(n) > 0.0) && ids[j].iter().all(|c| (spots[*c] - o).dot(n).abs() < FLAT);
                    if flat {
                        lot_of[j] = lots.len();
                        lot.push(j);
                    }
                }
            }
        }
        lots.push(lot);
    }
    // Each one's outline: the edges of its triangles with none of it over
    // them, one after another. (None for one that touches itself at a
    // corner, which is left as it is.)
    let outlines: Vec<Option<Vec<Vec<usize>>>> = lots
        .iter()
        .enumerate()
        .map(|(l, lot)| {
            let mut after: HashMap<usize, usize> = HashMap::new();
            for (a, b) in lot.iter().flat_map(|k| (0..3).map(|i| (ids[*k][i], ids[*k][(i + 1) % 3]))) {
                if over.get(&(b, a)).is_none_or(|j| lot_of[*j] != l) && after.insert(a, b).is_some() {
                    return None;
                }
            }
            let mut loops = Vec::new();
            while let Some(&from) = after.keys().min() {
                let (mut ring, mut at) = (Vec::new(), from);
                while let Some(to) = after.remove(&at) {
                    ring.push(at);
                    at = to;
                }
                if at != from {
                    return None;
                }
                loops.push(ring);
            }
            Some(loops)
        })
        .collect();
    // The corners that stay: bends in any of them.
    let straight = |a: usize, b: usize, c: usize| {
        let (a, b, c) = (spots[a], spots[b], spots[c]);
        let way = (c - a).normalize_or_zero();
        (b - a).dot(way) > 0.0 && (c - b).dot(way) > 0.0 && (b - a).cross(way).length() < 0.3 * FLAT
    };
    let mut stays = vec![false; spots.len()];
    for (l, lot) in lots.iter().enumerate() {
        match &outlines[l] {
            Some(rings) => {
                for ring in rings {
                    for (k, v) in ring.iter().enumerate() {
                        stays[*v] |= !straight(ring[(k + ring.len() - 1) % ring.len()], *v, ring[(k + 1) % ring.len()]);
                    }
                }
            }
            None => lot.iter().flat_map(|k| ids[*k]).for_each(|v| stays[v] = true),
        }
    }
    for (v, stays) in stays.iter_mut().enumerate() {
        *stays |= !inner(spots[v].as_vec3());
    }
    let mut out = Vec::new();
    for (lot, rings) in lots.into_iter().zip(outlines) {
        let Some(rings) = rings.filter(|_| lot.len() > 1) else { continue };
        let mut rings: Vec<Vec<usize>> = rings.into_iter().map(|r| r.into_iter().filter(|v| stays[*v]).collect()).collect();
        rings.retain(|r: &Vec<usize>| r.len() >= 3);
        let corners: usize = rings.iter().map(Vec::len).sum();
        if corners > CORNERS || corners + 2 * rings.len() < 5 || corners + 2 * rings.len() - 4 >= lot.len() {
            continue;
        }
        let n = normals[lot[0]] / sizes[lot[0]];
        let (u, o) = (n.any_orthonormal_vector(), spots[ids[lot[0]][0]]);
        let v = n.cross(u);
        let place: Vec<usize> = rings.iter().flatten().copied().collect();
        let at: Vec<DVec2> = place.iter().map(|k| spots[*k] - o).map(|p| DVec2::new(p.dot(u), p.dot(v))).collect();
        let mut first = 0;
        let mut rings: Vec<(f64, Vec<usize>)> = rings
            .iter()
            .map(|r| {
                let ring: Vec<usize> = (first..first + r.len()).collect();
                first += r.len();
                ((0..ring.len()).map(|k| at[ring[k]].perp_dot(at[ring[(k + 1) % ring.len()]])).sum(), ring)
            })
            .collect();
        // (One way round it, and the other way round each hole; the holes
        // let in one at a time, the furthest along first, so that the way
        // in to each is clear of the rest.)
        rings.sort_by(|a, b| b.0.total_cmp(&a.0));
        if rings.is_empty() || rings[0].0 <= 0.0 || rings[1..].iter().any(|r| r.0 >= 0.0) {
            continue;
        }
        let along = |r: &[usize]| r.iter().map(|k| at[*k].x).fold(f64::MIN, f64::max);
        rings[1..].sort_by(|a, b| along(&b.1).total_cmp(&along(&a.1)));
        let mut outline = rings[0].1.clone();
        for (_, hole) in &rings[1..] {
            outline = bridged(&outline, hole, &at);
        }
        let corners: Vec<Vec3> = place.iter().map(|k| spots[*k].as_vec3()).collect();
        let mut parts = Vec::new();
        fill(outline, &at, &corners, &mut parts);
        // (As big as it was, or something's amiss and it's left.)
        let now: f64 = parts.iter().map(|[a, b, c]| turn(at[*a], at[*b], at[*c])).sum();
        let was: f64 = lot.iter().map(|k| sizes[*k]).sum();
        if parts.len() < lot.len() && (now - was).abs() < 1e-4 + 1e-5 * was {
            out.push((lot, parts.iter().map(|t| t.map(|k| corners[k])).collect()));
        }
    }
    out
}

/// A world's solid triangles, as [`adrift`] goes through them.
pub trait Solids {
    /// Those about the box from `lo` to `hi`, into `out` (which is emptied
    /// first).
    fn about(&mut self, lo: Vec3, hi: Vec3, out: &mut Vec<u32>);
    fn triangle(&self, i: u32) -> [Vec3; 3];
    /// Whether what this one's part of stays where it is whatever's under
    /// it.
    fn fixed(&self, i: u32) -> bool;
}

/// Two triangles this near one another touch (m).
const TOUCH: f32 = 0.02;

/// Whether two triangles touch, or go through one another.
fn touching(a: &[Vec3; 3], b: &[Vec3; 3]) -> bool {
    let reach = |t: &[Vec3; 3]| (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
    let ((lo, hi), (low, high)) = (reach(a), reach(b));
    if (lo - TOUCH).cmpgt(high).any() || (hi + TOUCH).cmplt(low).any() {
        return false;
    }
    // (Sharing a corner, as most do that touch.)
    if a.iter().any(|p| b.contains(p)) {
        return true;
    }
    let meets = |a: &[Vec3; 3], b: &[Vec3; 3]| {
        (0..3).any(|k| {
            let (p, q) = closest_segment_triangle(a[k], a[(k + 1) % 3], b[0], b[1], b[2]);
            p.distance_squared(q) < TOUCH * TOUCH
        })
    };
    meets(a, b) || meets(b, a)
}

/// One of the triangles to go on from, the farthest away first.
struct Next(f32, u32);

impl PartialEq for Next {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Next {}
impl PartialOrd for Next {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Next {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0).then(other.1.cmp(&self.1))
    }
}

/// What a bite has cut loose: of the triangles `round` it, each lot that
/// touches nothing but itself, going from one to the next that touches it.
/// What goes on for `far` (m) from `about`, or for `most` triangles, or
/// comes to one that's fixed, is held up; and if nothing here is, there was
/// nothing to come loose from (something that hung in the air already), and
/// nothing is.
pub fn adrift(world: &mut impl Solids, round: &[u32], about: Vec3, far: f32, most: usize) -> Vec<Vec<u32>> {
    let mut lots: Vec<Vec<u32>> = Vec::new();
    // (Which lot each was gone through with: those held up, all one.)
    let mut held: HashSet<u32> = HashSet::new();
    let mut loose: HashSet<u32> = HashSet::new();
    let mut near = Vec::new();
    let away = |t: &[Vec3; 3]| t.iter().map(|p| p.distance_squared(about)).fold(0.0, f32::max);
    for &seed in round {
        if held.contains(&seed) || loose.contains(&seed) {
            continue;
        }
        let mut seen: HashSet<u32> = HashSet::from([seed]);
        let mut lot = vec![seed];
        let mut next = BinaryHeap::from([Next(away(&world.triangle(seed)), seed)]);
        let mut up = world.fixed(seed);
        'on: while let Some(Next(off, i)) = next.pop() {
            if up || off > far * far || lot.len() > most {
                up = true;
                break;
            }
            let t = world.triangle(i);
            world.about(t[0].min(t[1]).min(t[2]) - TOUCH, t[0].max(t[1]).max(t[2]) + TOUCH, &mut near);
            for &j in &near {
                if seen.contains(&j) {
                    continue;
                }
                let u = world.triangle(j);
                if !touching(&t, &u) {
                    continue;
                }
                seen.insert(j);
                lot.push(j);
                if held.contains(&j) || world.fixed(j) {
                    up = true;
                    break 'on;
                }
                next.push(Next(away(&u), j));
            }
        }
        if up {
            held.extend(lot);
        } else {
            loose.extend(lot.iter().copied());
            lots.push(lot);
        }
    }
    if held.is_empty() {
        lots.clear();
    }
    lots
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block's faces, facing out.
    fn block(lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
        let c = |k: usize| Vec3::new([lo.x, hi.x][k & 1], [lo.y, hi.y][(k >> 1) & 1], [lo.z, hi.z][k >> 2]);
        [[1, 3, 7, 5], [0, 4, 6, 2], [2, 6, 7, 3], [0, 1, 5, 4], [4, 5, 7, 6], [0, 2, 3, 1]].iter().flat_map(|f: &[usize; 4]| [[c(f[0]), c(f[1]), c(f[2])], [c(f[0]), c(f[2]), c(f[3])]]).collect()
    }

    /// How much is inside a closed surface.
    fn volume(tris: &[[Vec3; 3]]) -> f64 {
        tris.iter().map(|t| t.map(|p| p.as_dvec3())).map(|t| t[0].dot(t[1].cross(t[2])) / 6.0).sum()
    }

    /// Which way all of a surface faces on the whole: nothing, for a closed
    /// one.
    fn gape(tris: &[[Vec3; 3]]) -> f64 {
        tris.iter().map(|t| t.map(|p| p.as_dvec3())).map(|t| (t[1] - t[0]).cross(t[2] - t[0]) * 0.5).sum::<DVec3>().length()
    }

    /// `solid` with `bite` taken out of it.
    fn taken(solid: &[([Vec3; 3], u32)], bite: &Bite, open: Vec3, there: &[(u32, i32)]) -> Vec<([Vec3; 3], u32)> {
        let (mut left, mut cut, mut cuts) = (Vec::new(), Vec::new(), Vec::new());
        for (t, o) in solid {
            match bitten(t, bite) {
                None => left.push((*t, *o)),
                Some(l) => {
                    left.extend(l.triangles().map(|t| (t, *o)));
                    cuts.extend(l.cuts);
                    cut.push((*t, *o));
                }
            }
        }
        left.extend(insides(bite, &cut, &cuts, open, there).into_iter().map(|(o, _, t)| (t, o)));
        for (gone, new) in mend(&left, |p| bite.near(p, p)) {
            let kind = left[gone[0]].1;
            gone.iter().for_each(|k| left[*k].0 = [Vec3::NAN; 3]);
            left.extend(new.into_iter().map(|t| (t, kind)));
        }
        left.retain(|t| !t.0[0].is_nan());
        left
    }

    fn own(tris: &[[Vec3; 3]]) -> Vec<([Vec3; 3], u32)> {
        tris.iter().map(|t| (*t, 0)).collect()
    }

    fn all(solid: &[([Vec3; 3], u32)]) -> Vec<[Vec3; 3]> {
        solid.iter().map(|t| t.0).collect()
    }

    /// Edges of a surface that aren't met by the same edge the other way
    /// round: none, if it's whole.
    fn open_edges(tris: &[[Vec3; 3]]) -> usize {
        let key = |p: Vec3| p.to_array().map(|v| (v * 1e4).round() as i64);
        let mut count: HashMap<([i64; 3], [i64; 3]), i32> = HashMap::new();
        for t in tris {
            for k in 0..3 {
                let (a, b) = (key(t[k]), key(t[(k + 1) % 3]));
                if a != b {
                    *count.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
                }
            }
        }
        count.values().filter(|c| **c != 0).count()
    }

    #[test]
    fn a_bites_sides_face_out_all_round_it_whichever_kind_it_is() {
        let at = Vec3::new(31.0, 4.0, -17.0);
        let rot = Quat::from_rotation_y(0.6) * Quat::from_rotation_x(0.2);
        for (name, bite) in [
            ("blast", Bite::blast(at, Vec3::Y, 1.7, 0.45, 3)),
            ("aslant", Bite::blast(at, Vec3::new(0.6, 0.2, -0.77).normalize(), 2.4, 0.9, 11)),
            ("ball", Bite::ball(at, 1.5, 7)),
            ("block", Bite::block(at, rot, Vec3::new(0.6, 1.1, 0.5))),
            ("shaft", Bite::shaft(at, rot, Vec3::new(0.7, 2.0, 0.7))),
            ("flat-bottomed", Bite::blast(at, Vec3::Y, 1.7, 0.45, 3).and_then(|b| b.kept_to(at - Vec3::Y * 0.4, Vec3::Y))),
        ] {
            let bite = bite.unwrap_or_else(|| panic!("no {name}"));
            assert!(bite.holds(at), "{name}: its middle isn't in it");
            for s in &bite.sides {
                assert!(s.past(at.as_dvec3()) < 0.0, "{name}: a side faces in");
                for c in bite.sides.iter().flat_map(|s| &s.corners) {
                    assert!(s.past(*c) < 1e-4, "{name}: a corner is {} past a side", s.past(*c));
                }
            }
            let tris: Vec<[Vec3; 3]> = bite.sides.iter().flat_map(|s| (1..s.corners.len() - 1).map(|k| [s.corners[0], s.corners[k], s.corners[k + 1]].map(|p| p.as_vec3())).collect::<Vec<_>>()).collect();
            assert!(gape(&tris) < 1e-3 && volume(&tris) > 0.5, "{name}: isn't closed");
        }
    }

    #[test]
    fn a_crater_in_the_ground_leaves_it_closed_and_as_much_smaller_as_the_crater() {
        // A block of ground, its top in triangles of all sizes; and craters
        // all over it, one over another.
        let ground = block(Vec3::new(-20.0, -8.0, -20.0), Vec3::new(20.0, 0.0, 20.0));
        let mut solid = own(&ground);
        let mut rand = numbers(5);
        for k in 0..40 {
            let was = volume(&all(&solid));
            let across = Vec3::new(rand() * 12.0 - 6.0, 0.0, rand() * 12.0 - 6.0);
            // (Wherever the ground's got to there.)
            let down = |p: Vec3| {
                let (a, b) = (p + Vec3::Y * 5.0, p - Vec3::Y * 7.9);
                let hits = solid.iter().filter(|(t, _)| crosses(a.as_dvec3(), b.as_dvec3(), &t.map(|p| p.as_dvec3())) == 1);
                hits.map(|(t, _)| {
                    let n = (t[1] - t[0]).cross(t[2] - t[0]);
                    a.y - (a - t[0]).dot(n) / n.y
                })
                .fold(f32::MIN, f32::max)
            };
            let at = across + Vec3::Y * down(across);
            let bite = Bite::blast(at, Vec3::Y, 1.0 + rand(), 0.5, k).and_then(|b| b.kept_to(Vec3::Y * -7.0, Vec3::Y)).expect("a bite");
            solid = taken(&solid, &bite, at + Vec3::Y * 0.1, &[]);
            let now = all(&solid);
            assert!(gape(&now) < 2e-3, "after {k}: gapes by {}", gape(&now));
            assert!(volume(&now) < was, "after {k}: no smaller");
        }
        assert!(solid.len() < 2400, "{} triangles for forty craters", solid.len());
        // (Straight down through it anywhere is into it once more than out
        // of it: there's no way in but through its surface.)
        let now = all(&solid);
        for _ in 0..4000 {
            let (x, z) = (rand() * 16.0 - 8.0, rand() * 16.0 - 8.0);
            let (from, to) = (Vec3::new(x, 5.0, z).as_dvec3(), Vec3::new(x, -7.9, z).as_dvec3());
            let into: i32 = now.iter().map(|t| crosses(from, to, &t.map(|p| p.as_dvec3()))).sum();
            assert_eq!(into, 1, "a way in at {x}, {z}");
        }
    }

    #[test]
    fn a_hole_through_a_wall_goes_all_the_way_and_has_edges() {
        let wall = block(Vec3::new(-4.0, 0.0, -0.15), Vec3::new(4.0, 3.0, 0.15));
        let at = Vec3::new(0.3, 1.4, 0.15);
        let bite = Bite::blast(at, Vec3::Z, 1.0, 0.8, 2).expect("a bite");
        let left = all(&taken(&own(&wall), &bite, at + Vec3::Z * 0.1, &[]));
        assert_eq!(open_edges(&left), 0);
        // (Through it where the middle was, and not at its foot.)
        let through = |p: Vec3| left.iter().any(|t| crosses((p + Vec3::Z).as_dvec3(), (p - Vec3::Z).as_dvec3(), &t.map(|p| p.as_dvec3())) != 0);
        assert!(!through(Vec3::new(0.31, 1.42, 0.0)) && through(Vec3::new(0.31, 0.12, 0.0)));
        let (was, now) = (volume(&wall), volume(&left));
        assert!(was - now > 0.4 && was - now < 1.0, "{} of it went", was - now);
    }

    #[test]
    fn a_doorway_cut_in_a_wall_is_square_and_what_is_left_is_in_few_triangles() {
        let wall = block(Vec3::new(-4.0, 0.0, -0.15), Vec3::new(4.0, 3.0, 0.15));
        let bite = Bite::block(Vec3::new(1.0, 1.0, 0.0), Quat::IDENTITY, Vec3::new(0.6, 1.1, 0.4)).expect("a bite");
        let left = all(&taken(&own(&wall), &bite, Vec3::new(1.0, 1.0, 0.3), &[]));
        assert_eq!(open_edges(&left), 0);
        assert!((volume(&wall) - volume(&left) - 1.2 * 2.1 * 0.3).abs() < 1e-3);
        assert!(left.len() <= 44, "{} triangles", left.len());
    }

    #[test]
    fn each_part_of_the_new_surface_is_one_of_the_things_it_was_inside() {
        // A block sunk in the ground, a crater by it that takes some of
        // both: each closed again on its own but for where they overlap,
        // which is one's or the other's and not both's.
        let mut solid = own(&block(Vec3::new(-10.0, -8.0, -10.0), Vec3::new(10.0, 0.0, 10.0)));
        solid.extend(block(Vec3::new(0.2, -0.5, -1.0), Vec3::new(2.2, 2.0, 1.0)).into_iter().map(|t| (t, 7)));
        let at = Vec3::new(0.0, 0.0, 0.1);
        let bite = Bite::blast(at, Vec3::Y, 1.5, 0.5, 4).expect("a bite");
        let left = taken(&solid, &bite, at + Vec3::Y * 0.1, &[]);
        let new = &left[left.len() - 60..];
        assert!(new.iter().any(|t| t.1 == 0) && new.iter().any(|t| t.1 == 7));
        // (None over another: from the bite's middle each way out, one side
        // at most is met.)
        let mut rand = numbers(9);
        for _ in 0..200 {
            let way = Vec3::new(rand() - 0.5, rand() - 0.5, rand() - 0.5).normalize();
            let to = at + Vec3::Y * 0.1 + way * 1.2;
            let into = left.iter().filter(|(t, _)| crosses((at + Vec3::Y * 0.1).as_dvec3(), to.as_dvec3(), &t.map(|p| p.as_dvec3())) == 1).count();
            assert!(into <= 2, "{into} faces that way");
        }
        // And from inside something, that's still known to be there.
        let sunk = own(&block(Vec3::splat(-1.0), Vec3::splat(1.0)));
        let bite = Bite::ball(Vec3::ZERO, 0.5, 1).expect("a bite");
        assert!(taken(&sunk, &bite, Vec3::ZERO, &[]).len() == 12, "nothing's known to be there");
        let hollow = all(&taken(&sunk, &bite, Vec3::ZERO, &[(0, 1)]));
        assert!(volume(&hollow) < 8.0 - 0.4 && open_edges(&hollow) == 0);
    }

    #[test]
    fn what_is_drawn_is_cut_as_what_is_solid_and_looks_as_it_did() {
        // A floor whose colour goes from one end to the other.
        let mut buf = MeshBuf::default();
        for (x, z) in [(-5.0, -5.0), (-5.0, 5.0), (5.0, 5.0), (5.0, -5.0)] {
            buf.positions.push([x, 0.0, z]);
            buf.normals.push([0.0, 1.0, 0.0]);
            buf.uvs.push([x, z]);
            buf.colors.push([(x + 5.0) / 10.0, 0.5, 0.5, 1.0]);
        }
        buf.indices = vec![0, 1, 2, 0, 2, 3];
        let bite = Bite::blast(Vec3::new(1.0, 0.0, 0.5), Vec3::Y, 1.5, 0.5, 8).expect("a bite");
        assert!(bite_mesh(&mut buf, &bite));
        assert!(!bite_mesh(&mut buf.clone(), &Bite::blast(Vec3::new(1.0, 9.0, 0.5), Vec3::Y, 1.5, 0.5, 8).expect("a bite")));
        let mut area = 0.0;
        for t in buf.indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| Vec3::from_array(buf.positions[i as usize]));
            assert!((b - a).cross(c - a).y > 0.0, "faces down");
            area += (b - a).cross(c - a).y * 0.5;
            assert!(!bite.holds((a + b + c) / 3.0 + Vec3::Y * 1e-3), "some of what was in it is left");
        }
        assert!((100.0 - area) > 4.0 && (100.0 - area) < 9.0, "{} of it went", 100.0 - area);
        for k in buf.indices.iter().map(|k| *k as usize) {
            let (p, uv) = (buf.positions[k], buf.uvs[k]);
            assert!((uv[0] - p[0]).abs() < 1e-3 && (uv[1] - p[2]).abs() < 1e-3 && (buf.colors[k][0] - (p[0] + 5.0) / 10.0).abs() < 1e-3);
        }
    }

    /// Triangles gone through one by one.
    struct Loose(Vec<[Vec3; 3]>);

    impl Solids for Loose {
        fn about(&mut self, _: Vec3, _: Vec3, out: &mut Vec<u32>) {
            out.clear();
            out.extend(0..self.0.len() as u32);
        }

        fn triangle(&self, i: u32) -> [Vec3; 3] {
            self.0[i as usize]
        }

        fn fixed(&self, _: u32) -> bool {
            false
        }
    }

    #[test]
    fn what_is_cut_off_from_the_ground_is_adrift_and_what_leans_on_something_is_not() {
        let ground = block(Vec3::new(-30.0, -8.0, -30.0), Vec3::new(30.0, 0.0, 30.0));
        // A post standing on the ground (not a corner shared with it), and
        // a beam across the top of it.
        let post = block(Vec3::new(-0.2, 0.0, -0.2), Vec3::new(0.2, 3.0, 0.2));
        let beam = block(Vec3::new(-2.0, 3.0, -0.1), Vec3::new(2.0, 3.2, 0.1));
        let at = Vec3::new(0.2, 1.5, 0.0);
        let bite = Bite::blast(at, Vec3::X, 0.7, 1.0, 1).expect("a bite");
        let left = all(&taken(&own(&post), &bite, at + Vec3::X * 0.05, &[]));
        assert_eq!(open_edges(&left), 0);
        let round: Vec<u32> = (0..left.len() as u32).collect();
        let mut world = Loose(left.iter().chain(&beam).chain(&ground).copied().collect());
        let lots = adrift(&mut world, &round, at, 14.0, 500);
        assert_eq!(lots.len(), 1, "one lot's adrift");
        let high = lots[0].iter().map(|i| world.0[*i as usize]).flatten().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)));
        assert!(high.0 > 1.5 && high.1 > 3.1, "the top of the post, and the beam on it: {high:?}");
        // With a post under the beam's end, nothing falls.
        world.0.extend(block(Vec3::new(1.7, 0.0, -0.1), Vec3::new(1.9, 3.0, 0.1)));
        assert!(adrift(&mut world, &round, at, 14.0, 500).is_empty());
        // And what hung in the air before still does.
        let mut world = Loose(left.iter().map(|t| t.map(|p| p + Vec3::Y * 5.0)).chain(ground).collect());
        assert!(adrift(&mut world, &round, at + Vec3::Y * 5.0, 14.0, 500).is_empty());
    }

    #[test]
    fn a_crater_costs_little_however_many_there_have_been() {
        // Sixty blasts about one spot: the ground there is no worse for
        // wear than so many craters.
        let mut solid = own(&block(Vec3::new(-20.0, -8.0, -20.0), Vec3::new(20.0, 0.0, 20.0)));
        let mut rand = numbers(1);
        for k in 0..60 {
            let at = Vec3::new(rand() * 2.0 - 1.0, -0.05 * k as f32, rand() * 2.0 - 1.0);
            if let Some(bite) = Bite::blast(at, Vec3::Y, 1.7, 0.45, k) {
                solid = taken(&solid, &bite, at + Vec3::Y * 0.4, &[]);
            }
        }
        assert!(solid.len() < 60 * 40, "{} triangles", solid.len());
    }
}
