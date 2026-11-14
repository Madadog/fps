//! A megastructure: one great tower of rectangular blocks in the middle of a
//! paved plaza. Start on the ground floor, climb to the goal on the roof.
//!
//! The tower stands on a grid of cells and is split down the middle into two
//! wings whose floors are staggered by half a storey: the west wing's floors
//! are at 0, 5, 10... m, the east wing's at 2.5, 7.5... Each floor's way up
//! is a half flight of stairs beside the split, rising to the other wing's
//! next floor; then across that floor to its stairs, somewhere else along
//! the split. Floors are divided into rooms (a cell to a few across) joined
//! by doorways carved like a maze, with alcoves in some dead ends.
//!
//! Now and then the way up goes outside instead: out of a door onto a
//! balcony, then along the face of the tower over ledges, beams and blocks,
//! jumping and climbing to a balcony on the other wing's next floor. The
//! last flight comes out on the lower wing's roof, and a last one outdoors
//! climbs to the higher roof, where the goal is.

use std::collections::{BTreeMap, HashMap};

use bevy::color::LinearRgba;
use bevy::math::{Vec2, Vec3};

use super::mesh::{Builder, Mat, TreeKind, Walls, at, rand, scale, srgb, tree, vary};
use super::{NavGraph, World, finish, plural};
use crate::maze::{self, Algorithm, Rng};

#[derive(Clone, Debug, PartialEq)]
pub struct MegaSettings {
    /// Floors with rooms, both wings counted (each half a storey above the last).
    pub floors: u32,
    /// Cells across each wing (west to east), and from south to north.
    pub across: u32,
    pub deep: u32,
    /// Share of the ways up that go outside, along the walls.
    pub parkour: f32,
    /// Fraction of dead ends joined into loops, on each floor.
    pub loops: f32,
}

impl Default for MegaSettings {
    fn default() -> Self {
        Self { floors: 30, across: 4, deep: 6, parkour: 0.35, loops: 0.25 }
    }
}

/// A cell of the grid, across and deep.
const CELL: f32 = 4.0;
/// From one floor to the next in the same wing, and half that to the other
/// wing's next.
const STOREY: f32 = 5.0;
const STEP: f32 = STOREY / 2.0;
const SLAB: f32 = 0.4;
/// Wall thicknesses: between rooms, outside, and down the split.
const INNER: f32 = 0.25;
const SKIN: f32 = 0.35;
const SPLIT: f32 = 0.3;
/// Doorways: width, height. Stairs are wider.
const DOOR: (f32, f32) = (1.4, 2.6);
const STAIR: f32 = 2.4;
/// Windows: width, sill and head above the floor.
const WINDOW: (f32, f32, f32) = (2.2, 1.0, 3.2);
/// Under an alcove's lowered ceiling.
const ALCOVE: f32 = 3.2;
const PARAPET: f32 = 1.1;
/// Paving around the tower.
const MARGIN: f32 = 34.0;
/// Balconies: across and out from the wall.
const BALCONY: (f32, f32) = (2.6, 1.8);
/// Parkour: the gaps between footholds, edge to edge, and the most each one
/// rises (well within a jump at walking pace) or drops.
const GAP: (f32, f32) = (0.8, 1.7);
const RISE: f32 = 0.65;
const FALL: f32 = 0.9;

/// A rectangular opening in a wall: along it from `t0` to `t1`, from height
/// `h0` to `h1`; glazed or open.
#[derive(Clone, Copy)]
struct Hole {
    t0: f32,
    t1: f32,
    h0: f32,
    h1: f32,
    glass: bool,
}

impl Hole {
    /// `w` wide in the middle of a wall `len` long.
    fn mid(len: f32, w: f32, h0: f32, h1: f32, glass: bool) -> Hole {
        Hole { t0: (len - w) * 0.5, t1: (len + w) * 0.5, h0, h1, glass }
    }
}

/// What walls are made of.
#[derive(Clone, Copy)]
struct Paint {
    mat: Mat,
    color: LinearRgba,
}

/// A wall from `a` to `c` (in plan) between heights `ys`, `thick` through,
/// with `holes` (in order upwards, apart in height). It ends square at `a`
/// and `c`: nothing overlaps the next wall along (faces in the same place
/// flicker), and [`Joins`] fills the corners.
fn wall(b: &mut Builder, (a, c): (Vec2, Vec2), ys: (f32, f32), thick: f32, holes: &[Hole], paint: Paint) {
    let len = a.distance(c);
    let Some(dir) = (c - a).try_normalize() else { return };
    let side = at(dir.perp(), 0.0) * (thick * 0.5);
    let piece = |b: &mut Builder, (t0, t1): (f32, f32), (h0, h1): (f32, f32), mat: Mat, color: LinearRgba, side: Vec3| {
        if t1 - t0 < 1e-3 || h1 - h0 < 1e-3 {
            return;
        }
        let mid = a + dir * ((t0 + t1) * 0.5);
        b.obox(mat, at(mid, (h0 + h1) * 0.5), at(dir, 0.0) * ((t1 - t0) * 0.5), Vec3::Y * ((h1 - h0) * 0.5), side, color, true);
    };
    let mut y = ys.0;
    for h in holes {
        piece(b, (0.0, len), (y, h.h0), paint.mat, paint.color, side);
        piece(b, (0.0, h.t0), (h.h0, h.h1), paint.mat, paint.color, side);
        piece(b, (h.t1, len), (h.h0, h.h1), paint.mat, paint.color, side);
        if h.glass {
            // A pane of glass (it can be broken).
            let mid = a + dir * ((h.t0 + h.t1) * 0.5);
            b.pane(at(mid, (h.h0 + h.h1) * 0.5), at(dir, 0.0) * ((h.t1 - h.t0) * 0.5), Vec3::Y * ((h.h1 - h.h0) * 0.5), side.normalize());
        }
        y = h.h1;
    }
    piece(b, (0.0, len), (y, ys.1), paint.mat, paint.color, side);
}

