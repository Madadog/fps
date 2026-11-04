//! Turns the polygon soup built in [`crate::build`] into render meshes and
//! collision triangles.
//!
//! * Coplanar neighbours are merged into larger convex polygons wherever the
//!   union stays convex, and vertices left in the middle of straight edges are
//!   dropped (only when every polygon using them sees them as straight, so no
//!   T-junctions appear). Fewer vertices and triangles.
//! * Edges where the surface actually bends ("creases") get a darkened band
//!   that reads like ambient occlusion / outlines. Seams between coplanar
//!   polygons that couldn't be merged get no band; both sides of a seam are
//!   split at the same points with the same colours, so they stay invisible.

use std::collections::VecDeque;

use bevy::color::{ColorToComponents, LinearRgba};
use bevy::math::Vec3;
use bevy::platform::collections::HashMap;

use crate::build::{MeshBuf, Style, Surface};

/// Points closer than this are the same vertex.
const WELD: f32 = 1e-3;
/// Sine of the smallest turn still treated as a corner.
const TURN_EPS: f32 = 1e-3;
/// Brightness at creases relative to the rest of a surface.
const EDGE_SHADE: f32 = 0.35;

/// A convex polygon, counter-clockwise seen from the side `normal` points to.
pub struct Poly {
    pub pts: Vec<Vec3>,
    pub normal: Vec3,
    pub surface: Surface,
    pub style: Style,
}

pub struct Meshed {
    /// Indexed by [`Surface`].
    pub surfaces: [MeshBuf; 3],
    pub collision: Vec<[Vec3; 3]>,
    pub polygons_in: usize,
    pub polygons_out: usize,
    /// Faces too thin for a shading band (drawn as a plain fan).
    pub unbanded: usize,
}

struct Face {
    ids: Vec<u32>,
    normal: Vec3,
    surface: Surface,
    style: Style,
    alive: bool,
}

impl Face {
    /// Same plane and look: may be merged, and the edge between them is a seam.
    fn compatible(&self, other: &Face) -> bool {
        self.surface == other.surface && self.style == other.style && self.normal.dot(other.normal) > 0.9999
    }

