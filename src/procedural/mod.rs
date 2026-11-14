//! Procedural worlds: floating islands, terrain, cities, a megastructure, a
//! floating course, surf maps, and two for testing the physics on (a field
//! of towers, a proving ground: [`testbed`]); and the hand-made ones
//! ([`presets`]).
//!
//! Every generator returns render meshes, collision triangles and a
//! navigation graph (and some, props to stand on it: [`World::build`]). The graph's nodes play the part a maze's cells do: the
//! player starts on one, the goal sits on the one farthest away along the
//! graph, and they drive cell tracking, path hints and where you respawn
//! after a fall.

mod city;
mod course;
mod interior;
mod islands;
mod megastructure;
pub mod mesh;
mod metro;
mod noise;
mod surf;
mod terrain;
mod testbed;
mod valley;

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use bevy::math::Vec3;

pub use city::{CityLayout, CitySettings};
pub use course::{Barrier, CourseSettings};
pub use islands::{IslandLayout, IslandSettings, IslandShape, PathStyle};
pub use megastructure::MegaSettings;
pub use mesh::{MAT_COUNT, Mat, Pane};
pub use surf::SurfSettings;
pub use terrain::{TerrainSettings, TerrainStyle};
pub use testbed::{ProvingSettings, TowerSettings};

use crate::build::MeshBuf;
use crate::structures::Build;
use mesh::Builder;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Islands,
    Terrain,
    City,
    Megastructure,
    Course,
    Surf,
    /// For testing the physics on.
    Towers,
    Proving,
}

impl Kind {
    pub const ALL: [Kind; 8] = [Kind::Islands, Kind::Terrain, Kind::City, Kind::Megastructure, Kind::Course, Kind::Surf, Kind::Towers, Kind::Proving];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Islands => "Floating islands",
            Kind::Terrain => "Terrain",
            Kind::City => "City",
            Kind::Megastructure => "Megastructure",
            Kind::Course => "Floating course",
            Kind::Surf => "Surf",
            Kind::Towers => "Towers",
            Kind::Proving => "Proving ground",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProcSettings {
    pub kind: Kind,
    pub islands: IslandSettings,
    pub terrain: TerrainSettings,
    pub city: CitySettings,
    pub mega: MegaSettings,
    pub course: CourseSettings,
    pub surf: SurfSettings,
    pub towers: TowerSettings,
    pub proving: ProvingSettings,
    /// Park a vehicle of each kind near the start, where there's room.
    pub vehicles: bool,
}

impl Default for ProcSettings {
    fn default() -> Self {
        Self {
            kind: Kind::default(),
            islands: IslandSettings::default(),
            terrain: TerrainSettings::default(),
            city: CitySettings::default(),
            mega: MegaSettings::default(),
            course: CourseSettings::default(),
            surf: SurfSettings::default(),
            towers: TowerSettings::default(),
            proving: ProvingSettings::default(),
            vehicles: true,
        }
    }
}

impl ProcSettings {
    pub fn name(&self) -> String {
        match self.kind {
            Kind::Islands => match self.islands.layout {
                IslandLayout::Cluster => Kind::Islands.name().to_string(),
                layout => format!("{} ({})", Kind::Islands.name(), layout.name()),
            },
            Kind::Terrain => format!("Terrain ({})", self.terrain.style.name()),
            Kind::City => format!("City ({})", self.city.layout.name()),
            Kind::Megastructure => Kind::Megastructure.name().to_string(),
            Kind::Course => format!("{} ({:.0} m)", Kind::Course.name(), self.course.length),
            Kind::Surf => Kind::Surf.name().to_string(),
            Kind::Towers | Kind::Proving => self.kind.name().to_string(),
        }
    }
}

pub struct NavEdge {
    pub a: u32,
    pub b: u32,
    /// Points strictly between `a` and `b`, in order from `a`.
    pub via: Vec<Vec3>,
    pub cost: f32,
    /// Only to be got along by jumping (parkour).
    pub jumps: bool,
}

/// Places the player can be (on the ground), and walkable ways between them.
#[derive(Default)]
pub struct NavGraph {
    pub nodes: Vec<Vec3>,
    pub edges: Vec<NavEdge>,
    /// Per node: (edge, neighbour).
    pub adj: Vec<Vec<(u32, u32)>>,
}

#[derive(PartialEq)]
struct Queued(f32, u32);

impl Eq for Queued {}

impl Ord for Queued {
    fn cmp(&self, other: &Self) -> Ordering {
        // Smallest cost first.
        other.0.total_cmp(&self.0).then(other.1.cmp(&self.1))
    }
}

impl PartialOrd for Queued {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl NavGraph {
    pub fn add_node(&mut self, p: Vec3) -> u32 {
        self.nodes.push(p);
        self.adj.push(Vec::new());
        (self.nodes.len() - 1) as u32
    }