/// Walls meeting at a grid point: which ways they leave it (-x, +x, -z,
/// +z), the thickest, how high they reach and what it's made of.
type Join = ([bool; 4], f32, (f32, f32), Paint);

/// Where walls on the grid meet, to fill the corners they leave.
#[derive(Default)]
struct Joins(BTreeMap<(i32, i32), Join>);

impl Joins {
    fn add(&mut self, t: &Tower, (a, c): (Vec2, Vec2), thick: f32, ys: (f32, f32), paint: Paint) {
        for (p, q) in [(a, c), (c, a)] {
            let key = (((p.x - t.x0) / CELL).round() as i32, ((p.y - t.z0) / CELL).round() as i32);
            let d = q - p;
            let way = if d.x.abs() > d.y.abs() { (d.x > 0.0) as usize } else { 2 + (d.y > 0.0) as usize };
            let e = self.0.entry(key).or_insert(([false; 4], 0.0, ys, paint));
            e.0[way] = true;
            if thick > e.1 {
                (e.1, e.3) = (thick, paint);
            }
            e.2 = (e.2.0.min(ys.0), e.2.1.max(ys.1));
        }
    }

    /// A post at each corner (walls one way and the other, neither going
    /// straight on through), a hair thicker and taller than the walls so its
    /// faces aren't theirs.
    fn posts(self, b: &mut Builder, t: &Tower) {
        for ((i, j), (ways, thick, (y0, y1), paint)) in self.0 {
            let (across, along) = (ways[0] || ways[1], ways[2] || ways[3]);
            if across && along && !(ways[0] && ways[1]) && !(ways[2] && ways[3]) {
                let p = Vec2::new(t.x0 + i as f32 * CELL, t.z0 + j as f32 * CELL);
                b.post(paint.mat, p, Vec2::X, Vec2::splat(thick * 0.5 + 0.01), y0 - 0.01, y1 + 0.01, paint.color, true);
            }
        }
    }
}

/// The way from a floor up to the next.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// A half flight beside the split, in row `z`.
    Stairs { z: usize },
    /// Outside along the south (0) or north (1) face.
    Parkour { face: usize },
}

struct Tower {
    nx: usize,
    nz: usize,
    /// Cells across the west wing (the east has as many).
    wing: usize,
    /// South-west corner.
    x0: f32,
    z0: f32,
}

impl Tower {
    fn centre(&self, i: usize, j: usize) -> Vec2 {
        Vec2::new(self.x0 + (i as f32 + 0.5) * CELL, self.z0 + (j as f32 + 0.5) * CELL)
    }

    fn split(&self) -> f32 {
        self.x0 + self.wing as f32 * CELL
    }

    fn cells(&self, w: usize) -> std::ops::Range<usize> {
        if w == 0 { 0..self.wing } else { self.wing..self.nx }
    }

    /// The wing's cells beside the split (where stairs go), next out (where
    /// they're entered from), and outermost.
    fn by_split(&self, w: usize) -> usize {
        if w == 0 { self.wing - 1 } else { self.wing }
    }

    fn entry(&self, w: usize) -> usize {
        if w == 0 { self.wing - 2 } else { self.wing + 1 }
    }

    fn outer(&self, w: usize) -> usize {
        if w == 0 { 0 } else { self.nx - 1 }
    }

    /// The corners of a cell's side: 0 west, 1 east, 2 south, 3 north.
    fn side(&self, i: usize, j: usize, s: usize) -> (Vec2, Vec2) {
        let (x0, z0) = (self.x0 + i as f32 * CELL, self.z0 + j as f32 * CELL);
        let (x1, z1) = (x0 + CELL, z0 + CELL);
        match s {
            0 => (Vec2::new(x0, z0), Vec2::new(x0, z1)),
            1 => (Vec2::new(x1, z0), Vec2::new(x1, z1)),
            2 => (Vec2::new(x0, z0), Vec2::new(x1, z0)),
            _ => (Vec2::new(x0, z1), Vec2::new(x1, z1)),
        }
    }

    /// Outward normal of a side.
    fn out(s: usize) -> Vec2 {
        [Vec2::NEG_X, Vec2::X, Vec2::NEG_Y, Vec2::Y][s]
    }
}

fn y_of(level: usize) -> f32 {
    level as f32 * STEP
}

/// A cell, across and deep.
type Cell = (usize, usize);

/// One floor of rooms.
struct Floor {
    /// Room of each cell of the wing (by cell index across the wing, then
    /// row); `usize::MAX` for the stair cell.
    room: Vec<usize>,
    /// Doorways between cells ((i, j), (i, j)), and whether each is an
    /// alcove's wide opening.
    doors: Vec<(Cell, Cell, bool)>,
    alcoves: Vec<Cell>,
    rooms: usize,
}

