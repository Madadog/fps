//! A mountain, with a path winding round and round it from its foot to the
//! summit (the start at the foot, the goal on the top).
//!
//! It's a cone, roughened, from 10 m to 10 km high, its foot as wide as the
//! steepness of its flanks makes it, and a flat top where the path comes
//! out. The path is a shelf cut into the flank: a wall up the slope on its
//! inner side (the cut), a drop to the slope on its outer side (the fill).
//! How friendly it is goes from 0 to 1: at 1 it's a road, wide enough to
//! drive (6 m), gentle (8%), smooth, a rail all along its outer edge and
//! lay-bys to pull into; at 0 a metre-wide track of rough steps as steep as
//! walking climbs (or the flank is), no rail, broken by gaps to jump;
//! between, between. It rides out onto the surface as it reaches the top.
//!
//! The mesh is fine along the path and coarse away from it, so a mountain
//! 10 km high (tens of kilometres across, the road about 100 km long) stays
//! inside [`BUDGET`]: the flank between one turn of the path and the next
//! is a band whose rows run along the path, the nearest it as finely as the
//! path's own corners, each further one more coarsely; the foot below the
//! first turn and the top above the last are the same band's ends. Rock,
//! grass and snow by height; trees low down and on the plain round it.
//!
//! The nav graph is the path: nodes along it (jumps across its gaps), and
//! one on the summit.

use std::f32::consts::TAU;

use bevy::color::LinearRgba;
use bevy::math::{Vec2, Vec3};

use super::mesh::{Builder, Mat, TreeKind, Uv, mix, rand, scale, srgb, tree};
use super::noise::fbm;
use super::{NavGraph, World, finish};
use crate::maze::Rng;

#[derive(Clone, Debug, PartialEq)]
pub struct MountainSettings {
    /// From the foot to the summit (m).
    pub height: f32,
    /// How steep its flanks are (rise over run): its foot is as much wider.
    pub steepness: f32,
    /// How friendly its path is, 0 to 1: see the module's notes.
    pub friendliness: f32,
    /// How many trees low down, 0 to 1.
    pub trees: f32,
}

impl Default for MountainSettings {
    fn default() -> Self {
        Self { height: 400.0, steepness: 0.7, friendliness: 1.0, trees: 0.5 }
    }
}

/// The most triangles it's built of.
pub const BUDGET: usize = 1_500_000;
/// The path at its friendliest and least: how wide (m), how steep (rise
/// over run; the least friendly never steeper than the flank).
const WIDE: (f32, f32) = (6.0, 1.0);
const GRADE: (f32, f32) = (0.08, 0.7);
/// Rough steps' rise at the least friendly (m); none from this friendly up.
const STEP: f32 = 0.28;
const SMOOTH: f32 = 0.75;
/// A rail along the outer edge from this friendly up: how high, how thick.
const RAIL: (f32, f32, f32) = (0.5, 1.0, 0.15);
/// Lay-bys from this friendly up: every so far along, so long, so much wider
/// (m).
const LAYBY: (f32, f32, f32, f32) = (0.75, 260.0, 34.0, 4.0);
/// Gaps to jump below this friendly: about every so far (m) at the least
/// friendly, and how long at most.
const GAPS: (f32, f32, f32) = (0.5, 35.0, 1.4);
/// How far apart the path's corners are, smooth (m).
const CORNERS: f32 = 4.0;

/// The mountain's shape: a roughened cone with a flat top.
struct Shape {
    height: f32,
    foot: f32,
    top: f32,
    seed: u32,
    lumps: f32,
}

impl Shape {
    /// How far out the flank is at angle `a` (round from +x to +z), `y` up.
    fn radius(&self, a: f32, y: f32) -> f32 {
        let y = y.clamp(0.0, self.height);
        let cone = self.top + (self.foot - self.top) * (1.0 - y / self.height);
        let p = Vec2::from_angle(a) * cone / self.lumps;
        cone + 0.07 * (cone - self.top) * fbm(p + Vec2::splat(y / self.lumps * 0.7), 3, 0.5, self.seed)
    }

    fn at(&self, a: f32, y: f32) -> Vec3 {
        let r = self.radius(a, y);
        Vec3::new(r * a.cos(), y, r * a.sin())
    }

    /// The flank's slope (rise over run).
    fn slope(&self) -> f32 {
        self.height / (self.foot - self.top)
    }
}

