//! Building blocks for procedural meshes: flat-shaded polygons, prisms,
//! boxes and walkways, wound to face open space (so the collision mesh can
//! tell inside from outside), each optionally solid.

use std::f32::consts::TAU;

use bevy_color::{ColorToComponents, LinearRgba, Srgba};
use bevy_math::{Vec2, Vec3};

use crate::build::MeshBuf;
use crate::maze::Rng;
use crate::mesher::uv_axes;

/// What a surface is drawn with: a tile texture tinted by vertex colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mat {
    /// Fine noise: grass, rock, asphalt, concrete, roofs.
    Plain,
    /// Cobblestones: paving, stairs, rough rock.
    Stone,
    /// Bricks: walls, roof tiles.
    Brick,
    /// Glass curtain wall, one window bay per texture repeat.
    Office,
    /// Punched windows, one window bay per texture repeat.
    Flats,
    /// Wooden planks.
    Planks,
    /// Translucent and untextured.
    Water,
    /// The office and flats facades with their windows cut out (to see
    /// through into a building that can be gone into), and the glass that
    /// goes in them: tinted, see-through from either side; and walled over
    /// (where there's no window inside).
    OfficeCut,
    FlatsCut,
    Glass,
    OfficeBlank,
    FlatsBlank,
    /// Inside buildings: plaster (walls, ceilings), striped wallpaper,
    /// carpet (offices), ceramic tiles (floors of civic buildings, some
    /// rooms, landings), concrete (warehouses, plant rooms, the stairs and
    /// their walls), suspended ceiling panels (offices), parquet.
    Plaster,
    Wallpaper,
    Carpet,
    Ceramic,
    Concrete,
    Panels,
    Parquet,
    /// What's lit up of a lamp: drawn as bright as it is, whatever the
    /// light.
    Lamp,
}

pub const MAT_COUNT: usize = 20;

impl Mat {
    pub const ALL: [Mat; MAT_COUNT] = [
        Mat::Plain,
        Mat::Stone,
        Mat::Brick,
        Mat::Office,
        Mat::Flats,
        Mat::Planks,
        Mat::Water,
        Mat::OfficeCut,
        Mat::FlatsCut,
        Mat::Glass,
        Mat::OfficeBlank,
        Mat::FlatsBlank,
        Mat::Plaster,
        Mat::Wallpaper,
        Mat::Carpet,
        Mat::Ceramic,
        Mat::Concrete,
        Mat::Panels,
        Mat::Parquet,
        Mat::Lamp,
    ];

    /// The same facade with its windows cut out (others as they are).
    pub fn cut(self) -> Mat {
        match self {
            Mat::Office => Mat::OfficeCut,
            Mat::Flats => Mat::FlatsCut,
            m => m,
        }
    }

    /// The same facade with its windows walled over (others as they are).
    pub fn blank(self) -> Mat {
        match self {
            Mat::Office => Mat::OfficeBlank,
            Mat::Flats => Mat::FlatsBlank,
            m => m,
        }
    }
}

/// World size of one repeat of the tile textures.
pub const TEX: f32 = 1.6;

#[derive(Clone, Copy)]
pub enum Uv {
    /// Projected along the face normal, one repeat per [`TEX`].
    World,
    /// `((p - origin)·u, (p - origin)·v)`.
    Axes { origin: Vec3, u: Vec3, v: Vec3 },
}

impl Uv {
    /// One texture repeat per window bay across and per floor upwards,
    /// starting at `origin`, the wall's bottom corner.
    pub fn facade(origin: Vec3, along: Vec3, bay: f32, floor: f32) -> Uv {
        Uv::Axes { origin, u: along / bay, v: -Vec3::Y / floor }
    }

    fn at(&self, p: Vec3, tu: Vec3, tv: Vec3) -> [f32; 2] {
        match *self {
            Uv::World => [p.dot(tu) / TEX, p.dot(tv) / TEX],
            Uv::Axes { origin, u, v } => [(p - origin).dot(u), (p - origin).dot(v)],
        }
    }
}

/// [`Uv::World`] at `p`, on a face facing `n` (a unit vector).
pub fn world_uv(p: Vec3, n: Vec3) -> [f32; 2] {
    let (tu, tv) = uv_axes(n);
    Uv::World.at(p, tu, tv)
}

pub fn srgb(r: f32, g: f32, b: f32) -> LinearRgba {
    Srgba::new(r, g, b, 1.0).into()
}

pub fn scale(c: LinearRgba, f: f32) -> LinearRgba {
    LinearRgba { red: c.red * f, green: c.green * f, blue: c.blue * f, alpha: c.alpha }
}

pub fn mix(a: LinearRgba, b: LinearRgba, t: f32) -> LinearRgba {
    let t = t.clamp(0.0, 1.0);
    LinearRgba {
        red: a.red + (b.red - a.red) * t,
        green: a.green + (b.green - a.green) * t,
        blue: a.blue + (b.blue - a.blue) * t,
        alpha: 1.0,
    }
}

