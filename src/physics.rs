//! Rigid boxes: the cubes. They fall, tumble, slide and stack, get pushed
//! about by the player and the enemies, and can be stood on.
//!
//! Extended position based dynamics (Müller et al. 2020, "Detailed rigid
//! body simulation with extended position based dynamics"). Each frame is
//! cut into short substeps. In each, bodies move freely, then every contact
//! moves the bodies apart (turning them about the contact point as a push
//! there would), and the velocities come from how far they went, plus
//! friction and a little bounce. Short steps keep stacks steady without
//! iterating.
//!
//! Contacts come from the separating axis test, box against triangle and
//! box against box: the axis needing the least movement to separate them
//! gives the normal, and clipping the touching faces against each other
//! gives the points. Characters are capsules that push but can't be pushed;
//! what they do to boxes comes from [`press`]. Other solid boxes that go
//! their own way (the vehicles) push the same: [`Solver::solids`]. A body
//! can be frozen where it is: it stays put, whatever leans on it, like
//! part of the world.

use bevy::prelude::*;

use crate::collision::{CollisionWorld, Obb, closest_segment_box, closest_segments};
use crate::player::{GRAVITY, GROUND_Y, Touch};

const SUBSTEPS: usize = 8;
/// How hard characters push boxes (newtons), and how heavy they are when
/// standing on one. A 1.5 m cube is about as heavy as can be shoved.
pub const PUSH_FORCE: f32 = 1500.0;
pub const CHARACTER_MASS: f32 = 80.0;
/// Characters push boxes out of themselves no faster than this.
const CHARACTER_PUSH_SPEED: f32 = 4.0;
/// Contacts are made this far out, so resting bodies keep theirs.
const MARGIN: f32 = 0.01;
/// How much deeper a triangle's face may be than another axis and still be
/// chosen: sliding over the seams of a floor mustn't catch on its edges.
const FACE_BIAS: f32 = 0.01;
/// The same for a box's face against an edge, for steady stacks.
const EDGE_BIAS: f32 = 0.005;
const STATIC_FRICTION: f32 = 0.7;
const DYNAMIC_FRICTION: f32 = 0.5;
const RESTITUTION: f32 = 0.15;
const MAX_SPEED: f32 = 50.0;
const MAX_SPIN: f32 = 40.0;
/// Bodies slower than this for [`SLEEP_TIME`] fall asleep: they stop moving
/// until something wakes them.
const SLEEP_SPEED: f32 = 0.06;
const SLEEP_SPIN: f32 = 0.1;
const SLEEP_TIME: f32 = 0.5;
/// Sinking this far into a sleeping body, or sliding over it faster than
/// this, wakes it.
const WAKE_DEPTH: f32 = 0.002;
const WAKE_SPEED: f32 = 0.12;

/// A rigid box.
#[derive(Clone, Debug)]
pub struct Body {
    pub pos: Vec3,
    pub rot: Quat,
    pub vel: Vec3,
    /// Angular velocity (world axes, radians per second).
    pub spin: Vec3,
    pub half: Vec3,
    pub inv_mass: f32,
    /// Inverse moments of inertia about the box's own axes.
    pub inv_inertia: Vec3,
    pub asleep: bool,
    /// Fixed where it is (asleep, and nothing wakes it) until let go.
    pub frozen: bool,
    /// How long it's been nearly still.
    still: f32,
    /// Touching a character this frame: kept awake, as they may move off.
    held: bool,
    /// Pushes lasting the whole next step (weight of whoever stands on it).
    force: Vec3,
    torque: Vec3,
    /// What holds it up, seen from above: the convex hull of the points it
    /// rested on at the end of the last step.
    support: [Vec2; 12],
    supports: usize,
    /// Where it was at the start of the substep.
    prev_pos: Vec3,
    prev_rot: Quat,
}

impl Body {
    /// A solid box of the given size and density (kg/m³).
    pub fn new(pos: Vec3, rot: Quat, size: Vec3, density: f32) -> Body {
        let mass = density * size.x * size.y * size.z;
        let s2 = size * size;
        let inertia = Vec3::new(s2.y + s2.z, s2.x + s2.z, s2.x + s2.y) * (mass / 12.0);
        Body {
            pos,
            rot,
            vel: Vec3::ZERO,
            spin: Vec3::ZERO,
            half: size * 0.5,
            inv_mass: 1.0 / mass,
            inv_inertia: inertia.recip(),
            asleep: false,
            frozen: false,
            still: 0.0,
            held: false,
            force: Vec3::ZERO,
            torque: Vec3::ZERO,
            support: [Vec2::ZERO; 12],
            supports: 0,
            prev_pos: pos,
            prev_rot: rot,
        }
    }

    pub fn obb(&self) -> Obb {
        Obb { pos: self.pos, rot: self.rot, half: self.half, vel: self.vel, spin: self.spin, mass: 1.0 / self.inv_mass }
    }

    pub fn point_velocity(&self, p: Vec3) -> Vec3 {
        self.vel + self.spin.cross(p - self.pos)
    }

    pub fn wake(&mut self) {
        if !self.frozen {
            self.asleep = false;
            self.still = 0.0;
        }
    }

    /// Fix it where it is (`on`), or let it go again.
    pub fn freeze(&mut self, on: bool) {
        self.frozen = on;
        self.asleep = on;
        self.still = 0.0;
        if on {
            (self.vel, self.spin) = (Vec3::ZERO, Vec3::ZERO);
        }
    }

    pub fn mass(&self) -> f32 {
        1.0 / self.inv_mass
    }

    /// An impulse `j` at the point `p`. Wakes it.
    pub fn impulse(&mut self, p: Vec3, j: Vec3) {
        if self.frozen {
            return;
        }
        self.wake();
        self.kick(p - self.pos, j);
    }

    /// A force `f` at the point `p`, all through the next step. Wakes it,
    /// though if that doesn't get it moving it soon sleeps again.
    pub fn push(&mut self, p: Vec3, f: Vec3) {
        if self.frozen {
            return;
        }
        self.asleep = false;
        self.force += f;
        self.torque += (p - self.pos).cross(f);
    }

    /// Is `p` over what holds the box up, by a margin?
    pub fn supported(&self, p: Vec3) -> bool {
        let hull = &self.support[..self.supports];
        let q = Vec2::new(p.x, p.z);
        hull.len() >= 3
            && (0..hull.len()).all(|i| {
                let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
                (b - a).perp_dot(q - a) >= 0.05 * a.distance(b)
            })
    }

    /// Something pushing at `point` along `dir` that wants that point to go
    /// at `speed`, with up to `force` newtons for `dt`.
    pub fn shove(&mut self, point: Vec3, dir: Vec3, speed: f32, force: f32, dt: f32) {
        let want = speed - self.point_velocity(point).dot(dir);
        if want <= 0.0 {
            return;
        }
        let j = (want / self.inv_mass_at(point - self.pos, dir)).min(force * dt);
        self.impulse(point, dir * j);
    }

    /// `I⁻¹ v`, in world axes.
    fn inv_inertia_world(&self, v: Vec3) -> Vec3 {
        self.rot * (self.inv_inertia * (self.rot.inverse() * v))
    }

