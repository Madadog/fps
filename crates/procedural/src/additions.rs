//! Pieces to add to a world once it's made (the game's `edit`, from the
//! spawn menu): a block, a wall, a wall with a doorway or a window in it, a
//! battlement, a floor, a roof, a slope, a flight of stairs, a pillar, an
//! arch, a fence. Each is a [`Plan`]: what it is, what it looks
//! made of, how big, and where the middle of its underside goes, turned
//! about the upright (across is its x, away from whoever put it down its
//! -z, as the props' ramp rises). Built, it's meshes by material and the
//! triangles that make it solid, as the generators' own are: wound to face
//! open space, and closed (no edge without its neighbour), so the physics
//! can smooth over its seams. Stairs are drawn as steps and solid as the
//! slope through the middles of their treads, as the worlds' own stairs
//! are: what walks goes up them as up a ramp. Where up isn't straight up
//! (on a planetoid: [`crate::pull`]), the upright it stands along is the
//! one where it's put ([`Plan::tilt`]): it's built as on the level and
//! turned there.

use std::f32::consts::PI;

use bevy_color::LinearRgba;
use bevy_math::{Quat, Vec2, Vec3};

use crate::build::MeshBuf;
use crate::mesh::{Builder, Mat, Uv, Walls, flat, ngon, scale, srgb};

/// A piece to add to the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Addition {
    Block,
    Wall,
    Doorway,
    Window,
    Battlement,
    Floor,
    Roof,
    Slope,
    Stairs,
    Pillar,
    Arch,
    Fence,
}

impl Addition {
    pub const ALL: [Addition; 12] = [
        Addition::Block,
        Addition::Wall,
        Addition::Doorway,
        Addition::Window,
        Addition::Battlement,
        Addition::Floor,
        Addition::Roof,
        Addition::Slope,
        Addition::Stairs,
        Addition::Pillar,
        Addition::Arch,
        Addition::Fence,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Addition::Block => "Block",
            Addition::Wall => "Wall",
            Addition::Doorway => "Door wall",
            Addition::Window => "Window wall",
            Addition::Battlement => "Battlement",
            Addition::Floor => "Floor",
            Addition::Roof => "Roof",
            Addition::Slope => "Slope",
            Addition::Stairs => "Stairs",
            Addition::Pillar => "Pillar",
            Addition::Arch => "Arch",
            Addition::Fence => "Fence",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Addition::Block => "a solid block of the world, the size below: it stays where it's put",
            Addition::Wall => "a wall across the view, as wide, high and thick as below",
            Addition::Doorway => "a wall across the view with a doorway through its middle, big enough for whoever's big",
            Addition::Window => "a wall across the view with an opening through its middle at the height of your eyes: to see and shoot through, and climb through",
            Addition::Battlement => "a wall across the view with gaps along its top, to shoot from behind",
            Addition::Roof => "a pitched roof, its ridge running across the view: over four walls, as wide and as long as they stand",
            Addition::Floor => "a slab to stand on: a floor, a roof, a ledge on a wall, a deck across a gap (raise it with the lift)",
            Addition::Slope => "a ramp of the world's, rising away from you: walk or drive up it",
            Addition::Stairs => "a flight of stairs rising away from you, solid underneath",
            Addition::Pillar => "a round pillar, as thick as the width below and as tall as the height",
            Addition::Arch => "a wall across the view with an arched way through its middle",
            Addition::Fence => "a fence across the view, posts and two rails: shot and seen through, not walked through",
        }
    }

    /// Whether it's as thick as [`Plan::thick`] says (a wall, a floor),
    /// has a length away of its own (a block, a slope), or neither (a
    /// pillar's as deep as it's wide).
    pub fn has_thickness(self) -> bool {
        self.upright() || self == Addition::Floor
    }

    pub fn has_length(self) -> bool {
        matches!(self, Addition::Block | Addition::Floor | Addition::Roof | Addition::Slope | Addition::Stairs)
    }

    /// Whether it's a wall of one kind or another: across the view, as
    /// thick as [`Plan::thick`] says.
    pub fn upright(self) -> bool {
        matches!(self, Addition::Wall | Addition::Doorway | Addition::Window | Addition::Battlement | Addition::Arch)
    }

    /// Whether, dragged out, it runs from where that began to where it
    /// ended, whichever way that is.
    pub fn runs(self) -> bool {
        self.upright() || self == Addition::Fence
    }

    pub fn has_height(self) -> bool {
        self != Addition::Floor
    }
}

