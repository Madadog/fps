//! The ways about buildings that can be gone into, for creatures to find
//! ([`super::interior`] lays them as it builds): each storey's floor plan
//! (its outline, the walls standing on it with their doorways, where there's
//! no floor to cross, as over a stairwell) gets nodes where they're wanted
//! (either side of each doorway, round the free end of a wall standing out
//! into a room, at each flight's foot and head, inside the door) and more
//! wherever there's room between them, and an edge between any two near
//! enough with a clear straight way between, as wide as the narrowest
//! place on it (never narrower than anyone's body); any left apart are
//! joined by the shortest clear ways there are. Flights of stairs join the
//! storeys; the doors join a building to the street (on the ground) or to
//! the roof it stands on, when the world's nav is put together ([`merge`]).
//!
//! Roofs are laid then too, once all's built: nodes only where there's room
//! to stand under open sky, round what went up on them (rooms, vents, a
//! crown). The ways on roofs and out of doors are checked against what's
//! built, room for a walker's body and something underfoot all along;
//! whatever that leaves cut off from the streets (a door onto a wall, a
//! storey no stairs go up to) is left out.

use bevy_math::{Vec2, Vec3, Vec3Swizzles};

use super::NavGraph;
use crate::collision::CollisionWorld;

/// How far apart the nodes put in between the wanted ones are (m), and how
/// near any other they may be; how far from a wall a node keeps; how long
/// an edge may be (but to join what's left apart); the narrowest way kept
/// (m: room for anyone's body, [`crate::body::RADIUS`] round, to pass).
const SPACING: f32 = 4.0;
const CROWD: f32 = 2.4;
const CLEAR: f32 = 0.5;
const LONGEST: f32 = 6.5;
const NARROWEST: f32 = 0.8;
/// A doorway's nodes are this far either side of it (m).
const THROUGH: f32 = 0.6;

/// A wall standing on a floor (from `a` to `b` across, from height `y.0`
/// up to `y.1`), with doorways in it (from, to along it from `a`, and how
/// high).
#[derive(Clone, Debug)]
pub struct Wall {
    pub a: Vec2,
    pub b: Vec2,
    pub y: (f32, f32),
    pub gaps: Vec<(f32, f32, f32)>,
}

/// The ways about the buildings in the making.
#[derive(Default)]
pub struct Indoors {
    pub nodes: Vec<Vec3>,
    /// From, to, the points between (on a flight, up it), how wide.
    pub edges: Vec<(u32, u32, Vec<Vec3>, f32)>,
    /// Nodes just outside a way in: on the ground, joined to the street;
    /// up on a roof, to that roof's nodes.
    pub doors: Vec<u32>,
    /// Nodes on roofs, open to the sky (their edges are checked against
    /// what's built when it's all built).
    pub roofs: Vec<u32>,
    /// The heads of the flights that come up onto roofs (open to the sky,
    /// unless something's been built over one since: a crown).
    pub heads: Vec<u32>,
    /// Roofs to be laid when it's all built (with the walls on them), only
    /// where it's open to the sky and not in anything then, round what's
    /// gone up on them since.
    pub pending: Vec<(Floor, Vec<Wall>)>,
    /// The walls the building under way has put up (taken for its plans).
    pub walls: Vec<Wall>,
}

impl Indoors {
    pub fn node(&mut self, p: Vec3) -> u32 {
        self.nodes.push(p);
        (self.nodes.len() - 1) as u32
    }

    pub fn edge(&mut self, a: u32, b: u32, via: Vec<Vec3>, width: f32) {
        self.edges.push((a, b, via, width));
    }

    /// Another's ways added to these (one building's to all of them).
    pub fn append(&mut self, other: Indoors) {
        let first = self.nodes.len() as u32;
        self.nodes.extend(other.nodes);
        self.edges.extend(other.edges.into_iter().map(|(a, b, via, width)| (a + first, b + first, via, width)));
        for (mine, theirs) in [(&mut self.doors, other.doors), (&mut self.roofs, other.roofs), (&mut self.heads, other.heads)] {
            mine.extend(theirs.into_iter().map(|k| k + first));
        }
        self.pending.extend(other.pending.into_iter().map(|(mut floor, walls)| {
            floor.there.iter_mut().for_each(|k| *k += first);
            (floor, walls)
        }));
        self.walls.extend(other.walls);
    }
}

