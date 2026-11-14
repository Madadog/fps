//! Things built of props, ready to be knocked down or set going: towers of
//! blocks, towers and walls laid like brickwork, pyramids, a run of
//! dominoes, a heap to drop, balls hanging from ropes, a bridge of planks on
//! hinges, blocks and balls on a slope. Each is a plain function giving its
//! pieces (and the joints between them, or to the world), built about a
//! point on the ground, for the worlds made to test the physics
//! ([`crate::procedural`]) and, one day, the spawn menu.
//!
//! What's built to stand is put exactly where it rests, each piece on those
//! under it, and asleep, so a field of thousands costs nearly nothing until
//! something touches it; what's dropped is awake from the start.

use bevy::prelude::*;

use crate::maze::Rng;
use crate::physics::{Joint, Shape, Stuff};

/// A prop to make: what it's shaped like and made of, where its middle is
/// and how it's turned; asleep from the start (built standing still) or
/// not (dropped, set going).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub shape: Shape,
    pub stuff: Stuff,
    pub pos: Vec3,
    pub rot: Quat,
    pub asleep: bool,
}

impl Piece {
    fn new(shape: Shape, stuff: Stuff, pos: Vec3, rot: Quat) -> Piece {
        Piece { shape, stuff, pos, rot, asleep: true }
    }

    /// How far it reaches from its middle at most.
    pub fn reach(&self) -> f32 {
        self.shape.form().1.length()
    }

    /// Its box, as the collision tests see it (standing still).
    pub fn obb(&self) -> crate::collision::Obb {
        let (form, half) = self.shape.form();
        let mass = self.shape.volume() * self.stuff.density();
        crate::collision::Obb { pos: self.pos, rot: self.rot, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass, form }
    }

    /// How far its box reaches from its middle along x, y and z.
    pub fn extent(&self) -> Vec3 {
        let half = self.shape.form().1;
        let axes = [self.rot * Vec3::X, self.rot * Vec3::Y, self.rot * Vec3::Z];
        axes.iter().zip(half.to_array()).map(|(a, h)| a.abs() * h).sum()
    }
}

/// One end of a [`Link`]: which piece (by its place among the build's; none:
/// the world), a point on it and the way out of its surface there (in the
/// world), as [`crate::physics::Physics::join`] takes them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tie {
    pub piece: Option<usize>,
    pub point: Vec3,
    pub normal: Vec3,
}

/// A joint between two of a build's pieces, or one and the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    pub kind: Joint,
    pub a: Tie,
    pub b: Tie,
}

/// What something's built of.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Build {
    pub pieces: Vec<Piece>,
    pub links: Vec<Link>,
}

impl Build {
    /// `other` built here too.
    pub fn add(&mut self, other: Build) {
        let first = self.pieces.len();
        let shift = |t: Tie| Tie { piece: t.piece.map(|k| k + first), ..t };
        self.links.extend(other.links.into_iter().map(|l| Link { a: shift(l.a), b: shift(l.b), ..l }));
        self.pieces.extend(other.pieces);
    }

    /// The square it stands on, seen from above (x and z), from and to.
    pub fn footprint(&self) -> (Vec2, Vec2) {
        let mut lo = Vec2::splat(f32::MAX);
        let mut hi = Vec2::splat(f32::MIN);
        for p in &self.pieces {
            let r = p.extent();
            lo = lo.min(Vec2::new(p.pos.x - r.x, p.pos.z - r.z));
            hi = hi.max(Vec2::new(p.pos.x + r.x, p.pos.z + r.z));
        }
        (lo, hi)
    }

    /// The highest any of it reaches.
    pub fn top(&self) -> f32 {
        self.pieces.iter().map(|p| p.pos.y + p.extent().y).fold(0.0, f32::max)
    }
}

/// Turned `yaw` about the upright through `at`.
fn turned(at: Vec3, yaw: f32, p: Vec3) -> Vec3 {
    at + Quat::from_rotation_y(yaw) * p
}

/// A brick `long` long: half as wide, and a little under a third as high.
pub fn brick(long: f32) -> Vec3 {
    Vec3::new(long, long * 0.3, long * 0.5)
}

/// A tower of blocks `size` across, `wide` by `wide` of them on each of
/// `high` layers, standing on the ground at `at`, turned `yaw`.
pub fn stack(at: Vec3, wide: u32, high: u32, size: f32, stuff: Stuff, yaw: f32) -> Build {
    let mut b = Build::default();
    let middle = (wide as f32 - 1.0) * 0.5;
    for k in 0..high {
        for i in 0..wide {
            for j in 0..wide {
                let p = Vec3::new((i as f32 - middle) * size, (k as f32 + 0.5) * size, (j as f32 - middle) * size);
                b.pieces.push(Piece::new(Shape::Box(Vec3::splat(size)), stuff, turned(at, yaw, p), Quat::from_rotation_y(yaw)));
            }
        }
    }
    b
}

