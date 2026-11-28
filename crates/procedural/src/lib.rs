//! The game's worlds and how they're made, a crate of its own so that the
//! preset worlds can be made while the game is built (the `presets` crate
//! bakes them: [`baked`]). As well as the generators here, it has what
//! they're made with and of: the mazes ([`maze`] on the tilings of
//! [`geometry`], built into meshes by [`build`] and [`mesher`]), the
//! collision world that says what's solid ([`collision`]), structures of
//! props ([`structures`]), and the body they're made to fit ([`body`]).
//!
//! Procedural worlds ([`Kind`]), sorted into categories ([`Group`]):
//! landscapes (terrain, a mountain with a path round it, a canyon, caves, a
//! floor of rolling waves), those in the sky (floating islands, a
//! staircase of blocks, pillars hanging over far-off ground, planetoids
//! that each pull towards themselves: [`pull`]), the built
//! (cities, a megastructure, a castle), tracks (a floating course, surf
//! maps, a skate park) and two for testing the physics on (a field of
//! towers, a proving ground:
//! `testbed`); and the hand-made ones ([`Preset`]).
//!
//! Every generator returns render meshes, collision triangles and a
//! navigation graph (and some, props to stand on it: [`World::build`]). The graph's nodes play the part a maze's cells do: the
//! player starts on one, the goal sits on the one farthest away along the
//! graph, and they drive cell tracking, path hints and where you respawn
//! after a fall.

pub mod additions;
pub mod baked;
pub mod body;
pub mod build;
pub mod building;
mod canyon;
mod castle;
mod caves;
mod city;
pub mod collision;
mod columns;
mod course;
pub mod floorplan;
pub mod geometry;
pub mod lighting;
pub mod interior;
mod islands;
mod megastructure;
pub mod maze;
pub mod mesh;
pub mod mesher;
mod metro;
mod mountain;
mod noise;
mod planetoids;
pub mod pull;
pub mod reshape;
mod skate;
mod stairs;
pub mod structures;
pub mod surf;
mod terrain;
mod testbed;
mod valley;
pub mod warp;
mod waves;

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::sync::OnceLock;

use bevy_math::{Vec2, Vec3, Vec3Swizzles};

pub use canyon::CanyonSettings;
pub use castle::CastleSettings;
pub use caves::CaveSettings;
pub use city::{CityLayout, CitySettings};
pub use columns::ColumnSettings;
pub use course::{Barrier, CourseSettings};
pub use islands::{IslandLayout, IslandSettings, IslandShape, PathStyle};
pub use megastructure::MegaSettings;
pub use mesh::{MAT_COUNT, Mat, Pane};
pub use mountain::MountainSettings;
pub use planetoids::{PlanetoidSettings, Shell};
pub use skate::SkateSettings;
pub use stairs::{BlockShape, StairPattern, StairSettings};
pub use surf::SurfSettings;
pub use terrain::{TerrainSettings, TerrainStyle};
pub use testbed::{ProvingSettings, TowerSettings};
pub use waves::{Floor, WaveSettings};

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
    Staircase,
    Columns,
    Mountain,
    Waves,
    Canyon,
    Caves,
    Castle,
    Skate,
    Planetoids,
    /// For testing the physics on.
    Towers,
    Proving,
}

impl Kind {
    /// Every kind, category by category ([`Group::kinds`]).
    pub const ALL: [Kind; 17] = [
        Kind::Terrain,
        Kind::Mountain,
        Kind::Canyon,
        Kind::Caves,
        Kind::Waves,
        Kind::Islands,
        Kind::Staircase,
        Kind::Columns,
        Kind::Planetoids,
        Kind::City,
        Kind::Megastructure,
        Kind::Castle,
        Kind::Course,
        Kind::Surf,
        Kind::Skate,
        Kind::Towers,
        Kind::Proving,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Islands => "Floating islands",
            Kind::Terrain => "Terrain",
            Kind::City => "City",
            Kind::Megastructure => "Megastructure",
            Kind::Course => "Floating course",
            Kind::Surf => "Surf",
            Kind::Staircase => "Staircase",
            Kind::Columns => "Columns",
            Kind::Mountain => "Mountain",
            Kind::Waves => "Waves",
            Kind::Canyon => "Canyon",
            Kind::Caves => "Caves",
            Kind::Castle => "Castle",
            Kind::Skate => "Skate park",
            Kind::Planetoids => "Planetoids",
            Kind::Towers => "Towers",
            Kind::Proving => "Proving ground",
        }
    }

    /// Under a roof all over (caves): no sky's seen from it, and it's as
    /// dark as a maze with a ceiling (the game's `MazeSettings::enclosed`).
    pub fn roofed(self) -> bool {
        self == Kind::Caves
    }

    /// The category it's sorted into.
    pub fn group(self) -> Group {
        Group::ALL.into_iter().find(|g| g.kinds().contains(&self)).unwrap_or_default()
    }
}

