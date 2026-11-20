//! Maze generation on an arbitrary cell graph.

use std::collections::VecDeque;

use crate::geometry::Geometry;

/// Small, fast, deterministic PRNG (SplitMix64).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed ^ 0x2545_F491_4F6C_DD1D)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `0..n` (n > 0).
    pub fn below(&mut self, n: usize) -> usize {
        ((self.next_u64() as u128 * n as u128) >> 64) as usize
    }

    pub fn chance(&mut self, p: f32) -> bool {
        ((self.next_u64() >> 40) as f32 / (1u64 << 24) as f32) < p
    }

    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Algorithm {
    #[default]
    Backtracker,
    Prim,
    Kruskal,
    Wilson,
    HuntAndKill,
    GrowingTree,
}

impl Algorithm {
    pub const ALL: [Algorithm; 6] = [
        Algorithm::Backtracker,
        Algorithm::Prim,
        Algorithm::Kruskal,
        Algorithm::Wilson,
        Algorithm::HuntAndKill,
        Algorithm::GrowingTree,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Algorithm::Backtracker => "Recursive backtracker (long corridors)",
            Algorithm::Prim => "Prim (many short dead ends)",
            Algorithm::Kruskal => "Kruskal",
            Algorithm::Wilson => "Wilson (uniform)",
            Algorithm::HuntAndKill => "Hunt and kill",
            Algorithm::GrowingTree => "Growing tree (mixed)",
        }
    }
}

pub struct Maze {
    pub geo: Geometry,
    /// Per link: is there a passage?
    pub open: Vec<bool>,
    /// Per cell: (link, neighbour) pairs.
    pub adj: Vec<Vec<(u32, u32)>>,
    pub start: u32,
    pub goal: u32,
    /// Cells from start to goal.
    pub solution: Vec<u32>,
}

impl Maze {
    pub fn generate(geo: Geometry, algorithm: Algorithm, braid: f32, seed: u64) -> Maze {
        let n = geo.cells.len();
        let links: Vec<[u32; 2]> = geo.links.iter().map(|l| l.cells).collect();
        let adj = adjacency(n, &links);
        let mut rng = Rng::new(seed);
        let open = carve(&adj, &links, algorithm, braid, &mut rng);

        // Start in the lowest corner; the goal is the cell farthest away.
        let start = (0..n)
            .min_by(|&a, &b| {
                let key = |i: usize| {
                    let c = geo.cells[i].center;
                    c.y * 1000.0 + c.x + c.z
                };
                key(a).total_cmp(&key(b))
            })
            .unwrap_or(0) as u32;
        let solution = if n > 0 { vec![start] } else { Vec::new() };
        let mut maze = Maze { geo, open, adj, start, goal: start, solution };
        if n > 0 {
            let (dist, _) = maze.bfs(start);
            let goal = (0..n).max_by_key(|&i| dist[i]).unwrap_or(0) as u32;
            maze.goal = goal;
            maze.solution = maze.path(start, goal);
        }
        maze
    }

    /// Breadth-first search through open passages: (distance, parent).
    pub fn bfs(&self, from: u32) -> (Vec<u32>, Vec<u32>) {
        self.search(from, None)
    }

    /// [`Maze::bfs`], stopping once it gets to `until` if given (its parent,
    /// and theirs, are found by then; the rest may not be).
    fn search(&self, from: u32, until: Option<u32>) -> (Vec<u32>, Vec<u32>) {
        let n = self.geo.cells.len();
        let mut dist = vec![u32::MAX; n];
        let mut parent = vec![u32::MAX; n];
        let mut q = VecDeque::from([from]);
        dist[from as usize] = 0;
        while let Some(c) = q.pop_front() {
            if Some(c) == until {
                break;
            }
            for &(l, nb) in &self.adj[c as usize] {
                if self.open[l as usize] && dist[nb as usize] == u32::MAX {
                    dist[nb as usize] = dist[c as usize] + 1;
                    parent[nb as usize] = c;
                    q.push_back(nb);
                }
            }
        }
        (dist, parent)
    }

    /// Cells along the shortest way from `from` to `to` (empty if none).
    pub fn path(&self, from: u32, to: u32) -> Vec<u32> {
        let (dist, parent) = self.search(from, Some(to));
        if dist[to as usize] == u32::MAX {
            return Vec::new();
        }
        let mut path = vec![to];
        let mut c = to;
        while c != from {
            c = parent[c as usize];
            path.push(c);
        }
        path.reverse();
        path
    }

    /// The link joining two neighbouring cells.
    pub fn link_between(&self, a: u32, b: u32) -> Option<u32> {
        self.adj[a as usize].iter().find(|(_, nb)| *nb == b).map(|(l, _)| *l)
    }

    pub fn passage_count(&self) -> usize {
        self.open.iter().filter(|o| **o).count()
    }

    pub fn dead_ends(&self) -> usize {
        (0..self.adj.len()).filter(|&c| self.degree(c) == 1).count()
    }

    pub fn degree(&self, c: usize) -> usize {
        self.adj[c].iter().filter(|(l, _)| self.open[*l as usize]).count()
    }
}

