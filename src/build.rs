//! Turns a maze into render meshes (one per surface material) and collision
//! triangles.
//!
//! Each cell is shrunk towards its centre; the space between the shrunk cells
//! is solid wall. A passage between two cells is a short prism ("tunnel")
//! joining their shrunk faces, so walls get real thickness.

use bevy::asset::RenderAssetUsages;
use bevy::color::{ColorToComponents, Hsla, LinearRgba, Mix, Srgba};
use bevy::math::{Vec2, Vec3};
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};

use crate::geometry::{Dim, Geometry};
use crate::maze::Maze;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Floor = 0,
    Wall = 1,
    Ceiling = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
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
    /// Width of the darkened band along polygon edges (0 = off). Makes the
    /// shapes of the cells readable without real shadows.
    pub edge_width: f32,
}

#[derive(Default)]
pub struct MeshBuf {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl MeshBuf {
    pub fn into_mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

pub struct MazeMeshes {
    /// Indexed by [`Surface`].
    pub surfaces: [MeshBuf; 3],
    pub collision: Vec<[Vec3; 3]>,
    texture_size: f32,
    edge_width: f32,
}

/// Brightness of polygon edges relative to their interior.
const EDGE_SHADE: f32 = 0.35;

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

/// Texture axes for a face: walls get horizontal U and downward V so bricks
/// stay upright.
fn uv_axes(n: Vec3) -> (Vec3, Vec3) {
    if n.y.abs() > 0.999 {
        (Vec3::X, Vec3::Z)
    } else {
        let t = Vec3::Y.cross(n).normalize();
        let b = n.cross(t);
        (t, -b)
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

impl MazeMeshes {
    fn new(texture_size: f32, edge_width: f32) -> Self {
        Self { surfaces: Default::default(), collision: Vec::new(), texture_size, edge_width }
    }

    /// Emit a convex polygon facing roughly `want`. `colors` holds either one
    /// base colour or one per point. Without an explicit surface the material
    /// is chosen from the facing direction.
    fn poly(&mut self, pts: &[Vec3], want: Vec3, colors: &[Srgba], surface: Option<Surface>, style: Style) {
        let n = newell(pts);
        if n.length_squared() < 1e-10 {
            return;
        }
        let flip = n.dot(want) < 0.0;
        let normal = if flip { -n.normalize() } else { n.normalize() };
        let surface = surface.unwrap_or_else(|| classify(normal));
        let (tu, tv) = uv_axes(normal);
        let inv = 1.0 / self.texture_size;
        let count = pts.len();
        let order = |k: usize| if flip { count - 1 - k } else { k };

        // Points in output order (counter-clockwise seen from the front).
        let outer: Vec<Vec3> = (0..count).map(|k| pts[order(k)]).collect();
        let cols: Vec<LinearRgba> = (0..count)
            .map(|k| surface_color(colors[order(k).min(colors.len() - 1)], surface, style))
            .collect();
        for k in 1..count - 1 {
            self.collision.push([outer[0], outer[k], outer[k + 1]]);
        }

        // Inner polygon: every edge moved inwards by `edge_width` (limited so
        // small polygons don't turn inside out).
        let centroid = outer.iter().copied().sum::<Vec3>() / count as f32;
        let inner: Vec<Vec3> = (0..count)
            .map(|i| {
                let p = outer[i];
                let e1 = (p - outer[(i + count - 1) % count]).normalize();
                let e2 = (outer[(i + 1) % count] - p).normalize();
                let bisector = (normal.cross(e1) + normal.cross(e2)).normalize_or_zero();
                let cos_half = bisector.dot(normal.cross(e1)).max(0.25);
                let offset = bisector * (self.edge_width / cos_half);
                let to_centre = centroid - p;
                if offset.length_squared() > to_centre.length_squared() * 0.16 { p + to_centre * 0.4 } else { p + offset }
            })
            .collect();

        let buf = &mut self.surfaces[surface as usize];
        let base = buf.positions.len() as u32;
        let ring = self.edge_width > 0.0;
        for (k, p) in outer.iter().chain(if ring { inner.iter() } else { [].iter() }).enumerate() {
            buf.positions.push(p.to_array());
            buf.normals.push(normal.to_array());
            buf.uvs.push([p.dot(tu) * inv, p.dot(tv) * inv]);
            let c = cols[k % count];
            let c = if ring && k < count { c * EDGE_SHADE } else { c };
            buf.colors.push(LinearRgba { alpha: 1.0, ..c }.to_f32_array());
        }
        let n = count as u32;
        let first = if ring { base + n } else { base };
        for k in 1..n - 1 {
            buf.indices.extend([first, first + k, first + k + 1]);
        }
        if ring {
            for i in 0..n {
                let j = (i + 1) % n;
                let (oi, oj, ii, ij) = (base + i, base + j, base + n + i, base + n + j);
                buf.indices.extend([oi, oj, ij, oi, ij, ii]);
            }
        }
    }
}

/// Base colour of a cell: hue from its direction around the maze centre,
/// saturation from the distance to it, lightness from its height; different
/// cell shapes get slightly different lightness.
fn cell_colors(geo: &Geometry) -> Vec<Srgba> {
    let mut kinds: Vec<u8> = geo.cells.iter().map(|c| c.kind).collect();
    kinds.sort_unstable();
    kinds.dedup();
    let size = (geo.max - geo.min).max(Vec3::splat(1e-3));
    geo.cells
        .iter()
        .map(|c| {
            let rel = (c.center - geo.min) / size;
            let d = Vec2::new(rel.x - 0.5, rel.z - 0.5);
            let hue = (d.y.atan2(d.x).to_degrees() + 360.0) % 360.0;
            let sat = (d.length() * 1.5).clamp(0.12, 0.7);
            let mut light = if geo.dim == Dim::Three { 0.38 + rel.y * 0.3 } else { 0.5 };
            let kind_index = kinds.iter().position(|k| *k == c.kind).unwrap_or(0);
            light *= [1.0, 0.78, 1.15, 0.9][kind_index % 4];
            Hsla::hsl(hue, sat, light.clamp(0.05, 0.9)).into()
        })
        .collect()
}

pub fn build(maze: &Maze, p: &BuildParams) -> MazeMeshes {
    let mut out = MazeMeshes::new(p.texture_size, p.edge_width);
    let colors = cell_colors(&maze.geo);
    match maze.geo.dim {
        Dim::Two => build_2d(maze, p, &colors, &mut out),
        Dim::Three => build_3d(maze, p, &colors, &mut out),
    }
    out
}

fn mid(a: Srgba, b: Srgba) -> Srgba {
    a.mix(&b, 0.5)
}

fn build_2d(maze: &Maze, p: &BuildParams, colors: &[Srgba], out: &mut MazeMeshes) {
    let geo = &maze.geo;
    let s = p.shrink;
    let up = Vec3::Y * p.wall_height;
    for (ci, cell) in geo.cells.iter().enumerate() {
        let col = colors[ci];
        let c = cell.center;
        let shr = |v: Vec3| c + (v - c) * s;
        let poly: Vec<Vec3> = geo.polygon(ci).collect();

        out.poly(&poly, Vec3::Y, &[col], Some(Surface::Floor), Style::Interior);
        out.poly(&poly, Vec3::NEG_Y, &[col], Some(Surface::Ceiling), Style::Exterior);
        if p.ceiling {
            let top: Vec<Vec3> = poly.iter().map(|v| *v + up).collect();
            out.poly(&top, Vec3::NEG_Y, &[col], Some(Surface::Ceiling), Style::Interior);
            out.poly(&top, Vec3::Y, &[col], Some(Surface::Ceiling), Style::Exterior);
        }

        for face in &cell.faces {
            let (a, b) = (face.verts[0], face.verts[1]);
            let (sa, sb) = (shr(a), shr(b));
            match face.link.filter(|l| maze.open[*l as usize]) {
                None => {
                    out.poly(&[sa, sb, sb + up, sa + up], -face.normal, &[col], Some(Surface::Wall), Style::Interior);
                    if face.link.is_none() {
                        out.poly(&[a, b, b + up, a + up], face.normal, &[col], Some(Surface::Wall), Style::Exterior);
                    }
                    if !p.ceiling {
                        out.poly(&[a + up, b + up, sb + up, sa + up], Vec3::Y, &[col], Some(Surface::Ceiling), Style::WallTop);
                    }
                }
                Some(l) => {
                    let link = &geo.links[l as usize];
                    let other = colors[link.other(ci as u32) as usize];
                    let m = mid(col, other);
                    let xa = a * s + link.point * (1.0 - s);
                    let xb = b * s + link.point * (1.0 - s);
                    let along = (b - a).normalize();
                    out.poly(&[sa, xa, xa + up, sa + up], along, &[col, m, m, col], Some(Surface::Wall), Style::Interior);
                    out.poly(&[sb, xb, xb + up, sb + up], -along, &[col, m, m, col], Some(Surface::Wall), Style::Interior);
                    if !p.ceiling {
                        out.poly(&[a + up, xa + up, sa + up], Vec3::Y, &[col], Some(Surface::Ceiling), Style::WallTop);
                        out.poly(&[b + up, sb + up, xb + up], Vec3::Y, &[col], Some(Surface::Ceiling), Style::WallTop);
                    }
                }
            }
        }
    }
}

fn build_3d(maze: &Maze, p: &BuildParams, colors: &[Srgba], out: &mut MazeMeshes) {
    let geo = &maze.geo;
    let s = p.shrink;
    for (ci, cell) in geo.cells.iter().enumerate() {
        let col = colors[ci];
        let c = cell.center;
        for face in &cell.faces {
            let inner: Vec<Vec3> = face.verts.iter().map(|v| c + (*v - c) * s).collect();
            match face.link.filter(|l| maze.open[*l as usize]) {
                None => {
                    out.poly(&inner, -face.normal, &[col], None, Style::Interior);
                    if face.link.is_none() {
                        out.poly(&face.verts, face.normal, &[col], None, Style::Exterior);
                    }
                }
                Some(l) => {
                    let link = &geo.links[l as usize];
                    let m = mid(col, colors[link.other(ci as u32) as usize]);
                    let x: Vec<Vec3> = face.verts.iter().map(|v| *v * s + link.point * (1.0 - s)).collect();
                    let n = face.verts.len();
                    for i in 0..n {
                        let j = (i + 1) % n;
                        // Points from this edge towards the middle of the face.
                        let want = face.normal.cross(face.verts[j] - face.verts[i]);
                        out.poly(&[inner[i], inner[j], x[j], x[i]], want, &[col, col, m, m], None, Style::Interior);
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
    use super::*;
    use crate::geometry::{GenParams, Honeycomb, Orientation, Tiling, generate};
    use crate::maze::Algorithm;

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
