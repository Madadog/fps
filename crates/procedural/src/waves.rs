//! Waves: a flat world whose floor rolls. Its heights are a few trains of
//! sine waves running across it (each its own way, as long and as fast as
//! the settings say, the first the biggest), so solid ground rises in
//! crests and falls into troughs as they pass; with the "dynamic" switch
//! off it holds still in the shape it has at time zero.
//!
//! The floor is a regular grid (only its heights change) whose triangles
//! come first in the world's collision; it's drawn and moved by
//! the game's `swell`, which also has the collision world and the props'
//! simulation follow it. Off its edge is a fall. The nav graph is a grid
//! of nodes at its mean height.

use std::f32::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::mesh::{Builder, rand, srgb};
use super::{NavGraph, World, finish};
use crate::maze::Rng;

#[derive(Clone, Debug, PartialEq)]
pub struct WaveSettings {
    /// The biggest train's height from the middle to a crest (m), its
    /// length crest to crest (m), how fast it runs (m/s); how many trains.
    pub amplitude: f32,
    pub wavelength: f32,
    pub speed: f32,
    pub trains: u32,
    /// How far across the floor is, and how far apart its points are (m).
    pub extent: f32,
    pub cell: f32,
    /// It moves (else it holds still as it is at time zero).
    pub dynamic: bool,
}

impl Default for WaveSettings {
    fn default() -> Self {
        Self { amplitude: 1.5, wavelength: 30.0, speed: 4.0, trains: 3, extent: 240.0, cell: 2.0, dynamic: true }
    }
}

/// The most points across the floor each way (so it can be moved every
/// frame).
const MOST: usize = 401;

/// A train of waves: which way it runs, how long and high its waves are,
/// how fast they go, where it starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Train {
    pub way: Vec2,
    pub length: f32,
    pub amplitude: f32,
    pub speed: f32,
    pub phase: f32,
}

/// A floor that moves: its grid's first corner (x, z), how far apart its
/// points are and how many each way (x, then z), the trains that move it,
/// whether they do; its triangles are the first so many of the world's
/// collision, two to a square of the grid. And the time it's at now (the
/// simulation's, kept by the game's `swell`), for whatever's put down on it
/// to be put on it as it is.
#[derive(Clone, Debug)]
pub struct Floor {
    pub origin: Vec2,
    pub cell: f32,
    pub size: (usize, usize),
    pub trains: Vec<Train>,
    pub dynamic: bool,
    pub colour: LinearRgba,
    time: Arc<AtomicU32>,
}

impl Floor {
    /// The time it's at now.
    pub fn now(&self) -> f32 {
        f32::from_bits(self.time.load(Ordering::Relaxed))
    }

    pub fn set_now(&self, t: f32) {
        self.time.store(t.to_bits(), Ordering::Relaxed);
    }

    /// How high it is at `p` now.
    pub fn height_now(&self, p: Vec2) -> f32 {
        self.height(p, self.now())
    }

    /// How high it is at `p` (across) at time `t`.
    pub fn height(&self, p: Vec2, t: f32) -> f32 {
        let t = if self.dynamic { t } else { 0.0 };
        self.trains.iter().map(|w| w.amplitude * (TAU * (w.way.dot(p) - w.speed * t) / w.length + w.phase).sin()).sum()
    }

    /// How it slopes there (the rise for each metre along x and along z).
    pub fn slope(&self, p: Vec2, t: f32) -> Vec2 {
        let t = if self.dynamic { t } else { 0.0 };
        self.trains.iter().map(|w| w.way * (w.amplitude * TAU / w.length * (TAU * (w.way.dot(p) - w.speed * t) / w.length + w.phase).cos())).sum()
    }

    /// The most it rises above (or falls below) its middle height.
    pub fn reach(&self) -> f32 {
        self.trains.iter().map(|w| w.amplitude.abs()).sum()
    }

    /// Grid point `(i, j)` across.
    pub fn point(&self, i: usize, j: usize) -> Vec2 {
        self.origin + Vec2::new(i as f32, j as f32) * self.cell
    }