/// Per node of a graph given by its links: (link, neighbour) pairs.
pub fn adjacency(n: usize, links: &[[u32; 2]]) -> Vec<Vec<(u32, u32)>> {
    let mut adj: Vec<Vec<(u32, u32)>> = vec![Vec::new(); n];
    for (li, [a, b]) in links.iter().enumerate() {
        adj[*a as usize].push((li as u32, *b));
        adj[*b as usize].push((li as u32, *a));
    }
    adj
}

/// Which links of a graph get a passage: a spanning tree grown by
/// `algorithm`, then a fraction `braid` of its dead ends joined into loops.
pub fn carve(adj: &[Vec<(u32, u32)>], links: &[[u32; 2]], algorithm: Algorithm, braid: f32, rng: &mut Rng) -> Vec<bool> {
    let mut open = vec![false; links.len()];
    if adj.is_empty() {
        return open;
    }
    match algorithm {
        Algorithm::Backtracker => growing_tree(adj, &mut open, rng, 1.0),
        Algorithm::GrowingTree => growing_tree(adj, &mut open, rng, 0.5),
        Algorithm::Prim => prim(adj, &mut open, rng),
        Algorithm::Kruskal => kruskal(adj.len(), links, &mut open, rng),
        Algorithm::Wilson => wilson(adj, &mut open, rng),
        Algorithm::HuntAndKill => hunt_and_kill(adj, &mut open, rng),
    }
    braid_dead_ends(adj, &mut open, rng, braid);
    open
}

/// Growing tree: `newest` = probability of extending from the newest cell
/// (1.0 = recursive backtracker), otherwise from a random cell in the list.
fn growing_tree(adj: &[Vec<(u32, u32)>], open: &mut [bool], rng: &mut Rng, newest: f32) {
    let n = adj.len();
    let mut visited = vec![false; n];
    let start = rng.below(n);
    visited[start] = true;
    let mut active = vec![start as u32];
    let mut options = Vec::new();
    while !active.is_empty() {
        let idx = if rng.chance(newest) { active.len() - 1 } else { rng.below(active.len()) };
        let c = active[idx] as usize;
        options.clear();
        options.extend(adj[c].iter().filter(|(_, nb)| !visited[*nb as usize]));
        if options.is_empty() {
            // `remove` (not `swap_remove`) keeps the newest cell at the end.
            active.remove(idx);
            continue;
        }
        let (l, nb) = options[rng.below(options.len())];
        open[l as usize] = true;
        visited[nb as usize] = true;
        active.push(nb);
    }
}

fn prim(adj: &[Vec<(u32, u32)>], open: &mut [bool], rng: &mut Rng) {
    let n = adj.len();
    let mut visited = vec![false; n];
    let start = rng.below(n);
    visited[start] = true;
    let mut frontier: Vec<(u32, u32)> = adj[start].clone();
    while !frontier.is_empty() {
        let (l, nb) = frontier.swap_remove(rng.below(frontier.len()));
        if visited[nb as usize] {
            continue;
        }
        visited[nb as usize] = true;
        open[l as usize] = true;
        frontier.extend(adj[nb as usize].iter().filter(|(_, x)| !visited[*x as usize]));
    }
}

fn kruskal(n: usize, links: &[[u32; 2]], open: &mut [bool], rng: &mut Rng) {
    fn find(p: &mut [u32], mut x: u32) -> u32 {
        while p[x as usize] != x {
            p[x as usize] = p[p[x as usize] as usize];
            x = p[x as usize];
        }
        x
    }
    let mut parent: Vec<u32> = (0..n as u32).collect();
    let mut order: Vec<usize> = (0..links.len()).collect();
    rng.shuffle(&mut order);
    for li in order {
        let [a, b] = links[li];
        let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
        if ra != rb {
            parent[ra as usize] = rb;
            open[li] = true;
        }
    }
}

fn wilson(adj: &[Vec<(u32, u32)>], open: &mut [bool], rng: &mut Rng) {
    let n = adj.len();
    let mut in_tree = vec![false; n];
    in_tree[rng.below(n)] = true;
    let mut next: Vec<(u32, u32)> = vec![(u32::MAX, u32::MAX); n];
    let mut order: Vec<usize> = (0..n).collect();
    rng.shuffle(&mut order);
    for s in order {
        if in_tree[s] || adj[s].is_empty() {
            continue;
        }
        // Random walk until hitting the tree; overwriting `next` erases loops.
        let mut c = s;
        while !in_tree[c] {
            let step = adj[c][rng.below(adj[c].len())];
            next[c] = step;
            c = step.1 as usize;
        }
        let mut c = s;
        while !in_tree[c] {
            in_tree[c] = true;
            let (l, nb) = next[c];
            open[l as usize] = true;
            c = nb as usize;
        }
    }
}

