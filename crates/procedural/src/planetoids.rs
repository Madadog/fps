//! Planetoids: miniature planets and geometric shapes hanging in space,
//! each pulling towards its own surface ([`super::pull`]), so that whatever
//! is nearest is down: a body walks all the way round a ball, over the
//! edges of a block, through a ring's hole, and jumping high enough under
//! another's surface falls up onto it.
//!
//! The round ones are little worlds with ground of their own (hills, as
//! bumpy as asked, and trees on the green ones); the rest are a block, a
//! pill, a drum or a ring, their edges rounded, so down turns smoothly
//! going over them. Each new one is put beside one already there, their
//! surfaces about the gap asked apart, and (if asked) a beam joins the two,
//! to walk along on any side of it: stepping from the ground onto a beam's
//! foot, the beam becomes the ground.
//!
//! Round them all there may be a shell ([`Shell`]): a hollow sphere, a
//! bowl, a tube with its ends open or closed, or half a tube, as big as
//! asked, whose inside pulls as the planetoids do: stood on it, they hang
//! overhead. Ground can be mixed in over it too, as bumpy as asked. The
//! closed ones are drawn from inside only (so the sun shines in, and they're
//! seen into from outside); the open ones have a rim to walk over and an
//! outside to walk on. Pillars stand from it to the planetoids nearest it.
//!
//! The nav graph is places to stand all over every surface, a few metres
//! apart, joined to their neighbours, and across where a beam meets what
//! it joins; without beams, what's near enough to jump to is joined as a
//! jump. The start's on top of the first planetoid, the goal as far from
//! it as can be walked.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use bevy_color::{ColorToComponents, LinearRgba};
use bevy_math::{Quat, Vec3, Vec3Swizzles};
use bevy_platform::collections::{HashMap, HashSet};

use super::mesh::{Builder, Mat, TEX, blob, mix, rand, scale, srgb, tube, vary};
use super::noise::fbm3;
use super::pull::{Core, Field, Mass};
use super::terrain::smoothstep;
use super::{NavGraph, World, finish, plural};
use crate::maze::Rng;

/// What's round the whole of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Shell {
    /// Nothing: open space.
    #[default]
    None,
    /// A hollow ball.
    Sphere,
    /// The bottom of one, open above.
    Bowl,
    /// A tube lying on its side, its ends open.
    Cylinder,
    /// A tube with its ends closed: a can.
    Capped,
    /// The lower half of a tube: a trough.
    HalfCylinder,
}

impl Shell {
    pub const ALL: [Shell; 6] = [Shell::None, Shell::Sphere, Shell::Bowl, Shell::Cylinder, Shell::Capped, Shell::HalfCylinder];

    pub fn name(self) -> &'static str {
        match self {
            Shell::None => "None",
            Shell::Sphere => "Sphere",
            Shell::Bowl => "Bowl",
            Shell::Cylinder => "Cylinder",
            Shell::Capped => "Capped cylinder",
            Shell::HalfCylinder => "Half-cylinder",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Shell::None => "Open space round the planetoids.",
            Shell::Sphere => "A hollow ball round them all: its inside is ground, all the way round and overhead.",
            Shell::Bowl => "A bowl under them, open to the sky: over its rim is its outside, to walk on too.",
            Shell::Cylinder => "A tube on its side, open at both ends: the ground curls up either side and meets overhead.",
            Shell::Capped => "A tube with its ends closed: round its wall, and up onto either end.",
            Shell::HalfCylinder => "Half a tube, like a trough: the ground curls up either side to its edges.",
        }
    }

    /// The one a name means (for the harness, the game's `debug`): its
    /// name or the start of it, spaces and case aside; or tube, can, trough.
    pub fn named(name: &str) -> Option<Shell> {
        let key = |s: &str| s.to_lowercase().replace([' ', '-', '_'], "");
        let wanted = key(name);
        match wanted.as_str() {
            "" => None,
            "tube" => Some(Shell::Cylinder),
            "can" => Some(Shell::Capped),
            "trough" => Some(Shell::HalfCylinder),
            _ => Shell::ALL.into_iter().find(|s| key(s.name()) == wanted).or_else(|| Shell::ALL.into_iter().find(|s| key(s.name()).starts_with(&wanted))),
        }
    }

    /// It has a length as well as a radius.
    pub fn long(self) -> bool {
        matches!(self, Shell::Cylinder | Shell::Capped | Shell::HalfCylinder)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlanetoidSettings {
    /// How many planetoids (fewer, if no more fit in the shell).
    pub count: u32,
    /// How big they are (m: a round one's radius), and how much they
    /// differ (0: all the same; 1: from under half that to nearly twice).
    pub size: f32,
    pub variety: f32,
    /// How many of them are geometric shapes rather than round (0 to 1).
    pub shapes: f32,
    /// How far apart their surfaces are (m): near enough, and a jump
    /// takes a body from one to the next.
    pub gap: f32,
    /// Beams between them (and pillars from the shell) to walk along.
    pub bridges: bool,
    /// How bumpy the round ones' ground is (0 to 1), and how many trees
    /// stand on the green ones (and on a shell's ground).
    pub bumps: f32,
    pub trees: f32,
    /// What's round them all, and how big it is: its radius (m); a tube's
    /// length (m); how deep a bowl is, as a share of its radius (1: half
    /// a ball).
    pub shell: Shell,
    pub shell_radius: f32,
    pub shell_length: f32,
    pub shell_depth: f32,
    /// How much bumpy ground is mixed in over its inside (0: smooth as the
    /// shape; 1: hills all over it).
    pub shell_bumps: f32,
}

impl Default for PlanetoidSettings {
    fn default() -> Self {
        Self {
            count: 9,
            size: 16.0,
            variety: 0.5,
            shapes: 0.45,
            gap: 9.0,
            bridges: true,
            bumps: 0.45,
            trees: 0.4,
            shell: Shell::None,
            shell_radius: 110.0,
            shell_length: 280.0,
            shell_depth: 0.7,
            shell_bumps: 0.3,
        }
    }
}

/// Half as thick as an open shell's wall is (m).
const WALL: f32 = 1.5;
/// Surfaces this near (m) are jumped between (without beams).
const JUMP: f32 = 4.5;
/// A place to stand needs this much room round the middle of a body stood
/// there, and round its head (m), clear of every other surface: else it's
/// under one (a beam's foot), and no place at all.
const ROOM: (f32, f32) = (0.9, 0.65);

/// What a body is, for how it's made and drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    Globe,
    Block,
    Pill,
    Drum,
    Ring,
    Beam,
    Shell,
}

/// What a surface is drawn with: one colour, or from low ground through
/// the middle to the heights.
#[derive(Clone, Copy)]
struct Look {
    mat: Mat,
    low: LinearRgba,
    mid: LinearRgba,
    high: LinearRgba,
    /// What its trees' leaves are like, if trees grow on it; and whether
    /// they're conifers.
    leaf: Option<(LinearRgba, bool)>,
}

impl Look {
    fn plain(mat: Mat, c: LinearRgba) -> Look {
        Look { mat, low: c, mid: c, high: c, leaf: None }
    }

    /// The colour `t` of the way up from the lowest ground to the highest.
    fn at(&self, t: f32) -> LinearRgba {
        if t < 0.5 { mix(self.low, self.mid, t * 2.0) } else { mix(self.mid, self.high, t * 2.0 - 1.0) }
    }
}

/// One of the things the world's made of.
struct Body {
    mass: Mass,
    sort: Sort,
    /// Its ground: how high the hills reach over its smooth surface (m),
    /// how far across they are (m), and which.
    bumps: (f32, f32, u32),
    /// How its ground is drawn, and the rest of it (a shell's outside).
    look: Look,
    back: Look,
    /// Where beams run into it, and how thick: the ground's smooth there.
    roots: Vec<(Vec3, f32)>,
    /// How far apart its corners are (m), and every how many there's a
    /// place to stand.
    step: f32,
    stride: usize,
    /// A few points all over its smooth surface, from its middle (to tell
    /// how far from another it is).
    rough: Vec<Vec3>,
}

