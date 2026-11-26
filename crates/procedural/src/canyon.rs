//! A canyon: a gorge winding across a plateau of red rock, from a pool at
//! its head to another at its foot, a stream between them along its floor.
//!
//! Its walls go up in risers and benches (the harder beds standing out as
//! ledges), the same beds at the same heights all along, in bands of red,
//! orange and cream. Side canyons come into it at a slant, their floors
//! climbing at a grade to walk or drive from the gorge's floor to the rim:
//! the ways in and out of it. Rope bridges cross it from rim to rim where
//! asked for. Buttes stand here and there on the plateau, of the beds that
//! once lay over it. Cottonwoods grow by the stream, junipers on the
//! plateau, and boulders lie at the foot of the walls.
//!
//! It's a height field, as the terrain is (and its tools reshape it the
//! same): in plan, the gorge and each side canyon is a line of points with
//! a width, and the ground at a spot is as high as the nearest of them
//! leaves it: flat on a floor, up the wall's profile the further out from
//! the floor's edge (which the rock's roughness moves in and out).
//!
//! The start is on the floor at the gorge's head, by the pool; the goal's
//! wherever is furthest to walk to, usually far off across the plateau.
//! The nav graph is a grid of places to stand, as the terrain's is, with a
//! trail of them along the gorge and up each side canyon besides (their
//! floors are narrower than the grid is coarse), and the bridges. The
//! stream is shallow enough to wade anywhere; the pools are to swim.

use std::f32::consts::TAU;

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::islands::rope_bridge;
use super::mesh::{Builder, Mat, TreeKind, Uv, at, ball, flat, mix, rand, srgb, tree, vary};
use super::noise::{fbm, perlin};
use super::terrain::{Field, skirts, smoothstep, way};
use super::{NavGraph, World, finish, plural};
use crate::maze::Rng;

#[derive(Clone, Debug, PartialEq)]
pub struct CanyonSettings {
    /// Side length of the plateau it's cut into (m).
    pub size: f32,
    /// How deep the gorge is, rim to floor, and how wide its floor (m).
    pub depth: f32,
    pub width: f32,
    /// How much it winds, 0 (straight) to 1.
    pub winding: f32,
    /// Side canyons climbing out of it to the rim: how many.
    pub branches: u32,
    /// Rope bridges over it, rim to rim.
    pub bridges: u32,
    /// A stream along its floor, from a pool at its head to one at its
    /// foot (without: a dry wash).
    pub stream: bool,
    /// Trees, by the stream and scattered over the plateau: 0 to 1.
    pub trees: f32,
}

impl Default for CanyonSettings {
    fn default() -> Self {
        Self { size: 512.0, depth: 50.0, width: 32.0, winding: 0.6, branches: 4, bridges: 2, stream: true, trees: 0.5 }
    }
}

/// The walls: how far back they go for each metre up, overall; a riser
/// about every so far up (m), and how much of each riser's share of the
/// way back it takes (the rest is the bench above it).
const RUN: f32 = 0.45;
const BED: f32 = 17.0;
const RISER: f32 = 0.7;
/// A side canyon's floor climbs this steeply (rise over run), if there's
/// room for it to; steeper than the second, it's not cut at all.
const GRADE: (f32, f32) = (0.2, 0.5);
/// The stream: half its bed's width, how far below the floor the water
/// lies and how deep it is (to wade), and how much deeper the pools (to
/// swim).
const BED_HALF: f32 = 3.2;
const WATER: (f32, f32) = (0.25, 0.5);
const POOL: f32 = 1.7;
/// How deep the wash is, where there's no stream.
const WASH: f32 = 0.3;
/// A bridge's width (m).
const BRIDGE: f32 = 2.2;

/// A stretch of canyon in plan: the gorge, or a side canyon off it. Its
/// middle line, and at each point of it half the floor's width, how high
/// the floor is (as a share of the depth) and how far out from the floor's
/// edge the gorge's wall is that high ([`out_at`]: its own walls go on up
/// from there, so the same beds stand out at the same heights).
struct Reach {
    line: Vec<Vec2>,
    half: Vec<f32>,
    floor: Vec<f32>,
    out: Vec<f32>,
}

impl Reach {
    /// `v` at `u` along the line (a point's number, and how far on towards
    /// the next).
    fn along(v: &[f32], u: f32) -> f32 {
        let k = (u as usize).min(v.len() - 2);
        v[k] + (v[k + 1] - v[k]) * (u - k as f32)
    }

    fn point(&self, u: f32) -> Vec2 {
        let k = (u as usize).min(self.line.len() - 2);
        self.line[k].lerp(self.line[k + 1], u - k as f32)
    }