fn hunt_and_kill(adj: &[Vec<(u32, u32)>], open: &mut [bool], rng: &mut Rng) {
    let n = adj.len();
    let mut visited = vec![false; n];
    let mut c = rng.below(n);
    visited[c] = true;
    // Every cell below `low` is visited.
    let mut low = 0;
    let mut options = Vec::new();
    loop {
        // Kill: random walk into unvisited cells.
        options.clear();
        options.extend(adj[c].iter().filter(|(_, nb)| !visited[*nb as usize]));
        if !options.is_empty() {
            let (l, nb) = options[rng.below(options.len())];
            open[l as usize] = true;
            c = nb as usize;
            visited[c] = true;
            continue;
        }
        // Hunt: first unvisited cell bordering the visited region.
        while low < n && visited[low] {
            low += 1;
        }
        let mut found = false;
        for u in low..n {
            if visited[u] {
                continue;
            }
            options.clear();
            options.extend(adj[u].iter().filter(|(_, nb)| visited[*nb as usize]));
            if !options.is_empty() {
                let (l, _) = options[rng.below(options.len())];
                open[l as usize] = true;
                visited[u] = true;
                c = u;
                found = true;
                break;
            }
        }
        if !found {
            break;
        }
    }
}

/// Remove a fraction of dead ends by opening an extra wall, creating loops.
fn braid_dead_ends(adj: &[Vec<(u32, u32)>], open: &mut [bool], rng: &mut Rng, p: f32) {
    if p <= 0.0 {
        return;
    }
    let degree = |open: &[bool], c: usize| adj[c].iter().filter(|(l, _)| open[*l as usize]).count();
    let mut order: Vec<usize> = (0..adj.len()).collect();
    rng.shuffle(&mut order);
    for c in order {
        if degree(open, c) != 1 || !rng.chance(p) {
            continue;
        }
        let closed: Vec<(u32, u32)> = adj[c].iter().copied().filter(|(l, _)| !open[*l as usize]).collect();
        if closed.is_empty() {
            continue;
        }
        // Prefer joining two dead ends.
        let dead: Vec<(u32, u32)> = closed.iter().copied().filter(|(_, nb)| degree(open, *nb as usize) == 1).collect();
        let pool = if dead.is_empty() { &closed } else { &dead };
        let (l, _) = pool[rng.below(pool.len())];
        open[l as usize] = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::*;

    #[test]
    fn every_algorithm_makes_a_spanning_tree() {
        let params = [
            GenParams {
                dim: Dim::Two,
                tiling: Tiling::TruncatedTrihexagonal,
                honeycomb: Honeycomb::default(),
                orientation: Orientation::Upright,
                size: [12, 1, 9],
                cell_size: 4.0,
            },
            GenParams {
                dim: Dim::Three,
                tiling: Tiling::default(),
                honeycomb: Honeycomb::TetrahedraOctahedra,
                orientation: Orientation::VertexUp,
                size: [5, 4, 5],
                cell_size: 5.0,
            },
        ];
        for p in params {
            for alg in Algorithm::ALL {
                for seed in 0..4 {
                    let maze = Maze::generate(generate(&p), alg, 0.0, seed);
                    let n = maze.geo.cells.len();
                    assert_eq!(maze.passage_count(), n - 1, "{alg:?}: not a tree");
                    let (dist, _) = maze.bfs(maze.start);
                    assert!(dist.iter().all(|d| *d != u32::MAX), "{alg:?}: not connected");
                    assert_eq!(maze.solution.first(), Some(&maze.start));
                    assert_eq!(maze.solution.last(), Some(&maze.goal));
                }
            }
        }
    }

    #[test]
    fn the_way_found_stopping_at_the_goal_is_the_way_the_whole_search_finds() {
        for (tiling, braid) in [(Tiling::Square, 0.0), (Tiling::Hexagonal, 0.6), (Tiling::TruncatedTrihexagonal, 1.0)] {
            let p = GenParams { dim: Dim::Two, tiling, honeycomb: Honeycomb::default(), orientation: Orientation::Upright, size: [9, 1, 7], cell_size: 4.0 };
            let maze = Maze::generate(generate(&p), Algorithm::Prim, braid, 3);
            let n = maze.geo.cells.len() as u32;
            for from in 0..n {
                let (dist, parent) = maze.bfs(from);
                for to in 0..n {
                    let mut whole = vec![to];
                    while *whole.last().unwrap() != from {
                        whole.push(parent[*whole.last().unwrap() as usize]);
                    }
                    whole.reverse();
                    assert!(dist[to as usize] != u32::MAX);
                    assert_eq!(maze.path(from, to), whole, "{tiling:?}: {from} to {to}");
                }
            }
        }
    }

    #[test]
    fn braiding_adds_loops() {
        let p = GenParams {
            dim: Dim::Two,
            tiling: Tiling::Square,
            honeycomb: Honeycomb::default(),
            orientation: Orientation::Upright,
            size: [15, 1, 15],
            cell_size: 4.0,
        };
        let tree = Maze::generate(generate(&p), Algorithm::Prim, 0.0, 7);
        let braided = Maze::generate(generate(&p), Algorithm::Prim, 1.0, 7);
        assert!(braided.passage_count() > tree.passage_count());
        assert!(braided.dead_ends() < tree.dead_ends() / 4);
    }
}
