//! Columns: pillars of rock hanging in the air, far above ground that's
//! there to be seen but never reached (the world's fall limit is above it:
//! fall, and it's back to the last pillar stood on).
//!
//! A way of hops from the start to the goal, each within a plain running
//! jump (at walking pace) of the one before, crosses the field from one
//! corner to the other; the rest of the pillars are put where they fit,
//! no nearer each other than the gap asked for, which runs from a step
//! across to wider than any jump (to be crossed by the grapple's rope).
//! Their tops vary in height by as much as asked; each goes down so far
//! (and no further than the ground). The nav graph has a node on each top,
//! jump edges to those within a jump, and one-way drops to those lower
//! down within reach.

use bevy::math::{Vec2, Vec3};

use super::mesh::{Builder, Mat, Uv, at, mix, outward, rand, scale, signed_area, srgb};
use super::noise::perlin;
use super::stairs::{BlockShape, outline};
use super::{NavGraph, World, finish, plural};
use crate::maze::Rng;
use crate::player::GRAVITY;

#[derive(Clone, Debug, PartialEq)]
pub struct ColumnSettings {
    /// How many pillars.
    pub count: u32,
    /// How wide they are, from the narrowest to the widest (m).
    pub narrowest: f32,
    pub widest: f32,
    /// The least gap between neighbours, edge to edge (m), the way across
    /// aside.
    pub gap: f32,
    /// How much their tops vary in height, and how far down each goes (m).
    pub vary: f32,
    pub depth: f32,
    pub shape: BlockShape,
    /// How far below the lowest top the ground lies (m).
    pub ground: f32,
}

impl Default for ColumnSettings {
    fn default() -> Self {
        Self { count: 150, narrowest: 1.5, widest: 4.0, gap: 1.8, vary: 6.0, depth: 40.0, shape: BlockShape::Round, ground: 220.0 }
    }
}

/// A plain running jump: at walking pace, as high as a jump goes.
const RUN: f32 = 5.0;
const JUMP: f32 = 1.2;
/// The share of a jump's carry a hop on the way across asks for.
const SPARE: f32 = 0.7;
/// The most a hop on the way across climbs, or drops.
const CLIMB: f32 = 0.9;
const DROP: f32 = 2.5;
/// The fall limit: so far under the lowest top, unless the ground's nearer.
const FALL: f32 = 40.0;

/// How far a plain running jump carries, edge to edge, landing `rise`
/// higher (lower, if negative), with some to spare: none if it can't get
/// that high.
pub fn reach(rise: f32) -> f32 {
    let up = (2.0 * GRAVITY * JUMP).sqrt();
    let disc = up * up - 2.0 * GRAVITY * rise;
    if disc < 0.0 {
        return 0.0;
    }
    RUN * (up + disc.sqrt()) / GRAVITY * SPARE
}

/// A pillar: its middle across, how wide, how it's turned, its top and
/// bottom.
#[derive(Clone, Copy, Debug)]
struct Pillar {
    at: Vec2,
    width: f32,
    turn: f32,
    top: f32,
    bottom: f32,
}

impl Pillar {
    /// How far its edge is from its middle at the nearest (a square's or a
    /// hexagon's flat side).
    fn inner(&self) -> f32 {
        self.width * 0.5
    }

    /// And at the furthest (its corners).
    fn outer(&self, shape: BlockShape) -> f32 {
        match shape {
            BlockShape::Square => self.width * std::f32::consts::FRAC_1_SQRT_2,
            BlockShape::Hexagon => self.width / 3f32.sqrt(),
            BlockShape::Round => self.width * 0.5,
        }
    }

    /// How far its edge is from its middle going `way` (a unit vector).
    fn edge(&self, shape: BlockShape, way: Vec2) -> f32 {
        let sides = match shape {
            BlockShape::Square => 4.0,
            BlockShape::Hexagon => 6.0,
            BlockShape::Round => return self.inner(),
        };
        // (From the nearest side's way out: a side faces every so far
        // round from the way it's turned.)
        let slice = std::f32::consts::TAU / sides;
        let off = (way.to_angle() - self.turn).rem_euclid(slice);
        self.inner() / (off.min(slice - off)).cos()
    }

