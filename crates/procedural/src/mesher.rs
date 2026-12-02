//! Turns the polygon soup built in [`crate::build`] into render meshes and
//! collision triangles.
//!
//! * Coplanar neighbours are merged into larger convex polygons wherever the
//!   union stays convex, and vertices left in the middle of straight edges are
//!   dropped (only when every polygon using them sees them as straight, so no
//!   T-junctions appear). Each polygon is then drawn as the fewest triangles
//!   that make it: two for a wall's rectangle, however long.
//! * Edges where the surface actually bends ("creases") are darkened along,
//!   in a band that reads like ambient occlusion / outlines. The band isn't
//!   made of triangles: it's worked out for each pixel as it's drawn, from
//!   how near the pixel is to the creases about its polygon ([`Meshed::edges`]
//!   lists them; each corner says which are its polygon's, in its second
//!   texture coordinates: `assets/shaders/edged.wesl` in the game, and
//!   [`shade`] here). A polygon is given every crease near enough to darken
//!   any of it, its neighbours' too, so the seams between coplanar polygons
//!   that couldn't be merged don't show: both sides make the same of them.
//!
//! The merging, the dropping of straight vertices and the triangles are
//! used again by [`crate::reshape`], to put back together what the terrain
//! tools cut up.

use std::collections::VecDeque;

use bevy_color::{ColorToComponents, LinearRgba};
use bevy_math::{Vec2, Vec3};
use bevy_platform::collections::HashMap;

use crate::build::{MeshBuf, Style, Surface};

/// Points closer than this are the same vertex.
const WELD: f32 = 1e-3;
/// Sine of the smallest turn still treated as a corner.
const TURN_EPS: f32 = 1e-3;
/// Brightness at creases relative to the rest of a surface.
pub const EDGE_SHADE: f32 = 0.35;

/// A convex polygon, counter-clockwise seen from the side `normal` points to.
pub struct Poly {
    pub pts: Vec<Vec3>,
    pub normal: Vec3,
    pub surface: Surface,
    pub style: Style,
}

/// No polygon has more creases about it than this (the game's shader looks
/// at no more).
pub const MOST_EDGES: usize = 48;

/// A crease to darken along, as a polygon's pixels take it: from where to
/// where it runs, in that polygon's own texture coordinates (which are
/// where a point is across its plane), and one over how far from it the
/// darkening reaches (in the same units); the rest unused. Two texels of
/// the picture the game hands its shader.
pub type Edge = [f32; 8];

pub struct Meshed {
    /// Indexed by [`Surface`]. Each corner's second texture coordinates are
    /// its polygon's creases: the first of them in [`Meshed::edges`], and
    /// how many.
    pub surfaces: [MeshBuf; 3],
    pub collision: Vec<[Vec3; 3]>,
    pub polygons_in: usize,
    pub polygons_out: usize,
    /// The creases darkened along, polygon after polygon.
    pub edges: Vec<Edge>,
}

/// A convex polygon being merged with its neighbours: its corners (welded
/// points, counter-clockwise seen from where `normal` points).
pub(crate) struct Face {
    pub ids: Vec<u32>,
    pub normal: Vec3,
    pub alive: bool,
}

impl Face {
    fn edges(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        let n = self.ids.len();
        (0..n).map(move |k| (self.ids[k], self.ids[(k + 1) % n]))
    }
}

/// Which faces may be made one, and what's to be known of two that have
/// been.
pub(crate) trait Sheets {
    /// Same plane and look: may be merged, and the edge between them is a
    /// seam.
    fn compatible(&self, faces: &[Face], a: usize, b: usize) -> bool;

    /// Face `gone` is part of `keep` from now on.
    fn merged(&mut self, _faces: &mut [Face], _keep: usize, _gone: usize) {}
}

/// What a maze's faces are told apart by.
struct Looks(Vec<(Surface, Style)>);

impl Sheets for Looks {
    fn compatible(&self, faces: &[Face], a: usize, b: usize) -> bool {
        self.0[a] == self.0[b] && faces[a].normal.dot(faces[b].normal) > 0.9999
    }
}

fn edge_key(a: u32, b: u32) -> (u32, u32) {
    if a < b { (a, b) } else { (b, a) }
}

