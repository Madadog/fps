//! Warps: flat rectangles that come in pairs, the two of a pair the same
//! size, and whatever goes into one comes out of the matching place on the
//! other, going the matching way.
//!
//! Each end of a pair is a [`Gate`]: its middle, how it's turned, and half
//! its width and half its length. In its own axes x is across it, y along
//! it (up, for one stood like a door) and z out of its front; it has no
//! thickness. Going into the front of one end, something comes out of the
//! front of the other; into the back, out of the back. A point `(x, y, z)`
//! in the one's axes is `(-x, y, -z)` in the other's (half a turn about
//! its own y), so what's on the right going in is on the right coming out,
//! one laid face up on the floor and one hung face out on a wall are a hole
//! in the floor that lets out of the wall, and two stood face to face are a
//! doorway walked through and on. That's a rigid move, a [`Map`] (a turn
//! and a shift): positions go through [`Map::point`], directions and speeds
//! through [`Map::dir`], how things are turned through [`Map::rot`], the
//! frame of something that stands through [`Map::frame`].
//!
//! Both faces of an end can be gone into, if it's open: a one-way pair's
//! second end is closed, and nothing goes into it (things, rays and bodies
//! go through its plane as if it weren't there). An end whose twin is gone
//! is closed too.
//!
//! A thing goes through when its middle (one point that decides which side
//! it's on) crosses an open end's plane inside its rectangle
//! ([`Warps::pass`]); it's then at the other end, all of it at once, where
//! [`Passage::landed`] puts it: a hair out of the far end's plane, so its
//! next step on outwards never takes it straight back. Nothing is ever in
//! two places.
//!
//! An open end is also a hole in whatever's behind it ([`Warps::beyond`]),
//! for whatever is in front of it: a contact, or a ray's hit, doesn't count
//! when the straight line from the body's middle (or the ray's start) to it
//! goes through the end's rectangle. So one laid on the floor lets what
//! stands on it sink into the floor until its middle is through. A plain
//! ray stops at the first open end in its way ([`Warps::stop`]: what's
//! straight on behind isn't what's really there); [`Warps::legs`] follows a
//! line on through, up to [`MOST`] ends in a row.
//!
//! An end may be moving (carried, falling): [`Gate::vel`] and
//! [`Gate::spin`] are how, and [`Gate::carry`] is how it's moved since the
//! ends were last set, so that what its plane swept over in that time goes
//! through it too ([`Warps::swept`], [`Warps::pass_swept`]).

use std::ops::Index;

use bevy_math::{Mat3, Quat, Vec2, Vec3, Vec3Swizzles};

use crate::pull::Frame;

/// The most ends a line is followed through, one after another
/// ([`Warps::legs`]).
pub const MOST: usize = 4;

/// What's gone through is put at least this far (m) out of the far end's
/// plane ([`Passage::landed`]): a millimetre, many times the grain of a
/// position half a kilometre out.
pub const CLEAR: f32 = 1e-3;

/// A surface this near (m) an open end's plane, in front of it, is taken to
/// be flush with it: it's in the end's hole ([`Warps::beyond`]), and a plain
/// ray stops this far short of the end ([`Warps::stop`]), so it never meets
/// what the end is flat on.
pub const FLUSH: f32 = 1e-3;

/// The hole ([`Warps::beyond`]) is this much (m) smaller than the end every
/// way, so what an end stands on, along its bottom edge, is never taken for
/// being in it.
pub const HOLE_INSET: f32 = 0.02;

/// But along an end's foot (the low end of its length) the hole reaches
/// this far (m) past it: an end flat on a wall with its foot on the floor
/// has no sill of the wall left under its hole, for what slides along the
/// floor into it to catch on.
pub const HOLE_FOOT: f32 = 0.003;

/// A rigid move: turned by `turn` about the world's origin, then shifted by
/// `shift`. Going into a warp ([`Warps::map`]), or a warp's own move since
/// it was last seen ([`Gate::carry`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Map {
    pub turn: Quat,
    pub shift: Vec3,
}

impl Default for Map {
    fn default() -> Self {
        Map::SAME
    }
}

impl Map {
    /// Nothing moved.
    pub const SAME: Map = Map { turn: Quat::IDENTITY, shift: Vec3::ZERO };

    /// What takes something at `from` (a place and a turn) to `to`, riding
    /// along with it; exactly [`Map::SAME`] if they're the same to the last
    /// bit.
    pub fn between(from: (Vec3, Quat), to: (Vec3, Quat)) -> Map {
        if from == to {
            return Map::SAME;
        }
        let turn = (to.1 * from.1.inverse()).normalize();
        Map { turn, shift: to.0 - turn * from.0 }
    }

    /// Whether it's [`Map::SAME`].
    pub fn is_same(&self) -> bool {
        *self == Map::SAME
    }

    /// Where `p` goes.
    pub fn point(&self, p: Vec3) -> Vec3 {
        self.turn * p + self.shift
    }

    /// Which way a direction (or a speed) goes.
    pub fn dir(&self, v: Vec3) -> Vec3 {
        self.turn * v
    }

    /// How something turned `q` is turned after it.
    pub fn rot(&self, q: Quat) -> Quat {
        (self.turn * q).normalize()
    }

    /// The frame of something that stands, after it (see [`crate::pull`]):
    /// up for it may no longer be up where it is (in through a floor, out
    /// through a wall), and it's brought round again as it goes on.
    pub fn frame(&self, f: Frame) -> Frame {
        Frame(self.rot(f.0))
    }

    /// The move back.
    pub fn inverse(&self) -> Map {
        let turn = self.turn.inverse();
        Map { turn, shift: -(turn * self.shift) }
    }

    /// This one, then `next`.
    pub fn then(&self, next: Map) -> Map {
        Map { turn: (next.turn * self.turn).normalize(), shift: next.turn * self.shift + next.shift }
    }
}

/// One end of a pair, as the world has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    /// Its middle, and how it's turned: x across it, y along it, z out of
    /// its front.
    pub pos: Vec3,
    pub rot: Quat,
    /// Half its width and half its length (m).
    pub half: Vec2,
    /// Which of [`Warps::gates`] is the other end ([`Gate::NONE`]: none).
    pub twin: u32,
    /// Whether it can be gone into (a one-way pair's second end can't).
    pub open: bool,
    /// How it's moving (one carried, or falling): how fast its middle is
    /// going, and how it's turning (rad/s about each axis).
    pub vel: Vec3,
    pub spin: Vec3,
    /// Whose it is (the game's entity, as bits).
    pub id: u64,
    /// How it's moved since the ends were last set ([`Map::SAME`], exactly,
    /// for one that hasn't): `carry.point(p)` is where `p` would be now had
    /// it ridden along with it.
    pub carry: Map,
}

impl Gate {
    /// The twin of an end that hasn't one.
    pub const NONE: u32 = u32::MAX;

    /// An end at `pos` turned `rot`, `half` its size each way: open, still,
    /// with no twin yet (so nothing goes into it until it has one).
    pub fn new(pos: Vec3, rot: Quat, half: Vec2) -> Gate {
        Gate { pos, rot, half, twin: Gate::NONE, open: true, vel: Vec3::ZERO, spin: Vec3::ZERO, id: 0, carry: Map::SAME }
    }

    /// Which way its front faces.
    pub fn normal(&self) -> Vec3 {
        self.rot * Vec3::Z
    }

    /// How far in front of its plane `p` is (below nought: behind it).
    pub fn front(&self, p: Vec3) -> f32 {
        self.normal().dot(p - self.pos)
    }

    /// `p` in its own axes.
    pub fn local(&self, p: Vec3) -> Vec3 {
        self.rot.inverse() * (p - self.pos)
    }

    /// A point in its own axes, in the world.
    pub fn out(&self, l: Vec3) -> Vec3 {
        self.pos + self.rot * l
    }

    /// Its corners, round from the one at minus x and minus y.
    pub fn corners(&self) -> [Vec3; 4] {
        let h = self.half;
        [Vec3::new(-h.x, -h.y, 0.0), Vec3::new(h.x, -h.y, 0.0), Vec3::new(h.x, h.y, 0.0), Vec3::new(-h.x, h.y, 0.0)].map(|l| self.out(l))
    }

    /// How fast the point of it at `p` is going.
    pub fn point_velocity(&self, p: Vec3) -> Vec3 {
        self.vel + self.spin.cross(p - self.pos)
    }

    /// Whether it's moved since the ends were last set.
    pub fn moved(&self) -> bool {
        !self.carry.is_same()
    }
}

/// How thick (m) the bars of a frame round an end `size` big are: about 6
/// cm, more for big ones.
pub fn bar_thickness(size: Vec2) -> f32 {
    (size.max_element() * 0.02).clamp(0.06, 0.16)
}

