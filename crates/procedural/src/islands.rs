//! Floating islands joined by paths. Which neighbours get a path is carved
//! like a maze over the graph of paths that could be built, so the maze
//! algorithms and the loops setting shape the route, and the path style
//! decides what the paths are made of.
//!
//! Or a descent: no paths at all, the islands strung out down a great height,
//! each a drop from the edge of one above. The way down branches and joins
//! again; every island has a drop onwards, so there are no dead ends to be
//! stuck in (there's no climbing back up). Start at the top, goal at the
//! bottom.

use std::f32::consts::{PI, TAU};

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::mesh::{Builder, Mat, TEX, TreeKind, Uv, Walls, at, flat, rand, scale, srgb, tree, vary};
use super::{NavGraph, World, finish, plural};
use crate::collision::closest_segments;
use crate::maze::{self, Algorithm, Rng};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum IslandShape {
    #[default]
    Rocky,
    Geometric,
    Mixed,
}

impl IslandShape {
    pub const ALL: [IslandShape; 3] = [IslandShape::Rocky, IslandShape::Geometric, IslandShape::Mixed];

    pub fn name(self) -> &'static str {
        match self {
            IslandShape::Rocky => "Rocky islands",
            IslandShape::Geometric => "Geometric shapes",
            IslandShape::Mixed => "Mixed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum IslandLayout {
    #[default]
    Cluster,
    Descent,
}

impl IslandLayout {
    pub const ALL: [IslandLayout; 2] = [IslandLayout::Cluster, IslandLayout::Descent];