/// `c` with a random brightness and slight hue change of up to `amount`.
pub fn vary(c: LinearRgba, rng: &mut Rng, amount: f32) -> LinearRgba {
    let mut r = || 1.0 + amount * (rng.below(1001) as f32 / 500.0 - 1.0);
    let f = r();
    LinearRgba { red: c.red * f * r().powf(0.3), green: c.green * f, blue: c.blue * f * r().powf(0.3), alpha: 1.0 }
}

pub fn rand(rng: &mut Rng, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32
}

pub fn at(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

pub fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

/// Regular polygon around `c`.
pub fn ngon(c: Vec2, r: f32, n: usize, rot: f32) -> Vec<Vec2> {
    (0..n).map(|k| c + Vec2::from_angle(rot + TAU * k as f32 / n as f32) * r).collect()
}

/// Positive when the outline turns towards +z from +x (counter-clockwise
/// in a plot with z up; seen from above, which looks down -Y, that's
/// clockwise).
pub fn signed_area(pts: &[Vec2]) -> f32 {
    let n = pts.len();
    (0..n).map(|i| pts[i].perp_dot(pts[(i + 1) % n])).sum::<f32>() * 0.5
}

/// Horizontal outward normal of edge `a → b` of an outline with the given
/// signed area.
pub fn outward(a: Vec2, b: Vec2, area: f32) -> Vec3 {
    let d = (b - a).normalize_or_zero();
    let n = Vec3::new(d.y, 0.0, -d.x);
    if area >= 0.0 { n } else { -n }
}

fn newell(pts: &[Vec3]) -> Vec3 {
    let n = pts.len();
    (0..n).map(|i| pts[i].cross(pts[(i + 1) % n])).sum()
}

/// How a prism's side walls look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walls {
    pub mat: Mat,
    pub color: LinearRgba,
    /// Brightness at the foot of the wall, for a hint of ambient occlusion.
    pub foot: f32,
    /// (bay width, floor height) for window textures; world UVs otherwise.
    pub facade: Option<(f32, f32)>,
}

impl Walls {
    pub fn plain(mat: Mat, color: LinearRgba) -> Self {
        Walls { mat, color, foot: 1.0, facade: None }
    }
}

/// A pane of glass in a window: drawn and broken on its own
/// (the game's `windows`), solid until it's broken. Its middle, half its
/// size along and up (as vectors in its plane), and which way it faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pane {
    pub centre: Vec3,
    pub along: Vec3,
    pub up: Vec3,
    pub normal: Vec3,
}

impl Pane {
    /// Its corners, round it.
    pub fn corners(&self) -> [Vec3; 4] {
        let (c, a, u) = (self.centre, self.along, self.up);
        [c - a - u, c + a - u, c + a + u, c - a + u]
    }

    /// The nearest point of it to `p`.
    pub fn nearest(&self, p: Vec3) -> Vec3 {
        let d = p - self.centre;
        let (la, lu) = (self.along.length().max(1e-6), self.up.length().max(1e-6));
        let (ua, uu) = (self.along / la, self.up / lu);
        self.centre + ua * d.dot(ua).clamp(-la, la) + uu * d.dot(uu).clamp(-lu, lu)
    }
}

#[derive(Default)]
pub struct Builder {
    pub bufs: [MeshBuf; MAT_COUNT],
    pub collision: Vec<[Vec3; 3]>,
    /// What's drawn just over what's solid ([`Builder::decal`]): see
    /// [`super::World::decals`].
    pub decals: Vec<[Vec3; 3]>,
    /// Panes of glass: in neither the meshes nor the collision.
    pub panes: Vec<Pane>,
    /// The ways about the buildings that can be gone into
    /// (`floorplan`).
    pub indoors: super::floorplan::Indoors,
    /// The lamps in them, the spaces they light, and the faces drawn (for
    /// [`super::lighting::bake`]).
    pub lights: super::lighting::Lights,
    /// The buildings put up that are kept as rooms and what joins them
    /// ([`super::building`]); and the one under way, planned and not yet
    /// built (the city's `raise`).
    pub buildings: Vec<super::building::Building>,
    pub planned: Option<super::building::Building>,
    /// Those built (when the ways about them are put into the world's:
    /// `floorplan::merge`), in the same order; and their lamps.
    pub built: Vec<super::building::Built>,
    pub raised: Vec<super::lighting::Lamp>,
    /// The trees stood in it ([`Builder::grown`]).
    pub trees: Vec<Tree>,
}

