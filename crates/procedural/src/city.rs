//! Cities: streets on a grid or an organic graph of junctions, elevated and
//! sunken roads crossing them on other levels, and buildings zoned from tall
//! towers downtown out to houses and warehouses.
//!
//! Everything stands on a ground plane at y = 0. Paving, asphalt and
//! markings are decals just above it and the player walks on the ground
//! itself, so curbs never trip anyone. Sunken roads cut trenches out of the
//! ground; the streets crossing them do so on bridges.

use std::collections::{HashMap, VecDeque};
use std::f32::consts::{PI, TAU};

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::building::Building;
use super::interior::{self, FLATS_GLASS, Finish, Fixture, Glazing, OFFICE_GLASS, Round, Shell};
use super::mesh::{Builder, Mark, Mat, TreeKind, Uv, Walls, at, ngon, rand, scale, srgb, tree, vary};
use super::noise::perlin;
use super::{NavGraph, World, finish, plural};
use crate::maze::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CityLayout {
    #[default]
    Grid,
    Nodes,
}

impl CityLayout {
    pub const ALL: [CityLayout; 2] = [CityLayout::Grid, CityLayout::Nodes];

    pub fn name(self) -> &'static str {
        match self {
            CityLayout::Grid => "Grid",
            CityLayout::Nodes => "Organic (node-based)",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CitySettings {
    pub layout: CityLayout,
    /// Side length of the built-up area.
    pub size: f32,
    /// Block size (grid) or typical distance between junctions (organic).
    pub block: f32,
    /// Width of ordinary streets; avenues are wider.
    pub road: f32,
    /// Elevated roads crossing over the streets.
    pub overpasses: u32,
    /// Sunken roads crossing under the streets.
    pub underpasses: u32,
    /// Height of the tallest downtown towers.
    pub height: f32,
    /// How tightly buildings pack along the streets, 0..1.
    pub density: f32,
    /// Share of the city given over to parks, 0..1.
    pub parks: f32,
    /// Buildings can be gone into: doors, rooms, stairs up every storey
    /// (and onto flat roofs). Round towers stay solid, and the upper
    /// tiers of stepped ones.
    pub interiors: bool,
}

impl Default for CitySettings {
    fn default() -> Self {
        Self {
            layout: CityLayout::Grid,
            size: 480.0,
            block: 80.0,
            road: 10.0,
            overpasses: 1,
            underpasses: 1,
            height: 120.0,
            density: 0.8,
            parks: 0.12,
            interiors: true,
        }
    }
}

const SIDEWALK: f32 = 3.0;
/// Top of an elevated road's deck.
const OVER: f32 = 7.0;
/// Road surface of a sunken road.
const UNDER: f32 = 6.5;
/// Thickness of decks and bridges.
const SLAB: f32 = 1.2;
const PARAPET: f32 = 1.1;
const WALL: f32 = 0.5;
const MAX_RAMP_SLOPE: f32 = 0.3;
/// Ground around the city.
const MARGIN: f32 = 40.0;
// Decals, just above the ground.
pub(super) const Y_PARK: f32 = 0.008;
/// Lines and paths on the grass (not as high over it as a hole laid on
/// it is, see the game's `effects`).
pub(super) const Y_LINE: f32 = 0.014;
pub(super) const Y_PAVE: f32 = 0.016;
pub(super) const Y_ROAD: f32 = 0.03;
pub(super) const Y_MARK: f32 = 0.045;

// ---------------------------------------------------------------------------
// Street network

#[derive(Clone, Copy)]
struct Road {
    a: u32,
    b: u32,
    half: f32,
    avenue: bool,
    /// Index into the expressways, for the roads that cross on other levels.
    express: Option<usize>,
}

#[derive(Default)]
struct Net {
    nodes: Vec<Vec2>,
    roads: Vec<Road>,
}

impl Net {
    fn add_node(&mut self, p: Vec2) -> u32 {
        self.nodes.push(p);
        (self.nodes.len() - 1) as u32
    }

    fn add_road(&mut self, a: u32, b: u32, half: f32, avenue: bool) -> usize {
        self.roads.push(Road { a, b, half, avenue, express: None });
        self.roads.len() - 1
    }

    fn ends(&self, r: usize) -> (Vec2, Vec2) {
        let road = &self.roads[r];
        (self.nodes[road.a as usize], self.nodes[road.b as usize])
    }

    /// Roads at each node.
    fn incident(&self) -> Vec<Vec<usize>> {
        let mut inc = vec![Vec::new(); self.nodes.len()];
        for (r, road) in self.roads.iter().enumerate() {
            inc[road.a as usize].push(r);
            inc[road.b as usize].push(r);
        }
        inc
    }

    /// Put a junction on road `r` at `p` (on the road); returns it.
    fn split(&mut self, r: usize, p: Vec2) -> u32 {
        let n = self.add_node(p);
        let old = self.roads[r];
        self.roads[r].b = n;
        self.add_road(n, old.b, old.half, old.avenue);
        n
    }

    fn connected_without(&self, skip: usize) -> bool {
        let n = self.nodes.len();
        let inc = self.incident();
        let mut seen = vec![false; n];
        let mut q = VecDeque::from([0u32]);
        seen[0] = true;
        let mut count = 1;
        while let Some(c) = q.pop_front() {
            for &r in &inc[c as usize] {
                if r == skip {
                    continue;
                }
                let road = &self.roads[r];
                let nb = if road.a == c { road.b } else { road.a };
                if !seen[nb as usize] {
                    seen[nb as usize] = true;
                    count += 1;
                    q.push_back(nb);
                }
            }
        }
        count == n
    }
}

fn grid_net(s: &CitySettings) -> Net {
    let n = ((s.size / s.block).round() as usize).max(2);
    let step = s.size / n as f32;
    let mut net = Net::default();
    for j in 0..=n {
        for i in 0..=n {
            net.add_node(Vec2::new(i as f32, j as f32) * step);
        }
    }
    let id = |i: usize, j: usize| (j * (n + 1) + i) as u32;
    // Every third line, the edges included, is a wider avenue.
    let avenue = |line: usize| line.is_multiple_of(3);
    let half = |line: usize| if avenue(line) { s.road * 0.75 } else { s.road * 0.5 };
    for j in 0..=n {
        for i in 0..n {
            net.add_road(id(i, j), id(i + 1, j), half(j), avenue(j));
            net.add_road(id(j, i), id(j, i + 1), half(j), avenue(j));
        }
    }
    net
}

/// Junctions scattered evenly (Poisson disk), joined to the neighbours no
/// other junction sits between (a Gabriel graph), minus sharp angles.
fn organic_net(s: &CitySettings, rng: &mut Rng) -> Net {
    let spacing = s.block * 0.8;
    let mut pts: Vec<Vec2> = Vec::new();
    let tries = ((s.size / spacing).powi(2) * 10.0) as usize;
    for _ in 0..tries {
        let p = Vec2::new(rand(rng, 0.0, s.size), rand(rng, 0.0, s.size));
        if pts.iter().all(|q| q.distance(p) >= spacing) {
            pts.push(p);
        }
    }
    let mut net = Net::default();
    for p in &pts {
        net.add_node(*p);
    }
    let n = pts.len();
    for i in 0..n {
        for j in i + 1..n {
            let d = pts[i].distance(pts[j]);
            if d > s.block * 2.2 {
                continue;
            }
            let mid = (pts[i] + pts[j]) * 0.5;
            if (0..n).any(|k| k != i && k != j && pts[k].distance(mid) < d * 0.5 - 1e-3) {
                continue;
            }
            let avenue = d > s.block * 1.3;
            net.add_road(i as u32, j as u32, if avenue { s.road * 0.75 } else { s.road * 0.5 }, avenue);
        }
    }
    // Drop the longer of two roads leaving a junction at a sharp angle, as
    // long as everything stays connected.
    loop {
        let inc = net.incident();
        let mut drop = None;
        'nodes: for (v, roads) in inc.iter().enumerate() {
            let p = net.nodes[v];
            let mut arms: Vec<(f32, usize, f32)> = roads
                .iter()
                .map(|&r| {
                    let (a, b) = net.ends(r);
                    let o = if a == p { b } else { a };
                    let d = o - p;
                    (d.y.atan2(d.x), r, d.length())
                })
                .collect();
            arms.sort_by(|x, y| x.0.total_cmp(&y.0));
            for k in 0..arms.len() {
                let (x, y) = (arms[k], arms[(k + 1) % arms.len()]);
                let mut gap = y.0 - x.0;
                if gap <= 0.0 {
                    gap += TAU;
                }
                if arms.len() > 1 && gap < 0.5 {
                    let longer = if x.2 > y.2 { x.1 } else { y.1 };
                    if net.connected_without(longer) {
                        drop = Some(longer);
                        break 'nodes;
                    }
                }
            }
        }
        let Some(r) = drop else { break };
        net.roads.swap_remove(r);
    }
    net
}

// ---------------------------------------------------------------------------
// Junction shapes

struct Junction {
    /// Distance from the node where each of its roads' own surface starts.
    trims: HashMap<usize, f32>,
    /// Outline around the node (star-shaped around it).
    outline: Vec<Vec2>,
}

/// Where roads of the given half widths meet at `p`: the corners of the
/// curbs between neighbouring roads decide how far back each road starts.
fn junction(p: Vec2, arms: &[(usize, Vec2, f32)]) -> Junction {
    let mut arms = arms.to_vec();
    arms.sort_by(|a, b| a.1.y.atan2(a.1.x).total_cmp(&b.1.y.atan2(b.1.x)));
    let k = arms.len();
    // Per gap between neighbouring roads (counter-clockwise): how far along
    // each the curb corner is, and the corner.
    let mut corners: Vec<Option<(f32, f32, Vec2)>> = Vec::with_capacity(k);
    for i in 0..k {
        let (_, di, hi) = arms[i];
        let (_, dj, hj) = arms[(i + 1) % k];
        let mut gap = di.perp_dot(dj).atan2(di.dot(dj));
        if gap <= 1e-4 {
            gap += TAU;
        }
        if gap < PI - 0.05 {
            let p1 = p + di.perp() * hi;
            let p2 = p - dj.perp() * hj;
            let den = di.perp_dot(dj);
            let t = ((p2 - p1).perp_dot(dj) / den).clamp(0.0, 60.0);
            let u = ((p2 - p1).perp_dot(di) / den).clamp(0.0, 60.0);
            corners.push(Some((t, u, p1 + di * t)));
        } else {
            corners.push(None);
        }
    }
    let mut trims = HashMap::new();
    let mut outline = Vec::new();
    for i in 0..k {
        let (r, d, h) = arms[i];
        let before = corners[(i + k - 1) % k].map_or(0.0, |c| c.1);
        let after = corners[i].map_or(0.0, |c| c.0);
        let trim = before.max(after) + 1.0;
        trims.insert(r, trim);
        outline.push(p + d * trim - d.perp() * h);
        outline.push(p + d * trim + d.perp() * h);
        match corners[i] {
            Some((_, _, c)) => outline.push(c),
            None => {
                let (_, dj, hj) = arms[(i + 1) % k];
                outline.push(p + d.perp() * h);
                outline.push(p - dj.perp() * hj);
            }
        }
    }
    outline.dedup_by(|a, b| a.distance(*b) < 1e-3);
    if outline.len() > 1 && outline[0].distance(outline[outline.len() - 1]) < 1e-3 {
        outline.pop();
    }
    Junction { trims, outline }
}

fn junctions(net: &Net, extra: f32) -> Vec<Junction> {
    let inc = net.incident();
    (0..net.nodes.len())
        .map(|v| {
            let p = net.nodes[v];
            let arms: Vec<(usize, Vec2, f32)> = inc[v]
                .iter()
                .map(|&r| {
                    let (a, b) = net.ends(r);
                    let other = if net.roads[r].a as usize == v { b } else { a };
                    (r, (other - p).normalize_or(Vec2::X), net.roads[r].half + extra)
                })
                .collect();
            junction(p, &arms)
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Grade-separated roads

#[derive(Clone)]
struct Express {
    over: bool,
    /// 0: runs along x at z = `at`; 1: along z at x = `at`.
    axis: usize,
    at: f32,
    /// Along the axis: the junctions at the ends, the ramps' feet, ramp length.
    a: f32,
    b: f32,
    r0: f32,
    r1: f32,
    ramp: f32,
    /// Road surface height in the middle (negative when sunken).
    level: f32,
    /// Carriageway width.
    width: f32,
    na: u32,
    nb: u32,
    /// Roads and junctions over a sunken road, one bridge per cluster.
    bridges: Vec<(Vec<usize>, Vec<u32>)>,
}

impl Express {
    fn point(&self, s: f32) -> Vec2 {
        if self.axis == 0 { Vec2::new(s, self.at) } else { Vec2::new(self.at, s) }
    }

    fn dir(&self) -> Vec2 {
        if self.axis == 0 { Vec2::X } else { Vec2::Y }
    }

    fn side(&self) -> Vec2 {
        self.dir().perp()
    }

    /// Road surface height at `s`.
    fn y(&self, s: f32) -> f32 {
        let up = ((s - self.r0) / self.ramp).clamp(0.0, 1.0);
        let down = ((self.r1 - s) / self.ramp).clamp(0.0, 1.0);
        self.level * up.min(down)
    }

    fn pos(&self, s: f32, o: f32, y: f32) -> Vec3 {
        at(self.point(s) + self.side() * o, y)
    }

    /// Outer half width, walls included.
    fn outer(&self) -> f32 {
        self.width * 0.5 + WALL
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Busy {
    /// A street crossing: (road, along-axis position).
    Street(usize, f32),
    /// A road running close alongside without crossing.
    Near(usize),
    Node(u32),
    Trench,
}

/// Lay out a road along `axis` at `at` that crosses over (or under) the
/// streets between two of them, joining those two at new junctions. The
/// ramps go where there's a long enough gap between crossings.
/// `outlines` are the junctions' paved outlines.
fn plan(net: &mut Net, outlines: &[Vec<Vec2>], over: bool, axis: usize, at: f32, width: f32, trenches: &[Express]) -> Option<Express> {
    let across = 1 - axis;
    let level = if over { OVER } else { -UNDER };
    let ramp_min = level.abs() / MAX_RAMP_SLOPE;
    // Every road whose paving reaches into the new road's way, for as far
    // along it as it does (a shallow crossing covers a long stretch).
    let reach = width * 0.5 + WALL + 1.0;
    let mut busy: Vec<(f32, f32, Busy)> = Vec::new();
    for (r, road) in net.roads.iter().enumerate() {
        if road.express.is_some() {
            continue;
        }
        let (pa, pb) = (net.nodes[road.a as usize], net.nodes[road.b as usize]);
        let piece = clip(&corridor(pa, pb, road.half + SIDEWALK), across, at - reach, at + reach);
        if piece.len() < 3 {
            continue;
        }
        let (s0, s1) = piece.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p[axis]), hi.max(p[axis])));
        let (ca, cb) = (pa[across] - at, pb[across] - at);
        let kind = if (ca > 0.0) != (cb > 0.0) { Busy::Street(r, pa.lerp(pb, ca / (ca - cb))[axis]) } else { Busy::Near(r) };
        busy.push((s0 - 2.0, s1 + 2.0, kind));
    }
    // Junctions whose paving comes near: the new road's own junctions at
    // its ends need room too.
    for (v, outline) in outlines.iter().enumerate() {
        let range = |i: usize| outline.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p[i]), hi.max(p[i])));
        let ((c0, c1), (s0, s1)) = (range(across), range(axis));
        let near = width * 0.5 + WALL + 8.0;
        if c1 > at - near && c0 < at + near {
            busy.push((s0 - 2.0, s1 + 2.0, Busy::Node(v as u32)));
        }
    }
    for t in trenches {
        if t.axis != axis && at > t.r0 - 2.0 && at < t.r1 + 2.0 {
            let half = t.outer() + 3.0;
            busy.push((t.at - half, t.at + half, Busy::Trench));
        }
    }
    busy.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Merge overlapping stretches.
    struct Group {
        lo: f32,
        hi: f32,
        streets: Vec<(usize, f32)>,
        roads: Vec<usize>,
        nodes: Vec<u32>,
        other: bool,
        trench: bool,
    }
    let mut groups: Vec<Group> = Vec::new();
    for (lo, hi, kind) in busy {
        if groups.last().is_none_or(|g| lo > g.hi) {
            groups.push(Group { lo, hi, streets: Vec::new(), roads: Vec::new(), nodes: Vec::new(), other: false, trench: false });
        }
        let g = groups.last_mut().unwrap();
        g.hi = g.hi.max(hi);
        match kind {
            Busy::Street(r, s) => {
                g.streets.push((r, s));
                g.roads.push(r);
            }
            Busy::Near(r) => {
                g.roads.push(r);
                g.other = true;
            }
            Busy::Node(v) => {
                g.nodes.push(v);
                g.other = true;
            }
            Busy::Trench => {
                g.other = true;
                g.trench = true;
            }
        }
    }
    // Where the new road can join the streets: at a lone street crossing
    // (which gets a new junction), or at a junction the line runs through
    // (which gets a new arm, so leave its corners room to grow).
    #[derive(Clone, Copy)]
    enum End {
        Split(usize, f32),
        Node(u32, f32),
    }
    let end = |g: &Group| -> Option<(End, f32)> {
        if g.streets.len() == 1 && !g.other {
            let (r, s) = g.streets[0];
            return Some((End::Split(r, s), 1.0));
        }
        if let [v] = g.nodes[..]
            && !g.trench
            && (net.nodes[v as usize][across] - at).abs() < 0.5
            && g.roads.iter().all(|r| net.roads[*r].a == v || net.roads[*r].b == v)
        {
            return Some((End::Node(v, net.nodes[v as usize][axis]), 8.0));
        }
        None
    };
    // The longest stretch between two such ends with room for a ramp next
    // to each and something to cross in between.
    let k = groups.len();
    let mut best: Option<(usize, usize)> = None;
    for first in 0..k.saturating_sub(2) {
        let Some((_, m0)) = end(&groups[first]) else { continue };
        if groups[first + 1].lo - groups[first].hi < ramp_min + 1.0 + m0 {
            continue;
        }
        for last in first + 2..k {
            let Some((_, m1)) = end(&groups[last]) else { continue };
            if groups[last].lo - groups[last - 1].hi >= ramp_min + 1.0 + m1
                && best.is_none_or(|(f, l)| groups[last].lo - groups[first].hi > groups[l].lo - groups[f].hi)
            {
                best = Some((first, last));
            }
        }
    }
    let (first, last) = best?;
    let ((end_a, m0), (end_b, m1)) = (end(&groups[first])?, end(&groups[last])?);
    let r0 = groups[first].hi + m0;
    let r1 = groups[last].lo - m1;
    let ramp = (groups[first + 1].lo - 1.0 - r0).min(r1 - groups[last - 1].hi - 1.0).min(level.abs() / 0.12);
    let bridges = groups[first + 1..last].iter().map(|g| (g.roads.clone(), g.nodes.clone())).collect();
    let point = |s: f32| if axis == 0 { Vec2::new(s, at) } else { Vec2::new(at, s) };
    let mut join = |end: End| match end {
        End::Split(r, s) => (net.split(r, point(s)), s),
        End::Node(v, s) => (v, s),
    };
    let (na, sa) = join(end_a);
    let (nb, sb) = join(end_b);
    Some(Express { over, axis, at, a: sa, b: sb, r0, r1, ramp, level, width, na, nb, bridges })
}