/// The four bars of a frame `thick` round an end `half` its size each way,
/// in its own axes: each one's middle and half its size. Their inner faces
/// are the end's edges; the side ones reach over the corners.
pub fn bars(half: Vec2, thick: f32) -> [(Vec3, Vec3); 4] {
    let t = thick * 0.5;
    let side = Vec3::new(t, half.y + thick, t);
    let end = Vec3::new(half.x, t, t);
    [
        (Vec3::new(-(half.x + t), 0.0, 0.0), side),
        (Vec3::new(half.x + t, 0.0, 0.0), side),
        (Vec3::new(0.0, -(half.y + t), 0.0), end),
        (Vec3::new(0.0, half.y + t, 0.0), end),
    ]
}

/// The way an end stands that faces `front` (a unit vector), its length
/// along `up` (as near as can be, square to `front`): stood like a door
/// where up is up. If it faces nearly along `up`, its length is along
/// `along` instead (a floor's, say: the way north).
pub fn facing(front: Vec3, up: Vec3, along: Vec3) -> Quat {
    let z = front.normalize_or(Vec3::Z);
    let pick = if z.dot(up).abs() > 0.99 { along } else { up };
    let y = (pick - z * pick.dot(z)).try_normalize().unwrap_or_else(|| z.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z)).normalize()
}

/// Going through an end ([`Warps::pass`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    /// The end gone into, and the other end, by their places in
    /// [`Warps::gates`].
    pub gate: u32,
    pub twin: u32,
    /// How far along the way it went in (0..1).
    pub t: f32,
    /// Where on the end it went in.
    pub at: Vec3,
    /// From this side to the other.
    pub map: Map,
    /// Into its front (and out of the other's), or its back.
    pub front: bool,
    /// The two ends, as they were.
    ends: [Gate; 2],
}

impl Passage {
    /// The end gone into.
    pub fn entrance(&self) -> &Gate {
        &self.ends[0]
    }

    /// The end come out of.
    pub fn exit(&self) -> &Gate {
        &self.ends[1]
    }

    /// Where `p` is on the other side.
    pub fn point(&self, p: Vec3) -> Vec3 {
        self.map.point(p)
    }

    /// Which way a direction goes on the other side.
    pub fn dir(&self, v: Vec3) -> Vec3 {
        self.map.dir(v)
    }

    /// How something turned `q` is turned on the other side.
    pub fn rot(&self, q: Quat) -> Quat {
        self.map.rot(q)
    }

    /// The frame of something that stands, on the other side.
    pub fn frame(&self, f: Frame) -> Frame {
        self.map.frame(f)
    }

    /// How fast something going at `v` is going on the other side: as it
    /// went in against the end it went into, coming out with the other
    /// end's own motion added (exactly `map.dir(v)`, both ends still).
    pub fn vel(&self, v: Vec3) -> Vec3 {
        let [a, b] = &self.ends;
        self.map.dir(v - a.point_velocity(self.at)) + b.point_velocity(self.map.point(self.at))
    }

    /// Where `p` (on the far side of the end it went into) is put on the
    /// other side: [`Passage::point`], out of the other end's plane by at
    /// least [`CLEAR`] on the side it comes out of (pushed out that far if
    /// it was nearer). From there, going on outwards never takes it back,
    /// and going back over the plane does.
    pub fn landed(&self, p: Vec3) -> Vec3 {
        clear_of(&self.ends[1], self.map.point(p), self.front)
    }

    /// Where what was going in is stopped short of the end instead, if the
    /// way through's blocked: where it met it ([`Passage::at`]), out of its
    /// plane by at least [`CLEAR`] on the side it came from. From there,
    /// going on in goes through, and so does [`Passage::landed`].
    pub fn short(&self) -> Vec3 {
        clear_of(&self.ends[0], self.at, self.front)
    }
}

/// `q` out of end `g`'s plane by at least [`CLEAR`] in front of it (or
/// behind it, if not `front`), pushed out that far if it was nearer.
fn clear_of(g: &Gate, mut q: Vec3, front: bool) -> Vec3 {
    let (n, side) = (g.normal(), if front { 1.0 } else { -1.0 });
    // (Pushed by what it's short, and a little more each time the sum rounds
    // it short again: far from the middle of the world, a step smaller than
    // a position's grain is no step at all.)
    let mut extra = 0.0;
    for _ in 0..8 {
        let d = g.front(q) * side;
        if d >= CLEAR {
            break;
        }
        q += n * (side * (CLEAR - d + extra));
        extra = if extra == 0.0 { CLEAR * 0.01 } else { extra * 2.0 };
    }
    q
}

/// Part of a body reaching through an open end ([`Warps::reaching`]): the
/// part on the other side of the end's plane from its middle, inside the
/// rectangle, is at the far end, and meets what's there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    /// The end, and the other end, by their places in [`Warps::gates`].
    pub gate: u32,
    pub twin: u32,
    /// From the body's side to the far side, and back.
    pub map: Map,
    pub back: Map,
    /// Which way out of the other end's plane the part that's through is
    /// (a unit vector), and that end's middle.
    pub out: Vec3,
    pub at: Vec3,
}

/// What the part of a body through an end meets at the far end is met
/// where it's more than this (m) out of the far end's plane
/// ([`Reach::cut`]): twice [`FLUSH`], so what's met at the edge of what's
/// cut off is past the near end by more than [`FLUSH`] ([`Warps::past`]),
/// however the sums round.
pub const CUT: f32 = 2.0 * FLUSH;

impl Reach {
    /// How far `p` (on the far side) is out of the other end's plane, the
    /// way the part that's through is (below nought: the other way).
    pub fn out_of(&self, p: Vec3) -> f32 {
        self.out.dot(p - self.at)
    }

    /// The part of triangle `t` (on the far side) that's more than [`CUT`]
    /// out of the other end's plane the way the part through is: none, all
    /// of it, or what's left of it cut along a line, as one or two triangles
    /// turned the same way (none so thin as to have no way out), each given
    /// to `keep`. So not what the other end's flat on, nor what's behind it.
    pub fn cut(&self, t: [Vec3; 3], mut keep: impl FnMut([Vec3; 3])) {
        let s = t.map(|p| self.out_of(p) - CUT);
        if s.iter().all(|d| *d >= 0.0) {
            keep(t);
            return;
        }
        if s.iter().all(|d| *d < 0.0) {
            return;
        }
        let (mut left, mut n) = ([Vec3::ZERO; 4], 0);
        for k in 0..3 {
            let (j, a, b) = ((k + 1) % 3, s[k], s[(k + 1) % 3]);
            if a >= 0.0 {
                left[n] = t[k];
                n += 1;
            }
            if (a >= 0.0) != (b >= 0.0) {
                left[n] = t[k] + (t[j] - t[k]) * (a / (a - b));
                n += 1;
            }
        }
        for piece in [[left[0], left[1], left[2]], [left[0], left[2], left[3]]].into_iter().take(n - 2) {
            if (piece[1] - piece[0]).cross(piece[2] - piece[0]).length_squared() > 1e-12 {
                keep(piece);
            }
        }
    }
}

/// A piece of a straight line followed through the warps ([`Warps::legs`]),
/// in the space it's really in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leg {
    pub from: Vec3,
    pub to: Vec3,
    /// From the first leg's space to this one's: `map.dir(d)` is which way
    /// the line runs here, if it ran along `d` at first.
    pub map: Map,
    /// How far the line had come before this leg (m).
    pub before: f32,
    /// The end this leg ends by going into (None: the last, which ends
    /// where the line does; or one cut short, see [`Legs::cut`]).
    pub gate: Option<u32>,
}

impl Default for Leg {
    fn default() -> Self {
        Leg { from: Vec3::ZERO, to: Vec3::ZERO, map: Map::SAME, before: 0.0, gate: None }
    }
}

impl Leg {
    pub fn length(&self) -> f32 {
        self.from.distance(self.to)
    }

    /// Which way it runs (a unit vector; nought if it's no length).
    pub fn dir(&self) -> Vec3 {
        (self.to - self.from).normalize_or_zero()
    }

    /// The point `t` of the way along it.
    pub fn at(&self, t: f32) -> Vec3 {
        self.from.lerp(self.to, t)
    }
}

/// A straight line followed through the warps, leg by leg (at least one,
/// at most [`MOST`] + 1): no allocation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Legs {
    legs: [Leg; MOST + 1],
    len: usize,
    cut: bool,
}

impl Legs {
    fn new(first: Leg) -> Legs {
        let mut legs = [Leg::default(); MOST + 1];
        legs[0] = first;
        Legs { legs, len: 1, cut: false }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// Never: there's always the first leg.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn first(&self) -> &Leg {
        &self.legs[0]
    }

