//! Which way is down. In most worlds it's the same everywhere: straight
//! down, -y (a [`Field`] with no masses: [`Field::level`]). In a world of
//! planetoids each [`Mass`] pulls towards its own surface, as hard as the
//! ground does anywhere else, however big it is: whatever's nearest is
//! down, so a body walks all the way round a ball, round the edges of a
//! block, along a beam on any side of it, and over the inside of a shell
//! that's round everything.
//!
//! A mass is a [`Core`] (a box, a drum, a ring; or a sheet: part of a
//! sphere, part of a tube) and how far out from it its surface is, so its
//! edges are round and down turns smoothly going over them. Its surface as
//! it's drawn may be bumpy ground over that: the pull is to the smooth
//! one. One that's [`Mass::hollow`] is stood in, not on: its surface faces
//! its core.
//!
//! Where two surfaces are about as near (in the corner where a beam meets
//! a ball, between two close together) their pulls are mixed, each counting
//! by how near it is ([`Field::at`]): down turns from one to the other
//! over a little way rather than all at once, and right between two that
//! pull opposite ways there's next to none ([`Pull::strength`]).
//!
//! A body that stands (the player, a creature) keeps a [`Frame`]: its own
//! axes, y up, as they lie in the world. Everything about it that was "in
//! the world's axes, y up" (its heading, the way it looks, what counts as
//! ground under it, how fast it's falling) is in its frame's instead, and
//! the frame follows the field as it goes ([`Frame::follow`]): carried
//! along with it, never turned about its own up, so going round a ball it
//! keeps facing the way it faced. In a level world every frame stays
//! [`Frame::LEVEL`] exactly, and nothing's changed by it.

use bevy_math::{EulerRot, Quat, Vec2, Vec3, Vec3Swizzles};

use crate::body::GRAVITY;

/// How near a surface something's taken to be at the least (m), mixing the
/// pulls of several: right on one, the others still count for a little.
const SOFT: f32 = 0.3;
/// Each mass counts by how near its surface is, to the power of minus this.
const SHARP: i32 = 4;

/// What a mass's surface is laid round, in the mass's own axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Core {
    /// A box about its middle, `half` its size each way. With one of them
    /// nothing it's a slab, with two a line (a pill's core), with all three
    /// a point (a ball's).
    Box { half: Vec3 },
    /// A drum about its y axis, `radius` round and `half` its height.
    Drum { radius: f32, half: f32 },
    /// A circle about its y axis (the middle of a ring's tube).
    Ring { radius: f32 },
    /// A sheet: as much of a sphere of `radius` about its middle as lies
    /// within `angle` (radians) of straight down (-y) from there. A bowl;
    /// all of it, with π.
    Cap { radius: f32, angle: f32 },
    /// A sheet: as much of a tube of `radius` about its z axis, `half` its
    /// length, as lies within `angle` (radians) round from straight down
    /// (-y). A half-pipe; all the way round, with π.
    Trough { radius: f32, half: f32, angle: f32 },
}

