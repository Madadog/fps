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

    /// Nearest triangle crossed by the segment `from → to`: how far along
    /// it (0..1) and the triangle's normal from its winding, which faces open
    /// space. Walks the grid cells along the segment (3D DDA) and stops at
    /// the first cell that holds a hit, so long rays stay cheap.
    pub fn raycast(&mut self, from: Vec3, to: Vec3) -> Option<(f32, Vec3)> {
        let d = to - from;
        let cell = 1.0 / self.inv_cell;
        // Clip the segment to the grid.
        let (lo, hi) = (self.origin, self.origin + self.dims.as_vec3() * cell);
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for a in 0..3 {
            if d[a].abs() < 1e-12 {
                if from[a] < lo[a] || from[a] > hi[a] {
                    return None;
                }
                continue;
            }
            let (ta, tb) = ((lo[a] - from[a]) / d[a], (hi[a] - from[a]) / d[a]);
            t0 = t0.max(ta.min(tb));
            t1 = t1.min(ta.max(tb));
        }
        if t0 > t1 || self.tris.is_empty() {
            return None;
        }
        self.stamp_id = self.stamp_id.wrapping_add(1);
        if self.stamp_id == 0 {
            self.stamp.fill(0);
            self.stamp_id = 1;
        }
        let id = self.stamp_id;
        let start = from + d * t0;
        let mut c = ((start - self.origin) * self.inv_cell).floor().as_ivec3().clamp(IVec3::ZERO, self.dims - IVec3::ONE);
        let step = IVec3::from_array(d.to_array().map(|v| if v > 1e-12 { 1 } else if v < -1e-12 { -1 } else { 0 }));
        let mut t_next = Vec3::INFINITY;
        let mut t_step = Vec3::INFINITY;
        for a in 0..3 {
            if step[a] != 0 {
                let edge = self.origin[a] + (c[a] + (step[a] > 0) as i32) as f32 * cell;
                t_next[a] = (edge - from[a]) / d[a];
                t_step[a] = cell / d[a].abs();
            }
        }
        let mut best: Option<(f32, Vec3)> = None;
        loop {
            let i = ((c.z * self.dims.y + c.y) * self.dims.x + c.x) as usize;
            for k in self.starts[i] as usize..self.starts[i + 1] as usize {
                let ti = self.items[k] as usize;
                if self.stamp[ti] == id {
                    continue;
                }
                self.stamp[ti] = id;
                if let Some(t) = ray_triangle(from, d, self.tris[ti])
                    && best.is_none_or(|(bt, _)| t < bt)
                {
                    let [a, b, c] = self.tris[ti];
                    best = Some((t, (b - a).cross(c - a).normalize_or_zero()));
                }
            }
            // A hit inside this cell can't be beaten by anything further on.
            let exit = t_next.min_element().min(t1);
            if best.is_some_and(|(t, _)| t <= exit) || exit >= t1 {
                break;
            }
            let a = if t_next.x <= t_next.y && t_next.x <= t_next.z { 0 } else if t_next.y <= t_next.z { 1 } else { 2 };
            c[a] += step[a];
            if c[a] < 0 || c[a] >= self.dims[a] {
                break;
            }
            t_next[a] += t_step[a];
        }
        best
    }

    /// Nothing solid between `a` and `b`.
    pub fn clear(&mut self, a: Vec3, b: Vec3) -> bool {
        self.raycast(a, b).is_none()
    }

    /// Is `p` inside something solid? Looks straight up: seeing the back of
    /// the first surface above means it's the top of whatever `p` is in.
    /// Needs surfaces wound to face open space.
    pub fn inside_solid(&mut self, p: Vec3) -> bool {
        let top = self.origin.y + self.dims.y as f32 / self.inv_cell;
        if p.y >= top {
            return false;
        }
        self.raycast(p, Vec3::new(p.x, top, p.z)).is_some_and(|(_, n)| n.y > 0.0)
    }
}