/// A tower of planks three to a layer, each layer across the one under
/// it: `layers` of them, the planks `long` long (a third as wide, about a
/// fifth as high), on the ground at `at`, turned `yaw`.
pub fn crisscross(at: Vec3, layers: u32, long: f32, stuff: Stuff, yaw: f32) -> Build {
    let mut b = Build::default();
    let (wide, high) = (long / 3.0, long * 0.18);
    for k in 0..layers {
        // Every other layer turned a quarter.
        let turn = yaw + if k % 2 == 0 { 0.0 } else { std::f32::consts::FRAC_PI_2 };
        for i in 0..3 {
            let p = Vec3::new(0.0, (k as f32 + 0.5) * high, (i as f32 - 1.0) * wide);
            let shape = Shape::Box(Vec3::new(long, high, wide));
            b.pieces.push(Piece::new(shape, stuff, turned(at, turn, p), Quat::from_rotation_y(turn)));
        }
    }
    b
}

/// A square tower laid like brickwork: a ring of [`brick`]s `long` long,
/// `side` of them along each outside wall, `courses` high, the corners
/// lapped the other way on every other course (so no joint runs straight
/// up); on the ground at `at`, turned `yaw`.
pub fn brick_tower(at: Vec3, side: u32, courses: u32, long: f32, stuff: Stuff, yaw: f32) -> Build {
    let mut b = Build::default();
    let size = brick(long);
    let (outer, wide) = (side as f32 * long, size.z);
    for k in 0..courses {
        let y = (k as f32 + 0.5) * size.y;
        for wall in 0..4 {
            // Walls 0 and 2 run along x, 1 and 3 along z; on even courses
            // those along x run from corner to corner, on odd ones those
            // along z do, the others fitting in between.
            let along_x = wall % 2 == 0;
            let full = along_x == (k % 2 == 0);
            let n = if full { side } else { side - 1 };
            let start = -outer * 0.5 + if full { 0.0 } else { wide };
            let out = (outer - wide) * 0.5 * if wall < 2 { 1.0 } else { -1.0 };
            for i in 0..n {
                let t = start + (i as f32 + 0.5) * long;
                let (p, turn) = if along_x { (Vec3::new(t, y, out), 0.0) } else { (Vec3::new(out, y, t), std::f32::consts::FRAC_PI_2) };
                b.pieces.push(Piece::new(Shape::Box(size), stuff, turned(at, yaw, p), Quat::from_rotation_y(yaw + turn)));
            }
        }
    }
    b
}

/// A straight wall of [`brick`]s `long` long, `bricks` to a course and
/// `courses` high, laid in a running bond (every other course starts and
/// ends with a half brick), its middle at `at` on the ground, running along
/// `yaw`'s x.
pub fn wall(at: Vec3, bricks: u32, courses: u32, long: f32, stuff: Stuff, yaw: f32) -> Build {
    let mut b = Build::default();
    let size = brick(long);
    let length = bricks as f32 * long;
    for k in 0..courses {
        let y = (k as f32 + 0.5) * size.y;
        // Lengths of the bricks along the course, from one end.
        let mut lengths = vec![long; bricks as usize];
        if k % 2 == 1 {
            lengths.pop();
            lengths.insert(0, long * 0.5);
            lengths.push(long * 0.5);
        }
        let mut x = -length * 0.5;
        for l in lengths {
            let p = Vec3::new(x + l * 0.5, y, 0.0);
            b.pieces.push(Piece::new(Shape::Box(Vec3::new(l, size.y, size.z)), stuff, turned(at, yaw, p), Quat::from_rotation_y(yaw)));
            x += l;
        }
    }
    b
}

/// A square pyramid of blocks `size` across, `rows` of them along the
/// bottom layer's side, each layer a block less each way and set in the
/// hollows of the one below; on the ground at `at`, turned `yaw`.
pub fn pyramid(at: Vec3, rows: u32, size: f32, stuff: Stuff, yaw: f32) -> Build {
    let mut b = Build::default();
    for k in 0..rows {
        let n = rows - k;
        let middle = (n as f32 - 1.0) * 0.5;
        for i in 0..n {
            for j in 0..n {
                let p = Vec3::new((i as f32 - middle) * size, (k as f32 + 0.5) * size, (j as f32 - middle) * size);
                b.pieces.push(Piece::new(Shape::Box(Vec3::splat(size)), stuff, turned(at, yaw, p), Quat::from_rotation_y(yaw)));
            }
        }
    }
    b
}