/// The faces using an edge (the first two, plus how many there are).
#[derive(Clone, Copy)]
struct EdgeFaces {
    faces: [u32; 2],
    count: u8,
}

impl EdgeFaces {
    /// The two faces of an ordinary (manifold) edge.
    fn pair(&self) -> Option<(u32, u32)> {
        (self.count == 2).then_some((self.faces[0], self.faces[1]))
    }
}

type EdgeMap = HashMap<(u32, u32), EdgeFaces>;

fn edge_map(faces: &[Face]) -> EdgeMap {
    let mut edges = EdgeMap::with_capacity(faces.iter().map(|f| f.ids.len()).sum());
    for (fi, f) in faces.iter().enumerate().filter(|(_, f)| f.alive) {
        for (a, b) in f.edges() {
            edges
                .entry(edge_key(a, b))
                .and_modify(|e| {
                    if e.count < 2 {
                        e.faces[e.count as usize] = fi as u32;
                    }
                    e.count = e.count.saturating_add(1);
                })
                .or_insert(EdgeFaces { faces: [fi as u32, u32::MAX], count: 1 });
        }
    }
    edges
}

/// (sine, cosine) of the turn at `b` going a → b → c, seen from `n`.
fn turn(pts: &[Vec3], n: Vec3, a: u32, b: u32, c: u32) -> (f32, f32) {
    let e1 = pts[b as usize] - pts[a as usize];
    let e2 = pts[c as usize] - pts[b as usize];
    let l = e1.length() * e2.length();
    if l < 1e-12 {
        return (0.0, 1.0);
    }
    (e1.cross(e2).dot(n) / l, e1.dot(e2) / l)
}

fn straight((s, c): (f32, f32)) -> bool {
    s.abs() <= TURN_EPS && c > 0.0
}

fn convex_or_straight((s, c): (f32, f32)) -> bool {
    s > TURN_EPS || straight((s, c))
}

/// Merges points closer than a weld distance. Buckets are four weld
/// distances wide, so a point only needs to look into a neighbouring bucket
/// when it lies within one weld distance of that side.
pub(crate) struct Welder {
    weld: f32,
    /// First point in each bucket; further ones are chained through `next`.
    heads: HashMap<[i64; 3], u32>,
    next: Vec<u32>,
    pub pts: Vec<Vec3>,
}

impl Welder {
    pub fn new(weld: f32) -> Welder {
        Welder { weld, heads: HashMap::default(), next: Vec::new(), pts: Vec::new() }
    }

    pub fn id(&mut self, p: Vec3) -> u32 {
        let f = p / (4.0 * self.weld);
        let k = f.floor();
        let base = [k.x as i64, k.y as i64, k.z as i64];
        let near = |frac: f32| (if frac < 0.25 { -1 } else { 0 }, if frac > 0.75 { 1 } else { 0 });
        let ((x0, x1), (y0, y1), (z0, z1)) = (near(f.x - k.x), near(f.y - k.y), near(f.z - k.z));
        for dx in x0..=x1 {
            for dy in y0..=y1 {
                for dz in z0..=z1 {
                    let mut cur = self.heads.get(&[base[0] + dx, base[1] + dy, base[2] + dz]).copied().unwrap_or(u32::MAX);
                    while cur != u32::MAX {
                        if self.pts[cur as usize].distance_squared(p) < self.weld * self.weld {
                            return cur;
                        }
                        cur = self.next[cur as usize];
                    }
                }
            }
        }
        let i = self.pts.len() as u32;
        self.pts.push(p);
        let head = self.heads.entry(base).or_insert(u32::MAX);
        self.next.push(*head);
        *head = i;
        i
    }
}

