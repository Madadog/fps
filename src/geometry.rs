//! Cell shapes for the maze.
//!
//! * 2D mazes use periodic tilings of the plane by regular polygons (the three
//!   regular tilings plus a selection of Archimedean ones).
//! * 3D mazes use space-filling honeycombs: stacked prisms of any of the 2D
//!   tilings, plus several honeycombs built from Platonic / Archimedean /
//!   Catalan solids.
//!
//! Every tiling is described by a small "unit": lattice vectors plus the
//! prototiles that sit inside one lattice cell. Copies whose centres fall
//! inside the requested box are kept, glued together face-to-face (by welding
//! their vertices), and the largest connected group becomes the maze.

use std::collections::VecDeque;
use std::f64::consts::PI;

use bevy::math::{DMat3, DQuat, DVec2, DVec3, Vec3};
use bevy::platform::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Dim {
    #[default]
    Two,
    Three,
}

/// Plane tilings made of regular polygons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tiling {
    Square,
    #[default]
    Hexagonal,
    Triangular,
    TruncatedSquare,
    Trihexagonal,
    SnubSquare,
    ElongatedTriangular,
    Rhombitrihexagonal,
    TruncatedHexagonal,
    TruncatedTrihexagonal,
}

impl Tiling {
    pub const ALL: [Tiling; 10] = [
        Tiling::Square,
        Tiling::Hexagonal,
        Tiling::Triangular,
        Tiling::TruncatedSquare,
        Tiling::Trihexagonal,
        Tiling::SnubSquare,
        Tiling::ElongatedTriangular,
        Tiling::Rhombitrihexagonal,
        Tiling::TruncatedHexagonal,
        Tiling::TruncatedTrihexagonal,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Tiling::Square => "Squares (4.4.4.4)",
            Tiling::Hexagonal => "Hexagons (6.6.6)",
            Tiling::Triangular => "Triangles (3.3.3.3.3.3)",
            Tiling::TruncatedSquare => "Octagons + squares (4.8.8)",
            Tiling::Trihexagonal => "Hexagons + triangles (3.6.3.6)",
            Tiling::SnubSquare => "Snub square (3.3.4.3.4)",
            Tiling::ElongatedTriangular => "Elongated triangular (3.3.3.4.4)",
            Tiling::Rhombitrihexagonal => "Rhombitrihexagonal (3.4.6.4)",
            Tiling::TruncatedHexagonal => "Dodecagons + triangles (3.12.12)",
            Tiling::TruncatedTrihexagonal => "Dodecagons + hexagons + squares (4.6.12)",
        }
    }

    fn prism_name(self) -> &'static str {
        match self {
            Tiling::Square => "Props",
            Tiling::Hexagonal => "Hexagonal prisms",
            Tiling::Triangular => "Triangular prisms",
            Tiling::TruncatedSquare => "Octagonal + cube prisms",
            Tiling::Trihexagonal => "Hexagonal + triangular prisms",
            Tiling::SnubSquare => "Snub square prisms",
            Tiling::ElongatedTriangular => "Elongated triangular prisms",
            Tiling::Rhombitrihexagonal => "Rhombitrihexagonal prisms",
            Tiling::TruncatedHexagonal => "Dodecagonal + triangular prisms",
            Tiling::TruncatedTrihexagonal => "Dodecagonal + hexagonal + cube prisms",
        }
    }
}

/// Space-filling honeycombs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Honeycomb {
    /// A 2D tiling extruded into prisms and stacked in layers.
    Prisms(Tiling),
    /// Bitruncated cubic honeycomb.
    TruncatedOctahedra,
    /// Voronoi cells of the FCC lattice.
    RhombicDodecahedra,
    /// Alternated cubic honeycomb.
    TetrahedraOctahedra,
    /// Rectified cubic honeycomb.
    CuboctahedraOctahedra,
    /// Truncated cubic honeycomb.
    TruncatedCubesOctahedra,
    /// Quarter cubic honeycomb.
    TruncatedTetrahedraTetrahedra,
}

impl Default for Honeycomb {
    fn default() -> Self {
        Honeycomb::Prisms(Tiling::Square)
    }
}

impl Honeycomb {
    pub fn all() -> Vec<Honeycomb> {
        let mut v = vec![
            Honeycomb::Prisms(Tiling::Square),
            Honeycomb::TruncatedOctahedra,
            Honeycomb::RhombicDodecahedra,
            Honeycomb::TetrahedraOctahedra,
            Honeycomb::CuboctahedraOctahedra,
            Honeycomb::TruncatedCubesOctahedra,
            Honeycomb::TruncatedTetrahedraTetrahedra,
        ];
        v.extend(Tiling::ALL.iter().skip(1).map(|t| Honeycomb::Prisms(*t)));
        v
    }

