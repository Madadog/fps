//! Buildings, kept as what they're made from: rooms (the nodes) and what
//! joins them (the connections), in the building's own frame. Everything
//! else is worked out from those ([`Building::build`]): the walls, where
//! they're thick and thin, the facade and its windows, the floors, ceilings
//! and roofs, the stairs, the lamps, what's solid, and the ways about for
//! creatures. Change the rooms or what joins them and build again, and
//! it's another building ([`Building`]'s own tools: a room put up against
//! a wall, or where there's one already and so one room with it, one
//! taken away, a wall across a room, a doorway or a window where there
//! was none; the game's `rooms`).
//!
//! A [`Room`] is a convex outline at a height: from its floor up to the
//! floor of whatever's over it. Rooms don't overlap. Where two meet along
//! a line (side by side, at heights that overlap) there's a wall between
//! them, unless a [`Link`] says otherwise: [`Way::Open`] (no wall at all:
//! a landing and the corridor it's part of), [`Way::Rail`] (a low one),
//! or a wall with a [`Way::Door`] or a [`Way::Window`] in it. Where a
//! room's side has nothing beyond it, that's an outside wall, with the
//! facade on it: links from the room to [`OUTSIDE`] are its doors and
//! windows. A room of stairs ([`Use::Stairs`]) with a [`Way::Flight`] has
//! a flight up through it, from its foot side to its head: whatever's over
//! it has no floor there (another room of stairs, the next flight over
//! this one; a roof or a room, an opening railed round).
//!
//! Outside walls are [`THICK`], the facade on the room's own outline and
//! the inside face that far in; walls between rooms are [`PARTITION`]
//! thick, half each side of the line the rooms meet on. A room's floor
//! and ceiling are drawn right out to its outline (under its walls), so
//! doorways need no thresholds; what's solid is the same. A side that's
//! wall for some of its length and open for the rest has the wall's
//! thickness all along it: where it's open, that's the depth of the
//! opening, with the ends of the walls either side of it for its sides
//! (`Plan::widen`, `Plan::walls_of`: seen from inside, there's no gap
//! anywhere between one wall's face and the next).
//!
//! A facade that's a texture of window bays ([`Look::outside`]'s
//! `facade`, [`Look::glazing`]) has its bays laid out along each wall of
//! the building as a whole, and a window there is one of its bays, cut
//! out; any other wall has a window wherever it's put.
//!
//! From far off a building is drawn as its outside alone
//! ([`Detail::Far`]): its walls merged storey to storey and room to room
//! (a wall of windows: its frames, and the light of its rooms behind
//! them), its roofs, and what's put on it ([`Trim`]). Nothing inside,
//! nothing solid.

use std::collections::HashMap;

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::floorplan::{Floor, Indoors, Wall};
use super::lighting::{Baked, Lamp, Space};
use super::mesh::{Builder, Mat, Pane, Uv, Walls, at, mix, scale, signed_area, srgb};
use crate::build::MeshBuf;

/// What a [`Link`] joins a room to when it's a door or a window in an
/// outside wall (or a flight up onto a roof).
pub const OUTSIDE: u32 = u32::MAX;

/// The walls' thickness (outside), and the partitions'.
pub const THICK: f32 = 0.3;
pub const PARTITION: f32 = 0.15;
/// Floors' thickness.
pub const SLAB: f32 = 0.25;
/// The stairs' width, and how steep they are (rise over run).
pub const STAIR: f32 = 1.2;
pub const PITCH: f32 = 0.72;
/// Treads no higher than this (m).
const RISER: f32 = 0.19;
/// Doorways: width, height; the front door's.
pub const DOOR: (f32, f32) = (1.0, 2.2);
pub const ENTRANCE: (f32, f32) = (1.8, 2.5);
/// A window put in a wall that has none of its own: how wide, and from
/// how high to how high over the floor.
pub const WINDOW: (f32, f32, f32) = (1.4, 0.9, 2.1);
/// The railing round a stairwell.
pub const RAIL: f32 = 1.05;
/// How much of a facade's window may be behind the end of a wall inside.
const HIDDEN: f32 = 0.08;
/// A wall of glass ([`Mat::Office`], with windows that are its bays) is
/// dark glass in its texture; from near by it's glass with lit rooms
/// behind it, and paler. So where its windows are drawn and not cut (in
/// the small mipmaps of the cut texture: the game's `textures`), the glass
/// is this many times as bright as the texture has it (red, green, blue).
pub const PALER: [f32; 3] = [2.6, 2.2, 1.9];
/// From afar, what's behind a wall's windows: the light of its rooms, as
/// bright as it is whatever the sun's doing (as a lamp's drawn). (So
/// bright that a wall comes to what it does from near by: measured, the
/// same walls of two towers, in the sun and out of it, drawn both ways,
/// come to within 2 of 255 of each other.)
const FAR_ROOMS: LinearRgba = LinearRgba::rgb(0.22, 0.22, 0.215);

/// Where a facade's texture has its windows: across each bay, and up each
/// storey (as shares of them).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glazing {
    pub across: (f32, f32),
    pub up: (f32, f32),
}

/// The office texture: glass all but the mullion at its left, the spandrel
/// along its foot and a band along its top (where the floor above is).
/// (Just as `tiles/office_cut.png` has it cut out.)
pub const OFFICE_GLASS: Glazing = Glazing { across: (0.0625, 1.0), up: (0.1875, 0.90625) };
/// The flats' texture: a window in the middle of each bay (likewise).
pub const FLATS_GLASS: Glazing = Glazing { across: (0.3125, 0.6875), up: (0.34375, 0.78125) };

/// What a building's insides are done in, but for its walls' colour and
/// its floors ([`Look::plaster`], [`Look::floor`]): its walls, its
/// ceilings, a room on each storey floored otherwise (tiled: a kitchen,
/// a bathroom), if any is, and its lamps. The stairs are bare concrete,
/// their landings tiled, and lit by strips, whatever the rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Finish {
    pub walls: Mat,
    pub ceiling: Mat,
    pub wet: Option<(Mat, LinearRgba)>,
    pub lamps: Fixture,
}

/// A ceiling lamp's kind: a flat panel in a frame (offices), a pendant with
/// a shade (homes), a strip (warehouses, stairs, plant rooms).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixture {
    Panel,
    Pendant,
    Strip,
}

impl Fixture {
    /// Its light's colour, and how strong it is (the light straight below
    /// it, 1 m down, in the lightmap's units: see [`super::lighting`]).
    fn light(self) -> ([f32; 3], f32) {
        match self {
            Fixture::Panel => ([1.0, 0.97, 0.92], 2200.0),
            Fixture::Pendant => ([1.0, 0.8, 0.6], 1900.0),
            Fixture::Strip => ([0.94, 0.97, 1.0], 2000.0),
        }
    }
}

impl Finish {
    /// Plastered walls and ceilings, pendant lamps.
    pub const PLAIN: Finish = Finish { walls: Mat::Plaster, ceiling: Mat::Plaster, wet: None, lamps: Fixture::Pendant };
    /// Bare concrete, strip lights: a warehouse, a plant room.
    pub const BARE: Finish = Finish { walls: Mat::Concrete, ceiling: Mat::Concrete, wet: None, lamps: Fixture::Strip };

    /// What lines the windows and doors: plaster, unless it's all bare.
    fn lining(&self) -> Mat {
        if self.walls == Mat::Concrete { Mat::Concrete } else { Mat::Plaster }
    }
}

/// From afar, a window with glass in it and a doorway (or a window with
/// none) are drawn so: dark glass, and the dark of what's inside.
const FAR_WINDOW: LinearRgba = LinearRgba::rgb(0.03, 0.05, 0.08);
const FAR_DOORWAY: LinearRgba = LinearRgba::rgb(0.025, 0.022, 0.02);

/// The stairs' treads (concrete) and their landings' tiles.
const TREADS: (Mat, f32, f32, f32) = (Mat::Concrete, 0.66, 0.65, 0.63);
pub const LANDINGS: (Mat, f32, f32, f32) = (Mat::Ceramic, 0.8, 0.78, 0.74);

/// How rooms look, outside and in: the facade (its bays should be a storey
/// high) and where its windows are in it (none: walls of one stuff, with
/// windows wherever they're put), how far in from a wall's ends its bays
/// begin; inside, the walls' and ceilings' colour, the floors, and what
/// the walls and ceilings are; and the roof.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub outside: Walls,
    pub glazing: Option<Glazing>,
    pub margin: f32,
    pub plaster: LinearRgba,
    pub floor: (Mat, LinearRgba),
    pub finish: Finish,
    pub roof: (Mat, LinearRgba),
}

/// What a room's for, which says how it's lit and what's in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    Room,
    /// A corridor, a landing: strip lights along it.
    Hall,
    /// Stairs: its flight (if a [`Way::Flight`] goes up from it) rises
    /// from the side opposite to this one of its outline's, to this one
    /// (the side from this corner to the next).
    Stairs { head: u8 },
}

/// A room: a node of the building.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    /// Its outline in the building's frame (along the front, in from it):
    /// convex, and anticlockwise there (as [`Room::rect`] goes round),
    /// out to the middle of the walls it shares and to the facade.
    pub outline: Vec<Vec2>,
    /// From its floor up to the floor of what's over it (or the top of
    /// its roof), over the building's base.
    pub y: (f32, f32),
    pub kind: Use,
    /// Which of the building's looks it has.
    pub look: u8,
    /// Floored otherwise than its look says (a tiled room, a landing).
    pub floor: Option<(Mat, LinearRgba)>,
}

impl Room {
    /// A room over the rectangle from `u.0` to `u.1` along the front and
    /// `v.0` to `v.1` in from it. Its sides, in order: the front one, the
    /// one at `u.1`, the back one, the one at `u.0`.
    pub fn rect(u: (f32, f32), v: (f32, f32), y: (f32, f32)) -> Room {
        let outline = vec![Vec2::new(u.0, v.0), Vec2::new(u.1, v.0), Vec2::new(u.1, v.1), Vec2::new(u.0, v.1)];
        Room { outline, y, kind: Use::Room, look: 0, floor: None }
    }

    pub fn middle(&self) -> Vec2 {
        self.outline.iter().sum::<Vec2>() / self.outline.len().max(1) as f32
    }

    /// Whether `p` (in the building's frame) is in it, or within `slack`
    /// of it.
    pub fn holds(&self, p: Vec2, slack: f32) -> bool {
        within(&self.outline, p, slack)
    }
}

/// What joins two rooms, or a room and the outside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// No wall between them.
    Open,
    /// A wall no higher than a railing ([`RAIL`]).
    Rail,
    /// A doorway through the wall, so wide and so high.
    Door { w: f32, h: f32 },
    /// A window in the wall: how wide, from how high over the floor to how
    /// high, and whether there's glass in it. (In a facade of window bays,
    /// it's the bay it's in, as the texture has it.)
    Window { w: f32, sill: f32, head: f32, glass: bool },
    /// Stairs up from the first room (a [`Use::Stairs`]) to the second,
    /// or onto the roof.
    Flight,
}

/// A connection: from room `a` to room `b` (or [`OUTSIDE`]), where along
/// the wall between them (a point in the building's frame, on the wall or
/// near it: the middle of a door or a window).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    pub a: u32,
    pub b: u32,
    pub at: Vec2,
    pub way: Way,
}

/// What's put on a building that isn't rooms (a gable, an antenna, a
/// dome): drawn and solid as it was made, near and far alike.
#[derive(Clone, Default)]
pub struct Trim {
    pub meshes: Vec<(Mat, MeshBuf)>,
    pub collision: Vec<[Vec3; 3]>,
}

/// A building: where it stands (its frame's corner, the way its front
/// runs and the way in from it, both level unit vectors; the height of
/// its ground floor), whether that floor lies on the world's own ground
/// (which is then what's walked on), how its rooms look, the rooms, and
/// what joins them.
#[derive(Clone)]
pub struct Building {
    pub o: Vec2,
    pub d: Vec2,
    pub n: Vec2,
    pub base: f32,
    pub grounded: bool,
    pub looks: Vec<Look>,
    pub rooms: Vec<Room>,
    pub links: Vec<Link>,
    pub trim: Trim,
}

/// A building built, on its own ([`Building::raise`]): its meshes in full
/// (their second UVs into its own lightmap) and as seen from afar; the
/// lamps' light in it, baked; what's solid of it, its panes of glass, its
/// lamps; and its ways about, to be joined to the world's
/// ([`super::floorplan::join`]).
#[derive(Default)]
pub struct Raised {
    pub meshes: Vec<(Mat, MeshBuf)>,
    pub far: Vec<(Mat, MeshBuf)>,
    pub lightmap: Option<Baked>,
    pub collision: Vec<[Vec3; 3]>,
    pub panes: Vec<Pane>,
    pub lamps: Vec<Lamp>,
    pub indoors: Indoors,
}

impl Raised {
    /// What's solid of it, its panes of glass and its lamps put with the
    /// world's: the building as the world has it built (`building` the one
    /// it is), and its ways about.
    pub fn settle(self, building: &Building, collision: &mut Vec<[Vec3; 3]>, panes: &mut Vec<Pane>, lamps: &mut Vec<Lamp>) -> (Built, Indoors) {
        let from = (collision.len() as u32, panes.len() as u32, lamps.len() as u32);
        collision.extend(self.collision);
        panes.extend(self.panes);
        lamps.extend(self.lamps);
        let built = Built {
            meshes: self.meshes,
            far: self.far,
            lightmap: self.lightmap,
            collision: from.0..collision.len() as u32,
            panes: from.1..panes.len() as u32,
            lamps: from.2..lamps.len() as u32,
            bounds: building.bounds(),
        };
        (built, self.indoors)
    }
}

/// A building as a world has it built ([`crate::World::built`]): its
/// meshes, in full and from afar, and its lightmap, as [`Raised`] has
/// them; which of the world's solid triangles, panes of glass and lamps
/// are its own; and from where to where it reaches.
#[derive(Default)]
pub struct Built {
    pub meshes: Vec<(Mat, MeshBuf)>,
    pub far: Vec<(Mat, MeshBuf)>,
    pub lightmap: Option<Baked>,
    pub collision: std::ops::Range<u32>,
    pub panes: std::ops::Range<u32>,
    pub lamps: std::ops::Range<u32>,
    pub bounds: (Vec3, Vec3),
}

/// A building's lightmap has no more texels than this (its texels as big
/// as that takes: half a metre, in a house; more than a metre, in a
/// tower).
const TEXELS: f32 = 120_000.0;

/// Every one of `buildings` built ([`Building::raise`]), side by side
/// over the threads.
pub fn raise_all(buildings: &[Building]) -> Vec<Raised> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 16).min(buildings.len().max(1));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut done: Vec<(usize, Raised)> = crate::threads::scope(|scope| {
        let at_work: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    while let Some((k, building)) = Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).and_then(|k| Some((k, buildings.get(k)?))) {
                        done.push((k, building.raise()));
                    }
                    done
                })
            })
            .collect();
        at_work.into_iter().flat_map(|w| w.join().expect("a building built")).collect()
    });
    done.sort_by_key(|(k, _)| *k);
    done.into_iter().map(|(_, raised)| raised).collect()
}

/// How much of a building to build: all of it, or what's seen from afar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    Full,
    Far,
}

// ---------------------------------------------------------------------------
// Convex outlines

/// The part of convex `poly` where `keep` is at least 0 (it being linear).
pub(super) fn clip(poly: &[Vec2], keep: impl Fn(Vec2) -> f32) -> Vec<Vec2> {
    let mut out = Vec::new();
    for k in 0..poly.len() {
        let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
        let (ka, kb) = (keep(a), keep(b));
        if ka >= 0.0 {
            out.push(a);
        }
        if (ka >= 0.0) != (kb >= 0.0) {
            out.push(a.lerp(b, ka / (ka - kb)));
        }
    }
    out
}

fn area(poly: &[Vec2]) -> f32 {
    if poly.len() < 3 { 0.0 } else { signed_area(poly).abs() }
}

/// How far `p` is to the left of the line from `a` along `dir` (a unit
/// vector): inside an anticlockwise outline, that's in from its side.
fn left(a: Vec2, dir: Vec2, p: Vec2) -> f32 {
    dir.perp_dot(p - a)
}

/// Whether `p` is in anticlockwise convex `poly`, or within `slack` of it.
fn within(poly: &[Vec2], p: Vec2, slack: f32) -> bool {
    let n = poly.len();
    n >= 3 && (0..n).all(|k| left(poly[k], (poly[(k + 1) % n] - poly[k]).normalize_or_zero(), p) >= -slack)
}

/// Anticlockwise convex `a` less anticlockwise convex `b`, in convex
/// pieces.
fn less(a: &[Vec2], b: &[Vec2]) -> Vec<Vec<Vec2>> {
    let (mut rest, mut out) = (a.to_vec(), Vec::new());
    for k in 0..b.len() {
        let (p, dir) = (b[k], (b[(k + 1) % b.len()] - b[k]).normalize_or_zero());
        let beyond = clip(&rest, |x| -left(p, dir, x));
        if area(&beyond) > 1e-4 {
            out.push(beyond);
        }
        rest = clip(&rest, |x| left(p, dir, x));
        if rest.len() < 3 {
            break;
        }
    }
    out
}

/// `poly` with its corners on a grid of a quarter of a millimetre, and
/// none of them twice running: what's cut out of outlines comes a hair off
/// the lines it was cut along, and rooms are told to be side by side by
/// their sides being in line.
fn trued(poly: &[Vec2]) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::with_capacity(poly.len());
    for p in poly.iter().map(|p| (*p * 4096.0).round() / 4096.0) {
        if out.last().is_none_or(|last| last.distance(p) > 1e-4) {
            out.push(p);
        }
    }
    while out.len() > 1 && out[0].distance(out[out.len() - 1]) <= 1e-4 {
        out.pop();
    }
    out
}

/// Anticlockwise convex `a` less every one of `holes`.
fn less_all(a: &[Vec2], holes: &[Vec<Vec2>]) -> Vec<Vec<Vec2>> {
    let mut pieces = vec![a.to_vec()];
    for hole in holes {
        pieces = pieces.iter().flat_map(|p| less(p, hole)).collect();
    }
    pieces
}

/// The part of convex `a` in convex `b` (anticlockwise).
fn common(a: &[Vec2], b: &[Vec2]) -> Vec<Vec2> {
    let mut rest = a.to_vec();
    for k in 0..b.len() {
        let (p, dir) = (b[k], (b[(k + 1) % b.len()] - b[k]).normalize_or_zero());
        rest = clip(&rest, |x| left(p, dir, x));
        if rest.len() < 3 {
            return Vec::new();
        }
    }
    rest
}

/// Anticlockwise convex `outline` with each side moved in by as much as
/// `by` says for it.
fn inset(outline: &[Vec2], by: &[f32]) -> Vec<Vec2> {
    let n = outline.len();
    let mut poly = outline.to_vec();
    for k in 0..n {
        let (p, dir) = (outline[k], (outline[(k + 1) % n] - outline[k]).normalize_or_zero());
        poly = clip(&poly, |x| left(p, dir, x) - by[k]);
    }
    if area(&poly) < 1e-4 { Vec::new() } else { poly }
}

