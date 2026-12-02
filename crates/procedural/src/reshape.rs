//! Reshaping a world once it's made (the game's `edit`, with the spawn
//! menu's terrain tools): raising and lowering the ground under a brush,
//! levelling and smoothing it, and cutting holes.
//!
//! A brush moves whatever's in its column straight up or down, by an
//! amount that depends only on where a point is across ([`Dab`]): the
//! ground, and what stands on it with it (a tree keeps its shape, a wall
//! its height), the amount falling away to nothing at the rim. The amount
//! is worked out at the points of a lattice fixed in the world (a square
//! grid, each square cut corner to corner), and in between it's what the
//! three points about it make it: it changes evenly across each triangle
//! of the lattice. The world's surfaces are triangles as coarse as their
//! makers left them (a floor may be two), so under the brush they're cut
//! along the lattice's lines first ([`dice`], [`dice_mesh`]); each piece
//! then lies in one triangle of the lattice, and moving its corners moves
//! all of it just as the brush says. So whatever lay together before lies
//! together after, however differently each was cut up to begin with: the
//! ground and the paving a few millimetres over it, a floor and its
//! underside, what's drawn and what's solid; and no gap opens between a
//! piece that's cut and a neighbour that isn't (a corner on the
//! neighbour's edge moves just as that edge does).
//!
//! A brush that levels or smooths goes by how high the ground is: under
//! each corner it moves, just there ([`Dab::by`]), so the ground ends up
//! as flat or as smooth as asked, whatever was on it that the lattice is
//! too coarse to see; and what's over that ground or under it goes with
//! it, as with the others.
//!
//! Only what's within the lattice is cut along its lines: what of a
//! triangle is beyond it (nothing moves there) is cut off along the
//! lattice's outermost lines and left in as few pieces as that makes,
//! however big the triangle was ([`diced_through`]). And when a stroke's
//! done, what it left flat is put back together ([`tidy`]): the pieces
//! that lie in one plane, and are drawn as one, are made one again, in as
//! few triangles as their outline takes.
//!
//! The drawn world is made as a few very big meshes, and drawn in parts
//! by where they are ([`tracts`], [`TRACT`] across); what's reshaped of
//! them is first taken out into smaller ones still ([`take`], by squares
//! [`TILE`] across), so that reshaping means sending only those to be
//! drawn again, and taking a square out, only the part it was in.
//!
//! Off the level (a world of planetoids, where up is whichever way the
//! field has it: [`crate::pull`]), a brush works in axes of its own, the
//! field's up at its middle their y ([`Dab::axes_on`]): across is across
//! them, its column is along that up, and how high the ground is, is how
//! far along it. But it has no lattice to cut the ground along. A level
//! lattice's lines are upright, and what's moved straight up stays in the
//! triangle of the lattice it was in; any lattice fixed in the world has
//! lines that a brush's up, off the level, crosses, so what one touch
//! moved would lie across the lattice for the next, and be cut again, and
//! again, ever finer (and one in the brush's own axes is no better: they
//! turn a little with every touch as the brush goes over the curve of a
//! ball). So under a brush off the level the ground's triangles are only
//! cut down ([`refine`], [`split`]: every edge within the brush longer
//! than its grain halved, and again), which doesn't depend on which way
//! up the brush is, and needs doing again only where the ground's been
//! stretched; and each corner is moved as the brush says for just where
//! it is ([`Dab::amount`]), so whatever's at one place is moved alike,
//! and no gap opens anywhere. What's drawn of a planetoid's ground and
//! what's solid are the same triangles, cut the same; ground and paving
//! cut up differently, as on the level, would part a little where they
//! were cut differently (by about what the brush's shape bends over one
//! of its steps), and a world off the level has none. And the column
//! stops short of the far side of what the brush is on: it reaches up
//! from the brush's middle as far as a brush looks for the ground
//! ([`above`]), and down no further than the middle of the ball, the beam
//! or the wall the brush is on (the underside of a beam, the far side of a
//! ball, the outside of a shell's wall stay where they are); what it does
//! falls away to nothing at both ends rather than stopping at once, so
//! nothing's torn there.

use std::collections::HashMap;

use bevy_math::{IVec2, Vec2, Vec3, Vec3Swizzles};

use crate::build::MeshBuf;
use crate::pull::{Field, Frame};
use crate::terrain::smoothstep;

/// How wide the squares are that the reshaped part of a world is kept in
/// (m). A touch of a brush goes over all of each square it reaches into,
/// and has all of it drawn again: the smaller they are, the less of that
/// there is that the brush isn't over. (Half what they were, a brush's
/// touch on ground that's all been reshaped takes a third as long for
/// what's drawn.)
pub const TILE: f32 = 8.0;

/// The squares are taken out of the world's meshes this many each way at
/// a time ([`blocks_about`]): each time any are, the meshes they're taken
/// from are sent to be drawn again whole, so it's as well not to do it
/// often.
pub const BLOCK: i32 = 2;

/// How wide the parts are that a world's meshes are drawn in, each a mesh
/// of its own (m: two squares), where there aren't too many of them
/// ([`tracts`]). A mesh that's changed is sent to be drawn again whole,
/// which takes about a microsecond for each of its corners: a fifth of a
/// second for a terrain's ground, each time a square was taken out of it.
pub const TRACT: f32 = 32.0;
/// How many times as wide as [`TRACT`] a mesh's parts may be, if it's
/// spread too wide to be in parts that size.
const WIDER: [f32; 4] = [1.0, 2.0, 4.0, 8.0];

/// The square `p` is in.
pub fn tile_at(p: Vec2) -> IVec2 {
    (p / TILE).floor().as_ivec2()
}

/// The squares a brush `radius` wide about `centre` reaches into.
pub fn tiles_about(centre: Vec2, radius: f32) -> impl Iterator<Item = IVec2> {
    let (lo, hi) = (tile_at(centre - Vec2::splat(radius)), tile_at(centre + Vec2::splat(radius)));
    (lo.y..=hi.y).flat_map(move |z| (lo.x..=hi.x).map(move |x| IVec2::new(x, z)))
}

/// The squares to be taken out of the world's meshes for a brush `radius`
/// wide about `centre`: all of each block of them ([`BLOCK`] each way)
/// that it reaches into.
pub fn blocks_about(centre: Vec2, radius: f32) -> impl Iterator<Item = IVec2> {
    let (lo, hi) = (tile_at(centre - Vec2::splat(radius)).div_euclid(IVec2::splat(BLOCK)) * BLOCK, tile_at(centre + Vec2::splat(radius)).div_euclid(IVec2::splat(BLOCK)) * BLOCK + IVec2::splat(BLOCK - 1));
    (lo.y..=hi.y).flat_map(move |z| (lo.x..=hi.x).map(move |x| IVec2::new(x, z)))
}

/// How far apart the points of a brush's lattice are, for a brush `radius`
/// wide (m): a fifth of that or less, and one of a few sizes each twice the
/// last, so that a finer brush's lattice has every line of a coarser one's
/// (what's been cut for the one needs no more cutting for the other).
pub fn grain(radius: f32) -> f32 {
    let mut step = 0.25;
    while step < 4.0 && step * 2.0 <= radius / 5.0 {
        step *= 2.0;
    }
    step
}

/// What triangles are cut finer for: a brush, a ball to cut out.
pub trait Reach {
    /// Whether anything of a triangle that reaches from `lo` to `hi` could
    /// be cut for this: whether it comes near enough at all. (Quickly
    /// told, for the many that don't: none of their edges are to be cut,
    /// and they've no middle to be cut about.)
    fn near(&self, lo: Vec3, hi: Vec3) -> bool;

    /// Whether the edge from `a` to `b` is to be cut in two: the same
    /// whichever end is given first.
    fn cuts(&self, a: Vec3, b: Vec3) -> bool;

    /// A point inside the triangle `t` to cut it in three about: if this
    /// reaches into the middle of it, with none of its edges near.
    fn middle(&self, t: &[Vec3; 3]) -> Option<Vec3>;
}

/// How near the point `p` comes to the stretch from `a` to `b`, squared.
fn off(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
    (a + d * t).distance_squared(p)
}

/// How much of `t` is each corner's at the point `p` in its plane (they
/// add up to one; all above zero: inside it). None for a sliver.
fn shares(t: &[Vec3; 3], p: Vec3) -> Option<[f32; 3]> {
    let n = (t[1] - t[0]).cross(t[2] - t[0]);
    let whole = n.length_squared();
    if whole < 1e-12 {
        return None;
    }
    let part = |a: Vec3, b: Vec3| (a - p).cross(b - p).dot(n) / whole;
    Some([part(t[1], t[2]), part(t[2], t[0]), part(t[0], t[1])])
}

/// Heights (or how far to move them) at the points of a brush's lattice:
/// `n` a side from the point `first` (so many steps from the world's
/// origin along x and z), `step` apart, x fastest. The points are the
/// same ones wherever about them the brush is. None: nothing there to go
/// by.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub first: IVec2,
    pub step: f32,
    pub n: usize,
    pub values: Vec<Option<f32>>,
}

impl Grid {
    /// The lattice over a brush `radius` wide about `centre` (reaching to
    /// its rim or past it every way), nothing at its points yet
    /// ([`Grid::points`] are where to find out).
    pub fn over(centre: Vec2, radius: f32) -> Grid {
        let step = grain(radius);
        let first = ((centre - Vec2::splat(radius)) / step).floor().as_ivec2();
        let last = ((centre + Vec2::splat(radius)) / step).ceil().as_ivec2();
        Grid { first, step, n: ((last - first).max_element() + 1).max(2) as usize, values: Vec::new() }
    }

    pub fn points(&self) -> impl Iterator<Item = Vec2> {
        let (first, step, n) = (self.first, self.step, self.n);
        (0..n * n).map(move |k| (first + IVec2::new((k % n) as i32, (k / n) as i32)).as_vec2() * step)
    }

    /// From where to where across it reaches.
    pub fn span(&self) -> (Vec2, Vec2) {
        (self.first.as_vec2() * self.step, (self.first + IVec2::splat(self.n as i32 - 1)).as_vec2() * self.step)
    }

    /// What's at `p`: in the triangle of the lattice it's in (each square
    /// cut from its first corner to its last), what the three corners make
    /// it. None past the lattice, or where a corner has nothing.
    fn at(&self, p: Vec2) -> Option<f32> {
        let f = p / self.step - self.first.as_vec2();
        let top = (self.n - 1) as f32;
        if self.values.is_empty() || f.x < 0.0 || f.y < 0.0 || f.x > top || f.y > top {
            return None;
        }
        let (i, j) = ((f.x as usize).min(self.n - 2), (f.y as usize).min(self.n - 2));
        let (u, v) = (f.x - i as f32, f.y - j as f32);
        let l = |di: usize, dj: usize| self.values[(j + dj) * self.n + i + di];
        let (first, last) = (l(0, 0)?, l(1, 1)?);
        Some(if u >= v { first + (l(1, 0)? - first) * u + (last - l(1, 0)?) * v } else { first + (l(0, 1)? - first) * v + (last - l(0, 1)?) * u })
    }

    /// What's at `p` ([`Grid::at`]), or failing that at the nearest of
    /// the lattice's points about it that has anything.
    fn about(&self, p: Vec2) -> Option<f32> {
        self.at(p).or_else(|| {
            let f = p / self.step - self.first.as_vec2();
            let top = self.n as f32 - 1.0;
            if self.values.is_empty() || f.x < -1.0 || f.y < -1.0 || f.x > top + 1.0 || f.y > top + 1.0 {
                return None;
            }
            let (i, j) = ((f.x.max(0.0) as usize).min(self.n - 2), (f.y.max(0.0) as usize).min(self.n - 2));
            let corners = [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().filter_map(|(di, dj)| Some((Vec2::new((i + di) as f32, (j + dj) as f32).distance_squared(f), self.values[(j + dj) * self.n + i + di]?)));
            corners.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, h)| h)
        })
    }

    /// Every point with nothing given the mean of what its neighbours
    /// have, from those next to points with something outwards.
    fn spread(&mut self) {
        let n = self.n as i32;
        loop {
            let was = self.values.clone();
            let at = |i: i32, j: i32| ((0..n).contains(&i) && (0..n).contains(&j)).then(|| was[(j * n + i) as usize]).flatten();
            let mut any = false;
            for k in (0..n * n).filter(|k| was[*k as usize].is_none()) {
                let about = (-1..=1).flat_map(|dj| (-1..=1).map(move |di| (di, dj))).filter_map(|(di, dj)| at(k % n + di, k / n + dj));
                let (sum, count) = about.fold((0.0, 0), |(sum, count), h| (sum + h, count + 1));
                if count > 0 {
                    self.values[k as usize] = Some(sum / count as f32);
                    any = true;
                }
            }
            if !any {
                break;
            }
        }
    }

    /// What's at its points as it is on the whole about each, for a brush
    /// `radius` wide (the mean of it out to an eighth of the brush or so,
    /// nearer counting for more), and as at the edge past it.
    fn wear(&mut self, radius: f32) {
        let reach = ((radius / (8.0 * self.step)).round() as usize).max(1);
        for along_x in [true, false, true, false] {
            self.values = self.blurred(reach, along_x);
        }
        // (Past the edge of the ground, as at the edge: what's on the
        // edge itself is between a point with ground and one without.)
        self.spread();
    }

    /// Each point's value the mean of those within `reach` points of it
    /// along x (or along z): of those there are.
    fn blurred(&self, reach: usize, along_x: bool) -> Vec<Option<f32>> {
        let n = self.n as i32;
        let at = |i: i32, j: i32| ((0..n).contains(&i) && (0..n).contains(&j)).then(|| self.values[(j * n + i) as usize]).flatten();
        (0..n * n)
            .map(|k| {
                let (i, j) = (k % n, k / n);
                at(i, j)?;
                let about = (-(reach as i32)..=reach as i32).filter_map(|d| if along_x { at(i + d, j) } else { at(i, j + d) });
                let (sum, count) = about.fold((0.0, 0), |(sum, count), h| (sum + h, count + 1));
                Some(sum / count as f32)
            })
            .collect()
    }
}

/// One touch of a brush: how far up (down, below zero) to move what's in
/// its column, by where it is across.
#[derive(Clone, Debug, PartialEq)]
pub struct Dab {
    /// Where its middle is across (in its own axes, off the level).
    pub centre: Vec2,
    pub radius: f32,
    /// Out to this share of its radius it works at full strength; from
    /// there it falls away smoothly, to nothing at the rim.
    core: f32,
    /// How far up (m) at each point of its lattice (nothing, at those at
    /// its rim and beyond). Off the level, a lattice in its own axes, by
    /// which it moves what's anywhere in its column ([`Dab::amount`]).
    lift: Grid,
    /// If it goes by how high the ground is: the height to bring it
    /// towards at each point of the lattice, what share of the way, and
    /// how high the ground was found to be at each.
    toward: Option<(Grid, f32, Grid)>,
    /// Off the level: its own axes and its column (see the top of this
    /// file).
    bent: Option<Box<Bent>>,
}

/// A brush's column reaches up from its middle this far for one `radius`
/// wide, off the level, at full strength, and to twice as far at all (m):
/// as far as a brush looks for the ground. (No further than halfway to
/// whatever else is over it: [`clear`].)
pub fn above(radius: f32) -> f32 {
    2.0 * radius + 2.0
}

/// What a brush off the level goes by besides what one on it does.
#[derive(Clone, Debug, PartialEq)]
struct Bent {
    /// Its axes (y its up), and how high its middle is in them.
    axes: Frame,
    height: f32,
    /// How far up from its middle (along its up) it moves things at full
    /// strength, falling away to nothing at twice that; and how far down
    /// it reaches (to nothing there, from all of it at half that).
    above: f32,
    below: f32,
    /// From where to where in the world what it moves is.
    lo: Vec3,
    hi: Vec3,
}

impl Bent {
    /// How much of its strength the brush has at `p` for how high that is
    /// in its column: all of it about its middle, none past either end.
    fn depth(&self, p: Vec3) -> f32 {
        let h = self.axes.rise(p) - self.height;
        if h >= 0.0 { 1.0 - smoothstep(self.above, 2.0 * self.above, h) } else { 1.0 - smoothstep(self.below * 0.5, self.below, -h) }
    }

    /// From how high to how high in its axes it moves anything.
    fn heights(&self) -> (f32, f32) {
        (self.height - self.below, self.height + 2.0 * self.above)
    }
}

/// How far down along `-up` from `at` the middle of what it's on is
/// (where the field's up turns away from `up`: the middle of a ball, a
/// beam, a shell's wall), if that's within `most` (m); `most` if not (a
/// hollow ball's wall, stood in, has no middle that way).
fn through(field: &Field, at: Vec3, up: Vec3, most: f32) -> f32 {
    first(most, |d| field.up(at - up * d).dot(up) < 0.0)
}

/// How far up along `up` from `at` it is to where something else is
/// nearer than what's under `at` (halfway to another planetoid over it,
/// say), or another side of it that faces this one is (across the hole
/// of a ring, the middle of a hollow ball), if that's within `most` (m);
/// `most` if not.
fn clear(field: &Field, at: Vec3, up: Vec3, most: f32) -> f32 {
    let under = field.at(at).mass;
    first(most, |d| {
        let pull = field.at(at + up * d);
        pull.mass != under || pull.up.dot(up) < 0.0
    })
}

/// The least of `0` to `most` that `past` is true of, as near as a few
/// steps and halvings find (past it, it's taken to stay true); `most`, if
/// none of the steps are.
fn first(most: f32, past: impl Fn(f32) -> bool) -> f32 {
    const STEP: f32 = 0.25;
    let Some(k) = (1..=(most / STEP).ceil() as i32).find(|k| past(*k as f32 * STEP)) else { return most };
    let (mut lo, mut hi) = ((k - 1) as f32 * STEP, k as f32 * STEP);
    for _ in 0..8 {
        let mid = (lo + hi) * 0.5;
        if past(mid) { hi = mid } else { lo = mid }
    }
    hi.min(most)
}

