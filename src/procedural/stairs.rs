//! A staircase of blocks in the sky. By default Q*bert's pyramid: a corner
//! stack of cubes, each row one step lower than the one behind it, their
//! tops in one colour and the two ways their sides face in two others.
//!
//! The blocks are square, hexagonal or round, as wide as the settings say
//! and each step as high, laid out in one of a few patterns: the corner
//! stack; a full pyramid; a bowl (a pyramid upside down: the lowest in the
//! middle); a spiral of blocks round a round core, up to its top; a
//! stairwell, a flight up each glass wall of a square shaft and round
//! again, the well open down the middle; a zigzag flight, back and forth; or random
//! terraces. A pyramid's or a bowl's square blocks can be staggered:
//! stepped as the corner stack's are, each a step from each beside it, in
//! rings diagonally round the middle. The stacks reach down to one step
//! below the lowest; the spiral's, the stairwell's and the zigzag's blocks
//! hang in the air, a step thick. Only faces that can be seen are built:
//! where one stack stands against another, the side it hides isn't. As wide
//! as asked for (and, where the pattern doesn't make its height of its
//! width, as high), unless that's more triangles than [`BUDGET`]: then
//! smaller.
//!
//! It floats: off the edge is a fall, and a respawn. The start's on the
//! lowest block, the goal on the highest (reversed, the other way round).
//! The nav graph has a node on each block's top: plain edges to a neighbour
//! that can be walked up to, jump edges to one that can be jumped up to,
//! and one-way drops down to one within the safe drop. Steps higher than a
//! jump are built all the same, but leave no way up on foot (it's a climb
//! for the grapple, a blink or a rocket), and the details say so (reversed,
//! where they're higher than a safe drop: no way down).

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
    Stairwell,
    Zigzag,
    Terraces,
}

impl StairPattern {
    pub const ALL: [StairPattern; 7] = [
        StairPattern::Corner,
        StairPattern::Pyramid,
        StairPattern::Bowl,
        StairPattern::Spiral,
        StairPattern::Stairwell,
        StairPattern::Zigzag,
        StairPattern::Terraces,
    ];

    pub fn name(self) -> &'static str {
        match self {
            StairPattern::Corner => "Corner stack",
            StairPattern::Pyramid => "Pyramid",
            StairPattern::Bowl => "Bowl",
            StairPattern::Spiral => "Spiral round a core",
            StairPattern::Stairwell => "Stairwell",
            StairPattern::Zigzag => "Zigzag flight",
            StairPattern::Terraces => "Random terraces",
        }
    }

    /// Whether how high it goes is set apart from how wide it is (else its
    /// width makes its height: a pyramid's as high as it's wide allows).
    pub fn sets_height(self) -> bool {
        matches!(self, StairPattern::Spiral | StairPattern::Stairwell | StairPattern::Zigzag | StairPattern::Terraces)
    }

    /// Whether its square blocks can be staggered, stepped as the corner
    /// stack's are.
    pub fn staggers(self) -> bool {
        matches!(self, StairPattern::Pyramid | StairPattern::Bowl)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StairSettings {
    /// How wide each block is, and how much higher each step is (m).
    pub width: f32,
    pub step: f32,
    pub shape: BlockShape,
    /// Square blocks staggered, where the pattern can be (see
    /// [`StairPattern::staggers`]).
    pub staggered: bool,
    pub pattern: StairPattern,
    /// Blocks across (the zigzag's runs are so long, the stairwell's sides;
    /// the spiral's that wide).
    pub across: u32,
    /// Steps up from the lowest to the highest, where the pattern doesn't
    /// make it of its width (see [`StairPattern::sets_height`]): the
    /// spiral's, the stairwell's and the zigzag's; the terraces' at most.
    pub high: u32,
    /// The start on the highest, the goal on the lowest.
    pub reverse: bool,
}

impl Default for StairSettings {
    fn default() -> Self {
        Self {
            width: 2.0,
            step: 1.0,
            shape: BlockShape::Square,
            staggered: false,
            pattern: StairPattern::Corner,
            across: 7,
            high: 24,
            reverse: false,
        }
    }
}

impl StairSettings {
    /// Whether its blocks are staggered (only square ones, and only where
    /// the pattern can be).
    fn stagger(&self) -> bool {
        self.staggered && self.shape == BlockShape::Square && self.pattern.staggers()
    }
}

/// The most triangles it's built of: past that, fewer blocks across (and
/// fewer steps up).
pub const BUDGET: usize = 1_000_000;
/// Steps no higher than this are walked up (as the body steps up); up to
/// this, jumped (a jump goes 1.2 m). Higher, there's no way up them on
/// foot.
const WALK: f32 = 0.3;
const HOP: f32 = 1.1;
/// Room over the spiral's and the stairwell's blocks under the turn above.
const HEADROOM: f32 = 2.4;
/// How far the stairwell's walls stand over its top block (m).
const PARAPET: f32 = 1.2;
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
    shaft: Option<Shaft>,
}

