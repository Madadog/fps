//! Static triangle-soup collision: a uniform grid for broad phase and
//! capsule / sphere vs triangle tests for narrow phase.

use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct CollisionWorld {
    tris: Vec<[Vec3; 3]>,
    origin: Vec3,
    inv_cell: f32,
    dims: IVec3,
    /// CSR layout: triangles of grid cell `i` are `items[starts[i]..starts[i + 1]]`.
    starts: Vec<u32>,
    items: Vec<u32>,
    stamp: Vec<u32>,
    stamp_id: u32,
}

impl CollisionWorld {
    pub fn new(tris: Vec<[Vec3; 3]>, cell: f32) -> Self {
        let mut min = Vec3::splat(f32::MAX);
        let mut max = Vec3::splat(f32::MIN);
        for t in &tris {
            for v in t {
                min = min.min(*v);
                max = max.max(*v);
            }
        }
        if tris.is_empty() {
            min = Vec3::ZERO;
            max = Vec3::ONE;
        }
        let origin = min - Vec3::splat(cell);
        let dims = ((max - origin + Vec3::splat(cell)) / cell).ceil().as_ivec3().max(IVec3::ONE);
        let mut world = Self {
            tris: Vec::new(),
            origin,
            inv_cell: 1.0 / cell,
            dims,
            starts: Vec::new(),
            items: Vec::new(),
            stamp: vec![0; tris.len()],
            stamp_id: 0,
        };
        let ncells = (dims.x * dims.y * dims.z) as usize;
        let mut counts = vec![0u32; ncells + 1];
        let ranges: Vec<Option<(IVec3, IVec3)>> = tris
            .iter()
            .map(|t| {
                let lo = t[0].min(t[1]).min(t[2]);
                let hi = t[0].max(t[1]).max(t[2]);
                world.cell_range(lo, hi)
            })
            .collect();
        for r in ranges.iter().flatten() {
            world.for_cells(*r, |i| counts[i] += 1);
        }
        let mut acc = 0;
        for c in counts.iter_mut() {
            let n = *c;
            *c = acc;
            acc += n;
        }
        let mut fill = counts.clone();
        let mut items = vec![0u32; acc as usize];
        for (ti, r) in ranges.iter().enumerate() {
            if let Some(r) = r {
                world.for_cells(*r, |i| {
                    items[fill[i] as usize] = ti as u32;
                    fill[i] += 1;
                });
            }
        }
        world.starts = counts;
        world.items = items;
        world.tris = tris;
        world
    }

    fn cell_range(&self, min: Vec3, max: Vec3) -> Option<(IVec3, IVec3)> {
        let lo = ((min - self.origin) * self.inv_cell).floor().as_ivec3().max(IVec3::ZERO);
        let hi = ((max - self.origin) * self.inv_cell).floor().as_ivec3().min(self.dims - IVec3::ONE);
        (lo.cmple(hi).all()).then_some((lo, hi))
    }

    fn for_cells(&self, (lo, hi): (IVec3, IVec3), mut f: impl FnMut(usize)) {
        for z in lo.z..=hi.z {
            for y in lo.y..=hi.y {
                for x in lo.x..=hi.x {
                    f(((z * self.dims.y + y) * self.dims.x + x) as usize);
                }
            }
        }
    }

    /// Indices of triangles whose grid cells overlap the box.
    pub fn query(&mut self, min: Vec3, max: Vec3, out: &mut Vec<u32>) {
        out.clear();
        let Some(range) = self.cell_range(min, max) else { return };
        self.stamp_id = self.stamp_id.wrapping_add(1);
        if self.stamp_id == 0 {
            self.stamp.fill(0);
            self.stamp_id = 1;
        }
        let id = self.stamp_id;
        let (starts, items, stamp) = (&self.starts, &self.items, &mut self.stamp);
        let dims = self.dims;
        for z in range.0.z..=range.1.z {
            for y in range.0.y..=range.1.y {
                for x in range.0.x..=range.1.x {
                    let i = ((z * dims.y + y) * dims.x + x) as usize;
                    for &t in &items[starts[i] as usize..starts[i + 1] as usize] {
                        if stamp[t as usize] != id {
                            stamp[t as usize] = id;
                            out.push(t);
                        }
                    }
                }
            }
        }
    }

    pub fn tri(&self, i: u32) -> [Vec3; 3] {
        self.tris[i as usize]
    }
}

/// Closest point on triangle `abc` to `p` (Ericson, Real-Time Collision Detection 5.1.5).
pub fn closest_point_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}