/// A sample along the path: how far round (unwrapped), its middle's height
/// (smooth), the deck's (stepped, if it is), how far its edges are from the
/// axis; whether the stretch from it to the next is a gap; how far out a
/// lay-by takes the outer edge.
#[derive(Clone, Copy, Debug)]
struct Sample {
    a: f32,
    y: f32,
    deck: f32,
    inner: f32,
    outer: f32,
    /// The way's middle (a lay-by aside).
    centre: f32,
    cut: f32,
    fill: f32,
    gap: bool,
}

impl Sample {
    fn way(&self) -> Vec3 {
        Vec3::new(self.a.cos(), 0.0, self.a.sin())
    }
    fn edge(&self, r: f32, y: f32) -> Vec3 {
        self.way() * r + Vec3::Y * y
    }
    /// Where the cut meets the flank above, and the fill below.
    fn cut_top(&self) -> Vec3 {
        self.edge(self.inner, self.y + self.cut)
    }
    fn fill_toe(&self) -> Vec3 {
        self.edge(self.outer, (self.y - self.fill).max(0.0))
    }
}

/// The path from the foot to the top, every `spacing` metres along (rough
/// steps a tread each).
fn path(shape: &Shape, f: f32, spacing: f32, rise: f32, rng: &mut Rng) -> Vec<Sample> {
    let s = shape.slope();
    let width = WIDE.1 + (WIDE.0 - WIDE.1) * f;
    let grade = grade(f, s);
    // (Climbing, it also goes in up the flank: of each metre along, so much
    // goes round; and it's as much wider measured straight out from the
    // axis.)
    let round = (1.0 - (grade / s).powi(2)).max(0.05).sqrt();
    let width = width / round;
    // (It rides out onto the surface over its last third of a turn.)
    let ease = (TAU * shape.top / 3.0 * grade).min(shape.height * 0.3);
    let gaps = f < GAPS.0;
    let gap_len = GAPS.2 * (1.0 - f / GAPS.0).max(0.4);
    let mut out = Vec::new();
    let (mut a, mut y) = (0.0f32, width * 0.5 * s);
    let mut along = 0.0f32;
    let mut next_gap = if gaps { rand(rng, 0.5, 1.5) * GAPS.1 / (1.0 - f / GAPS.0).max(0.2) } else { f32::MAX };
    loop {
        let done = y >= shape.height;
        if done {
            y = shape.height;
        }
        let blend = smoothstep(shape.height - ease, shape.height, y);
        let middle = shape.radius(a, y);
        let inner = middle - width * 0.5 * (1.0 - blend);
        // A lay-by: the outer edge out a while, easing in and out.
        // (Not before the first stretch.)
        let layby = if f >= LAYBY.0 && along >= LAYBY.1 {
            let into = along.rem_euclid(LAYBY.1);
            let ramp = 10.0;
            let span = LAYBY.2;
            LAYBY.3 * (smoothstep(0.0, ramp, into) - smoothstep(span - ramp, span, into)).max(0.0) * (1.0 - blend)
        } else {
            0.0
        };
        let outer = inner + width + layby;
        let cut = (middle - inner) * s;
        let fill = (outer - middle) * s;
        // Rough steps: a tread at a time, each a little more or less, its
        // deck below where the cut meets the flank at this end and above
        // where the fill does at the next.
        let (lo, hi) = ((rise - fill).max(0.0), (cut * 0.9).min(rise));
        let deck = if rise > 0.0 && !out.is_empty() && !done { y + if hi > lo { lo + rand(rng, 0.1, 0.9) * (hi - lo) } else { lo } } else { y };
        let gap = !done && along > 20.0 && along >= next_gap && y < shape.height - ease;
        if gap {
            next_gap = along + gap_len + rand(rng, 0.5, 1.5) * GAPS.1 / (1.0 - f / GAPS.0).max(0.2);
        }
        out.push(Sample { a, y, deck, inner, outer, centre: inner + width * 0.5, cut, fill, gap });
        if done {
            break;
        }
        // On along the flank, so far round as it goes at this radius.
        let step = if gap { gap_len } else { spacing };
        a += step * round / ((inner + outer) * 0.5).max(1.0);
        y += grade * step;
        along += step;
    }
    out
}