/// The categories the kinds of world are sorted into, to pick one by: each
/// kind is in one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Group {
    /// Ground to roam over.
    #[default]
    Landscapes,
    /// Hanging in the air, a fall off every edge.
    Sky,
    /// Streets and buildings.
    Built,
    /// Made to be ridden along.
    Tracks,
    /// For testing the physics on.
    Tests,
}

impl Group {
    pub const ALL: [Group; 5] = [Group::Landscapes, Group::Sky, Group::Built, Group::Tracks, Group::Tests];

    pub fn name(self) -> &'static str {
        match self {
            Group::Landscapes => "Landscapes",
            Group::Sky => "Sky",
            Group::Built => "Built",
            Group::Tracks => "Tracks",
            Group::Tests => "Tests",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Group::Landscapes => "Ground to roam, drive and fly over, and to reshape.",
            Group::Sky => "Things hanging in the air, to cross on foot: off any edge is a fall (but for planetoids, each with a down of its own).",
            Group::Built => "Streets and buildings, to go into and climb.",
            Group::Tracks => "Made to be ridden: a road, ramps to surf, a park to skate.",
            Group::Tests => "Flat ground with things built of props standing ready, for trying the physics on.",
        }
    }

    /// Its kinds of world, in the order they're listed.
    pub fn kinds(self) -> &'static [Kind] {
        match self {
            Group::Landscapes => &[Kind::Terrain, Kind::Mountain, Kind::Canyon, Kind::Caves, Kind::Waves],
            Group::Sky => &[Kind::Islands, Kind::Staircase, Kind::Columns, Kind::Planetoids],
            Group::Built => &[Kind::City, Kind::Megastructure, Kind::Castle],
            Group::Tracks => &[Kind::Course, Kind::Surf, Kind::Skate],
            Group::Tests => &[Kind::Towers, Kind::Proving],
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
    pub stairs: StairSettings,
    pub columns: ColumnSettings,
    pub mountain: MountainSettings,
    pub waves: WaveSettings,
    pub canyon: CanyonSettings,
    pub caves: CaveSettings,
    pub castle: CastleSettings,
    pub skate: SkateSettings,
    pub planetoids: PlanetoidSettings,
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
            stairs: StairSettings::default(),
            columns: ColumnSettings::default(),
            mountain: MountainSettings::default(),
            waves: WaveSettings::default(),
            canyon: CanyonSettings::default(),
            caves: CaveSettings::default(),
            castle: CastleSettings::default(),
            skate: SkateSettings::default(),
            planetoids: PlanetoidSettings::default(),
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
            Kind::Staircase => format!("Staircase ({})", self.stairs.pattern.name()),
            Kind::Columns => Kind::Columns.name().to_string(),
            Kind::Mountain => format!("Mountain ({:.0} m)", self.mountain.height),
            Kind::Waves => Kind::Waves.name().to_string(),
            Kind::Canyon => format!("Canyon ({:.0} m deep)", self.canyon.depth),
            Kind::Caves => Kind::Caves.name().to_string(),
            Kind::Castle => Kind::Castle.name().to_string(),
            Kind::Skate => Kind::Skate.name().to_string(),
            Kind::Planetoids => match self.planetoids.shell {
                Shell::None => Kind::Planetoids.name().to_string(),
                shell => format!("Planetoids ({})", shell.name().to_lowercase()),
            },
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
    /// How wide the way is at its narrowest (m): through a doorway, along a
    /// corridor (out of doors, as wide as can be). Those wider than that
    /// don't plan through it.
    pub width: f32,
}

/// Places the player can be (on the ground), and walkable ways between them.
#[derive(Default)]
pub struct NavGraph {
    pub nodes: Vec<Vec3>,
    pub edges: Vec<NavEdge>,
    /// Per node: (edge, neighbour).
    pub adj: Vec<Vec<(u32, u32)>>,
    /// Per node: inside a building (or on its roof, or just outside its
    /// door), where nothing's put down at the start, nor the start and the
    /// goal.
    pub indoor: Vec<bool>,
    /// Per node: under a roof (indoors, not on a roof or outside a door),
    /// where flies go by the routes rather than over everything.
    pub covered: Vec<bool>,
    /// Per node: which building it's in (all of one joined up inside, by
    /// one of its nodes; none out of doors). A way from one place to
    /// another goes through no other building.
    pub building: Vec<u32>,
    /// With no one way up for all of it (a world of planetoids: see
    /// [`pull`]), the nearest node is the nearest, heights counting no
    /// more than across ([`NavGraph::nearest`]).
    pub even: bool,
    /// The nodes binned by where they are across, for [`NavGraph::nearest`]:
    /// made the first time it's wanted, and again once more are added.
    grid: OnceLock<NodeGrid>,
    /// Nodes taken out ([`NavGraph::retire`]), to be the next ones added.
    free: Vec<u32>,
}

