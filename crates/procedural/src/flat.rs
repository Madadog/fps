//! A flat world: a floor as wide and as long as asked for, of one material,
//! and nothing else on it; walls round it and a ceiling over it if wanted.
//! With both it's a hall, shut in and dark but for the lamps along its
//! ceiling (their light baked: [`crate::lighting`]); with a ceiling alone, a
//! roof on posts, open at the sides. The walls can have a slope along their
//! feet, and tubes out of them, all round (a game's: the game's
//! `minigames`; it's what comes out of the tubes).
//!
//! The floor's middle is the origin, its top at height 0. The start is at
//! the near end (+z), looking down its length; the goal at the far end. A
//! grid of places to walk covers it.

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::lighting::{Lamp, Space};
use super::mesh::{Builder, Mat, Uv, scale, srgb};
use super::{NavGraph, World, finish};

/// How thick the walls and the ceiling are, and the slab the floor's the
/// top of (m).
const THICK: f32 = 0.5;
const SLAB: f32 = 1.0;
/// What's drawn and solid is in pieces no longer than this (m): no
/// triangle's much bigger, however big the world.
const PIECE: f32 = 16.0;
/// The places to walk are this far in from the edge (m), about this far
/// apart (further in a big world: no more than [`MOST_ALONG`] in a row,
/// and an odd number, so that there's a row down the middle).
const INSET: f32 = 1.5;
const APART: f32 = 5.0;
const MOST_ALONG: usize = 100;
/// At most this many lamps: past that, they're further apart than asked.
pub const MOST_LAMPS: usize = 2500;
/// A lamp's strength for each square metre it lights (the light straight
/// below it 1 m down: see [`Lamp`]): as the buildings' rooms are lit, a
/// lamp of 2000 to every 20 m².
const LIGHT: f32 = 100.0;

/// What the floor's made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Surface {
    /// Light and dark squares, to see how far things go.
    #[default]
    Chequered,
    Grass,
    Sand,
    Asphalt,
    Concrete,
    Cobbles,
    Brick,
    Planks,
    Parquet,
    Tiles,
    Carpet,
}

