//! A staircase of blocks in the sky. By default Q*bert's pyramid: a corner
//! stack of cubes, each row one step lower than the one behind it, their
//! tops in one colour and the two ways their sides face in two others.
//!
//! The blocks are square, hexagonal or round, as wide as the settings say
//! and each step as high, laid out in one of a few patterns: the corner
//! stack; a full pyramid; a bowl (a pyramid upside down: the lowest in the
//! middle); a spiral of blocks round a round core, up to its top; a zigzag
//! flight, back and forth; or random terraces. The stacks reach down to one
//! step below the lowest; the spiral's and the zigzag's blocks hang in the
//! air, a step thick. Only faces that can be seen are built: where one
//! stack stands against another, the side it hides isn't. As many blocks
//! across as asked for, unless that's more triangles than [`BUDGET`]: then
//! fewer.
//!
//! It floats: off the edge is a fall, and a respawn. The start's on the
//! lowest block, the goal on the highest. The nav graph has a node on each
//! block's top: plain edges to a neighbour that can be walked up to, jump
//! edges to one that can be jumped up to, and one-way drops down to one
//! within the safe drop. Steps higher than a jump are built all the same,
//! but leave no way up on foot (it's a climb for the grapple, a blink or a
//! rocket), and the details say so.

use bevy::color::LinearRgba;
use bevy::math::{Vec2, Vec3};

use super::mesh::{Builder, Mat, Uv, at, mix, ngon, outward, scale, signed_area, srgb};
use super::noise::fbm;
use super::{NavGraph, World, finish, plural};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BlockShape {
    #[default]
    Square,
    Hexagon,
    Round,
}

impl BlockShape {
    pub const ALL: [BlockShape; 3] = [BlockShape::Square, BlockShape::Hexagon, BlockShape::Round];