/// How high (along `axes`' up) the point over `q` across them is where
/// `field` has it `target` over the nearest surface, looked for from the
/// height `from` there.
fn rise_to(field: &Field, axes: Frame, q: Vec2, from: f32, target: f32) -> f32 {
    let mut h = from;
    for _ in 0..6 {
        let pull = field.at(axes.out(Vec3::new(q.x, h, q.y)));
        let off = target - pull.height;
        if !off.is_finite() || off.abs() < 1e-4 {
            break;
        }
        // (The height over the surface goes up about as fast as up there
        // is along the brush's up.)
        h += off / pull.up.dot(axes.up()).max(0.3);
    }
    h
}

impl Dab {
    /// The axes a brush at `at` works in: the world's, in a level world;
    /// off the level, upright where it is.
    pub fn axes_on(field: &Field, at: Vec3) -> Frame {
        if field.level() { Frame::LEVEL } else { field.frame(at) }
    }

    /// Everything under it up by `by`, as [`Dab::even`], for one at `at`
    /// in a world whose field is `field`: in its own axes and column, off
    /// the level.
    pub fn even_on(field: &Field, at: Vec3, radius: f32, by: f32) -> Dab {
        if field.level() {
            return Dab::even(at.xz(), radius, by);
        }
        let axes = Dab::axes_on(field, at);
        Dab::even(axes.local(at).xz(), radius, by).bend(field, axes, at)
    }

    /// The ground under it brought a `share` of the way to the height
    /// `target`, as [`Dab::level`]: off the level, `ground` heights along
    /// the brush's up in its own axes, and `target` a height over the
    /// nearest surface (round a ball, as round as it is).
    pub fn level_on(field: &Field, at: Vec3, radius: f32, ground: &Grid, target: f32, share: f32) -> Dab {
        if field.level() {
            return Dab::level(at.xz(), radius, ground, target, share);
        }
        let axes = Dab::axes_on(field, at);
        let middle = axes.rise(at);
        let points: Vec<Vec2> = ground.points().collect();
        let values = points.iter().zip(&ground.values).map(|(q, h)| Some(rise_to(field, axes, *q, h.unwrap_or(middle), target))).collect();
        let to = Grid { values, ..ground.clone() };
        Dab::toward(axes.local(at).xz(), radius, ground, to, share).bend(field, axes, at)
    }

    /// The ground under it smoothed, as [`Dab::smooth`]: off the level,
    /// how high it is over the nearest surface (round a ball, a bump on
    /// it worn down, the ball left round).
    pub fn smooth_on(field: &Field, at: Vec3, radius: f32, ground: &Grid, share: f32) -> Dab {
        if field.level() {
            return Dab::smooth(at.xz(), radius, ground, share);
        }
        let axes = Dab::axes_on(field, at);
        let middle = axes.rise(at);
        let points: Vec<Vec2> = ground.points().collect();
        let mut worn = ground.clone();
        worn.values = points.iter().zip(&ground.values).map(|(q, h)| h.map(|h| field.height(axes.out(Vec3::new(q.x, h, q.y))))).collect();
        worn.wear(radius);
        let values = points.iter().zip(&ground.values).zip(&worn.values).map(|((q, h), to)| to.map(|to| rise_to(field, axes, *q, h.unwrap_or(middle), to))).collect();
        let to = Grid { values, ..ground.clone() };
        Dab::toward(axes.local(at).xz(), radius, ground, to, share).bend(field, axes, at)
    }

    /// This, at `at` in its axes `axes` off the level: its column there.
    fn bend(mut self, field: &Field, axes: Frame, at: Vec3) -> Dab {
        let (up, height) = (axes.up(), axes.local(at).y);
        let above = above(self.radius).min(clear(field, at, up, 2.0 * above(self.radius)) * 0.5);
        let below = through(field, at, up, above);
        let mut bent = Bent { axes, height, above, below, lo: Vec3::MAX, hi: Vec3::MIN };
        let ((g0, g1), (h0, h1)) = (self.lift.span(), bent.heights());
        for k in 0..8 {
            let corner = axes.out(Vec3::new([g0.x, g1.x][k & 1], [h0, h1][(k >> 1) & 1], [g0.y, g1.y][k >> 2]));
            (bent.lo, bent.hi) = (bent.lo.min(corner), bent.hi.max(corner));
        }
        self.bent = Some(Box::new(bent));
        self
    }

    /// A brush moving what's at each point of its lattice as `by` says
    /// (given which point, and where it is), at full strength out to `core`
    /// of its radius.
    fn shaped(centre: Vec2, radius: f32, core: f32, by: impl Fn(usize, Vec2) -> Option<f32>) -> Dab {
        let mut dab = Dab { centre, radius, core, lift: Grid::over(centre, radius), toward: None, bent: None };
        dab.lift.values = dab.lift.points().enumerate().map(|(k, p)| Some(by(k, p).unwrap_or(0.0) * dab.fall(p))).collect();
        dab
    }

    /// How much of its strength it has at `p`: all of it in the middle,
    /// none at the rim.
    fn fall(&self, p: Vec2) -> f32 {
        let t = p.distance(self.centre) / self.radius.max(1e-6);
        let u = ((t - self.core) / (1.0 - self.core).max(1e-6)).clamp(0.0, 1.0);
        (1.0 - u * u) * (1.0 - u * u)
    }

    /// Everything under it up by `by` (down, below zero), most in the
    /// middle.
    pub fn even(centre: Vec2, radius: f32, by: f32) -> Dab {
        Dab::shaped(centre, radius, 0.0, |_, _| Some(by))
    }

    /// The ground under it (as high as `ground` has it: a [`Grid::over`]
    /// the brush) brought a `share` of the way to `target`.
    pub fn level(centre: Vec2, radius: f32, ground: &Grid, target: f32, share: f32) -> Dab {
        let to = Grid { values: vec![Some(target); ground.values.len()], ..ground.clone() };
        Dab::toward(centre, radius, ground, to, share)
    }

    /// The ground under it brought a `share` of the way to what it is on
    /// the whole about each point (the mean of it out to an eighth of the
    /// brush or so, nearer counting for more): bumps worn down, dips filled,
    /// a slope left a slope.
    pub fn smooth(centre: Vec2, radius: f32, ground: &Grid, share: f32) -> Dab {
        let mut worn = ground.clone();
        worn.wear(radius);
        Dab::toward(centre, radius, ground, worn, share)
    }

    /// The ground under it (`ground`) brought a `share` of the way to the
    /// heights `to`.
    fn toward(centre: Vec2, radius: f32, ground: &Grid, to: Grid, share: f32) -> Dab {
        let height = |grid: &Grid, k: usize| grid.values.get(k).copied().flatten();
        let dab = Dab::shaped(centre, radius, 0.5, |k, _| height(ground, k).zip(height(&to, k)).map(|(h, t)| (t - h) * share));
        Dab { toward: Some((to, share, ground.clone())), ..dab }
    }

    /// Whether it moves anything at all.
    pub fn idle(&self) -> bool {
        self.lift.values.iter().flatten().all(|l| l.abs() < 1e-6)
    }

    /// How far up it moves what's at `p` (across), going by its lattice:
    /// just that, for a brush that raises or lowers; as near as the
    /// lattice shows, for one that goes by the ground ([`Dab::by`]). (Off
    /// the level, across in its own axes, as its own lattice has it: what
    /// it does in the world is [`Dab::amount`].)
    pub fn at(&self, p: Vec2) -> f32 {
        self.lift.at(p).unwrap_or(0.0)
    }

    /// Whether it goes by how high the ground is under what it moves.
    pub fn levels(&self) -> bool {
        self.toward.is_some()
    }

    /// Whether it's off the level: it works in axes of its own, and moves
    /// things along its own up.
    pub fn bent(&self) -> bool {
        self.bent.is_some()
    }

    /// The axes it works in (the world's, on the level); and the way it
    /// moves things, up in them.
    pub fn axes(&self) -> Frame {
        self.bent.as_ref().map_or(Frame::LEVEL, |b| b.axes)
    }

    pub fn up(&self) -> Vec3 {
        self.bent.as_ref().map_or(Vec3::Y, |b| b.axes.up())
    }

    /// Where `p` is across in its axes, and how high (on the level, its x
    /// and z, and its y).
    pub fn across(&self, p: Vec3) -> Vec2 {
        self.bent.as_ref().map_or(p.xz(), |b| b.axes.local(p).xz())
    }

    pub fn height(&self, p: Vec3) -> f32 {
        self.bent.as_ref().map_or(p.y, |b| b.axes.local(p).y)
    }

    /// How far up it moves what's at `p` in the world, going by its
    /// lattice ([`Dab::at`]): off the level, by its own lattice for where
    /// `p` is across its axes, as much of that as its column has at the
    /// height `p` is up it.
    pub fn amount(&self, p: Vec3) -> f32 {
        let Some(bent) = &self.bent else { return self.at(p.xz()) };
        let lift = self.lift.at(bent.axes.local(p).xz()).unwrap_or(0.0);
        if lift == 0.0 { 0.0 } else { lift * bent.depth(p) }
    }

    /// Whether its column reaches `p` (up and down: on the level, always;
    /// off it, not the far side of what it's on, say).
    pub fn reaches(&self, p: Vec3) -> bool {
        self.bent.as_ref().is_none_or(|b| b.depth(p) > 0.0)
    }

    /// How far, and which way, it moves what's at `p` in the world
    /// ([`Dab::amount`] along its up).
    pub fn shift(&self, p: Vec3) -> Vec3 {
        self.up() * self.amount(p)
    }

    /// How far up it moves what's at `p`, the ground there as high as
    /// `ground` says (asked only if it goes by that; none: no ground, and
    /// nothing's moved).
    pub fn by(&self, p: Vec3, ground: impl FnOnce() -> Option<f32>) -> f32 {
        let Some((to, share, _)) = &self.toward else { return self.amount(p) };
        let q = self.across(p);
        let fall = self.fall(q);
        let depth = self.bent.as_ref().map_or(1.0, |b| b.depth(p));
        if fall <= 0.0 || depth <= 0.0 {
            return 0.0;
        }
        let by = to.at(q).zip(ground()).map_or(0.0, |(to, ground)| (to - ground) * share * fall);
        if self.bent.is_some() { by * depth } else { by }
    }

    /// About how high the ground it goes by is at `p` (across), as its
    /// lattice has it: where to look for the ground there. None: it
    /// doesn't go by the ground, or found none about there.
    pub fn ground_about(&self, p: Vec2) -> Option<f32> {
        self.toward.as_ref().and_then(|(.., ground)| ground.about(p))
    }

    /// How far apart its lattice's points are, and from where to where
    /// across (x and z) it may move anything: on the level, as far as its
    /// lattice reaches; off it, as far as its column does.
    pub fn step(&self) -> f32 {
        self.lift.step
    }

    pub fn span(&self) -> (Vec2, Vec2) {
        match &self.bent {
            None => self.lift.span(),
            Some(bent) => (bent.lo.xz(), bent.hi.xz()),
        }
    }

    /// From where to where in the world the triangles it may change are:
    /// across, its rim (off the level, as far as its column reaches, and
    /// two of its steps further); up and down, all the way (or as far as
    /// its column goes).
    pub fn reach(&self) -> (Vec3, Vec3) {
        const FAR: f32 = 1.0e7;
        match &self.bent {
            None => (Vec3::new(self.centre.x - self.radius, -FAR, self.centre.y - self.radius), Vec3::new(self.centre.x + self.radius, FAR, self.centre.y + self.radius)),
            Some(bent) => (bent.lo - 2.0 * self.lift.step, bent.hi + 2.0 * self.lift.step),
        }
    }
}

/// Off the level, a brush's edges are cut down to no longer than this
/// many of its steps, where it moves anything.
const FINE: f32 = 1.0;

impl Reach for Dab {
    /// Across, it comes within the brush's reach and two steps of its
    /// lattice. (Off the level, within two steps of its column.)
    fn near(&self, lo: Vec3, hi: Vec3) -> bool {
        if self.bent.is_some() {
            let (from, to) = self.reach();
            return lo.cmple(to).all() && hi.cmpge(from).all();
        }
        let reach = Vec2::splat(self.radius + 2.0 * self.lift.step);
        lo.xz().cmple(self.centre + reach).all() && hi.xz().cmpge(self.centre - reach).all()
    }

    /// On the level, none: what's under the brush is cut along its
    /// lattice, whatever size it comes in ([`diced_through`]). Off the
    /// level, with no lattice to cut along: an edge longer than [`FINE`]
    /// steps, that comes as near its column, across its own axes and up
    /// and down it.
    fn cuts(&self, a: Vec3, b: Vec3) -> bool {
        let Some(bent) = &self.bent else { return false };
        let (a, b) = in_order(a, b);
        let (fine, reach) = (FINE * self.lift.step, self.radius + 2.0 * self.lift.step);
        if a.distance_squared(b) <= fine * fine {
            return false;
        }
        let (p, q, (h0, h1)) = (bent.axes.local(a), bent.axes.local(b), bent.heights());
        let more = 2.0 * self.lift.step;
        let along = p.y.min(q.y) <= h1 + more && p.y.max(q.y) >= h0 - more;
        along && off(self.centre.extend(0.0), p.xz().extend(0.0), q.xz().extend(0.0)) < reach * reach
    }

    /// Off the level: on its column, if that's over the triangle and the
    /// brush reaches none of its edges, as far as the column goes. (On the
    /// level, nowhere.)
    fn middle(&self, t: &[Vec3; 3]) -> Option<Vec3> {
        let bent = self.bent.as_ref()?;
        let t = sorted(t);
        let local = t.map(|p| bent.axes.local(p));
        let flat = local.map(|p| p.xz().extend(0.0));
        let c = self.centre.extend(0.0);
        let reach = self.radius + 2.0 * self.lift.step;
        let w = shares(&flat, c).filter(|w| w.iter().all(|s| *s > 0.0))?;
        let far = (0..3).all(|k| off(c, flat[k], flat[(k + 1) % 3]) >= reach * reach);
        let ((h0, h1), h) = (bent.heights(), local[0].y * w[0] + local[1].y * w[1] + local[2].y * w[2]);
        (far && h >= h0 && h <= h1).then(|| t[0] * w[0] + t[1] * w[1] + t[2] * w[2])
    }
}

/// A corner of a piece of a triangle being cut along a lattice: where it
/// is, and how much of each of the triangle's own corners it has.
#[derive(Clone, Copy, Debug)]
struct Corner {
    at: Vec3,
    of: [f32; 3],
}

/// The convex piece `piece` cut along the line where `along` (of a point:
/// its x, its z, or its x less its z) is `c`: the part below, the part
/// above, and from where to where the cut runs (none: the line doesn't go
/// through it). A corner on the line (to `slack`) is both parts'.
fn sliced(piece: &[Corner], along: impl Fn(Vec3) -> f32, c: f32, slack: f32) -> Option<(Vec<Corner>, Vec<Corner>, [Vec3; 2])> {
    let side = |p: &Corner| {
        let d = along(p.at) - c;
        if d.abs() <= slack { 0 } else if d < 0.0 { -1 } else { 1 }
    };
    let sides: Vec<i32> = piece.iter().map(side).collect();
    if !sides.contains(&-1) || !sides.contains(&1) {
        return None;
    }
    let (mut below, mut above, mut cut) = (Vec::new(), Vec::new(), Vec::new());
    for k in 0..piece.len() {
        let (p, q) = (piece[k], piece[(k + 1) % piece.len()]);
        let (sp, sq) = (sides[k], sides[(k + 1) % piece.len()]);
        if sp <= 0 {
            below.push(p);
        }
        if sp >= 0 {
            above.push(p);
        }
        if sp == 0 {
            cut.push(p.at);
        }
        if sp * sq < 0 {
            // Where the edge crosses the line: from the same end
            // whichever way round the edge comes.
            let (a, b) = if in_order(p.at, q.at).0 == p.at { (p, q) } else { (q, p) };
            let t = (c - along(a.at)) / (along(b.at) - along(a.at));
            let x = Corner { at: a.at + (b.at - a.at) * t, of: std::array::from_fn(|i| a.of[i] + (b.of[i] - a.of[i]) * t) };
            below.push(x);
            above.push(x);
            cut.push(x.at);
        }
    }
    (cut.len() == 2 && below.len() >= 3 && above.len() >= 3).then(|| (below, above, [cut[0], cut[1]]))
}

/// What the lattice's lines of one sort are told apart by: a point's x, its
/// z, or its x less its z (the same all along a line).
type Along = fn(Vec3) -> f32;

/// The triangle `t` cut along the lines of `dab`'s lattice wherever the
/// brush moves things: each piece (a triangle, wound as `t` is) handed to
/// `emit` by its corners. False (and nothing handed over) if no line cuts
/// it: it's out of the brush's reach, or within one triangle of the
/// lattice already.
fn diced(t: &[Vec3; 3], dab: &Dab, emit: impl FnMut([Corner; 3])) -> bool {
    crossed(t, dab) && diced_through(t, dab, emit)
}

/// The lines of `dab`'s lattice, of each sort: what tells them apart, and
/// from which to which they come (by how many steps from the world's
/// origin). Along x, along z, and corner to corner.
fn lines(dab: &Dab) -> [(Along, i32, i32); 3] {
    let grid = &dab.lift;
    let last = grid.first + IVec2::splat(grid.n as i32 - 1);
    [(|p| p.x, grid.first.x, last.x), (|p| p.z, grid.first.y, last.y), (|p| p.x - p.z, grid.first.x - last.y, last.x - grid.first.y)]
}

/// Lines no more than this share of a step apart from a corner go through
/// it.
const SLACK: f32 = 1e-4;

/// Whether any line of `dab`'s lattice runs between corners of the
/// triangle `t`: if none does, none cuts it ([`diced_through`] would leave
/// it whole). So it is with all of what a brush has cut already, each time
/// it comes over it again, and it's seen here without anything being made
/// to cut with. (Off the level there's no lattice to cut along: see the
/// top of this file.)
fn crossed(t: &[Vec3; 3], dab: &Dab) -> bool {
    if dab.bent.is_some() {
        return false;
    }
    let (lo, hi) = dab.span();
    let (low, high) = (t[0].min(t[1]).min(t[2]).xz(), t[0].max(t[1]).max(t[2]).xz());
    if low.cmpgt(hi).any() || high.cmplt(lo).any() {
        return false;
    }
    let step = dab.lift.step;
    let slack = step * SLACK;
    lines(dab).iter().any(|(along, from, to)| {
        let (least, most) = t.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(along(*p)), hi.max(along(*p))));
        let (k0, k1) = (((least / step).floor() as i32).max(*from), ((most / step).ceil() as i32).min(*to));
        (k0..=k1).any(|k| least < k as f32 * step - slack && most > k as f32 * step + slack)
    })
}