pub fn mesh(
    polys: Vec<Poly>,
    edge_width: f32,
    texture_size: f32,
    color: &dyn Fn(Vec3, Surface, Style) -> LinearRgba,
) -> Meshed {
    let polygons_in = polys.len();
    let mut welder = Welder::new(WELD);
    let mut looks = Looks(Vec::with_capacity(polys.len()));
    let mut faces: Vec<Face> = polys
        .into_iter()
        .filter_map(|p| {
            let mut ids: Vec<u32> = p.pts.iter().map(|v| welder.id(*v)).collect();
            ids.dedup();
            while ids.len() > 1 && ids[0] == ids[ids.len() - 1] {
                ids.pop();
            }
            (ids.len() >= 3).then(|| {
                looks.0.push((p.surface, p.style));
                Face { ids, normal: p.normal, alive: true }
            })
        })
        .collect();
    let pts = welder.pts;

    merge(&pts, &mut faces, &mut looks);
    let corner = corners(&pts, &faces);
    for f in faces.iter_mut().filter(|f| f.alive) {
        f.ids.retain(|id| corner[*id as usize]);
    }
    let mut kept = faces.iter().map(|f| f.alive);
    looks.0.retain(|_| kept.next().unwrap_or(false));
    faces.retain(|f| f.alive);

    let topo = Topology::new(&pts, &faces, edge_width);
    let mut out = Meshed { surfaces: Default::default(), collision: Vec::new(), polygons_in, polygons_out: faces.len(), edges: Vec::new() };
    let inv = 1.0 / texture_size;
    for (fi, face) in faces.iter().enumerate() {
        let (surface, style) = looks.0[fi];
        let outer: Vec<Vec3> = face.ids.iter().map(|&id| pts[id as usize]).collect();
        let tris = fan(&outer, face.normal);
        out.collision.extend(tris.iter().map(|[a, b, c]| [outer[*a], outer[*b], outer[*c]]));
        // The creases near enough to darken any of it, as it takes them.
        let (tu, tv) = uv_axes(face.normal);
        let across = |p: Vec3| Vec2::new(p.dot(tu), p.dot(tv)) * inv;
        let first = out.edges.len();
        for (a, b, width) in topo.creases_about(&pts, &faces, &looks, fi) {
            let (a, b) = (across(pts[a as usize]), across(pts[b as usize]));
            out.edges.push([a.x, a.y, b.x, b.y, 1.0 / (width * inv), 0.0, 0.0, 0.0]);
        }
        let named = [first as f32, (out.edges.len() - first) as f32];
        let buf = &mut out.surfaces[surface as usize];
        let base = buf.positions.len() as u32;
        for &pos in &outer {
            buf.positions.push(pos.to_array());
            buf.normals.push(face.normal.to_array());
            buf.uvs.push(across(pos).to_array());
            buf.colors.push(color(pos, surface, style).to_f32_array());
            buf.uv1.push(named);
        }
        buf.indices.extend(tris.iter().flat_map(|t| t.map(|i| base + i as u32)));
    }
    out
}

/// How bright a point of a polygon is for the creases about it (1: as
/// bright as it'd be with none near, down to [`EDGE_SHADE`] on one):
/// `named` its corners' second texture coordinates, `uv` where the point is
/// in its first. As the game's shader works it out.
pub fn shade(edges: &[Edge], named: [f32; 2], uv: [f32; 2]) -> f32 {
    let (first, count) = (named[0].round() as usize, named[1].round() as usize);
    let p = Vec2::from_array(uv);
    let mut least = 1.0f32;
    for e in &edges[first..first + count] {
        let (a, b) = (Vec2::new(e[0], e[1]), Vec2::new(e[2], e[3]));
        let along = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-12)).clamp(0.0, 1.0);
        least = least.min(p.distance(a + (b - a) * along) * e[4]);
    }
    EDGE_SHADE + (1.0 - EDGE_SHADE) * least.clamp(0.0, 1.0)
}

// ---------------------------------------------------------------------------
// Merging

pub(crate) fn merge(pts: &[Vec3], faces: &mut [Face], sheets: &mut impl Sheets) {
    let mut edges = edge_map(faces);
    let mut fresh = Vec::new();
    // Greedy, retrying a face's edges whenever it grows. Later passes only
    // revisit faces that grew, for merges that needed a neighbour to grow too.
    let mut grew = vec![true; faces.len()];
    for _ in 0..6 {
        let mut queue: VecDeque<(u32, u32)> = faces
            .iter()
            .enumerate()
            .filter(|(fi, f)| f.alive && grew[*fi])
            .flat_map(|(_, f)| f.edges().map(|(a, b)| edge_key(a, b)))
            .collect();
        grew.fill(false);
        let mut merged_any = false;
        while let Some(e) = queue.pop_front() {
            let Some((a, b)) = edges.get(&e).and_then(EdgeFaces::pair) else { continue };
            let (a, b) = (a as usize, b as usize);
            if a == b || !faces[a].alive || !faces[b].alive || !sheets.compatible(faces, a, b) {
                continue;
            }
            let (keep, gone) = if faces[a].ids.len() >= faces[b].ids.len() { (a, b) } else { (b, a) };
            fresh.clear();
            if try_merge(pts, faces, &mut edges, keep, gone, e, &mut fresh) {
                sheets.merged(faces, keep, gone);
                merged_any = true;
                grew[keep] = true;
                queue.extend(fresh.iter().copied());
            }
        }
        if !merged_any {
            break;
        }
    }
}