/// How steep the path is: gentle at its friendliest, at its least as steep
/// as walking climbs, or as the flank (slope `s`) lets it while going round.
fn grade(f: f32, s: f32) -> f32 {
    GRADE.0 + (GRADE.1.min(s * 0.7) - GRADE.0) * (1.0 - f)
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The flank's colour at `p`: grass low down, rock higher, snow on the top
/// quarter (if it's high enough for any).
fn ground(p: Vec3, height: f32, seed: u32) -> LinearRgba {
    let h = p.y / height.max(1.0);
    let n = fbm(Vec2::new(p.x, p.z) / 60.0, 2, 0.5, seed ^ 7) * 0.08;
    let grass = mix(srgb(0.36, 0.55, 0.25), srgb(0.28, 0.45, 0.2), (n * 6.0 + 0.5).clamp(0.0, 1.0));
    let rock = srgb(0.5, 0.47, 0.44);
    let snow = srgb(0.94, 0.95, 0.98);
    let c = mix(grass, rock, smoothstep(0.3, 0.45, h + n));
    if height >= 60.0 { mix(c, snow, smoothstep(0.72, 0.8, h + n)) } else { c }
}

/// The band between two lines along the mountain (each going round, by how
/// far round), triangles between them as they come: advancing along
/// whichever's next point is less far round. Faces out from the axis (both
/// ways, where a piece stands across the way round).
fn stitch(b: &mut Builder, lower: &[(f32, Vec3)], upper: &[(f32, Vec3)], colour: &dyn Fn(Vec3) -> LinearRgba, solid: bool) {
    if lower.is_empty() || upper.is_empty() {
        return;
    }
    let (mut i, mut j) = (0, 0);
    let tri = |b: &mut Builder, p: [Vec3; 3]| {
        let n = (p[1] - p[0]).cross(p[2] - p[0]);
        if n.length_squared() < 1e-10 {
            return;
        }
        let mid = (p[0] + p[1] + p[2]) / 3.0;
        let out = Vec3::new(mid.x, 0.0, mid.z).normalize_or(Vec3::X) + Vec3::Y * 0.3;
        let colours = p.map(colour);
        b.poly_colors(Mat::Plain, &p, out, &colours, Uv::World, solid);
        // (Standing across the way round, where the band's ends meet: seen
        // from either side.)
        if n.normalize().dot(out.normalize()).abs() < 0.12 {
            b.poly_colors(Mat::Plain, &p, -out, &colours, Uv::World, solid);
        }
    };
    while i + 1 < lower.len() || j + 1 < upper.len() {
        let low_next = lower.get(i + 1).map(|p| p.0);
        let up_next = upper.get(j + 1).map(|p| p.0);
        let take_lower = match (low_next, up_next) {
            (Some(l), Some(u)) => l <= u,
            (Some(_), None) => true,
            _ => false,
        };
        if take_lower {
            tri(b, [lower[i].1, lower[i + 1].1, upper[j].1]);
            i += 1;
        } else {
            tri(b, [lower[i].1, upper[j + 1].1, upper[j].1]);
            j += 1;
        }
    }
}

/// `line`'s height at `a` (round), between its points; at a jump (two
/// points as far round), the first if `before`.
fn height_at(line: &[(f32, Vec3)], a: f32, before: bool) -> f32 {
    let k = if before { line.partition_point(|p| p.0 < a) } else { line.partition_point(|p| p.0 <= a) };
    let k = k.clamp(1, line.len() - 1);
    let (p, q) = (line[k - 1], line[k]);
    let t = if (q.0 - p.0).abs() < 1e-9 { if before { 0.0 } else { 1.0 } } else { ((a - p.0) / (q.0 - p.0)).clamp(0.0, 1.0) };
    p.1.y + (q.1.y - p.1.y) * t
}

/// The rows of the band between `lower` and `upper` (by how far round,
/// both): those nearest each as fine as it (`spacing`), each further one
/// twice as far from it and as coarse; the rows' points on the flank.
fn rows(shape: &Shape, lower: &[(f32, Vec3)], upper: &[(f32, Vec3)], spacing: f32, first: f32) -> Vec<Vec<(f32, Vec3)>> {
    let (a0, a1) = (lower[0].0, lower[lower.len() - 1].0);
    let tallest = (0..=64).map(|k| a0 + (a1 - a0) * k as f32 / 64.0).map(|a| height_at(upper, a, false) - height_at(lower, a, false)).fold(0.0, f32::max);
    let mut offsets = Vec::new();
    let mut d = first;
    while d < tallest * 0.5 {
        offsets.push(d);
        d *= 2.0;
    }
    let m = offsets.len();
    // (Lower rows from below, upper ones from above, then the middle.)
    let mut out: Vec<Vec<(f32, Vec3)>> = vec![lower.to_vec()];
    // Where the band's ends jump (the path's start and end), the rows
    // jump too: a point either side.
    let jumps: Vec<f32> = lower.windows(2).chain(upper.windows(2)).filter(|w| (w[0].0 - w[1].0).abs() < 1e-9).map(|w| w[0].0).collect();
    for row in 0..=2 * m {
        // (Below the middle, the middle, above it.)
        let (k, from_below) = match row {
            r if r < m => (r, true),
            r if r == m => (usize::MAX, true),
            r => (2 * m - r, false),
        };
        let place = |a: f32, before: bool| {
            let (lo, hi) = (height_at(lower, a, before), height_at(upper, a, before));
            let h = (hi - lo).max(0.0);
            let y = if k == usize::MAX {
                lo + h * 0.5
            } else {
                let off = offsets[k].min(h * (k + 1) as f32 / (2 * m + 2) as f32);
                if from_below { lo + off } else { hi - off }
            };
            (y, if k != usize::MAX { offsets[k].min(h * 0.5) } else { h * 0.5 })
        };
        let mut line = Vec::new();
        let mut a = a0;
        while a < a1 {
            let (y, off) = place(a, false);
            line.push((a, shape.at(a, y)));
            // (Coarser the further from the path, and further out.)
            let want = spacing.max(off * 0.6);
            let mut next = a + want / shape.radius(a, y).max(1.0);
            if let Some(&j) = jumps.iter().find(|j| **j > a + 1e-6 && **j < next) {
                let (yb, _) = place(j, true);
                line.push((j, shape.at(j, yb)));
                next = j;
            }
            a = next;
        }
        let (y, _) = place(a1, false);
        line.push((a1, shape.at(a1, y)));
        out.push(line);
    }
    out.push(upper.to_vec());
    out
}

pub fn generate(s: &MountainSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x0304_77A1);
    let height = s.height.clamp(10.0, 10_000.0);
    let steep = s.steepness.clamp(0.25, 2.5);
    let f = s.friendliness.clamp(0.0, 1.0);
    let width = WIDE.1 + (WIDE.0 - WIDE.1) * f;
    // (The flat top at least wide enough for the path to come out on.)
    let run = height / steep;
    let top = (width * 3.0).max(8.0).max(run * 0.008).min(run * 0.6);
    let shape = Shape { height, foot: top + run, top, seed: (seed as u32) ^ 0x5EED, lumps: (run / 3.0).max(20.0) };
    // The path, coarser if it'd be too many triangles.
    let grade = grade(f, shape.slope());
    let length = height / grade;
    let mut rise = if f < SMOOTH { STEP * (1.0 - f / SMOOTH) } else { 0.0 };
    let mut spacing = if rise > 0.0 { (rise / grade).max(0.25) } else { CORNERS.min(length / 100.0).max(0.5) };
    // (About 14 triangles a stretch of path, as many again in the band
    // round it.)
    let most = BUDGET as f32 * 0.85 / 26.0;
    if length / spacing > most {
        spacing = length / most;
        if rise > 0.0 {
            rise = grade * spacing;
        }
    }
    // The path, and the band of flank: from the ground round the foot
    // (under the first turn) and the cut's top along the path, up to the
    // fill's toe one turn up, and the summit's rim over the last turn. If
    // that's more triangles than the budget allows, coarser.
    let (samples, ground_ring, rim, band) = loop {
        let mut rng = Rng::new(seed ^ 0x0304_77A1);
        let samples = path(&shape, f, spacing, rise, &mut rng);
        let last = *samples.last().unwrap();
        let ground_ring: Vec<(f32, Vec3)> = {
            let n = ((TAU * shape.foot / (spacing * 6.0).max(2.0)) as usize).clamp(48, 4096);
            (0..=n).map(|k| -TAU + TAU * k as f32 / n as f32).map(|a| (a, shape.at(a, 0.0))).collect()
        };
        let mut lower = ground_ring.clone();
        lower.extend(samples.iter().map(|p| (p.a, p.cut_top())));
        let mut upper: Vec<(f32, Vec3)> = samples.iter().map(|p| (p.a - TAU, p.fill_toe())).collect();
        let rim_n = ((TAU * shape.top / spacing.max(0.5)) as usize).clamp(24, 2048);
        let rim: Vec<(f32, Vec3)> = (0..=rim_n).map(|k| last.a - TAU + TAU * k as f32 / rim_n as f32).map(|a| (a, shape.at(a, height))).collect();
        upper.extend(rim.iter().copied());
        let band = rows(&shape, &lower, &upper, spacing.max(1.0), (width * shape.slope() * 0.5).max(0.5));
        // (Each row's points in two bands of triangles; trees and the
        // plain besides.)
        let made = 14 * samples.len() + 2 * band.iter().map(Vec::len).sum::<usize>() + 60_000;
        if made <= BUDGET {
            break (samples, ground_ring, rim, band);
        }
        spacing *= made as f32 / (BUDGET as f32 * 0.92);
        if rise > 0.0 {
            rise = grade * spacing;
        }
    };
    let last = *samples.last().unwrap();
    let mut b = Builder::default();
    let colour_seed = shape.seed;
    let flank = |p: Vec3| ground(p, height, colour_seed);
    for w in band.windows(2) {
        stitch(&mut b, &w[0], &w[1], &flank, true);
    }
    // The summit: flat, its rim the band's top.
    let summit = Vec3::new(0.0, height, 0.0);
    for w in rim.windows(2) {
        b.poly_colors(Mat::Plain, &[summit, w[1].1, w[0].1], Vec3::Y, &[flank(summit), flank(w[1].1), flank(w[0].1)], Uv::World, true);
    }
    // The plain round it, out to the haze.
    let sight = (3.0 * (shape.foot + height)).max(1500.0);
    // (Solid a way out from the foot, then only to be seen: the solid
    // world's bounds stay near the mountain.)
    let ring = |r: f32| (0..=64).map(|k| -TAU + TAU * k as f32 / 64.0).map(|a| (a, Vec3::new(r * a.cos(), 0.0, r * a.sin()))).collect::<Vec<_>>();
    let (near, far) = (shape.foot * 1.3 + 100.0, (shape.foot * 1.8 + 200.0).max(sight));
    let grass = srgb(0.38, 0.55, 0.27);
    stitch(&mut b, &ring(near), &ground_ring, &|_| grass, true);
    stitch(&mut b, &ring(far), &ring(near), &|_| grass, false);

    // The path: its deck, the cut on the inside, the fill on the outside,
    // a rail on the fill's edge if it's friendly; steps' risers; at gaps,
    // the flank in its place.
    let road = if f >= SMOOTH { srgb(0.3, 0.3, 0.32) } else { mix(srgb(0.55, 0.47, 0.36), srgb(0.42, 0.42, 0.43), f) };
    let road_mat = if f >= SMOOTH { Mat::Plain } else { Mat::Stone };
    let rock = srgb(0.46, 0.43, 0.4);
    let rail = srgb(0.8, 0.8, 0.78);
    let railed = f >= RAIL.0;
    for (k, w) in samples.windows(2).enumerate() {
        let (p, q) = (w[0], w[1]);
        let (dp, dq) = if rise > 0.0 { (p.deck, p.deck) } else { (p.deck, q.deck) };
        let along = (q.edge(q.inner, 0.0) - p.edge(p.inner, 0.0)).normalize_or(Vec3::Z);
        if p.gap {
            // The flank across the gap, and the shelf's ends either side.
            let mid = |s: &Sample| s.edge((s.inner + s.outer) * 0.5, s.y);
            b.poly_colors(Mat::Plain, &[p.fill_toe(), q.fill_toe(), mid(&q), mid(&p)], p.way(), &[flank(p.fill_toe()); 1], Uv::World, true);
            b.poly_colors(Mat::Plain, &[mid(&p), mid(&q), q.cut_top(), p.cut_top()], p.way(), &[flank(mid(&p)); 1], Uv::World, true);
            for (s, out) in [(p, along), (q, -along)] {
                end(&mut b, &s, s.deck, out, rock, railed.then_some(rail));
            }
            continue;
        }
        let (pi, po, qi, qo) = (p.edge(p.inner, dp), p.edge(p.outer, dp), q.edge(q.inner, dq), q.edge(q.outer, dq));
        b.poly(road_mat, &[pi, qi, qo, po], Vec3::Y, road, Uv::World, true);
        // The cut, up to where the flank goes on; the fill, down to it.
        b.poly(Mat::Stone, &[pi, p.cut_top(), q.cut_top(), qi], p.way(), rock, Uv::World, true);
        b.poly(Mat::Stone, &[po, qo, q.fill_toe(), p.fill_toe()], p.way(), scale(rock, 0.9), Uv::World, true);
        if rise > 0.0 && !q.gap && k + 2 < samples.len() {
            // The riser up to the next tread.
            let (ri, ro) = (q.edge(q.inner, q.deck), q.edge(q.outer, q.deck));
            b.poly(road_mat, &[qi, qo, ro, ri], -along, scale(road, 0.8), Uv::World, true);
        }
        if railed {
            let r = p.way() * RAIL.2;
            let up = Vec3::Y * RAIL.1;
            let (qr, pr) = (q.way() * RAIL.2, r);
            b.poly(Mat::Plain, &[po - pr, qo - qr, qo - qr + up, po - pr + up], -p.way(), rail, Uv::World, true);
            b.poly(Mat::Plain, &[po - pr + up, qo - qr + up, qo + up, po + up], Vec3::Y, rail, Uv::World, true);
            b.poly(Mat::Plain, &[po, po + up, qo + up, qo], p.way(), scale(rail, 0.85), Uv::World, true);
        }
    }
    // The path's ends: where it starts at the foot, and where it comes out
    // on top.
    end(&mut b, &samples[0], samples[0].deck, -(samples[1].edge(samples[1].inner, 0.0) - samples[0].edge(samples[0].inner, 0.0)).normalize_or(Vec3::Z), rock, railed.then_some(rail));
    let pen = samples[samples.len() - 2];
    end(&mut b, &last, last.deck, (last.edge(last.inner, 0.0) - pen.edge(pen.inner, 0.0)).normalize_or(Vec3::Z), rock, None);

    // Trees: on the plain round the foot and low on the flank, not on the
    // path.
    let mut planted = 0;
    let wanted = (s.trees.clamp(0.0, 1.0) * 600.0) as usize;
    let gentle = shape.slope() < 1.0;
    let mut tries = 0;
    while planted < wanted && tries < wanted * 20 {
        tries += 1;
        let a = rand(&mut rng, 0.0, TAU);
        let on_flank = gentle && rng.chance(0.5);
        let spot = if on_flank {
            shape.at(a, rand(&mut rng, 0.0, height * 0.25))
        } else {
            let r = rand(&mut rng, shape.foot * 1.03, shape.foot * 1.3 + 90.0);
            Vec3::new(r * a.cos(), 0.0, r * a.sin())
        };
        // (Clear of the path: well above or below wherever it passes.)
        let near = samples.iter().step_by(4).any(|p| {
            let dir = Vec2::new(spot.x, spot.z).normalize_or(Vec2::X);
            Vec2::from_angle(p.a).dot(dir) > 0.98 && (p.y - spot.y).abs() < width * 2.0 + 6.0
        });
        if near || spot.distance(samples[0].edge(samples[0].outer, 0.0)) < 30.0 {
            continue;
        }
        let kind = if spot.y > height * 0.12 || rng.chance(0.4) { TreeKind::Conifer } else { TreeKind::Round };
        tree(&mut b, spot, rand(&mut rng, 5.0, 9.0), kind, &mut rng);
        planted += 1;
    }

    // The way up: along the path, jumping its gaps, to the summit.
    let mut nav = NavGraph::default();
    let every = ((8.0 / spacing).round() as usize).max(1);
    let mut prev: Option<u32> = None;
    let mut since = 0;
    let mut gap_since = false;
    // (The first a few metres in from where it starts.)
    let first = ((4.0 / spacing).ceil() as usize).min(samples.len() / 4);
    for (k, p) in samples.iter().enumerate().skip(first) {
        let here = p.edge(p.centre, p.deck);
        since += 1;
        let keep = k == first || k + 1 == samples.len() || since >= every || p.gap || samples.get(k.wrapping_sub(1)).is_some_and(|q| q.gap);
        gap_since |= k > 0 && samples[k - 1].gap;
        if !keep {
            continue;
        }
        since = 0;
        let node = nav.add_node(here);
        if let Some(prev) = prev {
            if gap_since {
                nav.add_jumps(prev, node, Vec::new());
                nav.edges.last_mut().unwrap().width = width;
            } else {
                nav.add_narrow(prev, node, Vec::new(), width);
            }
        }
        gap_since = false;
        prev = Some(node);
    }
    let top_node = nav.add_node(summit);
    nav.add_narrow(prev.unwrap(), top_node, Vec::new(), width);

    let summary = format!("{height:.0} m high");
    let path_km = (samples.len() as f32 * spacing) / 1000.0;
    let details = format!(
        "{height:.0} m high, {:.1} km across · the path {:.1} km, {:.0} m wide, {:.0}% up{}{}",
        shape.foot * 2.0 / 1000.0,
        path_km,
        width,
        grade * 100.0,
        if railed { ", railed" } else { "" },
        if rise > 0.0 { ", in steps" } else { "" },
    );
    let mut w = finish(b, nav, 0, Some(top_node), summary, details);
    w.park = width >= 3.5;
    // (From the top, the whole of it and the plain round it.)
    w.sight = Some(sight);
    Ok(w)
}

