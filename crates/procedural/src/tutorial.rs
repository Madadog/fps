//! The tutorial: rooms in a row, each for one thing to learn, gone through
//! in order. Moving and looking; jumping (blocks over a pit, a ramp back
//! out of it); picking things up (the way out too high to jump to without
//! a crate to stand on); weapons (a target that moves, for the pistol; a
//! tower of crates in the doorway, for the gravity gun); the creatures,
//! one of each behind glass with its name over it; the surfboard (a
//! hundred metres of bumps and posts); the hang glider (a ledge fifty
//! metres over the way out); vehicles (a car, a jeep and a motorcycle
//! before a ramp and a gap too wide to jump on foot); and a helicopter at
//! the foot of a column forty metres high, the end of it on top.
//!
//! It's all under a roof, lit by the lamps along its ceilings (their light
//! baked: [`crate::lighting`]). What's drawn and solid is made here, and
//! its crates ([`World::build`]); the rest is only said ([`Layout`]: what
//! the signs say and where, which creature goes in which case, where the
//! vehicles stand, where the target runs, and where each room is), for the
//! game to put there (its `tutorial`).
//!
//! The start is at the origin end (+z), looking down the rooms (-z).

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::flat::{lamp_rows, panel, sheet};
use super::lighting::Space;
use super::mesh::{Builder, Mat, Uv, scale, srgb};
use super::structures::{self, Build, Stuff};
use super::{NavGraph, World, finish};

/// Half of how thick the wall between two rooms is (m): each room's own
/// half of it.
const HALF: f32 = 0.5;
/// A lamp's strength for each square metre it lights (as the flat world's
/// hall has it).
const LIGHT: f32 = 100.0;
/// A doorway: how wide and how high (m).
const DOOR: (f32, f32) = (3.0, 3.0);
/// The crates to be stood on: how big (m), and how high over the floor the
/// way out of their room is (more than a jump; less than a crate and a
/// jump).
pub const CRATE: f32 = 0.9;
pub const SILL: f32 = 2.0;
/// A display case: how far it stands out from its wall, how long it is
/// along it, how high its floor is, and its glass's top (m, over the
/// room's floor); and how far apart the cases are along the wall.
const CASE: (f32, f32, f32, f32) = (3.4, 4.2, 0.3, 3.3);
const CASES_APART: f32 = 6.0;
/// The gap the vehicles jump: how wide and how deep (m), and the ramp up
/// to it: how high and how long.
pub const GAP: (f32, f32) = (10.0, 4.0);
const RAMP: (f32, f32) = (3.0, 9.0);
/// How far the glider's ledge is over the way out (m), and how high the
/// column is that the helicopter's flown up (m).
pub const DROP: f32 = 50.0;
pub const COLUMN: f32 = 40.0;
/// How long the surfboard's course is (m).
pub const SURFED: f32 = 100.0;

/// The creatures in the cases, by name (the game's kinds of creature, all
/// of them), in the order they're come to: down the left side, then the
/// right.
pub const SPECIMENS: [&str; 13] =
    ["Walker", "Fly", "Centipede", "Ghost", "Brute", "Bomber", "Spitter", "Hopper", "Statue", "Stalker", "Turtle", "Sheep", "Pigeon"];

/// Something written up: a board (drawn here) and what's on it (drawn by
/// the game, which knows what each key is just now). The middle of the
/// board's face, which way is right and up along it, how big it is (m),
/// and what it says: a heading and what's under it, with an action's name
/// in braces wherever its key is meant (`{jump}`), and how high each one's
/// letters are (m).
#[derive(Clone, Debug, PartialEq)]
pub struct Sign {
    pub at: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub size: Vec2,
    pub title: String,
    pub body: String,
    pub letters: (f32, f32),
}

impl Sign {
    /// Which way it faces.
    pub fn normal(&self) -> Vec3 {
        self.right.cross(self.up)
    }
}

/// A creature's case: which one's in it ([`SPECIMENS`]), where it stands
/// (its floor's middle) and which way it looks, and the sign over it (its
/// name: the game adds what it does).
#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    pub name: &'static str,
    pub at: Vec3,
    pub facing: Vec3,
    pub sign: Sign,
}

/// A vehicle standing ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ride {
    Sedan,
    Jeep,
    Motorcycle,
    Helicopter,
}

/// What a room switches on for whoever's in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lesson {
    Plain,
    Surfboard,
    Glider,
}

/// A room: what it's called, from where to where it reaches (inside),
/// where whoever's killed in it comes back (on its floor, by the way in),
/// and what it switches on.
#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    pub name: &'static str,
    pub lo: Vec3,
    pub hi: Vec3,
    pub entry: Vec3,
    pub lesson: Lesson,
}

impl Area {
    pub fn contains(&self, p: Vec3) -> bool {
        p.cmpge(self.lo).all() && p.cmple(self.hi).all()
    }
}

/// The target: from where to where its middle goes, back and forth; which
/// way it faces; how big across it is (m); and the sign that counts the
/// hits.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub from: Vec3,
    pub to: Vec3,
    pub facing: Vec3,
    pub across: f32,
    pub tally: Sign,
}

/// What the game puts in the tutorial's rooms.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub signs: Vec<Sign>,
    pub cases: Vec<Case>,
    /// Each vehicle: where its middle is over the floor (the floor's
    /// height there), and which way it faces.
    pub rides: Vec<(Ride, Vec3, Vec3)>,
    pub target: Target,
    /// In the order they're gone through.
    pub areas: Vec<Area>,
}

/// How a room's drawn: its walls, floor and ceiling.
#[derive(Clone, Copy)]
struct Look {
    wall: (Mat, LinearRgba),
    floor: (Mat, LinearRgba),
    ceiling: (Mat, LinearRgba),
}

/// An opening in a room's wall: which side (-x, +x, -z, +z), from where to
/// where along it (x, or z) and up.
#[derive(Clone, Copy)]
struct Hole {
    side: usize,
    along: (f32, f32),
    y: (f32, f32),
}

/// A doorway in the wall at this end of a room (-z: 2, +z: 3), its middle
/// at `x`, its foot at `y`.
fn door(side: usize, x: f32, y: f32) -> Hole {
    Hole { side, along: (x - DOOR.0 * 0.5, x + DOOR.0 * 0.5), y: (y, y + DOOR.1) }
}