/// A tree standing in a world: where its foot is, which way it stands and
/// how tall; and what of the world is its own, for the game to take it out
/// by when it's felled (drawn: the corners and indices of the world's
/// [`Mat::Plain`] mesh from where to where; solid: the world's triangles
/// from where to where).
#[derive(Clone, Debug, PartialEq)]
pub struct Tree {
    pub base: Vec3,
    pub up: Vec3,
    pub height: f32,
    pub corners: std::ops::Range<u32>,
    pub indices: std::ops::Range<u32>,
    pub solid: std::ops::Range<u32>,
}

/// How much had been drawn and made solid in a [`Builder`] at some point
/// ([`Builder::mark`]).
pub struct Mark {
    corners: [usize; MAT_COUNT],
    indices: [usize; MAT_COUNT],
    polys: [usize; MAT_COUNT],
    collision: usize,
}

impl Builder {
    /// How much has been drawn and made solid so far.
    pub fn mark(&self) -> Mark {
        Mark {
            corners: std::array::from_fn(|m| self.bufs[m].positions.len()),
            indices: std::array::from_fn(|m| self.bufs[m].indices.len()),
            polys: std::array::from_fn(|m| self.lights.polys[m].len()),
            collision: self.collision.len(),
        }
    }

    /// What's been drawn (plain) and made solid since `mark` is a tree,
    /// `height` tall from `base` along `up`.
    pub fn grown(&mut self, mark: Mark, base: Vec3, up: Vec3, height: f32) {
        let (buf, m) = (&self.bufs[Mat::Plain as usize], Mat::Plain as usize);
        let corners = mark.corners[m] as u32..buf.positions.len() as u32;
        let indices = mark.indices[m] as u32..buf.indices.len() as u32;
        self.trees.push(Tree { base, up, height, corners, indices, solid: mark.collision as u32..self.collision.len() as u32 });
    }

    /// What's been drawn and made solid since `mark`, taken out again:
    /// as a building's trim. (A tree among it is the trim's from now on.)
    pub fn take(&mut self, mark: Mark) -> super::building::Trim {
        self.trees.retain(|t| (t.solid.start as usize) < mark.collision && (t.corners.start as usize) < mark.corners[Mat::Plain as usize]);
        let mut trim = super::building::Trim { meshes: Vec::new(), collision: self.collision.split_off(mark.collision) };
        for (m, mat) in Mat::ALL.into_iter().enumerate() {
            let (buf, from) = (&mut self.bufs[m], mark.corners[m]);
            self.lights.polys[m].truncate(mark.polys[m]);
            if buf.positions.len() == from {
                continue;
            }
            let indices = buf.indices.split_off(mark.indices[m]).into_iter().map(|i| i - from as u32).collect();
            let part = MeshBuf { positions: buf.positions.split_off(from), normals: buf.normals.split_off(from), uvs: buf.uvs.split_off(from), colors: buf.colors.split_off(from), indices, uv1: Vec::new() };
            trim.meshes.push((mat, part));
        }
        trim
    }

    /// A pane of glass about `centre`, `along` and `up` half its size each
    /// way, facing `normal`.
    pub fn pane(&mut self, centre: Vec3, along: Vec3, up: Vec3, normal: Vec3) {
        if along.length_squared() > 1e-6 && up.length_squared() > 1e-6 {
            self.panes.push(Pane { centre, along, up, normal: normal.normalize_or(along.cross(up).normalize_or(Vec3::X)) });
        }
    }

