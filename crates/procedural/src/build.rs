//! Turns a maze into render meshes (one per surface material) and collision
//! triangles.
//!
//! Each cell is shrunk towards its centre; the space between the shrunk cells
//! is solid wall. A passage between two cells is a short prism ("tunnel")
//! joining their shrunk faces, so walls get real thickness. The builders here
//! only produce a soup of convex polygons; [`crate::mesher`] merges coplanar
//! neighbours and shades the creases.

use bevy_color::{LinearRgba, Mix, Srgba};
use bevy_math::Vec3;

use crate::geometry::{Dim, Geometry};
use crate::maze::Maze;
use crate::mesher::{self, Poly};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Floor = 0,
    Wall = 1,
    Ceiling = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Interior,
    Exterior,
    WallTop,
}

#[derive(Clone, Debug)]
pub struct BuildParams {
    /// Cells are scaled by this factor around their centre (1 - wall fraction).
    pub shrink: f32,
    /// 2D only.
    pub wall_height: f32,
    /// 2D only: close the top of the maze.
    pub ceiling: bool,
    /// World size of one texture repeat.
    pub texture_size: f32,
    /// Width of the darkened band along creases (0 = off). Makes the shapes
    /// of the cells readable without real shadows.
    pub edge_width: f32,
}

#[derive(Default, Clone)]
pub struct MeshBuf {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
    /// Where each vertex is in a lightmap, if it's lit by one (none, or
    /// one for every vertex).
    pub uv1: Vec<[f32; 2]>,
}

impl MeshBuf {
    /// Whether it's to be lit by a lightmap.
    pub fn lightmapped(&self) -> bool {
        !self.uv1.is_empty() && self.uv1.len() == self.positions.len()
    }
}

pub struct MazeMeshes {
    /// Indexed by [`Surface`].
    pub surfaces: [MeshBuf; 3],
    pub collision: Vec<[Vec3; 3]>,
    /// Convex polygons before and after merging coplanar neighbours.
    pub polygons: (usize, usize),
    /// The creases its surfaces are darkened along
    /// ([`mesher::Meshed::edges`]: each corner's second texture coordinates
    /// say which are its polygon's).
    pub edges: Vec<mesher::Edge>,
}

fn newell(pts: &[Vec3]) -> Vec3 {
    let mut n = Vec3::ZERO;
    for i in 0..pts.len() {
        n += pts[i].cross(pts[(i + 1) % pts.len()]);
    }
    n
}

fn classify(normal: Vec3) -> Surface {
    if normal.y > 0.5 {
        Surface::Floor
    } else if normal.y < -0.5 {
        Surface::Ceiling
    } else {
        Surface::Wall
    }
}

#[derive(Default)]
struct Soup {
    polys: Vec<Poly>,
}

impl Soup {
    /// Add a convex polygon facing roughly `want`. Without an explicit surface
    /// the material is chosen from the facing direction.
    fn add(&mut self, pts: &[Vec3], want: Vec3, surface: Option<Surface>, style: Style) {
        let n = newell(pts);
        if n.length_squared() < 1e-10 {
            return;
        }
        let n = n.normalize();
        let (pts, normal) = if n.dot(want) < 0.0 { (pts.iter().rev().copied().collect(), -n) } else { (pts.to_vec(), n) };
        let surface = surface.unwrap_or_else(|| classify(normal));
        self.polys.push(Poly { pts, normal, surface, style });
    }
}

/// Smooth colour field over the maze: four corner colours blended across the
/// floor plan, darker on lower levels. Being (nearly) linear in position, it
/// survives interpolation across large merged polygons.
struct Palette {
    min: Vec3,
    inv_size: Vec3,
    three: bool,
}

impl Palette {
    fn new(geo: &Geometry) -> Self {
        Self { min: geo.min, inv_size: 1.0 / (geo.max - geo.min).max(Vec3::splat(1e-3)), three: geo.dim == Dim::Three }
    }