    pub fn name(self) -> &'static str {
        match self {
            Honeycomb::Prisms(t) => t.prism_name(),
            Honeycomb::TruncatedOctahedra => "Truncated octahedra",
            Honeycomb::RhombicDodecahedra => "Rhombic dodecahedra",
            Honeycomb::TetrahedraOctahedra => "Tetrahedra + octahedra",
            Honeycomb::CuboctahedraOctahedra => "Cuboctahedra + octahedra",
            Honeycomb::TruncatedCubesOctahedra => "Truncated cubes + octahedra",
            Honeycomb::TruncatedTetrahedraTetrahedra => "Truncated tetrahedra + tetrahedra",
        }
    }
}

/// Which way up a 3D honeycomb is placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Orientation {
    /// Lattice axes aligned with the world axes.
    #[default]
    Upright,
    /// A 2-fold axis (1,1,0) points up.
    EdgeUp,
    /// A 3-fold axis (1,1,1) points up.
    VertexUp,
}

impl Orientation {
    pub const ALL: [Orientation; 3] = [Orientation::Upright, Orientation::EdgeUp, Orientation::VertexUp];

    pub fn name(self) -> &'static str {
        match self {
            Orientation::Upright => "Upright",
            Orientation::EdgeUp => "Tilted: (1,1,0) up",
            Orientation::VertexUp => "Tilted: (1,1,1) up",
        }
    }

    fn rotation(self) -> DQuat {
        match self {
            Orientation::Upright => DQuat::IDENTITY,
            Orientation::EdgeUp => DQuat::from_rotation_arc(DVec3::new(1.0, 1.0, 0.0).normalize(), DVec3::Y),
            Orientation::VertexUp => DQuat::from_rotation_arc(DVec3::ONE.normalize(), DVec3::Y),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GenParams {
    pub dim: Dim,
    pub tiling: Tiling,
    pub honeycomb: Honeycomb,
    pub orientation: Orientation,
    /// Approximate number of cells along x, y (levels, 3D only) and z.
    pub size: [u32; 3],
    /// Edge length of a cube with the same volume (3D) / square with the same
    /// area (2D) as the average cell.
    pub cell_size: f32,
}

// ---------------------------------------------------------------------------
// Output

/// A face of a cell. In 2D mazes the "faces" are the polygon's edges, given as
/// two points on the floor plane (y = 0).
#[derive(Clone, Debug)]
pub struct Face {
    /// Counter-clockwise when seen from outside the cell (3D), or the edge in
    /// counter-clockwise polygon order (2D).
    pub verts: Vec<Vec3>,
    /// Outward unit normal.
    pub normal: Vec3,
    /// Shared with a neighbouring cell through this link.
    pub link: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct Cell {
    pub center: Vec3,
    /// Number of sides (2D) or faces (3D); used to tint different cell types.
    pub kind: u8,
    pub faces: Vec<Face>,
}

#[derive(Clone, Debug)]
pub struct Link {
    pub cells: [u32; 2],
    pub faces: [u16; 2],
    /// Where the segment between the two cell centres crosses the shared face.
    pub point: Vec3,
}

impl Link {
    pub fn other(&self, cell: u32) -> u32 {
        if self.cells[0] == cell { self.cells[1] } else { self.cells[0] }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Geometry {
    pub dim: Dim,
    pub cells: Vec<Cell>,
    pub links: Vec<Link>,
    pub min: Vec3,
    pub max: Vec3,
    pub cell_size: f32,
}

impl Geometry {
    /// Polygon outline (2D cells only), counter-clockwise in (x, z).
    pub fn polygon(&self, cell: usize) -> impl Iterator<Item = Vec3> + '_ {
        self.cells[cell].faces.iter().map(|f| f.verts[0])
    }

    /// Is `p` inside the (unshrunk) convex cell? 2D cells are treated as
    /// infinitely tall prisms.
    pub fn cell_contains(&self, cell: usize, p: Vec3, slack: f32) -> bool {
        self.cells[cell]
            .faces
            .iter()
            .all(|f| (p - f.verts[0]).dot(f.normal) <= slack)
    }
}

// ---------------------------------------------------------------------------
// Unit descriptions

/// A prototile: vertices relative to its centre and faces as index lists.
/// For 2D prototiles the faces are the polygon edges (pairs of indices).
#[derive(Clone, Debug)]
struct Proto {
    verts: Vec<DVec3>,
    faces: Vec<Vec<usize>>,
}

#[derive(Clone, Debug)]
struct Unit {
    /// Lattice vectors. For 2D units the middle vector is a dummy (0,1,0).
    basis: [DVec3; 3],
    tiles: Vec<(DVec3, Proto)>,
}

fn regular_polygon(center: DVec2, n: usize, side: f64, start_deg: f64) -> Vec<DVec2> {
    let r = side / (2.0 * (PI / n as f64).sin());
    (0..n)
        .map(|k| {
            let t = start_deg.to_radians() + 2.0 * PI * k as f64 / n as f64;
            center + r * DVec2::new(t.cos(), t.sin())
        })
        .collect()
}

fn dir(deg: f64) -> DVec2 {
    let t = deg.to_radians();
    DVec2::new(t.cos(), t.sin())
}

fn signed_area(poly: &[DVec2]) -> f64 {
    let n = poly.len();
    (0..n).map(|i| poly[i].perp_dot(poly[(i + 1) % n])).sum::<f64>() * 0.5
}

fn polygon_centroid(poly: &[DVec2]) -> DVec2 {
    // Area centroid (equal to the vertex average for regular polygons).
    let n = poly.len();
    let a = signed_area(poly);
    let mut c = DVec2::ZERO;
    for i in 0..n {
        let (p, q) = (poly[i], poly[(i + 1) % n]);
        c += (p + q) * p.perp_dot(q);
    }
    c / (6.0 * a)
}

/// Lattice vectors and polygons (absolute coordinates) of one unit cell of a
/// 2D tiling, with unit edge length.
fn tiling_unit(t: Tiling) -> (DVec2, DVec2, Vec<Vec<DVec2>>) {
    let s3 = 3f64.sqrt();
    let o = DVec2::ZERO;
    match t {
        Tiling::Square => (DVec2::X, DVec2::Y, vec![regular_polygon(o, 4, 1.0, 45.0)]),
        Tiling::Hexagonal => (
            DVec2::new(s3, 0.0),
            DVec2::new(s3 / 2.0, 1.5),
            vec![regular_polygon(o, 6, 1.0, 90.0)],
        ),
        Tiling::Triangular => {
            let h = s3 / 2.0;
            (
                DVec2::X,
                DVec2::new(0.5, h),
                vec![
                    vec![DVec2::new(0.0, 0.0), DVec2::new(1.0, 0.0), DVec2::new(0.5, h)],
                    vec![DVec2::new(1.0, 0.0), DVec2::new(1.5, h), DVec2::new(0.5, h)],
                ],
            )
        }
        Tiling::TruncatedSquare => {
            let w = 1.0 + 2f64.sqrt();
            (
                DVec2::new(w, 0.0),
                DVec2::new(0.0, w),
                vec![
                    regular_polygon(o, 8, 1.0, 22.5),
                    regular_polygon(DVec2::splat(w / 2.0), 4, 1.0, 0.0),
                ],
            )
        }
        Tiling::Trihexagonal => {
            let h = s3 / 2.0;
            (
                DVec2::new(2.0, 0.0),
                DVec2::new(1.0, s3),
                vec![
                    regular_polygon(o, 6, 1.0, 0.0),
                    vec![DVec2::new(1.0, 0.0), DVec2::new(1.5, h), DVec2::new(0.5, h)],
                    vec![DVec2::new(-0.5, h), DVec2::new(0.5, h), DVec2::new(0.0, s3)],
                ],
            )
        }
        Tiling::SnubSquare => {
            // Squares rotated by ±15°, sharing corners; four triangles per cell.
            let b = 2.0 * 15f64.to_radians().cos();
            let s0 = regular_polygon(o, 4, 1.0, 60.0);
            let s1 = regular_polygon(DVec2::splat(b / 2.0), 4, 1.0, 30.0);
            let (p0, p1, p2, p3) = (s0[0], s0[1], s0[2], s0[3]);
            let (q1, q3) = (s1[1], s1[3]);
            let w = p2 + DVec2::new(0.0, b);
            (
                DVec2::new(b, 0.0),
                DVec2::new(0.0, b),
                vec![
                    s0,
                    s1,
                    vec![p0, p3, q3],
                    vec![p0, q1, w],
                    vec![p0, w, p1],
                    vec![q3, p3, p2 + DVec2::new(b, 0.0)],
                ],
            )
        }
        Tiling::ElongatedTriangular => {
            let h = 1.0 + s3 / 2.0;
            (
                DVec2::X,
                DVec2::new(0.5, h),
                vec![
                    vec![DVec2::new(0.0, 0.0), DVec2::new(1.0, 0.0), DVec2::new(1.0, 1.0), DVec2::new(0.0, 1.0)],
                    vec![DVec2::new(0.0, 1.0), DVec2::new(1.0, 1.0), DVec2::new(0.5, h)],
                    vec![DVec2::new(1.0, 1.0), DVec2::new(1.5, h), DVec2::new(0.5, h)],
                ],
            )
        }
        Tiling::Rhombitrihexagonal => {
            let d = 1.0 + s3;
            let (a, b) = (DVec2::new(d, 0.0), d * dir(60.0));
            let mut polys = vec![regular_polygon(o, 6, 1.0, 30.0)];
            for phi in [0.0, 60.0, 120.0] {
                polys.push(regular_polygon(d / 2.0 * dir(phi), 4, 1.0, phi + 45.0));
            }
            polys.push(regular_polygon((a + b) / 3.0, 3, 1.0, 90.0));
            polys.push(regular_polygon((2.0 * a + 2.0 * b) / 3.0, 3, 1.0, 30.0));
            (a, b, polys)
        }
        Tiling::TruncatedHexagonal => {
            let d = 2.0 + s3;
            let (a, b) = (DVec2::new(d, 0.0), d * dir(60.0));
            let polys = vec![
                regular_polygon(o, 12, 1.0, 15.0),
                regular_polygon((a + b) / 3.0, 3, 1.0, 30.0),
                regular_polygon((2.0 * a + 2.0 * b) / 3.0, 3, 1.0, 90.0),
            ];
            (a, b, polys)
        }
        Tiling::TruncatedTrihexagonal => {
            let d = 3.0 + s3;
            let (a, b) = (DVec2::new(d, 0.0), d * dir(60.0));
            let mut polys = vec![regular_polygon(o, 12, 1.0, 15.0)];
            for phi in [0.0, 60.0, 120.0] {
                polys.push(regular_polygon(d / 2.0 * dir(phi), 4, 1.0, phi + 45.0));
            }
            polys.push(regular_polygon((a + b) / 3.0, 6, 1.0, 0.0));
            polys.push(regular_polygon((2.0 * a + 2.0 * b) / 3.0, 6, 1.0, 0.0));
            (a, b, polys)
        }
    }
}

fn lift(p: DVec2) -> DVec3 {
    DVec3::new(p.x, 0.0, p.y)
}

fn unit_2d(t: Tiling) -> Unit {
    let (a, b, polys) = tiling_unit(t);
    let tiles = polys
        .into_iter()
        .map(|mut poly| {
            if signed_area(&poly) < 0.0 {
                poly.reverse();
            }
            let c = polygon_centroid(&poly);
            let n = poly.len();
            let proto = Proto {
                verts: poly.iter().map(|p| lift(*p - c)).collect(),
                faces: (0..n).map(|i| vec![i, (i + 1) % n]).collect(),
            };
            (lift(c), proto)
        })
        .collect();
    Unit { basis: [lift(a), DVec3::Y, lift(b)], tiles }
}

fn unit_prisms(t: Tiling) -> Unit {
    let (a, b, polys) = tiling_unit(t);
    let area = a.perp_dot(b).abs() / polys.len() as f64;
    let h = area.sqrt();
    let tiles = polys
        .into_iter()
        .map(|poly| {
            let c = polygon_centroid(&poly);
            let verts: Vec<DVec3> = poly
                .iter()
                .flat_map(|p| {
                    let q = *p - c;
                    [DVec3::new(q.x, -h / 2.0, q.y), DVec3::new(q.x, h / 2.0, q.y)]
                })
                .collect();
            (lift(c), hull(verts))
        })
        .collect();
    Unit { basis: [lift(a), DVec3::new(0.0, h, 0.0), lift(b)], tiles }
}

/// All coordinate permutations and sign changes of `base` (deduplicated).
fn perms_signs(base: [f64; 3]) -> Vec<DVec3> {
    const PERMS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let mut out: Vec<DVec3> = Vec::new();
    for p in PERMS {
        for signs in 0..8 {
            let mut v = [0.0; 3];
            for i in 0..3 {
                let s = if signs & (1 << i) != 0 { -1.0 } else { 1.0 };
                v[i] = base[p[i]] * s;
            }
            let v = DVec3::from_array(v);
            if !out.iter().any(|u| u.distance_squared(v) < 1e-12) {
                out.push(v);
            }
        }
    }
    out
}

fn negatives(v: DVec3) -> usize {
    v.to_array().iter().filter(|c| **c < 0.0).count()
}

fn octahedron(r: f64) -> Proto {
    hull(perms_signs([r, 0.0, 0.0]))
}

fn tetrahedron(h: f64, even: bool) -> Proto {
    let s = if even { 1.0 } else { -1.0 };
    hull(vec![
        s * DVec3::new(h, h, h),
        s * DVec3::new(h, -h, -h),
        s * DVec3::new(-h, h, -h),
        s * DVec3::new(-h, -h, h),
    ])
}

fn unit_3d(h: Honeycomb) -> Unit {
    let v = DVec3::new;
    match h {
        Honeycomb::Prisms(t) => unit_prisms(t),
        Honeycomb::TruncatedOctahedra => Unit {
            basis: [v(4.0, 0.0, 0.0), v(0.0, 4.0, 0.0), v(2.0, 2.0, 2.0)],
            tiles: vec![(DVec3::ZERO, hull(perms_signs([0.0, 1.0, 2.0])))],
        },
        Honeycomb::RhombicDodecahedra => {
            let mut verts = perms_signs([1.0, 1.0, 1.0]);
            verts.extend(perms_signs([2.0, 0.0, 0.0]));
            Unit {
                basis: [v(2.0, 2.0, 0.0), v(2.0, 0.0, 2.0), v(0.0, 2.0, 2.0)],
                tiles: vec![(DVec3::ZERO, hull(verts))],
            }
        }
        Honeycomb::TetrahedraOctahedra => Unit {
            basis: [v(1.0, 1.0, 0.0), v(1.0, 0.0, 1.0), v(0.0, 1.0, 1.0)],
            tiles: vec![
                (v(1.0, 0.0, 0.0), octahedron(1.0)),
                (v(0.5, 0.5, 0.5), tetrahedron(0.5, false)),
                (v(1.5, 0.5, 0.5), tetrahedron(0.5, true)),
            ],
        },
        Honeycomb::CuboctahedraOctahedra => Unit {
            basis: [DVec3::X, DVec3::Y, DVec3::Z],
            tiles: vec![
                (DVec3::splat(0.5), hull(perms_signs([0.5, 0.5, 0.0]))),
                (DVec3::ZERO, octahedron(0.5)),
            ],
        },
        Honeycomb::TruncatedCubesOctahedra => {
            let xi = 2f64.sqrt() - 1.0;
            let t = 1.0 - 1.0 / 2f64.sqrt();
            Unit {
                basis: [DVec3::X, DVec3::Y, DVec3::Z],
                tiles: vec![
                    (DVec3::splat(0.5), hull(perms_signs([xi / 2.0, 0.5, 0.5]))),
                    (DVec3::ZERO, octahedron(t)),
                ],
            }
        }
        Honeycomb::TruncatedTetrahedraTetrahedra => {
            let tt = perms_signs([3.0, 1.0, 1.0]);
            let even: Vec<DVec3> = tt.iter().copied().filter(|p| negatives(*p).is_multiple_of(2)).collect();
            let odd: Vec<DVec3> = tt.iter().copied().filter(|p| !negatives(*p).is_multiple_of(2)).collect();
            Unit {
                basis: [v(0.0, 4.0, 4.0), v(4.0, 0.0, 4.0), v(4.0, 4.0, 0.0)],
                tiles: vec![
                    (DVec3::ZERO, hull(even)),
                    (DVec3::splat(-2.0), hull(odd)),
                    (DVec3::splat(2.0), tetrahedron(1.0, true)),
                    (DVec3::splat(-4.0), tetrahedron(1.0, false)),
                ],
            }
        }
    }
}

/// Convex hull of a small point set (all points must be vertices). Faces are
/// returned counter-clockwise when seen from outside.
fn hull(pts: Vec<DVec3>) -> Proto {
    let n = pts.len();
    let c = pts.iter().copied().sum::<DVec3>() / n as f64;
    let scale = pts.iter().map(|p| p.distance(c)).fold(0.0, f64::max);
    let eps = 1e-7 * scale;
    let mut planes: Vec<(DVec3, f64)> = Vec::new();
    let mut faces: Vec<Vec<usize>> = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let nrm = (pts[j] - pts[i]).cross(pts[k] - pts[i]);
                if nrm.length() < 1e-9 * scale * scale {
                    continue;
                }
                let mut nrm = nrm.normalize();
                let mut d = nrm.dot(pts[i]);
                if nrm.dot(c) > d {
                    nrm = -nrm;
                    d = -d;
                }
                if pts.iter().any(|p| nrm.dot(*p) > d + eps) {
                    continue;
                }
                if planes.iter().any(|(m, e)| m.dot(nrm) > 1.0 - 1e-9 && (e - d).abs() < eps) {
                    continue;
                }
                let mut on: Vec<usize> = (0..n).filter(|&m| (nrm.dot(pts[m]) - d).abs() < eps).collect();
                let fc = on.iter().map(|&m| pts[m]).sum::<DVec3>() / on.len() as f64;
                let u = (pts[on[0]] - fc).normalize();
                let w = nrm.cross(u);
                let ang = |m: usize| {
                    let q = pts[m] - fc;
                    q.dot(w).atan2(q.dot(u))
                };
                on.sort_by(|&p, &q| ang(p).total_cmp(&ang(q)));
                planes.push((nrm, d));
                faces.push(on);
            }
        }
    }
    Proto { verts: pts, faces }
}

// ---------------------------------------------------------------------------
// Generation

struct Welder {
    q: f64,
    map: HashMap<[i64; 3], u32>,
    pts: Vec<DVec3>,
}

impl Welder {
    fn new(q: f64) -> Self {
        Self { q, map: HashMap::new(), pts: Vec::new() }
    }

    fn id(&mut self, p: DVec3) -> u32 {
        let k = [
            (p.x / self.q).round() as i64,
            (p.y / self.q).round() as i64,
            (p.z / self.q).round() as i64,
        ];
        if let Some(&i) = self.map.get(&k) {
            return i;
        }
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(&i) = self.map.get(&[k[0] + dx, k[1] + dy, k[2] + dz])
                        && self.pts[i as usize].distance(p) < self.q
                    {
                        return i;
                    }
                }
            }
        }
        let i = self.pts.len() as u32;
        self.pts.push(p);
        self.map.insert(k, i);
        i
    }
}