/// A storey's floor, to lay nodes and edges on: its height, its outline
/// (convex, across), what can't be crossed on it (convex outlines: a
/// stairwell, a flight going up), and the nodes wanted (new ones by where
/// they go, and those there already: a flight's head coming up onto it).
pub struct Floor {
    pub y: f32,
    pub outline: Vec<Vec2>,
    pub holes: Vec<Vec<Vec2>>,
    pub wanted: Vec<Vec2>,
    pub there: Vec<u32>,
}

/// The distance between segments `p..q` and `r..s` (0 if they cross).
fn between(p: Vec2, q: Vec2, r: Vec2, s: Vec2) -> f32 {
    let cross = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - a);
    let (d1, d2, d3, d4) = (cross(r, s, p), cross(r, s, q), cross(p, q, r), cross(p, q, s));
    if ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0)) {
        return 0.0;
    }
    let to = |x: Vec2, a: Vec2, b: Vec2| {
        let ab = b - a;
        let t = if ab.length_squared() < 1e-12 { 0.0 } else { ((x - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) };
        x.distance(a + ab * t)
    };
    to(p, r, s).min(to(q, r, s)).min(to(r, p, q)).min(to(s, p, q))
}

/// Whether `p` is inside convex `poly` (either way round).
fn inside(poly: &[Vec2], p: Vec2) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let signs: Vec<f32> = (0..n).map(|k| (poly[(k + 1) % n] - poly[k]).perp_dot(p - poly[k])).collect();
    signs.iter().all(|s| *s >= 0.0) || signs.iter().all(|s| *s <= 0.0)
}

/// The edges of convex `poly`.
fn sides(poly: &[Vec2]) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    (0..poly.len()).map(move |k| (poly[k], poly[(k + 1) % poly.len()]))
}

impl Floor {
    /// The walls' solid stretches standing on it (as high as it's to be
    /// walked under: low ones, rails, are solid; doorways a creature can
    /// pass are not).
    fn solid(&self, walls: &[Wall]) -> Vec<(Vec2, Vec2)> {
        let mut out = Vec::new();
        for w in walls.iter().filter(|w| (w.y.0 - self.y).abs() < 0.3) {
            let len = w.a.distance(w.b);
            let Some(dir) = (w.b - w.a).try_normalize() else { continue };
            let mut gaps: Vec<(f32, f32)> = w.gaps.iter().filter(|g| g.2 >= 1.9).map(|g| (g.0.max(0.0), g.1.min(len))).filter(|g| g.1 > g.0).collect();
            gaps.sort_by(|p, q| p.0.total_cmp(&q.0));
            let mut t = 0.0;
            for (g0, g1) in gaps {
                if g0 > t {
                    out.push((w.a + dir * t, w.a + dir * g0));
                }
                t = t.max(g1);
            }
            if len > t {
                out.push((w.a + dir * t, w.b));
            }
        }
        out
    }

    /// How far `p..q` keeps from anything in the way (0: through it).
    fn room(&self, solid: &[(Vec2, Vec2)], p: Vec2, q: Vec2) -> f32 {
        let mut least = f32::INFINITY;
        for &(a, b) in solid {
            least = least.min(between(p, q, a, b));
        }
        for (a, b) in sides(&self.outline) {
            least = least.min(between(p, q, a, b));
        }
        for hole in &self.holes {
            if inside(hole, p) || inside(hole, q) {
                return 0.0;
            }
            for (a, b) in sides(hole) {
                least = least.min(between(p, q, a, b));
            }
        }
        least
    }

    /// Its nodes and edges, laid into `indoors` (nodes at its height; the
    /// walls standing on it from `walls`): all its nodes, where each is
    /// across and its id.
    pub fn lay(&self, indoors: &mut Indoors, walls: &[Wall]) -> Vec<(Vec2, u32)> {
        self.lay_where(indoors, walls, SPACING, |_| true)
    }

