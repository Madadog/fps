//! What a broken prop comes apart into ([`crate::props`]): pieces of its own
//! surface, each closed over where it was cut so it looks solid. A crate
//! comes apart as its sides: a panel of each, as thick as its walls, some
//! split in two between boards. Anything else is cut through by a few
//! planes into fragments of itself (the parts nearest each of so many
//! points scattered through it). The outside of each piece is the prop's
//! own, picture and all, part by part; what was cut open is plain, in the
//! stuff's colour.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// A surface as triangles: each corner's place, the way it faces, and
/// where it is in its picture.
#[derive(Clone, Default, Debug)]
pub struct Tris {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub indices: Vec<u32>,
}

impl Tris {
    pub fn mesh(&self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions.iter().map(|p| p.to_array()).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals.iter().map(|p| p.to_array()).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs.iter().map(|p| p.to_array()).collect::<Vec<_>>())
            .with_inserted_indices(Indices::U32(self.indices.clone()))
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// A triangle facing `normal` (wound so), its corners where they are in
    /// the picture.
    pub fn tri(&mut self, p: [Vec3; 3], uv: [Vec2; 3], normal: Vec3) {
        let [a, mut b, mut c] = p;
        let [ua, mut ub, mut uc] = uv;
        if (b - a).cross(c - a).dot(normal) < 0.0 {
            std::mem::swap(&mut b, &mut c);
            std::mem::swap(&mut ub, &mut uc);
        }
        let base = self.positions.len() as u32;
        self.positions.extend([a, b, c]);
        self.normals.extend([normal; 3]);
        self.uvs.extend([ua, ub, uc]);
        self.indices.extend([base, base + 1, base + 2]);
    }

    /// The same, moved by `by`.
    pub fn moved(mut self, by: Vec3) -> Tris {
        for p in &mut self.positions {
            *p += by;
        }
        self
    }

    /// How much it holds, if it's closed (each triangle wound to face out).
    #[cfg(test)]
    pub fn volume(&self) -> f32 {
        let p = &self.positions;
        self.indices.chunks(3).map(|t| p[t[0] as usize].dot(p[t[1] as usize].cross(p[t[2] as usize]))).sum::<f32>() / 6.0
    }

    /// Only what's on the side of the plane through `at` that `n` points
    /// away from: triangles across it cut along it (their corners' facing
    /// and picture carried along). Where its triangles crossed the plane
    /// goes into `crossed`.
    fn clip(&self, at: Vec3, n: Vec3, crossed: &mut Vec<Vec3>) -> Tris {
        let mut out = Tris::default();
        for t in self.indices.chunks(3) {
            let k3 = [t[0] as usize, t[1] as usize, t[2] as usize];
            let d = k3.map(|k| (self.positions[k] - at).dot(n));
            if d.iter().all(|d| *d <= 0.0) {
                let base = out.positions.len() as u32;
                for k in k3 {
                    out.positions.push(self.positions[k]);
                    out.normals.push(self.normals[k]);
                    out.uvs.push(self.uvs[k]);
                }
                out.indices.extend([base, base + 1, base + 2]);
                continue;
            }
            if d.iter().all(|d| *d > 0.0) {
                continue;
            }
            // A corner: where it is, which way it faces, its picture.
            let mut poly: Vec<(Vec3, Vec3, Vec2)> = Vec::with_capacity(4);
            for i in 0..3 {
                let j = (i + 1) % 3;
                let (a, b) = (k3[i], k3[j]);
                if d[i] <= 0.0 {
                    poly.push((self.positions[a], self.normals[a], self.uvs[a]));
                }
                if (d[i] <= 0.0) != (d[j] <= 0.0) {
                    let f = d[i] / (d[i] - d[j]);
                    let p = self.positions[a].lerp(self.positions[b], f);
                    crossed.push(p);
                    poly.push((p, self.normals[a].lerp(self.normals[b], f).normalize_or(self.normals[a]), self.uvs[a].lerp(self.uvs[b], f)));
                }
            }
            for i in 1..poly.len().saturating_sub(1) {
                // (Not the slivers left where a corner lay all but on the
                // plane.)
                if (poly[i].0 - poly[0].0).cross(poly[i + 1].0 - poly[0].0).length_squared() < 1e-14 {
                    continue;
                }
                let base = out.positions.len() as u32;
                for c in [poly[0], poly[i], poly[i + 1]] {
                    out.positions.push(c.0);
                    out.normals.push(c.1);
                    out.uvs.push(c.2);
                }
                out.indices.extend([base, base + 1, base + 2]);
            }
        }
        out
    }
}