    /// Edge whose cost is the length of the polyline through `via`.
    pub fn add_edge(&mut self, a: u32, b: u32, via: Vec<Vec3>) {
        let mut cost = 0.0;
        let mut prev = self.nodes[a as usize];
        for p in via.iter().chain(std::iter::once(&self.nodes[b as usize])) {
            cost += prev.distance(*p);
            prev = *p;
        }
        self.add_edge_cost(a, b, via, cost);
    }

    pub fn add_edge_cost(&mut self, a: u32, b: u32, via: Vec<Vec3>, cost: f32) {
        let e = self.edges.len() as u32;
        self.edges.push(NavEdge { a, b, via, cost, jumps: false });
        self.adj[a as usize].push((e, b));
        self.adj[b as usize].push((e, a));
    }

    /// An edge that takes jumps to get along (either way).
    pub fn add_jumps(&mut self, a: u32, b: u32, via: Vec<Vec3>) {
        self.add_edge(a, b, via);
        self.edges.last_mut().unwrap().jumps = true;
    }

    /// A one-way edge from `a` to `b` (a drop: there's no climbing back).
    pub fn add_drop(&mut self, a: u32, b: u32, via: Vec<Vec3>) {
        let mut cost = 0.0;
        let mut prev = self.nodes[a as usize];
        for p in via.iter().chain(std::iter::once(&self.nodes[b as usize])) {
            cost += prev.distance(*p);
            prev = *p;
        }
        let e = self.edges.len() as u32;
        self.edges.push(NavEdge { a, b, via, cost, jumps: false });
        self.adj[a as usize].push((e, b));
    }

    /// Cheapest cost to every node, and the edge it's reached by.
    pub fn dijkstra(&self, from: u32) -> (Vec<f32>, Vec<u32>) {
        let n = self.nodes.len();
        let mut dist = vec![f32::INFINITY; n];
        let mut via = vec![u32::MAX; n];
        let mut heap = BinaryHeap::new();
        dist[from as usize] = 0.0;
        heap.push(Queued(0.0, from));
        while let Some(Queued(d, c)) = heap.pop() {
            if d > dist[c as usize] {
                continue;
            }
            for &(e, nb) in &self.adj[c as usize] {
                let nd = d + self.edges[e as usize].cost;
                if nd < dist[nb as usize] {
                    dist[nb as usize] = nd;
                    via[nb as usize] = e;
                    heap.push(Queued(nd, nb));
                }
            }
        }
        (dist, via)
    }

    /// Nodes along the cheapest way from `from` to `to` (empty if none).
    pub fn path(&self, from: u32, to: u32) -> Vec<u32> {
        let (dist, via) = self.dijkstra(from);
        if !dist[to as usize].is_finite() {
            return Vec::new();
        }
        let mut path = vec![to];
        let mut c = to;
        while c != from {
            let e = &self.edges[via[c as usize] as usize];
            c = if e.a == c { e.b } else { e.a };
            path.push(c);
        }
        path.reverse();
        path
    }

