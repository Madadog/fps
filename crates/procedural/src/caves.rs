//! Caves: chambers in the rock, joined by tunnels that wind down from the
//! first of them (the start) to the deepest (the goal), under a roof all
//! the way: it's dark but for the lamp carried (as a maze with a ceiling
//! is, see the game's `MazeSettings::enclosed`), a lantern at the start,
//! and the crystals that glow in some of the chambers.
//!
//! In plan the chambers are scattered so as not to run into each other, and
//! joined along a graph whose lines don't cross (each pair with no other
//! chamber in the circle between them): all of them along the shortest such
//! tree, and round again by as many more of its lines as the loops setting
//! has. Each is as much lower than the start as it is further from it along
//! the tunnels, as steeply as they'll go at most; the lowest of it stands in
//! water, the goal on an island in the deepest chamber's pool.
//!
//! The hollow is two height fields over one grid, a floor and a roof,
//! which meet at the walls: a chamber's roof is a dome over a floor that
//! comes up towards its edge, a tunnel's the same along its line, and
//! where they run into each other the higher roof and the lower floor
//! win. Where the roof is no higher than the floor it's solid rock, and
//! nothing's built. The grid's corners are shaken about a little and its
//! faces flat, so it's all facets, as rock is. Stalagmites stand on the
//! floors, stalactites hang over them (columns, where they meet), clear of
//! the ways through.
//!
//! The nav graph has a node in the middle of each chamber and a ring of
//! them about it, and a line of them along each tunnel.

use std::f32::consts::TAU;

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::lighting::Lamp;
use super::mesh::{Builder, Mat, Uv, at, flat, mix, rand, scale, srgb, tube, vary};
use super::noise::{fbm, perlin};
use super::terrain::smoothstep;
use super::{NavGraph, World, finish, plural};
use crate::collision::CollisionWorld;
use crate::maze::Rng;

#[derive(Clone, Debug, PartialEq)]
pub struct CaveSettings {
    /// How many chambers.
    pub chambers: u32,
    /// How big they are across, about (m), and how wide the tunnels (m).
    pub size: f32,
    pub tunnels: f32,
    /// How far down it goes, from the first chamber to the deepest (m), if
    /// the tunnels can take it that far.
    pub descent: f32,
    /// Of the other ways the chambers could be joined, how many are: 0
    /// (one way to each) to 1.
    pub loops: f32,
    /// How deep the water stands over the lowest floor (m; 0: dry).
    pub water: f32,
    /// Stalagmites, stalactites and columns: 0 to 1.
    pub formations: f32,
    /// How many of the chambers have crystals glowing in them: 0 to 1.
    pub crystals: f32,
}

impl Default for CaveSettings {
    fn default() -> Self {
        Self { chambers: 14, size: 22.0, tunnels: 5.0, descent: 40.0, loops: 0.3, water: 0.8, formations: 0.5, crystals: 0.5 }
    }
}

/// How far apart the grid's corners are (m), and how far each is shaken
/// from its place (as a share of that).
const STEP: f32 = 1.25;
const SHAKE: f32 = 0.28;
/// How far up towards the roof's height the floor comes at the walls.
const RISE: f32 = 0.3;
/// The steepest the chambers' levels fall with the way along the tunnels
/// from the start (rise over run, middle to middle), and the steepest a
/// tunnel's floor may be for it to be dug.
const FALL: f32 = 0.2;
const SLOPE: f32 = 0.42;
/// A tunnel's nodes are about this far apart (m), and a chamber's ring of
/// them this far out (a share of its radius).
const HOP: f32 = 5.0;
const RING: f32 = 0.5;
/// The least room overhead for a place to stand (m).
const HEADROOM: f32 = 2.1;
/// The island the goal's on stands this far out of the water (m).
const ISLAND: f32 = 0.4;

/// A chamber: its middle, how far out its walls are, how high its roof is
/// over the middle, and its floor's level.
struct Chamber {
    at: Vec2,
    r: f32,
    high: f32,
    level: f32,
}

/// A tunnel from one chamber to another: its middle line, the floor's
/// level at each point of it, half its width and its roof's height.
struct Tunnel {
    ends: (usize, usize),
    line: Vec<Vec2>,
    level: Vec<f32>,
    r: f32,
    high: f32,
}

/// The hollow as it's dug: for each corner of the grid in plan, what the
/// chambers and tunnels about it make of it. (Weighted by how near each
/// is: the level of the floor there and the height of roof it goes by;
/// and how far inside the nearest it is, from 0 at its wall to 1 at its
/// middle, and the most room any leaves overhead.)
struct Hollow {
    lo: Vec2,
    nx: usize,
    nz: usize,
    weight: Vec<f32>,
    level: Vec<f32>,
    high: Vec<f32>,
    inside: Vec<f32>,
    room: Vec<f32>,
    seed: u32,
}