fn newell_normal(pts: &[DVec3]) -> DVec3 {
    let mut n = DVec3::ZERO;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        n += a.cross(b);
    }
    n.normalize_or_zero()
}

struct RawCell {
    center: DVec3,
    tile: usize,
    verts: Vec<DVec3>,
}

pub fn generate(p: &GenParams) -> Geometry {
    let three = p.dim == Dim::Three;
    let unit = if three { unit_3d(p.honeycomb) } else { unit_2d(p.tiling) };
    let ntiles = unit.tiles.len() as f64;
    let l = p.cell_size as f64;
    let basis = DMat3::from_cols(unit.basis[0], unit.basis[1], unit.basis[2]);
    let (k, rot) = if three {
        let vol = basis.determinant().abs() / ntiles;
        (l / vol.cbrt(), p.orientation.rotation())
    } else {
        let area = unit.basis[0].cross(unit.basis[2]).length() / ntiles;
        (l / area.sqrt(), DQuat::IDENTITY)
    };

    let size = p.size.map(|s| s.max(1) as f64);
    let ext = DVec3::new(size[0] * l, if three { size[1] * l } else { 0.0 }, size[2] * l);
    // A small irrational-ish offset avoids cell centres lying exactly on the
    // selection box boundary.
    let origin = if three {
        DVec3::new(0.5137, 0.5093, 0.5071) * l
    } else {
        DVec3::new(0.5137 * l, 0.0, 0.5071 * l)
    };
    let to_world = |local: DVec3| origin + rot * (local * k);
    let inside = |w: DVec3| {
        w.x > 0.0 && w.x < ext.x && w.z > 0.0 && w.z < ext.z && (!three || (w.y > 0.0 && w.y < ext.y))
    };

    // Range of lattice coordinates covering the box.
    let inv = (basis * k).inverse();
    let mut lo = DVec3::splat(f64::INFINITY);
    let mut hi = DVec3::splat(f64::NEG_INFINITY);
    for corner in 0..8 {
        let w = DVec3::new(
            if corner & 1 != 0 { ext.x } else { 0.0 },
            if corner & 2 != 0 { ext.y } else { 0.0 },
            if corner & 4 != 0 { ext.z } else { 0.0 },
        );
        let t = inv * (rot.inverse() * (w - origin));
        lo = lo.min(t);
        hi = hi.max(t);
    }
    let range = |a: f64, b: f64| (a.floor() as i64 - 2)..=(b.ceil() as i64 + 2);
    let jrange = if three { range(lo.y, hi.y) } else { 0..=0 };

    let mut raw: Vec<RawCell> = Vec::new();
    for i in range(lo.x, hi.x) {
        for j in jrange.clone() {
            for m in range(lo.z, hi.z) {
                let base = unit.basis[0] * i as f64 + unit.basis[1] * j as f64 + unit.basis[2] * m as f64;
                for (ti, (tc, proto)) in unit.tiles.iter().enumerate() {
                    let c = to_world(base + *tc);
                    if inside(c) {
                        let verts = proto.verts.iter().map(|v| c + rot * (*v * k)).collect();
                        raw.push(RawCell { center: c, tile: ti, verts });
                    }
                }
            }
        }
    }

    // Weld vertices and match faces.
    let mut welder = Welder::new(1e-4 * l);
    let mut open_faces: HashMap<[u32; 3], (u32, u16)> = HashMap::new();
    let mut pairs: Vec<((u32, u16), (u32, u16))> = Vec::new();
    for (ci, cell) in raw.iter().enumerate() {
        let ids: Vec<u32> = cell.verts.iter().map(|v| welder.id(*v)).collect();
        for (fi, face) in unit.tiles[cell.tile].1.faces.iter().enumerate() {
            let mut key_ids: Vec<u32> = face.iter().map(|&m| ids[m]).collect();
            key_ids.sort_unstable();
            let key = [key_ids[0], key_ids[1], *key_ids.get(2).unwrap_or(&u32::MAX)];
            let me = (ci as u32, fi as u16);
            match open_faces.remove(&key) {
                Some(other) => pairs.push((other, me)),
                None => {
                    open_faces.insert(key, me);
                }
            }
        }
    }

    // Keep the largest face-connected component.
    let mut adj: Vec<Vec<u32>> = vec![Vec::new(); raw.len()];
    for ((a, _), (b, _)) in &pairs {
        adj[*a as usize].push(*b);
        adj[*b as usize].push(*a);
    }
    let mut comp = vec![u32::MAX; raw.len()];
    let mut best = (0usize, 0u32);
    let mut ncomp = 0u32;
    for s in 0..raw.len() {
        if comp[s] != u32::MAX {
            continue;
        }
        let mut count = 0;
        let mut queue = VecDeque::from([s]);
        comp[s] = ncomp;
        while let Some(c) = queue.pop_front() {
            count += 1;
            for &n in &adj[c] {
                if comp[n as usize] == u32::MAX {
                    comp[n as usize] = ncomp;
                    queue.push_back(n as usize);
                }
            }
        }
        if count > best.0 {
            best = (count, ncomp);
        }
        ncomp += 1;
    }
    let mut remap = vec![u32::MAX; raw.len()];
    let mut cells: Vec<Cell> = Vec::with_capacity(best.0);
    for (ci, cell) in raw.iter().enumerate() {
        if comp[ci] != best.1 {
            continue;
        }
        remap[ci] = cells.len() as u32;
        let proto = &unit.tiles[cell.tile].1;
        let faces = proto
            .faces
            .iter()
            .map(|face| {
                let pts: Vec<DVec3> = face.iter().map(|&m| cell.verts[m]).collect();
                let normal = if three {
                    newell_normal(&pts)
                } else {
                    let d = pts[1] - pts[0];
                    DVec3::new(d.z, 0.0, -d.x).normalize()
                };
                Face { verts: pts.iter().map(|v| v.as_vec3()).collect(), normal: normal.as_vec3(), link: None }
            })
            .collect();
        let kind = if three { proto.faces.len() } else { proto.verts.len() } as u8;
        cells.push(Cell { center: cell.center.as_vec3(), kind, faces });
    }
    let mut links = Vec::new();
    for ((a, fa), (b, fb)) in pairs {
        let (a, b) = (remap[a as usize], remap[b as usize]);
        if a == u32::MAX || b == u32::MAX {
            continue;
        }
        let li = links.len() as u32;
        cells[a as usize].faces[fa as usize].link = Some(li);
        cells[b as usize].faces[fb as usize].link = Some(li);
        let face = &cells[a as usize].faces[fa as usize];
        let (ca, cb) = (cells[a as usize].center, cells[b as usize].center);
        let denom = face.normal.dot(cb - ca);
        let t = if denom.abs() > 1e-6 { face.normal.dot(face.verts[0] - ca) / denom } else { 0.5 };
        links.push(Link { cells: [a, b], faces: [fa, fb], point: ca + (cb - ca) * t });
    }

    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for c in &cells {
        for f in &c.faces {
            for v in &f.verts {
                min = min.min(*v);
                max = max.max(*v);
            }
        }
    }
    Geometry { dim: p.dim, cells, links, min, max, cell_size: p.cell_size }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params_2d(t: Tiling) -> GenParams {
        GenParams {
            dim: Dim::Two,
            tiling: t,
            honeycomb: Honeycomb::default(),
            orientation: Orientation::Upright,
            size: [14, 1, 14],
            cell_size: 4.0,
        }
    }

    fn params_3d(h: Honeycomb, o: Orientation) -> GenParams {
        GenParams {
            dim: Dim::Three,
            tiling: Tiling::default(),
            honeycomb: h,
            orientation: o,
            size: [7, 7, 7],
            cell_size: 5.0,
        }
    }

    fn poly_area_3d(pts: &[Vec3]) -> f32 {
        let mut n = Vec3::ZERO;
        for i in 0..pts.len() {
            n += pts[i].cross(pts[(i + 1) % pts.len()]);
        }
        n.length() * 0.5
    }

    #[test]
    fn tiling_units_have_regular_polygons_and_fill_the_cell() {
        for t in Tiling::ALL {
            let (a, b, polys) = tiling_unit(t);
            let total: f64 = polys.iter().map(|p| signed_area(p).abs()).sum();
            assert!((total - a.perp_dot(b).abs()).abs() < 1e-9, "{t:?}: area {total} vs {}", a.perp_dot(b));
            for p in &polys {
                for i in 0..p.len() {
                    let e = p[i].distance(p[(i + 1) % p.len()]);
                    assert!((e - 1.0).abs() < 1e-9, "{t:?}: edge length {e}");
                }
            }
        }
    }

    #[test]
    fn honeycomb_units_fill_the_cell() {
        for h in Honeycomb::all() {
            let unit = unit_3d(h);
            let det = DMat3::from_cols(unit.basis[0], unit.basis[1], unit.basis[2]).determinant().abs();
            let mut vol = 0.0;
            for (_, proto) in &unit.tiles {
                // Divergence theorem with outward faces.
                for f in &proto.faces {
                    let pts: Vec<DVec3> = f.iter().map(|&m| proto.verts[m]).collect();
                    let n = newell_normal(&pts);
                    let mut area_vec = DVec3::ZERO;
                    for i in 0..pts.len() {
                        area_vec += pts[i].cross(pts[(i + 1) % pts.len()]);
                    }
                    let area = area_vec.length() * 0.5;
                    assert!(n.dot(pts[0]) > 0.0, "{h:?}: face not outward");
                    vol += area * n.dot(pts[0]) / 3.0;
                }
            }
            assert!((vol - det).abs() < 1e-6, "{h:?}: tiles volume {vol} vs lattice cell {det}");
        }
    }

    fn check_geometry(g: &Geometry, label: &str) {
        assert!(g.cells.len() > 10, "{label}: only {} cells", g.cells.len());
        // Links join faces with opposite normals and identical areas.
        for l in &g.links {
            let fa = &g.cells[l.cells[0] as usize].faces[l.faces[0] as usize];
            let fb = &g.cells[l.cells[1] as usize].faces[l.faces[1] as usize];
            assert!(fa.normal.dot(fb.normal) < -0.999, "{label}: link normals not opposite");
            if g.dim == Dim::Three {
                assert!((poly_area_3d(&fa.verts) - poly_area_3d(&fb.verts)).abs() < 1e-3, "{label}: face areas differ");
            }
        }
        // Cells well inside the box are completely surrounded.
        let margin = g.cell_size * 2.5;
        let mut interior = 0;
        for c in &g.cells {
            let p = c.center;
            let deep = p.x > g.min.x + margin
                && p.x < g.max.x - margin
                && p.z > g.min.z + margin
                && p.z < g.max.z - margin
                && (g.dim == Dim::Two || (p.y > g.min.y + margin && p.y < g.max.y - margin));
            if deep {
                interior += 1;
                for f in &c.faces {
                    assert!(f.link.is_some(), "{label}: interior cell with unmatched face (kind {})", c.kind);
                }
            }
            // Faces are outward.
            for f in &c.faces {
                let fc = f.verts.iter().copied().sum::<Vec3>() / f.verts.len() as f32;
                assert!((fc - c.center).dot(f.normal) > 0.0, "{label}: inward face normal");
            }
        }
        assert!(interior > 0, "{label}: no interior cells checked");
    }

    #[test]
    fn tilings_glue_together() {
        for t in Tiling::ALL {
            let g = generate(&params_2d(t));
            let n = g.cells.len() as f32;
            assert!(n > 14.0 * 14.0 * 0.7 && n < 14.0 * 14.0 * 1.3, "{t:?}: {n} cells");
            check_geometry(&g, &format!("{t:?}"));
        }
    }

    #[test]
    fn tiny_boxes_do_not_panic() {
        // Some honeycombs have no cell centre in a 1×1×1 box, or only cells
        // that don't share faces; generation must still return cleanly.
        let mut degenerate = 0;
        for h in Honeycomb::all() {
            for o in Orientation::ALL {
                for size in [[1, 1, 1], [3, 1, 3], [1, 3, 1]] {
                    let g = generate(&GenParams { size, ..params_3d(h, o) });
                    if g.cells.len() < 2 {
                        degenerate += 1;
                    }
                    for l in &g.links {
                        assert!((l.cells[0] as usize) < g.cells.len() && (l.cells[1] as usize) < g.cells.len());
                    }
                }
            }
        }
        for t in Tiling::ALL {
            let g = generate(&GenParams { size: [2, 1, 2], ..params_2d(t) });
            assert!(g.cells.len() >= 2, "{t:?}: smallest 2D maze has {} cells", g.cells.len());
        }
        assert!(degenerate > 0, "expected some 1-cell boxes (otherwise the menu guard is untested)");
    }

    #[test]
    fn honeycombs_glue_together() {
        for h in Honeycomb::all() {
            for o in Orientation::ALL {
                let g = generate(&params_3d(h, o));
                let n = g.cells.len() as f32;
                assert!(n > 343.0 * 0.6 && n < 343.0 * 1.4, "{h:?} {o:?}: {n} cells");
                check_geometry(&g, &format!("{h:?} {o:?}"));
            }
        }
    }
}