/// Nav nodes binned into square columns by where they are across (x and z),
/// those in each column by index, so [`NavGraph::nearest`] need only look
/// in the columns about a point rather than at every node.
struct NodeGrid {
    /// How many nodes it was made for; none if any of them isn't finite.
    count: Option<usize>,
    /// The corner of the first column, how wide each is, and how many there
    /// are each way.
    min: Vec2,
    cell: f32,
    dims: (usize, usize),
    /// Column `i`'s nodes are `items[starts[i]..starts[i + 1]]`.
    starts: Vec<u32>,
    items: Vec<u32>,
}

impl NodeGrid {
    fn new(nodes: &[Vec3]) -> NodeGrid {
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for p in nodes {
            lo = lo.min(p.xz());
            hi = hi.max(p.xz());
        }
        let finite = !nodes.is_empty() && nodes.iter().all(|p| p.is_finite());
        if !finite {
            return NodeGrid { count: None, min: Vec2::ZERO, cell: 1.0, dims: (0, 0), starts: Vec::new(), items: Vec::new() };
        }
        // About four nodes to a column, spread evenly.
        let size = (hi - lo).max(Vec2::ONE);
        let cell = (size.x * size.y * 4.0 / nodes.len() as f32).sqrt().max(0.5);
        let dims = (((size.x / cell) as usize + 1).min(4096), ((size.y / cell) as usize + 1).min(4096));
        let mut grid = NodeGrid { count: Some(nodes.len()), min: lo, cell, dims, starts: vec![0; dims.0 * dims.1 + 1], items: Vec::new() };
        let columns: Vec<usize> = nodes.iter().map(|p| grid.column(p.xz())).collect();
        for &c in &columns {
            grid.starts[c + 1] += 1;
        }
        for c in 0..dims.0 * dims.1 {
            grid.starts[c + 1] += grid.starts[c];
        }
        let mut fill = grid.starts.clone();
        grid.items = vec![0; nodes.len()];
        for (k, &c) in columns.iter().enumerate() {
            grid.items[fill[c] as usize] = k as u32;
            fill[c] += 1;
        }
        grid
    }

    /// Which column `p` (across) is in, or the nearest one to it.
    fn at(&self, p: Vec2) -> (usize, usize) {
        let i = ((p - self.min) / self.cell).max(Vec2::ZERO);
        ((i.x as usize).min(self.dims.0 - 1), (i.y as usize).min(self.dims.1 - 1))
    }