/// A piece of a broken prop: its outside, part by part as the prop's parts
/// (any may be empty), and what was cut open.
#[derive(Clone, Default, Debug)]
pub struct Shard {
    pub parts: Vec<Tris>,
    pub cut: Tris,
}

impl Shard {
    /// The whole of something whose surface is `parts`.
    pub fn whole(parts: &[Tris]) -> Shard {
        Shard { parts: parts.to_vec(), cut: Tris::default() }
    }

    /// What's on the side of the plane through `at` that `n` points away
    /// from, closed over the cut (the outline of where it was cut, filled
    /// in): it must be convex.
    pub fn cut(&self, at: Vec3, n: Vec3) -> Shard {
        let mut crossed = Vec::new();
        let parts = self.parts.iter().map(|p| p.clip(at, n, &mut crossed)).collect();
        let mut cut = self.cut.clip(at, n, &mut crossed);
        // Round the outline (a convex hull, in the plane), fanned from its
        // middle.
        let u = n.any_orthonormal_vector();
        let v = n.cross(u);
        let mut flat: Vec<(Vec2, Vec3)> = crossed.iter().map(|p| (Vec2::new((*p - at).dot(u), (*p - at).dot(v)), *p)).collect();
        flat.sort_by(|a, b| a.0.x.total_cmp(&b.0.x).then(a.0.y.total_cmp(&b.0.y)));
        flat.dedup_by(|a, b| a.0.distance_squared(b.0) < 1e-12);
        let turn = |o: Vec2, a: Vec2, b: Vec2| (a - o).perp_dot(b - o);
        let mut hull: Vec<(Vec2, Vec3)> = Vec::new();
        if flat.len() >= 3 {
            for pass in 0..2 {
                let start = hull.len();
                let order: Vec<&(Vec2, Vec3)> = if pass == 0 { flat.iter().collect() } else { flat.iter().rev().collect() };
                for p in order {
                    while hull.len() >= start + 2 && turn(hull[hull.len() - 2].0, hull[hull.len() - 1].0, p.0) <= 1e-9 {
                        hull.pop();
                    }
                    hull.push(*p);
                }
                hull.pop();
            }
        }
        if hull.len() >= 3 {
            let middle = hull.iter().map(|h| h.1).sum::<Vec3>() / hull.len() as f32;
            let uv = |p: Vec3| Vec2::new((p - at).dot(u), (p - at).dot(v));
            for k in 0..hull.len() {
                let (a, b) = (hull[k].1, hull[(k + 1) % hull.len()].1);
                if (a - middle).cross(b - middle).length_squared() > 1e-14 {
                    cut.tri([middle, a, b], [uv(middle), uv(a), uv(b)], n);
                }
            }
        }
        Shard { parts, cut }
    }

    pub fn is_empty(&self) -> bool {
        self.cut.is_empty() && self.parts.iter().all(Tris::is_empty)
    }

    /// Its middle and how far it reaches from there along each axis (none:
    /// it's empty).
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut ps = self.parts.iter().chain(std::iter::once(&self.cut)).flat_map(|t| t.positions.iter().copied());
        let first = ps.next()?;
        let (lo, hi) = ps.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p)));
        Some(((lo + hi) * 0.5, (hi - lo) * 0.5))
    }

    /// The same, moved by `by`.
    pub fn moved(self, by: Vec3) -> Shard {
        Shard { parts: self.parts.into_iter().map(|p| p.moved(by)).collect(), cut: self.cut.moved(by) }
    }

    /// How much it holds (it's closed).
    #[cfg(test)]
    pub fn volume(&self) -> f32 {
        self.parts.iter().map(Tris::volume).sum::<f32>() + self.cut.volume()
    }
}

/// A random number from 0 to 1, `state` moved on.
fn unit(state: &mut u64) -> f32 {
    *state ^= *state >> 29;
    *state = state.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    *state ^= *state >> 32;
    (*state >> 40) as f32 / (1u64 << 24) as f32
}