/// What the pieces can look made of (the worlds' own materials), by name,
/// and the colour each is tinted.
pub const MATS: [Mat; 8] = [Mat::Stone, Mat::Brick, Mat::Concrete, Mat::Planks, Mat::Plaster, Mat::Ceramic, Mat::Parquet, Mat::Glass];

pub fn mat_name(mat: Mat) -> &'static str {
    match mat {
        Mat::Stone => "Stone",
        Mat::Brick => "Brick",
        Mat::Concrete => "Concrete",
        Mat::Planks => "Planks",
        Mat::Plaster => "Plaster",
        Mat::Ceramic => "Tiles",
        Mat::Parquet => "Parquet",
        Mat::Glass => "Glass",
        _ => "Plain",
    }
}

/// The colour something built of `mat` is tinted.
pub fn tint(mat: Mat) -> LinearRgba {
    match mat {
        Mat::Stone => srgb(0.68, 0.66, 0.62),
        Mat::Brick => srgb(0.74, 0.62, 0.55),
        Mat::Concrete => srgb(0.6, 0.6, 0.59),
        Mat::Planks => srgb(0.58, 0.43, 0.28),
        Mat::Plaster => srgb(0.94, 0.9, 0.82),
        Mat::Ceramic => srgb(0.78, 0.74, 0.68),
        Mat::Parquet => srgb(0.66, 0.52, 0.38),
        _ => srgb(1.0, 1.0, 1.0),
    }
}

/// A step of the stairs rises about this much (m); they have no more steps
/// than this.
const RISE: f32 = 0.2;
const STEPS: usize = 240;
/// A fence's posts are this far apart at most (m), this thick, and its
/// rails this thick; a pillar and an arch are rounded with this many sides
/// and segments.
const POSTS: f32 = 2.0;
const POST: f32 = 0.12;
const RAIL: f32 = 0.07;
const ROUND: usize = 14;
const ARC: usize = 10;
/// A doorway's this wide and high (m), a window as wide, from this far up
/// to this far up; each less, in a wall that's too small for it to be. A
/// battlement's teeth and the gaps between them are about this wide, and
/// this high.
const DOOR: (f32, f32) = (1.3, 2.3);
const PANE: (f32, f32, f32) = (1.5, 1.0, 2.1);
const TOOTH: (f32, f32) = (0.7, 0.8);

/// A piece to add: which, of what, how big, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub kind: Addition,
    pub mat: Mat,
    /// How wide it is (across), how high, and how long (away), m: of those,
    /// what it has ([`Addition::has_length`]).
    pub size: Vec3,
    /// How thick, if it's a wall, a floor or an arch.
    pub thick: f32,
    /// The middle of its underside, and how it's turned about the upright.
    pub base: Vec3,
    pub yaw: f32,
    /// Which way the upright is, as the axes of something standing there
    /// lie in the world ([`crate::pull::Frame`]: its y up, its yaw about
    /// that): none, on the level.
    pub tilt: Quat,
}

/// A piece built: its meshes, by what they're drawn with, and what's solid
/// of it.
pub struct Built {
    pub meshes: Vec<(Mat, MeshBuf)>,
    pub collision: Vec<[Vec3; 3]>,
}

impl Plan {
    /// Half the box it fills: across, up and along.
    pub fn half(&self) -> Vec3 {
        let (s, t) = (self.size.max(Vec3::splat(0.05)), self.thick.max(0.02));
        let full = match self.kind {
            Addition::Block | Addition::Roof | Addition::Slope | Addition::Stairs => s,
            Addition::Wall | Addition::Doorway | Addition::Window | Addition::Battlement | Addition::Arch => Vec3::new(s.x, s.y, t),
            Addition::Floor => Vec3::new(s.x, t, s.z),
            Addition::Pillar => Vec3::new(s.x, s.y, s.x),
            Addition::Fence => Vec3::new(s.x, s.y, POST),
        };
        full * 0.5
    }

    /// The middle of the box it fills, and how it's turned.
    pub fn middle(&self) -> Vec3 {
        self.base + self.up() * self.half().y
    }

    pub fn rot(&self) -> Quat {
        if self.level() { Quat::from_rotation_y(self.yaw) } else { self.tilt * Quat::from_rotation_y(self.yaw) }
    }