/// Divide a wing's cells (but `skip`) into rooms and join them like a maze.
/// Cells in `clear` (ways in and out) aren't made alcoves.
fn rooms(t: &Tower, w: usize, skip: Option<(usize, usize)>, clear: &[(usize, usize)], loops: f32, rng: &mut Rng) -> Floor {
    let span = t.cells(w);
    let across = span.len();
    let idx = |i: usize, j: usize| j * across + (i - span.start);
    let mut room = vec![usize::MAX - 1; across * t.nz];
    if let Some((i, j)) = skip {
        room[idx(i, j)] = usize::MAX;
    }
    // Rectangles of up to 3 by 3, placed in a random order.
    let mut order: Vec<(usize, usize)> = (0..t.nz).flat_map(|j| span.clone().map(move |i| (i, j))).collect();
    for k in (1..order.len()).rev() {
        order.swap(k, rng.below(k + 1));
    }
    let mut n = 0;
    for &(i, j) in &order {
        if room[idx(i, j)] != usize::MAX - 1 {
            continue;
        }
        let (mut w_, mut d) = (1 + rng.below(3), 1 + rng.below(3));
        let fits = |w_: usize, d: usize, room: &[usize]| {
            i + w_ <= span.end && j + d <= t.nz && (i..i + w_).all(|a| (j..j + d).all(|c| room[idx(a, c)] == usize::MAX - 1))
        };
        while !fits(w_, d, &room) {
            if w_ >= d && w_ > 1 {
                w_ -= 1;
            } else {
                d -= 1;
            }
        }
        for a in i..i + w_ {
            for c in j..j + d {
                room[idx(a, c)] = n;
            }
        }
        n += 1;
    }
    // Which rooms meet, and along which cell sides.
    let mut links: Vec<[u32; 2]> = Vec::new();
    let mut sides: Vec<Vec<(Cell, Cell)>> = Vec::new();
    for j in 0..t.nz {
        for i in span.clone() {
            for (a, c) in [(i + 1, j), (i, j + 1)] {
                if a >= span.end || c >= t.nz {
                    continue;
                }
                let (r, q) = (room[idx(i, j)], room[idx(a, c)]);
                if r == q || r == usize::MAX || q == usize::MAX {
                    continue;
                }
                let key = [r.min(q) as u32, r.max(q) as u32];
                match links.iter().position(|l| *l == key) {
                    Some(k) => sides[k].push(((i, j), (a, c))),
                    None => {
                        links.push(key);
                        sides.push(vec![((i, j), (a, c))]);
                    }
                }
            }
        }
    }
    let adj = maze::adjacency(n, &links);
    let open = maze::carve(&adj, &links, Algorithm::Backtracker, loops, rng);
    let mut doors = Vec::new();
    let mut degree = vec![0; n];
    for (k, l) in links.iter().enumerate() {
        if open[k] {
            let (p, q) = sides[k][rng.below(sides[k].len())];
            doors.push((p, q, false));
            degree[l[0] as usize] += 1;
            degree[l[1] as usize] += 1;
        }
    }
    // Single-cell dead ends: alcoves, open across their whole width.
    let mut alcoves = Vec::new();
    for (r, &links) in degree.iter().enumerate() {
        let cells: Vec<usize> = (0..room.len()).filter(|k| room[*k] == r).collect();
        let (i, j) = (span.start + cells.first().copied().unwrap_or(0) % across, cells.first().copied().unwrap_or(0) / across);
        if cells.len() == 1 && links == 1 && !clear.contains(&(i, j)) && rng.chance(0.6) {
            alcoves.push((i, j));
            for d in &mut doors {
                if d.0 == (i, j) || d.1 == (i, j) {
                    d.2 = true;
                }
            }
        }
    }
    Floor { room, doors, alcoves, rooms: n }
}