// ---------------------------------------------------------------------------
// Placing things without overlaps

/// Separating-axis test for two convex polygons.
fn overlap(a: &[Vec2], b: &[Vec2]) -> bool {
    for poly in [a, b] {
        let n = poly.len();
        for i in 0..n {
            let axis = (poly[(i + 1) % n] - poly[i]).perp();
            let range = |p: &[Vec2]| p.iter().fold((f32::MAX, f32::MIN), |(lo, hi), q| (lo.min(q.dot(axis)), hi.max(q.dot(axis))));
            let ((a0, a1), (b0, b1)) = (range(a), range(b));
            if a1 <= b0 || b1 <= a0 {
                return false;
            }
        }
    }
    true
}

fn hull(mut pts: Vec<Vec2>) -> Vec<Vec2> {
    pts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    pts.dedup_by(|a, b| a.distance(*b) < 1e-4);
    if pts.len() < 3 {
        return pts;
    }
    let cross = |o: Vec2, a: Vec2, b: Vec2| (a - o).perp_dot(b - o);
    let mut lower: Vec<Vec2> = Vec::new();
    for p in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], *p) <= 0.0 {
            lower.pop();
        }
        lower.push(*p);
    }
    let mut upper: Vec<Vec2> = Vec::new();
    for p in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], *p) <= 0.0 {
            upper.pop();
        }
        upper.push(*p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// Rectangle around segment `a`–`b`, `half` to either side.
fn corridor(a: Vec2, b: Vec2, half: f32) -> Vec<Vec2> {
    let n = (b - a).normalize_or(Vec2::X).perp() * half;
    vec![a - n, b - n, b + n, a + n]
}

/// Convex polygons in a coarse grid, for overlap checks.
struct Space {
    cell: f32,
    grid: HashMap<(i32, i32), Vec<usize>>,
    shapes: Vec<Vec<Vec2>>,
}

impl Space {
    fn new(cell: f32) -> Self {
        Space { cell, grid: HashMap::new(), shapes: Vec::new() }
    }

    fn cells(&self, pts: &[Vec2]) -> impl Iterator<Item = (i32, i32)> + use<> {
        let (lo, hi) = pts.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let (lo, hi) = ((lo / self.cell).floor().as_ivec2(), (hi / self.cell).floor().as_ivec2());
        (lo.x..=hi.x).flat_map(move |x| (lo.y..=hi.y).map(move |y| (x, y)))
    }

    fn add(&mut self, pts: Vec<Vec2>) {
        let id = self.shapes.len();
        for c in self.cells(&pts).collect::<Vec<_>>() {
            self.grid.entry(c).or_default().push(id);
        }
        self.shapes.push(pts);
    }

    fn hits(&self, pts: &[Vec2]) -> bool {
        self.cells(pts).any(|c| self.grid.get(&c).is_some_and(|ids| ids.iter().any(|&i| overlap(&self.shapes[i], pts))))
    }
}

// ---------------------------------------------------------------------------
// Drawing roads

fn quad_at(pts: [Vec2; 4], y: f32) -> [Vec3; 4] {
    pts.map(|p| at(p, y))
}

/// A flat strip between two points, `half` wide either side, at height `y`.
pub(super) fn strip_decal(b: &mut Builder, mat: Mat, p: Vec2, q: Vec2, half: f32, y: f32, color: LinearRgba) {
    if p.distance(q) < 1e-3 {
        return;
    }
    let n = (q - p).normalize().perp() * half;
    b.decal(mat, &quad_at([p - n, q - n, q + n, p + n], y), Vec3::Y, color);
}

/// A flat fan from `centre` to a closed `ring` (a junction's paving or
/// asphalt), facing up, just above the ground.
fn disc_decal(b: &mut Builder, mat: Mat, centre: Vec3, ring: &[Vec3], color: LinearRgba) {
    for k in 0..ring.len() {
        b.decal(mat, &[centre, ring[k], ring[(k + 1) % ring.len()]], Vec3::Y, color);
    }
}

const TOP: u8 = 1;
const BOTTOM: u8 = 2;
const INNER: u8 = 4;
const OUTER: u8 = 8;
const ENDS: u8 = 16;

/// Part of a grade-separated road: the slice between offsets `o0 < o1`
/// across it, from `lo(s)` to `hi(s)`, over the samples `ss` along it.
#[allow(clippy::too_many_arguments)]
fn slice(
    b: &mut Builder,
    e: &Express,
    ss: &[f32],
    (o0, o1): (f32, f32),
    lo: &dyn Fn(f32) -> f32,
    hi: &dyn Fn(f32) -> f32,
    faces: u8,
    (mat, color): (Mat, LinearRgba),
) {
    let side = at(e.side(), 0.0);
    let dir = at(e.dir(), 0.0);
    for w in ss.windows(2) {
        let (s0, s1) = (w[0], w[1]);
        let p = |s: f32, o: f32, y: f32| e.pos(s, o, y);
        if faces & TOP != 0 {
            b.poly(mat, &[p(s0, o0, hi(s0)), p(s1, o0, hi(s1)), p(s1, o1, hi(s1)), p(s0, o1, hi(s0))], Vec3::Y, color, Uv::World, true);
        }
        if faces & BOTTOM != 0 {
            let under = scale(color, 0.6);
            b.poly(mat, &[p(s0, o0, lo(s0)), p(s1, o0, lo(s1)), p(s1, o1, lo(s1)), p(s0, o1, lo(s0))], Vec3::NEG_Y, under, Uv::World, true);
        }
        for (flag, o, want) in [(INNER, o0, -side), (OUTER, o1, side)] {
            if faces & flag != 0 {
                b.poly(mat, &[p(s0, o, lo(s0)), p(s1, o, lo(s1)), p(s1, o, hi(s1)), p(s0, o, hi(s0))], want, scale(color, 0.85), Uv::World, true);
            }
        }
    }
    if faces & ENDS != 0
        && let (Some(&first), Some(&last)) = (ss.first(), ss.last())
    {
        for (s, want) in [(first, -dir), (last, dir)] {
            let pts = [e.pos(s, o0, lo(s)), e.pos(s, o1, lo(s)), e.pos(s, o1, hi(s)), e.pos(s, o0, hi(s))];
            b.poly(mat, &pts, want, scale(color, 0.8), Uv::World, true);
        }
    }
}

/// Dashed centre line along `p`→`q`, from `from` to `to` metres along it.
pub(super) fn dashes(b: &mut Builder, p: Vec2, q: Vec2, from: f32, to: f32, height: &dyn Fn(Vec2) -> f32, white: LinearRgba) {
    let len = p.distance(q);
    if len < 1e-3 {
        return;
    }
    let d = (q - p) / len;
    let n = d.perp() * 0.08;
    let mut t = from;
    while t + 3.0 <= to {
        let (a, c) = (p + d * t, p + d * (t + 3.0));
        let pts = [at(a - n, height(a)), at(c - n, height(c)), at(c + n, height(c)), at(a + n, height(a))];
        b.decal(Mat::Plain, &pts, Vec3::Y, white);
        t += 7.0;
    }
}

// ---------------------------------------------------------------------------
// Buildings

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Tower,
    Stepped,
    Round,
    Office,
    Flats,
    LBlock,
    House,
    Warehouse,
    Civic,
    Park,
}