/// Merge face `qi` into `pi` if the chain of edges they share around edge
/// `e` is their only contact and the union is convex. Edges `pi` gained from
/// `qi` are pushed to `fresh`.
#[allow(clippy::too_many_arguments)]
fn try_merge(
    pts: &[Vec3],
    faces: &mut [Face],
    edges: &mut EdgeMap,
    pi: usize,
    qi: usize,
    e: (u32, u32),
    fresh: &mut Vec<(u32, u32)>,
) -> bool {
    let (union, jb, r) = {
        let (p, q) = (&faces[pi].ids, &faces[qi].ids);
        let (n, m) = (p.len(), q.len());
        // e runs p[k] → p[k+1] in p and the other way in q (q[j] = p[k+1]).
        let Some(k) = (0..n).find(|&k| edge_key(p[k], p[(k + 1) % n]) == e) else { return false };
        let Some(j) = q.iter().position(|&x| x == p[(k + 1) % n]) else { return false };
        if q[(j + 1) % m] != p[k] {
            return false;
        }
        // Grow the shared chain forwards and backwards along p.
        let mut fwd = 0;
        while fwd + 1 < n.min(m) && q[(j + m - fwd - 1) % m] == p[(k + fwd + 2) % n] {
            fwd += 1;
        }
        let mut bwd = 0;
        while fwd + bwd + 1 < n.min(m) && q[(j + bwd + 2) % m] == p[(k + n - bwd - 1) % n] {
            bwd += 1;
        }
        let r = 1 + fwd + bwd;
        if r >= n || r >= m {
            return false;
        }
        let s = (k + n - bwd) % n;
        // In q the chain runs b → … → a, starting at jb.
        let jb = (j + m - fwd) % m;
        // Vertices q adds: touching p anywhere besides the chain would repeat one.
        let added = || (1..m - r).map(|t| q[(jb + r + t) % m]);
        if added().any(|v| p.contains(&v)) {
            return false;
        }
        let mut u: Vec<u32> = (0..=n - r).map(|t| p[(s + r + t) % n]).collect();
        u.extend(added());
        // Both faces are convex, so only the chain's ends (b = u[0] and
        // a = u[n - r]) can turn the wrong way.
        let nrm = faces[pi].normal;
        let len = u.len();
        let ia = n - r;
        if !convex_or_straight(turn(pts, nrm, u[len - 1], u[0], u[1]))
            || !convex_or_straight(turn(pts, nrm, u[ia - 1], u[ia], u[(ia + 1) % len]))
        {
            return false;
        }
        (u, jb, r)
    };
    let q = std::mem::take(&mut faces[qi].ids);
    faces[qi].alive = false;
    let (pi32, qi32) = (pi as u32, qi as u32);
    let m = q.len();
    debug_assert!(pi32 != qi32);
    for t in 0..m {
        let e = edge_key(q[(jb + t) % m], q[(jb + t + 1) % m]);
        if t < r {
            // Part of the shared chain: now inside the merged face.
            edges.remove(&e);
        } else if let Some(entry) = edges.get_mut(&e) {
            for x in entry.faces.iter_mut().filter(|x| **x == qi32) {
                *x = pi32;
            }
            fresh.push(e);
        }
    }
    faces[pi].ids = union;
    true
}