    /// [`Floor::lay`], the nodes put in between `spacing` apart (or so),
    /// and new ones only where `open`.
    fn lay_where(&self, indoors: &mut Indoors, walls: &[Wall], spacing: f32, mut open: impl FnMut(Vec2) -> bool) -> Vec<(Vec2, u32)> {
        let solid = self.solid(walls);
        // Wanted: those asked for, either side of each doorway on it, and
        // round the end of each wall standing out on its own (into a room,
        // not up against another, or the outside wall), to get round it.
        let mut points: Vec<Vec2> = self.wanted.clone();
        for w in walls.iter().filter(|w| (w.y.0 - self.y).abs() < 0.3) {
            let Some(dir) = (w.b - w.a).try_normalize() else { continue };
            for g in w.gaps.iter().filter(|g| g.2 >= 1.9 && g.1 - g.0 >= NARROWEST) {
                let mid = w.a + dir * ((g.0 + g.1) * 0.5);
                points.extend([mid + dir.perp() * THROUGH, mid - dir.perp() * THROUGH]);
            }
            for (end, out) in [(w.a, -dir), (w.b, dir)] {
                let tip = end + out * 0.3;
                let others = solid.iter().copied().filter(|(a, b)| between(*a, *b, w.a, w.b) > 1e-3);
                if others.chain(sides(&self.outline)).any(|(a, b)| between(a, b, tip, tip) < 0.3) {
                    continue;
                }
                let past = end + out * CLEAR;
                points.extend([past + out.perp() * CLEAR, past - out.perp() * CLEAR]);
            }
        }
        let point = |p: Vec2| self.room(&solid, p, p);
        points.retain(|p| inside(&self.outline, *p) && point(*p) > 0.2 && open(*p));
        let mut ids: Vec<(Vec2, u32)> = points.iter().map(|&p| (p, indoors.node(Vec3::new(p.x, self.y, p.y)))).collect();
        ids.extend(self.there.iter().map(|&k| (indoors.nodes[k as usize].xz(), k)));
        // In between, wherever there's room and nothing near.
        let (lo, hi) = self.outline.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let (nx, nz) = (((hi.x - lo.x) / spacing) as usize + 1, ((hi.y - lo.y) / spacing) as usize + 1);
        let off = (hi - lo - Vec2::new((nx - 1) as f32, (nz - 1) as f32) * spacing) * 0.5;
        for i in 0..nx {
            for j in 0..nz {
                let p = lo + off + Vec2::new(i as f32, j as f32) * spacing;
                if inside(&self.outline, p) && point(p) >= CLEAR && ids.iter().all(|(q, _)| q.distance(p) >= CROWD) && open(p) {
                    ids.push((p, indoors.node(Vec3::new(p.x, self.y, p.y))));
                }
            }
        }
        // Edges: near enough, a clear way between, as wide as it's room;
        // but not where there's a way round by another node hardly any
        // longer (and as wide, or wide enough for anyone).
        let n = ids.len();
        let mut wide = vec![0.0f32; n * n];
        for i in 0..n {
            for j in i + 1..n {
                let far = ids[i].0.distance(ids[j].0);
                if (1e-3..=LONGEST).contains(&far) {
                    let w = (2.0 * self.room(&solid, ids[i].0, ids[j].0)).min(20.0);
                    (wide[i * n + j], wide[j * n + i]) = (w, w);
                }
            }
        }
        let way = |i: usize, j: usize| wide[i * n + j] >= NARROWEST;
        // (Which are joined, by root, as they're joined.)
        let mut parent: Vec<usize> = (0..n).collect();
        let root = |parent: &mut Vec<usize>, mut k: usize| {
            while parent[k] != k {
                parent[k] = parent[parent[k]];
                k = parent[k];
            }
            k
        };
        for i in 0..n {
            for j in (i + 1..n).filter(|j| way(i, *j)) {
                let ((p, a), (q, b)) = (ids[i], ids[j]);
                let (far, w) = (p.distance(q), wide[i * n + j]);
                let round = (0..n).any(|k| {
                    let r = ids[k].0;
                    way(i, k) && way(k, j) && p.distance(r) + r.distance(q) < far * 1.04 && wide[i * n + k].min(wide[k * n + j]) >= w.min(2.0)
                });
                if !round {
                    indoors.edge(a, b, Vec::new(), w);
                }
                let (ri, rj) = (root(&mut parent, i), root(&mut parent, j));
                parent[ri] = rj;
            }
        }
        // Any left apart from the rest (that saw no way round a corner):
        // joined by the shortest clear ways there are, however long.
        if n <= 1 {
            return ids;
        }
        let first = root(&mut parent, 0);
        if (0..n).all(|k| root(&mut parent, k) == first) {
            return ids;
        }
        let mut further: Vec<(f32, usize, usize)> =
            (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).map(|(i, j)| (ids[i].0.distance(ids[j].0), i, j)).filter(|f| f.0 > LONGEST).collect();
        further.sort_by(|x, y| x.0.total_cmp(&y.0));
        for (far, i, j) in further {
            let (ri, rj) = (root(&mut parent, i), root(&mut parent, j));
            if ri == rj || far < 1e-3 {
                continue;
            }
            let width = 2.0 * self.room(&solid, ids[i].0, ids[j].0);
            if width >= NARROWEST {
                indoors.edge(ids[i].1, ids[j].1, Vec::new(), width.min(20.0));
                parent[ri] = rj;
            }
        }
        ids
    }
}

