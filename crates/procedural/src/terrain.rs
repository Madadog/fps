//! Heightmap terrain from fractal noise, with a sea, trees, and a coarse grid
//! of walkable places for the route to the goal. Its ground and what grows
//! on it are its biome's ([`Biome`]: a desert's is sand, with cacti).

use std::collections::VecDeque;

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::mesh::{Builder, Mat, TreeKind, Uv, mix, rand, scale, srgb, tree};
use super::noise::{fbm, perlin, ridged};
use super::{NavGraph, World, finish, plural};
use crate::maze::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TerrainStyle {
    #[default]
    Hills,
    Mountains,
    Terraces,
    Archipelago,
}

impl TerrainStyle {
    pub const ALL: [TerrainStyle; 4] = [TerrainStyle::Hills, TerrainStyle::Mountains, TerrainStyle::Terraces, TerrainStyle::Archipelago];

    pub fn name(self) -> &'static str {
        match self {
            TerrainStyle::Hills => "Rolling hills",
            TerrainStyle::Mountains => "Mountains",
            TerrainStyle::Terraces => "Terraces",
            TerrainStyle::Archipelago => "Archipelago",
        }
    }
}

/// What the land is like: what its ground is and what grows on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Biome {
    /// Grass and woods, snow on the heights.
    #[default]
    Temperate,
    /// Sand and red rock; cacti where trees would be.
    Desert,
    /// Snow over everything, a few firs under it.
    Tundra,
    /// Dry grass, flat-topped trees far apart.
    Savanna,
    /// Ash and black rock, the trees dead.
    Ashland,
}

/// What a biome's ground is coloured: its usual cover, what that shades
/// to in patches (darker, lighter), its shores and what's under water,
/// its steep rock, and its heights (none: as below).
struct Palette {
    cover: LinearRgba,
    patches: (LinearRgba, LinearRgba),
    shore: LinearRgba,
    bed: LinearRgba,
    rock: LinearRgba,
    heights: Option<LinearRgba>,
}

impl Biome {
    pub const ALL: [Biome; 5] = [Biome::Temperate, Biome::Desert, Biome::Tundra, Biome::Savanna, Biome::Ashland];