    /// The node nearest to `p`, counting height differences double so the
    /// ground under a bridge doesn't win over the bridge.
    pub fn nearest(&self, p: Vec3) -> Option<u32> {
        let key = |n: &Vec3| {
            let d = *n - p;
            d.x * d.x + d.z * d.z + 4.0 * d.y * d.y
        };
        (0..self.nodes.len()).min_by(|&a, &b| key(&self.nodes[a]).total_cmp(&key(&self.nodes[b]))).map(|i| i as u32)
    }

    fn edge_between(&self, a: u32, b: u32) -> Option<&NavEdge> {
        self.adj[a as usize]
            .iter()
            .filter(|(_, nb)| *nb == b)
            .map(|(e, _)| &self.edges[*e as usize])
            .min_by(|x, y| x.cost.total_cmp(&y.cost))
    }

    /// Points along a path of nodes, for drawing it.
    pub fn route_points(&self, path: &[u32]) -> Vec<Vec3> {
        let mut pts = Vec::new();
        for (i, &n) in path.iter().enumerate() {
            pts.push(self.nodes[n as usize]);
            if let Some(&next) = path.get(i + 1)
                && let Some(e) = self.edge_between(n, next)
            {
                if e.a == n {
                    pts.extend(e.via.iter().copied());
                } else {
                    pts.extend(e.via.iter().rev().copied());
                }
            }
        }
        pts
    }
}

/// A generated world, ready to be spawned.
pub struct World {
    /// Indexed by [`Mat`].
    pub meshes: [MeshBuf; MAT_COUNT],
    pub collision: Vec<[Vec3; 3]>,
    /// Panes of glass, apart from both ([`mesh::Pane`]).
    pub panes: Vec<mesh::Pane>,
    pub nav: NavGraph,
    pub start: u32,
    pub goal: u32,
    /// Horizontal direction to look in at the start.
    pub facing: Vec3,
    pub min: Vec3,
    pub max: Vec3,
    /// Broad-phase grid size for the collision world.
    pub cell: f32,
    /// For the HUD, e.g. "24 islands".
    pub summary: String,
    /// For the menu.
    pub details: String,
    /// Length of the shortest way from start to goal.
    pub route: f32,
    /// The surface of the sea, if there is one.
    pub water: Option<f32>,
    /// A surf map: steep slopes are slid on, and the air steered through
    /// as in the old shooters ([`crate::player`]).
    pub surf: bool,
    /// Props it's built with, standing on it (or dropped onto it) when
    /// it's made: the world's own, gone with it.
    pub build: Build,
}

/// "1 bridge", "3 bridges".
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Wrap up a generator's output: the goal goes on `goal`, or else the node
/// farthest from `start` along the graph, and the player looks along the
/// way there.
fn finish(b: Builder, nav: NavGraph, start: u32, goal: Option<u32>, summary: String, details: String) -> World {
    let (dist, _) = nav.dijkstra(start);
    let goal = goal.unwrap_or_else(|| {
        (0..nav.nodes.len())
            .filter(|&i| dist[i].is_finite())
            .max_by(|&x, &y| dist[x].total_cmp(&dist[y]))
            .unwrap_or(start as usize) as u32
    });
    let s = nav.nodes[start as usize];
    let facing = nav
        .route_points(&nav.path(start, goal))
        .iter()
        .map(|p| Vec3::new(p.x - s.x, 0.0, p.z - s.z))
        .find(|d| d.length_squared() > 1.0)
        .unwrap_or(Vec3::NEG_Z);
    // The playable area: decoration like a sea to the horizon doesn't count.
    let (min, max) = b.solid_bounds();
    // Keep the broad phase's dense grid to a couple of million cells.
    let volume = (max - min + Vec3::splat(8.0)).element_product();
    let cell = (volume / 2.0e6).cbrt().max(3.0);
    World {
        meshes: b.bufs,
        collision: b.collision,
        panes: b.panes,
        route: dist[goal as usize],
        nav,
        start,
        goal,
        facing,
        min,
        max,
        cell,
        summary,
        details,
        water: None,
        surf: false,
        build: Build::default(),
    }
}

/// The hand-made worlds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Preset {
    #[default]
    Valley,
    City,
}

impl Preset {
    pub const ALL: [Preset; 2] = [Preset::Valley, Preset::City];