/// [`diced`], whether or not it's plain that no line cuts the triangle.
///
/// What of the triangle is beyond the lattice (where nothing moves) is
/// first cut off along the lattice's four outermost lines, and left in as
/// few pieces as that makes; only what's within it is cut along the rest.
/// (Its lines once ran right across whatever they cut, out to the far
/// edges of it: long thin strips all round each touch of a brush, which the
/// next touch near by cut again, each of them along each of its own lines.)
fn diced_through(t: &[Vec3; 3], dab: &Dab, mut emit: impl FnMut([Corner; 3])) -> bool {
    let (lo, hi) = dab.span();
    let step = dab.lift.step;
    let slack = step * SLACK;
    let whole: Vec<Corner> = (0..3).map(|k| Corner { at: t[k], of: std::array::from_fn(|i| (i == k) as u8 as f32) }).collect();
    // What's within the lattice, and what's cut off it on each side.
    let (mut within, mut beyond) = (whole, Vec::new());
    let edges: [(Along, f32, bool); 4] = [(|p| p.x, lo.x, true), (|p| p.x, hi.x, false), (|p| p.z, lo.y, true), (|p| p.z, hi.y, false)];
    for (along, c, above) in edges {
        match sliced(&within, along, c, slack) {
            Some((under, over, _)) => {
                let (kept, off) = if above { (over, under) } else { (under, over) };
                beyond.push(off);
                within = kept;
            }
            // (All of it to one side of the line: if that's the far side,
            // none of it is within the lattice, and it's left as it is.)
            None => {
                let far = |p: &Corner| if above { along(p.at) <= c + slack } else { along(p.at) >= c - slack };
                if within.iter().all(far) {
                    return false;
                }
            }
        }
    }
    let mut pieces: Vec<Vec<Corner>> = vec![within];
    let mut cut_any = !beyond.is_empty();
    for (along, from, to) in lines(dab) {
        let mut next = Vec::with_capacity(pieces.len());
        for piece in pieces {
            let (least, most) = piece.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(along(p.at)), hi.max(along(p.at))));
            let (k0, k1) = (((least / step).floor() as i32).max(from), ((most / step).ceil() as i32).min(to));
            let mut rest = piece;
            for k in k0..=k1 {
                let Some((below, above, _)) = sliced(&rest, along, k as f32 * step, slack) else { continue };
                next.push(below);
                rest = above;
                cut_any = true;
            }
            next.push(rest);
        }
        pieces = next;
    }
    if !cut_any {
        return false;
    }
    for piece in pieces.into_iter().chain(beyond) {
        for k in 1..piece.len() - 1 {
            let part = [piece[0], piece[k], piece[k + 1]];
            if (part[1].at - part[0].at).cross(part[2].at - part[0].at).length_squared() > 1e-16 {
                emit(part);
            }
        }
    }
    true
}

/// The triangle `t` cut along the lines of `dab`'s lattice wherever the
/// brush moves things, into `out`: itself, if none cuts it. Each piece
/// lies in one triangle of the lattice (or beyond the brush), so the brush
/// moves all of it as it moves its corners.
pub fn dice(t: [Vec3; 3], dab: &Dab, out: &mut Vec<[Vec3; 3]>) {
    if !diced(&t, dab, |part| out.push(part.map(|c| c.at))) {
        out.push(t);
    }
}

/// `buf`'s triangles cut along the lines of `dab`'s lattice ([`dice`]: the
/// same cuts), the new corners between the old ones in everything.
/// Whether anything was cut.
pub fn dice_mesh(buf: &mut MeshBuf, dab: &Dab) -> bool {
    let lit = buf.lightmapped();
    // (Its triangles' corners listed afresh from the first one cut: none
    // are, most times a brush comes over it.)
    let mut indices: Option<Vec<u32>> = None;
    // (A new corner for each place in a triangle, shared by the pieces
    // that meet there.)
    let mut made: Vec<([i32; 3], u32)> = Vec::new();
    let mut parts: Vec<[Corner; 3]> = Vec::new();
    for tri in 0..buf.indices.len() / 3 {
        let t = [buf.indices[3 * tri], buf.indices[3 * tri + 1], buf.indices[3 * tri + 2]];
        let p = t.map(|i| Vec3::from_array(buf.positions[i as usize]));
        parts.clear();
        if t[0] == t[1] || !diced(&p, dab, |part| parts.push(part)) {
            if let Some(indices) = &mut indices {
                indices.extend(t);
            }
            continue;
        }
        let (so_far, all) = (&buf.indices[..3 * tri], buf.indices.len());
        let indices = indices.get_or_insert_with(|| {
            let mut indices = Vec::with_capacity(all + all / 2);
            indices.extend_from_slice(so_far);
            indices
        });
        made.clear();
        for part in &parts {
            for c in part {
                let key = c.of.map(|w| (w * 1.0e6).round() as i32);
                let whole = (0..3).find(|k| c.of[*k] > 1.0 - 1e-6);
                let index = match (whole, made.iter().find(|(k, _)| *k == key)) {
                    (Some(k), _) => t[k],
                    (None, Some((_, index))) => *index,
                    (None, None) => {
                        let index = inside(buf, t, c.at, c.of, lit);
                        made.push((key, index));
                        index
                    }
                };
                indices.push(index);
            }
        }
    }
    match indices {
        Some(indices) => {
            buf.indices = indices;
            true
        }
        None => false,
    }
}

/// A ball to cut out of the world: what's in it goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub centre: Vec3,
    pub radius: f32,
}

impl Cut {
    /// Whether a triangle goes: its middle's in the ball.
    pub fn takes(&self, t: &[Vec3; 3]) -> bool {
        ((t[0] + t[1] + t[2]) / 3.0).distance_squared(self.centre) < self.radius * self.radius
    }
}

impl Reach for Cut {
    /// It comes within the ball's reach.
    fn near(&self, lo: Vec3, hi: Vec3) -> bool {
        lo.cmple(self.centre + self.radius).all() && hi.cmpge(self.centre - self.radius).all()
    }

    /// An edge longer than half a brush's grain, that comes within the
    /// ball.
    fn cuts(&self, a: Vec3, b: Vec3) -> bool {
        let (a, b) = in_order(a, b);
        let g = grain(self.radius) * 0.5;
        a.distance_squared(b) > g * g && off(self.centre, a, b) < self.radius * self.radius
    }

    /// The nearest point of the triangle's plane to the middle of the
    /// ball, if that's in the ball and in the triangle, and the ball
    /// reaches none of its edges.
    fn middle(&self, t: &[Vec3; 3]) -> Option<Vec3> {
        let t = &sorted(t);
        let n = (t[1] - t[0]).cross(t[2] - t[0]).try_normalize()?;
        let p = self.centre - n * (self.centre - t[0]).dot(n);
        if p.distance_squared(self.centre) >= self.radius * self.radius {
            return None;
        }
        let w = shares(t, p).filter(|w| w.iter().all(|s| *s > 0.0))?;
        let far = (0..3).all(|k| off(self.centre, t[k], t[(k + 1) % 3]) >= self.radius * self.radius);
        far.then(|| t[0] * w[0] + t[1] * w[1] + t[2] * w[2])
    }
}

/// `a` and `b`, the same one first whichever way round they're given.
fn in_order(a: Vec3, b: Vec3) -> (Vec3, Vec3) {
    if (a.x, a.y, a.z) <= (b.x, b.y, b.z) { (a, b) } else { (b, a) }
}

/// A triangle's corners, in the same order whichever way round they're
/// given.
fn sorted(t: &[Vec3; 3]) -> [Vec3; 3] {
    let mut t = *t;
    t.sort_by(|a, b| (a.x, a.y, a.z).partial_cmp(&(b.x, b.y, b.z)).unwrap_or(std::cmp::Ordering::Equal));
    t
}

/// Whether a four-sided part (`a` and `b` across it from each other, and
/// `c` and `d`) is to be cut from `a` to `b` rather than from `c` to `d`:
/// the shorter way; if they're as long, the way with the corner that comes
/// first of the four (so it's the same cut whichever pair is given first).
fn across_first(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> bool {
    let (ab, cd) = (a.distance_squared(b), c.distance_squared(d));
    if ab != cd {
        return ab < cd;
    }
    let first = |p: Vec3, q: Vec3| {
        let (p, _) = in_order(p, q);
        (p.x, p.y, p.z)
    };
    first(a, b) <= first(c, d)
}

/// The triangles `t` is cut into for `reach`, where it says edges are to
/// be halved (and theirs, and so on), into `out`: itself, if none are.
/// Wound as it was.
pub fn split(t: [Vec3; 3], reach: &impl Reach, out: &mut Vec<[Vec3; 3]>) {
    split_within(t, reach, out, 0);
}

fn split_within(t: [Vec3; 3], reach: &impl Reach, out: &mut Vec<[Vec3; 3]>, depth: u32) {
    if depth >= DEEPEST || !reach.near(t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2])) {
        out.push(t);
        return;
    }
    let marked = [reach.cuts(t[0], t[1]), reach.cuts(t[1], t[2]), reach.cuts(t[2], t[0])];
    if !marked.contains(&true) {
        match reach.middle(&t) {
            Some(p) => (0..3).for_each(|k| split_within([t[k], t[(k + 1) % 3], p], reach, out, depth + 1)),
            None => out.push(t),
        }
        return;
    }
    // Its corners: 0, 2 and 4 its own, 1, 3 and 5 the middles of the edges
    // after them.
    let at = |c: usize| if c.is_multiple_of(2) { t[c / 2] } else { (t[c / 2] + t[(c / 2 + 1) % 3]) * 0.5 };
    for part in parts(marked, |[a, b, c, d]| across_first(at(a), at(b), at(c), at(d))) {
        split_within(part.map(at), reach, out, depth + 1);
    }
}

/// A triangle's cut no more times over than this.
const DEEPEST: u32 = 28;

/// The triangles one is cut into, its edges halved as `marked` says (the
/// edge after each corner): by corners 0, 2 and 4 (its own) and 1, 3 and 5
/// (the middles of the edges after them). With two edges halved, the four-
/// sided part left over is cut across one way or the other: `nearer` says
/// whether from the first to the second of the corners it's given, rather
/// than from the third to the fourth ([`across_first`]).
fn parts(marked: [bool; 3], nearer: impl Fn([usize; 4]) -> bool) -> Vec<[usize; 3]> {
    match marked {
        [false, false, false] => vec![[0, 2, 4]],
        [true, true, true] => vec![[0, 1, 5], [1, 2, 3], [5, 3, 4], [1, 3, 5]],
        _ => {
            let n = marked.iter().filter(|m| **m).count();
            // Turned so the one edge halved (or the one not) comes first.
            let k = (0..3).find(|k| marked[*k] == (n == 1)).unwrap_or(0);
            let c = |i: usize| (2 * k + i) % 6;
            if n == 1 {
                vec![[c(0), c(1), c(4)], [c(1), c(2), c(4)]]
            } else {
                // (Corners 0 and 2 whole, the middles 3 and 5: the part
                // with the far corner, then the rest along 0-3 or 2-5.)
                let mut all = vec![[c(5), c(3), c(4)]];
                if nearer([c(0), c(3), c(2), c(5)]) {
                    all.extend([[c(0), c(2), c(3)], [c(0), c(3), c(5)]]);
                } else {
                    all.extend([[c(0), c(2), c(5)], [c(2), c(3), c(5)]]);
                }
                all
            }
        }
    }
}

/// `buf`'s triangles cut finer for `reach` (see [`split`]): the same
/// cuts, the new corners between the old ones in everything (colour, where
/// they are in the textures), and shared by the triangles either side as
/// the old ones were. Whether anything was cut.
pub fn refine(buf: &mut MeshBuf, reach: &impl Reach) -> bool {
    let lit = buf.lightmapped();
    // A triangle's corners and where they are; none for one of nothing,
    // or out of reach.
    let within = |buf: &MeshBuf, tri: usize| {
        let t = [buf.indices[3 * tri], buf.indices[3 * tri + 1], buf.indices[3 * tri + 2]];
        let p = t.map(|i| Vec3::from_array(buf.positions[i as usize]));
        (t[0] != t[1] && reach.near(p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]))).then_some((t, p))
    };
    let marks = |p: &[Vec3; 3]| [reach.cuts(p[0], p[1]), reach.cuts(p[1], p[2]), reach.cuts(p[2], p[0])];
    let mut changed = false;
    for _ in 0..DEEPEST {
        // (Nothing to cut, most times a brush comes over it: that's seen
        // before its corners are listed afresh.)
        let cut = |tri: usize| within(buf, tri).is_some_and(|(_, p)| marks(&p).contains(&true) || reach.middle(&p).is_some());
        if !(0..buf.indices.len() / 3).any(cut) {
            break;
        }
        let mut mids: HashMap<(u32, u32), u32> = HashMap::new();
        let mut indices = Vec::with_capacity(buf.indices.len());
        let mut cut_any = false;
        for tri in 0..buf.indices.len() / 3 {
            let Some((t, p)) = within(buf, tri) else {
                indices.extend_from_slice(&buf.indices[3 * tri..3 * tri + 3]);
                continue;
            };
            let marked = marks(&p);
            if !marked.contains(&true) {
                // (Cut in three about a point in the middle of it, if
                // that's all of it there is under the brush.)
                match reach.middle(&p).and_then(|m| shares(&p, m).map(|w| inside(buf, t, m, w, lit))) {
                    Some(m) => {
                        (0..3).for_each(|k| indices.extend([t[k], t[(k + 1) % 3], m]));
                        cut_any = true;
                    }
                    None => indices.extend(t),
                }
                continue;
            }
            cut_any = true;
            // The corners: its own, and the middles of the edges halved
            // (made once for an edge, whichever triangle comes to it first).
            let mut corner = [t[0], 0, t[1], 0, t[2], 0];
            for k in (0..3).filter(|k| marked[*k]) {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                corner[2 * k + 1] = *mids.entry((a.min(b), a.max(b))).or_insert_with(|| between(buf, a, b, lit));
            }
            let at = |c: usize| Vec3::from_array(buf.positions[corner[c] as usize]);
            for part in parts(marked, |[a, b, c, d]| across_first(at(a), at(b), at(c), at(d))) {
                indices.extend(part.map(|c| corner[c]));
            }
        }
        buf.indices = indices;
        if !cut_any {
            break;
        }
        changed = true;
    }
    changed
}

/// A new corner of `buf` at `p`, inside the triangle of corners `t`: so
/// much of each of them as `w` says.
fn inside(buf: &mut MeshBuf, t: [u32; 3], p: Vec3, w: [f32; 3], lit: bool) -> u32 {
    let n: Vec3 = (0..3).map(|k| Vec3::from_array(buf.normals[t[k] as usize]) * w[k]).sum();
    let n = n.try_normalize().unwrap_or(Vec3::from_array(buf.normals[t[0] as usize]));
    buf.positions.push(p.to_array());
    buf.normals.push(n.to_array());
    buf.uvs.push(std::array::from_fn(|i| (0..3).map(|k| buf.uvs[t[k] as usize][i] * w[k]).sum()));
    buf.colors.push(std::array::from_fn(|i| (0..3).map(|k| buf.colors[t[k] as usize][i] * w[k]).sum()));
    if lit {
        buf.uv1.push(std::array::from_fn(|i| (0..3).map(|k| buf.uv1[t[k] as usize][i] * w[k]).sum()));
    }
    (buf.positions.len() - 1) as u32
}

/// A new corner of `buf` halfway between corners `a` and `b`.
fn between(buf: &mut MeshBuf, a: u32, b: u32, lit: bool) -> u32 {
    let (a, b) = (a as usize, b as usize);
    let p = (Vec3::from_array(buf.positions[a]) + Vec3::from_array(buf.positions[b])) * 0.5;
    let n = (Vec3::from_array(buf.normals[a]) + Vec3::from_array(buf.normals[b])).try_normalize().unwrap_or(Vec3::from_array(buf.normals[a]));
    buf.positions.push(p.to_array());
    buf.normals.push(n.to_array());
    buf.uvs.push(std::array::from_fn(|k| (buf.uvs[a][k] + buf.uvs[b][k]) * 0.5));
    buf.colors.push(std::array::from_fn(|k| (buf.colors[a][k] + buf.colors[b][k]) * 0.5));
    if lit {
        buf.uv1.push(std::array::from_fn(|k| (buf.uv1[a][k] + buf.uv1[b][k]) * 0.5));
    }
    (buf.positions.len() - 1) as u32
}

/// `buf`'s corners moved up as `by` says (how far, for where each is):
/// which of them moved.
pub fn lift(buf: &mut MeshBuf, mut by: impl FnMut(Vec3) -> f32) -> Vec<u32> {
    let mut moved = Vec::new();
    for (k, p) in buf.positions.iter_mut().enumerate() {
        let up = by(Vec3::from_array(*p));
        if up != 0.0 {
            p[1] += up;
            moved.push(k as u32);
        }
    }
    moved
}

/// The triangle `t` moved up as `by` says: whether any of it moved.
pub fn lift_triangle(t: &mut [Vec3; 3], mut by: impl FnMut(Vec3) -> f32) -> bool {
    let mut moved = false;
    for p in t.iter_mut() {
        let up = by(*p);
        p.y += up;
        moved |= up != 0.0;
    }
    moved
}

/// [`lift`], along `up` (a brush's, off the level) rather than straight
/// up.
pub fn lift_along(buf: &mut MeshBuf, up: Vec3, mut by: impl FnMut(Vec3) -> f32) -> Vec<u32> {
    if up == Vec3::Y {
        return lift(buf, by);
    }
    let mut moved = Vec::new();
    for (k, p) in buf.positions.iter_mut().enumerate() {
        let at = Vec3::from_array(*p);
        let far = by(at);
        if far != 0.0 {
            *p = (at + up * far).to_array();
            moved.push(k as u32);
        }
    }
    moved
}