/// A flat rectangle with holes in it: from `origin`, `t0..t1` along
/// `along` (a unit vector, level) and `y0..y1` up, but not over `holes`
/// (each as far along and up, none overlapping), facing `want`. In bands
/// between the holes' tops and bottoms, the stretches between them.
#[allow(clippy::too_many_arguments)]
fn holed(b: &mut Builder, look: (Mat, LinearRgba), origin: Vec3, along: Vec3, (t0, t1): (f32, f32), (y0, y1): (f32, f32), holes: &[(f32, f32, f32, f32)], want: Vec3, solid: bool) {
    let mut ys = vec![y0, y1];
    ys.extend(holes.iter().flat_map(|h| [h.2, h.3]).filter(|y| *y > y0 && *y < y1));
    ys.sort_by(f32::total_cmp);
    ys.dedup();
    for band in ys.windows(2) {
        let (lo, hi) = (band[0], band[1]);
        let mut cuts: Vec<(f32, f32)> = holes.iter().filter(|h| h.2 < hi && h.3 > lo).map(|h| (h.0.max(t0), h.1.min(t1))).collect();
        cuts.sort_by(|a, c| a.0.total_cmp(&c.0));
        let mut from = t0;
        for (a, c) in cuts.into_iter().chain([(t1, t1)]) {
            if a - from > 1e-4 {
                sheet(b, look, origin + along * from + Vec3::Y * lo, along * (a - from), Vec3::Y * (hi - lo), want, solid);
            }
            from = from.max(c);
        }
    }
}

/// A room, its inside from `lo` to `hi`: floor, ceiling and walls with
/// `holes` in them (each one's sides, as far as the middle of the wall it's
/// through), and its outside; lamps along its ceiling. The space its lamps
/// light is out to the middle of its walls.
fn room(b: &mut Builder, lo: Vec3, hi: Vec3, look: Look, holes: &[Hole]) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let (size, out) = (hi - lo, Vec3::splat(HALF));
    let space = b.lights.space(Space::boxed(Vec2::new(lo.x - HALF, lo.z - HALF), Vec2::new(hi.x + HALF, hi.z + HALF), (lo.y - HALF, hi.y + HALF)));
    sheet(b, look.floor, lo, Vec3::X * size.x, Vec3::Z * size.z, Vec3::Y, true);
    sheet(b, look.ceiling, p(lo.x, hi.y, lo.z), Vec3::X * size.x, Vec3::Z * size.z, Vec3::NEG_Y, true);
    let dark = (look.wall.0, scale(look.wall.1, 0.5));
    let (olo, ohi) = (lo - out, hi + out);
    sheet(b, dark, p(olo.x, ohi.y, olo.z), Vec3::X * (ohi.x - olo.x), Vec3::Z * (ohi.z - olo.z), Vec3::Y, false);
    // (Each side: where its wall starts inside, which way it runs and how
    // far, and which way is out.)
    let sides = [(lo, Vec3::Z, size.z, Vec3::NEG_X), (p(hi.x, lo.y, lo.z), Vec3::Z, size.z, Vec3::X), (lo, Vec3::X, size.x, Vec3::NEG_Z), (p(lo.x, lo.y, hi.z), Vec3::X, size.x, Vec3::Z)];
    for (side, (from, along, far, n)) in sides.into_iter().enumerate() {
        let start = if along == Vec3::Z { lo.z } else { lo.x };
        let cut: Vec<(f32, f32, f32, f32)> = holes.iter().filter(|h| h.side == side).map(|h| (h.along.0 - start, h.along.1 - start, h.y.0 - lo.y, h.y.1 - lo.y)).collect();
        holed(b, look.wall, from, along, (0.0, far), (0.0, size.y), &cut, -n, true);
        // (Its outside: as far out as the middle of the wall, and that far
        // on at either end, over the corners.)
        holed(b, dark, from + n * HALF - Vec3::Y * HALF, along, (-HALF, far + HALF), (0.0, size.y + 2.0 * HALF), &cut.iter().map(|h| (h.0, h.1, h.2 + HALF, h.3 + HALF)).collect::<Vec<_>>(), n, false);
        for &(a0, a1, y0, y1) in &cut {
            let (c0, c1) = (from + along * a0, from + along * a1);
            let step = n * HALF;
            b.poly(look.floor.0, &[c0 + Vec3::Y * y0, c1 + Vec3::Y * y0, c1 + Vec3::Y * y0 + step, c0 + Vec3::Y * y0 + step], Vec3::Y, look.floor.1, Uv::World, true);
            b.poly(look.wall.0, &[c0 + Vec3::Y * y1, c1 + Vec3::Y * y1, c1 + Vec3::Y * y1 + step, c0 + Vec3::Y * y1 + step], Vec3::NEG_Y, scale(look.wall.1, 0.8), Uv::World, true);
            b.poly(look.wall.0, &[c0 + Vec3::Y * y0, c0 + Vec3::Y * y1, c0 + Vec3::Y * y1 + step, c0 + Vec3::Y * y0 + step], along, scale(look.wall.1, 0.85), Uv::World, true);
            b.poly(look.wall.0, &[c1 + Vec3::Y * y0, c1 + Vec3::Y * y1, c1 + Vec3::Y * y1 + step, c1 + Vec3::Y * y0 + step], -along, scale(look.wall.1, 0.85), Uv::World, true);
        }
    }
    // The lamps, in rows over all of it.
    let (nx, nz) = lamp_rows(size.x, size.z, size.y, 9.0);
    let (dx, dz) = (size.x / nx as f32, size.z / nz as f32);
    let panel_size = (size.y / 2.7).clamp(1.0, 4.0) * 1.2;
    for j in 0..nz {
        for i in 0..nx {
            panel(b, p(lo.x + (i as f32 + 0.5) * dx, hi.y, lo.z + (j as f32 + 0.5) * dz), panel_size, LIGHT * dx * dz, space);
        }
    }
}