impl Core {
    /// The nearest point of its surface to `p`; which way `p` is from there
    /// (a unit vector: out of it, even with `p` inside it); and how far
    /// (below zero: that deep inside a box or a drum).
    pub fn nearest(self, p: Vec3) -> (Vec3, Vec3, f32) {
        // (From `q` on it to `p` outside it.)
        let outside = |q: Vec3, spare: Vec3| {
            let d = p.distance(q);
            (q, if d > 1e-6 { (p - q) / d } else { spare }, d)
        };
        let round = |v: Vec2| v.try_normalize().unwrap_or(Vec2::X);
        match self {
            Core::Box { half } => {
                let q = p.clamp(-half, half);
                if q != p {
                    return outside(q, Vec3::Y);
                }
                // Inside it (or right on a core with no inside): out by the
                // nearest face.
                let gap = half - p.abs();
                let k = if gap.x <= gap.y && gap.x <= gap.z { 0 } else if gap.y <= gap.z { 1 } else { 2 };
                let mut n = Vec3::ZERO;
                n[k] = if p[k] < 0.0 { -1.0 } else { 1.0 };
                let mut q = p;
                q[k] = half[k] * n[k];
                (q, n, -gap[k])
            }
            Core::Drum { radius, half } => {
                let across = round(p.xz());
                let (rho, out) = (p.xz().length(), Vec3::new(across.x, 0.0, across.y));
                let (dr, dy) = (rho - radius, p.y.abs() - half);
                if dr > 0.0 || dy > 0.0 {
                    return outside(out * rho.min(radius) + Vec3::Y * p.y.clamp(-half, half), Vec3::Y);
                }
                if dr > dy {
                    (out * radius + Vec3::Y * p.y, out, dr)
                } else {
                    let up = if p.y < 0.0 { Vec3::NEG_Y } else { Vec3::Y };
                    (Vec3::new(p.x, half * up.y, p.z), up, dy)
                }
            }
            Core::Ring { radius } => {
                let across = round(p.xz());
                outside(Vec3::new(across.x, 0.0, across.y) * radius, Vec3::Y)
            }
            Core::Cap { radius, angle } => {
                let way = p.try_normalize().unwrap_or(Vec3::NEG_Y);
                if (-way.y).clamp(-1.0, 1.0).acos() <= angle {
                    // (Inside the sphere: towards its middle.)
                    return outside(way * radius, -way);
                }
                let across = round(p.xz());
                outside(Vec3::new(across.x * angle.sin(), -angle.cos(), across.y * angle.sin()) * radius, Vec3::Y)
            }
            Core::Trough { radius, half, angle } => {
                let round_it = if p.xy().length_squared() > 1e-12 { p.x.atan2(-p.y) } else { 0.0 };
                let a = round_it.clamp(-angle, angle);
                outside(Vec3::new(a.sin() * radius, -a.cos() * radius, p.z.clamp(-half, half)), Vec3::Y)
            }
        }
    }

    /// How far out from its middle it reaches.
    pub fn reach(self) -> f32 {
        match self {
            Core::Box { half } => half.length(),
            Core::Drum { radius, half } => radius.hypot(half),
            Core::Ring { radius } => radius,
            Core::Cap { radius, .. } => radius,
            Core::Trough { radius, half, .. } => radius.hypot(half),
        }
    }

    /// A sheet: stood on from either side.
    pub fn sheet(self) -> bool {
        matches!(self, Core::Cap { .. } | Core::Trough { .. })
    }
}

/// Something that pulls towards its surface: a planetoid, a beam between
/// two, the shell round them all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mass {
    /// Where its middle is, and how it's turned.
    pub at: Vec3,
    pub rot: Quat,
    pub core: Core,
    /// How far out from its core its surface is (a sheet's: half as thick
    /// as it is).
    pub radius: f32,
    /// Stood in, not on: its surface faces its core, `radius` out from it
    /// (a hollow ball, a can), and it pulls away from its middle.
    pub hollow: bool,
}

impl Mass {
    /// A ball of `radius` at `at`.
    pub fn ball(at: Vec3, radius: f32) -> Mass {
        Mass { at, rot: Quat::IDENTITY, core: Core::Box { half: Vec3::ZERO }, radius, hollow: false }
    }

    /// How high over its (smooth) surface `p` is (below zero: under it), and
    /// which way up is there: away from the nearest of it.
    pub fn over(&self, p: Vec3) -> (f32, Vec3) {
        let (_, n, d) = self.core.nearest(self.rot.inverse() * (p - self.at));
        let n = self.rot * n;
        if self.hollow { (self.radius - d, -n) } else { (d - self.radius, n) }
    }

    /// The point of its (smooth) surface that `p` is over.
    pub fn under(&self, p: Vec3) -> Vec3 {
        let (h, up) = self.over(p);
        p - up * h
    }

    /// No point of its surface is further than this from its middle.
    pub fn reach(&self) -> f32 {
        self.core.reach() + self.radius
    }
}

/// The pull at a point ([`Field::at`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pull {
    /// Which way up is (a unit vector).
    pub up: Vec3,
    /// How hard it pulls, as a share of [`GRAVITY`]: all of it, but for
    /// between surfaces pulling different ways.
    pub strength: f32,
    /// How high over the nearest surface (m; in a level world, no telling:
    /// infinite), and which of [`Field::masses`] that is.
    pub height: f32,
    pub mass: Option<u32>,
}