    fn edges(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        let n = self.ids.len();
        (0..n).map(move |k| (self.ids[k], self.ids[(k + 1) % n]))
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

/// Merges points closer than [`WELD`]. Buckets are four weld distances wide,
/// so a point only needs to look into a neighbouring bucket when it lies
/// within one weld distance of that side.
#[derive(Default)]
struct Welder {
    /// First point in each bucket; further ones are chained through `next`.
    heads: HashMap<[i64; 3], u32>,
    next: Vec<u32>,
    pts: Vec<Vec3>,
}

impl Welder {
    const BUCKET: f32 = 4.0 * WELD;

    fn id(&mut self, p: Vec3) -> u32 {
        let f = p / Self::BUCKET;
        let k = f.floor();
        let base = [k.x as i64, k.y as i64, k.z as i64];
        let near = |frac: f32| (if frac < 0.25 { -1 } else { 0 }, if frac > 0.75 { 1 } else { 0 });
        let ((x0, x1), (y0, y1), (z0, z1)) = (near(f.x - k.x), near(f.y - k.y), near(f.z - k.z));
        for dx in x0..=x1 {
            for dy in y0..=y1 {
                for dz in z0..=z1 {
                    let mut cur = self.heads.get(&[base[0] + dx, base[1] + dy, base[2] + dz]).copied().unwrap_or(u32::MAX);
                    while cur != u32::MAX {
                        if self.pts[cur as usize].distance_squared(p) < WELD * WELD {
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
    let mut welder = Welder::default();
    let mut faces: Vec<Face> = polys
        .into_iter()
        .filter_map(|p| {
            let mut ids: Vec<u32> = p.pts.iter().map(|v| welder.id(*v)).collect();
            ids.dedup();
            while ids.len() > 1 && ids[0] == ids[ids.len() - 1] {
                ids.pop();
            }
            (ids.len() >= 3).then_some(Face { ids, normal: p.normal, surface: p.surface, style: p.style, alive: true })
        })
        .collect();
    let pts = welder.pts;

    merge(&pts, &mut faces);
    drop_straight_vertices(&pts, &mut faces);
    faces.retain(|f| f.alive);

    let topo = Topology::new(&pts, &faces, edge_width);
    let mut out = Meshed {
        surfaces: Default::default(),
        collision: Vec::new(),
        polygons_in,
        polygons_out: faces.len(),
        unbanded: 0,
    };
    let mut emitter = Emitter { texture_size, color, local: Vec::new(), tris: Vec::new() };
    for fi in 0..faces.len() {
        emit_face(&pts, &faces, &topo, fi, &mut emitter, &mut out);
    }
    out
}

// ---------------------------------------------------------------------------
// Merging

fn merge(pts: &[Vec3], faces: &mut [Face]) {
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
            if a == b || !faces[a].alive || !faces[b].alive || !faces[a].compatible(&faces[b]) {
                continue;
            }
            let (keep, gone) = if faces[a].ids.len() >= faces[b].ids.len() { (a, b) } else { (b, a) };
            fresh.clear();
            if try_merge(pts, faces, &mut edges, keep, gone, e, &mut fresh) {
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

/// Remove vertices that are straight (180°) in every face using them.
fn drop_straight_vertices(pts: &[Vec3], faces: &mut [Face]) {
    let mut corner = vec![false; pts.len()];
    for f in faces.iter().filter(|f| f.alive) {
        let n = f.ids.len();
        for k in 0..n {
            if !straight(turn(pts, f.normal, f.ids[(k + n - 1) % n], f.ids[k], f.ids[(k + 1) % n])) {
                corner[f.ids[k] as usize] = true;
            }
        }
    }
    for f in faces.iter_mut().filter(|f| f.alive) {
        f.ids.retain(|id| corner[*id as usize]);
    }
}

// ---------------------------------------------------------------------------
// Creases, seams and edge shading

struct Topology {
    /// Faces using each undirected edge.
    edges: EdgeMap,
    /// Vertex lies on a crease.
    dark: Vec<bool>,
    /// Width of the darkened band in each face.
    width: Vec<f32>,
    /// Where the darkness near a dark end of a seam fades out, ordered from
    /// the edge's lower vertex id. Both faces of the seam insert these
    /// points, so the two sides match exactly.
    splits: HashMap<(u32, u32), Vec<Vec3>>,
}

impl Topology {
    fn new(pts: &[Vec3], faces: &[Face], edge_width: f32) -> Self {
        let edges = edge_map(faces);
        let mut topo = Topology { edges, dark: vec![false; pts.len()], width: Vec::new(), splits: HashMap::new() };
        for (fi, f) in faces.iter().enumerate() {
            for (a, b) in f.edges() {
                if topo.is_crease(faces, fi, a, b) {
                    topo.dark[a as usize] = true;
                    topo.dark[b as usize] = true;
                }
            }
        }
        topo.width = faces
            .iter()
            .map(|f| if edge_width > 0.0 { (0.3 * min_width(pts, f)).min(edge_width) } else { 0.0 })
            .collect();

        let mut splits = HashMap::new();
        for (&(u, v), entry) in &topo.edges {
            let Some((f0, f1)) = entry.pair() else { continue };
            let (f0, f1) = (f0.min(f1) as usize, f0.max(f1) as usize);
            if !faces[f0].compatible(&faces[f1]) {
                continue;
            }
            let (pu, pv) = (pts[u as usize], pts[v as usize]);
            let len = pu.distance(pv);
            if len < 1e-6 {
                continue;
            }
            let mut ts: Vec<f32> = Vec::new();
            for (x, y) in [(u, v), (v, u)] {
                if !topo.dark[x as usize] {
                    continue;
                }
                let e = (pts[y as usize] - pts[x as usize]) / len;
                let mut local = Vec::new();
                for fi in [f0, f1] {
                    // The other edge of this face at x: if it's a crease, its
                    // band ends where its inner border meets the seam.
                    let f = &faces[fi];
                    let n = f.ids.len();
                    let Some(k) = f.ids.iter().position(|&id| id == x) else { continue };
                    let (prev, next) = (f.ids[(k + n - 1) % n], f.ids[(k + 1) % n]);
                    let (oa, ob) = if next == y { (prev, x) } else { (x, next) };
                    if !topo.is_crease(faces, fi, oa, ob) {
                        continue;
                    }
                    let m = f.normal.cross((pts[ob as usize] - pts[oa as usize]).normalize());
                    let em = e.dot(m);
                    local.push(if em > 1e-3 { topo.width[fi] / em } else { topo.width[fi] });
                }
                if local.is_empty() {
                    // Touches a crease only at the vertex: a small corner fade.
                    local.push(topo.width[f0].min(topo.width[f1]));
                }
                for t in local {
                    let t = t.min(0.45 * len);
                    if t > 1e-4 {
                        ts.push(if x == u { t } else { len - t });
                    }
                }
            }
            if ts.is_empty() {
                continue;
            }
            ts.sort_by(f32::total_cmp);
            ts.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
            splits.insert((u, v), ts.iter().map(|t| pu + (pv - pu) * (*t / len)).collect());
        }
        topo.splits = splits;
        topo
    }

    /// Does the surface bend at this edge of face `fi`?
    fn is_crease(&self, faces: &[Face], fi: usize, a: u32, b: u32) -> bool {
        match self.edges.get(&edge_key(a, b)).and_then(EdgeFaces::pair) {
            Some((x, y)) => {
                let other = if x as usize == fi { y } else { x };
                !faces[fi].compatible(&faces[other as usize])
            }
            None => true,
        }
    }

    /// Split points of the seam a–b, ordered from a to b.
    fn splits_between(&self, a: u32, b: u32) -> Vec<Vec3> {
        let Some(s) = self.splits.get(&edge_key(a, b)) else { return Vec::new() };
        let mut s = s.clone();
        if a > b {
            s.reverse();
        }
        s
    }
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

/// Where the inner borders of the bands along edges (prev → x) and
/// (x → next), offset by `w1` and `w2`, meet.
fn miter(px: Vec3, prev: Vec3, next: Vec3, n: Vec3, w1: f32, w2: f32) -> Vec3 {
    let e1 = (px - prev).normalize();
    let e2 = (next - px).normalize();
    let (m1, m2) = (n.cross(e1), n.cross(e2));
    let den = e1.dot(m2);
    if den.abs() < 1e-3 {
        px + m1 * w1.max(w2)
    } else {
        px + m1 * w1 + e1 * ((w2 - w1 * m1.dot(m2)) / den)
    }
}

/// Triangulate a simple polygon (counter-clockwise seen from `n`, possibly
/// non-convex, possibly with straight vertices) by ear clipping. An ear is
/// only cut if no other vertex lies inside it or on its edges, so no
/// zero-area triangles appear and no boundary vertex is skipped.
fn triangulate(pts: &[Vec3], n: Vec3) -> Vec<[usize; 3]> {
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

// ---------------------------------------------------------------------------
// Emission

/// Collects one face's vertices (shared between its band and interior) and
/// triangles, then writes them out.
struct Emitter<'a> {
    texture_size: f32,
    color: &'a dyn Fn(Vec3, Surface, Style) -> LinearRgba,
    local: Vec<(Vec3, bool)>,
    tris: Vec<[u32; 3]>,
}

impl Emitter<'_> {
    fn vertex(&mut self, pos: Vec3, dark: bool) -> u32 {
        // Recently added vertices are the likeliest matches.
        if let Some(i) = self.local.iter().rposition(|(p, d)| *d == dark && p.distance_squared(pos) < 1e-12) {
            return i as u32;
        }
        self.local.push((pos, dark));
        (self.local.len() - 1) as u32
    }

    fn finish(&mut self, buf: &mut MeshBuf, face: &Face) {
        let base = buf.positions.len() as u32;
        let (tu, tv) = uv_axes(face.normal);
        let inv = 1.0 / self.texture_size;
        for &(pos, dark) in &self.local {
            let mut c = (self.color)(pos, face.surface, face.style);
            if dark {
                c = LinearRgba { red: c.red * EDGE_SHADE, green: c.green * EDGE_SHADE, blue: c.blue * EDGE_SHADE, alpha: 1.0 };
            }
            buf.positions.push(pos.to_array());
            buf.normals.push(face.normal.to_array());
            buf.uvs.push([pos.dot(tu) * inv, pos.dot(tv) * inv]);
            buf.colors.push(c.to_f32_array());
        }
        buf.indices.extend(self.tris.iter().flat_map(|t| t.map(|i| base + i)));
        self.local.clear();
        self.tris.clear();
    }

    /// Add a simple polygon given as (position, dark) pairs.
    fn polygon(&mut self, face: &Face, verts: &[(Vec3, bool)]) {
        let mut v: Vec<(Vec3, bool)> = Vec::with_capacity(verts.len());
        for p in verts {
            if v.last().is_none_or(|l| l.0.distance_squared(p.0) > 1e-10) {
                v.push(*p);
            }
        }
        while v.len() > 1 && v[0].0.distance_squared(v[v.len() - 1].0) <= 1e-10 {
            v.pop();
        }
        let positions: Vec<Vec3> = v.iter().map(|p| p.0).collect();
        let n = face.normal;
        let area = |a: usize, b: usize, c: usize| (positions[b] - positions[a]).cross(positions[c] - positions[a]).dot(n);
        let tris: Vec<[usize; 3]> = match positions.len() {
            0..=2 => Vec::new(),
            3 => if area(0, 1, 2) > 1e-9 { vec![[0, 1, 2]] } else { Vec::new() },
            // Quads: use whichever diagonal keeps both halves non-degenerate
            // (so no vertex is left hanging on the other diagonal).
            4 if area(0, 1, 2) > 1e-9 && area(0, 2, 3) > 1e-9 => vec![[0, 1, 2], [0, 2, 3]],
            4 if area(1, 2, 3) > 1e-9 && area(1, 3, 0) > 1e-9 => vec![[1, 2, 3], [1, 3, 0]],
            _ => triangulate(&positions, n),
        };
        for [a, b, c] in tris {
            let ia = self.vertex(v[a].0, v[a].1);
            let ib = self.vertex(v[b].0, v[b].1);
            let ic = self.vertex(v[c].0, v[c].1);
            self.tris.push([ia, ib, ic]);
        }
    }
}

struct Entry {
    pos: Vec3,
    dark: bool,
    /// Matching point on the inner border of the darkened band.
    inner: Vec3,
}

fn emit_face(pts: &[Vec3], faces: &[Face], topo: &Topology, fi: usize, emitter: &mut Emitter, out: &mut Meshed) {
    let face = &faces[fi];
    let n = face.ids.len();
    let nrm = face.normal;
    let w = topo.width[fi];
    let p = |id: u32| pts[id as usize];

    let outer: Vec<Vec3> = face.ids.iter().map(|&id| p(id)).collect();
    for [a, b, c] in triangulate(&outer, nrm) {
        out.collision.push([outer[a], outer[b], outer[c]]);
    }

    // Boundary (with seam split points) paired with the inner band border.
    let mut seq: Vec<Entry> = Vec::with_capacity(n * 2);
    for k in 0..n {
        let (prev, x, next) = (face.ids[(k + n - 1) % n], face.ids[k], face.ids[(k + 1) % n]);
        let px = p(x);
        let in_crease = topo.is_crease(faces, fi, prev, x);
        let out_crease = topo.is_crease(faces, fi, x, next);
        let in_splits = if in_crease { Vec::new() } else { topo.splits_between(prev, x) };
        let out_splits = if out_crease { Vec::new() } else { topo.splits_between(x, next) };
        let dark = topo.dark[x as usize];
        if dark && w > 0.0 {
            // Inner points around x, from the incoming side to the outgoing
            // side: fade-out points on seams, and the band's inner corner.
            let is_straight = straight(turn(pts, nrm, prev, x, next));
            if !in_crease {
                seq.push(Entry { pos: px, dark, inner: in_splits.last().copied().unwrap_or(px) });
            }
            if in_crease && out_crease {
                seq.push(Entry { pos: px, dark, inner: miter(px, p(prev), p(next), nrm, w, w) });
            } else if is_straight {
                // A crease ending in line with a seam (or a crease touching
                // the middle of a straight seam): the band's end is offset
                // straight inwards, separate from the fade along the seam.
                let m = nrm.cross((p(next) - px).normalize());
                seq.push(Entry { pos: px, dark, inner: px + m * w });
            }
            if !out_crease {
                seq.push(Entry { pos: px, dark, inner: out_splits.first().copied().unwrap_or(px) });
            }
        } else {
            seq.push(Entry { pos: px, dark, inner: px });
        }
        seq.extend(out_splits.into_iter().map(|s| Entry { pos: s, dark: false, inner: s }));
    }

    if band_is_valid(&outer, &seq, nrm) {
        let len = seq.len();
        for k in 0..len {
            let (e0, e1) = (&seq[k], &seq[(k + 1) % len]);
            emitter.polygon(face, &[(e0.pos, e0.dark), (e1.pos, e1.dark), (e1.inner, false), (e0.inner, false)]);
        }
        let inner: Vec<(Vec3, bool)> = seq.iter().map(|e| (e.inner, false)).collect();
        emitter.polygon(face, &inner);
    } else {
        // Degenerate band (very thin face): fan from the centre instead.
        out.unbanded += 1;
        let centre = outer.iter().copied().sum::<Vec3>() / n as f32;
        let len = seq.len();
        for k in 0..len {
            let (e0, e1) = (&seq[k], &seq[(k + 1) % len]);
            emitter.polygon(face, &[(centre, false), (e0.pos, e0.dark), (e1.pos, e1.dark)]);
        }
    }
    emitter.finish(&mut out.surfaces[face.surface as usize], face);
}

/// The band must fit the face: inner points inside the (convex) face, no
/// band quad folding over, and the inner border a simple loop running the
/// same way as the boundary.
fn band_is_valid(outer: &[Vec3], seq: &[Entry], n: Vec3) -> bool {
    let len = seq.len();
    for k in 0..len {
        let (e0, e1) = (&seq[k], &seq[(k + 1) % len]);
        let along = e1.pos - e0.pos;
        if along.length_squared() > 1e-10 && (e1.inner - e0.inner).dot(along) < -1e-6 {
            return false;
        }
    }
    let on = outer.len();
    let inside = |p: Vec3| {
        (0..on).all(|k| {
            let (a, b) = (outer[k], outer[(k + 1) % on]);
            (b - a).cross(p - a).dot(n) >= -1e-5 * (b - a).length()
        })
    };
    if !seq.iter().all(|e| inside(e.inner)) {
        return false;
    }
    let mut inner: Vec<Vec3> = Vec::with_capacity(len);
    for e in seq {
        if inner.last().is_none_or(|l: &Vec3| l.distance_squared(e.inner) > 1e-10) {
            inner.push(e.inner);
        }
    }
    while inner.len() > 1 && inner[0].distance_squared(inner[inner.len() - 1]) <= 1e-10 {
        inner.pop();
    }
    let m = inner.len();
    if m < 3 {
        return false;
    }
    // Positive area and no two non-adjacent edges crossing.
    let area: f32 = (1..m - 1).map(|k| (inner[k] - inner[0]).cross(inner[k + 1] - inner[0]).dot(n)).sum();
    if area <= 0.0 {
        return false;
    }
    let (tu, tv) = uv_axes(n);
    let flat: Vec<(f32, f32)> = inner.iter().map(|p| (p.dot(tu), p.dot(tv))).collect();
    let orient = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    for i in 0..m {
        for j in i + 2..m {
            if i == 0 && j == m - 1 {
                continue;
            }
            let (a, b, c, d) = (flat[i], flat[(i + 1) % m], flat[j], flat[(j + 1) % m]);
            let (d1, d2) = (orient(a, b, c), orient(a, b, d));
            let (d3, d4) = (orient(c, d, a), orient(c, d, b));
            if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
                return false;
            }
        }
    }
    true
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
        let m = mesh(polys, 0.0, 1.0, &|_, _, _| LinearRgba::WHITE);
        assert_eq!(m.polygons_out, 1);
        assert_eq!(m.surfaces[0].positions.len(), 4);
        assert_eq!(m.surfaces[0].indices.len(), 6);
    }

    #[test]
    fn l_shape_stays_two_convex_pieces_without_dark_seam() {
        // Three unit squares forming an L: (0,0), (1,0) and (0,1).
        let polys = vec![quad(0.0, 0.0, 1.0, 1.0), quad(1.0, 0.0, 2.0, 1.0), quad(0.0, 1.0, 1.0, 2.0)];
        let m = mesh(polys, 0.2, 1.0, &|_, _, _| LinearRgba::WHITE);
        assert_eq!(m.polygons_out, 2);
        // Only the L's real outline may be dark; whichever seam splits it
        // must not show.
        let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
        let on_outline = |x: f32, z: f32| {
            near(x, 0.0)
                || near(z, 0.0)
                || (near(x, 2.0) && z <= 1.0)
                || (near(z, 1.0) && x >= 1.0)
                || (near(x, 1.0) && z >= 1.0)
                || (near(z, 2.0) && x <= 1.0)
        };
        let buf = &m.surfaces[0];
        for (p, c) in buf.positions.iter().zip(&buf.colors) {
            if c[0] < 0.99 {
                assert!(on_outline(p[0], p[2]), "dark vertex away from the outline at {p:?}");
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