/// A half flight in cell (`i`, `j`) of a wing, from `y` up to the split.
fn stairs(b: &mut Builder, t: &Tower, w: usize, j: usize, y: f32, stone: LinearRgba) -> (Vec3, Vec3) {
    let c = t.centre(t.by_split(w), j);
    let toward = if w == 0 { Vec2::X } else { Vec2::NEG_X };
    let foot = c - toward * (CELL * 0.5 - INNER * 0.5);
    let head = c + toward * (CELL * 0.5 - SPLIT * 0.5);
    let side = toward.perp() * (STAIR * 0.5);
    let n = (STEP / 0.2).ceil() as usize;
    let run = foot.distance(head);
    let walls = Walls { mat: Mat::Stone, color: scale(stone, 0.85), foot: 0.8, facade: None };
    for k in 0..n {
        let (t0, t1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        // Tread centres on the slope walked on.
        let top = y + STEP * (k as f32 + 0.5) / n as f32;
        let (p, q) = (foot + toward * (run * t0), foot + toward * (run * t1));
        let outline = [p - side, q - side, q + side, p + side];
        b.prism(&outline, y, top, walls, Some((Mat::Stone, stone)), None, false);
    }
    let (lo, hi) = (at(foot, y), at(head, y + STEP));
    let side3 = at(side, 0.0);
    b.collide(&[lo - side3, lo + side3, hi + side3, hi - side3], Vec3::Y);
    // The sides, down to the floor, so they can't be walked into.
    for s in [-1.0, 1.0] {
        b.collide(&[lo + side3 * s, hi + side3 * s, at(head, y) + side3 * s], side3 * s);
    }
    (lo, hi)
}

/// Footholds along a face from one balcony to the other: (centre of the top,
/// half size along the face, half size out from it).
fn footholds(from: f32, to: f32, y0: f32, y1: f32, rng: &mut Rng) -> Vec<(f32, f32, Vec2)> {
    let dir = (to - from).signum();
    let span = (to - from).abs();
    // How many, and how long each is, so the gaps come out within bounds.
    let kinds = [Vec2::new(0.7, 0.7), Vec2::new(1.5, 0.5), Vec2::new(0.5, 0.5), Vec2::new(0.9, 0.6)];
    let mut sizes: Vec<Vec2> = Vec::new();
    let gap = loop {
        sizes.push(kinds[rng.below(kinds.len())]);
        let used: f32 = sizes.iter().map(|s| s.x * 2.0).sum();
        let gap = (span - used) / (sizes.len() + 1) as f32;
        if gap <= GAP.1 {
            if gap < GAP.0 && sizes.len() > 1 {
                sizes.pop();
                break (span - sizes.iter().map(|s| s.x * 2.0).sum::<f32>()) / (sizes.len() + 1) as f32;
            }
            break gap;
        }
    };
    // Rises between footholds, adding up to the climb, shuffled up and down.
    let hops = sizes.len() + 1;
    let mut rises = vec![(y1 - y0) / hops as f32; hops];
    for _ in 0..hops * 2 {
        let (a, c) = (rng.below(hops), rng.below(hops));
        let d = rand(rng, 0.0, 0.5);
        if a != c && rises[a] - d >= -FALL && rises[c] + d <= RISE {
            rises[a] -= d;
            rises[c] += d;
        }
    }
    let mut out = Vec::new();
    let (mut u, mut y) = (from, y0);
    for (k, s) in sizes.iter().enumerate() {
        u += dir * (gap + s.x);
        y += rises[k];
        out.push((u, y, *s));
        u += dir * s.x;
    }
    out
}

pub fn generate(s: &MegaSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x3E6A_57C7);
    let wing = s.across.clamp(2, 6) as usize;
    let nz = s.deep.clamp(3, 10) as usize;
    let t = Tower { nx: wing * 2, nz, wing, x0: -(wing as f32) * CELL, z0: -(nz as f32) * CELL * 0.5 };
    let levels = s.floors.clamp(2, 80) as usize;
    let (roof_low, roof_high) = (levels, levels + 1);
    let wing_of = |l: usize| l % 2;

    // The ways up, and where each floor is come to.
    let mut ways: Vec<Way> = Vec::new();
    let mut arrive: Vec<Option<(usize, usize)>> = vec![None];
    for l in 0..=roof_low {
        let came = arrive[l];
        let outside = l >= 1
            && l + 2 <= levels
            && !matches!(ways.last(), Some(Way::Parkour { .. }))
            && rng.chance(s.parkour);
        let way = if outside {
            // Away from where this floor is come to.
            let face = match came {
                Some((_, z)) if z * 2 < nz => 1,
                Some(_) => 0,
                None => rng.below(2),
            };
            Way::Parkour { face }
        } else {
            let from = came.filter(|(i, _)| *i == t.by_split(wing_of(l))).map(|(_, z)| z);
            let far: Vec<usize> = (0..nz).filter(|z| from.is_none_or(|f| z.abs_diff(f) * 2 >= nz)).collect();
            let near: Vec<usize> = (0..nz).filter(|z| Some(*z) != from).collect();
            let pool = if far.is_empty() { near } else { far };
            Way::Stairs { z: pool[rng.below(pool.len())] }
        };
        ways.push(way);
        let w = wing_of(l + 1);
        arrive.push(Some(match way {
            Way::Stairs { z } => (t.by_split(w), z),
            Way::Parkour { face } => (t.outer(w), if face == 0 { 0 } else { nz - 1 }),
        }));
    }

    let mut b = Builder::default();
    let mut nav = NavGraph::default();
    let concrete = [srgb(0.74, 0.73, 0.70), srgb(0.70, 0.66, 0.62)];
    let stone = srgb(0.66, 0.64, 0.6);
    let width = t.nx as f32 * CELL;
    let depth = nz as f32 * CELL;
    let top = y_of(roof_high);

    // The plaza, around (not under) the tower.
    let (hx, hz) = (width * 0.5, depth * 0.5);
    let (ox, oz) = (hx + MARGIN, hz + MARGIN);
    let paving = srgb(0.62, 0.6, 0.57);
    let walls = Walls::plain(Mat::Stone, scale(paving, 0.8));
    for (x0, x1, z0, z1) in [(-ox, ox, -oz, -hz), (-ox, ox, hz, oz), (-ox, -hx, -hz, hz), (hx, ox, -hz, hz)] {
        let foot = [Vec2::new(x0, z0), Vec2::new(x1, z0), Vec2::new(x1, z1), Vec2::new(x0, z1)];
        b.prism(&foot, -1.0, 0.0, walls, Some((Mat::Stone, paving)), Some((Mat::Stone, scale(paving, 0.6))), true);
    }
    // A low wall round the edge, and trees in the corners.
    let rim = Paint { mat: Mat::Stone, color: scale(paving, 0.85) };
    let corners = [Vec2::new(-ox, -oz), Vec2::new(ox, -oz), Vec2::new(ox, oz), Vec2::new(-ox, oz)];
    for k in 0..4 {
        // Footed in the paving, the corners a little proud.
        wall(&mut b, (corners[k], corners[(k + 1) % 4]), (-0.9, 0.9), 0.6, &[], rim);
        b.post(rim.mat, corners[k], Vec2::X, Vec2::splat(0.31), -0.92, 0.95, rim.color, true);
    }
    for c in corners {
        for _ in 0..3 {
            let p = c * Vec2::new(1.0 - rand(&mut rng, 0.08, 0.3) * MARGIN / ox, 1.0 - rand(&mut rng, 0.08, 0.3) * MARGIN / oz);
            tree(&mut b, at(p, 0.0), rand(&mut rng, 5.0, 8.0), TreeKind::Round, &mut rng);
        }
    }

    // A node for every cell walked on, on every floor and roof.
    let mut node: HashMap<(usize, usize, usize), u32> = HashMap::new();
    for l in 0..=roof_high {
        let stair_cell = match ways.get(l) {
            Some(Way::Stairs { z }) => Some((t.by_split(wing_of(l)), *z)),
            _ => None,
        };
        for j in 0..nz {
            for i in t.cells(wing_of(l)) {
                if Some((i, j)) != stair_cell {
                    node.insert((l, i, j), nav.add_node(at(t.centre(i, j), y_of(l))));
                }
            }
        }
    }
    // Rooms, stairs and parkour runs, alcoves, ways in.
    // Rooms, flights of stairs, alcoves, parkour runs.
    let mut counts = (0usize, 0usize, 0usize, 0usize);
    let mut doorsteps = Vec::new();
    let split = t.split();
    for l in 0..=roof_high {
        let w = wing_of(l);
        let y = y_of(l);
        let span = t.cells(w);
        let roof = l >= roof_low;
        // The floor (the ground floor's on the ground; the east wing's
        // first stands on a plinth).
        // Up to the split wall's face, not into it (their tops would meet).
        let (x0, x1) = if w == 0 { (t.x0, split - SPLIT * 0.5) } else { (split + SPLIT * 0.5, t.x0 + width) };
        let mut joins = Joins::default();
        let foot = [Vec2::new(x0, t.z0), Vec2::new(x1, t.z0), Vec2::new(x1, t.z0 + depth), Vec2::new(x0, t.z0 + depth)];
        let floor_color = if roof { srgb(0.5, 0.5, 0.52) } else { vary(srgb(0.6, 0.52, 0.42), &mut rng, 0.08) };
        let floor_mat = if roof || l % 4 < 2 { Mat::Plain } else { Mat::Planks };
        let base = if l == 1 { -SLAB } else { y - SLAB };
        let edge = Walls::plain(Mat::Plain, scale(concrete[w], 0.7));
        b.prism(&foot, base, y, edge, Some((floor_mat, floor_color)), Some((Mat::Plain, scale(concrete[w], 0.8))), true);
        let way = ways.get(l).copied();
        let stair_cell = match way {
            Some(Way::Stairs { z }) => Some((t.by_split(w), z)),
            _ => None,
        };
        if roof {
            // Open roofs: parapets round the outside, and on the higher one
            // along the drop to the lower but where the stairs come up.
            for j in 0..nz {
                for i in span.clone() {
                    for (a, c) in [(i + 1, j), (i, j + 1)] {
                        if let (Some(&p), Some(&q)) = (node.get(&(l, i, j)), node.get(&(l, a, c))) {
                            nav.add_edge(p, q, Vec::new());
                        }
                    }
                    for sd in 0..4 {
                        let outside = match sd {
                            0 => i == 0,
                            1 => i == t.nx - 1,
                            2 => j == 0,
                            _ => j == nz - 1,
                        };
                        let by_split = (w == 0 && sd == 1 && i == t.wing - 1) || (w == 1 && sd == 0 && i == t.wing);
                        let landing = matches!(ways[roof_low], Way::Stairs { z } if z == j);
                        if outside || (by_split && l == roof_high && !landing) {
                            // Round the edge from the foot of the roof (along
                            // the split, on top of its wall).
                            let paint = Paint { mat: Mat::Plain, color: scale(concrete[w], 0.9) };
                            let ys = (if outside { y - SLAB } else { y }, y + PARAPET);
                            wall(&mut b, t.side(i, j, sd), ys, SKIN, &[], paint);
                            joins.add(&t, t.side(i, j, sd), SKIN, ys, paint);
                        }
                    }
                }
            }
            // Something on the roofs: plant boxes in the corners.
            for (i, j) in [(t.outer(w), 0), (t.outer(w), nz - 1)] {
                let c = t.centre(i, j) + (t.centre(i, j) - Vec2::new(split, 0.0)).signum() * 0.9;
                b.post(Mat::Plain, c, Vec2::X, Vec2::splat(0.6), y, y + 0.9, scale(concrete[w], 0.8), true);
            }
        } else {
            // The cells the ways in and out go through, kept clear.
            let mut clear: Vec<(usize, usize)> = arrive[l].into_iter().collect();
            match way {
                Some(Way::Stairs { z }) => clear.push((t.entry(w), z)),
                Some(Way::Parkour { face }) => clear.push((t.outer(w), if face == 0 { 0 } else { nz - 1 })),
                None => {}
            }
            if l == 0 {
                clear.extend([(0, nz / 2), (1, 0)]);
            }
            let floor = rooms(&t, w, stair_cell, &clear, s.loops, &mut rng);
            counts.0 += floor.rooms;
            counts.2 += floor.alcoves.len();
            let across = span.len();
            let room_of = |i: usize, j: usize| floor.room[j * across + (i - span.start)];
            let mat = if l % 3 == 0 { Mat::Brick } else { Mat::Plain };
            let inner = Paint { mat, color: vary(srgb(0.82, 0.78, 0.72), &mut rng, 0.06) };
            let ys = (y, y + STOREY - SLAB);
            // Walls between rooms.
            for j in 0..nz {
                for i in span.clone() {
                    for (a, c, sd) in [(i + 1, j, 1), (i, j + 1, 3)] {
                        if a >= span.end || c >= nz || room_of(i, j) == room_of(a, c) {
                            if a < span.end && c < nz && room_of(i, j) != usize::MAX {
                                nav.add_edge(node[&(l, i, j)], node[&(l, a, c)], Vec::new());
                            }
                            continue;
                        }
                        let between = |p: Cell, q: Cell| (p == (i, j) && q == (a, c)) || (q == (i, j) && p == (a, c));
                        let door = floor.doors.iter().find(|d| between(d.0, d.1));
                        let entry = stair_cell.is_some_and(|sc| between(sc, (t.entry(w), sc.1)));
                        let hole = if entry {
                            Some(Hole::mid(CELL, STAIR, y, y + DOOR.1, false))
                        } else {
                            door.map(|d| match d.2 {
                                true => Hole::mid(CELL, CELL - 1.0, y, y + ALCOVE, false),
                                false => Hole::mid(CELL, DOOR.0, y, y + DOOR.1, false),
                            })
                        };
                        wall(&mut b, t.side(i, j, sd), ys, INNER, hole.as_slice(), inner);
                        joins.add(&t, t.side(i, j, sd), INNER, ys, inner);
                        if door.is_some() {
                            let (p, q) = t.side(i, j, sd);
                            nav.add_edge(node[&(l, i, j)], node[&(l, a, c)], vec![at((p + q) * 0.5, y)]);
                        }
                    }
                }
            }
            // The outside walls: windows, doors to balconies, and the way in
            // on the ground floor.
            let face_paint = Paint { mat: Mat::Plain, color: concrete[w] };
            // Along each face: (side, from, to), for the bands at the floor.
            let mut bands: Vec<(usize, Vec2, Vec2)> = Vec::new();
            for j in 0..nz {
                for i in span.clone() {
                    for sd in 0..4 {
                        let outside = match sd {
                            0 => i == 0,
                            1 => i == t.nx - 1,
                            2 => j == 0,
                            _ => j == nz - 1,
                        };
                        if !outside {
                            continue;
                        }
                        let entrance = l == 0 && ((sd == 0 && j == nz / 2) || (sd == 2 && i == 1));
                        let out_door = matches!(way, Some(Way::Parkour { face }) if i == t.outer(w) && sd == 2 + face);
                        let in_door = l > 0
                            && matches!(ways[l - 1], Way::Parkour { face } if i == t.outer(w) && sd == 2 + face);
                        // Doors open right down through the floor's edge (a
                        // sill's top would lie flush with the floor).
                        let hole = if entrance || out_door || in_door {
                            Hole::mid(CELL, DOOR.0 + 0.4, y - SLAB, y + DOOR.1, false)
                        } else {
                            Hole::mid(CELL, WINDOW.0, y + WINDOW.1, y + WINDOW.2, true)
                        };
                        let ys = (y - [SLAB + 0.1, STEP].get(l).copied().unwrap_or(SLAB), y + STOREY - SLAB);
                        wall(&mut b, t.side(i, j, sd), ys, SKIN, &[hole], face_paint);
                        joins.add(&t, t.side(i, j, sd), SKIN, ys, face_paint);
                        let n = Tower::out(sd);
                        if !(out_door || in_door || l == 0) {
                            let (p, q) = t.side(i, j, sd);
                            bands.push((sd, p, q));
                        }
                        if out_door || in_door {
                            // A threshold out to the balcony, a hair under the floor.
                            let (pp, qq) = t.side(i, j, sd);
                            let c = (pp + qq) * 0.5 + n * (SKIN * 0.25);
                            let half = Vec2::new((DOOR.0 + 0.4) * 0.5, SKIN * 0.25);
                            let dir2 = (qq - pp).normalize();
                            b.post(Mat::Plain, c, dir2, half, y - SLAB, y - 0.005, scale(concrete[w], 0.8), true);
                        }
                        let (p, q) = t.side(i, j, sd);
                        if entrance {
                            let door = at((p + q) * 0.5, 0.0);
                            let outside = nav.add_node(at((p + q) * 0.5 + n * 5.0, 0.0));
                            nav.add_edge(node[&(l, i, j)], outside, vec![door]);
                            doorsteps.push(outside);
                        }
                    }
                }
            }
            // A band at the floor along each face, so the staggered floors
            // show outside: one piece along each run of cells (none under a
            // balcony), the south and north ones round the corners, the east
            // and west ones stopping short of them.
            bands.sort_by(|a, c| (a.0, a.1.x + a.1.y).partial_cmp(&(c.0, c.1.x + c.1.y)).unwrap());
            let mut runs: Vec<(usize, Vec2, Vec2)> = Vec::new();
            for (sd, p, q) in bands {
                match runs.last_mut() {
                    Some(last) if last.0 == sd && last.2.distance(p) < 1e-3 => last.2 = q,
                    _ => runs.push((sd, p, q)),
                }
            }
            for (sd, p, q) in runs {
                let (n, dir) = (Tower::out(sd), (q - p).normalize());
                let at_corner = |v: Vec2| (v.x - t.x0).abs() < 1e-3 || (v.x - t.x0 - width).abs() < 1e-3;
                let at_end = |v: Vec2| (v.y - t.z0).abs() < 1e-3 || (v.y - t.z0 - depth).abs() < 1e-3;
                let corner = |v: Vec2| match sd {
                    0 | 1 if at_end(v) => SKIN * 0.5,
                    2 | 3 if at_corner(v) => SKIN * 0.5 + 0.16,
                    _ => 0.0,
                };
                let (p, q) = (p - dir * corner(p), q + dir * corner(q));
                let mid = (p + q) * 0.5 + n * (SKIN * 0.5 + 0.08);
                let (along, up, out) = (at((q - p) * 0.5, 0.0), Vec3::Y * (SLAB * 0.5), at(n * 0.08, 0.0));
                b.obox(Mat::Plain, at(mid, y - SLAB * 0.5), along, up, out, scale(concrete[w], 0.62), false);
            }

            // Alcoves: a lowered ceiling, and a plinth at the back.
            for &(i, j) in &floor.alcoves {
                let c = t.centre(i, j);
                let door = floor.doors.iter().find(|d| d.0 == (i, j) || d.1 == (i, j));
                let open = door.map(|d| if d.0 == (i, j) { d.1 } else { d.0 });
                let toward = open.map_or(Vec2::X, |(a, c2)| (t.centre(a, c2) - c).normalize());
                let half = CELL * 0.5 - INNER;
                let lowered = scale(inner.color, 0.8);
                b.obox(Mat::Plain, at(c, y + ALCOVE + 0.7), Vec3::X * half, Vec3::Y * 0.7, Vec3::Z * half, lowered, true);
                let back = c - toward * (CELL * 0.5 - 0.7);
                b.post(Mat::Stone, back, toward, Vec2::splat(0.4), y, y + 1.0, srgb(0.85, 0.8, 0.6), true);
            }
            // Crates in the corners of bigger rooms, pillars in their middles.
            for j in 0..nz {
                for i in span.clone() {
                    let r = room_of(i, j);
                    if r == usize::MAX || floor.alcoves.contains(&(i, j)) || clear.contains(&(i, j)) {
                        continue;
                    }
                    let inside = |a: isize, c: isize| {
                        let on = a >= span.start as isize && a < span.end as isize && c >= 0 && c < nz as isize;
                        on && room_of(a as usize, c as usize) == r
                    };
                    let (ii, jj) = (i as isize, j as isize);
                    if inside(ii + 1, jj) && inside(ii, jj + 1) && inside(ii + 1, jj + 1) && rng.chance(0.5) {
                        let corner = t.centre(i, j) + Vec2::splat(CELL * 0.5);
                        let color = scale(inner.color, 0.9);
                        b.post(Mat::Plain, corner, Vec2::X, Vec2::splat(0.3), y, y + STOREY - SLAB, color, true);
                    }
                    if rng.chance(0.25) {
                        let (sx, sz) = (if rng.chance(0.5) { 1.0 } else { -1.0 }, if rng.chance(0.5) { 1.0 } else { -1.0 });
                        let walled = |dx: isize, dz: isize| !inside(ii + dx, jj + dz);
                        if walled(sx as isize, 0) && walled(0, sz as isize) {
                            let c = t.centre(i, j) + Vec2::new(sx, sz) * (CELL * 0.5 - 0.75);
                            let wood = vary(srgb(0.6, 0.45, 0.28), &mut rng, 0.1);
                            let turned = Vec2::from_angle(rand(&mut rng, -0.2, 0.2));
                            b.post(Mat::Planks, c, turned, Vec2::splat(0.42), y, y + 0.84, wood, true);
                        }
                    }
                }
            }
        }

        joins.posts(&mut b, &t);

        // The way up from here.
        match way {
            Some(Way::Stairs { z }) => {
                let (lo, hi) = stairs(&mut b, &t, w, z, y, stone);
                counts.1 += 1;
                let to = node[&(l + 1, t.by_split(wing_of(l + 1)), z)];
                nav.add_edge(node[&(l, t.entry(w), z)], to, vec![lo, hi]);
            }
            Some(Way::Parkour { face }) => {
                let next = wing_of(l + 1);
                let row = if face == 0 { 0 } else { nz - 1 };
                let sd = 2 + face;
                let n = Tower::out(sd);
                let (ia, ib) = (t.outer(w), t.outer(next));
                let wall_at = t.side(ia, row, sd).0.y;
                let face_at = |u: f32, out: f32| Vec2::new(u, wall_at) + n * (SKIN * 0.5 + out);
                let (ua, ub) = (t.centre(ia, row).x, t.centre(ib, row).x);
                let (ya, yb) = (y, y_of(l + 1));
                let rail = srgb(0.35, 0.36, 0.38);
                let mut via = Vec::new();
                for (u, yy, k) in [(ua, ya, 0), (ub, yb, 1)] {
                    let c = face_at(u, BALCONY.1 * 0.5);
                    let half = Vec2::new(BALCONY.0 * 0.5, BALCONY.1 * 0.5);
                    b.post(Mat::Plain, c, Vec2::X, half, yy - 0.3, yy, scale(concrete[w], 0.8), true);
                    // A railing along the front; the sides are open.
                    let front = face_at(u, BALCONY.1 - 0.05);
                    b.post(Mat::Plain, front, Vec2::X, Vec2::new(BALCONY.0 * 0.5, 0.05), yy, yy + 1.0, rail, true);
                    let door = at(face_at(u, -SKIN * 0.5), yy);
                    if k == 0 {
                        via.extend([door, at(c, yy)]);
                    } else {
                        let from_edge = ua + (ub - ua).signum() * BALCONY.0 * 0.5;
                        let to_edge = ub - (ub - ua).signum() * BALCONY.0 * 0.5;
                        let holds = footholds(from_edge, to_edge, ya, yb, &mut rng);
                        // Terracotta: the way to go stands out against the grey.
                        let ledge = vary(srgb(0.78, 0.45, 0.3), &mut rng, 0.06);
                        for (u2, top, size) in holds {
                            let c2 = face_at(u2, size.y);
                            b.post(Mat::Plain, c2, Vec2::X, size, top - 0.35, top, ledge, true);
                            via.push(at(c2, top));
                        }
                        via.extend([at(c, yy), door]);
                    }
                }
                counts.3 += 1;
                nav.add_jumps(node[&(l, ia, row)], node[&(l + 1, ib, row)], via);
            }
            None => {}
        }
    }

    // Down the middle, between the wings: the split wall, open where the
    // stairs come up through it, and a parapet along the top of the higher
    // roof but where the last stairs come up.
    let split_paint = Paint { mat: Mat::Plain, color: scale(concrete[0], 0.92) };
    for j in 0..nz {
        let (a, c) = (Vec2::new(split, t.z0 + j as f32 * CELL), Vec2::new(split, t.z0 + (j + 1) as f32 * CELL));
        let holes: Vec<Hole> = (0..levels)
            .filter(|l| ways[*l] == Way::Stairs { z: j })
            .map(|l| Hole::mid(CELL, STAIR, y_of(l + 1), y_of(l + 1) + STOREY - SLAB - STEP, false))
            .collect();
        // Footed below the floors, so its foot isn't level with theirs.
        wall(&mut b, (a, c), (-SLAB - 0.1, top), SPLIT, &holes, split_paint);
    }
    // Where it meets the faces, a pilaster from the ground to the top,
    // dividing the wings' faces (whose floors don't line up).
    for z in [t.z0, t.z0 + depth] {
        let half = Vec2::splat(SKIN * 0.5 + 0.02);
        b.post(Mat::Plain, Vec2::new(split, z), Vec2::X, half, -SLAB - 0.15, top + 0.02, split_paint.color, true);
    }

    // Round the plaza: a ring of nodes outside the corners and the ways in.
    let mut ring: Vec<u32> = corners.iter().map(|c| nav.add_node(at(*c * ((hx + 8.0) / ox).max((hz + 8.0) / oz), 0.0))).collect();
    ring.extend(doorsteps);
    let angle = |k: &u32| {
        let p = nav.nodes[*k as usize];
        p.z.atan2(p.x)
    };
    ring.sort_by(|a, c| angle(a).total_cmp(&angle(c)));
    for k in 0..ring.len() {
        nav.add_edge(ring[k], ring[(k + 1) % ring.len()], Vec::new());
    }

    // Start inside the main door; the goal's in the middle of the higher roof.
    let start = node[&(0, 0, nz / 2)];
    let wr = wing_of(roof_high);
    let mid = Vec2::new((t.x0 + split) * 0.5 + if wr == 1 { width * 0.5 } else { 0.0 }, 0.0);
    let goal = t
        .cells(wr)
        .flat_map(|i| (0..nz).map(move |j| (i, j)))
        .min_by(|p, q| t.centre(p.0, p.1).distance(mid).total_cmp(&t.centre(q.0, q.1).distance(mid)))
        .map(|(i, j)| node[&(roof_high, i, j)])
        .unwrap_or(start);
    let summary = format!("{} floors, {:.0} m", levels, top);
    let details = format!(
        "{summary} · {} · {} · {} · {}",
        plural(counts.0, "room", "rooms"),
        plural(counts.2, "alcove", "alcoves"),
        plural(counts.1, "flight of stairs", "flights of stairs"),
        plural(counts.3, "climb outside", "climbs outside"),
    );
    Ok(finish(b, nav, start, Some(goal), summary, details))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pairs of triangles drawn in the same place (in one plane, facing the
    /// same way, overlapping by more than a sliver) where they can be seen
    /// (not inside something solid): they flicker.
    fn fighting(world: &World) -> Vec<[[Vec3; 3]; 2]> {
        // Inside something solid: on the way out (along a slightly skewed
        // ray up), more faces are left (seen from behind) than entered.
        let d = Vec3::new(0.0123, 1.0, 0.0371).normalize();
        let inside = |p: Vec3| {
            let mut winding = 0;
            for [a, b, c] in &world.collision {
                let (e1, e2) = (*b - *a, *c - *a);
                let pv = d.cross(e2);
                let det = e1.dot(pv);
                if det.abs() < 1e-12 {
                    continue;
                }
                let tv = p - *a;
                let (u, qv) = (tv.dot(pv) / det, tv.cross(e1));
                let (v, t) = (d.dot(qv) / det, e2.dot(qv) / det);
                if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0 {
                    winding += if e1.cross(e2).dot(d) > 0.0 { 1 } else { -1 };
                }
            }
            winding > 0
        };
        let mut planes: BTreeMap<(i64, i64, i64, i64), Vec<[Vec3; 3]>> = BTreeMap::new();
        for buf in &world.meshes {
            for t in buf.indices.chunks(3) {
                let tri = [0, 1, 2].map(|k| Vec3::from_array(buf.positions[t[k] as usize]));
                let Some(n) = (tri[1] - tri[0]).cross(tri[2] - tri[0]).try_normalize() else { continue };
                let q = |v: f32| (v * 200.0).round() as i64;
                planes.entry((q(n.x), q(n.y), q(n.z), q(n.dot(tri[0])))).or_default().push(tri);
            }
        }
        let mut found = Vec::new();
        for tris in planes.values() {
            let n = (tris[0][1] - tris[0][0]).cross(tris[0][2] - tris[0][0]).normalize();
            let u = n.any_orthonormal_vector();
            let v = n.cross(u);
            // In the plane, shrunk a little so meeting at an edge doesn't count.
            let flat: Vec<[Vec2; 3]> = tris
                .iter()
                .map(|t| {
                    let c = (t[0] + t[1] + t[2]) / 3.0;
                    t.map(|p| {
                        let p = p + (c - p).normalize_or_zero() * 0.01;
                        Vec2::new(p.dot(u), p.dot(v))
                    })
                })
                .collect();
            for i in 0..flat.len() {
                for j in i + 1..flat.len() {
                    if !overlap(&flat[i], &flat[j]) {
                        continue;
                    }
                    // Points in both, just in front: can any be seen?
                    let seen = [(i, j), (j, i)].iter().any(|&(a, c)| {
                        let centre = (tris[a][0] + tris[a][1] + tris[a][2]) / 3.0;
                        let near = |k: usize| tris[a][k].lerp(centre, 0.2);
                        let samples = [centre, near(0), near(1), near(2)];
                        samples.iter().any(|p| within(&flat[c], Vec2::new(p.dot(u), p.dot(v))) && !inside(*p + n * 0.005))
                    });
                    if seen {
                        found.push([tris[i], tris[j]]);
                    }
                }
            }
        }
        found
    }

    /// Is `p` inside triangle `t`?
    fn within(t: &[Vec2; 3], p: Vec2) -> bool {
        let side = |a: Vec2, b: Vec2| (b - a).perp_dot(p - a);
        let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
        s.iter().all(|x| *x > 0.0) || s.iter().all(|x| *x < 0.0)
    }

    /// Do two triangles overlap (no edge of either separates them)?
    fn overlap(a: &[Vec2; 3], b: &[Vec2; 3]) -> bool {
        for (s, o) in [(a, b), (b, a)] {
            for k in 0..3 {
                let e = s[(k + 1) % 3] - s[k];
                let axis = Vec2::new(-e.y, e.x);
                let range = |t: &[Vec2; 3]| {
                    t.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.dot(axis)), hi.max(p.dot(axis))))
                };
                let ((alo, ahi), (blo, bhi)) = (range(s), range(o));
                if ahi <= blo || bhi <= alo {
                    return false;
                }
            }
        }
        true
    }

    #[test]
    fn nothing_is_drawn_twice_in_one_place() {
        let small = MegaSettings { floors: 6, across: 2, deep: 3, parkour: 0.5, ..MegaSettings::default() };
        for (seed, s) in [(0, small.clone()), (1, small), (2, MegaSettings::default())] {
            let w = generate(&s, seed).unwrap();
            let found = fighting(&w);
            let every = (found.len() / 12).max(1);
            let show: Vec<String> = found.iter().step_by(every).map(|[a, b]| format!("{a:?} and {b:?}")).collect();
            assert!(found.is_empty(), "seed {seed}: {} pairs in the same place, e.g.\n{}", found.len(), show.join("\n"));
        }
    }
}