/// [`lift_triangle`], along `up`.
pub fn lift_triangle_along(t: &mut [Vec3; 3], up: Vec3, mut by: impl FnMut(Vec3) -> f32) -> bool {
    if up == Vec3::Y {
        return lift_triangle(t, by);
    }
    let mut moved = false;
    for p in t.iter_mut() {
        let far = by(*p);
        *p += up * far;
        moved |= far != 0.0;
    }
    moved
}

/// The way each corner that `moved` (by mesh) faces worked out again from
/// the triangles about it as they are now, in all of `bufs` together: the
/// same for corners in the same place that faced the same way before
/// (shared between meshes, or between faces that lay flat together), so
/// what was smooth or flat across them stays smooth, and what met at a
/// crease still does.
pub fn reface(bufs: &mut [&mut MeshBuf], moved: &[Vec<u32>]) {
    type Key = ([i32; 3], [i32; 3]);
    let key = |buf: &MeshBuf, k: u32| -> Key {
        let (p, n) = (Vec3::from_array(buf.positions[k as usize]), Vec3::from_array(buf.normals[k as usize]));
        ((p * 1000.0).round().as_ivec3().to_array(), (n * 32.0).round().as_ivec3().to_array())
    };
    // Which group each corner that moved is in (none: it didn't), and each
    // group's triangles' faces added up, bigger ones counting for more.
    let mut groups: HashMap<Key, u32> = HashMap::new();
    let mut of: Vec<Vec<u32>> = Vec::with_capacity(bufs.len());
    for (buf, moved) in bufs.iter().zip(moved) {
        let mut which = vec![u32::MAX; buf.positions.len()];
        for &k in moved {
            let next = groups.len() as u32;
            which[k as usize] = *groups.entry(key(buf, k)).or_insert(next);
        }
        of.push(which);
    }
    let mut faces = vec![Vec3::ZERO; groups.len()];
    for (buf, which) in bufs.iter().zip(&of) {
        for t in buf.indices.as_chunks::<3>().0 {
            if t.iter().all(|i| which[*i as usize] == u32::MAX) {
                continue;
            }
            let [a, b, c] = t.map(|i| Vec3::from_array(buf.positions[i as usize]));
            let face = (b - a).cross(c - a);
            for i in t {
                if let Some(sum) = faces.get_mut(which[*i as usize] as usize) {
                    *sum += face;
                }
            }
        }
    }
    for (buf, which) in bufs.iter_mut().zip(&of) {
        for (k, g) in which.iter().enumerate().filter(|(_, g)| **g != u32::MAX) {
            if let Some(n) = faces[*g as usize].try_normalize() {
                buf.normals[k] = n.to_array();
            }
        }
    }
}

/// What's in the ball `ball` cut out of `buf` (its triangles cut finer
/// about the ball first, for a clean edge): whether anything went.
pub fn cut(buf: &mut MeshBuf, ball: &Cut) -> bool {
    let corners = |buf: &MeshBuf, t: &[u32; 3]| t.map(|i| Vec3::from_array(buf.positions[i as usize]));
    // (Only if something goes in the end: cut finer, a triangle's middle
    // is elsewhere, and what's then left whole was cut for nothing.)
    let mut finer = buf.clone();
    refine(&mut finer, ball);
    if !finer.indices.as_chunks::<3>().0.iter().any(|t| t[0] != t[1] && ball.takes(&corners(&finer, t))) {
        return false;
    }
    let kept: Vec<u32> = finer.indices.as_chunks::<3>().0.iter().filter(|t| !ball.takes(&corners(&finer, t))).flatten().copied().collect();
    finer.indices = kept;
    *buf = finer;
    true
}

/// A drawn mesh, as its maker left it: what [`take`] takes from.
pub struct Source<'a> {
    pub positions: &'a [[f32; 3]],
    pub normals: &'a [[f32; 3]],
    pub uvs: &'a [[f32; 2]],
    pub colors: &'a [[f32; 4]],
    pub uv1: Option<&'a [[f32; 2]]>,
}

/// Which of a mesh's triangles (`indices` their corners, among
/// `positions`) have a corner in one of the squares `wanted` says (all of
/// them within the stretch `within` across), and which square each is to
/// go to (the first of them it has a corner in): for [`take`].
pub fn pick(positions: &[[f32; 3]], indices: &[u32], within: (Vec2, Vec2), wanted: &impl Fn(IVec2) -> bool) -> Vec<(u32, IVec2)> {
    let ([x0, z0], [x1, z1]) = (within.0.to_array(), within.1.to_array());
    let mut picked = Vec::new();
    for (k, t) in indices.as_chunks::<3>().0.iter().enumerate() {
        // (Most have no corner anywhere near, in a mesh of any size:
        // that's quickly seen.)
        let mut near = false;
        for i in t {
            let p = &positions[*i as usize];
            near |= p[0] >= x0 && p[0] <= x1 && p[2] >= z0 && p[2] <= z1;
        }
        if !near || (t[0] == t[1] && t[1] == t[2]) {
            continue;
        }
        let tiles = t.map(|i| tile_at(Vec2::new(positions[i as usize][0], positions[i as usize][2])));
        if let Some(tile) = tiles.into_iter().find(|tile| wanted(*tile)) {
            picked.push((k as u32, tile));
        }
    }
    picked
}

/// Which of a mesh's triangles reach further across (along x or z) than a
/// square is wide (too big to be found by the squares their corners are
/// in), and from where to where across each reaches.
pub fn big(positions: &[[f32; 3]], indices: &[u32]) -> Vec<(u32, Vec2, Vec2)> {
    let mut all = Vec::new();
    for (k, t) in indices.as_chunks::<3>().0.iter().enumerate().filter(|(_, t)| t[0] != t[1]) {
        let p = t.map(|i| Vec2::new(positions[i as usize][0], positions[i as usize][2]));
        let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        if (hi - lo).max_element() > TILE {
            all.push((k as u32, lo, hi));
        }
    }
    all
}

/// Where what's been taken out of a mesh but lies in no square yet is
/// kept, as squares go: the triangles too big for one ([`big`]), and what's
/// left of them as the squares they reach into are taken
/// ([`dice_by_squares`], [`sort_out`]).
pub const REST: IVec2 = IVec2::MAX;

/// `buf`'s triangles cut along the lines between the squares, over the
/// stretch from `lo` to `hi` across (as [`dice_mesh`] cuts along a
/// brush's lattice: the squares' lines are lines of every brush's, and
/// the lines run right across whatever they cut). What of it is over that
/// stretch is then in pieces that lie in a square each. Whether anything
/// was cut.
pub fn dice_by_squares(buf: &mut MeshBuf, (lo, hi): (Vec2, Vec2)) -> bool {
    let (first, last) = ((lo / TILE).floor().as_ivec2(), (hi / TILE).ceil().as_ivec2());
    let lattice = Grid { first, step: TILE, n: ((last - first).max_element() + 1).max(2) as usize, values: Vec::new() };
    dice_mesh(buf, &Dab { centre: (lo + hi) * 0.5, radius: 0.0, core: 0.0, lift: lattice, toward: None, bent: None })
}

/// Takes out of `buf` its triangles that lie in one square each, of the
/// squares `wanted` says, into a mesh for each such square (as [`take`]
/// does); `buf` is left with the rest, and no more corners than they use.
pub fn sort_out(buf: &mut MeshBuf, wanted: &impl Fn(IVec2) -> bool) -> Vec<(IVec2, MeshBuf)> {
    let mut indices = std::mem::take(&mut buf.indices);
    let (mut picked, mut kept) = (Vec::new(), Vec::new());
    for (k, t) in indices.as_chunks::<3>().0.iter().enumerate().filter(|(_, t)| t[0] != t[1]) {
        let p = t.map(|i| Vec2::new(buf.positions[i as usize][0], buf.positions[i as usize][2]));
        let tile = tile_at((p[0] + p[1] + p[2]) / 3.0);
        let (lo, hi) = (tile.as_vec2() * TILE - 1e-3, (tile + IVec2::ONE).as_vec2() * TILE + 1e-3);
        let within = p.iter().all(|q| q.cmpge(lo).all() && q.cmple(hi).all());
        if within && wanted(tile) { picked.push((k as u32, tile)) } else { kept.push((k as u32, REST)) }
    }
    if picked.is_empty() {
        buf.indices = indices;
        return Vec::new();
    }
    let from = Source { positions: &buf.positions, normals: &buf.normals, uvs: &buf.uvs, colors: &buf.colors, uv1: buf.lightmapped().then_some(buf.uv1.as_slice()) };
    let sorted = take(&from, &mut indices, &picked);
    let rest = take(&from, &mut indices, &kept).pop().map_or_else(MeshBuf::default, |(_, rest)| rest);
    *buf = rest;
    sorted
}

/// Takes out of a mesh (`indices` its triangles' corners, among `from`'s)
/// the triangles `picked` says, into a mesh for each square they're to go
/// to: what's taken is left behind as a triangle of nothing (its three
/// corners the same one), so the rest stay where they were. Corners shared
/// in the mesh are shared in the square's.
pub fn take(from: &Source, indices: &mut [u32], picked: &[(u32, IVec2)]) -> Vec<(IVec2, MeshBuf)> {
    let mut made: Vec<(IVec2, MeshBuf, HashMap<u32, u32>)> = Vec::new();
    let mut which: HashMap<IVec2, usize> = HashMap::new();
    let triangles = indices.as_chunks_mut::<3>().0;
    for &(k, tile) in picked {
        let Some(t) = triangles.get_mut(k as usize).filter(|t| !(t[0] == t[1] && t[1] == t[2])) else { continue };
        let slot = *which.entry(tile).or_insert_with(|| {
            made.push((tile, MeshBuf::default(), HashMap::new()));
            made.len() - 1
        });
        let (_, buf, known) = &mut made[slot];
        for i in t.iter() {
            let corner = *known.entry(*i).or_insert_with(|| {
                let k = *i as usize;
                buf.positions.push(from.positions[k]);
                buf.normals.push(from.normals[k]);
                buf.uvs.push(from.uvs[k]);
                buf.colors.push(from.colors[k]);
                if let Some(uv1) = from.uv1 {
                    buf.uv1.push(uv1[k]);
                }
                (buf.positions.len() - 1) as u32
            });
            buf.indices.push(corner);
        }
        (t[1], t[2]) = (t[0], t[0]);
    }
    made.into_iter().map(|(tile, buf, _)| (tile, buf)).collect()
}

/// `buf` in parts, as it's drawn: one for each square [`TRACT`] across
/// that any of its triangles has its middle over, with from where to where
/// across the part reaches. A corner shared by triangles of one part is
/// shared in it; one shared by triangles of two is in both. No more than
/// `most` parts: every part that's drawn costs a little each frame (one
/// that's hidden, next to nothing), and a city's worth of small ones, all
/// of them drawn, costs twice what the rest of a frame does. So what's
/// spread too wide for that is in squares twice as big, or four or eight
/// times ([`WIDER`]: a city's ground); and left whole, if even that's too
/// many.
pub fn tracts(buf: MeshBuf, most: usize) -> Vec<(MeshBuf, (Vec2, Vec2))> {
    let corners = buf.indices.as_chunks::<3>().0;
    // Which part each triangle's in: numbered as they're first met (one
    // after another, they're mostly in the same). (In squares twice as
    // big, and twice again, if that's what it takes to be few enough.)
    let mut numbers: HashMap<IVec2, u32> = HashMap::new();
    let mut of: Vec<u32> = Vec::with_capacity(corners.len());
    for size in WIDER.map(|times| TRACT * times) {
        numbers.clear();
        of.clear();
        let (mut last, mut number) = (IVec2::MAX, 0);
        for t in corners {
            let [a, b, c] = t.map(|i| buf.positions[i as usize]);
            let middle = Vec2::new(a[0] + b[0] + c[0], a[2] + b[2] + c[2]) / (3.0 * size);
            let tract = middle.floor().as_ivec2();
            if tract != last {
                let next = numbers.len() as u32;
                (last, number) = (tract, *numbers.entry(tract).or_insert(next));
                if numbers.len() > most {
                    break;
                }
            }
            of.push(number);
        }
        if numbers.len() <= most {
            break;
        }
    }
    let across = |buf: &MeshBuf| across(buf).unwrap_or((Vec2::ZERO, Vec2::ZERO));
    if numbers.len() <= 1 || numbers.len() > most {
        let span = across(&buf);
        return if corners.is_empty() { Vec::new() } else { vec![(buf, span)] };
    }
    // The triangles in order of their parts.
    let mut starts = vec![0usize; numbers.len() + 1];
    for k in &of {
        starts[*k as usize + 1] += 1;
    }
    for k in 0..numbers.len() {
        starts[k + 1] += starts[k];
    }
    let (mut order, mut next) = (vec![0u32; corners.len()], starts.clone());
    for (t, k) in of.iter().enumerate() {
        order[next[*k as usize]] = t as u32;
        next[*k as usize] += 1;
    }
    // Each part: its triangles, and the corners they use, each put in the
    // first time it's met there.
    let lit = buf.lightmapped();
    let (mut put, mut place) = (vec![u32::MAX; buf.positions.len()], vec![0u32; buf.positions.len()]);
    let mut parts = Vec::with_capacity(numbers.len());
    for k in 0..numbers.len() {
        let mut part = MeshBuf::default();
        part.indices.reserve((starts[k + 1] - starts[k]) * 3);
        for t in &order[starts[k]..starts[k + 1]] {
            for i in corners[*t as usize] {
                let i = i as usize;
                if put[i] != k as u32 {
                    (put[i], place[i]) = (k as u32, part.positions.len() as u32);
                    part.positions.push(buf.positions[i]);
                    part.normals.push(buf.normals[i]);
                    part.uvs.push(buf.uvs[i]);
                    part.colors.push(buf.colors[i]);
                    if lit {
                        part.uv1.push(buf.uv1[i]);
                    }
                }
                part.indices.push(place[i]);
            }
        }
        let span = across(&part);
        parts.push((part, span));
    }
    parts
}

/// `more` drawn with `buf`, as part of it.
pub fn append(buf: &mut MeshBuf, more: MeshBuf) {
    let first = buf.positions.len() as u32;
    let lit = buf.positions.is_empty() || buf.lightmapped();
    buf.positions.extend(more.positions);
    buf.normals.extend(more.normals);
    buf.uvs.extend(more.uvs);
    buf.colors.extend(more.colors);
    if lit {
        buf.uv1.extend(more.uv1);
    }
    buf.indices.extend(more.indices.into_iter().map(|i| i + first));
}

/// From and to across (x and z) of what `buf` draws; none if nothing.
pub fn across(buf: &MeshBuf) -> Option<(Vec2, Vec2)> {
    let mut span: Option<(Vec2, Vec2)> = None;
    for i in &buf.indices {
        let p = Vec2::new(buf.positions[*i as usize][0], buf.positions[*i as usize][2]);
        span = Some(span.map_or((p, p), |(lo, hi)| (lo.min(p), hi.max(p))));
    }
    span
}

/// Corners of what's put back together nearer than this are one (m).
const TIDY_WELD: f32 = 1e-4;
/// Pieces lie in one plane if none of their corners is further than this
/// from it (m).
const TIDY_FLAT: f32 = 2e-4;
/// And are drawn as one if what each corner has is within this of what the
/// other piece would have there: where it is in the textures (the first
/// two, the last two), and its colour (the four between).
const TIDY_SAME: [f32; 8] = [2e-3, 2e-3, 0.01, 0.01, 0.01, 0.01, 3e-4, 3e-4];

/// A triangle to be put back together with those it lies flat with: which
/// thing it's of (a mesh; only pieces of one are made one), where its
/// corners are, which corners they are (two triangles meet along an edge if
/// they have both its corners in common), and what's drawn at each (if
/// it's drawn).
struct Bit {
    sheet: u32,
    at: [Vec3; 3],
    ids: [u32; 3],
    look: Option<[[f32; 8]; 3]>,
}

/// The plane a face lies in and what's drawn across it: a point of it,
/// which way it faces, two ways across it, how big the triangle was that
/// these were taken from (twice its area), and what's drawn at that
/// point and how that changes each way across.
#[derive(Clone, Copy)]
struct Lie {
    o: Vec3,
    n: Vec3,
    u: Vec3,
    v: Vec3,
    size: f32,
    look: Option<[[f32; 8]; 3]>,
}

impl Lie {
    fn of(bit: &Bit) -> Option<Lie> {
        let [a, b, c] = bit.at;
        let cross = (b - a).cross(c - a);
        let size = cross.length();
        let u = (b - a).try_normalize()?;
        if size < 1e-7 {
            return None;
        }
        let n = cross / size;
        let v = n.cross(u);
        let (x1, x2, y2) = ((b - a).dot(u), (c - a).dot(u), (c - a).dot(v));
        let look = bit.look.map(|l| {
            let gu: [f32; 8] = std::array::from_fn(|k| (l[1][k] - l[0][k]) / x1);
            let gv: [f32; 8] = std::array::from_fn(|k| (l[2][k] - l[0][k] - gu[k] * x2) / y2);
            [l[0], gu, gv]
        });
        Some(Lie { o: a, n, u, v, size, look })
    }

    /// Whether `bit` lies in this plane, drawn as this is across it.
    fn fits(&self, bit: &Bit) -> bool {
        (0..3).all(|k| {
            let d = bit.at[k] - self.o;
            if d.dot(self.n).abs() > TIDY_FLAT {
                return false;
            }
            match (&self.look, &bit.look) {
                (Some([a, gu, gv]), Some(l)) => {
                    let (x, y) = (d.dot(self.u), d.dot(self.v));
                    (0..8).all(|i| (a[i] + gu[i] * x + gv[i] * y - l[k][i]).abs() <= TIDY_SAME[i])
                }
                _ => true,
            }
        })
    }
}

/// The faces being put back together: each one's lie, the triangle that
/// was taken from, and the triangles it's made of.
struct Flats<'a> {
    bits: &'a [Bit],
    lies: Vec<Option<(Lie, u32)>>,
    members: Vec<Vec<u32>>,
}

