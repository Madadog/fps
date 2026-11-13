//! A surf map, as in the old shooters: long ramps in the sky, their faces
//! too steep to stand on, to be slid along by strafing into them (holding
//! the strafe key towards the ramp, looking along it, holds the body up on
//! the face as gravity pulls it down). In a surf world, slopes steeper
//! than about 45° aren't ground, and the keys in the air only ever add a
//! little speed across the way the body's going, never take any away (see
//! [`crate::player`]).
//!
//! The map is in stages, each a run of ramps with gaps between them,
//! ridges sloping down along their length (the first steeply, to get going
//! from a standstill), bending a little from one to the next. Each ramp is
//! a long wedge, two faces meeting at a ridge (or one face against a wall).
//! Each stage starts by walking off the side of a platform onto its first
//! ramp and ends by flying off its last onto the next platform, walled at
//! its far end and on one side to catch whoever comes in fast; the next
//! stage goes off its open side, at right angles, so the map zig-zags down
//! and away. Falling off brings the body back to the last platform stood
//! on. The goal's on the last.

use bevy::color::LinearRgba;
use bevy::math::{Quat, Vec3};

use super::mesh::{Builder, Mat, Uv, scale};
use super::{NavGraph, World, finish, plural};
use crate::maze::Rng;
use crate::player::GRAVITY;

#[derive(Clone, Debug, PartialEq)]
pub struct SurfSettings {
    /// How many stages, and ramps in each.
    pub stages: u32,
    pub ramps: u32,
    /// Each ramp: how long (m), how steep its faces are (degrees), how wide
    /// across its foot (m), how much its ridge falls along it (a share of
    /// its length).
    pub length: f32,
    pub angle: f32,
    pub width: f32,
    pub grade: f32,
    /// From one ramp to the next: the gap (m), and how far it bends
    /// (degrees, at most).
    pub gap: f32,
    pub bend: f32,
    /// Ramps with one face (against a wall), rather than two.
    pub one_sided: bool,
}

impl Default for SurfSettings {
    fn default() -> Self {
        Self { stages: 4, ramps: 3, length: 70.0, angle: 56.0, width: 16.0, grade: 0.1, gap: 7.0, bend: 18.0, one_sided: false }
    }
}

/// Where the start platform is (its top).
const ALTITUDE: f32 = 400.0;
/// Platforms: across (and along, the checkpoints: room to slow down).
const PLATFORM: (f32, f32) = (18.0, 34.0);
const SLAB: f32 = 1.5;
const RAIL: f32 = 4.0;
/// The first ramp of each stage falls this much along its length at least,
/// to get going.
const START_GRADE: f32 = 0.28;

/// One ramp: its ridge from `a` to `b`, `half` across its foot either side,
/// `height` from ridge to foot; which faces it has (left, right).
struct Ramp {
    a: Vec3,
    b: Vec3,
    half: f32,
    height: f32,
    faces: (bool, bool),
}

impl Ramp {
    fn side(&self) -> Vec3 {
        let d = self.b - self.a;
        Vec3::new(-d.z, 0.0, d.x).normalize_or(Vec3::X)
    }

    /// Its faces (to slide on), foot, ends and (one-sided) back wall.
    fn build(&self, b: &mut Builder, color: LinearRgba) {
        let (s, down) = (self.side(), Vec3::Y * self.height);
        let (fa, fb) = (self.a - down, self.b - down);
        let left = |p: Vec3, on: bool| if on { p - s * self.half } else { p };
        let right = |p: Vec3, on: bool| if on { p + s * self.half } else { p };
        let (l, r) = self.faces;
        let corners = [left(fa, l), right(fa, r), right(fb, r), left(fb, l)];
        let ridge = scale(color, 1.15);
        let foot = scale(color, 0.7);
        for (on, sign, (p, q)) in [(l, -1.0, (corners[0], corners[3])), (r, 1.0, (corners[1], corners[2]))] {
            let out = s * sign + Vec3::Y * 0.5;
            if on {
                b.poly_colors(Mat::Plain, &[self.a, self.b, q, p], out, &[ridge, ridge, foot, foot], Uv::World, true);
            } else {
                b.poly(Mat::Plain, &[self.a, self.b, q, p], s * sign, scale(color, 0.5), Uv::World, true);
            }
        }
        b.poly(Mat::Plain, &corners, Vec3::NEG_Y, scale(color, 0.4), Uv::World, true);
        let along = (self.b - self.a).normalize_or(Vec3::NEG_Z);
        b.poly(Mat::Plain, &[self.a, corners[0], corners[1]], -along, scale(color, 0.6), Uv::World, true);
        b.poly(Mat::Plain, &[self.b, corners[3], corners[2]], along, scale(color, 0.6), Uv::World, true);
        // A bright line along the ridge, to aim along.
        let lift = Vec3::Y * 0.03;
        let w = s * 0.12;
        b.poly(Mat::Plain, &[self.a - w + lift, self.a + w + lift, self.b + w + lift, self.b - w + lift], Vec3::Y, LinearRgba::WHITE, Uv::World, false);
    }
}