impl Surface {
    pub const ALL: [Surface; 11] = [
        Surface::Chequered,
        Surface::Grass,
        Surface::Sand,
        Surface::Asphalt,
        Surface::Concrete,
        Surface::Cobbles,
        Surface::Brick,
        Surface::Planks,
        Surface::Parquet,
        Surface::Tiles,
        Surface::Carpet,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Surface::Chequered => "Chequered",
            Surface::Grass => "Grass",
            Surface::Sand => "Sand",
            Surface::Asphalt => "Asphalt",
            Surface::Concrete => "Concrete",
            Surface::Cobbles => "Cobbles",
            Surface::Brick => "Brick",
            Surface::Planks => "Planks",
            Surface::Parquet => "Parquet",
            Surface::Tiles => "Tiles",
            Surface::Carpet => "Carpet",
        }
    }

    /// The one whose name starts with `name` (any case).
    pub fn named(name: &str) -> Option<Surface> {
        let name = name.to_lowercase();
        Surface::ALL.into_iter().find(|s| !name.is_empty() && s.name().to_lowercase().starts_with(&name))
    }

    /// How the floor's drawn.
    fn floor(self) -> (Mat, LinearRgba) {
        match self {
            Surface::Chequered => (Mat::Plain, srgb(0.66, 0.68, 0.7)),
            Surface::Grass => (Mat::Plain, srgb(0.33, 0.52, 0.24)),
            Surface::Sand => (Mat::Plain, srgb(0.8, 0.72, 0.52)),
            Surface::Asphalt => (Mat::Plain, srgb(0.24, 0.24, 0.26)),
            Surface::Concrete => (Mat::Concrete, srgb(0.72, 0.7, 0.66)),
            Surface::Cobbles => (Mat::Stone, srgb(0.62, 0.61, 0.58)),
            Surface::Brick => (Mat::Brick, srgb(0.72, 0.5, 0.42)),
            Surface::Planks => (Mat::Planks, srgb(0.6, 0.45, 0.3)),
            Surface::Parquet => (Mat::Parquet, srgb(0.74, 0.58, 0.4)),
            Surface::Tiles => (Mat::Ceramic, srgb(0.8, 0.78, 0.74)),
            Surface::Carpet => (Mat::Carpet, srgb(0.36, 0.42, 0.52)),
        }
    }

    /// The walls that go with it, and the ceiling.
    fn walls(self) -> ((Mat, LinearRgba), (Mat, LinearRgba)) {
        let plaster = (Mat::Plaster, srgb(0.9, 0.9, 0.86));
        let concrete = (Mat::Concrete, srgb(0.7, 0.69, 0.66));
        match self {
            Surface::Chequered | Surface::Asphalt | Surface::Concrete => (concrete, (Mat::Concrete, srgb(0.78, 0.77, 0.74))),
            Surface::Grass | Surface::Sand | Surface::Cobbles => ((Mat::Stone, srgb(0.6, 0.58, 0.54)), concrete),
            Surface::Brick => ((Mat::Brick, srgb(0.7, 0.6, 0.55)), plaster),
            Surface::Planks => ((Mat::Planks, srgb(0.7, 0.56, 0.4)), plaster),
            Surface::Parquet | Surface::Tiles => (plaster, plaster),
            Surface::Carpet => ((Mat::Wallpaper, srgb(0.86, 0.84, 0.78)), (Mat::Panels, srgb(0.92, 0.92, 0.9))),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlatSettings {
    /// How big the floor is: across (x) and along (z, from the start to
    /// the goal), m.
    pub width: f32,
    pub length: f32,
    pub surface: Surface,
    /// Walls round it; a ceiling over it; and how high both are (m).
    pub walls: bool,
    pub ceiling: bool,
    pub height: f32,
    /// Lamps along the ceiling (if there is one), about this far apart
    /// (m): no nearer than three quarters of the ceiling's height.
    pub lamps: bool,
    pub spacing: f32,
    /// A slope along the foot of each wall, if there are walls: it rises
    /// this far (m) to the wall, from as far out from it. None: 0.
    pub skirt: f32,
    /// Tubes out of the walls, if there are walls: so many along each,
    /// this wide inside (m). They're only seen: what comes out of one is
    /// whoever asked for them's to put there ([`mouths`]).
    pub tubes: u32,
    pub bore: f32,
    /// The tubes out of the far wall only (-z), side by side along its
    /// foot (not: so many out of each wall, apart, over the slope).
    pub lined: bool,
    /// Sides left without a wall, where there are walls: -x, +x, the far
    /// end (-z), the near end (+z). The floor ends there, at a drop.
    pub open: [bool; 4],
}

impl Default for FlatSettings {
    fn default() -> Self {
        Self { width: 120.0, length: 120.0, surface: Surface::default(), walls: false, ceiling: false, height: 6.0, lamps: true, spacing: 9.0, skirt: 0.0, tubes: 0, bore: 1.0, lined: false, open: [false; 4] }
    }
}

impl FlatSettings {
    /// Shut in all round and overhead: a hall, with no sky to be seen from
    /// inside it and no light but its lamps'.
    pub fn enclosed(&self) -> bool {
        self.walls && self.ceiling && self.open == [false; 4]
    }

    /// Whether there's a wall along side `k` (-x, +x, -z, +z).
    pub fn walled(&self, k: usize) -> bool {
        self.walls && !self.open[k]
    }

    /// What it's called: by what's round it.
    pub fn name(&self) -> &'static str {
        match (self.walls, self.ceiling) {
            (true, true) if self.enclosed() => "Flat (a hall)",
            (true, true) => "Flat (an open hall)",
            (true, false) => "Flat (walled)",
            (false, true) => "Flat (roofed)",
            (false, false) => "Flat",
        }
    }
}

/// How far a tube stands out of its wall at the least (m: further, a wide
/// one, [`FlatSettings::reach`]), how thick its own wall is, and how many
/// sides it's rounded with.
const TUBE: (f32, f32, usize) = (0.7, 0.09, 16);

impl FlatSettings {
    /// The floor's size across and along, how high the walls and ceiling
    /// are, and how high the slope along the walls' feet: as they're made
    /// (within what they may be).
    fn sized(&self) -> (f32, f32, f32, f32) {
        let (width, length) = (self.width.clamp(5.0, 2000.0), self.length.clamp(5.0, 2000.0));
        let height = self.height.clamp(2.5, 30.0);
        let skirt = if self.walls { self.skirt.clamp(0.0, (width.min(length) * 0.25).min(height * 0.5)) } else { 0.0 };
        (width, length, height, skirt)
    }

    /// The tubes out of the walls: the middle of each one's mouth, and
    /// which way it points (level, straight out of its wall); as many
    /// along each wall as asked, evenly, over the slope at its foot. None
    /// without walls.
    pub fn mouths(&self) -> Vec<(Vec3, Vec3)> {
        if !self.walls || self.tubes == 0 {
            return Vec::new();
        }
        let (width, length, height, skirt) = self.sized();
        let outer = self.bore.max(0.1) * 0.5 + TUBE.1;
        // (Side by side along the floor, what's in one lying on it; or
        // over the slope.)
        let y = if self.lined { self.bore.max(0.1) * 0.5 } else { (skirt + outer + 0.4).min(height - outer - 0.2).max(outer) };
        let (hx, hz) = (width * 0.5, length * 0.5);
        let mut out = Vec::new();
        // (Each wall: its middle, which way along it, how long, and which
        // way is in.)
        let walls = [(Vec3::new(-hx, y, 0.0), Vec3::Z, length, Vec3::X), (Vec3::new(hx, y, 0.0), Vec3::Z, length, Vec3::NEG_X), (Vec3::new(0.0, y, -hz), Vec3::X, width, Vec3::Z), (Vec3::new(0.0, y, hz), Vec3::X, width, Vec3::NEG_Z)];
        for (side, (middle, along, far, inward)) in walls.into_iter().enumerate() {
            if !self.walled(side) || (self.lined && side != 2) {
                continue;
            }
            for k in 0..self.tubes {
                let t = (k as f32 + 0.5) / self.tubes as f32 - 0.5;
                out.push((middle + along * (t * far) + inward * self.reach(), inward));
            }
        }
        out
    }

    /// How thick a tube's own wall is (m).
    pub const TUBE_WALL: f32 = TUBE.1;

    /// How far the tubes stand out of their walls (m): far enough for
    /// what fits one to be all inside it, and inside the wall.
    pub fn reach(&self) -> f32 {
        TUBE.0.max(self.bore * 0.95 + 0.1)
    }
}

/// A tube out of a wall, its mouth's middle at `mouth`, pointing `inward`
/// (level), `bore` wide inside: steel outside, dark inside, black at its
/// back. Only seen.
fn tube(b: &mut Builder, mouth: Vec3, inward: Vec3, bore: f32, reach: f32) {
    let (inner, outer) = (bore * 0.5, bore * 0.5 + TUBE.1);
    let side = inward.cross(Vec3::Y);
    let back = mouth - inward * reach;
    let (steel, dark, black) = (srgb(0.5, 0.53, 0.58), srgb(0.12, 0.12, 0.14), srgb(0.02, 0.02, 0.025));
    let out = |k: usize| {
        let turn = std::f32::consts::TAU * k as f32 / TUBE.2 as f32;
        side * turn.cos() + Vec3::Y * turn.sin()
    };
    for k in 0..TUBE.2 {
        let (o0, o1) = (out(k), out(k + 1));
        let facing = o0 + o1;
        b.poly(Mat::Plain, &[back + o0 * outer, back + o1 * outer, mouth + o1 * outer, mouth + o0 * outer], facing, steel, Uv::World, false);
        b.poly(Mat::Plain, &[back + o0 * inner, back + o1 * inner, mouth + o1 * inner, mouth + o0 * inner], -facing, dark, Uv::World, false);
        b.poly(Mat::Plain, &[mouth + o0 * inner, mouth + o1 * inner, mouth + o1 * outer, mouth + o0 * outer], inward, scale(steel, 1.15), Uv::World, false);
        // (Its back: just off the wall.)
        let deep = back + inward * 0.01;
        b.poly(Mat::Plain, &[deep, deep + o0 * inner, deep + o1 * inner], inward, black, Uv::World, false);
    }
}

/// A flat rectangle from `origin`, `u` along one side and `v` along the
/// other, facing `want`, drawn (and solid, if it's to be) in pieces no
/// longer than [`PIECE`] either way.
pub(crate) fn sheet(b: &mut Builder, (mat, color): (Mat, LinearRgba), origin: Vec3, u: Vec3, v: Vec3, want: Vec3, solid: bool) {
    let (nu, nv) = ((u.length() / PIECE).ceil().max(1.0) as usize, (v.length() / PIECE).ceil().max(1.0) as usize);
    for j in 0..nv {
        for i in 0..nu {
            let p = |i: usize, j: usize| origin + u * (i as f32 / nu as f32) + v * (j as f32 / nv as f32);
            b.poly(mat, &[p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)], want, color, Uv::World, solid);
        }
    }
}