impl Flats<'_> {
    /// Which of two faces' lies both lie by, if either: the first's or the
    /// second's.
    fn common(&self, a: usize, b: usize) -> Option<bool> {
        let ((la, ta), (lb, tb)) = (self.lies[a]?, self.lies[b]?);
        if self.bits[ta as usize].sheet != self.bits[tb as usize].sheet || la.n.dot(lb.n) < 0.99 {
            return None;
        }
        // (The bigger one's first: what's taken from a sliver is rough.)
        let (first, second) = (la.fits(&self.bits[tb as usize]), lb.fits(&self.bits[ta as usize]));
        match (first, second) {
            (true, true) => Some(la.size >= lb.size),
            (true, false) => Some(true),
            (false, true) => Some(false),
            (false, false) => None,
        }
    }
}

impl crate::mesher::Sheets for Flats<'_> {
    fn compatible(&self, _: &[crate::mesher::Face], a: usize, b: usize) -> bool {
        self.common(a, b).is_some()
    }

    fn merged(&mut self, faces: &mut [crate::mesher::Face], keep: usize, gone: usize) {
        if self.common(keep, gone) == Some(false) {
            self.lies[keep] = self.lies[gone];
        }
        if let Some((lie, _)) = self.lies[keep] {
            faces[keep].normal = lie.n;
        }
        let more = std::mem::take(&mut self.members[gone]);
        self.members[keep].extend(more);
    }
}

/// A corner of a lot of triangles made one: which of the triangles, and
/// which corner of it.
type Own = (u32, u8);

/// `bits` put back together where they lie flat together and are drawn as
/// one: each lot made one (which of `bits`), and the corners of the
/// triangles it's made of from now on (as few as its outline takes; each
/// corner one of the lot's own, by which of `bits` and which corner of
/// it). Only what's changed: a triangle left as it is isn't listed.
/// `spots` says which corners are in the same place (whatever else they
/// differ by), and `free` which may go: a corner in the middle of a
/// straight edge is dropped only if it's straight to everything with a
/// corner there, and free.
fn put_together(bits: &[Bit], corners: usize, spots: &[u32], free: impl Fn(Vec3) -> bool) -> Vec<(Vec<u32>, Vec<[Own; 3]>)> {
    use crate::mesher::{Face, corners as bends, fan, merge};
    let mut pts = vec![Vec3::ZERO; corners];
    let mut flats = Flats { bits, lies: Vec::with_capacity(bits.len()), members: Vec::with_capacity(bits.len()) };
    let mut faces: Vec<Face> = Vec::with_capacity(bits.len());
    for (k, bit) in bits.iter().enumerate() {
        (0..3).for_each(|i| pts[bit.ids[i] as usize] = bit.at[i]);
        let lie = Lie::of(bit);
        let normal = lie.map_or_else(|| (bit.at[1] - bit.at[0]).cross(bit.at[2] - bit.at[0]).normalize_or_zero(), |l| l.n);
        flats.lies.push(lie.map(|l| (l, k as u32)));
        flats.members.push(vec![k as u32]);
        faces.push(Face { ids: bit.ids.to_vec(), normal, alive: true });
    }
    merge(&pts, &mut faces, &mut flats);
    // A corner stays if it's a bend in any face with a corner at that
    // spot, or isn't free to go.
    let bend = bends(&pts, &faces);
    let mut held = vec![false; spots.iter().map(|s| *s as usize + 1).max().unwrap_or(0)];
    for (id, spot) in spots.iter().enumerate() {
        held[*spot as usize] |= bend[id] || !free(pts[id]);
    }
    let mut made = Vec::new();
    for (k, face) in faces.iter().enumerate().filter(|(_, f)| f.alive) {
        let ids: Vec<u32> = face.ids.iter().copied().filter(|id| held[spots[*id as usize] as usize]).collect();
        let members = &flats.members[k];
        if members.len() == 1 && ids.len() == 3 {
            continue;
        }
        // (Each corner kept: one of the lot's own there.)
        let mut own: HashMap<u32, Own> = HashMap::new();
        for m in members {
            for (i, id) in bits[*m as usize].ids.iter().enumerate() {
                own.entry(*id).or_insert((*m, i as u8));
            }
        }
        let outline: Vec<Vec3> = ids.iter().map(|id| pts[*id as usize]).collect();
        let tris = if ids.len() >= 3 { fan(&outline, face.normal) } else { Vec::new() };
        // (Made of just those triangles already: nothing to change.)
        let sorted = |mut t: [u32; 3]| {
            t.sort_unstable();
            t
        };
        if tris.len() == members.len() {
            let mut was: Vec<[u32; 3]> = members.iter().map(|m| sorted(bits[*m as usize].ids)).collect();
            let mut now: Vec<[u32; 3]> = tris.iter().map(|t| sorted(t.map(|i| ids[i]))).collect();
            was.sort_unstable();
            now.sort_unstable();
            if was == now {
                continue;
            }
        }
        made.push((members.clone(), tris.iter().map(|t| t.map(|i| own[&ids[i]])).collect()));
    }
    made
}

/// Whether `p` is within the stretch from `lo` to `hi` across.
fn over(p: Vec3, (lo, hi): (Vec2, Vec2)) -> bool {
    p.x >= lo.x && p.x <= hi.x && p.z >= lo.y && p.z <= hi.y
}

/// What a stroke of a brush left of `bufs` over the stretch `within`
/// across, put back together where it can be: the triangles of a mesh that
/// lie in one plane and are drawn as one (the same colours and textures
/// right across them) made one again, in as few triangles as their
/// outline takes; and the corners left in the middle of straight edges
/// dropped, where that leaves nothing hanging on the edge (in any of
/// `bufs`: so they're to be all of what's drawn there). Nothing's moved,
/// and nothing looks any different. Which of `bufs` changed.
///
/// Corners out of that stretch stay, whatever's done to the triangles
/// they're corners of: what's beyond it isn't looked at, and may have
/// corners there too.
pub fn tidy(bufs: &mut [&mut MeshBuf], within: (Vec2, Vec2)) -> Vec<bool> {
    let mut welder = crate::mesher::Welder::new(TIDY_WELD);
    let mut ids: HashMap<(u32, u32, [i32; 3]), u32> = HashMap::new();
    let mut spots: Vec<u32> = Vec::new();
    let (mut bits, mut from): (Vec<Bit>, Vec<(u32, u32)>) = (Vec::new(), Vec::new());
    for (sheet, buf) in bufs.iter().enumerate() {
        let lit = buf.lightmapped();
        for (tri, t) in buf.indices.as_chunks::<3>().0.iter().enumerate() {
            let at = t.map(|i| Vec3::from_array(buf.positions[i as usize]));
            if t[0] == t[1] || !at.iter().any(|p| over(*p, within)) {
                continue;
            }
            let corner = |i: u32| {
                let i = i as usize;
                let spot = welder.id(Vec3::from_array(buf.positions[i]));
                let faces = (Vec3::from_array(buf.normals[i]) * 32.0).round().as_ivec3().to_array();
                let next = ids.len() as u32;
                *ids.entry((spot, sheet as u32, faces)).or_insert_with(|| {
                    spots.push(spot);
                    next
                })
            };
            let look = |i: u32| {
                let (i, mut l) = (i as usize, [0.0; 8]);
                l[..2].copy_from_slice(&buf.uvs[i]);
                l[2..6].copy_from_slice(&buf.colors[i]);
                if lit {
                    l[6..].copy_from_slice(&buf.uv1[i]);
                }
                l
            };
            bits.push(Bit { sheet: sheet as u32, at, ids: t.map(corner), look: Some(t.map(look)) });
            from.push((sheet as u32, tri as u32));
        }
    }
    let inner = |p: Vec3| p.x > within.0.x && p.x < within.1.x && p.z > within.0.y && p.z < within.1.y;
    let made = put_together(&bits, ids.len(), &spots, inner);
    let mut changed = vec![false; bufs.len()];
    for (members, tris) in made {
        let sheet = from[members[0] as usize].0 as usize;
        let buf = &mut *bufs[sheet];
        changed[sheet] = true;
        let corner = |buf: &MeshBuf, (bit, k): (u32, u8)| buf.indices[3 * from[bit as usize].1 as usize + k as usize];
        let tris: Vec<[u32; 3]> = tris.iter().map(|t| t.map(|c| corner(buf, c))).collect();
        // (In the places of the triangles it's made of; those left over
        // are triangles of nothing.)
        for (k, m) in members.iter().enumerate() {
            let at = 3 * from[*m as usize].1 as usize;
            let t = tris.get(k).copied().unwrap_or([buf.indices[at]; 3]);
            buf.indices[at..at + 3].copy_from_slice(&t);
        }
    }
    for (buf, changed) in bufs.iter_mut().zip(&changed) {
        if *changed {
            compact(buf);
        }
    }
    changed
}

/// `buf` with no triangles of nothing, and no corners that none of its
/// triangles use.
pub fn compact(buf: &mut MeshBuf) {
    let lit = buf.lightmapped();
    let mut place = vec![u32::MAX; buf.positions.len()];
    let mut kept = MeshBuf::default();
    for t in buf.indices.as_chunks::<3>().0.iter().filter(|t| !(t[0] == t[1] && t[1] == t[2])) {
        for i in t {
            let i = *i as usize;
            if place[i] == u32::MAX {
                place[i] = kept.positions.len() as u32;
                kept.positions.push(buf.positions[i]);
                kept.normals.push(buf.normals[i]);
                kept.uvs.push(buf.uvs[i]);
                kept.colors.push(buf.colors[i]);
                if lit {
                    kept.uv1.push(buf.uv1[i]);
                }
            }
            kept.indices.push(place[i]);
        }
    }
    *buf = kept;
}