    /// Collision only, over a flat rectangle with holes in it: from
    /// `origin`, `t0..t1` along `along` (a unit vector) and `y0..y1` up, but
    /// not over `holes` (likewise, each within it and none overlapping),
    /// facing `want`. In bands between the holes' tops and bottoms, the
    /// stretches between them.
    #[allow(clippy::too_many_arguments)]
    pub fn collide_around(&mut self, origin: Vec3, along: Vec3, (t0, t1): (f32, f32), (y0, y1): (f32, f32), holes: &[(f32, f32, f32, f32)], want: Vec3) {
        let mut ys = vec![y0, y1];
        for h in holes {
            ys.extend([h.2.clamp(y0, y1), h.3.clamp(y0, y1)]);
        }
        ys.sort_by(f32::total_cmp);
        ys.dedup_by(|a, b| (*a - *b).abs() < 1e-5);
        let quad = |b: &mut Builder, (ta, tb): (f32, f32), (ya, yb): (f32, f32)| {
            if tb - ta > 1e-4 && yb - ya > 1e-4 {
                let p = |t: f32, y: f32| origin + along * t + Vec3::Y * y;
                b.collide(&[p(ta, ya), p(tb, ya), p(tb, yb), p(ta, yb)], want);
            }
        };
        for w in ys.windows(2) {
            let (ya, yb) = (w[0], w[1]);
            let mid = (ya + yb) * 0.5;
            let mut cut: Vec<(f32, f32)> = holes.iter().filter(|h| h.2 < mid && mid < h.3).map(|h| (h.0, h.1)).collect();
            cut.sort_by(|p, q| p.0.total_cmp(&q.0));
            let mut t = t0;
            for (h0, h1) in cut {
                quad(self, (t, h0.max(t)), (ya, yb));
                t = t.max(h1);
            }
            quad(self, (t, t1), (ya, yb));
        }
    }
    /// Flat polygon (convex, or star-shaped around its first point) facing
    /// roughly `want`, with one colour, or one per vertex.
    pub fn poly_colors(&mut self, mat: Mat, pts: &[Vec3], want: Vec3, colors: &[LinearRgba], uv: Uv, solid: bool) {
        let m = pts.len();
        if m < 3 || colors.is_empty() {
            return;
        }
        let mut n = newell(pts);
        let flip = n.dot(want) < 0.0;
        if flip {
            n = -n;
        }
        let Some(n) = n.try_normalize() else { return };
        let idx = |k: usize| if flip { m - 1 - k } else { k };
        let buf = &mut self.bufs[mat as usize];
        let base = buf.positions.len() as u32;
        self.lights.polys[mat as usize].push((base, m as u32, self.lights.fitting));
        let (tu, tv) = uv_axes(n);
        for k in 0..m {
            let i = idx(k);
            buf.positions.push(pts[i].to_array());
            buf.normals.push(n.to_array());
            buf.uvs.push(uv.at(pts[i], tu, tv));
            buf.colors.push(colors[i.min(colors.len() - 1)].to_f32_array());
        }
        for k in 1..m as u32 - 1 {
            buf.indices.extend([base, base + k, base + k + 1]);
        }
        if solid {
            for k in 1..m - 1 {
                self.collision.push([pts[idx(0)], pts[idx(k)], pts[idx(k + 1)]]);
            }
        }
    }

    pub fn poly(&mut self, mat: Mat, pts: &[Vec3], want: Vec3, color: LinearRgba, uv: Uv, solid: bool) {
        self.poly_colors(mat, pts, want, &[color], uv, solid);
    }

    /// A flat polygon drawn just over what's solid there (paving, a road's
    /// asphalt, its markings), not solid itself: its triangles, as they're
    /// drawn, kept among [`Builder::decals`] (but for those with no area:
    /// nothing's laid on them).
    pub fn decal(&mut self, mat: Mat, pts: &[Vec3], want: Vec3, color: LinearRgba) {
        let from = self.bufs[mat as usize].indices.len();
        self.poly(mat, pts, want, color, Uv::World, false);
        let buf = &self.bufs[mat as usize];
        let corner = |i: u32| Vec3::from_array(buf.positions[i as usize]);
        let tris = buf.indices[from..].as_chunks::<3>().0.iter().map(|t| t.map(corner));
        self.decals.extend(tris.filter(|[a, b, c]| (*b - *a).cross(*c - *a).length_squared() > 1e-10));
    }

    /// Collision only.
    pub fn collide(&mut self, pts: &[Vec3], want: Vec3) {
        let mut n = newell(pts);
        let flip = n.dot(want) < 0.0;
        if flip {
            n = -n;
        }
        if n.length_squared() < 1e-12 {
            return;
        }
        let m = pts.len();
        let p = |k: usize| pts[if flip { m - 1 - k } else { k }];
        for k in 1..m - 1 {
            self.collision.push([p(0), p(k), p(k + 1)]);
        }
    }

    /// Fan from `centre` to a closed `ring`.
    pub fn disc(&mut self, mat: Mat, centre: Vec3, ring: &[Vec3], want: Vec3, color: LinearRgba, solid: bool) {
        let n = ring.len();
        for k in 0..n {
            self.poly(mat, &[centre, ring[k], ring[(k + 1) % n]], want, color, Uv::World, solid);
        }
    }

    /// Band of quads between two closed rings of the same length, facing
    /// away from `axis_point` horizontally.
    pub fn band(&mut self, mat: Mat, upper: &[Vec3], lower: &[Vec3], centre: Vec3, colors: (LinearRgba, LinearRgba), solid: bool) {
        let n = upper.len();
        for k in 0..n {
            let j = (k + 1) % n;
            let quad = [upper[k], upper[j], lower[j], lower[k]];
            let mid = (upper[k] + upper[j] + lower[j] + lower[k]) / 4.0;
            let out = (mid - centre) * Vec3::new(1.0, 0.0, 1.0);
            let cs = [colors.0, colors.0, colors.1, colors.1];
            // Split along a diagonal: the four points needn't be coplanar.
            self.poly_colors(mat, &[quad[0], quad[1], quad[2]], out, &[cs[0], cs[1], cs[2]], Uv::World, solid);
            self.poly_colors(mat, &[quad[0], quad[2], quad[3]], out, &[cs[0], cs[2], cs[3]], Uv::World, solid);
        }
    }