    pub fn name(self) -> &'static str {
        match self {
            IslandLayout::Cluster => "Cluster",
            IslandLayout::Descent => "Descent",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PathStyle {
    #[default]
    Mixed,
    Bridge,
    Rope,
    Stairs,
    Stones,
}

impl PathStyle {
    pub const ALL: [PathStyle; 5] = [PathStyle::Mixed, PathStyle::Bridge, PathStyle::Rope, PathStyle::Stairs, PathStyle::Stones];

    pub fn name(self) -> &'static str {
        match self {
            PathStyle::Mixed => "Mixed (by slope and length)",
            PathStyle::Bridge => "Plank bridges",
            PathStyle::Rope => "Rope bridges",
            PathStyle::Stairs => "Stone stairs",
            PathStyle::Stones => "Stepping stones (jump)",
        }
    }

    /// Steepest slope (rise over run) this kind of path can take.
    fn max_slope(self) -> f32 {
        match self {
            PathStyle::Mixed | PathStyle::Stairs => 0.65,
            PathStyle::Bridge => 0.45,
            PathStyle::Rope | PathStyle::Stones => 0.3,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct IslandSettings {
    pub layout: IslandLayout,
    pub count: u32,
    /// Typical radius of an island's top.
    pub size: f32,
    /// Typical gap a path spans.
    pub gap: f32,
    /// Largest height difference one path climbs.
    pub rise: f32,
    pub shape: IslandShape,
    pub path: PathStyle,
    pub width: f32,
    pub algorithm: Algorithm,
    /// Fraction of dead ends joined into loops.
    pub loops: f32,
    /// Tree density on rocky islands, 0..1.
    pub trees: f32,
    /// Descent: from the top island down to the bottom one.
    pub height: f32,
}

impl Default for IslandSettings {
    fn default() -> Self {
        Self {
            layout: IslandLayout::Cluster,
            count: 24,
            size: 7.0,
            gap: 12.0,
            rise: 5.0,
            shape: IslandShape::Rocky,
            path: PathStyle::Mixed,
            width: 2.2,
            algorithm: Algorithm::Backtracker,
            loops: 0.15,
            trees: 0.5,
            height: 300.0,
        }
    }
}

/// How far paths reach onto the islands' tops.
const INSET: f32 = 0.8;
/// Path surfaces sit this much above the tops they start on, so they don't
/// z-fight where they overlap.
const LIFT: f32 = 0.04;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Rock,
    Disc,
    Hex,
    Square,
    Cone,
    Ball,
}

struct Island {
    c: Vec2,
    /// Height of the (flat) top.
    y: f32,
    r: f32,
    form: Form,
    /// Top outline, star-shaped around `c`.
    outline: Vec<Vec2>,
    /// How far the underside reaches below the top.
    depth: f32,
}

impl Island {
    fn new(c: Vec2, y: f32, r: f32, form: Form, rng: &mut Rng) -> Island {
        let rot = rand(rng, 0.0, TAU);
        let (outline, depth) = match form {
            Form::Rock => {
                // A few random harmonics make a lumpy but smooth outline.
                let n = 16 + rng.below(6);
                let waves: Vec<(f32, f32, f32)> =
                    (2..6).map(|m| (m as f32, rand(rng, 0.0, 0.2) / m as f32 * 2.0, rand(rng, 0.0, TAU))).collect();
                let pts = (0..n)
                    .map(|k| {
                        let a = rot + TAU * k as f32 / n as f32;
                        let f: f32 = 1.0 + waves.iter().map(|(m, amp, ph)| amp * (m * a + ph).sin()).sum::<f32>();
                        c + Vec2::from_angle(a) * r * f.clamp(0.7, 1.3) * rand(rng, 0.96, 1.04)
                    })
                    .collect();
                (pts, r * rand(rng, 1.1, 1.8))
            }
            Form::Disc => (super::mesh::ngon(c, r, 24, rot), 1.6 + 0.08 * r),
            Form::Hex => (super::mesh::ngon(c, r * 1.05, 6, rot), 1.6 + 0.08 * r),
            Form::Square => (super::mesh::ngon(c, r * 1.15, 4, rot), 1.6 + 0.08 * r),
            Form::Cone => (super::mesh::ngon(c, r, 10, rot), r * rand(rng, 1.3, 1.8)),
            Form::Ball => (super::mesh::ngon(c, r, 16, rot), r * 2.13),
        };
        Island { c, y, r, form, outline, depth }
    }

    /// Moved across by `d`.
    fn shift(&mut self, d: Vec2) {
        self.c += d;
        for p in &mut self.outline {
            *p += d;
        }
    }

    /// The space it takes up, from the tip underneath to the treetops (or
    /// head height) over it.
    fn span(&self) -> (f32, f32) {
        (self.y - self.depth - 0.5, self.y + if self.form == Form::Rock { 8.0 } else { 3.0 })
    }

    /// Distance from the centre to the edge of the top along `dir`.
    fn rim(&self, dir: Vec2) -> f32 {
        let n = self.outline.len();
        let mut best = f32::INFINITY;
        for i in 0..n {
            let a = self.outline[i] - self.c;
            let e = self.outline[(i + 1) % n] - self.outline[i];
            let den = dir.perp_dot(e);
            if den.abs() < 1e-9 {
                continue;
            }
            let t = a.perp_dot(e) / den;
            let s = a.perp_dot(dir) / den;
            if (-1e-4..=1.0 + 1e-4).contains(&s) && t > 0.0 {
                best = best.min(t);
            }
        }
        if best.is_finite() { best } else { self.r }
    }
}

/// Where a path from `a` to `b` starts and ends: a little way onto each top.
fn path_ends(a: &Island, b: &Island) -> (Vec3, Vec3) {
    let dir = (b.c - a.c).normalize_or(Vec2::X);
    let p = a.c + dir * (a.rim(dir) - INSET).max(0.5);
    let q = b.c - dir * (b.rim(-dir) - INSET).max(0.5);
    (at(p, a.y), at(q, b.y))
}

/// A path that has been laid out (built or just reserved).
struct Seg {
    i: usize,
    j: usize,
    p: Vec3,
    q: Vec3,
}

/// Point on segment `a`–`b` closest to `p`: (fraction along, distance).
fn seg_point(a: Vec2, b: Vec2, p: Vec2) -> (f32, f32) {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
    (t, (a + d * t).distance(p))
}

/// Would a path from island `i` to `j` (centred at `ci`, `cj`; `j` may not
/// be in `islands` yet) along `p`–`q` run into an island or cross another
/// path at about the same height?
#[allow(clippy::too_many_arguments)]
fn blocked(islands: &[Island], segs: &[Seg], (i, ci): (usize, Vec2), (j, cj): (usize, Vec2), p: Vec3, q: Vec3, w: f32) -> bool {
    let (fp, fq) = (flat(p), flat(q));
    for (k, o) in islands.iter().enumerate() {
        if k == i || k == j {
            continue;
        }
        let (t, d) = seg_point(fp, fq, o.c);
        let y = p.y + (q.y - p.y) * t;
        if d < o.r * 1.3 + w && y > o.y - o.depth - 3.0 && y < o.y + 7.0 {
            return true;
        }
    }
    for s in segs {
        let common = [s.i, s.j].into_iter().find(|x| *x == i || *x == j);
        if let Some(c) = common {
            // Leaving the same island: keep them apart in direction.
            let (from, to) = if c == i { (ci, cj) } else { (cj, ci) };
            let d1 = to - from;
            let d2 = islands[if s.i == c { s.j } else { s.i }].c - from;
            if d1.angle_to(d2).abs() < 0.6 {
                return true;
            }
            continue;
        }
        let (c1, c2) = closest_segments(at(fp, 0.0), at(fq, 0.0), at(flat(s.p), 0.0), at(flat(s.q), 0.0));
        if c1.distance(c2) < w + 1.5 {
            let t1 = flat(c1).distance(fp) / fp.distance(fq).max(1e-3);
            let t2 = flat(c2).distance(flat(s.p)) / flat(s.p).distance(flat(s.q)).max(1e-3);
            let (y1, y2) = (p.y + (q.y - p.y) * t1, s.p.y + (s.q.y - s.p.y) * t2);
            if (y1 - y2).abs() < 4.5 {
                return true;
            }
        }
    }
    false
}

/// Would island `o` sit on top of (or under) an existing path?
fn hits_paths(o: &Island, segs: &[Seg], w: f32) -> bool {
    segs.iter().any(|s| {
        let (t, d) = seg_point(flat(s.p), flat(s.q), o.c);
        let y = s.p.y + (s.q.y - s.p.y) * t;
        d < o.r * 1.3 + w && y > o.y - o.depth - 3.0 && y < o.y + 7.0
    })
}

fn pick_form(shape: IslandShape, rng: &mut Rng) -> Form {
    let geometric = [Form::Disc, Form::Hex, Form::Square, Form::Cone, Form::Ball];
    match shape {
        IslandShape::Rocky => Form::Rock,
        IslandShape::Geometric => geometric[rng.below(geometric.len())],
        IslandShape::Mixed if rng.chance(0.6) => Form::Rock,
        IslandShape::Mixed => geometric[rng.below(geometric.len())],
    }
}

/// Grow the cluster outwards from one island; each new island hangs off a
/// random existing one with a walkable path to it. Returns the islands and
/// all candidate paths, the growth tree first.
fn layout(s: &IslandSettings, rng: &mut Rng) -> (Vec<Island>, Vec<[u32; 2]>, Vec<Seg>) {
    let n = s.count.max(2) as usize;
    let slope = s.path.max_slope();
    let mut islands = vec![Island::new(Vec2::ZERO, 0.0, s.size, pick_form(s.shape, rng), rng)];
    let mut segs: Vec<Seg> = Vec::new();
    let mut tries = 0;
    while islands.len() < n && tries < n * 300 {
        tries += 1;
        let pi = rng.below(islands.len());
        let r = s.size * rand(rng, 0.6, 1.4);
        let gap = s.gap * rand(rng, 0.7, 1.3);
        let dir = Vec2::from_angle(rand(rng, 0.0, TAU));
        let c = islands[pi].c + dir * (islands[pi].r + r + gap);
        if islands.iter().any(|o| o.c.distance(c) < o.r + r + s.gap * 0.6) {
            continue;
        }
        let mut isl = Island::new(c, 0.0, r, pick_form(s.shape, rng), rng);
        let parent = &islands[pi];
        let (p, q) = path_ends(parent, &isl);
        let run = flat(q - p).length();
        isl.y = parent.y + rand(rng, -1.0, 1.0) * s.rise.min(run * slope);
        let q = at(flat(q), isl.y);
        let j = islands.len();
        if blocked(&islands, &segs, (pi, islands[pi].c), (j, isl.c), p, q, s.width) || hits_paths(&isl, &segs, s.width) {
            continue;
        }
        segs.push(Seg { i: pi, j, p, q });
        islands.push(isl);
    }
    let mut links: Vec<[u32; 2]> = segs.iter().map(|s| [s.i as u32, s.j as u32]).collect();

    // Extra candidates between near neighbours, shortest first.
    let mut extra = Vec::new();
    for i in 0..islands.len() {
        for j in i + 1..islands.len() {
            if segs.iter().any(|s| (s.i == i && s.j == j) || (s.i == j && s.j == i)) {
                continue;
            }
            let (p, q) = path_ends(&islands[i], &islands[j]);
            let run = flat(q - p).length();
            if run < 2.0 || run > s.gap * 1.8 || (q.y - p.y).abs() > run * slope {
                continue;
            }
            extra.push((run, i, j, p, q));
        }
    }
    extra.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, i, j, p, q) in extra {
        if !blocked(&islands, &segs, (i, islands[i].c), (j, islands[j].c), p, q, s.width) {
            segs.push(Seg { i, j, p, q });
            links.push([i as u32, j as u32]);
        }
    }
    (islands, links, segs)
}

pub fn generate(s: &IslandSettings, seed: u64) -> Result<World, String> {
    if s.layout == IslandLayout::Descent {
        return descent(s, seed);
    }
    let mut rng = Rng::new(seed ^ 0x1514_4A4D);
    let (islands, links, segs) = layout(s, &mut rng);
    let adj = maze::adjacency(islands.len(), &links);
    let open = maze::carve(&adj, &links, s.algorithm, s.loops, &mut rng);

    let mut b = Builder::default();
    let mut nav = NavGraph::default();
    for isl in &islands {
        nav.add_node(at(isl.c, isl.y));
    }
    // Directions paths leave each island in, to keep trees out of the way.
    let mut headings: Vec<Vec<Vec2>> = vec![Vec::new(); islands.len()];
    let mut counts = [0usize; 4];
    for (li, seg) in segs.iter().enumerate() {
        if !open[li] {
            continue;
        }
        let (p, q) = (seg.p, seg.q);
        let style = match s.path {
            PathStyle::Mixed => {
                let run = flat(q - p).length();
                let slope = (q.y - p.y).abs() / run.max(0.1);
                if slope > 0.3 {
                    PathStyle::Stairs
                } else if run > 9.0 && rng.chance(0.45) {
                    PathStyle::Rope
                } else if slope < 0.2 && run < 10.0 && rng.chance(0.25) {
                    PathStyle::Stones
                } else {
                    PathStyle::Bridge
                }
            }
            style => style,
        };
        let via = match style {
            PathStyle::Rope => {
                counts[1] += 1;
                rope_bridge(&mut b, p, q, s.width, &mut rng)
            }
            PathStyle::Stairs => {
                counts[2] += 1;
                stairs(&mut b, p, q, s.width, &mut rng)
            }
            PathStyle::Stones => {
                counts[3] += 1;
                stepping_stones(&mut b, p, q, s.width, &mut rng)
            }
            _ => {
                counts[0] += 1;
                bridge(&mut b, p, q, s.width, &mut rng)
            }
        };
        nav.add_edge(seg.i as u32, seg.j as u32, via);
        headings[seg.i].push((flat(q) - flat(p)).normalize_or_zero());
        headings[seg.j].push((flat(p) - flat(q)).normalize_or_zero());
    }
    for (k, isl) in islands.iter().enumerate() {
        island(&mut b, isl, &headings[k], s.trees, &mut rng);
    }

    // Start at the edge of the cluster.
    let mid = islands.iter().map(|i| i.c).sum::<Vec2>() / islands.len() as f32;
    let start =
        (0..islands.len()).max_by(|&a, &c| islands[a].c.distance(mid).total_cmp(&islands[c].c.distance(mid))).unwrap_or(0) as u32;
    let paths: usize = counts.iter().sum();
    let loops = paths + 1 - islands.len().min(paths + 1);
    let names = [("bridge", "bridges"), ("rope bridge", "rope bridges"), ("stairway", "stairways"), ("stepping stone path", "stepping stone paths")];
    let kinds: Vec<String> = counts.iter().zip(names).filter(|(n, _)| **n > 0).map(|(n, (one, many))| plural(*n, one, many)).collect();
    let summary = plural(islands.len(), "island", "islands");
    let details = format!("{summary} · {}, {}\n{}", plural(paths, "path", "paths"), plural(loops, "loop", "loops"), kinds.join(", "));
    Ok(finish(b, nav, start, None, summary, details))
}

// ---------------------------------------------------------------------------
// Descent

/// How fast someone walks off an edge (the default walking speed), and how
/// far across a gap they're expected to get falling `h`: well short of what
/// walking straight off covers, so a drop needn't be aimed at.
const OFF_EDGE: f32 = 5.0;

/// About how far each drop down a descent is.
const DROP: f32 = 9.0;

fn reach(h: f32) -> f32 {
    (OFF_EDGE * (2.0 * h.max(0.0) / crate::body::GRAVITY).sqrt() * 0.45).min(4.0)
}

/// A drop from the edge of island `a` onto `b`, as long as `b` is below (by
/// no more than `most`) and out from the edge, near enough to land on: where
/// it's stepped off, and where it lands.
fn drop_ends(a: &Island, b: &Island, most: f32) -> Option<(Vec3, Vec3)> {
    let h = a.y - b.y;
    let dir = (b.c - a.c).try_normalize()?;
    let gap = a.c.distance(b.c) - a.rim(dir) - b.rim(-dir);
    if !(3.0..=most).contains(&h) || !(0.3..=reach(h)).contains(&gap) {
        return None;
    }
    let off = a.c + dir * (a.rim(dir) - 0.6).max(0.3);
    let land = b.c - dir * (b.rim(-dir) - 1.5).max(0.3);
    Some((at(off, a.y), at(land, b.y)))
}

/// Points along a fall from `p` (walking off at a steady pace) to `q`.
fn fall_line(p: Vec3, q: Vec3) -> impl Iterator<Item = Vec3> {
    (0..=12).map(move |k| {
        let t = k as f32 / 12.0;
        at(flat(p).lerp(flat(q), t), p.y - (p.y - q.y) * t * t)
    })
}

/// Does anything but islands `skip` stand in the way of a fall along `line`?
fn in_the_way(islands: &[Island], skip: [usize; 2], line: &[Vec3]) -> bool {
    islands.iter().enumerate().filter(|(k, _)| !skip.contains(k)).any(|(_, o)| blocks(o, line))
}

/// Is a fall along `line` blocked by island `o`?
fn blocks(o: &Island, line: &[Vec3]) -> bool {
    let (lo, hi) = o.span();
    line.iter().any(|p| p.y > lo && p.y < hi && flat(*p).distance(o.c) < o.r * 1.3 + 0.8)
}

/// Would island `n` run into any of `islands`? They may overlap seen from
/// above only with room to spare between them.
fn crowded(islands: &[Island], n: &Island) -> bool {
    let (lo, hi) = n.span();
    islands.iter().any(|o| {
        let (olo, ohi) = o.span();
        let dir = (n.c - o.c).normalize_or(Vec2::X);
        let apart = o.c.distance(n.c) - o.rim(dir) - n.rim(-dir);
        apart < 0.3 && lo < ohi + 2.0 && olo < hi + 2.0
    })
}

type Drop = (usize, usize, Vec<Vec3>);

fn descent(s: &IslandSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x0DE5_CE47);
    // The way straight down, a drop of about DROP at a time (short of the
    // default safe fall); then the side islands, branching off it and
    // joining it again lower down.
    let levels = ((s.height / DROP).round() as usize + 1).max(3);
    let n = levels + s.count as usize;
    let step = s.height / (levels - 1) as f32;
    // No skipping most of the way down in one go.
    let most = step * 1.6;
    let mut islands = vec![Island::new(Vec2::ZERO, s.height, s.size * 1.3, pick_form(s.shape, &mut rng), &mut rng)];
    // From, to, and the line fallen along.
    let mut drops: Vec<Drop> = Vec::new();
    // Keep the column of islands within this of the middle, so it stays a
    // tower rather than wandering off.
    let spread = s.size * 4.5;
    let grow = |islands: &mut Vec<Island>, drops: &mut Vec<Drop>, from: usize, fall: f32, rng: &mut Rng| {
        let a = &islands[from];
        let y = a.y - fall;
        let r = s.size * rand(rng, 0.7, 1.25);
        let dir = Vec2::from_angle(rand(rng, 0.0, TAU));
        let mut isl = Island::new(a.c + dir * (a.r + r + 2.0), y, r, pick_form(s.shape, rng), rng);
        // Out from the edge by the gap wanted.
        let gap = rand(rng, 0.6, reach(fall).max(0.8));
        let now = a.c.distance(isl.c) - a.rim(dir) - isl.rim(-dir);
        isl.shift(dir * (gap - now));
        if isl.c.length() > spread || crowded(islands, &isl) {
            return None;
        }
        let (p, q) = drop_ends(a, &isl, most)?;
        let line: Vec<Vec3> = fall_line(p, q).collect();
        // Not in the way of falls already planned, nor anything in the way of this one.
        if in_the_way(islands, [from, from], &line) || drops.iter().any(|(_, _, l)| blocks(&isl, l)) {
            return None;
        }
        islands.push(isl);
        drops.push((from, islands.len() - 1, line));
        Some(islands.len() - 1)
    };
    // Straight down.
    for _ in 1..levels {
        let from = islands.len() - 1;
        let mut placed = None;
        for _ in 0..300 {
            placed = grow(&mut islands, &mut drops, from, step * rand(&mut rng, 0.8, 1.2), &mut rng);
            if placed.is_some() {
                break;
            }
        }
        if placed.is_none() {
            return Err("no room for the way down".to_string());
        }
    }
    let goal = islands.len() - 1;
    // Branches: an island off one on the way, kept only if it has a drop
    // onwards to one lower down.
    let mut tries = 0;
    while islands.len() < n && tries < n * 200 {
        tries += 1;
        let from = rng.below(islands.len());
        if from == goal {
            continue;
        }
        let Some(k) = grow(&mut islands, &mut drops, from, step * rand(&mut rng, 0.5, 1.1), &mut rng) else { continue };
        let onward = (0..k).filter(|&j| j != from).find_map(|j| {
            let (p, q) = drop_ends(&islands[k], &islands[j], most)?;
            let line: Vec<Vec3> = fall_line(p, q).collect();
            (!in_the_way(&islands, [k, j], &line)).then_some((j, line))
        });
        match onward {
            Some((j, line)) => drops.push((k, j, line)),
            None => {
                islands.pop();
                drops.pop();
            }
        }
    }
    // Every other drop that happens to work, for more ways down.
    for a in 0..islands.len() {
        for c in 0..islands.len() {
            if drops.iter().any(|(x, y, _)| *x == a && *y == c) {
                continue;
            }
            if let Some((p, q)) = drop_ends(&islands[a], &islands[c], most) {
                let line: Vec<Vec3> = fall_line(p, q).collect();
                if !in_the_way(&islands, [a, c], &line) {
                    drops.push((a, c, line));
                }
            }
        }
    }

    let mut b = Builder::default();
    let mut nav = NavGraph::default();
    for isl in &islands {
        nav.add_node(at(isl.c, isl.y));
    }
    let mut headings: Vec<Vec<Vec2>> = vec![Vec::new(); islands.len()];
    for (a, c, line) in &drops {
        let (p, q) = (line[0], *line.last().unwrap());
        let dir = (flat(q) - flat(p)).normalize_or_zero();
        // Off the edge, then down.
        let edge = at(islands[*a].c + dir * (islands[*a].rim(dir) + 0.4), p.y);
        nav.add_drop(*a as u32, *c as u32, vec![p, edge, q]);
        headings[*a].push(dir);
        headings[*c].push(-dir);
    }
    for (k, isl) in islands.iter().enumerate() {
        island(&mut b, isl, &headings[k], s.trees, &mut rng);
    }
    let summary = plural(islands.len(), "island", "islands");
    let details = format!("{summary} · {} · {:.0} m down", plural(drops.len(), "drop", "drops"), s.height);
    Ok(finish(b, nav, 0, Some(goal as u32), summary, details))
}

// ---------------------------------------------------------------------------
// Islands

fn island(b: &mut Builder, isl: &Island, headings: &[Vec2], trees: f32, rng: &mut Rng) {
    let centre = at(isl.c, isl.y);
    let top: Vec<Vec3> = isl.outline.iter().map(|p| at(*p, isl.y)).collect();
    let ring = |f: f32, dy: f32, jitter: f32, rng: &mut Rng| -> Vec<Vec3> {
        isl.outline
            .iter()
            .map(|p| at(isl.c + (*p - isl.c) * f * rand(rng, 1.0 - jitter, 1.0 + jitter), isl.y - dy))
            .collect()
    };
    let tip = |b: &mut Builder, ring: &[Vec3], tip: Vec3, color: LinearRgba, mat: Mat| {
        let n = ring.len();
        for k in 0..n {
            let (p, q) = (ring[k], ring[(k + 1) % n]);
            let out = ((p + q) * 0.5 - centre) * Vec3::new(1.0, 0.0, 1.0);
            b.poly_colors(mat, &[p, q, tip], out, &[color, color, scale(color, 0.7)], Uv::World, true);
        }
    };
    match isl.form {
        Form::Rock => {
            let grass = vary(srgb(0.38, 0.60, 0.26), rng, 0.08);
            let soil = vary(srgb(0.46, 0.34, 0.23), rng, 0.06);
            let rock = vary(srgb(0.52, 0.48, 0.44), rng, 0.08);
            b.disc(Mat::Plain, centre, &top, Vec3::Y, grass, true);
            let band = ring(0.985, 0.55, 0.0, rng);
            let r2 = ring(0.8, isl.depth * 0.3, 0.08, rng);
            let r3 = ring(0.48, isl.depth * 0.65, 0.12, rng);
            b.band(Mat::Plain, &top, &band, centre, (soil, scale(soil, 0.85)), true);
            b.band(Mat::Stone, &band, &r2, centre, (rock, scale(rock, 0.85)), true);
            b.band(Mat::Stone, &r2, &r3, centre, (scale(rock, 0.85), scale(rock, 0.65)), true);
            let point = isl.c + Vec2::new(rand(rng, -0.1, 0.1), rand(rng, -0.1, 0.1)) * isl.r;
            tip(b, &r3, at(point, isl.y - isl.depth), scale(rock, 0.65), Mat::Stone);
        }
        Form::Disc | Form::Hex | Form::Square | Form::Cone | Form::Ball => {
            let palette = [
                srgb(0.93, 0.90, 0.82),
                srgb(0.62, 0.86, 0.76),
                srgb(0.93, 0.58, 0.50),
                srgb(0.58, 0.74, 0.93),
                srgb(0.74, 0.66, 0.90),
                srgb(0.92, 0.80, 0.55),
            ];
            let color = vary(palette[rng.below(palette.len())], rng, 0.05);
            let side = scale(color, 0.82);
            b.disc(Mat::Plain, centre, &top, Vec3::Y, color, true);
            match isl.form {
                Form::Cone => {
                    let rim = ring(1.0, 0.6, 0.0, rng);
                    b.band(Mat::Plain, &top, &rim, centre, (side, side), true);
                    tip(b, &rim, at(isl.c, isl.y - isl.depth), side, Mat::Plain);
                }
                Form::Ball => {
                    // A sphere with its top sliced off flat.
                    let big = isl.r * 1.3;
                    let h0 = (big * big - isl.r * isl.r).sqrt();
                    let phi0 = (h0 / big).acos();
                    let rings = 6;
                    let mut prev = top.clone();
                    for k in 1..rings {
                        let phi = phi0 + (PI - phi0) * k as f32 / rings as f32;
                        let f = big * phi.sin() / isl.r;
                        let next = ring(f, h0 - big * phi.cos(), 0.0, rng);
                        let shade = 1.0 - 0.4 * k as f32 / rings as f32;
                        b.band(Mat::Plain, &prev, &next, centre, (scale(side, shade + 0.07), scale(side, shade)), true);
                        prev = next;
                    }
                    tip(b, &prev, at(isl.c, isl.y - h0 - big), scale(side, 0.6), Mat::Plain);
                }
                _ => {
                    let thick = isl.depth - 0.6;
                    let edge = ring(1.0, thick, 0.0, rng);
                    let under = ring(0.8, isl.depth, 0.0, rng);
                    b.band(Mat::Plain, &top, &edge, centre, (side, side), true);
                    b.band(Mat::Plain, &edge, &under, centre, (side, scale(side, 0.7)), true);
                    b.disc(Mat::Plain, at(isl.c, isl.y - isl.depth), &under, Vec3::NEG_Y, scale(side, 0.6), true);
                }
            }
        }
    }

    // Trees on rocky islands, clear of the middle (where the player and the
    // goal appear) and of the paths.
    if isl.form != Form::Rock {
        return;
    }
    let want = ((trees * isl.r * isl.r / 10.0).round() as usize).min(7);
    let mut placed: Vec<Vec2> = Vec::new();
    for _ in 0..want * 12 {
        if placed.len() >= want {
            break;
        }
        let dir = Vec2::from_angle(rand(rng, 0.0, TAU));
        let p = isl.c + dir * isl.rim(dir) * rand(rng, 0.35, 0.72);
        if p.distance(isl.c) < 2.5
            || headings.iter().any(|h| h.angle_to(dir).abs() < 0.55)
            || placed.iter().any(|o| o.distance(p) < 2.4)
        {
            continue;
        }
        placed.push(p);
        let kind = if rng.chance(0.7) { TreeKind::Round } else { TreeKind::Conifer };
        tree(b, at(p, isl.y), rand(rng, 3.5, 6.5), kind, rng);
    }
}

// ---------------------------------------------------------------------------
// Paths. Each returns the points the route hint goes through.

fn frame(p: Vec3, q: Vec3) -> (Vec2, Vec3) {
    let dir = (flat(q) - flat(p)).normalize_or(Vec2::X);
    (dir, at(dir.perp(), 0.0))
}

/// Where a path leaves the level of each island: just past its rim, so the
/// deck meets the top flush instead of passing under its edge.
fn landings(p: Vec3, q: Vec3) -> (Vec3, Vec3) {
    let (dir, _) = frame(p, q);
    let run = flat(q - p).length();
    let reach = (INSET + 0.3).min(run * 0.3);
    (p + at(dir, 0.0) * reach, q - at(dir, 0.0) * reach)
}

/// Point a fraction `f` of the way along a polyline, by horizontal distance.
fn along(line: &[Vec3], f: f32) -> Vec3 {
    let lens: Vec<f32> = line.windows(2).map(|w| flat(w[1] - w[0]).length()).collect();
    let mut left = f.clamp(0.0, 1.0) * lens.iter().sum::<f32>();
    for (w, len) in line.windows(2).zip(&lens) {
        if left <= *len || *len <= 0.0 {
            return w[0].lerp(w[1], if *len > 0.0 { left / len } else { 0.0 });
        }
        left -= len;
    }
    *line.last().unwrap()
}

fn bridge(b: &mut Builder, p: Vec3, q: Vec3, w: f32, rng: &mut Rng) -> Vec<Vec3> {
    let (p, q) = (p + Vec3::Y * LIFT, q + Vec3::Y * LIFT);
    let (p1, q1) = landings(p, q);
    let line = [p, at(flat(p1), p.y), at(flat(q1), q.y), q];
    let (dir, side) = frame(p, q);
    let along3 = (q - p).normalize();
    let wood = vary(srgb(0.66, 0.50, 0.34), rng, 0.1);
    let dark = scale(wood, 0.72);
    // Planks run across the deck.
    let uv = Uv::Axes { origin: p, u: side / TEX, v: along3 / TEX };
    b.ribbon(&line, w, 0.22, (Mat::Planks, wood, uv), (Mat::Planks, dark), true, true);
    let posts = ((flat(q - p).length() / 2.2).ceil() as usize).max(1);
    for s in [-1.0, 1.0] {
        let edge = side * s * (w * 0.5 - 0.07);
        for k in 0..=posts {
            let base = along(&line, k as f32 / posts as f32) + edge;
            b.post(Mat::Planks, flat(base), dir, Vec2::splat(0.07), base.y - 0.1, base.y + 1.05, dark, true);
        }
        for seg in line.windows(2) {
            b.beam(Mat::Planks, seg[0] + edge + Vec3::Y, seg[1] + edge + Vec3::Y, 0.06, dark, true);
            b.beam(Mat::Planks, seg[0] + edge + Vec3::Y * 0.5, seg[1] + edge + Vec3::Y * 0.5, 0.04, dark, false);
        }
    }
    line[1..3].to_vec()
}

/// A bridge of slats hung on ropes from `p` to `q`, `w` wide, sagging
/// between them: the points along it.
pub(super) fn rope_bridge(b: &mut Builder, p: Vec3, q: Vec3, w: f32, rng: &mut Rng) -> Vec<Vec3> {
    let (p, q) = (p + Vec3::Y * LIFT, q + Vec3::Y * LIFT);
    let (p1, q1) = landings(p, q);
    let (p1, q1) = (at(flat(p1), p.y), at(flat(q1), q.y));
    let run = flat(q1 - p1).length();
    let sag = (0.05 * run).clamp(0.25, 2.0);
    let curve = |t: f32| p1.lerp(q1, t) - Vec3::Y * (sag * 4.0 * t * (1.0 - t));
    let (dir, side) = frame(p, q);
    let wood = vary(srgb(0.62, 0.47, 0.32), rng, 0.1);
    let rope = srgb(0.78, 0.68, 0.50);
    let steps = ((run / 1.0).ceil() as usize).max(2);
    let mut line = vec![p];
    line.extend((0..=steps).map(|k| curve(k as f32 / steps as f32)));
    line.push(q);
    let total = flat(q - p).length();
    let slats = ((total / 0.42).ceil() as usize).max(2);
    for k in 0..slats {
        let f = (k as f32 + 0.5) / slats as f32;
        let (a, c) = (along(&line, f - 0.01), along(&line, f + 0.01));
        let tangent = (c - a).normalize_or(at(dir, 0.0));
        let up = side.cross(tangent).normalize();
        let up = if up.y < 0.0 { -up } else { up };
        b.obox(Mat::Planks, along(&line, f) - up * 0.04, tangent * 0.17, up * 0.04, side * (w * 0.5), vary(wood, rng, 0.08), false);
    }
    // One smooth walking surface under the slats.
    let half = side * (w * 0.5);
    for seg in line.windows(2) {
        b.collide(&[seg[0] - half, seg[0] + half, seg[1] + half, seg[1] - half], Vec3::Y);
    }
    for s in [-1.0, 1.0] {
        let edge = side * s * (w * 0.5 + 0.03);
        for (k, seg) in line.windows(2).enumerate() {
            b.beam(Mat::Plain, seg[0] + edge + Vec3::Y, seg[1] + edge + Vec3::Y, 0.035, rope, true);
            if k % 2 == 1 {
                b.beam(Mat::Plain, seg[0] + edge, seg[0] + edge + Vec3::Y, 0.018, rope, false);
            }
        }
        for end in [p1, q1] {
            let base = end + side * s * (w * 0.5 + 0.12);
            b.post(Mat::Planks, flat(base), dir, Vec2::splat(0.12), end.y - 0.3, end.y + 1.35, scale(wood, 0.7), true);
        }
    }
    line[1..line.len() - 1].to_vec()
}

fn stairs(b: &mut Builder, p: Vec3, q: Vec3, w: f32, rng: &mut Rng) -> Vec<Vec3> {
    let (p, q) = (p + Vec3::Y * LIFT, q + Vec3::Y * LIFT);
    let (p1, q1) = landings(p, q);
    let (p1, q1) = (at(flat(p1), p.y), at(flat(q1), q.y));
    let line = [p, p1, q1, q];
    let run = flat(q1 - p1).length();
    let dy = q.y - p.y;
    let n = ((dy.abs() / 0.2).ceil() as usize).clamp(1, ((run / 0.3) as usize).max(1));
    let stone = vary(srgb(0.72, 0.69, 0.64), rng, 0.06);
    let (_, side) = frame(p, q);
    let half = flat(side) * (w * 0.5);
    let walls = Walls { mat: Mat::Stone, color: scale(stone, 0.85), foot: 0.75, facade: None };
    let step = |b: &mut Builder, a: Vec2, c: Vec2, top: f32, depth: f32| {
        let foot = [a - half, c - half, c + half, a + half];
        b.prism(&foot, top - depth, top, walls, Some((Mat::Stone, stone)), Some((Mat::Stone, scale(stone, 0.6))), false);
    };
    // Landings level with each island, then the flight between.
    step(b, flat(p), flat(p1), p.y, 0.5);
    step(b, flat(q1), flat(q), q.y, 0.5);
    for k in 0..n {
        let (t0, t1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        // Tread centres lie on the straight line the player walks on.
        let top = p.y + dy * (k as f32 + 0.5) / n as f32;
        step(b, flat(p1).lerp(flat(q1), t0), flat(p1).lerp(flat(q1), t1), top, dy.abs() / n as f32 + 0.5);
    }
    let half3 = side * (w * 0.5);
    for seg in line.windows(2) {
        b.collide(&[seg[0] - half3, seg[0] + half3, seg[1] + half3, seg[1] - half3], Vec3::Y);
    }
    for s in [-1.0, 1.0] {
        let e = side * s * (w * 0.5 + 0.15) + Vec3::Y * 0.9;
        let rail: Vec<Vec3> = line.iter().map(|v| *v + e).collect();
        b.ribbon(&rail, 0.3, 1.5, (Mat::Stone, stone, Uv::World), (Mat::Stone, scale(stone, 0.85)), true, true);
    }
    vec![p1, q1]
}

fn stepping_stones(b: &mut Builder, p: Vec3, q: Vec3, w: f32, rng: &mut Rng) -> Vec<Vec3> {
    let run = flat(q - p).length();
    let dy = q.y - p.y;
    let k = ((run / 2.6).round() as usize).saturating_sub(1).max((dy.abs() / 0.7).ceil() as usize).max(1);
    let (_, side) = frame(p, q);
    let size = 0.55 + 0.18 * w;
    let mut via = Vec::new();
    for m in 1..=k {
        let t = m as f32 / (k + 1) as f32;
        let c = flat(p).lerp(flat(q), t) + flat(side) * rand(rng, -0.25, 0.25);
        let top = p.y + dy * t + LIFT;
        let rot = rand(rng, 0.0, TAU);
        let outline: Vec<Vec2> =
            (0..7).map(|i| c + Vec2::from_angle(rot + TAU * i as f32 / 7.0) * size * rand(rng, 0.85, 1.1)).collect();
        let moss = vary(srgb(0.46, 0.58, 0.32), rng, 0.08);
        let rock = vary(srgb(0.55, 0.52, 0.48), rng, 0.08);
        let centre = at(c, top);
        let ring_top: Vec<Vec3> = outline.iter().map(|o| at(*o, top)).collect();
        let ring_low: Vec<Vec3> = outline.iter().map(|o| at(c + (*o - c) * 0.9, top - 0.45)).collect();
        b.disc(Mat::Plain, centre, &ring_top, Vec3::Y, moss, true);
        b.band(Mat::Stone, &ring_top, &ring_low, centre, (rock, scale(rock, 0.85)), true);
        let tip = at(c, top - 0.45 - size * 1.2);
        for i in 0..7 {
            let (u, v) = (ring_low[i], ring_low[(i + 1) % 7]);
            let out = ((u + v) * 0.5 - centre) * Vec3::new(1.0, 0.0, 1.0);
            b.poly_colors(Mat::Stone, &[u, v, tip], out, &[scale(rock, 0.85), scale(rock, 0.85), scale(rock, 0.6)], Uv::World, true);
        }
        via.push(centre);
    }
    via
}