/// A flat pyramid of crates `size` across, one deep: `rows` along the
/// bottom, each row one fewer and set over the joints of the one below,
/// along `yaw`'s x through `at` on the ground. (Rapier's own test of a
/// solver: the middle of the bottom row carries the most.)
pub fn triangle(at: Vec3, rows: u32, size: f32, stuff: Stuff, yaw: f32) -> Build {
    let mut b = Build::default();
    for k in 0..rows {
        let n = rows - k;
        for i in 0..n {
            let p = Vec3::new((i as f32 - (n as f32 - 1.0) * 0.5) * size, (k as f32 + 0.5) * size, 0.0);
            b.pieces.push(Piece::new(Shape::Box(Vec3::splat(size)), stuff, turned(at, yaw, p), Quat::from_rotation_y(yaw)));
        }
    }
    b
}

/// A run of `count` dominoes standing on edge (`size`: thick, high and
/// wide), `apart` from one to the next, from `at` on the ground along
/// `yaw`'s -z, swinging `bend` (radians) one way then back along it; the
/// first knocked over (away from `at`) knocks over the rest.
pub fn dominoes(at: Vec3, count: u32, size: Vec3, apart: f32, bend: f32, stuff: Stuff, yaw: f32) -> Build {
    let mut b = Build::default();
    let (mut p, mut heading) = (at, yaw);
    for k in 0..count {
        let t = k as f32 / count.max(2) as f32;
        // Bending one way for the first half, back for the second.
        let turn = yaw + bend * (t * std::f32::consts::TAU).sin();
        if k > 0 {
            p += Quat::from_rotation_y((heading + turn) * 0.5) * Vec3::NEG_Z * apart;
        }
        heading = turn;
        let shape = Shape::Box(Vec3::new(size.z, size.y, size.x));
        b.pieces.push(Piece::new(shape, stuff, Vec3::new(p.x, at.y + size.y * 0.5, p.z), Quat::from_rotation_y(heading)));
    }
    b
}

/// A heap of `count` crates `size` across, to be dropped: in loose layers
/// from `drop` above the ground at `at` up, each turned every which way,
/// none touching, all awake (they fall when the world's made).
pub fn heap(at: Vec3, count: u32, size: f32, drop: f32, stuff: Stuff, rng: &mut Rng) -> Build {
    let mut b = Build::default();
    // Far enough apart that no two touch however they're turned.
    let gap = size * 1.8;
    let wide = ((count as f32).sqrt() * 0.6).ceil().max(1.0) as u32;
    let unit = |rng: &mut Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
    for k in 0..count {
        let (layer, i, j) = (k / (wide * wide), k % wide, (k / wide) % wide);
        let middle = (wide as f32 - 1.0) * 0.5;
        let jitter = Vec3::new(unit(rng) - 0.5, 0.0, unit(rng) - 0.5) * (gap - size * 1.74);
        let p = at + Vec3::new((i as f32 - middle) * gap, drop + size + layer as f32 * gap, (j as f32 - middle) * gap) + jitter;
        let rot = Quat::from_euler(EulerRot::YXZ, unit(rng) * 6.3, unit(rng) * 6.3, unit(rng) * 6.3);
        b.pieces.push(Piece { asleep: false, ..Piece::new(Shape::Box(Vec3::splat(size)), stuff, p, rot) });
    }
    b
}

/// `count` balls `radius` across, hanging in a row (touching) on ropes
/// `long` from points on the underside of something of the world's at
/// `anchor` (the middle of the row), the row along `along`.
pub fn pendulums(anchor: Vec3, along: Vec3, count: u32, radius: f32, long: f32, stuff: Stuff) -> Build {
    let mut b = Build::default();
    let along = along.normalize_or(Vec3::X);
    for k in 0..count {
        let top = anchor + along * ((k as f32 - (count as f32 - 1.0) * 0.5) * radius * 2.0);
        let middle = top - Vec3::Y * (long + radius);
        b.links.push(Link {
            kind: Joint::Rope,
            a: Tie { piece: Some(b.pieces.len()), point: middle + Vec3::Y * radius, normal: Vec3::Y },
            b: Tie { piece: None, point: top, normal: Vec3::NEG_Y },
        });
        b.pieces.push(Piece::new(Shape::Ball(radius), stuff, middle, Quat::IDENTITY));
    }
    b
}