impl Body {
    fn new(mass: Mass, sort: Sort, look: Look) -> Body {
        let size = mass.reach();
        let (step, stride) = match sort {
            Sort::Shell => ((size / 45.0).clamp(2.0, 4.0), 3),
            Sort::Beam => (0.9, 4),
            _ => ((size / 13.0).clamp(1.0, 2.4), 3),
        };
        let rough = patches(&Mass { at: Vec3::ZERO, ..mass }, (size / 5.0).max(1.5), 1).into_iter().flat_map(|p| p.at).map(|(p, ..)| p).collect();
        Body { mass, sort, bumps: (0.0, 1.0, 0), look, back: look, roots: Vec::new(), step, stride, rough }
    }

    /// How high its ground is over its smooth surface at `p` (on it).
    fn ground(&self, p: Vec3) -> f32 {
        let (high, across, which) = self.bumps;
        if high <= 0.0 {
            return 0.0;
        }
        // Low ground and heights, each near enough level, and slopes between.
        let hills = smoothstep(-0.5, 0.5, fbm3(p / across, 3, 0.45, which));
        let clear = self.roots.iter().map(|(at, r)| smoothstep(*r + 0.5, *r + 7.0, p.distance(*at))).fold(1.0, f32::min);
        high * hills * clear
    }

    /// How near `p` is to its ground (below zero: under it), if that's
    /// within `reach`: else at least `reach`.
    fn near(&self, p: Vec3, reach: f32) -> f32 {
        let solid = !self.mass.hollow && !self.mass.core.sheet();
        if solid && p.distance(self.mass.at) - self.mass.reach() - self.bumps.0 > reach {
            return reach;
        }
        let (h, up) = self.mass.over(p);
        if h - self.bumps.0 > reach { reach } else { h - self.ground(p - up * h) }
    }
}

/// How far apart two bodies' smooth surfaces are (roughly), if that's
/// within `reach`: else at least `reach`.
fn apart(a: &Body, at: Vec3, b: &Body, reach: f32) -> f32 {
    if at.distance(b.mass.at) - a.mass.reach() - b.mass.reach() > reach && b.sort != Sort::Shell {
        return reach;
    }
    let one = a.rough.iter().map(|s| b.mass.over(at + *s).0);
    let other = b.rough.iter().map(|s| Mass { at, ..a.mass }.over(b.mass.at + *s).0);
    one.chain(other).fold(reach, f32::min)
}

/// A grid of corners over part of a body's surface.
struct Patch {
    /// How many across and how many rows.
    nu: usize,
    nv: usize,
    /// Each, row by row: where it is on the smooth surface, which way up
    /// is there, and how much of the ground's bumps it has (0 to 1).
    at: Vec<(Vec3, Vec3, f32)>,
    /// Which columns and which rows have places to stand.
    marks: (Vec<usize>, Vec<usize>),
    /// The side that's stood on (a sheet's inside): with ground, and ways
    /// over it.
    stood: bool,
}

/// A patch as it's first made: about the core's middle, in its own axes,
/// each corner a point of the core and the way out from it there.
struct Raw {
    nu: usize,
    nv: usize,
    at: Vec<(Vec3, Vec3)>,
    marks: (Vec<usize>, Vec<usize>),
    /// A box's +y face, a drum's top: a sheet's inside, once it's bent.
    top: bool,
}

/// Of `n` steps, which have a place to stand: about every `stride`, the
/// first and the last always.
fn marks(n: usize, stride: usize) -> Vec<usize> {
    let parts = ((n as f32 / stride as f32).round() as usize).max(1);
    (0..=parts).map(|k| (k * n + parts / 2) / parts).collect()
}

/// The corners along one way across a rounded box's face: how far along
/// the core each is and the tangent of how far round the edge (from the
/// middle of the face: -45° to 45°, if it's `round` at its ends that way),
/// and which have places to stand.
fn stations(h: f32, r: f32, step: f32, stride: usize, round: bool) -> (Vec<(f32, f32)>, Vec<usize>) {
    let arc = ((r * FRAC_PI_4 / step).ceil() as usize).max(2);
    let flat = if h > 0.0 { ((2.0 * h / step).ceil() as usize).max(1) } else { 0 };
    let mut out = vec![(-h, if round { -1.0 } else { 0.0 })];
    let mut marked = vec![0];
    let mut run = |n: usize, at: &dyn Fn(usize) -> (f32, f32)| {
        let from = out.len() - 1;
        out.extend((1..=n).map(at));
        marked.extend(marks(n, stride).into_iter().skip(1).map(|k| from + k));
    };
    if round {
        run(arc, &|k| (-h, if k == arc { 0.0 } else { (FRAC_PI_4 * (k as f32 / arc as f32 - 1.0)).tan() }));
    }
    if flat > 0 {
        run(flat, &|k| (if k == flat { h } else { -h + 2.0 * h * k as f32 / flat as f32 }, 0.0));
    }
    if round {
        run(arc, &|k| (h, if k == arc { 1.0 } else { (FRAC_PI_4 * k as f32 / arc as f32).tan() }));
    }
    (out, marked)
}

/// A rounded box's faces (a ball's, a pill's), each a grid: its flat
/// middle, and its share of the round edges and corners about it. With
/// `wrap`, none at its ends along x (they meet, bent round into a tube).
fn box_patches(half: Vec3, r: f32, step: f32, stride: usize, wrap: bool) -> Vec<Raw> {
    let mut out = Vec::new();
    for k in 0..3 {
        if wrap && k == 0 {
            continue;
        }
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        let (us, mu) = stations(half[i], r, step, stride, !(wrap && i == 0));
        let (vs, mv) = stations(half[j], r, step, stride, !(wrap && j == 0));
        for sign in [-1.0, 1.0] {
            let mut at = Vec::with_capacity(us.len() * vs.len());
            for &(cv, tv) in &vs {
                for &(cu, tu) in &us {
                    let (mut c, mut d) = (Vec3::ZERO, Vec3::ZERO);
                    (c[i], c[j], c[k]) = (cu, cv, sign * half[k]);
                    (d[i], d[j], d[k]) = (tu, tv, sign);
                    at.push((c, d.normalize()));
                }
            }
            out.push(Raw { nu: us.len(), nv: vs.len(), at, marks: (mu.clone(), mv.clone()), top: k == 1 && sign > 0.0 });
        }
    }
    out
}

/// A square's point (each of `a` and `b` from -1 to 1) on a disc, its
/// edge on the rim: how far out (0 to 1) and how far round.
fn onto_disc(a: f32, b: f32) -> (f32, f32) {
    if a == 0.0 && b == 0.0 {
        (0.0, 0.0)
    } else if a.abs() > b.abs() {
        (a.abs(), FRAC_PI_4 * (b / a) + if a < 0.0 { PI } else { 0.0 })
    } else {
        (b.abs(), FRAC_PI_2 - FRAC_PI_4 * (a / b) + if b < 0.0 { PI } else { 0.0 })
    }
}

/// A rounded drum's top and bottom (each a square grid drawn out to a
/// disc) and the strip round its side, from the one's rim to the other's.
fn drum_patches(radius: f32, half: f32, r: f32, step: f32, stride: usize) -> Vec<Raw> {
    let m = ((FRAC_PI_2 * (radius + r) / step).ceil() as usize).max(2);
    let side = marks(m, stride);
    let mut out = Vec::new();
    for sign in [1.0, -1.0] {
        let mut at = Vec::with_capacity((m + 1) * (m + 1));
        for j in 0..=m {
            for i in 0..=m {
                let (rho, phi) = onto_disc(2.0 * i as f32 / m as f32 - 1.0, 2.0 * j as f32 / m as f32 - 1.0);
                at.push((Vec3::new(radius * rho * phi.cos(), sign * half, radius * rho * phi.sin()), Vec3::Y * sign));
            }
        }
        out.push(Raw { nu: m + 1, nv: m + 1, at, marks: (side.clone(), side.clone()), top: sign > 0.0 });
    }
    // Down the side: round the top's rim, the wall, round the bottom's.
    let arc = ((r * FRAC_PI_2 / step).ceil() as usize).max(2);
    let wall = if half > 0.0 { ((2.0 * half / step).ceil() as usize).max(1) } else { 0 };
    let mut rows: Vec<(f32, f32)> = (0..=arc).map(|q| (half, FRAC_PI_2 * q as f32 / arc as f32)).collect();
    rows.extend((1..=wall).map(|q| (half - 2.0 * half * q as f32 / wall as f32, FRAC_PI_2)));
    rows.extend((1..=arc).map(|q| (-half, FRAC_PI_2 * (1.0 + q as f32 / arc as f32))));
    let mut down = marks(arc, stride);
    if wall > 0 {
        down.extend(marks(wall, stride).into_iter().skip(1).map(|k| arc + k));
    }
    down.extend(marks(arc, stride).into_iter().skip(1).map(|k| arc + wall + k));
    let mut at = Vec::with_capacity(rows.len() * (4 * m + 1));
    for &(y, tip) in &rows {
        for k in 0..=4 * m {
            let round = -FRAC_PI_4 + FRAC_PI_2 * (k % (4 * m)) as f32 / m as f32;
            let out_way = Vec3::new(round.cos(), 0.0, round.sin());
            at.push((out_way * radius + Vec3::Y * y, out_way * tip.sin() + Vec3::Y * tip.cos()));
        }
    }
    let about = (0..4).flat_map(|q| side.iter().skip(if q == 0 { 0 } else { 1 }).map(move |k| q * m + k)).collect();
    out.push(Raw { nu: 4 * m + 1, nv: rows.len(), at, marks: (about, down), top: false });
    out
}

