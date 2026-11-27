//! Things built of props, ready to be knocked down or set going: towers of
//! blocks, towers and walls laid like brickwork, pyramids, a run of
//! dominoes, a heap to drop, balls hanging from ropes, a bridge of planks on
//! hinges, blocks and balls on a slope. Each is a plain function giving its
//! pieces (and the joints between them, or to the world), built about a
//! point on the ground, for the worlds made to test the physics
//! (the towers and the proving ground) and the spawn menu's "Structures".
//!
//! What's built to stand is put exactly where it rests, each piece on those
//! under it, and asleep, so a field of thousands costs nearly nothing until
//! something touches it; what's dropped is awake from the start.
//!
//! Each is built standing on level ground, y up. Where up is some other way
//! (on the side of a planetoid: [`crate::pull`]), it's built so and then
//! stood up in the frame of the ground at its base ([`Build::stood`]): every
//! piece where it was and turned as it was, carried round with the frame.
//!
//! Also here: what the props are, as the game simulates them (its
//! `physics`): their shapes ([`Shape`]), what they're made of ([`Stuff`])
//! and how they're joined ([`Joint`]).

use bevy_math::{EulerRot, Mat3, Quat, Vec2, Vec3};

use crate::collision::Form;
use crate::maze::Rng;
use crate::pull::Frame;

/// What a prop is shaped like (m; centred on its middle, upright along y).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// Width, height and depth.
    Box(Vec3),
    /// Radius.
    Ball(f32),
    /// Radius and the length of its straight middle.
    Capsule(f32, f32),
    /// Radius and height.
    Cylinder(f32, f32),
    /// Radius of the base and height (the point up).
    Cone(f32, f32),
    /// A ramp, so wide, high and long: rising from nothing at its near end
    /// (+z) to its full height at the far end.
    Wedge(Vec3),
}

impl Shape {
    /// As the collision tests see it: what it is, and half its size each
    /// way (its bounding box).
    pub fn form(&self) -> (Form, Vec3) {
        match *self {
            Shape::Box(size) => (Form::Cuboid, size * 0.5),
            Shape::Ball(r) => (Form::Ball(r), Vec3::splat(r)),
            Shape::Capsule(r, len) => (Form::Capsule { half: len * 0.5, radius: r }, Vec3::new(r, len * 0.5 + r, r)),
            Shape::Cylinder(r, h) => (Form::Cylinder { half: h * 0.5, radius: r }, Vec3::new(r, h * 0.5, r)),
            Shape::Cone(r, h) => (Form::Cone { half: h * 0.5, radius: r }, Vec3::new(r, h * 0.5, r)),
            Shape::Wedge(size) => (Form::Wedge, size * 0.5),
        }
    }

    /// Its biggest size across (m).
    pub fn size(&self) -> f32 {
        self.form().1.max_element() * 2.0
    }

    pub fn volume(&self) -> f32 {
        use std::f32::consts::PI;
        match *self {
            Shape::Box(s) => s.x * s.y * s.z,
            Shape::Ball(r) => 4.0 / 3.0 * PI * r * r * r,
            Shape::Capsule(r, len) => PI * r * r * len + 4.0 / 3.0 * PI * r * r * r,
            Shape::Cylinder(r, h) => PI * r * r * h,
            Shape::Cone(r, h) => PI * r * r * h / 3.0,
            Shape::Wedge(s) => s.x * s.y * s.z * 0.5,
        }
    }
}

/// What a prop is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Stuff {
    /// A light wooden crate (hollow): 1 m across weighs 30 kg.
    #[default]
    Crate,
    Wood,
    Stone,
    Steel,
    Rubber,
    Ice,
    Foam,
}

impl Stuff {
    pub const ALL: [Stuff; 7] = [Stuff::Crate, Stuff::Wood, Stuff::Stone, Stuff::Steel, Stuff::Rubber, Stuff::Ice, Stuff::Foam];