/// How big the chequered floor's squares are (m): 2 m, or twice that as
/// often as it takes for there to be no more than 250 in a row.
fn square(longest: f32) -> f32 {
    let mut tile = 2.0;
    while longest / tile > 250.0 {
        tile *= 2.0;
    }
    tile
}

/// How many lamps there are across and along a ceiling `width` by `length`
/// and `height` up, asked for `spacing` apart: no nearer than three quarters
/// of its height, nor so near that there are more than [`MOST_LAMPS`].
pub(crate) fn lamp_rows(width: f32, length: f32, height: f32, spacing: f32) -> (usize, usize) {
    let mut apart = spacing.max(height * 0.75).max(2.0);
    loop {
        let rows = |side: f32| (side / apart).round().max(1.0) as usize;
        let (nx, nz) = (rows(width), rows(length));
        if nx * nz <= MOST_LAMPS {
            return (nx, nz);
        }
        apart *= 1.1;
    }
}

/// A lamp on the ceiling at `at` (its underside there): a panel in a
/// frame, `size` long, and its light, lighting `space`.
pub(crate) fn panel(b: &mut Builder, at: Vec3, size: f32, power: f32, space: u32) {
    let color = [1.0, 0.97, 0.92];
    let (long, wide, deep) = (size * 0.5, size * 0.25, 0.03 * size);
    b.lights.fitting = true;
    b.obox(Mat::Plain, at - Vec3::Y * deep, Vec3::X * (long + 0.03 * size), Vec3::Y * deep, Vec3::Z * (wide + 0.03 * size), srgb(0.8, 0.8, 0.78), false);
    let c = at - Vec3::Y * (2.0 * deep + 0.001);
    let lit = [c + Vec3::new(-long, 0.0, -wide), c + Vec3::new(long, 0.0, -wide), c + Vec3::new(long, 0.0, wide), c + Vec3::new(-long, 0.0, wide)];
    b.poly(Mat::Lamp, &lit, Vec3::NEG_Y, LinearRgba::rgb(color[0], color[1], color[2]), Uv::World, false);
    b.lights.lamp(Lamp { at: c - Vec3::Y * 0.05, color, power, space });
    b.lights.fitting = false;
}