/// A bridge of `planks` planks (`wide` across, `thick`) from `from` to
/// `to` (both on the same level, on the world's edges it spans), each on
/// hinges to the next across the way, and the end ones to the world.
pub fn bridge(from: Vec3, to: Vec3, planks: u32, wide: f32, thick: f32, stuff: Stuff) -> Build {
    let mut b = Build::default();
    let span = to - from;
    let (length, along) = (span.length(), span.normalize_or(Vec3::X));
    let across = along.cross(Vec3::Y).normalize_or(Vec3::Z);
    let n = planks.max(1);
    let step = length / n as f32;
    // A little apart, so neighbours don't rub at their ends.
    let gap = (step * 0.04).min(0.06);
    let rot = Quat::from_mat3(&Mat3::from_cols(along, Vec3::Y, along.cross(Vec3::Y)));
    for k in 0..n {
        let middle = from + along * (step * (k as f32 + 0.5)) - Vec3::Y * (thick * 0.5);
        b.pieces.push(Piece::new(Shape::Box(Vec3::new(step - gap, thick, wide)), stuff, middle, rot));
    }
    // Hinges between them, and at either end to the world: about the way
    // across, through the middle of each joint.
    for k in 0..=n {
        let point = from + along * (step * k as f32) - Vec3::Y * (thick * 0.5);
        // The plank before it to the one after (the first to the world).
        let (a, after) = if k == 0 { (0, None) } else { (k - 1, (k < n).then_some(k as usize)) };
        b.links.push(Link {
            kind: Joint::Hinge,
            a: Tie { piece: Some(a as usize), point, normal: -across },
            b: Tie { piece: after, point, normal: across },
        });
    }
    b
}