    /// `foot` extruded from `y0` to `y1`: side walls, optional roof and
    /// floor. The outline must be convex or star-shaped around its first
    /// point for the caps.
    #[allow(clippy::too_many_arguments)]
    pub fn prism(
        &mut self,
        foot: &[Vec2],
        y0: f32,
        y1: f32,
        walls: Walls,
        roof: Option<(Mat, LinearRgba)>,
        bottom: Option<(Mat, LinearRgba)>,
        solid: bool,
    ) {
        let n = foot.len();
        let area = signed_area(foot);
        let low = scale(walls.color, walls.foot);
        for i in 0..n {
            let (a, b) = (foot[i], foot[(i + 1) % n]);
            let len = a.distance(b);
            if len < 1e-4 {
                continue;
            }
            let uv = match walls.facade {
                Some((bay, floor)) => {
                    let bay = len / (len / bay).round().max(1.0);
                    Uv::facade(at(a, y0), at((b - a) / len, 0.0), bay, floor)
                }
                None => Uv::World,
            };
            let pts = [at(a, y0), at(b, y0), at(b, y1), at(a, y1)];
            self.poly_colors(walls.mat, &pts, outward(a, b, area), &[low, low, walls.color, walls.color], uv, solid);
        }
        if let Some((mat, color)) = roof {
            let pts: Vec<Vec3> = foot.iter().map(|p| at(*p, y1)).collect();
            self.poly(mat, &pts, Vec3::Y, color, Uv::World, solid);
        }
        if let Some((mat, color)) = bottom {
            let pts: Vec<Vec3> = foot.iter().map(|p| at(*p, y0)).collect();
            self.poly(mat, &pts, Vec3::NEG_Y, color, Uv::World, solid);
        }
    }

    /// Box around `c` with perpendicular half-extent vectors.
    #[allow(clippy::too_many_arguments)]
    pub fn obox(&mut self, mat: Mat, c: Vec3, ax: Vec3, ay: Vec3, az: Vec3, color: LinearRgba, solid: bool) {
        for (n, u, v) in [(ax, ay, az), (-ax, az, ay), (ay, az, ax), (-ay, ax, az), (az, ax, ay), (-az, ay, ax)] {
            let f = c + n;
            let pts = [f - u - v, f + u - v, f + u + v, f - u + v];
            // Tops a little lighter than sides, undersides darker.
            let shade = if n.y > 0.5 * n.length() { 1.0 } else if n.y < -0.5 * n.length() { 0.6 } else { 0.85 };
            self.poly(mat, &pts, n, scale(color, shade), Uv::World, solid);
        }
    }

    /// Square bar from `a` to `c`, `half` its half thickness.
    pub fn beam(&mut self, mat: Mat, a: Vec3, c: Vec3, half: f32, color: LinearRgba, solid: bool) {
        let ax = (c - a) * 0.5;
        let Some(d) = ax.try_normalize() else { return };
        let side = if d.y.abs() > 0.99 { Vec3::X } else { Vec3::Y.cross(d).normalize() };
        let up = d.cross(side).normalize();
        self.obox(mat, (a + c) * 0.5, ax, up * half, side * half, color, solid);
    }

    /// Axis-aligned-in-y box from `y0` to `y1` over a rotated rectangle.
    #[allow(clippy::too_many_arguments)]
    pub fn post(&mut self, mat: Mat, base: Vec2, dir: Vec2, half: Vec2, y0: f32, y1: f32, color: LinearRgba, solid: bool) {
        let side = dir.perp();
        let c = at(base, (y0 + y1) * 0.5);
        self.obox(mat, c, at(dir * half.x, 0.0), Vec3::Y * (y1 - y0) * 0.5, at(side * half.y, 0.0), color, solid);
    }

    /// A slab whose top runs along `line` (consecutive points, straight in
    /// plan), `width` wide and `depth` thick straight down, with closed ends.
    #[allow(clippy::too_many_arguments)]
    pub fn ribbon(
        &mut self,
        line: &[Vec3],
        width: f32,
        depth: f32,
        top: (Mat, LinearRgba, Uv),
        sides: (Mat, LinearRgba),
        bottom: bool,
        solid: bool,
    ) {
        let (Some(first), Some(last)) = (line.first(), line.last()) else { return };
        let Some(dir) = flat(*last - *first).try_normalize() else { return };
        let side = at(dir.perp(), 0.0) * (width * 0.5);
        let down = Vec3::Y * depth;
        let (tm, tc, tuv) = top;
        let (sm, sc) = sides;
        for w in line.windows(2) {
            let (p, q) = (w[0], w[1]);
            self.poly(tm, &[p - side, p + side, q + side, q - side], Vec3::Y, tc, tuv, solid);
            self.poly(sm, &[p + side, p + side - down, q + side - down, q + side], side, sc, Uv::World, solid);
            self.poly(sm, &[p - side, q - side, q - side - down, p - side - down], -side, sc, Uv::World, solid);
            if bottom {
                self.poly(sm, &[p - side - down, q - side - down, q + side - down, p + side - down], Vec3::NEG_Y, scale(sc, 0.7), Uv::World, solid);
            }
        }
        for (p, out) in [(*first, -at(dir, 0.0)), (*last, at(dir, 0.0))] {
            self.poly(sm, &[p - side, p + side, p + side - down, p - side - down], out, sc, Uv::World, solid);
        }
    }