/// A platform: its top's middle `mid`, along `dir` (horizontal) `long` and
/// across `wide`; walls along its far end (+dir) and its `closed` side
/// (the right, +1, or the left).
fn platform(b: &mut Builder, mid: Vec3, dir: Vec3, (long, wide): (f32, f32), closed: Option<f32>, color: LinearRgba) {
    let side = Vec3::new(-dir.z, 0.0, dir.x);
    b.obox(Mat::Stone, mid - Vec3::Y * (SLAB * 0.5), dir * (long * 0.5), Vec3::Y * (SLAB * 0.5), side * (wide * 0.5), color, true);
    let wall = scale(color, 1.15);
    let up = Vec3::Y * (RAIL * 0.5);
    if let Some(s) = closed {
        b.obox(Mat::Plain, mid + dir * (long * 0.5 - 0.3) + up, dir * 0.3, up, side * (wide * 0.5), wall, true);
        b.obox(Mat::Plain, mid + side * (s * (wide * 0.5 - 0.3)) + up, dir * (long * 0.5), up, side * 0.3, wall, true);
    }
}

pub fn generate(s: &SurfSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x5_0FF);
    let stages = s.stages.clamp(1, 30) as usize;
    let ramps = s.ramps.clamp(1, 12) as usize;
    let length = s.length.clamp(20.0, 300.0);
    let angle = s.angle.clamp(46.0, 80.0).to_radians();
    let half = s.width.clamp(4.0, 60.0) * 0.5;
    let height = half * angle.tan();
    let grade = s.grade.clamp(0.0, 0.6);
    let gap = s.gap.clamp(0.0, 60.0);
    let bend = s.bend.clamp(0.0, 60.0).to_radians();
    let mut b = Builder::default();
    let mut nav = NavGraph::default();
    let stone = super::mesh::srgb(0.62, 0.62, 0.66);

    // The start: a platform, the first stage going off its right side.
    let mut dir = Vec3::NEG_Z;
    let mut mid = Vec3::new(0.0, ALTITUDE, 0.0);
    platform(&mut b, mid, dir, (PLATFORM.0, PLATFORM.0), None, stone);
    let start = nav.add_node(mid);
    let mut prev = start;
    let mut turn = -1.0f32;
    let mut made = 0;
    // (The way the first stage goes, to face at the start.)
    let first = Vec3::new(-dir.z, 0.0, dir.x) * turn;
    for stage in 0..stages {
        // Off the platform's open side, at right angles to the way it went
        // (turning the other way each stage, so the map zig-zags away).
        let side = Vec3::new(-dir.z, 0.0, dir.x) * turn;
        let new_dir = side;
        let edge = mid + side * (PLATFORM.0 * 0.5);
        // The first ramp's ridge a little below the platform and off to
        // one side, starting under it, so walking off the edge (at any
        // pace) drops onto its face.
        let offset = Vec3::new(-new_dir.z, 0.0, new_dir.x) * (half * 0.5);
        let mut a = edge - new_dir * 6.0 + offset - Vec3::Y * (SLAB + 1.5);
        dir = new_dir;
        let hue = stage as f32 / stages.max(1) as f32;
        let color = hue_color(hue);
        // How fast it's going along, by the end of each ramp: what the fall
        // along the ridges gives, less what holding on costs.
        let mut speed2 = 0.0f32;
        let mut via = vec![a];
        let mut b_end = a;
        for r in 0..ramps {
            let g = if r == 0 { grade.max(START_GRADE) } else { grade };
            let end = a + dir * length - Vec3::Y * (g * length);
            let faces = if s.one_sided { if (stage + r) % 2 == 0 { (true, false) } else { (false, true) } } else { (true, true) };
            Ramp { a, b: end, half, height, faces }.build(&mut b, scale(color, 0.92 + 0.08 * (r % 2) as f32));
            made += 1;
            speed2 = (speed2 + 2.0 * GRAVITY * g * length * 0.7).min(45.0 * 45.0);
            via.push(end);
            b_end = end;
            if r + 1 == ramps {
                break;
            }
            // The next one: across the gap, as far down as the flight over
            // it falls and the face is high (so coming off anywhere on the
            // face, the body comes down onto the next one's), bent a little.
            let v = speed2.sqrt().max(8.0);
            let t = gap / v;
            let fall = 0.5 * GRAVITY * t * t + height * 0.85;
            let bent = Quat::from_rotation_y(bend * super::mesh::rand(&mut rng, -1.0, 1.0)) * dir;
            a = end + dir * gap - Vec3::Y * fall;
            dir = bent;
        }
        // The platform it ends on: below where coming off the last ramp
        // would land on its middle, long to slow down on, walled at the far
        // end and on the side away from the next stage.
        let v = speed2.sqrt().max(8.0);
        let reach = gap + PLATFORM.1 * 0.4;
        let t = reach / v;
        let fall = 0.5 * GRAVITY * t * t + height + 2.0;
        mid = b_end + dir * (gap + PLATFORM.1 * 0.5) - Vec3::Y * fall;
        turn = -turn;
        let last = stage + 1 == stages;
        platform(&mut b, mid, dir, (PLATFORM.1, PLATFORM.0), Some(-turn), scale(stone, if last { 1.2 } else { 1.0 }));
        let node = nav.add_node(mid);
        nav.add_edge(prev, node, via);
        prev = node;
    }

    let summary = plural(made, "ramp", "ramps");
    let details = format!(
        "{} · {} · faces at {:.0}°, falling {:.0}% along · start {:.0} m up",
        plural(stages, "stage", "stages"),
        plural(made, "ramp", "ramps"),
        angle.to_degrees(),
        grade * 100.0,
        ALTITUDE,
    );
    let mut w = finish(b, nav, start, Some(prev), summary, details);
    (w.surf, w.facing) = (true, first);
    Ok(w)
}