/// The stairwell's walls: squares inside and outside (the same way round),
/// from `bottom` to `top`, in bands a turn of the flights high.
struct Shaft {
    inside: Vec<Vec2>,
    outside: Vec<Vec2>,
    top: f32,
    bottom: f32,
    storey: f32,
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

/// Stacks in a grid, `n` across, of heights the pattern gives (in steps;
/// the terraces' up to `high`).
fn stacks(s: &StairSettings, n: usize, high: usize, seed: u64) -> Layout {
    let (w, step) = (s.width, s.step);
    let hex = s.shape == BlockShape::Hexagon;
    let stagger = s.stagger();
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
            // (Staggered, a diamond: how far each is from the middle, along
            // and across, in half blocks; the ring a block in is a step up.)
            let tip = 2 * (n as i32 / 2);
            for b in lo..=hi {
                for a in lo..=hi {
                    // Rings in from the edge.
                    let ring = if hex {
                        if hex_dist(a, b) > r {
                            continue;
                        }
                        r - hex_dist(a, b)
                    } else if stagger {
                        let out = (2 * a - (n as i32 - 1)).abs() + (2 * b - (n as i32 - 1)).abs();
                        if out > tip {
                            continue;
                        }
                        (tip - out) / 2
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
                let tall = high.max(1) as f32;
                let feature = (n as f32 / 2.5).max(2.0);
                let raw: Vec<f32> = cells.iter().map(|((a, b), _)| fbm(middle(*a, *b) / (w * feature), 4, 0.5, nseed)).collect();
                let (min, max) = raw.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
                for (c, v) in cells.iter_mut().zip(&raw) {
                    c.1 = ((v - min) / (max - min).max(1e-6) * tall).round() as i32;
                }
                // (Each as low as the least, of any, of its height and how
                // many steps it is from this one: the lowest first, a pile
                // for each height, each lowering those beside it.)
                let index: std::collections::HashMap<(i32, i32), usize> = cells.iter().enumerate().map(|(k, (ab, _))| (*ab, k)).collect();
                let mut piles: Vec<Vec<usize>> = vec![Vec::new(); tall as usize + 2];
                for (k, (_, h)) in cells.iter().enumerate() {
                    piles[*h as usize].push(k);
                }
                for h in 0..piles.len() - 1 {
                    while let Some(k) = piles[h].pop() {
                        if cells[k].1 as usize != h {
                            continue;
                        }
                        let (a, b) = cells[k].0;
                        for (da, db) in around {
                            if let Some(&j) = index.get(&(a + da, b + db))
                                && cells[j].1 > h as i32 + 1
                            {
                                cells[j].1 = h as i32 + 1;
                                piles[h + 1].push(j);
                            }
                        }
                    }
                }
            }
        }
        StairPattern::Spiral | StairPattern::Stairwell | StairPattern::Zigzag => unreachable!("not stacks"),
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
    Layout { blocks, pairs, start, goal: None, core: None, shaft: None }
}

/// Blocks hanging in the air one after another, each a step higher, `high`
/// steps up: a spiral round a core, a stairwell, or a zigzag flight.
fn flight(s: &StairSettings, n: usize, high: usize) -> Layout {
    let (w, step) = (s.width, s.step);
    let hex = s.shape == BlockShape::Hexagon;
    let mut blocks = Vec::new();
    let mut core = None;
    let mut shaft = None;
    let mut lanes = Vec::new();
    let block = |c: Vec2, k: usize, turn: f32| {
        let top = k as f32 * step;
        Block { middle: c, outline: outline(s.shape, c, w, turn), top, bottom: top - step, beside: Vec::new() }
    };
    // Going round, so many to a turn at least that there's room over each
    // under the turn above.
    let least = (HEADROOM / step).ceil() as usize + 1;
    match s.pattern {
        StairPattern::Spiral => {
            // Round a core, as wide as asked.
            let tau = std::f32::consts::TAU;
            let per_turn = ((tau * (n as f32 - 1.0).max(1.0) * 0.5).round() as usize).max(least.max(6));
            let radius = per_turn as f32 * w / tau;
            for k in 0..=high {
                let angle = tau * k as f32 / per_turn as f32;
                blocks.push(block(Vec2::from_angle(angle) * radius, k, angle));
            }
            core = Some((ngon(Vec2::ZERO, radius - w * 0.5, per_turn.max(ROUND), 0.0), high as f32 * step, -step));
        }
        StairPattern::Stairwell => {
            // A flight up each side of a square, along +x, +z, -x and -z,
            // each from the corner the one before ends on (a side longer
            // than asked where the steps are too low to leave room under the
            // turn above); hexagons turned flat side to flat side along it.
            let side = (n - 1).max(least.div_ceil(4));
            let half = side as f32 * 0.5;
            for k in 0..=high {
                let i = (k % side) as f32;
                let (c, along_z) = match (k / side) % 4 {
                    0 => (Vec2::new(i - half, -half), false),
                    1 => (Vec2::new(half, i - half), true),
                    2 => (Vec2::new(half - i, half), false),
                    _ => (Vec2::new(-half, half - i), true),
                };
                let turn = if hex && along_z { std::f32::consts::FRAC_PI_2 } else { 0.0 };
                blocks.push(block(c * w, k, turn));
            }
            // Walls round them a shade out, from the bottom to over the top:
            // off the flights, the only way is down the well.
            let reach = blocks.iter().flat_map(|k| &k.outline).fold(0.0f32, |m, p| m.max(p.x.abs()).max(p.y.abs()));
            let inside = reach + (w * 0.025).clamp(0.005, 0.05);
            let square = |r: f32| ngon(Vec2::ZERO, r * std::f32::consts::SQRT_2, 4, std::f32::consts::FRAC_PI_4);
            let (top, bottom, storey) = (high as f32 * step + PARAPET, -step, 4.0 * side as f32 * step);
            shaft = Some(Shaft { inside: square(inside), outside: square(inside + w * 0.25), top, bottom, storey });
        }
        _ => {
            // Runs back and forth, each in the next lane over (in a hexagonal
            // grid, a lane's offset half a block).
            let lane = if hex { w * 3f32.sqrt() * 0.5 } else { w };
            let mut a = 0i32;
            let mut place = std::collections::HashMap::new();
            for k in 0..=high {
                let (run, i) = (k / n, k % n);
                if i > 0 {
                    a += if run % 2 == 0 { 1 } else { -1 };
                } else if hex && run % 2 == 1 {
                    // (The next lane's first beside the last one's last: in
                    // a hexagonal grid, after a run along +x, the one up and
                    // back.)
                    a -= 1;
                }
                let c = Vec2::new(a as f32 * w + if hex { run as f32 * w * 0.5 } else { 0.0 }, run as f32 * lane);
                blocks.push(block(c, k, 0.0));
                place.insert((a, run as i32), k);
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
    }
    let mut pairs: Vec<(usize, usize)> = (1..blocks.len()).map(|k| (k - 1, k)).collect();
    pairs.extend(lanes.into_iter().filter(|(a, b)| b - a > 1));
    let goal = core.as_ref().map(|_| blocks.len());
    Layout { blocks, pairs, start: Some(0), goal, core, shaft }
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
    if let Some(s) = &l.shaft {
        // Each wall: its top and bottom, and its faces out and in, of glass
        // (so the sun gets into the well and there's a view out), a pane a
        // turn of the flights high.
        let area = signed_area(&s.outside);
        let m = s.inside.len();
        let pane = srgb(0.85, 0.85, 1.0);
        for e in 0..m {
            let f = (e + 1) % m;
            let ring = [s.inside[e], s.inside[f], s.outside[f], s.outside[e]];
            b.poly(Mat::Plain, &ring.map(|p| at(p, s.top)), Vec3::Y, top, Uv::World, true);
            b.poly(Mat::Plain, &ring.map(|p| at(p, s.bottom)), Vec3::NEG_Y, scale(cx, 0.4), Uv::World, true);
            let out = outward(s.outside[e], s.outside[f], area);
            for ((p, q), way) in [((s.outside[e], s.outside[f]), out), ((s.inside[e], s.inside[f]), -out)] {
                b.poly(Mat::Glass, &[at(p, s.bottom), at(q, s.bottom), at(q, s.top), at(p, s.top)], way, pane, Uv::World, true);
            }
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
    let walls = l.shaft.as_ref().map_or(0, |s| s.inside.len() * (4 + 4 * ((s.top - s.bottom) / s.storey).ceil() as usize));
    tris + l.core.as_ref().map_or(0, |(o, ..)| 4 * o.len()) + walls
}

pub fn generate(s: &StairSettings, seed: u64) -> Result<World, String> {
    let s = StairSettings {
        width: s.width.clamp(0.1, 100.0),
        step: s.step.clamp(0.05, 100.0),
        across: s.across.clamp(2, 2000),
        high: s.high.clamp(1, 10_000),
        ..s.clone()
    };
    let tall = s.pattern.sets_height();
    let lay = |(n, high): (usize, usize)| match s.pattern {
        StairPattern::Spiral | StairPattern::Stairwell | StairPattern::Zigzag => flight(&s, n, high),
        _ => stacks(&s, n, high, seed),
    };
    // As big as fits the budget (as wide as asked and as high, both cut
    // alike): doubling up from a few across till it's too many (so as never
    // to lay out many more than fit: thousands across would be millions of
    // blocks), then the most that do, found by halves, down to a block.
    let want = (s.across as usize, if tall { s.high as usize } else { 1 });
    let size = |f: f32| (((want.0 as f32 * f).round() as usize).clamp(2, want.0), ((want.1 as f32 * f).round() as usize).clamp(1, want.1));
    let fits = |f: f32| count(&lay(size(f)), s.step) <= BUDGET;
    let most = want.0.max(want.1) as f32;
    let (mut fit, mut over) = (0.0, (4.0 / most).min(1.0));
    while fits(over) {
        fit = over;
        if over >= 1.0 {
            break;
        }
        over = (over * 2.0).min(1.0);
    }
    while fit < 1.0 && (over - fit) * most > 0.5 {
        let mid = (fit + over) * 0.5;
        if fits(mid) { fit = mid } else { over = mid }
    }
    let (n, high) = size(fit);
    let layout = lay((n, high));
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
    // Reversed, from the top down.
    let (start, goal) = if s.reverse { (goal, start) } else { (start, goal) };
    let afoot = match (climbs_to(&nav, goal as u32)[start], s.reverse) {
        (true, _) => "",
        (false, false) => " · no way up on foot: steps higher than a jump",
        (false, true) => " · no way down on foot: steps higher than a safe drop",
    };
    let count = layout.blocks.len();
    let summary = plural(count, "block", "blocks");
    let measure = |(n, high): (usize, usize)| if tall { format!("{n} across, {high} steps up") } else { format!("{n} across") };
    let shrunk = if (n, high) != want { format!(" (cut from {} to fit)", measure(want)) } else { String::new() };
    let shape = if s.stagger() { "square (staggered)".to_string() } else { s.shape.name().to_lowercase() };
    let way = if s.reverse { "from top to bottom" } else { "from bottom to top" };
    let details = format!(
        "{} · {}, {}{shrunk} · {:.1} m {shape} blocks, {:.2} m steps · {:.0} m {way}{afoot}",
        plural(count, "block", "blocks"),
        s.pattern.name(),
        measure((n, high)),
        s.width,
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
            if pattern.staggers() {
                all.push(StairSettings { pattern, staggered: true, ..StairSettings::default() });
            }
        }
        all
    }

    fn heights(w: &World) -> (Vec<f32>, f32, f32) {
        let ys: Vec<f32> = w.nav.nodes.iter().map(|p| p.y).collect();
        let (lo, hi) = ys.iter().fold((f32::MAX, f32::MIN), |(lo, hi), y| (lo.min(*y), hi.max(*y)));
        (ys, lo, hi)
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
            let big = StairSettings { across: 200, high: 10_000, width: 1.0, ..s.clone() };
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
        // Too big, both cut alike.
        let s = StairSettings { pattern: StairPattern::Terraces, across: 2000, high: 2000, ..StairSettings::default() };
        let w = generate(&s, 1).unwrap();
        assert!(w.details.contains("(cut from 2000 across, 2000 steps up to fit)"), "{}", w.details);
    }

    #[test]
    fn reversed_it_starts_on_the_highest_and_ends_on_the_lowest() {
        for s in every() {
            let s = StairSettings { reverse: true, ..s };
            let w = generate(&s, 1).unwrap_or_else(|e| panic!("{s:?}: {e}"));
            let (ys, lo, hi) = heights(&w);
            assert_eq!((ys[w.start as usize], ys[w.goal as usize]), (hi, lo), "{s:?}");
            assert!(w.nav.path(w.start, w.goal).len() >= 2, "{s:?}: no way down");
            assert!(w.details.contains("from top to bottom") && !w.details.contains("on foot"), "{s:?}: {}", w.details);
        }
        // Steps too high to jump up can still be dropped down, if not too
        // far; higher, there's no way down on foot either.
        for (step, afoot) in [(2.0, true), (40.0, false)] {
            let w = generate(&StairSettings { step, reverse: true, ..StairSettings::default() }, 1).unwrap();
            assert_eq!(!w.nav.path(w.start, w.goal).is_empty(), afoot, "{step}");
            assert_eq!(w.details.contains("no way down on foot"), !afoot, "{step}: {}", w.details);
        }
    }

    #[test]
    fn staggered_blocks_step_as_the_corner_stack_does() {
        // Seven across: a diamond of 25 blocks three steps high, each a step
        // from each beside it (diagonally, level), the highest in the middle
        // (the bowl's, the lowest).
        for pattern in [StairPattern::Pyramid, StairPattern::Bowl] {
            let w = generate(&StairSettings { pattern, staggered: true, ..StairSettings::default() }, 1).unwrap();
            let (ys, lo, hi) = heights(&w);
            assert_eq!(w.summary, "25 blocks");
            assert_eq!(hi - lo, 3.0);
            for e in &w.nav.edges {
                assert!(e.jumps && (ys[e.a as usize] - ys[e.b as usize]).abs() == 1.0, "{pattern:?}");
            }
            let middle = w.nav.nodes.iter().position(|p| (p.x, p.z) == (6.0, 6.0)).unwrap();
            assert_eq!(ys[middle], if pattern == StairPattern::Pyramid { hi } else { lo });
            assert!(w.details.contains("square (staggered) blocks"), "{}", w.details);
            // Even across, a flat top (or bottom) of four.
            let w = generate(&StairSettings { pattern, staggered: true, across: 8, ..StairSettings::default() }, 1).unwrap();
            let (ys, lo, hi) = heights(&w);
            assert_eq!(ys.iter().filter(|y| **y == if pattern == StairPattern::Pyramid { hi } else { lo }).count(), 4, "{pattern:?}");
        }
        // Only a pyramid's or a bowl's, and only square blocks.
        for (pattern, shape) in [(StairPattern::Terraces, BlockShape::Square), (StairPattern::Pyramid, BlockShape::Hexagon)] {
            let s = StairSettings { pattern, shape, ..StairSettings::default() };
            let (plain, staggered) = (generate(&s, 1).unwrap(), generate(&StairSettings { staggered: true, ..s }, 1).unwrap());
            assert_eq!((plain.nav.nodes, plain.details), (staggered.nav.nodes, staggered.details));
        }
    }

    #[test]
    fn its_height_is_set_apart_from_its_width_where_the_pattern_allows() {
        for pattern in StairPattern::ALL {
            let at = |high: u32| generate(&StairSettings { pattern, high, ..StairSettings::default() }, 1).unwrap();
            let (low, tall) = (at(3), at(40));
            let rise = |w: &World| heights(w).2 - heights(w).1;
            match pattern {
                // The terraces' hills at most so high (no higher than they can
                // be, a step from one to the next).
                StairPattern::Terraces => assert!(rise(&low) <= 3.0 && rise(&tall) > rise(&low), "{} {}", rise(&low), rise(&tall)),
                _ if pattern.sets_height() => {
                    assert_eq!((rise(&low), rise(&tall)), (3.0, 40.0), "{pattern:?}");
                    assert!(tall.details.contains("7 across, 40 steps up"), "{}", tall.details);
                }
                _ => assert_eq!((low.nav.nodes, low.details), (tall.nav.nodes, tall.details), "{pattern:?}"),
            }
        }
    }

    #[test]
    fn the_stairwell_climbs_round_an_open_well_inside_walls() {
        for shape in BlockShape::ALL {
            for step in [0.05, 0.3, 1.0] {
                let s = StairSettings { pattern: StairPattern::Stairwell, shape, step, high: 120, ..StairSettings::default() };
                let w = generate(&s, 1).unwrap();
                let mut world = CollisionWorld::new(w.collision.clone(), 2.0);
                // Nothing over the middle, all the way down.
                let over_middle = |t: &[Vec3; 3]| {
                    let [a, b, c] = t.map(|p| Vec2::new(p.x, p.z));
                    let turns = [(a, b), (b, c), (c, a)].map(|(p, q)| (q - p).perp_dot(-p));
                    turns.iter().all(|v| *v > 0.0) || turns.iter().all(|v| *v < 0.0)
                };
                assert!(!w.collision.iter().any(over_middle), "{shape:?} {step}");
                for p in &w.nav.nodes {
                    // A wall beyond each block (outwards from the middle).
                    let out = if p.x.abs() >= p.z.abs() { Vec3::X * p.x.signum() } else { Vec3::Z * p.z.signum() };
                    assert!(world.inside_solid(*p + Vec3::Y + out * s.width * 0.675), "{shape:?} {step}: no wall beyond {p}");
                }
            }
        }
    }

    #[test]
    fn going_round_there_is_room_over_each_block_under_the_turn_above() {
        for pattern in [StairPattern::Spiral, StairPattern::Stairwell] {
            for step in [0.05, 0.3, 1.0, 2.0] {
                let s = StairSettings { pattern, step, high: (12.0 / step) as u32, ..StairSettings::default() };
                let w = generate(&s, 1).unwrap();
                let mut world = CollisionWorld::new(w.collision.clone(), 2.0);
                for p in &w.nav.nodes {
                    for k in 1..(HEADROOM * 10.0) as usize {
                        let over = *p + Vec3::Y * (k as f32 * 0.1 - 0.05);
                        assert!(!world.inside_solid(over), "{pattern:?} {step}: no room at {over}");
                    }
                }
            }
        }
    }
}