pub fn generate(s: &FlatSettings, _seed: u64) -> Result<World, String> {
    let (width, length, height, skirt) = s.sized();
    let (hi, lo) = (Vec2::new(width, length) * 0.5, Vec2::new(width, length) * -0.5);
    let mut b = Builder::default();
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let (floor_mat, floor) = s.surface.floor();
    let (wall, ceiling) = s.surface.walls();

    // The space the lamps light, if there are to be any: all of the inside.
    let lit = s.ceiling && s.lamps;
    let space = lit.then(|| b.lights.space(Space::boxed(lo, hi, (0.0, height))));

    // The floor: its squares drawn each in its own shade, or all of a
    // piece.
    if s.surface == Surface::Chequered {
        let tile = square(width.max(length));
        let dark = srgb(0.55, 0.57, 0.6);
        // (Squares' corners on the origin; solid in bigger pieces.)
        let first = |low: f32| (low / tile).floor() as i32;
        for j in first(lo.y)..=first(hi.y) {
            for i in first(lo.x)..=first(hi.x) {
                let (x0, z0) = ((i as f32 * tile).max(lo.x), (j as f32 * tile).max(lo.y));
                let (x1, z1) = (((i + 1) as f32 * tile).min(hi.x), ((j + 1) as f32 * tile).min(hi.y));
                if x1 - x0 > 1e-3 && z1 - z0 > 1e-3 {
                    let color = if (i + j).rem_euclid(2) == 0 { floor } else { dark };
                    b.poly(floor_mat, &[p(x0, 0.0, z0), p(x0, 0.0, z1), p(x1, 0.0, z1), p(x1, 0.0, z0)], Vec3::Y, color, Uv::World, false);
                }
            }
        }
        let n = |side: f32| (side / PIECE).ceil().max(1.0) as usize;
        let (nx, nz) = (n(width), n(length));
        for j in 0..nz {
            for i in 0..nx {
                let q = |i: usize, j: usize| p(lo.x + width * i as f32 / nx as f32, 0.0, lo.y + length * j as f32 / nz as f32);
                b.collide(&[q(i, j), q(i, j + 1), q(i + 1, j + 1), q(i + 1, j)], Vec3::Y);
            }
        }
    } else {
        sheet(&mut b, (floor_mat, floor), p(lo.x, 0.0, lo.y), Vec3::X * width, Vec3::Z * length, Vec3::Y, true);
    }

    // What's round it: the walls' inner faces and tops, and its outside
    // from the slab's underside up to the top of whatever stands on it.
    let out = |side: usize| if s.walled(side) { THICK } else { 0.0 };
    let (olo, ohi) = (lo - Vec2::new(out(0), out(2)), hi + Vec2::new(out(1), out(3)));
    let roof = height + THICK;
    let top = match (s.walls, s.ceiling) {
        (true, true) => roof,
        (true, false) => height,
        _ => 0.0,
    };
    let outside = (wall.0, scale(wall.1, 0.8));
    // (Each side: where it starts, which way it runs and how far, and
    // which way is out.)
    let sides = |lo: Vec2, hi: Vec2| [(p(lo.x, 0.0, lo.y), Vec3::Z, hi.y - lo.y, Vec3::NEG_X), (p(hi.x, 0.0, lo.y), Vec3::Z, hi.y - lo.y, Vec3::X), (p(lo.x, 0.0, lo.y), Vec3::X, hi.x - lo.x, Vec3::NEG_Z), (p(lo.x, 0.0, hi.y), Vec3::X, hi.x - lo.x, Vec3::Z)];
    for (side, (from, along, far, n)) in sides(olo, ohi).into_iter().enumerate() {
        if !s.walls || s.walled(side) {
            sheet(&mut b, outside, from - Vec3::Y * SLAB, along * far, Vec3::Y * (SLAB + top), n, true);
            continue;
        }
        // An open side of a walled floor: the slab's edge; the ends of
        // the walls that come up to it, either side; and the roof's edge
        // over it.
        sheet(&mut b, outside, from - Vec3::Y * SLAB, along * far, Vec3::Y * SLAB, n, true);
        let ends = if along == Vec3::Z { [out(2), out(3)] } else { [out(0), out(1)] };
        if ends[0] > 0.0 {
            sheet(&mut b, outside, from, along * ends[0], Vec3::Y * top, n, true);
        }
        if ends[1] > 0.0 {
            sheet(&mut b, outside, from + along * (far - ends[1]), along * ends[1], Vec3::Y * top, n, true);
        }
        if s.ceiling {
            sheet(&mut b, outside, from + Vec3::Y * height, along * far, Vec3::Y * THICK, n, true);
        }
    }
    sheet(&mut b, (outside.0, scale(wall.1, 0.6)), p(olo.x, -SLAB, olo.y), Vec3::X * (ohi.x - olo.x), Vec3::Z * (ohi.y - olo.y), Vec3::NEG_Y, true);
    if s.walls {
        for (side, (from, along, far, n)) in sides(lo, hi).into_iter().enumerate() {
            if !s.walled(side) {
                continue;
            }
            sheet(&mut b, wall, from, along * far, Vec3::Y * height, -n, true);
            if !s.ceiling {
                // (The top: the long sides' over the corners too, where
                // another wall meets them; the others' out to their ends,
                // where none does.)
                let (from, far) = if along == Vec3::Z { (from - along * out(2), far + out(2) + out(3)) } else { (from - along * (THICK - out(0)), far + 2.0 * THICK - out(0) - out(1)) };
                let (a, c) = (from + Vec3::Y * height, from + Vec3::Y * height + n * THICK);
                sheet(&mut b, wall, a.min(c), along * far, n.abs() * THICK, Vec3::Y, true);
            }
            // The slope along its foot: up to the wall from as far out
            // as it's high (those of two walls meet in a corner, each
            // going on through the other).
            if skirt > 0.0 {
                sheet(&mut b, (wall.0, scale(wall.1, 0.9)), from - n * skirt, along * far, (n + Vec3::Y) * skirt, Vec3::Y - n, true);
            }
        }
        for (mouth, inward) in s.mouths() {
            tube(&mut b, mouth, inward, s.bore.max(0.1), s.reach());
        }
    }

    // The ceiling: its underside, its top, and its edges where no wall
    // comes up to them; without walls, on posts round the edge.
    let mut posts = 0;
    if s.ceiling {
        sheet(&mut b, ceiling, p(lo.x, height, lo.y), Vec3::X * width, Vec3::Z * length, Vec3::NEG_Y, true);
        sheet(&mut b, outside, p(olo.x, roof, olo.y), Vec3::X * (ohi.x - olo.x), Vec3::Z * (ohi.y - olo.y), Vec3::Y, true);
        if !s.walls {
            for (from, along, far, n) in sides(lo, hi) {
                sheet(&mut b, outside, from + Vec3::Y * height, along * far, Vec3::Y * THICK, n, true);
            }
            // A post at each corner and along each side, about as far
            // apart as four times the ceiling's height.
            let half = 0.3;
            let n = |side: f32| ((side / (height * 4.0)).round().max(1.0)) as usize;
            let (nx, nz) = (n(width), n(length));
            let mut post = |b: &mut Builder, at: Vec2| {
                b.post(wall.0, at, Vec2::X, Vec2::splat(half), 0.0, height, wall.1, true);
                posts += 1;
            };
            let (ilo, ihi) = (lo + half, hi - half);
            for i in 0..=nx {
                let x = ilo.x + (ihi.x - ilo.x) * i as f32 / nx as f32;
                post(&mut b, Vec2::new(x, ilo.y));
                post(&mut b, Vec2::new(x, ihi.y));
            }
            for j in 1..nz {
                let z = ilo.y + (ihi.y - ilo.y) * j as f32 / nz as f32;
                post(&mut b, Vec2::new(ilo.x, z));
                post(&mut b, Vec2::new(ihi.x, z));
            }
        }
    }

    // The lamps, in rows over all of it.
    let mut lamps = (0, 0.0);
    if let Some(space) = space {
        let (nx, nz) = lamp_rows(width, length, height, s.spacing);
        let (dx, dz) = (width / nx as f32, length / nz as f32);
        let size = (height / 2.7).clamp(1.0, 4.0) * 1.2;
        for j in 0..nz {
            for i in 0..nx {
                let at = p(lo.x + (i as f32 + 0.5) * dx, height, lo.y + (j as f32 + 0.5) * dz);
                panel(&mut b, at, size, LIGHT * dx * dz, space);
            }
        }
        lamps = (nx * nz, (dx * dz).sqrt());
    }

    // Places to walk: a grid of them, each joined to those round it.
    // (Clear of the slope along the walls' feet.)
    let inset = INSET + skirt;
    let along = |side: f32| ((((side - 2.0 * inset) / APART / 2.0).round() as usize) * 2).clamp(2, MOST_ALONG);
    let (mx, mz) = (along(width), along(length));
    let mut nav = NavGraph::default();
    let at = |i: usize, j: usize| {
        let (ilo, ihi) = (lo + inset, hi - inset);
        p(ilo.x + (ihi.x - ilo.x) * i as f32 / mx as f32, 0.0, ilo.y + (ihi.y - ilo.y) * j as f32 / mz as f32)
    };
    for j in 0..=mz {
        for i in 0..=mx {
            let k = nav.add_node(at(i, j));
            nav.covered[k as usize] = s.ceiling;
        }
    }
    let id = |i: usize, j: usize| (j * (mx + 1) + i) as u32;
    for j in 0..=mz {
        for i in 0..=mx {
            for (di, dj) in [(1i32, 0), (0, 1), (1, 1), (-1, 1)] {
                let (ni, nj) = (i as i32 + di, j + dj as usize);
                if ni >= 0 && ni as usize <= mx && nj <= mz {
                    nav.add_edge(id(i, j), id(ni as usize, nj), Vec::new());
                }
            }
        }
    }
    // The start in the middle of the near end, a little way in; the goal
    // in the middle of the far end.
    let start = nav.nearest(p(0.0, 0.0, hi.y - (length * 0.2).min(8.0))).unwrap_or(0);
    let goal = nav.nearest(p(0.0, 0.0, lo.y)).filter(|g| *g != start);

    let about = match (s.walls, s.ceiling) {
        (true, true) if !s.enclosed() => format!(", walled on {} sides and roofed {height:.0} m up", s.open.iter().filter(|o| !**o).count()),
        (true, true) => format!(", walled and roofed {height:.0} m up"),
        (true, false) => format!(", walls {height:.0} m high round it"),
        (false, true) => format!(", a roof {height:.0} m up on {posts} posts"),
        (false, false) => String::new(),
    };
    let lamps_about = match lamps {
        (0, _) => String::new(),
        (1, _) => ", 1 lamp".to_string(),
        (n, apart) => format!(", {n} lamps about {apart:.0} m apart"),
    };
    let summary = format!("{width:.0} × {length:.0} m of {}", s.surface.name().to_lowercase());
    let details = format!("{summary}{about}{lamps_about}");
    let mut w = finish(b, nav, start, goal, summary, details);
    w.facing = Vec3::NEG_Z;
    // (A hall's seen as far as it goes, by its lamps: not lost in the
    // dark a few metres off.)
    if s.enclosed() && lit {
        w.sight = Some(width.hypot(length).clamp(120.0, 600.0));
    }
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;
    use bevy_color::ColorToComponents;

    fn made(s: &FlatSettings) -> World {
        generate(s, 1).expect("a flat world")
    }

    #[test]
    fn the_floor_is_as_big_as_asked_and_level_all_over() {
        for (width, length) in [(5.0, 5.0), (20.0, 20.0), (120.0, 60.0), (37.0, 911.0), (2000.0, 2000.0)] {
            for surface in [Surface::Chequered, Surface::Grass] {
                let w = made(&FlatSettings { width, length, surface, ..FlatSettings::default() });
                let (half, label) = (Vec2::new(width, length) * 0.5, format!("{width} by {length} of {surface:?}"));
                assert!((w.min - Vec3::new(-half.x, -SLAB, -half.y)).abs().max_element() < 1e-3 && (w.max - Vec3::new(half.x, 0.0, half.y)).abs().max_element() < 1e-3, "{label}: {} to {}", w.min, w.max);
                // Drawn all over, no more nor less: the floor's area.
                let (mat, _) = surface.floor();
                let buf = &w.meshes[mat as usize];
                let corner = |i: u32| Vec3::from_array(buf.positions[i as usize]);
                let area: f64 = buf.indices.as_chunks::<3>().0.iter().map(|t| t.map(corner)).filter(|t| t.iter().all(|c| c.y == 0.0)).map(|[a, b, c]| (b - a).cross(c - a).length() as f64 * 0.5).sum();
                assert!((area / (width * length) as f64 - 1.0).abs() < 1e-3, "{label}: {area} m² drawn");
                // No piece of what's solid is long, and there's ground
                // under every place (and its edge, and none past it).
                let longest = w.collision.iter().flat_map(|[a, b, c]| [a.distance(*b), b.distance(*c), c.distance(*a)]).fold(0.0, f32::max);
                assert!(longest < PIECE * 1.5, "{label}: a triangle {longest} m long");
                let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
                let mut ground = |x: f32, z: f32| world.ray(Vec3::new(x, 1.0, z), Vec3::new(x, -0.5, z)).map(|h| 1.0 - 1.5 * h.t);
                for n in &w.nav.nodes {
                    assert!(n.y == 0.0 && ground(n.x, n.z).is_some_and(|y| y.abs() < 1e-4), "{label}: no ground at {n}");
                }
                assert!(ground(half.x - 0.01, 0.01 - half.y).is_some() && ground(half.x + 0.01, 0.0).is_none() && ground(0.0, -half.y - 0.01).is_none(), "{label}");
                // From one end to the other, looking along it.
                let (start, goal) = (w.nav.nodes[w.start as usize], w.nav.nodes[w.goal as usize]);
                assert!(start.x == 0.0 && goal.x == 0.0 && start.z > 0.0 && goal.z < start.z - (length - 2.0 * INSET) * 0.6 && w.facing == Vec3::NEG_Z, "{label}: {start} to {goal}");
                assert!(w.nav.nodes.len() <= (MOST_ALONG + 1) * (MOST_ALONG + 1) && w.lamps.is_empty() && w.lightmap.is_none(), "{label}");
            }
        }
    }

    #[test]
    fn every_surface_is_drawn_as_itself() {
        for surface in Surface::ALL {
            let w = made(&FlatSettings { surface, width: 40.0, length: 40.0, ..FlatSettings::default() });
            let (mat, color) = surface.floor();
            let buf = &w.meshes[mat as usize];
            let on_top = (0..buf.positions.len()).filter(|&k| buf.normals[k][1] > 0.9).collect::<Vec<_>>();
            assert!(!on_top.is_empty() && on_top.iter().any(|&k| buf.colors[k] == color.to_f32_array()), "{surface:?}");
            assert_eq!(Surface::named(&surface.name()[..3]), Some(surface));
            assert!(w.summary.contains(&surface.name().to_lowercase()), "{}", w.summary);
        }
        assert_eq!(Surface::named(""), None);
    }

    /// Whether anything's in the way from `a` to `b`.
    fn blocked(world: &mut CollisionWorld, a: Vec3, b: Vec3) -> bool {
        world.ray(a, b).is_some()
    }

    #[test]
    fn walls_and_a_ceiling_shut_it_in_only_if_asked_for() {
        let (inside, up) = (Vec3::new(3.0, 1.5, -2.0), Vec3::Y * 50.0);
        let ways = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].map(|d| d * 200.0);
        for (walls, ceiling) in [(false, false), (true, false), (false, true), (true, true)] {
            let s = FlatSettings { width: 60.0, length: 90.0, walls, ceiling, height: 7.0, ..FlatSettings::default() };
            let w = made(&s);
            let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
            let label = format!("walls {walls} ceiling {ceiling}");
            // Out sideways from anywhere inside (between a roof's posts),
            // at any height under the walls' tops; and straight up.
            for d in ways {
                for (from, high) in [(inside, 1.5), (Vec3::new(-29.0, 0.0, 44.0), 6.9), (Vec3::new(29.0, 0.0, -44.0), 0.2)] {
                    let from = Vec3::new(from.x, high, from.z);
                    assert_eq!(blocked(&mut world, from, from + d), walls, "{label}: {d} from {from}");
                }
            }
            for from in [inside, Vec3::new(-29.9, 1.0, 40.0), Vec3::new(29.0, 1.0, -44.9)] {
                assert_eq!(blocked(&mut world, from, from + up), ceiling, "{label}: up from {from}");
            }
            // Over the walls (with no ceiling) there's nothing; the walls
            // are as high as asked, the ceiling's underside too.
            assert_eq!(blocked(&mut world, Vec3::new(0.0, 7.2, 0.0), Vec3::new(200.0, 7.2, 0.0)), ceiling, "{label}: over the walls");
            if ceiling {
                let hit = world.ray(inside, inside + up).expect("a ceiling");
                assert!((inside.y + 50.0 * hit.t - 7.0).abs() < 1e-3 && hit.normal.y < -0.9, "{label}");
            }
            // (Standing on it from outside: its top's solid too.)
            assert_eq!(blocked(&mut world, Vec3::new(0.0, 40.0, 0.0), Vec3::new(0.0, 7.2, 0.0)), ceiling, "{label}: down onto the roof");
            assert_eq!(w.max.y, if ceiling { 7.5 } else if walls { 7.0 } else { 0.0 }, "{label}");
            assert_eq!(s.enclosed(), walls && ceiling);
            assert!(w.nav.covered.iter().all(|c| *c == ceiling), "{label}");
            // The places to walk are clear of what stands on it, and of
            // each other along every way between them.
            let lift = Vec3::Y * 1.0;
            for e in &w.nav.edges {
                let (a, c) = (w.nav.nodes[e.a as usize], w.nav.nodes[e.b as usize]);
                assert!(!blocked(&mut world, a + lift, c + lift), "{label}: something between {a} and {c}");
            }
        }
    }

    #[test]
    fn a_ceiling_has_lamps_all_over_it_and_their_light_is_baked() {
        let s = FlatSettings { width: 60.0, length: 90.0, walls: true, ceiling: true, height: 6.0, spacing: 10.0, ..FlatSettings::default() };
        let w = made(&s);
        assert_eq!(w.lamps.len(), 6 * 9);
        assert!(w.lamps.iter().all(|l| l.at.y > 5.7 && l.at.y < 6.0 && l.power == LIGHT * 100.0 && l.at.x.abs() < 30.0 && l.at.z.abs() < 45.0));
        assert!(w.details.contains("54 lamps about 10 m apart") && w.sight.is_some(), "{}", w.details);
        let baked = w.lightmap.as_ref().expect("its light baked");
        // The floor, the walls and the ceiling have their own places in
        // it, lit; the outside looks at the black texel.
        let texel = |uv: [f32; 2]| {
            let (x, y) = ((uv[0] * baked.width as f32) as usize, (uv[1] * baked.height as f32) as usize);
            crate::lighting::from_rgb9e5(baked.texels[y * baked.width as usize + x])[0]
        };
        let (mut inside, mut outside) = (Vec::new(), Vec::new());
        // (But for what's lit up of the lamps themselves, as bright as it
        // is whatever the light; their frames' backs, against the ceiling,
        // count as outside.)
        for (_, buf) in w.meshes.iter().enumerate().filter(|(m, b)| *m != Mat::Lamp as usize && !b.uv1.is_empty()) {
            for k in 0..buf.positions.len() {
                let (at, n) = (Vec3::from_array(buf.positions[k]), Vec3::from_array(buf.normals[k]));
                let faced = at + n * 0.2;
                let within = faced.x.abs() < 30.001 && faced.z.abs() < 45.001 && (0.0..=6.0).contains(&faced.y);
                if within { &mut inside } else { &mut outside }.push(texel(buf.uv1[k]));
            }
        }
        let (dimmest, brightest) = inside.iter().fold((f32::MAX, 0.0f32), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
        assert!(inside.len() > 500 && dimmest > 20.0 && brightest < 3000.0, "{} corners inside, lit from {dimmest} to {brightest}", inside.len());
        assert!(outside.len() > 100 && outside.iter().all(|v| *v == 0.0), "{} corners outside", outside.len());
        // The floor's lit evenly, from lamp to lamp: under one and
        // between four, within a third of each other.
        let floor = &w.meshes[Mat::Plain as usize];
        let light_at = |x: f32, z: f32| {
            let k = (0..floor.positions.len()).filter(|&k| floor.normals[k][1] > 0.9).min_by(|&a, &b| {
                let d = |k: usize| Vec3::from_array(floor.positions[k]).distance(Vec3::new(x, 0.0, z));
                d(a).total_cmp(&d(b))
            });
            texel(floor.uv1[k.expect("a floor")])
        };
        let (under, between) = (light_at(5.0, 5.0), light_at(0.0, 0.0));
        assert!(under > 150.0 && between > under * 0.66 && between < under * 1.2, "{under} under a lamp, {between} between four");

        // None if they're not wanted, or with no ceiling to hang them on;
        // and never more than the most there may be, nor nearer each
        // other than they're high up.
        for (ceiling, lamps) in [(true, false), (false, true)] {
            let w = made(&FlatSettings { ceiling, lamps, ..s.clone() });
            assert!(w.lamps.is_empty() && w.lightmap.is_none() && w.meshes[Mat::Lamp as usize].indices.is_empty() && w.sight.is_none());
        }
        assert_eq!(lamp_rows(60.0, 90.0, 24.0, 1.0), (3, 5));
        let (nx, nz) = lamp_rows(2000.0, 2000.0, 3.0, 2.0);
        assert!(nx == nz && nx * nz <= MOST_LAMPS && nx * nz > MOST_LAMPS * 3 / 4, "{nx} by {nz}");
        assert_eq!(lamp_rows(20.0, 20.0, 30.0, 40.0), (1, 1));
    }

    #[test]
    fn a_roof_without_walls_stands_on_posts_round_its_edge() {
        let s = FlatSettings { width: 50.0, length: 100.0, ceiling: true, height: 5.0, ..FlatSettings::default() };
        let w = made(&s);
        assert!(w.details.contains("on 16 posts") && !s.enclosed() && w.lamps.len() == 6 * 11, "{}", w.details);
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        // A post in each corner; open between them.
        assert!(blocked(&mut world, Vec3::new(-24.7, 2.0, 60.0), Vec3::new(-24.7, 2.0, 40.0)));
        assert!(!blocked(&mut world, Vec3::new(-12.0, 2.0, 60.0), Vec3::new(-12.0, 2.0, 40.0)));
    }

    #[test]
    fn the_walls_can_have_a_slope_along_their_feet_and_tubes_out_of_them() {
        let plain = FlatSettings { width: 24.0, length: 30.0, walls: true, ceiling: true, height: 8.0, ..FlatSettings::default() };
        let s = FlatSettings { skirt: 2.0, tubes: 3, bore: 1.8, ..plain.clone() };
        // As it always was, with neither: nothing more drawn or solid.
        assert!(plain.mouths().is_empty());
        let (w, usual) = (made(&s), made(&plain));
        assert!(w.collision.len() > usual.collision.len());
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        let mut ground = |x: f32, z: f32| world.ray(Vec3::new(x, 7.0, z), Vec3::new(x, -0.5, z)).map(|h| 7.0 - 7.5 * h.t);
        // The floor's level in the middle; within the slope's reach of a wall, the ground's as high as it's near the wall.
        assert!(ground(0.0, 0.0).is_some_and(|y| y.abs() < 1e-3) && ground(9.9, 12.9).is_some_and(|y| y.abs() < 1e-3));
        for (x, z, high) in [(11.0, 0.0, 1.0), (-11.5, 3.0, 1.5), (0.0, 14.0, 1.0), (4.0, -13.5, 0.5), (11.0, 14.5, 1.5)] {
            assert!(ground(x, z).is_some_and(|y| (y - high).abs() < 1e-3), "at {x}, {z}: {:?}", ground(x, z));
        }
        // Three tubes to a wall, their mouths a way out from it, over the slope, pointing straight in, evenly along it.
        let mouths = s.mouths();
        assert_eq!(mouths.len(), 12);
        for (mouth, inward) in &mouths {
            let from_wall = if inward.x != 0.0 { 12.0 - mouth.x.abs() } else { 15.0 - mouth.z.abs() };
            assert!((from_wall - s.reach()).abs() < 1e-4 && s.reach() >= 1.8 && inward.y == 0.0 && (inward.length() - 1.0).abs() < 1e-6 && inward.dot(-*mouth) > 0.0, "{mouth} {inward}");
            assert!(mouth.y - 0.9 - TUBE.1 > 2.0 && mouth.y + 0.9 + TUBE.1 < 8.0);
        }
        assert!((mouths[0].0.z + 10.0).abs() < 1e-4 && mouths[1].0.z.abs() < 1e-4 && (mouths[2].0.z - 10.0).abs() < 1e-4);
        // They're only seen (nothing's in the way of what comes out of one), and the places to walk are clear of the slope.
        let (mouth, inward) = mouths[4];
        assert!(world.ray(mouth - inward * (s.reach() - 0.05), mouth + inward * 5.0).is_none());
        assert!(w.nav.nodes.iter().all(|n| n.y == 0.0 && n.x.abs() <= 12.0 - 2.0 - INSET + 1e-3 && n.z.abs() <= 15.0 - 2.0 - INSET + 1e-3));
        // Without walls there's neither.
        let open = FlatSettings { walls: false, ..s };
        assert!(open.mouths().is_empty() && made(&open).collision.len() == made(&FlatSettings { walls: false, ..plain }).collision.len());
    }

    #[test]
    fn a_walled_floor_can_have_sides_left_open_and_its_tubes_in_a_row_along_the_far_wall() {
        let hall = FlatSettings { width: 8.0, length: 30.0, walls: true, ceiling: true, height: 5.0, ..FlatSettings::default() };
        // Open at the near end; or along both sides too, under the sky.
        for sided in [true, false] {
            let s = FlatSettings { open: [!sided, !sided, false, true], ceiling: sided, tubes: 4, bore: 2.0, lined: true, ..hall.clone() };
            assert!(!s.enclosed() && hall.enclosed());
            let w = made(&s);
            let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
            let mut blocked = |from: Vec3, to: Vec3| world.ray(from, to).is_some();
            // The far wall's there; the near end isn't; the sides as asked.
            let chest = Vec3::new(0.0, 1.2, 0.0);
            assert!(blocked(chest, chest - Vec3::Z * 20.0) && !blocked(chest, chest + Vec3::Z * 20.0));
            assert_eq!(blocked(chest, chest + Vec3::X * 8.0), sided);
            assert_eq!(blocked(chest, chest - Vec3::X * 8.0), sided);
            // The floor goes to the open end and no further: past it there's nothing to stand on (nor a wall's thickness of floor).
            assert!(blocked(Vec3::new(0.0, 1.0, 14.9), Vec3::new(0.0, -1.0, 14.9)) && !blocked(Vec3::new(0.0, 1.0, 15.1), Vec3::new(0.0, -3.0, 15.1)));
            assert_eq!(blocked(Vec3::new(4.1, 1.0, 0.0), Vec3::new(4.1, -3.0, 0.0)), sided);
            // (A ceiling over it only if asked.)
            assert_eq!(blocked(chest, chest + Vec3::Y * 9.0), sided);
            // The tubes: out of the far wall alone, side by side from edge to edge, on the floor, pointing down it.
            let mouths = s.mouths();
            assert_eq!(mouths.len(), 4);
            for (k, (mouth, inward)) in mouths.iter().enumerate() {
                assert!(*inward == Vec3::Z && (mouth.x - (-3.0 + 2.0 * k as f32)).abs() < 1e-4 && (mouth.y - 1.0).abs() < 1e-4 && (mouth.z - (-15.0 + s.reach())).abs() < 1e-4, "{mouth}");
            }
        }
        // (A wide tube stands further out of its wall: what fits it is all inside.)
        assert!(FlatSettings { bore: 3.3, ..hall.clone() }.reach() > 3.2 && FlatSettings { bore: 0.5, ..hall }.reach() == TUBE.0);
    }
}