/// The points about `points`, as an anticlockwise convex outline.
fn hull(points: &[Vec2]) -> Vec<Vec2> {
    // (To a quarter of a millimetre: points meant to be in line are, and
    // sort so.)
    let mut pts: Vec<Vec2> = points.iter().map(|p| (*p * 4096.0).round() / 4096.0).collect();
    pts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    pts.dedup_by(|a, b| a.distance(*b) < 1e-4);
    if pts.len() < 3 {
        return pts;
    }
    let turn = |o: Vec2, a: Vec2, b: Vec2| (a - o).perp_dot(b - o);
    let mut out: Vec<Vec2> = Vec::new();
    for pass in 0..2 {
        let start = out.len();
        let order: Vec<Vec2> = if pass == 0 { pts.clone() } else { pts.iter().rev().copied().collect() };
        for p in order {
            while out.len() >= start + 2 && turn(out[out.len() - 2], out[out.len() - 1], p) <= 1e-6 {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
    }
    out
}

// ---------------------------------------------------------------------------
// What's worked out of the rooms before anything's built

/// What's across a stretch of a room's side: from where to where along it
/// and up it, and which room (or [`OUTSIDE`]) and which of its sides.
#[derive(Clone, Copy, Debug)]
struct Face {
    t: (f32, f32),
    y: (f32, f32),
    to: u32,
    side: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gap {
    Open,
    Rail,
    Door,
    Window,
}

/// An opening in a room's side: from where to where along it and up it,
/// through to what, and what it is; a window's glass, if it has any, from
/// where to where along (in a facade of bays, the whole of the bay's
/// window, though the end of a wall inside hides some of it, and though
/// some of it may be the next room's, where they're open to each other);
/// and whether it ends at either end (or goes on into the next room's).
#[derive(Clone, Copy, Debug)]
struct Hole {
    t: (f32, f32),
    y: (f32, f32),
    to: u32,
    gap: Gap,
    glass: Option<(f32, f32)>,
    ends: (bool, bool),
}

/// Where two rooms are open to each other: the two of them, each with
/// which of its sides; where along the first's side the second's begins
/// (running the other way); from where to where along the first's side
/// they're side by side, and from where to where the opening is; and from
/// what height to what.
struct Opened {
    at: [(usize, usize); 2],
    from: f32,
    face: (f32, f32),
    t: (f32, f32),
    y: (f32, f32),
}

/// As near as makes no difference, along a wall (m).
const NEAR: f32 = 1e-3;

/// One side of a room's outline: where it starts, the way it runs, the
/// way out through it, how long it is; how far in the wall's inside face
/// is; from where to where along it the room's clear of the walls at its
/// ends; what's across it, and the openings in it.
#[derive(Clone, Debug)]
struct Side {
    a: Vec2,
    dir: Vec2,
    out: Vec2,
    len: f32,
    inset: f32,
    clear: Option<(f32, f32)>,
    faces: Vec<Face>,
    holes: Vec<Hole>,
}

/// One wall of the building's outside as a whole (every stretch of
/// outside wall on one line, facing one way, of one look): from where to
/// where along it, and so how its bays are laid out.
#[derive(Clone, Copy, Debug)]
struct Plane {
    bay: f32,
    bays: usize,
    /// Where the first bay begins, along the line (as far along `dir` as
    /// a point is: its dot with it).
    first: f32,
}

type PlaneKey = (u8, i32, i32, i32);

/// Everything worked out of a building's rooms and links.
struct Plan<'a> {
    b: &'a Building,
    sides: Vec<Vec<Side>>,
    /// Each room's floor clear of its walls.
    clear: Vec<Vec<Vec2>>,
    /// Which rooms have a flight up from them, and which no floor (the
    /// flight below comes up through them).
    flight: Vec<bool>,
    floorless: Vec<bool>,
    planes: HashMap<PlaneKey, Plane>,
    /// Each look's rooms' reach up and down (its facade is shaded from its
    /// foot to its top).
    reach: Vec<(f32, f32)>,
    /// The links between each two rooms (the lower-numbered first; the
    /// outside is the highest), the rooms each is open to, and the rooms
    /// by the level they stand on and by the level their tops are at.
    joins: HashMap<(u32, u32), Vec<Link>>,
    open: Vec<Vec<u32>>,
    standing: HashMap<i32, Vec<u32>>,
    topped: HashMap<i32, Vec<u32>>,
}

/// A level (a height over the base), to look rooms up by.
fn level(y: f32) -> i32 {
    (y * 20.0).round() as i32
}

fn plane_key(look: u8, side: &Side) -> PlaneKey {
    let q = |x: f32| (x * 512.0).round() as i32;
    (look, q(side.out.x), q(side.out.y), (side.a.dot(side.out) * 64.0).round() as i32)
}

impl Building {
    /// The point `q` of its frame at height `y` over its base, in the
    /// world.
    pub fn p(&self, q: Vec2, y: f32) -> Vec3 {
        at(self.o + self.d * q.x + self.n * q.y, self.base + y)
    }

    /// `v` of its frame, as a level vector in the world.
    pub fn dir(&self, v: Vec2) -> Vec3 {
        at(self.d * v.x + self.n * v.y, 0.0)
    }

    /// Where the world's `p` is in its frame, and how high over its base.
    pub fn local(&self, p: Vec3) -> (Vec2, f32) {
        let q = Vec2::new(p.x, p.z) - self.o;
        (Vec2::new(q.dot(self.d), q.dot(self.n)), p.y - self.base)
    }

    /// `q` of its frame across the world.
    fn flat(&self, q: Vec2) -> Vec2 {
        self.o + self.d * q.x + self.n * q.y
    }

    /// How many rooms it has (not counting halls and stairs), and flights
    /// of stairs.
    pub fn census(&self) -> (usize, usize) {
        (self.rooms.iter().filter(|r| r.kind == Use::Room).count(), self.links.iter().filter(|l| l.way == Way::Flight).count())
    }

    /// From where to where it reaches in the world, trim and all.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for r in &self.rooms {
            for q in &r.outline {
                for y in [r.y.0 - SLAB, r.y.1 + RAIL] {
                    let p = self.p(*q, y);
                    (lo, hi) = (lo.min(p), hi.max(p));
                }
            }
        }
        for p in self.trim.meshes.iter().flat_map(|(_, m)| m.positions.iter()) {
            let p = Vec3::from_array(*p);
            (lo, hi) = (lo.min(p), hi.max(p));
        }
        if lo.x > hi.x { (Vec3::ZERO, Vec3::ZERO) } else { (lo, hi) }
    }

    /// Another building's rooms, links, looks and trim taken into this
    /// one (its frame must run the same ways: a tier on a tower, a room
    /// on a roof, a wing).
    pub fn absorb(&mut self, other: Building) {
        let shift = {
            let q = other.o - self.o;
            Vec2::new(q.dot(self.d), q.dot(self.n))
        };
        // (Its frame's own ways, in this one's: the same, or turned by
        // quarter turns.)
        let (du, dv) = (Vec2::new(other.d.dot(self.d), other.d.dot(self.n)), Vec2::new(other.n.dot(self.d), other.n.dot(self.n)));
        let to = |q: Vec2| shift + du * q.x + dv * q.y;
        let lift = other.base - self.base;
        let (rooms, looks) = (self.rooms.len() as u32, self.looks.len() as u8);
        // (Turned over, an outline goes round the other way.)
        let flipped = du.perp_dot(dv) < 0.0;
        for mut r in other.rooms {
            r.outline = r.outline.iter().map(|q| to(*q)).collect();
            if flipped {
                let n = r.outline.len();
                r.outline.reverse();
                if let Use::Stairs { head } = &mut r.kind {
                    // (The side from corner k to the next is now from
                    // corner n-2-k.)
                    *head = ((2 * n - 2 - *head as usize) % n) as u8;
                }
            }
            r.y = (r.y.0 + lift, r.y.1 + lift);
            r.look += looks;
            self.rooms.push(r);
        }
        self.looks.extend(other.looks);
        let room = |k: u32| if k == OUTSIDE { OUTSIDE } else { k + rooms };
        self.links.extend(other.links.into_iter().map(|l| Link { a: room(l.a), b: room(l.b), at: to(l.at), way: l.way }));
        self.trim.meshes.extend(other.trim.meshes);
        self.trim.collision.extend(other.trim.collision);
        if lift < -1e-3 {
            // (Its ground floor's the lower: this one's base goes down to it.)
            self.rebase(other.base, other.grounded);
        }
    }

    /// Its base moved to `base` (its rooms staying where they are in the
    /// world), lying on the ground there or not.
    fn rebase(&mut self, base: f32, grounded: bool) {
        let lift = self.base - base;
        for r in &mut self.rooms {
            r.y = (r.y.0 + lift, r.y.1 + lift);
        }
        (self.base, self.grounded) = (base, grounded);
    }

    fn plan(&self) -> Plan<'_> {
        let rooms = &self.rooms;
        let n = rooms.len();
        // Each room's sides, and what's across each: the rooms beside it
        // (at heights that overlap), the outside over the rest.
        let bounds: Vec<(Vec2, Vec2)> = rooms.iter().map(|r| r.outline.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)))).collect();
        let mut sides: Vec<Vec<Side>> = rooms
            .iter()
            .map(|r| {
                let m = r.outline.len();
                (0..m)
                    .map(|k| {
                        let (a, c) = (r.outline[k], r.outline[(k + 1) % m]);
                        let dir = (c - a).normalize_or_zero();
                        Side { a, dir, out: Vec2::new(dir.y, -dir.x), len: a.distance(c), inset: 0.0, clear: None, faces: Vec::new(), holes: Vec::new() }
                    })
                    .collect()
            })
            .collect();
        // (Each with those that begin no lower than it and under its top:
        // from the lowest up, the rest are seen to be over it at once.)
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|a, b| rooms[*a].y.0.total_cmp(&rooms[*b].y.0));
        let mut beside: Vec<(usize, usize)> = Vec::new();
        for (i, &r) in order.iter().enumerate() {
            for &q in order[i + 1..].iter().take_while(|q| rooms[**q].y.0 < rooms[r].y.1 - 1e-3) {
                beside.extend([(r, q), (q, r)]);
            }
        }
        {
            for (r, q) in beside {
                let (y0, y1) = (rooms[r].y.0.max(rooms[q].y.0), rooms[r].y.1.min(rooms[q].y.1));
                let apart = bounds[r].0.cmpgt(bounds[q].1 + 0.01).any() || bounds[q].0.cmpgt(bounds[r].1 + 0.01).any();
                if y1 - y0 < 1e-3 || apart {
                    continue;
                }
                for k in 0..sides[r].len() {
                    for j in 0..sides[q].len() {
                        let (s, o) = (&sides[r][k], &sides[q][j]);
                        if s.dir.dot(o.dir) > -0.9999 || (o.a - s.a).dot(s.out).abs() > 3e-3 {
                            continue;
                        }
                        // (The other's side runs the other way along this one.)
                        let from = (o.a - s.a).dot(s.dir);
                        let (t0, t1) = ((from - o.len).max(0.0), from.min(s.len));
                        if t1 - t0 > 1e-3 {
                            sides[r][k].faces.push(Face { t: (t0, t1), y: (y0, y1), to: q as u32, side: j as u8 });
                        }
                    }
                }
            }
        }
        for (r, room) in rooms.iter().enumerate() {
            for side in &mut sides[r] {
                let mut cuts: Vec<f32> = vec![0.0, side.len];
                cuts.extend(side.faces.iter().flat_map(|f| [f.t.0, f.t.1]));
                cuts.sort_by(f32::total_cmp);
                cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
                let mut open: Vec<Face> = Vec::new();
                for w in cuts.windows(2) {
                    let mid = (w[0] + w[1]) * 0.5;
                    let mut over: Vec<(f32, f32)> = side.faces.iter().filter(|f| f.t.0 < mid && mid < f.t.1).map(|f| f.y).collect();
                    over.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let mut y = room.y.0;
                    for (lo, hi) in over.into_iter().chain([(room.y.1, room.y.1)]) {
                        if lo - y > 1e-3 {
                            // (Joined to the stretch before it, if that's
                            // as high.)
                            match open.iter_mut().find(|f| (f.t.1 - w[0]).abs() < 1e-4 && (f.y.0 - y).abs() < 1e-4 && (f.y.1 - lo).abs() < 1e-4) {
                                Some(f) => f.t.1 = w[1],
                                None => open.push(Face { t: (w[0], w[1]), y: (y, lo), to: OUTSIDE, side: 0 }),
                            }
                        }
                        y = y.max(hi);
                    }
                }
                side.faces.extend(open);
            }
        }
        let mut joins: HashMap<(u32, u32), Vec<Link>> = HashMap::new();
        let mut open: Vec<Vec<u32>> = vec![Vec::new(); n];
        for l in &self.links {
            joins.entry((l.a.min(l.b), l.a.max(l.b))).or_default().push(*l);
            if l.way == Way::Open && (l.a as usize) < n && (l.b as usize) < n {
                open[l.a as usize].push(l.b);
                open[l.b as usize].push(l.a);
            }
        }
        // How thick each side's wall is on the room's own side of it, and
        // so the room's floor clear of its walls.
        for (r, sides) in sides.iter_mut().enumerate() {
            for side in sides {
                let walled = |f: &Face| !open[r].contains(&f.to);
                side.inset = if side.faces.iter().any(|f| f.to == OUTSIDE) {
                    THICK
                } else if side.faces.iter().any(walled) {
                    PARTITION * 0.5
                } else {
                    0.0
                };
            }
        }
        let clear: Vec<Vec<Vec2>> = (0..n).map(|r| inset(&rooms[r].outline, &sides[r].iter().map(|s| s.inset).collect::<Vec<_>>())).collect();
        for r in 0..n {
            for side in &mut sides[r] {
                // (The clear floor's side that lies along this one.)
                let on = |p: Vec2| (left(side.a, side.dir, p) - side.inset).abs() < 1e-3;
                let m = clear[r].len();
                side.clear = (0..m).map(|k| (clear[r][k], clear[r][(k + 1) % m])).filter(|(p, q)| on(*p) && on(*q) && p.distance(*q) > 1e-3).map(|(p, q)| {
                    let (tp, tq) = ((p - side.a).dot(side.dir), (q - side.a).dot(side.dir));
                    (tp.min(tq), tp.max(tq))
                }).reduce(|whole: (f32, f32), more| (whole.0.min(more.0), whole.1.max(more.1)));
            }
        }
        // Stairs: a flight goes up from a room of stairs with a flight
        // link; the room of stairs over it has no floor.
        let flight: Vec<bool> = (0..n).map(|r| matches!(rooms[r].kind, Use::Stairs { .. }) && rooms[r].outline.len() == 4 && self.links.iter().any(|l| l.a == r as u32 && l.way == Way::Flight)).collect();
        let (mut standing, mut topped): (HashMap<i32, Vec<u32>>, HashMap<i32, Vec<u32>>) = (HashMap::new(), HashMap::new());
        for (r, room) in rooms.iter().enumerate() {
            standing.entry(level(room.y.0)).or_default().push(r as u32);
            topped.entry(level(room.y.1)).or_default().push(r as u32);
        }
        let floorless: Vec<bool> = (0..n)
            .map(|r| {
                let under = topped.get(&level(rooms[r].y.0)).map_or(&[][..], |v| v.as_slice());
                matches!(rooms[r].kind, Use::Stairs { .. })
                    && under.iter().map(|q| *q as usize).any(|q| flight[q] && rooms[q].middle().distance(rooms[r].middle()) < 0.05 && area(&common(&rooms[q].outline, &rooms[r].outline)) > 0.9 * area(&rooms[r].outline))
            })
            .collect();
        // The outside walls as wholes, for their bays.
        let mut reach = vec![(f32::MAX, f32::MIN); self.looks.len()];
        for r in rooms {
            if let Some(span) = reach.get_mut(r.look as usize) {
                *span = (span.0.min(r.y.0), span.1.max(r.y.1));
            }
        }
        let mut spans: HashMap<PlaneKey, (f32, f32)> = HashMap::new();
        for (r, room) in rooms.iter().enumerate() {
            for side in &sides[r] {
                let along = side.a.dot(side.dir);
                for f in side.faces.iter().filter(|f| f.to == OUTSIDE) {
                    let span = spans.entry(plane_key(room.look, side)).or_insert((f32::MAX, f32::MIN));
                    *span = (span.0.min(along + f.t.0), span.1.max(along + f.t.1));
                }
            }
        }
        let planes = spans
            .into_iter()
            .map(|(key, s)| {
                let look = self.looks.get(key.0 as usize);
                let margin = look.map_or(0.0, |l| l.margin).min((s.1 - s.0) * 0.25);
                let len = (s.1 - s.0 - 2.0 * margin).max(0.1);
                let want = look.and_then(|l| l.outside.facade).map_or(len, |f| f.0);
                let bays = (len / want).round().max(1.0);
                (key, Plane { bay: len / bays, bays: bays as usize, first: s.0 + margin })
            })
            .collect();
        let mut plan = Plan { b: self, sides, clear, flight, floorless, planes, reach, joins, open, standing, topped };
        plan.pierce();
        plan
    }
}