    pub fn last(&self) -> &Leg {
        &self.legs[self.len - 1]
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Leg> {
        self.as_slice().iter()
    }

    pub fn as_slice(&self) -> &[Leg] {
        &self.legs[..self.len]
    }

    /// How many ends it went through.
    pub fn passed(&self) -> usize {
        self.len - 1
    }

    /// Whether it went into more ends in a row than are followed: its last
    /// leg ends at the one it would have gone into next (that's its
    /// `gate`), short of where the line would have ended.
    pub fn cut(&self) -> bool {
        self.cut
    }
}

impl Index<usize> for Legs {
    type Output = Leg;
    fn index(&self, k: usize) -> &Leg {
        &self.as_slice()[k]
    }
}

impl<'a> IntoIterator for &'a Legs {
    type Item = &'a Leg;
    type IntoIter = std::slice::Iter<'a, Leg>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Where a way crosses an end's plane, inside its rectangle.
#[derive(Clone, Copy, Debug)]
struct Crossing {
    /// How far along (0..1; a hair over, if the way ends short of the plane
    /// by no more than it was let).
    t: f32,
    /// Where, in the end's own axes.
    at: Vec2,
    /// From in front of it.
    front: bool,
    /// How far from the plane the way starts and ends, on the side it
    /// starts (the end below nought: past it).
    near: f32,
    far: f32,
}

/// All the warps' ends in a world (none, in most).
#[derive(Clone, Debug, Default)]
pub struct Warps {
    gates: Vec<Gate>,
    /// Each one's front, and its turn undone, worked out once.
    normals: Vec<Vec3>,
    unturns: Vec<Quat>,
}

impl Warps {
    /// The ends from now on (their twins by their places among them).
    pub fn set(&mut self, gates: Vec<Gate>) {
        self.normals = gates.iter().map(Gate::normal).collect();
        self.unturns = gates.iter().map(|g| g.rot.inverse()).collect();
        self.gates = gates;
    }

    /// Pairs of ends, each two the twins of each other (as they're given:
    /// open or not, still or moving).
    pub fn with_pairs(pairs: &[(Gate, Gate)]) -> Warps {
        let mut gates = Vec::with_capacity(pairs.len() * 2);
        for (k, (a, b)) in pairs.iter().enumerate() {
            let i = 2 * k as u32;
            gates.push(Gate { twin: i + 1, ..*a });
            gates.push(Gate { twin: i, ..*b });
        }
        let mut warps = Warps::default();
        warps.set(gates);
        warps
    }

    /// No ends at all: what's only for warps can be skipped.
    pub fn is_empty(&self) -> bool {
        self.gates.is_empty()
    }

    pub fn gates(&self) -> &[Gate] {
        &self.gates
    }

    pub fn gate(&self, i: u32) -> Option<&Gate> {
        self.gates.get(i as usize)
    }

    /// Whether end `i` can be gone into: it's open, and its twin's there.
    pub fn open(&self, i: u32) -> bool {
        self.gates.get(i as usize).is_some_and(|g| g.open && g.twin != i && (g.twin as usize) < self.gates.len())
    }

    /// The end that's the game's `id`.
    pub fn find(&self, id: u64) -> Option<u32> {
        self.gates.iter().position(|g| g.id == id).map(|k| k as u32)
    }

    /// From end `i`'s side to its twin's (going into it): out of the twin's
    /// axes, half a turn about y, into its own. [`Map::SAME`] if it has no
    /// twin.
    pub fn map(&self, i: u32) -> Map {
        let Some(g) = self.gates.get(i as usize) else { return Map::SAME };
        let Some(t) = self.gates.get(g.twin as usize).filter(|_| g.twin != i) else { return Map::SAME };
        let turn = (t.rot * Quat::from_xyzw(0.0, 1.0, 0.0, 0.0) * g.rot.inverse()).normalize();
        Map { turn, shift: t.pos - turn * g.pos }
    }

    /// Where the way from `from` to `to` crosses end `i`'s plane inside its
    /// rectangle (shrunk by `inset`, but along its foot: [`HOLE_FOOT`]), from
    /// either side. A way that starts
    /// on the plane (exactly) is taken to be on the side its end is, and
    /// doesn't cross it; one that ends on it does, and so does one that
    /// ends `slack` or less short of it, going towards it (or, if `flush`,
    /// going any way: one that starts that near it too). One that ends
    /// short of it is taken to meet it where it ends (going on to the
    /// plane, a way that only grazes it would be taken far off).
    fn cross(&self, i: usize, from: Vec3, to: Vec3, slack: f32, inset: f32, flush: bool) -> Option<Crossing> {
        let (g, n) = (&self.gates[i], self.normals[i]);
        let (da, db) = (n.dot(from - g.pos), n.dot(to - g.pos));
        let front = da > 0.0;
        let (near, far) = if front { (da, db) } else { (-da, -db) };
        if !(near > 0.0 && far <= slack && (far < near || flush)) {
            return None;
        }
        let t = if far <= 0.0 { near / (near - far) } else { 1.0 };
        let un = self.unturns[i];
        let (la, lb) = ((un * (from - g.pos)).xy(), (un * (to - g.pos)).xy());
        let at = la + (lb - la) * t;
        let half = (g.half - Vec2::splat(inset)).max(Vec2::ZERO);
        // (A hole reaches a little past its end's foot: [`HOLE_FOOT`].)
        let foot = if inset > 0.0 { g.half.y + HOLE_FOOT } else { half.y };
        (at.x.abs() <= half.x && at.y <= half.y && at.y >= -foot).then_some(Crossing { t, at, front, near, far })
    }

    /// Going through end `i`, crossed so.
    fn passage(&self, i: u32, c: Crossing) -> Passage {
        let g = self.gates[i as usize];
        let at = g.out(c.at.extend(0.0));
        Passage { gate: i, twin: g.twin, t: c.t, at, map: self.map(i), front: c.front, ends: [g, self.gates[g.twin as usize]] }
    }

    /// The first open end (nearest `from`) the way from `from` to `to`
    /// goes through, against the ends where they are now. For whatever
    /// moves in steps of its own within a frame, the player's and the
    /// creatures' bodies: [`Warps::swept`] once at the start of the frame
    /// for what the ends' own moves swept over, then this for each step
    /// (with the ends' moves added to each step instead, an end moving away
    /// would be outrun by them, and a body really crossing it missed).
    pub fn pass(&self, from: Vec3, to: Vec3) -> Option<Passage> {
        if self.gates.is_empty() {
            return None;
        }
        let mut best: Option<(u32, Crossing)> = None;
        for i in 0..self.gates.len() {
            if !self.open(i as u32) {
                continue;
            }
            if let Some(c) = self.cross(i, from, to, 0.0, 0.0, false)
                && best.is_none_or(|(_, b)| c.t < b.t)
            {
                best = Some((i as u32, c));
            }
        }
        best.map(|(i, c)| self.passage(i, c))
    }

    /// The first open end that moved since the ends were last set and,
    /// moving, went over `p` (standing still where it is): the way from
    /// where `p` would be had it ridden along with the end
    /// ([`Gate::carry`]) to where it is crosses it, as [`Warps::pass`]
    /// sees it. (A falling one that lands over a crate smaller than it: the
    /// crate goes through.) For those that step in steps of their own: once
    /// at the start of a frame's steps, then [`Warps::pass`] for each.
    pub fn swept(&self, p: Vec3) -> Option<Passage> {
        if self.gates.is_empty() {
            return None;
        }
        let mut best: Option<(u32, Crossing)> = None;
        for (i, g) in self.gates.iter().enumerate() {
            if !g.moved() || !self.open(i as u32) {
                continue;
            }
            if let Some(c) = self.cross(i, g.carry.point(p), p, 0.0, 0.0, false)
                && best.is_none_or(|(_, b)| c.t < b.t)
            {
                best = Some((i as u32, c));
            }
        }
        best.map(|(i, c)| self.passage(i, c))
    }

    /// [`Warps::pass`], each end that moved since the ends were last set
    /// looking at the way from where `from` would be had it ridden along
    /// with it ([`Gate::carry`]) to `to`: what it went over moving and what
    /// went over it. For what's looked at once a frame, with where it was
    /// last frame and where it is now (the simulation's bodies, stepped
    /// along with the ends). With nothing moved, exactly [`Warps::pass`].
    pub fn pass_swept(&self, from: Vec3, to: Vec3) -> Option<Passage> {
        self.pass_swept_where(from, to, |_| true)
    }