/// [`tidy`], of what's solid: `tris` (all of them with a corner over the
/// stretch `within`) put back together. Each lot made one (which of
/// `tris`), and the triangles it is from now on (no more of them than it
/// was).
pub fn tidy_solid(tris: &[[Vec3; 3]], within: (Vec2, Vec2)) -> Vec<(Vec<u32>, Vec<[Vec3; 3]>)> {
    let mut welder = crate::mesher::Welder::new(TIDY_WELD);
    // (Corners in one place are one only to triangles that face the same
    // way: a floor and its underside, back to back, are each put together
    // on their own.)
    let mut ids: HashMap<(u32, [i32; 3]), u32> = HashMap::new();
    let mut spots: Vec<u32> = Vec::new();
    let bits: Vec<Bit> = tris
        .iter()
        .map(|t| {
            let faces = ((t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero() * 32.0).round().as_ivec3().to_array();
            let corner = |p: Vec3| {
                let (spot, next) = (welder.id(p), ids.len() as u32);
                *ids.entry((spot, faces)).or_insert_with(|| {
                    spots.push(spot);
                    next
                })
            };
            Bit { sheet: 0, at: *t, ids: t.map(corner), look: None }
        })
        .collect();
    let inner = |p: Vec3| p.x > within.0.x && p.x < within.1.x && p.z > within.0.y && p.z < within.1.y;
    let made = put_together(&bits, spots.len(), &spots, inner);
    made.into_iter().map(|(members, parts)| (members, parts.iter().map(|t| t.map(|(bit, k)| bits[bit as usize].at[k as usize])).collect())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Builder, Mat, Uv, srgb};
    use std::f32::consts::FRAC_1_SQRT_2;

    /// A floor `n` squares of `step` a side (two triangles each, their
    /// corners shared) about the origin at height `y`, drawn and solid.
    fn floor(n: usize, step: f32, y: f32) -> (MeshBuf, Vec<[Vec3; 3]>) {
        let mut b = Builder::default();
        let half = n as f32 * step * 0.5;
        let pos: Vec<Vec3> = (0..=n).flat_map(|j| (0..=n).map(move |i| Vec3::new(i as f32 * step - half, y, j as f32 * step - half))).collect();
        b.grid(Mat::Plain, n + 1, &pos, &vec![Vec3::Y; pos.len()], &vec![srgb(0.4, 0.6, 0.3); pos.len()], true);
        (std::mem::take(&mut b.bufs[Mat::Plain as usize]), b.collision)
    }

    fn triangles(buf: &MeshBuf) -> Vec<[Vec3; 3]> {
        buf.indices.as_chunks::<3>().0.iter().filter(|t| t[0] != t[1]).map(|t| t.map(|i| Vec3::from_array(buf.positions[i as usize]))).collect()
    }

    fn area(tris: &[[Vec3; 3]]) -> f32 {
        tris.iter().map(|[a, b, c]| (*b - *a).cross(*c - *a).length() * 0.5).sum()
    }

    /// The same triangles, whichever order they and their corners come in.
    fn same(a: &[[Vec3; 3]], b: &[[Vec3; 3]]) -> bool {
        let key = |t: &[Vec3; 3]| {
            let mut k = t.map(|v| (v * 1.0e4).round().as_ivec3().to_array());
            k.sort();
            k
        };
        let (mut a, mut b): (Vec<_>, Vec<_>) = (a.iter().map(key).collect(), b.iter().map(key).collect());
        a.sort();
        b.sort();
        a == b
    }

    /// How high each of `tris` that's over `p` (across) is there.
    fn heights(tris: &[[Vec3; 3]], p: Vec2) -> Vec<f32> {
        let mut all = Vec::new();
        for [a, b, c] in tris {
            let whole = (b.xz() - a.xz()).perp_dot(c.xz() - a.xz());
            let share = |u: &Vec3, v: &Vec3| (u.xz() - p).perp_dot(v.xz() - p) / whole;
            let w = [share(b, c), share(c, a), share(a, b)];
            if whole.abs() > 1e-9 && w.iter().all(|s| *s >= -1e-5) {
                // (Of a long thin one, the shares don't quite add up to one.)
                all.push((a.y * w[0] + b.y * w[1] + c.y * w[2]) / (w[0] + w[1] + w[2]));
            }
        }
        all
    }

    /// Points scattered over a square `half` each way about the origin.
    fn scattered(n: usize, half: f32, seed: u64) -> Vec<Vec2> {
        let mut rng = crate::maze::Rng::new(seed);
        let mut r = || ((rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0) * half;
        (0..n).map(|_| Vec2::new(r(), r())).collect()
    }

    /// `tris` as a brush leaves them: cut down, cut along its lattice,
    /// moved.
    fn brushed(tris: &[[Vec3; 3]], dab: &Dab) -> Vec<[Vec3; 3]> {
        let (mut coarse, mut fine) = (Vec::new(), Vec::new());
        for t in tris {
            split(*t, dab, &mut coarse);
        }
        for t in coarse {
            dice(t, dab, &mut fine);
        }
        for t in &mut fine {
            lift_triangle(t, |p| dab.at(p.xz()));
        }
        fine
    }

    #[test]
    fn a_brush_moves_most_in_the_middle_and_nothing_at_its_rim() {
        let dab = Dab::even(Vec2::new(2.0, -1.0), 4.0, 0.5);
        assert!((dab.at(Vec2::new(2.0, -1.0)) - 0.5).abs() < 0.02 && dab.at(Vec2::new(6.0, -1.0)) == 0.0 && dab.at(Vec2::new(9.0, 3.0)) == 0.0);
        let along: Vec<f32> = (0..=40).map(|k| dab.at(Vec2::new(2.0 + k as f32 * 0.1, -1.0))).collect();
        assert!(along.windows(2).all(|w| w[1] <= w[0] + 1e-4 && w[0] - w[1] < 0.03), "{along:?}");
        assert!(along[39] < 0.01 && !dab.idle() && Dab::even(Vec2::ZERO, 4.0, 0.0).idle());
        // Its lattice: a few sizes of step, each twice the last, a fifth of
        // the brush or less; its points on whole steps from the world's
        // origin, wherever the brush is, reaching to its rim or past it.
        assert_eq!([0.3, 1.2, 2.5, 4.9, 5.0, 12.0, 60.0].map(grain), [0.25, 0.25, 0.5, 0.5, 1.0, 2.0, 4.0]);
        for (centre, radius) in [(Vec2::new(0.3, -7.77), 4.0), (Vec2::new(-51.2, 13.4), 0.6), (Vec2::new(8.0, 8.0), 30.0)] {
            let grid = Grid::over(centre, radius);
            let points: Vec<Vec2> = grid.points().collect();
            assert!(points.len() == grid.n * grid.n && grid.n <= 2 * (radius / grid.step) as usize + 4 && grid.step == grain(radius));
            assert!(points.iter().all(|p| ((*p / grid.step).round() * grid.step).distance(*p) < 1e-3));
            assert!(points[0].cmple(centre - Vec2::splat(radius)).all() && points[points.len() - 1].cmpge(centre + Vec2::splat(radius)).all());
            assert_eq!(grid.span(), (points[0], points[points.len() - 1]));
        }
        // Between the lattice's points it changes evenly: halfway between
        // two places in one of its triangles, by the mean of what it does
        // at each (which a smooth hump wouldn't).
        let step = dab.step();
        for p in scattered(300, 5.0, 2) {
            let corner = ((p + Vec2::new(2.0, -1.0)) / step).floor() * step;
            let (a, b) = (corner + Vec2::new(0.7, 0.2) * step, corner + Vec2::new(0.9, 0.6) * step);
            let (c, d) = (corner + Vec2::new(0.1, 0.4) * step, corner + Vec2::new(0.5, 0.95) * step);
            assert!((dab.at((a + b) * 0.5) - (dab.at(a) + dab.at(b)) * 0.5).abs() < 1e-6 && (dab.at((c + d) * 0.5) - (dab.at(c) + dab.at(d)) * 0.5).abs() < 1e-6, "about {corner}");
        }
        // Levelling: all the way in the middle half, towards the height
        // asked for from wherever the ground is; where there's no ground to
        // go by, nothing.
        let mut ground = Grid::over(Vec2::ZERO, 4.0);
        ground.values = ground.points().map(|p| (p.x < 3.0).then_some(1.0 + 0.5 * p.x)).collect();
        let level = Dab::level(Vec2::ZERO, 4.0, &ground, 3.0, 1.0);
        for p in [Vec2::ZERO, Vec2::new(1.0, 0.5), Vec2::new(-0.6, -0.9)] {
            assert!((1.0 + 0.5 * p.x + level.at(p) - 3.0).abs() < 1e-3, "{p}: {}", level.at(p));
        }
        assert!(level.at(Vec2::new(3.6, 0.0)).abs() < 0.2 && level.at(Vec2::new(4.1, 0.0)) == 0.0);
        // Smoothing leaves a slope as it is, and wears down a bump (filling
        // in about it).
        let mut slope = Grid::over(Vec2::ZERO, 4.0);
        slope.values = slope.points().map(|p| Some(0.3 * p.x - 0.2 * p.y)).collect();
        let smooth = Dab::smooth(Vec2::ZERO, 4.0, &slope, 1.0);
        assert!(smooth.at(Vec2::new(0.5, 0.5)).abs() < 1e-3 && smooth.at(Vec2::new(-1.2, 0.7)).abs() < 1e-3);
        let mut bump = slope.clone();
        bump.values = bump.points().map(|p| Some(if p.length() < 0.6 { 1.0 } else { 0.0 })).collect();
        let smooth = Dab::smooth(Vec2::ZERO, 4.0, &bump, 1.0);
        assert!(smooth.at(Vec2::ZERO) < -0.5 && smooth.at(Vec2::new(0.0, 1.0)) > 0.02, "{} {}", smooth.at(Vec2::ZERO), smooth.at(Vec2::new(0.0, 1.0)));
        assert!(!smooth.idle() && Dab::smooth(Vec2::ZERO, 4.0, &slope, 0.0).idle());
    }

    #[test]
    fn a_floor_is_cut_along_the_brushs_lattice_and_stays_whole() {
        // Two big triangles, and floors of many: under the brush every
        // piece lies in one triangle of its lattice (the brush moves the
        // middle of each as it moves its corners); the floor's as big as
        // it was; drawn and solid are cut the same.
        for (n, step) in [(1, 40.0), (10, 4.0), (40, 1.0), (33, 0.77)] {
            let (mut buf, solid) = floor(n, step, 2.0);
            let dab = Dab::even(Vec2::new(3.3, -4.1), 5.0, 1.0);
            let before = buf.positions.len();
            // (Never cut down first, on the level, however coarse it is.)
            assert!(!refine(&mut buf, &dab));
            // (The floor of 1 m squares is the lattice's own triangles
            // already: nothing to cut.)
            let fits = step == dab.step();
            assert_eq!(dice_mesh(&mut buf, &dab), !fits, "{n} squares");
            let (mut coarse, mut cut) = (Vec::new(), Vec::new());
            for t in solid {
                split(t, &dab, &mut coarse);
            }
            for t in coarse {
                dice(t, &dab, &mut cut);
            }
            let drawn = triangles(&buf);
            assert!(same(&drawn, &cut), "{n} squares: drawn and solid differ");
            assert!((area(&drawn) - (n as f32 * step).powi(2)).abs() < 0.05, "{n}: {}", area(&drawn));
            for t in &drawn {
                let middle = (t[0] + t[1] + t[2]) / 3.0;
                let evenly = (dab.at(t[0].xz()) + dab.at(t[1].xz()) + dab.at(t[2].xz())) / 3.0;
                assert!((dab.at(middle.xz()) - evenly).abs() < 1e-5, "{n}: {t:?} lies across a line of the lattice");
                assert!((t[1] - t[0]).cross(t[2] - t[0]).y > 0.0, "{n}: turned over");
            }
            // The new corners have what's between the old ones': here, all
            // the same, and facing up.
            let m = buf.positions.len();
            assert!(buf.normals.len() == m && buf.uvs.len() == m && buf.colors.len() == m && (m > before) != fits);
            assert!(buf.normals.iter().all(|n| Vec3::from_array(*n).distance(Vec3::Y) < 1e-5));
            assert!(buf.colors.iter().all(|c| (0..4).all(|k| (c[k] - buf.colors[0][k]).abs() < 1e-5)));
            assert!(buf.positions.iter().zip(&buf.uvs).all(|(p, uv)| (uv[0] - p[0] / crate::mesh::TEX).abs() < 1e-4 && (uv[1] - p[2] / crate::mesh::TEX).abs() < 1e-4));
            // Cut again for the same brush, or a coarser one there (its
            // lattice's lines are all this one's), nothing more is cut.
            let wider = Dab::even(Vec2::new(3.0, -4.0), 2.0 * dab.step() * 5.0, 1.0);
            assert!(!refine(&mut buf, &dab) && !dice_mesh(&mut buf, &dab));
            let was = triangles(&buf).len();
            dice_mesh(&mut buf, &wider);
            let within = |t: &[Vec3; 3]| t.iter().all(|p| p.xz().distance(Vec2::new(3.3, -4.1)) < 3.0);
            assert_eq!(triangles(&buf).iter().filter(|t| within(t)).count(), drawn.iter().filter(|t| within(t)).count(), "{n}: {was} triangles, then {}", triangles(&buf).len());
        }
    }

    #[test]
    fn what_lay_together_before_a_brush_lies_together_after() {
        // A slope cut up three ways (coarse, fine, and squares that fit no
        // lattice), and a second layer 4 mm over it cut up another way
        // again: after a brush (raising; then levelling a patch of it with
        // a finer one), each is just where the slope was plus what the
        // brushes do there, to a hair, everywhere: so they're one surface
        // still, with no gap, and the layer's 4 mm over it throughout.
        let slope = |p: Vec3| Vec3::new(p.x, 1.0 + 0.2 * p.x - 0.1 * p.z, p.z);
        let cut_up = |n: usize, step: f32, over: f32| -> Vec<[Vec3; 3]> { floor(n, step, 0.0).1.into_iter().map(|t| t.map(|p| slope(p) + Vec3::Y * over)).collect() };
        let layers = [cut_up(1, 40.0, 0.0), cut_up(8, 5.0, 0.0), cut_up(29, 40.0 / 29.0, 0.0), cut_up(13, 40.0 / 13.0, 0.004)];
        let raise = Dab::even(Vec2::new(1.3, -2.2), 6.0, 2.5);
        let mut ground = Grid::over(Vec2::new(3.0, 0.5), 2.2);
        ground.values = ground.points().map(|p| Some(slope(Vec3::new(p.x, 0.0, p.y)).y + raise.at(p))).collect();
        let level = Dab::level(Vec2::new(3.0, 0.5), 2.2, &ground, 3.0, 0.8);
        let after: Vec<Vec<[Vec3; 3]>> = layers.iter().map(|tris| brushed(&brushed(tris, &raise), &level)).collect();
        assert!(after.iter().zip(&layers).all(|(now, was)| now.len() > was.len() + 100));
        let (mut moved, mut covered) = (0, 0);
        for p in scattered(3000, 12.0, 5) {
            let meant = slope(Vec3::new(p.x, 0.0, p.y)).y + raise.at(p) + level.at(p);
            moved += ((raise.at(p) + level.at(p)).abs() > 0.05) as usize;
            for (k, tris) in after.iter().enumerate() {
                let over = if k == 3 { 0.004 } else { 0.0 };
                let found = heights(tris, p);
                covered += found.len();
                assert!(!found.is_empty(), "nothing of layer {k} over {p}");
                assert!(found.iter().all(|y| (y - meant - over).abs() < 2e-4), "layer {k} over {p}: at {found:?}, meant at {}", meant + over);
            }
        }
        assert!(moved > 300 && covered >= 4 * 3000);
    }

    #[test]
    fn a_triangle_is_cut_the_same_whichever_way_round_its_corners_come() {
        // Triangles of every sort (many with sides as long as each other,
        // where which way a four-sided part is cut is a toss-up; big ones
        // the ball sits wholly inside), each cut for a brush and for a
        // ball, as it is and with its corners the other way round and
        // starting from another: the same triangles, turned over.
        let mut rng = crate::maze::Rng::new(8);
        let mut r = |lo: f32, hi: f32| lo + (hi - lo) * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        let mut triangles: Vec<[Vec3; 3]> = Vec::new();
        for k in 0..400 {
            let (c, size, turn) = (Vec3::new(r(-6.0, 6.0), r(-1.0, 1.0), r(-6.0, 6.0)), [1.0, 3.0, 9.0, 40.0][k % 4], r(0.0, 6.3));
            let at = |a: f32, far: f32| c + Vec3::new((a + turn).cos(), 0.0, (a + turn).sin()) * far * size;
            use std::f32::consts::{FRAC_PI_2, PI, TAU};
            triangles.push(match k % 5 {
                0 => [at(0.0, 1.0), at(TAU / 3.0, 1.0), at(2.0 * TAU / 3.0, 1.0)],
                1 => [at(0.0, 1.0), at(FRAC_PI_2, 1.0), at(PI, 1.0)],
                2 => [c, c + Vec3::X * size, c + Vec3::Z * size],
                3 => [at(0.0, 1.0), at(2.6, 1.0), at(TAU - 2.6, 1.0)],
                _ => [at(0.0, r(0.2, 1.0)) + Vec3::Y * r(-2.0, 2.0), at(2.0, r(0.2, 1.0)), at(4.0, r(0.2, 1.0)) + Vec3::Y * r(-2.0, 2.0)],
            });
        }
        let (dab, ball) = (Dab::even(Vec2::new(0.4, -0.3), 3.0, 1.0), Cut { centre: Vec3::new(0.4, 0.2, -0.3), radius: 3.0 });
        let (mut cut_any, mut about_middle) = (0, 0);
        for t in triangles {
            let turned = [[t[0], t[2], t[1]], [t[1], t[0], t[2]], [t[2], t[1], t[0]], [t[1], t[2], t[0]]];
            let (mut for_dab, mut for_ball) = (Vec::new(), Vec::new());
            split(t, &dab, &mut for_dab);
            split(t, &ball, &mut for_ball);
            cut_any += (brushed(&[t], &dab).len() > 1) as usize;
            about_middle += ball.middle(&t).is_some() as usize;
            for other in turned {
                let (mut a, mut b) = (Vec::new(), Vec::new());
                split(other, &dab, &mut a);
                split(other, &ball, &mut b);
                assert!(same(&a, &for_dab), "{t:?} and {other:?}, for a brush: {} and {} triangles", for_dab.len(), a.len());
                // (Cut along the brush's lattice too, and moved: the same
                // surface, whichever way round.)
                let (one, two) = (brushed(&[t], &dab), brushed(&[other], &dab));
                for p in [t[0], t[1], t[2], (t[0] + t[1]) * 0.5, (t[0] + t[1] + t[2]) / 3.0, (t[0] * 0.7 + t[2] * 0.3)] {
                    let (mut ys, mut zs) = (heights(&one, p.xz()), heights(&two, p.xz()));
                    ys.sort_by(f32::total_cmp);
                    zs.sort_by(f32::total_cmp);
                    assert!(ys.first().zip(zs.first()).is_none_or(|(y, z)| (y - z).abs() < 1e-3), "{t:?} over {}: {ys:?} and {zs:?}", p.xz());
                }
                assert!(same(&b, &for_ball), "{t:?} and {other:?}, for a ball: {} and {} triangles", for_ball.len(), b.len());
                // (And turned over when the corners come the other way.)
                let up = |tris: &[[Vec3; 3]]| tris.iter().map(|[p, q, s]| (*q - *p).cross(*s - *p)).sum::<Vec3>();
                let flipped = (other[1] - other[0]).cross(other[2] - other[0]).dot((t[1] - t[0]).cross(t[2] - t[0])) < 0.0;
                assert!(up(&a).dot(up(&for_dab)) * if flipped { -1.0 } else { 1.0 } > 0.0);
            }
        }
        assert!(cut_any > 150 && about_middle > 10, "{cut_any} cut, {about_middle} about the ball's middle");
    }

    #[test]
    fn raised_ground_is_one_surface_across_the_meshes_it_is_in_and_faces_as_it_slopes() {
        // A floor in two meshes of its own (as tiles are): raised, they
        // still meet all along the seam (each is just where the brush puts
        // it), the hill's top faces up, its sides out, and what's shared
        // across the seam faces the same way.
        let (whole, _) = floor(12, 2.0, 0.0);
        let src = Source { positions: &whole.positions, normals: &whole.normals, uvs: &whole.uvs, colors: &whole.colors, uv1: None };
        let mut indices = whole.indices.clone();
        let picked = pick(&whole.positions, &indices, (Vec2::splat(-100.0), Vec2::new(0.0, 100.0)), &|tile| tile.x < 0);
        let mut parts = take(&src, &mut indices, &picked);
        let rest = MeshBuf { indices, ..whole.clone() };
        let mut bufs: Vec<MeshBuf> = parts.drain(..).map(|(_, b)| b).chain([rest]).collect();
        assert!(bufs.len() >= 2 && (bufs.iter().map(|b| area(&triangles(b))).sum::<f32>() - 576.0).abs() < 0.01);
        let dab = Dab::even(Vec2::new(-0.4, 0.7), 6.0, 3.0);
        let mut moved = Vec::new();
        for buf in &mut bufs {
            refine(buf, &dab);
            dice_mesh(buf, &dab);
            moved.push(lift(buf, |p| dab.at(p.xz())));
        }
        let mut refs: Vec<&mut MeshBuf> = bufs.iter_mut().collect();
        reface(&mut refs, &moved);
        let all: Vec<[Vec3; 3]> = bufs.iter().flat_map(triangles).collect();
        for p in scattered(2000, 11.9, 9) {
            let found = heights(&all, p);
            assert!(!found.is_empty() && found.iter().all(|y| (y - dab.at(p)).abs() < 1e-4), "over {p}: at {found:?}, meant at {}", dab.at(p));
        }
        let top = all.iter().flatten().map(|p| p.y).fold(0.0, f32::max);
        assert!(top > 2.8 && top <= 3.0 && all.iter().flatten().all(|p| p.y >= 0.0), "{top}");
        let mut seen: HashMap<[i32; 3], [f32; 3]> = HashMap::new();
        for buf in &bufs {
            for (p, n) in buf.positions.iter().zip(&buf.normals) {
                let (p, n) = (Vec3::from_array(*p), Vec3::from_array(*n));
                assert!((n.length() - 1.0).abs() < 1e-4);
                let from = Vec2::new(p.x + 0.4, p.z - 0.7);
                if from.length() > 7.5 {
                    assert!(n.y > 0.9999, "{p}: {n}");
                } else if from.length() > 1.5 && from.length() < 4.5 {
                    // Leaning out from the middle of the hill.
                    assert!(n.y < 0.99 && Vec2::new(n.x, n.z).dot(from) > 0.0, "{p}: {n}");
                }
                let was = seen.entry((p * 1000.0).round().as_ivec3().to_array()).or_insert(n.to_array());
                assert!(Vec3::from_array(*was).distance(n) < 1e-5, "{p}: {was:?} and {n}");
            }
        }
        // Solid triangles moved as the drawn ones' corners were.
        let (_, solid) = floor(12, 2.0, 0.0);
        let cut = brushed(&solid, &dab);
        assert!(cut.len() > 200 && same(&all, &cut));
    }

    #[test]
    fn a_crease_stays_a_crease_when_what_meets_at_it_moves() {
        // A wall standing on a floor, each drawn flat: raised together, the
        // wall still faces sideways where it meets the floor, and is as
        // tall as it was.
        let mut b = Builder::default();
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        b.poly(Mat::Plain, &[p(-8.0, 0.0, -8.0), p(8.0, 0.0, -8.0), p(8.0, 0.0, 8.0), p(-8.0, 0.0, 8.0)], Vec3::Y, srgb(0.5, 0.5, 0.5), Uv::World, true);
        b.poly(Mat::Plain, &[p(-8.0, 0.0, 0.0), p(8.0, 0.0, 0.0), p(8.0, 3.0, 0.0), p(-8.0, 3.0, 0.0)], Vec3::Z, srgb(0.5, 0.5, 0.5), Uv::World, true);
        let mut buf = std::mem::take(&mut b.bufs[Mat::Plain as usize]);
        let dab = Dab::even(Vec2::ZERO, 5.0, 2.0);
        refine(&mut buf, &dab);
        dice_mesh(&mut buf, &dab);
        let moved = lift(&mut buf, |p| dab.at(p.xz()));
        reface(&mut [&mut buf], &[moved]);
        let mut wall = 0;
        for (p, n) in buf.positions.iter().zip(&buf.normals) {
            let (p, n) = (Vec3::from_array(*p), Vec3::from_array(*n));
            let by = dab.at(Vec2::new(p.x, p.z));
            // (The wall's corners: on its line, facing along z, no lower
            // than its foot and no higher than its top where they are.)
            if n.z.abs() > 0.9 {
                assert!(p.z.abs() < 1e-5 && p.y - by > -1e-4 && p.y - by < 3.0 + 1e-4, "{p}");
                assert!(n.y.abs() < 1e-3, "{p}: the wall faces {n}");
                wall += 1;
            } else {
                assert!((p.y - by).abs() < 1e-4 && n.y > 0.5, "{p}: {n}");
            }
        }
        assert!(wall > 20, "{wall}");
    }

    #[test]
    fn a_mesh_is_drawn_in_parts_by_where_they_are_unless_that_is_too_many() {
        // A floor 120 m across (lit by a lightmap, for all of a corner to
        // go along): in parts no wider than a part and a triangle's
        // breadth, each triangle in the part its middle is over and in no
        // other, corners shared within a part, nothing lost.
        let (mut whole, _) = floor(40, 3.0, 1.0);
        whole.uv1 = whole.positions.iter().map(|p| [p[0] * 0.01, p[2] * 0.01]).collect();
        let parts = tracts(whole.clone(), 64);
        assert_eq!(parts.len(), 16, "{} parts", parts.len());
        let mut all = Vec::new();
        for (part, span) in &parts {
            let tris = triangles(part);
            let home = |t: &[Vec3; 3]| (((t[0] + t[1] + t[2]) / 3.0).xz() / TRACT).floor().as_ivec2();
            assert!(tris.iter().all(|t| home(t) == home(&tris[0])), "a part of more than one square");
            assert!((span.1 - span.0).max_element() <= TRACT + 3.0 && across(part) == Some(*span));
            assert!(part.lightmapped() && part.positions.len() < tris.len() * 3 / 2 + 60, "{} corners for {} triangles", part.positions.len(), tris.len());
            for (i, p) in part.positions.iter().enumerate() {
                assert_eq!(part.uv1[i], [p[0] * 0.01, p[2] * 0.01]);
            }
            all.extend(tris);
        }
        assert!(same(&all, &triangles(&whole)));
        // More parts than it's to be in: in squares twice as wide (four of
        // them), nothing lost; and left whole, if no square's wide enough.
        // (As is one that's all in one square; and nothing's nothing.)
        let wider = tracts(whole.clone(), 15);
        assert_eq!(wider.len(), 4);
        assert!(wider.iter().all(|(part, span)| (span.1 - span.0).max_element() <= 2.0 * TRACT + 3.0 && across(part) == Some(*span)));
        assert!(same(&wider.iter().flat_map(|(part, _)| triangles(part)).collect::<Vec<_>>(), &triangles(&whole)));
        let spread = MeshBuf { positions: whole.positions.iter().map(|p| [p[0] * 40.0, p[1], p[2] * 40.0]).collect(), ..whole.clone() };
        let left = tracts(spread.clone(), 15);
        assert!(left.len() == 1 && left[0].0.indices == spread.indices && left[0].1 == across(&spread).unwrap());
        let (small, _) = floor(4, 3.0, 1.0);
        let moved = MeshBuf { positions: small.positions.iter().map(|p| [p[0] + 16.0, p[1], p[2] + 16.0]).collect(), ..small };
        assert_eq!(tracts(moved, 64).len(), 1);
        assert!(tracts(MeshBuf::default(), 64).is_empty());
    }

    /// What cuts as `0` does, but looks into every triangle: for telling
    /// that nothing's lost by not looking into those out of reach.
    struct Everywhere<'a, R>(&'a R);

    impl<R: Reach> Reach for Everywhere<'_, R> {
        fn near(&self, _: Vec3, _: Vec3) -> bool {
            true
        }

        fn cuts(&self, a: Vec3, b: Vec3) -> bool {
            self.0.cuts(a, b)
        }

        fn middle(&self, t: &[Vec3; 3]) -> Option<Vec3> {
            self.0.middle(t)
        }
    }

    #[test]
    fn what_is_out_of_reach_or_cut_already_is_passed_over_for_just_what_cutting_it_would_come_to() {
        // Triangles of every size scattered about a brush and a ball, some
        // a long way off, some right over them.
        let mut rng = crate::maze::Rng::new(11);
        let mut r = |half: f32| ((rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0) * half;
        let tris: Vec<[Vec3; 3]> = (0..600)
            .map(|k| {
                let (at, size) = (Vec3::new(r(30.0), r(3.0), r(30.0)), [0.3, 2.0, 9.0, 40.0][k % 4]);
                std::array::from_fn(|_| at + Vec3::new(r(size), r(size * 0.2), r(size)))
            })
            .collect();
        let dab = Dab::even(Vec2::new(1.3, -2.1), 4.0, 0.5);
        let ball = Cut { centre: Vec3::new(1.3, 0.4, -2.1), radius: 3.0 };
        // Cut down for a brush or a ball: the same pieces, looked into or
        // passed over; and plenty of them passed over.
        let (mut near_dab, mut near_ball) = (0, 0);
        for t in &tris {
            let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
            (near_dab, near_ball) = (near_dab + dab.near(lo, hi) as usize, near_ball + ball.near(lo, hi) as usize);
            let (mut quick, mut slow) = (Vec::new(), Vec::new());
            split(*t, &dab, &mut quick);
            split(*t, &Everywhere(&dab), &mut slow);
            assert_eq!(quick, slow, "for the brush, {t:?}");
            quick.clear();
            slow.clear();
            split(*t, &ball, &mut quick);
            split(*t, &Everywhere(&ball), &mut slow);
            assert_eq!(quick, slow, "for the ball, {t:?}");
        }
        assert!(near_dab > 40 && near_dab < 450 && near_ball > 20 && near_ball < near_dab, "{near_dab} near the brush, {near_ball} near the ball");
        // Cut along the lattice: one that no line runs between the corners
        // of is left whole by the cutting itself (it'd only have been found
        // out the long way); and no piece of one that's cut is cut again.
        let (mut whole, mut pieces) = (0, Vec::new());
        for t in &tris {
            if !crossed(t, &dab) {
                whole += 1;
                assert!(!diced_through(t, &dab, |_| panic!("{t:?} cut")), "{t:?}");
            }
            let mut coarse = Vec::new();
            split(*t, &dab, &mut coarse);
            coarse.iter().for_each(|c| dice(*c, &dab, &mut pieces));
        }
        assert!(whole > 100 && tris.len() - whole > 50 && pieces.len() > 2 * tris.len(), "{whole} whole, {} pieces", pieces.len());
        for piece in &pieces {
            assert!(!diced_through(piece, &dab, |_| ()), "{piece:?} cut again");
        }
        // And a mesh: cut for the brush, then left just as it is when the
        // brush comes over it again (nothing in it's as much as listed
        // afresh); the same cut, looked into everywhere.
        let (floor, _) = floor(10, 3.0, 0.0);
        let (mut quick, mut slow) = (floor.clone(), floor.clone());
        assert!(refine(&mut quick, &dab) | dice_mesh(&mut quick, &dab));
        refine(&mut slow, &Everywhere(&dab));
        dice_mesh(&mut slow, &dab);
        assert!(quick.indices == slow.indices && quick.positions == slow.positions && quick.indices.len() > floor.indices.len() * 2);
        let was = quick.clone();
        assert!(!refine(&mut quick, &dab) && !dice_mesh(&mut quick, &dab));
        assert!(quick.indices == was.indices && quick.positions.len() == was.positions.len());
        let (mut quick, mut slow) = (floor.clone(), floor.clone());
        assert!(refine(&mut quick, &ball) && refine(&mut slow, &Everywhere(&ball)));
        assert!(quick.indices == slow.indices && quick.positions == slow.positions && !refine(&mut quick, &ball));
    }

    #[test]
    fn taking_tiles_out_of_a_mesh_leaves_the_rest_and_loses_nothing() {
        let (whole, _) = floor(20, 3.0, 1.0);
        let src = Source { positions: &whole.positions, normals: &whole.normals, uvs: &whole.uvs, colors: &whole.colors, uv1: None };
        let mut indices = whole.indices.clone();
        let wanted = |tile: IVec2| tile == IVec2::new(0, 0) || tile == IVec2::new(-1, 0);
        // (The stretch those squares are in, as it's told where to look.)
        let within = (Vec2::new(-TILE, 0.0), Vec2::new(TILE, TILE));
        let picked = pick(&whole.positions, &indices, within, &wanted);
        let taken = take(&src, &mut indices, &picked);
        assert_eq!(taken.len(), 2);
        let left = triangles(&MeshBuf { indices: indices.clone(), ..whole.clone() });
        let mut all = left.clone();
        for (tile, buf) in &taken {
            let tris = triangles(buf);
            // Each with a corner in its square, none of them left behind;
            // their corners shared (far fewer than three a triangle).
            assert!(wanted(*tile) && !tris.is_empty());
            assert!(tris.iter().all(|t| t.iter().any(|v| tile_at(v.xz()) == *tile)));
            assert!(buf.positions.len() < tris.len() * 3 / 2 + 8, "{} corners for {} triangles", buf.positions.len(), tris.len());
            assert!(across(buf).is_some_and(|(lo, hi)| lo.x < hi.x && lo.y < hi.y));
            all.extend(tris);
        }
        assert!(left.iter().all(|t| t.iter().all(|v| !wanted(tile_at(v.xz())))));
        assert_eq!(indices.len(), whole.indices.len());
        assert!(same(&all, &triangles(&whole)));
        // Taken again, there's nothing more to take; and put together
        // again, the squares' meshes are one that draws what they did.
        assert!(pick(&whole.positions, &indices, within, &wanted).is_empty() && take(&src, &mut indices, &picked).is_empty());
        let mut joined = MeshBuf::default();
        for (_, buf) in &taken {
            append(&mut joined, buf.clone());
        }
        let both: Vec<[Vec3; 3]> = taken.iter().flat_map(|(_, b)| triangles(b)).collect();
        assert!(same(&triangles(&joined), &both) && joined.positions.len() == taken.iter().map(|(_, b)| b.positions.len()).sum::<usize>());
        // The floor's squares are 3 m: none of its triangles is a big one;
        // of two 40 m ones, both are, and each reaches where it does.
        assert!(big(&whole.positions, &whole.indices).is_empty());
        let (wide, _) = floor(1, 40.0, 0.0);
        let found = big(&wide.positions, &wide.indices);
        assert_eq!(found.iter().map(|b| b.0).collect::<Vec<_>>(), [0, 1]);
        assert!(found.iter().all(|(_, lo, hi)| *lo == Vec2::splat(-20.0) && *hi == Vec2::splat(20.0)));
        assert_eq!(tiles_about(Vec2::new(1.0, 1.0), 2.0).collect::<Vec<_>>(), [IVec2::new(-1, -1), IVec2::new(0, -1), IVec2::new(-1, 0), IVec2::new(0, 0)]);
    }

    #[test]
    fn a_ball_cut_out_of_a_floor_leaves_a_round_hole() {
        let (mut buf, solid) = floor(2, 20.0, 0.0);
        let ball = Cut { centre: Vec3::new(3.0, 0.5, -2.0), radius: 4.0 };
        assert!(cut(&mut buf, &ball));
        let left = triangles(&buf);
        // (The ball's 4 m across at half a metre over its middle: √(16 − ¼).)
        let hole = 1600.0 - area(&left);
        let round = std::f32::consts::PI * (16.0 - 0.25);
        assert!((hole - round).abs() < round * 0.2, "a hole of {hole} m², not {round}");
        assert!(left.iter().all(|t| !ball.takes(t)));
        // The solid floor, cut the same.
        let mut parts = Vec::new();
        for t in solid {
            split(t, &ball, &mut parts);
        }
        parts.retain(|t| !ball.takes(t));
        assert!(same(&left, &parts));
        // Out of reach of anything, it cuts nothing (and nothing finer).
        let far = Cut { centre: Vec3::new(0.0, 30.0, 0.0), radius: 4.0 };
        let was = buf.indices.len();
        assert!(!cut(&mut buf, &far) && buf.indices.len() == was);
    }

    /// A ball `r` about the origin, drawn: a cube's faces cut in `n` by
    /// `n` squares (each cut corner to corner) pushed out onto it, its
    /// corners shared, facing out (in, if it's `hollow`: stood in).
    fn ball(r: f32, n: i32, hollow: bool) -> MeshBuf {
        let mut buf = MeshBuf::default();
        let mut made: HashMap<[i32; 3], u32> = HashMap::new();
        let h = n / 2;
        for (axis, sign) in (0..3).flat_map(|a| [(a, -1), (a, 1)]) {
            for (i, j) in (-h..h).flat_map(|i| (-h..h).map(move |j| (i, j))) {
                let at = |a: i32, b: i32| {
                    let mut c = [0; 3];
                    (c[axis], c[(axis + 1) % 3], c[(axis + 2) % 3]) = (sign * h, a, b);
                    c
                };
                let quad = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                let k = quad.map(|c| {
                    *made.entry(c).or_insert_with(|| {
                        let p = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32).normalize() * r;
                        buf.positions.push(p.to_array());
                        buf.normals.push((if hollow { -p } else { p } / r).to_array());
                        buf.uvs.push([p.x / crate::mesh::TEX, p.z / crate::mesh::TEX]);
                        buf.colors.push([0.4, 0.6, 0.3, 1.0]);
                        (buf.positions.len() - 1) as u32
                    })
                });
                for t in [[k[0], k[1], k[2]], [k[0], k[2], k[3]]] {
                    let p = t.map(|i| Vec3::from_array(buf.positions[i as usize]));
                    let out = (p[1] - p[0]).cross(p[2] - p[0]).dot(p[0] + p[1] + p[2]) > 0.0;
                    buf.indices.extend(if out != hollow { t } else { [t[0], t[2], t[1]] });
                }
            }
        }
        buf
    }

    /// The same triangles, each cut in four (about the middles of its
    /// sides): the same surface, cut up another way.
    fn quartered(tris: &[[Vec3; 3]]) -> Vec<[Vec3; 3]> {
        tris.iter()
            .flat_map(|[a, b, c]| {
                let (ab, bc, ca) = ((*a + *b) * 0.5, (*b + *c) * 0.5, (*c + *a) * 0.5);
                [[*a, ab, ca], [ab, *b, bc], [ca, bc, *c], [ab, bc, ca]]
            })
            .collect()
    }

    /// How far out from the origin along `dir` the surface of `tris` is,
    /// each time that way goes through it: by the triangle it goes through
    /// furthest from the triangle's sides, where it goes through between
    /// two. (Not counting slivers, which face any way at all.)
    fn out_along(tris: &[[Vec3; 3]], dir: Vec3) -> Vec<f32> {
        hits(tris, Vec3::ZERO, dir)
    }

    /// [`out_along`], from `from` rather than the origin.
    fn hits(tris: &[[Vec3; 3]], from: Vec3, dir: Vec3) -> Vec<f32> {
        // (Worked out to more places than the triangles' corners have: of
        // a long thin one, to as many, it's out by a tenth of a millimetre.)
        let mut all: Vec<(f64, f64)> = Vec::new();
        let (o, dir) = (from.as_dvec3(), dir.as_dvec3());
        for t in tris {
            let [a, b, c] = t.map(|p| p.as_dvec3());
            let (e1, e2) = (b - a, c - a);
            let p = dir.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-12 || e1.cross(e2).length() < 1e-6 {
                continue;
            }
            let q = (o - a).cross(e1);
            let (u, v, t) = ((o - a).dot(p) / det, dir.dot(q) / det, e2.dot(q) / det);
            let inside = u.min(v).min(1.0 - u - v);
            if inside < -1e-6 || t <= 0.0 {
                continue;
            }
            match all.iter_mut().find(|(was, _)| (was - t).abs() < 1e-3) {
                Some(hit) if hit.1 < inside => *hit = (t, inside),
                Some(_) => {}
                None => all.push((t, inside)),
            }
        }
        let mut all: Vec<f32> = all.into_iter().map(|(t, _)| t as f32).collect();
        all.sort_by(f32::total_cmp);
        all
    }

    /// What a closed surface of `tris` holds, worked out about `about`:
    /// the same about anywhere, if it's closed (no gap between any of
    /// them, though one's corner may be on another's side).
    fn holds(tris: &[[Vec3; 3]], about: Vec3) -> f64 {
        let o = about.as_dvec3();
        tris.iter().map(|[a, b, c]| (a.as_dvec3() - o).dot((b.as_dvec3() - o).cross(c.as_dvec3() - o)) / 6.0).sum()
    }

    /// `tris` as a brush leaves them, off the level as on it: cut down,
    /// cut along its lattice (if it has one), moved along its up.
    fn brushed_along(tris: &[[Vec3; 3]], dab: &Dab) -> Vec<[Vec3; 3]> {
        let (mut coarse, mut fine) = (Vec::new(), Vec::new());
        for t in tris {
            split(*t, dab, &mut coarse);
        }
        for t in coarse {
            dice(t, dab, &mut fine);
        }
        for t in &mut fine {
            lift_triangle_along(t, dab.up(), |p| dab.amount(p));
        }
        fine
    }

    /// `buf` as a brush leaves it, likewise.
    fn brushed_mesh(buf: &mut MeshBuf, dab: &Dab) {
        refine(buf, dab);
        dice_mesh(buf, dab);
        lift_along(buf, dab.up(), |p| dab.amount(p));
    }

    #[test]
    fn raised_ground_on_a_ball_goes_out_from_its_middle_and_its_far_side_stays() {
        // On top of a ball, on its side, under it and off between: raised
        // under a brush, the ground under the brush's middle is further
        // out from the ball's middle by as much as the brush raises it
        // there (straight out: the brush's up is the ball's up there),
        // and lowered, nearer; drawn and solid alike; nothing on the far
        // side of the ball moves, or is even cut. (Through a corner of the
        // ball's, just that; elsewhere, to within what the ground cut to
        // the brush's grain makes of its shape, flat between its corners.)
        let r = 12.0;
        let field = Field::new(vec![crate::pull::Mass::ball(Vec3::ZERO, r)]);
        let drawn = ball(r, 16, false);
        let solid = triangles(&drawn);
        let between = Vec3::new(-0.4, -0.7, 0.6).normalize();
        for (dir, by, near) in [(Vec3::Y, 1.5, 1e-4), (Vec3::X, 1.5, 1e-4), (Vec3::NEG_Y, 1.5, 1e-4), (between, -0.9, 0.03), (between, 0.6, 0.03)] {
            let was = out_along(&solid, dir)[0];
            let dab = Dab::even_on(&field, dir * was, 4.0, by);
            assert!(dab.bent() && dab.up().distance(dir) < 1e-5, "{dir}: up {}", dab.up());
            let amount = dab.amount(dir * was);
            assert!((amount - by).abs() < 0.1 * by.abs(), "{dir}: {amount} in the middle");
            let mut buf = drawn.clone();
            brushed_mesh(&mut buf, &dab);
            let after = brushed_along(&solid, &dab);
            assert!(same(&after, &triangles(&buf)) && after.len() > solid.len() + 100, "{dir}: drawn and solid differ");
            let now = out_along(&after, dir);
            assert!(now.len() == 1 && (now[0] - was - amount).abs() < near, "{dir}: {now:?}, was {was}, by {amount}");
            let far = |tris: &[[Vec3; 3]]| -> Vec<[Vec3; 3]> { tris.iter().filter(|t| t.iter().all(|p| p.dot(dir) < 0.0)).copied().collect() };
            assert!(same(&far(&after), &far(&solid)), "{dir}: the far side moved");
        }
    }

    #[test]
    fn what_lay_together_on_a_ball_lies_together_after_brushes_all_round_it() {
        // A ball, drawn and solid (the same triangles, as a planetoid's
        // are), and solid cut up another way: touched by brushes here and
        // there round it, overlapping, each its own way up, big and small,
        // raising and lowering. Drawn and solid are one surface still,
        // with no gap anywhere (what it holds is the same whatever it's
        // worked out about); cut up another way, it's within a couple of
        // centimetres of that. Touched again by the same brushes, little
        // more is cut (only where they stretched the ground), and held
        // still, hardly any.
        let r = 12.0;
        let field = Field::new(vec![crate::pull::Mass::ball(Vec3::ZERO, r)]);
        let mut drawn = ball(r, 16, false);
        let mut solid = triangles(&drawn);
        let mut other = quartered(&solid);
        let (whole, sides) = (holds(&solid, Vec3::ZERO), solid.len());
        let mut dabs = Vec::new();
        for k in 0..9 {
            let turn = k as f32 * 0.21;
            let dir = Vec3::new(turn.sin() * 0.8, 0.5 - 0.1 * k as f32, turn.cos()).normalize();
            let on = dir * out_along(&solid, dir)[0];
            let (radius, by) = [(4.0, 0.9), (2.0, -0.4), (6.0, 0.6)][k % 3];
            dabs.push(Dab::even_on(&field, on, radius, by));
            brushed_mesh(&mut drawn, &dabs[k]);
            solid = brushed_along(&solid, &dabs[k]);
            other = brushed_along(&other, &dabs[k]);
        }
        let shown = triangles(&drawn);
        assert!(solid.len() > 2 * sides && same(&solid, &shown), "{} triangles, from {sides}", solid.len());
        for tris in [&solid, &other] {
            let about = [Vec3::new(40.0, -25.0, 10.0), Vec3::new(-3.0, 60.0, -80.0)].map(|o| holds(tris, o));
            let at = holds(tris, Vec3::ZERO);
            assert!(about.iter().all(|v| (v - at).abs() < 1e-3) && (at - whole).abs() > 1.0, "holds {at} (was {whole}), or {about:?}");
        }
        let mut rng = crate::maze::Rng::new(4);
        let mut any = || (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0;
        let mut moved = 0;
        for _ in 0..3000 {
            let Some(dir) = Vec3::new(any(), any(), any()).try_normalize() else { continue };
            let (a, b) = (out_along(&solid, dir), out_along(&other, dir));
            assert!(a.len() == 1 && b.len() == 1 && (a[0] - b[0]).abs() < 0.02, "{dir}: at {a:?}, and cut up another way {b:?}");
            moved += ((a[0] - r).abs() > 0.1) as usize;
        }
        assert!(moved > 200, "{moved}");
        // (Touched again.)
        let was = (shown.len(), solid.len());
        for dab in &dabs {
            refine(&mut drawn, dab);
            let mut again = Vec::new();
            solid.iter().for_each(|t| split(*t, dab, &mut again));
            solid = again;
        }
        assert!(triangles(&drawn).len() < was.0 * 21 / 20 && solid.len() < was.1 * 21 / 20, "{was:?} then {}, {}", triangles(&drawn).len(), solid.len());
        // (Held still: a touch a frame at 4 m/s.)
        let again = Dab::even_on(&field, Vec3::new(0.3, 0.2, -1.0).normalize() * r, 4.0, 0.07);
        solid = brushed_along(&solid, &again);
        let once = solid.len();
        for _ in 0..20 {
            solid = brushed_along(&solid, &again);
        }
        assert!(solid.len() < once * 51 / 50, "{once} then {}", solid.len());
    }

    #[test]
    fn flattening_on_a_ball_levels_round_it_and_smoothing_leaves_it_round() {
        // The ground under a brush on the side of a ball, as it's found
        // (how high up the brush's column it is, at each point of its own
        // lattice): flattened to a metre over the ball, it's a metre over
        // it all through the brush's middle, round as the ball is, not
        // flat as a table; smoothed, the ball's left round, and a bump on
        // it's worn down.
        let r = 12.0;
        let field = Field::new(vec![crate::pull::Mass::ball(Vec3::ZERO, r)]);
        let at = Vec3::new(1.0, 0.2, 0.3).normalize() * r;
        let axes = Dab::axes_on(&field, at);
        let mut ground = Grid::over(axes.local(at).xz(), 5.0);
        let sphere = |q: Vec2| (r * r - q.length_squared()).max(0.0).sqrt();
        ground.values = ground.points().map(|q| Some(sphere(q))).collect();
        let flat = Dab::level_on(&field, at, 5.0, &ground, 1.0, 1.0);
        let mut tris = quartered(&triangles(&ball(r, 24, false)));
        for t in &mut tris {
            // (The ground under each corner is the corner itself.)
            lift_triangle_along(t, flat.up(), |p| flat.by(p, || Some(flat.height(p))));
        }
        let (mut middle, mut beyond) = (0, 0);
        for p in tris.iter().flatten() {
            let from = flat.across(*p).distance(flat.centre);
            if from < 2.3 && p.dot(at) > 0.0 {
                middle += 1;
                // (To within what the brush's lattice makes of something
                // round: it's straight between its points.)
                assert!((p.length() - r - 1.0).abs() < 0.03, "{from} m from the middle: {} over the ball", p.length() - r);
            } else if from > 5.0 || p.dot(at) < 0.0 {
                beyond += 1;
                assert!((p.length() - r).abs() < 0.05, "{from} m from the middle: moved");
            }
        }
        assert!(middle > 20 && beyond > 1000, "{middle} {beyond}");
        let smooth = Dab::smooth_on(&field, at, 5.0, &ground, 1.0);
        assert!(smooth.bent() && smooth.idle(), "smoothing a ball moves it");
        let mut bump = ground.clone();
        let centre = axes.local(at).xz();
        bump.values = bump.points().map(|q| Some(sphere(q) + if q.distance(centre) < 1.2 { 1.0 } else { 0.0 })).collect();
        let smooth = Dab::smooth_on(&field, at, 5.0, &bump, 1.0);
        let filled = (0..16).map(|k| smooth.at(centre + Vec2::from_angle(k as f32 * 0.39) * 2.0)).fold(f32::MIN, f32::max);
        assert!(smooth.at(centre) < -0.4 && filled > 0.01, "{} {filled}", smooth.at(centre));
    }

    #[test]
    fn a_brush_on_one_planetoid_leaves_another_over_it_where_it_is() {
        // Two balls 6 m apart, one over the other: raised on top of the
        // lower one, right under the other (as far as a brush 5 m wide
        // reaches up, the other's underside would be well inside it), the
        // ground goes up, and the underside of the other is where it was.
        let (low, high) = (crate::pull::Mass::ball(Vec3::ZERO, 12.0), crate::pull::Mass::ball(Vec3::Y * 26.0, 8.0));
        let field = Field::new(vec![low, high]);
        let over: Vec<[Vec3; 3]> = triangles(&ball(8.0, 12, false)).iter().map(|t| t.map(|p| p + high.at)).collect();
        let tris: Vec<[Vec3; 3]> = triangles(&ball(12.0, 16, false)).into_iter().chain(over.iter().copied()).collect();
        let dab = Dab::even_on(&field, Vec3::Y * 12.0, 5.0, 1.5);
        let after = brushed_along(&tris, &dab);
        let up = |tris: &[[Vec3; 3]]| hits(tris, Vec3::Y * 2.0, Vec3::Y);
        let (was, now) = (up(&tris), up(&after));
        assert!(was.len() == 3 && now.len() == 3 && now[0] > was[0] + 1.3, "{was:?} then {now:?}");
        assert!(now[1] == was[1] && now[2] == was[2], "the other ball moved: {was:?} then {now:?}");
    }

    #[test]
    fn inside_a_hollow_ball_raising_goes_inwards() {
        // Stood on the inside of a hollow ball, up is in towards its middle:
        // raised, the ground under the brush comes nearer the middle, and
        // the wall across from it stays where it is.
        let r = 30.0;
        let field = Field::new(vec![crate::pull::Mass { hollow: true, ..crate::pull::Mass::ball(Vec3::ZERO, r) }]);
        let solid = triangles(&ball(r, 24, true));
        let was = out_along(&solid, Vec3::NEG_Y)[0];
        let dab = Dab::even_on(&field, Vec3::NEG_Y * was, 5.0, 2.0);
        assert!(dab.up().distance(Vec3::Y) < 1e-5);
        let after = brushed_along(&solid, &dab);
        let amount = dab.amount(Vec3::NEG_Y * was);
        let now = out_along(&after, Vec3::NEG_Y);
        assert!(amount > 1.8 && now.len() == 1 && (now[0] - (was - amount)).abs() < 1e-4, "{now:?}, was {was}");
        assert!((out_along(&after, Vec3::Y)[0] - out_along(&solid, Vec3::Y)[0]).abs() < 1e-6);
    }

    #[test]
    fn on_a_blocks_face_and_its_round_edge_and_on_a_beam_raised_ground_goes_out_along_the_up_there() {
        // A ball, a block beside it and a beam between them (a world of
        // planetoids, as it's made): raised on the middle of one of the
        // block's faces, on the round edge between two of them, and on the
        // top of the beam, the ground there is that much further out along
        // the up there; the face across the block, and the underside of
        // the beam, are where they were.
        use crate::pull::{Core, Mass};
        let planetoids = crate::PlanetoidSettings { count: 2, shapes: 1.0, variety: 0.0, bumps: 0.0, trees: 0.0, bridges: true, ..Default::default() };
        let w = crate::generate(&crate::ProcSettings { kind: crate::Kind::Planetoids, planetoids, ..Default::default() }, 6).unwrap();
        let masses = w.pull.masses();
        let block = masses.iter().find(|m| matches!(m.core, Core::Box { half } if half.x > 0.0 && half.z > 0.0)).expect("a block");
        let beam = masses.iter().find(|m| matches!(m.core, Core::Box { half } if half.x == 0.0 && half.y > 0.0)).expect("a beam");
        let Core::Box { half } = block.core else { unreachable!() };
        // (A place on the mass's surface, from its own axes, and the way out
        // from it there.)
        let on = |m: &Mass, local: Vec3, out: Vec3| (m.at + m.rot * local, m.rot * out.normalize());
        let (r, h) = (block.radius, half);
        let spots = [
            ("face", on(block, Vec3::new(0.3, 0.2, h.z + r), Vec3::Z), on(block, Vec3::new(0.3, 0.2, -h.z - r), Vec3::NEG_Z)),
            ("edge", on(block, Vec3::new(h.x + r * FRAC_1_SQRT_2, 0.5, h.z + r * FRAC_1_SQRT_2), Vec3::new(1.0, 0.0, 1.0)), on(block, Vec3::new(-h.x - r * FRAC_1_SQRT_2, 0.5, -h.z - r * FRAC_1_SQRT_2), Vec3::new(-1.0, 0.0, -1.0))),
            ("beam", on(beam, Vec3::new(beam.radius, 0.5, 0.0), Vec3::X), on(beam, Vec3::new(-beam.radius, 0.5, 0.0), Vec3::NEG_X)),
        ];
        // (How far in from 5 m out the ground is, along the up at `p`.)
        let depth = |tris: &[[Vec3; 3]], (p, up): (Vec3, Vec3)| hits(tris, p + up * 5.0, -up)[0];
        for (name, at, across) in spots {
            let dab = Dab::even_on(&w.pull, at.0, 2.5, 1.0);
            assert!(dab.up().distance(at.1) < 0.02, "{name}: up {}, not {}", dab.up(), at.1);
            let after = brushed_along(&w.collision, &dab);
            let (was, now, amount) = (depth(&w.collision, at), depth(&after, at), dab.amount(at.0));
            assert!(amount > 0.8 && (was - now - amount).abs() < 0.03, "{name}: out from {was} to {now}, by {amount}");
            assert_eq!(depth(&after, across), depth(&w.collision, across), "{name}: across it");
        }
    }
    /// A stroke of a brush across `buf` and `solid`, a bump raised along
    /// it: thirty touches from (-9, -2) to (9, 2).
    fn stroked(buf: &mut MeshBuf, solid: &mut Vec<[Vec3; 3]>) {
        for k in 0..30 {
            let dab = Dab::even(Vec2::new(-9.0 + 18.0 * k as f32 / 29.0, 2.0 * (k as f32 * 0.4).sin()), 3.0, 0.08);
            brushed_mesh(buf, &dab);
            *solid = brushed(solid, &dab);
        }
    }

    #[test]
    fn a_stroke_leaves_a_great_flat_floor_in_few_more_triangles_than_its_lattice_and_tidied_in_fewer() {
        // A floor of two triangles, 80 m across: each touch cuts only what's
        // within its lattice, so a touch between two others makes no more
        // of them than it would alone.
        let (_, floor) = floor(1, 80.0, 0.0);
        let alone = brushed(&floor, &Dab::even(Vec2::new(0.1, 0.3), 4.0, 0.5)).len();
        let either = brushed(&brushed(&floor, &Dab::even(Vec2::new(-7.3, 0.2), 4.0, 0.5)), &Dab::even(Vec2::new(7.1, 0.4), 4.0, 0.5));
        let between = brushed(&either, &Dab::even(Vec2::new(0.1, 0.3), 4.0, 0.5));
        assert!(alone < 700 && between.len() - either.len() <= alone, "{alone} alone, {} between two others", between.len() - either.len());
        // A stroke along it, then tidied: what's drawn and what's solid
        // are the surface they were (as high everywhere, as big), in far
        // fewer triangles; under the bump, one to each triangle of the
        // lattice, and round it, a few.
        let (mut buf, mut solid) = self::floor(1, 80.0, 0.0);
        stroked(&mut buf, &mut solid);
        let (was_drawn, was_solid) = (triangles(&buf), solid.clone());
        let within = (Vec2::new(-14.0, -7.0), Vec2::new(14.0, 7.0));
        assert_eq!(tidy(&mut [&mut buf], within), vec![true]);
        let mut left: Vec<Option<[Vec3; 3]>> = solid.iter().map(|t| Some(*t)).collect();
        let mut more = Vec::new();
        for (members, parts) in tidy_solid(&solid, within) {
            assert!(parts.len() <= members.len());
            members.iter().for_each(|m| left[*m as usize] = None);
            more.extend(parts);
        }
        let solid: Vec<[Vec3; 3]> = left.into_iter().flatten().chain(more).collect();
        let drawn = triangles(&buf);
        eprintln!("drawn {} -> {}, solid {} -> {}", was_drawn.len(), drawn.len(), was_solid.len(), solid.len());
        for (was, now) in [(&was_drawn, &drawn), (&was_solid, &solid)] {
            assert!((area(was) - area(now)).abs() < 1e-3 * area(was), "{} and {}", area(was), area(now));
            for p in scattered(600, 13.0, 3).into_iter().map(|p| p * Vec2::new(1.0, 0.5)) {
                let (a, b) = (heights(was, p), heights(now, p));
                assert!(!a.is_empty() && !b.is_empty() && (a[0] - b[0]).abs() < 1e-3, "{p}: {a:?} and {b:?}");
            }
            assert!(now.len() * 2 < was.len(), "{} of {} left", now.len(), was.len());
        }
        let raised = drawn.iter().filter(|t| t.iter().any(|p| p.y > 1e-4)).count();
        let lattice = 2.0 * area(&drawn.iter().filter(|t| t.iter().any(|p| p.y > 1e-4)).copied().collect::<Vec<_>>()) / (0.5 * 0.5);
        assert!((raised as f32) < lattice * 1.15, "{raised} raised, {lattice} of the lattice's under them");
        assert!(drawn.len() - raised < raised / 2, "{} about the bump of {raised}", drawn.len() - raised);
        // No more is left hanging than was (where a touch's lattice
        // ended, its pieces' corners lie along the edge of what's beyond
        // it): of the edges within the stretch, fewer aren't an edge of
        // just one other triangle.
        let inner = |p: Vec3| p.x > -13.9 && p.x < 13.9 && p.z > -6.9 && p.z < 6.9;
        let key = |p: Vec3| (p * 2000.0).round().as_ivec3().to_array();
        let hanging = |tris: &[[Vec3; 3]]| {
            let mut edges: HashMap<([i32; 3], [i32; 3]), u32> = HashMap::new();
            for t in tris {
                for k in 0..3 {
                    let (a, b) = (t[k], t[(k + 1) % 3]);
                    if inner(a) && inner(b) {
                        *edges.entry(if key(a) < key(b) { (key(a), key(b)) } else { (key(b), key(a)) }).or_default() += 1;
                    }
                }
            }
            (edges.values().filter(|n| **n != 2).count(), edges.len())
        };
        let (was, now) = (hanging(&was_drawn), hanging(&drawn));
        eprintln!("hanging {was:?} -> {now:?}");
        assert!(now.1 > 500 && now.0 <= was.0 && now.0 * 20 < now.1, "{now:?} edges hanging, of {was:?}");
        // And tidied again, it's in no more triangles (the same ones, or
        // as many put together another way).
        tidy(&mut [&mut buf], within);
        let again = triangles(&buf);
        assert!(again.len() <= drawn.len() && again.len() * 10 > drawn.len() * 9 && (area(&again) - area(&drawn)).abs() < 1e-3 * area(&drawn), "{} then {}", drawn.len(), again.len());
        // What's drawn differently either side stays apart: a floor in
        // squares of two colours is cut and put back no coarser than its
        // squares.
        let mut b = Builder::default();
        for (i, j) in (0..8).flat_map(|i| (0..8).map(move |j| (i, j))) {
            let (x, z) = (i as f32 * 4.0 - 16.0, j as f32 * 4.0 - 16.0);
            let shade = if (i + j) % 2 == 0 { srgb(0.8, 0.8, 0.8) } else { srgb(0.2, 0.2, 0.2) };
            b.poly(Mat::Plain, &[Vec3::new(x, 0.0, z), Vec3::new(x, 0.0, z + 4.0), Vec3::new(x + 4.0, 0.0, z + 4.0), Vec3::new(x + 4.0, 0.0, z)], Vec3::Y, shade, Uv::World, true);
        }
        let mut buf = std::mem::take(&mut b.bufs[Mat::Plain as usize]);
        let mut solid = std::mem::take(&mut b.collision);
        let squares = buf.indices.len() / 3;
        stroked(&mut buf, &mut solid);
        tidy(&mut [&mut buf], (Vec2::splat(-15.9), Vec2::splat(15.9)));
        let colours: std::collections::HashSet<[i32; 3]> = buf.colors.iter().map(|c| [c[0], c[1], c[2]].map(|v| (v * 1000.0) as i32)).collect();
        assert!(colours.len() == 2 && buf.indices.len() / 3 >= squares, "{} colours", colours.len());
    }
}