/// A ring's tube, all the way round both ways.
fn ring_patch(radius: f32, r: f32, step: f32, stride: usize) -> Raw {
    let nu = ((TAU * (radius + r) / step).ceil() as usize).max(8);
    let nv = ((TAU * r / step).ceil() as usize).max(6);
    let mut at = Vec::with_capacity((nu + 1) * (nv + 1));
    for j in 0..=nv {
        let v = TAU * (j % nv) as f32 / nv as f32;
        for i in 0..=nu {
            let u = TAU * (i % nu) as f32 / nu as f32;
            let out_way = Vec3::new(u.cos(), 0.0, u.sin());
            at.push((out_way * radius, out_way * v.cos() + Vec3::Y * v.sin()));
        }
    }
    Raw { nu: nu + 1, nv: nv + 1, at, marks: (marks(nu, stride), marks(nv, stride)), top: false }
}

/// A mass's smooth surface as grids of corners about `step` apart, with a
/// place to stand every `stride` of them.
fn patches(m: &Mass, step: f32, stride: usize) -> Vec<Patch> {
    let t = m.radius;
    // (How much of its bumps a sheet's ground has, this far from its edge.)
    let inland = |edge: f32| smoothstep(1.0, 12.0, edge);
    let place = |raw: Raw, stood: bool, f: &dyn Fn(Vec3, Vec3) -> (Vec3, Vec3, f32)| {
        let at = raw.at.iter().map(|&(c, d)| f(c, d)).map(|(p, n, share)| (m.at + m.rot * p, m.rot * n, share)).collect();
        Patch { nu: raw.nu, nv: raw.nv, at, marks: raw.marks, stood }
    };
    // Laid round a core as it is: out from it, or (hollow) facing it.
    let plain = |raw: Raw| place(raw, true, &|c, d| (c + d * t, if m.hollow { -d } else { d }, 1.0));
    match m.core {
        Core::Box { half } => box_patches(half, t, step, stride, false).into_iter().map(plain).collect(),
        Core::Drum { radius, half } if radius < 1e-3 => box_patches(Vec3::Y * half, t, step, stride, false).into_iter().map(plain).collect(),
        Core::Drum { radius, half } => drum_patches(radius, half, t, step, stride).into_iter().map(plain).collect(),
        Core::Ring { radius } => vec![plain(ring_patch(radius, t, step, stride))],
        // A slab bent round into a tube (or part of one), its +y face inwards.
        Core::Trough { radius, half, angle } => {
            let wrap = angle > PI - 1e-3;
            let slab = Vec3::new(angle * radius, 0.0, half);
            let raws = box_patches(slab, t, step, stride, wrap);
            raws.into_iter()
                .map(|raw| {
                    let top = raw.top;
                    place(raw, top, &|c, d| {
                        let round = c.x / radius;
                        let (along, inward) = (Vec3::new(round.cos(), round.sin(), 0.0), Vec3::new(-round.sin(), round.cos(), 0.0));
                        let n = along * d.x + inward * d.y + Vec3::Z * d.z;
                        let edge = if wrap { half - c.z.abs() } else { (half - c.z.abs()).min(slab.x - c.x.abs()) };
                        (Vec3::new(round.sin() * radius, -round.cos() * radius, c.z) + n * t, n, if top { inland(edge) } else { 0.0 })
                    })
                })
                .collect()
        }
        // A disc bent up into a bowl, its top inwards.
        Core::Cap { radius, angle } => {
            let disc = angle * radius;
            let raws = drum_patches(disc, 0.0, t, step, stride);
            raws.into_iter()
                .map(|raw| {
                    let top = raw.top;
                    place(raw, top, &|c, d| {
                        let rho = c.xz().length();
                        let across = if rho > 1e-6 { c.xz() / rho } else { bevy_math::Vec2::X };
                        let tip = rho / radius;
                        let way = Vec3::new(tip.sin() * across.x, -tip.cos(), tip.sin() * across.y);
                        let onward = Vec3::new(tip.cos() * across.x, tip.sin(), tip.cos() * across.y);
                        let n = onward * d.xz().dot(across) - way * d.y;
                        (way * radius + n * t, n, if top { inland(disc - rho) } else { 0.0 })
                    })
                })
                .collect()
        }
    }
}

/// A patch drawn and made solid, its ground bumpy where it's stood on:
/// where each of its corners came to be.
fn lay(b: &mut Builder, body: &Body, patch: &Patch) -> Vec<Vec3> {
    let (nu, nv) = (patch.nu, patch.nv);
    let look = if patch.stood { body.look } else { body.back };
    let (high, _, which) = body.bumps;
    let bumpy = patch.stood && high > 0.0;
    let (mut pos, mut normals, mut colors) = (Vec::with_capacity(nu * nv), Vec::with_capacity(nu * nv), Vec::with_capacity(nu * nv));
    for &(p, up, share) in &patch.at {
        let (h, n) = if bumpy && share > 0.0 {
            // (Its slope, from how the ground's height changes round about.)
            const D: f32 = 0.2;
            let h = body.ground(p);
            let grad = Vec3::new(body.ground(p + Vec3::X * D) - h, body.ground(p + Vec3::Y * D) - h, body.ground(p + Vec3::Z * D) - h) * (share / D);
            (h * share, (up - (grad - up * grad.dot(up))).normalize())
        } else {
            (0.0, up)
        };
        pos.push(p + up * h);
        normals.push(n);
        let shade = 1.0 + 0.09 * fbm3(p / 2.3, 2, 0.5, which ^ 0x5bd1);
        colors.push(scale(look.at(if bumpy { h / high } else { 0.5 }), shade));
    }
    // The picture laid along its rows and columns, as far apart as they
    // are across its middle.
    let length = |ks: &mut dyn Iterator<Item = (usize, usize)>| ks.map(|(a, c)| pos[a].distance(pos[c])).sum::<f32>();
    let su = length(&mut (0..nu - 1).map(|i| ((nv / 2) * nu + i, (nv / 2) * nu + i + 1))) / (nu - 1) as f32 / TEX;
    let sv = length(&mut (0..nv - 1).map(|j| (j * nu + nu / 2, (j + 1) * nu + nu / 2))) / (nv - 1) as f32 / TEX;
    let buf = &mut b.bufs[look.mat as usize];
    let base = buf.positions.len() as u32;
    for k in 0..nu * nv {
        buf.positions.push(pos[k].to_array());
        buf.normals.push(normals[k].to_array());
        buf.uvs.push([(k % nu) as f32 * su, (k / nu) as f32 * sv]);
        buf.colors.push(colors[k].to_f32_array());
    }
    for j in 0..nv - 1 {
        for i in 0..nu - 1 {
            let (a, c, d, e) = (j * nu + i, j * nu + i + 1, (j + 1) * nu + i, (j + 1) * nu + i + 1);
            // Split along the shorter way across.
            let halves = if pos[a].distance_squared(pos[e]) <= pos[c].distance_squared(pos[d]) { [[a, c, e], [a, e, d]] } else { [[a, c, d], [c, e, d]] };
            for t in halves {
                let n = (pos[t[1]] - pos[t[0]]).cross(pos[t[2]] - pos[t[0]]);
                if n.length_squared() < 1e-10 {
                    continue;
                }
                // Wound to face the way that's up from it.
                let t = if n.dot(normals[t[0]] + normals[t[1]] + normals[t[2]]) < 0.0 { [t[0], t[2], t[1]] } else { t };
                buf.indices.extend(t.map(|k| base + k as u32));
                b.collision.push(t.map(|k| pos[k]));
            }
        }
    }
    pos
}