/// Things resting on a slope, side by side across it: `things` (shapes
/// and what they're made of), each `apart` from the next, the row's middle
/// at `at` on the slope, which faces `up` and falls away along `down`.
/// Boxes sit on a face; round things roll down it (cylinders and capsules
/// lie across it).
pub fn on_slope(at: Vec3, up: Vec3, down: Vec3, things: &[(Shape, Stuff)], apart: f32) -> Build {
    let mut b = Build::default();
    let up = up.normalize_or(Vec3::Y);
    let down = (down - up * down.dot(up)).normalize_or(Vec3::NEG_Z);
    let across = up.cross(down).normalize_or(Vec3::X);
    // Upright along the slope's normal, facing down it.
    let square = Quat::from_mat3(&Mat3::from_cols(across, up, down));
    // Lying with its length across the slope.
    let lying = Quat::from_mat3(&Mat3::from_cols(up, across, -down));
    for (k, &(shape, stuff)) in things.iter().enumerate() {
        let side = (k as f32 - (things.len() as f32 - 1.0) * 0.5) * apart;
        let (rot, lift) = match shape {
            Shape::Ball(r) => (Quat::IDENTITY, r),
            Shape::Cylinder(r, _) | Shape::Capsule(r, _) => (lying, r),
            _ => (square, shape.form().1.y),
        };
        b.pieces.push(Piece::new(shape, stuff, at + across * side + up * lift, rot));
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::Physics;

    /// Floor at y = 0, 120 m across, in two triangles.
    fn ground() -> Physics {
        let mut physics = Physics::new();
        let c = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        physics.set_world(&[[c(-60.0, -60.0), c(-60.0, 60.0), c(60.0, 60.0)], [c(-60.0, -60.0), c(60.0, 60.0), c(60.0, -60.0)]]);
        physics
    }

    /// No two pieces of `b` overlap (by their boxes, a little shrunk) and
    /// none sinks into the ground.
    fn apart(b: &Build, what: &str) {
        use crate::collision::Obb;
        let obb = |p: &Piece| {
            let (form, half) = p.shape.form();
            Obb { pos: p.pos, rot: p.rot, half: half - 0.004, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 1.0, form }
        };
        let mut world = crate::collision::CollisionWorld::new(Vec::new(), 4.0);
        let mut scratch = Vec::new();
        for (k, p) in b.pieces.iter().enumerate() {
            let low = (0..8).map(|c| {
                let half = p.shape.form().1;
                let sign = |bit: i32| if c & bit == 0 { -1.0 } else { 1.0 };
                (p.pos + p.rot * (half * Vec3::new(sign(1), sign(2), sign(4)))).y
            });
            let low = if matches!(p.shape, Shape::Box(_)) { low.fold(f32::MAX, f32::min) } else { p.pos.y - p.reach() };
            assert!(low > -1e-4, "{what}: piece {k} sinks to {low}");
            world.boxes_mut().clear();
            world.boxes_mut().extend(b.pieces.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, q)| obb(q)));
            if matches!(p.shape, Shape::Box(_)) {
                assert!(!crate::physics::overlaps(&mut world, &obb(p), &mut scratch), "{what}: piece {k} at {} overlaps another", p.pos);
            }
        }
    }

    #[test]
    fn what_is_built_fits_together() {
        let at = Vec3::new(1.0, 0.0, -2.0);
        apart(&stack(at, 2, 6, 0.8, Stuff::Wood, 0.3), "stack");
        apart(&crisscross(at, 8, 1.5, Stuff::Wood, 0.3), "crisscross");
        apart(&brick_tower(at, 3, 10, 1.0, Stuff::Stone, 0.4), "brick tower");
        apart(&wall(at, 6, 7, 1.0, Stuff::Stone, -0.2), "wall");
        apart(&pyramid(at, 5, 1.0, Stuff::Crate, 0.1), "pyramid");
        apart(&triangle(at, 6, 1.0, Stuff::Crate, 0.1), "triangle");
        apart(&dominoes(at, 30, Vec3::new(0.12, 1.0, 0.5), 0.55, 0.6, Stuff::Wood, 0.0), "dominoes");
        apart(&heap(at, 40, 1.0, 4.0, Stuff::Crate, &mut Rng::new(3)), "heap");
        // A brick tower's courses each have a ring of bricks round them,
        // and lap at the corners: 4n - 2 a course.
        let tower = brick_tower(Vec3::ZERO, 4, 6, 1.0, Stuff::Stone, 0.0);
        assert_eq!(tower.pieces.len(), 6 * (4 * 4 - 2));
        assert!((tower.top() - 6.0 * 0.3).abs() < 1e-4, "{}", tower.top());
        let (lo, hi) = tower.footprint();
        assert!((hi - lo).max_element() < 4.0 + 2.0 * 0.6, "{lo} {hi}");
    }

    /// Everything of `b` made in `physics` (asleep as it says), joined as it
    /// says: their bodies.
    fn put(physics: &mut Physics, b: &Build) -> Vec<rapier3d::prelude::RigidBodyHandle> {
        let bodies: Vec<_> = b.pieces.iter().map(|p| physics.add_built(p.shape, p.stuff, p.pos, p.rot, p.asleep)).collect();
        let end = |physics: &Physics, t: Tie| {
            crate::physics::End { body: t.piece.map_or(physics.ground, |k| bodies[k]), point: t.point, normal: t.normal }
        };
        for l in &b.links {
            let (a, c) = (end(physics, l.a), end(physics, l.b));
            physics.join_built(l.kind, a, c, &crate::physics::JointSettings::default()).expect("joined");
        }
        physics.settle();
        bodies
    }

    fn run(physics: &mut Physics, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            physics.step(1.0 / 60.0);
        }
    }

    #[test]
    fn bridges_and_pendulums_hang_as_they_were_built() {
        // Built, they settle (a centimetre or so) and sleep; woken, the bridge sags a little
        // (as its joints give) and holds, and the balls hang where they were.
        let mut physics = ground();
        let mut b = bridge(Vec3::new(-6.0, 3.0, 0.0), Vec3::new(6.0, 3.0, 0.0), 10, 1.6, 0.12, Stuff::Wood);
        b.add(pendulums(Vec3::new(0.0, 5.0, 8.0), Vec3::X, 5, 0.3, 2.5, Stuff::Steel));
        let bodies = put(&mut physics, &b);
        let at = |physics: &Physics| bodies.iter().map(|h| physics.pose(*h).unwrap().0).collect::<Vec<_>>();
        run(&mut physics, 2.0);
        let most = at(&physics).iter().zip(&b.pieces).map(|(now, p)| now.distance(p.pos)).fold(0.0, f32::max);
        assert!(most < 0.03 && physics.world.islands.num_active_bodies() == 0, "moved {most} m while asleep");
        // (Its middle settles some 0.6 m down by 9 s, with the solver's 4
        // iterations; 0.4 m with 8, 0.25 m with 16.)
        physics.rouse(true);
        run(&mut physics, 9.0);
        let then = at(&physics);
        run(&mut physics, 3.0);
        for (k, ((p, before), now)) in b.pieces.iter().zip(&then).zip(at(&physics)).enumerate() {
            let (most, since) = if k < 10 { (0.8, 0.05) } else { (0.02, 0.02) };
            assert!(now.distance(p.pos) < most && now.distance(*before) < since, "piece {k} from {} to {before} and {now}", p.pos);
        }
    }
}