/// A bright colour round the wheel of hues, `h` of the way round.
fn hue_color(h: f32) -> LinearRgba {
    let c = |k: f32| {
        let x = ((h * 6.0 + k) % 6.0 - 3.0).abs() - 1.0;
        0.25 + 0.6 * x.clamp(0.0, 1.0)
    };
    super::mesh::srgb(c(0.0), c(4.0), c(2.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;
    use crate::player::{MoveInput, Player, step};
    use bevy::math::Vec2;

    #[test]
    fn stages_go_down_and_away_without_overlapping() {
        let s = SurfSettings { stages: 6, ..SurfSettings::default() };
        let w = generate(&s, 5).expect("surf");
        let ys: Vec<f32> = w.nav.nodes.iter().map(|p| p.y).collect();
        assert!(ys.windows(2).all(|p| p[1] < p[0] - 5.0), "{ys:?}");
        assert!(w.surf);
    }

    #[test]
    fn strafing_into_a_ramp_holds_the_body_up_on_it() {
        // A ramp along -z, level, its faces at 56°; the body put on its
        // right face going along it at 20 m/s.
        let s = SurfSettings::default();
        let angle = s.angle.to_radians();
        let half = s.width * 0.5;
        let height = half * angle.tan();
        let mut b = Builder::default();
        let ramp = Ramp { a: Vec3::new(0.0, height, 0.0), b: Vec3::new(0.0, height, -400.0), half, height, faces: (true, true) };
        ramp.build(&mut b, LinearRgba::WHITE);
        let mut world = CollisionWorld::new(b.collision, 4.0);
        world.surf = true;
        let settings = crate::PlayerSettings::default();
        let mut fly = |strafe: f32| {
            let mut p = Player::default();
            // Halfway down the right face, just off it.
            let on = Vec3::new(half * 0.5, height * 0.5, -10.0);
            let n = Vec3::new(angle.sin(), angle.cos(), 0.0);
            p.place(on, Vec3::NEG_Z);
            p.pos = on + n * 1.0;
            p.vel = Vec3::new(0.0, 0.0, -20.0);
            let input = MoveInput { dir: Vec2::new(strafe, 0.0), ..MoveInput::default() };
            for _ in 0..240 {
                step(&mut p, &mut world, &settings, input, 1.0 / 60.0);
            }
            p
        };
        // Holding the strafe key into it (left, as it's on the right face):
        // still on the face 4 s on, and still going along it.
        let held = fly(-1.0);
        assert!(held.pos.y > height * 0.15 && held.pos.x > 0.0, "fell off: {}", held.pos);
        assert!(-held.vel.z > 18.0, "lost speed: {}", held.vel);
        // Not: slid down off it.
        let slid = fly(0.0);
        assert!(slid.pos.y < 0.0, "stayed on: {}", slid.pos);
    }
}