/// Which vertices are corners: not straight (180°) in every face using
/// them. (The rest may be dropped from them all, and no T-junction appears.)
pub(crate) fn corners(pts: &[Vec3], faces: &[Face]) -> Vec<bool> {
    let mut corner = vec![false; pts.len()];
    for f in faces.iter().filter(|f| f.alive) {
        let n = f.ids.len();
        for k in 0..n {
            if !straight(turn(pts, f.normal, f.ids[(k + n - 1) % n], f.ids[k], f.ids[(k + 1) % n])) {
                corner[f.ids[k] as usize] = true;
            }
        }
    }
    corner
}

// ---------------------------------------------------------------------------
// Creases and seams

struct Topology {
    /// Faces using each undirected edge.
    edges: EdgeMap,
    /// The faces at each vertex: where each vertex's start in `at`.
    starts: Vec<u32>,
    at: Vec<u32>,
    /// How far the darkening along each face's own creases reaches, and
    /// along any at most.
    width: Vec<f32>,
    reach: f32,
}

impl Topology {
    fn new(pts: &[Vec3], faces: &[Face], edge_width: f32) -> Self {
        let edges = edge_map(faces);
        let mut starts = vec![0u32; pts.len() + 1];
        for f in faces {
            f.ids.iter().for_each(|id| starts[*id as usize + 1] += 1);
        }
        for k in 0..pts.len() {
            starts[k + 1] += starts[k];
        }
        let (mut at, mut next) = (vec![0u32; starts[pts.len()] as usize], starts.clone());
        for (fi, f) in faces.iter().enumerate() {
            for id in &f.ids {
                at[next[*id as usize] as usize] = fi as u32;
                next[*id as usize] += 1;
            }
        }
        let width = faces.iter().map(|f| if edge_width > 0.0 { (0.3 * min_width(pts, f)).min(edge_width) } else { 0.0 }).collect();
        Topology { edges, starts, at, width, reach: edge_width }
    }

    /// Does the surface bend at this edge of face `fi`?
    fn is_crease(&self, faces: &[Face], looks: &Looks, fi: usize, a: u32, b: u32) -> bool {
        match self.edges.get(&edge_key(a, b)).and_then(EdgeFaces::pair) {
            Some((x, y)) => {
                let other = if x as usize == fi { y } else { x };
                !looks.compatible(faces, fi, other as usize)
            }
            None => true,
        }
    }

    /// The creases that darken any of face `fi`: its own, and those of
    /// the faces lying with it that come near enough (the ones touching
    /// it, round a corner or across a seam, and the ones touching those,
    /// for as long as they're within reach: past a short stretch of floor
    /// between two cells, the next cell's walls). Each from where to
    /// where, and how far its darkening reaches (as far as in the face
    /// it's an edge of: so it's the same to every face it reaches into).
    fn creases_about(&self, pts: &[Vec3], faces: &[Face], looks: &Looks, fi: usize) -> Vec<(u32, u32, f32)> {
        let face = &faces[fi];
        let n = face.ids.len();
        // How near the stretch from `a` to `b` comes to the face.
        let off = |a: Vec3, b: Vec3| (0..n).map(|k| apart(a, b, pts[face.ids[k] as usize], pts[face.ids[(k + 1) % n] as usize])).fold(f32::MAX, f32::min);
        let within = |g: usize| faces[g].edges().any(|(a, b)| off(pts[a as usize], pts[b as usize]) < self.reach);
        let mut about: Vec<u32> = vec![fi as u32];
        let mut k = 0;
        while k < about.len() {
            let g = about[k] as usize;
            k += 1;
            for id in &faces[g].ids {
                for h in &self.at[self.starts[*id as usize] as usize..self.starts[*id as usize + 1] as usize] {
                    if !about.contains(h) && looks.compatible(faces, fi, *h as usize) && within(*h as usize) {
                        about.push(*h);
                    }
                }
            }
        }
        let mut found = Vec::new();
        for g in about {
            let (g, width) = (g as usize, self.width[g as usize]);
            if width <= 0.0 {
                continue;
            }
            for (a, b) in faces[g].edges().filter(|(a, b)| self.is_crease(faces, looks, g, *a, *b)) {
                if g == fi || off(pts[a as usize], pts[b as usize]) < width {
                    found.push((a, b, width));
                }
            }
        }
        found
    }
}