    /// Which way's up for it; and whether that's straight up.
    pub fn up(&self) -> Vec3 {
        if self.level() { Vec3::Y } else { self.tilt * Vec3::Y }
    }

    pub fn level(&self) -> bool {
        self.tilt == Quat::IDENTITY
    }

    /// How many steps the stairs have.
    pub fn steps(&self) -> usize {
        ((self.half().y * 2.0 / RISE).round() as usize).clamp(1, STEPS)
    }

    /// Built where it goes: as on the level, and turned to stand along its
    /// upright there.
    pub fn build(&self) -> Built {
        if self.level() {
            return self.build_level();
        }
        let mut built = Plan { tilt: Quat::IDENTITY, ..*self }.build_level();
        let at = |p: Vec3| self.base + self.tilt * (p - self.base);
        for (_, buf) in &mut built.meshes {
            for p in &mut buf.positions {
                *p = at(Vec3::from_array(*p)).to_array();
            }
            for n in &mut buf.normals {
                *n = (self.tilt * Vec3::from_array(*n)).to_array();
            }
        }
        for t in &mut built.collision {
            *t = t.map(at);
        }
        built
    }

    /// Built where it goes, standing straight up.
    fn build_level(&self) -> Built {
        let mut b = Builder::default();
        let (mat, color, h) = (self.mat, tint(self.mat), self.half());
        let rot = self.rot();
        // A point of it, from across, up from its underside and towards
        // whoever put it down.
        let at = |x: f32, y: f32, z: f32| self.base + rot * Vec3::new(x, y, z);
        let (ax, ay, az) = (rot * Vec3::X * h.x, Vec3::Y * h.y, rot * Vec3::Z * h.z);
        match self.kind {
            Addition::Block | Addition::Wall | Addition::Floor => b.obox(mat, self.middle(), ax, ay, az, color, true),
            Addition::Pillar => {
                let foot = ngon(flat(self.base), h.x, ROUND, -self.yaw);
                let (top, under) = (Some((mat, color)), Some((mat, scale(color, 0.6))));
                b.prism(&foot, self.base.y, self.base.y + 2.0 * h.y, Walls::plain(mat, scale(color, 0.85)), top, under, true);
            }
            Addition::Slope => self.wedge(&mut b, color, true),
            Addition::Doorway => {
                let (a, high) = (self.gap(DOOR.0), DOOR.1.min(2.0 * h.y * 0.85));
                self.grid(&mut b, color, &[-h.x, -a, a, h.x], &[0.0, high, 2.0 * h.y], &|i, j| i != 1 || j != 0);
            }
            Addition::Window => {
                // (In a low wall, the middle of it.)
                let (a, tall) = (self.gap(PANE.0), 2.0 * h.y);
                let (low, high) = if tall > PANE.2 + 0.2 { (PANE.1, PANE.2) } else { (tall * 0.4, tall * 0.85) };
                self.grid(&mut b, color, &[-h.x, -a, a, h.x], &[0.0, low, high, tall], &|i, j| i != 1 || j != 1);
            }
            Addition::Battlement => {
                // A tooth at each end, and gaps and teeth by turns between.
                let n = ((2.0 * h.x / TOOTH.0 - 1.0) / 2.0).round().max(1.0) as usize * 2 + 1;
                let xs: Vec<f32> = (0..=n).map(|k| if k == n { h.x } else { h.x * (2.0 * k as f32 / n as f32 - 1.0) }).collect();
                let tall = 2.0 * h.y;
                self.grid(&mut b, color, &xs, &[0.0, tall - TOOTH.1.min(tall * 0.4), tall], &|i, j| j == 0 || i % 2 == 0);
            }
            Addition::Roof => {
                let (side, under) = (scale(color, 0.85), scale(color, 0.6));
                // Its ridge along the middle, from gable to gable.
                let ridge = |x: f32| at(x, 2.0 * h.y, 0.0);
                for (z, out) in [(h.z, az), (-h.z, -az)] {
                    b.poly(mat, &[at(-h.x, 0.0, z), at(h.x, 0.0, z), ridge(h.x), ridge(-h.x)], out + Vec3::Y * 1e-3, color, Uv::World, true);
                }
                for (x, out) in [(-h.x, -ax), (h.x, ax)] {
                    b.poly(mat, &[at(x, 0.0, h.z), at(x, 0.0, -h.z), ridge(x)], out, side, Uv::World, true);
                }
                b.poly(mat, &[at(-h.x, 0.0, h.z), at(h.x, 0.0, h.z), at(h.x, 0.0, -h.z), at(-h.x, 0.0, -h.z)], Vec3::NEG_Y, under, Uv::World, true);
            }
            Addition::Stairs => {
                let n = self.steps();
                let (rise, tread) = (2.0 * h.y / n as f32, 2.0 * h.z / n as f32);
                let (side, under) = (scale(color, 0.85), scale(color, 0.6));
                for k in 0..n {
                    // From its riser (towards whoever put it down) to the
                    // next one's, its tread on top, half a step up from
                    // the slope's foot (so the slope walked on goes through
                    // the middle of each tread); and under it, down to the
                    // ground, its part of either side.
                    let (z0, z1) = (h.z - k as f32 * tread, h.z - (k + 1) as f32 * tread);
                    let (y0, y1) = ((k as f32 - 0.5).max(0.0) * rise, (k as f32 + 0.5) * rise);
                    b.poly(mat, &[at(-h.x, y0, z0), at(h.x, y0, z0), at(h.x, y1, z0), at(-h.x, y1, z0)], az, side, Uv::World, false);
                    b.poly(mat, &[at(-h.x, y1, z0), at(h.x, y1, z0), at(h.x, y1, z1), at(-h.x, y1, z1)], Vec3::Y, color, Uv::World, false);
                    for (x, out) in [(-h.x, -ax), (h.x, ax)] {
                        b.poly(mat, &[at(x, 0.0, z0), at(x, 0.0, z1), at(x, y1, z1), at(x, y1, z0)], out, side, Uv::World, false);
                    }
                    b.poly(mat, &[at(-h.x, 0.0, z0), at(h.x, 0.0, z0), at(h.x, 0.0, z1), at(-h.x, 0.0, z1)], Vec3::NEG_Y, under, Uv::World, false);
                }
                let top = 2.0 * h.y - 0.5 * rise;
                b.poly(mat, &[at(-h.x, 0.0, -h.z), at(h.x, 0.0, -h.z), at(h.x, top, -h.z), at(-h.x, top, -h.z)], -az, side, Uv::World, false);
                self.wedge(&mut b, color, false);
            }
            Addition::Arch => self.arch(&mut b, color),
            Addition::Fence => {
                // Posts at the ends and evenly between; a rail along the
                // top and one halfway up, between each two posts.
                let (wide, high) = (2.0 * h.x, 2.0 * h.y);
                let bays = ((wide - POST) / POSTS).ceil().max(1.0) as usize;
                let (along, y) = (flat(rot * Vec3::X), self.base.y);
                let step = (wide - POST) / bays as f32;
                for k in 0..=bays {
                    let x = -h.x + POST * 0.5 + k as f32 * step;
                    let p = flat(self.base) + along * x;
                    b.post(mat, p, along, Vec2::splat(POST * 0.5), y, y + high, scale(color, 0.9), true);
                    if k < bays {
                        let mid = p + along * (step * 0.5);
                        for top in [high - 0.02, high * 0.5 + RAIL * 0.5] {
                            b.post(mat, mid, along, Vec2::new((step - POST) * 0.5, RAIL * 0.5), y + top - RAIL, y + top, color, true);
                        }
                    }
                }
            }
        }
        let meshes = Mat::ALL.into_iter().zip(b.bufs).filter(|(_, buf)| !buf.indices.is_empty()).collect();
        Built { meshes, collision: b.collision }
    }