    fn base(&self, p: Vec3) -> Srgba {
        let corners = [
            Srgba::new(0.30, 0.42, 0.95, 1.0), // -x -z: blue
            Srgba::new(0.85, 0.32, 0.72, 1.0), // +x -z: magenta
            Srgba::new(0.22, 0.72, 0.48, 1.0), // -x +z: green
            Srgba::new(0.90, 0.68, 0.25, 1.0), // +x +z: amber
        ];
        let r = ((p - self.min) * self.inv_size).clamp(Vec3::ZERO, Vec3::ONE);
        let c = corners[0].mix(&corners[1], r.x).mix(&corners[2].mix(&corners[3], r.x), r.z);
        if self.three {
            let f = 0.6 + 0.5 * r.y;
            Srgba::new(c.red * f, c.green * f, c.blue * f, 1.0)
        } else {
            c
        }
    }
}

fn surface_color(base: Srgba, surface: Surface, style: Style) -> LinearRgba {
    let c = match style {
        Style::Exterior => Srgba::new(0.42, 0.42, 0.46, 1.0),
        Style::WallTop => Srgba::new(0.36, 0.35, 0.34, 1.0),
        Style::Interior => {
            let (neutral, amount) = match surface {
                Surface::Floor => (Srgba::new(0.62, 0.58, 0.52, 1.0), 0.30),
                Surface::Wall => (Srgba::new(0.80, 0.76, 0.72, 1.0), 0.70),
                Surface::Ceiling => (Srgba::new(0.70, 0.70, 0.76, 1.0), 0.40),
            };
            neutral.mix(&base, amount)
        }
    };
    c.into()
}

pub fn build(maze: &Maze, p: &BuildParams) -> MazeMeshes {
    let mut soup = Soup::default();
    match maze.geo.dim {
        Dim::Two => build_2d(maze, p, &mut soup),
        Dim::Three => build_3d(maze, p, &mut soup),
    }
    let palette = Palette::new(&maze.geo);
    let color = |pos: Vec3, surface: Surface, style: Style| surface_color(palette.base(pos), surface, style);
    let m = mesher::mesh(soup.polys, p.edge_width, p.texture_size, &color);
    MazeMeshes {
        surfaces: m.surfaces,
        collision: m.collision,
        polygons: (m.polygons_in, m.polygons_out),
        edges: m.edges,
    }
}

fn build_2d(maze: &Maze, p: &BuildParams, soup: &mut Soup) {
    let geo = &maze.geo;
    let s = p.shrink;
    let up = Vec3::Y * p.wall_height;
    let lift = |pts: &[Vec3]| -> Vec<Vec3> { pts.iter().map(|v| *v + up).collect() };
    for (ci, cell) in geo.cells.iter().enumerate() {
        let c = cell.center;
        let shr = |v: Vec3| c + (v - c) * s;
        let poly: Vec<Vec3> = geo.polygon(ci).collect();
        let carved: Vec<Vec3> = poly.iter().map(|v| shr(*v)).collect();

        // Floor (and ceiling) only where the cell is carved out, so their
        // edges meet the walls; the underside and roof close the slab.
        soup.add(&carved, Vec3::Y, Some(Surface::Floor), Style::Interior);
        soup.add(&poly, Vec3::NEG_Y, Some(Surface::Ceiling), Style::Exterior);
        if p.ceiling {
            soup.add(&lift(&carved), Vec3::NEG_Y, Some(Surface::Ceiling), Style::Interior);
            soup.add(&lift(&poly), Vec3::Y, Some(Surface::Ceiling), Style::Exterior);
        }

        for face in &cell.faces {
            let (a, b) = (face.verts[0], face.verts[1]);
            let (sa, sb) = (shr(a), shr(b));
            match face.link.filter(|l| maze.open[*l as usize]) {
                None => {
                    soup.add(&[sa, sb, sb + up, sa + up], -face.normal, Some(Surface::Wall), Style::Interior);
                    if face.link.is_none() {
                        soup.add(&[a, b, b + up, a + up], face.normal, Some(Surface::Wall), Style::Exterior);
                    }
                    if !p.ceiling {
                        soup.add(&[a + up, b + up, sb + up, sa + up], Vec3::Y, Some(Surface::Ceiling), Style::WallTop);
                    }
                }
                Some(l) => {
                    let link = &geo.links[l as usize];
                    let xa = a * s + link.point * (1.0 - s);
                    let xb = b * s + link.point * (1.0 - s);
                    let along = (b - a).normalize();
                    soup.add(&[sa, xa, xa + up, sa + up], along, Some(Surface::Wall), Style::Interior);
                    soup.add(&[sb, xb, xb + up, sb + up], -along, Some(Surface::Wall), Style::Interior);
                    soup.add(&[sa, sb, xb, xa], Vec3::Y, Some(Surface::Floor), Style::Interior);
                    if p.ceiling {
                        soup.add(&lift(&[sa, sb, xb, xa]), Vec3::NEG_Y, Some(Surface::Ceiling), Style::Interior);
                    } else {
                        soup.add(&[a + up, xa + up, sa + up], Vec3::Y, Some(Surface::Ceiling), Style::WallTop);
                        soup.add(&[b + up, sb + up, xb + up], Vec3::Y, Some(Surface::Ceiling), Style::WallTop);
                    }
                }
            }
        }
    }
}