    /// Inverse mass felt by a push along `n` at offset `r` from the centre.
    fn inv_mass_at(&self, r: Vec3, n: Vec3) -> f32 {
        let rn = r.cross(n);
        self.inv_mass + rn.dot(self.inv_inertia_world(rn))
    }

    /// Velocity change from an impulse `p` at offset `r`.
    fn kick(&mut self, r: Vec3, p: Vec3) {
        self.vel += p * self.inv_mass;
        self.spin += self.inv_inertia_world(r.cross(p));
    }

    /// Movement from a positional impulse `p` at offset `r`.
    fn shift(&mut self, r: Vec3, p: Vec3) {
        self.pos += p * self.inv_mass;
        self.rot = turned(self.rot, self.inv_inertia_world(r.cross(p)));
    }
}

/// `rot` turned by the small rotation vector `w` (axis times angle).
fn turned(rot: Quat, w: Vec3) -> Quat {
    (rot + Quat::from_xyzw(w.x, w.y, w.z, 0.0) * rot * 0.5).normalize()
}

/// A character as the boxes see it: a capsule (segment `pos ± half·Y`) that
/// pushes them but can't be pushed.
#[derive(Clone, Copy, Debug)]
pub struct Character {
    pub pos: Vec3,
    pub half: f32,
    pub radius: f32,
    pub vel: Vec3,
}

/// What a character does to the boxes it touched in its last step: shoves
/// the ones it walked into (with up to `force` newtons) and weighs down the
/// ones it stands on. `index` turns a [`Touch::body`] into an index into
/// `bodies`.
pub fn press(bodies: &mut [Body], touches: &[Touch], index: impl Fn(u32) -> Option<usize>, mass: f32, force: f32, dt: f32) {
    // Per body: the hardest shove, and where it's stood on.
    let mut seen: Vec<(usize, Option<Touch>, Vec3, f32)> = Vec::new();
    for t in touches {
        let Some(i) = index(t.body).filter(|i| *i < bodies.len()) else { continue };
        let k = match seen.iter().position(|s| s.0 == i) {
            Some(k) => k,
            None => {
                seen.push((i, None, Vec3::ZERO, 0.0));
                seen.len() - 1
            }
        };
        let s = &mut seen[k];
        if t.normal.y > GROUND_Y {
            s.2 += t.point;
            s.3 += 1.0;
        } else if s.1.is_none_or(|best| t.speed > best.speed) {
            s.1 = Some(*t);
        }
    }
    for (i, shove, feet, n) in seen {
        let b = &mut bodies[i];
        if n > 0.0 {
            // Over what holds the box up, the weight only presses it down
            // (turning it about its middle would make it creep about);
            // beyond that it may tip it.
            let feet = feet / n;
            let weight = Vec3::NEG_Y * (mass * GRAVITY);
            if !b.supported(feet) {
                b.push(feet, weight);
            } else if !b.asleep {
                b.push(b.pos, weight);
            }
        }
        if let Some(t) = shove {
            // Along the ground, unless it's pushing up from underneath.
            let flat = Vec3::new(-t.normal.x, 0.0, -t.normal.z);
            let dir = flat.try_normalize().filter(|_| flat.length() > 0.3).unwrap_or(-t.normal);
            b.shove(t.point, dir, t.speed.min(15.0), force, dt);
        }
    }
}

/// Does a box at `b` overlap the static world or one of its boxes?
pub fn overlaps(world: &mut CollisionWorld, b: &Obb, scratch: &mut Vec<u32>) -> bool {
    const SLACK: f32 = 0.02;
    let f = Frame::new(b.pos, b.rot, b.half);
    let reach = Vec3::splat(b.half.length());
    world.query(b.pos - reach, b.pos + reach, scratch);
    let mut points = Vec::new();
    for &ti in scratch.iter() {
        box_triangle(&f, &world.tri(ti), &mut points);
    }
    for other in &world.boxes {
        box_box(&f, &Frame::new(other.pos, other.rot, other.half), &mut points);
    }
    points.iter().any(|p| (p.b - p.a).dot(p.n) > SLACK)
}

// ---------------------------------------------------------------------------
// Contacts

/// A box as the collision tests see it.
#[derive(Clone, Copy)]
struct Frame {
    c: Vec3,
    u: [Vec3; 3],
    h: Vec3,
}

impl Frame {
    fn new(pos: Vec3, rot: Quat, half: Vec3) -> Frame {
        Frame { c: pos, u: [rot * Vec3::X, rot * Vec3::Y, rot * Vec3::Z], h: half }
    }

    /// Half the box's extent along `l`.
    fn reach(&self, l: Vec3) -> f32 {
        self.h.x * self.u[0].dot(l).abs() + self.h.y * self.u[1].dot(l).abs() + self.h.z * self.u[2].dot(l).abs()
    }

    /// Corners of the face whose outward normal is `s·u[i]`, in order round it.
    fn face(&self, i: usize, s: f32) -> [Vec3; 4] {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        let mid = self.c + self.u[i] * (s * self.h[i]);
        let (a, b) = (self.u[j] * self.h[j], self.u[k] * self.h[k]);
        [mid + a + b, mid - a + b, mid - a - b, mid + a - b]
    }

    /// The face that most faces along `d`: its axis and side.
    fn facing(&self, d: Vec3) -> (usize, f32) {
        let dots = self.u.map(|u| u.dot(d));
        let i = (0..3).max_by(|a, b| dots[*a].abs().total_cmp(&dots[*b].abs())).unwrap_or(0);
        (i, if dots[i] >= 0.0 { 1.0 } else { -1.0 })
    }

    /// The edge along `u[i]` furthest along `d`.
    fn edge(&self, i: usize, d: Vec3) -> (Vec3, Vec3) {
        let mut mid = self.c;
        for j in (0..3).filter(|j| *j != i) {
            mid += self.u[j] * if self.u[j].dot(d) >= 0.0 { self.h[j] } else { -self.h[j] };
        }
        (mid - self.u[i] * self.h[i], mid + self.u[i] * self.h[i])
    }

    /// The corner furthest along `d`.
    fn corner(&self, d: Vec3) -> Vec3 {
        let mut p = self.c;
        for j in 0..3 {
            p += self.u[j] * if self.u[j].dot(d) >= 0.0 { self.h[j] } else { -self.h[j] };
        }
        p
    }
}

/// A small convex polygon for clipping.
#[derive(Clone, Copy)]
struct Poly {
    p: [Vec3; 12],
    n: usize,
}

impl Poly {
    fn new(pts: &[Vec3]) -> Poly {
        let mut p = [Vec3::ZERO; 12];
        p[..pts.len()].copy_from_slice(pts);
        Poly { p, n: pts.len() }
    }

    fn points(&self) -> &[Vec3] {
        &self.p[..self.n]
    }

    fn push(&mut self, x: Vec3) {
        if self.n < self.p.len() {
            self.p[self.n] = x;
            self.n += 1;
        }
    }