    fn length(&self) -> f32 {
        self.line.windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    /// The furthest any of its ground is from its middle line.
    fn reach(&self, depth: f32) -> f32 {
        self.half.iter().copied().fold(0.0, f32::max) + RUN * depth + 10.0
    }
}

/// How high the wall is (as a share of the depth) `e` metres out from the
/// floor's edge: `risers` steep faces, a bench above each but the last.
fn wall(e: f32, depth: f32, risers: u32) -> f32 {
    let u = e / (RUN * depth);
    if u <= 0.0 {
        return 0.0;
    }
    if u >= 1.0 {
        return 1.0;
    }
    let x = u * risers as f32;
    (x.floor() + smoothstep(0.0, RISER, x.fract())) / risers as f32
}

/// The furthest out from the floor's edge the wall is still no higher than
/// `share` of the depth.
fn out_at(share: f32, depth: f32, risers: u32) -> f32 {
    let (mut lo, mut hi) = (0.0, RUN * depth);
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        if wall(mid, depth, risers) <= share + 1e-4 { lo = mid } else { hi = mid }
    }
    lo
}

/// For each corner of the grid (`n` each way, `step` apart) within `reach`
/// of the line: how far it is from it, and where along it the nearest
/// point is (a point's number, and how far on towards the next). Further
/// off: infinitely far.
fn nearest(line: &[Vec2], n: usize, step: f32, reach: f32) -> Vec<(f32, f32)> {
    let mut near = vec![(f32::INFINITY, 0.0); n * n];
    let index = |v: f32| ((v / step).floor().max(0.0) as usize).min(n - 1);
    for (k, w) in line.windows(2).enumerate() {
        let (a, c) = (w[0], w[1]);
        let (lo, hi) = (a.min(c) - Vec2::splat(reach), a.max(c) + Vec2::splat(reach));
        let len2 = a.distance_squared(c).max(1e-6);
        for j in index(lo.y)..=index(hi.y + step) {
            for i in index(lo.x)..=index(hi.x + step) {
                let p = Vec2::new(i as f32, j as f32) * step;
                let t = ((p - a).dot(c - a) / len2).clamp(0.0, 1.0);
                let d = p.distance(a.lerp(c, t));
                if d <= reach && d < near[j * n + i].0 {
                    near[j * n + i] = (d, k as f32 + t);
                }
            }
        }
    }
    near
}

/// The rock's colour at height `y`: beds a few metres thick, each its own
/// red, orange or cream, dipping a little this way and that.
fn strata(y: f32, depth: f32, p: Vec2, seed: u32) -> LinearRgba {
    const BEDS: [(f32, f32, f32); 7] =
        [(0.72, 0.36, 0.22), (0.82, 0.50, 0.30), (0.60, 0.27, 0.19), (0.87, 0.68, 0.48), (0.76, 0.42, 0.28), (0.68, 0.33, 0.24), (0.80, 0.58, 0.40)];
    let thick = (depth / 9.0).clamp(2.5, 7.0);
    let bed = (y + 1.5 * perlin(p / 70.0, seed ^ 0x51)) / thick;
    let pick = |k: i32| {
        let h = (k as u32).wrapping_mul(0x9E37_79B9) ^ seed;
        let h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        let (r, g, b) = BEDS[((h >> 9) % BEDS.len() as u32) as usize];
        srgb(r, g, b)
    };
    let k = bed.floor();
    mix(pick(k as i32), pick(k as i32 + 1), smoothstep(0.75, 1.0, bed - k))
}