/// Where the ray `from + t·d` (t in 0..1) crosses a triangle, either side
/// (Möller–Trumbore).
fn ray_triangle(from: Vec3, d: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let pv = d.cross(e2);
    let det = e1.dot(pv);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let tv = from - a;
    let u = tv.dot(pv) * inv;
    let qv = tv.cross(e1);
    let v = d.dot(qv) * inv;
    let t = e2.dot(qv) * inv;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&t)).then_some(t)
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

/// Most contacts [`depenetrate`] resolves per call.
const MAX_PUSHES: usize = 8;

/// Push a vertical capsule (segment `pos ± half·Y`, radius `r`; `half = 0`
/// gives a sphere) out of all triangles. Returns contact normals.
///
/// Contacts are resolved one at a time, deepest first. Next to the triangle
/// under the capsule, a neighbour's closest point is often the edge they
/// share, and its normal leans away from that edge: pushing along it would
/// shove the capsule sideways at every seam of a flat floor, and towards the
/// middle at the top edges of walls. The deepest contact is the closest
/// point of the whole surface, so its normal is right, and pushing out along
/// it clears such edge contacts.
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
    for _ in 0..MAX_PUSHES {
        let p0 = *pos - Vec3::Y * half;
        let p1 = *pos + Vec3::Y * half;
        let mut best = (r - 1e-4) * (r - 1e-4);
        let mut deepest = None;
        for &ti in scratch.iter() {
            let [a, b, c] = world.tri(ti);
            let (ps, pt) = closest_segment_triangle(p0, p1, a, b, c);
            let d2 = ps.distance_squared(pt);
            if d2 < best {
                best = d2;
                deepest = Some((ti, ps, pt));
            }
        }
        let Some((ti, ps, pt)) = deepest else { break };
        let d = best.sqrt();
        let n = if d > 1e-5 {
            (ps - pt) / d
        } else {
            let [a, b, c] = world.tri(ti);
            let tn = (b - a).cross(c - a).normalize_or_zero();
            if tn.dot(*pos - a) >= 0.0 { tn } else { -tn }
        };
        *pos += n * (r - d);
        normals.push(n);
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

    /// A flat floor at y = 0 cut into squares of side `step`, each split
    /// along a diagonal: full of seams.
    fn tiled_floor(n: i32, step: f32) -> Vec<[Vec3; 3]> {
        let mut tris = Vec::new();
        for i in -n..n {
            for j in -n..n {
                let p = |di: i32, dj: i32| Vec3::new((i + di) as f32 * step, 0.0, (j + dj) as f32 * step);
                tris.push([p(0, 0), p(0, 1), p(1, 1)]);
                tris.push([p(0, 0), p(1, 1), p(1, 0)]);
            }
        }
        tris
    }

    /// A wall along z, `w` thick on either side of x = 0 and `h` tall. The
    /// sides come before the top.
    fn wall(w: f32, h: f32) -> Vec<[Vec3; 3]> {
        let quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| [[a, b, c], [a, c, d]];
        let v = Vec3::new;
        let mut tris = Vec::new();
        tris.extend(quad(v(w, 0.0, -5.0), v(w, h, -5.0), v(w, h, 5.0), v(w, 0.0, 5.0)));
        tris.extend(quad(v(-w, 0.0, -5.0), v(-w, 0.0, 5.0), v(-w, h, 5.0), v(-w, h, -5.0)));
        tris.extend(quad(v(-w, h, -5.0), v(-w, h, 5.0), v(w, h, 5.0), v(w, h, -5.0)));
        tris
    }

    #[test]
    fn floor_seams_push_straight_up() {
        // However the triangles are ordered, a capsule sunk into a floor is
        // pushed straight up, never away from a seam next to it.
        let (half, r) = (0.5, 0.35);
        let mut tris = tiled_floor(4, 0.5);
        for _ in 0..2 {
            tris.reverse();
            let mut world = CollisionWorld::new(tris.clone(), 1.0);
            let (mut scratch, mut normals) = (Vec::new(), Vec::new());
            for k in 0..400 {
                let x = -1.0 + (k % 20) as f32 * 0.1037;
                let z = -1.0 + (k / 20) as f32 * 0.0971;
                let start = Vec3::new(x, half + r - 0.05, z);
                let mut pos = start;
                normals.clear();
                depenetrate(&mut world, &mut scratch, &mut pos, half, r, &mut normals);
                let moved = pos - start;
                assert!(
                    Vec2::new(moved.x, moved.z).length() < 1e-5 && (pos.y - (half + r)).abs() < 1e-4,
                    "pushed from {start} to {pos}"
                );
                assert!(normals.iter().all(|n| n.y > 0.9999), "tilted contact at {start}: {normals:?}");
            }
        }
    }

    #[test]
    fn wall_top_edges_only_push_off_the_wall() {
        let (half, r, w, h) = (0.5, 0.35, 0.36, 3.0);
        let mut world = CollisionWorld::new(wall(w, h), 1.0);
        let (mut scratch, mut normals) = (Vec::new(), Vec::new());
        // Standing on top near either edge: straight up, not towards the middle.
        for x in [-0.34, -0.3, -0.25, -0.15, 0.0, 0.15, 0.25, 0.3, 0.34] {
            let start = Vec3::new(x, h + half + r - 0.05, 0.37);
            let mut pos = start;
            normals.clear();
            depenetrate(&mut world, &mut scratch, &mut pos, half, r, &mut normals);
            assert!(
                (pos.x - x).abs() < 1e-5 && (pos.z - start.z).abs() < 1e-5 && (pos.y - (h + half + r)).abs() < 1e-4,
                "pushed from {start} to {pos}"
            );
        }
        // Past the edge the capsule rests on the edge itself and gets pushed
        // away from it, outwards.
        for x in [0.38, 0.45, 0.52] {
            let start = Vec3::new(x, h + half + r - 0.05, 0.37);
            let mut pos = start;
            depenetrate(&mut world, &mut scratch, &mut pos, half, r, &mut normals);
            let edge = Vec3::new(w, h, start.z);
            let bottom = pos - Vec3::Y * half;
            assert!(pos.x > x && (bottom.distance(edge) - r).abs() < 1e-4, "pushed from {start} to {pos}");
        }
    }

    #[test]
    fn inside_solid_sees_the_back_of_the_lid() {
        // The wall's sides and top face outwards.
        let mut world = CollisionWorld::new(wall(0.36, 3.0), 1.0);
        assert!(world.inside_solid(Vec3::new(0.1, 1.5, 0.0)));
        assert!(!world.inside_solid(Vec3::new(0.1, 3.5, 0.0)));
        assert!(!world.inside_solid(Vec3::new(1.0, 1.5, 0.0)));
        let hit = world.raycast(Vec3::new(2.0, 1.0, 0.0), Vec3::new(-2.0, 1.0, 0.0));
        let (t, n) = hit.expect("hits the wall");
        assert!((t - (2.0 - 0.36) / 4.0).abs() < 1e-5 && n.x > 0.99, "{t} {n}");
    }

    #[test]
    fn grid_walk_finds_the_nearest_hit() {
        // Against testing every triangle, over a floor of many triangles
        // and a wall standing on it, with rays in all directions.
        let mut tris = tiled_floor(6, 0.7);
        tris.extend(wall(0.36, 3.0).into_iter().map(|t| t.map(|p| p + Vec3::new(1.3, 0.0, 0.4))));
        let mut world = CollisionWorld::new(tris.clone(), 0.9);
        let mut rng = crate::maze::Rng::new(5);
        let mut r = || (rng.below(10_001) as f32 / 5000.0 - 1.0) * 5.0;
        for _ in 0..2000 {
            let from = Vec3::new(r(), r().abs() * 0.8 + 0.01, r());
            let to = Vec3::new(r(), r() * 0.8, r());
            let brute = tris.iter().filter_map(|t| ray_triangle(from, to - from, *t)).min_by(f32::total_cmp);
            let walked = world.raycast(from, to).map(|(t, _)| t);
            match (brute, walked) {
                (Some(a), Some(b)) => assert!((a - b).abs() < 1e-5, "{from} -> {to}: {a} vs {b}"),
                (None, None) => {}
                other => panic!("{from} -> {to}: {other:?}"),
            }
        }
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