    /// [`Warps::pass_swept`], of the ends `counts` lets count (by their
    /// places in [`Warps::gates`]) only: what's let pass the others as if
    /// they weren't there (a warp's own frame its own pair, a body held
    /// where it is by a joint every one).
    pub fn pass_swept_where(&self, from: Vec3, to: Vec3, counts: impl Fn(u32) -> bool) -> Option<Passage> {
        if self.gates.is_empty() {
            return None;
        }
        let mut best: Option<(u32, Crossing)> = None;
        for (i, g) in self.gates.iter().enumerate() {
            if !self.open(i as u32) || !counts(i as u32) {
                continue;
            }
            let start = if g.moved() { g.carry.point(from) } else { from };
            if let Some(c) = self.cross(i, start, to, 0.0, 0.0, false)
                && best.is_none_or(|(_, b)| c.t < b.t)
            {
                best = Some((i as u32, c));
            }
        }
        best.map(|(i, c)| self.passage(i, c))
    }

    /// The first end the way from `from` to `to` crosses, open or not, and
    /// how far along: what's pointed at (by the gravity gun, the spawn
    /// menu's tools).
    pub fn meet(&self, from: Vec3, to: Vec3) -> Option<(u32, f32)> {
        let mut best: Option<(u32, f32)> = None;
        for i in 0..self.gates.len() {
            if let Some(c) = self.cross(i, from, to, 0.0, 0.0, false)
                && best.is_none_or(|(_, t)| c.t < t)
            {
                best = Some((i as u32, c.t));
            }
        }
        best
    }

    /// Whether `point` (a contact, a ray's hit) is beyond an open end as
    /// seen from `middle` (the middle of what touches it, a ray's start):
    /// the line between them goes through the end's rectangle (a little
    /// smaller: [`HOLE_INSET`]), so it's in the end's hole and doesn't
    /// count. A surface flush with an end, or up to [`FLUSH`] in front of
    /// it, is in its hole.
    pub fn beyond(&self, middle: Vec3, point: Vec3) -> bool {
        self.beyond_where(middle, point, |_| true)
    }

    /// [`Warps::beyond`], of the holes of the ends `counts` lets count (by
    /// their places in [`Warps::gates`]) only.
    pub fn beyond_where(&self, middle: Vec3, point: Vec3, counts: impl Fn(u32) -> bool) -> bool {
        if self.gates.is_empty() {
            return false;
        }
        (0..self.gates.len()).any(|i| self.cross(i, middle, point, FLUSH, HOLE_INSET, true).is_some() && self.open(i as u32) && counts(i as u32))
    }

    /// Whether `point` is through the open end `i` as seen from `middle`
    /// (the middle of a body that reaches through it): the line between them
    /// goes through its rectangle (a little smaller: [`HOLE_INSET`]), and
    /// `point` is more than [`FLUSH`] past its plane. What the part of a
    /// body that's through an end meets at the far end, brought back
    /// through the map, counts where it's so: the other side of
    /// [`Warps::beyond`], for one end. (Not what's flush with the far end,
    /// such as the wall it's on: that's in the far end's own hole.)
    pub fn past(&self, i: u32, middle: Vec3, point: Vec3) -> bool {
        self.open(i) && self.cross(i as usize, middle, point, -FLUSH, HOLE_INSET, false).is_some()
    }

    /// The open ends that a body whose middle is at `middle` reaches across
    /// inside their rectangles, the body being within `r` of the segment
    /// from `a` to `b` (a capsule, or what it fits in): through each, the
    /// part of it on the other side of the end's plane is at the far end
    /// ([`Reach`]). Nothing for one with its middle on an end's plane. A few
    /// sums for each end, those far off fewer.
    pub fn reaching(&self, middle: Vec3, a: Vec3, b: Vec3, r: f32) -> impl Iterator<Item = Reach> + '_ {
        (0..self.gates.len() as u32).filter_map(move |i| self.reach(i, middle, a, b, r))
    }

    /// [`Warps::reaching`], of end `i`.
    fn reach(&self, i: u32, middle: Vec3, a: Vec3, b: Vec3, r: f32) -> Option<Reach> {
        let (g, n) = (&self.gates[i as usize], self.normals[i as usize]);
        let side = n.dot(middle - g.pos);
        if side == 0.0 {
            return None;
        }
        // (Across its plane, the way from its middle...)
        let (za, zb) = (n.dot(a - g.pos), n.dot(b - g.pos));
        let near = if side > 0.0 { za.min(zb) } else { -za.max(zb) };
        if near >= r || !self.open(i) {
            return None;
        }
        // (...over its rectangle.)
        let un = self.unturns[i as usize];
        let (la, lb) = ((un * (a - g.pos)).xy(), (un * (b - g.pos)).xy());
        let (lo, hi) = (la.min(lb) - Vec2::splat(r), la.max(lb) + Vec2::splat(r));
        if lo.cmpgt(g.half).any() || hi.cmplt(-g.half).any() {
            return None;
        }
        let (map, twin) = (self.map(i), g.twin);
        // (Behind this end is in front of the other.)
        let t = &self.gates[twin as usize];
        let out = self.normals[twin as usize] * side.signum();
        Some(Reach { gate: i, twin, map, back: map.inverse(), out, at: t.pos })
    }

    /// Whether the end `i` is the end `id` (a warp's, as [`Gate::id`]) or
    /// that one's twin: of the same pair.
    pub fn of_pair(&self, i: u32, id: u64) -> bool {
        self.gate(i).is_some_and(|g| g.id == id || self.gate(g.twin).is_some_and(|t| t.id == id))
    }

    /// How far along the way from `from` to `to` a ray that doesn't go
    /// through warps stops (0..1): [`FLUSH`] short of the first open end
    /// in its way, or of one it ends within that of; None if there's none.
    /// (So it never meets what an end is flat on.)
    pub fn stop(&self, from: Vec3, to: Vec3) -> Option<f32> {
        if self.gates.is_empty() {
            return None;
        }
        let mut best: Option<Crossing> = None;
        for i in 0..self.gates.len() {
            if !self.open(i as u32) {
                continue;
            }
            if let Some(c) = self.cross(i, from, to, FLUSH, 0.0, false)
                && best.is_none_or(|b| c.t < b.t)
            {
                best = Some(c);
            }
        }
        // (Where it's that far out of the plane.)
        let c = best?;
        let t = ((c.near - FLUSH) / (c.near - c.far)).max(0.0);
        (t < 1.0).then_some(t)
    }

    /// The straight line from `from` to `to` followed through the open
    /// ends it goes into, up to [`MOST`] of them: each leg in the space it's
    /// really in (the first from `from` to the first end, the next from the
    /// matching place on the far end on, and so on), their lengths adding
    /// up to the line's (unless it's [`Legs::cut`]). With no end in the
    /// way, one leg: the line itself, exactly.
    pub fn legs(&self, from: Vec3, to: Vec3) -> Legs {
        let mut legs = Legs::new(Leg { from, to, map: Map::SAME, before: 0.0, gate: None });
        if self.gates.is_empty() {
            return legs;
        }
        let (mut a, mut b) = (from, to);
        for k in 0..=MOST {
            let Some(p) = self.pass(a, b) else { break };
            let leg = &mut legs.legs[k];
            (leg.to, leg.gate) = (p.at, Some(p.gate));
            if k == MOST {
                legs.cut = true;
                break;
            }
            let (before, map) = (leg.before + a.distance(p.at), leg.map.then(p.map));
            let start = p.landed(p.at);
            let end = start + p.map.dir(b - p.at);
            legs.legs[k + 1] = Leg { from: start, to: end, map, before, gate: None };
            legs.len += 1;
            (a, b) = (start, end);
        }
        legs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    /// A random source and numbers from it, from `lo` to `hi`.
    fn numbers(seed: u64) -> impl FnMut(f32, f32) -> f32 {
        let mut rng = crate::maze::Rng::new(seed);
        move |lo: f32, hi: f32| lo + (hi - lo) * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Any turn at all.
    fn any_turn(r: &mut impl FnMut(f32, f32) -> f32) -> Quat {
        Quat::from_xyzw(r(-1.0, 1.0), r(-1.0, 1.0), r(-1.0, 1.0), r(-1.0, 1.0)).normalize()
    }

    /// Stood like a door at `at`, its front facing `front`.
    fn door(at: Vec3, front: Vec3, half: Vec2) -> Gate {
        Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), half)
    }

    /// Lying face up at `at`, its length north.
    fn floor(at: Vec3, half: Vec2) -> Gate {
        Gate::new(at, facing(Vec3::Y, Vec3::Y, Vec3::NEG_Z), half)
    }

    const DOOR: Vec2 = Vec2::new(0.7, 1.1);