/// The ways about buildings put into the world's `nav`: the nodes and edges
/// inside them (and on their roofs, laid now round what's been built on
/// them, where there's room to stand under open sky); each door on the
/// ground joined to the nearest place on the streets' graph it has a clear
/// way to, and each door up on a roof to that roof's nodes about it. The
/// ways on roofs and out of doors are checked against what's built (room
/// for a walker all along: see [`room_for`]). Only what that joins to the
/// streets is put in (a door that opens onto a wall leads nowhere). Marked
/// indoors, those under a roof covered, and each with its building (see
/// [`NavGraph::indoor`], [`NavGraph::covered`], [`NavGraph::building`]).
pub fn merge(nav: &mut NavGraph, b: &mut super::mesh::Builder) {
    // First the buildings are built (each on its own: see
    // [`super::building`]): what's solid of them, their panes of glass and
    // their lamps go with the world's, and which are whose is kept.
    let from = b.built.len();
    for (building, raised) in b.buildings[from..].iter().zip(super::building::raise_all(&b.buildings[from..])) {
        let (built, indoors) = raised.settle(building, &mut b.collision, &mut b.panes, &mut b.raised);
        b.indoors.append(indoors);
        b.built.push(built);
    }
    let indoors = std::mem::take(&mut b.indoors);
    if indoors.nodes.is_empty() {
        return;
    }
    let (min, max) = b.solid_bounds();
    let cell = ((max - min + Vec3::splat(8.0)).element_product() / 2.0e6).cbrt().max(3.0);
    join(nav, indoors, &mut CollisionWorld::new(b.collision.clone(), cell));
}