    /// Indexed `n`×`n` grid of vertices (row by row along x, rows along z),
    /// smooth shaded, each cell split along its flatter diagonal.
    pub fn grid(&mut self, mat: Mat, n: usize, pos: &[Vec3], normals: &[Vec3], colors: &[LinearRgba], solid: bool) {
        let buf = &mut self.bufs[mat as usize];
        let base = buf.positions.len() as u32;
        for k in 0..pos.len() {
            buf.positions.push(pos[k].to_array());
            buf.normals.push(normals[k].to_array());
            buf.uvs.push([pos[k].x / TEX, pos[k].z / TEX]);
            buf.colors.push(colors[k].to_f32_array());
        }
        for j in 0..n - 1 {
            for i in 0..n - 1 {
                let v = |di: usize, dj: usize| (j + dj) * n + i + di;
                let (a, b, c, d) = (v(0, 0), v(1, 0), v(0, 1), v(1, 1));
                // Both splits are wound to face +y.
                let tris = if (pos[a].y - pos[d].y).abs() <= (pos[b].y - pos[c].y).abs() {
                    [[a, c, d], [a, d, b]]
                } else {
                    [[a, c, b], [b, c, d]]
                };
                for t in tris {
                    buf.indices.extend(t.map(|k| base + k as u32));
                    if solid {
                        self.collision.push(t.map(|k| pos[k]));
                    }
                }
            }
        }
    }