    /// Half how wide a way through it `wide` across is: less, if there'd be
    /// little left of it either side.
    fn gap(&self, wide: f32) -> f32 {
        let h = self.half();
        (wide * 0.5).min(h.x * 0.7)
    }

    /// A wall with parts of it left out: cut up along `xs` (across it) and
    /// `ys` (up it), with those of the cells between that `solid` (which
    /// across, which up) says are there. (Every face ends where the next
    /// begins, all along the same cuts: closed, corner to corner.)
    fn grid(&self, b: &mut Builder, color: LinearRgba, xs: &[f32], ys: &[f32], solid: &dyn Fn(usize, usize) -> bool) {
        let (mat, h, rot) = (self.mat, self.half(), self.rot());
        let at = |x: f32, y: f32, z: f32| self.base + rot * Vec3::new(x, y, z);
        let (ax, az) = (rot * Vec3::X, rot * Vec3::Z);
        let (side, under) = (scale(color, 0.85), scale(color, 0.6));
        let (nx, ny) = (xs.len() - 1, ys.len() - 1);
        // (Beside it, over it and under it there's nothing.)
        let there = |i: usize, j: usize| i < nx && j < ny && solid(i, j);
        for i in 0..nx {
            for j in 0..ny {
                if !there(i, j) {
                    continue;
                }
                let (x0, x1, y0, y1) = (xs[i], xs[i + 1], ys[j], ys[j + 1]);
                for (z, out) in [(h.z, az), (-h.z, -az)] {
                    b.poly(mat, &[at(x0, y0, z), at(x1, y0, z), at(x1, y1, z), at(x0, y1, z)], out, color, Uv::World, true);
                }
                for (x, out, beside) in [(x0, -ax, i.checked_sub(1)), (x1, ax, Some(i + 1))] {
                    if !beside.is_some_and(|i| there(i, j)) {
                        b.poly(mat, &[at(x, y0, h.z), at(x, y0, -h.z), at(x, y1, -h.z), at(x, y1, h.z)], out, side, Uv::World, true);
                    }
                }
                for (y, out, shade, beside) in [(y0, Vec3::NEG_Y, under, j.checked_sub(1)), (y1, Vec3::Y, color, Some(j + 1))] {
                    if !beside.is_some_and(|j| there(i, j)) {
                        b.poly(mat, &[at(x0, y, h.z), at(x1, y, h.z), at(x1, y, -h.z), at(x0, y, -h.z)], out, shade, Uv::World, true);
                    }
                }
            }
        }
    }