    #[test]
    fn standing_ends_are_turned_as_asked() {
        let d = door(Vec3::ZERO, Vec3::X, DOOR);
        assert!(d.normal().distance(Vec3::X) < 1e-6 && (d.rot * Vec3::Y).distance(Vec3::Y) < 1e-6);
        let f = floor(Vec3::ZERO, DOOR);
        assert!(f.normal().distance(Vec3::Y) < 1e-6 && (f.rot * Vec3::Y).distance(Vec3::NEG_Z) < 1e-6);
        // (Facing a little off straight up: still its length north.)
        let tipped = facing(Vec3::new(0.05, 1.0, 0.0).normalize(), Vec3::Y, Vec3::NEG_Z);
        assert!((tipped * Vec3::Y).distance(Vec3::NEG_Z) < 1e-3 && (tipped * Vec3::Z).y > 0.99);
    }

    #[test]
    fn the_map_takes_each_corner_to_the_matching_one_and_front_to_front() {
        let mut r = numbers(3);
        for _ in 0..200 {
            let (a, b) = (Vec3::new(r(-600.0, 600.0), r(-50.0, 50.0), r(-600.0, 600.0)), Vec3::new(r(-600.0, 600.0), r(-50.0, 50.0), r(-600.0, 600.0)));
            let half = Vec2::new(r(0.15, 6.0), r(0.15, 6.0));
            let w = Warps::with_pairs(&[(Gate::new(a, any_turn(&mut r), half), Gate::new(b, any_turn(&mut r), half))]);
            let (ga, gb, m) = (w.gates()[0], w.gates()[1], w.map(0));
            // (x, y) at one end is (-x, y) at the other: corners 0 and 1
            // change places, and 2 and 3.
            let (ca, cb) = (ga.corners(), gb.corners());
            for (k, j) in [(0, 1), (1, 0), (2, 3), (3, 2)] {
                assert!(m.point(ca[k]).distance(cb[j]) < 2e-3, "{} vs {}", m.point(ca[k]), cb[j]);
            }
            // Just behind the one (gone into its front): just in front of
            // the other; going in, coming out.
            let l = Vec3::new(r(-1.0, 1.0) * half.x, r(-1.0, 1.0) * half.y, -0.3);
            assert!(m.point(ga.out(l)).distance(gb.out(Vec3::new(-l.x, l.y, 0.3))) < 2e-3);
            assert!(m.dir(-ga.normal()).distance(gb.normal()) < 1e-5);
            // And the other way, by the other's map.
            assert!(w.map(1).point(gb.out(l)).distance(ga.out(Vec3::new(-l.x, l.y, 0.3))) < 2e-3);
        }
    }

    #[test]
    fn going_through_and_straight_back_is_going_nowhere() {
        let mut r = numbers(5);
        for _ in 0..500 {
            let half = Vec2::new(r(0.3, 4.0), r(0.3, 4.0));
            let at = |r: &mut dyn FnMut(f32, f32) -> f32| Vec3::new(r(-500.0, 500.0), r(-500.0, 500.0), r(-500.0, 500.0));
            let w = Warps::with_pairs(&[(Gate::new(at(&mut r), any_turn(&mut r), half), Gate::new(at(&mut r), any_turn(&mut r), half))]);
            let round = w.map(0).then(w.map(1));
            let p = w.gates()[0].out(Vec3::new(r(-3.0, 3.0), r(-3.0, 3.0), r(-3.0, 3.0)));
            assert!(round.point(p).distance(p) < 2e-3 && round.dir(Vec3::X).distance(Vec3::X) < 1e-5, "{}", round.point(p) - p);
            assert!(w.map(0).inverse().point(w.map(0).point(p)).distance(p) < 2e-3);
            // Stepped in and back out again.
            let g = w.gates()[0];
            let l = Vec3::new(r(-0.9, 0.9) * half.x, r(-0.9, 0.9) * half.y, 0.0);
            let (from, to) = (g.out(l + Vec3::Z * 0.2), g.out(l - Vec3::Z * 0.2));
            let there = w.pass(from, to).expect("in");
            let landed = there.landed(to);
            let back = w.pass(landed, there.point(from)).expect("back");
            assert!(back.gate == 1 && back.landed(there.point(from)).distance(from) < 5e-3);
        }
    }