fn build_3d(maze: &Maze, p: &BuildParams, soup: &mut Soup) {
    let geo = &maze.geo;
    let s = p.shrink;
    for cell in &geo.cells {
        let c = cell.center;
        for face in &cell.faces {
            let inner: Vec<Vec3> = face.verts.iter().map(|v| c + (*v - c) * s).collect();
            match face.link.filter(|l| maze.open[*l as usize]) {
                None => {
                    soup.add(&inner, -face.normal, None, Style::Interior);
                    if face.link.is_none() {
                        soup.add(&face.verts, face.normal, None, Style::Exterior);
                    }
                }
                Some(l) => {
                    let point = geo.links[l as usize].point;
                    let x: Vec<Vec3> = face.verts.iter().map(|v| *v * s + point * (1.0 - s)).collect();
                    let n = face.verts.len();
                    for i in 0..n {
                        let j = (i + 1) % n;
                        // Points from this edge towards the middle of the face.
                        let want = face.normal.cross(face.verts[j] - face.verts[i]);
                        soup.add(&[inner[i], inner[j], x[j], x[i]], want, None, Style::Interior);
                    }
                }
            }
        }
    }
}

/// Is `p` in open (walkable) space rather than inside a wall? Points outside
/// the maze count as open.
pub fn is_open_space(maze: &Maze, p: &BuildParams, pos: Vec3) -> bool {
    let geo = &maze.geo;
    let s = p.shrink;
    if geo.dim == Dim::Two && (pos.y < 0.0 || pos.y > p.wall_height) {
        return true;
    }
    let Some(ci) = locate(geo, pos) else {
        return true;
    };
    let cell = &geo.cells[ci];
    let c = cell.center;
    let shr = |v: Vec3| c + (v - c) * s;
    // Inside the shrunk cell?
    if cell.faces.iter().all(|f| (pos - shr(f.verts[0])).dot(f.normal) <= 0.0) {
        return true;
    }
    // Inside one of its open tunnels?
    for f in &cell.faces {
        let Some(l) = f.link.filter(|l| maze.open[*l as usize]) else { continue };
        let point = geo.links[l as usize].point;
        let inner: Vec<Vec3> = f.verts.iter().map(|v| shr(*v)).collect();
        if (pos - inner[0]).dot(f.normal) < 0.0 || (pos - f.verts[0]).dot(f.normal) > 0.0 {
            continue;
        }
        let x: Vec<Vec3> = f.verts.iter().map(|v| *v * s + point * (1.0 - s)).collect();
        let (verts, inner, x) = if geo.dim == Dim::Two {
            // Edges become vertical rectangles.
            let up = Vec3::Y * p.wall_height;
            (
                vec![f.verts[0], f.verts[1], f.verts[1] + up, f.verts[0] + up],
                vec![inner[0], inner[1], inner[1] + up, inner[0] + up],
                vec![x[0], x[1], x[1] + up, x[0] + up],
            )
        } else {
            (f.verts.clone(), inner, x)
        };
        let n = verts.len();
        let centre = x.iter().copied().sum::<Vec3>() / n as f32;
        let inside = (0..n).all(|i| {
            let j = (i + 1) % n;
            let mut m = (inner[j] - inner[i]).cross(x[i] - inner[i]);
            if (centre - inner[i]).dot(m) < 0.0 {
                m = -m;
            }
            (pos - inner[i]).dot(m) >= 0.0
        });
        if inside {
            return true;
        }
    }
    false
}