/// [`merge`], of the ways `indoors` into `nav`, the world as `world` has
/// it (all of it built).
pub fn join(nav: &mut NavGraph, mut indoors: Indoors, world: &mut CollisionWorld) {
    let near = &mut Vec::new();
    // The roofs, round what went up on them (more closely spaced: what's
    // left of a roof between what's on it and its edge may be narrow).
    for (floor, walls) in std::mem::take(&mut indoors.pending) {
        let open = |p: Vec2| {
            let q = Vec3::new(p.x, floor.y, p.y);
            world.ray(q + Vec3::Y * 0.3, q + Vec3::Y * 4.0).is_none() && room_for(world, q, near)
        };
        let nodes = floor.lay_where(&mut indoors, &walls, SPACING * 0.75, open);
        indoors.roofs.extend(nodes.iter().map(|(_, k)| *k).filter(|k| !floor.there.contains(k)));
        indoors.heads.extend(&floor.there);
    }
    let indoors = &indoors;
    let n = indoors.nodes.len();
    let at = |k: u32| indoors.nodes[k as usize];
    let (mut roof, mut door) = (vec![false; n], vec![false; n]);
    for &k in &indoors.roofs {
        roof[k as usize] = true;
    }
    for &k in &indoors.doors {
        door[k as usize] = true;
    }
    // The node outside a door is kept if there's room to stand there, on
    // something.
    let keep: Vec<bool> = (0..n)
        .map(|k| {
            let p = indoors.nodes[k];
            !door[k] || (world.ray(p + Vec3::Y * 0.3, p - Vec3::Y * 0.5).is_some() && room_for(world, p, near))
        })
        .collect();
    let edges: Vec<&(u32, u32, Vec<Vec3>, f32)> = indoors
        .edges
        .iter()
        .filter(|(a, b, ..)| {
            let (i, j) = (*a as usize, *b as usize);
            let outside = roof[i] || roof[j] || door[i] || door[j];
            // (On the roofs' plans, there's something underfoot.)
            keep[i] && keep[j] && (!outside || clear_way(world, at(*a), at(*b), door[i] || door[j], near))
        })
        .collect();
    // Doors up on a roof to its nodes about them; any other, on the
    // ground, to the nearest place along a street it has a clear way to.
    let streets = nav.edges.len();
    let (mut joins, mut stops) = (Vec::new(), Vec::new());
    for &d in indoors.doors.iter().filter(|d| keep[**d as usize]) {
        let p = at(d);
        let before = joins.len();
        let about = indoors.roofs.iter().filter(|&&r| (at(r).y - p.y).abs() < 0.4 && at(r).distance(p) < 12.0);
        joins.extend(about.filter(|&&r| clear_way(world, p, at(r), true, near)).map(|&r| (d, r)));
        if joins.len() > before {
            continue;
        }
        // (Nearest first, looking straight there before looking closer:
        // along each two-way edge on foot, piece by piece, how far along.)
        let mut by: Vec<(f32, usize, f32, Vec3)> = Vec::new();
        for (e, edge) in nav.edges[..streets].iter().enumerate() {
            let both = nav.adj[edge.b as usize].iter().any(|(x, _)| *x as usize == e);
            if edge.jumps || !both || nav.indoor[edge.a as usize] {
                continue;
            }
            let mut points = vec![nav.nodes[edge.a as usize]];
            points.extend(&edge.via);
            points.push(nav.nodes[edge.b as usize]);
            for (k, piece) in points.windows(2).enumerate() {
                let (a, ab) = (piece[0], piece[1] - piece[0]);
                let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                let on = a + ab * t;
                let d = on.xz().distance(p.xz());
                if (on.y - p.y).abs() < 1.0 && d < 60.0 {
                    by.push((d, e, k as f32 + t, on));
                }
            }
        }
        by.sort_by(|x, y| x.0.total_cmp(&y.0));
        let clear = |world: &mut CollisionWorld, q: Vec3| [0.5, 1.3].iter().all(|h| world.clear(p + Vec3::Y * *h, q + Vec3::Y * *h));
        let mut tried = 0;
        for (_, e, t, on) in by {
            if tried == 3 || !clear(world, on) {
                continue;
            }
            tried += 1;
            if clear_way(world, p, on, true, near) {
                stops.push((d, e, t, on));
                break;
            }
        }
    }
    // What's joined to the streets: each set of nodes joined one to
    // another (by root, as they're joined), and those with a way out.
    let mut parent: Vec<u32> = (0..n as u32).collect();
    let root = |parent: &mut Vec<u32>, mut k: u32| {
        while parent[k as usize] != k {
            parent[k as usize] = parent[parent[k as usize] as usize];
            k = parent[k as usize];
        }
        k
    };
    for (a, b) in edges.iter().map(|e| (e.0, e.1)).chain(joins.iter().copied()) {
        let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
        parent[ra as usize] = rb;
    }
    let mut out = vec![false; n];
    for &(d, ..) in &stops {
        let r = root(&mut parent, d);
        out[r as usize] = true;
    }
    // (The heads of the stairs up onto roofs are under open sky, but for
    // any a crown's been put over.)
    let mut open = vec![false; n];
    for &k in &indoors.heads {
        open[k as usize] = world.ray(at(k) + Vec3::Y * 0.3, at(k) + Vec3::Y * 4.0).is_none();
    }
    let mut ids = vec![u32::MAX; n];
    for k in 0..n as u32 {
        if keep[k as usize] && out[root(&mut parent, k) as usize] {
            let (id, i) = (nav.add_node(at(k)), k as usize);
            nav.indoor[id as usize] = true;
            nav.covered[id as usize] = !roof[i] && !door[i] && !open[i];
            ids[i] = id;
        }
    }
    // (Each building by its root's node.)
    for k in 0..n as u32 {
        if ids[k as usize] != u32::MAX {
            let r = root(&mut parent, k);
            nav.building[ids[k as usize] as usize] = ids[r as usize];
        }
    }
    let id = |k: u32| Some(ids[k as usize]).filter(|i| *i != u32::MAX);
    for (a, b, via, width) in edges {
        if let (Some(ia), Some(ib)) = (id(*a), id(*b)) {
            nav.add_narrow(ia, ib, via.clone(), *width);
        }
    }
    for (d, r) in joins {
        if let (Some(id), Some(ir)) = (id(d), id(r)) {
            nav.add_edge(id, ir, Vec::new());
        }
    }
    // (A new node on the street where each way in leaves it, those on a
    // street's edge one after another along it, from one end to the other,
    // by the points it goes through between.)
    stops.retain(|(d, ..)| id(*d).is_some());
    stops.sort_by(|x, y| x.1.cmp(&y.1).then(x.2.total_cmp(&y.2)));
    for along in stops.chunk_by(|x, y| x.1 == y.1) {
        let edge = &nav.edges[along[0].1];
        let (ea, eb, via) = (edge.a, edge.b, edge.via.clone());
        // (Stop by stop, the piece it's on: the points before it are those
        // between the last one's piece and its.)
        let (mut prev, mut from) = (ea, 0);
        for &(d, _, at, on) in along {
            let piece = (at as usize).min(via.len());
            let stop = nav.add_node(on);
            nav.add_edge(prev, stop, via[from..piece].to_vec());
            nav.add_edge(id(d).unwrap(), stop, Vec::new());
            (prev, from) = (stop, piece);
        }
        nav.add_edge(prev, eb, via[from..].to_vec());
    }
}