    /// The part where `x·n <= d`.
    fn clip(&self, n: Vec3, d: f32) -> Poly {
        let mut out = Poly { p: [Vec3::ZERO; 12], n: 0 };
        for i in 0..self.n {
            let (a, b) = (self.p[i], self.p[(i + 1) % self.n]);
            let (da, db) = (a.dot(n) - d, b.dot(n) - d);
            if da <= 0.0 {
                out.push(a);
            }
            if (da <= 0.0) != (db <= 0.0) {
                out.push(a + (b - a) * (da / (da - db)));
            }
        }
        out
    }

    /// The part within the sides of box `f` across its axis `i`.
    fn within(self, f: &Frame, i: usize) -> Poly {
        let mut poly = self;
        for j in [(i + 1) % 3, (i + 2) % 3] {
            let c = f.c.dot(f.u[j]);
            poly = poly.clip(f.u[j], c + f.h[j]).clip(-f.u[j], f.h[j] - c);
        }
        poly
    }
}

/// A contact point: `a` on the box being pushed along `n`, `b` on whatever
/// it's pushed out of. They overlap by `(b - a)·n`.
#[derive(Clone, Copy, Debug)]
struct Point {
    a: Vec3,
    b: Vec3,
    n: Vec3,
}

/// How far the box has to move along `l` to clear the triangle, or back
/// along it if that's less: (distance, which way).
fn separation(a: &Frame, t: &[Vec3; 3], l: Vec3) -> (f32, Vec3) {
    let (c, r) = (a.c.dot(l), a.reach(l));
    let (p0, p1, p2) = (t[0].dot(l), t[1].dot(l), t[2].dot(l));
    let up = p0.max(p1).max(p2) - (c - r);
    let down = (c + r) - p0.min(p1).min(p2);
    if up <= down { (up, l) } else { (down, -l) }
}

/// Contacts of box `a` with triangle `t`, which is wound to face open space:
/// along its normal the box is only ever pushed out of the front, so one
/// sunk deep into a floor still comes out on top. Triangles it's behind (its
/// middle is) don't touch it: those are the backs of things, like the
/// underside of a 2D maze's floor, back to back with the floor itself.
fn box_triangle(a: &Frame, t: &[Vec3; 3], out: &mut Vec<Point>) {
    let e = [t[1] - t[0], t[2] - t[1], t[0] - t[2]];
    let Some(n) = e[0].cross(t[2] - t[0]).try_normalize() else { return };
    let plane = t[0].dot(n);
    if a.c.dot(n) < plane {
        return;
    }
    let face = plane - a.corner(-n).dot(n);
    if face < -MARGIN {
        return;
    }
    let mut best_box = (f32::INFINITY, Vec3::ZERO, 0);
    for i in 0..3 {
        let (d, dir) = separation(a, t, a.u[i]);
        if d < -MARGIN {
            return;
        }
        if d < best_box.0 {
            best_box = (d, dir, i);
        }
    }
    let mut best_edge = (f32::INFINITY, Vec3::ZERO, 0, 0);
    for i in 0..3 {
        for (j, ej) in e.iter().enumerate() {
            let l = a.u[i].cross(*ej);
            let len = l.length();
            if len < 1e-4 * ej.length() {
                continue;
            }
            let (d, dir) = separation(a, t, l / len);
            if d < -MARGIN {
                return;
            }
            if d < best_edge.0 {
                best_edge = (d, dir, i, j);
            }
        }
    }
    if face <= best_box.0 + FACE_BIAS && face <= best_edge.0 + FACE_BIAS {
        // The box's face most facing into the triangle, cut to its outline.
        let (i, s) = a.facing(-n);
        let mut poly = Poly::new(&a.face(i, s));
        for k in 0..3 {
            let inward = n.cross(e[k]);
            poly = poly.clip(-inward, -t[k].dot(inward));
        }
        let before = out.len();
        for &p in poly.points() {
            let depth = plane - p.dot(n);
            if depth > -MARGIN {
                out.push(Point { a: p, b: p + n * depth, n });
            }
        }
        if out.len() == before {
            // Only a corner or an edge pokes through the outline.
            let p = a.corner(-n);
            out.push(Point { a: p, b: p + n * face, n });
        }
    } else if best_box.0 <= best_edge.0 + EDGE_BIAS {
        // The triangle cut to the side of the box facing it.
        let (_, dir, i) = best_box;
        let plane = (a.c - dir * a.h[i]).dot(dir);
        for &q in Poly::new(t).within(a, i).points() {
            let depth = q.dot(dir) - plane;
            if depth > -MARGIN {
                out.push(Point { a: q - dir * depth, b: q, n: dir });
            }
        }
    } else {
        let (_, dir, i, j) = best_edge;
        let (p0, p1) = a.edge(i, -dir);
        let (pa, pb) = closest_segments(p0, p1, t[j], t[(j + 1) % 3]);
        out.push(Point { a: pa, b: pb, n: dir });
    }
}

/// Contacts of box `a` with box `b`, pushing `a` away from `b`.
fn box_box(a: &Frame, b: &Frame, out: &mut Vec<Point>) {
    let d = a.c - b.c;
    let test = |l: Vec3| {
        let s = d.dot(l);
        (a.reach(l) + b.reach(l) - s.abs(), if s >= 0.0 { l } else { -l })
    };
    let (mut fa, mut fb) = ((f32::INFINITY, Vec3::ZERO, 0), (f32::INFINITY, Vec3::ZERO, 0));
    for i in 0..3 {
        let (o, n) = test(a.u[i]);
        if o < -MARGIN {
            return;
        }
        if o < fa.0 {
            fa = (o, n, i);
        }
        let (o, n) = test(b.u[i]);
        if o < -MARGIN {
            return;
        }
        if o < fb.0 {
            fb = (o, n, i);
        }
    }
    let mut fe = (f32::INFINITY, Vec3::ZERO, 0, 0);
    for i in 0..3 {
        for j in 0..3 {
            let l = a.u[i].cross(b.u[j]);
            let len = l.length();
            if len < 1e-4 {
                continue;
            }
            let (o, n) = test(l / len);
            if o < -MARGIN {
                return;
            }
            if o < fe.0 {
                fe = (o, n, i, j);
            }
        }
    }
    if fb.0 <= fa.0 + EDGE_BIAS && fb.0 <= fe.0 + EDGE_BIAS {
        // A's face most facing `b`, cut to b's face facing it.
        let (_, n, i) = fb;
        let (k, s) = a.facing(-n);
        let plane = (b.c + n * b.h[i]).dot(n);
        for &p in Poly::new(&a.face(k, s)).within(b, i).points() {
            let depth = plane - p.dot(n);
            if depth > -MARGIN {
                out.push(Point { a: p, b: p + n * depth, n });
            }
        }
    } else if fa.0 <= fe.0 + EDGE_BIAS {
        let (_, n, i) = fa;
        let (k, s) = b.facing(n);
        let plane = (a.c - n * a.h[i]).dot(n);
        for &q in Poly::new(&b.face(k, s)).within(a, i).points() {
            let depth = q.dot(n) - plane;
            if depth > -MARGIN {
                out.push(Point { a: q - n * depth, b: q, n });
            }
        }
    } else {
        let (_, n, i, j) = fe;
        let (a0, a1) = a.edge(i, -n);
        let (b0, b1) = b.edge(j, n);
        let (pa, pb) = closest_segments(a0, a1, b0, b1);
        out.push(Point { a: pa, b: pb, n });
    }
}