/// How far apart the stretches from `a0` to `a1` and from `b0` to `b1` are
/// where they come nearest.
fn apart(a0: Vec3, a1: Vec3, b0: Vec3, b1: Vec3) -> f32 {
    let (d1, d2, r) = (a1 - a0, b1 - b0, a0 - b0);
    let (a, e, f) = (d1.length_squared(), d2.length_squared(), d2.dot(r));
    let (s, t);
    if a <= 1e-12 && e <= 1e-12 {
        return a0.distance(b0);
    }
    if a <= 1e-12 {
        (s, t) = (0.0, (f / e).clamp(0.0, 1.0));
    } else {
        let c = d1.dot(r);
        if e <= 1e-12 {
            (s, t) = ((-c / a).clamp(0.0, 1.0), 0.0);
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let s0 = if denom > 1e-12 { ((b * f - c * e) / denom).clamp(0.0, 1.0) } else { 0.0 };
            let t0 = (b * s0 + f) / e;
            if t0 < 0.0 {
                (s, t) = ((-c / a).clamp(0.0, 1.0), 0.0);
            } else if t0 > 1.0 {
                (s, t) = (((b - c) / a).clamp(0.0, 1.0), 1.0);
            } else {
                (s, t) = (s0, t0);
            }
        }
    }
    (a0 + d1 * s).distance(b0 + d2 * t)
}

/// Smallest width of a convex face, measured perpendicular to each edge.
fn min_width(pts: &[Vec3], f: &Face) -> f32 {
    let mut best = f32::INFINITY;
    for (a, b) in f.edges() {
        let (pa, pb) = (pts[a as usize], pts[b as usize]);
        let Some(d) = (pb - pa).try_normalize() else { continue };
        let m = f.normal.cross(d);
        let extent = f.ids.iter().map(|&id| (pts[id as usize] - pa).dot(m)).fold(0.0, f32::max);
        best = best.min(extent);
    }
    best
}

/// Triangulate a simple polygon (counter-clockwise seen from `n`, possibly
/// non-convex, possibly with straight vertices) by ear clipping. An ear is
/// only cut if no other vertex lies inside it or on its edges, so no
/// zero-area triangles appear and no boundary vertex is skipped.
pub(crate) fn triangulate(pts: &[Vec3], n: Vec3) -> Vec<[usize; 3]> {
    if pts.len() < 3 {
        return Vec::new();
    }
    let scale = pts.iter().map(|p| p.distance_squared(pts[0])).fold(0.0, f32::max);
    let eps = 1e-7 * scale.max(1e-6);
    let cross = |a: usize, b: usize, c: usize| (pts[b] - pts[a]).cross(pts[c] - pts[a]).dot(n);
    let mut idx: Vec<usize> = (0..pts.len()).collect();
    let mut out = Vec::with_capacity(pts.len() - 2);
    while idx.len() > 3 {
        let m = idx.len();
        let ear = (0..m).find(|&k| {
            let (a, b, c) = (idx[(k + m - 1) % m], idx[k], idx[(k + 1) % m]);
            cross(a, b, c) > eps
                && !idx.iter().any(|&v| {
                    v != a && v != b && v != c && cross(a, b, v) >= -eps && cross(b, c, v) >= -eps && cross(c, a, v) >= -eps
                })
        });
        let Some(k) = ear else { break };
        out.push([idx[(k + m - 1) % m], idx[k], idx[(k + 1) % m]]);
        idx.remove(k);
    }
    if idx.len() == 3 && cross(idx[0], idx[1], idx[2]) > eps {
        out.push([idx[0], idx[1], idx[2]]);
    }
    out
}

/// Texture axes for a face: walls get horizontal U and downward V so bricks
/// stay upright.
pub fn uv_axes(n: Vec3) -> (Vec3, Vec3) {
    if n.y.abs() > 0.999 {
        (Vec3::X, Vec3::Z)
    } else {
        let t = Vec3::Y.cross(n).normalize();
        let b = n.cross(t);
        (t, -b)
    }
}