/// Something convex whose surface is `parts` broken into `n` fragments:
/// the parts of it nearest each of `n` points scattered through it (`seed`
/// says where), each cut off from the rest by the planes halfway to the
/// others, and closed over.
pub fn shatter(parts: &[Tris], n: usize, seed: u64) -> Vec<Shard> {
    Shard::whole(parts).shatter(n, seed)
}

impl Shard {
    /// [`shatter`], of a piece that's been broken off something already
    /// (what was cut open then stays so on its fragments): a fragment's own
    /// fragments.
    pub fn shatter(self, n: usize, seed: u64) -> Vec<Shard> {
        shatter_whole(self, n, seed)
    }
}

fn shatter_whole(whole: Shard, n: usize, seed: u64) -> Vec<Shard> {
    let Some((middle, half)) = whole.bounds() else { return Vec::new() };
    if n < 2 {
        return vec![whole];
    }
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    // Spread through it (within the ball in its bounds, squashed to them),
    // no two too near each other.
    let mut points: Vec<Vec3> = Vec::with_capacity(n);
    let mut tries = 0;
    while points.len() < n && tries < 2000 {
        tries += 1;
        let p = Vec3::new(unit(&mut state), unit(&mut state), unit(&mut state)) * 2.0 - Vec3::ONE;
        let at = middle + p * half * 0.8;
        let apart = points.iter().all(|q| ((*q - at) / half.max(Vec3::splat(1e-3))).length() > 0.5 / (n as f32).cbrt());
        if p.length_squared() <= 1.0 && (apart || tries > 1000) {
            points.push(at);
        }
    }
    let mut out = Vec::with_capacity(n);
    for (i, s) in points.iter().enumerate() {
        let mut piece = whole.clone();
        for (j, o) in points.iter().enumerate() {
            if i != j && !piece.is_empty() {
                piece = piece.cut((*s + *o) * 0.5, (*o - *s).normalize_or(Vec3::X));
            }
        }
        if !piece.is_empty() {
            out.push(piece);
        }
    }
    out
}