    fn column(&self, p: Vec2) -> usize {
        let (x, z) = self.at(p);
        z * self.dims.0 + x
    }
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
        self.grid.take();
        if let Some(k) = self.free.pop() {
            let i = k as usize;
            (self.nodes[i], self.indoor[i], self.covered[i], self.building[i]) = (p, false, false, u32::MAX);
            return k;
        }
        self.nodes.push(p);
        self.adj.push(Vec::new());
        self.indoor.push(false);
        self.covered.push(false);
        self.building.push(u32::MAX);
        self.grid.take();
        (self.nodes.len() - 1) as u32
    }

    /// Nodes `gone` taken out of the graph (a building's, about to be laid
    /// again): no way goes to or from them any more, and they're the
    /// first to be given out when nodes are added ([`NavGraph::add_node`]).
    /// (They stay where they were until then; call [`NavGraph::settle`]
    /// once what's to be added has been.)
    pub fn retire(&mut self, gone: &[u32]) {
        let mut out = vec![false; self.nodes.len()];
        for &k in gone {
            out[k as usize] = true;
        }
        for &k in gone {
            for (e, _) in std::mem::take(&mut self.adj[k as usize]) {
                // (Its edges go nowhere, for whoever looks through them all.)
                let edge = &mut self.edges[e as usize];
                (edge.a, edge.b, edge.cost) = (k, k, 0.0);
                edge.via.clear();
            }
        }
        for (k, adj) in self.adj.iter_mut().enumerate() {
            if !out[k] {
                adj.retain(|(_, to)| !out[*to as usize]);
            }
        }
        self.free.extend(gone.iter().rev());
        self.grid.take();
    }

    /// The nodes taken out and not given out again put where `at` is (or,
    /// with none given, each where the nearest node out of doors is), a
    /// way of no length between them: there are no nodes that are nowhere.
    pub fn settle(&mut self, at: Option<u32>) {
        for k in std::mem::take(&mut self.free) {
            // (Out of the way while its place is looked for.)
            let was = self.nodes[k as usize];
            self.indoor[k as usize] = true;
            let Some(to) = at.or_else(|| self.nearest_outdoors(was)).filter(|to| *to != k) else { continue };
            let i = to as usize;
            (self.nodes[k as usize], self.indoor[k as usize], self.covered[k as usize], self.building[k as usize]) = (self.nodes[i], self.indoor[i], self.covered[i], self.building[i]);
            self.add_edge_cost(k, to, Vec::new(), 0.0);
        }
        self.grid.take();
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
        self.edges.push(NavEdge { a, b, via, cost, jumps: false, width: f32::INFINITY });
        self.adj[a as usize].push((e, b));
        self.adj[b as usize].push((e, a));
    }

    /// [`NavGraph::add_edge`], only so wide (m) at its narrowest.
    pub fn add_narrow(&mut self, a: u32, b: u32, via: Vec<Vec3>, width: f32) {
        self.add_edge(a, b, via);
        self.edges.last_mut().unwrap().width = width;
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
        self.edges.push(NavEdge { a, b, via, cost, jumps: false, width: f32::INFINITY });
        self.adj[a as usize].push((e, b));
    }

    /// Cheapest cost to every node, and the edge it's reached by.
    pub fn dijkstra(&self, from: u32) -> (Vec<f32>, Vec<u32>) {
        self.search(from, None, 0.0)
    }

    /// [`NavGraph::dijkstra`], stopping once it gets to `until` if given:
    /// by then the way there is settled (whatever it finds later is no
    /// nearer), though the rest may not be. Heading for `until`, those
    /// nearer it in a straight line are looked at first (A*: no edge costs
    /// less than the straight way along it), and only through the buildings
    /// it starts or ends in ([`NavGraph::building`]).
    /// (Only along edges at least `wide`.)
    fn search(&self, from: u32, until: Option<u32>, wide: f32) -> (Vec<f32>, Vec<u32>) {
        let n = self.nodes.len();
        let ends = until.map(|t| [from, t].map(|k| self.building.get(k as usize).copied().unwrap_or(u32::MAX)));
        let through = |k: u32| ends.is_none_or(|e| self.building.get(k as usize).is_none_or(|b| *b == u32::MAX || e.contains(b)));
        let mut dist = vec![f32::INFINITY; n];
        let mut via = vec![u32::MAX; n];
        let mut done = vec![false; n];
        let mut heap = BinaryHeap::new();
        // (A shade under the straight way, for rounding.)
        let goal = until.map(|t| self.nodes[t as usize]);
        let left = |k: u32| goal.map_or(0.0, |g| self.nodes[k as usize].distance(g) * 0.999);
        dist[from as usize] = 0.0;
        heap.push(Queued(left(from), from));
        while let Some(Queued(_, c)) = heap.pop() {
            if std::mem::replace(&mut done[c as usize], true) {
                continue;
            }
            if Some(c) == until {
                break;
            }
            let d = dist[c as usize];
            for &(e, nb) in &self.adj[c as usize] {
                let edge = &self.edges[e as usize];
                if edge.width < wide || !through(nb) {
                    continue;
                }
                let nd = d + edge.cost;
                if nd < dist[nb as usize] {
                    dist[nb as usize] = nd;
                    via[nb as usize] = e;
                    heap.push(Queued(nd + left(nb), nb));
                }
            }
        }
        (dist, via)
    }

    /// Nodes along the cheapest way from `from` to `to` (empty if none).
    pub fn path(&self, from: u32, to: u32) -> Vec<u32> {
        self.path_for(from, to, 0.0)
    }

    /// [`NavGraph::path`] for something `wide` across: not through ways
    /// narrower than that.
    pub fn path_for(&self, from: u32, to: u32, wide: f32) -> Vec<u32> {
        let (dist, via) = self.search(from, Some(to), wide);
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

    /// How many times over a difference in height counts (squared), finding
    /// the nearest node.
    fn tall(&self) -> f32 {
        if self.even { 1.0 } else { 4.0 }
    }

    /// The node nearest to `p`, counting height differences double so the
    /// ground under a bridge doesn't win over the bridge (of those as near,
    /// the first; not where there's no one way up: [`NavGraph::even`]). It looks in the grid's columns about `p`, ring by ring
    /// outwards, until those further out are further across than the
    /// nearest found so far is all told.
    pub fn nearest(&self, p: Vec3) -> Option<u32> {
        self.nearest_where(p, |_| true)
    }

    /// [`NavGraph::nearest`] of those out of doors (see
    /// [`NavGraph::indoor`]).
    pub fn nearest_outdoors(&self, p: Vec3) -> Option<u32> {
        self.nearest_where(p, |k| !self.indoor[k as usize])
    }

    /// [`NavGraph::nearest`] of those that are `wanted`.
    fn nearest_where(&self, p: Vec3, wanted: impl Fn(u32) -> bool) -> Option<u32> {
        let grid = self.grid.get_or_init(|| NodeGrid::new(&self.nodes));
        if grid.count != Some(self.nodes.len()) || !p.is_finite() {
            return self.nearest_of_all(p, wanted);
        }
        let tall = self.tall();
        let key = |n: &Vec3| {
            let d = *n - p;
            d.x * d.x + d.z * d.z + tall * d.y * d.y
        };
        let (cx, cz) = grid.at(p.xz());
        let (nx, nz) = (grid.dims.0 as isize, grid.dims.1 as isize);
        let (cx, cz) = (cx as isize, cz as isize);
        // (Allowing for rounding in where the columns' edges are.)
        let slack = 1e-3 + grid.cell * 1e-3;
        let mut best: Option<(f32, u32)> = None;
        for r in 0.. {
            let (x0, x1, z0, z1) = (cx - r, cx + r, cz - r, cz + r);
            for z in z0.max(0)..=z1.min(nz - 1) {
                // The ring: all of its first and last rows, the two ends of the others.
                let step = if z == z0 || z == z1 { 1 } else { (x1 - x0).max(1) as usize };
                for x in (x0..=x1).step_by(step).filter(|x| (0..nx).contains(x)) {
                    let c = z as usize * grid.dims.0 + x as usize;
                    for &k in grid.items[grid.starts[c] as usize..grid.starts[c + 1] as usize].iter().filter(|k| wanted(**k)) {
                        let d = key(&self.nodes[k as usize]);
                        if best.is_none_or(|(b, i)| d < b || (d == b && k < i)) {
                            best = Some((d, k));
                        }
                    }
                }
            }
            // How far across anything in the columns not looked in yet is.
            let edge = |i: isize, axis: usize| grid.min[axis] + i as f32 * grid.cell;
            let beyond = [
                (x0 > 0).then(|| p.x - edge(x0, 0)),
                (x1 < nx - 1).then(|| edge(x1 + 1, 0) - p.x),
                (z0 > 0).then(|| p.z - edge(z0, 1)),
                (z1 < nz - 1).then(|| edge(z1 + 1, 1) - p.z),
            ];
            let Some(gap) = beyond.into_iter().flatten().reduce(f32::min) else { break };
            let gap = gap - slack;
            if best.is_some_and(|(b, _)| gap > 0.0 && gap * gap > b) {
                break;
            }
        }
        best.map(|(_, k)| k)
    }

    /// The nodes within `reach` of `p` across (and as near up and down as
    /// [`NavGraph::nearest`] counts it), nearest first.
    pub fn near(&self, p: Vec3, reach: f32) -> Vec<u32> {
        let grid = self.grid.get_or_init(|| NodeGrid::new(&self.nodes));
        let tall = self.tall();
        let key = |n: &Vec3| {
            let d = *n - p;
            d.x * d.x + d.z * d.z + tall * d.y * d.y
        };
        let mut found: Vec<(f32, u32)> = Vec::new();
        if grid.count != Some(self.nodes.len()) || !p.is_finite() {
            found.extend((0..self.nodes.len() as u32).map(|k| (key(&self.nodes[k as usize]), k)));
        } else {
            let ((x0, z0), (x1, z1)) = (grid.at(p.xz() - Vec2::splat(reach)), grid.at(p.xz() + Vec2::splat(reach)));
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let c = z * grid.dims.0 + x;
                    found.extend(grid.items[grid.starts[c] as usize..grid.starts[c + 1] as usize].iter().map(|&k| (key(&self.nodes[k as usize]), k)));
                }
            }
        }
        found.retain(|(d, _)| *d <= reach * reach);
        found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        found.into_iter().map(|(_, k)| k).collect()
    }

    /// [`NavGraph::nearest_where`], looking at every node.
    fn nearest_of_all(&self, p: Vec3, wanted: impl Fn(u32) -> bool) -> Option<u32> {
        let tall = self.tall();
        let key = |n: &Vec3| {
            let d = *n - p;
            d.x * d.x + d.z * d.z + tall * d.y * d.y
        };
        (0..self.nodes.len() as u32).filter(|k| wanted(*k)).min_by(|&a, &b| key(&self.nodes[a as usize]).total_cmp(&key(&self.nodes[b as usize])))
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
    /// Triangles of the meshes drawn just over what's solid, not solid
    /// themselves (a city's paving, asphalt, markings and grass, a few
    /// centimetres up): what's laid over the world like a sticker (a
    /// bullet hole, a scorch: the game's `effects`) is laid over these as
    /// well, or it would be under them.
    pub decals: Vec<[Vec3; 3]>,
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
    /// as in the old shooters (the game's `player`).
    pub surf: bool,
    /// Props it's built with, standing on it (or dropped onto it) when
    /// it's made: the world's own, gone with it.
    pub build: Build,
    /// The lamps' light baked into an atlas (the meshes' second UVs point
    /// into it), if there are lamps; and the lamps (see [`lighting`]).
    pub lightmap: Option<lighting::Baked>,
    pub lamps: Vec<lighting::Lamp>,
    /// Vehicles are parked at the start (if the settings want them): there's
    /// somewhere to drive.
    pub park: bool,
    /// Below this height, whatever's fallen has fallen off the world (none:
    /// a way under the lowest of it, see the game's `CurrentWorld::fall_limit`).
    pub fall: Option<f32>,
    /// How far it's to be seen, out to where the fog hides everything
    /// (none: by its size).
    pub sight: Option<f32>,
    /// A floor that moves (its triangles the first of [`World::collision`]:
    /// see the game's `swell`).
    pub floor: Option<Floor>,
    /// Its buildings that are kept as rooms and what joins them (see
    /// [`building`]); and each as it's built: its own meshes (not among
    /// [`World::meshes`]), and which of [`World::collision`],
    /// [`World::panes`] and [`World::lamps`] are its own.
    pub buildings: Vec<building::Building>,
    pub built: Vec<building::Built>,
    /// Which way is down in it: straight down everywhere, but in a world
    /// with masses of its own ([`pull`]).
    pub pull: pull::Field,
}