    pub fn name(self) -> &'static str {
        match self {
            Biome::Temperate => "Temperate",
            Biome::Desert => "Desert",
            Biome::Tundra => "Tundra",
            Biome::Savanna => "Savanna",
            Biome::Ashland => "Ashland",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Biome::Temperate => "Grass and woods, snow on the heights",
            Biome::Desert => "Sand and red rock, with cacti for trees",
            Biome::Tundra => "Snow over everything, a few firs under it",
            Biome::Savanna => "Dry grass and flat-topped trees, far apart",
            Biome::Ashland => "Ash and black rock, the trees dead",
        }
    }

    /// The one named `name` (by its start, any case).
    pub fn named(name: &str) -> Option<Biome> {
        let name = name.to_lowercase();
        Biome::ALL.into_iter().find(|b| !name.is_empty() && b.name().to_lowercase().starts_with(&name))
    }

    fn palette(self) -> Palette {
        match self {
            Biome::Temperate => Palette {
                cover: srgb(0.36, 0.56, 0.25),
                patches: (srgb(0.24, 0.43, 0.19), srgb(0.55, 0.64, 0.31)),
                shore: srgb(0.84, 0.77, 0.57),
                bed: srgb(0.48, 0.44, 0.34),
                rock: srgb(0.50, 0.47, 0.44),
                heights: Some(srgb(0.95, 0.96, 0.98)),
            },
            Biome::Desert => Palette {
                cover: srgb(0.86, 0.73, 0.49),
                patches: (srgb(0.77, 0.60, 0.38), srgb(0.92, 0.82, 0.60)),
                shore: srgb(0.72, 0.62, 0.43),
                bed: srgb(0.52, 0.44, 0.31),
                rock: srgb(0.66, 0.44, 0.31),
                heights: None,
            },
            Biome::Tundra => Palette {
                cover: srgb(0.93, 0.95, 0.98),
                patches: (srgb(0.80, 0.86, 0.93), srgb(0.98, 0.98, 1.0)),
                shore: srgb(0.63, 0.65, 0.66),
                bed: srgb(0.40, 0.43, 0.46),
                rock: srgb(0.42, 0.43, 0.47),
                heights: None,
            },
            Biome::Savanna => Palette {
                cover: srgb(0.71, 0.63, 0.31),
                patches: (srgb(0.58, 0.55, 0.26), srgb(0.82, 0.72, 0.41)),
                shore: srgb(0.80, 0.70, 0.50),
                bed: srgb(0.46, 0.40, 0.29),
                rock: srgb(0.56, 0.45, 0.36),
                heights: None,
            },
            Biome::Ashland => Palette {
                cover: srgb(0.31, 0.30, 0.30),
                patches: (srgb(0.21, 0.20, 0.21), srgb(0.42, 0.38, 0.36)),
                shore: srgb(0.17, 0.16, 0.17),
                bed: srgb(0.12, 0.11, 0.12),
                rock: srgb(0.15, 0.14, 0.15),
                heights: None,
            },
        }
    }

    /// How much of the trees asked for grow in it.
    fn cover(self) -> f32 {
        match self {
            Biome::Temperate => 1.0,
            Biome::Desert => 0.4,
            Biome::Tundra => 0.45,
            Biome::Savanna => 0.3,
            Biome::Ashland => 0.5,
        }
    }

    /// A tree of it standing `y` up a land `top` high: what, and how tall
    /// (m).
    fn grows(self, y: f32, top: f32, rng: &mut Rng) -> (TreeKind, f32) {
        match self {
            Biome::Temperate => {
                let conifer = y > 0.45 * top || rng.chance(0.35);
                (if conifer { TreeKind::Conifer } else { TreeKind::Round }, rand(rng, 4.0, 8.5))
            }
            // (Most of them small, a few giants.)
            Biome::Desert => (TreeKind::Cactus, if rng.chance(0.25) { rand(rng, 4.0, 6.5) } else { rand(rng, 1.4, 4.0) }),
            Biome::Tundra => (TreeKind::Snowy, rand(rng, 3.5, 7.5)),
            Biome::Savanna => (TreeKind::Dry, rand(rng, 4.5, 8.0)),
            Biome::Ashland => (TreeKind::Bare, rand(rng, 3.5, 7.5)),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TerrainSettings {
    pub style: TerrainStyle,
    pub biome: Biome,
    /// Side length.
    pub size: f32,
    /// From the lowest point to the highest.
    pub height: f32,
    /// How much each finer octave of noise adds (0.3 smooth, 0.7 rugged).
    pub roughness: f32,
    /// Size of the largest hills.
    pub feature: f32,
    /// Sea level as a fraction of `height` (0 = none).
    pub water: f32,
    /// Tree density, 0..1.
    pub trees: f32,
    /// No tree stands within this far of the middle of it (m; 0: they
    /// stand wherever they grow).
    pub glade: f32,
}

impl Default for TerrainSettings {
    fn default() -> Self {
        Self {
            style: TerrainStyle::Hills,
            biome: Biome::Temperate,
            size: 384.0,
            height: 45.0,
            roughness: 0.5,
            feature: 160.0,
            water: 0.15,
            trees: 0.4,
            glade: 0.0,
        }
    }
}

/// Steepest walkable slope for the route (rise over run, about 38°).
const MAX_SLOPE: f32 = 0.78;

/// Height samples on a square grid (from the origin: `n` each way, `step`
/// apart).
pub(super) struct Field {
    pub n: usize,
    pub step: f32,
    pub h: Vec<f32>,
}

impl Field {
    pub fn at(&self, i: usize, j: usize) -> f32 {
        self.h[j.min(self.n - 1) * self.n + i.min(self.n - 1)]
    }

    /// Bilinear height at a world position.
    pub fn sample(&self, p: Vec2) -> f32 {
        let f = (p / self.step).clamp(Vec2::ZERO, Vec2::splat((self.n - 1) as f32 - 1e-3));
        let (i, j) = (f.x as usize, f.y as usize);
        let (u, v) = (f.x - i as f32, f.y - j as f32);
        let a = self.at(i, j) + (self.at(i + 1, j) - self.at(i, j)) * u;
        let b = self.at(i, j + 1) + (self.at(i + 1, j + 1) - self.at(i, j + 1)) * u;
        a + (b - a) * v
    }

    pub fn normal(&self, i: usize, j: usize) -> Vec3 {
        let dx = self.at(i + 1, j) - self.at(i.saturating_sub(1), j);
        let dz = self.at(i, j + 1) - self.at(i, j.saturating_sub(1));
        let wx = (i.min(self.n - 2) + 1 - i.saturating_sub(1)) as f32 * self.step;
        let wz = (j.min(self.n - 2) + 1 - j.saturating_sub(1)) as f32 * self.step;
        Vec3::new(-dx / wx, 1.0, -dz / wz).normalize()
    }
}

pub(super) fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Skirts from the edges of a square grid of ground (`n` corners each way,
/// row by row from the origin) down to a flat base at `base`, and the base:
/// they close the mesh, so it reads as a solid block.
pub(super) fn skirts(b: &mut Builder, n: usize, pos: &[Vec3], base: f32, soil: LinearRgba) {
    // Vertex `k` along each edge of the grid, and which way that edge faces.
    let edge = |e: usize, k: usize| match e {
        0 => k,
        1 => (n - 1) * n + k,
        2 => k * n,
        _ => k * n + n - 1,
    };
    for (e, out) in [Vec3::NEG_Z, Vec3::Z, Vec3::NEG_X, Vec3::X].into_iter().enumerate() {
        for k in 0..n - 1 {
            let (p, q) = (pos[edge(e, k)], pos[edge(e, k + 1)]);
            let quad = [p, q, Vec3::new(q.x, base, q.z), Vec3::new(p.x, base, p.z)];
            b.poly_colors(Mat::Stone, &quad, out, &[soil, soil, scale(soil, 0.6), scale(soil, 0.6)], Uv::World, true);
        }
    }
    let (lo, hi) = (pos[0], pos[n * n - 1]);
    let corners = [Vec3::new(lo.x, base, lo.z), Vec3::new(hi.x, base, lo.z), Vec3::new(hi.x, base, hi.z), Vec3::new(lo.x, base, hi.z)];
    b.poly(Mat::Stone, &corners, Vec3::NEG_Y, scale(soil, 0.5), Uv::World, true);
}

/// The way straight from `p` to `q` over the ground, if none of it is
/// lower than `least` (under water) nor steeper than walking climbs: the
/// points along it between the two, and what it costs (its length, and
/// twice whatever it climbs and drops: routes prefer going round hills).
pub(super) fn way(field: &Field, p: Vec2, q: Vec2, least: f32) -> Option<(Vec<Vec3>, f32)> {
    let samples = ((p.distance(q) / 2.0).ceil() as usize).max(2);
    let mut pts: Vec<Vec3> = Vec::with_capacity(samples + 1);
    let mut climb = 0.0;
    for k in 0..=samples {
        let f = p.lerp(q, k as f32 / samples as f32);
        let y = field.sample(f);
        let pt = Vec3::new(f.x, y, f.y);
        if y < least {
            return None;
        }
        if let Some(prev) = pts.last() {
            let run = Vec2::new(pt.x - prev.x, pt.z - prev.z).length();
            let rise = (pt.y - prev.y).abs();
            if rise > run * MAX_SLOPE {
                return None;
            }
            climb += rise;
        }
        pts.push(pt);
    }
    let length: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    let via: Vec<Vec3> = pts[1..samples].iter().step_by(2).copied().collect();
    Some((via, length + climb * 2.0))
}

fn shape(s: &TerrainSettings, p: Vec2, seed: u32) -> f32 {
    let q = p / s.feature.max(1.0);
    match s.style {
        TerrainStyle::Hills | TerrainStyle::Terraces => fbm(q, 6, s.roughness, seed),
        // Broad ranges: ridges at twice the hill size, a smoother base under them.
        TerrainStyle::Mountains => ridged(q * 0.5, 5, s.roughness * 0.85, seed) * 0.75 + fbm(q * 0.35, 4, 0.45, seed ^ 0x55) * 0.35,
        TerrainStyle::Archipelago => {
            let d = (p / s.size - Vec2::splat(0.5)).length() * 2.0;
            fbm(q, 6, s.roughness, seed) - 0.8 * d * d
        }
    }
}

/// Reshape normalised (0..1) heights.
fn reshape(style: TerrainStyle, t: f32) -> f32 {
    match style {
        TerrainStyle::Hills => t.powf(1.3),
        TerrainStyle::Mountains => t.powf(1.6),
        TerrainStyle::Archipelago => t.powf(1.5),
        TerrainStyle::Terraces => {
            let levels = 7.0;
            let x = t.powf(1.2) * levels;
            (x.floor() + smoothstep(0.38, 0.62, x.fract())) / levels
        }
    }
}

fn ground_color(p: &Palette, y: f32, up: f32, water: f32, top: f32, patch: f32) -> LinearRgba {
    let mut c = mix(p.cover, if patch > 0.0 { p.patches.0 } else { p.patches.1 }, patch.abs() * 1.6);
    let above = y - water;
    c = mix(p.shore, c, smoothstep(0.4, 1.8, above));
    c = mix(p.bed, c, smoothstep(-2.5, 0.0, above));
    c = mix(c, p.rock, smoothstep(0.86, 0.7, up));
    if let Some(snow) = p.heights.filter(|_| top > 0.0) {
        c = mix(c, snow, smoothstep(0.72 * top, 0.8 * top, y) * smoothstep(0.62, 0.8, up));
    }
    c
}

pub fn generate(s: &TerrainSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x007E_44A1);
    let nseed = rng.next_u64() as u32;
    let size = s.size.max(32.0);
    let cells = ((size / 2.0).round() as usize).clamp(64, 320);
    let n = cells + 1;
    let step = size / cells as f32;

    let mut raw = vec![0.0f32; n * n];
    for j in 0..n {
        for i in 0..n {
            raw[j * n + i] = shape(s, Vec2::new(i as f32, j as f32) * step, nseed);
        }
    }
    let (lo, hi) = raw.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    let range = (hi - lo).max(1e-6);
    let field = Field { n, step, h: raw.iter().map(|v| reshape(s.style, (v - lo) / range) * s.height).collect() };
    let water = if s.water > 0.0 { s.water * s.height } else { f32::NEG_INFINITY };

    let palette = s.biome.palette();
    let mut b = Builder::default();
    let mut pos = Vec::with_capacity(n * n);
    let mut normals = Vec::with_capacity(n * n);
    let mut colors = Vec::with_capacity(n * n);
    for j in 0..n {
        for i in 0..n {
            let p = Vec3::new(i as f32 * step, field.at(i, j), j as f32 * step);
            let nrm = field.normal(i, j);
            let patch = perlin(Vec2::new(p.x, p.z) / 45.0, nseed ^ 0x77) + 0.3 * perlin(Vec2::new(p.x, p.z) / 9.0, nseed ^ 0x78);
            pos.push(p);
            normals.push(nrm);
            colors.push(ground_color(&palette, p.y, nrm.y, water, s.height, patch));
        }
    }
    b.grid(Mat::Plain, n, &pos, &normals, &colors, true);

    // Skirts down to a flat base close the mesh, so it reads as a solid block.
    let soil = if s.biome == Biome::Temperate { srgb(0.42, 0.32, 0.22) } else { scale(mix(palette.rock, palette.bed, 0.5), 0.8) };
    skirts(&mut b, n, &pos, -8.0, soil);

    if water.is_finite() {
        // A sea out to the horizon; you wade through it to the bottom.
        let far = size * 2.5;
        let sea = [
            Vec3::new(-far, water, -far),
            Vec3::new(size + far, water, -far),
            Vec3::new(size + far, water, size + far),
            Vec3::new(-far, water, size + far),
        ];
        b.poly(Mat::Water, &sea, Vec3::Y, LinearRgba::WHITE, Uv::World, false);
    }

    // Route grid: walkable nodes, joined where the way between is dry and
    // not too steep.
    let spacing = (size / 48.0).max(6.0);
    let m = (size / spacing) as usize + 1;
    let mut nav = NavGraph::default();
    let mut id = vec![u32::MAX; m * m];
    let point = |a: usize, c: usize| (Vec2::new(a as f32, c as f32) * spacing).clamp(Vec2::splat(1.0), Vec2::splat(size - 1.0));
    for c in 0..m {
        for a in 0..m {
            let p = point(a, c);
            let y = field.sample(p);
            let up = field.normal((p.x / step).round() as usize, (p.y / step).round() as usize).y;
            if y > water + 0.3 && up > 0.75 {
                id[c * m + a] = nav.add_node(Vec3::new(p.x, y, p.y));
            }
        }
    }
    for c in 0..m {
        for a in 0..m {
            let from = id[c * m + a];
            if from == u32::MAX {
                continue;
            }
            for (da, dc) in [(1i32, 0i32), (0, 1), (1, 1), (-1, 1)] {
                let (na, nc) = (a as i32 + da, c as i32 + dc);
                if na < 0 || na >= m as i32 || nc >= m as i32 {
                    continue;
                }
                let to = id[nc as usize * m + na as usize];
                if to == u32::MAX {
                    continue;
                }
                if let Some((via, cost)) = way(&field, point(a, c), point(na as usize, nc as usize), water + 0.1) {
                    nav.add_edge_cost(from, to, via, cost);
                }
            }
        }
    }
    if nav.nodes.is_empty() {
        return Err("No dry, walkable ground in this terrain. Lower the water or the roughness.".into());
    }

    // Start on the biggest connected patch, near a corner.
    let mut comp = vec![u32::MAX; nav.nodes.len()];
    let mut sizes = Vec::new();
    for s0 in 0..nav.nodes.len() {
        if comp[s0] != u32::MAX {
            continue;
        }
        let label = sizes.len() as u32;
        let mut count = 0;
        let mut q = VecDeque::from([s0 as u32]);
        comp[s0] = label;
        while let Some(c) = q.pop_front() {
            count += 1;
            for &(_, nb) in &nav.adj[c as usize] {
                if comp[nb as usize] == u32::MAX {
                    comp[nb as usize] = label;
                    q.push_back(nb);
                }
            }
        }
        sizes.push(count);
    }
    let biggest = (0..sizes.len()).max_by_key(|&k| sizes[k]).unwrap_or(0) as u32;
    let corner = Vec3::new(size * 0.08, 0.0, size * 0.08);
    let start = (0..nav.nodes.len())
        .filter(|&k| comp[k] == biggest)
        .min_by(|&a, &c| {
            let d = |k: usize| Vec2::new(nav.nodes[k].x - corner.x, nav.nodes[k].z - corner.z).length();
            d(a).total_cmp(&d(c))
        })
        .unwrap_or(0) as u32;
    let (dist, _) = nav.dijkstra(start);
    let goal = (0..nav.nodes.len()).filter(|&k| dist[k].is_finite()).max_by(|&a, &c| dist[a].total_cmp(&dist[c])).unwrap_or(0);
    let keep_clear = [nav.nodes[start as usize], nav.nodes[goal]];

    // Trees (or what the biome has for them), in clumps, on gentle dry
    // ground below the snow.
    let mut count = 0;
    if s.trees > 0.0 {
        let accept = s.trees * 0.5;
        let spacing = (size / (6000.0 / accept.max(0.02)).sqrt()).max(4.0);
        let k = (size / spacing) as usize;
        for c in 0..k {
            for a in 0..k {
                let p = (Vec2::new(a as f32, c as f32) + Vec2::new(rand(&mut rng, 0.1, 0.9), rand(&mut rng, 0.1, 0.9))) * spacing;
                let clump = (0.5 + 1.6 * perlin(p / 70.0, nseed ^ 0x99)).clamp(0.0, 1.0);
                if !rng.chance(s.trees * clump * s.biome.cover()) {
                    continue;
                }
                let y = field.sample(p);
                let up = field.normal((p.x / step) as usize, (p.y / step) as usize).y;
                let spot = Vec3::new(p.x, y, p.y);
                if y < water + 1.5 || up < 0.86 || y > 0.7 * s.height || keep_clear.iter().any(|k| k.distance(spot) < 8.0) || p.distance(Vec2::splat(size * 0.5)) < s.glade {
                    continue;
                }
                let (kind, tall) = s.biome.grows(y, s.height, &mut rng);
                tree(&mut b, spot, tall, kind, &mut rng);
                count += 1;
            }
        }
    }

    let summary = if s.biome == Biome::Temperate { format!("{size:.0} m across") } else { format!("{size:.0} m across · {}", s.biome.name().to_lowercase()) };
    let sea = if water.is_finite() { format!(" · sea level {water:.0} m") } else { String::new() };
    let details = format!("{size:.0} m across, {:.0} m high{sea} · {}", s.height, if s.biome == Biome::Desert { plural(count, "cactus", "cacti") } else { plural(count, "tree", "trees") });
    let mut world = finish(b, nav, start, None, summary, details);
    world.water = water.is_finite().then_some(water);
    Ok(world)
}