    /// A ramp filling its box, from nothing at the near end to its full
    /// height at the far end: drawn and solid, or (for the stairs, drawn
    /// as steps) solid only.
    fn wedge(&self, b: &mut Builder, color: LinearRgba, drawn: bool) {
        let (mat, h, rot) = (self.mat, self.half(), self.rot());
        let at = |x: f32, y: f32, z: f32| self.base + rot * Vec3::new(x, y, z);
        let (ax, az) = (rot * Vec3::X, rot * Vec3::Z);
        let (side, under) = (scale(color, 0.85), scale(color, 0.6));
        let (n0, n1, f0, f1) = (at(-h.x, 0.0, h.z), at(h.x, 0.0, h.z), at(-h.x, 0.0, -h.z), at(h.x, 0.0, -h.z));
        let (t0, t1) = (at(-h.x, 2.0 * h.y, -h.z), at(h.x, 2.0 * h.y, -h.z));
        let faces: [(&[Vec3], Vec3, LinearRgba); 5] =
            [(&[n0, n1, t1, t0], Vec3::Y, color), (&[f0, f1, t1, t0], -az, side), (&[n0, n1, f1, f0], Vec3::NEG_Y, under), (&[n0, f0, t0], -ax, side), (&[n1, f1, t1], ax, side)];
        for (pts, want, color) in faces {
            match drawn {
                true => b.poly(mat, pts, want, color, Uv::World, true),
                false => b.collide(pts, want),
            }
        }
    }