    fn outline(&self, shape: BlockShape) -> Vec<Vec2> {
        outline(shape, self.at, self.width, self.turn)
    }

    /// How far apart it and `q` are, edge to edge, at the nearest (none if
    /// they overlap).
    fn apart(&self, q: &Pillar, shape: BlockShape) -> f32 {
        let d = self.at.distance(q.at);
        if shape == BlockShape::Round {
            return d - self.inner() - q.inner();
        }
        if d - self.outer(shape) - q.outer(shape) > 0.5 {
            // (Far enough apart that round them is near enough.)
            return d - self.outer(shape) - q.outer(shape);
        }
        gap_between(&self.outline(shape), &q.outline(shape))
    }
}

/// The least distance between two convex outlines (round them from +x to
/// +z), none if they overlap.
fn gap_between(a: &[Vec2], b: &[Vec2]) -> f32 {
    // Apart, if some side of one has all the other beyond it.
    let beyond = |p: &[Vec2], q: &[Vec2]| {
        (0..p.len()).any(|i| {
            let (s, t) = (p[i], p[(i + 1) % p.len()]);
            let out = Vec2::new(t.y - s.y, s.x - t.x);
            q.iter().all(|v| (*v - s).dot(out) > 0.0)
        })
    };
    if !beyond(a, b) && !beyond(b, a) {
        return 0.0;
    }
    let to_side = |v: Vec2, s: Vec2, t: Vec2| {
        let d = t - s;
        let f = ((v - s).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
        v.distance(s + d * f)
    };
    let one_way = |p: &[Vec2], q: &[Vec2]| p.iter().flat_map(|v| (0..q.len()).map(move |i| to_side(*v, q[i], q[(i + 1) % q.len()]))).fold(f32::MAX, f32::min);
    one_way(a, b).min(one_way(b, a))
}

/// Pillars binned into squares across, to find those near a point.
struct Bins {
    cell: f32,
    map: std::collections::HashMap<(i32, i32), Vec<usize>>,
}

impl Bins {
    fn key(&self, p: Vec2) -> (i32, i32) {
        ((p.x / self.cell).floor() as i32, (p.y / self.cell).floor() as i32)
    }

    fn add(&mut self, p: Vec2, k: usize) {
        let key = self.key(p);
        self.map.entry(key).or_default().push(k);
    }

    /// Those within `r` (or a little further).
    fn near(&self, p: Vec2, r: f32) -> impl Iterator<Item = usize> + '_ {
        let (lo, hi) = (self.key(p - Vec2::splat(r)), self.key(p + Vec2::splat(r)));
        (lo.1..=hi.1).flat_map(move |z| (lo.0..=hi.0).filter_map(move |x| self.map.get(&(x, z)))).flatten().copied()
    }
}