impl Plan<'_> {
    fn look(&self, r: usize) -> &Look {
        let looks = &self.b.looks;
        &looks[(self.b.rooms[r].look as usize).min(looks.len() - 1)]
    }

    /// From where a room's walls go up, and to where: from its floor (or,
    /// with no floor, from under where one would be) to its ceiling (or,
    /// with a flight going up through a roof or into a room, to the top).
    fn walls(&self, r: usize) -> (f32, f32) {
        let room = &self.b.rooms[r];
        let through = self.flight[r] && !self.over(r).any(|q| self.floorless[q]);
        (if self.floorless[r] { room.y.0 - SLAB } else { room.y.0 }, if through { room.y.1 } else { room.y.1 - SLAB })
    }

    /// The rooms standing on the level `r`'s top is at, over any of it.
    fn over(&self, r: usize) -> impl Iterator<Item = usize> + '_ {
        let (rooms, top) = (&self.b.rooms, self.b.rooms[r].y.1);
        let there = self.standing.get(&level(top)).map_or(&[][..], |v| v.as_slice());
        there.iter().map(|q| *q as usize).filter(move |q| (rooms[*q].y.0 - top).abs() < 1e-3 && area(&common(&rooms[r].outline, &rooms[*q].outline)) > 1e-3)
    }

    /// The rooms whose tops are at the level `r` stands on, under any of
    /// it.
    fn under(&self, r: usize) -> impl Iterator<Item = usize> + '_ {
        let (rooms, foot) = (&self.b.rooms, self.b.rooms[r].y.0);
        let there = self.topped.get(&level(foot)).map_or(&[][..], |v| v.as_slice());
        there.iter().map(|q| *q as usize).filter(move |q| (rooms[*q].y.1 - foot).abs() < 1e-3 && area(&common(&rooms[r].outline, &rooms[*q].outline)) > 1e-3)
    }

    /// The links between rooms `r` and `q` (either may be [`OUTSIDE`]).
    fn between(&self, r: u32, q: u32) -> &[Link] {
        self.joins.get(&(r.min(q), r.max(q))).map_or(&[], |v| v.as_slice())
    }

    /// How wide the openings between rooms open to each other are
    /// (`opened`: each as wide as both rooms' floors are clear of their
    /// walls, to begin with). A room's floor is clear only so far in from
    /// each of its sides as the wall along that side is thick; but where
    /// a side's open to the next room right up to a corner, there's no
    /// wall along it there for the side round the corner to end at, and
    /// that one's opening goes on to the corner too. And where a room's
    /// open both ways round a corner as far as its floor goes, to rooms
    /// with no wall of their own there, both openings go on to the
    /// corner: no post is left standing in it.
    fn widen(&self, opened: &mut [Opened]) {
        // (Which openings are in each side of each room: which of them,
        // and as which of its two rooms.)
        let mut on: HashMap<(usize, usize), Vec<(usize, usize)>> = HashMap::new();
        for (i, o) in opened.iter().enumerate() {
            for (w, at) in o.at.iter().enumerate() {
                on.entry(*at).or_default().push((i, w));
            }
        }
        let sides = &self.sides;
        // An opening's ends along the side of the room it's in as `w`.
        let ends = |o: &Opened, w: usize| if w == 0 { o.t } else { (o.from - o.t.1, o.from - o.t.0) };
        let faced = |o: &Opened, w: usize| if w == 0 { o.face } else { (o.from - o.face.1, o.from - o.face.0) };
        // Whether an opening in side `k` of room `x` goes right up to
        // that side's start (`e` 0) or its end.
        let reaches = |opened: &[Opened], x: usize, k: usize, e: usize| {
            let there = |(i, w): &(usize, usize)| {
                let t = ends(&opened[*i], *w);
                if e == 0 { t.0 <= NEAR } else { t.1 >= sides[x][k].len - NEAR }
            };
            on.get(&(x, k)).is_some_and(|v| v.iter().any(there))
        };
        // How far along its side `k` room `x` is clear to, towards that
        // side's start (`e` 0) or its end. (`joined`: the corners where
        // two openings meet, each by its room and the side that starts
        // there.)
        let limit = |opened: &[Opened], joined: &[(usize, usize)], x: usize, k: usize, e: usize| {
            let (side, m) = (&sides[x][k], sides[x].len());
            let clear = side.clear.unwrap_or((0.0, side.len));
            match e {
                0 if joined.contains(&(x, k)) || reaches(opened, x, (k + m - 1) % m, 1) => 0.0,
                0 => clear.0,
                _ if joined.contains(&(x, (k + 1) % m)) || reaches(opened, x, (k + 1) % m, 0) => side.len,
                _ => clear.1,
            }
        };
        let mut joined: Vec<(usize, usize)> = Vec::new();
        for _ in 0..8 {
            let mut changed = false;
            for i in 0..opened.len() {
                let o = &opened[i];
                let [(r, k), (q, j)] = o.at;
                let from = o.face.0.max(limit(opened, &joined, r, k, 0)).max(o.from - limit(opened, &joined, q, j, 1));
                let to = o.face.1.min(limit(opened, &joined, r, k, 1)).min(o.from - limit(opened, &joined, q, j, 0));
                if from < o.t.0 - 1e-5 || to > o.t.1 + 1e-5 {
                    let wider = (from.min(o.t.0), to.max(o.t.1));
                    opened[i].t = wider;
                    changed = true;
                }
            }
            // The corners with a wall's thickness along both sides, an
            // opening in each up to where the floor ends, and the rooms
            // beyond clear right up to the corner, with no wall of their
            // own along there.
            for x in 0..sides.len() {
                let m = sides[x].len();
                for k in 0..m {
                    if joined.contains(&(x, k)) {
                        continue;
                    }
                    let before = (k + m - 1) % m;
                    let (Some(clear), Some(last)) = (sides[x][k].clear, sides[x][before].clear) else { continue };
                    if sides[x][k].inset < NEAR || sides[x][before].inset < NEAR {
                        continue;
                    }
                    // (An opening in side `k` at its end `e` that the room
                    // beyond it lets go on to the corner.)
                    let free = |k: usize, e: usize, clear: f32| {
                        let len = sides[x][k].len;
                        on.get(&(x, k)).into_iter().flatten().any(|(i, w)| {
                            let (o, (other, theirs)) = (&opened[*i], opened[*i].at[1 - *w]);
                            let (t, face) = (ends(o, *w), faced(o, *w));
                            let beyond = o.from - limit(opened, &joined, other, theirs, 1 - e);
                            sides[other][theirs].inset < NEAR && if e == 0 { t.0 <= clear + NEAR && face.0 <= NEAR && beyond <= NEAR } else { t.1 >= clear - NEAR && face.1 >= len - NEAR && beyond >= len - NEAR }
                        })
                    };
                    if free(k, 0, clear.0) && free(before, 1, last.1) {
                        joined.push((x, k));
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// The openings in every side, from the links: between two rooms,
    /// the same opening in each one's side; in an outside wall, in the
    /// side nearest the link.
    fn pierce(&mut self) {
        let b = self.b;
        let n = b.rooms.len();
        let mut found: HashMap<(usize, usize), Vec<Hole>> = HashMap::new();
        let mut opened: Vec<Opened> = Vec::new();
        for r in 0..n {
            for (k, side) in self.sides[r].iter().enumerate() {
                let Some(clear) = side.clear else { continue };
                for f in side.faces.iter().filter(|f| f.to != OUTSIDE && (f.to as usize) > r) {
                    let q = f.to as usize;
                    let other = &self.sides[q][f.side as usize];
                    let Some(theirs) = other.clear else { continue };
                    // (Their side's clear stretch, along this one.)
                    let from = (other.a - side.a).dot(side.dir);
                    let span = (f.t.0.max(clear.0).max(from - theirs.1), f.t.1.min(clear.1).min(from - theirs.0));
                    let (floor, top) = (b.rooms[r].y.0.max(b.rooms[q].y.0), b.rooms[r].y.1.min(b.rooms[q].y.1) - SLAB);
                    if span.1 - span.0 < 0.3 || top - floor < 0.5 {
                        continue;
                    }
                    let mut holes: Vec<Hole> = Vec::new();
                    let links = self.between(r as u32, q as u32);
                    if links.iter().any(|l| l.way == Way::Open) {
                        // (How wide: with the rest of them, below.)
                        opened.push(Opened { at: [(r, k), (q, f.side as usize)], from, face: f.t, t: span, y: (floor, top) });
                        continue;
                    }
                    if links.iter().any(|l| l.way == Way::Rail) {
                        holes.push(Hole { t: span, y: ((floor + RAIL).min(top), top), to: f.to, gap: Gap::Rail, glass: None, ends: (true, true) });
                    }
                    for l in links {
                        let mid = (l.at - side.a).dot(side.dir);
                        let (w, y, gap, glass) = match l.way {
                            Way::Door { w, h } => (w, (floor, (floor + h).min(top)), Gap::Door, false),
                            Way::Window { w, sill, head, glass } => (w, (floor + sill, (floor + head).min(top)), Gap::Window, glass),
                            _ => continue,
                        };
                        let w = w.min(span.1 - span.0);
                        let mid = mid.max(span.0 + w * 0.5).min((span.1 - w * 0.5).max(span.0 + w * 0.5));
                        let t = (mid - w * 0.5, mid + w * 0.5);
                        let clash = holes.iter().any(|h| h.t.0 < t.1 + 0.05 && t.0 < h.t.1 + 0.05 && h.y.0 < y.1 && y.0 < h.y.1);
                        if w >= 0.4 && y.1 - y.0 > 0.2 && !clash {
                            holes.push(Hole { t, y, to: f.to, gap, glass: glass.then_some(t), ends: (true, true) });
                        }
                    }
                    for h in holes {
                        found.entry((r, k)).or_default().push(h);
                        let back = |t: (f32, f32)| (from - t.1, from - t.0);
                        found.entry((q, f.side as usize)).or_default().push(Hole { t: back(h.t), to: r as u32, glass: None, ..h });
                    }
                }
            }
        }
        // Rooms open to each other: open as far as each has floor.
        self.widen(&mut opened);
        for o in &opened {
            let [(r, k), (q, j)] = o.at;
            let hole = |t: (f32, f32), to: usize| Hole { t, y: o.y, to: to as u32, gap: Gap::Open, glass: None, ends: (true, true) };
            found.entry((r, k)).or_default().push(hole(o.t, q));
            found.entry((q, j)).or_default().push(hole((o.from - o.t.1, o.from - o.t.0), r));
        }
        // Doors and windows in outside walls: doors first (a window by a
        // door, in a facade of bays, gives way to it).
        let outside = |door: bool| b.links.iter().filter(move |l| (l.a == OUTSIDE) != (l.b == OUTSIDE) && matches!(l.way, Way::Door { .. }) == door && matches!(l.way, Way::Door { .. } | Way::Window { .. }));
        for l in outside(true).chain(outside(false)) {
            let r = if l.a == OUTSIDE { l.b } else { l.a } as usize;
            if r >= n {
                continue;
            }
            // The side it's on: the nearest with an outside stretch there.
            let nearest = self.sides[r]
                .iter()
                .enumerate()
                .filter_map(|(k, side)| {
                    let (t, off) = ((l.at - side.a).dot(side.dir), (l.at - side.a).dot(side.out).abs());
                    let face = side.faces.iter().find(|f| f.to == OUTSIDE && f.t.0 <= t && t <= f.t.1 && f.y.0 <= b.rooms[r].y.0 + 1e-3)?;
                    (off < 0.6).then_some((k, *face, off))
                })
                .min_by(|x, y| x.2.total_cmp(&y.2));
            let Some((k, face, _)) = nearest else { continue };
            let side = &self.sides[r][k];
            let Some(clear) = side.clear else { continue };
            let span = (face.t.0.max(clear.0), face.t.1.min(clear.1));
            let (floor, top) = (b.rooms[r].y.0, b.rooms[r].y.1 - SLAB);
            let mid = (l.at - side.a).dot(side.dir);
            let look = self.look(r);
            let mine = found.get(&(r, k)).map_or(&[][..], |v| v.as_slice());
            let hole = match (l.way, look.glazing, look.outside.facade) {
                (Way::Window { .. }, Some(g), Some((_, storey))) => {
                    // The bay it's in, as the texture has it; not by a door.
                    let key = plane_key(b.rooms[r].look, side);
                    let Some(plane) = self.planes.get(&key) else { continue };
                    let along = side.a.dot(side.dir);
                    let bay = ((along + mid - plane.first) / plane.bay).floor();
                    if bay < 0.0 || bay >= plane.bays as f32 {
                        continue;
                    }
                    let foot = self.reach[b.rooms[r].look as usize].0;
                    let row = ((floor + storey * 0.5 - foot) / storey).floor();
                    // (Along the wall as a whole.)
                    let glass = (plane.first + (bay + g.across.0) * plane.bay, plane.first + (bay + g.across.1) * plane.bay);
                    let y = (foot + (row + g.up.0) * storey, foot + (row + g.up.1) * storey);
                    // What's seen of it from this room, and from those it's
                    // open to along the same wall (a landing and the stairs
                    // beside it): each has its part of the opening.
                    let beside = self.open[r].iter().map(|q| *q as usize).filter(|q| (b.rooms[*q].y.0 - floor).abs() < 1e-3 && b.rooms[*q].look == b.rooms[r].look);
                    let mut parts: Vec<(usize, usize, (f32, f32), f32)> = Vec::new();
                    for q in [r].into_iter().chain(beside) {
                        for (j, wall) in self.sides[q].iter().enumerate().filter(|(_, wall)| plane_key(b.rooms[q].look, wall) == key) {
                            let (Some(clear), from) = (wall.clear, wall.a.dot(wall.dir)) else { continue };
                            for f in wall.faces.iter().filter(|f| f.to == OUTSIDE && f.y.0 <= floor + 1e-3) {
                                let seen = ((glass.0 - from).max(f.t.0).max(clear.0), (glass.1 - from).min(f.t.1).min(clear.1));
                                if seen.1 - seen.0 > 0.02 {
                                    parts.push((q, j, seen, from));
                                }
                            }
                        }
                    }
                    let seen: f32 = parts.iter().map(|p| p.2.1 - p.2.0).sum();
                    let t = (glass.0 - along, glass.1 - along);
                    let by_door = mine.iter().any(|h| h.gap == Gap::Door && h.t.0 - 0.2 < t.1 && t.0 < h.t.1 + 0.2 && h.y.0 < y.1 && y.0 < h.y.1);
                    let fits = seen >= glass.1 - glass.0 - HIDDEN && y.0 >= floor && y.1 <= top + 1e-3 && glass.1 - glass.0 > 0.3 && y.1 - y.0 > 0.3;
                    if !fits || by_door {
                        continue;
                    }
                    for (k, &(q, j, seen, from)) in parts.iter().enumerate() {
                        // (Where one part ends another begins: no end there.)
                        let meets = |at: f32| parts.iter().any(|o| (o.0, o.1) != (q, j) && ((o.2.0 + o.3 - at).abs() < 0.02 || (o.2.1 + o.3 - at).abs() < 0.02));
                        let ends = (!meets(seen.0 + from), !meets(seen.1 + from));
                        found.entry((q, j)).or_default().push(Hole { t: seen, y, to: OUTSIDE, gap: Gap::Window, glass: (k == 0).then_some((glass.0 - from, glass.1 - from)), ends });
                    }
                    continue;
                }
                (Way::Window { w, sill, head, glass }, ..) => {
                    let w = w.min(span.1 - span.0 - 0.1);
                    let mid = mid.clamp(span.0 + 0.05 + w * 0.5, (span.1 - 0.05 - w * 0.5).max(span.0 + 0.05 + w * 0.5));
                    let t = (mid - w * 0.5, mid + w * 0.5);
                    Hole { t, y: (floor + sill, (floor + head).min(top)), to: OUTSIDE, gap: Gap::Window, glass: glass.then_some(t), ends: (true, true) }
                }
                (Way::Door { w, h }, ..) => {
                    let w = w.min(span.1 - span.0 - 0.1);
                    let mid = mid.clamp(span.0 + 0.05 + w * 0.5, (span.1 - 0.05 - w * 0.5).max(span.0 + 0.05 + w * 0.5));
                    Hole { t: (mid - w * 0.5, mid + w * 0.5), y: (floor, (floor + h).min(top)), to: OUTSIDE, gap: Gap::Door, glass: None, ends: (true, true) }
                }
                _ => continue,
            };
            let clash = mine.iter().any(|h| h.t.0 < hole.t.1 + 0.05 && hole.t.0 < h.t.1 + 0.05 && h.y.0 < hole.y.1 && hole.y.0 < h.y.1);
            if hole.t.1 - hole.t.0 >= 0.3 && hole.y.1 - hole.y.0 > 0.2 && !clash {
                found.entry((r, k)).or_default().push(hole);
            }
        }
        // (In the same order every time.)
        let mut found: Vec<_> = found.into_iter().collect();
        found.sort_by_key(|(at, _)| *at);
        for ((r, k), mut holes) in found {
            // (Where a side's open to one room and then to the next, as
            // high, neither opening ends there.)
            for i in 0..holes.len() {
                for j in 0..holes.len() {
                    let (h, next) = (holes[i], holes[j]);
                    if h.gap == Gap::Open && next.gap == Gap::Open && (h.t.1 - next.t.0).abs() < NEAR && (h.y.0 - next.y.0).abs() < NEAR && (h.y.1 - next.y.1).abs() < NEAR {
                        (holes[i].ends.1, holes[j].ends.0) = (false, false);
                    }
                }
            }
            self.sides[r][k].holes.extend(holes);
        }
    }
}

/// From somewhere to somewhere, along a wall or up it; and a rectangle
/// on a wall: from, to along it, and from, to up it.
type Span = (f32, f32);
type Rect = (f32, f32, f32, f32);

/// The upright rectangle from `t.0` to `t.1` along and `y.0` to `y.1` up,
/// less `holes` in it (likewise), as rectangles: in bands between the
/// holes' tops and bottoms, the stretches between them.
fn pierced(t: (f32, f32), y: (f32, f32), holes: &[(f32, f32, f32, f32)], mut quad: impl FnMut((f32, f32), (f32, f32))) {
    if t.1 - t.0 < 1e-3 || y.1 - y.0 < 1e-3 {
        return;
    }
    let mut ys = vec![y.0, y.1];
    for h in holes.iter().filter(|h| h.0 < t.1 && h.1 > t.0) {
        ys.extend([h.2.clamp(y.0, y.1), h.3.clamp(y.0, y.1)]);
    }
    ys.sort_by(f32::total_cmp);
    ys.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    // (Bands with the same stretches, one over another, are one.)
    let mut bands: Vec<(Span, Vec<Span>)> = Vec::new();
    for w in ys.windows(2) {
        let mid = (w[0] + w[1]) * 0.5;
        let mut cut: Vec<(f32, f32)> = holes.iter().filter(|h| h.2 < mid && mid < h.3 && h.0 < t.1 && h.1 > t.0).map(|h| (h.0.max(t.0), h.1.min(t.1))).collect();
        cut.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut solid = Vec::new();
        let mut from = t.0;
        for (h0, h1) in cut {
            if h0 - from > 1e-3 {
                solid.push((from, h0));
            }
            from = from.max(h1);
        }
        if t.1 - from > 1e-3 {
            solid.push((from, t.1));
        }
        match bands.last_mut() {
            Some((span, last)) if *last == solid => span.1 = w[1],
            _ => bands.push(((w[0], w[1]), solid)),
        }
    }
    for (span, solid) in bands {
        for stretch in solid {
            quad(stretch, span);
        }
    }
}

/// Upright rectangles of one wall joined up into as few as they come to
/// simply: side by side where they're as high, then one over another
/// where they're as wide. (None is lost for another's sake: two are one
/// only where they meet or overlap, however nearly alike they are
/// otherwise.)
fn joined(mut rects: Vec<Rect>) -> Vec<Rect> {
    // (Sorted by the millimetre: what's a hair apart is taken for the
    // same, and comes together.)
    let mm = |x: f32| (x * 1024.0).round() as i64;
    let alike = |a: f32, b: f32| (a - b).abs() < 2e-3;
    rects.sort_by_key(|r| (mm(r.2), mm(r.3), mm(r.0)));
    let mut rows: Vec<Rect> = Vec::new();
    for rect in rects {
        match rows.last_mut() {
            Some(last) if alike(last.2, rect.2) && alike(last.3, rect.3) && rect.0 >= last.0 - 2e-3 && rect.0 <= last.1 + 2e-3 => last.1 = last.1.max(rect.1),
            _ => rows.push(rect),
        }
    }
    rows.sort_by_key(|r| (mm(r.0), mm(r.1), mm(r.2)));
    let mut whole: Vec<Rect> = Vec::new();
    for rect in rows {
        match whole.last_mut() {
            Some(last) if alike(last.0, rect.0) && alike(last.1, rect.1) && rect.2 >= last.2 - 2e-3 && rect.2 <= last.3 + 2e-3 => last.3 = last.3.max(rect.3),
            _ => whole.push(rect),
        }
    }
    whole
}

/// A lamp of `fixture` hanging from the ceiling at `ceiling` over `at`
/// (across), its long side along `along`, lighting `space`: its fitting
/// drawn (what's lit up of it in [`Mat::Lamp`]) and its light put up (see
/// [`super::lighting`]).
fn hang(b: &mut Builder, at: Vec2, ceiling: f32, along: Vec2, fixture: Fixture, space: u32) {
    b.lights.fitting = true;
    let d = Vec3::new(along.x, 0.0, along.y).normalize_or(Vec3::X);
    let n = Vec3::Y.cross(d);
    let frame = srgb(0.8, 0.8, 0.78);
    let (glow, half) = match fixture {
        Fixture::Panel => {
            b.obox(Mat::Plain, Vec3::new(at.x, ceiling - 0.02, at.y), d * 0.63, Vec3::Y * 0.02, n * 0.33, frame, false);
            (ceiling - 0.041, (0.6, 0.3))
        }
        Fixture::Strip => {
            b.obox(Mat::Plain, Vec3::new(at.x, ceiling - 0.03, at.y), d * 0.72, Vec3::Y * 0.03, n * 0.08, frame, false);
            (ceiling - 0.061, (0.7, 0.05))
        }
        Fixture::Pendant => {
            let low = ceiling - 0.6;
            b.beam(Mat::Plain, Vec3::new(at.x, ceiling, at.y), Vec3::new(at.x, low + 0.2, at.y), 0.008, srgb(0.15, 0.15, 0.15), false);
            b.obox(Mat::Plain, Vec3::new(at.x, low + 0.1, at.y), d * 0.18, Vec3::Y * 0.1, n * 0.18, srgb(0.55, 0.42, 0.3), false);
            (low - 0.001, (0.15, 0.15))
        }
    };
    let c = Vec3::new(at.x, glow, at.y);
    let lit = [c - d * half.0 - n * half.1, c + d * half.0 - n * half.1, c + d * half.0 + n * half.1, c - d * half.0 + n * half.1];
    let (color, power) = fixture.light();
    b.poly(Mat::Lamp, &lit, Vec3::NEG_Y, LinearRgba::rgb(color[0], color[1], color[2]), Uv::World, false);
    b.lights.lamp(Lamp { at: c - Vec3::Y * 0.05, color, power, space });
    b.lights.fitting = false;
}

/// A strip light on a wall: its middle at `at` on the wall's face, along
/// `along` (level), facing `out` into the room, lighting `space`.
fn mount(b: &mut Builder, at: Vec3, along: Vec3, out: Vec3, space: u32) {
    b.lights.fitting = true;
    b.obox(Mat::Plain, at + out * 0.03, along * 0.5, Vec3::Y * 0.05, out * 0.03, srgb(0.8, 0.8, 0.78), false);
    let c = at + out * 0.061;
    let lit = [c - along * 0.46 - Vec3::Y * 0.03, c + along * 0.46 - Vec3::Y * 0.03, c + along * 0.46 + Vec3::Y * 0.03, c - along * 0.46 + Vec3::Y * 0.03];
    let (color, power) = Fixture::Strip.light();
    b.poly(Mat::Lamp, &lit, out, LinearRgba::rgb(color[0], color[1], color[2]), Uv::World, false);
    b.lights.lamp(Lamp { at: c + out * 0.1, color, power, space });
    b.lights.fitting = false;
}

impl Building {
    /// Built on its own: in full, its light baked; and as seen from afar.
    pub fn raise(&self) -> Raised {
        let mut b = Builder::default();
        self.build(&mut b, Detail::Full);
        let lightmap = super::lighting::bake_within(&mut b, TEXELS, 1);
        let mut far = Builder::default();
        self.build(&mut far, Detail::Far);
        let meshes = |bufs: [MeshBuf; super::mesh::MAT_COUNT]| -> Vec<(Mat, MeshBuf)> { Mat::ALL.into_iter().zip(bufs).filter(|(_, buf)| !buf.indices.is_empty()).collect() };
        Raised { meshes: meshes(b.bufs), far: meshes(far.bufs), lightmap, collision: b.collision, panes: b.panes, lamps: b.lights.lamps, indoors: b.indoors }
    }

    /// Built into `b`: in full, its meshes, what's solid of it, its
    /// panes of glass, its lamps and the spaces they light, and its ways
    /// about (into `b`'s own, to be joined to the world's:
    /// [`super::floorplan::merge`]); from afar, its outside's meshes
    /// alone.
    pub fn build(&self, b: &mut Builder, detail: Detail) {
        if self.looks.is_empty() || self.d.length_squared() < 0.5 || self.n.length_squared() < 0.5 {
            return;
        }
        let plan = self.plan();
        match detail {
            Detail::Full => {
                let mut ways = Ways::default();
                for r in 0..self.rooms.len() {
                    plan.walls_of(b, r);
                    plan.floors_of(b, r, true);
                    plan.stairs_of(b, r, &mut ways);
                    plan.lamps_of(b, r);
                }
                plan.ways(b, ways);
            }
            Detail::Far => {
                plan.shell(b);
                for r in 0..self.rooms.len() {
                    plan.floors_of(b, r, false);
                }
            }
        }
        for (mat, buf) in &self.trim.meshes {
            append(b, *mat, buf);
        }
        if detail == Detail::Full {
            b.collision.extend(&self.trim.collision);
        }
    }
}

/// `buf` added to `b`'s mesh of `mat`, as faces drawn (three corners
/// each).
fn append(b: &mut Builder, mat: Mat, buf: &MeshBuf) {
    let into = &mut b.bufs[mat as usize];
    let base = into.positions.len() as u32;
    into.positions.extend(&buf.positions);
    into.normals.extend(&buf.normals);
    into.uvs.extend(&buf.uvs);
    into.colors.extend(&buf.colors);
    into.indices.extend(buf.indices.iter().map(|i| base + i));
}

/// What the stairs leave for the ways about: each flight's foot and head
/// (where a walker steps on and off, in the building's frame, and how
/// high), and the points on the flight between; the rails put up round
/// the openings flights come up through (across the world, and from how
/// high), and those openings (in the building's frame, and how high).
/// Where a flight's stepped onto or off: in the building's frame, and how
/// high.
type Step = (Vec2, f32);

#[derive(Default)]
struct Ways {
    flights: Vec<(Step, Step, [Vec3; 2])>,
    rails: Vec<Wall>,
    wells: Vec<(Vec<Vec2>, f32)>,
}

impl Plan<'_> {
    /// A point of side `side`: `t` along it, `into` in from it, at `y`.
    fn on(&self, side: &Side, t: f32, into: f32, y: f32) -> Vec3 {
        self.b.p(side.a + side.dir * t - side.out * into, y)
    }

    /// Room `r`'s walls: inside, each side's face with its openings and
    /// their linings, the glass in its windows; outside, the facade (of a
    /// room too thin to have any floor between its walls, too).
    fn walls_of(&self, b: &mut Builder, r: usize) {
        let (room, look) = (&self.b.rooms[r], self.look(r));
        let stairs = matches!(room.kind, Use::Stairs { .. });
        let (mat, color) = if stairs { (Mat::Concrete, scale(look.plaster, 0.9)) } else { (look.finish.walls, look.plaster) };
        let (lining, lined) = (look.finish.lining(), scale(look.plaster, 0.9));
        let (foot, top) = self.walls(r);
        let sides = &self.sides[r];
        for (k, side) in sides.iter().enumerate() {
            let (along, out) = (self.b.dir(side.dir), self.b.dir(side.out));
            if let Some(clear) = side.clear {
                let holes: Vec<(f32, f32, f32, f32)> = side.holes.iter().map(|h| (h.t.0, h.t.1, h.y.0, h.y.1)).collect();
                // (A side with no wall at all has a face only over and
                // under its opening, if anywhere.)
                pierced(clear, (foot, top), &holes, |t, y| {
                    let pts = [self.on(side, t.0, side.inset, y.0), self.on(side, t.1, side.inset, y.0), self.on(side, t.1, side.inset, y.1), self.on(side, t.0, side.inset, y.1)];
                    b.poly(mat, &pts, -out, color, Uv::World, true);
                });
                for h in &side.holes {
                    // Its lining, through to the middle of the wall (or to
                    // the facade); a rail's top.
                    if side.inset > 1e-4 {
                        let p = |t: f32, y: f32, into: f32| self.on(side, t, into, y);
                        let line = |b: &mut Builder, (t0, y0): (f32, f32), (t1, y1): (f32, f32), want: Vec3| {
                            b.poly(lining, &[p(t0, y0, side.inset), p(t1, y1, side.inset), p(t1, y1, 0.0), p(t0, y0, 0.0)], want, lined, Uv::World, true);
                        };
                        let ended = h.gap == Gap::Window || h.gap == Gap::Door;
                        for (e, t, ends, facing) in [(0, h.t.0, h.ends.0, along), (1, h.t.1, h.ends.1, -along)] {
                            if !ends {
                                continue;
                            }
                            if ended || if e == 0 { t > clear.0 + NEAR } else { t < clear.1 - NEAR } {
                                match e {
                                    0 => line(b, (t, h.y.0), (t, h.y.1), facing),
                                    _ => line(b, (t, h.y.1), (t, h.y.0), facing),
                                }
                                continue;
                            }
                            // An opening that begins where the floor does:
                            // the wall round the corner's face ends short
                            // of the room's edge by as much as this side's
                            // wall is thick, and goes on over that, through
                            // the opening. Or, with no wall round the
                            // corner (the room's open that way too, and so
                            // this opening goes right to the corner), the
                            // end of whatever wall the room beyond that
                            // has along here: as far in as that room isn't
                            // open to this one.
                            let round = &sides[if e == 0 { (k + sides.len() - 1) % sides.len() } else { (k + 1) % sides.len() }];
                            let (corner, lean) = (if e == 0 { 0.0 } else { side.len }, -round.dir.dot(side.out));
                            let slope = if lean.abs() > 0.2 { round.dir.dot(side.dir) / lean } else { 0.0 };
                            // (But for where that wall has a window
                            // right up to its end here: one of a facade's
                            // bays, that goes on in the next room. It's
                            // looked through from both.)
                            let mut gaps: Vec<Rect> = Vec::new();
                            let (inner, outer) = if (t - corner).abs() > NEAR {
                                let goes_on = |o: &&Hole| o.gap == Gap::Window && round.clear.is_some_and(|c| if e == 0 { o.t.1 >= c.1 - NEAR } else { o.t.0 <= c.0 + NEAR });
                                gaps.extend(round.holes.iter().filter(goes_on).map(|o| (0.0, 1.0, o.y.0, o.y.1)));
                                ((t, side.inset), (t - side.inset * slope, 0.0))
                            } else {
                                let covers = |o: &&Hole| o.gap == Gap::Open && o.y.0 <= h.y.0 + NEAR && o.y.1 >= h.y.1 - NEAR;
                                let open_from = round.holes.iter().filter(covers).map(|o| if e == 0 { round.len - o.t.1 } else { o.t.0 }).fold(f32::MAX, f32::min);
                                let wide = side.inset.min(open_from);
                                if wide < NEAR {
                                    continue;
                                }
                                ((corner + wide * slope, wide), (corner, 0.0))
                            };
                            pierced((0.0, 1.0), h.y, &gaps, |_, y| {
                                let pts = [p(inner.0, y.0, inner.1), p(outer.0, y.0, outer.1), p(outer.0, y.1, outer.1), p(inner.0, y.1, inner.1)];
                                b.poly(mat, &pts, facing, color, Uv::World, true);
                            });
                        }
                        if h.y.0 > room.y.0 + 1e-3 {
                            line(b, (h.t.0, h.y.0), (h.t.1, h.y.0), Vec3::Y);
                        }
                        if h.y.1 < top - 1e-3 {
                            line(b, (h.t.1, h.y.1), (h.t.0, h.y.1), -Vec3::Y);
                        }
                    }
                    // The glass: in an outside wall, a little way in from
                    // the facade; between rooms, in the middle of the wall
                    // (put in by the first of the two).
                    if let Some(glass) = h.glass
                        && (h.to == OUTSIDE || (h.to as usize) > r)
                    {
                        let into = if h.to == OUTSIDE { THICK * 0.4 } else { 0.0 };
                        let centre = self.on(side, (glass.0 + glass.1) * 0.5, into, (h.y.0 + h.y.1) * 0.5);
                        b.pane(centre, along * ((glass.1 - glass.0) * 0.5), Vec3::Y * ((h.y.1 - h.y.0) * 0.5), out);
                    }
                }
            }
            for f in side.faces.iter().filter(|f| f.to == OUTSIDE) {
                self.facade(b, r, side, f);
            }
        }
    }

    /// How a look's facade is shaded at height `y` (over the base): from
    /// its foot's shade up to its own colour at its top.
    fn shade(&self, look: u8, y: f32) -> LinearRgba {
        let (l, (foot, top)) = (&self.b.looks[look as usize], self.reach[look as usize]);
        mix(scale(l.outside.color, l.outside.foot), l.outside.color, ((y - foot) / (top - foot).max(1e-3)).clamp(0.0, 1.0))
    }

    /// The facade's texture laid over a wall of the outside as a whole.
    fn facade_uv(&self, look: u8, side: &Side, plane: &Plane) -> Uv {
        match self.b.looks[look as usize].outside.facade {
            Some((_, storey)) => {
                let origin = self.b.p(side.a + side.dir * (plane.first - side.a.dot(side.dir)), self.reach[look as usize].0);
                Uv::facade(origin, self.b.dir(side.dir), plane.bay, storey)
            }
            None => Uv::World,
        }
    }

    /// The facade over the outside stretch `f` of room `r`'s side `side`.
    /// With a facade of window bays: storey by storey, runs of bays with
    /// windows (cut out, solid only round them) and without (walled
    /// over); its doors are gaps in it. Else, a wall with its doors and
    /// windows gaps in it.
    fn facade(&self, b: &mut Builder, r: usize, side: &Side, f: &Face) {
        let (room, look) = (&self.b.rooms[r], self.look(r));
        let out = self.b.dir(side.out);
        let Some(plane) = self.planes.get(&plane_key(room.look, side)) else { return };
        let uv = self.facade_uv(room.look, side, plane);
        // (A window's glass, as much of it as is this stretch's: all of
        // it, but what's another room's, or behind the end of a wall.)
        let holes = |gap: Gap| -> Vec<(f32, f32, f32, f32)> {
            let all = side.holes.iter().filter(|h| h.to == OUTSIDE && h.gap == gap);
            all.map(|h| (h.glass.map_or(h.t.0, |g| g.0.max(f.t.0).min(h.t.0)), h.glass.map_or(h.t.1, |g| g.1.min(f.t.1).max(h.t.1)), h.y.0, h.y.1)).filter(|h| h.1 > f.t.0 && h.0 < f.t.1).collect()
        };
        let (doors, windows) = (holes(Gap::Door), holes(Gap::Window));
        let face = |b: &mut Builder, mat: Mat, t: (f32, f32), y: (f32, f32), gaps: &[(f32, f32, f32, f32)], solid: bool| {
            pierced(t, y, gaps, |t, y| {
                let pts = [self.on(side, t.0, 0.0, y.0), self.on(side, t.1, 0.0, y.0), self.on(side, t.1, 0.0, y.1), self.on(side, t.0, 0.0, y.1)];
                let colors = [y.0, y.0, y.1, y.1].map(|y| self.shade(room.look, y));
                b.poly_colors(mat, &pts, out, &colors, uv, solid);
            });
        };
        let (Some(_), Some((_, storey))) = (look.glazing, look.outside.facade) else {
            let gaps: Vec<_> = doors.iter().chain(&windows).copied().collect();
            face(b, look.outside.mat, f.t, f.y, &gaps, true);
            return;
        };
        // Along it, where each bay begins (in the side's own measure), and
        // up it, each storey of the facade's.
        let along = side.a.dot(side.dir);
        let foot = self.reach[room.look as usize].0;
        let rows = (((f.y.0 - foot) / storey + 1e-3).floor() as i32, ((f.y.1 - foot) / storey - 1e-3).floor() as i32);
        for row in rows.0..=rows.1 {
            let y = ((foot + row as f32 * storey).max(f.y.0), (foot + (row + 1) as f32 * storey).min(f.y.1));
            let lit = |t: (f32, f32)| windows.iter().any(|w| w.0 < t.1 - 1e-3 && w.1 > t.0 + 1e-3 && w.2 >= y.0 - 1e-3 && w.3 <= y.1 + 1e-3);
            // (The stretches: before the bays, each bay, after them; those
            // alike, one after another, drawn as one.)
            let mut edges: Vec<f32> = vec![f.t.0];
            edges.extend((0..=plane.bays).map(|j| plane.first + j as f32 * plane.bay - along).filter(|t| *t > f.t.0 + 1e-3 && *t < f.t.1 - 1e-3));
            edges.push(f.t.1);
            let mut runs: Vec<((f32, f32), bool)> = Vec::new();
            for w in edges.windows(2) {
                let cut = lit((w[0], w[1]));
                match runs.last_mut() {
                    Some((t, last)) if *last == cut => t.1 = w[1],
                    _ => runs.push(((w[0], w[1]), cut)),
                }
            }
            for (t, cut) in runs {
                match cut {
                    true => {
                        face(b, look.outside.mat.cut(), t, y, &doors, false);
                        let gaps: Vec<_> = doors.iter().chain(&windows).copied().filter(|h| h.0 < t.1 - 1e-4 && h.1 > t.0 + 1e-4 && h.2 < y.1 - 1e-4 && h.3 > y.0 + 1e-4).collect();
                        b.collide_around(self.on(side, 0.0, 0.0, 0.0), self.b.dir(side.dir), t, y, &gaps, out);
                    }
                    false => face(b, look.outside.mat.blank(), t, y, &doors, true),
                }
            }
        }
    }

    /// The building's outside as seen from afar: each wall of it as a
    /// whole, its stretches joined up where they're as high (a facade of
    /// windows: with them cut out as from near by, and the light of the
    /// rooms behind); its doors, and the windows of a wall whose texture
    /// has none, dark on it.
    fn shell(&self, b: &mut Builder) {
        // (Each by a room and a side of it that's part of it; and the
        // openings to be drawn on it: whether each is glazed.)
        type Wall = (usize, usize, Vec<Rect>, Vec<(Rect, bool)>);
        let mut walls: HashMap<PlaneKey, Wall> = HashMap::new();
        for (r, room) in self.b.rooms.iter().enumerate() {
            let bays = self.look(r).glazing.is_some() && self.look(r).outside.facade.is_some();
            for (k, side) in self.sides[r].iter().enumerate() {
                let along = side.a.dot(side.dir);
                if !side.faces.iter().any(|f| f.to == OUTSIDE) {
                    continue;
                }
                let wall = walls.entry(plane_key(room.look, side)).or_insert((r, k, Vec::new(), Vec::new()));
                wall.2.extend(side.faces.iter().filter(|f| f.to == OUTSIDE).map(|f| (along + f.t.0, along + f.t.1, f.y.0, f.y.1)));
                let drawn = side.holes.iter().filter(|h| h.to == OUTSIDE && (h.gap == Gap::Door || (h.gap == Gap::Window && !bays)));
                wall.3.extend(drawn.map(|h| ((along + h.t.0, along + h.t.1, h.y.0, h.y.1), h.glass.is_some())));
            }
        }
        let mut walls: Vec<_> = walls.into_iter().collect();
        walls.sort_by_key(|(key, _)| *key);
        for (key, (r, k, rects, openings)) in walls {
            let (side, look) = (&self.sides[r][k], self.b.rooms[r].look);
            let Some(plane) = self.planes.get(&key) else { continue };
            let whole = joined(rects);
            let (uv, out, along) = (self.facade_uv(look, side, plane), self.b.dir(side.out), side.a.dot(side.dir));
            let mat = self.b.looks[look as usize].outside.mat;
            // (A wall of windows: its frames, the windows cut out of them
            // as from near by, and behind them what's seen of the rooms
            // from afar: their light.)
            let glazed = self.b.looks[look as usize].glazing.is_some() && mat.cut() != mat;

            let corners = |(s0, s1, y0, y1): Rect| [self.on(side, s0 - along, 0.0, y0), self.on(side, s1 - along, 0.0, y0), self.on(side, s1 - along, 0.0, y1), self.on(side, s0 - along, 0.0, y1)];
            let holes: Vec<Rect> = openings.iter().map(|(rect, _)| *rect).collect();
            for (s0, s1, y0, y1) in whole {
                pierced((s0, s1), (y0, y1), &holes, |t, y| {
                    let colors = [y.0, y.0, y.1, y.1].map(|y| self.shade(look, y));
                    b.poly_colors(if glazed { mat.cut() } else { mat }, &corners((t.0, t.1, y.0, y.1)), out, &colors, uv, false);
                });
                if glazed {
                    let behind = [self.on(side, s0 - along, THICK, y0), self.on(side, s1 - along, THICK, y0), self.on(side, s1 - along, THICK, y1), self.on(side, s0 - along, THICK, y1)];
                    b.poly(Mat::Lamp, &behind, out, FAR_ROOMS, Uv::World, false);
                }
            }
            for (rect, glazed) in openings {
                b.poly(Mat::Plain, &corners(rect), out, if glazed { FAR_WINDOW } else { FAR_DOORWAY }, Uv::World, false);
            }
        }
    }

    /// The openings in room `r`'s floor: where flights come up through
    /// it from the stairs below.
    fn wells(&self, r: usize) -> Vec<Vec<Vec2>> {
        self.under(r).filter(|q| self.flight[*q]).map(|q| self.clear[q].clone()).filter(|c| c.len() >= 3).collect()
    }

    /// Room `r`'s floor, its ceiling, the roof over it where nothing
    /// stands on it, and its underside where nothing's under it. (From
    /// afar, `inside` or not: the roof and the underside alone, with no
    /// openings in them.)
    fn floors_of(&self, b: &mut Builder, r: usize, inside: bool) {
        let (room, look, bd) = (&self.b.rooms[r], self.look(r), self.b);
        let flat = |b: &mut Builder, poly: &[Vec2], y: f32, want: Vec3, (mat, color): (Mat, LinearRgba), solid: bool| {
            let pts: Vec<Vec3> = poly.iter().map(|q| bd.p(*q, y)).collect();
            b.poly(mat, &pts, want, color, Uv::World, solid);
        };
        let on_ground = bd.grounded && room.y.0.abs() < 0.05;
        if inside && !self.floorless[r] {
            // (On the ground, it's the ground that's walked on; and with
            // nothing under it, it may lie on the ground: clear of it.)
            let lift = if on_ground || self.under(r).next().is_none() { 0.02 } else { 0.005 };
            for piece in less_all(&room.outline, &self.wells(r)) {
                flat(b, &piece, room.y.0 + lift, Vec3::Y, room.floor.unwrap_or(look.floor), false);
                if !on_ground {
                    let pts: Vec<Vec3> = piece.iter().map(|q| bd.p(*q, room.y.0)).collect();
                    b.collide(&pts, Vec3::Y);
                }
            }
        }
        if inside && !self.flight[r] {
            flat(b, &room.outline, room.y.1 - SLAB, Vec3::NEG_Y, (look.finish.ceiling, scale(look.plaster, 0.95)), true);
        }
        // The roof: what of it nothing stands on (and no flight comes up
        // through).
        let mut over: Vec<Vec<Vec2>> = self.over(r).map(|q| bd.rooms[q].outline.clone()).collect();
        if inside && self.flight[r] && self.clear[r].len() >= 3 {
            over.push(self.clear[r].clone());
        }
        for piece in less_all(&room.outline, &over) {
            flat(b, &piece, room.y.1, Vec3::Y, look.roof, inside);
        }
        if !on_ground {
            let under: Vec<Vec<Vec2>> = self.under(r).map(|q| bd.rooms[q].outline.clone()).collect();
            for piece in less_all(&room.outline, &under) {
                flat(b, &piece, room.y.0 - if self.floorless[r] { SLAB } else { 0.0 }, Vec3::NEG_Y, (look.roof.0, scale(look.roof.1, 0.6)), inside);
            }
        }
    }

    /// Room `r`'s flight of stairs, if it has one: treads and risers to be
    /// seen (and their sides), a ramp to walk on; and where it comes up
    /// through a roof, or into a room that isn't stairs, rails round the
    /// opening on all sides but the one it's stepped off at.
    fn stairs_of(&self, b: &mut Builder, r: usize, ways: &mut Ways) {
        let (room, bd) = (&self.b.rooms[r], self.b);
        let Use::Stairs { head } = room.kind else { return };
        if !self.flight[r] {
            return;
        }
        let (head, foot) = (&self.sides[r][head as usize % 4], &self.sides[r][(head as usize + 2) % 4]);
        let (Some(across), Some(_)) = (foot.clear, head.clear) else { return };
        // From the foot's left corner (looking up the flight): across it,
        // and up it.
        let rise = -foot.out;
        let run = (head.a - foot.a).dot(rise) - foot.inset - head.inset;
        let (wide, high) = (across.1 - across.0, room.y.1 - room.y.0);
        if run < 0.5 || wide < 0.4 || high < 0.3 {
            return;
        }
        let origin = foot.a + foot.dir * across.1 + rise * foot.inset;
        let left_way = -foot.dir;
        let p = |x: f32, y: f32, z: f32| bd.p(origin + left_way * x + rise * z, room.y.0 + y);
        let (up, side) = (bd.dir(rise), bd.dir(left_way));
        let steps = (high / RISER).ceil() as usize;
        let (concrete, tread) = (TREADS.0, srgb(TREADS.1, TREADS.2, TREADS.3));
        for j in 0..steps {
            let (f0, f1) = (j as f32 / steps as f32, (j + 1) as f32 / steps as f32);
            let (za, zb) = (run * f0, run * f1);
            // (Each tread's middle on the slope walked up.)
            let level = |j: f32| high * ((j + 0.5) / steps as f32).clamp(0.0, 1.0);
            let (ya, yb) = (if j == 0 { 0.0 } else { level(j as f32 - 1.0) }, level(j as f32));
            b.poly(concrete, &[p(0.0, yb, za), p(wide, yb, za), p(wide, yb, zb), p(0.0, yb, zb)], Vec3::Y, tread, Uv::World, false);
            b.poly(concrete, &[p(0.0, ya, za), p(wide, ya, za), p(wide, yb, za), p(0.0, yb, za)], -up, scale(tread, 0.8), Uv::World, false);
            // Its sides, down to the underside (seen through the windows
            // beside them), a hair in from the walls either side.
            let under = |z: f32| (high * z / run - 0.3).max(0.0);
            for (x, out) in [(0.01, -side), (wide - 0.01, side)] {
                b.poly(concrete, &[p(x, yb, za), p(x, yb, zb), p(x, under(zb), zb), p(x, under(za), za)], out, scale(tread, 0.7), Uv::World, false);
            }
        }
        let ramp = [p(0.0, 0.0, 0.0), p(wide, 0.0, 0.0), p(wide, high, run), p(0.0, high, run)];
        b.collide(&ramp, Vec3::Y);
        // Its underside, a little under the treads' noses; and its end
        // under the last of them, from that up to the floor it comes up to
        // (seen from behind it on the storey it goes up from).
        b.poly(concrete, &ramp.map(|q| q - Vec3::Y * 0.3), Vec3::NEG_Y, scale(tread, 0.95), Uv::World, true);
        b.poly(concrete, &[p(0.0, high - 0.3, run), p(wide, high - 0.3, run), p(wide, high, run), p(0.0, high, run)], up, scale(tread, 0.8), Uv::World, false);
        let mid = (across.0 + across.1) * 0.5;
        let (step_on, step_off) = (foot.a + foot.dir * mid + rise * (foot.inset - 0.6), foot.a + foot.dir * mid + rise * (foot.inset + run + 0.6));
        let on_flight = |z: f32, y: f32| bd.p(foot.a + foot.dir * mid + rise * (foot.inset + z), room.y.0 + y);
        ways.flights.push(((step_on, room.y.0), (step_off, room.y.1), [on_flight(0.05, 0.0), on_flight(run - 0.05, high)]));
        // Where it comes up through a roof, or a room's floor: railed
        // round.
        if self.over(r).any(|q| self.floorless[q]) {
            return;
        }
        let look = self.look(r);
        let rail = (Mat::Plain, scale(look.roof.1, 0.85));
        let well = &self.clear[r];
        ways.wells.push((well.clone(), room.y.1));
        for k in 0..well.len() {
            let (a, c) = (well[k], well[(k + 1) % well.len()]);
            let Some(along) = (c - a).try_normalize() else { continue };
            let out = Vec2::new(along.y, -along.x);
            // (Not across its head.)
            if out.dot(rise) > 0.7 {
                continue;
            }
            let (a, c) = (a - along * PARTITION + out * (PARTITION * 0.5), c + along * PARTITION + out * (PARTITION * 0.5));
            let centre = bd.p((a + c) * 0.5, room.y.1 + RAIL * 0.5);
            b.obox(rail.0, centre, bd.dir(c - a) * 0.5, Vec3::Y * (RAIL * 0.5), bd.dir(out) * (PARTITION * 0.5), rail.1, true);
            ways.rails.push(Wall { a: bd.flat(a), b: bd.flat(c), y: (bd.base + room.y.1, bd.base + room.y.1 + RAIL), gaps: Vec::new() });
        }
    }

    /// Room `r`'s lamps, and the space they light (the room, out to the
    /// middle of its walls): about one each 20 m² in a room, strips every
    /// few metres along a hall, a strip on the wall by a flight.
    fn lamps_of(&self, b: &mut Builder, r: usize) {
        let (room, look, bd) = (&self.b.rooms[r], self.look(r), self.b);
        let clear = &self.clear[r];
        if clear.len() < 3 {
            return;
        }
        let (foot, _) = self.walls(r);
        let outline: Vec<Vec2> = room.outline.iter().map(|q| bd.flat(*q)).collect();
        let space = b.lights.space(Space { outline, y: (bd.base + foot, bd.base + room.y.1), d: bd.d });
        let ceiling = bd.base + room.y.1 - SLAB;
        let (lo, hi) = clear.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let (w, d) = (hi.x - lo.x, hi.y - lo.y);
        let square = clear.len() == 4 && (area(clear) - w * d).abs() < 0.01 * w * d;
        match room.kind {
            Use::Stairs { head } => {
                if !self.flight[r] {
                    return;
                }
                // On the thicker of the walls beside the flight, a third
                // of the way up it, over head height.
                let (head, foot) = (&self.sides[r][head as usize % 4], &self.sides[r][(head as usize + 2) % 4]);
                let rise = -foot.out;
                let Some(wall) = self.sides[r].iter().filter(|s| s.dir.dot(rise).abs() > 0.9 && s.inset > 1e-3 && s.holes.is_empty()).max_by(|p, q| p.inset.total_cmp(&q.inset)) else { return };
                let Some(clear) = wall.clear else { return };
                let run = (head.a - foot.a).dot(rise);
                // (A third of the way up the flight, along this wall.)
                let third = (foot.a + rise * (run * 0.35) - wall.a).dot(wall.dir).clamp(clear.0 + 0.6, (clear.1 - 0.6).max(clear.0 + 0.6));
                let high = (room.y.0 + (room.y.1 - room.y.0) * 0.35 + 2.1).min(room.y.1 - 0.2);
                mount(b, self.on(wall, third, wall.inset, high), bd.dir(wall.dir), -bd.dir(wall.out), space);
            }
            Use::Hall if square => {
                let (long, n) = (w.max(d), (w.max(d) / 5.0).round().max(1.0) as usize);
                for j in 0..n {
                    let f = (j as f32 + 0.5) / n as f32;
                    let q = if w >= d { Vec2::new(lo.x + long * f, (lo.y + hi.y) * 0.5) } else { Vec2::new((lo.x + hi.x) * 0.5, lo.y + long * f) };
                    hang(b, bd.flat(q), ceiling, if w >= d { bd.d } else { bd.n }, Fixture::Strip, space);
                }
            }
            _ if square => {
                // (Clear of the walls by a little more.)
                let (lo, hi) = (lo + PARTITION * 0.5, hi - PARTITION * 0.5);
                let (w, d) = (hi.x - lo.x, hi.y - lo.y);
                if w < 0.5 || d < 0.5 {
                    return;
                }
                let n = (w * d / 20.0).round().max(1.0);
                let nx = (n * w / d).sqrt().round().clamp(1.0, n);
                let nz = (n / nx).ceil();
                let fixture = if room.kind == Use::Hall { Fixture::Strip } else { look.finish.lamps };
                for i in 0..nx as usize {
                    for j in 0..nz as usize {
                        let q = Vec2::new(lo.x + w * (i as f32 + 0.5) / nx, lo.y + d * (j as f32 + 0.5) / nz);
                        hang(b, bd.flat(q), ceiling, if w >= d { bd.d } else { bd.n }, fixture, space);
                    }
                }
            }
            _ => {
                // Any other shape: about its middle, towards its corners.
                let middle = clear.iter().sum::<Vec2>() / clear.len() as f32;
                let n = ((area(clear) / 20.0).round() as usize).clamp(1, clear.len());
                let fixture = if room.kind == Use::Hall { Fixture::Strip } else { look.finish.lamps };
                for j in 0..n {
                    let corner = clear[j * clear.len() / n];
                    let q = if n == 1 { middle } else { middle.lerp(corner, 0.55) };
                    hang(b, bd.flat(q), ceiling, bd.flat(corner - middle) - bd.flat(Vec2::ZERO), fixture, space);
                }
            }
        }
    }

    /// The building's ways about (see [`super::floorplan`]): the floor of
    /// each room, or of each lot of rooms open to one another (a corridor
    /// and the landings off it: one floor, with what stands between them
    /// to be gone round), laid with nodes; a way through each doorway from
    /// one to the next, up each flight, out of each door in an outside
    /// wall; and the roofs that are walked on, to be laid when all's built.
    fn ways(&self, b: &mut Builder, ways: Ways) {
        let bd = self.b;
        let n = bd.rooms.len();
        let stairs = |r: usize| matches!(bd.rooms[r].kind, Use::Stairs { .. });
        // Which rooms are open to which: each lot by its first room; and
        // the floor between two of them, through the wall's thickness.
        let mut lot: Vec<usize> = (0..n).collect();
        let mut between: Vec<(usize, Vec<Vec2>)> = Vec::new();
        for r in 0..n {
            for side in self.sides[r].iter().filter(|_| !stairs(r) && self.clear[r].len() >= 3) {
                for h in side.holes.iter().filter(|h| h.gap == Gap::Open && h.to != OUTSIDE && (h.to as usize) > r && !stairs(h.to as usize)) {
                    let q = h.to as usize;
                    if self.clear[q].len() < 3 || (bd.rooms[q].y.0 - bd.rooms[r].y.0).abs() > 0.05 {
                        continue;
                    }
                    let (from, to) = (lot[r].min(lot[q]), lot[r].max(lot[q]));
                    lot.iter_mut().filter(|l| **l == to).for_each(|l| *l = from);
                    let theirs = self.sides[q].iter().find(|s| s.dir.dot(side.dir) < -0.999 && (s.a - side.a).dot(side.out).abs() < 3e-3).map_or(0.0, |s| s.inset);
                    if side.inset + theirs > 1e-3 {
                        let at = |t: f32, out: f32| side.a + side.dir * t + side.out * out;
                        between.push((r, vec![at(h.t.0, -side.inset), at(h.t.0, theirs), at(h.t.1, theirs), at(h.t.1, -side.inset)]));
                    }
                }
            }
        }
        // What each lot's floor wants: a node inside each doorway, and at
        // the foot or the head of each flight stepped onto or off in it
        // (none nearer another than a step).
        let mut wanted: Vec<Vec<Vec2>> = vec![Vec::new(); n];
        let want = |wanted: &mut Vec<Vec<Vec2>>, r: usize, q: Vec2| {
            if !wanted[lot[r]].iter().any(|p| p.distance(q) < 0.3) {
                wanted[lot[r]].push(q);
            }
        };
        let room_at = |q: Vec2, y: f32| (0..n).find(|r| !stairs(*r) && (bd.rooms[*r].y.0 - y).abs() < 0.05 && within(&self.clear[*r], q, -0.05));
        // (Each doorway once: from the first of its two rooms. Where it
        // is in each: a little way in from the wall's face.)
        let mut through: Vec<(usize, Vec2, usize, Vec2, f32)> = Vec::new();
        let mut doors: Vec<(usize, Vec2, Vec3, f32)> = Vec::new();
        for r in (0..n).filter(|r| !stairs(*r)) {
            for side in &self.sides[r] {
                for h in side.holes.iter().filter(|h| h.gap == Gap::Door || h.gap == Gap::Open) {
                    let (mid, wide) = ((h.t.0 + h.t.1) * 0.5, h.t.1 - h.t.0);
                    let inside = side.a + side.dir * mid - side.out * (side.inset + 0.6);
                    if h.to == OUTSIDE {
                        let outside = bd.p(side.a + side.dir * mid + side.out * 1.2, bd.rooms[r].y.0);
                        doors.push((r, inside, outside, wide));
                        want(&mut wanted, r, inside);
                    } else if (h.to as usize) > r && !stairs(h.to as usize) && lot[h.to as usize] != lot[r] {
                        let q = h.to as usize;
                        let Some(theirs) = self.sides[q].iter().find(|s| s.dir.dot(side.dir) < -0.999 && (s.a - side.a).dot(side.out).abs() < 3e-3) else { continue };
                        let beyond = side.a + side.dir * mid + side.out * (theirs.inset + 0.6);
                        through.push((r, inside, q, beyond, wide));
                        want(&mut wanted, r, inside);
                        want(&mut wanted, q, beyond);
                    }
                }
            }
        }
        // (Each flight: the room its foot's in, the room its head's in, or
        // none: it comes up onto a roof.)
        let flights: Vec<(Option<usize>, Option<usize>)> = ways.flights.iter().map(|(foot, head, _)| (room_at(foot.0, foot.1), room_at(head.0, head.1))).collect();
        for ((foot, head, _), (from, to)) in ways.flights.iter().zip(&flights) {
            if let Some(r) = from {
                want(&mut wanted, *r, foot.0);
            }
            if let Some(r) = to {
                want(&mut wanted, *r, head.0);
            }
            // (And behind the flight on the storey it goes up from, to see
            // in under it.)
            if let Some(r) = room_at(head.0, foot.1) {
                want(&mut wanted, r, head.0);
            }
        }
        let mut nodes: Vec<Vec<(Vec2, u32)>> = vec![Vec::new(); n];
        for first in (0..n).filter(|r| lot[*r] == *r && !stairs(*r) && self.clear[*r].len() >= 3) {
            // The lot's floor: about all its rooms' floors; what of that is
            // none of theirs (nor the floor between two of them) can't be
            // crossed, nor can the openings flights come up through.
            let rooms: Vec<usize> = (first..n).filter(|r| lot[*r] == first && self.clear[*r].len() >= 3).collect();
            let mut free: Vec<Vec<Vec2>> = rooms.iter().map(|r| self.clear[*r].clone()).collect();
            let about = match rooms.len() {
                1 => free[0].clone(),
                _ => hull(&free.iter().flatten().copied().collect::<Vec<_>>()),
            };
            for (_, floor) in between.iter().filter(|(r, _)| lot[*r] == first) {
                free.push(if signed_area(floor) < 0.0 { floor.iter().rev().copied().collect() } else { floor.clone() });
            }
            let mut holes: Vec<Vec<Vec2>> = if rooms.len() == 1 { Vec::new() } else { less_all(&about, &free) };
            // A node round each corner of what stands in it (the end of a
            // wall between a landing and a corridor), to get round it by.
            for hole in &holes {
                let m = hole.len();
                for k in 0..m {
                    let (at, before, after) = (hole[k], hole[(k + m - 1) % m], hole[(k + 1) % m]);
                    let away = ((at - before).normalize_or_zero() + (at - after).normalize_or_zero()).normalize_or_zero();
                    if within(&about, at, -0.3) && away != Vec2::ZERO {
                        want(&mut wanted, first, at + away * 0.75);
                    }
                }
            }
            holes.extend(rooms.iter().flat_map(|r| self.wells(*r)));
            let flat = |poly: &[Vec2]| -> Vec<Vec2> { poly.iter().map(|q| bd.flat(*q)).collect() };
            // (The rails round those openings stand on this floor.)
            let y = bd.base + bd.rooms[first].y.0;
            let rails: Vec<Wall> = ways.rails.iter().filter(|w| (w.y.0 - y).abs() < 0.3).cloned().collect();
            let floor = Floor { y, outline: flat(&about), holes: holes.iter().map(|h| flat(h)).collect(), wanted: flat(&wanted[first]), there: Vec::new() };
            nodes[first] = floor.lay(&mut b.indoors, &rails);
        }
        let node = |nodes: &Vec<Vec<(Vec2, u32)>>, r: usize, q: Vec2| nodes[lot[r]].iter().find(|(p, _)| p.distance(bd.flat(q)) < 0.35).map(|(_, k)| *k);
        for (r, inside, q, beyond, wide) in through {
            if let (Some(a), Some(c)) = (node(&nodes, r, inside), node(&nodes, q, beyond)) {
                b.indoors.edge(a, c, Vec::new(), wide);
            }
        }
        // (The roofs that are walked on: those a door opens onto, and those
        // a flight comes up onto, each with the heads of its flights.)
        let mut roofs: Vec<(f32, Vec<u32>)> = Vec::new();
        for (r, inside, outside, wide) in doors {
            if let Some(a) = node(&nodes, r, inside) {
                let out = b.indoors.node(outside);
                b.indoors.edge(out, a, Vec::new(), wide);
                b.indoors.doors.push(out);
                let level = bd.rooms[r].y.0;
                if bd.rooms.iter().any(|q| (q.y.1 - level).abs() < 0.05) && !roofs.iter().any(|(y, _)| (*y - level).abs() < 0.05) {
                    roofs.push((level, Vec::new()));
                }
            }
        }
        // Up the flights; those that come up onto a roof, to a node there
        // for the roof's own plan (laid when all's built: see
        // [`super::floorplan::merge`]).
        for ((foot, head, via), (from, to)) in ways.flights.iter().zip(&flights) {
            let Some(a) = from.and_then(|r| node(&nodes, r, foot.0)) else { continue };
            let c = match to {
                Some(r) => node(&nodes, *r, head.0),
                None => {
                    let c = b.indoors.node(bd.p(head.0, head.1));
                    match roofs.iter_mut().find(|(y, _)| (*y - head.1).abs() < 0.05) {
                        Some((_, heads)) => heads.push(c),
                        None => roofs.push((head.1, vec![c])),
                    }
                    Some(c)
                }
            };
            if let Some(c) = c {
                b.indoors.edge(a, c, via.to_vec(), STAIR);
            }
        }
        for (level, heads) in roofs {
            // The roof at that level: about the rooms whose tops it is, in
            // from its edge as far as the walls under it are thick.
            let corners: Vec<Vec2> = bd.rooms.iter().filter(|r| (r.y.1 - level).abs() < 0.05).flat_map(|r| r.outline.iter().copied()).collect();
            let about = hull(&corners);
            let outline = inset(&about, &vec![THICK; about.len()]);
            if outline.len() < 3 {
                continue;
            }
            let y = bd.base + level;
            // (What of that is no roof, the air in the crook of an L, can't
            // be crossed; nor the openings the flights come up through.)
            let tops: Vec<Vec<Vec2>> = bd.rooms.iter().filter(|r| (r.y.1 - level).abs() < 0.05).map(|r| r.outline.clone()).collect();
            let mut holes: Vec<Vec<Vec2>> = less_all(&outline, &tops).into_iter().filter(|h| area(h) > 0.05).collect();
            holes.extend(ways.wells.iter().filter(|(_, at)| (*at - level).abs() < 0.05).map(|(w, _)| w.clone()));
            let holes = holes.iter().map(|h| h.iter().map(|q| bd.flat(*q)).collect()).collect();
            let roof = Floor { y, outline: outline.iter().map(|q| bd.flat(*q)).collect(), holes, wanted: Vec::new(), there: heads };
            let rails = ways.rails.iter().filter(|w| (w.y.0 - y).abs() < 0.3).cloned().collect();
            b.indoors.pending.push((roof, rails));
        }
    }
}

// ---------------------------------------------------------------------------
// Changing a building: the rooms and links are changed, and it's built
// again from them.

/// Where on a building something's pointed at: which room, where (in the
/// building's frame, and how high over its base), and what of the room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub room: u32,
    pub at: Vec2,
    pub y: f32,
    pub on: On,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum On {
    Floor,
    Ceiling,
    /// The roof over the room, from above.
    Roof,
    /// One of the room's walls: which side of its outline, and what's
    /// beyond it there (a room, or [`OUTSIDE`]).
    Wall { side: u8, to: u32 },
}

/// A room to be put up ([`Building::add_lot`]): its outline (in the
/// building's frame, anticlockwise), from what height to what over the
/// base, which of the building's looks it has, and the room it's to have
/// a doorway through to (and where), if any.
#[derive(Clone, Debug, PartialEq)]
pub struct Lot {
    pub outline: Vec<Vec2>,
    pub y: (f32, f32),
    pub look: u8,
    pub door: Option<(u32, Vec2)>,
}

/// How a room to be put up was dragged out from the spot pointed at
/// ([`Building::lot`]): how far along and how far away (to either side),
/// each if it was dragged that way; and which ways those are, in the
/// building's frame (along a wall and out from it; on a roof, two of the
/// frame's own: [`Building::square`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pull {
    pub along: Option<f32>,
    pub deep: Option<f32>,
    pub ways: (Vec2, Vec2),
}

/// A room's no smaller than this across, nor lower than this.
pub const LEAST: (f32, f32) = (1.2, 2.0);

/// What's left of a room put up round others, where it's narrower than
/// this, is left out: there'd be next to no floor between its walls.
const SLIVER: f32 = 0.75;

/// An outside wall taken down is kept as a doorway this wide and this
/// high in it: as wide and as high as the wall, whatever that comes to.
const WHOLE: f32 = 1.0e3;

/// A flight of stairs to be put in a room ([`Building::flight_at`],
/// [`Building::add_stairs`]): the rectangle the stairs take of it (in
/// the building's frame, anticlockwise), which of that rectangle's sides
/// the flight rises to (from the one opposite), and from what height to
/// what.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    pub outline: Vec<Vec2>,
    pub head: u8,
    pub y: (f32, f32),
}

/// Room to step onto a flight put in a room, and off it, at either end
/// (m); and a flight put in is no steeper than this (rise over run).
const LANDING: f32 = THICK + 1.0;
const STEEPEST: f32 = 1.0;

impl Building {
    /// A building of one room, `size` across, up and away, on the ground
    /// at `at` (the middle of its front), its front across `right` (a
    /// level unit vector) and the rest away along `away`; a door in the
    /// middle of its front.
    pub fn lone(at: Vec3, right: Vec2, away: Vec2, size: Vec3, look: Look) -> Building {
        let o = Vec2::new(at.x, at.z) - right * (size.x * 0.5);
        let mut b = Building { o, d: right, n: away, base: at.y, grounded: false, looks: vec![look], rooms: Vec::new(), links: Vec::new(), trim: Trim::default() };
        b.rooms.push(Room::rect((0.0, size.x), (0.0, size.z), (0.0, size.y)));
        b.links.push(Link { a: 0, b: OUTSIDE, at: Vec2::new(size.x * 0.5, 0.0), way: Way::Door { w: DOOR.0, h: DOOR.1 } });
        b
    }

    /// Side `k` of room `r`'s outline: where it starts, the way it runs,
    /// the way out through it, and how long it is.
    pub fn side(&self, r: usize, k: usize) -> (Vec2, Vec2, Vec2, f32) {
        let outline = &self.rooms[r].outline;
        let (a, c) = (outline[k % outline.len()], outline[(k + 1) % outline.len()]);
        let dir = (c - a).normalize_or_zero();
        (a, dir, Vec2::new(dir.y, -dir.x), a.distance(c))
    }

    /// What's beyond side `k` of room `r`, `t` along it at height `y`:
    /// the room beside it there, or [`OUTSIDE`].
    fn beyond(&self, r: usize, k: usize, t: f32, y: f32) -> u32 {
        let (a, dir, out, _) = self.side(r, k);
        for (q, room) in self.rooms.iter().enumerate().filter(|(q, room)| *q != r && room.y.0 - SLAB <= y && y <= room.y.1) {
            for j in 0..room.outline.len() {
                let (b, theirs, _, len) = self.side(q, j);
                let from = (b - a).dot(dir);
                if theirs.dot(dir) < -0.9999 && (b - a).dot(out).abs() < 3e-3 && from - len <= t && t <= from {
                    return q as u32;
                }
            }
        }
        OUTSIDE
    }

    /// What of the building is at `p` (a point of the world on one of its
    /// surfaces, facing `normal`).
    pub fn spot(&self, p: Vec3, normal: Vec3) -> Option<Spot> {
        let (at, y) = self.local(p);
        let level = |want: f32| (want - y).abs() < 0.1;
        let rooms = || self.rooms.iter().enumerate();
        if normal.y > 0.7 {
            let floor = rooms().find(|(_, r)| level(r.y.0) && r.holds(at, 0.01)).map(|(r, _)| (r, On::Floor));
            let roof = || rooms().find(|(_, r)| level(r.y.1) && r.holds(at, 0.01)).map(|(r, _)| (r, On::Roof));
            let stairs = || rooms().find(|(_, r)| r.y.0 < y && y < r.y.1 && r.holds(at, 0.01)).map(|(r, _)| (r, On::Floor));
            return floor.or_else(roof).or_else(stairs).map(|(r, on)| Spot { room: r as u32, at, y, on });
        }
        if normal.y < -0.7 {
            let under = rooms().filter(|(_, r)| r.y.0 < y && y <= r.y.1 + 0.01 && r.holds(at, 0.01));
            return under.min_by(|a, b| (a.1.y.1 - y).total_cmp(&(b.1.y.1 - y))).map(|(r, _)| Spot { room: r as u32, at, y, on: On::Ceiling });
        }
        // A wall: of the room in front of it (or, seen from outside, the
        // room behind it), the side nearest.
        let facing = Vec2::new(normal.x * self.d.x + normal.z * self.d.y, normal.x * self.n.x + normal.z * self.n.y).normalize_or_zero();
        let room_at = |q: Vec2| {
            let there = rooms().filter(|(_, r)| r.y.0 - SLAB - 0.05 <= y && y <= r.y.1 + 0.05 && r.holds(q, 1e-3));
            there.min_by(|a, b| (a.1.y.0 - y).abs().total_cmp(&(b.1.y.0 - y).abs())).map(|(r, _)| r)
        };
        let r = room_at(at + facing * 0.06).or_else(|| room_at(at - facing * 0.2))?;
        let side = (0..self.rooms[r].outline.len())
            .map(|k| {
                let (a, dir, out, len) = self.side(r, k);
                (k, (at - a).dot(dir), (at - a).dot(out).abs(), len)
            })
            .filter(|(_, t, off, len)| *t > -0.35 && *t < len + 0.35 && *off < 0.6)
            .min_by(|a, b| a.2.total_cmp(&b.2))?;
        let to = self.beyond(r, side.0, side.1.clamp(0.0, side.3), y.clamp(self.rooms[r].y.0, self.rooms[r].y.1));
        Some(Spot { room: r as u32, at, y, on: On::Wall { side: side.0 as u8, to } })
    }

    /// The links that no longer have a wall to be in (between rooms that
    /// aren't side by side any more; in an outside wall that isn't one any
    /// more, or isn't there) taken out.
    pub fn tidy(&mut self) {
        let plan = self.plan();
        let n = self.rooms.len() as u32;
        let keep: Vec<bool> = self
            .links
            .iter()
            .map(|l| {
                if l.way == Way::Flight {
                    return l.a < n;
                }
                let (r, q) = if l.a == OUTSIDE { (l.b, l.a) } else { (l.a, l.b) };
                r < n
                    && (q == OUTSIDE || q < n)
                    && plan.sides[r as usize].iter().any(|side| {
                        let (t, off) = ((l.at - side.a).dot(side.dir), (l.at - side.a).dot(side.out).abs());
                        side.faces.iter().any(|f| f.to == q && (q != OUTSIDE || (off < 0.6 && f.t.0 - 0.3 <= t && t <= f.t.1 + 0.3)))
                    })
            })
            .collect();
        drop(plan);
        let mut keep = keep.into_iter();
        self.links.retain(|_| keep.next().unwrap_or(true));
    }

    /// `t` along the line from `a` along `dir` (a unit vector), moved to
    /// the nearest line of a grid of `step`: the building's frame's own
    /// grid, where the line runs along the frame; else one from `a`.
    pub fn squared(a: Vec2, dir: Vec2, t: f32, step: f32) -> f32 {
        let from = if dir.x.abs() > 0.999 || dir.y.abs() > 0.999 { a.dot(dir) } else { 0.0 };
        ((from + t) / step).round() * step - from
    }

    /// Which of the frame's own four ways are nearest `across` and
    /// `facing` (two ways square to each other, in the frame): along and
    /// away.
    pub fn square(across: Vec2, facing: Vec2) -> (Vec2, Vec2) {
        let along = if across.x.abs() >= across.y.abs() { Vec2::new(across.x.signum(), 0.0) } else { Vec2::new(0.0, across.y.signum()) };
        let away = Vec2::new(-along.y, along.x);
        (along, if away.dot(facing) < 0.0 { -away } else { away })
    }

    /// The room that would be put up where `spot` is. Against an outside
    /// wall: a room `size.x` along the wall about the spot and `size.z`
    /// out from it, as high as the room it's built onto, a doorway
    /// through to it; on a roof: a room over the one below, `size.y`
    /// high. Dragged out (`pull`): against a wall, as far along it from
    /// the spot as it was dragged, and as far out; on a roof, a room of
    /// its own, from the spot as far along and away as it was dragged
    /// (what it wasn't dragged, as `size` has it). With `grid`, its
    /// corners are on a grid of that step.
    pub fn lot(&self, spot: &Spot, size: Vec3, pull: Option<Pull>, grid: Option<f32>) -> Option<Lot> {
        let r = spot.room as usize;
        let room = self.rooms.get(r)?;
        let step = |v: f32| grid.map_or(v, |g| (v / g).round() * g);
        // (As far as it was dragged, either way; or as far as `usual`.)
        let far = |dragged: Option<f32>, usual: f32| match dragged {
            Some(far) => step(far).abs().max(LEAST.0).copysign(far),
            None => step(usual).max(LEAST.0),
        };
        match spot.on {
            On::Wall { side, to: OUTSIDE } => {
                let (a, dir, out, len) = self.side(r, side as usize);
                let at = (spot.at - a).dot(dir);
                let snap = |t: f32| grid.map_or(t, |g| Self::squared(a, dir, t, g));
                let (from, to) = match pull.and_then(|p| p.along) {
                    Some(far) => {
                        let (p, q) = (snap(at), snap(at + far));
                        (p.min(q), p.max(q).max(p.min(q) + LEAST.0))
                    }
                    None => (snap(at - size.x * 0.5), snap(at - size.x * 0.5) + step(size.x).max(LEAST.0)),
                };
                // (The doorway: in the middle of what of the wall they share.)
                let door = ((from.max(0.0) + to.min(len)) * 0.5).clamp(0.0, len);
                let (p, q) = (a + dir * to, a + dir * from);
                let deep = far(pull.and_then(|p| p.deep), size.z).abs();
                Some(Lot { outline: vec![p, q, q + out * deep, p + out * deep], y: room.y, look: room.look, door: Some((spot.room, a + dir * door)) })
            }
            On::Roof => match pull.filter(|p| p.along.is_some() || p.deep.is_some()) {
                None => Some(Lot { outline: self.roof_over(r), y: (room.y.1, room.y.1 + size.y), look: room.look, door: None }),
                Some(pull) => {
                    let (along, away) = pull.ways;
                    let corner = Vec2::new(step(spot.at.x), step(spot.at.y));
                    let (p, q) = (corner, corner + along * far(pull.along, size.x));
                    let deep = away * far(pull.deep, size.z);
                    let mut outline = vec![p, q, q + deep, p + deep];
                    if signed_area(&outline) < 0.0 {
                        outline.reverse();
                    }
                    Some(Lot { outline, y: (room.y.1, room.y.1 + size.y), look: room.look, door: None })
                }
            },
            _ => None,
        }
    }

    /// The roof that room `r` is under: its own outline; or, where it's
    /// one of several rooms open to one another under one roof that make
    /// up a floor between them (a room that stairs were put in, and so
    /// cut up), the outline of them all.
    fn roof_over(&self, r: usize) -> Vec<Vec2> {
        let room = &self.rooms[r];
        let level = |q: &Room| (q.y.0 - room.y.0).abs() < 1e-3 && (q.y.1 - room.y.1).abs() < 1e-3;
        let (mut lot, mut grown) = (vec![r as u32], true);
        while grown {
            grown = false;
            for l in self.links.iter().filter(|l| l.way == Way::Open && l.a != OUTSIDE && l.b != OUTSIDE) {
                for (p, q) in [(l.a, l.b), (l.b, l.a)] {
                    if lot.contains(&p) && !lot.contains(&q) && self.rooms.get(q as usize).is_some_and(level) {
                        lot.push(q);
                        grown = true;
                    }
                }
            }
        }
        let corners: Vec<Vec2> = lot.iter().flat_map(|q| self.rooms[*q as usize].outline.iter().copied()).collect();
        let (about, floor): (Vec<Vec2>, f32) = (hull(&corners), lot.iter().map(|q| area(&self.rooms[*q as usize].outline)).sum());
        if lot.len() > 1 && (area(&about) - floor).abs() < 0.02 * floor { about } else { room.outline.clone() }
    }

    /// `lot` put up: which room it is (the first of them, where it's put
    /// up in several). Not too small to be a room. Where rooms are in its
    /// way, what's put up is what they leave of it, in as many rooms as
    /// that takes (none of them thinner than [`SLIVER`]), open to each
    /// other and to the rooms that were in the way: one room with them,
    /// as high as they are. (Or, where it and the one room in its way
    /// make a shape a room can be, that room made so much bigger.)
    /// Nothing's put up where there's a room all over it already.
    pub fn add_lot(&mut self, lot: &Lot) -> Result<u32, &'static str> {
        let n = lot.outline.len();
        let narrow = (0..n).any(|k| {
            let (a, c) = (lot.outline[k], lot.outline[(k + 1) % n]);
            let dir = (c - a).normalize_or_zero();
            lot.outline.iter().map(|p| left(a, dir, *p)).fold(0.0, f32::max) < LEAST.0 - 1e-3
        });
        if n < 3 || narrow || lot.y.1 - lot.y.0 < LEAST.1 - 1e-3 {
            return Err("Too small to be a room");
        }
        // The rooms in its way: it's put up round them, as what of it
        // they leave; and with those that stand on the floor it does (but
        // for stairs) it's one room from then on, open to them and as
        // high as the one it's most in the way of.
        let before = self.rooms.len();
        let shared = |r: &Room| if r.y.0 < lot.y.1 - 1e-3 && lot.y.0 < r.y.1 - 1e-3 { area(&common(&lot.outline, &r.outline)) } else { 0.0 };
        let way: Vec<usize> = (0..before).filter(|r| shared(&self.rooms[*r]) > 0.02).collect();
        let joins = |r: &Room| (r.y.0 - lot.y.0).abs() < 1e-3 && !matches!(r.kind, Use::Stairs { .. });
        let one: Vec<usize> = way.iter().copied().filter(|r| joins(&self.rooms[*r])).collect();
        if !way.is_empty() && area(&lot.outline) - way.iter().map(|r| shared(&self.rooms[*r])).sum::<f32>() < 0.05 {
            return Err("There's a room there already");
        }
        let most = one.iter().copied().max_by(|p, q| shared(&self.rooms[*p]).total_cmp(&shared(&self.rooms[*q])));
        let y = (lot.y.0, most.map_or(lot.y.1, |r| self.rooms[r].y.1));
        // (All of it and one room in its way, where the two together are
        // as simple a shape as a room is: that room, so much the bigger.)
        let grown = most.filter(|_| way.len() == 1).and_then(|r| {
            let room = &self.rooms[r];
            let both = hull(&room.outline.iter().chain(&lot.outline).copied().collect::<Vec<_>>());
            let whole = (area(&both) - (area(&room.outline) + area(&lot.outline) - shared(room))).abs() < 0.01;
            let free = !self.rooms.iter().enumerate().any(|(q, other)| q != r && other.y.0 < y.1 - 1e-3 && y.0 < other.y.1 - 1e-3 && area(&common(&both, &other.outline)) > 0.02);
            (whole && free).then_some((r, both))
        });
        let pieces: Vec<Vec<Vec2>> = match (&grown, way.is_empty()) {
            (Some(_), _) => Vec::new(),
            (None, true) => vec![lot.outline.clone()],
            // (But for what's too thin to have any floor between its walls.)
            (None, false) => {
                // (Each of them cut out of what it's in the way of, no
                // more: not along its walls right across the rest.)
                let mut pieces = vec![lot.outline.clone()];
                for r in &way {
                    let room = &self.rooms[*r].outline;
                    pieces = pieces.into_iter().flat_map(|piece| if area(&common(&piece, room)) > 1e-3 { less(&piece, room) } else { vec![piece] }).collect();
                }
                pieces.iter().map(|piece| trued(piece)).filter(|piece| piece.len() >= 3 && !inset(piece, &vec![SLIVER * 0.5; piece.len()]).is_empty()).collect()
            }
        };
        let new: Vec<u32> = match grown {
            Some((r, both)) => {
                self.rooms[r].outline = trued(&both);
                vec![r as u32]
            }
            None if pieces.is_empty() => return Err("There's a room there already"),
            None => (before..before + pieces.len()).map(|r| r as u32).collect(),
        };
        for piece in pieces {
            self.rooms.push(Room { outline: piece, y, kind: Use::Room, look: lot.look, floor: None });
        }
        // (Open to each other, and to the rooms it's one with: those of
        // them side by side, as the tidying leaves them.)
        let between = |b: &Building, p: u32, q: u32| (b.rooms[p as usize].middle() + b.rooms[q as usize].middle()) * 0.5;
        for (k, &piece) in new.iter().enumerate().filter(|_| !way.is_empty() && self.rooms.len() > before) {
            for &other in new[k + 1..].iter().chain(one.iter().map(|r| *r as u32).collect::<Vec<_>>().iter()) {
                self.links.push(Link { a: piece, b: other, at: between(self, piece, other), way: Way::Open });
            }
        }
        // Which of it a point on its edge is on.
        let holding = |b: &Building, at: Vec2| new.iter().copied().find(|r| within(&b.rooms[*r as usize].outline, at, 0.05));
        if let Some((from, at)) = lot.door
            && let Some(into) = holding(self, at)
            && into != from
        {
            self.links.push(Link { a: from, b: into, at, way: Way::Door { w: DOOR.0, h: DOOR.1 } });
        }
        // A door out of a room it's built over the wall of (a room on
        // the floor it's on) is a door out of the new room now: straight
        // across it, in its far wall.
        let level = |b: &Building, r: u32| b.rooms.get(r as usize).is_some_and(|room| (room.y.0 - y.0).abs() < 1e-3);
        let covered = |l: &Link| l.b == OUTSIDE && !new.contains(&l.a) && level(self, l.a) && matches!(l.way, Way::Door { w, .. } if w < WHOLE * 0.5) && within(&lot.outline, l.at, 0.05);
        let covered: Vec<usize> = (0..self.links.len()).filter(|k| covered(&self.links[*k])).collect();
        for k in covered {
            let door = self.links[k].at;
            let Some(room) = holding(self, door) else { continue };
            let outline = &self.rooms[room as usize].outline;
            let m = outline.len();
            let into = (0..m).map(|j| (outline[j], (outline[(j + 1) % m] - outline[j]).normalize_or_zero())).min_by(|p, q| left(p.0, p.1, door).abs().total_cmp(&left(q.0, q.1, door).abs()));
            let Some((_, along)) = into else { continue };
            let inward = Vec2::new(-along.y, along.x);
            let across = outline.iter().map(|p| (*p - door).dot(inward)).fold(0.0, f32::max);
            self.links[k] = Link { a: room, b: OUTSIDE, at: door + inward * across, way: self.links[k].way };
        }
        self.tidy();
        Ok(new[0])
    }

    /// The room that one over `corners` (points of the world, round it)
    /// from height `y.0` to `y.1` would be as one of this building's, if
    /// it would be in the way of any of them: on the floor of the one
    /// it'd be most in the way of, and as high ([`Building::add_lot`]
    /// puts it up round them, one room with them).
    pub fn lot_over(&self, corners: &[Vec3], y: (f32, f32)) -> Option<Lot> {
        let mut outline: Vec<Vec2> = corners.iter().map(|p| self.local(*p).0).collect();
        if signed_area(&outline) < 0.0 {
            outline.reverse();
        }
        let y = (y.0 - self.base, y.1 - self.base);
        let shared = |r: &&Room| if r.y.0 < y.1 - 1e-3 && y.0 < r.y.1 - 1e-3 { area(&common(&outline, &r.outline)) } else { 0.0 };
        let most = self.rooms.iter().filter(|r| shared(r) > 0.02).max_by(|p, q| shared(p).total_cmp(&shared(q)))?;
        Some(Lot { y: most.y, look: most.look, door: None, outline })
    }

    /// A room put up where `spot` is ([`Building::lot`], as it comes):
    /// which room it is.
    pub fn add_room(&mut self, spot: &Spot, size: Vec3) -> Result<u32, &'static str> {
        let lot = self.lot(spot, size, None, None).ok_or("Point at an outside wall or a roof to put a room there")?;
        self.add_lot(&lot)
    }

    /// Where a flight of stairs would go in room `r`, pointed at `at` (in
    /// the building's frame) by someone facing `facing`: along whichever
    /// of the room's walls is nearest that's long enough, about `at`,
    /// rising the way they face; up to the storey above, or onto the
    /// roof. Over a flight that comes up there from below: on top of it,
    /// rising the same way. With `grid`, its ends are on a grid of that
    /// step. Or why it can't go there.
    pub fn flight_at(&self, r: u32, at: Vec2, facing: Vec2, grid: Option<f32>) -> Result<Flight, &'static str> {
        let room = self.rooms.get(r as usize).ok_or("No room there")?;
        if matches!(room.kind, Use::Stairs { .. }) {
            return Err("There are stairs there already");
        }
        let flies = |q: usize| self.links.iter().any(|l| l.a == q as u32 && l.way == Way::Flight);
        let below = |q: &(usize, &Room)| matches!(q.1.kind, Use::Stairs { .. }) && (q.1.y.1 - room.y.0).abs() < 1e-3 && q.1.outline.len() == 4 && flies(q.0);
        // On top of the flight that comes up here.
        if let Some((_, under)) = self.rooms.iter().enumerate().filter(below).find(|q| q.1.holds(at, 0.5)) {
            let Use::Stairs { head } = under.kind else { return Err("No stairs there") };
            if !under.outline.iter().all(|c| room.holds(*c, 0.02)) {
                return Err("The stairs below aren't all under this room");
            }
            return Ok(Flight { outline: under.outline.clone(), head, y: room.y });
        }
        let plan = self.plan();
        let high = room.y.1 - room.y.0;
        let n = room.outline.len();
        let mut sides: Vec<usize> = (0..n).filter(|k| self.side(r as usize, *k).3 >= high / STEEPEST + 2.0 * LANDING).collect();
        sides.sort_by(|j, k| {
            let off = |k: usize| left(room.outline[k], self.side(r as usize, k).1, at).abs();
            off(*j).total_cmp(&off(*k))
        });
        let mut why = "No wall here is long enough to put stairs along";
        for k in sides {
            let (a, dir, out, len) = self.side(r as usize, k);
            let run = (high / PITCH).min(len - 2.0 * LANDING);
            let run = grid.map_or(run, |g| ((run / g).floor() * g).max(high / STEEPEST));
            let wide = STAIR + plan.sides[r as usize][k].inset + PARTITION * 0.5;
            // (About where it's pointed at, as near as leaves room at either
            // end.)
            let last = (len - LANDING - run).max(LANDING);
            let from = ((at - a).dot(dir) - run * 0.5).clamp(LANDING, last);
            let from = grid.map_or(from, |g| Self::squared(a, dir, from, g).clamp(LANDING, last));
            let p = |t: f32, into: f32| a + dir * t - out * into;
            let outline = vec![p(from, 0.0), p(from + run, 0.0), p(from + run, wide), p(from, wide)];
            // (All of it in the room, and the floor at either end of it.)
            if ![p(from - LANDING, wide), p(from + run + LANDING, wide)].iter().chain(&outline).all(|c| room.holds(*c, 0.02)) {
                why = "No room for stairs along the wall here";
                continue;
            }
            if self.rooms.iter().enumerate().filter(below).any(|q| area(&common(&outline, &q.1.outline)) > 0.01) {
                why = "There are stairs coming up there: point at them to put the next flight on top";
                continue;
            }
            return Ok(Flight { outline, head: if facing.dot(dir) >= 0.0 { 1 } else { 3 }, y: room.y });
        }
        Err(why)
    }

    /// Room `r` cut along the line through `p` along `dir`: it keeps what
    /// of it is to the left of the line, and a new room has the rest (its
    /// doors and windows each with the room they're now in). Which room
    /// the new one is; none, if nothing of it is to the right.
    fn cut(&mut self, r: u32, p: Vec2, dir: Vec2) -> Option<u32> {
        let room = self.rooms[r as usize].clone();
        let (this, that) = (clip(&room.outline, |x| left(p, dir, x)), clip(&room.outline, |x| -left(p, dir, x)));
        if area(&that) < 0.02 || area(&this) < 0.02 {
            return None;
        }
        let new = self.rooms.len() as u32;
        self.rooms[r as usize].outline = this;
        self.rooms.push(Room { outline: that, ..room });
        for l in self.links.iter_mut().filter(|l| l.way != Way::Flight && left(p, dir, l.at) < 0.0) {
            if l.a == r {
                l.a = new;
            }
            if l.b == r {
                l.b = new;
            }
        }
        Some(new)
    }

    /// `flight` put in room `r` ([`Building::flight_at`]): the room cut
    /// along the flight's sides, what's within them a room of stairs with
    /// the flight up from it, the rest of it rooms open to one another
    /// (the floor beside the stairs, and at their foot and behind their
    /// head: open to the stairs there, walled off from them along their
    /// sides). Which room the stairs are.
    pub fn add_stairs(&mut self, r: u32, flight: &Flight) -> Result<u32, &'static str> {
        let (outline, head) = (&flight.outline, flight.head as usize % 4);
        if outline.len() != 4 || (r as usize) >= self.rooms.len() || matches!(self.rooms[r as usize].kind, Use::Stairs { .. }) {
            return Err("No room for stairs there");
        }
        // (Its sides first, then its ends: the floor beside it is whole.)
        let mut pieces: Vec<(usize, u32)> = Vec::new();
        for k in [head + 1, head + 3, head, head + 2].map(|k| k % 4) {
            let dir = (outline[(k + 1) % 4] - outline[k]).normalize_or_zero();
            pieces.extend(self.cut(r, outline[k], dir).map(|piece| (k, piece)));
        }
        // (What's left of it is the flight's own rectangle: with its
        // corners in the flight's order, its head the side the flight says.)
        self.rooms[r as usize].outline = outline.clone();
        let (top, middle) = (flight.y.1, self.rooms[r as usize].middle());
        self.rooms[r as usize].kind = Use::Stairs { head: head as u8 };
        self.links.retain(|l| !(l.a == r && l.way == Way::Flight));
        for (j, &(k, piece)) in pieces.iter().enumerate() {
            let at = (self.rooms[piece as usize].middle() + middle) * 0.5;
            if k == head || k == (head + 2) % 4 {
                self.links.push(Link { a: r, b: piece, at, way: Way::Open });
            }
            for &(_, other) in &pieces[j + 1..] {
                self.links.push(Link { a: piece, b: other, at: (self.rooms[piece as usize].middle() + self.rooms[other as usize].middle()) * 0.5, way: Way::Open });
            }
        }
        let over = self.rooms.iter().position(|q| (q.y.0 - top).abs() < 1e-3 && q.holds(middle, 0.0));
        self.links.push(Link { a: r, b: over.map_or(OUTSIDE, |q| q as u32), at: middle, way: Way::Flight });
        self.tidy();
        Ok(r)
    }

    /// The stairs taken out of room `r` (a room of stairs): it's a room
    /// like any other again, open to the rooms beside it on its storey.
    pub fn remove_stairs(&mut self, r: u32) -> bool {
        if !self.rooms.get(r as usize).is_some_and(|room| matches!(room.kind, Use::Stairs { .. })) {
            return false;
        }
        let floor = self.rooms[r as usize].y.0;
        let plan = self.plan();
        let beside: Vec<u32> = plan.sides[r as usize].iter().flat_map(|s| s.faces.iter()).map(|f| f.to).filter(|q| *q != OUTSIDE && (self.rooms[*q as usize].y.0 - floor).abs() < 1e-3).collect();
        drop(plan);
        self.rooms[r as usize].kind = Use::Room;
        self.links.retain(|l| !(l.a == r && l.way == Way::Flight));
        for q in beside {
            if !self.links.iter().any(|l| (l.a == r && l.b == q) || (l.a == q && l.b == r)) {
                self.links.push(Link { a: r, b: q, at: (self.rooms[r as usize].middle() + self.rooms[q as usize].middle()) * 0.5, way: Way::Open });
            }
        }
        self.tidy();
        true
    }

    /// Room `r` taken away, and what joined it to the rest.
    pub fn remove_room(&mut self, r: u32) {
        if (r as usize) >= self.rooms.len() {
            return;
        }
        self.rooms.remove(r as usize);
        self.links.retain(|l| l.a != r && l.b != r);
        let down = |k: u32| if k != OUTSIDE && k > r { k - 1 } else { k };
        for l in &mut self.links {
            (l.a, l.b) = (down(l.a), down(l.b));
        }
        self.tidy();
    }

    /// A wall put up across room `r` through `at`, along whichever of the
    /// room's sides runs most nearly the way `along` does: two rooms where
    /// there was one, its doors and windows each with the room they're
    /// now in. Which room the new one is.
    pub fn split(&mut self, r: u32, at: Vec2, along: Vec2) -> Result<u32, &'static str> {
        let room = self.rooms.get(r as usize).ok_or("No room there")?.clone();
        if room.kind != Use::Room && room.kind != Use::Hall {
            return Err("Stairs can't be walled across");
        }
        let n = room.outline.len();
        let dir = (0..n).map(|k| self.side(r as usize, k).1).max_by(|a, b| a.dot(along).abs().total_cmp(&b.dot(along).abs())).ok_or("No room there")?;
        let (this, that) = (clip(&room.outline, |x| left(at, dir, x)), clip(&room.outline, |x| -left(at, dir, x)));
        // (Neither too small to be a room, nor too thin.)
        let thin = |poly: &[Vec2]| poly.iter().map(|p| left(at, dir, *p).abs()).fold(0.0, f32::max) < 0.9;
        if area(&this) < 1.5 || area(&that) < 1.5 || thin(&this) || thin(&that) {
            return Err("Too near a wall for another");
        }
        let new = self.rooms.len() as u32;
        self.rooms[r as usize].outline = this;
        self.rooms.push(Room { outline: that, ..room });
        for l in self.links.iter_mut().filter(|l| l.way != Way::Flight && left(at, dir, l.at) < 0.0) {
            if l.a == r {
                l.a = new;
            }
            if l.b == r {
                l.b = new;
            }
        }
        self.tidy();
        Ok(new)
    }

    /// Whether rooms `r` and `to` are open to each other.
    pub fn open(&self, r: u32, to: u32) -> bool {
        self.links.iter().any(|l| l.way == Way::Open && ((l.a == r && l.b == to) || (l.a == to && l.b == r)))
    }

    /// The links between `r` and `to` (either way round) that `gone` says
    /// are to go, taken out: whether any were.
    fn unlink(&mut self, r: u32, to: u32, mut gone: impl FnMut(&Link) -> bool) -> bool {
        let before = self.links.len();
        // (Each link asked about, in order: those that aren't between the
        // two as well.)
        self.links.retain(|l| !(gone(l) && ((l.a == r && l.b == to) || (l.a == to && l.b == r))));
        self.links.len() != before
    }

    /// The wall between room `r` and what's beyond it at `at` (a room, or
    /// [`OUTSIDE`]) taken down: the two rooms open to each other, or the
    /// room open to the outside all along that side.
    pub fn open_wall(&mut self, r: u32, to: u32, at: Vec2) -> Result<(), &'static str> {
        if self.open(r, to) {
            return Err("There's no wall there");
        }
        match to {
            OUTSIDE => {
                let Some(k) = self.nearest_side(r as usize, at) else { return Err("No room there") };
                if self.taken_down(r, at).is_some() {
                    return Err("There's no wall there");
                }
                // (Its doors and windows go with it: those in that
                // stretch of that side.)
                let (a, dir, _, len) = self.side(r as usize, k);
                let t = (at - a).dot(dir).clamp(0.0, len);
                let there: Vec<bool> = self.links.iter().map(|l| matches!(l.way, Way::Door { .. } | Way::Window { .. }) && self.nearest_side(r as usize, l.at) == Some(k) && self.unbroken(r as usize, k, (l.at - a).dot(dir).clamp(0.0, len), t)).collect();
                let mut there = there.into_iter();
                self.unlink(r, OUTSIDE, |_| there.next().unwrap_or(false));
                self.links.push(Link { a: r, b: OUTSIDE, at: a + dir * t, way: Way::Door { w: WHOLE, h: WHOLE } });
            }
            _ => {
                self.unlink(r, to, |l| l.way != Way::Flight);
                self.links.push(Link { a: r, b: to, at, way: Way::Open });
            }
        }
        Ok(())
    }

    /// A wall put back between rooms `r` and `to` that were open to each
    /// other, or (`to` the outside) the outside wall of `r` that was taken
    /// down at `at`: whether there was one to put back.
    pub fn close_wall(&mut self, r: u32, to: u32, at: Vec2) -> bool {
        match (to, self.taken_down(r, at)) {
            (OUTSIDE, Some(k)) => {
                self.links.remove(k);
                true
            }
            (OUTSIDE, None) => false,
            _ => self.unlink(r, to, |l| l.way == Way::Open),
        }
    }

    /// Which side of room `r`'s outline `at` is nearest.
    fn nearest_side(&self, r: usize, at: Vec2) -> Option<usize> {
        let sides = self.rooms.get(r)?.outline.len();
        let off = |k: usize| {
            let (a, dir, _, len) = self.side(r, k);
            (at - a - dir * (at - a).dot(dir).clamp(0.0, len)).length()
        };
        (0..sides).min_by(|j, k| off(*j).total_cmp(&off(*k)))
    }

    /// The outside wall of room `r` at `at`, if it's been taken down
    /// ([`Building::open_wall`]): which of the links says so. (The wall
    /// that's down is the stretch of that side with nothing beyond it
    /// where it was taken down: as far as the next room beside it.)
    fn taken_down(&self, r: u32, at: Vec2) -> Option<usize> {
        let k = self.nearest_side(r as usize, at)?;
        let (a, dir, _, len) = self.side(r as usize, k);
        let t = (at - a).dot(dir).clamp(0.0, len);
        (0..self.links.len()).find(|i| {
            let l = &self.links[*i];
            let down = ((l.a == r && l.b == OUTSIDE) || (l.a == OUTSIDE && l.b == r)) && matches!(l.way, Way::Door { w, .. } if w >= WHOLE * 0.5);
            if !down || self.nearest_side(r as usize, l.at) != Some(k) {
                return false;
            }
            self.unbroken(r as usize, k, (l.at - a).dot(dir).clamp(0.0, len), t)
        })
    }

    /// Whether side `k` of room `r` is outside wall all the way from `from`
    /// along it to `to` (by its floor): no room beside it between them.
    fn unbroken(&self, r: usize, k: usize, from: f32, to: f32) -> bool {
        let y = self.rooms[r].y.0 + 0.5;
        (0..=8).all(|j| self.beyond(r, k, from + (to - from) * j as f32 / 8.0, y) == OUTSIDE)
    }

    /// A doorway or a window (`way`) put in the wall between room `r` and
    /// what's beyond it (a room, or [`OUTSIDE`]) at `at`; any there that
    /// it would overlap goes.
    pub fn add_opening(&mut self, r: u32, to: u32, at: Vec2, way: Way) -> Result<(), &'static str> {
        let wide = |way: Way| match way {
            Way::Door { w, .. } | Way::Window { w, .. } => Some(w),
            _ => None,
        };
        let Some(w) = wide(way) else { return Err("Not a doorway or a window") };
        // (In a facade of window bays, a window is the bay's own: where the
        // bay has it.)
        let bay = matches!(way, Way::Window { .. }).then(|| self.bay_at(r, to, at)).flatten();
        let at = bay.unwrap_or(at);
        if bay.is_some() && self.links.iter().any(|l| (l.a == r || l.b == r) && matches!(l.way, Way::Window { .. }) && self.bay_at(r, to, l.at).is_some_and(|other| other.distance(at) < 0.05)) {
            return Err("There's a window there already");
        }
        let was = self.links.clone();
        // (In an outside wall, those in the same wall: a room has several.)
        let side = (to == OUTSIDE).then(|| self.nearest_side(r as usize, at)).flatten();
        let clash = |l: &Link| match (wide(l.way), side) {
            (Some(other), Some(k)) => {
                let (_, dir, _, len) = self.side(r as usize, k);
                self.nearest_side(r as usize, l.at) == Some(k) && (l.at - at).dot(dir).abs() < (w + other.min(len)) * 0.5 + 0.1
            }
            (Some(other), None) => l.at.distance(at) < (w + other.min(20.0)) * 0.5 + 0.1,
            _ => false,
        };
        let gone: Vec<bool> = self.links.iter().map(|l| l.way == Way::Open || l.way == Way::Rail || clash(l)).collect();
        let mut gone = gone.into_iter();
        self.unlink(r, to, |_| gone.next().unwrap_or(false));
        self.links.push(Link { a: r, b: to, at, way });
        // (If there's no room for it there, it's as it was.)
        let plan = self.plan();
        let there = plan.sides.get(r as usize).is_some_and(|sides| {
            sides.iter().any(|side| {
                let t = (at - side.a).dot(side.dir);
                (at - side.a).dot(side.out).abs() < 0.6 && side.holes.iter().any(|h| h.to == to && h.gap != Gap::Open && h.gap != Gap::Rail && h.glass.unwrap_or(h.t).0 - 0.05 <= t && t <= h.glass.unwrap_or(h.t).1 + 0.05)
            })
        });
        drop(plan);
        if !there {
            self.links = was;
            return Err("There's no room for one there");
        }
        Ok(())
    }

    /// Where the window of the bay that `at` is in is (its middle, on the
    /// wall), if `at` is on an outside wall of room `r` whose facade is
    /// one of window bays (and `to` is the outside).
    fn bay_at(&self, r: u32, to: u32, at: Vec2) -> Option<Vec2> {
        let look = self.looks.get(self.rooms.get(r as usize)?.look as usize)?;
        let (g, _) = (look.glazing?, look.outside.facade?);
        if to != OUTSIDE {
            return None;
        }
        let plan = self.plan();
        let side = plan.sides[r as usize].iter().filter(|s| s.faces.iter().any(|f| f.to == OUTSIDE)).min_by(|a, b| (at - a.a).dot(a.out).abs().total_cmp(&(at - b.a).dot(b.out).abs()))?;
        let bays = plan.planes.get(&plane_key(self.rooms[r as usize].look, side))?;
        let along = side.a.dot(side.dir);
        let bay = ((along + (at - side.a).dot(side.dir) - bays.first) / bays.bay).floor();
        (bay >= 0.0 && bay < bays.bays as f32).then(|| side.a + side.dir * (bays.first + (bay + (g.across.0 + g.across.1) * 0.5) * bays.bay - along))
    }

    /// The doorway or window at `at` in the wall between room `r` and
    /// what's beyond it, if there is one: which of the links.
    pub fn opening_at(&self, r: u32, to: u32, at: Vec2) -> Option<usize> {
        // (In an outside wall: one in the wall that's pointed at, of the
        // several a room has, by how far along it; a wall taken down, if
        // that's the stretch of it that is.)
        let side = (to == OUTSIDE).then(|| self.nearest_side(r as usize, at)).flatten();
        let down = side.and_then(|_| self.taken_down(r, at));
        let reach = |(k, l): (usize, &Link)| match (l.way, side) {
            (Way::Door { w, .. }, Some(_)) if w >= WHOLE * 0.5 => (down == Some(k)).then_some(-1.0),
            (Way::Door { w, .. } | Way::Window { w, .. }, Some(wall)) => (self.nearest_side(r as usize, l.at) == Some(wall)).then(|| (l.at - at).dot(self.side(r as usize, wall).1).abs() - w * 0.5),
            (Way::Door { w, .. } | Way::Window { w, .. }, None) => Some(l.at.distance(at) - w.min(20.0) * 0.5),
            _ => None,
        };
        let between = |l: &Link| (l.a == r && l.b == to) || (l.a == to && l.b == r);
        let near = self.links.iter().enumerate().filter(|(_, l)| between(l)).filter_map(|(k, l)| Some((k, reach((k, l))?))).filter(|(_, off)| *off < 0.3);
        near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(k, _)| k)
    }

    /// The doorway or window at `at` in the wall between room `r` and
    /// what's beyond it filled in: whether there was one.
    pub fn fill(&mut self, r: u32, to: u32, at: Vec2) -> bool {
        match self.opening_at(r, to, at) {
            Some(k) => {
                self.links.remove(k);
                true
            }
            None => false,
        }
    }

    /// The room that room `r` is open to across the side of it nearest
    /// `at` (at height `y`), if `at` is within `reach` of that side; or
    /// [`OUTSIDE`], where that side's an outside wall that's been taken
    /// down there.
    pub fn open_to(&self, r: u32, at: Vec2, y: f32, reach: f32) -> Option<u32> {
        let room = self.rooms.get(r as usize)?;
        (0..room.outline.len())
            .filter_map(|k| {
                let (a, dir, out, len) = self.side(r as usize, k);
                let (t, off) = ((at - a).dot(dir), (at - a).dot(out).abs());
                (t >= 0.0 && t <= len && off < reach).then(|| (off, self.beyond(r as usize, k, t, y), a + dir * t))
            })
            .filter(|(_, to, on)| if *to == OUTSIDE { self.taken_down(r, *on).is_some() } else { self.open(r, *to) })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, to, _)| to)
    }

    /// Side `k` of room `r`'s outline, in the world, at the room's floor:
    /// where it starts and where it ends.
    pub fn wall(&self, r: u32, k: u8) -> (Vec3, Vec3) {
        let (a, dir, _, len) = self.side(r as usize, k as usize);
        let y = self.rooms[r as usize].y.0;
        (self.p(a, y), self.p(a + dir * len, y))
    }
}