    pub fn name(self) -> &'static str {
        match self {
            Preset::Valley => "Valley with two bases",
            Preset::City => "City",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Preset::Valley => {
                "A valley between two ridges with a blue base at the north end (the start) and a red one at the south (the goal), \
                 each walled, with towers and a headquarters to go into. The road along the floor crosses the stream by a bridge; \
                 a path runs through the forest on the western slope, a trail along the eastern crest."
            }
            Preset::City => {
                "A kilometre square in five zones: downtown's towers round the plaza (the start) and the spire; the old town's \
                 lanes, market and cathedral; the harbour's warehouses, cranes and pier out to the lighthouse (the goal); the \
                 park and its lake; the suburbs and their school. Every building can be gone into."
            }
        }
    }

    pub fn generate(self) -> Result<World, String> {
        match self {
            Preset::Valley => valley::generate(),
            Preset::City => metro::generate(),
        }
    }
}

pub fn generate(s: &ProcSettings, seed: u64) -> Result<World, String> {
    match s.kind {
        Kind::Islands => islands::generate(&s.islands, seed),
        Kind::Terrain => terrain::generate(&s.terrain, seed),
        Kind::City => city::generate(&s.city, seed),
        Kind::Megastructure => megastructure::generate(&s.mega, seed),
        Kind::Course => course::generate(&s.course, seed),
        Kind::Surf => surf::generate(&s.surf, seed),
        Kind::Towers => testbed::towers(&s.towers, seed),
        Kind::Proving => testbed::proving(&s.proving, seed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn variants() -> Vec<(String, ProcSettings)> {
        let mut v = Vec::new();
        for shape in IslandShape::ALL {
            for path in PathStyle::ALL {
                let islands = IslandSettings { shape, path, count: 12, ..IslandSettings::default() };
                v.push((format!("islands {shape:?} {path:?}"), ProcSettings { kind: Kind::Islands, islands, ..ProcSettings::default() }));
            }
        }
        for shape in IslandShape::ALL {
            let islands = IslandSettings { layout: IslandLayout::Descent, shape, ..IslandSettings::default() };
            v.push((format!("descent {shape:?}"), ProcSettings { kind: Kind::Islands, islands, ..ProcSettings::default() }));
        }
        for (floors, across, deep, parkour) in [(20, 3, 5, 0.35), (6, 2, 3, 1.0), (12, 5, 8, 0.0)] {
            let mega = MegaSettings { floors, across, deep, parkour, ..MegaSettings::default() };
            let label = format!("megastructure {floors} {across}x{deep}");
            v.push((label, ProcSettings { kind: Kind::Megastructure, mega, ..ProcSettings::default() }));
        }
        for style in TerrainStyle::ALL {
            let terrain = TerrainSettings { style, size: 192.0, ..TerrainSettings::default() };
            v.push((format!("terrain {style:?}"), ProcSettings { kind: Kind::Terrain, terrain, ..ProcSettings::default() }));
        }
        for (loops, barrier) in [(0, Barrier::Rails), (2, Barrier::Walls), (1, Barrier::None)] {
            let course = CourseSettings { length: 800.0, loops, barrier, ..CourseSettings::default() };
            v.push((format!("course {loops} {barrier:?}"), ProcSettings { kind: Kind::Course, course, ..ProcSettings::default() }));
        }
        for one_sided in [false, true] {
            let surf = SurfSettings { stages: 3, one_sided, ..SurfSettings::default() };
            v.push((format!("surf {one_sided}"), ProcSettings { kind: Kind::Surf, surf, ..ProcSettings::default() }));
        }
        for (count, walls, stuff) in [(12, true, None), (3, false, Some(crate::physics::Stuff::Steel)), (40, true, None)] {
            let towers = TowerSettings { count, walls, stuff, ..TowerSettings::default() };
            v.push((format!("towers {count} {walls}"), ProcSettings { kind: Kind::Towers, towers, ..ProcSettings::default() }));
        }
        for heap in [60, 0] {
            let proving = ProvingSettings { heap, ..ProvingSettings::default() };
            v.push((format!("proving ground {heap}"), ProcSettings { kind: Kind::Proving, proving, ..ProcSettings::default() }));
        }
        for layout in CityLayout::ALL {
            for (size, block) in [(480.0, 80.0), (240.0, 40.0)] {
                let city = CitySettings { layout, size, block, overpasses: 3, underpasses: 3, ..CitySettings::default() };
                v.push((format!("city {layout:?} {size}/{block}"), ProcSettings { kind: Kind::City, city, ..ProcSettings::default() }));
            }
        }
        v
    }

    #[test]
    fn every_world_is_sound() {
        for (label, s) in variants() {
            for seed in 0..3 {
                let w = generate(&s, seed).unwrap_or_else(|e| panic!("{label} seed {seed}: {e}"));
                for (m, buf) in w.meshes.iter().enumerate() {
                    let n = buf.positions.len();
                    assert!(buf.normals.len() == n && buf.uvs.len() == n && buf.colors.len() == n, "{label}: ragged mesh {m}");
                    assert!(buf.indices.iter().all(|i| (*i as usize) < n), "{label}: index out of range in mesh {m}");
                    assert!(buf.positions.iter().flatten().chain(buf.uvs.iter().flatten()).all(|v| v.is_finite()), "{label}: NaN in mesh {m}");
                    assert!(buf.normals.iter().all(|v| (Vec3::from_array(*v).length() - 1.0).abs() < 1e-3), "{label}: bad normal in mesh {m}");
                }
                assert!(w.collision.iter().flatten().all(|p| p.is_finite()), "{label}: NaN in collision");
                assert!(w.collision.len() > 10 && w.nav.nodes.len() >= 2, "{label} seed {seed}: empty world");
                let path = w.nav.path(w.start, w.goal);
                assert!(w.start != w.goal && path.len() >= 2, "{label} seed {seed}: goal unreachable");
                assert!(w.route.is_finite() && w.route > 10.0, "{label} seed {seed}: route {}", w.route);
            }
        }
    }

    #[test]
    fn descents_go_from_the_top_to_the_bottom_without_dead_ends() {
        for (label, s) in variants().into_iter().filter(|(l, _)| l.starts_with("descent")) {
            for seed in 0..6 {
                let w = generate(&s, seed).unwrap_or_else(|e| panic!("{label} seed {seed}: {e}"));
                let ys: Vec<f32> = w.nav.nodes.iter().map(|p| p.y).collect();
                let (lo, hi) = ys.iter().fold((f32::MAX, f32::MIN), |(lo, hi), y| (lo.min(*y), hi.max(*y)));
                assert_eq!(ys[w.start as usize], hi, "{label} seed {seed}: doesn't start at the top");
                assert_eq!(ys[w.goal as usize], lo, "{label} seed {seed}: goal isn't at the bottom");
                assert!(hi - lo > s.islands.height * 0.7, "{label} seed {seed}: only {} m down", hi - lo);
                let levels = (s.islands.height / 9.0) as usize;
                let islands = w.nav.nodes.len();
                assert!(islands > levels + s.islands.count as usize / 2, "{label} seed {seed}: {islands} islands");
                for (k, p) in w.nav.nodes.iter().enumerate() {
                    assert!(!w.nav.path(k as u32, w.goal).is_empty(), "{label} seed {seed}: stuck on island {k} at {p}");
                }
                // Every drop goes down.
                for e in &w.nav.edges {
                    assert!(ys[e.a as usize] > ys[e.b as usize] + 2.0, "{label} seed {seed}: a drop up");
                }
            }
        }
    }

    #[test]
    fn same_seed_same_world() {
        for (label, s) in variants().into_iter().step_by(4) {
            let (a, b) = (generate(&s, 9).unwrap(), generate(&s, 9).unwrap());
            assert_eq!(a.collision, b.collision, "{label}");
            assert_eq!(a.goal, b.goal, "{label}");
        }
    }
}