/// The places to stand, as they're found: those put down already by where
/// they are (a corner two patches share is one place), whose each is, and
/// which are joined.
#[derive(Default)]
struct Ways {
    nav: NavGraph,
    found: HashMap<(i32, i32, i32), Vec<u32>>,
    owner: Vec<u32>,
    joined: HashSet<(u32, u32)>,
}

impl Ways {
    /// The place at `p` (on `body`): the one there already, or a new one.
    fn node(&mut self, p: Vec3, body: u32) -> u32 {
        const CELL: f32 = 0.25;
        let c = (p / CELL).floor().as_ivec3();
        for (dx, dy, dz) in (-1..=1).flat_map(|x| (-1..=1).flat_map(move |y| (-1..=1).map(move |z| (x, y, z)))) {
            let near = self.found.get(&(c.x + dx, c.y + dy, c.z + dz)).into_iter().flatten();
            if let Some(k) = near.copied().find(|k| self.nav.nodes[*k as usize].distance_squared(p) < 0.05 * 0.05) {
                return k;
            }
        }
        let k = self.nav.add_node(p);
        self.found.entry((c.x, c.y, c.z)).or_default().push(k);
        self.owner.push(body);
        k
    }

    /// A way between two places (once).
    fn join(&mut self, a: u32, c: u32, jump: bool) {
        if a == c || !self.joined.insert((a.min(c), a.max(c))) {
            return;
        }
        if jump { self.nav.add_jumps(a, c, Vec::new()) } else { self.nav.add_edge(a, c, Vec::new()) }
    }
}

/// A tree standing at `base`, `up` its way up.
fn tree(b: &mut Builder, base: Vec3, up: Vec3, height: f32, (leaf, conifer): (LinearRgba, bool), rng: &mut Rng) {
    let bark = vary(srgb(0.40, 0.29, 0.19), rng, 0.15);
    let r = (height * 0.045).max(0.14);
    let leaf = vary(leaf, rng, 0.16);
    let mark = b.mark();
    tube(b, Mat::Plain, base - up * 0.5, base + up * height * if conifer { 0.3 } else { 0.5 }, (r, r * 0.8), 6, bark, true);
    if conifer {
        for tier in 0..3 {
            let f = tier as f32 / 3.0;
            let (from, to) = (height * (0.22 + 0.24 * f), height * (0.62 + 0.19 * f + if tier == 2 { 0.19 } else { 0.0 }));
            tube(b, Mat::Plain, base + up * from, base + up * to, (height * (0.27 - 0.07 * f), 0.0), 8, scale(leaf, 0.9 + 0.1 * f), false);
        }
    } else {
        blob(b, base + up * height * 0.64, height * 0.34, leaf, rng);
    }
    b.grown(mark, base, up, height);
}

/// The space the planetoids are put in: the shell round it, if any.
struct Room {
    shell: Shell,
    radius: f32,
    half: f32,
    /// How high a bowl's rim is (from its middle).
    rim: f32,
    mass: Option<Mass>,
}

impl Room {
    fn new(s: &PlanetoidSettings) -> Room {
        let radius = s.shell_radius.clamp(30.0, 400.0);
        let half = (s.shell_length * 0.5).clamp(radius * 0.4, 600.0);
        let sheet = |core: Core| Mass { at: Vec3::ZERO, rot: Quat::IDENTITY, core, radius: WALL, hollow: false };
        let angle = (1.0 - s.shell_depth.clamp(0.1, 1.6)).acos();
        let mass = match s.shell {
            Shell::None => None,
            Shell::Sphere => Some(Mass { hollow: true, ..Mass::ball(Vec3::ZERO, radius) }),
            Shell::Bowl => Some(sheet(Core::Cap { radius: radius + WALL, angle })),
            Shell::Cylinder => Some(sheet(Core::Trough { radius: radius + WALL, half, angle: PI })),
            Shell::HalfCylinder => Some(sheet(Core::Trough { radius: radius + WALL, half, angle: FRAC_PI_2 })),
            Shell::Capped => {
                // (Round where its wall meets its ends, to walk up onto them.)
                let round = (radius * 0.3).clamp(3.0, 25.0).min(half * 0.6);
                let core = Core::Drum { radius: radius - round, half: half - round };
                Some(Mass { at: Vec3::ZERO, rot: Quat::from_rotation_x(FRAC_PI_2), core, radius: round, hollow: true })
            }
        };
        Room { shell: s.shell, radius, half, rim: -radius * angle.cos(), mass }
    }

    /// Whether something at `p` is inside it, with `clear` to spare.
    fn holds(&self, p: Vec3, clear: f32) -> bool {
        let (r, h) = (self.radius, self.half);
        match self.shell {
            Shell::None => true,
            Shell::Sphere => p.length() + clear <= r,
            Shell::Bowl => p.length() + clear <= r && p.y <= self.rim + 0.3 * r,
            Shell::Cylinder | Shell::Capped => p.xy().length() + clear <= r && p.z.abs() + clear <= h,
            Shell::HalfCylinder => p.xy().length() + clear <= r && p.z.abs() + clear <= h && p.y <= 0.25 * r,
        }
    }

    /// Where the first planetoid goes, needing `clear` about it.
    fn middle(&self, clear: f32) -> Vec3 {
        match self.shell {
            Shell::Bowl | Shell::HalfCylinder => Vec3::Y * (clear * 1.4 - self.radius).min(0.0),
            _ => Vec3::ZERO,
        }
    }
}

/// How the round ones' ground is coloured: its low ground, its middle, its
/// heights, and its trees' leaves (if any grow on it; conifers or not).
fn grounds() -> [Look; 6] {
    let look = |low: [f32; 3], mid: [f32; 3], high: [f32; 3], leaf: Option<([f32; 3], bool)>| Look {
        mat: Mat::Plain,
        low: srgb(low[0], low[1], low[2]),
        mid: srgb(mid[0], mid[1], mid[2]),
        high: srgb(high[0], high[1], high[2]),
        leaf: leaf.map(|(c, conifer)| (srgb(c[0], c[1], c[2]), conifer)),
    };
    [
        // Meadow, pine wood, autumn, desert, ice, somewhere stranger.
        look([0.74, 0.68, 0.47], [0.34, 0.56, 0.25], [0.52, 0.50, 0.46], Some(([0.33, 0.55, 0.22], false))),
        look([0.36, 0.42, 0.26], [0.24, 0.43, 0.24], [0.60, 0.60, 0.62], Some(([0.17, 0.38, 0.20], true))),
        look([0.47, 0.42, 0.27], [0.66, 0.50, 0.24], [0.50, 0.33, 0.24], Some(([0.80, 0.42, 0.14], false))),
        look([0.82, 0.66, 0.42], [0.74, 0.48, 0.28], [0.52, 0.32, 0.22], None),
        look([0.55, 0.68, 0.82], [0.86, 0.91, 0.96], [0.97, 0.98, 1.0], None),
        look([0.36, 0.27, 0.52], [0.25, 0.55, 0.56], [0.86, 0.58, 0.76], Some(([0.86, 0.45, 0.70], false))),
    ]
}

/// What a geometric one is made of.
fn stuff(rng: &mut Rng) -> Look {
    let all = [
        (Mat::Brick, [0.63, 0.31, 0.25]),
        (Mat::Concrete, [0.64, 0.64, 0.62]),
        (Mat::Ceramic, [0.30, 0.62, 0.63]),
        (Mat::Stone, [0.56, 0.53, 0.48]),
        (Mat::Planks, [0.62, 0.46, 0.28]),
        (Mat::Concrete, [0.86, 0.70, 0.26]),
        (Mat::Ceramic, [0.30, 0.43, 0.76]),
        (Mat::Stone, [0.60, 0.36, 0.56]),
    ];
    let (mat, c) = all[rng.below(all.len())];
    Look::plain(mat, vary(srgb(c[0], c[1], c[2]), rng, 0.1))
}