impl Pull {
    /// As in a level world: straight down, everywhere.
    pub const LEVEL: Pull = Pull { up: Vec3::Y, strength: 1.0, height: f32::INFINITY, mass: None };

    /// How it speeds up what falls (m/s²).
    pub fn accel(&self) -> Vec3 {
        self.up * (-GRAVITY * self.strength)
    }
}

/// Which way is down everywhere in a world: straight down, or towards the
/// nearest of its masses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Field {
    masses: Vec<Mass>,
}

impl Field {
    pub fn new(masses: Vec<Mass>) -> Field {
        Field { masses }
    }

    /// Down is the same everywhere (-y): as every world was before there
    /// were any with masses. What's only for those can be skipped.
    pub fn level(&self) -> bool {
        self.masses.is_empty()
    }

    pub fn masses(&self) -> &[Mass] {
        &self.masses
    }

    /// The pull at `p`: every mass's, each counting by how near its surface
    /// is (see the top of this file).
    pub fn at(&self, p: Vec3) -> Pull {
        if self.masses.is_empty() {
            return Pull::LEVEL;
        }
        // (Those too far off to count beside the nearest are left out: by
        // how far their middles are, at first.)
        let apart = |m: &Mass| p.distance(m.at) - m.reach();
        let first = (0..self.masses.len()).min_by(|a, b| apart(&self.masses[*a]).total_cmp(&apart(&self.masses[*b]))).unwrap_or(0);
        let (mut nearest, mut least) = (first, f32::INFINITY);
        let (mut sum, mut total) = (Vec3::ZERO, 0.0);
        for k in std::iter::once(first).chain((0..self.masses.len()).filter(|k| *k != first)) {
            let m = &self.masses[k];
            if !m.hollow && !m.core.sheet() && apart(m) > 6.0 * least.max(0.0) + 3.0 {
                continue;
            }
            let (h, up) = m.over(p);
            if h < least {
                (nearest, least) = (k, h);
            }
            let w = (h.max(0.0) + SOFT).powi(-SHARP);
            sum += up * w;
            total += w;
        }
        let pull = sum / total;
        let strength = pull.length();
        let up = if strength > 1e-4 { pull / strength } else { self.masses[nearest].over(p).1 };
        Pull { up, strength: strength.min(1.0), height: least, mass: Some(nearest as u32) }
    }

    /// Which way up is at `p` (a unit vector).
    pub fn up(&self, p: Vec3) -> Vec3 {
        if self.masses.is_empty() { Vec3::Y } else { self.at(p).up }
    }

    /// Which way down is at `p` (a unit vector).
    pub fn down(&self, p: Vec3) -> Vec3 {
        -self.up(p)
    }

    /// How what's at `p` is sped up by it (m/s²): [`GRAVITY`] downwards,
    /// less between surfaces pulling different ways.
    pub fn accel(&self, p: Vec3) -> Vec3 {
        if self.masses.is_empty() { Vec3::NEG_Y * GRAVITY } else { self.at(p).accel() }
    }

    /// How high `p` is over the nearest surface (m; in a level world, no
    /// telling: infinite).
    pub fn height(&self, p: Vec3) -> f32 {
        self.at(p).height
    }

    /// A frame standing upright at `p` (facing any way).
    pub fn frame(&self, p: Vec3) -> Frame {
        Frame::upright(self.up(p))
    }
}

/// The axes of something that stands, as they lie in the world: its own y
/// is up for it, and it faces along its own -z with no heading (yaw 0), as
/// everything does in a level world, where this is [`Frame::LEVEL`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame(pub Quat);

impl Default for Frame {
    fn default() -> Self {
        Frame::LEVEL
    }
}

impl Frame {
    /// As in a level world: its axes are the world's.
    pub const LEVEL: Frame = Frame(Quat::IDENTITY);

    /// Standing with `up` up (facing any way).
    pub fn upright(up: Vec3) -> Frame {
        let mut frame = Frame::LEVEL;
        frame.snap(up);
        frame
    }