/// How much outside wall `b` has (m², its doors and windows counted in),
/// and how much upright surface is drawn of it from afar (but for its
/// trim, and what's behind its windows): the same, if none of its walls
/// is missing.
#[cfg(test)]
pub(crate) fn wall_areas(b: &Building) -> (f32, f32) {
    let b = Building { trim: Trim::default(), ..b.clone() };
    let plan = b.plan();
    let outside: f32 = plan.sides.iter().flatten().flat_map(|s| s.faces.iter()).filter(|f| f.to == OUTSIDE).map(|f| (f.t.1 - f.t.0) * (f.y.1 - f.y.0)).sum();
    let mut far = Builder::default();
    b.build(&mut far, Detail::Far);
    // (Not what's behind its windows: the light of its rooms.)
    let mut afar = 0.0;
    for buf in far.bufs.iter().enumerate().filter(|(m, _)| *m != Mat::Lamp as usize).map(|(_, buf)| buf) {
        for t in buf.indices.chunks(3) {
            let [p, q, r] = [0, 1, 2].map(|i| Vec3::from_array(buf.positions[t[i] as usize]));
            let n = (q - p).cross(r - p);
            if n.y.abs() < 0.01 * n.length() {
                afar += n.length() * 0.5;
            }
        }
    }
    (outside, afar)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;
    use crate::maze::Rng;

    fn look() -> Look {
        Look { outside: Walls::plain(Mat::Brick, srgb(0.7, 0.6, 0.55)), glazing: None, margin: 0.0, plaster: srgb(0.9, 0.9, 0.86), floor: (Mat::Planks, srgb(0.6, 0.45, 0.3)), finish: Finish::PLAIN, roof: (Mat::Plain, srgb(0.5, 0.5, 0.5)) }
    }

    /// A room 6 m across, 3 high and 5 deep, its front along x at z = 0
    /// (its door in the middle of it), the rest of it towards +z.
    fn hut() -> Building {
        Building::lone(Vec3::new(3.0, 0.0, 0.0), Vec2::X, Vec2::Y, Vec3::new(6.0, 3.0, 5.0), look())
    }

    fn built(b: &Building) -> (Builder, CollisionWorld) {
        let mut out = Builder::default();
        b.build(&mut out, Detail::Full);
        let world = CollisionWorld::with_panes(out.collision.clone(), out.panes.clone(), 2.0);
        (out, world)
    }

    /// Whether there's a clear way from `a` to `c` (points of the world).
    fn clear(b: &Building, a: (f32, f32, f32), c: (f32, f32, f32)) -> bool {
        built(b).1.clear(Vec3::new(a.0, a.1, a.2), Vec3::new(c.0, c.1, c.2))
    }

    /// The lines of sight out of `b`'s rooms that end on nothing drawn, or
    /// on the back of something (a gap in what's drawn of it, seen from
    /// inside): from over the middle of each room's floor and from by
    /// each of its corners, low and high, all round, level and a little
    /// up and down. Which room, where from, and which way. (A building
    /// with no way out of doors, nor onto its roof: through those, the
    /// sky's seen.)
    fn leaks(b: &Building) -> Vec<(usize, Vec3, Vec3)> {
        let mut out = Builder::default();
        b.build(&mut out, Detail::Full);
        let drawn: Vec<[Vec3; 3]> = out.bufs.iter().flat_map(|buf| buf.indices.chunks(3).map(|t| [0, 1, 2].map(|i| Vec3::from_array(buf.positions[t[i] as usize])))).collect();
        let mut world = CollisionWorld::new(drawn, 2.0);
        let plan = b.plan();
        let mut leaks = Vec::new();
        for (r, room) in b.rooms.iter().enumerate() {
            let clear = &plan.clear[r];
            if clear.len() < 3 || matches!(room.kind, Use::Stairs { .. }) {
                continue;
            }
            let middle = clear.iter().sum::<Vec2>() / clear.len() as f32;
            // (Not from where a lamp hangs, in the middle of the ceiling.)
            let top = room.y.1 - room.y.0 - SLAB;
            let eyes = [(middle, 0.4), (middle, top * 0.5)].into_iter().chain(clear.iter().map(|c| *c + (middle - *c).normalize_or_zero() * 0.2).flat_map(|eye| [(eye, 0.4), (eye, top - 0.3)]));
            for (eye, high) in eyes {
                let from = b.p(eye, room.y.0 + high);
                for (k, pitch) in (0..720).flat_map(|k| [(k, 0.0f32), (k, 0.25), (k, -0.25)]) {
                    // (Not for a line of sight that slips between two
                    // triangles along the edge they share: one a hair to
                    // either side does as well.)
                    let sees = |world: &mut CollisionWorld, off: f32| {
                        let turn = (k as f32 * 0.5 + off).to_radians();
                        let way = Vec3::new(turn.cos() * pitch.cos(), pitch.sin(), turn.sin() * pitch.cos());
                        world.raycast_static_tri(from, from + way * 300.0).is_some_and(|(_, facing, _)| facing.dot(way) < 0.0)
                    };
                    if !sees(&mut world, 0.0) && !sees(&mut world, 0.04) && !sees(&mut world, -0.04) {
                        let turn = (k as f32 * 0.5).to_radians();
                        leaks.push((r, from, Vec3::new(turn.cos() * pitch.cos(), pitch.sin(), turn.sin() * pitch.cos())));
                    }
                }
            }
        }
        leaks
    }

    /// [`leaks`], said: how many, and the first few.
    fn sealed(b: &Building) -> Result<(), String> {
        let leaks = leaks(b);
        if leaks.is_empty() {
            return Ok(());
        }
        let some: Vec<String> = leaks.iter().step_by((leaks.len() / 4).max(1)).take(4).map(|(r, from, way)| format!("room {r} from {:.2?} towards {:.2?}", b.local(*from), Vec2::new(way.x * b.d.x + way.z * b.d.y, way.x * b.n.x + way.z * b.n.y))).collect();
        Err(format!("{} ways to see out: {}", leaks.len(), some.join("; ")))
    }

    /// A room of `b`'s over the rectangle from (`x`, `z`), so wide and so
    /// deep, on its ground floor.
    fn lot(x: f32, z: f32, wide: f32, deep: f32) -> Lot {
        Lot { outline: vec![Vec2::new(x, z), Vec2::new(x + wide, z), Vec2::new(x + wide, z + deep), Vec2::new(x, z + deep)], y: (0.0, 3.0), look: 0, door: None }
    }

    #[test]
    fn where_rooms_are_open_to_each_other_no_gap_is_left_in_their_walls() {
        // The hut, with no door, and a room against its side: as wide as
        // that side, narrower at either end or both, wider at either or
        // both. Walled off, and with the wall between them taken down,
        // there's no seeing out between the two rooms' walls. (Where one
        // room's wall went on past the other's, the face of the wall round
        // the corner stopped short of the other room's by that wall's
        // thickness: a slit the height of the room, with the sky in it.)
        for (from, to) in [(0.0, 5.0), (1.0, 4.0), (0.0, 3.0), (2.0, 5.0), (0.0, 6.5), (-1.0, 5.0), (-1.0, 6.0)] {
            let mut b = hut();
            b.links.clear();
            assert_eq!(sealed(&b), Ok(()));
            b.add_lot(&lot(6.0, from, 4.0, to - from)).unwrap();
            assert_eq!(sealed(&b), Ok(()), "walled, from {from} to {to}");
            b.open_wall(0, 1, Vec2::new(6.0, 2.5)).unwrap();
            assert_eq!(sealed(&b), Ok(()), "open, from {from} to {to}");
            assert!(clear(&b, (3.0, 1.2, 2.5), (8.0, 1.2, 2.5)));
        }
        // Where a wall between two rooms ends, at a corner the rooms
        // round it are open to each other about, its end is closed: four
        // rooms and a fifth, open to each other round the end of the wall
        // between the first two.
        let mut b = Building { rooms: Vec::new(), links: Vec::new(), ..hut() };
        b.rooms.extend([Room::rect((0.0, 4.0), (4.0, 8.0), (0.0, 3.0)), Room::rect((0.0, 4.0), (0.0, 4.0), (0.0, 3.0)), Room::rect((4.0, 8.0), (4.0, 8.0), (0.0, 3.0)), Room::rect((4.0, 6.0), (0.0, 4.0), (0.0, 3.0)), Room::rect((6.0, 8.0), (0.0, 4.0), (0.0, 3.0))]);
        b.links.extend([(2, 0), (2, 3), (1, 3)].map(|(a, b)| Link { a, b, at: Vec2::new(4.0, 4.0), way: Way::Open }));
        assert_eq!(sealed(&b), Ok(()), "round the end of a wall");
        assert!(!clear(&b, (2.0, 1.2, 5.0), (2.0, 1.2, 3.0)) && clear(&b, (2.0, 1.2, 5.0), (5.0, 1.2, 5.0)) && clear(&b, (5.0, 1.2, 5.0), (5.0, 1.2, 3.0)) && clear(&b, (5.0, 1.2, 3.0), (2.0, 1.2, 3.0)));
        // And so in a room cut up to put stairs in it (the floor beside
        // the flight is open to the floor at its foot and behind its
        // head, and walled off from the flight itself between them), a
        // room over it for the flight to come up into.
        let mut b = Building::lone(Vec3::new(5.0, 0.0, 0.0), Vec2::X, Vec2::Y, Vec3::new(10.0, 3.0, 8.0), look());
        b.links.clear();
        b.add_room(&Spot { room: 0, at: Vec2::new(5.0, 4.0), y: 3.0, on: On::Roof }, Vec3::new(3.0, 3.0, 3.0)).unwrap();
        let flight = b.flight_at(0, Vec2::new(1.0, 4.0), Vec2::Y, None).unwrap();
        b.add_stairs(0, &flight).unwrap();
        assert_eq!(sealed(&b), Ok(()), "stairs");
    }

    #[test]
    fn a_room_put_up_where_another_is_makes_one_room_with_it() {
        // Along the hut's side and 2 m into it: the two make a rectangle
        // between them, and the hut is that, the bigger; its door's still
        // its door, and a window in the wall that's gone is gone with it.
        let mut b = hut();
        let side = b.spot(Vec3::new(6.0, 1.5, 2.5), Vec3::X).unwrap();
        b.add_opening(0, OUTSIDE, side.at, Way::Window { w: WINDOW.0, sill: WINDOW.1, head: WINDOW.2, glass: true }).unwrap();
        assert_eq!(b.add_lot(&lot(4.0, 0.0, 6.0, 5.0)), Ok(0));
        assert_eq!((b.rooms.len(), b.links.len()), (1, 1), "{:?}", b.links);
        assert_eq!(b.rooms[0].outline, Room::rect((0.0, 10.0), (0.0, 5.0), (0.0, 3.0)).outline);
        assert!(clear(&b, (3.0, 1.2, -2.0), (3.0, 1.2, 2.0)) && clear(&b, (1.0, 1.2, 2.5), (9.0, 1.2, 2.5)) && !clear(&b, (9.0, 1.2, 2.5), (12.0, 1.2, 2.5)));
        // All of it where there's a room already: nothing to put up.
        assert!(b.add_lot(&lot(1.0, 1.0, 3.0, 3.0)).is_err() && b.rooms.len() == 1);
        // Over the hut's far corner, and out past it both ways: put up
        // round the hut, in two rooms, each open to the hut and to the
        // other, with nothing left standing in the corner where the three
        // meet (a way straight through it); and nothing to see out
        // through anywhere.
        let mut b = hut();
        b.links.clear();
        let first = b.add_lot(&lot(4.0, 3.0, 5.0, 5.0)).unwrap();
        assert_eq!((first, b.rooms.len()), (1, 3));
        assert!(b.open(0, 1) && b.open(0, 2) && b.open(1, 2), "{:?}", b.links);
        let floor: f32 = b.rooms.iter().map(|r| area(&r.outline)).sum();
        assert!((floor - (30.0 + 25.0 - 4.0)).abs() < 0.01, "{floor} m2 of floor");
        assert!(clear(&b, (5.6, 1.2, 4.6), (6.4, 1.2, 5.4)) && clear(&b, (3.0, 1.2, 2.5), (8.0, 1.2, 6.0)) && clear(&b, (8.0, 1.2, 4.0), (5.0, 1.2, 7.0)), "a post in the corner");
        assert!(!clear(&b, (5.0, 1.2, 7.0), (5.0, 1.2, 9.0)) && !clear(&b, (8.0, 1.2, 4.0), (10.0, 1.2, 4.0)));
        assert_eq!(sealed(&b), Ok(()));
        // (As high as the room it's one with, whatever it was to be.)
        let mut b = hut();
        b.add_lot(&Lot { y: (0.0, 4.5), ..lot(5.0, 1.0, 4.0, 3.0) }).unwrap();
        assert!(b.rooms[1].y == (0.0, 3.0) && b.open(0, 1));
        // Over the hut's front door: the way in is by a door straight
        // across the new part from where the old one was.
        let mut b = hut();
        b.add_lot(&lot(2.0, -3.0, 2.0, 4.0)).unwrap();
        assert!(b.links.iter().any(|l| (l.a, l.b) == (1, OUTSIDE) && matches!(l.way, Way::Door { .. }) && l.at.distance(Vec2::new(3.0, -3.0)) < 0.01), "{:?}", b.links);
        assert!(clear(&b, (3.0, 1.2, -5.0), (3.0, 1.2, 2.0)));
        // A room on the hut's roof is none of a room put up beside the
        // hut and over its edge: that one's on the ground, with the hut.
        let mut b = hut();
        let roof = b.spot(Vec3::new(2.0, 3.0, 2.0), Vec3::Y).unwrap();
        let upper = b.add_room(&roof, Vec3::new(4.0, 2.8, 4.0)).unwrap();
        // (The hut's door is still the hut's, under the room on its roof.)
        assert!(b.links.len() == 1 && b.links[0].a == 0 && clear(&b, (3.0, 1.2, -2.0), (3.0, 1.2, 2.0)) && !clear(&b, (3.0, 4.2, -2.0), (3.0, 4.2, 2.0)), "{:?}", b.links);
        let new = b.add_lot(&lot(5.0, 1.0, 4.0, 3.0)).unwrap();
        assert!(b.open(0, new) && !b.open(upper, new) && b.rooms[upper as usize].outline == hut().rooms[0].outline);
        // What's left of it that's too thin to be floor is left out.
        let mut b = hut();
        assert!(b.add_lot(&lot(5.0, 1.0, 1.4, 3.0)).is_err() && b.rooms.len() == 1);
    }

    #[test]
    fn rooms_put_up_and_opened_at_random_leave_nothing_to_see_out_through() {
        // Rooms put up about the hut and over it and each other (on the
        // grid of half metres, and off it), walls between them taken down
        // and doorways put in them: from inside, there's never a way to
        // see out between two walls, nor the back of one.
        let unit = |rng: &mut Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        for round in 0..36 {
            let mut rng = Rng::new(100 + round);
            let mut b = hut();
            b.links.clear();
            let mut done: Vec<String> = Vec::new();
            for _ in 0..7 {
                let snap = |v: f32| if round % 3 != 0 { (v * 2.0).round() * 0.5 } else { v };
                if rng.chance(0.75) {
                    let (x, z) = (snap(-5.0 + 14.0 * unit(&mut rng)), snap(-5.0 + 13.0 * unit(&mut rng)));
                    let (wide, deep) = (snap(1.5 + 5.0 * unit(&mut rng)), snap(1.5 + 5.0 * unit(&mut rng)));
                    done.push(format!("a room at {x}, {z}, {wide} by {deep}: {:?}", b.add_lot(&lot(x, z, wide, deep))));
                } else {
                    let r = rng.below(b.rooms.len());
                    let (a, dir, _, len) = b.side(r, rng.below(b.rooms[r].outline.len()));
                    let at = a + dir * (len * unit(&mut rng));
                    let to = (0..b.rooms[r].outline.len()).map(|k| b.beyond(r, k, (at - b.side(r, k).0).dot(b.side(r, k).1), 1.0)).find(|to| *to != OUTSIDE && b.rooms[*to as usize].holds(at, 0.01));
                    if let Some(to) = to {
                        let opened = if rng.chance(0.6) { b.open_wall(r as u32, to, at) } else { b.add_opening(r as u32, to, at, Way::Door { w: DOOR.0, h: DOOR.1 }) };
                        done.push(format!("{r} opened to {to} at {at}: {opened:?}"));
                    }
                }
                assert_eq!(sealed(&b), Ok(()), "round {round}, after {done:#?}");
                // (And no two rooms in the same place.)
                for (i, p) in b.rooms.iter().enumerate() {
                    assert!(!b.rooms[i + 1..].iter().any(|q| area(&common(&p.outline, &q.outline)) > 0.05), "round {round}: rooms overlap after {done:#?}");
                }
            }
        }
    }

    #[test]
    fn outside_walls_are_taken_down_one_after_another_and_put_back() {
        // The hut's back wall taken down, and then its side wall: both
        // are down. (The second used to be taken for the first, and
        // pointing at it put the first back up.)
        let mut b = hut();
        let (back, side, other) = (Vec2::new(4.5, 5.0), Vec2::new(6.0, 2.0), Vec2::new(0.0, 2.0));
        let (through_back, through_side) = (|b: &Building| clear(b, (4.5, 1.5, 3.0), (4.5, 1.5, 8.0)), |b: &Building| clear(b, (3.0, 1.5, 2.0), (9.0, 1.5, 2.0)));
        b.open_wall(0, OUTSIDE, back).unwrap();
        assert!(through_back(&b) && !through_side(&b));
        assert!(b.opening_at(0, OUTSIDE, side).is_none() && b.opening_at(0, OUTSIDE, other).is_none(), "the back wall's taken for another");
        assert!(b.opening_at(0, OUTSIDE, Vec2::new(0.4, 4.7)).is_some());
        b.open_wall(0, OUTSIDE, side).unwrap();
        assert!(through_back(&b) && through_side(&b) && b.open_wall(0, OUTSIDE, side + Vec2::Y).is_err());
        // (From top to bottom, and all along but for the corners.)
        assert!(clear(&b, (5.0, 2.6, 0.5), (8.0, 2.6, 0.5)) && clear(&b, (5.0, 0.2, 4.5), (8.0, 0.2, 4.5)) && !clear(&b, (5.9, 1.5, 4.0), (5.9, 1.5, 6.0)));
        // A window put in the wall across from the one that's down leaves
        // that one down; and so does one filled in.
        b.add_opening(0, OUTSIDE, other, Way::Window { w: WINDOW.0, sill: WINDOW.1, head: WINDOW.2, glass: false }).unwrap();
        assert!(through_back(&b) && through_side(&b) && clear(&b, (3.0, 1.5, 2.0), (-3.0, 1.5, 2.0)));
        assert!(b.fill(0, OUTSIDE, other) && through_back(&b) && through_side(&b) && !clear(&b, (3.0, 1.5, 2.0), (-3.0, 1.5, 2.0)));
        // Each is put back on its own: filled in as an opening is, or
        // walled up from inside ([`Building::open_to`] finds it by the
        // floor beside it).
        assert_eq!((b.open_to(0, Vec2::new(5.6, 3.0), 0.0, 0.6), b.open_to(0, Vec2::new(0.4, 3.0), 0.0, 0.6), b.open_to(0, Vec2::new(3.0, 2.5), 0.0, 0.6)), (Some(OUTSIDE), None, None));
        assert!(b.close_wall(0, OUTSIDE, Vec2::new(5.6, 3.0)) && through_back(&b) && !through_side(&b));
        assert!(!b.close_wall(0, OUTSIDE, Vec2::new(5.6, 3.0)));
        assert!(b.fill(0, OUTSIDE, Vec2::new(1.0, 5.0)) && !through_back(&b) && b.links.len() == 1, "{:?}", b.links);
        // A wall with a room against part of it: the stretch of it to
        // either side of that room comes down on its own.
        let mut b = hut();
        b.add_lot(&lot(6.0, 1.5, 3.0, 2.0)).unwrap();
        b.open_wall(0, OUTSIDE, Vec2::new(6.0, 0.6)).unwrap();
        assert!(clear(&b, (5.0, 1.5, 0.8), (8.0, 1.5, 0.8)) && !clear(&b, (5.0, 1.5, 4.3), (8.0, 1.5, 4.3)) && !clear(&b, (5.0, 1.5, 2.5), (7.0, 1.5, 2.5)));
        assert!(b.opening_at(0, OUTSIDE, Vec2::new(6.0, 4.5)).is_none() && b.opening_at(0, OUTSIDE, Vec2::new(6.0, 1.0)).is_some());
        b.open_wall(0, OUTSIDE, Vec2::new(6.0, 4.4)).unwrap();
        assert!(clear(&b, (5.0, 1.5, 0.8), (8.0, 1.5, 0.8)) && clear(&b, (5.0, 1.5, 4.3), (8.0, 1.5, 4.3)));
    }

    #[test]
    fn from_afar_a_wall_of_windows_is_its_frames_and_the_light_behind_them() {
        // An office storey, 12.8 m by 6.4: four bays of glass along the
        // front. From afar: each wall once in the facade with its windows
        // cut out, and once more, a wall's thickness in, as the rooms'
        // light; none of it in the facade as the texture has it.
        let glass = Look { outside: Walls { mat: Mat::Office, color: srgb(0.2, 0.3, 0.6), foot: 1.0, facade: Some((3.2, 3.5)) }, glazing: Some(OFFICE_GLASS), ..look() };
        let b = Building::lone(Vec3::new(6.4, 0.0, 0.0), Vec2::X, Vec2::Y, Vec3::new(12.8, 3.5, 6.4), glass);
        let mut far = Builder::default();
        b.build(&mut far, Detail::Far);
        let upright = |m: Mat| far.bufs[m as usize].indices.chunks(3).map(|t| [0, 1, 2].map(|i| Vec3::from_array(far.bufs[m as usize].positions[t[i] as usize]))).map(|[p, q, r]| (q - p).cross(r - p)).filter(|n| n.y.abs() < 1e-3).map(|n| n.length() * 0.5).sum::<f32>();
        let walls = 2.0 * (12.8 + 6.4) * 3.5;
        assert!((upright(Mat::OfficeCut) - (walls - DOOR.0 * DOOR.1)).abs() < 0.05 && (upright(Mat::Lamp) - walls).abs() < 0.05 && upright(Mat::Office) == 0.0, "{} cut, {} lit", upright(Mat::OfficeCut), upright(Mat::Lamp));
        let lit = &far.bufs[Mat::Lamp as usize];
        let front: Vec<f32> = lit.positions.iter().zip(&lit.normals).filter(|(_, n)| n[2] < -0.9).map(|(p, _)| p[2]).collect();
        assert!(front.len() == 4 && front.iter().all(|z| (z - THICK).abs() < 1e-4) && lit.colors.iter().all(|c| c[0] == FAR_ROOMS.red), "{front:?}");
        let (outside, afar) = wall_areas(&b);
        assert!((outside - afar).abs() < 0.05, "{afar} m2 of wall from afar, {outside} outside");
    }

    #[test]
    fn from_afar_no_wall_is_missing() {
        // Two rooms, one on the other, the lower a hair narrower: seen
        // from afar, the walls of both are there. (Joined up carelessly,
        // the lower was taken for more of the upper, and left out.)
        let mut b = Building { rooms: Vec::new(), links: Vec::new(), ..hut() };
        b.rooms.push(Room::rect((1e-6, 10.0), (0.0, 5.0), (0.0, 3.0)));
        b.rooms.push(Room::rect((0.0, 10.0), (0.0, 5.0), (3.0, 6.0)));
        let (outside, afar) = wall_areas(&b);
        assert!((outside - 180.0).abs() < 0.1 && (afar - outside).abs() < 0.1, "{afar} m2 of wall from afar, {outside} outside");
        // And so side by side, one a hair higher; and the walls are joined
        // up: as few rectangles as two boxes take.
        let mut b = Building { rooms: Vec::new(), links: Vec::new(), ..hut() };
        b.rooms.push(Room::rect((10.0, 20.0), (0.0, 5.0), (0.0, 3.0)));
        b.rooms.push(Room::rect((0.0, 10.0), (0.0, 5.0), (1e-6, 3.0)));
        let (outside, afar) = wall_areas(&b);
        assert!((outside - 150.0).abs() < 0.1 && (afar - outside).abs() < 0.1, "{afar} m2 of wall from afar, {outside} outside");
        let mut far = Builder::default();
        b.build(&mut far, Detail::Far);
        assert_eq!(far.bufs[Mat::Brick as usize].indices.len() / 6, 4, "walls not joined up");
        assert_eq!(joined(vec![(0.0, 4.0, 0.0, 3.0), (4.0, 9.0, 0.0, 3.0), (0.0, 9.0, 3.0, 6.0), (20.0, 22.0, 0.0, 3.0)]), vec![(0.0, 9.0, 0.0, 6.0), (20.0, 22.0, 0.0, 3.0)]);
        // Two as good as level with each other, or as good as in line,
        // that don't meet (and that sort the far one first: either side
        // of a thousandth): both are kept.
        let (a, c) = (0.4 / 1024.0, 0.6 / 1024.0);
        let covered = |rects: Vec<Rect>| joined(rects).iter().map(|r| (r.1 - r.0) * (r.3 - r.2)).sum::<f32>();
        assert!((covered(vec![(10.0, 20.0, 3.0 + a, 6.0), (0.0, 5.0, 3.0 + c, 6.0)]) - 45.0).abs() < 0.01);
        assert!((covered(vec![(a, 10.0, 3.0, 6.0), (c, 10.0, 0.0, 2.0)]) - 50.0).abs() < 0.01);
    }

    #[test]
    fn a_room_alone_has_walls_a_door_a_floor_and_a_roof() {
        let b = hut();
        // In at the door, not through the wall beside it, nor the back.
        assert!(clear(&b, (3.0, 1.2, -2.0), (3.0, 1.2, 2.0)), "the door's shut");
        assert!(!clear(&b, (1.0, 1.2, -2.0), (1.0, 1.2, 2.0)) && !clear(&b, (3.0, 1.2, 2.0), (3.0, 1.2, 7.0)), "a wall's open");
        // Not over the door; a floor underfoot and a roof overhead.
        assert!(!clear(&b, (3.0, 2.6, -2.0), (3.0, 2.6, 2.0)));
        assert!(!clear(&b, (3.0, 1.0, 2.5), (3.0, -1.0, 2.5)) && !clear(&b, (3.0, 1.0, 2.5), (3.0, 4.0, 2.5)));
        let (out, _) = built(&b);
        assert_eq!(out.lights.lamps.len(), 1, "about a lamp each 20 m²");
        assert_eq!(out.indoors.doors.len(), 1);
        // From afar: its outside alone, nothing solid, no lamps.
        let mut far = Builder::default();
        b.build(&mut far, Detail::Far);
        let tris = |b: &Builder| b.bufs.iter().map(|m| m.indices.len() / 3).sum::<usize>();
        assert!(far.collision.is_empty() && far.lights.lamps.is_empty() && far.panes.is_empty());
        assert!(tris(&far) >= 10 && tris(&far) * 3 < tris(&out), "{} triangles from afar, {} in full", tris(&far), tris(&out));
        // (Its door's drawn on it, dark, in a gap in the wall: 1 m by 2.2.)
        let dark: Vec<Vec3> = far.bufs[Mat::Plain as usize].positions.iter().zip(&far.bufs[Mat::Plain as usize].colors).filter(|(_, c)| c[0] < 0.03).map(|(p, _)| Vec3::from_array(*p)).collect();
        assert!(dark.len() == 4 && dark.iter().all(|p| p.z.abs() < 1e-4 && (p.x - 3.0).abs() < 0.51 && p.y <= 2.21), "{dark:?}");
        let (outside, afar) = wall_areas(&b);
        assert!((outside - afar).abs() < 0.01, "{afar} m2 of wall from afar, {outside} outside");
    }

    #[test]
    fn pointing_at_a_building_finds_the_room_and_the_wall() {
        let mut b = hut();
        // Its back wall from inside and from outside; its floor; its roof.
        let inside = b.spot(Vec3::new(2.0, 1.0, 4.7), Vec3::NEG_Z).expect("the back wall, inside");
        let outside = b.spot(Vec3::new(2.0, 1.0, 5.0), Vec3::Z).expect("the back wall, outside");
        for spot in [inside, outside] {
            assert_eq!((spot.room, spot.on), (0, On::Wall { side: 2, to: OUTSIDE }), "{spot:?}");
        }
        assert_eq!(b.spot(Vec3::new(2.0, 0.02, 2.0), Vec3::Y).map(|s| s.on), Some(On::Floor));
        assert_eq!(b.spot(Vec3::new(2.0, 3.0, 2.0), Vec3::Y).map(|s| s.on), Some(On::Roof));
        assert_eq!(b.spot(Vec3::new(2.0, 2.75, 2.0), Vec3::NEG_Y).map(|s| s.on), Some(On::Ceiling));
        // With a room put up behind it: the wall between them is the
        // other's side, from either room.
        let new = b.add_room(&outside, Vec3::new(4.0, 3.0, 4.0)).expect("a room behind");
        let from_first = b.spot(Vec3::new(1.0, 1.0, 4.925), Vec3::NEG_Z).expect("the wall between");
        let from_new = b.spot(Vec3::new(1.0, 1.0, 5.075), Vec3::Z).expect("the wall between");
        assert_eq!((from_first.room, from_first.on), (0, On::Wall { side: 2, to: new }));
        assert!(from_new.room == new && matches!(from_new.on, On::Wall { to: 0, .. }), "{from_new:?}");
    }

    #[test]
    fn rooms_are_put_up_against_walls_and_on_roofs_and_taken_away() {
        let mut b = hut();
        let back = b.spot(Vec3::new(2.0, 1.0, 5.0), Vec3::Z).unwrap();
        let new = b.add_room(&back, Vec3::new(4.0, 3.0, 4.0)).unwrap();
        // Through the doorway between them, where the wall was pointed
        // at; not beside it; and the new room's own back wall is shut.
        assert!(clear(&b, (2.0, 1.2, 2.0), (2.0, 1.2, 8.0)), "no doorway into the new room");
        assert!(!clear(&b, (0.6, 1.2, 2.0), (0.6, 1.2, 8.0)) && !clear(&b, (2.0, 1.2, 8.0), (2.0, 1.2, 11.0)));
        // (The wall between them is thin on the new room's side; on the
        // first's, as thick as the rest of that wall, still an outside one
        // beside the new room.)
        let (_, mut world) = built(&b);
        let hit = world.ray(Vec3::new(2.5, 1.2, 8.0), Vec3::new(2.5, 1.2, 2.0)).unwrap();
        assert!((8.0 - 6.0 * hit.t - (5.0 + PARTITION * 0.5)).abs() < 0.01, "the wall between at {}", 8.0 - 6.0 * hit.t);
        // Another can't go where that one is; one can go on the roof.
        assert!(b.add_room(&back, Vec3::new(3.0, 3.0, 3.0)).is_err());
        let roof = b.spot(Vec3::new(2.0, 3.0, 2.0), Vec3::Y).unwrap();
        let upper = b.add_room(&roof, Vec3::new(4.0, 2.8, 4.0)).unwrap();
        assert_eq!(b.rooms[upper as usize].y, (3.0, 5.8));
        assert!(!clear(&b, (2.0, 4.0, 2.0), (2.0, 4.0, -2.0)) && !clear(&b, (2.0, 4.0, 2.0), (2.0, 7.0, 2.0)), "the room on the roof is open");
        // One built over the first's front door: the way in is through
        // the new room now, by a door straight across it from the old one
        // (which is the doorway between them, or was walled over).
        let mut fronted = hut();
        let front = fronted.spot(Vec3::new(1.5, 1.0, 0.0), Vec3::NEG_Z).unwrap();
        let porch = fronted.add_room(&front, Vec3::new(4.0, 3.0, 4.0)).unwrap();
        assert!(fronted.links.iter().any(|l| (l.a, l.b) == (porch, OUTSIDE) && matches!(l.way, Way::Door { .. }) && l.at.distance(Vec2::new(3.0, -4.0)) < 0.01), "{:?}", fronted.links);
        assert!(clear(&fronted, (3.0, 1.2, -6.0), (3.0, 1.2, -2.0)) && clear(&fronted, (1.75, 1.2, -2.0), (1.75, 1.2, 2.0)), "no way in");
        // (A room begun beside it is none of its own; one begun where it
        // has a room is, on that room's floor and as high; over its roof,
        // none of its own.)
        assert!(fronted.lot_over(&[Vec3::new(7.0, 0.0, 0.0), Vec3::new(9.0, 0.0, 0.0), Vec3::new(9.0, 0.0, 3.0), Vec3::new(7.0, 0.0, 3.0)], (0.0, 3.0)).is_none());
        let over = fronted.lot_over(&[Vec3::new(5.0, 0.0, 3.0), Vec3::new(5.0, 0.0, 6.0), Vec3::new(9.0, 0.0, 6.0), Vec3::new(9.0, 0.0, 3.0)], (1.0, 4.5)).expect("in the way");
        assert!(over.y == (0.0, 3.0) && signed_area(&over.outline) > 11.9, "{over:?}");
        assert!(fronted.lot_over(&[Vec3::new(5.0, 0.0, 3.0), Vec3::new(5.0, 0.0, 6.0), Vec3::new(9.0, 0.0, 6.0), Vec3::new(9.0, 0.0, 3.0)], (3.0, 6.0)).is_none());
        // Taken away again, the first is as it was: an outside wall behind.
        b.remove_room(upper);
        b.remove_room(new);
        assert_eq!(b.rooms.len(), 1);
        assert!(b.links.iter().all(|l| l.b == OUTSIDE), "{:?}", b.links);
        assert!(!clear(&b, (2.0, 1.2, 2.0), (2.0, 1.2, 8.0)));
        let hit = built(&b).1.ray(Vec3::new(2.0, 1.2, 2.0), Vec3::new(2.0, 1.2, 8.0)).unwrap();
        assert!((2.0 + 6.0 * hit.t - (5.0 - THICK)).abs() < 0.01);
    }

    #[test]
    fn stairs_are_put_in_a_room_up_onto_its_roof_and_one_flight_on_another() {
        let mut b = hut();
        // Pointed at near the back wall, facing along it towards x = 0:
        // along that wall, rising that way, as steep as there's room for.
        let flight = b.flight_at(0, Vec2::new(3.5, 4.0), Vec2::NEG_X, None).expect("room for stairs");
        let (wide, from, to) = (STAIR + THICK + PARTITION * 0.5, 6.0 - LANDING, LANDING);
        let corners = [Vec2::new(from, 5.0), Vec2::new(to, 5.0), Vec2::new(to, 5.0 - wide), Vec2::new(from, 5.0 - wide)];
        assert!(flight.outline.len() == 4 && flight.outline.iter().zip(corners).all(|(c, want)| c.distance(want) < 1e-4) && (flight.head, flight.y) == (1, (0.0, 3.0)), "{flight:?}");
        let stairs = b.add_stairs(0, &flight).unwrap();
        assert!(b.rooms.len() == 4 && b.rooms[stairs as usize].kind == Use::Stairs { head: 1 } && b.rooms[stairs as usize].outline == flight.outline, "{:?}", b.rooms);
        assert!(b.links.iter().any(|l| l.a == stairs && l.b == OUTSIDE && l.way == Way::Flight));
        // (Its door's still the way in: with the floor beside the stairs.)
        assert!(clear(&b, (3.0, 1.2, -2.0), (3.0, 1.2, 2.0)));
        // Halfway along it, it's halfway up; walled off from the room
        // beside it, open at its foot and behind its head; and it comes up
        // through the roof, which is whole elsewhere.
        let (out, mut world) = built(&b);
        let hit = world.ray(Vec3::new(3.0, 2.9, 4.1), Vec3::new(3.0, -1.0, 4.1)).unwrap();
        assert!((2.9 - 3.9 * hit.t - 1.5).abs() < 0.05, "the flight's at {} there", 2.9 - 3.9 * hit.t);
        assert!(!clear(&b, (3.0, 0.5, 4.1), (3.0, 0.5, 2.0)) && clear(&b, (5.2, 1.0, 4.1), (5.2, 1.0, 2.0)) && clear(&b, (0.8, 1.0, 4.1), (0.8, 1.0, 2.0)));
        assert!(clear(&b, (1.8, 5.0, 4.1), (1.8, 2.9, 4.1)) && !clear(&b, (3.0, 5.0, 2.0), (3.0, 2.5, 2.0)));
        // (Stepped onto from the floor at its foot; seen in under from
        // behind its head.)
        assert!(clear(&b, (5.2, 0.8, 4.1), (4.3, 0.8, 4.1)) && clear(&b, (0.8, 0.5, 4.1), (1.8, 0.5, 4.1)), "walled off at its foot or its head");
        // There's a way up it for whoever walks, onto the roof.
        assert!(out.indoors.edges.iter().any(|e| e.3 == STAIR) && out.indoors.pending.len() == 1, "{} edges", out.indoors.edges.len());
        // A room put on the roof is over the whole of the floor below, cut
        // up as it is; the flight comes up through its floor.
        let roof = b.spot(Vec3::new(3.0, 3.0, 2.0), Vec3::Y).unwrap();
        let upper = b.add_room(&roof, Vec3::new(4.0, 3.0, 4.0)).unwrap();
        let (lo, hi) = b.rooms[upper as usize].outline.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        assert!(lo.abs().max_element() < 1e-3 && (hi - Vec2::new(6.0, 5.0)).abs().max_element() < 1e-3, "{:?}", b.rooms[upper as usize].outline);
        assert!(clear(&b, (1.8, 4.5, 4.1), (1.8, 2.9, 4.1)) && !clear(&b, (3.0, 4.5, 2.0), (3.0, 2.5, 2.0)) && !clear(&b, (3.0, 4.5, 2.0), (3.0, 7.0, 2.0)));
        let (out, _) = built(&b);
        assert!(out.indoors.edges.iter().any(|e| e.3 == STAIR), "no way up into the room above");
        // The next flight: pointed at where the first comes up, it's on
        // top of it, the same way up whichever way's faced; pointed at
        // beside there, along another wall.
        let other = b.flight_at(upper, Vec2::new(5.5, 3.2), Vec2::X, None).unwrap();
        assert!(other.outline.iter().all(|c| c.y < 1.6), "{:?}", other.outline);
        let next = b.flight_at(upper, Vec2::new(3.0, 4.2), Vec2::X, None).unwrap();
        assert_eq!((&next.outline, next.head, next.y), (&flight.outline, 1, (3.0, 6.0)));
        let over = b.add_stairs(upper, &next).unwrap();
        let (_, mut world) = built(&b);
        let hit = world.ray(Vec3::new(3.0, 5.9, 4.1), Vec3::new(3.0, 2.0, 4.1)).unwrap();
        assert!((5.9 - 3.9 * hit.t - 4.5).abs() < 0.05, "the upper flight's at {} there", 5.9 - 3.9 * hit.t);
        // (Up the first, the floor behind its head is there to step off
        // onto.)
        assert!(!clear(&b, (0.8, 4.0, 4.1), (0.8, 2.0, 4.1)));
        // Taken out, the upper's a room again; there are none to take out of
        // a room that has none, and none go in a room of stairs, or one
        // too small.
        assert!(b.flight_at(over, Vec2::new(3.0, 4.2), Vec2::X, None).is_err());
        assert!(b.remove_stairs(over) && b.rooms[over as usize].kind == Use::Room && !b.remove_stairs(over));
        assert!(!b.links.iter().any(|l| l.a == over && l.way == Way::Flight) && b.links.iter().filter(|l| l.way == Way::Flight).count() == 1);
        let small = Building::lone(Vec3::ZERO, Vec2::X, Vec2::Y, Vec3::new(4.0, 3.0, 4.0), look());
        assert!(small.flight_at(0, Vec2::new(1.0, 1.0), Vec2::Y, None).is_err());
        // On the grid, its ends are on the half metres.
        let squared = Building::lone(Vec3::ZERO, Vec2::X, Vec2::Y, Vec3::new(8.3, 3.0, 9.3), look()).flight_at(0, Vec2::new(0.7, 4.6), Vec2::Y, Some(0.5)).unwrap();
        assert!(squared.outline.iter().all(|c| ((c.y * 2.0).round() - c.y * 2.0).abs() < 1e-3), "{:?}", squared.outline);
    }

    #[test]
    fn walls_doorways_and_windows_are_put_in_and_taken_out() {
        let mut b = hut();
        // A wall across the room, from front to back, 2.5 m along.
        let new = b.split(0, Vec2::new(2.5, 2.0), Vec2::Y).expect("a wall across");
        assert_eq!(b.rooms.len(), 2);
        let across = |b: &Building| clear(b, (1.0, 1.2, 2.5), (5.0, 1.2, 2.5));
        assert!(!across(&b), "no wall");
        // (The door, in the middle of the front, went with the room it's in.)
        let door = b.links.iter().find(|l| matches!(l.way, Way::Door { .. })).unwrap();
        let wide = if b.rooms[0].outline.iter().any(|p| p.x > 5.0) { 0 } else { new };
        assert_eq!(door.a, wide);
        assert!(clear(&b, (3.0, 1.2, -2.0), (3.0, 1.2, 2.0)));
        // A doorway in it; filled in again; the wall taken down, and put back.
        b.add_opening(0, new, Vec2::new(2.5, 2.5), Way::Door { w: DOOR.0, h: DOOR.1 }).unwrap();
        assert!(across(&b) && !clear(&b, (1.0, 1.2, 4.2), (5.0, 1.2, 4.2)) && !clear(&b, (1.0, 2.5, 2.5), (5.0, 2.5, 2.5)));
        assert!(b.fill(0, new, Vec2::new(2.5, 2.8)) && !across(&b));
        assert!(!b.fill(0, new, Vec2::new(2.5, 2.8)));
        b.open_wall(0, new, Vec2::new(2.5, 2.5)).unwrap();
        assert!(across(&b) && clear(&b, (1.0, 2.5, 4.2), (5.0, 2.5, 4.2)) && b.open_wall(0, new, Vec2::new(2.5, 2.5)).is_err());
        assert!(b.close_wall(0, new, Vec2::new(2.5, 2.5)) && !across(&b));
        // A window in the back wall: glass in it, and through that, the
        // outside; none beside it. Filled in, a wall again.
        let room = b.spot(Vec3::new(4.5, 1.5, 4.7), Vec3::NEG_Z).unwrap();
        let On::Wall { to, .. } = room.on else { panic!("{room:?}") };
        b.add_opening(room.room, to, room.at, Way::Window { w: WINDOW.0, sill: WINDOW.1, head: WINDOW.2, glass: true }).unwrap();
        let (out, mut world) = built(&b);
        assert_eq!(out.panes.len(), 1);
        let (from, through) = (Vec3::new(4.5, 1.5, 3.0), Vec3::new(4.5, 1.5, 8.0));
        assert!(world.ray(from, through).is_some_and(|h| h.tri.and_then(|t| world.pane_of(t)).is_some()) && world.ray_past_glass(from, through).is_none());
        assert!(!clear(&b, (4.5, 0.5, 3.0), (4.5, 0.5, 8.0)) && !clear(&b, (4.5, 2.5, 3.0), (4.5, 2.5, 8.0)));
        assert!(b.fill(room.room, to, room.at));
        assert!(built(&b).0.panes.is_empty() && !clear(&b, (4.5, 1.5, 3.0), (4.5, 1.5, 8.0)));
        // An outside wall taken down: open all along it, to the ceiling.
        b.open_wall(room.room, OUTSIDE, room.at).unwrap();
        assert!(clear(&b, (4.5, 1.5, 3.0), (4.5, 1.5, 8.0)) && clear(&b, (5.3, 2.5, 3.0), (5.3, 2.5, 8.0)));
        // Too near a wall, there's no room for another.
        assert!(b.split(0, Vec2::new(0.4, 2.0), Vec2::Y).is_err());
    }

    #[test]
    fn a_building_changed_any_way_is_still_sound() {
        // A planned block of flats, with rooms put up, taken away, walled
        // across and opened up at random: built in full and from afar each
        // time, every mesh whole, every lamp in its space, the ways about
        // it laid.
        let s = crate::interior::Shell {
            o: Vec2::new(10.0, 5.0),
            d: Vec2::new(0.6, 0.8),
            n: Vec2::new(-0.8, 0.6),
            w: 17.0,
            dep: 12.0,
            storeys: 3,
            storey: 3.0,
            base: 0.0,
            outside: Walls { mat: Mat::Flats, color: srgb(0.9, 0.9, 0.9), foot: 0.8, facade: Some((3.2, 3.0)) },
            glazing: Some(FLATS_GLASS),
            plaster: srgb(0.9, 0.9, 0.86),
            floor: (Mat::Planks, srgb(0.6, 0.45, 0.3)),
            finish: Finish::PLAIN,
            flat_roof: Some((Mat::Plain, srgb(0.5, 0.5, 0.5))),
            door_side: 0,
            wide_door: false,
            stairs: true,
        };
        let mut rng = Rng::new(11);
        let mut b = crate::interior::plan(&s, &mut rng);
        let unit = |rng: &mut Rng| (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        let (mut done, mut refused) = ([0; 6], 0);
        for step in 0..160 {
            if b.rooms.is_empty() {
                break;
            }
            let r = rng.below(b.rooms.len());
            let room = b.rooms[r].clone();
            let k = rng.below(room.outline.len());
            let (a, dir, out, len) = b.side(r, k);
            let (t, y) = (len * unit(&mut rng), room.y.0 + 1.2);
            let to = b.beyond(r, k, t, y);
            let on_wall = Spot { room: r as u32, at: a + dir * t, y, on: On::Wall { side: k as u8, to } };
            let what = rng.below(6);
            let ok = match what {
                0 => b.add_room(&on_wall, Vec3::new(3.0 + 3.0 * unit(&mut rng), 3.0, 3.0 + 2.0 * unit(&mut rng))).is_ok(),
                1 => b.split(r as u32, room.middle() + out * (unit(&mut rng) - 0.5), if rng.chance(0.5) { dir } else { out }).is_ok(),
                2 => b.add_opening(r as u32, to, a + dir * t, Way::Door { w: DOOR.0, h: DOOR.1 }).is_ok(),
                3 => b.add_opening(r as u32, to, a + dir * t, Way::Window { w: WINDOW.0, sill: WINDOW.1, head: WINDOW.2, glass: rng.chance(0.7) }).is_ok(),
                4 => b.fill(r as u32, to, a + dir * t) || b.open_wall(r as u32, to, a + dir * t).is_ok(),
                _ if step % 3 == 0 => {
                    b.remove_room(r as u32);
                    true
                }
                _ => b.add_room(&Spot { on: On::Roof, ..on_wall }, Vec3::new(3.0, 2.8, 3.0)).is_ok(),
            };
            match ok {
                true => done[what] += 1,
                false => refused += 1,
            }
            let raised = b.raise();
            for (label, meshes) in [("in full", &raised.meshes), ("from afar", &raised.far)] {
                for (mat, buf) in meshes {
                    let n = buf.positions.len();
                    assert!(buf.normals.len() == n && buf.uvs.len() == n && buf.colors.len() == n, "step {step}: ragged mesh {mat:?} {label}");
                    assert!(buf.indices.iter().all(|i| (*i as usize) < n) && buf.indices.len() % 3 == 0, "step {step}: {mat:?} {label}");
                    assert!(buf.positions.iter().flatten().chain(buf.uvs.iter().flatten()).all(|v| v.is_finite()), "step {step}: NaN in {mat:?} {label}");
                    assert!(buf.normals.iter().all(|v| (Vec3::from_array(*v).length() - 1.0).abs() < 1e-3), "step {step}: bad normal in {mat:?} {label}");
                }
            }
            assert!(raised.collision.iter().flatten().all(|p| p.is_finite()), "step {step}");
            // (From afar, all its outside walls are there.)
            let (outside, afar) = wall_areas(&b);
            assert!((outside - afar).abs() < 0.05 + outside * 1e-4, "step {step}: {afar} m2 of wall from afar, {outside} outside");
            assert!(raised.indoors.edges.iter().all(|(a, c, ..)| (*a as usize) < raised.indoors.nodes.len() && (*c as usize) < raised.indoors.nodes.len()));
            let n = b.rooms.len() as u32;
            assert!(b.links.iter().all(|l| (l.a < n || l.a == OUTSIDE) && (l.b < n || l.b == OUTSIDE)), "step {step}: a link to no room");
            // (No two rooms in the same place.)
            for (i, p) in b.rooms.iter().enumerate() {
                assert!(!b.rooms[i + 1..].iter().any(|q| p.y.0 < q.y.1 - 1e-3 && q.y.0 < p.y.1 - 1e-3 && area(&common(&p.outline, &q.outline)) > 0.05), "step {step}: rooms overlap");
            }
        }
        assert!(done.iter().all(|n| *n >= 3), "{done:?} done, {refused} refused");
    }
}