/// The cell containing `pos` (2D cells extend vertically).
pub fn locate(geo: &Geometry, pos: Vec3) -> Option<usize> {
    let reach = geo.cell_size * 3.0;
    let mut best: Option<(usize, f32)> = None;
    for (ci, cell) in geo.cells.iter().enumerate() {
        let mut d = cell.center - pos;
        if geo.dim == Dim::Two {
            d.y = 0.0;
        }
        let d2 = d.length_squared();
        if d2 > reach * reach || best.is_some_and(|(_, b)| b <= d2) {
            continue;
        }
        if geo.cell_contains(ci, pos, 1e-4) {
            best = Some((ci, d2));
        }
    }
    best.map(|(c, _)| c)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::geometry::{GenParams, Honeycomb, Orientation, Tiling, generate};
    use crate::maze::Algorithm;

    #[test]
    fn meshes_are_watertight_with_seamless_colours() {
        let cases = [
            (Dim::Two, Tiling::Square, Honeycomb::default(), Orientation::Upright, false),
            (Dim::Two, Tiling::Square, Honeycomb::default(), Orientation::Upright, true),
            (Dim::Two, Tiling::Hexagonal, Honeycomb::default(), Orientation::Upright, false),
            (Dim::Two, Tiling::SnubSquare, Honeycomb::default(), Orientation::Upright, false),
            (Dim::Two, Tiling::TruncatedTrihexagonal, Honeycomb::default(), Orientation::Upright, true),
            (Dim::Three, Tiling::default(), Honeycomb::Prisms(Tiling::Square), Orientation::Upright, false),
            (Dim::Three, Tiling::default(), Honeycomb::TetrahedraOctahedra, Orientation::VertexUp, false),
            (Dim::Three, Tiling::default(), Honeycomb::TruncatedOctahedra, Orientation::Upright, false),
            (Dim::Three, Tiling::default(), Honeycomb::RhombicDodecahedra, Orientation::EdgeUp, false),
        ];
        let q = |p: [f32; 3]| p.map(|v| (v * 1e3).round() as i64);
        let area = |a: Vec3, b: Vec3, c: Vec3| (b - a).cross(c - a).length() * 0.5;
        // (cell size, wall fraction): the defaults, and the thinnest walls the
        // menu allows, which used to make shading bands overlap.
        let sizes = [(4.0, 0.18), (2.0, 0.05)];
        for ((dim, tiling, honeycomb, orientation, ceiling), (cell, wall)) in
            cases.into_iter().flat_map(|c| sizes.map(move |s| (c, s)))
        {
            let label = format!("{dim:?} {tiling:?} {honeycomb:?} {orientation:?} ceiling={ceiling} cell={cell} wall={wall}");
            let params = GenParams { dim, tiling, honeycomb, orientation, size: [7, 3, 7], cell_size: cell };
            let maze = Maze::generate(generate(&params), Algorithm::Backtracker, 0.3, 5);
            let bp = BuildParams { shrink: 1.0 - wall, wall_height: 3.0, ceiling, texture_size: 1.6, edge_width: 0.1 * cell };
            let m = build(&maze, &bp);

            // Every triangle edge is shared by exactly two triangles: no holes,
            // no T-junctions (which would show up as sparkling cracks).
            let mut edges: HashMap<([i64; 3], [i64; 3]), u32> = HashMap::new();
            for buf in &m.surfaces {
                for t in buf.indices.chunks(3) {
                    for k in 0..3 {
                        let a = q(buf.positions[t[k] as usize]);
                        let b = q(buf.positions[t[(k + 1) % 3] as usize]);
                        *edges.entry(if a < b { (a, b) } else { (b, a) }).or_default() += 1;
                    }
                }
            }
            let open: Vec<_> = edges.iter().filter(|(_, n)| **n != 2).collect();
            assert!(
                open.is_empty(),
                "{label}: {} edges not shared by exactly two triangles, e.g. {:?}",
                open.len(),
                &open[..open.len().min(6)]
            );

            // The same point on the same plane always has the same colour, so
            // seams between unmerged pieces can't show.
            let mut colours: HashMap<([i64; 3], [i64; 3]), [f32; 4]> = HashMap::new();
            for buf in &m.surfaces {
                for (i, c) in buf.colors.iter().enumerate() {
                    let key = (q(buf.positions[i]), q(buf.normals[i]));
                    if let Some(old) = colours.insert(key, *c) {
                        assert!(old.iter().zip(c).all(|(a, b)| (a - b).abs() < 1e-4), "{label}: colour seam at {:?}", buf.positions[i]);
                    }
                }
            }

            // What's drawn is what's solid, triangle for triangle: no more
            // triangles than each polygon takes (a wall's rectangle, two).
            let mut render = 0.0;
            for buf in &m.surfaces {
                for t in buf.indices.chunks(3) {
                    let p = |k: usize| Vec3::from_array(buf.positions[t[k] as usize]);
                    render += area(p(0), p(1), p(2));
                }
            }
            let collide: f32 = m.collision.iter().map(|t| area(t[0], t[1], t[2])).sum();
            assert!((render - collide).abs() < 1e-4 * collide, "{label}: render area {render} vs collision {collide}");
            assert_eq!(m.surfaces.iter().map(|b| b.indices.len() / 3).sum::<usize>(), m.collision.len(), "{label}");
            assert!(m.polygons.1 < m.polygons.0, "{label}: nothing merged");
            let corners: usize = m.surfaces.iter().map(|b| b.positions.len()).sum();
            assert_eq!(m.collision.len(), corners - 2 * m.polygons.1, "{label}: two triangles fewer than corners, a polygon");

            // The darkening along the creases is the same from both sides
            // of a seam: wherever two polygons that lie together share a
            // stretch of an edge, each makes the same of every point of it.
            type Side = ([i64; 3], [i64; 3], [i64; 3]);
            let mut sides: HashMap<Side, Vec<(usize, u32, u32)>> = HashMap::new();
            for (s, buf) in m.surfaces.iter().enumerate() {
                assert!(buf.lightmapped() || buf.positions.is_empty(), "{label}: corners that don't say which creases are theirs");
                for t in buf.indices.chunks(3) {
                    for k in 0..3 {
                        let (i, j) = (t[k], t[(k + 1) % 3]);
                        let (a, b) = (q(buf.positions[i as usize]), q(buf.positions[j as usize]));
                        let key = if a < b { (a, b, q(buf.normals[i as usize])) } else { (b, a, q(buf.normals[i as usize])) };
                        sides.entry(key).or_default().push(if a < b { (s, i, j) } else { (s, j, i) });
                    }
                }
            }
            let mut seams = 0;
            for pair in sides.values().filter(|v| v.len() == 2 && v[0].0 == v[1].0) {
                let buf = &m.surfaces[pair[0].0];
                let ((_, a0, b0), (_, a1, b1)) = (pair[0], pair[1]);
                if buf.uv1[a0 as usize] == buf.uv1[a1 as usize] {
                    continue;
                }
                seams += 1;
                for share in [0.0, 0.03, 0.2, 0.5, 0.8, 0.97, 1.0] {
                    let at = |a: u32, b: u32| std::array::from_fn(|k| buf.uvs[a as usize][k] + (buf.uvs[b as usize][k] - buf.uvs[a as usize][k]) * share);
                    let (one, two) = (mesher::shade(&m.edges, buf.uv1[a0 as usize], at(a0, b0)), mesher::shade(&m.edges, buf.uv1[a1 as usize], at(a1, b1)));
                    assert!((one - two).abs() < 2e-3, "{label}: a seam shows at {:?}: {one} and {two}", buf.positions[a0 as usize]);
                }
            }
            assert!(seams > 10 || dim == Dim::Three, "{label}: {seams} seams");
            let most = m.surfaces.iter().flat_map(|b| &b.uv1).map(|n| n[1] as usize).max().unwrap_or(0);
            let tris = m.collision.len();
            eprintln!("{label}: {tris} triangles, {} creases listed, at most {most} to a polygon", m.edges.len());
            assert!(most <= mesher::MOST_EDGES, "{label}: {most} creases about one polygon");
        }
    }

    #[test]
    fn collision_faces_open_space() {
        // Just in front of every collision triangle is open space, and just
        // behind a wall is solid (or outside the maze). 2D floors have no
        // thickness: their undersides face down, back to back with them.
        // (Only 2D: `is_open_space` takes points just outside a 3D maze for
        // the inside of its outer walls.)
        let (dim, honeycomb, orientation) = (Dim::Two, Honeycomb::default(), Orientation::Upright);
        for tiling in [Tiling::Hexagonal, Tiling::Square, Tiling::TruncatedSquare] {
            let params = GenParams { dim, tiling, honeycomb, orientation, size: [5, 1, 5], cell_size: 5.0 };
            let maze = Maze::generate(generate(&params), Algorithm::Kruskal, 0.2, 3);
            let bp = BuildParams { shrink: 0.8, wall_height: 3.0, ceiling: false, texture_size: 1.6, edge_width: 0.3 };
            for t in build(&maze, &bp).collision {
                let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize();
                let mid = (t[0] + t[1] + t[2]) / 3.0;
                // Near a corner a little way out can be inside the next wall,
                // and `is_open_space` is a few centimetres out along some
                // passage walls: open at any of these distances will do.
                let front = [0.004, 0.02, 0.1].iter().any(|d| is_open_space(&maze, &bp, mid + n * *d));
                assert!(front, "{tiling:?}: solid in front of {t:?}");
                let back = mid - n * 0.02;
                let floor = n.y.abs() > 0.99 && mid.y.abs() < 1e-3;
                let outside = locate(&maze.geo, back).is_none();
                assert!(floor || outside || !is_open_space(&maze, &bp, back), "{tiling:?}: open behind {t:?}");
            }
        }
    }

    #[test]
    fn open_space_matches_passages() {
        let cases = [
            (Dim::Two, Tiling::TruncatedSquare, Honeycomb::default(), Orientation::Upright),
            (Dim::Three, Tiling::default(), Honeycomb::TetrahedraOctahedra, Orientation::Upright),
            (Dim::Three, Tiling::default(), Honeycomb::RhombicDodecahedra, Orientation::VertexUp),
        ];
        for (dim, tiling, honeycomb, orientation) in cases {
            let params = GenParams { dim, tiling, honeycomb, orientation, size: [6, 3, 6], cell_size: 5.0 };
            let maze = Maze::generate(generate(&params), Algorithm::Kruskal, 0.2, 9);
            let bp = BuildParams { shrink: 0.8, wall_height: 3.0, ceiling: false, texture_size: 1.6, edge_width: 0.3 };
            let lift = if dim == Dim::Two { Vec3::Y * 1.5 } else { Vec3::ZERO };
            for c in &maze.geo.cells {
                assert!(is_open_space(&maze, &bp, c.center + lift), "{dim:?}: cell centre not open");
            }
            for (li, link) in maze.geo.links.iter().enumerate() {
                let a = maze.geo.cells[link.cells[0] as usize].center;
                // Just inside cell A, on the face.
                let p = link.point + (a - link.point) * 0.01 + lift;
                assert_eq!(is_open_space(&maze, &bp, p), maze.open[li], "{dim:?} {honeycomb:?}: link {li}");
            }
        }
    }
}