impl Hollow {
    fn point(&self, i: usize, j: usize) -> Vec2 {
        self.lo + Vec2::new(i as f32, j as f32) * STEP
    }

    /// Dug out along the line from `a` to `c` (a chamber: both its middle),
    /// the floor's level from `levels.0` to `levels.1`: `r` out to the
    /// walls (the rock's unevenness moving them in and out), the roof
    /// `high` over the middle.
    fn dig(&mut self, (a, c): (Vec2, Vec2), levels: (f32, f32), r: f32, high: f32) {
        let reach = r * 1.3 + 2.5 * STEP;
        let (lo, hi) = (a.min(c) - Vec2::splat(reach) - self.lo, a.max(c) + Vec2::splat(reach) - self.lo);
        let index = |v: f32, n: usize| ((v / STEP).floor().max(0.0) as usize).min(n - 1);
        let len2 = a.distance_squared(c).max(1e-6);
        for j in index(lo.y, self.nz)..=index(hi.y + STEP, self.nz) {
            for i in index(lo.x, self.nx)..=index(hi.x + STEP, self.nx) {
                let p = self.point(i, j);
                let t = ((p - a).dot(c - a) / len2).clamp(0.0, 1.0);
                let uneven = 0.1 * r + 0.12 * (r - 3.0).max(0.0);
                let d = (p.distance(a.lerp(c, t)) + uneven * fbm(p / (0.8 * r + 3.0), 3, 0.5, self.seed)).max(0.0);
                // (It's counted a little way into the rock too, so the
                // floor and the roof have somewhere to meet.)
                let w = ((r + 2.5 * STEP - d) / r).max(0.0).powi(2);
                if w <= 0.0 {
                    continue;
                }
                let v = j * self.nx + i;
                self.weight[v] += w;
                self.level[v] += w * (levels.0 + (levels.1 - levels.0) * t);
                self.high[v] += w * high;
                let s = 1.0 - d / r;
                self.inside[v] = self.inside[v].max(s);
                if s > 0.0 {
                    self.room[v] = self.room[v].max(high * (1.0 - (1.0 - s).powi(3)).sqrt());
                }
            }
        }
    }
}

/// The floor's and the roof's heights over the grid (the same where it's
/// rock), for finding them at any spot.
struct Heights {
    lo: Vec2,
    nx: usize,
    nz: usize,
    floor: Vec<f32>,
    roof: Vec<f32>,
}

impl Heights {
    /// The floor's height at `p` and the room over it (none in the rock),
    /// near enough (the grid's corners are shaken about as it's built).
    fn at(&self, p: Vec2) -> (f32, f32) {
        let f = ((p - self.lo) / STEP).clamp(Vec2::ZERO, Vec2::new(self.nx as f32 - 1.001, self.nz as f32 - 1.001));
        let (i, j) = (f.x as usize, f.y as usize);
        let (u, v) = (f.x - i as f32, f.y - j as f32);
        let mix = |h: &[f32]| {
            let k = j * self.nx + i;
            let (a, b) = (h[k] + (h[k + 1] - h[k]) * u, h[k + self.nx] + (h[k + self.nx + 1] - h[k + self.nx]) * u);
            a + (b - a) * v
        };
        let floor = mix(&self.floor);
        (floor, mix(&self.roof) - floor)
    }
}

/// How far corner (`i`, `j`) of the grid is shaken from its place (m).
fn shake(i: usize, j: usize, seed: u32) -> Vec2 {
    let mut h = (i as u32).wrapping_mul(0x8DA6_B343) ^ (j as u32).wrapping_mul(0xD816_3841) ^ seed.wrapping_mul(0xCB1A_B31F);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    let unit = |bits: u32| (bits & 0xFFFF) as f32 / 65535.0 * 2.0 - 1.0;
    Vec2::new(unit(h), unit(h >> 16)) * (SHAKE * STEP)
}

/// How far `p` is from the line from `a` to `c`.
fn off_line(p: Vec2, a: Vec2, c: Vec2) -> f32 {
    let t = ((p - a).dot(c - a) / a.distance_squared(c).max(1e-6)).clamp(0.0, 1.0);
    p.distance(a.lerp(c, t))
}