/// A walker's body, standing with its feet at `feet`: its capsule's ends
/// and how big round it is (a little off the floor, as a step or a ramp's
/// slope lifts it, and a hair thinner than it is).
fn body_at(feet: Vec3) -> (Vec3, Vec3, f32) {
    use crate::body::{HALF, RADIUS};
    (feet + Vec3::Y * (RADIUS + 0.35), feet + Vec3::Y * (2.0 * HALF + RADIUS), RADIUS - 0.05)
}

/// Room for a walker standing with its feet at `feet` (see [`body_at`];
/// `near` to work in).
pub(super) fn room_for(world: &mut CollisionWorld, feet: Vec3, near: &mut Vec<u32>) -> bool {
    clear_way(world, feet, feet, false, near)
}

/// Room for a walker all the way from `p` to `q` (its feet: see
/// [`body_at`]), and something to walk on (if `ground` is to be looked
/// for), looked at every quarter metre (what's about looked up a couple of
/// metres of the way at a time, but for what's underfoot).
fn clear_way(world: &mut CollisionWorld, p: Vec3, q: Vec3, ground: bool, near: &mut Vec<u32>) -> bool {
    let r = body_at(p).2;
    let steps = (p.distance(q) / 0.25).ceil().max(1.0) as usize;
    let at = |k: usize| p.lerp(q, k as f32 / steps as f32);
    let mut tris: Vec<[Vec3; 3]> = Vec::new();
    for k in 0..=steps {
        if k % 8 == 0 {
            let (a, b) = (at(k), at((k + 8).min(steps)));
            let ((lo, hi, _), (lo2, hi2, _)) = (body_at(a), body_at(b));
            near.clear();
            world.query(lo.min(lo2) - Vec3::splat(r), hi.max(hi2) + Vec3::splat(r), near);
            // (Only those in the way there, not what's underfoot.)
            let (lo, hi) = (lo.min(lo2) - Vec3::splat(r), hi.max(hi2) + Vec3::splat(r));
            let under = a.y.min(b.y) + 0.35;
            tris.clear();
            tris.extend(near.iter().map(|&t| world.tri(t)).filter(|t| {
                let (tl, th) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
                th.y > under && tl.cmple(hi).all() && th.cmpge(lo).all()
            }));
        }
        let (a, b, _) = body_at(at(k));
        let (lo, hi) = (a.min(b) - Vec3::splat(r), a.max(b) + Vec3::splat(r));
        let room = tris.iter().all(|t| {
            if t.iter().all(|v| v.x < lo.x) || t.iter().all(|v| v.x > hi.x) || t.iter().all(|v| v.z < lo.z) || t.iter().all(|v| v.z > hi.z) || t.iter().all(|v| v.y > hi.y) {
                return true;
            }
            let (x, y) = crate::collision::closest_segment_triangle(a, b, t[0], t[1], t[2]);
            x.distance(y) >= r
        });
        if !room || (ground && world.ray(at(k) + Vec3::Y * 0.6, at(k) - Vec3::Y * 0.9).is_none()) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_citys_ways_indoors_are_clear_for_a_walker_and_lead_out() {
        // Every edge with an end in a building, along each straight piece
        // of it (up each flight), has room for a walker all the way; every
        // node in a building gets out to the street (the start), and back.
        for seed in [4, 9] {
            let w = super::super::generate(&super::super::ProcSettings { kind: super::super::Kind::City, ..Default::default() }, seed).unwrap();
            let nav = &w.nav;
            let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
            let indoors: Vec<usize> = (0..nav.nodes.len()).filter(|k| nav.indoor[*k]).collect();
            assert!(indoors.len() > 1000, "seed {seed}: only {} nodes indoors", indoors.len());
            let (out, _) = nav.dijkstra(w.start);
            let lost: Vec<Vec3> = indoors.iter().filter(|k| !out[**k].is_finite()).map(|k| nav.nodes[*k]).collect();
            assert!(lost.is_empty(), "seed {seed}: {} indoors can't be got to, as {:?}", lost.len(), &lost[..lost.len().min(6)]);
            for &k in indoors.iter().step_by(53) {
                assert!(!nav.path(k as u32, w.start).is_empty(), "seed {seed}: no way out from {}", nav.nodes[k]);
            }
            let (mut near, mut tight) = (Vec::new(), Vec::new());
            for e in nav.edges.iter().filter(|e| nav.indoor[e.a as usize] || nav.indoor[e.b as usize]) {
                let mut points = vec![nav.nodes[e.a as usize]];
                points.extend(&e.via);
                points.push(nav.nodes[e.b as usize]);
                for piece in points.windows(2) {
                    let steps = (piece[0].distance(piece[1]) / 0.25).ceil().max(1.0) as usize;
                    if let Some(feet) = (0..=steps).map(|s| piece[0].lerp(piece[1], s as f32 / steps as f32)).find(|f| !room_for(&mut world, *f, &mut near)) {
                        tight.push((feet, nav.nodes[e.a as usize], nav.nodes[e.b as usize]));
                        break;
                    }
                }
            }
            assert!(tight.is_empty(), "seed {seed}: {} edges without room, as (at, from, to) {:?}", tight.len(), &tight[..tight.len().min(6)]);
        }
    }

    #[test]
    fn a_wall_with_a_doorway_is_crossed_only_through_it() {
        // A room 10 by 6 split down the middle by a wall with a doorway 1 m
        // wide in it: nodes either side of it, joined through it (as wide as
        // it), and nothing joined through the wall itself.
        let outline = vec![Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), Vec2::new(10.0, 6.0), Vec2::new(0.0, 6.0)];
        let wall = Wall { a: Vec2::new(5.0, 0.0), b: Vec2::new(5.0, 6.0), y: (0.0, 2.8), gaps: vec![(2.5, 3.5, 2.2)] };
        let floor = Floor { y: 0.0, outline, holes: Vec::new(), wanted: Vec::new(), there: Vec::new() };
        let mut indoors = Indoors::default();
        let ids: Vec<u32> = floor.lay(&mut indoors, &[wall]).into_iter().map(|(_, k)| k).collect();
        assert!(ids.len() >= 4);
        let side = |k: u32| indoors.nodes[k as usize].x < 5.0;
        let across: Vec<&(u32, u32, Vec<Vec3>, f32)> = indoors.edges.iter().filter(|e| side(e.0) != side(e.1)).collect();
        assert!(!across.is_empty());
        for e in across {
            let (p, q) = (indoors.nodes[e.0 as usize].xz(), indoors.nodes[e.1 as usize].xz());
            let t = (5.0 - p.x) / (q.x - p.x);
            let z = p.y + (q.y - p.y) * t;
            assert!((2.5..=3.5).contains(&z) && e.3 <= 1.0 + 1e-3, "across at z {z}, {} wide", e.3);
        }
    }
}