/// Size ranges of a building's plot.
pub(super) struct Plot {
    /// Along the street.
    pub width: (f32, f32),
    pub depth: (f32, f32),
    /// To the next plot along the street.
    pub gap: (f32, f32),
    /// From the pavement.
    pub setback: (f32, f32),
}

impl Kind {
    pub(super) fn plot(self) -> Plot {
        let (width, depth, gap, setback) = match self {
            Kind::Tower => ((22.0, 34.0), (22.0, 32.0), (1.0, 4.0), (1.0, 3.0)),
            Kind::Stepped => ((26.0, 38.0), (24.0, 34.0), (2.0, 5.0), (1.0, 3.0)),
            Kind::Round => ((20.0, 30.0), (20.0, 30.0), (3.0, 6.0), (2.0, 4.0)),
            Kind::Office => ((18.0, 30.0), (16.0, 26.0), (0.0, 3.0), (0.5, 2.0)),
            Kind::Flats => ((16.0, 30.0), (12.0, 18.0), (0.0, 2.0), (0.5, 2.0)),
            Kind::LBlock => ((26.0, 38.0), (20.0, 30.0), (1.0, 3.0), (0.5, 2.0)),
            Kind::House => ((9.0, 13.0), (9.0, 12.0), (3.0, 6.0), (3.0, 6.0)),
            Kind::Warehouse => ((26.0, 44.0), (20.0, 32.0), (3.0, 8.0), (4.0, 8.0)),
            Kind::Civic => ((28.0, 36.0), (28.0, 36.0), (4.0, 8.0), (4.0, 8.0)),
            Kind::Park => ((24.0, 48.0), (18.0, 40.0), (0.0, 2.0), (0.5, 1.0)),
        };
        Plot { width, depth, gap, setback }
    }

    fn pick(zone: f32, rng: &mut Rng) -> Kind {
        let x = rand(rng, 0.0, 1.0);
        if zone < 0.32 {
            [(0.5, Kind::Tower), (0.72, Kind::Stepped), (0.85, Kind::Round), (0.96, Kind::Office), (1.0, Kind::Civic)]
                .into_iter()
                .find(|(p, _)| x < *p)
                .map_or(Kind::Tower, |(_, k)| k)
        } else if zone < 0.68 {
            [(0.45, Kind::Flats), (0.68, Kind::Office), (0.84, Kind::LBlock), (0.9, Kind::Stepped), (0.94, Kind::Civic), (1.0, Kind::Warehouse)]
                .into_iter()
                .find(|(p, _)| x < *p)
                .map_or(Kind::Flats, |(_, k)| k)
        } else {
            [(0.62, Kind::House), (0.8, Kind::Flats), (1.0, Kind::Warehouse)]
                .into_iter()
                .find(|(p, _)| x < *p)
                .map_or(Kind::House, |(_, k)| k)
        }
    }
}

/// A rectangular plot: front corner `o`, along the street `d`, away from it `n`.
#[derive(Clone, Copy)]
pub(super) struct Lot {
    pub o: Vec2,
    pub d: Vec2,
    pub n: Vec2,
    pub w: f32,
    pub dep: f32,
}

impl Lot {
    pub(super) fn corners(&self) -> Vec<Vec2> {
        let (o, d, n) = (self.o, self.d * self.w, self.n * self.dep);
        vec![o, o + d, o + d + n, o + n]
    }

    pub(super) fn centre(&self) -> Vec2 {
        self.o + self.d * (self.w * 0.5) + self.n * (self.dep * 0.5)
    }

    pub(super) fn inset(&self, by: f32) -> Lot {
        let by = by.min(self.w * 0.45).min(self.dep * 0.45);
        Lot { o: self.o + (self.d + self.n) * by, w: self.w - 2.0 * by, dep: self.dep - 2.0 * by, ..*self }
    }
}

pub(super) fn pick<T: Copy>(rng: &mut Rng, items: &[T]) -> T {
    items[rng.below(items.len())]
}