    pub fn name(self) -> &'static str {
        match self {
            Stuff::Crate => "Crate",
            Stuff::Wood => "Wood",
            Stuff::Stone => "Stone",
            Stuff::Steel => "Steel",
            Stuff::Rubber => "Rubber",
            Stuff::Ice => "Ice",
            Stuff::Foam => "Foam",
        }
    }

    /// How heavy (kg/m³), how much it grips (friction) and bounces.
    pub fn density(self) -> f32 {
        match self {
            Stuff::Crate => 30.0,
            Stuff::Wood => 600.0,
            Stuff::Stone => 2400.0,
            Stuff::Steel => 7800.0,
            Stuff::Rubber => 1100.0,
            Stuff::Ice => 900.0,
            Stuff::Foam => 40.0,
        }
    }

    pub fn friction(self) -> f32 {
        match self {
            Stuff::Crate | Stuff::Wood => 0.6,
            Stuff::Stone => 0.7,
            Stuff::Steel => 0.4,
            Stuff::Rubber => 1.1,
            Stuff::Ice => 0.02,
            Stuff::Foam => 0.8,
        }
    }

    pub fn bounce(self) -> f32 {
        match self {
            Stuff::Rubber => 0.85,
            Stuff::Foam => 0.3,
            Stuff::Steel => 0.2,
            Stuff::Ice => 0.05,
            _ => 0.15,
        }
    }

    /// How much it takes to break, for each metre of its size (the cube
    /// root of its volume); none: it doesn't break.
    pub fn strength(self) -> Option<f32> {
        match self {
            Stuff::Crate => Some(120.0),
            Stuff::Wood => Some(160.0),
            Stuff::Ice => Some(80.0),
            Stuff::Foam => Some(50.0),
            Stuff::Stone | Stuff::Steel | Stuff::Rubber => None,
        }
    }
}

/// Ways of holding props together, or to the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joint {
    /// Stuck together as they are.
    Weld,
    /// Turning about the axis out of the second surface, the first thing
    /// put face to face against it (an axle, a door's hinge).
    Hinge,
    /// A hinge with a motor turning it.
    Motor,
    /// Turning every way about the point where they meet.
    Ball,
    /// Sliding in and out along the axis out of the second surface, and no
    /// other way.
    Slider,
    /// No further apart than they are now.
    Rope,
    /// Pulled back to how far apart they are now, springily.
    Spring,
}

impl Joint {
    pub const ALL: [Joint; 7] = [Joint::Weld, Joint::Hinge, Joint::Motor, Joint::Ball, Joint::Slider, Joint::Rope, Joint::Spring];