/// Contact of box `a` with a character, pushing the box away.
fn box_character(a: &Obb, ch: &Character, out: &mut Vec<Point>) {
    let (p0, p1) = (ch.pos - Vec3::Y * ch.half, ch.pos + Vec3::Y * ch.half);
    let (ps, pb) = closest_segment_box(p0, p1, a);
    let d = ps.distance(pb);
    if d > ch.radius + MARGIN {
        return;
    }
    // A capsule whose core got inside: straight away from the character.
    let n = if d > 1e-5 { (pb - ps) / d } else { (a.pos - ch.pos).try_normalize().unwrap_or(Vec3::Y) };
    // Standing on it: their weight is all it feels (see `press`).
    if n.y < -GROUND_Y {
        return;
    }
    out.push(Point { a: pb, b: ps + n * ch.radius, n });
}

// ---------------------------------------------------------------------------
// Solver

#[derive(Clone, Copy, Debug)]
enum Other {
    World,
    Body(usize),
    Character(usize),
    /// One of [`Solver::solids`].
    Solid(usize),
}

#[derive(Clone, Copy, Debug)]
struct Contact {
    a: usize,
    b: Other,
    n: Vec3,
    /// Where it touches: on `a` in its own frame; on `b` in its own frame,
    /// in the world, or relative to the character.
    ra: Vec3,
    rb: Vec3,
    /// How hard it pushed apart this substep (the XPBD multiplier).
    lambda: f32,
    /// Normal velocity before the substep, for the bounce.
    vn0: f32,
}

/// Steps bodies; keeps its buffers between frames.
#[derive(Default)]
pub struct Solver {
    /// Solid boxes going their own way (the vehicles), as they are this
    /// step: bodies are pushed out of them, and ride on them.
    pub solids: Vec<Obb>,
    contacts: Vec<Contact>,
    points: Vec<Point>,
    /// Triangles near each body this frame.
    near: Vec<Vec<u32>>,
}

impl Solver {
    /// Advance `bodies` by `dt` among the static world's triangles and the
    /// characters. (The world's own `boxes` aren't looked at: they're last
    /// frame's copy of these bodies.)
    pub fn step(&mut self, bodies: &mut [Body], world: &mut CollisionWorld, chars: &[Character], dt: f32) {
        if bodies.is_empty() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        let h = dt / SUBSTEPS as f32;
        let solids = std::mem::take(&mut self.solids);
        let solids = &solids[..];
        self.near.resize_with(bodies.len(), Vec::new);
        for (b, near) in bodies.iter_mut().zip(&mut self.near) {
            b.held = false;
            // Something solid coming its way wakes it.
            if b.asleep
                && solids.iter().any(|o| {
                    let reach = b.half.length() + o.half.length() + o.vel.length() * dt + 2.0 * MARGIN;
                    o.vel.length() > WAKE_SPEED && o.pos.distance_squared(b.pos) < reach * reach
                })
            {
                b.wake();
            }
            if b.asleep {
                near.clear();
            } else {
                let reach = Vec3::splat(b.half.length() + b.vel.length() * dt + 2.0 * MARGIN);
                world.query(b.pos - reach, b.pos + reach, near);
            }
        }
        for sub in 0..SUBSTEPS {
            for b in bodies.iter_mut() {
                b.prev_pos = b.pos;
                b.prev_rot = b.rot;
                if b.asleep {
                    continue;
                }
                b.vel += (Vec3::NEG_Y * GRAVITY + b.force * b.inv_mass) * h;
                b.spin += b.inv_inertia_world(b.torque) * h;
                b.vel = b.vel.clamp_length_max(MAX_SPEED);
                b.spin = b.spin.clamp_length_max(MAX_SPIN);
                b.pos += b.vel * h;
                b.rot = turned(b.rot, b.spin * h);
            }
            self.collide(bodies, world, chars, solids);
            // Going through the contacts in order, each one tilts the body a
            // little into the next; there and back again those tilts cancel
            // (otherwise tall stacks rock themselves over).
            let backwards = sub % 2 == 1;
            for pass in [backwards, !backwards] {
                if pass {
                    self.contacts.iter_mut().rev().for_each(|c| solve_position(c, bodies, chars, solids, h));
                } else {
                    self.contacts.iter_mut().for_each(|c| solve_position(c, bodies, chars, solids, h));
                }
            }
            for b in bodies.iter_mut().filter(|b| !b.asleep) {
                b.vel = (b.pos - b.prev_pos) / h;
                let dq = b.rot * b.prev_rot.inverse();
                let w = Vec3::new(dq.x, dq.y, dq.z) * (2.0 / h);
                b.spin = if dq.w >= 0.0 { w } else { -w };
            }
            if backwards {
                self.contacts.iter().rev().for_each(|c| solve_velocity(c, bodies, chars, solids, h));
            } else {
                self.contacts.iter().for_each(|c| solve_velocity(c, bodies, chars, solids, h));
            }
        }
        for b in bodies.iter_mut() {
            b.force = Vec3::ZERO;
            b.torque = Vec3::ZERO;
        }
        self.find_supports(bodies);
        for b in bodies.iter_mut().filter(|b| !b.asleep) {
            let still = b.vel.length() < SLEEP_SPEED && b.spin.length() < SLEEP_SPIN && !b.held;
            b.still = if still { b.still + dt } else { 0.0 };
            if b.still > SLEEP_TIME {
                b.asleep = true;
                b.vel = Vec3::ZERO;
                b.spin = Vec3::ZERO;
            }
        }
    }

    /// Each awake body's support: where the last substep's contacts held it
    /// up from below.
    fn find_supports(&mut self, bodies: &mut [Body]) {
        let mut under: Vec<Vec<Vec2>> = vec![Vec::new(); bodies.len()];
        for c in self.contacts.iter().filter(|c| c.lambda > 0.0) {
            let b = &bodies[c.a];
            let p = b.pos + b.rot * c.ra;
            if c.n.y > GROUND_Y {
                under[c.a].push(Vec2::new(p.x, p.z));
            } else if c.n.y < -GROUND_Y
                && let Other::Body(j) = c.b
            {
                under[j].push(Vec2::new(p.x, p.z));
            }
        }
        for (b, pts) in bodies.iter_mut().zip(under) {
            if b.asleep {
                continue;
            }
            let hull = convex_hull(pts);
            b.supports = hull.len().min(b.support.len());
            b.support[..b.supports].copy_from_slice(&hull[..b.supports]);
        }
    }