/// Window bays fit to a facade.
pub(super) const OFFICE: (f32, f32) = (3.0, 3.6);
const FLATS: (f32, f32) = (3.2, 3.0);

fn floors(height: f32, floor: f32) -> f32 {
    (height / floor).round().max(1.0) * floor
}

#[derive(Default)]
pub(super) struct Counts {
    pub buildings: usize,
    pub towers: usize,
    pub houses: usize,
    pub parks: usize,
    /// Buildings that can be gone into, and their rooms.
    pub open: usize,
    pub rooms: usize,
}

/// How a building's insides look: (walls, floors).
/// What a building of `kind` is done in inside: its walls' colour, its
/// floors, and the rest ([`Finish`]): offices carpeted under suspended
/// ceilings, warehouses bare concrete, civic buildings tiled, homes in
/// boards or parquet with a tiled room, papered now and then.
fn insides(kind: Kind, rng: &mut Rng) -> (LinearRgba, (Mat, LinearRgba), Finish) {
    match kind {
        Kind::Tower | Kind::Stepped | Kind::Office | Kind::Round => {
            let carpet = pick(rng, &[srgb(0.42, 0.46, 0.52), srgb(0.5, 0.48, 0.44), srgb(0.36, 0.4, 0.38)]);
            (srgb(0.9, 0.9, 0.88), (Mat::Carpet, carpet), Finish { ceiling: Mat::Panels, lamps: Fixture::Panel, ..Finish::PLAIN })
        }
        Kind::Warehouse => (srgb(0.72, 0.72, 0.7), (Mat::Concrete, srgb(0.56, 0.56, 0.55)), Finish::BARE),
        Kind::Civic => (srgb(0.94, 0.9, 0.82), (Mat::Ceramic, srgb(0.78, 0.74, 0.68)), Finish { lamps: Fixture::Panel, ..Finish::PLAIN }),
        _ => {
            let plaster = pick(rng, &[srgb(0.94, 0.9, 0.82), srgb(0.88, 0.9, 0.86), srgb(0.95, 0.88, 0.8), srgb(0.86, 0.88, 0.92)]);
            let wood = vary(srgb(0.62, 0.46, 0.32), rng, 0.1);
            let floor = if rng.chance(0.35) { (Mat::Parquet, wood) } else { (Mat::Planks, wood) };
            let walls = if rng.chance(0.3) { Mat::Wallpaper } else { Mat::Plaster };
            let tiles = pick(rng, &[srgb(0.86, 0.86, 0.84), srgb(0.78, 0.84, 0.86), srgb(0.88, 0.82, 0.74)]);
            (plaster, floor, Finish { walls, wet: Some((Mat::Ceramic, tiles)), ..Finish::PLAIN })
        }
    }
}

/// A building on `lot` to be gone into, `storeys` of `storey` each.
#[allow(clippy::too_many_arguments)]
pub(super) fn shell(lot: Lot, storeys: usize, storey: f32, outside: Walls, glazing: Option<Glazing>, inside: (LinearRgba, (Mat, LinearRgba), Finish), roof: Option<LinearRgba>) -> Shell {
    Shell {
        o: lot.o,
        d: lot.d,
        n: lot.n,
        w: lot.w,
        dep: lot.dep,
        storeys: storeys.max(1),
        storey,
        base: 0.0,
        outside,
        glazing,
        plaster: inside.0,
        floor: inside.1,
        finish: inside.2,
        flat_roof: roof.map(|c| (Mat::Plain, c)),
        door_side: 0,
        wide_door: false,
        stairs: true,
    }
}

/// `shell` planned as part of the building under way (see [`raise`]),
/// counting it.
pub(super) fn go_in(b: &mut Builder, shell: &Shell, rng: &mut Rng, counts: &mut Counts) {
    let planned = interior::plan(shell, rng);
    counts.rooms += planned.census().0;
    counts.open += 1;
    put(b, planned);
}

/// `part` taken into the building under way (the first of it, or more:
/// another tier, a wing, a room on its roof).
pub(super) fn put(b: &mut Builder, part: Building) {
    match &mut b.planned {
        Some(building) => building.absorb(part),
        None => b.planned = Some(part),
    }
}