/// The places and the ways between them, without those cut off from all but
/// a few others (one left on a beam's foot, the rest of it under the
/// ground); and where `start` is among those kept.
fn without_strays(nav: NavGraph, start: u32) -> (NavGraph, u32) {
    let n = nav.nodes.len();
    // Which lot of places joined to each other each is in, and how many
    // are in each.
    let (mut lot, mut sizes) = (vec![usize::MAX; n], Vec::new());
    for from in 0..n {
        if lot[from] != usize::MAX {
            continue;
        }
        let (mut stack, mut size) = (vec![from], 0);
        lot[from] = sizes.len();
        while let Some(k) = stack.pop() {
            size += 1;
            for &(_, to) in &nav.adj[k] {
                if lot[to as usize] == usize::MAX {
                    lot[to as usize] = sizes.len();
                    stack.push(to as usize);
                }
            }
        }
        sizes.push(size);
    }
    let keep = |k: usize| sizes[lot[k]] >= 6 || lot[k] == lot[start as usize];
    let mut out = NavGraph::default();
    let now: Vec<u32> = (0..n).map(|k| if keep(k) { out.add_node(nav.nodes[k]) } else { u32::MAX }).collect();
    for e in &nav.edges {
        let (a, c) = (now[e.a as usize], now[e.b as usize]);
        if a != u32::MAX && c != u32::MAX {
            if e.jumps { out.add_jumps(a, c, e.via.clone()) } else { out.add_edge(a, c, e.via.clone()) }
        }
    }
    (out, now[start as usize])
}

/// The points of two bodies' smooth surfaces nearest each other (the
/// first's, the second's), starting from `from` on the first.
fn nearest(a: &Mass, c: &Mass, from: Vec3) -> (Vec3, Vec3) {
    let (mut p, mut q) = (from, c.under(from));
    for _ in 0..12 {
        p = a.under(q);
        q = c.under(p);
    }
    (p, q)
}