impl World {
    /// Its buildings that aren't built yet (a world just read: see
    /// [`baked`]), built: each one's meshes kept in [`World::built`], and
    /// what's solid of it, its panes of glass and its lamps put with the
    /// world's.
    pub fn raise(&mut self) {
        let from = self.built.len();
        for (building, raised) in self.buildings[from..].iter().zip(building::raise_all(&self.buildings[from..])) {
            self.built.push(raised.settle(building, &mut self.collision, &mut self.panes, &mut self.lamps).0);
        }
    }

    /// Where nav node `k` is, on the ground as it is now (where a floor
    /// moves, its height there now: the nodes are at its middle height).
    pub fn floor_at(&self, k: u32) -> Vec3 {
        let p = self.nav.nodes[k as usize];
        match &self.floor {
            Some(floor) => Vec3::new(p.x, floor.height_now(Vec2::new(p.x, p.z)), p.z),
            None => p,
        }
    }
}

/// "1 bridge", "3 bridges".
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Wrap up a generator's output: the goal goes on `goal`, or else the node
/// farthest from `start` along the graph, and the player looks along the
/// way there.
fn finish(mut b: Builder, nav: NavGraph, start: u32, goal: Option<u32>, summary: String, details: String) -> World {
    // The lamps' light, baked (if there are any).
    let lightmap = lighting::bake(&mut b);
    // (The buildings' lamps after the rest.)
    let mut lamps = std::mem::take(&mut b.lights.lamps);
    for built in &mut b.built {
        built.lamps = built.lamps.start + lamps.len() as u32..built.lamps.end + lamps.len() as u32;
    }
    lamps.extend(std::mem::take(&mut b.raised));
    let (dist, _) = nav.dijkstra(start);
    // (Out of doors.)
    let goal = goal.unwrap_or_else(|| {
        (0..nav.nodes.len())
            .filter(|&i| dist[i].is_finite() && !nav.indoor[i])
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
        buildings: std::mem::take(&mut b.buildings),
        built: std::mem::take(&mut b.built),
        meshes: b.bufs,
        collision: b.collision,
        decals: b.decals,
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
        lightmap,
        lamps,
        park: true,
        fall: None,
        sight: None,
        floor: None,
        pull: pull::Field::default(),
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

    /// Its short name, which its baked copy goes by (see [`baked`]).
    pub fn key(self) -> &'static str {
        match self {
            Preset::Valley => "valley",
            Preset::City => "city",
        }
    }

    /// Made from scratch.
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
        Kind::Staircase => stairs::generate(&s.stairs, seed),
        Kind::Columns => columns::generate(&s.columns, seed),
        Kind::Mountain => mountain::generate(&s.mountain, seed),
        Kind::Waves => waves::generate(&s.waves, seed),
        Kind::Canyon => canyon::generate(&s.canyon, seed),
        Kind::Caves => caves::generate(&s.caves, seed),
        Kind::Castle => castle::generate(&s.castle, seed),
        Kind::Skate => skate::generate(&s.skate, seed),
        Kind::Planetoids => planetoids::generate(&s.planetoids, seed),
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
        for (count, walls, stuff) in [(12, true, None), (3, false, Some(crate::structures::Stuff::Steel)), (40, true, None)] {
            let towers = TowerSettings { count, walls, stuff, ..TowerSettings::default() };
            v.push((format!("towers {count} {walls}"), ProcSettings { kind: Kind::Towers, towers, ..ProcSettings::default() }));
        }
        for (pattern, shape) in [
            (StairPattern::Corner, BlockShape::Square),
            (StairPattern::Spiral, BlockShape::Round),
            (StairPattern::Stairwell, BlockShape::Hexagon),
            (StairPattern::Pyramid, BlockShape::Hexagon),
            (StairPattern::Terraces, BlockShape::Hexagon),
        ] {
            let stairs = StairSettings { pattern, shape, long: 10, ..StairSettings::default() };
            v.push((format!("staircase {pattern:?} {shape:?}"), ProcSettings { kind: Kind::Staircase, stairs, ..ProcSettings::default() }));
        }
        for (count, gap, shape) in [(40, 1.8, BlockShape::Round), (150, 0.3, BlockShape::Square), (300, 14.0, BlockShape::Hexagon)] {
            let columns = ColumnSettings { count, gap, shape, ..ColumnSettings::default() };
            v.push((format!("columns {count} {gap}"), ProcSettings { kind: Kind::Columns, columns, ..ProcSettings::default() }));
        }
        for (height, friendliness) in [(400.0, 1.0), (150.0, 0.0), (900.0, 0.5)] {
            let mountain = MountainSettings { height, friendliness, ..MountainSettings::default() };
            v.push((format!("mountain {height} {friendliness}"), ProcSettings { kind: Kind::Mountain, mountain, ..ProcSettings::default() }));
        }
        for (trains, dynamic) in [(3, true), (1, false), (6, true)] {
            let waves = WaveSettings { trains, dynamic, extent: 120.0, ..WaveSettings::default() };
            v.push((format!("waves {trains} {dynamic}"), ProcSettings { kind: Kind::Waves, waves, ..ProcSettings::default() }));
        }
        for (size, depth, branches, stream) in [(512.0, 50.0, 4, true), (256.0, 20.0, 2, false), (640.0, 90.0, 8, true)] {
            let canyon = CanyonSettings { size, depth, branches, stream, ..CanyonSettings::default() };
            v.push((format!("canyon {size} {depth}"), ProcSettings { kind: Kind::Canyon, canyon, ..ProcSettings::default() }));
        }
        for (chambers, size, descent, water) in [(14, 22.0, 40.0, 0.8), (3, 10.0, 0.0, 0.0), (30, 34.0, 120.0, 3.0)] {
            let caves = CaveSettings { chambers, size, descent, water, ..CaveSettings::default() };
            v.push((format!("caves {chambers} {size}"), ProcSettings { kind: Kind::Caves, caves, ..ProcSettings::default() }));
        }
        for (size, sides, round, moat) in [(90.0, 6, true, true), (60.0, 4, false, false), (160.0, 8, true, true)] {
            let castle = CastleSettings { size, sides, round, moat, ..CastleSettings::default() };
            v.push((format!("castle {size} {sides}"), ProcSettings { kind: Kind::Castle, castle, ..ProcSettings::default() }));
        }
        for (size, height, bowls, obstacles) in [(70.0, 2.2, 1, 0.6), (40.0, 1.0, 0, 0.0), (140.0, 3.6, 3, 1.0)] {
            let skate = SkateSettings { size, height, bowls, obstacles, ..SkateSettings::default() };
            v.push((format!("skate park {size} {height}"), ProcSettings { kind: Kind::Skate, skate, ..ProcSettings::default() }));
        }
        for (count, shell, bridges) in [(7, Shell::None, true), (5, Shell::Bowl, true), (6, Shell::Capped, true), (8, Shell::None, false)] {
            let planetoids = PlanetoidSettings { count, shell, bridges, gap: 4.0, shell_radius: 70.0, shell_length: 180.0, ..PlanetoidSettings::default() };
            v.push((format!("planetoids {count} {shell:?} {bridges}"), ProcSettings { kind: Kind::Planetoids, planetoids, ..ProcSettings::default() }));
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
    fn every_kind_of_world_is_in_one_category() {
        let sorted: Vec<Kind> = Group::ALL.iter().flat_map(|g| g.kinds().iter().copied()).collect();
        assert_eq!(sorted, Kind::ALL, "the kinds, category by category");
        for (k, kind) in Kind::ALL.into_iter().enumerate() {
            assert!(!Kind::ALL[..k].contains(&kind), "{kind:?} twice");
            assert!(kind.group().kinds().contains(&kind));
        }
        assert!(Group::ALL.iter().all(|g| !g.kinds().is_empty() && !g.about().is_empty()));
        // (The match in `Kind::name` is what says a kind's been left out of
        // `Kind::ALL`: one more arm than there are kinds listed.)
        assert_eq!(Kind::default().group(), Group::Sky);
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
    fn the_nearest_node_through_the_grid_is_the_nearest_of_all() {
        // Anywhere about the world and well outside it, on nodes (ties
        // between those as near) and just off them, it's the same one.
        let mut rng = crate::maze::Rng::new(5);
        let mut r = |lo: f32, hi: f32| lo + (hi - lo) * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        let worlds = variants().into_iter().step_by(3).map(|(label, s)| (label, generate(&s, 1).unwrap()));
        for (label, w) in worlds.chain(Preset::ALL.map(|p| (p.name().to_string(), p.generate().unwrap()))) {
            let (lo, hi) = (w.min - Vec3::splat(30.0), w.max + Vec3::splat(30.0));
            let mut points: Vec<Vec3> = (0..2000).map(|_| Vec3::new(r(lo.x, hi.x), r(lo.y, hi.y), r(lo.z, hi.z))).collect();
            let every = (w.nav.nodes.len() / 1000).max(3);
            points.extend(w.nav.nodes.iter().step_by(every).flat_map(|n| [*n, *n + Vec3::new(r(-2.0, 2.0), r(-1.0, 1.0), r(-2.0, 2.0))]));
            points.extend([w.min - Vec3::splat(500.0), w.max + Vec3::new(900.0, 0.0, -700.0), Vec3::ZERO]);
            for p in points {
                assert_eq!(w.nav.nearest(p), w.nav.nearest_of_all(p, |_| true), "{label}: at {p}");
            }
        }
    }

    #[test]
    fn the_way_found_stopping_at_the_goal_is_as_short_as_any_over_the_whole_graph() {
        // (Heading for the goal: of ways as short, it may find another.)
        let mut rng = crate::maze::Rng::new(6);
        let worlds = variants().into_iter().step_by(3).map(|(label, s)| (label, generate(&s, 2).unwrap()));
        for (label, w) in worlds.chain(Preset::ALL.map(|p| (p.name().to_string(), p.generate().unwrap()))) {
            let n = w.nav.nodes.len();
            // (Fewer in a city full of buildings gone into.)
            for _ in 0..if n > 20_000 { 40 } else { 300 } {
                let (from, to) = (rng.below(n) as u32, rng.below(n) as u32);
                let (dist, _) = w.nav.dijkstra(from);
                let path = w.nav.path(from, to);
                if !dist[to as usize].is_finite() {
                    assert!(path.is_empty(), "{label}: {from} to {to}, where there's no way");
                    continue;
                }
                assert!(path.first() == Some(&from) && path.last() == Some(&to), "{label}: {from} to {to}: {path:?}");
                // (Each step along an edge from one to the next, the
                // cheapest there is.)
                let step = |a: u32, b: u32| w.nav.adj[a as usize].iter().filter(|(_, nb)| *nb == b).map(|(e, _)| w.nav.edges[*e as usize].cost).reduce(f32::min);
                let cost: f32 = path.windows(2).map(|p| step(p[0], p[1]).expect("a step along no edge")).sum();
                let best = dist[to as usize];
                assert!((cost - best).abs() <= 1e-3 * best.max(1.0), "{label}: {from} to {to} costs {cost}, not {best}");
            }
            assert_eq!(w.nav.path(w.start, w.start), vec![w.start], "{label}");
        }
    }

    #[test]
    fn same_seed_same_world() {
        // (Every fourth, and all of the newest kinds.)
        let newest = |label: &str| ["canyon", "caves", "castle", "skate", "planetoids"].iter().any(|kind| label.starts_with(kind));
        for (_, (label, s)) in variants().into_iter().enumerate().filter(|(k, (label, _))| k % 4 == 0 || newest(label)) {
            let (a, b) = (generate(&s, 9).unwrap(), generate(&s, 9).unwrap());
            assert!(a.collision == b.collision && a.goal == b.goal, "{label}");
            assert!(a.nav.nodes == b.nav.nodes && a.build == b.build, "{label}: the places or the props differ");
            // And of these, another seed makes another world (some kinds
            // are the same but for their colours).
            assert!(!newest(&label) || a.collision != generate(&s, 10).unwrap().collision, "{label}: the same whatever the seed");
        }
    }
}