/// A solid block from `lo` to `hi`: its top and its sides (no underside:
/// it stands on a floor).
fn block(b: &mut Builder, look: (Mat, LinearRgba), lo: Vec3, hi: Vec3) {
    let size = hi - lo;
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let side = (look.0, scale(look.1, 0.82));
    sheet(b, look, p(lo.x, hi.y, lo.z), Vec3::X * size.x, Vec3::Z * size.z, Vec3::Y, true);
    sheet(b, side, lo, Vec3::Z * size.z, Vec3::Y * size.y, Vec3::NEG_X, true);
    sheet(b, side, p(hi.x, lo.y, lo.z), Vec3::Z * size.z, Vec3::Y * size.y, Vec3::X, true);
    sheet(b, side, lo, Vec3::X * size.x, Vec3::Y * size.y, Vec3::NEG_Z, true);
    sheet(b, side, p(lo.x, lo.y, hi.z), Vec3::X * size.x, Vec3::Y * size.y, Vec3::Z, true);
}

/// A ramp `x.0..x.1` wide, on a floor at `base`: from nothing at `z0` up
/// to `rise` at `z1` (either way along z), with its sides and its back.
fn ramp(b: &mut Builder, look: (Mat, LinearRgba), x: (f32, f32), base: f32, (z0, z1): (f32, f32), rise: f32) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let top = base + rise;
    let slope = Vec3::new(0.0, rise, z1 - z0);
    let want = Vec3::new(0.0, (z1 - z0).abs(), -rise * (z1 - z0).signum());
    sheet(b, look, p(x.0, base, z0), Vec3::X * (x.1 - x.0), slope, want, true);
    let side = (look.0, scale(look.1, 0.8));
    for (x, n) in [(x.0, Vec3::NEG_X), (x.1, Vec3::X)] {
        b.poly(side.0, &[p(x, base, z0), p(x, base, z1), p(x, top, z1)], n, side.1, Uv::World, true);
    }
    sheet(b, side, p(x.0, base, z1), Vec3::X * (x.1 - x.0), Vec3::Y * rise, Vec3::Z * (z1 - z0).signum(), true);
}

/// A board, its face's middle at `at`, facing `normal` (level), `size`
/// across and up, with what's written on it; the board's drawn, and solid.
/// The face is set back in a frame of four bars round it, over a back of
/// its own: nothing of it lies in the plane of anything else of it (a frame
/// drawn under the face's edge showed through it from far off). It's
/// [`BACK`] deep behind its face: hung on a wall, that far off it ([`sign`]).
fn board(b: &mut Builder, at: Vec3, normal: Vec3, size: Vec2, title: &str, body: &str, letters: (f32, f32)) -> Sign {
    let right = Vec3::Y.cross(normal).normalize();
    let (r, u) = (right * size.x * 0.5, Vec3::Y * size.y * 0.5);
    let dark = srgb(0.16, 0.2, 0.26);
    b.obox(Mat::Plain, at - normal * 0.05, r, u, normal * 0.03, dark, true);
    let (rim, deep) = (FRAME * 0.5, normal * 0.05);
    for side in [-1.0, 1.0] {
        b.obox(Mat::Plain, at - normal * 0.03 + (r + right * rim) * side, right * rim, u + Vec3::Y * FRAME, deep, dark, false);
        b.obox(Mat::Plain, at - normal * 0.03 + (u + Vec3::Y * rim) * side, r, Vec3::Y * rim, deep, dark, false);
    }
    b.poly(Mat::Plaster, &[at - r - u, at + r - u, at + r + u, at - r + u], normal, srgb(0.97, 0.96, 0.9), Uv::World, false);
    Sign { at: at + normal * 0.01, right, up: Vec3::Y, size, title: title.to_string(), body: body.to_string(), letters }
}

/// How wide the frame round a sign's face is (m); how far behind its face
/// a board's back is; and how far off its wall a board's back is hung.
const FRAME: f32 = 0.06;
const BACK: f32 = 0.08;
const OFF: f32 = 0.01;

/// A board hung on a wall: `on` is the point of the wall behind its
/// middle, `normal` the way the wall faces. All of it is before the wall
/// (its face put in the wall's own plane was drawn through by the wall,
/// its back and its frame's were inside it).
fn sign(b: &mut Builder, on: Vec3, normal: Vec3, size: Vec2, title: &str, body: &str, letters: (f32, f32)) -> Sign {
    board(b, on + normal * (BACK + OFF), normal, size, title, body, letters)
}

/// How high over the floor the foot of a sign over the way is (m): walked
/// under, and no higher than what's in the room is seen under it from
/// where it's read; and how far into its room it stands (m): all of it in
/// the view of whoever comes in by the door, looking straight ahead.
const OVER: f32 = 2.4;
const AHEAD: f32 = 7.0;

/// A sign over the way into a room, on two posts: straight ahead of whoever
/// comes in by the door at `door` (the middle of its foot, on the room's
/// side of the wall, the room going on to -z) and facing them, its foot
/// over their head. They walk under it; what the room has to show is seen
/// under it and to either side (a board stood on the floor was either off
/// to one side of the way in or in front of what it was about).
fn over(b: &mut Builder, door: Vec3, size: Vec2, title: &str, body: &str, letters: (f32, f32)) -> Sign {
    let at = door + Vec3::new(0.0, OVER + size.y * 0.5, -AHEAD);
    for side in [-1.0, 1.0] {
        let x = at.x + (size.x * 0.5 + FRAME + 0.07) * side;
        b.beam(Mat::Plain, Vec3::new(x, door.y, at.z - 0.03), Vec3::new(x, at.y + size.y * 0.5 + FRAME, at.z - 0.03), 0.07, srgb(0.3, 0.32, 0.36), true);
    }
    board(b, at, Vec3::Z, size, title, body, letters)
}