    /// Every grid point's height at `t` (x fastest).
    pub fn heights(&self, t: f32, out: &mut Vec<f32>) {
        self.surface(t, out, &mut Vec::new());
    }

    /// Every grid point's height at `t`, and how it slopes there (x
    /// fastest). (A train's wave at a point is the sine of how far along x
    /// plus how far along z it is: so its sine and cosine at each column
    /// and each row will do, put together, not one for every point.)
    pub fn surface(&self, t: f32, heights: &mut Vec<f32>, slopes: &mut Vec<Vec2>) {
        let t = if self.dynamic { t } else { 0.0 };
        let (nx, nz) = self.size;
        heights.clear();
        heights.resize(nx * nz, 0.0);
        slopes.clear();
        slopes.resize(nx * nz, Vec2::ZERO);
        for w in &self.trains {
            let k = TAU / w.length;
            let across: Vec<(f32, f32)> = (0..nx).map(|i| (k * w.way.x * (self.origin.x + i as f32 * self.cell)).sin_cos()).collect();
            let down: Vec<(f32, f32)> = (0..nz).map(|j| (k * (w.way.y * (self.origin.y + j as f32 * self.cell) - w.speed * t) + w.phase).sin_cos()).collect();
            let rise = w.way * (w.amplitude * k);
            for ((hs, ss), &(sb, cb)) in heights.chunks_mut(nx).zip(slopes.chunks_mut(nx)).zip(&down) {
                for ((h, s), &(sa, ca)) in hs.iter_mut().zip(ss.iter_mut()).zip(&across) {
                    *h += w.amplitude * (sa * cb + ca * sb);
                    *s += rise * (ca * cb - sa * sb);
                }
            }
        }
    }

    /// Its triangles, as corners in the grid (x fastest): two to each
    /// square, facing up, split across it from its corner a step along z to
    /// the one a step along x, as the props' simulation splits its height
    /// field's (so the two floors are one).
    pub fn corners(&self) -> Vec<[u32; 3]> {
        let (nx, nz) = self.size;
        let mut out = Vec::with_capacity((nx - 1) * (nz - 1) * 2);
        for j in 0..nz - 1 {
            for i in 0..nx - 1 {
                let v = |di: usize, dj: usize| ((j + dj) * nx + i + di) as u32;
                out.push([v(0, 0), v(0, 1), v(1, 0)]);
                out.push([v(0, 1), v(1, 1), v(1, 0)]);
            }
        }
        out
    }

    /// Its triangles at time `t`.
    pub fn triangles(&self, t: f32) -> Vec<[Vec3; 3]> {
        let mut h = Vec::new();
        self.heights(t, &mut h);
        let (nx, _) = self.size;
        let at = |k: u32| {
            let (i, j) = (k as usize % nx, k as usize / nx);
            let p = self.point(i, j);
            Vec3::new(p.x, h[k as usize], p.y)
        };
        self.corners().into_iter().map(|c| c.map(at)).collect()
    }

    /// How many triangles it is.
    pub fn count(&self) -> usize {
        (self.size.0 - 1) * (self.size.1 - 1) * 2
    }
}