pub fn generate(s: &PlanetoidSettings, seed: u64) -> Result<World, String> {
    let mut rng = Rng::new(seed ^ 0x504c_414e_4554);
    let room = Room::new(s);
    let gap = s.gap.clamp(1.5, 60.0);
    // No bigger than the shell has room for.
    let most = if room.mass.is_some() { room.radius.min(if s.shell.long() { room.half } else { f32::MAX }) * 0.32 } else { 60.0 };
    let size = s.size.clamp(5.0, 60.0).min(most);
    let grounds = grounds();

    // The planetoids: the first in the middle, each after it beside one
    // already there, their surfaces about the gap apart.
    let mut bodies: Vec<Body> = Vec::new();
    let mut beside: Vec<usize> = Vec::new();
    for k in 0..s.count.clamp(1, 60) as usize {
        let r = (size * (1.0 + s.variety.clamp(0.0, 1.0) * rand(&mut rng, -0.6, 0.85))).clamp(5.0, most);
        let spin = Quat::from_axis_angle(Vec3::new(rand(&mut rng, -1.0, 1.0), rand(&mut rng, -1.0, 1.0), rand(&mut rng, -1.0, 1.0)).normalize_or(Vec3::Y), rand(&mut rng, 0.0, TAU));
        let geometric = k > 0 && rng.chance(s.shapes);
        let sort = if geometric { [Sort::Block, Sort::Pill, Sort::Drum, Sort::Ring][rng.below(4)] } else { Sort::Globe };
        let (core, radius) = match sort {
            Sort::Block => {
                let round = (r * 0.16).clamp(1.2, 3.5);
                let half = Vec3::new(rand(&mut rng, 0.45, 0.7), rand(&mut rng, 0.45, 0.7), rand(&mut rng, 0.45, 0.7)) * r;
                (Core::Box { half: (half - round).max(Vec3::splat(0.5)) }, round)
            }
            Sort::Pill => (Core::Box { half: Vec3::Y * r * rand(&mut rng, 0.45, 0.9) }, (r * 0.5).max(3.5)),
            Sort::Drum => {
                let round = (r * 0.12).clamp(1.0, 3.0);
                (Core::Drum { radius: (r * 0.8 - round).max(2.0), half: (r * rand(&mut rng, 0.2, 0.55) - round).max(0.5) }, round)
            }
            Sort::Ring => {
                let tube = (r * 0.3).clamp(3.5, 10.0);
                (Core::Ring { radius: (r * 0.95 - tube).max(tube + 4.5) }, tube)
            }
            _ => (Core::Box { half: Vec3::ZERO }, r),
        };
        let look = if sort == Sort::Globe { grounds[rng.below(grounds.len())] } else { stuff(&mut rng) };
        // (Just the one: upright, so its start's on top.)
        let rot = if k == 0 { Quat::IDENTITY } else { spin };
        let mut body = Body::new(Mass { at: Vec3::ZERO, rot, core, radius, hollow: false }, sort, look);
        if sort == Sort::Globe {
            body.bumps = (s.bumps.clamp(0.0, 1.0) * (r * 0.17).min(8.0), (r * 0.9).clamp(8.0, 45.0), rng.next_u64() as u32);
        }
        let reach = body.mass.reach();
        if k == 0 {
            body.mass.at = room.middle(reach + gap);
            bodies.push(body);
            beside.push(0);
            continue;
        }
        for _ in 0..40 {
            let by = rng.below(bodies.len());
            let way = Vec3::new(rand(&mut rng, -1.0, 1.0), rand(&mut rng, -1.0, 1.0), rand(&mut rng, -1.0, 1.0));
            let (Some(way), want) = (way.try_normalize(), gap * rand(&mut rng, 0.7, 1.4)) else { continue };
            // (Their hills between them too, most of the way up.)
            let hills = |other: &Body| 0.6 * (body.bumps.0 + other.bumps.0);
            // How far out that way leaves them that far apart.
            let from = bodies[by].mass.at;
            let want = want + hills(&bodies[by]);
            let (mut near, mut far) = (0.0, bodies[by].mass.reach() + reach + want + 1.0);
            for _ in 0..14 {
                let mid = (near + far) * 0.5;
                let clear = body.rough.iter().map(|p| bodies[by].mass.over(from + way * mid + *p).0).fold(f32::MAX, f32::min);
                if clear < want { near = mid } else { far = mid }
            }
            let at = from + way * far;
            let gap_to = |other: &Body| gap * 0.7 + hills(other);
            if !room.holds(at, reach + gap * 0.8) || bodies.iter().any(|other| apart(&body, at, other, gap_to(other)) < gap_to(other)) {
                continue;
            }
            body.mass.at = at;
            bodies.push(body);
            beside.push(by);
            break;
        }
    }
    let planetoids = bodies.len();

    // Beams between them: each to the one it was put beside, and a few
    // more between others near each other. Then the shell, and pillars
    // from it to those nearest it.
    let clear_way = |bodies: &[Body], ends: (usize, usize), p: Vec3, q: Vec3, r: f32| {
        let n = (p.distance(q) / 1.5).ceil().max(1.0) as usize;
        (0..=n).map(|k| p.lerp(q, k as f32 / n as f32)).all(|x| bodies.iter().enumerate().all(|(k, other)| k == ends.0 || k == ends.1 || other.near(x, r + 2.0) > r + 1.0))
    };
    let mut beams: Vec<(usize, usize, usize)> = Vec::new();
    // (`anyhow`: through whatever's in the way, if that's what it takes.)
    let beam = |bodies: &mut Vec<Body>, beams: &mut Vec<(usize, usize, usize)>, a: usize, c: usize, thick: f32, anyhow: bool| {
        let (p, q) = nearest(&bodies[a].mass, &bodies[c].mass, bodies[a].mass.under(bodies[c].mass.at));
        let Some(way) = (q - p).try_normalize().filter(|_| p.distance(q) > 0.3) else { return false };
        let r = (bodies[a].mass.reach().min(bodies[c].mass.reach()) * 0.13).clamp(1.1, 2.2) * thick;
        if !anyhow && !clear_way(bodies, (a, c), p, q, r) {
            return false;
        }
        // Its round ends just under what it joins (and not out through
        // the other side of a shell's wall).
        let sunk = |body: &Body| if body.mass.core.sheet() { (2.0 * WALL - 0.4 - r).min(0.3) } else { 0.3 };
        let (from, to) = (p - way * sunk(&bodies[a]), q + way * sunk(&bodies[c]));
        let mass = Mass { at: (from + to) * 0.5, rot: Quat::from_rotation_arc(Vec3::Y, way), core: Core::Box { half: Vec3::Y * from.distance(to) * 0.5 }, radius: r, hollow: false };
        bodies[a].roots.push((p, r));
        bodies[c].roots.push((q, r));
        beams.push((bodies.len(), a, c));
        bodies.push(Body::new(mass, Sort::Beam, Look::plain(Mat::Concrete, srgb(0.72, 0.72, 0.74))));
        true
    };
    if s.bridges {
        for k in 1..planetoids {
            // To the one it was put beside; or, with something between
            // them, to the nearest of those before it there's a clear way to.
            let mut others: Vec<usize> = (0..k).filter(|j| *j != beside[k]).collect();
            others.sort_by(|a, c| bodies[*a].mass.at.distance(bodies[k].mass.at).total_cmp(&bodies[*c].mass.at.distance(bodies[k].mass.at)));
            if !std::iter::once(beside[k]).chain(others).any(|j| beam(&mut bodies, &mut beams, j, k, 1.0, false)) {
                beam(&mut bodies, &mut beams, beside[k], k, 1.0, true);
            }
        }
        for a in 0..planetoids {
            for c in a + 1..planetoids {
                let joined = beams.iter().any(|(_, x, y)| (*x, *y) == (a, c) || (*x, *y) == (c, a));
                if !joined && apart(&bodies[a], bodies[a].mass.at, &bodies[c], gap * 1.5) < gap * 1.5 && rng.chance(0.35) {
                    beam(&mut bodies, &mut beams, a, c, 1.0, false);
                }
            }
        }
    }
    let shell = room.mass.map(|mass| {
        let meadow = grounds[0];
        let mut body = Body::new(mass, Sort::Shell, meadow);
        body.back = Look::plain(Mat::Stone, srgb(0.43, 0.43, 0.47));
        body.bumps = (s.shell_bumps.clamp(0.0, 1.0) * (room.radius * 0.1).min(12.0), (room.radius * 0.6).clamp(45.0, 100.0), rng.next_u64() as u32);
        bodies.push(body);
        bodies.len() - 1
    });
    if let (Some(shell), true) = (shell, s.bridges) {
        let mut order: Vec<usize> = (0..planetoids).collect();
        let height = |k: &usize| bodies[shell].mass.over(bodies[*k].mass.at).0 - bodies[*k].mass.reach();
        order.sort_by(|a, c| height(a).total_cmp(&height(c)));
        let mut stood = 0;
        for k in &order {
            if stood < 1 + planetoids / 4 && beam(&mut bodies, &mut beams, *k, shell, 1.25, false) {
                stood += 1;
            }
        }
        if stood == 0 {
            beam(&mut bodies, &mut beams, order[0], shell, 1.25, true);
        }
    }

    // All of it drawn and made solid, the places to stand found on the way.
    let mut b = Builder::default();
    let mut ways = Ways::default();
    let mut trees: Vec<(Vec3, Vec3, f32, (LinearRgba, bool))> = Vec::new();
    for (k, body) in bodies.iter().enumerate() {
        let buried = |p: Vec3, up: Vec3| bodies.iter().enumerate().any(|(j, other)| j != k && (other.near(p + up * 0.9, 1.0) < ROOM.0 || other.near(p + up * 1.5, 1.0) < ROOM.1));
        for patch in patches(&body.mass, body.step, body.stride) {
            let pos = lay(&mut b, body, &patch);
            if !patch.stood {
                continue;
            }
            let (mu, mv) = &patch.marks;
            let at = |i: usize, j: usize| (pos[mv[j] * patch.nu + mu[i]], patch.at[mv[j] * patch.nu + mu[i]].1);
            let mut ids = vec![None; mu.len() * mv.len()];
            for j in 0..mv.len() {
                for i in 0..mu.len() {
                    let (p, up) = at(i, j);
                    if !buried(p, up) {
                        ids[j * mu.len() + i] = Some(ways.node(p, k as u32));
                    }
                }
            }
            // Trees, in the middle of the squares the ways go round (and no
            // way from corner to corner across a square with one in).
            let squares = (mu.len() - 1, mv.len() - 1);
            let mut wooded = vec![false; squares.0 * squares.1];
            if let Some(leaf) = body.look.leaf.filter(|_| s.trees > 0.0 && matches!(body.sort, Sort::Globe | Sort::Shell)) {
                for j in 0..squares.1 {
                    for i in 0..squares.0 {
                        let (across, down) = ((mu[i] + mu[i + 1]) / 2, (mv[j] + mv[j + 1]) / 2);
                        let corner = down * patch.nu + across;
                        let (p, up, share) = (pos[corner], patch.at[corner].1, patch.at[corner].2);
                        // (Only in a square with room for one, clear of the
                        // ways along its sides.)
                        let sides = [mv[j] * patch.nu + across, mv[j + 1] * patch.nu + across, down * patch.nu + mu[i], down * patch.nu + mu[i + 1]];
                        if sides.iter().any(|side| pos[*side].distance(p) < 1.2) || !rng.chance(s.trees.clamp(0.0, 1.0) * 0.5 * share) {
                            continue;
                        }
                        let clear = body.roots.iter().all(|(at, r)| at.distance(p) > r + 4.0) && !bodies.iter().enumerate().any(|(j, other)| j != k && other.near(p, 7.0) < 7.0);
                        if clear {
                            let height = rand(&mut rng, 3.0, 5.5) * if body.sort == Sort::Shell { 1.5 } else { 1.0 };
                            trees.push((p, up, height, leaf));
                            wooded[j * squares.0 + i] = true;
                        }
                    }
                }
            }
            for j in 0..mv.len() {
                for i in 0..mu.len() {
                    let Some(a) = ids[j * mu.len() + i] else { continue };
                    for (di, dj) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                        let (ni, nj) = (i as isize + di, j + dj);
                        if ni < 0 || ni as usize >= mu.len() || nj >= mv.len() {
                            continue;
                        }
                        // (The square a way from corner to corner crosses.)
                        if di * dj as isize != 0 && wooded[j * squares.0 + i.min(ni as usize)] {
                            continue;
                        }
                        let Some(c) = ids[nj * mu.len() + ni as usize] else { continue };
                        if !buried((ways.nav.nodes[a as usize] + ways.nav.nodes[c as usize]) * 0.5, (at(i, j).1 + at(ni as usize, nj).1).normalize_or(at(i, j).1)) {
                            ways.join(a, c, false);
                        }
                    }
                }
            }
        }
    }
    for (base, up, height, leaf) in trees {
        tree(&mut b, base, up, height, leaf, &mut rng);
    }

    // Across from each beam's foot to what it stands on: its places nearest
    // that, each to the nearest of that one's.
    let Ways { mut nav, owner, .. } = ways;
    let mut joins: Vec<(u32, u32, bool)> = Vec::new();
    let (owner, places) = (&owner, nav.nodes.len() as u32);
    let of = |body: usize| (0..places).filter(move |n| owner[*n as usize] == body as u32);
    for &(k, a, c) in &beams {
        for end in [a, c] {
            let over = |n: &u32| bodies[end].mass.over(nav.nodes[*n as usize]).0;
            let Some(lowest) = of(k).map(|n| over(&n)).min_by(f32::total_cmp) else { continue };
            let mut any = false;
            let nearest_of = |n: u32| of(end).min_by(|x, y| nav.nodes[*x as usize].distance(nav.nodes[n as usize]).total_cmp(&nav.nodes[*y as usize].distance(nav.nodes[n as usize])));
            for n in of(k).filter(|n| over(n) < lowest + 1.2) {
                if let Some(to) = nearest_of(n).filter(|to| nav.nodes[*to as usize].distance(nav.nodes[n as usize]) < 9.0) {
                    joins.push((n, to, false));
                    any = true;
                }
            }
            // (None near enough: the nearest two all the same.)
            if !any && let Some((n, to)) = of(k).filter(|n| over(n) < lowest + 1.2).filter_map(|n| nearest_of(n).map(|to| (n, to))).min_by(|x, y| nav.nodes[x.0 as usize].distance(nav.nodes[x.1 as usize]).total_cmp(&nav.nodes[y.0 as usize].distance(nav.nodes[y.1 as usize]))) {
                joins.push((n, to, false));
            }
        }
    }
    // Without beams: a jump between those near enough.
    if !s.bridges {
        for a in 0..bodies.len() {
            for c in a + 1..bodies.len() {
                // (From the top of a hill on the one to the top of one on
                // the other, at the nearest.)
                let reach = JUMP + bodies[a].bumps.0 + bodies[c].bumps.0;
                if apart(&bodies[a], bodies[a].mass.at, &bodies[c], reach) >= reach {
                    continue;
                }
                let across = |x: &(u32, u32)| nav.nodes[x.0 as usize].distance(nav.nodes[x.1 as usize]);
                let pairs = of(a).flat_map(|x| of(c).map(move |y| (x, y)));
                if let Some((x, y)) = pairs.min_by(|x, y| across(x).total_cmp(&across(y))).filter(|pair| across(pair) < JUMP * 1.3) {
                    joins.push((x, y, true));
                }
            }
        }
    }
    for (a, c, jump) in joins {
        if jump { nav.add_jumps(a, c, Vec::new()) } else { nav.add_edge(a, c, Vec::new()) }
    }

    // The start: on top of the first.
    let start = of(0).max_by(|a, c| nav.nodes[*a as usize].y.total_cmp(&nav.nodes[*c as usize].y)).ok_or("nowhere to stand on the first planetoid")?;
    let (mut nav, start) = without_strays(nav, start);
    nav.even = true;
    let field = Field::new(bodies.iter().map(|body| body.mass).collect());
    let within = match s.shell {
        Shell::None => String::new(),
        Shell::Sphere => " in a sphere".into(),
        Shell::Bowl => " over a bowl".into(),
        Shell::Cylinder => " in a tube".into(),
        Shell::Capped => " in a can".into(),
        Shell::HalfCylinder => " over a trough".into(),
    };
    let summary = format!("{}{within}", plural(planetoids, "planetoid", "planetoids"));
    let round = bodies.iter().filter(|body| body.sort == Sort::Globe).count();
    let details = format!(
        "{} and {}, {}; {} to stand",
        plural(round, "round planetoid", "round planetoids"),
        plural(planetoids - round, "geometric shape", "geometric shapes"),
        plural(beams.len(), "beam", "beams"),
        plural(nav.nodes.len(), "place", "places"),
    );
    let mut world = finish(b, nav, start, None, summary, details);
    // Looking along the way to the goal, across the ground it starts on.
    let (from, up) = (world.nav.nodes[start as usize], field.up(world.nav.nodes[start as usize] + field.up(world.nav.nodes[start as usize])));
    let way = world.nav.route_points(&world.nav.path(start, world.goal));
    world.facing = way.iter().map(|p| *p - from).map(|d| d - up * d.dot(up)).find(|d| d.length_squared() > 1.0).and_then(Vec3::try_normalize).unwrap_or_else(|| up.any_orthonormal_vector());
    world.pull = field;
    // (Seen from one end of it to the other, and a good way beyond.)
    world.sight = Some(((world.max - world.min).length() * 3.0).max(700.0));
    // (Nothing falls off it: whatever's thrown far out comes back to the
    // nearest of it, however far under it that takes it.)
    world.fall = Some(world.min.y - 2000.0);
    Ok(world)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shells() -> Vec<PlanetoidSettings> {
        Shell::ALL.into_iter().map(|shell| PlanetoidSettings { shell, count: 6, shell_radius: 80.0, shell_length: 200.0, ..PlanetoidSettings::default() }).collect()
    }

    #[test]
    fn every_surface_is_where_its_mass_pulls_to_and_faces_up() {
        for s in shells() {
            // (Smooth, and bare: just the shapes.)
            let w = generate(&PlanetoidSettings { bumps: 0.0, shell_bumps: 0.0, trees: 0.0, ..s.clone() }, 3).expect("made");
            assert!(!w.pull.level() && w.nav.even, "{:?}", s.shell);
            // Every solid triangle lies on some mass's smooth surface, and
            // (where it's not under another: a beam's foot) faces the way
            // that mass has for up there.
            let (mut clear, mut faced) = (0, 0);
            for t in &w.collision {
                let mid = (t[0] + t[1] + t[2]) / 3.0;
                let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize();
                let near: Vec<&Mass> = w.pull.masses().iter().filter(|m| m.over(mid).0 < 1.0).collect();
                assert!(near.iter().any(|m| m.over(mid).0.abs() < 0.3), "{:?}: a triangle off every surface, at {mid}", s.shell);
                if let [own] = near[..] {
                    clear += 1;
                    faced += (n.dot(own.over(mid + n * 0.5).1) > 0.8) as usize;
                }
            }
            assert!(clear > 3000 && faced == clear, "{:?}: {faced} of {clear} face up", s.shell);
        }
    }

    #[test]
    fn nothing_stood_on_the_ground_is_buried_but_whatever_gets_under_it_is() {
        // Wherever there's standing, on hilly ground of every kind.
        let hilly = PlanetoidSettings { bumps: 1.0, shell_bumps: 1.0, ..PlanetoidSettings::default() };
        for s in shells().into_iter().map(|s| PlanetoidSettings { shell: s.shell, count: 6, shell_radius: 80.0, shell_length: 200.0, ..hilly.clone() }) {
            let w = generate(&s, 1).expect("made");
            let mut world = crate::collision::CollisionWorld::new(w.collision.clone(), w.cell);
            world.pull = w.pull.clone();
            for p in &w.nav.nodes {
                let up = w.pull.up(*p + w.pull.up(*p) * 0.5);
                // (A body's middle stood there, and a prop lying there.)
                assert!(!world.buried(*p + up * 0.9) && !world.buried(*p + up * 0.2), "{:?}: buried standing at {p}", s.shell);
            }
        }
        // Into a bare smooth ball.
        let ball = PlanetoidSettings { count: 1, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, size: 16.0, ..PlanetoidSettings::default() };
        let w = generate(&ball, 0).expect("made");
        let mut world = crate::collision::CollisionWorld::new(w.collision.clone(), w.cell);
        world.pull = w.pull.clone();
        let ways = [Vec3::X, Vec3::NEG_Y, Vec3::new(0.3, 0.5, -0.8).normalize()];
        for dir in ways {
            assert!(!world.buried(dir * 16.9) && !world.buried(dir * 30.0), "over the ground along {dir}");
            for deep in [3.0, 8.0, 15.5] {
                assert!(world.buried(dir * (16.0 - deep)), "{deep} m under the ground along {dir}");
            }
        }
        // But down a pit dug in it, open to the sky, it's not: the same
        // ball with its ground gone for 3 m round each of those ways.
        // Nor with something built over the pit (a slab 3 m over the first
        // of them, facing down at it).
        let mut dug: Vec<[Vec3; 3]> = w.collision.iter().copied().filter(|t| ways.iter().all(|dir| t.iter().all(|v| v.distance(*dir * 16.0) > 3.0))).collect();
        assert!(dug.len() < w.collision.len());
        let (a, b) = (Vec3::Y * 6.0, Vec3::Z * 6.0);
        let slab = [Vec3::X * 19.0 - a - b, Vec3::X * 19.0 + b, Vec3::X * 19.0 + a - b];
        assert!((slab[1] - slab[0]).cross(slab[2] - slab[0]).x < 0.0);
        dug.push(slab);
        let mut pit = crate::collision::CollisionWorld::new(dug, w.cell);
        pit.pull = w.pull.clone();
        for dir in ways {
            assert!(!pit.buried(dir * 13.0) && !pit.buried(dir * 8.0), "down a pit along {dir}");
            let aside = dir.any_orthonormal_vector();
            assert!(pit.buried((dir * 13.0 + aside * 8.0).normalize() * 13.0), "under the ground beside the pit along {dir}");
        }
        // And through the wall of a closed shell, out of the world.
        let inside = PlanetoidSettings { shell: Shell::Sphere, shell_radius: 80.0, shell_bumps: 0.0, ..ball };
        let w = generate(&inside, 0).expect("made");
        let mut world = crate::collision::CollisionWorld::new(w.collision.clone(), w.cell);
        world.pull = w.pull.clone();
        let hollow = w.pull.masses().iter().find(|m| m.hollow).expect("a shell");
        // (Not along x, where the pillar from the ball to the shell is.)
        for dir in [Vec3::Z, Vec3::NEG_Y, Vec3::new(0.3, 0.5, -0.8).normalize()] {
            assert!(!world.buried(hollow.at + dir * 79.0), "stood on the shell along {dir}");
            assert!(world.buried(hollow.at + dir * 86.0), "through the shell along {dir}");
        }
        // Never, in a level world.
        assert!(!crate::collision::CollisionWorld::new(Vec::new(), 4.0).buried(Vec3::new(0.0, -50.0, 0.0)));
    }

    #[test]
    fn every_place_to_stand_is_on_the_ground_with_room_over_it() {
        for s in shells().into_iter().chain([PlanetoidSettings { bridges: false, gap: 3.0, ..PlanetoidSettings::default() }]) {
            for seed in 0..2 {
                let w = generate(&s, seed).expect("made");
                let mut world = crate::collision::CollisionWorld::new(w.collision.clone(), w.cell);
                for (k, p) in w.nav.nodes.iter().enumerate() {
                    let up = w.pull.up(*p + w.pull.up(*p) * 0.5);
                    // The ground's right under it (just beside it: a ray
                    // down onto a corner may slip between the triangles
                    // that meet there), and nothing's over it.
                    let (across, along) = up.any_orthonormal_pair();
                    let beside = *p + (across + along * 0.37) * 0.04;
                    let under = world.raycast(beside + up * 0.5, beside - up * 0.5).map(|(t, _)| (t - 0.5).abs());
                    assert!(under.is_some_and(|d| d < 0.1), "{:?} seed {seed}: node {k} at {p} isn't on the ground ({under:?})", s.shell);
                    assert!(world.raycast(beside + up * 0.3, beside + up * 1.9).is_none(), "{:?} seed {seed}: no room over node {k} at {p}", s.shell);
                }
                // Every way goes along the ground: no further than a few
                // strides, its middle not far off the ground either.
                for e in &w.nav.edges {
                    let (a, c) = (w.nav.nodes[e.a as usize], w.nav.nodes[e.b as usize]);
                    assert!(a.distance(c) < 20.0, "{:?} seed {seed}: a way {} m long, from {a} to {c}", s.shell, a.distance(c));
                    let mid = (a + c) * 0.5;
                    assert!(w.pull.height(mid) < 6.0, "{:?} seed {seed}: the way from {a} to {c} is {} m off the ground", s.shell, w.pull.height(mid));
                }
                // And with beams, every place can be walked to from the start.
                if s.bridges {
                    let (dist, _) = w.nav.dijkstra(w.start);
                    let cut = dist.iter().filter(|d| !d.is_finite()).count();
                    assert!(cut == 0, "{:?} seed {seed}: {cut} of {} places can't be walked to", s.shell, dist.len());
                }
            }
        }
    }

    #[test]
    fn no_way_runs_into_a_tree() {
        // As wooded as can be: every way keeps a body's width clear of
        // every trunk (the trunks are what's solid and stands up off the
        // ground: a few triangles' worth each, well over it).
        for (shell, seed) in [(Shell::None, 0), (Shell::None, 1), (Shell::Bowl, 2)] {
            let s = PlanetoidSettings { count: 5, trees: 1.0, shell, shell_radius: 70.0, ..PlanetoidSettings::default() };
            let (w, bare) = (generate(&s, seed).expect("made"), generate(&PlanetoidSettings { trees: 0.0, ..s.clone() }, seed).expect("made"));
            // (What's solid with trees and isn't without: their trunks.)
            let trunks: Vec<Vec3> = w.collision[bare.collision.len()..].iter().map(|t| (t[0] + t[1] + t[2]) / 3.0).collect();
            assert!(bare.collision[..] == w.collision[..bare.collision.len()] && trunks.len() > 100, "{shell:?}: {} of trunks", trunks.len());
            for e in &w.nav.edges {
                let (a, c) = (w.nav.nodes[e.a as usize], w.nav.nodes[e.b as usize]);
                let up = w.pull.up((a + c) * 0.5);
                for trunk in &trunks {
                    // (How near the way, lifted to a body's middle, passes.)
                    let (from, along) = (a + up * 0.85, c - a);
                    let t = ((*trunk - from).dot(along) / along.length_squared()).clamp(0.0, 1.0);
                    let off = *trunk - (from + along * t);
                    let beside = (off - up * off.dot(up)).length();
                    assert!(beside > 0.75 || off.dot(up).abs() > 2.5, "{shell:?} seed {seed}: the way from {a} to {c} passes {beside} m from a trunk at {trunk}");
                }
            }
        }
    }

    #[test]
    fn the_planetoids_are_as_many_and_as_far_apart_as_asked() {
        let s = PlanetoidSettings { count: 12, gap: 6.0, shapes: 0.5, ..PlanetoidSettings::default() };
        let w = generate(&s, 5).expect("made");
        assert!(w.summary.starts_with("12 planetoids"), "{}", w.summary);
        // One alone: a ball of the size asked, at the middle, smooth.
        let one = PlanetoidSettings { count: 1, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, size: 20.0, ..PlanetoidSettings::default() };
        let w = generate(&one, 1).expect("made");
        assert_eq!(w.pull.masses(), &[Mass::ball(Vec3::ZERO, 20.0)]);
        assert!(w.collision.iter().flatten().all(|p| (p.length() - 20.0).abs() < 0.1));
        assert!((w.nav.nodes[w.start as usize] - Vec3::Y * 20.0).length() < 0.01 && w.route > 50.0, "{}", w.route);
        assert_eq!(["capped", "Half-cylinder", "half", "cylinder", "can", "BOWL", "none", "nothing"].map(Shell::named), [Some(Shell::Capped), Some(Shell::HalfCylinder), Some(Shell::HalfCylinder), Some(Shell::Cylinder), Some(Shell::Capped), Some(Shell::Bowl), Some(Shell::None), None]);
        // In a shell too small for them all, as many as fit.
        let tight = PlanetoidSettings { count: 30, shell: Shell::Sphere, shell_radius: 50.0, ..PlanetoidSettings::default() };
        let w = generate(&tight, 1).expect("made");
        let fit: usize = w.summary.split(' ').next().and_then(|n| n.parse().ok()).expect("how many");
        assert!((1..30).contains(&fit), "{}", w.summary);
    }

    #[test]
    fn hills_are_never_too_steep_to_walk() {
        // One round one in a sphere, both as bumpy as can be, nothing else.
        for (size, shell_radius) in [(8.0, 40.0), (20.0, 110.0), (40.0, 300.0)] {
            let s = PlanetoidSettings { count: 1, size, bumps: 1.0, trees: 0.0, bridges: false, shell: Shell::Sphere, shell_radius, shell_bumps: 1.0, ..PlanetoidSettings::default() };
            for seed in 0..3 {
                let w = generate(&s, seed).expect("made");
                let (mut steepest, mut highest): (f32, f32) = (1.0, 0.0);
                for t in &w.collision {
                    let mid = (t[0] + t[1] + t[2]) / 3.0;
                    let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize();
                    let (h, up) = w.pull.masses().iter().map(|m| m.over(mid)).min_by(|a, c| a.0.abs().total_cmp(&c.0.abs())).expect("a mass");
                    (steepest, highest) = (steepest.min(n.dot(up)), highest.max(h));
                }
                assert!(steepest > 0.7, "{size} in {shell_radius}, seed {seed}: ground at {:.0}° from level", steepest.acos().to_degrees());
                assert!(highest > 1.0, "{size} in {shell_radius}, seed {seed}: no hills ({highest} m)");
            }
        }
    }
}