    /// Its axes are the world's: nothing's turned by it.
    pub fn level(self) -> bool {
        self.0 == Quat::IDENTITY
    }

    /// Which way up is for it, in the world.
    pub fn up(self) -> Vec3 {
        self.0 * Vec3::Y
    }

    /// A direction (or a speed) of its own, as it lies in the world.
    pub fn out(self, v: Vec3) -> Vec3 {
        self.0 * v
    }

    /// A direction (or a speed) in the world, in its own axes: y is how
    /// much of it is upwards, x and z across the ground.
    pub fn local(self, v: Vec3) -> Vec3 {
        self.0.inverse() * v
    }

    /// How much of `v` is upwards (what `v.y` is in a level world).
    pub fn rise(self, v: Vec3) -> f32 {
        v.dot(self.up())
    }

    /// `v` without what's upwards of it: across the ground (what `v` with
    /// its y nothing is in a level world).
    pub fn flat(self, v: Vec3) -> Vec3 {
        let up = self.up();
        v - up * v.dot(up)
    }

    /// The heading (yaw) that faces along `dir` across the ground.
    pub fn yaw(self, dir: Vec3) -> f32 {
        let d = self.local(dir);
        (-d.x).atan2(-d.z)
    }

    /// The way a heading (yaw) faces, across the ground.
    pub fn facing(self, yaw: f32) -> Vec3 {
        self.0 * Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
    }

    /// How something turned to a heading (yaw) lies in the world: what
    /// `Quat::from_rotation_y(yaw)` is in a level world.
    pub fn turned(self, yaw: f32) -> Quat {
        self.0 * Quat::from_rotation_y(yaw)
    }