#[cfg(test)]
mod timing {
    #[test]
    #[ignore]
    fn how_long_the_city_takes() {
        let t = bevy_platform::time::Instant::now();
        let w = super::super::Preset::City.generate().unwrap();
        let indoors = w.nav.indoor.iter().filter(|i| **i).count();
        eprintln!("city preset: {:.0} ms, {} nodes ({indoors} indoors), {} edges", t.elapsed().as_secs_f32() * 1000.0, w.nav.nodes.len(), w.nav.edges.len());
        if let Some(l) = &w.lightmap {
            eprintln!("  lightmap {}x{}, {} patches, {:.2} m a texel, baked in {:.0} ms; {} lamps", l.width, l.height, l.patches, l.texel, l.ms, w.lamps.len());
        }
        let t = bevy_platform::time::Instant::now();
        let w = super::super::Preset::Valley.generate().unwrap();
        let indoors = w.nav.indoor.iter().filter(|i| **i).count();
        eprintln!("valley preset: {:.0} ms, {} nodes ({indoors} indoors), {} edges", t.elapsed().as_secs_f32() * 1000.0, w.nav.nodes.len(), w.nav.edges.len());
        let t = bevy_platform::time::Instant::now();
        let w = super::super::generate(&super::super::ProcSettings { kind: super::super::Kind::City, ..Default::default() }, 4).unwrap();
        let indoors = w.nav.indoor.iter().filter(|i| **i).count();
        eprintln!("city seed 4: {:.0} ms, {} nodes ({indoors} indoors), {} edges", t.elapsed().as_secs_f32() * 1000.0, w.nav.nodes.len(), w.nav.edges.len());
        let w = super::super::Preset::City.generate().unwrap();
        let mut rng = crate::maze::Rng::new(3);
        let n = w.nav.nodes.len();
        for (label, inside) in [("street to street", false), ("street to indoors", true)] {
            let (mut total, mut worst, mut count) = (0.0f32, 0.0f32, 0);
            while count < 300 {
                let (a, b) = (rng.below(n), rng.below(n));
                if w.nav.indoor[a] || w.nav.indoor[b] != inside || w.nav.nodes[a].distance(w.nav.nodes[b]) > 120.0 {
                    continue;
                }
                let t = bevy_platform::time::Instant::now();
                let path = w.nav.path(a as u32, b as u32);
                let ms = t.elapsed().as_secs_f32() * 1000.0;
                std::hint::black_box(path);
                (total, worst, count) = (total + ms, worst.max(ms), count + 1);
            }
            eprintln!("{label} (within 120 m): {:.3} ms on average, {worst:.3} at worst", total / count as f32);
        }
    }
}