/// A crate `size` across (its surface `parts`, its middle at the origin)
/// come apart as its sides: six panels `thick` (the top and bottom whole,
/// the four sides between them, the two ends between those), in the order
/// +x, -x, +y, -y, +z, -z, each split in two across the middle of the face
/// if `split` gives it a way across (that of its boards, so it splits
/// between them).
pub fn panels(parts: &[Tris], size: Vec3, thick: f32, split: [Option<Vec3>; 6]) -> Vec<Shard> {
    let half = size * 0.5;
    let whole = Shard::whole(parts);
    let mut out = Vec::new();
    for (k, axis) in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z].into_iter().enumerate() {
        let a = k / 2;
        // Its wall: the side of the plane `thick` in from the face.
        let face = axis * half[a];
        let mut panel = whole.cut(face - axis * thick, -axis);
        // Short of the top and bottom (x and z), and of the x sides (z).
        let short: &[usize] = match a {
            0 => &[1],
            2 => &[0, 1],
            _ => &[],
        };
        for &b in short {
            let e = Vec3::AXES[b];
            panel = panel.cut(e * (half[b] - thick), e).cut(-e * (half[b] - thick), -e);
        }
        // Split across the middle of the face, between boards.
        if let Some(e) = split[k] {
            out.push(panel.cut(Vec3::ZERO, e));
            out.push(panel.cut(Vec3::ZERO, -e));
        } else {
            out.push(panel);
        }
    }
    out.retain(|s| !s.is_empty());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::Shape;

    /// A wooden `shape`'s surface, in its parts (see [`crate::prop_looks`]).
    pub fn surface(shape: Shape) -> Vec<Tris> {
        crate::prop_looks::surface(shape, crate::physics::Stuff::Wood).into_iter().map(|(t, _)| t).collect()
    }

    #[test]
    fn every_shape_shatters_into_closed_pieces_that_make_it_up() {
        let shapes = [
            Shape::Box(Vec3::new(1.0, 0.6, 0.8)),
            Shape::Box(Vec3::new(0.3, 0.06, 2.0)),
            Shape::Ball(0.5),
            Shape::Capsule(0.3, 0.8),
            Shape::Cylinder(0.4, 1.0),
            Shape::Cone(0.4, 1.0),
            Shape::Wedge(Vec3::new(1.0, 0.6, 2.0)),
        ];
        for shape in shapes {
            let parts = surface(shape);
            let whole = Shard::whole(&parts).volume();
            assert!((whole - shape.volume()).abs() < shape.volume() * 0.06, "{shape:?}: its mesh holds {whole}");
            for n in [2, 7, 12] {
                let pieces = shatter(&parts, n, 9);
                assert!(pieces.len() >= n - 1 && pieces.len() <= n, "{shape:?}: {} pieces of {n}", pieces.len());
                let sum: f32 = pieces.iter().map(Shard::volume).sum();
                assert!((sum - whole).abs() < whole * 0.01, "{shape:?} in {n}: pieces hold {sum} of {whole}");
                for p in &pieces {
                    // Each a solid: closed (holds something), cut open
                    // somewhere, with some of the outside.
                    assert!(p.volume() > 0.0 && !p.cut.is_empty() && p.parts.iter().any(|t| !t.is_empty()), "{shape:?} in {n}");
                }
                // A fragment broken in its turn: its own fragments hold
                // what it held between them, each closed, cut open where it
                // was and where it now is.
                for (k, p) in pieces.iter().enumerate() {
                    let small = p.clone().shatter(3, k as u64 + 1);
                    let sum: f32 = small.iter().map(Shard::volume).sum();
                    assert!(small.len() >= 2 && (sum - p.volume()).abs() < p.volume() * 0.02 + 1e-6, "{shape:?} in {n}, piece {k}: {} hold {sum} of {}", small.len(), p.volume());
                    assert!(small.iter().all(|f| f.volume() > 0.0 && !f.cut.is_empty()), "{shape:?} in {n}, piece {k}");
                }
            }
        }
    }

    #[test]
    fn a_crate_comes_apart_into_its_walls() {
        let size = Vec3::new(1.0, 0.8, 1.6);
        let thick = 0.05;
        let parts = surface(Shape::Box(size));
        let walls = size.x * size.y * size.z - (size.x - 2.0 * thick) * (size.y - 2.0 * thick) * (size.z - 2.0 * thick);
        let (x, z) = (Some(Vec3::X), Some(Vec3::Z));
        for split in [[None; 6], [z, None, x, None, None, x], [z, z, x, x, x, x]] {
            let pieces = panels(&parts, size, thick, split);
            assert_eq!(pieces.len(), 6 + split.iter().filter(|s| s.is_some()).count());
            let sum: f32 = pieces.iter().map(Shard::volume).sum();
            assert!((sum - walls).abs() < walls * 0.01, "{split:?}: {sum} of {walls}");
            // Each as thin as the wall one way, and within the crate.
            for p in &pieces {
                let (middle, reach) = p.bounds().unwrap();
                assert!(reach.min_element() * 2.0 < thick + 1e-4, "{reach}");
                assert!(((middle.abs() + reach) - size * 0.5).max_element() < 1e-4);
            }
        }
    }
}
#[cfg(test)]
mod timing {
    use super::*;
    #[test]
    #[ignore]
    fn how_long_breaking_takes() {
        use crate::physics::Shape;
        for shape in [Shape::Ball(1.0), Shape::Box(Vec3::ONE), Shape::Capsule(0.4, 1.0), Shape::Wedge(Vec3::new(1.0, 1.0, 3.0))] {
            let parts = super::tests::surface(shape);
            let t = bevy::platform::time::Instant::now();
            let p = shatter(&parts, 14, 1);
            eprintln!("{shape:?}: {} pieces in {:.2} ms", p.len(), t.elapsed().as_secs_f64() * 1000.0);
        }
        let parts = super::tests::surface(Shape::Box(Vec3::ONE));
        let t = bevy::platform::time::Instant::now();
        let p = panels(&parts, Vec3::ONE, 0.06, [Some(Vec3::X), Some(Vec3::Z), Some(Vec3::X), Some(Vec3::X), Some(Vec3::X), Some(Vec3::X)]);
        eprintln!("crate walls: {} in {:.2} ms", p.len(), t.elapsed().as_secs_f64() * 1000.0);
    }
}