    /// The same for a view turned to `yaw` and tipped to `pitch`.
    pub fn look(self, yaw: f32, pitch: f32) -> Quat {
        self.0 * Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0)
    }

    /// Brought round so `up` is up for it, by the shortest way and no
    /// further than `most` (radians) at a time: carried over, not turned
    /// about its own up, so a heading in it faces as nearly as can be the
    /// way it did. Whether it's there.
    pub fn follow(&mut self, up: Vec3, most: f32) -> bool {
        let now = self.up();
        // (By the sine too: the cosine alone can't tell a small angle.)
        let angle = now.cross(up).length().atan2(now.dot(up));
        if angle.is_nan() || angle <= 1e-7 {
            return true;
        }
        let (cross, dot) = (now.cross(up), now.dot(up));
        let by = if angle <= most && dot > -0.999 {
            // (The turn from the one to the other, however small.)
            Quat::from_xyzw(cross.x, cross.y, cross.z, 1.0 + dot).normalize()
        } else {
            // (Straight over, with up the other way: by any way round.)
            let axis = cross.try_normalize().unwrap_or_else(|| now.any_orthonormal_vector());
            Quat::from_axis_angle(axis, angle.min(most))
        };
        self.0 = (by * self.0).normalize();
        angle <= most
    }

    /// [`Frame::follow`], all the way at once.
    pub fn snap(&mut self, up: Vec3) {
        self.follow(up, f32::INFINITY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, PI};

    fn cores() -> Vec<Core> {
        vec![
            Core::Box { half: Vec3::ZERO },
            Core::Box { half: Vec3::new(0.0, 6.0, 0.0) },
            Core::Box { half: Vec3::new(4.0, 2.0, 7.0) },
            Core::Drum { radius: 5.0, half: 3.0 },
            Core::Drum { radius: 5.0, half: 0.0 },
            Core::Ring { radius: 9.0 },
            Core::Cap { radius: 30.0, angle: 1.1 },
            Core::Cap { radius: 30.0, angle: PI },
            Core::Trough { radius: 20.0, half: 25.0, angle: FRAC_PI_2 },
            Core::Trough { radius: 20.0, half: 25.0, angle: PI },
        ]
    }

    fn points(n: usize, reach: f32) -> Vec<Vec3> {
        let mut rng = crate::maze::Rng::new(11);
        let mut r = |lo: f32, hi: f32| lo + (hi - lo) * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        (0..n).map(|_| Vec3::new(r(-reach, reach), r(-reach, reach), r(-reach, reach))).collect()
    }

    #[test]
    fn the_nearest_point_of_a_core_is_on_it_and_no_other_is_nearer() {
        for core in cores() {
            // Points of each core's surface, to try against.
            let on: Vec<Vec3> = points(4000, 40.0).into_iter().map(|p| core.nearest(p).0).collect();
            for p in points(300, 45.0) {
                let (q, n, d) = core.nearest(p);
                assert!((n.length() - 1.0).abs() < 1e-4 && q.is_finite(), "{core:?} at {p}: {q} {n}");
                // On it: the nearest point to a point of it is itself.
                assert!(core.nearest(q).2.abs() < 1e-3, "{core:?} at {p}: {q} isn't on it");
                assert!((p.distance(q) - d.abs()).abs() < 1e-3, "{core:?} at {p}: {d} from {q}");
                if d > 1e-3 {
                    assert!(((p - q) / d).distance(n) < 1e-3, "{core:?} at {p}");
                }
                for other in &on {
                    assert!(p.distance(*other) > d.abs() - 1e-3, "{core:?} at {p}: {other} is nearer than {q}");
                }
            }
        }
    }

    #[test]
    fn up_is_out_of_a_ball_and_inwards_in_a_hollow_one() {
        let ball = Mass::ball(Vec3::new(3.0, -2.0, 5.0), 10.0);
        let hollow = Mass { hollow: true, radius: 60.0, ..ball };
        for p in points(200, 30.0) {
            let out = (p - ball.at).normalize();
            let (h, up) = ball.over(p);
            assert!((h - (p.distance(ball.at) - 10.0)).abs() < 1e-3 && up.distance(out) < 1e-3, "{p}: {h} {up}");
            assert!(ball.under(p).distance(ball.at + out * 10.0) < 1e-3);
            let (h, up) = hollow.over(p);
            assert!((h - (60.0 - p.distance(ball.at))).abs() < 1e-3 && up.distance(-out) < 1e-3, "{p}: {h} {up}");
        }
        // Round a block's edge, up turns from one face's to the next.
        let block = Mass { core: Core::Box { half: Vec3::splat(5.0) }, radius: 1.0, ..Mass::ball(Vec3::ZERO, 1.0) };
        assert_eq!(block.over(Vec3::new(2.0, 8.0, -3.0)), (2.0, Vec3::Y));
        let (h, up) = block.over(Vec3::new(7.0, 7.0, 0.0));
        assert!((h - (8.0f32.sqrt() - 1.0)).abs() < 1e-4 && up.distance(Vec3::new(1.0, 1.0, 0.0).normalize()) < 1e-4);
        // In a can, the wall's down by the wall and the end by the end.
        let can = Mass { core: Core::Drum { radius: 18.0, half: 28.0 }, radius: 2.0, hollow: true, ..Mass::ball(Vec3::ZERO, 1.0) };
        assert_eq!(can.over(Vec3::new(15.0, 0.0, 0.0)), (5.0, Vec3::NEG_X));
        assert_eq!(can.over(Vec3::new(1.0, -27.0, 0.0)), (3.0, Vec3::Y));
    }

    #[test]
    fn a_level_field_pulls_straight_down() {
        let field = Field::default();
        assert!(field.level());
        for p in points(20, 500.0) {
            assert_eq!((field.up(p), field.accel(p)), (Vec3::Y, Vec3::NEG_Y * GRAVITY));
            assert_eq!(field.at(p), Pull::LEVEL);
        }
        // And a frame following it stays the world's own, exactly.
        let mut frame = Frame::default();
        assert!(frame.follow(field.up(Vec3::ONE), 0.01) && frame.level() && frame == Frame::LEVEL);
        let v = Vec3::new(0.3, -7.0, 2.5);
        assert_eq!((frame.out(v), frame.local(v), frame.flat(v), frame.rise(v)), (v, v, Vec3::new(0.3, 0.0, 2.5), -7.0));
        assert_eq!(frame.turned(0.7), Quat::from_rotation_y(0.7));
        assert_eq!(frame.look(0.7, -0.2), Quat::from_euler(EulerRot::YXZ, 0.7, -0.2, 0.0));
        assert!((frame.yaw(frame.facing(1.3)) - 1.3).abs() < 1e-6);
    }

    #[test]
    fn each_mass_pulls_to_itself_and_between_two_the_pulls_are_mixed() {
        let (a, b) = (Mass::ball(Vec3::ZERO, 10.0), Mass::ball(Vec3::new(24.0, 0.0, 0.0), 10.0));
        let far = Mass::ball(Vec3::new(0.0, 400.0, 0.0), 30.0);
        let field = Field::new(vec![a, b, far]);
        // Stood anywhere on one: its own up, all of its pull.
        for p in points(200, 1.0) {
            let Some(out) = p.try_normalize() else { continue };
            if out.x > 0.6 {
                continue;
            }
            let pull = field.at(out * 10.9);
            assert!(pull.up.distance(out) < 0.03 && pull.strength > 0.95 && pull.mass == Some(0), "{out}: {pull:?}");
            assert!((pull.height - 0.9).abs() < 1e-3);
        }
        // Across the gap between two: the one's, next to none, the other's.
        let (near, middle, over) = (field.at(Vec3::new(10.9, 0.0, 0.0)), field.at(Vec3::new(12.0, 0.0, 0.0)), field.at(Vec3::new(13.1, 0.0, 0.0)));
        assert!(near.up.distance(Vec3::X) < 1e-3 && near.strength > 0.5 && near.mass == Some(0), "{near:?}");
        assert!(middle.strength < 0.01, "{middle:?}");
        assert!(over.up.distance(Vec3::NEG_X) < 1e-3 && over.strength > 0.5 && over.mass == Some(1), "{over:?}");
        assert!(field.accel(Vec3::new(0.0, 10.9, 0.0)).distance(Vec3::NEG_Y * GRAVITY) < 0.3);
        // The same with every mass counted, however far off.
        for p in points(300, 40.0) {
            let (mut sum, mut total) = (Vec3::ZERO, 0.0);
            for m in field.masses() {
                let (h, up) = m.over(p);
                let w = (h.max(0.0) + SOFT).powi(-SHARP);
                sum += up * w;
                total += w;
            }
            let pull = field.at(p);
            assert!((sum / total).distance(pull.up * pull.strength) < 2e-3, "{p}: {pull:?}, {}", sum / total);
        }
    }

    #[test]
    fn a_frame_carried_round_a_ball_stays_upright_and_keeps_its_heading() {
        // Walking a quarter of the way round a ball, due "north" in its
        // own frame all the way.
        let field = Field::new(vec![Mass::ball(Vec3::ZERO, 20.0)]);
        let mut at = Vec3::new(0.0, 20.0, 0.0);
        let mut frame = field.frame(at);
        assert!(frame.up().distance(Vec3::Y) < 1e-6);
        for _ in 0..3142 {
            at = (at + frame.facing(0.0) * 0.01).normalize() * 20.0;
            assert!(frame.follow(field.up(at), 0.1));
            assert!(frame.up().distance(field.up(at)) < 1e-4);
        }
        assert!(at.distance(Vec3::new(0.0, 0.0, -20.0)) < 0.1, "{at}");
        assert!(frame.facing(0.0).distance(Vec3::NEG_Y) < 0.01, "{}", frame.facing(0.0));
        // Its right hand is still to its right.
        assert!(frame.out(Vec3::X).distance(Vec3::X) < 0.01);
        assert!((frame.rise(Vec3::NEG_Z) - 1.0).abs() < 1e-3 && frame.flat(Vec3::NEG_Z).length() < 0.02);
        // Turned over all at once, it gets there a little at a time.
        let mut steps = 0;
        while !frame.follow(Vec3::Z, 0.2) {
            steps += 1;
            assert!(steps < 100);
        }
        assert!(steps >= 14 && frame.up().distance(Vec3::Z) < 1e-4, "{steps}");
        assert!(Frame::upright(Vec3::NEG_Y).up().distance(Vec3::NEG_Y) < 1e-5);
    }
}