pub fn generate(s: &CaveSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x000C_A7E5);
    let nseed = rng.next_u64() as u32;
    let count = s.chambers.clamp(2, 40) as usize;
    let size = s.size.clamp(8.0, 60.0);
    let bore = s.tunnels.clamp(4.0, 14.0).min(size * 0.6) * 0.5;

    // The chambers, scattered: none nearer another than leaves rock between
    // them. The first is the one nearest a corner.
    let side = (count as f32).sqrt() * size * 2.4;
    let mut chambers: Vec<Chamber> = Vec::with_capacity(count);
    let mut misses = 0;
    while chambers.len() < count && misses < 400 {
        let p = Vec2::new(rand(&mut rng, 0.0, side), rand(&mut rng, 0.0, side));
        if chambers.iter().any(|c| c.at.distance(p) < size * 1.9) {
            misses += 1;
            continue;
        }
        let r = size * 0.5 * rand(&mut rng, 0.7, 1.35);
        chambers.push(Chamber { at: p, r, high: (r * rand(&mut rng, 0.55, 0.9)).clamp(3.5, 16.0), level: 0.0 });
    }
    if chambers.len() < 2 {
        return Err("No room for two chambers: smaller ones would fit".into());
    }
    let first = (0..chambers.len()).min_by(|a, c| chambers[*a].at.element_sum().total_cmp(&chambers[*c].at.element_sum())).unwrap_or(0);
    chambers.swap(0, first);
    let n = chambers.len();

    // The lines they could be joined along: those with no other chamber in
    // the circle between the two (none of which cross), shortest first;
    // one that would pass through another chamber all the same, last.
    let mut lines: Vec<(f32, usize, usize)> = Vec::new();
    for a in 0..n {
        for c in a + 1..n {
            let (p, q) = (chambers[a].at, chambers[c].at);
            let others = || (0..n).filter(|k| *k != a && *k != c);
            if others().any(|k| chambers[k].at.distance((p + q) * 0.5) < p.distance(q) * 0.5) {
                continue;
            }
            let through = others().any(|k| off_line(chambers[k].at, p, q) < chambers[k].r * 1.3 + bore + 2.0);
            lines.push((p.distance(q) + if through { side * 4.0 } else { 0.0 }, a, c));
        }
    }
    lines.sort_by(|a, c| a.0.total_cmp(&c.0));
    // All of them joined along the shortest tree of those; how far each is
    // from the first along it.
    let mut joined = vec![false; n];
    let mut far = vec![0.0f32; n];
    let mut tree: Vec<(usize, usize)> = Vec::new();
    joined[0] = true;
    while let Some(&(_, a, c)) = lines.iter().find(|(_, a, c)| joined[*a] != joined[*c]) {
        let (from, to) = if joined[a] { (a, c) } else { (c, a) };
        joined[to] = true;
        far[to] = far[from] + chambers[a].at.distance(chambers[c].at);
        tree.push((from, to));
    }
    // Each as much lower than the first as it's further from it along the
    // tree: as steeply as asked, or as the steepest of its tunnels can be
    // (a tunnel slopes only between the chambers it joins, not in them).
    let run = |a: usize, c: usize| 1.0 - (chambers[a].r + chambers[c].r) * 0.85 / chambers[a].at.distance(chambers[c].at);
    let furthest = far.iter().copied().fold(0.0, f32::max).max(1.0);
    let fall = tree.iter().map(|(a, c)| SLOPE * run(*a, *c)).fold((s.descent.max(0.0) / furthest).min(FALL), f32::min).max(0.0);
    for (k, c) in chambers.iter_mut().enumerate() {
        c.level = -fall * far[k];
    }
    let deepest = (0..n).max_by(|a, c| far[*a].total_cmp(&far[*c])).unwrap_or(0);

    // The tunnels: along the tree, and as many of the other lines as the
    // loops setting has (those not too steep). Each bows to one side, its
    // floor level inside the chambers at its ends and sloping between.
    let mut tunnels: Vec<Tunnel> = Vec::new();
    let mut tunnel = |a: usize, c: usize, rng: &mut Rng, must: bool| {
        let (p, q) = (chambers[a].at, chambers[c].at);
        let long = p.distance(q);
        let bow = (q - p).perp().normalize_or_zero() * (long * rand(rng, -0.14, 0.14));
        let pieces = ((long / 2.5).ceil() as usize).max(4);
        let line: Vec<Vec2> = (0..=pieces).map(|k| k as f32 / pieces as f32).map(|t| p.lerp(q, t) + bow * (4.0 * t * (1.0 - t))).collect();
        // (How far along it comes out of the one chamber and into the other.)
        let (out, into) = (chambers[a].r * 0.85 / long, 1.0 - chambers[c].r * 0.85 / long);
        let (from, to) = (chambers[a].level, chambers[c].level);
        if !must && (into <= out || (from - to).abs() > (into - out) * long * SLOPE) {
            return;
        }
        let level = (0..=pieces).map(|k| from + (to - from) * ((k as f32 / pieces as f32 - out) / (into - out).max(1e-3)).clamp(0.0, 1.0)).collect();
        let r = bore * rand(rng, 1.0, 1.3);
        tunnels.push(Tunnel { ends: (a, c), line, level, r, high: (r * 1.5).clamp(3.2, 5.5) });
    };
    for &(a, c) in &tree {
        tunnel(a, c, &mut rng, true);
    }
    for &(cost, a, c) in &lines {
        let spare = !tree.contains(&(a, c)) && !tree.contains(&(c, a)) && cost < side * 4.0;
        if spare && rng.chance(s.loops.clamp(0.0, 1.0)) {
            tunnel(a, c, &mut rng, false);
        }
    }

    // The hollow, dug.
    let reach = chambers.iter().map(|c| c.r).fold(0.0, f32::max) * 1.3 + 4.0 * STEP;
    let (lo, hi) = chambers.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), c| (lo.min(c.at), hi.max(c.at)));
    let (lo, hi) = (lo - Vec2::splat(reach), hi + Vec2::splat(reach));
    let (nx, nz) = (((hi.x - lo.x) / STEP).ceil() as usize + 2, ((hi.y - lo.y) / STEP).ceil() as usize + 2);
    let mut hollow = Hollow { lo, nx, nz, weight: vec![0.0; nx * nz], level: vec![0.0; nx * nz], high: vec![0.0; nx * nz], inside: vec![0.0; nx * nz], room: vec![0.0; nx * nz], seed: nseed };
    for c in &chambers {
        hollow.dig((c.at, c.at), (c.level, c.level), c.r, c.high);
    }
    for t in &tunnels {
        for (w, l) in t.line.windows(2).zip(t.level.windows(2)) {
            hollow.dig((w[0], w[1]), (l[0], l[1]), t.r, t.high);
        }
    }

    // The water: so deep over the lowest floor, but never up to the start.
    let lowest = chambers[deepest].level;
    let water = (lowest + s.water.clamp(0.0, 6.0)).min(chambers[0].level - 0.6);
    let wet = s.water > 0.0 && water > lowest + 0.05;
    let water = if wet { water } else { f32::NEG_INFINITY };
    let island = (chambers[deepest].at, (chambers[deepest].r * 0.3).max(2.5));

    // The floor and the roof at each corner: the floor up towards the
    // walls, a little uneven; the roof over it by the room there is,
    // lumpier; the same where there's none.
    let mut heights = Heights { lo, nx, nz, floor: vec![0.0; nx * nz], roof: vec![0.0; nx * nz] };
    for j in 0..nz {
        for i in 0..nx {
            let v = j * nx + i;
            if hollow.weight[v] <= 0.0 {
                continue;
            }
            let p = hollow.point(i, j);
            let (level, high) = (hollow.level[v] / hollow.weight[v], hollow.high[v] / hollow.weight[v]);
            let inside = hollow.inside[v].clamp(0.0, 1.0);
            let mut floor = level + RISE * high * (1.0 - inside).powi(4) + 0.12 * perlin(p / 3.5, nseed ^ 0x21) * smoothstep(0.0, 0.3, inside);
            if wet {
                // (The goal's island, in the deepest chamber.)
                floor = floor.max(water + ISLAND - 3.0 * (1.0 - smoothstep(island.1, island.1 * 0.5, p.distance(island.0))));
            }
            let room = hollow.room[v] * (1.0 + 0.3 * fbm(p / 6.0, 2, 0.5, nseed ^ 0x22));
            heights.floor[v] = floor;
            heights.roof[v] = floor + if room > 0.05 { room } else { 0.0 };
        }
    }
    let open = |v: usize| heights.roof[v] > heights.floor[v];

    // Places to stand: the middle of each chamber and a ring about it, and
    // along each tunnel; where there's room overhead.
    let stand = |p: Vec2| {
        let (floor, room) = heights.at(p);
        (room >= HEADROOM).then_some(at(p, floor))
    };
    let mut nav = NavGraph::default();
    let mut middles = vec![u32::MAX; n];
    for (k, c) in chambers.iter().enumerate() {
        let Some(p) = stand(c.at) else { return Err("A chamber too low to stand in: bigger ones would do".into()) };
        middles[k] = nav.add_node(p);
        let turn = rand(&mut rng, 0.0, TAU);
        let ring: Vec<Option<u32>> = (0..6)
            .map(|j| stand(c.at + Vec2::from_angle(turn + TAU * j as f32 / 6.0) * (c.r * RING)).filter(|p| p.y > water - 0.5).map(|p| nav.add_node(p)))
            .collect();
        for j in 0..6 {
            if let Some(a) = ring[j] {
                nav.add_edge(middles[k], a, Vec::new());
                if let Some(c) = ring[(j + 1) % 6] {
                    nav.add_edge(a, c, Vec::new());
                }
            }
        }
    }
    for t in &tunnels {
        let lengths: Vec<f32> = std::iter::once(0.0).chain(t.line.windows(2).scan(0.0, |far, w| Some({ *far += w[0].distance(w[1]); *far }))).collect();
        let long = *lengths.last().unwrap();
        let (from, to) = (chambers[t.ends.0].r * 0.6, long - chambers[t.ends.1].r * 0.6);
        let hops = (((to - from) / HOP).ceil() as usize).max(1);
        let mut prev = middles[t.ends.0];
        for k in 0..=hops {
            let far = from + (to - from) * k as f32 / hops as f32;
            let i = lengths.partition_point(|l| *l <= far).clamp(1, t.line.len() - 1);
            let p = t.line[i - 1].lerp(t.line[i], ((far - lengths[i - 1]) / (lengths[i] - lengths[i - 1]).max(1e-6)).clamp(0.0, 1.0));
            let Some(p) = stand(p) else { continue };
            let here = nav.add_node(p);
            nav.add_narrow(prev, here, Vec::new(), t.r * 1.2);
            prev = here;
        }
        nav.add_narrow(prev, middles[t.ends.1], Vec::new(), t.r * 1.2);
    }
    let ways: Vec<(Vec2, Vec2)> = nav.edges.iter().map(|e| (flat(nav.nodes[e.a as usize]), flat(nav.nodes[e.b as usize]))).collect();
    let on_a_way = |p: Vec2, by: f32| ways.iter().any(|(a, c)| off_line(p, *a, *c) < by);

    // Crystals: in some of the chambers, a few clusters out by the walls,
    // all of one colour; each lights the rock about it.
    const COLOURS: [(f32, f32, f32); 4] = [(0.1, 0.75, 1.0), (0.55, 0.25, 1.0), (1.0, 0.5, 0.1), (0.15, 1.0, 0.45)];
    let mut glows: Vec<(Vec3, LinearRgba)> = Vec::new();
    let mut clusters: Vec<(Vec3, LinearRgba)> = Vec::new();
    let mut lit = 0;
    for (k, c) in chambers.iter().enumerate().skip(1) {
        if !rng.chance(s.crystals.clamp(0.0, 1.0)) {
            continue;
        }
        let (r, g, bl) = COLOURS[(k + nseed as usize) % COLOURS.len()];
        let colour = LinearRgba::rgb(r, g, bl);
        let before = clusters.len();
        for _ in 0..2 + rng.below(3) {
            let p = c.at + Vec2::from_angle(rand(&mut rng, 0.0, TAU)) * (c.r * rand(&mut rng, 0.62, 0.8));
            let (floor, room) = heights.at(p);
            if room < 1.2 || on_a_way(p, 2.0) || floor < water {
                continue;
            }
            clusters.push((at(p, floor), colour));
            glows.push((at(p, floor + 0.9), colour));
        }
        lit += (clusters.len() > before) as usize;
    }
    // (And the lantern at the start: warm.)
    let lantern = {
        let c = &chambers[0];
        let p = (0..12).map(|k| c.at + Vec2::from_angle(TAU * k as f32 / 12.0 + 0.4) * 2.4).find(|p| !on_a_way(*p, 0.9) && heights.at(*p).1 > 2.5).unwrap_or(c.at + Vec2::X * 2.4);
        at(p, heights.at(p).0)
    };
    let warm = LinearRgba::rgb(1.0, 0.74, 0.42);
    glows.push((lantern + Vec3::Y * 1.0, warm));

    // The rock, built: each square of the grid with any room in it, its
    // floor and its roof, in flat faces.
    let mut b = Builder::default();
    let corner = |i: usize, j: usize, y: f32| at(hollow.point(i, j) + shake(i, j, nseed), y);
    let rock = srgb(0.47, 0.44, 0.41);
    let dirt = srgb(0.4, 0.33, 0.26);
    let tint = |v: usize, p: Vec3, floor: bool| {
        let q = flat(p);
        let inside = hollow.inside[v].clamp(0.0, 1.0);
        // Greyer and browner by turns, darker in streaks where it's damp.
        let mut c = mix(rock, srgb(0.52, 0.44, 0.34), 0.5 + 0.9 * fbm(q / 23.0, 2, 0.5, nseed ^ 0x41));
        c = scale(c, 0.82 + 0.3 * perlin(Vec2::new(q.x + q.y, p.y * 2.0) / 3.0, nseed ^ 0x42));
        if floor {
            c = mix(c, dirt, 0.8 * smoothstep(0.12, 0.4, inside));
            c = mix(c, srgb(0.28, 0.27, 0.25), smoothstep(water + 0.5, water, p.y));
        }
        // The crystals' and the lantern's light on it.
        for (g, colour) in &glows {
            let d2 = g.distance_squared(p);
            if d2 < 400.0 {
                let f = 0.55 / (1.0 + d2 / 6.0);
                c = LinearRgba::rgb(c.red + colour.red * f, c.green + colour.green * f, c.blue + colour.blue * f);
            }
        }
        c
    };
    // (Each corner's place and colour, on the floor and on the roof.)
    let corners: Vec<Option<[(Vec3, LinearRgba); 2]>> = (0..nx * nz)
        .map(|v| {
            (hollow.weight[v] > 0.0).then(|| {
                let (floor, roof) = (corner(v % nx, v / nx, heights.floor[v]), corner(v % nx, v / nx, heights.roof[v]));
                [(floor, tint(v, floor, true)), (roof, tint(v, roof, false))]
            })
        })
        .collect();
    for j in 0..nz - 1 {
        for i in 0..nx - 1 {
            let v = |di: usize, dj: usize| (j + dj) * nx + i + di;
            let (a, e, c, d) = (v(0, 0), v(1, 0), v(0, 1), v(1, 1));
            if ![a, e, c, d].into_iter().any(open) {
                continue;
            }
            // (Split along the flatter diagonal of the floor.)
            let tris = if (heights.floor[a] - heights.floor[d]).abs() <= (heights.floor[e] - heights.floor[c]).abs() { [[a, c, d], [a, d, e]] } else { [[a, c, e], [e, c, d]] };
            for t in tris {
                let (true, [Some(p), Some(q), Some(r)]) = (t.into_iter().any(open), t.map(|k| corners[k])) else { continue };
                for (layer, want) in [(0, Vec3::Y), (1, Vec3::NEG_Y)] {
                    b.poly_colors(Mat::Plain, &[p[layer].0, q[layer].0, r[layer].0], want, &[p[layer].1, q[layer].1, r[layer].1], Uv::World, true);
                }
            }
        }
    }
    if b.collision.is_empty() {
        return Err("Nothing hollowed out".into());
    }
    if wet {
        // The water, over each square that has floor under it.
        for j in 0..nz - 1 {
            for i in 0..nx - 1 {
                let ks = [j * nx + i, j * nx + i + 1, (j + 1) * nx + i + 1, (j + 1) * nx + i];
                if ks.into_iter().any(|k| open(k) && heights.floor[k] < water) {
                    b.poly(Mat::Water, &ks.map(|k| corner(k % nx, k / nx, water)), Vec3::Y, LinearRgba::WHITE, Uv::World, false);
                }
            }
        }
    }

    // The nodes put on the floor as it was built (its corners shaken about).
    let (min, max) = b.solid_bounds();
    let mut solid = CollisionWorld::new(b.collision.clone(), ((max - min + Vec3::splat(8.0)).element_product() / 2.0e6).cbrt().max(3.0));
    for p in &mut nav.nodes {
        if let Some((t, _)) = solid.raycast_static(*p + Vec3::Y * 1.0, *p - Vec3::Y * 1.5) {
            p.y += 1.0 - 2.5 * t;
        }
    }
    for e in &mut nav.edges {
        e.cost = nav.nodes[e.a as usize].distance(nav.nodes[e.b as usize]);
    }
    nav.covered = vec![true; nav.nodes.len()];

    // Stalagmites, stalactites over them, and columns where the roof's
    // low: clear of the ways through, the crystals and the lantern.
    let mut formations = 0;
    let stone = srgb(0.56, 0.52, 0.46);
    let spots = (chambers.iter().map(|c| c.r * c.r).sum::<f32>() * 0.035 * s.formations.clamp(0.0, 1.0)) as usize;
    for _ in 0..spots * 3 {
        if formations >= spots {
            break;
        }
        let c = &chambers[rng.below(n)];
        let p = c.at + Vec2::from_angle(rand(&mut rng, 0.0, TAU)) * (c.r * rand(&mut rng, 0.0, 1.0).sqrt());
        let (floor, room) = heights.at(p);
        if room < 1.6 || on_a_way(p, 1.6) || clusters.iter().any(|(q, _)| flat(*q).distance(p) < 1.5) || flat(lantern).distance(p) < 2.0 {
            continue;
        }
        formations += 1;
        let colour = vary(stone, &mut rng, 0.1);
        let girth = rand(&mut rng, 0.18, 0.5);
        let (foot, top) = (at(p, floor - 0.4), at(p, floor + room + 0.4));
        if room < 4.5 && rng.chance(0.3) {
            // A column: waisted, floor to roof.
            let waist = at(p, floor + room * rand(&mut rng, 0.4, 0.6));
            tube(&mut b, Mat::Plain, foot, waist, (girth * 1.5, girth * 0.6), 6, colour, true);
            tube(&mut b, Mat::Plain, waist, top, (girth * 0.6, girth * 1.4), 6, colour, true);
            continue;
        }
        let up = room * rand(&mut rng, 0.12, 0.4);
        tube(&mut b, Mat::Plain, foot, at(p, floor + up), (girth, 0.03), 6, colour, true);
        if rng.chance(0.7) {
            let down = (room - up) * rand(&mut rng, 0.15, 0.6);
            tube(&mut b, Mat::Plain, top, at(p, floor + room - down), (girth * 0.8, 0.02), 6, scale(colour, 0.9), true);
        }
    }
    // The crystals themselves: shards leaning out of each cluster.
    for (p, colour) in &clusters {
        for _ in 0..4 + rng.below(4) {
            let lean = Vec2::from_angle(rand(&mut rng, 0.0, TAU)) * rand(&mut rng, 0.0, 0.7);
            let foot = *p + at(lean * 0.6, -0.25);
            let tip = foot + Vec3::new(lean.x, 1.0, lean.y).normalize() * rand(&mut rng, 0.8, 2.6);
            tube(&mut b, Mat::Lamp, foot, tip, (rand(&mut rng, 0.14, 0.3), 0.03), 5, scale(*colour, rand(&mut rng, 0.55, 0.9)), true);
        }
    }
    // The lantern: a post, and its light on top.
    b.post(Mat::Planks, flat(lantern), Vec2::X, Vec2::splat(0.06), lantern.y - 0.2, lantern.y + 1.0, srgb(0.4, 0.3, 0.2), true);
    b.post(Mat::Lamp, flat(lantern), Vec2::X, Vec2::splat(0.14), lantern.y + 1.0, lantern.y + 1.32, warm, true);

    let down = chambers[0].level - lowest;
    let summary = plural(chambers.len(), "chamber", "chambers");
    let mut details = format!("{} · {}", plural(chambers.len(), "chamber", "chambers"), plural(tunnels.len(), "tunnel", "tunnels"));
    if down > 0.5 {
        details += &format!(" · {down:.0} m down");
    }
    if wet {
        details += &format!(" · water {:.1} m deep at the bottom", water - lowest);
    }
    for (count, one, many) in [(lit, "chamber with crystals", "chambers with crystals"), (formations, "stalagmite", "stalagmites")] {
        if count > 0 {
            details += &format!(" · {}", plural(count, one, many));
        }
    }
    let (start, goal) = (middles[0], middles[deepest]);
    let mut world = finish(b, nav, start, Some(goal), summary, details);
    world.water = wet.then_some(water);
    // (Nowhere to drive to.)
    world.park = false;
    // The lights: real ones, for the game to put on those nearest the eye.
    world.lamps.extend(glows.iter().map(|(p, c)| Lamp { at: *p, color: [c.red, c.green, c.blue], power: 1500.0, space: 0 }));
    Ok(world)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: &World) -> CollisionWorld {
        CollisionWorld::new(w.collision.clone(), w.cell)
    }

    #[test]
    fn every_chamber_is_reached_and_the_goal_is_the_deepest() {
        for (chambers, size, descent) in [(14, 22.0, 40.0), (30, 12.0, 15.0), (6, 40.0, 0.0), (2, 8.0, 5.0)] {
            for seed in 0..3 {
                let s = CaveSettings { chambers, size, descent, water: 0.0, ..CaveSettings::default() };
                let w = generate(&s, seed).unwrap();
                let (dist, _) = w.nav.dijkstra(w.start);
                assert!(dist.iter().all(|d| d.is_finite()), "{chambers} seed {seed}: somewhere's cut off");
                let (start, goal) = (w.nav.nodes[w.start as usize], w.nav.nodes[w.goal as usize]);
                let lowest = w.nav.nodes.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                assert!(start.y.abs() < 0.3 && goal.y < lowest + 0.4 && goal.y > -descent - 0.3, "{chambers} seed {seed}: from {start} to {goal}, the lowest {lowest}");
                // (As far down as asked, where there are tunnels enough to take it.)
                if chambers >= 14 {
                    assert!(goal.y < -descent + 0.6, "{chambers} seed {seed}: only {} m down", -goal.y);
                }
                assert!(w.summary.starts_with(&chambers.to_string()) && !w.park);
            }
        }
    }

    #[test]
    fn it_is_rock_all_round_and_overhead() {
        // From every chamber and tunnel: whichever way's looked, there's
        // rock (not one face of the hollow's missing).
        let ways: Vec<Vec3> = (0..26).map(|k| Vec3::new((k % 3) as f32 - 1.0, ((k / 3) % 3) as f32 - 1.0, (k / 9) as f32 - 1.0)).filter(|d| *d != Vec3::ZERO).map(|d| d.normalize()).collect();
        for seed in 0..3 {
            let w = generate(&CaveSettings::default(), seed).unwrap();
            let mut world = solid(&w);
            for p in &w.nav.nodes {
                let eye = *p + Vec3::Y * 1.2;
                assert!(!world.inside_solid(eye), "seed {seed}: {p} is in the rock");
                for way in &ways {
                    let hit = world.raycast_static(eye, eye + *way * 400.0);
                    assert!(hit.is_some(), "seed {seed}: a way out of the rock from {p} going {way}");
                }
            }
        }
    }

    #[test]
    fn there_is_room_to_walk_every_way() {
        for (seed, formations) in [(0, 1.0), (1, 0.5), (2, 1.0)] {
            let w = generate(&CaveSettings { formations, crystals: 1.0, ..CaveSettings::default() }, seed).unwrap();
            let mut world = solid(&w);
            for e in &w.nav.edges {
                let (a, c) = (w.nav.nodes[e.a as usize], w.nav.nodes[e.b as usize]);
                // No steeper than is walked; nothing in the way at the
                // knees or the chest; and the roof clear of the head.
                let run = flat(c - a).length();
                assert!((c.y - a.y).abs() <= run * 0.6 + 0.3, "seed {seed}: from {a} to {c} is too steep");
                for lift in [0.5, 1.5] {
                    assert!(world.clear(a + Vec3::Y * lift, c + Vec3::Y * lift), "seed {seed}: something's in the way from {a} to {c}, {lift} m up");
                }
                for k in 0..=(run / 1.0) as usize {
                    let p = a.lerp(c, (k as f32 / run.max(1.0)).min(1.0)) + Vec3::Y * 0.6;
                    let up = world.raycast_static(p, p + Vec3::Y * 30.0).map_or(30.0, |hit| hit.0 * 30.0);
                    assert!(up > 1.3, "seed {seed}: only {up} m over {p}");
                }
            }
        }
    }

    #[test]
    fn the_water_stands_at_the_bottom_and_the_goal_is_on_its_island() {
        for seed in 0..3 {
            for depth in [0.8, 3.0] {
                let s = CaveSettings { water: depth, ..CaveSettings::default() };
                let w = generate(&s, seed).unwrap();
                let (start, goal) = (w.nav.nodes[w.start as usize], w.nav.nodes[w.goal as usize]);
                let water = w.water.expect("water");
                // So deep over the deepest chamber's floor (which is as far
                // down as asked), the goal out of it, the start far above.
                assert!((water - (-s.descent + depth)).abs() < 0.1, "seed {seed}: the water's at {water}");
                assert!((goal.y - (water + ISLAND)).abs() < 0.2 && start.y > water + 10.0, "seed {seed}: the goal's at {goal}");
                assert!(!w.meshes[Mat::Water as usize].indices.is_empty());
                // Round the island it's as deep as asked.
                let mut world = solid(&w);
                let ring = (0..8).map(|k| goal + at(Vec2::from_angle(TAU * k as f32 / 8.0) * 8.0, 2.0));
                let deepest = ring.filter_map(|p| world.raycast_static(p, p - Vec3::Y * 12.0).map(|hit| p.y - hit.0 * 12.0)).fold(f32::MAX, f32::min);
                assert!((water - deepest - depth).abs() < 0.5, "seed {seed}: {} m deep by the island", water - deepest);
            }
            let dry = generate(&CaveSettings { water: 0.0, ..CaveSettings::default() }, seed).unwrap();
            assert!(dry.water.is_none() && dry.meshes[Mat::Water as usize].indices.is_empty());
        }
        // It never comes up to the start: in caves all on one level, none.
        let level = generate(&CaveSettings { descent: 0.0, water: 3.0, ..CaveSettings::default() }, 1).unwrap();
        assert!(level.water.is_none());
    }

    #[test]
    fn crystals_glow_in_as_many_chambers_as_asked() {
        for seed in 0..3 {
            // None: the lantern at the start is the only light. In all of
            // them: a light or more for nearly each (a cluster needs room).
            let none = generate(&CaveSettings { crystals: 0.0, ..CaveSettings::default() }, seed).unwrap();
            let all = generate(&CaveSettings { crystals: 1.0, ..CaveSettings::default() }, seed).unwrap();
            let start = none.nav.nodes[none.start as usize];
            assert!(none.lamps.len() == 1 && none.lamps[0].at.distance(start) < 4.0, "seed {seed}: {} lights", none.lamps.len());
            assert!(all.lamps.len() > 14 && all.meshes[Mat::Lamp as usize].indices.len() > none.meshes[Mat::Lamp as usize].indices.len() * 10, "seed {seed}: {} lights", all.lamps.len());
            // (No lightmap's baked for them: they're real lights.)
            assert!(all.lightmap.is_none() && all.lamps.iter().all(|l| l.power > 0.0));
        }
    }

    #[test]
    fn forty_big_chambers_stay_inside_the_budget() {
        let s = CaveSettings { chambers: 40, size: 60.0, loops: 1.0, formations: 1.0, ..CaveSettings::default() };
        let w = generate(&s, 3).unwrap();
        let tris: usize = w.meshes.iter().map(|m| m.indices.len() / 3).sum();
        assert!(w.nav.nodes.len() > 500 && tris < 700_000, "{} places, {tris} triangles", w.nav.nodes.len());
    }
}