pub fn generate(s: &ColumnSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0xC01_0035);
    let count = s.count.clamp(10, 2000) as usize;
    let narrowest = s.narrowest.clamp(0.5, 30.0);
    let widest = s.widest.clamp(narrowest, 30.0);
    let gap = s.gap.clamp(0.2, 30.0);
    let vary = s.vary.clamp(0.0, 60.0);
    let depth = s.depth.clamp(1.0, 400.0);
    let below = s.ground.clamp(10.0, 5000.0);
    let shape = s.shape;
    let mean = (narrowest + widest) * 0.5;
    // The field: room for so many, so far apart.
    let side = (count as f32).sqrt() * (mean + gap) * 1.1;
    let corner = Vec2::splat(mean);
    let far = Vec2::splat(side - mean);
    let mut pillars: Vec<Pillar> = Vec::with_capacity(count);
    let reach_most = reach(-DROP).max(gap) + widest * 1.5;
    let mut bins = Bins { cell: reach_most.max(widest * 2.0), map: Default::default() };
    // Not into one already there (nor nearer than `least` to it).
    let clear = |pillars: &[Pillar], bins: &Bins, p: &Pillar, least: f32| bins.near(p.at, p.outer(shape) + widest + least + 1.0).all(|k| p.apart(&pillars[k], shape) >= least);
    // The way across: hops, each well within a running jump, from one
    // corner towards the other.
    let width = |rng: &mut Rng| rand(rng, narrowest, widest);
    let turned = |rng: &mut Rng| if shape == BlockShape::Round { 0.0 } else { rand(rng, 0.0, std::f32::consts::TAU) };
    let mut first = Pillar { at: corner, width: width(&mut rng), turn: turned(&mut rng), top: rand(&mut rng, 0.0, vary * 0.3), bottom: 0.0 };
    first.width = first.width.max(2.5f32.min(widest));
    pillars.push(first);
    bins.add(first.at, 0);
    let mut route = vec![0usize];
    let mut tries = 0;
    while pillars[*route.last().unwrap()].at.distance(far) > widest + reach(0.0) && tries < 20_000 {
        tries += 1;
        let here = pillars[*route.last().unwrap()];
        let ahead = (far - here.at).normalize_or(Vec2::X);
        let turn = rand(&mut rng, -0.7, 0.7);
        let dir = Vec2::from_angle(turn).rotate(ahead);
        let rise = rand(&mut rng, -DROP.min(vary), CLIMB.min(vary.max(0.1)));
        let top = (here.top + rise).clamp(0.0, vary);
        let hop = rand(&mut rng, 0.5, 1.0) * gap.min(reach(top - here.top)).max(0.2);
        // (So far apart going straight from one to the other: its sides
        // where that way meets them.)
        let mut p = Pillar { at: here.at, width: width(&mut rng), turn: turned(&mut rng), top, bottom: 0.0 };
        p.at = here.at + dir * (here.edge(shape, dir) + hop + p.edge(shape, -dir));
        // (Not back into the way behind, nor off the field.)
        if p.at.cmplt(Vec2::ZERO).any() || p.at.cmpgt(Vec2::splat(side)).any() || !clear(&pillars, &bins, &p, 0.1f32.min(hop * 0.5)) {
            continue;
        }
        bins.add(p.at, pillars.len());
        route.push(pillars.len());
        pillars.push(p);
    }
    // The rest, where they fit.
    let mut misses = 0;
    while pillars.len() < count && misses < 4000 {
        let p = Pillar {
            at: Vec2::new(rand(&mut rng, 0.0, side), rand(&mut rng, 0.0, side)),
            width: width(&mut rng),
            turn: turned(&mut rng),
            top: rand(&mut rng, 0.0, vary),
            bottom: 0.0,
        };
        if !clear(&pillars, &bins, &p, gap) {
            misses += 1;
            continue;
        }
        misses = 0;
        bins.add(p.at, pillars.len());
        pillars.push(p);
    }
    // How far down each goes, short of the ground.
    let lowest = pillars.iter().map(|p| p.top).fold(f32::MAX, f32::min);
    let ground = lowest - below;
    for p in &mut pillars {
        p.bottom = (p.top - depth * rand(&mut rng, 0.6, 1.4)).max(ground + 1.0).min(p.top - 0.5);
    }

    let mut b = Builder::default();
    let grass = srgb(0.38, 0.55, 0.26);
    let rock = srgb(0.55, 0.52, 0.48);
    for p in &pillars {
        let ring = p.outline(shape);
        let area = signed_area(&ring);
        let tint = scale(rock, rand(&mut rng, 0.85, 1.1));
        b.poly(Mat::Plain, &ring.iter().map(|q| at(*q, p.top)).collect::<Vec<_>>(), Vec3::Y, scale(grass, rand(&mut rng, 0.9, 1.1)), Uv::World, true);
        b.poly(Mat::Stone, &ring.iter().map(|q| at(*q, p.bottom)).collect::<Vec<_>>(), Vec3::NEG_Y, scale(tint, 0.5), Uv::World, true);
        let m = ring.len();
        for e in 0..m {
            let (a, c) = (ring[e], ring[(e + 1) % m]);
            let out = outward(a, c, area);
            // (Darker going down, a band of earth under the grass.)
            let soil = mix(srgb(0.45, 0.36, 0.26), tint, 0.3);
            let lip = p.top - 0.4f32.min((p.top - p.bottom) * 0.3);
            b.poly_colors(Mat::Stone, &[at(a, lip), at(c, lip), at(c, p.top), at(a, p.top)], out, &[soil, soil, soil, soil], Uv::World, true);
            let foot = scale(tint, 0.55);
            b.poly_colors(Mat::Stone, &[at(a, p.bottom), at(c, p.bottom), at(c, lip), at(a, lip)], out, &[foot, foot, tint, tint], Uv::World, true);
        }
    }
    // The ground far below: fields and woods, to the horizon, not solid.
    let span = side + 4000.0;
    let n = 64;
    let step = span * 2.0 / (n - 1) as f32;
    let middle = Vec2::splat(side * 0.5);
    let nseed = rng.next_u64() as u32;
    let (mut pos, mut normals, mut colours) = (Vec::new(), Vec::new(), Vec::new());
    for j in 0..n {
        for i in 0..n {
            let q = middle - Vec2::splat(span) + Vec2::new(i as f32, j as f32) * step;
            let patch = perlin(q / 300.0, nseed) + 0.5 * perlin(q / 90.0, nseed ^ 9);
            let c = mix(srgb(0.42, 0.56, 0.3), srgb(0.24, 0.38, 0.2), (patch * 1.5 + 0.5).clamp(0.0, 1.0));
            pos.push(at(q, ground));
            normals.push(Vec3::Y);
            colours.push(mix(c, srgb(0.6, 0.58, 0.45), (perlin(q / 40.0, nseed ^ 3) - 0.3).clamp(0.0, 0.4)));
        }
    }
    b.grid(Mat::Plain, n, &pos, &normals, &colours, false);

    // The ways between them.
    let mut nav = NavGraph::default();
    for p in &pillars {
        nav.add_node(at(p.at, p.top));
    }
    for (i, p) in pillars.iter().enumerate() {
        for j in bins.near(p.at, p.outer(shape) + widest + reach(-crate::enemies::SAFE_DROP) + 0.5).collect::<Vec<_>>() {
            if j <= i {
                continue;
            }
            let q = &pillars[j];
            // (Going straight across from one to the other.)
            let way = (q.at - p.at).normalize_or(Vec2::X);
            let apart = p.at.distance(q.at) - p.edge(shape, way) - q.edge(shape, -way);
            let (lo, hi) = if p.top <= q.top { (i, j) } else { (j, i) };
            let rise = (p.top - q.top).abs();
            let narrow = p.width.min(q.width);
            if apart <= 0.05 && rise <= 0.3 {
                nav.add_narrow(i as u32, j as u32, Vec::new(), narrow);
            } else if rise <= CLIMB + 0.05 && apart <= reach(rise) / SPARE * 0.85 {
                nav.add_jumps(i as u32, j as u32, Vec::new());
                nav.edges.last_mut().unwrap().width = narrow;
            } else if rise <= crate::enemies::SAFE_DROP && apart <= reach(-rise) / SPARE * 0.85 {
                nav.add_drop(hi as u32, lo as u32, Vec::new());
            }
        }
    }
    let (start, goal) = (route[0] as u32, *route.last().unwrap() as u32);
    if route.len() < 2 || nav.path(start, goal).is_empty() {
        return Err("No way across these pillars: try more of them, or a smaller gap".into());
    }
    let summary = plural(pillars.len(), "pillar", "pillars");
    let details = format!(
        "{} · {:.0} m across · {} hops from the start to the goal · the ground {:.0} m down",
        plural(pillars.len(), "pillar", "pillars"),
        side,
        route.len() - 1,
        below,
    );
    let mut w = finish(b, nav, start, Some(goal), summary, details);
    w.park = false;
    w.fall = Some((lowest - FALL).max(ground + 2.0));
    // (Far enough to see the ground below, and across the field.)
    w.sight = Some((below * 3.0 + side).clamp(300.0, 5000.0));
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;

    #[test]
    fn a_running_jump_carries_further_down_than_up() {
        assert!(reach(0.0) > 2.0 && reach(0.0) < 2.6, "{}", reach(0.0));
        assert!(reach(1.0) < reach(0.0) && reach(-3.0) > reach(0.0));
        assert_eq!(reach(2.0), 0.0);
    }

    #[test]
    fn gaps_between_turned_pillars_are_measured_edge_to_edge() {
        // Two squares 2 m across, 3 m apart middle to middle: square on, a
        // metre between; one turned 45°, its corner 0.41 m nearer; nearer
        // still, none.
        use std::f32::consts::{FRAC_PI_4, SQRT_2};
        let a = Pillar { at: Vec2::ZERO, width: 2.0, turn: 0.0, top: 0.0, bottom: -1.0 };
        let b = Pillar { at: Vec2::new(3.0, 0.0), ..a };
        assert!((a.apart(&b, BlockShape::Square) - 1.0).abs() < 1e-4);
        let c = Pillar { turn: FRAC_PI_4, ..b };
        assert!((a.apart(&c, BlockShape::Square) - (2.0 - SQRT_2)).abs() < 1e-3, "{}", a.apart(&c, BlockShape::Square));
        assert!((c.edge(BlockShape::Square, Vec2::NEG_X) - SQRT_2).abs() < 1e-4);
        assert_eq!(a.apart(&Pillar { at: Vec2::new(1.5, 0.0), ..c }, BlockShape::Square), 0.0);
        let h = Pillar { turn: 0.0, ..a };
        assert!((h.edge(BlockShape::Hexagon, Vec2::X) - 1.0).abs() < 1e-4 && (h.edge(BlockShape::Hexagon, Vec2::from_angle(std::f32::consts::FRAC_PI_6)) - 2.0 / 3f32.sqrt()).abs() < 1e-3);
    }

    #[test]
    fn theres_always_a_way_across_in_hops() {
        // However far apart the rest are (to rope-only), however varied:
        // the way from the start to the goal is all jumps a running jump
        // makes, and the goal's across the field.
        for (gap, vary, shape) in [(0.3, 0.0, BlockShape::Round), (1.8, 6.0, BlockShape::Square), (12.0, 20.0, BlockShape::Hexagon), (30.0, 2.0, BlockShape::Round)] {
            for seed in 0..4 {
                let s = ColumnSettings { gap, vary, shape, ..ColumnSettings::default() };
                let w = generate(&s, seed).unwrap_or_else(|e| panic!("{gap} {vary}: {e}"));
                let path = w.nav.path(w.start, w.goal);
                assert!(path.len() >= 3, "{gap} {vary} seed {seed}: {path:?}");
                let (a, b) = (w.nav.nodes[w.start as usize], w.nav.nodes[w.goal as usize]);
                assert!(Vec2::new(a.x - b.x, a.z - b.z).length() > 20.0, "{gap}: the goal's next to the start");
                assert!(!w.park);
            }
        }
    }

    #[test]
    fn the_ground_is_seen_but_never_reached() {
        let s = ColumnSettings::default();
        let w = generate(&s, 1).unwrap();
        let tops = w.nav.nodes.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        let fall = w.fall.unwrap();
        let ground = tops - s.ground;
        // The ground's drawn (far below everything solid), not solid, and
        // the fall limit's above it.
        assert!(w.meshes[Mat::Plain as usize].positions.iter().any(|p| (p[1] - ground).abs() < 1e-3));
        assert!(w.collision.iter().flatten().all(|p| p.y > ground + 0.5));
        assert!(fall > ground && fall < tops - 10.0, "{fall} {ground}");
        // So many pillars (if they fit), each's faces facing out.
        assert!(w.nav.nodes.len() as u32 >= s.count * 9 / 10, "{}", w.nav.nodes.len());
        let mut world = CollisionWorld::new(w.collision.clone(), 4.0);
        for t in w.collision.iter().step_by(7) {
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize();
            assert!(!world.inside_solid((t[0] + t[1] + t[2]) / 3.0 + n * 0.02));
        }
    }

    #[test]
    fn two_thousand_pillars_stay_inside_the_budget() {
        let s = ColumnSettings { count: 2000, shape: BlockShape::Round, ..ColumnSettings::default() };
        let w = generate(&s, 3).unwrap();
        let tris: usize = w.meshes.iter().map(|m| m.indices.len() / 3).sum();
        assert!(w.nav.nodes.len() > 1500 && tris < 300_000, "{} pillars, {tris} triangles", w.nav.nodes.len());
    }
}