/// The building under way finished, if there is one: whatever's been
/// drawn since `mark` is its trim; kept as it was planned, to be built
/// when the ways about are put together (`floorplan::merge`).
pub(super) fn raise(b: &mut Builder, mark: Mark) {
    let Some(mut building) = b.planned.take() else { return };
    building.trim = b.take(mark);
    b.buildings.push(building);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn building(b: &mut Builder, kind: Kind, lot: Lot, tallest: f32, inside: bool, rng: &mut Rng, counts: &mut Counts) {
    let roof = vary(srgb(0.50, 0.50, 0.52), rng, 0.06);
    let glass = [srgb(0.72, 0.80, 0.88), srgb(0.64, 0.76, 0.76), srgb(0.84, 0.76, 0.64), srgb(0.84, 0.86, 0.88), srgb(0.58, 0.64, 0.78)];
    let plaster = [srgb(0.94, 0.88, 0.76), srgb(0.96, 0.95, 0.92), srgb(0.90, 0.74, 0.58), srgb(0.88, 0.68, 0.64), srgb(0.76, 0.54, 0.46), srgb(0.82, 0.82, 0.86)];
    let facade = |mat: Mat, color: LinearRgba, bays: (f32, f32)| Walls { mat, color, foot: 0.72, facade: Some(bays) };
    if kind != Kind::Park {
        counts.buildings += 1;
    }
    let mark = b.mark();
    match kind {
        Kind::Tower => {
            counts.towers += 1;
            let h = floors(tallest * rand(rng, 0.5, 1.0), OFFICE.1);
            let color = vary(pick(rng, &glass), rng, 0.05);
            if inside {
                let s = shell(lot, (h / OFFICE.1).round() as usize, OFFICE.1, facade(Mat::Office, color, OFFICE), Some(OFFICE_GLASS), insides(kind, rng), Some(roof));
                go_in(b, &s, rng, counts);
            } else {
                b.prism(&lot.corners(), 0.0, h, facade(Mat::Office, color, OFFICE), Some((Mat::Plain, roof)), None, true);
            }
            rooftop(b, lot, h, roof, inside, rng);
        }
        Kind::Stepped => {
            counts.towers += 1;
            let h = floors(tallest * rand(rng, 0.55, 1.0), OFFICE.1);
            let color = vary(pick(rng, &glass), rng, 0.05);
            let tiers = 2 + rng.below(2);
            let mut base = 0.0;
            let mut last = 0;
            for t in 0..tiers {
                let share = [0.5, 0.3, 0.2][t.min(2)] * if tiers == 2 { 1.25 } else { 1.0 };
                let top = if t + 1 == tiers { h } else { floors(base + h * share, OFFICE.1).min(h) };
                // (Nothing left over for it: the one below is the top.)
                if top - base < OFFICE.1 * 0.5 {
                    break;
                }
                last = t;
                let step = lot.inset(t as f32 * lot.w.min(lot.dep) * 0.14);
                if inside {
                    // Each tier a shell of its own, the upper ones standing
                    // on the roof below (its terrace round them, the stairs
                    // below coming up onto it), each with its own door at
                    // that level and stairs on up.
                    let storeys = ((top - base) / OFFICE.1).round() as usize;
                    let s = shell(step, storeys, OFFICE.1, facade(Mat::Office, color, OFFICE), Some(OFFICE_GLASS), insides(kind, rng), Some(roof));
                    go_in(b, &Shell { base, ..s }, rng, counts);
                } else {
                    b.prism(&step.corners(), base, top, facade(Mat::Office, color, OFFICE), Some((Mat::Plain, roof)), None, true);
                }
                base = top;
            }
            rooftop(b, lot.inset(last as f32 * lot.w.min(lot.dep) * 0.14), base, roof, inside, rng);
        }
        Kind::Round => {
            counts.towers += 1;
            let h = floors(tallest * rand(rng, 0.45, 0.85), OFFICE.1);
            let color = vary(pick(rng, &glass), rng, 0.05);
            let c = lot.centre();
            let r = lot.w.min(lot.dep) * 0.5;
            let turn = rand(rng, 0.0, 1.0);
            if inside {
                // Gone into: the tower round its core of stairs, its door
                // on the street; the crown a room on its roof, the stairs
                // coming up into it, a door out onto the roof.
                let (plaster, floor, finish) = insides(kind, rng);
                let storeys = (h / OFFICE.1).round() as usize;
                let front = -lot.n;
                let tower = Round {
                    c,
                    r,
                    sides: 14,
                    turn,
                    front,
                    storeys,
                    storey: OFFICE.1,
                    base: 0.0,
                    outside: facade(Mat::Office, color, OFFICE),
                    glazing: Some(OFFICE_GLASS),
                    plaster,
                    floor,
                    finish,
                    flat_roof: Some((Mat::Plain, roof)),
                    stairs: true,
                };
                let planned = interior::plan_round(&tower, rng);
                (counts.rooms, counts.open) = (counts.rooms + planned.census().0, counts.open + 1);
                put(b, planned);
                let crown = Round { r: r * 0.8, turn: 0.2, storeys: 1, storey: 3.0, base: h, outside: Walls::plain(Mat::Plain, scale(color, 0.8)), glazing: None, stairs: false, ..tower };
                put(b, interior::plan_round(&crown, rng));
            } else {
                let foot = ngon(c, r, 14, turn);
                b.prism(&foot, 0.0, h, facade(Mat::Office, color, OFFICE), Some((Mat::Plain, roof)), None, true);
                let crown = ngon(c, r * 0.8, 14, 0.2);
                b.prism(&crown, h, h + 3.0, Walls::plain(Mat::Plain, scale(color, 0.8)), Some((Mat::Plain, roof)), None, true);
            }
            if rng.chance(0.5) {
                super::mesh::cone(b, at(c, h + 3.0), rand(rng, 8.0, 16.0), r * 0.3, 8, scale(roof, 1.2), true);
            }
        }
        Kind::Office => {
            let h = floors((tallest * 0.45).clamp(14.0, 60.0) * rand(rng, 0.6, 1.0), OFFICE.1);
            let color = vary(pick(rng, &[srgb(0.88, 0.85, 0.78), srgb(0.80, 0.80, 0.80), srgb(0.92, 0.90, 0.86)]), rng, 0.05);
            if inside {
                let s = shell(lot, (h / OFFICE.1).round() as usize, OFFICE.1, facade(Mat::Office, color, OFFICE), Some(OFFICE_GLASS), insides(kind, rng), Some(roof));
                go_in(b, &s, rng, counts);
            } else {
                b.prism(&lot.corners(), 0.0, h, facade(Mat::Office, color, OFFICE), Some((Mat::Plain, roof)), None, true);
            }
            rooftop(b, lot, h, roof, inside, rng);
        }
        Kind::Flats => {
            let h = floors((tallest * 0.3).clamp(9.0, 36.0) * rand(rng, 0.6, 1.0), FLATS.1);
            let color = vary(pick(rng, &plaster), rng, 0.05);
            if inside {
                let s = shell(lot, (h / FLATS.1).round() as usize, FLATS.1, facade(Mat::Flats, color, FLATS), Some(FLATS_GLASS), insides(kind, rng), Some(roof));
                go_in(b, &s, rng, counts);
            } else {
                b.prism(&lot.corners(), 0.0, h, facade(Mat::Flats, color, FLATS), Some((Mat::Plain, roof)), None, true);
            }
            let hut = lot.inset(lot.w.min(lot.dep) * 0.38);
            match inside {
                true => roof_room(b, hut, h, 3.0, scale(color, 0.85), roof, rng),
                false => b.prism(&hut.corners(), h, h + 2.6, Walls::plain(Mat::Plain, scale(color, 0.85)), Some((Mat::Plain, roof)), None, true),
            }
        }
        Kind::LBlock => {
            let h = floors((tallest * 0.3).clamp(9.0, 36.0) * rand(rng, 0.6, 1.0), FLATS.1);
            let color = vary(pick(rng, &plaster), rng, 0.05);
            let front = Lot { dep: lot.dep * 0.45, ..lot };
            if inside {
                let s = shell(front, (h / FLATS.1).round() as usize, FLATS.1, facade(Mat::Flats, color, FLATS), Some(FLATS_GLASS), insides(kind, rng), Some(roof));
                go_in(b, &s, rng, counts);
            } else {
                b.prism(&front.corners(), 0.0, h, facade(Mat::Flats, color, FLATS), Some((Mat::Plain, roof)), None, true);
            }
            // The wing goes back from one end, a little taller or lower.
            let wing_w = lot.w * 0.4;
            let o = if rng.chance(0.5) { lot.o } else { lot.o + lot.d * (lot.w - wing_w) };
            let wing = Lot { o: o + lot.n * (lot.dep * 0.45), w: wing_w, dep: lot.dep * 0.55, ..lot };
            let wh = (h + FLATS.1 * if rng.chance(0.5) { 1.0 } else { -1.0 }).max(FLATS.1 * 2.0);
            if inside {
                // (Its door at the back: its front is up against the other.)
                let s = shell(wing, (wh / FLATS.1).round() as usize, FLATS.1, facade(Mat::Flats, color, FLATS), Some(FLATS_GLASS), insides(kind, rng), Some(roof));
                go_in(b, &Shell { door_side: 2, ..s }, rng, counts);
            } else {
                b.prism(&wing.corners(), 0.0, wh, facade(Mat::Flats, color, FLATS), Some((Mat::Plain, roof)), None, true);
            }
        }
        Kind::House => {
            counts.houses += 1;
            let storeys = 1.0 + rng.below(2) as f32;
            let wall = storeys * 2.8;
            let house = lot.inset(rand(rng, 0.5, 1.5));
            let color = vary(pick(rng, &[srgb(0.96, 0.94, 0.89), srgb(0.95, 0.87, 0.68), srgb(0.80, 0.88, 0.92), srgb(0.88, 0.82, 0.74), srgb(0.78, 0.58, 0.48)]), rng, 0.04);
            let tiles = vary(pick(rng, &[srgb(0.58, 0.30, 0.24), srgb(0.42, 0.38, 0.36), srgb(0.52, 0.40, 0.30)]), rng, 0.06);
            if inside {
                let s = shell(house, storeys as usize, 2.8, facade(Mat::Flats, color, (2.8, 2.8)), Some(FLATS_GLASS), insides(kind, rng), None);
                go_in(b, &s, rng, counts);
            } else {
                b.prism(&house.corners(), 0.0, wall, facade(Mat::Flats, color, (2.8, 2.8)), None, None, true);
            }
            gable(b, house, wall, tiles, color);
        }
        Kind::Warehouse => {
            let h = rand(rng, 7.0, 11.0);
            let color = vary(pick(rng, &[srgb(0.68, 0.64, 0.60), srgb(0.66, 0.46, 0.40), srgb(0.58, 0.63, 0.66)]), rng, 0.05);
            let mat = if rng.chance(0.5) { Mat::Brick } else { Mat::Plain };
            if inside {
                let s = shell(lot, 1, h, Walls { mat, color, foot: 0.75, facade: None }, None, insides(kind, rng), Some(roof));
                go_in(b, &Shell { wide_door: true, ..s }, rng, counts);
            } else {
                b.prism(&lot.corners(), 0.0, h, Walls { mat, color, foot: 0.75, facade: None }, Some((Mat::Plain, roof)), None, true);
            }
            for k in 0..3 {
                let c = lot.o + lot.d * (lot.w * (0.25 + 0.25 * k as f32)) + lot.n * (lot.dep * 0.5);
                b.prism(&ngon(c, 1.2, 4, 0.785 + lot.d.y.atan2(lot.d.x)), h, h + 1.2, Walls::plain(Mat::Plain, roof), Some((Mat::Plain, scale(roof, 0.9))), None, true);
            }
        }
        Kind::Civic => {
            let base = floors(rand(rng, 9.0, 13.0), FLATS.1);
            let stone = vary(srgb(0.90, 0.87, 0.80), rng, 0.03);
            if inside {
                let s = shell(lot, 3, base / 3.0, facade(Mat::Flats, stone, (3.6, base / 3.0)), Some(FLATS_GLASS), insides(kind, rng), Some(scale(stone, 0.8)));
                go_in(b, &s, rng, counts);
            } else {
                b.prism(&lot.corners(), 0.0, base, facade(Mat::Flats, stone, (3.6, base / 3.0)), Some((Mat::Plain, scale(stone, 0.8))), None, true);
            }
            let c = lot.centre();
            let r = lot.w.min(lot.dep) * 0.32;
            b.prism(&ngon(c, r, 12, 0.0), base, base + 3.0, Walls::plain(Mat::Plain, stone), None, None, true);
            let dome = if rng.chance(0.5) { srgb(0.46, 0.66, 0.56) } else { srgb(0.90, 0.88, 0.84) };
            let mut prev: Vec<Vec3> = ngon(c, r, 12, 0.0).into_iter().map(|p| at(p, base + 3.0)).collect();
            let centre = at(c, base + 3.0);
            for k in 1..=4 {
                let a = k as f32 / 4.0 * PI * 0.5;
                let ring: Vec<Vec3> = ngon(c, r * a.cos().max(0.08), 12, 0.0).into_iter().map(|p| at(p, base + 3.0 + r * a.sin())).collect();
                b.band(Mat::Plain, &prev, &ring, centre, (scale(dome, 0.9 + 0.025 * k as f32), scale(dome, 0.92 + 0.025 * k as f32)), true);
                prev = ring;
            }
            b.disc(Mat::Plain, at(c, base + 3.0 + r), &prev, Vec3::Y, dome, true);
        }
        Kind::Park => {
            counts.parks += 1;
            let grass = vary(srgb(0.36, 0.56, 0.26), rng, 0.05);
            b.decal(Mat::Plain, &lot.corners().into_iter().map(|p| at(p, Y_PARK)).collect::<Vec<_>>(), Vec3::Y, grass);
            let trees = ((lot.w * lot.dep) / 90.0).round().clamp(2.0, 12.0) as usize;
            let mut placed: Vec<Vec2> = Vec::new();
            for _ in 0..trees * 6 {
                if placed.len() >= trees {
                    break;
                }
                let p = lot.o + lot.d * rand(rng, 2.5, lot.w - 2.5) + lot.n * rand(rng, 2.5, lot.dep - 2.5);
                if placed.iter().all(|q| q.distance(p) > 5.0) {
                    placed.push(p);
                    let kind = if rng.chance(0.75) { TreeKind::Round } else { TreeKind::Conifer };
                    tree(b, at(p, 0.0), rand(rng, 5.0, 9.0), kind, rng);
                }
            }
        }
    }
    raise(b, mark);
}

/// Plant room and maybe an antenna on a flat roof: with the building
/// gone into (`inside`), a room to walk into from the roof and an antenna
/// that's solid; else a box and a mast to look at.
pub(super) fn rooftop(b: &mut Builder, lot: Lot, h: f32, roof: LinearRgba, inside: bool, rng: &mut Rng) {
    let room = lot.inset(lot.w.min(lot.dep) * 0.3);
    match inside {
        true => roof_room(b, room, h, 4.0, scale(roof, 0.9), roof, rng),
        false => b.prism(&room.corners(), h, h + 4.0, Walls::plain(Mat::Plain, scale(roof, 0.9)), Some((Mat::Plain, roof)), None, true),
    }
    if rng.chance(0.35) {
        let c = room.centre();
        b.beam(Mat::Plain, at(c, h + 4.0), at(c, h + 4.0 + rand(rng, 6.0, 16.0)), 0.15, srgb(0.75, 0.75, 0.78), inside);
    }
}

/// A room on a roof at `h`, on `lot`, `high` tall: one storey, gone into
/// by a door in its front from the roof (no stairs), a ceiling inside and
/// a flat roof over it.
fn roof_room(b: &mut Builder, lot: Lot, h: f32, high: f32, color: LinearRgba, roof: LinearRgba, rng: &mut Rng) {
    let inside = (srgb(0.84, 0.84, 0.82), (Mat::Concrete, srgb(0.46, 0.46, 0.48)), Finish::BARE);
    let s = shell(lot, 1, high, Walls::plain(Mat::Plain, color), None, inside, Some(roof));
    put(b, interior::plan(&Shell { base: h, stairs: false, ..s }, rng));
}

/// Pitched roof over a house's walls, ridge along its longer side.
pub(super) fn gable(b: &mut Builder, lot: Lot, wall: f32, tiles: LinearRgba, color: LinearRgba) {
    let (long, short, ll, sl) = if lot.w >= lot.dep { (lot.d, lot.n, lot.w, lot.dep) } else { (lot.n, lot.d, lot.dep, lot.w) };
    let m = lot.centre();
    let pitch = 0.7f32.tan();
    let (over_end, over_eave) = (0.25, 0.4);
    let (a, c) = (ll * 0.5 + over_end, sl * 0.5 + over_eave);
    // Eaves dip below the wall top so the roof meets the walls' edge.
    let eave = wall - over_eave * pitch;
    let ridge = wall + sl * 0.5 * pitch;
    for s in [-1.0f32, 1.0] {
        let pts = [
            at(m - long * a + short * (c * s), eave),
            at(m + long * a + short * (c * s), eave),
            at(m + long * a, ridge),
            at(m - long * a, ridge),
        ];
        let want = Vec3::Y + at(short * s, 0.0);
        b.poly(Mat::Brick, &pts, want, tiles, Uv::World, true);
        // Seen from below, under the eaves.
        b.poly(Mat::Plain, &pts, -want, scale(tiles, 0.5), Uv::World, false);
    }
    for e in [-1.0f32, 1.0] {
        let end = m + long * (ll * 0.5 * e);
        let pts = [at(end - short * (sl * 0.5), wall), at(end + short * (sl * 0.5), wall), at(end, ridge)];
        b.poly(Mat::Plain, &pts, at(long * e, 0.0), color, Uv::World, true);
    }
}

// ---------------------------------------------------------------------------

pub fn generate(s: &CitySettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0xC17E);
    let nseed = rng.next_u64() as u32;
    let size = s.size.max(100.0);
    let s = &CitySettings { size, block: s.block.clamp(30.0, size * 0.5), ..s.clone() };
    let mut net = match s.layout {
        CityLayout::Grid => grid_net(s),
        CityLayout::Nodes => organic_net(s, &mut rng),
    };
    if net.roads.is_empty() {
        return Err("No streets fit in this city. Make it bigger or the blocks smaller.".into());
    }

    // Sunken roads first (they run along z), then elevated ones (along x),
    // which have to clear the trenches.
    let width = (s.road * 1.2).max(9.0);
    let mut express: Vec<Express> = Vec::new();
    let step = match s.layout {
        CityLayout::Grid => s.size / ((s.size / s.block).round().max(2.0)),
        CityLayout::Nodes => s.block,
    };
    let mut skipped = 0;
    for over in [false, true] {
        let wanted = if over { s.overpasses } else { s.underpasses };
        let axis = if over { 0 } else { 1 };
        let mut lines: Vec<f32> = match s.layout {
            // Through the middle of a row of blocks.
            CityLayout::Grid => (0..(s.size / step).round() as usize).map(|k| (k as f32 + 0.5) * step).collect(),
            // Evenly spread, and through each junction.
            CityLayout::Nodes => (0..48)
                .map(|m| s.size * (0.06 + 0.88 * (m as f32 + 0.5) / 48.0))
                .chain(net.nodes.iter().map(|p| p[1 - axis]).filter(|c| *c > s.size * 0.06 && *c < s.size * 0.94))
                .collect(),
        };
        rng.shuffle(&mut lines);
        let mut made = 0;
        for at in lines {
            if made >= wanted {
                break;
            }
            if express.iter().any(|e| e.axis == axis && (e.at - at).abs() < width + 40.0) {
                continue;
            }
            let trenches: Vec<Express> = express.iter().filter(|e| !e.over).cloned().collect();
            let outlines: Vec<Vec<Vec2>> = junctions(&net, SIDEWALK).into_iter().map(|j| j.outline).collect();
            if let Some(e) = plan(&mut net, &outlines, over, axis, at, width, &trenches) {
                let road = net.add_road(e.na, e.nb, width * 0.5, false);
                net.roads[road].express = Some(express.len());
                express.push(e);
                made += 1;
            }
        }
        skipped += (wanted - made) as usize;
    }

    let asphalt = junctions(&net, 0.0);
    let paving = junctions(&net, SIDEWALK);
    let mut b = Builder::default();
    let grass = srgb(0.42, 0.56, 0.32);
    let pave = srgb(0.70, 0.69, 0.66);
    let tar = srgb(0.23, 0.23, 0.25);
    let white = srgb(0.93, 0.93, 0.89);
    let yellow = srgb(0.92, 0.76, 0.26);
    let concrete = srgb(0.66, 0.65, 0.62);

    // Ground, with holes where sunken roads run.
    let holes: Vec<(Vec2, Vec2)> = express
        .iter()
        .filter(|e| !e.over)
        .map(|e| {
            let (p, q) = (e.pos(e.r0, -e.outer(), 0.0), e.pos(e.r1, e.outer(), 0.0));
            (Vec2::new(p.x.min(q.x), p.z.min(q.z)), Vec2::new(p.x.max(q.x), p.z.max(q.z)))
        })
        .collect();
    let (lo, hi) = (Vec2::splat(-MARGIN), Vec2::splat(s.size + MARGIN));
    let mut xs = vec![lo.x, hi.x];
    let mut zs = vec![lo.y, hi.y];
    for (a, c) in &holes {
        xs.extend([a.x, c.x]);
        zs.extend([a.y, c.y]);
    }
    for v in [&mut xs, &mut zs] {
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    }
    for i in 0..xs.len() - 1 {
        for j in 0..zs.len() - 1 {
            let mid = Vec2::new((xs[i] + xs[i + 1]) * 0.5, (zs[j] + zs[j + 1]) * 0.5);
            if holes.iter().any(|(a, c)| mid.cmpgt(*a).all() && mid.cmplt(*c).all()) {
                continue;
            }
            let quad = quad_at([Vec2::new(xs[i], zs[j]), Vec2::new(xs[i + 1], zs[j]), Vec2::new(xs[i + 1], zs[j + 1]), Vec2::new(xs[i], zs[j + 1])], 0.0);
            b.poly(Mat::Plain, &quad, Vec3::Y, grass, Uv::World, true);
        }
    }

    // Streets: paving, asphalt, markings.
    for (v, j) in paving.iter().enumerate() {
        disc_decal(&mut b, Mat::Stone, at(net.nodes[v], Y_PAVE), &j.outline.iter().map(|p| at(*p, Y_PAVE)).collect::<Vec<_>>(), pave);
    }
    for (v, j) in asphalt.iter().enumerate() {
        disc_decal(&mut b, Mat::Plain, at(net.nodes[v], Y_ROAD), &j.outline.iter().map(|p| at(*p, Y_ROAD)).collect::<Vec<_>>(), tar);
    }
    let inc = net.incident();
    let flat_y = |y: f32| move |_: Vec2| y;
    for (r, road) in net.roads.iter().enumerate() {
        if road.express.is_some() {
            continue;
        }
        let (p, q) = net.ends(r);
        let len = p.distance(q);
        let d = (q - p) / len.max(1e-3);
        let (ta, tb) = (asphalt[road.a as usize].trims[&r], asphalt[road.b as usize].trims[&r]);
        let (pa, pb) = (paving[road.a as usize].trims[&r], paving[road.b as usize].trims[&r]);
        if pa + pb < len {
            strip_decal(&mut b, Mat::Stone, p + d * pa, q - d * pb, road.half + SIDEWALK, Y_PAVE, pave);
        }
        if ta + tb < len {
            strip_decal(&mut b, Mat::Plain, p + d * ta, q - d * tb, road.half, Y_ROAD, tar);
            if road.avenue {
                for o in [-0.2, 0.2] {
                    let n = d.perp() * o;
                    strip_decal(&mut b, Mat::Plain, p + d * (ta + 2.0) + n, q - d * (tb + 2.0) + n, 0.07, Y_MARK, yellow);
                }
            } else {
                dashes(&mut b, p, q, ta + 2.0, len - tb - 2.0, &flat_y(Y_MARK), white);
            }
            // Zebra crossings where three or more roads meet.
            for (node, from, t, dir) in [(road.a, p, ta, d), (road.b, q, tb, -d)] {
                if inc[node as usize].len() < 3 || len < ta + tb + 8.0 {
                    continue;
                }
                let mut o = -road.half + 0.6;
                while o + 0.5 <= road.half - 0.4 {
                    let c = from + dir * (t + 0.5) + dir.perp() * (o + 0.25);
                    strip_decal(&mut b, Mat::Plain, c, c + dir * 3.0, 0.25, Y_MARK, white);
                    o += 1.0;
                }
            }
        }
    }

    // Grade-separated roads.
    for (ei, e) in express.iter().enumerate() {
        let road = net.roads.iter().position(|r| r.express == Some(ei)).expect("expressway road");
        let (ta, tb) = (asphalt[e.na as usize].trims[&road], asphalt[e.nb as usize].trims[&road]);
        let (pa, pb) = (paving[e.na as usize].trims[&road], paving[e.nb as usize].trims[&road]);
        let half = e.width * 0.5;
        // Flat stretches between the junctions and the ramps.
        for (s0, s1, p0, p1) in [(e.a + ta, e.r0, e.a + pa, e.r0), (e.r1, e.b - tb, e.r1, e.b - pb)] {
            if p1 > p0 {
                strip_decal(&mut b, Mat::Stone, e.point(p0), e.point(p1), half + SIDEWALK, Y_PAVE, pave);
            }
            if s1 > s0 {
                strip_decal(&mut b, Mat::Plain, e.point(s0), e.point(s1), half, Y_ROAD, tar);
            }
        }
        let mut ss = vec![e.r0, e.r0 + e.ramp];
        let mid = e.r1 - e.ramp - (e.r0 + e.ramp);
        let n = (mid / 12.0).ceil().max(1.0) as usize;
        ss.extend((1..=n).map(|k| e.r0 + e.ramp + mid * k as f32 / n as f32));
        ss.push(e.r1);
        let y = |s: f32| e.y(s);
        let ground = |_: f32| 0.0;
        slice(&mut b, e, &ss, (-half, half), &y, &y, TOP, (Mat::Plain, tar));
        let surface = |p: Vec2| e.y(p[e.axis]) + 0.03;
        dashes(&mut b, e.point(e.a), e.point(e.b), ta + 2.0, e.b - e.a - tb - 2.0, &surface, white);
        let up_ramp = [e.r0, e.r0 + e.ramp];
        let down_ramp = [e.r1 - e.ramp, e.r1];
        let elevated = &ss[1..ss.len() - 1];
        if e.over {
            let rail = |s: f32| e.y(s) + PARAPET;
            for o in [(half, half + WALL), (-half - WALL, -half)] {
                slice(&mut b, e, &ss, o, &y, &rail, INNER | OUTER | TOP | ENDS, (Mat::Plain, concrete));
            }
            for ramp in [&up_ramp[..], &down_ramp[..]] {
                slice(&mut b, e, ramp, (-e.outer(), e.outer()), &ground, &y, INNER | OUTER | ENDS, (Mat::Stone, concrete));
            }
            let under = |s: f32| e.y(s) - SLAB;
            slice(&mut b, e, elevated, (-e.outer(), e.outer()), &under, &y, INNER | OUTER | BOTTOM, (Mat::Plain, concrete));
            // Pillars, clear of the streets and junctions underneath.
            let mut s0 = e.r0 + e.ramp + 10.0;
            while s0 < e.r1 - e.ramp - 8.0 {
                let (c, d) = (e.point(s0), e.dir());
                let n = d.perp() * (e.width * 0.35 + 1.0);
                let foot = [c - d * 1.8 - n, c + d * 1.8 - n, c + d * 1.8 + n, c - d * 1.8 + n];
                let on_street = net.roads.iter().enumerate().any(|(r, road)| {
                    let (p, q) = net.ends(r);
                    road.express.is_none() && overlap(&corridor(p, q, road.half + SIDEWALK), &foot)
                });
                let on_junction = paving.iter().any(|j| overlap(&hull(j.outline.clone()), &foot));
                if !on_street && !on_junction {
                    b.post(Mat::Plain, c, d, Vec2::new(0.8, e.width * 0.35), 0.0, e.y(s0) - SLAB, scale(concrete, 0.9), true);
                }
                s0 += 24.0;
            }
        } else {
            // Retaining walls up to the ground, guard walls along the top
            // except where streets bridge over.
            let top = |_: f32| 0.0;
            slice(&mut b, e, &ss, (-half - WALL, -half), &y, &top, OUTER, (Mat::Stone, concrete));
            slice(&mut b, e, &ss, (half, half + WALL), &y, &top, INNER, (Mat::Stone, concrete));
            let mut gaps: Vec<(f32, f32)> = Vec::new();
            let across = 1 - e.axis;
            let (lo, hi) = (e.at - e.outer(), e.at + e.outer());
            for (roads, nodes) in &e.bridges {
                let mut pts = Vec::new();
                for &r in roads {
                    let (p, q) = net.ends(r);
                    pts.extend(clip(&corridor(p, q, net.roads[r].half + SIDEWALK), across, lo, hi));
                }
                for &v in nodes {
                    pts.extend(clip(&hull(paving[v as usize].outline.clone()), across, lo, hi));
                }
                let span = hull(pts);
                if span.len() < 3 {
                    continue;
                }
                let (a0, a1) = span.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p[e.axis]), hi.max(p[e.axis])));
                gaps.push((a0 - 0.1, a1 + 0.1));
                b.prism(&span, -SLAB, 0.0, Walls::plain(Mat::Plain, concrete), Some((Mat::Plain, concrete)), Some((Mat::Plain, scale(concrete, 0.6))), true);
                // Guard walls along the edges that face the open trench.
                let mid = span.iter().copied().sum::<Vec2>() / span.len() as f32;
                for i in 0..span.len() {
                    let (u, w) = (span[i], span[(i + 1) % span.len()]);
                    let on_side = |x: f32| (u[across] - x).abs() < 0.05 && (w[across] - x).abs() < 0.05;
                    if on_side(lo) || on_side(hi) || u.distance(w) < 0.3 {
                        continue;
                    }
                    let mut inward = (w - u).normalize().perp() * (WALL * 0.5);
                    if inward.dot(mid - u) < 0.0 {
                        inward = -inward;
                    }
                    let wall = clip(&corridor(u + inward, w + inward, WALL * 0.5), across, lo, hi);
                    if wall.len() >= 3 {
                        b.prism(&wall, 0.0, PARAPET, Walls::plain(Mat::Plain, concrete), Some((Mat::Plain, concrete)), None, true);
                    }
                }
            }
            gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut runs = Vec::new();
            let mut from = e.r0;
            for (g0, g1) in gaps {
                if g0 > from {
                    runs.push((from, g0));
                }
                from = from.max(g1);
            }
            if from < e.r1 {
                runs.push((from, e.r1));
            }
            let rail = |_: f32| PARAPET;
            for (r0, r1) in runs {
                for o in [(half, half + WALL), (-half - WALL, -half)] {
                    slice(&mut b, e, &[r0, r1], o, &top, &rail, INNER | OUTER | TOP | ENDS, (Mat::Plain, concrete));
                }
            }
        }
    }

    // Buildings along every street, kept off roads, paving and each other.
    let mut space = Space::new(32.0);
    for j in &paving {
        space.add(hull(j.outline.clone()));
    }
    for (r, road) in net.roads.iter().enumerate() {
        let (p, q) = net.ends(r);
        let extra = if road.express.is_some() { WALL + 3.0 } else { 0.3 };
        space.add(corridor(p, q, road.half + SIDEWALK + extra));
    }
    let centre = Vec2::splat(s.size * 0.5);
    let park_cut = 0.55 - s.parks * 1.6;
    let mut counts = Counts::default();
    let order: Vec<usize> = (0..net.roads.len()).collect();
    for r in order {
        let road = net.roads[r];
        if road.express.is_some() {
            continue;
        }
        let (p, q) = net.ends(r);
        let len = p.distance(q);
        let d = (q - p) / len.max(1e-3);
        let (ta, tb) = (paving[road.a as usize].trims[&r], paving[road.b as usize].trims[&r]);
        for side in [-1.0f32, 1.0] {
            let n = d.perp() * side;
            let front = road.half + SIDEWALK;
            let mut t = ta + 1.0;
            while t < len - tb - 6.0 {
                let probe = p + d * t + n * (front + 12.0);
                let zone = (probe - centre).length() / (s.size * 0.5) + 0.12 * perlin(probe / 90.0, nseed);
                let park = s.parks > 0.0 && perlin(probe / 140.0, nseed ^ 0x9A) > park_cut;
                let kind = if park { Kind::Park } else { Kind::pick(zone, &mut rng) };
                let plot = kind.plot();
                let loose = 1.5 - s.density;
                let w = rand(&mut rng, plot.width.0, plot.width.1).min(len - tb - t - 1.0);
                if w < plot.width.0 * 0.6 {
                    break;
                }
                let setback = rand(&mut rng, plot.setback.0, plot.setback.1);
                let mut dep = rand(&mut rng, plot.depth.0, plot.depth.1);
                if kind == Kind::Round {
                    dep = w;
                }
                let mut placed = false;
                for _ in 0..3 {
                    let lot = Lot { o: p + d * t + n * (front + setback), d, n, w, dep };
                    let outline = lot.corners();
                    let inside = outline.iter().all(|c| c.cmpge(Vec2::splat(-MARGIN * 0.5)).all() && c.cmple(Vec2::splat(s.size + MARGIN * 0.5)).all());
                    if inside && !space.hits(&outline) {
                        if !rng.chance((1.0 - s.density) * 0.5) || kind == Kind::Park {
                            let zone_height = s.height * (1.0 - zone / 0.9).clamp(0.0, 1.0).powf(1.6);
                            building(&mut b, kind, lot, zone_height.max(14.0), s.interiors, &mut rng, &mut counts);
                        }
                        space.add(outline);
                        placed = true;
                        break;
                    }
                    dep *= 0.65;
                    if dep < plot.depth.0 * 0.5 {
                        break;
                    }
                }
                t += if placed { w + rand(&mut rng, plot.gap.0, plot.gap.1) * loose } else { 4.0 };
            }
        }
    }

    // Fill what's left inside blocks, lined up with the nearest street.
    let fill = (s.block * 0.4).max(18.0);
    let cells = (s.size / fill) as usize;
    for j in 0..cells {
        for i in 0..cells {
            let c = (Vec2::new(i as f32, j as f32) + Vec2::new(rand(&mut rng, 0.3, 0.7), rand(&mut rng, 0.3, 0.7))) * fill;
            if !rng.chance(s.density) {
                continue;
            }
            let Some(d) = net
                .roads
                .iter()
                .enumerate()
                .filter(|(_, r)| r.express.is_none())
                .map(|(r, _)| {
                    let (p, q) = net.ends(r);
                    let t = ((c - p).dot(q - p) / p.distance_squared(q).max(1e-6)).clamp(0.0, 1.0);
                    (c.distance(p.lerp(q, t)), (q - p).normalize_or(Vec2::X))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, d)| d)
            else {
                continue;
            };
            let zone = (c - centre).length() / (s.size * 0.5) + 0.12 * perlin(c / 90.0, nseed);
            let park = s.parks > 0.0 && perlin(c / 140.0, nseed ^ 0x9A) > park_cut;
            let kind = if park { Kind::Park } else { Kind::pick(zone, &mut rng) };
            let plot = kind.plot();
            let (w, mut dep) = (rand(&mut rng, plot.width.0, plot.width.1), rand(&mut rng, plot.depth.0, plot.depth.1));
            if kind == Kind::Round {
                dep = w;
            }
            let n = d.perp();
            let lot = Lot { o: c - d * (w * 0.5) - n * (dep * 0.5), d, n, w, dep };
            let outline = lot.corners();
            if !space.hits(&outline) {
                let zone_height = s.height * (1.0 - zone / 0.9).clamp(0.0, 1.0).powf(1.6);
                building(&mut b, kind, lot, zone_height.max(14.0), s.interiors, &mut rng, &mut counts);
                space.add(outline);
            }
        }
    }

    // Route graph: junctions, and the grade-separated roads as chains along
    // their ramps and decks.
    let mut nav = NavGraph::default();
    for p in &net.nodes {
        nav.add_node(at(*p, 0.0));
    }
    for road in &net.roads {
        match road.express {
            None => nav.add_edge(road.a, road.b, Vec::new()),
            Some(ei) => {
                let e = &express[ei];
                let mut stops = vec![e.r0, e.r0 + e.ramp];
                let mid = e.r1 - e.ramp - (e.r0 + e.ramp);
                let n = (mid / 40.0).ceil().max(1.0) as usize;
                stops.extend((1..n).map(|k| e.r0 + e.ramp + mid * k as f32 / n as f32));
                stops.extend([e.r1 - e.ramp, e.r1]);
                let mut prev = e.na;
                for s0 in stops {
                    let id = nav.add_node(at(e.point(s0), e.y(s0)));
                    nav.add_edge(prev, id, Vec::new());
                    prev = id;
                }
                nav.add_edge(prev, e.nb, Vec::new());
            }
        }
    }
    let corner = Vec2::ZERO;
    let start = (0..net.nodes.len()).min_by(|&a, &c| net.nodes[a].distance(corner).total_cmp(&net.nodes[c].distance(corner))).unwrap_or(0) as u32;
    // The ways about the buildings, joined to the streets.
    super::floorplan::merge(&mut nav, &mut b);

    let overs = express.iter().filter(|e| e.over).count();
    let unders = express.len() - overs;
    let mut details = format!(
        "{:.0} m across · {}, {} · {}, {}\n{} ({}, {}) · {}",
        s.size,
        plural(net.nodes.len(), "junction", "junctions"),
        plural(net.roads.len() - express.len(), "street", "streets"),
        plural(overs, "overpass", "overpasses"),
        plural(unders, "underpass", "underpasses"),
        plural(counts.buildings, "building", "buildings"),
        plural(counts.towers, "tower", "towers"),
        plural(counts.houses, "house", "houses"),
        plural(counts.parks, "park", "parks"),
    );
    if s.interiors {
        details += &format!(" · {} to go into ({})", counts.open, plural(counts.rooms, "room", "rooms"));
    }
    if skipped > 0 {
        let what = plural(skipped, "grade-separated road", "grade-separated roads");
        details += &format!(" · {what} didn't fit (bigger blocks help)");
    }
    let summary = plural(counts.buildings, "building", "buildings");
    Ok(finish(b, nav, start, None, summary, details))
}