pub fn generate() -> Result<World, String> {
    let mut b = Builder::default();
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let concrete = (Mat::Concrete, srgb(0.72, 0.71, 0.68));
    let plaster = (Mat::Plaster, srgb(0.9, 0.9, 0.86));
    let panels = (Mat::Panels, srgb(0.92, 0.92, 0.9));
    let plain = Look { wall: plaster, floor: (Mat::Ceramic, srgb(0.78, 0.77, 0.74)), ceiling: panels };
    let hall = Look { wall: concrete, floor: (Mat::Concrete, srgb(0.6, 0.6, 0.58)), ceiling: (Mat::Concrete, srgb(0.78, 0.77, 0.74)) };
    let stone = (Mat::Concrete, srgb(0.5, 0.56, 0.64));
    let warm = (Mat::Concrete, srgb(0.82, 0.62, 0.3));
    let mut signs = Vec::new();
    let mut areas = Vec::new();
    let mut build = Build::default();
    let mut nav = NavGraph::default();
    // (The way through, node after node: each joined to the last.)
    let last: std::cell::Cell<Option<u32>> = std::cell::Cell::new(None);
    let walk = |nav: &mut NavGraph, at: Vec3, jumps: bool| {
        let k = nav.add_node(at);
        nav.covered[k as usize] = true;
        if let Some(from) = last.get() {
            if jumps { nav.add_jumps(from, k, Vec::new()) } else { nav.add_edge(from, k, Vec::new()) }
        }
        last.set(Some(k));
        k
    };
    let wide = Vec2::new(4.8, 2.8);
    let (big, small) = (0.22, 0.13);

    // 1. Moving and looking.
    let (lo, hi) = (p(-6.0, 0.0, -14.0), p(6.0, 5.0, 0.0));
    room(&mut b, lo, hi, plain, &[door(2, 0.0, 0.0)]);
    signs.push(sign(&mut b, p(-3.8, 2.2, lo.z), Vec3::Z, Vec2::new(4.2, 3.0), "Welcome", "{Forward}, {left}, {back} and {right} move you about; the mouse looks round.\n\nHold {sprint} to run, {crouch} to crouch.\n\nEach room has one thing to try. The way on is through the door.", (big, small)));
    signs.push(sign(&mut b, p(3.8, 2.2, lo.z), Vec3::Z, Vec2::new(4.2, 3.0), "Any time", "{Menu} opens the menu, and leaves the tutorial for a world of your choosing.\n\n{Help} shows or hides the list of keys.", (big, small)));
    areas.push(Area { name: "Moving", lo, hi, entry: p(0.0, 0.0, -4.0), lesson: Lesson::Plain });
    let start = walk(&mut nav, p(0.0, 0.0, -4.0), false);
    walk(&mut nav, p(0.0, 0.0, -12.5), false);

    // 2. Jumping: blocks over a pit, a step up at the end, and a ramp back
    // out of the pit for whoever falls in.
    let (lo, hi) = (p(-7.0, -3.0, -49.0), p(7.0, 6.0, -15.0));
    room(&mut b, lo, hi, plain, &[door(3, 0.0, 0.0), door(2, 0.0, 1.0)]);
    block(&mut b, stone, p(lo.x, lo.y, -21.0), p(7.0, 0.0, -15.0));
    let pads = [p(0.0, 0.0, -24.5), p(2.5, 0.0, -29.0), p(-2.5, 0.0, -33.5), p(0.0, 0.0, -38.0)];
    walk(&mut nav, p(0.0, 0.0, -18.0), false);
    for pad in pads {
        block(&mut b, warm, p(pad.x - 1.25, lo.y, pad.z - 1.25), p(pad.x + 1.25, 0.0, pad.z + 1.25));
        walk(&mut nav, pad, true);
    }
    block(&mut b, stone, p(lo.x, lo.y, -49.0), p(7.0, 0.0, -41.5));
    block(&mut b, stone, p(lo.x, 0.0, -49.0), p(7.0, 1.0, -45.5));
    ramp(&mut b, stone, (5.0, 7.0), lo.y, (-27.0, -21.0), 3.0);
    signs.push(sign(&mut b, p(lo.x, 2.4, -18.0), Vec3::X, wide, "Jumping", "{Jump} jumps: further with a run at it.\n\nCross the pit from block to block, then up the step.\n\nFallen in? The ramp in the corner leads back up.", (big, small)));
    areas.push(Area { name: "Jumping", lo, hi, entry: p(0.0, 0.0, -17.0), lesson: Lesson::Plain });
    walk(&mut nav, p(0.0, 0.0, -43.5), true);
    walk(&mut nav, p(0.0, 1.0, -47.0), true);

    // 3. Picking things up: the way out is too high without a crate.
    let (lo, hi) = (p(-6.0, 1.0, -64.0), p(6.0, 9.0, -50.0));
    let up = lo.y + SILL;
    room(&mut b, lo, hi, plain, &[door(3, 0.0, 1.0), door(2, 0.0, up)]);
    for at in [p(-3.2, 0.0, -54.0), p(3.4, 0.0, -55.5), p(-2.6, 0.0, -59.5), p(4.0, 0.0, -60.5)] {
        build.add(structures::stack(p(at.x, lo.y, at.z), 1, 1, CRATE, Stuff::Crate, at.x * 0.4));
    }
    signs.push(sign(&mut b, p(-3.8, lo.y + 2.2, lo.z), Vec3::Z, Vec2::new(4.2, 3.0), "Crates", "The way out is too high to jump to.\n\n{Use} picks up the crate you're looking at, and puts it down again; {fire} throws it.\n\nPut one under the opening and jump from it.", (big, small)));
    areas.push(Area { name: "Crates", lo, hi, entry: p(0.0, 1.0, -52.0), lesson: Lesson::Plain });
    walk(&mut nav, p(0.0, 1.0, -52.5), false);
    walk(&mut nav, p(0.0, 1.0, -62.0), false);

    // 4. Weapons: a target going back and forth, and crates in the doorway.
    // (The way out is in line with the way in, and with the next room's
    // middle: the target has the far wall to the left of it.)
    let (lo, hi) = (p(-12.0, up, -91.0), p(4.0, up + 6.0, -65.0));
    let way = 0.0;
    room(&mut b, lo, hi, hall, &[door(3, 0.0, up), door(2, way, up)]);
    let (from, to) = (p(-11.0, up + 2.0, lo.z + 0.35), p(-4.6, up + 2.0, lo.z + 0.35));
    b.beam(Mat::Plain, from + p(-0.5, 0.95, -0.1), to + p(0.5, 0.95, -0.1), 0.05, srgb(0.3, 0.32, 0.36), false);
    let tally = sign(&mut b, p(-7.8, up + 4.0, lo.z), Vec3::Z, Vec2::new(2.4, 0.6), "Hits: 0", "", (0.26, small));
    build.add(structures::stack(p(way, up, lo.z + 1.25), 2, 3, 1.2, Stuff::Crate, 0.0));
    signs.push(sign(&mut b, p(lo.x, up + 2.4, -72.0), Vec3::X, wide, "The pistol", "{Fire} shoots, {reload} reloads; hold {aim} to aim.\n\nThe target at the far end goes back and forth: hit it.\n\n{Next} and {previous} change weapon, as the number keys do.", (big, small)));
    signs.push(sign(&mut b, p(hi.x, up + 2.4, -80.0), Vec3::NEG_X, wide, "The gravity gun", "It's the other weapon you carry ({slot3}).\n\n{Alt} picks up what it's aimed at, from far off, and puts it down; {fire} throws it, or shoves what's ahead.\n\nThe crates are in the way of the door: clear them.", (big, small)));
    areas.push(Area { name: "Weapons", lo, hi, entry: p(0.0, up, -67.0), lesson: Lesson::Plain });
    walk(&mut nav, p(0.0, up, -66.5), true);
    walk(&mut nav, p(0.0, up, -78.0), false);
    walk(&mut nav, p(way, up, -86.5), false);

    // 5. The creatures, each in a case.
    let (lo, hi) = (p(-9.0, up, -140.0), p(9.0, up + 5.0, -92.0));
    room(&mut b, lo, hi, plain, &[door(3, way, up), door(2, 0.0, up)]);
    let mut cases = Vec::new();
    for (k, name) in SPECIMENS.into_iter().enumerate() {
        let (left, row) = (k < 7, if k < 7 { k } else { k - 7 });
        let (inward, wall) = if left { (Vec3::X, lo.x) } else { (Vec3::NEG_X, hi.x) };
        let z = -99.0 - row as f32 * CASES_APART;
        let middle = p(wall, up, z) + inward * (CASE.0 * 0.5);
        let (deep, long) = (inward * (CASE.0 * 0.5), Vec3::Z * (CASE.1 * 0.5));
        let frame = srgb(0.2, 0.22, 0.26);
        b.obox(Mat::Plain, middle + Vec3::Y * (CASE.2 * 0.5), deep, Vec3::Y * (CASE.2 * 0.5), long, srgb(0.3, 0.32, 0.36), true);
        b.obox(Mat::Plain, middle + Vec3::Y * (CASE.3 + 0.08), deep, Vec3::Y * 0.08, long, frame, true);
        let glass = (CASE.3 - CASE.2) * 0.5;
        let centre = middle + Vec3::Y * (CASE.2 + glass);
        b.pane(centre + deep, long, Vec3::Y * glass, inward);
        for end in [-1.0, 1.0] {
            b.pane(centre + long * end, deep, Vec3::Y * glass, Vec3::Z * end);
            let corner = middle + deep + long * end;
            b.beam(Mat::Plain, corner + Vec3::Y * CASE.2, corner + Vec3::Y * CASE.3, 0.04, frame, false);
        }
        let board = board(&mut b, middle + deep + inward * 0.05 + Vec3::Y * (CASE.3 + 0.85), inward, Vec2::new(CASE.1 - 0.2, 1.25), name, "", (0.24, 0.1));
        cases.push(Case { name, at: middle + Vec3::Y * CASE.2, facing: inward, sign: board });
    }
    signs.push(over(&mut b, p(way, up, hi.z), Vec2::new(5.6, 2.2), "Creatures", "One of each kind that lives in the worlds, behind glass. These ones stay put; out there they don't.\n\nSome hunt you, some keep to themselves. Each has its name and its habits written over it.", (big, small)));
    areas.push(Area { name: "Creatures", lo, hi, entry: p(way, up, -94.0), lesson: Lesson::Plain });
    walk(&mut nav, p(way, up, -94.0), false);
    for row in 0..7 {
        walk(&mut nav, p(0.0, up, -99.0 - row as f32 * CASES_APART), false);
    }
    walk(&mut nav, p(0.0, up, -138.5), false);

    // 6. The surfboard: bumps to ride over and posts to go round.
    let (lo, hi) = (p(-9.0, up, -141.0 - SURFED - 10.0), p(9.0, up + 7.0, -141.0));
    room(&mut b, lo, hi, hall, &[door(3, 0.0, up), door(2, 0.0, up)]);
    let bumps = [(-176.0, 0.7), (-206.0, 0.95), (-232.0f32, 1.2f32)];
    for (z, high) in bumps {
        ramp(&mut b, warm, (lo.x, hi.x), up, (z + 4.0, z), high);
        ramp(&mut b, warm, (lo.x, hi.x), up, (z - 4.0, z), high);
    }
    let risen = |z: f32| bumps.iter().map(|(at, high)| high * (1.0 - (z - at).abs() / 4.0)).fold(0.0, f32::max);
    for (k, z) in [-158.0, -166.0, -188.0, -196.0, -216.0, -223.0, -242.0f32].into_iter().enumerate() {
        let x = if k % 2 == 0 { -3.0 } else { 3.0 };
        b.post(Mat::Plain, Vec2::new(x, z), Vec2::X, Vec2::splat(0.3), up, up + 2.6, srgb(0.85, 0.35, 0.2), true);
    }
    // (Where it begins and ends, across the floor.)
    for z in [-151.0, -151.0 - SURFED] {
        b.decal(Mat::Plain, &[p(lo.x, up + 0.01, z - 0.3), p(lo.x, up + 0.01, z + 0.3), p(hi.x, up + 0.01, z + 0.3), p(hi.x, up + 0.01, z - 0.3)], Vec3::Y, srgb(0.92, 0.9, 0.3));
    }
    signs.push(sign(&mut b, p(lo.x, up + 2.4, -146.0), Vec3::X, wide, "The surfboard", "Hold {crouch} to ride it: it floats over the ground, and goes the way you look. {Sprint} goes faster, {jump} hops.\n\nIt's a hundred metres to the far line, over the bumps and round the posts.\n\nIt's switched on for you in this room. Elsewhere: Settings, Mobility.", (big, small)));
    areas.push(Area { name: "Surfboard", lo, hi, entry: p(0.0, up, -143.0), lesson: Lesson::Surfboard });
    let mut z = -143.0;
    while z > lo.z + 1.0 {
        walk(&mut nav, p(0.0, up + risen(z), z), false);
        z -= 12.0;
    }
    walk(&mut nav, p(0.0, up, lo.z + 1.5), false);

    // 7. The hang glider: a ledge high over the way out.
    let z0 = lo.z - 2.0 * HALF;
    let low = up - DROP;
    let (lo, hi) = (p(-25.0, low, z0 - 120.0), p(25.0, up + 10.0, z0));
    room(&mut b, lo, hi, hall, &[door(3, 0.0, up), door(2, 0.0, low)]);
    block(&mut b, stone, p(lo.x, low, z0 - 10.0), p(hi.x, up, z0));
    let landing = lo.z + 12.0;
    b.decal(Mat::Plain, &[p(-6.0, low + 0.01, landing - 6.0), p(-6.0, low + 0.01, landing + 6.0), p(6.0, low + 0.01, landing + 6.0), p(6.0, low + 0.01, landing - 6.0)], Vec3::Y, srgb(0.92, 0.9, 0.3));
    signs.push(over(&mut b, p(0.0, up, z0), wide, "The hang glider", "{Glider} opens it, and folds it away. Run off the ledge, open it, and steer by looking: nose down to go faster, up to float.\n\nThe door is fifty metres below, at the far end. Without the glider the fall kills.\n\nIt's switched on for you in this room. Elsewhere: Settings, Mobility.", (big, small)));
    areas.push(Area { name: "Hang glider", lo, hi, entry: p(0.0, up, z0 - 2.0), lesson: Lesson::Glider });
    walk(&mut nav, p(0.0, up, z0 - 2.0), false);
    let edge = walk(&mut nav, p(0.0, up, z0 - 8.5), false);
    let below = nav.add_node(p(0.0, low, z0 - 40.0));
    nav.covered[below as usize] = true;
    nav.add_drop(edge, below, vec![p(0.0, up, z0 - 11.0)]);
    last.set(Some(below));
    walk(&mut nav, p(0.0, low, landing), false);
    walk(&mut nav, p(0.0, low, lo.z + 1.5), false);

    // 8. Vehicles: a run up to a ramp, and a gap to clear.
    let z0 = lo.z - 2.0 * HALF;
    let pit = low - GAP.1;
    let (lo, hi) = (p(-20.0, pit, z0 - 160.0), p(20.0, low + 12.0, z0));
    let (near, far) = (z0 - 80.0, z0 - 80.0 - GAP.0);
    room(&mut b, lo, hi, hall, &[door(3, 0.0, low), door(2, 0.0, low)]);
    block(&mut b, hall.floor, p(lo.x, pit, near), p(hi.x, low, z0));
    block(&mut b, hall.floor, p(lo.x, pit, lo.z), p(hi.x, low, far));
    ramp(&mut b, warm, (-6.0, 6.0), low, (near + RAMP.1, near), RAMP.0);
    // (The way back out of the gap, for what didn't clear it: up to the
    // near side.)
    ramp(&mut b, stone, (14.0, hi.x), pit, (far, near), GAP.1);
    for x in [-6.0, 6.0] {
        b.decal(Mat::Plain, &[p(x - 0.15, low + 0.01, near + RAMP.1), p(x - 0.15, low + 0.01, z0 - 16.0), p(x + 0.15, low + 0.01, z0 - 16.0), p(x + 0.15, low + 0.01, near + RAMP.1)], Vec3::Y, srgb(0.92, 0.9, 0.3));
    }
    let rides_at = z0 - 13.0;
    // (Each with a straight run at the ramp.)
    let mut rides = vec![(Ride::Sedan, p(-4.0, low, rides_at), Vec3::NEG_Z), (Ride::Motorcycle, p(0.0, low, rides_at - 1.0), Vec3::NEG_Z), (Ride::Jeep, p(4.0, low, rides_at), Vec3::NEG_Z)];
    signs.push(over(&mut b, p(0.0, low, z0), wide, "Vehicles", "{Use} gets in, stood beside a door, and out again. {Forward} and {back} drive, {left} and {right} steer, {jump} is the handbrake.\n\nThe gap ahead is too wide to jump on foot. Take a long run at the ramp.\n\nDidn't make it? Drive out by the ramp on the right and try again.", (big, small)));
    areas.push(Area { name: "Vehicles", lo, hi, entry: p(0.0, low, z0 - 2.0), lesson: Lesson::Plain });
    walk(&mut nav, p(0.0, low, z0 - 2.0), false);
    walk(&mut nav, p(0.0, low, z0 - 30.0), false);
    walk(&mut nav, p(9.0, low, near + 4.0), false);
    walk(&mut nav, p(9.0, low, far - 4.0), true);
    walk(&mut nav, p(0.0, low, far - 40.0), false);
    walk(&mut nav, p(0.0, low, lo.z + 1.5), false);

    // 9. The helicopter, and the column it's flown up: the end.
    let z0 = lo.z - 2.0 * HALF;
    let (lo, hi) = (p(-25.0, low, z0 - 56.0), p(25.0, low + COLUMN + 15.0, z0));
    room(&mut b, lo, hi, hall, &[door(3, 0.0, low)]);
    let (top, middle) = (low + COLUMN, z0 - 38.0);
    block(&mut b, stone, p(-8.0, low, middle - 8.0), p(8.0, top, middle + 8.0));
    b.decal(Mat::Plain, &[p(-5.0, top + 0.01, middle - 3.0), p(-5.0, top + 0.01, middle + 7.0), p(5.0, top + 0.01, middle + 7.0), p(5.0, top + 0.01, middle - 3.0)], Vec3::Y, srgb(0.92, 0.9, 0.3));
    rides.push((Ride::Helicopter, p(-13.0, low, z0 - 14.0), Vec3::NEG_Z));
    signs.push(over(&mut b, p(0.0, low, z0), wide, "The helicopter", "{Use} gets in. {Jump} climbs, once the rotor's had a moment to spin up; {walk} comes down. {Forward}, {back}, {left} and {right} tilt it the way to go, and the mouse turns it.\n\nFly it to the top of the column, forty metres up, and set it down there.", (big, small)));
    for x in [-3.6, 3.6] {
        b.post(Mat::Plain, Vec2::new(x, middle - 7.4), Vec2::X, Vec2::splat(0.08), top, top + 1.2, srgb(0.3, 0.32, 0.36), true);
    }
    signs.push(board(&mut b, p(0.0, top + 2.7, middle - 7.4), Vec3::Z, Vec2::new(7.6, 3.2), "This is the end of the tutorial", "{Spawn_menu} opens the spawn menu: creatures, vehicles, props and tools, to put anywhere.\n\n{Menu} opens the main menu: generate a world there, or play a minigame.", (0.3, 0.19)));
    areas.push(Area { name: "Helicopter", lo, hi, entry: p(0.0, low, z0 - 2.0), lesson: Lesson::Plain });
    walk(&mut nav, p(0.0, low, z0 - 2.0), false);
    walk(&mut nav, p(0.0, low, z0 - 20.0), false);
    let goal = walk(&mut nav, p(0.0, top, middle), true);

    let target = Target { from, to, facing: Vec3::Z, across: 1.3, tally };
    let summary = format!("{} rooms", areas.len());
    let details = format!("{summary}, {} signs, {} creatures in cases, {} vehicles", signs.len() + cases.len() + 1, cases.len(), rides.len());
    let mut w = finish(b, nav, start, Some(goal), summary, details);
    w.facing = Vec3::NEG_Z;
    w.build = build;
    w.park = false;
    w.sight = Some(260.0);
    w.tutorial = Some(Box::new(Layout { signs, cases, rides, target, areas }));
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body;
    use crate::collision::CollisionWorld;

    fn made() -> (World, Layout) {
        let mut w = generate().expect("the tutorial");
        let layout = *w.tutorial.take().expect("its layout");
        (w, layout)
    }

    #[test]
    fn its_rooms_are_in_order_each_with_a_floor_to_come_back_to() {
        let (w, layout) = made();
        let names: Vec<&str> = layout.areas.iter().map(|a| a.name).collect();
        assert_eq!(names, ["Moving", "Jumping", "Crates", "Weapons", "Creatures", "Surfboard", "Hang glider", "Vehicles", "Helicopter"]);
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        for (k, a) in layout.areas.iter().enumerate() {
            // Each further on than the last, no two overlapping; where one
            // comes back to is in it, on solid ground, with room to stand.
            assert!(k == 0 || a.hi.z < layout.areas[k - 1].lo.z, "{}", a.name);
            assert!(a.contains(a.entry + Vec3::Y), "{}", a.name);
            let ground = world.ray(a.entry + Vec3::Y, a.entry - Vec3::Y).map(|h| 1.0 - 2.0 * h.t);
            assert!(ground.is_some_and(|y| y.abs() < 1e-3), "{}: {ground:?}", a.name);
            assert!(world.ray(a.entry + Vec3::Y * 0.1, a.entry + Vec3::Y * 2.2).is_none(), "{}", a.name);
        }
        assert_eq!(layout.areas.iter().filter(|a| a.lesson == Lesson::Surfboard).count(), 1);
        assert_eq!(layout.areas.iter().filter(|a| a.lesson == Lesson::Glider).count(), 1);
        // The start's in the first, the goal on the column in the last.
        let (start, goal) = (w.nav.nodes[w.start as usize], w.nav.nodes[w.goal as usize]);
        assert!(layout.areas[0].contains(start + Vec3::Y) && layout.areas[8].contains(goal + Vec3::Y));
        assert!((goal.y - layout.areas[8].lo.y - COLUMN).abs() < 1e-3);
        assert!(!w.nav.path(w.start, w.goal).is_empty());
    }

    #[test]
    fn every_place_on_the_way_is_on_the_ground_with_room_to_stand() {
        let (w, _) = made();
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        for n in &w.nav.nodes {
            let ground = world.ray(*n + Vec3::Y, *n - Vec3::Y).map(|h| 1.0 - 2.0 * h.t);
            assert!(ground.is_some_and(|y| y.abs() < 1e-3), "at {n}: {ground:?}");
            assert!(world.ray(*n + Vec3::Y * 0.1, *n + Vec3::Y * 2.0 * (body::HALF + body::RADIUS)).is_none(), "at {n}");
        }
    }

    #[test]
    fn the_doors_are_open_from_room_to_room() {
        // From each room's way in to the next one's, at head height where
        // they're level: nothing between but (in the weapons' room) crates,
        // which aren't the world's.
        let (w, layout) = made();
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        let eye = Vec3::Y * 1.6;
        for pair in layout.areas.windows(2) {
            let (a, c) = (&pair[0], &pair[1]);
            // (Just inside the far wall of the one, under the door.)
            let door = Vec3::new(c.entry.x, c.entry.y, a.lo.z + 0.3);
            assert!(world.ray(door + eye, c.entry + eye).is_none(), "{} to {}", a.name, c.name);
        }
    }

    #[test]
    fn the_way_out_of_the_crates_room_takes_a_crate() {
        let (w, layout) = made();
        let a = &layout.areas[2];
        let jump = 1.2;
        assert!(SILL > jump + 0.3 && SILL < CRATE + jump - 0.05);
        // The opening's foot is that far up; there are crates in the room.
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        let at = Vec3::new(0.0, a.lo.y, a.lo.z + 0.2);
        assert!(world.ray(at + Vec3::Y * (SILL - 0.2), at + Vec3::new(0.0, SILL - 0.2, -1.0)).is_some());
        assert!(world.ray(at + Vec3::Y * (SILL + 0.3), at + Vec3::new(0.0, SILL + 0.3, -1.0)).is_none());
        assert!(w.build.pieces.iter().filter(|p| a.contains(p.pos) && (p.shape.size() - CRATE).abs() < 1e-3).count() >= 3);
    }

    #[test]
    fn the_cases_hold_one_of_each_and_are_glass_all_round() {
        let (w, layout) = made();
        assert_eq!(layout.cases.len(), SPECIMENS.len());
        let a = &layout.areas[4];
        for (k, c) in layout.cases.iter().enumerate() {
            assert_eq!(c.name, SPECIMENS[k]);
            assert!(a.contains(c.at + Vec3::Y) && c.sign.title == c.name);
            // Glass to the front and to either end, within reach of its
            // middle; and its sign over it, facing the same way.
            let near = w.panes.iter().filter(|p| p.nearest(c.at + Vec3::Y * 1.5).distance(c.at + Vec3::Y * 1.5) < CASE.1 * 0.5 + 0.1).count();
            assert_eq!(near, 3, "{}", c.name);
            assert!(c.sign.normal().dot(c.facing) > 0.99 && c.sign.at.y > c.at.y + CASE.3 - CASE.2);
        }
        // No two cases share a place.
        for (i, c) in layout.cases.iter().enumerate() {
            for d in &layout.cases[i + 1..] {
                assert!(c.at.distance(d.at) > CASE.1, "{} and {}", c.name, d.name);
            }
        }
    }

    #[test]
    fn the_drop_the_gap_and_the_column_are_as_big_as_said() {
        let (w, layout) = made();
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        let mut ground = |x: f32, y: f32, z: f32| world.ray(Vec3::new(x, y, z), Vec3::new(x, y - 100.0, z)).map(|h| y - 100.0 * h.t);
        // The glider's ledge over its floor.
        let g = &layout.areas[6];
        let (ledge, floor) = (ground(0.0, g.entry.y + 1.0, g.entry.z).unwrap(), ground(0.0, g.entry.y + 1.0, g.lo.z + 5.0).unwrap());
        assert!((ledge - floor - DROP).abs() < 1e-2, "{ledge} over {floor}");
        // The gap: across the middle of the vehicles' room, as wide and as
        // deep; a ramp before it.
        let v = &layout.areas[7];
        let level = v.entry.y;
        let gap: Vec<f32> = (0..1600).map(|k| v.hi.z - k as f32 * 0.1).filter(|z| ground(0.0, level + 8.0, *z).is_some_and(|y| y < level - 1.0)).collect();
        let (first, end) = (gap[0], *gap.last().unwrap());
        assert!((first - end - GAP.0).abs() < 0.25 && gap.len() as f32 > GAP.0 * 10.0 - 3.0, "{first} to {end}");
        assert!((ground(0.0, level + 8.0, first - 1.0).unwrap() - (level - GAP.1)).abs() < 1e-2);
        assert!((ground(0.0, level + 8.0, first + 0.2).unwrap() - (level + RAMP.0)).abs() < 0.2);
        // The vehicles stand on the near side of it, the helicopter in the
        // last room.
        for (ride, at, _) in &layout.rides {
            let room = if *ride == Ride::Helicopter { &layout.areas[8] } else { v };
            assert!(room.contains(*at + Vec3::Y) && (*ride == Ride::Helicopter || at.z > first + 40.0), "{ride:?}");
            assert!((ground(at.x, at.y + 1.0, at.z).unwrap() - at.y).abs() < 1e-3, "{ride:?}");
        }
        // The column.
        let goal = w.nav.nodes[w.goal as usize];
        assert!((ground(goal.x, goal.y + 1.0, goal.z).unwrap() - layout.areas[8].lo.y - COLUMN).abs() < 1e-2);
    }

    #[test]
    fn the_signs_over_the_way_are_straight_ahead_and_walked_under() {
        let (w, layout) = made();
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        for (room, title) in [(4, "Creatures"), (6, "The hang glider"), (7, "Vehicles"), (8, "The helicopter")] {
            let (a, s) = (&layout.areas[room], layout.signs.iter().find(|s| s.title == title).expect(title));
            // Facing whoever comes in, in line with the way in, far enough
            // on to be seen whole from the door (an eye 1.6 m up, seeing
            // 30 degrees up) and no further than is read from there.
            let ahead = a.hi.z - s.at.z;
            let (foot, top) = (s.at.y - s.size.y * 0.5 - a.entry.y, s.at.y + s.size.y * 0.5 - a.entry.y);
            assert!(s.normal().dot(Vec3::Z) > 0.99 && (s.at.x - a.entry.x).abs() < 1e-3, "{title}");
            assert!((top - 1.6) / ahead < 30f32.to_radians().tan() && ahead < 9.0, "{title}: {top} up, {ahead} on");
            // Walked under, with a jump's room; nothing else of the room
            // behind it from the door but what's over head height too.
            assert!(foot > 2.3 && top + FRAME < a.hi.y - a.entry.y, "{title}");
            let under = Vec3::new(s.at.x, a.entry.y, s.at.z);
            for x in [-1.0, 0.0, 1.0] {
                let from = Vec3::new(a.entry.x + x, a.entry.y + 0.1, a.hi.z - 0.2);
                assert!(world.ray(from, under + Vec3::new(x, 0.1, -3.0)).is_none(), "{title}");
                assert!(world.ray(from + Vec3::Y * 2.0, under + Vec3::new(x, 2.1, -3.0)).is_none(), "{title}");
            }
            // (Its board is solid, behind its face.)
            let back = under - Vec3::Z * BACK * 0.5;
            assert!(world.ray(back + Vec3::Y * 0.1, back + Vec3::Y * 5.0).is_some_and(|h| (0.1 + 4.9 * h.t - foot).abs() < 0.05), "{title}");
        }
    }

    #[test]
    fn every_sign_is_in_a_room_and_says_something() {
        let (w, layout) = made();
        let all = layout.signs.iter().chain(layout.cases.iter().map(|c| &c.sign)).chain([&layout.target.tally]);
        for s in all {
            let before = s.at + s.normal() * 0.5;
            assert!(layout.areas.iter().any(|a| a.contains(before)), "{:?} at {}", s.title, s.at);
            assert!(!s.title.is_empty() && s.size.min_element() > 0.3 && (s.right.dot(s.up)).abs() < 1e-5);
        }
        // A board on a wall is all before it: over its frame, the wall is
        // further back than the board is deep.
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        let mut hung = 0;
        for s in layout.signs.iter().chain([&layout.target.tally]) {
            let beside = s.at + s.up * (s.size.y * 0.5 + 0.3) + s.normal() * 0.5;
            if let Some(hit) = world.ray(beside, beside - s.normal()) {
                assert!(hit.t > 0.5 + BACK, "{:?}: the wall {} behind its face", s.title, hit.t - 0.5);
                hung += (hit.t < 0.5 + BACK + 0.05) as usize;
            }
        }
        assert_eq!(hung, 8);
        assert!(layout.signs.last().unwrap().title.contains("end of the tutorial"));
        let last = &layout.signs.last().unwrap().body;
        assert!(last.contains("{Spawn_menu}") && last.contains("{Menu}"));
    }
}