/// The shelf's end at `s` (deck at `deck`), facing `out` along the path:
/// the fill's end below the deck's outer half, the cut's end above its
/// inner half, and the rail's end.
fn end(b: &mut Builder, s: &Sample, deck: f32, out: Vec3, rock: LinearRgba, rail: Option<LinearRgba>) {
    let mid = s.edge((s.inner + s.outer) * 0.5, s.y);
    let (inner, outer) = (s.edge(s.inner, deck), s.edge(s.outer, deck));
    b.poly(Mat::Stone, &[s.fill_toe(), outer, mid], out, rock, Uv::World, true);
    b.poly(Mat::Stone, &[mid, inner, s.cut_top()], -out, rock, Uv::World, true);
    if let Some(rail) = rail {
        let r = s.way() * RAIL.2;
        let up = Vec3::Y * RAIL.1;
        b.poly(Mat::Plain, &[outer - r, outer, outer + up, outer - r + up], out, rail, Uv::World, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;

    #[test]
    fn the_path_winds_from_the_foot_to_the_summit() {
        for f in [1.0, 0.6, 0.3, 0.0] {
            for seed in 0..3 {
                let s = MountainSettings { friendliness: f, ..MountainSettings::default() };
                let w = generate(&s, seed).unwrap();
                let (start, goal) = (w.nav.nodes[w.start as usize], w.nav.nodes[w.goal as usize]);
                assert!(start.y < 5.0 && (goal.y - s.height).abs() < 1e-3, "{f}: {start} {goal}");
                let path = w.nav.path(w.start, w.goal);
                assert!(path.len() > 20, "{f}");
                // Round and round, more than once.
                let turned: f32 = path[..path.len() - 1].windows(2).map(|p| {
                    let (a, b) = (w.nav.nodes[p[0] as usize], w.nav.nodes[p[1] as usize]);
                    Vec2::new(a.x, a.z).angle_to(Vec2::new(b.x, b.z))
                }).sum();
                // (A steep one goes nearly straight up.)
                assert!(turned.abs() > if f >= 0.5 { TAU } else { 2.0 }, "{f}: turned {turned}");
                // Jumps only where it's broken (not friendly).
                assert_eq!(w.nav.edges.iter().any(|e| e.jumps), f < GAPS.0, "{f}");
                assert_eq!(w.park, f >= 0.5);
            }
        }
    }

    #[test]
    fn the_friendly_road_is_wide_gentle_and_railed() {
        let w = generate(&MountainSettings::default(), 1).unwrap();
        assert!(w.details.contains("6 m wide, 8% up, railed"), "{}", w.details);
        // Each stretch of the way up no steeper than about 8%.
        for e in &w.nav.edges {
            let (a, b) = (w.nav.nodes[e.a as usize], w.nav.nodes[e.b as usize]);
            let run = Vec2::new(a.x - b.x, a.z - b.z).length();
            if b.y < 399.0 {
                assert!((b.y - a.y).abs() <= run * 0.1 + 0.05, "{a} {b}");
            }
        }
        let rough = generate(&MountainSettings { friendliness: 0.0, ..MountainSettings::default() }, 1).unwrap();
        assert!(rough.details.contains("1 m wide") && rough.details.contains("in steps") && !rough.details.contains("railed"), "{}", rough.details);
    }

    #[test]
    fn walking_up_the_road_stays_on_it() {
        // A body walked along the way up (steering at each next node) gets a
        // good way up without falling off.
        use crate::player::{MoveInput, Player, step};
        let s = MountainSettings { height: 60.0, ..MountainSettings::default() };
        let w = generate(&s, 2).unwrap();
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        let settings = crate::PlayerSettings::default();
        let path = w.nav.path(w.start, w.goal);
        let mut p = Player::default();
        let first = w.nav.nodes[path[0] as usize];
        p.place(first + Vec3::Y * 1.0, Vec3::NEG_Z);
        let mut next = 1;
        for _ in 0..60 * 120 {
            let Some(&k) = path.get(next) else { break };
            let target = w.nav.nodes[k as usize];
            let to = Vec3::new(target.x - p.pos.x, 0.0, target.z - p.pos.z);
            if to.length() < 1.5 {
                next += 1;
                continue;
            }
            p.yaw = (-to.x).atan2(-to.z);
            step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::new(0.0, 1.0), ..MoveInput::default() }, 1.0 / 60.0);
            assert!(p.pos.y > -2.0, "fell off at {}", p.pos);
        }
        assert!(p.pos.y > s.height * 0.5, "only got to {}", p.pos);
    }

    #[test]
    fn every_face_faces_out_of_the_mountain() {
        for f in [1.0, 0.0] {
            // (No trees: their trunks are sunk into the ground.)
            let w = generate(&MountainSettings { height: 120.0, friendliness: f, trees: 0.0, ..MountainSettings::default() }, 3).unwrap();
            let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
            let mut inside = 0;
            let tested = w.collision.len() / 5;
            for t in w.collision.iter().step_by(5) {
                let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
                let mid = (t[0] + t[1] + t[2]) / 3.0;
                // (Not the slivers standing across the way round where the
                // band's ends meet: they're built facing both ways.)
                let round = Vec3::new(mid.x, 0.0, mid.z).normalize_or(Vec3::X);
                if n.dot(round).abs() < 0.15 && n.y.abs() < 0.15 {
                    continue;
                }
                if world.inside_solid(mid + n * 0.03) {
                    inside += 1;
                }
            }
            assert!(inside * 400 < tested, "{f}: {inside} of {tested} face in");
        }
    }

    #[test]
    #[ignore]
    fn how_long_walking_on_ten_kilometres_takes() {
        // A body walking up the road at the foot of the highest mountain.
        use crate::player::{MoveInput, Player, step};
        let t = std::time::Instant::now();
        let w = generate(&MountainSettings { height: 10_000.0, ..MountainSettings::default() }, 1).unwrap();
        eprintln!("made in {:.0} ms, {} triangles, cell {:.0} m", t.elapsed().as_secs_f64() * 1000.0, w.collision.len(), w.cell);
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        let settings = crate::PlayerSettings::default();
        let mut p = Player::default();
        let at = w.nav.nodes[w.start as usize];
        p.place(at + Vec3::Y, Vec3::Z);
        let t = std::time::Instant::now();
        for _ in 0..600 {
            step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::new(0.0, 1.0), ..MoveInput::default() }, 1.0 / 60.0);
        }
        eprintln!("a step: {:.1} µs; from {at} got to {}", t.elapsed().as_secs_f64() * 1e6 / 600.0, p.pos);
    }

    #[test]
    fn ten_kilometres_high_stays_inside_the_budget() {
        for f in [1.0, 0.0, 0.6] {
            let s = MountainSettings { height: 10_000.0, friendliness: f, steepness: 0.6, ..MountainSettings::default() };
            let w = generate(&s, 1).unwrap();
            let tris: usize = w.meshes.iter().map(|m| m.indices.len() / 3).sum();
            let across = (w.max - w.min).x;
            assert!(tris <= BUDGET && across > 20_000.0, "{f}: {tris} triangles, {across} m across");
            // (Seen from the top out to the plain's far edge.)
            assert!(w.sight.unwrap() > across * 0.5 + w.max.y, "{:?} {across}", w.sight);
            if f == 1.0 {
                assert!(w.details.contains("the path 1") || w.details.contains("km"), "{}", w.details);
            }
        }
        // And ten metres high, still a way up.
        let w = generate(&MountainSettings { height: 10.0, ..MountainSettings::default() }, 1).unwrap();
        assert!(!w.nav.path(w.start, w.goal).is_empty());
    }
}