/// The part of convex polygon `poly` with `lo <= p[axis] <= hi`.
fn clip(poly: &[Vec2], axis: usize, lo: f32, hi: f32) -> Vec<Vec2> {
    let mut out = poly.to_vec();
    for (bound, keep_above) in [(lo, true), (hi, false)] {
        let inside = |p: Vec2| if keep_above { p[axis] >= bound } else { p[axis] <= bound };
        let mut next = Vec::new();
        for i in 0..out.len() {
            let (a, c) = (out[i], out[(i + 1) % out.len()]);
            if inside(a) {
                next.push(a);
            }
            if inside(a) != inside(c) {
                let t = (bound - a[axis]) / (c[axis] - a[axis]);
                next.push(a + (c - a) * t);
            }
        }
        out = next;
        if out.is_empty() {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;

    /// `kind` built on a 40 m lot at the origin, gone into, from `seed`.
    fn built(kind: Kind, seed: u64) -> (CollisionWorld, Lot) {
        let lot = Lot { o: Vec2::ZERO, d: Vec2::X, n: Vec2::Y, w: 40.0, dep: 36.0 };
        let mut b = Builder::default();
        building(&mut b, kind, lot, 90.0, true, &mut Rng::new(seed), &mut Counts::default());
        raised(&mut b);
        (CollisionWorld::new(b.collision, 2.0), lot)
    }

    /// The buildings kept in `b` as they were planned, built into it.
    fn raised(b: &mut Builder) {
        for building in std::mem::take(&mut b.buildings) {
            building.build(b, crate::building::Detail::Full);
        }
    }

    /// Floors, ceilings and roofs met going straight down from high above
    /// `at` (across) to the ground, top first.
    fn levels(w: &mut CollisionWorld, at: Vec2) -> Vec<f32> {
        let (mut y, mut found) = (400.0, Vec::new());
        while let Some(h) = w.ray(Vec3::new(at.x, y, at.y), Vec3::new(at.x, -1.0, at.y)) {
            let hit = y - (y + 1.0) * h.t;
            found.push(hit);
            y = hit - 0.3;
            if y < 0.0 {
                break;
            }
        }
        found
    }

    #[test]
    fn insides_are_done_in_what_suits_the_kind_of_building() {
        // How much of each finish a building of a kind has inside (m², up
        // facing or not).
        let area = |kind: Kind, seed: u64, mat: Mat| {
            let lot = Lot { o: Vec2::ZERO, d: Vec2::X, n: Vec2::Y, w: 24.0, dep: 18.0 };
            let mut b = Builder::default();
            building(&mut b, kind, lot, 40.0, true, &mut Rng::new(seed), &mut Counts::default());
            raised(&mut b);
            let buf = &b.bufs[mat as usize];
            let at = |i: u32| Vec3::from_array(buf.positions[i as usize]);
            buf.indices.chunks(3).map(|t| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length() * 0.5).sum::<f32>()
        };
        for seed in 0..3 {
            // Offices carpeted under panels, their stairs bare, landings tiled.
            for mat in [Mat::Carpet, Mat::Panels, Mat::Plaster, Mat::Concrete, Mat::Ceramic] {
                assert!(area(Kind::Office, seed, mat) > 4.0, "seed {seed}: an office without {mat:?}");
            }
            assert_eq!(area(Kind::Office, seed, Mat::Planks), 0.0);
            // A warehouse all bare concrete; civic buildings tiled.
            assert!(area(Kind::Warehouse, seed, Mat::Concrete) > 100.0 && area(Kind::Warehouse, seed, Mat::Plaster) == 0.0);
            assert!(area(Kind::Civic, seed, Mat::Ceramic) > 100.0);
            // Flats in boards or parquet, a room on each storey tiled, and
            // a wall's paper now and then (over a few).
            let wood = area(Kind::Flats, seed, Mat::Planks) + area(Kind::Flats, seed, Mat::Parquet);
            let (tiled, wood_floors) = (area(Kind::Flats, seed, Mat::Ceramic), wood);
            assert!(wood_floors > 100.0 && tiled > 8.0 && tiled < wood_floors * 0.5, "seed {seed}: flats with {wood_floors} m² of wood, {tiled} tiled");
        }
        let papered = (0..12).filter(|seed| area(Kind::Flats, *seed, Mat::Wallpaper) > 0.0).count();
        assert!((1..12).contains(&papered), "{papered} of 12 flats papered");
    }

    #[test]
    fn every_tier_of_a_stepped_tower_can_be_gone_into() {
        // Down through it, a floor (or ceiling) at least every storey all
        // the way to the ground: an upper tier left a solid block would be
        // a gap as tall as the tier.
        for seed in 0..4 {
            let (mut w, lot) = built(Kind::Stepped, seed);
            let found = levels(&mut w, lot.centre() + Vec2::new(1.0, 0.7));
            assert!(found.len() > 10, "seed {seed}: {found:?}");
            let gap = found.windows(2).map(|p| p[0] - p[1]).fold(0.0, f32::max);
            assert!(gap < OFFICE.1 + 0.6, "seed {seed}: a gap of {gap} m: {found:?}");
        }
    }

    #[test]
    fn rooms_on_roofs_have_a_door_from_the_roof() {
        // A tower's plant room and a block of flats' hut: in at the door
        // from the roof in front of it, a ceiling over the inside.
        for kind in [Kind::Tower, Kind::Flats] {
            for seed in 0..3 {
                let (mut w, lot) = built(kind, seed);
                // The room's roof, then its floor (off the middle,
                // clear of any antenna).
                let found = levels(&mut w, lot.centre() + Vec2::new(1.0, 0.7));
                let (roof, floor) = (found[0], found.get(1).copied().unwrap_or(0.0));
                assert!(roof - floor > 2.5 && roof - floor < 4.5, "{kind:?} seed {seed}: no room under the roof: {found:?}");
                // From the roof in front, through the door, to just inside.
                let room = lot.inset(lot.w.min(lot.dep) * if kind == Kind::Tower { 0.3 } else { 0.38 });
                let (front, inside) = (room.o + room.d * (room.w * 0.5) - room.n * 2.0, room.o + room.d * (room.w * 0.5) + room.n * 1.0);
                let hit = w.ray(at(front, floor + 1.4), at(inside, floor + 1.4)).map(|h| (at(front, floor + 1.4).lerp(at(inside, floor + 1.4), h.t), h.normal));
                assert!(hit.is_none(), "{kind:?} seed {seed}: the door's shut: {hit:?} from {front} to {inside} at {}", floor + 1.4);
            }
        }
    }

    #[test]
    fn grade_separated_roads_have_decks_and_trenches() {
        for layout in CityLayout::ALL {
            for seed in 0..4 {
                let s = CitySettings { layout, overpasses: 2, underpasses: 2, ..CitySettings::default() };
                let w = generate(&s, seed).expect("city");
                // Walkable surfaces up on the decks and down in the trenches.
                let up = |t: &[Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero().y > 0.9;
                let deck = w.collision.iter().filter(|t| up(t) && t.iter().all(|p| (p.y - OVER).abs() < 0.05)).count();
                let trench = w.collision.iter().filter(|t| up(t) && t.iter().all(|p| (p.y + UNDER).abs() < 0.05)).count();
                let overs = !w.details.contains(" 0 overpasses");
                let unders = !w.details.contains(" 0 underpasses");
                assert!(!overs || deck > 0, "{layout:?} seed {seed}: overpass without a deck ({})", w.details);
                assert!(!unders || trench > 0, "{layout:?} seed {seed}: underpass without a trench ({})", w.details);
                // The streets' paving, asphalt and markings drawn over the
                // ground (and the decks), facing up, kept as decals.
                let drawn = |y: f32| w.decals.iter().filter(|t| up(t) && t.iter().all(|p| (p.y - y).abs() < 1e-4)).count();
                assert!([Y_PAVE, Y_ROAD, Y_MARK].iter().all(|y| drawn(*y) > 0) && w.decals.iter().all(up), "{layout:?} seed {seed}");
            }
        }
    }
}