pub fn generate(s: &CanyonSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x00CA_4701);
    let nseed = rng.next_u64() as u32;
    let size = s.size.clamp(192.0, 1024.0);
    let depth = s.depth.clamp(8.0, size * 0.16);
    let width = s.width.clamp(16.0, size * 0.2);
    let winding = s.winding.clamp(0.0, 1.0);
    let risers = ((depth / BED).round() as u32).clamp(1, 6);
    let cells = ((size / 2.0).round() as usize).clamp(96, 384);
    let n = cells + 1;
    let step = size / cells as f32;

    // The gorge, from its head to its foot: across the plateau, winding.
    let edge = RUN * depth + width * 0.75 + 20.0;
    let (x0, x1) = (edge, size - edge);
    let amp = winding * 0.16 * size;
    let (l1, l2) = (size * rand(&mut rng, 0.55, 0.8), size * rand(&mut rng, 0.3, 0.4));
    let (f1, f2, f3) = (rand(&mut rng, 0.0, TAU), rand(&mut rng, 0.0, TAU), rand(&mut rng, 0.0, TAU));
    let z = |x: f32| size * 0.5 + amp * (0.7 * (TAU * x / l1 + f1).sin() + 0.3 * (TAU * x / l2 + f2).sin());
    let count = (((x1 - x0) / 6.0).ceil() as usize).max(4);
    let line: Vec<Vec2> = (0..=count).map(|k| x0 + (x1 - x0) * k as f32 / count as f32).map(|x| Vec2::new(x, z(x))).collect();
    let mut far = 0.0;
    let half: Vec<f32> = line
        .windows(2)
        .map(|w| w[0].distance(w[1]))
        .chain([0.0])
        .map(|d| {
            let h = (width * 0.5 * (1.0 + 0.28 * (far / (2.2 * width + 30.0) + f3).sin())).max(8.0);
            far += d;
            h
        })
        .collect();
    let gorge = Reach { floor: vec![0.0; line.len()], out: vec![0.0; line.len()], line, half };

    // The side canyons: each off the gorge at a slant, as far as it takes
    // to climb to the rim (or as there's room). Those on one side all slant
    // towards the gorge's foot, those on the other towards its head (so
    // none crosses another), each from where there's room that way.
    let mut reaches = vec![gorge];
    let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let wide = (width * 0.3).clamp(5.0, 12.0);
    let keep = RUN * depth * 0.5 + wide + 16.0;
    let branches = s.branches.min(8);
    // (How far it is from the gorge to the plateau's edge on each side, at
    // the least: those of a side all slant alike, by that.)
    let (least, most) = reaches[0].line.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)));
    for k in 0..branches {
        let (side, onward) = if k % 2 == 0 { (side, 1.0) } else { (-side, -1.0) };
        let gorge = &reaches[0];
        let last = gorge.line.len() - 1;
        let turn = (k / 2) as f32 + 0.5 + rand(&mut rng, -0.25, 0.25);
        let share = if onward > 0.0 { 0.08 } else { 0.38 } + 0.54 * turn / branches.div_ceil(2) as f32;
        let i = ((share * last as f32) as usize).clamp(1, last - 1);
        let from = gorge.line[i];
        let along = (gorge.line[i + 1] - gorge.line[i - 1]).normalize_or(Vec2::X);
        let across = along.perp() * side;
        // (Its floor's level until it's out of the gorge's own.)
        let level = gorge.half[i] * 1.2;
        let want = depth / GRADE.0 + level;
        // How much of a slant it takes to fit before the plateau's edge.
        let room = if across.y > 0.0 { size - keep - most } else { least - keep };
        let slant = (room / want).clamp(0.4, 0.95);
        let dir = (across * slant + along * (onward * (1.0 - slant * slant).sqrt())).normalize();
        // (And as far as that goes before the edge.)
        let room = [(dir.x, from.x), (dir.y, from.y)]
            .into_iter()
            .map(|(d, o)| if d > 1e-3 { (size - keep - o) / d } else if d < -1e-3 { (o - keep) / -d } else { f32::MAX })
            .fold(f32::MAX, f32::min);
        let long = want.min(room * 0.96);
        if long - level < depth / GRADE.1 {
            continue;
        }
        let points = ((long / 6.0).ceil() as usize).max(4);
        let (sway, turns, phase) = (rand(&mut rng, 0.02, 0.05) * long, rand(&mut rng, 1.0, 2.2), rand(&mut rng, 0.0, TAU));
        let line: Vec<Vec2> = (0..=points)
            .map(|j| j as f32 / points as f32)
            .map(|t| from + dir * (long * t) + dir.perp() * (sway * (TAU * turns * t + phase).sin() * smoothstep(0.0, 0.25, t)))
            .collect();
        let floor: Vec<f32> = (0..=points).map(|j| ((long * j as f32 / points as f32 - level) / (long - level)).clamp(0.0, 1.0)).collect();
        let out = floor.iter().map(|f| out_at(*f, depth, risers)).collect();
        let half = (0..=points).map(|j| wide * (1.0 - 0.3 * j as f32 / points as f32)).collect();
        reaches.push(Reach { line, half, floor, out });
    }

    // The stream, from the pool at the gorge's head to the one at its
    // foot: down one side of the floor or the other (the trail's down the
    // middle), crossing over now and then.
    let gorge = &reaches[0];
    let last = gorge.line.len() - 1;
    let bed = BED_HALF.min(0.3 * gorge.half.iter().copied().fold(f32::MAX, f32::min));
    let stream: Vec<Vec2> = (0..=last)
        .map(|k| {
            let along = (gorge.line[(k + 1).min(last)] - gorge.line[k.saturating_sub(1)]).normalize_or(Vec2::X);
            let room = (gorge.half[k] - bed - 1.0).max(0.0) * smoothstep(0.0, 4.0, k.min(last - k) as f32);
            let side = (k as f32 * 6.0 / 34.0 + f2).sin();
            gorge.line[k] + along.perp() * (room * side.signum() * side.abs().powf(0.3))
        })
        .collect();
    let pools = [(gorge.line[0], gorge.half[0] * 0.62), (gorge.line[last], gorge.half[last] * 0.62)];
    let wet = s.stream;
    let water = if wet { -WATER.0 } else { f32::NEG_INFINITY };

    // Buttes standing on the plateau, clear of the canyons and of each
    // other: where, how wide at the foot, how high.
    let mut buttes: Vec<(Vec2, f32, f32)> = Vec::new();
    for _ in 0..((size / 110.0).powi(2) as usize) {
        let high = rand(&mut rng, 0.25, 0.6) * depth.clamp(24.0, 70.0);
        let r = RUN * high + rand(&mut rng, 7.0, 18.0);
        let c = Vec2::new(rand(&mut rng, r + 12.0, size - r - 12.0), rand(&mut rng, r + 12.0, size - r - 12.0));
        let off = |line: &[Vec2]| line.windows(2).map(|w| c.distance(w[0].lerp(w[1], ((c - w[0]).dot(w[1] - w[0]) / w[0].distance_squared(w[1]).max(1e-6)).clamp(0.0, 1.0)))).fold(f32::MAX, f32::min);
        if reaches.iter().all(|reach| off(&reach.line) > reach.reach(depth) + r + 6.0) && buttes.iter().all(|(o, q, _)| o.distance(c) > q + r + 12.0) {
            buttes.push((c, r, high));
        }
    }

    // The ground's heights: the plateau, cut as deep as the nearest
    // stretch of canyon leaves it.
    let nears: Vec<Vec<(f32, f32)>> = reaches.iter().map(|r| nearest(&r.line, n, step, r.reach(depth))).collect();
    let by_stream = nearest(&stream, n, step, 26.0);
    let mut h = vec![0.0f32; n * n];
    let mut share = vec![1.0f32; n * n];
    for j in 0..n {
        for i in 0..n {
            let v = j * n + i;
            let p = Vec2::new(i as f32, j as f32) * step;
            // (The rock's roughness: alcoves and buttresses.)
            let rough = 3.2 * fbm(p / 26.0, 3, 0.5, nseed) + 0.9 * perlin(p / 6.5, nseed ^ 0x33);
            let mut f = 1.0f32;
            for (r, near) in reaches.iter().zip(&nears) {
                let (d, u) = near[v];
                if !d.is_finite() {
                    continue;
                }
                let floor = Reach::along(&r.floor, u);
                let e = d - Reach::along(&r.half, u) + rough;
                f = f.min(if e <= 0.0 { floor } else { wall(e + Reach::along(&r.out, u), depth, risers).max(floor) });
            }
            let top = depth + 2.6 * fbm(p / 130.0, 3, 0.5, nseed ^ 0x71) + 0.5 * perlin(p / 17.0, nseed ^ 0x72);
            let mut y = f * top + 0.18 * (1.0 - f) * perlin(p / 5.0, nseed ^ 0x34);
            y += buttes.iter().map(|(c, r, high)| high * wall(r - p.distance(*c) + rough * 0.5, *high, 2)).sum::<f32>();
            // The stream's bed, and the pools at its ends (dry: a wash).
            if f < 0.02 {
                let stream = smoothstep(bed, bed * 0.35, by_stream[v].0);
                let pool = if wet { pools.iter().map(|(c, r)| smoothstep(*r, r * 0.45, p.distance(*c))).fold(0.0, f32::max) } else { 0.0 };
                y -= if wet { WATER.0 + WATER.1 } else { WASH } * stream.max(pool) + POOL * pool;
            }
            (h[v], share[v]) = (y, f);
        }
    }
    let field = Field { n, step, h };

    // The ground, coloured by what it is: the beds showing in the walls,
    // dust on the benches and the side canyons' floors, sand on the
    // gorge's (green by the stream), scrub on the plateau.
    let mut b = Builder::default();
    let (mut pos, mut normals, mut colors) = (Vec::with_capacity(n * n), Vec::with_capacity(n * n), Vec::with_capacity(n * n));
    let sand = srgb(0.84, 0.72, 0.52);
    for j in 0..n {
        for i in 0..n {
            let v = j * n + i;
            let p = Vec2::new(i as f32, j as f32) * step;
            let y = field.at(i, j);
            let nrm = field.normal(i, j);
            let rock = strata(y, depth, p, nseed);
            let patch = perlin(p / 48.0, nseed ^ 0x77) + 0.4 * perlin(p / 11.0, nseed ^ 0x78);
            let scrub = mix(srgb(0.78, 0.6, 0.42), srgb(0.6, 0.6, 0.4), 0.35 + patch);
            let green = if wet { smoothstep(bed + 6.0, bed + 1.0, by_stream[v].0) } else { 0.0 };
            let low = mix(mix(sand, srgb(0.46, 0.57, 0.3), green * 0.85), srgb(0.5, 0.4, 0.3), smoothstep(-WATER.0 + 0.15, -WATER.0 - 0.2, y));
            let ground = mix(low, mix(mix(rock, sand, 0.45), scrub, smoothstep(0.9, 0.99, share[v])), smoothstep(0.01, 0.06, share[v]));
            pos.push(at(p, y));
            normals.push(nrm);
            colors.push(mix(ground, rock, smoothstep(0.9, 0.72, nrm.y)));
        }
    }
    b.grid(Mat::Plain, n, &pos, &normals, &colors, true);
    skirts(&mut b, n, &pos, -8.0, srgb(0.5, 0.3, 0.22));
    if wet {
        let sheet = [Vec3::new(0.0, water, 0.0), Vec3::new(size, water, 0.0), Vec3::new(size, water, size), Vec3::new(0.0, water, size)];
        b.poly(Mat::Water, &sheet, Vec3::Y, LinearRgba::WHITE, Uv::World, false);
    }

    // Places to stand: a grid of them, where the ground's dry and near
    // enough level, joined where the way between is walked (the stream
    // waded, not the pools).
    let wade = water - WATER.1 - 0.2;
    let dry = |y: f32| y > water + 0.05;
    let spacing = (size / 64.0).clamp(5.0, 10.0);
    let m = (size / spacing) as usize + 1;
    let mut nav = NavGraph::default();
    let mut id = vec![u32::MAX; m * m];
    let point = |a: usize, c: usize| (Vec2::new(a as f32, c as f32) * spacing).clamp(Vec2::splat(1.0), Vec2::splat(size - 1.0));
    let level = |p: Vec2| field.normal((p.x / step).round() as usize, (p.y / step).round() as usize).y > 0.75;
    for c in 0..m {
        for a in 0..m {
            let p = point(a, c);
            let y = field.sample(p);
            if dry(y) && level(p) {
                id[c * m + a] = nav.add_node(at(p, y));
            }
        }
    }
    for c in 0..m {
        for a in 0..m {
            for (da, dc) in [(1i32, 0i32), (0, 1), (1, 1), (-1, 1)] {
                let (na, nc) = (a as i32 + da, c as i32 + dc);
                if na < 0 || na >= m as i32 || nc >= m as i32 {
                    continue;
                }
                let (from, to) = (id[c * m + a], id[nc as usize * m + na as usize]);
                if from != u32::MAX && to != u32::MAX && let Some((via, cost)) = way(&field, point(a, c), point(na as usize, nc as usize), wade) {
                    nav.add_edge_cost(from, to, via, cost);
                }
            }
        }
    }
    // The trails: along the gorge and up each side canyon, a place every
    // so far, each joined to the next and to the grid's about it.
    let grid = nav.nodes.len();
    let mut start = None;
    for (which, r) in reaches.iter().enumerate() {
        let hops = ((r.length() / spacing).ceil() as usize).max(2);
        let mut prev: Option<u32> = None;
        for k in 0..=hops {
            let p = r.point(k as f32 / hops as f32 * (r.line.len() - 1) as f32);
            let y = field.sample(p);
            if !dry(y) || !level(p) {
                continue;
            }
            let here = nav.add_node(at(p, y));
            let about = (p / spacing).round();
            for (da, dc) in [(-1i32, -1i32), (0, -1), (1, -1), (-1, 0), (0, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                let (a, c) = (about.x as i32 + da, about.y as i32 + dc);
                if a < 0 || c < 0 || a >= m as i32 || c >= m as i32 || id[c as usize * m + a as usize] == u32::MAX {
                    continue;
                }
                if let Some((via, cost)) = way(&field, p, point(a as usize, c as usize), wade) {
                    nav.add_edge_cost(here, id[c as usize * m + a as usize], via, cost);
                }
            }
            if let Some(prev) = prev
                && let Some((via, cost)) = way(&field, flat(nav.nodes[prev as usize]), p, wade)
            {
                nav.add_edge_cost(prev, here, via, cost);
            }
            // (The start: the first of the gorge's, by the pool at its head.)
            if which == 0 && start.is_none() {
                start = Some(here);
            }
            prev = Some(here);
        }
    }
    let Some(start) = start else {
        return Err("No room on the canyon's floor to start on: a wider floor, or less depth, would make some".into());
    };

    // Bridges, rim to rim: each from the lip of one wall straight across
    // to the other's, joined to the nearest places on the grid. Wherever
    // along the gorge both lips are up on the plateau (no side canyon
    // coming in), as many as asked for, spread out.
    let gorge = &reaches[0];
    let spots: Vec<(usize, Vec3, Vec3)> = (2..last - 1)
        .filter_map(|i| {
            let across = (gorge.line[i + 1] - gorge.line[i - 1]).normalize_or(Vec2::X).perp();
            // A lip: where, going out from the middle, the ground first
            // comes up to what it is well back from the edge. A little
            // back from it, the bridge's end.
            let back = gorge.half[i] + RUN * depth + 8.0;
            let lip = |way: f32| {
                let top = field.sample(gorge.line[i] + across * (way * back));
                let out = (0..).map(|t| t as f32 * 0.5).find(|out| *out >= back || field.sample(gorge.line[i] + across * (way * out)) > top - 0.6)?;
                let p = gorge.line[i] + across * (way * (out + 0.9));
                (top > depth * 0.9 && out < back).then(|| at(p, field.sample(p)))
            };
            let (p, q) = (lip(-1.0)?, lip(1.0)?);
            // (Level, near enough, and nothing but the gorge under it.)
            let over = |t: f32| field.sample(flat(p.lerp(q, t))) < p.lerp(q, t).y - 3.0;
            ((p.y - q.y).abs() < 5.0 && (1..20).map(|t| t as f32 / 20.0).all(over)).then_some((i, p, q))
        })
        .collect();
    let mut bridges = 0;
    let mut ends: Vec<Vec3> = Vec::new();
    let most = s.bridges.min(6);
    for k in 0..most {
        let want = last as f32 * (k as f32 + 0.5 + rand(&mut rng, -0.2, 0.2)) / most as f32;
        // (Somewhere to walk to it from at each end, and not by another.)
        let on_rim = |p: Vec3| {
            let k = nav.nearest(p).filter(|k| (*k as usize) < grid && nav.nodes[*k as usize].distance(p) < spacing * 1.7)?;
            way(&field, flat(nav.nodes[k as usize]), flat(p), wade).map(|_| k)
        };
        let free = spots.iter().filter(|(_, p, q)| ends.iter().all(|e| e.distance(*p) > 45.0 && e.distance(*q) > 45.0));
        let nearest = free.filter_map(|(i, p, q)| Some((*i, *p, *q, on_rim(*p)?, on_rim(*q)?))).min_by(|a, c| (a.0 as f32 - want).abs().total_cmp(&(c.0 as f32 - want).abs()));
        let Some((_, p, q, a, c)) = nearest else { break };
        let mut via = vec![p];
        via.extend(rope_bridge(&mut b, p, q, BRIDGE, &mut rng));
        via.push(q);
        nav.add_narrow(a, c, via, BRIDGE);
        ends.extend([p, q]);
        bridges += 1;
    }

    // Cottonwoods by the stream (or the wash), junipers on the plateau,
    // boulders at the foot of the walls; none where the trails go, nor at
    // a bridge's end.
    let clear = |p: Vec3, by: f32| {
        let on_trail = reaches.iter().zip(&nears).any(|(r, near)| {
            let (d, u) = near[((p.z / step).round() as usize).min(n - 1) * n + ((p.x / step).round() as usize).min(n - 1)];
            d < by + 2.5 && Reach::along(&r.floor, u) < 0.999
        });
        !on_trail && ends.iter().all(|e| e.distance(p) > 7.0) && p.distance(nav.nodes[start as usize]) > 9.0
    };
    let mut trees = 0;
    if s.trees > 0.0 {
        let gorge = &reaches[0];
        for k in 0..stream.len() - 1 {
            for bank in [-1.0f32, 1.0] {
                if !rng.chance(s.trees * 0.75) {
                    continue;
                }
                let along = (stream[k + 1] - stream[k]).normalize_or(Vec2::X);
                let p = stream[k].lerp(stream[k + 1], rand(&mut rng, 0.0, 1.0)) + along.perp() * (bank * rand(&mut rng, bed + 1.5, bed + 9.0));
                let spot = at(p, field.sample(p));
                if nears[0][((p.y / step).round() as usize).min(n - 1) * n + ((p.x / step).round() as usize).min(n - 1)].0 > gorge.half[k] - 1.5 || spot.y < -0.05 || !clear(spot, 0.0) {
                    continue;
                }
                tree(&mut b, spot, rand(&mut rng, 5.0, 9.5), TreeKind::Round, &mut rng);
                trees += 1;
            }
        }
        let apart = 13.0;
        let across = (size / apart) as usize;
        for c in 0..across {
            for a in 0..across {
                let p = (Vec2::new(a as f32, c as f32) + Vec2::new(rand(&mut rng, 0.1, 0.9), rand(&mut rng, 0.1, 0.9))) * apart;
                let clump = (0.4 + 1.5 * perlin(p / 80.0, nseed ^ 0x99)).clamp(0.0, 1.0);
                if !rng.chance(s.trees * 0.45 * clump) {
                    continue;
                }
                let spot = at(p, field.sample(p));
                if spot.y < depth * 0.9 || !level(p) || !clear(spot, 2.0) || p.min_element() < 4.0 || p.max_element() > size - 4.0 {
                    continue;
                }
                tree(&mut b, spot, rand(&mut rng, 2.8, 5.0), TreeKind::Conifer, &mut rng);
                trees += 1;
            }
        }
    }
    let gorge = &reaches[0];
    for _ in 0..(gorge.length() / 7.0) as usize {
        let u = rand(&mut rng, 0.0, last as f32);
        let k = (u as usize).min(last - 1);
        let along = (gorge.line[k + 1] - gorge.line[k]).normalize_or(Vec2::X);
        let r = rand(&mut rng, 0.5, 1.9);
        let out = if rng.chance(0.5) { 1.0 } else { -1.0 } * (Reach::along(&gorge.half, u) - r - rand(&mut rng, 0.0, 3.5));
        let p = gorge.point(u) + along.perp() * out;
        let spot = at(p, field.sample(p));
        if spot.y < -0.05 || spot.y > 0.6 || !clear(spot, r) {
            continue;
        }
        let color = vary(strata(rand(&mut rng, 0.3, 1.0) * depth, depth, p, nseed), &mut rng, 0.08);
        let size = Vec3::new(r * rand(&mut rng, 0.8, 1.3), r * rand(&mut rng, 0.55, 0.9), r * rand(&mut rng, 0.8, 1.3));
        ball(&mut b, Mat::Plain, spot + Vec3::Y * size.y * 0.35, size, 6, color, true);
    }

    let side_canyons = reaches.len() - 1;
    let summary = format!("{:.0} m deep", depth);
    let mut details = format!("{size:.0} m across · a gorge {depth:.0} m deep and {:.0} m long", reaches[0].length());
    for (count, one, many) in [(side_canyons, "side canyon", "side canyons"), (bridges, "bridge", "bridges"), (trees, "tree", "trees")] {
        if count > 0 {
            details += &format!(" · {}", plural(count, one, many));
        }
    }
    // The goal: as far as there is to walk, on the plateau or along the
    // gorge's floor (not out along some ledge).
    let (dist, _) = nav.dijkstra(start);
    let open = |p: Vec3| {
        let f = share[((p.z / step).round() as usize).min(n - 1) * n + ((p.x / step).round() as usize).min(n - 1)];
        !(0.02..0.985).contains(&f)
    };
    let goal = (0..nav.nodes.len()).filter(|k| dist[*k].is_finite() && open(nav.nodes[*k])).max_by(|a, c| dist[*a].total_cmp(&dist[*c])).map(|k| k as u32);
    let mut world = finish(b, nav, start, goal, summary, details);
    world.water = wet.then_some(water);
    Ok(world)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;

    /// The lowest of the ground: of what faces up (not the base under it
    /// all, nor a boulder's underside).
    fn lowest(w: &World) -> f32 {
        let up = w.collision.iter().filter(|t| (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero().y > 0.5);
        up.flatten().map(|p| p.y).fold(f32::MAX, f32::min)
    }

    #[test]
    fn the_walls_go_up_in_risers_and_benches() {
        let (depth, risers) = (60.0, 3);
        let run = RUN * depth;
        assert_eq!(wall(-1.0, depth, risers), 0.0);
        assert_eq!(wall(run + 1.0, depth, risers), 1.0);
        // Never down, going out from the floor; and level on the bench
        // above each riser but the last.
        let heights: Vec<f32> = (0..=600).map(|k| wall(run * k as f32 / 600.0, depth, risers)).collect();
        assert!(heights.windows(2).all(|w| w[1] >= w[0]));
        for j in 1..risers {
            let bench = j as f32 / risers as f32;
            for part in [RISER + 0.02, 0.9, 0.99] {
                let e = run * (j as f32 - 1.0 + part) / risers as f32;
                assert!((wall(e, depth, risers) - bench).abs() < 1e-5, "{e} m out: {}", wall(e, depth, risers));
            }
        }
        // Where it's so high: no higher there, higher just beyond.
        for share in [0.0, 0.2, 1.0 / 3.0, 0.5, 0.9] {
            let e = out_at(share, depth, risers);
            assert!(wall(e, depth, risers) <= share + 2e-4 && wall(e + 0.5, depth, risers) > share, "{share}: {e} m out");
        }
        assert!((out_at(1.0, depth, risers) - run).abs() < 0.01);
    }

    #[test]
    fn the_stream_is_waded_and_the_pools_swum() {
        for seed in 0..3 {
            let s = CanyonSettings::default();
            let w = generate(&s, seed).unwrap();
            let water = w.water.expect("a stream");
            assert_eq!(water, -WATER.0);
            // The start's dry, on the floor; the pools go down to where
            // it's a swim, and nothing's lower.
            let start = w.nav.nodes[w.start as usize];
            assert!(start.y > water && start.y < 0.5, "seed {seed}: the start's at {start}");
            assert!((lowest(&w) + WATER.0 + WATER.1 + POOL).abs() < 0.2, "seed {seed}: down to {}", lowest(&w));
            // No way's deeper than the stream is: every one's ground is
            // above where the body would float.
            for e in w.nav.edges.iter().filter(|e| e.a != e.b) {
                let ends = [w.nav.nodes[e.a as usize], w.nav.nodes[e.b as usize]];
                assert!(ends.iter().chain(&e.via).all(|p| p.y > water - WATER.1 - 0.2), "seed {seed}: a way through a pool");
            }
            // Without the stream: a dry wash, nothing to wade.
            let dry = generate(&CanyonSettings { stream: false, ..s }, seed).unwrap();
            assert!(dry.water.is_none() && lowest(&dry) > -WASH - 0.2, "seed {seed}: {}", lowest(&dry));
            assert!(dry.meshes[Mat::Water as usize].indices.is_empty() && !w.meshes[Mat::Water as usize].indices.is_empty());
        }
    }

    #[test]
    fn the_side_canyons_are_the_ways_up_to_the_rim() {
        for seed in 0..4 {
            // With them, most of the plateau is walked to from the floor,
            // and the goal's a good way off.
            let s = CanyonSettings { bridges: 0, ..CanyonSettings::default() };
            let w = generate(&s, seed).unwrap();
            let (dist, _) = w.nav.dijkstra(w.start);
            let up: Vec<usize> = (0..w.nav.nodes.len()).filter(|k| w.nav.nodes[*k].y > s.depth * 0.9).collect();
            let reached = up.iter().filter(|k| dist[**k].is_finite()).count();
            assert!(up.len() > 1000 && reached * 10 > up.len() * 9, "seed {seed}: {reached} of {} places on the plateau", up.len());
            assert!(w.route > s.size * 0.8, "seed {seed}: the goal's {} m off", w.route);
            // Without, there's no way out: the goal's at the gorge's foot.
            let shut = generate(&CanyonSettings { branches: 0, ..s.clone() }, seed).unwrap();
            let (dist, _) = shut.nav.dijkstra(shut.start);
            assert!((0..shut.nav.nodes.len()).all(|k| !dist[k].is_finite() || shut.nav.nodes[k].y < 1.0), "seed {seed}: out of a gorge with no way out");
            let (a, c) = (shut.nav.nodes[shut.start as usize], shut.nav.nodes[shut.goal as usize]);
            assert!(c.y < 1.0 && a.distance(c) > s.size * 0.5, "seed {seed}: from {a} to {c}");
        }
    }

    #[test]
    fn the_goal_is_on_the_plateau_or_the_floor_not_out_on_a_ledge() {
        for seed in 0..12 {
            let s = CanyonSettings { depth: 70.0, branches: 6, ..CanyonSettings::default() };
            let w = generate(&s, seed).unwrap();
            let goal = w.nav.nodes[w.goal as usize].y;
            assert!(goal < 1.0 || goal > s.depth * 0.9, "seed {seed}: the goal's {goal} m up");
        }
    }

    #[test]
    fn bridges_cross_from_rim_to_rim() {
        let mut built = 0;
        for seed in 0..4 {
            let s = CanyonSettings { bridges: 3, branches: 2, ..CanyonSettings::default() };
            let w = generate(&s, seed).unwrap();
            let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
            for e in w.nav.edges.iter().filter(|e| e.width == BRIDGE) {
                built += 1;
                // From the plateau to the plateau, the gorge's floor under
                // the middle of it, and its deck to stand on all along.
                let (a, c) = (w.nav.nodes[e.a as usize], w.nav.nodes[e.b as usize]);
                assert!(a.y > s.depth * 0.85 && c.y > s.depth * 0.85, "seed {seed}: from {a} to {c}");
                assert!(e.cost > s.width, "seed {seed}: {} m long", e.cost);
                let mid = e.via[e.via.len() / 2];
                let under = world.raycast_static(mid - Vec3::Y * 1.0, mid - Vec3::Y * 200.0).expect("ground under it").0 * 199.0;
                assert!(under > s.depth * 0.7, "seed {seed}: {under} m over the ground at {mid}");
                for p in &e.via {
                    let deck = world.raycast_static(*p + Vec3::Y * 0.8, *p - Vec3::Y * 0.8).map(|hit| hit.0 * 1.6);
                    assert!(deck.is_some_and(|d| (d - 0.8).abs() < 0.3), "seed {seed}: no deck at {p}: {deck:?}");
                }
            }
        }
        assert!(built >= 6, "{built} bridges");
    }

    #[test]
    fn its_cut_no_deeper_or_wider_than_fits() {
        // Asked for far more than there's room for: it's made all the
        // same, the plateau no higher than a sixth of the size (and the
        // buttes on it).
        let w = generate(&CanyonSettings { size: 256.0, depth: 900.0, width: 900.0, ..CanyonSettings::default() }, 2).unwrap();
        let (dist, _) = w.nav.dijkstra(w.start);
        assert!(w.max.y < 256.0 * 0.16 + 40.0 && dist[w.goal as usize].is_finite(), "{} high", w.max.y);
    }
}