/// Closest points between segments `p1q1` and `p2q2` (Ericson 5.1.9).
pub fn closest_segments(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> (Vec3, Vec3) {
    let d1 = q1 - p1;
    let d2 = q2 - p2;
    let r = p1 - p2;
    let a = d1.dot(d1);
    let e = d2.dot(d2);
    let f = d2.dot(r);
    const EPS: f32 = 1e-10;
    if a <= EPS && e <= EPS {
        return (p1, p2);
    }
    let (s, t);
    if a <= EPS {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = d1.dot(r);
        if e <= EPS {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let mut ss = if denom > EPS { ((b * f - c * e) / denom).clamp(0.0, 1.0) } else { 0.0 };
            let mut tt = (b * ss + f) / e;
            if tt < 0.0 {
                tt = 0.0;
                ss = (-c / a).clamp(0.0, 1.0);
            } else if tt > 1.0 {
                tt = 1.0;
                ss = ((b - c) / a).clamp(0.0, 1.0);
            }
            s = ss;
            t = tt;
        }
    }
    (p1 + d1 * s, p2 + d2 * t)
}

/// Closest points between segment `pq` and triangle `abc`: (on segment, on triangle).
pub fn closest_segment_triangle(p: Vec3, q: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, Vec3) {
    if p == q {
        return (p, closest_point_triangle(p, a, b, c));
    }
    let n = (b - a).cross(c - a);
    let dp = n.dot(p - a);
    let dq = n.dot(q - a);
    if (dp > 0.0) != (dq > 0.0) {
        let x = p + (q - p) * (dp / (dp - dq));
        if closest_point_triangle(x, a, b, c).distance_squared(x) < 1e-10 {
            return (x, x);
        }
    }
    let mut best = (p, closest_point_triangle(p, a, b, c));
    let mut best_d = best.0.distance_squared(best.1);
    let mut consider = |pair: (Vec3, Vec3)| {
        let d = pair.0.distance_squared(pair.1);
        if d < best_d {
            best_d = d;
            best = pair;
        }
    };
    consider((q, closest_point_triangle(q, a, b, c)));
    consider(closest_segments(p, q, a, b));
    consider(closest_segments(p, q, b, c));
    consider(closest_segments(p, q, c, a));
    best
}

/// Push a vertical capsule (segment `pos ± half·Y`, radius `r`; `half = 0`
/// gives a sphere) out of all triangles. Returns contact normals.
pub fn depenetrate(
    world: &mut CollisionWorld,
    scratch: &mut Vec<u32>,
    pos: &mut Vec3,
    half: f32,
    r: f32,
    normals: &mut Vec<Vec3>,
) {
    let ext = Vec3::new(r, r + half, r) + Vec3::splat(0.25);
    world.query(*pos - ext, *pos + ext, scratch);
    for _ in 0..4 {
        let mut any = false;
        for &ti in scratch.iter() {
            let [a, b, c] = world.tri(ti);
            let p0 = *pos - Vec3::Y * half;
            let p1 = *pos + Vec3::Y * half;
            let (ps, pt) = closest_segment_triangle(p0, p1, a, b, c);
            let d2 = ps.distance_squared(pt);
            if d2 >= (r - 1e-4) * (r - 1e-4) {
                continue;
            }
            let d = d2.sqrt();
            let n = if d > 1e-5 {
                (ps - pt) / d
            } else {
                let tn = (b - a).cross(c - a).normalize_or_zero();
                if tn.dot(*pos - a) >= 0.0 { tn } else { -tn }
            };
            *pos += n * (r - d);
            normals.push(n);
            any = true;
        }
        if !any {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_rests_on_floor() {
        let tris = vec![
            [Vec3::new(-5.0, 0.0, -5.0), Vec3::new(5.0, 0.0, 5.0), Vec3::new(5.0, 0.0, -5.0)],
            [Vec3::new(-5.0, 0.0, -5.0), Vec3::new(-5.0, 0.0, 5.0), Vec3::new(5.0, 0.0, 5.0)],
        ];
        let mut world = CollisionWorld::new(tris, 1.0);
        let mut scratch = Vec::new();
        let mut normals = Vec::new();
        let mut pos = Vec3::new(0.3, 0.7, 0.2);
        depenetrate(&mut world, &mut scratch, &mut pos, 0.5, 0.35, &mut normals);
        assert!((pos.y - 0.85).abs() < 1e-3, "{pos}");
        assert!(normals.iter().all(|n| n.y > 0.99));
    }

    #[test]
    fn segment_triangle_distance() {
        let (a, b, c) = (Vec3::ZERO, Vec3::X, Vec3::Z);
        // Segment above the triangle, parallel to it.
        let (ps, pt) = closest_segment_triangle(Vec3::new(0.2, 1.0, 0.2), Vec3::new(0.3, 1.0, 0.2), a, b, c);
        assert!((ps.distance(pt) - 1.0).abs() < 1e-5);
        // Segment piercing the triangle.
        let (ps, pt) = closest_segment_triangle(Vec3::new(0.2, -1.0, 0.2), Vec3::new(0.2, 1.0, 0.2), a, b, c);
        assert!(ps.distance(pt) < 1e-5);
        // Segment passing beside an edge.
        let (ps, pt) = closest_segment_triangle(Vec3::new(-1.0, -1.0, -0.5), Vec3::new(-1.0, 1.0, -0.5), a, b, c);
        assert!((ps.distance(pt) - (1.0f32 + 0.25).sqrt()).abs() < 1e-5, "{}", ps.distance(pt));
    }
}