    fn collide(&mut self, bodies: &mut [Body], world: &CollisionWorld, chars: &[Character], solids: &[Obb]) {
        self.contacts.clear();
        for i in 0..bodies.len() {
            if !bodies[i].asleep {
                let fa = Frame::new(bodies[i].pos, bodies[i].rot, bodies[i].half);
                for k in 0..self.near[i].len() {
                    self.points.clear();
                    box_triangle(&fa, &world.tri(self.near[i][k]), &mut self.points);
                    self.add(i, Other::World, bodies, chars, solids);
                }
                let obb = bodies[i].obb();
                for (k, ch) in chars.iter().enumerate() {
                    let reach = bodies[i].half.length() + ch.half + ch.radius + MARGIN;
                    if ch.pos.distance_squared(obb.pos) > reach * reach {
                        continue;
                    }
                    self.points.clear();
                    box_character(&obb, ch, &mut self.points);
                    bodies[i].held |= !self.points.is_empty();
                    self.add(i, Other::Character(k), bodies, chars, solids);
                }
                for (k, o) in solids.iter().enumerate() {
                    let reach = bodies[i].half.length() + o.half.length() + MARGIN;
                    if o.pos.distance_squared(obb.pos) > reach * reach {
                        continue;
                    }
                    self.points.clear();
                    box_box(&fa, &Frame::new(o.pos, o.rot, o.half), &mut self.points);
                    // It may drive off: no sleeping on it.
                    bodies[i].held |= !self.points.is_empty();
                    self.add(i, Other::Solid(k), bodies, chars, solids);
                }
            }
            for j in i + 1..bodies.len() {
                if bodies[i].asleep && bodies[j].asleep {
                    continue;
                }
                let reach = bodies[i].half.length() + bodies[j].half.length() + MARGIN;
                if bodies[i].pos.distance_squared(bodies[j].pos) > reach * reach {
                    continue;
                }
                // The awake one is the one pushed; a sleeping one stays put
                // like the ground unless this wakes it.
                let (a, b) = if bodies[i].asleep { (j, i) } else { (i, j) };
                self.points.clear();
                let frame = |b: &Body| Frame::new(b.pos, b.rot, b.half);
                box_box(&frame(&bodies[a]), &frame(&bodies[b]), &mut self.points);
                if bodies[b].asleep {
                    let ba = &bodies[a];
                    let wake = self.points.iter().any(|p| {
                        (p.b - p.a).dot(p.n) > WAKE_DEPTH || ba.point_velocity(p.a).length() > WAKE_SPEED
                    });
                    if wake {
                        bodies[b].wake();
                    }
                }
                self.add(a, Other::Body(b), bodies, chars, solids);
            }
        }
    }

    fn add(&mut self, a: usize, b: Other, bodies: &[Body], chars: &[Character], solids: &[Obb]) {
        let body = &bodies[a];
        for p in &self.points {
            let (rb, vb) = match b {
                Other::World => (p.b, Vec3::ZERO),
                Other::Body(j) => (bodies[j].rot.inverse() * (p.b - bodies[j].pos), bodies[j].point_velocity(p.b)),
                Other::Character(k) => (p.b - chars[k].pos, chars[k].vel),
                Other::Solid(k) => (p.b - solids[k].pos, solids[k].point_velocity(p.b)),
            };
            let vn0 = (body.point_velocity(p.a) - vb).dot(p.n);
            self.contacts.push(Contact { a, b, n: p.n, ra: body.rot.inverse() * (p.a - body.pos), rb, lambda: 0.0, vn0 });
        }
    }
}

/// Convex hull, anticlockwise (Andrew's monotone chain).
fn convex_hull(mut pts: Vec<Vec2>) -> Vec<Vec2> {
    pts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    pts.dedup_by(|a, b| a.distance_squared(*b) < 1e-8);
    if pts.len() < 3 {
        return pts;
    }
    let turns_left = |h: &[Vec2], p: Vec2| (h[h.len() - 1] - h[h.len() - 2]).perp_dot(p - h[h.len() - 2]) > 1e-9;
    let mut hull: Vec<Vec2> = Vec::with_capacity(pts.len() + 1);
    for &p in &pts {
        while hull.len() >= 2 && !turns_left(&hull, p) {
            hull.pop();
        }
        hull.push(p);
    }
    let lower = hull.len() + 1;
    for &p in pts.iter().rev().skip(1) {
        while hull.len() >= lower && !turns_left(&hull, p) {
            hull.pop();
        }
        hull.push(p);
    }
    hull.pop();
    hull
}

/// The other side of a contact: where its anchor is now and at the start of
/// the substep, its offset from its centre, and its index if it can move.
fn other_side(c: &Contact, bodies: &[Body], chars: &[Character], solids: &[Obb], h: f32) -> (Vec3, Vec3, Vec3, Option<usize>) {
    match c.b {
        Other::World => (c.rb, c.rb, Vec3::ZERO, None),
        Other::Solid(k) => {
            let p = solids[k].pos + c.rb;
            (p, p - solids[k].point_velocity(p) * h, Vec3::ZERO, None)
        }
        Other::Character(k) => {
            let p = chars[k].pos + c.rb;
            (p, p - chars[k].vel * h, Vec3::ZERO, None)
        }
        Other::Body(j) => {
            let b = &bodies[j];
            let r = b.rot * c.rb;
            (b.pos + r, b.prev_pos + b.prev_rot * c.rb, r, (!b.asleep).then_some(j))
        }
    }
}

/// Push the two sides apart along the normal, then undo any sliding this
/// substep if the push was enough to hold it (static friction).
fn solve_position(c: &mut Contact, bodies: &mut [Body], chars: &[Character], solids: &[Obb], h: f32) {
    let ra = bodies[c.a].rot * c.ra;
    let pa = bodies[c.a].pos + ra;
    let (pb, _, rb, other) = other_side(c, bodies, chars, solids, h);
    let mut d = (pb - pa).dot(c.n);
    if d <= 0.0 {
        return;
    }
    if let Other::Character(_) = c.b {
        d = d.min(CHARACTER_PUSH_SPEED * h);
    }
    let w = |bodies: &[Body], ra: Vec3, rb: Vec3, n: Vec3| {
        bodies[c.a].inv_mass_at(ra, n) + other.map_or(0.0, |j| bodies[j].inv_mass_at(rb, n))
    };
    let dl = d / w(bodies, ra, rb, c.n);
    c.lambda += dl;
    let p = c.n * dl;
    bodies[c.a].shift(ra, p);
    if let Some(j) = other {
        bodies[j].shift(rb, -p);
    }

    let a = &bodies[c.a];
    let ra = a.rot * c.ra;
    let moved = (a.pos + ra) - (a.prev_pos + a.prev_rot * c.ra);
    let (pb, pb0, rb, _) = other_side(c, bodies, chars, solids, h);
    let slip = moved - (pb - pb0);
    let slip = slip - c.n * slip.dot(c.n);
    let len = slip.length();
    if len < 1e-9 {
        return;
    }
    let t = slip / len;
    let lt = len / w(bodies, ra, rb, t);
    if lt < STATIC_FRICTION * c.lambda {
        let p = -t * lt;
        bodies[c.a].shift(ra, p);
        if let Some(j) = other {
            bodies[j].shift(rb, -p);
        }
    }
}