    #[test]
    fn a_doorway_stood_face_to_face_carries_a_walker_straight_on() {
        // Ends 10 m apart along z, facing each other; a walker coming the
        // other way into the back of the first, a little to the right of
        // its middle: out of the back of the second, on along the same
        // line, 10 m on, its right still to its right.
        let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::NEG_Z, DOOR), door(Vec3::new(0.0, 1.1, -10.0), Vec3::Z, DOOR));
        let w = Warps::with_pairs(&[(a, b)]);
        let (step, mut p, mut through) = (Vec3::NEG_Z * 0.07, Vec3::new(0.3, 1.0, 5.0), 0);
        for _ in 0..200 {
            let to = p + step;
            match w.pass(p, to) {
                Some(passage) => {
                    assert!(passage.gate == 0 && !passage.front && passage.dir(step).distance(step) < 1e-6);
                    p = passage.landed(to);
                    through += 1;
                }
                None => p = to,
            }
        }
        let straight = Vec3::new(0.3, 1.0, 5.0) + step * 200.0 - Vec3::Z * 10.0;
        assert!(through == 1 && p.distance(straight) < 2e-3, "{through}: {p} vs {straight}");
    }

    #[test]
    fn a_hole_in_the_floor_that_lets_out_of_a_wall_turns_down_into_out_of_the_wall() {
        let (hole, wall) = (floor(Vec3::ZERO, DOOR), door(Vec3::new(20.0, 1.5, 3.0), Vec3::X, DOOR));
        let w = Warps::with_pairs(&[(hole, wall)]);
        let m = w.map(0);
        assert!(m.dir(Vec3::NEG_Y).distance(Vec3::X) < 1e-6, "{}", m.dir(Vec3::NEG_Y));
        // Falling in: out of the wall, going out from it as fast; a crate
        // that fell in bottom first comes out bottom first, its top
        // towards the wall; and to the right of where it fell in is to the
        // right of where it comes out.
        let p = w.pass(Vec3::new(0.2, 0.3, -0.4), Vec3::new(0.2, -0.1, -0.4)).expect("fell in");
        let out = p.landed(Vec3::new(0.2, -0.1, -0.4));
        assert!(out.distance(Vec3::new(20.1, 1.9, 3.2)) < 1e-4 && p.vel(Vec3::NEG_Y * 5.0).distance(Vec3::X * 5.0) < 1e-5, "{out}");
        assert!((p.rot(Quat::IDENTITY) * Vec3::Y).distance(Vec3::NEG_X) < 1e-5);
        // A body's frame: up for it is now along the wall (and brought
        // round again as it goes on: see the game's player).
        assert!(p.frame(Frame::LEVEL).up().distance(Vec3::NEG_X) < 1e-5);
    }

    #[test]
    fn beside_the_rectangle_or_along_the_plane_nothing_passes() {
        let w = Warps::with_pairs(&[(door(Vec3::ZERO, Vec3::Z, DOOR), door(Vec3::new(30.0, 0.0, 0.0), Vec3::Z, DOOR))]);
        let through = |from: Vec3, to: Vec3| w.pass(from, to).is_some();
        assert!(through(Vec3::new(0.69, 1.09, 0.5), Vec3::new(0.69, 1.09, -0.5)));
        assert!(!through(Vec3::new(0.71, 0.0, 0.5), Vec3::new(0.71, 0.0, -0.5)));
        assert!(!through(Vec3::new(0.0, -1.11, 0.5), Vec3::new(0.0, -1.11, -0.5)));
        // Along the plane: in front of it, behind it, in it.
        for z in [0.1, -0.1, 0.0] {
            assert!(!through(Vec3::new(-2.0, 0.3, z), Vec3::new(2.0, 0.3, z)), "{z}");
        }
        // Starting on it is starting on the side it goes to; ending on it
        // is going through.
        assert!(!through(Vec3::new(0.1, 0.2, 0.0), Vec3::new(0.1, 0.2, -0.3)));
        assert!(through(Vec3::new(0.1, 0.2, 0.3), Vec3::new(0.1, 0.2, 0.0)));
        // Short of it, past it, or from behind going away: not.
        assert!(!through(Vec3::new(0.1, 0.2, 0.5), Vec3::new(0.1, 0.2, 0.01)));
        assert!(!through(Vec3::new(0.1, 0.2, -0.1), Vec3::new(0.1, 0.2, -0.5)));
    }

    #[test]
    fn closed_ends_and_ends_without_twins_are_never_gone_into() {
        let (a, b) = (door(Vec3::ZERO, Vec3::Z, DOOR), door(Vec3::new(9.0, 0.0, 0.0), Vec3::Z, DOOR));
        let one_way = Warps::with_pairs(&[(a, Gate { open: false, ..b })]);
        let (into_a, into_b) = ((Vec3::new(0.0, 0.0, 0.3), Vec3::new(0.0, 0.0, -0.3)), (Vec3::new(9.0, 0.0, 0.3), Vec3::new(9.0, 0.0, -0.3)));
        assert!(one_way.pass(into_a.0, into_a.1).is_some_and(|p| p.gate == 0 && p.twin == 1));
        assert!(one_way.pass(into_b.0, into_b.1).is_none() && one_way.stop(into_b.0, into_b.1).is_none());
        assert!(!one_way.beyond(into_b.0, into_b.1) && one_way.beyond(into_a.0, into_a.1));
        // But it's there to point at.
        assert_eq!(one_way.meet(into_b.0, into_b.1).map(|m| m.0), Some(1));
        let mut lone = Warps::default();
        lone.set(vec![a, Gate { twin: 7, ..b }, Gate { twin: 2, ..door(Vec3::new(20.0, 0.0, 0.0), Vec3::Z, DOOR) }]);
        for k in 0..3 {
            let x = [0.0, 9.0, 20.0][k];
            assert!(lone.pass(Vec3::new(x, 0.0, 0.3), Vec3::new(x, 0.0, -0.3)).is_none() && !lone.open(k as u32));
        }
        assert!(lone.map(0).is_same() && lone.legs(into_a.0, into_a.1).len() == 1);
    }

    #[test]
    fn no_warps_is_no_change_to_the_last_bit() {
        let w = Warps::default();
        let (from, to) = (Vec3::new(0.1, -3.7, 1e-7), Vec3::new(-0.0, 1e9, 3.3));
        let legs = w.legs(from, to);
        assert_eq!(legs.len(), 1);
        assert!(legs[0].from.to_array().map(f32::to_bits) == from.to_array().map(f32::to_bits));
        assert!(legs[0].to.to_array().map(f32::to_bits) == to.to_array().map(f32::to_bits));
        assert!(legs[0].map == Map::SAME && legs[0].gate.is_none() && legs[0].before == 0.0 && !legs.cut());
        assert!(w.pass(from, to).is_none() && w.swept(to).is_none() && w.stop(from, to).is_none() && !w.beyond(from, to));
        // With ends elsewhere, a line that meets none is still itself.
        let far = Warps::with_pairs(&[(door(Vec3::splat(100.0), Vec3::Z, DOOR), door(Vec3::splat(-100.0), Vec3::Z, DOOR))]);
        let legs = far.legs(from, Vec3::new(4.0, 5.0, 6.0));
        assert!(legs.len() == 1 && legs[0].from == from && legs[0].to == Vec3::new(4.0, 5.0, 6.0));
    }

    /// Random pairs of ends turned every which way, 500 m out (where a
    /// position's grain is 3e-5 m), apart; and ways through the first of
    /// each, from either side, a step long, ending within its rectangle.
    fn awkward(seed: u64, n: usize) -> Vec<(Warps, Vec3, Vec3)> {
        let mut r = numbers(seed);
        let mut out = Vec::new();
        while out.len() < n {
            let half = Vec2::new(r(0.2, 3.0), r(0.2, 3.0));
            let out_there = |r: &mut dyn FnMut(f32, f32) -> f32| Vec3::new(r(-1.0, 1.0), r(-1.0, 1.0), r(-1.0, 1.0)).normalize_or(Vec3::X) * 500.0;
            let a = Gate::new(out_there(&mut r), any_turn(&mut r), half);
            let b = Gate::new(a.pos + Vec3::new(r(-1.0, 1.0), r(-1.0, 1.0), r(-1.0, 1.0)).normalize_or(Vec3::Y) * r(15.0, 40.0), any_turn(&mut r), half);
            let w = Warps::with_pairs(&[(a, b)]);
            let side = if r(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
            let at = Vec3::new(r(-0.9, 0.9) * half.x, r(-0.9, 0.9) * half.y, 0.0);
            // (Mostly a step's worth; some only just over the plane.)
            let (before, after) = if out.len() % 3 == 0 { (r(1e-5, 2e-3), r(0.0, 2e-3)) } else { (r(1e-3, 0.4), r(0.0, 0.4)) };
            let slant = Vec3::new(r(-0.6, 0.6), r(-0.6, 0.6), 0.0);
            let (from, to) = (at + (slant + Vec3::Z) * (before * side), at - (slant + Vec3::Z) * (after * side));
            if to.x.abs() > half.x * 0.95 || to.y.abs() > half.y * 0.95 {
                continue;
            }
            out.push((w, a.out(from), a.out(to)));
        }
        out
    }

    #[test]
    fn what_goes_through_never_comes_straight_back() {
        let mut r = numbers(9);
        let (mut tried, mut back) = (0, 0);
        for (w, from, to) in awkward(13, 4000) {
            let Some(p) = w.pass(from, to) else {
                // (Only one so near the plane as to round onto its side.)
                assert!(w.gates()[0].front(from).abs() < 1e-4 || w.gates()[0].front(to).abs() < 1e-4, "{from} -> {to} missed");
                continue;
            };
            assert_eq!((p.gate, p.twin), (0, 1));
            let exit = w.gates()[1];
            let out = if p.front { exit.normal() } else { -exit.normal() };
            let q = p.landed(to);
            assert!(exit.front(q) * if p.front { 1.0 } else { -1.0 } >= CLEAR, "landed {} from the plane", exit.front(q));
            // On outwards, any way: never back.
            for _ in 0..4 {
                let mut m = Vec3::new(r(-1.0, 1.0), r(-1.0, 1.0), r(-1.0, 1.0)) * r(0.0, 2.0);
                if m.dot(out) < 0.0 {
                    m -= out * (2.0 * m.dot(out));
                }
                assert!(w.pass(q, q + m).is_none_or(|p| p.gate != 1), "came back from {q} along {m}");
                assert!(w.pass(q, q).is_none());
                tried += 1;
            }
            // Back over the plane: back through.
            let d = exit.front(q).abs();
            let home = w.pass(q, q - out * (d + r(1e-4, 0.5))).expect("went back");
            assert_eq!(home.gate, 1);
            back += 1;
        }
        assert!(tried > 15_000 && back > 3900, "{tried} {back}");
    }

    #[test]
    fn legs_follow_a_line_through_two_pairs_in_a_row() {
        // In at the front of a door at z = 0, out of the front of its twin
        // 40 m east facing west: on west 10 m into the front of a second
        // door, out of a hole in a ceiling far off: down.
        let first = (door(Vec3::new(0.0, 1.0, 0.0), Vec3::Z, DOOR), door(Vec3::new(40.0, 1.0, 0.0), Vec3::NEG_X, DOOR));
        let ceiling = Gate::new(Vec3::new(-50.0, 6.0, 10.0), facing(Vec3::NEG_Y, Vec3::Y, Vec3::NEG_Z), DOOR);
        let second = (door(Vec3::new(30.0, 1.0, 0.0), Vec3::X, DOOR), ceiling);
        let w = Warps::with_pairs(&[first, second]);
        let (from, to) = (Vec3::new(0.2, 1.3, 5.0), Vec3::new(0.2, 1.3, -25.0));
        let legs = w.legs(from, to);
        assert!(legs.len() == 3 && legs.passed() == 2 && !legs.cut(), "{legs:?}");
        assert!(legs[0].from == from && legs[0].to.distance(Vec3::new(0.2, 1.3, 0.0)) < 1e-5 && legs[0].gate == Some(0));
        // (What was 0.2 to the right, at x = 0.2, is still to the right:
        // walking west, at z = -0.2.)
        assert!(legs[1].from.distance(Vec3::new(40.0 - CLEAR, 1.3, -0.2)) < 2e-4 && legs[1].map.dir(Vec3::NEG_Z).distance(Vec3::NEG_X) < 1e-5, "{:?}", legs[1]);
        assert!(legs[1].to.distance(Vec3::new(30.0, 1.3, -0.2)) < 1e-4 && legs[1].gate == Some(2) && (legs[1].before - 5.0).abs() < 1e-4);
        assert!(legs[2].from.distance(Vec3::new(-49.8, 6.0 - CLEAR, 9.7)) < 2e-4 && legs[2].map.dir(Vec3::NEG_Z).distance(Vec3::NEG_Y) < 1e-5, "{:?}", legs[2]);
        assert!(legs[2].gate.is_none() && (legs[2].before - (15.0 - CLEAR)).abs() < 1e-3 && legs.last() == &legs[2]);
        let total: f32 = legs.iter().map(Leg::length).sum();
        assert!((total - 30.0).abs() < 1e-4 && (legs[2].to.y - (-9.0 - 2.0 * CLEAR)).abs() < 1e-4, "{total} {}", legs[2].to);
    }

    #[test]
    fn a_line_at_the_cap_is_cut_short_at_the_next_end() {
        // Two ends 10 m apart facing each other: in at the one's front, out
        // of the other's, back at the one... for ever. Followed through
        // four, cut at the fifth.
        let w = Warps::with_pairs(&[(door(Vec3::ZERO, Vec3::NEG_Z, DOOR), door(Vec3::new(0.0, 0.0, -10.0), Vec3::Z, DOOR))]);
        let (from, to) = (Vec3::new(0.1, 0.2, -5.0), Vec3::new(0.1, 0.2, 95.0));
        let legs = w.legs(from, to);
        assert!(legs.len() == MOST + 1 && legs.cut() && legs.passed() == MOST);
        for (k, leg) in legs.iter().enumerate() {
            assert!(leg.gate == Some(0) && leg.to.distance(Vec3::new(0.1, 0.2, 0.0)) < 1e-4, "{k}: {leg:?}");
            let (length, before) = if k == 0 { (5.0, 0.0) } else { (10.0 - CLEAR, 5.0 + (k - 1) as f32 * (10.0 - CLEAR)) };
            assert!((leg.length() - length).abs() < 1e-4 && (leg.before - before).abs() < 1e-4, "{k}: {leg:?}");
        }
    }

    #[test]
    fn moving_ends_add_their_motion() {
        let (hole, wall) = (floor(Vec3::ZERO, DOOR), door(Vec3::new(20.0, 1.5, 3.0), Vec3::X, DOOR));
        let still = Warps::with_pairs(&[(hole, wall)]);
        let p = still.pass(Vec3::new(0.1, 0.2, 0.0), Vec3::new(0.1, -0.2, 0.0)).unwrap();
        for v in [Vec3::NEG_Y * 3.0, Vec3::new(0.3, -7.0, 2.0), Vec3::ZERO] {
            assert_eq!(p.vel(v), p.map.dir(v));
        }
        // Rising over a ball lying still: out of the wall, going as fast as
        // the hole rose. And the wall end going back into the wall: out
        // slower.
        let rising = Warps::with_pairs(&[(Gate { vel: Vec3::Y * 2.0, ..hole }, Gate { vel: Vec3::NEG_X * 0.5, ..wall })]);
        let p = rising.pass(Vec3::new(0.1, 0.2, 0.0), Vec3::new(0.1, -0.2, 0.0)).unwrap();
        assert!(p.vel(Vec3::ZERO).distance(Vec3::X * 1.5) < 1e-5, "{}", p.vel(Vec3::ZERO));
        // Turning about its middle: its edge goes faster.
        let spun = Warps::with_pairs(&[(Gate { spin: Vec3::Z * 1.0, ..hole }, wall)]);
        let p = spun.pass(Vec3::new(0.5, 0.2, 0.0), Vec3::new(0.5, -0.2, 0.0)).unwrap();
        assert!(p.vel(Vec3::ZERO).distance(p.map.dir(-Vec3::Y * 0.5)) < 1e-5);
    }

    #[test]
    fn the_hole_is_in_front_of_what_the_end_lies_on_and_not_round_it() {
        // Laid on the floor: from over it, the floor under it is beyond;
        // beside it, not; under it (from inside the floor), the floor's top
        // is beyond from below too.
        let w = Warps::with_pairs(&[(floor(Vec3::ZERO, DOOR), door(Vec3::new(10.0, 1.0, 0.0), Vec3::X, DOOR))]);
        assert!(w.beyond(Vec3::new(0.2, 0.85, 0.3), Vec3::new(0.2, 0.0, 0.3)));
        assert!(w.beyond(Vec3::new(0.2, 0.85, 0.3), Vec3::new(0.25, -0.3, 0.1)));
        assert!(w.beyond(Vec3::new(0.2, -0.3, 0.3), Vec3::new(0.2, 0.0, 0.3)));
        // A hair over the floor is flush with it: beyond; more, not.
        assert!(w.beyond(Vec3::new(0.2, 0.85, 0.3), Vec3::new(0.2, FLUSH * 0.5, 0.3)));
        assert!(!w.beyond(Vec3::new(0.2, 0.85, 0.3), Vec3::new(0.2, 0.01, 0.3)));
        // (Even from between the end and a floor a hair over it: the floor
        // is flush with it.)
        assert!(w.beyond(Vec3::new(0.2, FLUSH * 0.3, 0.3), Vec3::new(0.25, FLUSH * 0.6, 0.3)));
        assert!(w.stop(Vec3::new(0.2, FLUSH * 0.3, 0.3), Vec3::new(0.25, FLUSH * 0.6, 0.3)).is_none());
        // On the near side, and round the edge.
        assert!(!w.beyond(Vec3::new(0.2, 0.85, 0.3), Vec3::new(0.3, 0.4, 0.3)));
        assert!(!w.beyond(Vec3::new(0.2, 0.85, 0.3), Vec3::new(1.5, -0.2, 0.3)));
        assert!(!w.beyond(Vec3::new(0.9, 0.85, 0.3), Vec3::new(0.9, 0.0, 0.3)));
        // Its very edge is not in the hole (what it stands on there).
        assert!(!w.beyond(Vec3::new(0.69, 0.85, 0.3), Vec3::new(0.69, 0.0, 0.3)));
        // But along its foot the hole reaches right to it, and a hair
        // past: flat on a wall with its foot on the floor, the wall behind
        // it is in its hole right down to the floor (no sill of it left to
        // catch what slides along the floor in), and no lower; at its top
        // and its sides, the edge isn't.
        let on_wall = Warps::with_pairs(&[(door(Vec3::new(0.0, DOOR.y, 0.0), Vec3::Z, DOOR), door(Vec3::new(10.0, 1.0, 0.0), Vec3::X, DOOR))]);
        let middle = Vec3::new(0.1, 0.85, 0.5);
        for (y, holed) in [(0.5, true), (0.01, true), (0.0, true), (-0.01, false), (2.0 * DOOR.y - 0.01, false)] {
            assert_eq!(on_wall.beyond(middle, Vec3::new(0.1, y, 0.0)), holed, "the wall {y} up");
        }
        assert!(!on_wall.beyond(middle, Vec3::new(DOOR.x - 0.01, 0.5, 0.0)));
        assert!(w.beyond(Vec3::new(0.67, 0.85, 0.3), Vec3::new(0.67, 0.0, 0.3)));
    }

    #[test]
    fn a_body_reaching_through_an_end_has_its_far_part_at_the_other() {
        // A door at the origin facing +z, its twin 20 m east facing +x; an
        // upright capsule (0.5 either way of its middle, 0.35 round) walked
        // in along -z.
        let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z, DOOR), door(Vec3::new(20.0, 1.1, 5.0), Vec3::X, DOOR));
        let w = Warps::with_pairs(&[(a, b)]);
        let reaching = |middle: Vec3| w.reaching(middle, middle - Vec3::Y * 0.5, middle + Vec3::Y * 0.5, 0.35).collect::<Vec<_>>();
        // Short of it, beside it, or with its middle on it: through none.
        for middle in [Vec3::new(0.2, 1.0, 0.36), Vec3::new(1.1, 1.0, 0.1), Vec3::new(0.2, 1.0, 0.0), Vec3::new(0.2, 3.5, 0.1)] {
            assert!(reaching(middle).is_empty(), "{middle}");
        }
        // Its front through: at the far end, in front of it.
        let r = reaching(Vec3::new(0.2, 1.0, 0.1));
        assert!(r.len() == 1 && r[0].gate == 0 && r[0].twin == 1 && r[0].map == w.map(0) && r[0].out.distance(Vec3::X) < 1e-6, "{r:?}");
        assert!(r[0].back.point(r[0].map.point(Vec3::new(0.3, 0.5, -0.2))).distance(Vec3::new(0.3, 0.5, -0.2)) < 1e-4);
        assert!((r[0].out_of(r[0].map.point(Vec3::new(0.2, 1.0, -0.25))) - 0.25).abs() < 1e-4);
        // From behind, its back: behind the far end.
        let r = reaching(Vec3::new(0.2, 1.0, -0.1));
        assert!(r.len() == 1 && r[0].out.distance(Vec3::NEG_X) < 1e-6, "{r:?}");
        // Closed, through none.
        let closed = Warps::with_pairs(&[(Gate { open: false, ..a }, b)]);
        assert!(closed.reaching(Vec3::new(0.2, 1.0, 0.1), Vec3::new(0.2, 0.5, 0.1), Vec3::new(0.2, 1.5, 0.1), 0.35).next().is_none());
        // What's past it: brought back from the far end, through the
        // rectangle and more than a hair past it; not what's flush with the
        // far end (what it's on), nor what's beside the opening.
        let middle = Vec3::new(0.2, 1.0, 0.1);
        assert!(w.past(0, middle, Vec3::new(0.2, 1.0, -0.05)) && w.past(0, middle, Vec3::new(0.4, 0.8, -2.0 * FLUSH)));
        assert!(!w.past(0, middle, Vec3::new(0.2, 1.0, -FLUSH * 0.5)) && !w.past(0, middle, Vec3::new(0.2, 1.0, 0.05)));
        assert!(!w.past(0, middle, Vec3::new(1.5, 1.0, -0.05)) && !w.past(1, middle, Vec3::new(0.2, 1.0, -0.05)));
        assert!(!closed.past(0, middle, Vec3::new(0.2, 1.0, -0.05)));
        // Stopped short of it: a hair out of it on the side it came from.
        let p = w.pass(Vec3::new(0.2, 1.0, 0.05), Vec3::new(0.2, 1.0, -0.05)).unwrap();
        assert!((a.front(p.short()) - CLEAR).abs() < 1e-5 && p.short().distance(Vec3::new(0.2, 1.0, CLEAR)) < 1e-5, "{}", p.short());
        let p = w.pass(Vec3::new(0.2, 1.0, -0.05), Vec3::new(0.2, 1.0, 0.05)).unwrap();
        assert!((a.front(p.short()) + CLEAR).abs() < 1e-5);
    }

    /// `g` moved to `pos` turned `rot`, since last set.
    fn moved(g: &Gate, pos: Vec3, rot: Quat) -> Gate {
        Gate { pos, rot, carry: Map::between((g.pos, g.rot), (pos, rot)), ..*g }
    }

    #[test]
    fn an_end_dropped_over_something_takes_it_through_once() {
        let hole = floor(Vec3::new(0.0, 1.0, 0.0), DOOR);
        let wall = door(Vec3::new(20.0, 1.5, 3.0), Vec3::X, DOOR);
        let mut w = Warps::with_pairs(&[(hole, wall)]);
        let (hole, wall) = (w.gates()[0], w.gates()[1]);
        let crate_ = Vec3::new(0.3, 0.6, -0.2);
        assert!(w.swept(crate_).is_none());
        // Dropped half a metre: over it, which went into its back (it lies
        // face up), and out of the back of the other, into the wall.
        let dropped = moved(&w.gates()[0], Vec3::new(0.0, 0.5, 0.0), hole.rot);
        w.set(vec![dropped, w.gates()[1]]);
        let p = w.swept(crate_).expect("swept over it");
        assert!(p.gate == 0 && !p.front && (p.landed(crate_).x - 19.9).abs() < 1e-4, "{}", p.landed(crate_));
        assert!(w.pass(crate_, crate_).is_none() && w.pass_swept(crate_, crate_).is_some_and(|q| q == p));
        // Lying where it fell: no more.
        let lying = moved(&w.gates()[0], dropped.pos, dropped.rot);
        assert!(lying.carry == Map::SAME);
        w.set(vec![lying, w.gates()[1]]);
        assert!(w.swept(crate_).is_none());
        // Beside it, or under where it got to: not swept.
        w.set(vec![dropped, w.gates()[1]]);
        assert!(w.swept(Vec3::new(0.9, 0.6, 0.0)).is_none() && w.swept(Vec3::new(0.3, 0.3, 0.0)).is_none());
        // Turned (tipped up about its long edge): what it swept over.
        let tipped = moved(&hole, Vec3::new(0.7, 1.7, 0.0), hole.rot * Quat::from_rotation_y(FRAC_PI_2));
        w.set(vec![tipped, wall]);
        assert!(w.swept(Vec3::new(0.3, 1.2, 0.0)).is_some() && w.swept(Vec3::new(0.3, 0.8, 0.0)).is_none());
    }

    #[test]
    fn an_end_that_never_moves_never_sweeps() {
        let mut r = numbers(21);
        for (w, from, to) in awkward(17, 1000) {
            assert!(w.swept(to).is_none() && w.swept(from).is_none());
            assert_eq!(w.pass_swept(from, to), w.pass(from, to));
            // (Set again as it was: still not moved.)
            let again = Gate { carry: Map::between((w.gates()[0].pos, w.gates()[0].rot), (w.gates()[0].pos, w.gates()[0].rot)), ..w.gates()[0] };
            assert!(!again.moved());
            let p = Vec3::new(r(-1.0, 1.0), r(-1.0, 1.0), r(-1.0, 1.0));
            assert!(w.swept(w.gates()[0].pos + p).is_none());
        }
    }

    #[test]
    fn an_end_overtaking_something_takes_it_through_when_it_catches_up() {
        // An end stood across the way, its front ahead, going on at 2 m/s;
        // something ahead of it going the same way at 1 m/s, a metre on:
        // the end's caught up with it after a second, not before.
        let (a, b) = (door(Vec3::new(0.0, 1.0, 0.0), Vec3::NEG_Z, DOOR), door(Vec3::new(50.0, 1.0, 0.0), Vec3::X, DOOR));
        let mut w = Warps::with_pairs(&[(a, b)]);
        let dt = 1.0 / 60.0;
        let mut p = Vec3::new(0.2, 1.2, -1.0);
        let mut caught = None;
        for frame in 1..120 {
            let was = w.gates()[0];
            let end = moved(&was, was.pos + Vec3::NEG_Z * (2.0 * dt), was.rot);
            w.set(vec![Gate { vel: Vec3::NEG_Z * 2.0, ..end }, w.gates()[1]]);
            let to = p + Vec3::NEG_Z * dt;
            if let Some(passage) = w.pass_swept(p, to) {
                // (Caught from in front: into its front.)
                assert!(passage.front);
                caught = Some((frame, passage.vel(Vec3::NEG_Z)));
                break;
            }
            p = to;
        }
        let (frame, vel) = caught.expect("caught up");
        assert!((59..=61).contains(&frame), "{frame}");
        // (Coming out of the still end at the speed it was overtaken at.)
        assert!(vel.distance(b.normal() * 1.0) < 1e-4, "{vel}");
    }

    #[test]
    fn walking_into_an_end_going_away_goes_through_when_it_really_crosses() {
        // Something walking at 3 m/s in four steps a frame into an end
        // going away from it at 1 m/s, from 2 m off: it gets there after a
        // second. Each frame: what the end's move swept over, then its own
        // steps against the end where it is.
        let (a, b) = (door(Vec3::new(0.0, 1.0, 0.0), Vec3::Z, DOOR), door(Vec3::new(50.0, 1.0, 0.0), Vec3::X, DOOR));
        let mut w = Warps::with_pairs(&[(a, b)]);
        let dt = 1.0 / 60.0;
        let mut p = Vec3::new(-0.1, 0.8, 2.0);
        let mut through = None;
        'frames: for frame in 1..120 {
            let was = w.gates()[0];
            w.set(vec![moved(&was, was.pos + Vec3::NEG_Z * dt, was.rot), w.gates()[1]]);
            if w.swept(p).is_some() {
                through = Some(frame);
                break;
            }
            for _ in 0..4 {
                let to = p + Vec3::NEG_Z * (3.0 * dt / 4.0);
                if w.pass(p, to).is_some() {
                    through = Some(frame);
                    break 'frames;
                }
                p = to;
            }
        }
        let frame = through.expect("went through");
        assert!((59..=61).contains(&frame), "{frame}");
    }

    #[test]
    fn a_line_through_a_moving_end_is_where_it_is_now() {
        // (Lines go through the ends as they are, not as they've moved.)
        let a = door(Vec3::new(0.0, 1.0, 0.0), Vec3::Z, DOOR);
        let w = Warps::with_pairs(&[(moved(&a, Vec3::new(0.0, 1.0, -3.0), a.rot), door(Vec3::new(9.0, 1.0, 0.0), Vec3::X, DOOR))]);
        let legs = w.legs(Vec3::new(0.0, 1.0, 5.0), Vec3::new(0.0, 1.0, -5.0));
        assert!(legs.len() == 2 && (legs[0].length() - 8.0).abs() < 1e-4);
        // What it went back over (now in front of it) went through its back;
        // what it went away from didn't.
        let over = Vec3::new(0.0, 1.0, -1.0);
        assert!(w.pass_swept(over, over).is_some_and(|p| !p.front) && w.pass(over, over).is_none());
        assert!(w.pass_swept(Vec3::new(0.0, 1.0, 1.0), Vec3::new(0.0, 1.0, 0.5)).is_none());
    }
}
