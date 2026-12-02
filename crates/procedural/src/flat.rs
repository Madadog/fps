//! A flat world: a floor as wide and as long as asked for, of one material,
//! and nothing else on it; walls round it and a ceiling over it if wanted.
//! With both it's a hall, shut in and dark but for the lamps along its
//! ceiling (their light baked: [`crate::lighting`]); with a ceiling alone, a
//! roof on posts, open at the sides.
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
}

impl Default for FlatSettings {
    fn default() -> Self {
        Self { width: 120.0, length: 120.0, surface: Surface::default(), walls: false, ceiling: false, height: 6.0, lamps: true, spacing: 9.0 }
    }
}

impl FlatSettings {
    /// Shut in all round and overhead: a hall, with no sky to be seen from
    /// inside it and no light but its lamps'.
    pub fn enclosed(&self) -> bool {
        self.walls && self.ceiling
    }

    /// What it's called: by what's round it.
    pub fn name(&self) -> &'static str {
        match (self.walls, self.ceiling) {
            (true, true) => "Flat (a hall)",
            (true, false) => "Flat (walled)",
            (false, true) => "Flat (roofed)",
            (false, false) => "Flat",
        }
    }
}

/// A flat rectangle from `origin`, `u` along one side and `v` along the
/// other, facing `want`, drawn (and solid, if it's to be) in pieces no
/// longer than [`PIECE`] either way.
fn sheet(b: &mut Builder, (mat, color): (Mat, LinearRgba), origin: Vec3, u: Vec3, v: Vec3, want: Vec3, solid: bool) {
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
fn lamp_rows(width: f32, length: f32, height: f32, spacing: f32) -> (usize, usize) {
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
fn panel(b: &mut Builder, at: Vec3, size: f32, power: f32, space: u32) {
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
    let (width, length) = (s.width.clamp(5.0, 2000.0), s.length.clamp(5.0, 2000.0));
    let height = s.height.clamp(2.5, 30.0);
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
    let out = if s.walls { THICK } else { 0.0 };
    let (olo, ohi) = (lo - out, hi + out);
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
    for (from, along, far, n) in sides(olo, ohi) {
        sheet(&mut b, outside, from - Vec3::Y * SLAB, along * far, Vec3::Y * (SLAB + top), n, true);
    }
    sheet(&mut b, (outside.0, scale(wall.1, 0.6)), p(olo.x, -SLAB, olo.y), Vec3::X * (ohi.x - olo.x), Vec3::Z * (ohi.y - olo.y), Vec3::NEG_Y, true);
    if s.walls {
        for (from, along, far, n) in sides(lo, hi) {
            sheet(&mut b, wall, from, along * far, Vec3::Y * height, -n, true);
            if !s.ceiling {
                // (The top: the long sides' over the corners too.)
                let (from, far) = if along == Vec3::Z { (from - along * THICK, far + 2.0 * THICK) } else { (from, far) };
                let (a, c) = (from + Vec3::Y * height, from + Vec3::Y * height + n * THICK);
                sheet(&mut b, wall, a.min(c), along * far, n.abs() * THICK, Vec3::Y, true);
            }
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
    let along = |side: f32| ((((side - 2.0 * INSET) / APART / 2.0).round() as usize) * 2).clamp(2, MOST_ALONG);
    let (mx, mz) = (along(width), along(length));
    let mut nav = NavGraph::default();
    let at = |i: usize, j: usize| {
        let (ilo, ihi) = (lo + INSET, hi - INSET);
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
}