/// Sliding friction and the bounce, for contacts that pushed this substep.
fn solve_velocity(c: &Contact, bodies: &mut [Body], chars: &[Character], solids: &[Obb], h: f32) {
    if c.lambda <= 0.0 {
        return;
    }
    let ra = bodies[c.a].rot * c.ra;
    let (vb, rb, other) = match c.b {
        Other::World => (Vec3::ZERO, Vec3::ZERO, None),
        Other::Character(k) => (chars[k].vel, Vec3::ZERO, None),
        Other::Solid(k) => (solids[k].point_velocity(solids[k].pos + c.rb), Vec3::ZERO, None),
        Other::Body(j) => {
            let b = &bodies[j];
            let rb = b.rot * c.rb;
            if b.asleep { (Vec3::ZERO, rb, None) } else { (b.vel + b.spin.cross(rb), rb, Some(j)) }
        }
    };
    let v = bodies[c.a].vel + bodies[c.a].spin.cross(ra) - vb;
    let vn = v.dot(c.n);
    let vt = v - c.n * vn;
    // An impulse along `dir` changing the relative velocity there by `dv`,
    // at most `limit`.
    let mut change = |dir: Vec3, dv: f32, limit: f32| {
        let w = bodies[c.a].inv_mass_at(ra, dir) + other.map_or(0.0, |j| bodies[j].inv_mass_at(rb, dir));
        let p = dir * (dv / w).min(limit);
        bodies[c.a].kick(ra, p);
        if let Some(j) = other {
            bodies[j].kick(rb, -p);
        }
    };
    // Sliding friction: stop the sliding, as far as the push holding the
    // two together over the substep allows.
    let slide = vt.length();
    if slide > 1e-9 {
        change(-vt / slide, slide, DYNAMIC_FRICTION * c.lambda / h);
    }
    // Hard knocks bounce a little; slow ones settle.
    let e = if c.vn0 < -2.0 * GRAVITY * h { RESTITUTION } else { 0.0 };
    change(c.n, (-e * c.vn0).max(0.0) - vn, f32::INFINITY);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::{self, HALF, MoveInput, MoveMode, Player, RADIUS};

    const DT: f32 = 1.0 / 60.0;

    /// A flat floor at height `y`, cut into squares of side `step`, each
    /// split along a diagonal: full of seams.
    fn floor(n: i32, step: f32, y: f32) -> Vec<[Vec3; 3]> {
        let mut tris = Vec::new();
        for i in -n..n {
            for j in -n..n {
                let p = |di: i32, dj: i32| Vec3::new((i + di) as f32 * step, y, (j + dj) as f32 * step);
                tris.push([p(0, 0), p(0, 1), p(1, 1)]);
                tris.push([p(0, 0), p(1, 1), p(1, 0)]);
            }
        }
        tris
    }

    /// A closed block from `lo` to `hi`, faces outwards.
    fn block(lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
        let c = |x: usize, y: usize, z: usize| Vec3::new([lo.x, hi.x][x], [lo.y, hi.y][y], [lo.z, hi.z][z]);
        let quads = [
            [c(1, 0, 0), c(1, 1, 0), c(1, 1, 1), c(1, 0, 1)],
            [c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)],
            [c(0, 1, 0), c(0, 1, 1), c(1, 1, 1), c(1, 1, 0)],
            [c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)],
            [c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)],
            [c(0, 0, 0), c(0, 1, 0), c(1, 1, 0), c(1, 0, 0)],
        ];
        let mut tris = Vec::new();
        for q in quads {
            tris.push([q[0], q[1], q[2]]);
            tris.push([q[0], q[2], q[3]]);
        }
        for t in &tris {
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            assert!(n.dot((t[0] + t[1] + t[2]) / 3.0 - (lo + hi) / 2.0) > 0.0, "block face wound inwards");
        }
        tris
    }

    fn cube(pos: Vec3, size: f32) -> Body {
        Body::new(pos, Quat::IDENTITY, Vec3::splat(size), 30.0)
    }

    #[test]
    fn bodies_rest_on_solid_boxes_and_ride_along() {
        // A solid box going its own way (a jeep, say): a crate dropped on
        // it lands on top and goes where it goes; one in its way is shoved
        // along rather than run through.
        let mut world = CollisionWorld::new(floor(20, 2.0, 0.0), 2.0);
        let half = Vec3::new(0.95, 0.42, 2.05);
        let mut jeep = Obb { pos: Vec3::new(0.0, 0.98, 0.0), rot: Quat::IDENTITY, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 1200.0 };
        let mut bodies = [cube(Vec3::new(0.0, 2.5, 0.0), 0.8), cube(Vec3::new(0.0, 0.42, -5.0), 0.8)];
        let mut solver = Solver::default();
        let mut step = |jeep: &Obb, bodies: &mut [Body]| {
            solver.solids = vec![*jeep];
            solver.step(bodies, &mut world, &[], DT);
        };
        for _ in 0..90 {
            step(&jeep, &mut bodies);
        }
        let top = jeep.pos.y + half.y + 0.4;
        assert!((bodies[0].pos.y - top).abs() < 0.02, "the crate on it at {}, not {top}", bodies[0].pos);
        jeep.vel = Vec3::NEG_Z * 3.0;
        for _ in 0..120 {
            jeep.pos += jeep.vel * DT;
            step(&jeep, &mut bodies);
        }
        let (on, ahead) = (bodies[0].pos - jeep.pos, bodies[1].pos.z - (jeep.pos.z - half.z));
        assert!(on.z.abs() < 0.6 && (bodies[0].pos.y - top).abs() < 0.05, "the crate on it is {on} from its middle");
        assert!((-0.9..-0.3).contains(&ahead) && bodies[1].pos.z < -8.0, "the crate in its way is {ahead} from its nose");
    }

    #[test]
    fn frozen_bodies_stay_where_they_are() {
        // Frozen in mid-air: it stays, whatever lands on it or knocks it;
        // let go, it falls.
        let mut world = CollisionWorld::new(floor(10, 2.0, 0.0), 2.0);
        let mut bodies = [cube(Vec3::new(0.0, 3.0, 0.0), 1.0), cube(Vec3::new(0.2, 5.0, 0.1), 0.8)];
        bodies[0].freeze(true);
        let mut solver = Solver::default();
        for k in 0..180 {
            if k == 60 {
                bodies[0].impulse(Vec3::new(0.5, 3.0, 0.0), Vec3::X * 500.0);
                bodies[0].push(Vec3::new(0.5, 3.0, 0.0), Vec3::X * 5000.0);
            }
            solver.step(&mut bodies, &mut world, &[], DT);
        }
        assert!(bodies[0].pos.distance(Vec3::new(0.0, 3.0, 0.0)) < 1e-6 && bodies[0].rot == Quat::IDENTITY, "moved to {}", bodies[0].pos);
        assert!((bodies[1].pos.y - 3.9).abs() < 0.02 && bodies[1].asleep, "the one on it at {}", bodies[1].pos);
        bodies[0].freeze(false);
        bodies[1].wake();
        for _ in 0..180 {
            solver.step(&mut bodies, &mut world, &[], DT);
        }
        assert!((bodies[0].pos.y - 0.5).abs() < 0.02 && bodies[1].pos.y < 1.5, "let go, at {} and {}", bodies[0].pos, bodies[1].pos);
        assert!((bodies[0].mass() - 30.0).abs() < 1e-3);
    }

    fn run(world: &mut CollisionWorld, bodies: &mut [Body], seconds: f32) {
        let mut solver = Solver::default();
        for _ in 0..(seconds / DT) as usize {
            solver.step(bodies, world, &[], DT);
        }
    }

    /// Angle between the box's axes and the nearest world axes.
    fn tilt(b: &Body) -> f32 {
        let up = (0..3).map(|i| (b.rot * Vec3::AXES[i]).dot(Vec3::Y).abs()).fold(0.0, f32::max);
        up.min(1.0).acos()
    }

    #[test]
    fn cubes_land_and_settle() {
        let mut world = CollisionWorld::new(floor(6, 0.5, 0.0), 1.0);
        for (k, angles) in [(0.0, 0.0, 0.0), (0.3, 0.2, 0.1), (0.8, 0.5, -0.3), (0.1, 0.9, 0.7)].into_iter().enumerate() {
            let rot = Quat::from_euler(EulerRot::YXZ, angles.0, angles.1, angles.2);
            let mut bodies = [Body::new(Vec3::new(0.13, 2.0, -0.21), rot, Vec3::splat(1.0), 30.0)];
            run(&mut world, &mut bodies, 4.0);
            let b = &bodies[0];
            assert!(b.asleep, "{k}: still moving: {b:?}");
            assert!(tilt(b) < 0.02 && (b.pos.y - 0.5).abs() < 0.01, "{k}: not flat on the floor: {b:?} tilt {}", tilt(b));
            assert!(Vec2::new(b.pos.x - 0.13, b.pos.z + 0.21).length() < 1.5, "{k}: rolled away to {}", b.pos);
        }
    }

    #[test]
    fn sliding_cubes_slow_down_smoothly_over_seams() {
        let mut world = CollisionWorld::new(floor(8, 0.5, 0.0), 1.0);
        let mut solver = Solver::default();
        for dir in [Vec3::X, Vec3::new(1.0, 0.0, 0.4).normalize(), Vec3::new(-0.3, 0.0, 1.0).normalize()] {
            let mut bodies = [cube(Vec3::new(0.0, 0.5, 0.0), 1.0)];
            bodies[0].vel = dir * 4.0;
            let mut last = 4.0f32;
            for k in 0..120 {
                solver.step(&mut bodies, &mut world, &[], DT);
                let b = &bodies[0];
                let speed = Vec2::new(b.vel.x, b.vel.z).length();
                assert!(speed <= last + 0.05, "{dir} frame {k}: sped up from {last} to {speed}");
                assert!((b.pos.y - 0.5).abs() < 0.01 && tilt(b) < 0.02, "{dir} frame {k}: bumped: {b:?}");
                last = speed;
            }
            // Friction alone: v² / (2 μ g).
            let expect = 16.0 / (2.0 * DYNAMIC_FRICTION * GRAVITY);
            let went = Vec2::new(bodies[0].pos.x, bodies[0].pos.z).length();
            assert!(last < 0.05 && (went - expect).abs() < 0.25 * expect, "{dir}: slid {went} m, expected {expect}, speed {last}");
        }
    }

    #[test]
    fn stacks_stand() {
        let mut world = CollisionWorld::new(floor(6, 1.0, 0.0), 1.0);
        let at = |k: usize| Vec3::new(0.05 * k as f32, 0.5 + 1.001 * k as f32, -0.03 * k as f32);
        let mut bodies: Vec<Body> = (0..4).map(|k| cube(at(k), 1.0)).collect();
        run(&mut world, &mut bodies, 6.0);
        for (k, b) in bodies.iter().enumerate() {
            let start = Vec3::new(0.05 * k as f32, 0.5 + k as f32, -0.03 * k as f32);
            assert!(b.pos.distance(start) < 0.05 && tilt(b) < 0.02, "box {k} moved from {start} to {b:?}");
            assert!(b.asleep, "box {k} still awake");
        }
    }

    #[test]
    fn cubes_tip_off_ledges_only_past_their_middle() {
        // A 2 m step down at x = 0.
        let mut tris = block(Vec3::new(-6.0, -2.0, -6.0), Vec3::new(0.0, 0.0, 6.0));
        tris.extend(floor(6, 1.0, -2.0));
        let mut world = CollisionWorld::new(tris, 1.0);
        let mut bodies = [cube(Vec3::new(-0.1, 0.5, 0.0), 1.0), cube(Vec3::new(0.12, 0.5, -3.0), 1.0)];
        run(&mut world, &mut bodies, 4.0);
        assert!(bodies[0].pos.distance(Vec3::new(-0.1, 0.5, 0.0)) < 0.02, "fell although mostly on the ledge: {:?}", bodies[0]);
        assert!(bodies[1].pos.y < -1.4 && bodies[1].pos.x > 0.0, "didn't fall off: {:?}", bodies[1]);
    }

    /// A slope of `deg` degrees rising along x, and a cube resting on it.
    fn slope(deg: f32) -> (CollisionWorld, Body) {
        let (s, c) = deg.to_radians().sin_cos();
        let p = |x: f32, z: f32| Vec3::new(x * c, x * s, z);
        let tris = vec![[p(-6.0, -3.0), p(-6.0, 3.0), p(6.0, 3.0)], [p(-6.0, -3.0), p(6.0, 3.0), p(6.0, -3.0)]];
        let rot = Quat::from_rotation_z(deg.to_radians());
        let pos = rot * Vec3::new(0.0, 0.5 + 0.001, 0.0);
        (CollisionWorld::new(tris, 1.0), Body::new(pos, rot, Vec3::splat(1.0), 30.0))
    }

    #[test]
    fn cubes_hold_on_gentle_slopes_and_slide_down_steep_ones() {
        let (mut world, body) = slope(20.0);
        let start = body.pos;
        let mut bodies = [body];
        run(&mut world, &mut bodies, 3.0);
        assert!(bodies[0].pos.distance(start) < 0.03, "crept down a 20° slope: {start} -> {}", bodies[0].pos);
        let (mut world, body) = slope(40.0);
        let start = body.pos;
        let mut bodies = [body];
        run(&mut world, &mut bodies, 1.0);
        assert!(bodies[0].pos.x < start.x - 1.0, "stuck on a 40° slope: {start} -> {}", bodies[0].pos);
    }

    #[test]
    fn fast_cubes_dont_go_through_walls() {
        // A 0.36 m wall across x = 5 on a floor.
        let mut tris = block(Vec3::new(4.82, 0.0, -5.0), Vec3::new(5.18, 3.0, 5.0));
        tris.extend(floor(8, 1.0, 0.0));
        let mut world = CollisionWorld::new(tris, 1.0);
        for size in [0.3, 1.0] {
            let mut bodies = [cube(Vec3::new(0.0, 1.0, 0.0), size)];
            bodies[0].vel = Vec3::new(45.0, 2.0, 0.0);
            run(&mut world, &mut bodies, 2.0);
            assert!(bodies[0].pos.x < 4.82, "size {size}: went through to {}", bodies[0].pos);
        }
    }

    #[test]
    fn cubes_land_on_two_faced_floors() {
        // A floor with its underside back to back with it, as in 2D mazes.
        let mut tris = floor(6, 1.0, 0.0);
        tris.extend(floor(6, 1.0, 0.0).into_iter().map(|[a, b, c]| [a, c, b]));
        let mut world = CollisionWorld::new(tris, 1.0);
        let rot = Quat::from_euler(EulerRot::YXZ, 0.4, 0.5, 0.3);
        let mut bodies = [Body::new(Vec3::new(0.2, 1.5, 0.1), rot, Vec3::splat(1.0), 30.0)];
        run(&mut world, &mut bodies, 4.0);
        let b = &bodies[0];
        assert!(b.asleep && tilt(b) < 0.02 && (b.pos.y - 0.5).abs() < 0.01, "{b:?}");
    }

    #[test]
    fn cubes_settle_in_mazes() {
        use crate::build::{BuildParams, build};
        use crate::geometry::{Dim, GenParams, Honeycomb, Orientation, Tiling, generate};
        use crate::maze::{Algorithm, Maze};
        for tiling in [Tiling::Square, Tiling::Hexagonal] {
            let (honeycomb, orientation) = (Honeycomb::default(), Orientation::Upright);
            let params = GenParams { dim: Dim::Two, tiling, honeycomb, orientation, size: [5, 1, 5], cell_size: 4.0 };
            let maze = Maze::generate(generate(&params), Algorithm::Backtracker, 0.3, 7);
            let bp = BuildParams { shrink: 0.82, wall_height: 3.0, ceiling: false, texture_size: 1.6, edge_width: 0.4 };
            let mut world = CollisionWorld::new(build(&maze, &bp).collision, 2.0);
            let mut bodies: Vec<Body> = maze.geo.cells.iter().take(8).enumerate().map(|(k, c)| {
                let rot = Quat::from_euler(EulerRot::YXZ, k as f32, 0.3 * k as f32, 0.2);
                Body::new(Vec3::new(c.center.x, 2.0, c.center.z), rot, Vec3::splat(0.8), 30.0)
            }).collect();
            run(&mut world, &mut bodies, 5.0);
            for (k, b) in bodies.iter().enumerate() {
                assert!(b.asleep && tilt(b) < 0.02 && (b.pos.y - 0.4).abs() < 0.01, "{tiling:?} cube {k}: {b:?} tilt {}", tilt(b));
            }
        }
    }

    #[test]
    fn box_on_box_contact() {
        let a = Frame::new(Vec3::new(0.1, 0.95, 0.0), Quat::from_rotation_y(0.3), Vec3::splat(0.5));
        let b = Frame::new(Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.5));
        let mut points = Vec::new();
        box_box(&a, &b, &mut points);
        assert!(points.len() >= 4, "{points:?}");
        for p in &points {
            let depth = (p.b - p.a).dot(p.n);
            assert!(p.n.y > 0.999 && (depth - 0.05).abs() < 1e-4, "{p:?}");
        }
    }

    fn player_at(pos: Vec3, yaw: f32) -> Player {
        let mut p = Player::default();
        p.pos = pos;
        p.yaw = yaw;
        p.mode = MoveMode::Walk;
        p
    }

    /// The player's physics against cubes: one step of the player, what
    /// that does to the cubes, then a step of the cubes.
    fn play(
        world: &mut CollisionWorld,
        bodies: &mut [Body],
        p: &mut Player,
        input: MoveInput,
        seconds: f32,
        mut check: impl FnMut(&Player, &[Body]),
    ) {
        let settings = crate::PlayerSettings::default();
        let mut solver = Solver::default();
        for _ in 0..(seconds / DT) as usize {
            world.boxes = bodies.iter().map(Body::obb).collect();
            player::step(p, world, &settings, input, DT);
            press(bodies, &p.touches, |k| Some(k as usize), CHARACTER_MASS, PUSH_FORCE, DT);
            let ch = Character { pos: p.pos, half: HALF, radius: RADIUS, vel: p.vel };
            solver.step(bodies, world, &[ch], DT);
            check(p, bodies);
        }
    }

    #[test]
    fn players_stand_on_cubes_and_push_them() {
        let mut world = CollisionWorld::new(floor(16, 1.0, 0.0), 1.0);
        // Dropped onto a cube: lands on top.
        let mut bodies = [cube(Vec3::new(0.0, 0.5, 0.0), 1.0)];
        let mut p = player_at(Vec3::new(0.1, 2.5, 0.1), 0.0);
        play(&mut world, &mut bodies, &mut p, MoveInput::default(), 1.5, |_, _| {});
        let on_top = (p.pos.y - (1.0 + HALF + RADIUS)).abs() < 0.02;
        assert!(p.grounded && p.ground_body == Some(0) && on_top, "{:?} {:?}", p.pos, p.ground_body);
        assert!(bodies[0].pos.distance(Vec3::new(0.0, 0.5, 0.0)) < 0.02, "the cube moved: {:?}", bodies[0]);

        // Walking into one along x pushes it along.
        let mut bodies = [cube(Vec3::new(1.5, 0.5, 0.0), 1.0)];
        let mut p = player_at(Vec3::new(0.0, HALF + RADIUS, 0.0), -std::f32::consts::FRAC_PI_2);
        let walk = MoveInput { dir: Vec2::Y, ..default() };
        play(&mut world, &mut bodies, &mut p, walk, 2.5, |p, bodies| {
            let b = bodies[0].obb();
            let (ps, pb) = closest_segment_box(p.pos - Vec3::Y * HALF, p.pos + Vec3::Y * HALF, &b);
            assert!(ps.distance(pb) > RADIUS - 0.05, "player inside the cube: {} vs {:?}", p.pos, b);
        });
        let b = &bodies[0];
        assert!(b.pos.x > 7.0 && b.pos.z.abs() < 0.5 && tilt(b) < 0.05, "barely moved: {b:?}");
        assert!(p.pos.x > 5.5, "the player didn't keep up: {}", p.pos);
    }

    #[test]
    fn heavy_cubes_wont_budge_and_tip_when_stood_on_their_overhang() {
        // A 2 m cube (240 kg) is too heavy to shove far.
        let mut world = CollisionWorld::new(floor(10, 1.0, 0.0), 1.0);
        let mut bodies = [cube(Vec3::new(1.5, 1.0, 0.0), 2.0)];
        let mut p = player_at(Vec3::new(0.0, HALF + RADIUS, 0.0), -std::f32::consts::FRAC_PI_2);
        play(&mut world, &mut bodies, &mut p, MoveInput { dir: Vec2::Y, ..default() }, 2.0, |_, _| {});
        let light = PUSH_FORCE > DYNAMIC_FRICTION * GRAVITY / bodies[0].inv_mass;
        assert!(light || bodies[0].pos.x < 2.5, "shoved a heavy cube to {}", bodies[0].pos);

        // A cube sticking out over a step, stood on at its outer end, tips.
        let mut tris = block(Vec3::new(-6.0, -2.0, -6.0), Vec3::new(0.0, 0.0, 6.0));
        tris.extend(floor(6, 1.0, -2.0));
        let mut world = CollisionWorld::new(tris, 1.0);
        let mut bodies = [cube(Vec3::new(-0.3, 0.5, 0.0), 1.0)];
        let mut p = player_at(Vec3::new(0.15, 1.0 + HALF + RADIUS + 0.05, 0.0), 0.0);
        play(&mut world, &mut bodies, &mut p, MoveInput::default(), 2.0, |_, _| {});
        assert!(bodies[0].pos.y < -0.5, "didn't tip under the player's weight: {:?}", bodies[0]);
    }
}