pub fn generate(s: &WaveSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0xBA7E5);
    let extent = s.extent.clamp(20.0, 2000.0);
    // (Coarser than asked if it'd be too many points to move every frame.)
    let cell = s.cell.clamp(1.0, 8.0).max(extent / (MOST - 1) as f32);
    let n = (extent / cell).round() as usize + 1;
    let extent = (n - 1) as f32 * cell;
    let trains = s.trains.clamp(1, 6) as usize;
    let length = s.wavelength.clamp(5.0, 200.0);
    let amplitude = s.amplitude.clamp(0.0, 10.0);
    let speed = s.speed.clamp(0.0, 20.0);
    // The first train as asked; the rest smaller, shorter and their own
    // ways, about as fast.
    let first = rand(&mut rng, 0.0, TAU);
    let waves: Vec<Train> = (0..trains)
        .map(|k| {
            let share = if k == 0 { 1.0 } else { rand(&mut rng, 0.25, 0.55) };
            let way = if k == 0 { first } else { first + rand(&mut rng, 0.5, 2.6) * if rng.chance(0.5) { 1.0 } else { -1.0 } };
            Train {
                way: Vec2::from_angle(way),
                length: length * if k == 0 { 1.0 } else { rand(&mut rng, 0.45, 0.9) },
                amplitude: amplitude * share,
                speed: speed * if k == 0 { 1.0 } else { rand(&mut rng, 0.7, 1.2) },
                phase: rand(&mut rng, 0.0, TAU),
            }
        })
        .collect();
    let floor = Floor {
        origin: Vec2::splat(-extent * 0.5),
        cell,
        size: (n, n),
        trains: waves,
        dynamic: s.dynamic,
        colour: srgb(0.32, 0.5, 0.58),
        time: Arc::new(AtomicU32::new(0f32.to_bits())),
    };
    let mut b = Builder::default();
    // The floor's triangles first (and only those: it's drawn on its own).
    b.collision.extend(floor.triangles(0.0));

    // The ways about it: a grid of nodes at its middle height.
    let mut nav = NavGraph::default();
    // (Well in from the edge: half a spacing, three grid squares, and 4 m
    // at least, so what's put down about a node isn't off it.)
    let spacing = (extent / 24.0).max(4.0);
    let margin = (spacing * 0.5).max(3.0 * cell).max(4.0).min(extent * 0.3);
    let m = ((extent - 2.0 * margin) / spacing).floor().max(1.0) as usize;
    let spacing = spacing.min((extent - 2.0 * margin) / m as f32);
    let inset = (extent - m as f32 * spacing) * 0.5 + floor.origin.x;
    let mut id = vec![0u32; (m + 1) * (m + 1)];
    for c in 0..=m {
        for a in 0..=m {
            id[c * (m + 1) + a] = nav.add_node(Vec3::new(inset + a as f32 * spacing, 0.0, inset + c as f32 * spacing));
        }
    }
    for c in 0..=m {
        for a in 0..=m {
            for (da, dc) in [(1, 0), (0, 1)] {
                let (na, nc) = (a + da, c + dc);
                if na <= m && nc <= m {
                    nav.add_edge(id[c * (m + 1) + a], id[nc * (m + 1) + na], Vec::new());
                }
            }
        }
    }
    // (Starting a little in from a corner, on the floor as it starts.)
    let start = id[(m / 8) * (m + 1) + m / 8];
    let p = nav.nodes[start as usize];
    nav.nodes[start as usize].y = floor.height(Vec2::new(p.x, p.z), 0.0);
    let summary = format!("{extent:.0} m of waves");
    let details = format!(
        "{extent:.0} m across, points {cell:.1} m apart · {trains} {} of waves, the biggest {amplitude:.1} m high, {length:.0} m long, {speed:.1} m/s{}",
        if trains == 1 { "train" } else { "trains" },
        if s.dynamic { "" } else { " (held still)" },
    );
    let mut w = finish(b, nav, start, None, summary, details);
    w.floor = Some(floor);
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_floor_rolls_as_the_trains_pass() {
        let w = generate(&WaveSettings::default(), 1).unwrap();
        let floor = w.floor.as_ref().unwrap();
        // Its triangles first in the world's, at time zero, facing up.
        assert_eq!(w.collision.len(), floor.count());
        assert_eq!(&w.collision[..], &floor.triangles(0.0)[..]);
        assert!(w.collision.iter().all(|t| (t[1] - t[0]).cross(t[2] - t[0]).y > 0.0));
        // Never higher nor lower than all the trains' heights together, and
        // somewhere near that; a point rises and falls as time goes.
        let reach = floor.reach();
        assert!((1.5..4.5).contains(&reach));
        let p = Vec2::new(10.0, -7.0);
        let ys: Vec<f32> = (0..200).map(|k| floor.height(p, k as f32 * 0.1)).collect();
        let (lo, hi) = ys.iter().fold((f32::MAX, f32::MIN), |(lo, hi), y| (lo.min(*y), hi.max(*y)));
        assert!(hi - lo > 1.5 && lo >= -reach && hi <= reach, "{lo} {hi}");
        // The slope is the height's change.
        let (q, t, d) = (Vec2::new(3.0, 4.0), 2.0, 0.01);
        let numeric = Vec2::new(floor.height(q + Vec2::X * d, t) - floor.height(q - Vec2::X * d, t), floor.height(q + Vec2::Y * d, t) - floor.height(q - Vec2::Y * d, t)) / (2.0 * d);
        assert!((numeric - floor.slope(q, t)).length() < 0.01, "{numeric} {}", floor.slope(q, t));
        // Held still: as at time zero, whenever.
        let still = generate(&WaveSettings { dynamic: false, ..WaveSettings::default() }, 1).unwrap();
        let f = still.floor.unwrap();
        assert_eq!(f.height(p, 0.0), f.height(p, 37.0));
    }

    #[test]
    fn the_whole_floor_at_once_is_each_point_of_it() {
        // Its heights and slopes all together are those at each point.
        let w = generate(&WaveSettings { trains: 6, ..WaveSettings::default() }, 4).unwrap();
        let f = w.floor.as_ref().unwrap();
        let (mut heights, mut slopes) = (Vec::new(), Vec::new());
        for t in [0.0, 3.7, 41.0] {
            f.surface(t, &mut heights, &mut slopes);
            for (k, (h, s)) in heights.iter().zip(&slopes).enumerate().step_by(97) {
                let p = f.point(k % f.size.0, k / f.size.0);
                assert!((h - f.height(p, t)).abs() < 1e-3 && (*s - f.slope(p, t)).length() < 1e-3, "at {p}, {t} s");
            }
        }
    }

    #[test]
    fn every_node_is_well_inside_the_floor() {
        // At any size and grid: no node within a few metres of the edge
        // (three grid squares, at least 4 m, as far as there's room), the
        // start and goal far apart.
        for (extent, cell) in [(240.0, 2.0), (20.0, 1.0), (100.0, 8.0), (2000.0, 1.0), (330.0, 3.0), (45.0, 8.0)] {
            let w = generate(&WaveSettings { extent, cell, ..WaveSettings::default() }, 1).unwrap();
            let f = w.floor.as_ref().unwrap();
            let (lo, hi) = (f.origin, f.point(f.size.0 - 1, f.size.1 - 1));
            // (On a small floor of big squares, as far in as there's room.)
            let margin = (3.0 * f.cell).max(4.0).min((hi.x - lo.x) * 0.3 - 0.01);
            for p in &w.nav.nodes {
                let inside = (p.x - lo.x).min(hi.x - p.x).min(p.z - lo.y).min(hi.y - p.z);
                assert!(inside >= margin, "{extent} m by {cell} m: a node {inside} m in, at {p}");
            }
            let (s, g) = (w.nav.nodes[w.start as usize], w.nav.nodes[w.goal as usize]);
            assert!(Vec2::new(s.x - g.x, s.z - g.z).length() > (hi.x - lo.x) * 0.4, "{extent}: start {s}, goal {g}");
        }
    }

    #[test]
    fn a_big_floor_is_coarser_and_the_nav_is_a_grid() {
        let w = generate(&WaveSettings { extent: 2000.0, cell: 1.0, ..WaveSettings::default() }, 2).unwrap();
        let f = w.floor.as_ref().unwrap();
        assert!(f.size.0 <= MOST && f.cell >= 4.9, "{:?} {}", f.size, f.cell);
        // (All at its middle height but the start, on it as it starts.)
        assert!(w.nav.nodes.iter().enumerate().all(|(k, p)| p.y == 0.0 || k == w.start as usize) && w.nav.nodes.len() > 400);
        assert!(w.route > 1000.0 && w.park);
    }
}