    pub fn name(self) -> &'static str {
        match self {
            Joint::Weld => "Weld",
            Joint::Hinge => "Hinge",
            Joint::Motor => "Motor",
            Joint::Ball => "Ball joint",
            Joint::Slider => "Slider",
            Joint::Rope => "Rope",
            Joint::Spring => "Spring",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Joint::Weld => "sticks the two together just as they are",
            Joint::Hinge => "the first turns against the second about the axis out of its surface (wheels, doors)",
            Joint::Motor => "a hinge that turns by itself, at the motor speed",
            Joint::Ball => "the first is put against the second, and turns any way about where they meet",
            Joint::Slider => "slides along the axis out of the second surface, and no other way",
            Joint::Rope => "a rope from one point to the other: no further apart than now",
            Joint::Spring => "a spring from one point to the other, pulling back to how far apart they are now",
        }
    }

    /// Puts the first thing against the second (rather than keeping it
    /// where it is).
    pub fn snaps(self) -> bool {
        matches!(self, Joint::Hinge | Joint::Motor | Joint::Ball)
    }
}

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
/// world), as the game's `Physics::join` takes them.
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

    /// Built about `at` on level ground (y up), stood up in `frame` there
    /// instead: each piece, and each joint's ends, carried round `at` with
    /// the frame ([`carried`]), so it stands on ground whose up is the
    /// frame's as it would on the level. In a level frame, just as it was.
    pub fn stood(mut self, at: Vec3, frame: Frame) -> Build {
        if frame.level() {
            return self;
        }
        for p in &mut self.pieces {
            (p.pos, p.rot) = (carried(frame, at, p.pos), (frame.0 * p.rot).normalize());
        }
        for l in &mut self.links {
            for t in [&mut l.a, &mut l.b] {
                (t.point, t.normal) = (carried(frame, at, t.point), frame.out(t.normal));
            }
        }
        self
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

/// Where `p`, of something built about `at` on level ground, is once it's
/// stood up in `frame` there ([`Build::stood`]): in a level frame, where it
/// was.
pub fn carried(frame: Frame, at: Vec3, p: Vec3) -> Vec3 {
    if frame.level() { p } else { at + frame.out(p - at) }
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
/// `to` (on the world's edges it spans: on the same level, or one above
/// the other, the bridge sloping), each on hinges to the next across the
/// way, and the end ones to the world.
pub fn bridge(from: Vec3, to: Vec3, planks: u32, wide: f32, thick: f32, stuff: Stuff) -> Build {
    bridge_under(from, to, Vec3::Y, planks, wide, thick, stuff)
}

/// [`bridge`], where `up` is up for it: its deck's across that (where up
/// isn't the same at either end, the way between theirs).
pub fn bridge_under(from: Vec3, to: Vec3, up: Vec3, planks: u32, wide: f32, thick: f32, stuff: Stuff) -> Build {
    let mut b = Build::default();
    let span = to - from;
    let (length, along) = (span.length(), span.normalize_or(Vec3::X));
    let across = along.cross(up).normalize_or(Vec3::Z);
    // (Square to the way along: straight up, on the level.)
    let up = across.cross(along);
    let n = planks.max(1);
    let step = length / n as f32;
    // A little apart, so neighbours don't rub at their ends.
    let gap = (step * 0.04).min(0.06);
    let rot = Quat::from_mat3(&Mat3::from_cols(along, up, across));
    for k in 0..n {
        let middle = from + along * (step * (k as f32 + 0.5)) - up * (thick * 0.5);
        b.pieces.push(Piece::new(Shape::Box(Vec3::new(step - gap, thick, wide)), stuff, middle, rot));
    }
    // Hinges between them, and at either end to the world: about the way
    // across, through the middle of each joint.
    for k in 0..=n {
        let point = from + along * (step * k as f32) - up * (thick * 0.5);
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

    #[test]
    fn what_is_built_on_the_level_stands_the_same_in_any_frame() {
        let at = Vec3::new(20.0, 1.0, -3.0);
        let tower = stack(at, 2, 4, 0.5, Stuff::Wood, 0.4);
        // In a level frame, just as it was.
        assert_eq!(tower.clone().stood(at, Frame::LEVEL), tower);
        // On ground whose up is +x (the side of a ball, say): every block
        // upright along it, each course as far out along it as it was up,
        // and every block as far from every other as it was.
        let frame = Frame::upright(Vec3::X);
        let side = tower.clone().stood(at, frame);
        for (k, (was, now)) in tower.pieces.iter().zip(&side.pieces).enumerate() {
            assert!((now.rot * Vec3::Y).distance(Vec3::X) < 1e-5, "{}", now.rot * Vec3::Y);
            assert!(((now.pos - at).x - (was.pos - at).y).abs() < 1e-5 && (now.rot * Vec3::X).distance(frame.out(was.rot * Vec3::X)) < 1e-5);
            for (a, b) in tower.pieces[..k].iter().zip(&side.pieces[..k]) {
                assert!((a.pos.distance(was.pos) - b.pos.distance(now.pos)).abs() < 1e-4);
            }
        }
        assert_eq!((side.pieces.len(), side.pieces.iter().all(|p| p.asleep)), (16, true));
        // Joints go with it: balls hung under something, where up is -z,
        // hang along +z from it, on ropes as long.
        let anchor = Vec3::new(0.0, 0.0, -30.0);
        let hung = pendulums(anchor, Vec3::X, 3, 0.2, 1.0, Stuff::Steel);
        let frame = Frame::upright(Vec3::NEG_Z);
        let under = hung.clone().stood(anchor, frame);
        for (was, now) in hung.links.iter().zip(&under.links) {
            assert!(now.b.point.distance(anchor + frame.out(was.b.point - anchor)) < 1e-5 && (now.b.point.z - anchor.z).abs() < 1e-5);
            assert!(now.a.normal.distance(Vec3::NEG_Z) < 1e-5 && now.b.normal.distance(Vec3::Z) < 1e-5, "{} {}", now.a.normal, now.b.normal);
            assert!((now.a.point.distance(now.b.point) - was.a.point.distance(was.b.point)).abs() < 1e-5);
        }
        assert!(under.pieces.iter().all(|p| p.pos.z > anchor.z + 1.0));
        // A bridge's deck faces the up it's given (straight up, as ever,
        // unless it's given another).
        let deck = bridge_under(Vec3::ZERO, Vec3::new(0.0, 0.0, -10.0), Vec3::X, 10, 1.0, 0.1, Stuff::Wood);
        assert!(deck.pieces.iter().all(|p| (p.rot * Vec3::Y).distance(Vec3::X) < 1e-5 && (p.rot * Vec3::X).distance(Vec3::NEG_Z) < 1e-5));
        let (from, to) = (Vec3::ZERO, Vec3::new(4.0, 0.5, 0.0));
        assert_eq!(bridge(from, to, 8, 1.0, 0.1, Stuff::Wood), bridge_under(from, to, Vec3::Y, 8, 1.0, 0.1, Stuff::Wood));
    }
}