    pub fn name(self) -> &'static str {
        match self {
            BlockShape::Square => "Square",
            BlockShape::Hexagon => "Hexagon",
            BlockShape::Round => "Round",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StairPattern {
    #[default]
    Corner,
    Pyramid,
    Bowl,
    Spiral,
    Zigzag,
    Terraces,
}

impl StairPattern {
    pub const ALL: [StairPattern; 6] =
        [StairPattern::Corner, StairPattern::Pyramid, StairPattern::Bowl, StairPattern::Spiral, StairPattern::Zigzag, StairPattern::Terraces];

    pub fn name(self) -> &'static str {
        match self {
            StairPattern::Corner => "Corner stack",
            StairPattern::Pyramid => "Pyramid",
            StairPattern::Bowl => "Bowl",
            StairPattern::Spiral => "Spiral round a core",
            StairPattern::Zigzag => "Zigzag flight",
            StairPattern::Terraces => "Random terraces",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StairSettings {
    /// How wide each block is, and how much higher each step is (m).
    pub width: f32,
    pub step: f32,
    pub shape: BlockShape,
    pub pattern: StairPattern,
    /// Blocks across (the zigzag's runs are so long; the spiral's that
    /// wide).
    pub across: u32,
}

impl Default for StairSettings {
    fn default() -> Self {
        Self { width: 2.0, step: 1.0, shape: BlockShape::Square, pattern: StairPattern::Corner, across: 7 }
    }
}

/// The most triangles it's built of: past that, fewer blocks across.
pub const BUDGET: usize = 1_000_000;
/// Steps no higher than this are walked up (as the body steps up); up to
/// this, jumped (a jump goes 1.2 m). Higher, there's no way up them on
/// foot.
const WALK: f32 = 0.3;
const HOP: f32 = 1.1;
/// Room over the spiral's blocks under the turn above.
const HEADROOM: f32 = 2.4;
/// How many sides a round block has (the spiral's core, at least so many).
const ROUND: usize = 16;

/// A block: its outline round it (seen from above, turning from +x to +z),
/// its top and bottom; per side of the outline, the block standing against
/// it (if it's in a grid of stacks).
struct Block {
    middle: Vec2,
    outline: Vec<Vec2>,
    top: f32,
    bottom: f32,
    beside: Vec<Option<usize>>,
}

/// What the pattern lays out: the blocks, which are neighbours (to step
/// between), and which to start and end on (none: the lowest and the
/// highest).
struct Layout {
    blocks: Vec<Block>,
    pairs: Vec<(usize, usize)>,
    start: Option<usize>,
    goal: Option<usize>,
    /// The spiral's core: its outline, top and bottom.
    core: Option<(Vec<Vec2>, f32, f32)>,
}

/// Its colours: tops a pale slate blue, sides facing x a deep blue, facing
/// z between.
fn colours() -> (LinearRgba, LinearRgba, LinearRgba) {
    (srgb(0.4, 0.4, 0.6), srgb(0.25, 0.25, 0.45), srgb(0.3, 0.3, 0.5))
}

/// A block's outline about `c`, `w` across: a square (along x and z), a
/// hexagon with flat sides facing x (its neighbours at every 60°), or round.
pub(super) fn outline(shape: BlockShape, c: Vec2, w: f32, turn: f32) -> Vec<Vec2> {
    match shape {
        BlockShape::Square => ngon(c, w * std::f32::consts::FRAC_1_SQRT_2, 4, turn + std::f32::consts::FRAC_PI_4),
        BlockShape::Hexagon => ngon(c, w / 3f32.sqrt(), 6, turn + std::f32::consts::PI / 6.0),
        BlockShape::Round => ngon(c, w * 0.5, ROUND, turn),
    }
}

/// Stacks in a grid, `n` across, of heights the pattern gives (in steps).
fn stacks(s: &StairSettings, n: usize, seed: u64) -> Layout {
    let (w, step) = (s.width, s.step);
    let hex = s.shape == BlockShape::Hexagon;
    // Cells by (a, b): a square grid's columns and rows, or a hexagonal
    // one's axial coordinates; where each is and its neighbours, in the
    // order of the outline's sides.
    let middle = |a: i32, b: i32| if hex { Vec2::new(a as f32 + b as f32 * 0.5, b as f32 * 3f32.sqrt() * 0.5) * w } else { Vec2::new(a as f32, b as f32) * w };
    let around: &[(i32, i32)] = if hex { &[(0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1), (1, 0)] } else { &[(0, 1), (-1, 0), (0, -1), (1, 0)] };
    let r = (n as i32 - 1) / 2;
    let hex_dist = |a: i32, b: i32| (a.abs() + b.abs() + (a + b).abs()) / 2;
    // The height (steps) of each cell that's there.
    let mut cells: Vec<((i32, i32), i32)> = Vec::new();
    let span = 0..n as i32;
    match s.pattern {
        StairPattern::Corner => {
            for b in span.clone() {
                for a in span.clone() {
                    if a + b < n as i32 {
                        cells.push(((a, b), n as i32 - 1 - a - b));
                    }
                }
            }
        }
        StairPattern::Pyramid | StairPattern::Bowl | StairPattern::Terraces => {
            let lo = if hex { -r } else { 0 };
            let hi = if hex { r } else { n as i32 - 1 };
            for b in lo..=hi {
                for a in lo..=hi {
                    // Rings in from the edge.
                    let ring = if hex {
                        if hex_dist(a, b) > r {
                            continue;
                        }
                        r - hex_dist(a, b)
                    } else {
                        a.min(b).min(n as i32 - 1 - a).min(n as i32 - 1 - b)
                    };
                    let rings = if hex { r } else { (n as i32 - 1) / 2 };
                    let h = if s.pattern == StairPattern::Bowl { rings - ring } else { ring };
                    cells.push(((a, b), h));
                }
            }
            if s.pattern == StairPattern::Terraces {
                // Rolling ground, in steps: no more than one between
                // neighbours, so it can all be climbed.
                let nseed = (seed ^ 0x57A1) as u32;
                let tall = (n as f32 * 0.6).max(2.0);
                let feature = (n as f32 / 2.5).max(2.0);
                let raw: Vec<f32> = cells.iter().map(|((a, b), _)| fbm(middle(*a, *b) / (w * feature), 4, 0.5, nseed)).collect();
                let (min, max) = raw.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
                for (c, v) in cells.iter_mut().zip(&raw) {
                    c.1 = ((v - min) / (max - min).max(1e-6) * tall).round() as i32;
                }
                let index: std::collections::HashMap<(i32, i32), usize> = cells.iter().enumerate().map(|(k, (ab, _))| (*ab, k)).collect();
                loop {
                    let mut changed = false;
                    for k in 0..cells.len() {
                        let ((a, b), h) = cells[k];
                        let least = around.iter().filter_map(|(da, db)| index.get(&(a + da, b + db))).map(|j| cells[*j].1).min().unwrap_or(h);
                        if h > least + 1 {
                            cells[k].1 = least + 1;
                            changed = true;
                        }
                    }
                    if !changed {
                        break;
                    }
                }
            }
        }
        StairPattern::Spiral | StairPattern::Zigzag => unreachable!("not stacks"),
    }
    let index: std::collections::HashMap<(i32, i32), usize> = cells.iter().enumerate().map(|(k, (ab, _))| (*ab, k)).collect();
    let base = -step;
    let mut blocks = Vec::with_capacity(cells.len());
    let mut pairs = Vec::new();
    for (k, &((a, b), h)) in cells.iter().enumerate() {
        let c = middle(a, b);
        let neighbours: Vec<Option<usize>> = around.iter().map(|(da, db)| index.get(&(a + da, b + db)).copied()).collect();
        for nb in neighbours.iter().flatten() {
            if *nb > k {
                pairs.push((k, *nb));
            }
        }
        // (Round ones only touch: none hides another's side.)
        let beside = if s.shape == BlockShape::Round { vec![None; ROUND] } else { neighbours };
        blocks.push(Block { middle: c, outline: outline(s.shape, c, w, 0.0), top: h as f32 * step, bottom: base, beside });
    }
    // The corner stack: start in the middle of the front row.
    let start = match s.pattern {
        StairPattern::Corner => cells.iter().enumerate().filter(|(_, (_, h))| *h == 0).min_by_key(|(_, ((a, b), _))| (a - b).abs()).map(|(k, _)| k),
        _ => None,
    };
    Layout { blocks, pairs, start, goal: None, core: None }
}

/// Blocks hanging in the air one after another, each a step higher: a
/// spiral round a core, or a zigzag flight.
fn flight(s: &StairSettings, n: usize) -> Layout {
    let (w, step) = (s.width, s.step);
    let mut blocks = Vec::new();
    let mut core = None;
    let mut lanes = Vec::new();
    let block = |c: Vec2, k: usize, turn: f32| {
        let top = k as f32 * step;
        Block { middle: c, outline: outline(s.shape, c, w, turn), top, bottom: top - step, beside: Vec::new() }
    };
    if s.pattern == StairPattern::Spiral {
        // Round a core, each block a step higher; enough to a turn that
        // there's room over them under the next.
        let tau = std::f32::consts::TAU;
        let least = ((HEADROOM / step).ceil() as usize + 1).max(6);
        let per_turn = ((tau * (n as f32 - 1.0).max(1.0) * w * 0.5 / w).round() as usize).max(least);
        let radius = per_turn as f32 * w / tau;
        let turns = (n / 4).clamp(1, 10);
        let count = per_turn * turns + 1;
        for k in 0..count {
            let angle = tau * k as f32 / per_turn as f32;
            blocks.push(block(Vec2::from_angle(angle) * radius, k, angle));
        }
        let top = (count - 1) as f32 * step;
        core = Some((ngon(Vec2::ZERO, radius - w * 0.5, per_turn.max(ROUND), 0.0), top, -step));
    } else {
        // Runs back and forth, each in the next lane over, each block a
        // step higher (in a hexagonal grid, a lane's offset half a block).
        let hex = s.shape == BlockShape::Hexagon;
        let lane = if hex { w * 3f32.sqrt() * 0.5 } else { w };
        let runs = n / 2 + 1;
        let mut k = 0;
        let mut a = 0i32;
        let mut place = std::collections::HashMap::new();
        for run in 0..runs {
            let dir = if run % 2 == 0 { 1 } else { -1 };
            for i in 0..n {
                let c = Vec2::new(a as f32 * w + if hex { run as f32 * w * 0.5 } else { 0.0 }, run as f32 * lane);
                blocks.push(block(c, k, 0.0));
                place.insert((a, run as i32), k);
                k += 1;
                if i + 1 < n {
                    a += dir;
                }
            }
            // (The next lane's first beside this one's last: in a hexagonal
            // grid, the one up and back.)
            if hex && dir > 0 {
                a -= 1;
            }
        }
        // Beside each other in the next lanes, besides one after another.
        let across: &[(i32, i32)] = if hex { &[(0, 1), (-1, 1)] } else { &[(0, 1)] };
        for (&(a, run), &k) in &place {
            for (da, dr) in across {
                if let Some(&j) = place.get(&(a + da, run + dr)) {
                    lanes.push((k.min(j), k.max(j)));
                }
            }
        }
        lanes.sort_unstable();
    }
    let mut pairs: Vec<(usize, usize)> = (1..blocks.len()).map(|k| (k - 1, k)).collect();
    pairs.extend(lanes.into_iter().filter(|(a, b)| b - a > 1));
    let goal = core.as_ref().map(|_| blocks.len());
    Layout { blocks, pairs, start: Some(0), goal, core }
}

/// One side of a block, from `a` to `b`, between `lo` and `hi`: in bands a
/// step high (every other a shade darker, so the stack reads as blocks),
/// coloured by the way it faces.
#[allow(clippy::too_many_arguments)]
fn side(b: &mut Builder, (p, q): (Vec2, Vec2), (lo, hi): (f32, f32), area: f32, step: f32, base: f32, (cx, cz): (LinearRgba, LinearRgba)) {
    if hi - lo < 1e-4 {
        return;
    }
    let out = outward(p, q, area);
    let colour = mix(cx, cz, out.z * out.z);
    // Band edges at whole steps from the base.
    let first = ((lo - base) / step + 1e-3).floor() as i64;
    let mut y = lo;
    let mut band = first;
    while y < hi - 1e-4 {
        let next = (base + (band + 1) as f32 * step).min(hi);
        let shade = if band % 2 == 0 { 1.0 } else { 0.88 };
        b.poly(Mat::Plain, &[at(p, y), at(q, y), at(q, next), at(p, next)], out, scale(colour, shade), Uv::World, true);
        y = next;
        band += 1;
    }
}

/// What of `[lo, hi]` isn't within `[a, b]`.
fn uncovered((lo, hi): (f32, f32), (a, b): (f32, f32)) -> Vec<(f32, f32)> {
    if b <= lo || a >= hi {
        return vec![(lo, hi)];
    }
    [(lo, a.max(lo)), (b.min(hi), hi)].into_iter().filter(|(x, y)| y - x > 1e-4).collect()
}

/// The blocks (and the core), every face that can be seen.
fn build(b: &mut Builder, l: &Layout, step: f32) {
    let (top, cx, cz) = colours();
    let base = l.blocks.iter().map(|k| k.bottom).fold(f32::MAX, f32::min);
    for k in &l.blocks {
        let area = signed_area(&k.outline);
        let ring: Vec<Vec3> = k.outline.iter().map(|p| at(*p, k.top)).collect();
        b.poly(Mat::Plain, &ring, Vec3::Y, top, Uv::World, true);
        let under: Vec<Vec3> = k.outline.iter().map(|p| at(*p, k.bottom)).collect();
        b.poly(Mat::Plain, &under, Vec3::NEG_Y, scale(mix(cx, cz, 0.5), 0.45), Uv::World, true);
        let m = k.outline.len();
        for e in 0..m {
            let (p, q) = (k.outline[e], k.outline[(e + 1) % m]);
            let hidden = k.beside.get(e).copied().flatten().map(|j| (l.blocks[j].bottom, l.blocks[j].top));
            let showing = match hidden {
                Some(cover) => uncovered((k.bottom, k.top), cover),
                None => vec![(k.bottom, k.top)],
            };
            for span in showing {
                side(b, (p, q), span, area, step, base, (cx, cz));
            }
        }
    }
    if let Some((outline, hi, lo)) = &l.core {
        let area = signed_area(outline);
        b.poly(Mat::Plain, &outline.iter().map(|p| at(*p, *hi)).collect::<Vec<_>>(), Vec3::Y, top, Uv::World, true);
        b.poly(Mat::Plain, &outline.iter().map(|p| at(*p, *lo)).collect::<Vec<_>>(), Vec3::NEG_Y, scale(cx, 0.4), Uv::World, true);
        let m = outline.len();
        for e in 0..m {
            let (p, q) = (outline[e], outline[(e + 1) % m]);
            let out = outward(p, q, area);
            let colour = scale(mix(cx, cz, out.z * out.z), 0.8);
            b.poly(Mat::Plain, &[at(p, *lo), at(q, *lo), at(q, *hi), at(p, *hi)], out, colour, Uv::World, true);
        }
    }
}

/// The nav graph: a node on each block's top (and the core's), and edges
/// between neighbours as the step between them allows.
fn ways(l: &Layout, w: f32) -> NavGraph {
    let mut nav = NavGraph::default();
    for k in &l.blocks {
        nav.add_node(at(k.middle, k.top));
    }
    let join = |nav: &mut NavGraph, a: usize, b: usize| {
        let (ya, yb) = (l.blocks[a].top, l.blocks[b].top);
        let (lo, hi) = if ya <= yb { (a, b) } else { (b, a) };
        // (A shade over, for rounding.)
        let rise = (ya - yb).abs() - 1e-3;
        let (a, b) = (a as u32, b as u32);
        if rise <= WALK {
            nav.add_narrow(a, b, Vec::new(), w);
        } else if rise <= HOP {
            nav.add_jumps(a, b, Vec::new());
            nav.edges.last_mut().unwrap().width = w;
        } else if rise <= crate::enemies::SAFE_DROP {
            nav.add_drop(hi as u32, lo as u32, Vec::new());
        }
    };
    for &(a, b) in &l.pairs {
        join(&mut nav, a, b);
    }
    if let (Some((_, top, _)), Some(last)) = (&l.core, l.blocks.len().checked_sub(1)) {
        let middle = nav.add_node(Vec3::new(0.0, *top, 0.0));
        nav.add_narrow(last as u32, middle, Vec::new(), w);
    }
    nav
}

/// How many triangles [`build`] would make of `l` (without making them).
fn count(l: &Layout, step: f32) -> usize {
    let base = l.blocks.iter().map(|k| k.bottom).fold(f32::MAX, f32::min);
    let bands = |(lo, hi): (f32, f32)| ((hi - base) / step - 1e-3).ceil() as i64 - ((lo - base) / step + 1e-3).floor() as i64;
    let mut tris = 0usize;
    for k in &l.blocks {
        let m = k.outline.len();
        tris += 2 * (m - 2);
        for e in 0..m {
            let hidden = k.beside.get(e).copied().flatten().map(|j| (l.blocks[j].bottom, l.blocks[j].top));
            let showing = hidden.map_or(vec![(k.bottom, k.top)], |cover| uncovered((k.bottom, k.top), cover));
            tris += showing.into_iter().map(|span| 2 * bands(span).max(1) as usize).sum::<usize>();
        }
    }
    tris + l.core.as_ref().map_or(0, |(o, ..)| 4 * o.len())
}

pub fn generate(s: &StairSettings, seed: u64) -> Result<World, String> {
    let s = StairSettings { width: s.width.clamp(0.1, 100.0), step: s.step.clamp(0.05, 100.0), across: s.across.clamp(2, 2000), ..s.clone() };
    let lay = |n: usize| match s.pattern {
        StairPattern::Spiral | StairPattern::Zigzag => flight(&s, n),
        _ => stacks(&s, n, seed),
    };
    // As many across as fit the budget: doubling up from a few till it's
    // too many (so as never to lay out many more than fit: thousands across
    // would be millions of blocks), then the most that do, found by halves.
    let want = s.across as usize;
    let fits = |n: usize| count(&lay(n), s.step) <= BUDGET;
    let (mut fit, mut over) = (2, 2);
    while over < want && fits(over) {
        (fit, over) = (over, (over * 2).min(want));
    }
    let n = if over == want && fits(want) {
        want
    } else {
        while over - fit > 1 {
            let mid = (fit + over) / 2;
            if fits(mid) { fit = mid } else { over = mid }
        }
        fit
    };
    let layout = lay(n);
    let mut b = Builder::default();
    build(&mut b, &layout, s.step);
    let nav = ways(&layout, s.width);
    let tops: Vec<f32> = nav.nodes.iter().map(|p| p.y).collect();
    let lowest = tops.iter().copied().fold(f32::MAX, f32::min);
    let highest = tops.iter().copied().fold(f32::MIN, f32::max);
    // The goal: on the highest (of those, the furthest from where it
    // starts); the start: on the lowest (of those, the furthest from the
    // goal), unless the pattern says.
    let goal = layout.goal.unwrap_or_else(|| {
        let from = layout.start.unwrap_or(0) as u32;
        let (dist, _) = nav.dijkstra(from);
        (0..tops.len()).filter(|k| tops[*k] >= highest - 1e-3).max_by(|a, b| dist[*a].total_cmp(&dist[*b]).then(b.cmp(a))).unwrap_or(0)
    });
    // (Those it can get up from on foot: a way leads up from a low block,
    // but drops don't lead back. With steps higher than a jump, none: then
    // the lowest furthest from the goal.)
    let up = climbs_to(&nav, goal as u32);
    let start = layout.start.unwrap_or_else(|| {
        let (dist, _) = nav.dijkstra(goal as u32);
        let far = |k: usize| (up[k], if up[k] { dist[k] } else { nav.nodes[k].distance(nav.nodes[goal]) });
        let lows = (0..tops.len()).filter(|k| tops[*k] <= lowest + 1e-3);
        lows.max_by(|a, b| {
            let ((ua, da), (ub, db)) = (far(*a), far(*b));
            ua.cmp(&ub).then(da.total_cmp(&db)).then(b.cmp(a))
        })
        .unwrap_or(0)
    });
    if start == goal {
        return Err("No way up these blocks: try more across".into());
    }
    let afoot = if up[start] { "" } else { " · no way up on foot: steps higher than a jump" };
    let count = layout.blocks.len();
    let summary = plural(count, "block", "blocks");
    let shrunk = if n < s.across as usize { format!(" (cut from {} to fit)", s.across) } else { String::new() };
    let details = format!(
        "{} · {}, {} across{shrunk} · {:.1} m {} blocks, {:.2} m steps · {:.0} m from bottom to top{afoot}",
        plural(count, "block", "blocks"),
        s.pattern.name(),
        n,
        s.width,
        s.shape.name().to_lowercase(),
        s.step,
        highest - lowest,
    );
    let mut w = finish(b, nav, start as u32, Some(goal as u32), summary, details);
    w.park = false;
    Ok(w)
}

/// Which of `nav`'s nodes there's a way to `to` from (along its edges,
/// drops only down them).
fn climbs_to(nav: &NavGraph, to: u32) -> Vec<bool> {
    let mut back = vec![Vec::new(); nav.nodes.len()];
    for (from, ways) in nav.adj.iter().enumerate() {
        for &(_, next) in ways {
            back[next as usize].push(from as u32);
        }
    }
    let mut reached = vec![false; nav.nodes.len()];
    reached[to as usize] = true;
    let mut todo = vec![to];
    while let Some(k) = todo.pop() {
        for &from in &back[k as usize] {
            if !reached[from as usize] {
                reached[from as usize] = true;
                todo.push(from);
            }
        }
    }
    reached
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;

    fn every() -> Vec<StairSettings> {
        let mut all = Vec::new();
        for pattern in StairPattern::ALL {
            for shape in BlockShape::ALL {
                all.push(StairSettings { pattern, shape, ..StairSettings::default() });
            }
        }
        all
    }

    #[test]
    fn the_default_is_qberts_pyramid() {
        // Seven rows of a corner stack: 28 blocks, each row a step lower,
        // the start on the bottom row's middle, the goal on the top.
        let w = generate(&StairSettings::default(), 1).unwrap();
        let (start, goal) = (w.nav.nodes[w.start as usize], w.nav.nodes[w.goal as usize]);
        assert_eq!(w.summary, "28 blocks");
        assert!((goal.y - start.y - 6.0).abs() < 1e-4, "{start} {goal}");
        assert_eq!((goal.x, goal.z), (0.0, 0.0));
        assert_eq!((start.x, start.z), (6.0, 6.0));
        // Its faces: the tops pale, the sides facing x and facing z in two
        // deeper blues.
        let colours: std::collections::HashSet<[u32; 3]> =
            w.meshes[Mat::Plain as usize].colors.iter().map(|c| [c[0], c[1], c[2]].map(|v| (v * 1000.0) as u32)).collect();
        assert!(colours.len() >= 5, "{}", colours.len());
        assert!(!w.park);
    }

    #[test]
    fn every_pattern_and_shape_goes_up_from_the_lowest_to_the_highest() {
        for s in every() {
            for seed in 0..3 {
                let w = generate(&s, seed).unwrap_or_else(|e| panic!("{s:?}: {e}"));
                let ys: Vec<f32> = w.nav.nodes.iter().map(|p| p.y).collect();
                let (lo, hi) = ys.iter().fold((f32::MAX, f32::MIN), |(lo, hi), y| (lo.min(*y), hi.max(*y)));
                assert_eq!(ys[w.start as usize], lo, "{s:?}");
                assert_eq!(ys[w.goal as usize], hi, "{s:?}");
                let path = w.nav.path(w.start, w.goal);
                assert!(path.len() >= 2, "{s:?}: no way up");
                // Each edge as the step allows: walked, jumped, or dropped
                // down (one way).
                for e in &w.nav.edges {
                    let rise = (ys[e.a as usize] - ys[e.b as usize]).abs();
                    let one_way = !w.nav.adj[e.b as usize].iter().any(|(_, nb)| *nb == e.a);
                    if one_way {
                        assert!(ys[e.a as usize] > ys[e.b as usize] + HOP && rise <= crate::enemies::SAFE_DROP + 1e-3, "{s:?}: a drop of {rise}");
                    } else {
                        assert_eq!(e.jumps, rise > WALK + 1e-3, "{s:?}: a step of {rise}");
                        assert!(rise <= HOP + 1e-3);
                    }
                }
            }
        }
    }

    #[test]
    fn every_face_faces_open_space_and_none_is_hidden() {
        // Just off each face, outside anything solid: none is built facing
        // into a block, nor against a neighbour that hides it.
        for s in every() {
            let w = generate(&s, 2).unwrap();
            let mut world = CollisionWorld::new(w.collision.clone(), 2.0);
            for t in w.collision.iter().step_by(3) {
                let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize();
                let p = (t[0] + t[1] + t[2]) / 3.0 + n * 0.02;
                assert!(!world.inside_solid(p), "{s:?}: a face at {p} facing {n} is inside");
            }
        }
    }

    #[test]
    fn as_many_across_as_the_budget_allows() {
        for s in every() {
            let big = StairSettings { across: 200, width: 1.0, ..s.clone() };
            let w = generate(&big, 1).unwrap_or_else(|e| panic!("{big:?}: {e}"));
            let tris: usize = w.meshes.iter().map(|m| m.indices.len() / 3).sum();
            assert!(tris <= BUDGET && tris > BUDGET / 20, "{big:?}: {tris}");
        }
        // Tiny blocks and steps, and huge ones, still make a way up.
        for (width, step) in [(0.1, 0.05), (100.0, 1.0), (0.5, 1.1)] {
            let s = StairSettings { width, step, ..StairSettings::default() };
            let w = generate(&s, 1).unwrap();
            assert!(!w.nav.path(w.start, w.goal).is_empty(), "{width} {step}");
        }
        // Steps too high to jump: still a staircase, from the lowest to the
        // highest, but with no way up it on foot (and none of its ways
        // claims a jump that high); the details say so.
        for step in [2.0, 40.0] {
            let w = generate(&StairSettings { step, ..StairSettings::default() }, 1).unwrap_or_else(|e| panic!("{step}: {e}"));
            let ys: Vec<f32> = w.nav.nodes.iter().map(|p| p.y).collect();
            assert!((ys[w.goal as usize] - ys[w.start as usize] - 6.0 * step).abs() < 1e-3, "{step}: {ys:?}");
            assert!(w.nav.path(w.start, w.goal).is_empty() && w.details.contains("no way up on foot"), "{step}: {}", w.details);
            for e in &w.nav.edges {
                let one_way = !w.nav.adj[e.b as usize].iter().any(|(_, nb)| *nb == e.a);
                assert!(one_way || (ys[e.a as usize] - ys[e.b as usize]).abs() <= HOP + 1e-3, "{step}");
            }
        }
        let w = generate(&StairSettings::default(), 1).unwrap();
        assert!(!w.details.contains("on foot"), "{}", w.details);
    }
}