    /// A wall with an arched way through the middle of it: piers either
    /// side, the wall over the arch, and the way's own sides and soffit.
    fn arch(&self, b: &mut Builder, color: LinearRgba) {
        let (mat, h, rot) = (self.mat, self.half(), self.rot());
        let (wide, high) = (2.0 * h.x, 2.0 * h.y);
        let at = |x: f32, y: f32, z: f32| self.base + rot * Vec3::new(x, y, z);
        let (ax, az) = (rot * Vec3::X, rot * Vec3::Z);
        let (side, under) = (scale(color, 0.85), scale(color, 0.6));
        // The way through: half as wide as this, its crown this high, its
        // sides straight up to where the arch springs from (a half round,
        // or flatter if the wall's too low for one).
        let a = (wide * 0.3).min(h.x - 0.1).max(0.05);
        let crown = (high - (high * 0.15).max(0.2)).max(high * 0.5);
        let round = a.min(crown * 0.5);
        let spring = crown - round;
        let arc: Vec<(f32, f32)> = (0..=ARC).map(|k| k as f32 / ARC as f32 * PI).map(|t| (a * t.cos(), spring + round * t.sin())).collect();
        // (The ends of the arc exactly on the piers' edges.)
        let arc: Vec<(f32, f32)> = arc.iter().enumerate().map(|(k, &(x, y))| if k == 0 { (a, spring) } else if k == ARC { (-a, spring) } else { (x, y) }).collect();
        for (z, out) in [(h.z, az), (-h.z, -az)] {
            // Each pier in two, below where the arch springs from and
            // above; and the wall over each stretch of the arch.
            for (x0, x1) in [(-h.x, -a), (a, h.x)] {
                b.poly(mat, &[at(x0, 0.0, z), at(x1, 0.0, z), at(x1, spring, z), at(x0, spring, z)], out, side, Uv::World, true);
                b.poly(mat, &[at(x0, spring, z), at(x1, spring, z), at(x1, high, z), at(x0, high, z)], out, side, Uv::World, true);
            }
            for w in arc.windows(2) {
                let ((x0, y0), (x1, y1)) = (w[0], w[1]);
                b.poly(mat, &[at(x0, y0, z), at(x1, y1, z), at(x1, high, z), at(x0, high, z)], out, side, Uv::World, true);
            }
        }
        // The top, in the same stretches; the piers' undersides, and their
        // outer ends.
        let mut xs: Vec<f32> = vec![h.x];
        xs.extend(arc.iter().map(|p| p.0));
        xs.push(-h.x);
        for w in xs.windows(2) {
            b.poly(mat, &[at(w[0], high, h.z), at(w[1], high, h.z), at(w[1], high, -h.z), at(w[0], high, -h.z)], Vec3::Y, color, Uv::World, true);
        }
        for (x0, x1) in [(-h.x, -a), (a, h.x)] {
            b.poly(mat, &[at(x0, 0.0, h.z), at(x1, 0.0, h.z), at(x1, 0.0, -h.z), at(x0, 0.0, -h.z)], Vec3::NEG_Y, under, Uv::World, true);
        }
        for (x, out) in [(-h.x, -ax), (h.x, ax)] {
            b.poly(mat, &[at(x, 0.0, h.z), at(x, 0.0, -h.z), at(x, spring, -h.z), at(x, spring, h.z)], out, side, Uv::World, true);
            b.poly(mat, &[at(x, spring, h.z), at(x, spring, -h.z), at(x, high, -h.z), at(x, high, h.z)], out, side, Uv::World, true);
        }
        // The way through: its sides, and the arch's underside.
        for (x, out) in [(-a, ax), (a, -ax)] {
            b.poly(mat, &[at(x, 0.0, h.z), at(x, 0.0, -h.z), at(x, spring, -h.z), at(x, spring, h.z)], out, side, Uv::World, true);
        }
        for w in arc.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let down = at(0.0, spring, 0.0) - at((x0 + x1) * 0.5, (y0 + y1) * 0.5, 0.0);
            b.poly(mat, &[at(x0, y0, h.z), at(x1, y1, h.z), at(x1, y1, -h.z), at(x0, y0, -h.z)], down, under, Uv::World, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn plan(kind: Addition, size: Vec3, thick: f32, yaw: f32) -> Plan {
        Plan { kind, mat: Mat::Stone, size, thick, base: Vec3::new(3.0, 1.5, -2.0), yaw, tilt: Quat::IDENTITY }
    }

    #[test]
    fn a_piece_put_up_where_up_is_another_way_stands_along_it() {
        // On the side of a planetoid, under it, on a slant: each piece is
        // just as it would be on the level, turned about the middle of its
        // underside to stand along the upright there; its box too.
        let ups = [Vec3::X, Vec3::NEG_Y, Vec3::new(0.3, -0.5, 0.8).normalize()];
        for kind in Addition::ALL {
            for up in ups {
                let level = plan(kind, Vec3::new(3.0, 2.5, 4.0), 0.4, 0.6);
                let tilt = Quat::from_rotation_arc(Vec3::Y, up);
                let tilted = Plan { tilt, ..level };
                let (a, b) = (level.build(), tilted.build());
                let back: Vec<[Vec3; 3]> = b.collision.iter().map(|t| t.map(|p| level.base + tilt.inverse() * (p - level.base))).collect();
                let key = |t: &[Vec3; 3]| t.map(|v| (v * 1.0e3).round().as_ivec3().to_array());
                assert_eq!(back.iter().map(key).collect::<Vec<_>>(), a.collision.iter().map(key).collect::<Vec<_>>(), "{kind:?} up {up}");
                assert!(tilted.middle().distance(level.base + up * level.half().y) < 1e-5 && (tilted.rot() * Vec3::Y).distance(up) < 1e-5, "{kind:?}");
                assert!(!tilted.level() && level.level() && tilted.up().distance(up) < 1e-6);
                // (Drawn the same, its corners facing as they're turned.)
                for ((_, m), (_, n)) in a.meshes.iter().zip(&b.meshes) {
                    assert!(m.normals.iter().zip(&n.normals).all(|(u, v)| (tilt * Vec3::from_array(*u)).distance(Vec3::from_array(*v)) < 1e-5));
                }
            }
        }
    }

    /// The volume a closed surface of triangles wound outwards holds.
    fn volume(tris: &[[Vec3; 3]]) -> f32 {
        tris.iter().map(|[a, b, c]| a.dot(b.cross(*c)) / 6.0).sum()
    }

    #[test]
    fn every_piece_is_closed_faces_outwards_and_fits_its_box() {
        let sizes = [Vec3::new(4.0, 3.0, 4.0), Vec3::new(0.6, 9.0, 2.0), Vec3::new(12.0, 0.9, 1.2), Vec3::new(2.0, 2.0, 30.0)];
        for kind in Addition::ALL {
            for (size, thick, yaw) in sizes.into_iter().flat_map(|s| [(s, 0.3, 0.0), (s, 1.0, 0.7), (s, 0.1, -2.4)]) {
                let p = plan(kind, size, thick, yaw);
                let built = p.build();
                let label = format!("{kind:?} {size} {thick} {yaw}");
                // Every edge of a triangle is another's, the other way
                // along (by where its ends are, to a tenth of a millimetre).
                let key = |v: Vec3| (v * 1.0e4).round().as_ivec3().to_array();
                let mut edges: HashMap<([i32; 3], [i32; 3]), i32> = HashMap::new();
                for t in &built.collision {
                    assert!((t[1] - t[0]).cross(t[2] - t[0]).length() > 1e-7, "{label}: a sliver {t:?}");
                    for k in 0..3 {
                        let (a, b) = (key(t[k]), key(t[(k + 1) % 3]));
                        *edges.entry((a, b)).or_default() += 1;
                        *edges.entry((b, a)).or_default() -= 1;
                    }
                }
                let open = edges.values().filter(|n| **n != 0).count();
                assert_eq!(open, 0, "{label}: {open} edges without their neighbour");
                // In its box, and filling a fair share of it (all of it, a
                // block; half, a slope).
                let (half, middle, inv) = (p.half(), p.middle(), p.rot().inverse());
                for v in built.collision.iter().flatten() {
                    let l = (inv * (*v - middle)).abs();
                    assert!(l.cmple(half + Vec3::splat(1e-3)).all(), "{label}: {v} is outside its box");
                }
                let (holds, full) = (volume(&built.collision), half.x * half.y * half.z * 8.0);
                let share = match kind {
                    Addition::Block | Addition::Wall | Addition::Floor => (0.999, 1.001),
                    Addition::Slope | Addition::Stairs | Addition::Roof => (0.499, 0.501),
                    Addition::Doorway | Addition::Window | Addition::Battlement => (0.35, 0.98),
                    Addition::Pillar => (0.7, 0.79),
                    Addition::Arch => (0.3, 0.95),
                    Addition::Fence => (0.01, 1.0),
                };
                assert!(holds > full * share.0 && holds < full * share.1, "{label}: holds {holds} of {full}");
                // Drawn as it's solid, as many triangles (all but the
                // stairs, drawn as steps and solid as a slope).
                let drawn: usize = built.meshes.iter().map(|(_, m)| m.indices.len() / 3).sum();
                assert_eq!(drawn == built.collision.len(), kind != Addition::Stairs, "{label}");
                assert!(built.meshes.iter().all(|(m, _)| *m == Mat::Stone));
                for (_, m) in &built.meshes {
                    let n = m.positions.len();
                    assert!(m.normals.len() == n && m.uvs.len() == n && m.colors.len() == n && m.indices.iter().all(|i| (*i as usize) < n));
                }
            }
        }
    }

    #[test]
    fn stairs_climb_away_in_even_steps_and_a_slope_rises_away() {
        // Three metres up over four along: fifteen steps of 20 cm, drawn
        // with the top of each a tread, the first half a step up at the
        // near end (+z, unturned), the last half a step short of the top.
        let p = plan(Addition::Stairs, Vec3::new(2.0, 3.0, 4.0), 0.3, 0.0);
        assert_eq!(p.steps(), 15);
        let built = p.build();
        let drawn: Vec<[Vec3; 3]> = built.meshes.iter().flat_map(|(_, m)| m.indices.as_chunks::<3>().0.iter().map(|t| t.map(|i| Vec3::from_array(m.positions[i as usize])))).collect();
        let treads: Vec<&[Vec3; 3]> = drawn.iter().filter(|t| (t[1] - t[0]).cross(t[2] - t[0]).normalize().y > 0.99).collect();
        assert_eq!(treads.len(), 30);
        let top_at = |z: f32| treads.iter().filter(|t| t.iter().all(|v| (v.z - p.base.z - z).abs() < 4.0 / 15.0 + 1e-3)).map(|t| t[0].y - p.base.y).fold(0.0, f32::max);
        assert!((top_at(2.0 - 2.0 / 15.0) - 0.1).abs() < 1e-3 && (top_at(-2.0 + 2.0 / 15.0) - 2.9).abs() < 1e-3);
        // Solid, they're the slope through the middle of each tread: over
        // the middle of the 8th, as high as it is.
        let mut solid = crate::collision::CollisionWorld::new(built.collision.clone(), 1.0);
        let over = p.base + Vec3::new(0.3, 9.0, 2.0 - 7.5 * 4.0 / 15.0);
        let (t, n) = solid.raycast_static(over, over - Vec3::Y * 9.0).unwrap();
        assert!((9.0 - 9.0 * t - 1.5).abs() < 1e-3 && n.y > 0.7 && n.z > 0.5, "{} {n}", 9.0 - 9.0 * t);
        // A slope's top goes from the ground at the near end to its height
        // at the far end; turned a quarter, the far end's along -x.
        let slope = plan(Addition::Slope, Vec3::new(2.0, 1.0, 4.0), 0.3, std::f32::consts::FRAC_PI_2).build();
        let highest = slope.collision.iter().flatten().copied().reduce(|a, b| if a.y > b.y { a } else { b }).unwrap();
        assert!((highest.y - 2.5).abs() < 1e-4 && (highest.x - (3.0 - 2.0)).abs() < 1e-3, "{highest}");
        // A doorway's there to be walked through, a window to be seen
        // through; a battlement has a gap beside each tooth.
        let see = |kind: Addition, x: f32, y: f32| {
            let p = plan(kind, Vec3::new(4.2, 3.0, 1.0), 0.4, 0.0);
            let mut world = crate::collision::CollisionWorld::new(p.build().collision, 1.0);
            world.clear(p.base + Vec3::new(x, y, 2.0), p.base + Vec3::new(x, y, -2.0))
        };
        for (kind, x, y, open) in [
            (Addition::Doorway, 0.0, 0.05, true),
            (Addition::Doorway, 0.6, 2.2, true),
            (Addition::Doorway, 0.0, 2.6, false),
            (Addition::Doorway, 1.0, 1.0, false),
            (Addition::Window, 0.0, 1.6, true),
            (Addition::Window, 0.0, 0.8, false),
            (Addition::Battlement, 0.0, 2.6, true),
            (Addition::Battlement, 0.6, 2.6, false),
            (Addition::Battlement, 0.0, 1.9, false),
            (Addition::Battlement, 2.0, 2.9, false),
        ] {
            assert_eq!(see(kind, x, y), open, "{kind:?} {x} across, {y} up");
        }
        // An arch has a way through its middle, and none through a pier.
        let arch = plan(Addition::Arch, Vec3::new(4.0, 3.0, 1.0), 0.4, 0.0);
        let mut world = crate::collision::CollisionWorld::new(arch.build().collision, 1.0);
        let through = |world: &mut crate::collision::CollisionWorld, x: f32, y: f32| world.clear(arch.base + Vec3::new(x, y, 2.0), arch.base + Vec3::new(x, y, -2.0));
        assert!(through(&mut world, 0.0, 1.0) && through(&mut world, 1.0, 0.5) && through(&mut world, 0.0, 2.4));
        assert!(!through(&mut world, 1.6, 1.0) && !through(&mut world, 0.0, 2.8) && !through(&mut world, -1.0, 2.5));
    }
}