/// Triangulate a convex polygon (counter-clockwise seen from `n`), which
/// may have vertices in the middle of its straight edges: every vertex is
/// a corner of some triangle (none is left hanging on another's edge), and
/// no triangle is flat. As few triangles as there can be: two fewer than
/// vertices.
pub(crate) fn fan(pts: &[Vec3], n: Vec3) -> Vec<[usize; 3]> {
    let m = pts.len();
    if m < 3 {
        return Vec::new();
    }
    let at = |k: usize| k % m;
    let corner: Vec<bool> = (0..m)
        .map(|k| {
            let (e1, e2) = (pts[k] - pts[at(k + m - 1)], pts[at(k + 1)] - pts[k]);
            let l = e1.length() * e2.length();
            l > 1e-12 && !straight((e1.cross(e2).dot(n) / l, e1.dot(e2) / l))
        })
        .collect();
    if corner.iter().filter(|c| **c).count() < 3 {
        return triangulate(pts, n);
    }
    // From a corner `v`: to the corners after it in turn, with what's on
    // the straight edges into and out of it fanned from the corners next
    // to them instead. (From one where those two fans aren't of the same
    // triangle.)
    for v in (0..m).filter(|k| corner[*k]) {
        let a = (1..m).find(|k| corner[at(v + k)]).unwrap_or(1);
        let b = (1..m).rev().find(|k| corner[at(v + k)]).unwrap_or(m - 1);
        let (out_of, into) = (a > 1, b < m - 1);
        if a >= b || (out_of && into && b - a == 1) {
            continue;
        }
        let mut tris = Vec::with_capacity(m - 2);
        let (from, to) = (if out_of { a + 1 } else { a }, if into { b - 1 } else { b });
        if out_of {
            tris.extend((0..a).map(|j| [at(v + a + 1), at(v + j), at(v + j + 1)]));
        }
        tris.extend((from..to).map(|k| [v, at(v + k), at(v + k + 1)]));
        if into {
            tris.extend((b..m).map(|j| [at(v + b - 1), at(v + j), at(v + j + 1)]));
        }
        return tris;
    }
    triangulate(pts, n)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad(x0: f32, z0: f32, x1: f32, z1: f32) -> Poly {
        // Counter-clockwise seen from above (+Y).
        Poly {
            pts: vec![Vec3::new(x0, 0.0, z0), Vec3::new(x0, 0.0, z1), Vec3::new(x1, 0.0, z1), Vec3::new(x1, 0.0, z0)],
            normal: Vec3::Y,
            surface: Surface::Floor,
            style: Style::Interior,
        }
    }

    #[test]
    fn grid_of_squares_becomes_one_quad() {
        let mut polys = Vec::new();
        for i in 0..5 {
            for j in 0..3 {
                polys.push(quad(i as f32, j as f32, i as f32 + 1.0, j as f32 + 1.0));
            }
        }
        // (Darkened along its four sides or not: two triangles.)
        for edge_width in [0.0, 0.2] {
            let m = mesh(polys.iter().map(|p| Poly { pts: p.pts.clone(), ..*p }).collect(), edge_width, 1.0, &|_, _, _| LinearRgba::WHITE);
            assert_eq!(m.polygons_out, 1);
            assert_eq!(m.surfaces[0].positions.len(), 4);
            assert_eq!(m.surfaces[0].indices.len(), 6);
            assert_eq!(m.edges.len(), if edge_width > 0.0 { 4 } else { 0 });
        }
    }

    /// How bright the point (x, z) of a floor is, by each polygon of `m`
    /// that it's in.
    fn shades(m: &Meshed, x: f32, z: f32) -> Vec<f32> {
        let buf = &m.surfaces[0];
        let mut all = Vec::new();
        for t in buf.indices.chunks(3) {
            let p = |k: usize| Vec2::new(buf.positions[t[k] as usize][0], buf.positions[t[k] as usize][2]);
            let q = Vec2::new(x, z);
            let side = |a: Vec2, b: Vec2| (b - a).perp_dot(q - a);
            let (s0, s1, s2) = (side(p(0), p(1)), side(p(1), p(2)), side(p(2), p(0)));
            if (s0 >= -1e-5 && s1 >= -1e-5 && s2 >= -1e-5) || (s0 <= 1e-5 && s1 <= 1e-5 && s2 <= 1e-5) {
                all.push(shade(&m.edges, buf.uv1[t[0] as usize], [x, z]));
            }
        }
        all
    }

    #[test]
    fn l_shape_stays_two_convex_pieces_without_dark_seam() {
        // Three unit squares forming an L: (0,0), (1,0) and (0,1).
        let polys = vec![quad(0.0, 0.0, 1.0, 1.0), quad(1.0, 0.0, 2.0, 1.0), quad(0.0, 1.0, 1.0, 2.0)];
        let m = mesh(polys, 0.2, 1.0, &|_, _, _| LinearRgba::WHITE);
        assert_eq!(m.polygons_out, 2);
        assert_eq!(m.surfaces[0].indices.len(), 3 * 5, "a rectangle with a corner on one side, and a square");
        // Only the L's real outline is dark: how far a point is from it
        // (the inside corner included) is all that its brightness goes by,
        // whichever piece it's in, and wherever the seam between them is.
        let outline = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)].map(|(x, z)| Vec2::new(x, z));
        let far = |p: Vec2| {
            (0..6)
                .map(|k| {
                    let (a, b) = (outline[k], outline[(k + 1) % 6]);
                    p.distance(a + (b - a) * ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0))
                })
                .fold(f32::MAX, f32::min)
        };
        let mut seen = 0;
        for i in 0..=40 {
            for j in 0..=40 {
                let p = Vec2::new(i as f32 * 0.05, j as f32 * 0.05);
                let want = EDGE_SHADE + (1.0 - EDGE_SHADE) * (far(p) / 0.2).min(1.0);
                for s in shades(&m, p.x, p.y) {
                    assert!((s - want).abs() < 1e-3, "{p}: {s}, not {want}");
                    seen += 1;
                }
            }
        }
        assert!(seen > 1200);
    }

    #[test]
    fn a_convex_polygon_with_vertices_along_its_sides_is_fanned_with_none_left_hanging() {
        // A triangle, a square and a hexagon, with one, two or three of
        // their sides (or all) in several stretches, starting from each
        // vertex in turn: two triangles fewer than vertices, none flat,
        // all the right way up, and as big together as the polygon.
        let mut rng = crate::maze::Rng::new(4);
        for sides in [3usize, 4, 6] {
            for cut in 0..(1usize << sides) {
                let corner = |k: usize| {
                    let a = k as f32 / sides as f32 * std::f32::consts::TAU;
                    Vec3::new(a.cos(), 0.0, -a.sin()) * 2.0
                };
                let mut pts = Vec::new();
                for k in 0..sides {
                    pts.push(corner(k));
                    if cut >> k & 1 == 1 {
                        let n = 1 + (rng.next_u64() % 3) as usize;
                        pts.extend((1..=n).map(|j| corner(k).lerp(corner(k + 1), j as f32 / (n + 1) as f32)));
                    }
                }
                for start in 0..pts.len() {
                    let mut turned = pts.clone();
                    turned.rotate_left(start);
                    let tris = fan(&turned, Vec3::Y);
                    assert_eq!(tris.len(), turned.len() - 2, "{sides} sides, cut {cut:b}, from {start}");
                    let area = |t: &[usize; 3]| (turned[t[1]] - turned[t[0]]).cross(turned[t[2]] - turned[t[0]]).dot(Vec3::Y) * 0.5;
                    assert!(tris.iter().all(|t| area(t) > 1e-4), "{sides} sides, cut {cut:b}, from {start}: a flat one, or one upside down");
                    let whole: f32 = (1..sides - 1).map(|k| (corner(k) - corner(0)).cross(corner(k + 1) - corner(0)).dot(Vec3::Y) * 0.5).sum();
                    assert!((tris.iter().map(area).sum::<f32>() - whole).abs() < 1e-4);
                    // (Each stretch of each side is a side of one triangle.)
                    for k in 0..turned.len() {
                        let (a, b) = (k, (k + 1) % turned.len());
                        assert_eq!(tris.iter().filter(|t| (0..3).any(|i| t[i] == a && t[(i + 1) % 3] == b)).count(), 1);
                    }
                }
            }
        }
    }

    #[test]
    fn triangulate_keeps_straight_vertices() {
        // Square with an extra vertex in the middle of one edge.
        let pts = [Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 1.0), Vec3::X, Vec3::new(0.5, 0.0, 0.0)];
        let tris = triangulate(&pts, Vec3::Y);
        assert_eq!(tris.len(), 3);
        let uses_mid = tris.iter().any(|t| t.contains(&4));
        assert!(uses_mid);
    }
}