    /// Bounds of the solid surfaces.
    pub fn solid_bounds(&self) -> (Vec3, Vec3) {
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for t in &self.collision {
            for p in t {
                lo = lo.min(*p);
                hi = hi.max(*p);
            }
        }
        if lo.x > hi.x { (Vec3::ZERO, Vec3::ONE) } else { (lo, hi) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeKind {
    Round,
    Conifer,
    /// A cactus: a ribbed column with a few arms turning up (all of it
    /// solid).
    Cactus,
    /// A conifer under snow.
    Snowy,
    /// A round tree in a dry land: a wide, flat crown, its leaves olive.
    Dry,
    /// A dead tree: its trunk and a few bare boughs, charred.
    Bare,
}

/// A cactus `height` tall at `base`: its column, domed, and up to three
/// arms out of it that turn up, each ending short of its top.
fn cactus(b: &mut Builder, base: Vec3, height: f32, rng: &mut Rng) {
    let green = vary(srgb(0.30, 0.47, 0.25), rng, 0.14);
    let r = (height * 0.075).clamp(0.14, 0.34);
    let turn = rand(rng, 0.0, 1.0);
    let top = base.y + height - r;
    // (Ribbed: every other corner of its outline further out.)
    let foot: Vec<Vec2> = (0..12).map(|k| flat(base) + Vec2::from_angle(turn + TAU * k as f32 / 12.0) * if k % 2 == 0 { r } else { r * 0.84 }).collect();
    b.prism(&foot, base.y - 0.3, top, Walls { mat: Mat::Plain, color: green, foot: 0.75, facade: None }, None, None, true);
    ball(b, Mat::Plain, at(flat(base), top), Vec3::new(r * 0.95, r, r * 0.95), 8, scale(green, 1.08), true);
    let arms = if height < 2.2 { 0 } else { rng.below(4) };
    let first = rand(rng, 0.0, TAU);
    for k in 0..arms {
        let way = Vec2::from_angle(first + TAU * k as f32 / arms as f32 + rand(rng, -0.5, 0.5));
        let (from, out, up) = (rand(rng, 0.32, 0.6) * height, r + rand(rng, 1.3, 2.0) * r, rand(rng, 0.18, 0.34) * height);
        let thick = r * rand(rng, 0.55, 0.7);
        let root = base + Vec3::Y * from;
        let elbow = root + at(way, 0.0) * out + Vec3::Y * 0.25 * out;
        let tip = elbow + Vec3::Y * up.min(height - from - 0.25 * out - 2.0 * thick);
        tube(b, Mat::Plain, root, elbow, (thick, thick), 6, scale(green, 0.92), true);
        ball(b, Mat::Plain, elbow, Vec3::splat(thick * 1.05), 6, scale(green, 0.92), true);
        tube(b, Mat::Plain, elbow, tip, (thick, thick * 0.92), 6, green, true);
        ball(b, Mat::Plain, tip, Vec3::splat(thick * 0.95), 6, scale(green, 1.08), true);
    }
}

/// A low-poly tree standing at `base`; only the trunk is solid (all of a
/// cactus).
pub fn tree(b: &mut Builder, base: Vec3, height: f32, kind: TreeKind, rng: &mut Rng) {
    let mark = b.mark();
    if kind == TreeKind::Cactus {
        cactus(b, base, height, rng);
        b.grown(mark, base, Vec3::Y, height);
        return;
    }
    let bark = match kind {
        TreeKind::Bare => vary(srgb(0.17, 0.15, 0.14), rng, 0.15),
        _ => vary(srgb(0.40, 0.29, 0.19), rng, 0.15),
    };
    let r = (height * 0.045).max(0.14);
    let trunk_top = base.y + height * match kind {
        TreeKind::Round => 0.5,
        TreeKind::Dry | TreeKind::Bare => 0.62,
        _ => 0.3,
    };
    let foot = ngon(flat(base), r, 6, rand(rng, 0.0, 1.0));
    b.prism(&foot, base.y - 0.3, trunk_top, Walls { mat: Mat::Plain, color: bark, foot: 0.7, facade: None }, None, None, true);
    match kind {
        TreeKind::Round => {
            let leaf = vary(srgb(0.33, 0.55, 0.22), rng, 0.18);
            let c = base + Vec3::Y * height * 0.64;
            blob(b, c, height * 0.34, leaf, rng);
        }
        TreeKind::Conifer | TreeKind::Snowy => {
            let leaf = vary(srgb(0.17, 0.38, 0.20), rng, 0.15);
            let tiers = 3;
            for t in 0..tiers {
                let f = t as f32 / tiers as f32;
                let y0 = base.y + height * (0.22 + 0.24 * f);
                let y1 = base.y + height * (0.62 + 0.19 * f + if t == tiers - 1 { 0.19 } else { 0.0 });
                let rad = height * (0.27 - 0.07 * f);
                let shade = scale(leaf, 0.9 + 0.1 * f);
                // (Snow lying on it: whiter the higher the tier.)
                let shade = if kind == TreeKind::Snowy { mix(shade, srgb(0.93, 0.95, 0.98), 0.62 + 0.3 * f) } else { shade };
                cone(b, at(flat(base), y0), y1 - y0, rad, 8, shade, false);
            }
        }
        TreeKind::Dry => {
            // (A few blobs side by side for a wide crown.)
            let leaf = vary(srgb(0.50, 0.52, 0.24), rng, 0.16);
            let c = base + Vec3::Y * height * 0.78;
            let first = rand(rng, 0.0, TAU);
            for k in 0..3 {
                let way = Vec2::from_angle(first + TAU * k as f32 / 3.0);
                let centre = c + at(way, 0.0) * height * 0.2;
                tube(b, Mat::Plain, at(flat(base), trunk_top - 0.1), centre, (r * 0.7, r * 0.4), 5, bark, false);
                blob(b, centre, height * 0.22, leaf, rng);
            }
        }
        TreeKind::Bare => {
            let boughs = 3 + rng.below(3);
            let first = rand(rng, 0.0, TAU);
            for k in 0..boughs {
                let way = Vec2::from_angle(first + TAU * k as f32 / boughs as f32 + rand(rng, -0.4, 0.4));
                let from = at(flat(base), base.y + height * rand(rng, 0.38, 0.6));
                let knee = from + (at(way, 0.0) * rand(rng, 0.12, 0.2) + Vec3::Y * rand(rng, 0.1, 0.18)) * height;
                let tip = knee + (at(way, 0.0) * rand(rng, 0.02, 0.1) + Vec3::Y * rand(rng, 0.1, 0.2)) * height;
                tube(b, Mat::Plain, from, knee, (r * 0.6, r * 0.4), 5, bark, false);
                tube(b, Mat::Plain, knee, tip, (r * 0.4, r * 0.12), 5, scale(bark, 0.9), false);
            }
            tube(b, Mat::Plain, at(flat(base), trunk_top - 0.05), at(flat(base), base.y + height), (r * 0.8, r * 0.15), 6, bark, false);
        }
        TreeKind::Cactus => {}
    }
    b.grown(mark, base, Vec3::Y, height);
}

/// Upright cone (with its base disc), `n` sided.
pub fn cone(b: &mut Builder, base: Vec3, height: f32, r: f32, n: usize, color: LinearRgba, solid: bool) {
    let ring: Vec<Vec3> = ngon(flat(base), r, n, 0.3).into_iter().map(|p| at(p, base.y)).collect();
    let tip = base + Vec3::Y * height;
    for k in 0..n {
        let (p, q) = (ring[k], ring[(k + 1) % n]);
        let out = ((p + q) * 0.5 - base) * Vec3::new(1.0, 0.0, 1.0) + Vec3::Y * (r / height.max(1e-3));
        b.poly_colors(Mat::Plain, &[p, q, tip], out, &[scale(color, 0.8), scale(color, 0.8), color], Uv::World, solid);
    }
    b.disc(Mat::Plain, base, &ring, Vec3::NEG_Y, scale(color, 0.55), solid);
}

/// A bar from `a` to `c`, `n` sided, `ra` round at `a` and `rc` at `c`,
/// its ends closed.
#[allow(clippy::too_many_arguments)]
pub fn tube(b: &mut Builder, mat: Mat, a: Vec3, c: Vec3, (ra, rc): (f32, f32), n: usize, color: LinearRgba, solid: bool) {
    let Some(d) = (c - a).try_normalize() else { return };
    let u = d.any_orthonormal_vector();
    let v = d.cross(u);
    let ring = |o: Vec3, r: f32| -> Vec<Vec3> { (0..n).map(|k| TAU * k as f32 / n as f32).map(|t| o + (u * t.cos() + v * t.sin()) * r).collect() };
    let (lo, hi) = (ring(a, ra), ring(c, rc));
    for k in 0..n {
        let j = (k + 1) % n;
        let mid = (lo[k] + lo[j] + hi[j] + hi[k]) / 4.0;
        b.poly(mat, &[lo[k], lo[j], hi[j], hi[k]], mid - (a + d * (mid - a).dot(d)), color, Uv::World, solid);
    }
    b.poly(mat, &lo, -d, color, Uv::World, solid);
    b.poly(mat, &hi, d, color, Uv::World, solid);
}

/// A ball about `c`, `r` its radii along x, y and z, faceted: `n` faces
/// round and half as many from bottom to top.
pub fn ball(b: &mut Builder, mat: Mat, c: Vec3, r: Vec3, n: usize, color: LinearRgba, solid: bool) {
    let rings = (n / 2).max(2);
    let at = |i: usize, k: usize| {
        let (lat, lon) = (std::f32::consts::PI * i as f32 / rings as f32 - std::f32::consts::FRAC_PI_2, TAU * k as f32 / n as f32);
        c + Vec3::new(lat.cos() * lon.cos(), lat.sin(), lat.cos() * lon.sin()) * r
    };
    for i in 0..rings {
        for k in 0..n {
            let j = (k + 1) % n;
            // (Triangles at the poles.)
            let pts = match i {
                0 => vec![at(0, k), at(1, j), at(1, k)],
                _ if i == rings - 1 => vec![at(i, k), at(i, j), at(rings, k)],
                _ => vec![at(i, k), at(i, j), at(i + 1, j), at(i + 1, k)],
            };
            let mid = pts.iter().sum::<Vec3>() / pts.len() as f32;
            b.poly(mat, &pts, mid - c, color, Uv::World, solid);
        }
    }
}

/// Faceted, slightly lumpy ball (an octahedron split once), for foliage.
pub fn blob(b: &mut Builder, c: Vec3, r: f32, color: LinearRgba, rng: &mut Rng) {
    let v = [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z];
    let faces = [[0, 2, 4], [4, 2, 1], [1, 2, 5], [5, 2, 0], [4, 3, 0], [1, 3, 4], [5, 3, 1], [0, 3, 5]];
    let squash = Vec3::new(1.0, 0.85, 1.0);
    // Shared corners must move together, so the lumps come from a hash of
    // the direction rather than from drawing per face.
    let seed = rng.next_u64();
    let jitter = |p: Vec3| {
        let k = (p * 4.0).round().as_ivec3();
        let mut h = seed ^ (k.x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (k.y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        h ^= (k.z as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
        h = (h ^ (h >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let f = 0.88 + 0.2 * ((h >> 40) as f32 / (1u64 << 24) as f32);
        c + p.normalize() * r * f * squash
    };
    for f in faces {
        let (a, bb, cc) = (v[f[0]], v[f[1]], v[f[2]]);
        let (ab, bc, ca) = ((a + bb) * 0.5, (bb + cc) * 0.5, (cc + a) * 0.5);
        let pts: Vec<Vec3> = [a, bb, cc, ab, bc, ca].into_iter().map(jitter).collect();
        for t in [[0, 3, 5], [3, 1, 4], [5, 4, 2], [3, 4, 5]] {
            let tri = [pts[t[0]], pts[t[1]], pts[t[2]]];
            let mid = (tri[0] + tri[1] + tri[2]) / 3.0;
            let out = mid - c;
            let light = 0.75 + 0.25 * out.normalize_or_zero().y;
            b.poly(Mat::Plain, &tri, out, scale(color, light), Uv::World, false);
        }
    }
}
