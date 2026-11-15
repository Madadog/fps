//! Buildings that can be gone into: a rectangular shell of walls a storey
//! high after storey, a door at the front, floors with rooms off a
//! corridor, and stairs up through them all (to the roof, if it's flat).
//! A shell may start above the ground ([`Shell::base`]): a stepped tower's
//! upper tiers stand on the roof below, and a room on a roof (a plant room,
//! a hut) is a one-storey shell with no stairs, gone into from the roof.
//!
//! A round tower ([`Round`], [`build_round`]) is a polygon of facets, each
//! with one bay of the facade storey by storey (its window glazed and lined
//! through to the inside face, the margins by the corners walled over),
//! the door in the facet facing the street; its floors are the polygon
//! with the stairwell cut out; in the middle, a rectangular core of the
//! same stairs and a corridor beside them, up to the roof; partitions run
//! out from the core to some of the corners, a doorway in each, for rooms
//! like slices round it. Its crown is a room on its roof, the stairs coming
//! up inside it, a door out onto the roof.
//!
//! Outside, a shell's sides have its facade's texture, storey by storey and
//! bay by bay: with the window cut out of it (an opening, solid only round
//! it), and a pane of glass in it ([`super::mesh::Pane`]: tinted,
//! see-through from either side, solid till it's broken), wherever the
//! inside has that window; else walled over (by the corners, where the
//! walls meet, and by the door). Inside, each wall has its own
//! face a wall's thickness in, with gaps where the windows are, lined round
//! their edges, the glass halfway through. (Both faces are solid to walk
//! into.) The walls between rooms meet the outside ones between windows,
//! never across one.
//!
//! The stairs are one straight flight a storey, all stacked in a strip
//! along the left-hand wall (seen from the front), walled off from the
//! rooms: each flight starts at the strip's front end and comes up at its
//! back end onto the floor above, a storey over the start of the next.
//! Their sides are closed (they're seen through the windows beside them),
//! and the outside wall's inner face goes on up through each floor's
//! thickness over them. Beside the strip runs the corridor, front to back;
//! the rooms are off its other side, each with a doorway onto it.
//!
//! Each building lays its ways about as it goes ([`super::floorplan`]):
//! storey by storey, up the flights, out of the door, over its roof; a
//! crown plans round the stairs coming up into it from the tower below.
//!
//! Inside, a building's done in a [`Finish`] that suits its kind (plaster,
//! wallpaper or bare concrete; carpet, boards, parquet or tiles; suspended
//! panels overhead in offices), and lit by lamps hung from its ceilings
//! ([`Fixture`]): a strip at the foot of each flight, more along the
//! corridors, and about one each 20 m² in every room, each lighting its own
//! space ([`super::lighting`]).

use bevy::color::LinearRgba;
use bevy::math::{Vec2, Vec3};

use super::floorplan::{Floor, Wall, found};
use super::lighting::{Lamp, Space};
use super::mesh::{Builder, Mat, Uv, Walls, at, mix, rand, scale, srgb};
use crate::maze::Rng;

/// The walls' thickness (outside), and the partitions'.
pub const THICK: f32 = 0.3;
const PARTITION: f32 = 0.15;
/// Floors' thickness.
const SLAB: f32 = 0.25;
/// The stairs' width, and how steep they are (rise over run).
const STAIR: f32 = 1.2;
const PITCH: f32 = 0.72;
/// Treads no higher than this (m).
const RISER: f32 = 0.19;
/// The corridor's width, beside the stairs.
const CORRIDOR: f32 = 1.4;
/// Doorways: width, height; the front door's.
const DOOR: (f32, f32) = (1.0, 2.2);
const ENTRANCE: (f32, f32) = (1.8, 2.5);
/// The railing round the stairwell on a roof.
const RAIL: f32 = 1.05;
/// Rooms no smaller than this each way (m).
const ROOM: f32 = 3.2;

/// Where a facade's texture has its windows: across each bay, and up each
/// storey (as shares of them).
#[derive(Clone, Copy, Debug)]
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
/// its floors ([`Shell::plaster`], [`Shell::floor`]): its walls, its
/// ceilings, a room on each storey floored otherwise (tiled: a kitchen,
/// a bathroom), if any is, and its lamps. The stairs are bare concrete,
/// their landings tiled, and lit by strips, whatever the rest.
#[derive(Clone, Copy, Debug)]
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

/// A rectangle in a shell's frame: from, to along the front; from, to in
/// from it.
type Rect = ((f32, f32), (f32, f32));

/// The stairs' treads (concrete) and their landings' tiles.
const TREADS: (Mat, f32, f32, f32) = (Mat::Concrete, 0.66, 0.65, 0.63);
const LANDINGS: (Mat, f32, f32, f32) = (Mat::Ceramic, 0.8, 0.78, 0.74);

/// A building to be gone into.
#[derive(Clone, Copy)]
pub struct Shell {
    /// Front left corner (seen from the street), along the front, and
    /// into the building from it, and its size those ways.
    pub o: Vec2,
    pub d: Vec2,
    pub n: Vec2,
    pub w: f32,
    pub dep: f32,
    /// How many storeys, how high each is (floor to floor), from what
    /// height its ground floor is (usually the ground).
    pub storeys: usize,
    pub storey: f32,
    pub base: f32,
    /// What it looks like outside (its facade's bays should be a storey
    /// high), and where the windows are in it (none: blank walls).
    pub outside: Walls,
    pub glazing: Option<Glazing>,
    /// Inside: the walls' and ceilings' colour, the floors, and what the
    /// walls and ceilings are.
    pub plaster: LinearRgba,
    pub floor: (Mat, LinearRgba),
    pub finish: Finish,
    /// The roof: flat (the stairs come up through it), or left open for
    /// something else to go on (closed over the top storey by a ceiling).
    pub flat_roof: Option<(Mat, LinearRgba)>,
    /// The way in: in the middle of the front (0) or the back (2); a big
    /// one (a warehouse's) or a door.
    pub door_side: usize,
    pub wide_door: bool,
    /// Stairs up through it (none in a room on a roof, gone into from the
    /// roof itself).
    pub stairs: bool,
}

/// What [`build`] made, for the count; and the node where its last flight
/// comes up onto its roof, if it has one, and the well it comes up through
/// (across), for a crown over it to plan round.
#[derive(Default)]
pub struct Made {
    pub rooms: usize,
    pub flights: usize,
    pub head: Option<(u32, [Vec2; 4])>,
}

impl Shell {
    fn d3(&self) -> Vec3 {
        at(self.d, 0.0)
    }

    fn n3(&self) -> Vec3 {
        at(self.n, 0.0)
    }

    /// The point `u` along the front, `v` in from it, at height `y`.
    fn p(&self, u: f32, y: f32, v: f32) -> Vec3 {
        at(self.o + self.d * u + self.n * v, y)
    }

    fn height(&self) -> f32 {
        self.storeys as f32 * self.storey
    }

    /// The stair strip, along the inside of the left wall: (from, to) in
    /// from the front. None if there's no room for it (or no need).
    fn stairs(&self) -> Option<(f32, f32)> {
        let run = self.storey / PITCH;
        let flights = self.flights();
        if !self.stairs || flights == 0 || self.dep < 2.0 * THICK + run + 2.0 || self.w < 2.0 * THICK + STAIR + CORRIDOR + 1.0 {
            return None;
        }
        // Room to step on at the front, and off at the back.
        let from = (self.dep - THICK - run - 1.1).clamp(THICK + 1.0, THICK + 1.3);
        Some((from, from + run))
    }

    /// How many flights: one for each storey above the ground floor, and
    /// one more up onto a flat roof.
    fn flights(&self) -> usize {
        self.storeys - 1 + self.flat_roof.is_some() as usize
    }
}

/// A storey's slab over `u` × `v` (in `s`'s frame) from `y0` up to `y1`:
/// its underside (the ceiling below, drawn darker) and its sides; its top
/// solid, not drawn (the floor laid on it is what's seen).
fn slab(b: &mut Builder, s: &Shell, (u0, u1): (f32, f32), (y0, y1): (f32, f32), (v0, v1): (f32, f32), mat: Mat, color: LinearRgba) {
    if u1 - u0 < 1e-3 || y1 - y0 < 1e-3 || v1 - v0 < 1e-3 {
        return;
    }
    let p = |u: f32, y: f32, v: f32| s.p(u, y, v);
    b.poly(mat, &[p(u0, y0, v0), p(u1, y0, v0), p(u1, y0, v1), p(u0, y0, v1)], Vec3::NEG_Y, scale(color, 0.6), Uv::World, true);
    for (a, c, out) in [((u0, v0), (u1, v0), -s.n3()), ((u1, v0), (u1, v1), s.d3()), ((u1, v1), (u0, v1), s.n3()), ((u0, v1), (u0, v0), -s.d3())] {
        b.poly(mat, &[p(a.0, y0, a.1), p(c.0, y0, c.1), p(c.0, y1, c.1), p(a.0, y1, a.1)], out, scale(color, 0.85), Uv::World, true);
    }
    b.collide(&[p(u0, y1, v0), p(u1, y1, v0), p(u1, y1, v1), p(u0, y1, v1)], Vec3::Y);
}

/// A thin wall from `a` to `c` (in the shell's frame: (along, in)) between
/// heights `ys`, with doorways (from, to along it, and how high), done in
/// `(mat, color)`.
fn partition(b: &mut Builder, s: &Shell, (a, c): (Vec2, Vec2), (y0, y1): (f32, f32), doors: &[(f32, f32, f32)], (mat, color): (Mat, LinearRgba)) {
    let len = a.distance(c);
    let Some(dir) = (c - a).try_normalize() else { return };
    // (For the plan of the floor it stands on.)
    let across = |p: Vec2| Vec2::new(s.p(p.x, 0.0, p.y).x, s.p(p.x, 0.0, p.y).z);
    b.indoors.walls.push(Wall { a: across(a), b: across(c), y: (y0, y1), gaps: doors.to_vec() });
    let side = dir.perp() * (PARTITION * 0.5);
    let piece = |b: &mut Builder, t0: f32, t1: f32, h0: f32, h1: f32| {
        if t1 - t0 < 1e-3 || h1 - h0 < 1e-3 {
            return;
        }
        let m = a + dir * ((t0 + t1) * 0.5);
        let centre = s.p(m.x, (h0 + h1) * 0.5, m.y);
        let along = s.d3() * dir.x + s.n3() * dir.y;
        let across = s.d3() * side.x + s.n3() * side.y;
        b.obox(mat, centre, along * ((t1 - t0) * 0.5), Vec3::Y * ((h1 - h0) * 0.5), across, color, true);
    };
    let mut t = 0.0;
    let mut doors: Vec<(f32, f32, f32)> = doors.iter().map(|&(t0, t1, h)| (t0.max(0.0), t1.min(len), h)).filter(|d| d.1 > d.0).collect();
    doors.sort_by(|p, q| p.0.total_cmp(&q.0));
    for (t0, t1, h) in doors {
        piece(b, t, t0, y0, y1);
        piece(b, t0, t1, (y0 + h).min(y1), y1);
        t = t1;
    }
    piece(b, t, len, y0, y1);
}

/// The stairs in the strip `strip` across, from `v0` to `v1` in (in `s`'s
/// frame): `count` flights, one a storey from the ground floor up, treads
/// and risers to be seen (and their sides), a ramp to walk on, walled off
/// from the corridor; on a top storey with no flight up from it, the well
/// the last comes up through walled and railed off. How many flights.
fn climb(b: &mut Builder, s: &Shell, strip: (f32, f32), (v0, v1): (f32, f32), count: usize) -> usize {
    let steps = (s.storey / RISER).ceil() as usize;
    let (concrete, tread) = (TREADS.0, srgb(TREADS.1, TREADS.2, TREADS.3));
    let under = scale(tread, 0.95);
    // (The walls round them bare too.)
    let stairwell = (Mat::Concrete, scale(s.plaster, 0.9));
    for k in 0..count {
        let y = s.base + k as f32 * s.storey;
        for j in 0..steps {
            let (f0, f1) = (j as f32 / steps as f32, (j + 1) as f32 / steps as f32);
            let (va, vb) = (v0 + (v1 - v0) * f0, v0 + (v1 - v0) * f1);
            // (Each tread's middle on the slope walked up.)
            let rise = |j: f32| y + s.storey * ((j + 0.5) / steps as f32).clamp(0.0, 1.0);
            let (ya, yb) = (if j == 0 { y } else { rise(j as f32 - 1.0) }, rise(j as f32));
            b.poly(concrete, &[s.p(strip.0, yb, va), s.p(strip.1, yb, va), s.p(strip.1, yb, vb), s.p(strip.0, yb, vb)], Vec3::Y, tread, Uv::World, false);
            b.poly(concrete, &[s.p(strip.0, ya, va), s.p(strip.1, ya, va), s.p(strip.1, yb, va), s.p(strip.0, yb, va)], -s.n3(), scale(tread, 0.8), Uv::World, false);
            // Its sides, down to the underside (seen through the windows
            // beside them), a hair in from the walls either side.
            let under_at = |v: f32| (y + s.storey * (v - v0) / (v1 - v0) - 0.3).max(y);
            for (u, out) in [(strip.0 + 0.01, -s.d3()), (strip.1 - 0.01, s.d3())] {
                let side = [s.p(u, yb, va), s.p(u, yb, vb), s.p(u, under_at(vb), vb), s.p(u, under_at(va), va)];
                b.poly(concrete, &side, out, scale(tread, 0.7), Uv::World, false);
            }
        }
        let (lo, hi) = (s.p(strip.0, y, v0), s.p(strip.1, y + s.storey, v1));
        let ramp = [lo, s.p(strip.1, y, v0), hi, s.p(strip.0, y + s.storey, v1)];
        b.collide(&ramp, Vec3::Y);
        // Its underside, a little under the treads' noses.
        let down = Vec3::Y * 0.3;
        let below = [lo - down, s.p(strip.1, y, v0) - down, hi - down, s.p(strip.0, y + s.storey, v1) - down];
        b.poly(concrete, &below, Vec3::NEG_Y, under, Uv::World, true);
        // The wall between it and the corridor.
        let wall_u = strip.1 + PARTITION * 0.5;
        partition(b, s, (Vec2::new(wall_u, v0), Vec2::new(wall_u, v1)), (y, y + s.storey - SLAB), &[], stairwell);
    }
    if count < s.storeys {
        let y = s.base + count as f32 * s.storey;
        let wall_u = strip.1 + PARTITION * 0.5;
        partition(b, s, (Vec2::new(wall_u, v0), Vec2::new(wall_u, v1)), (y, y + s.storey - SLAB), &[], stairwell);
        partition(b, s, (Vec2::new(strip.0, v0 - PARTITION * 0.5), Vec2::new(strip.1 + PARTITION, v0 - PARTITION * 0.5)), (y, y + RAIL), &[], stairwell);
    }
    count
}

/// The opening the last flight comes up through a flat roof at `y`: its
/// sides down through the roof's thickness, a rail along its open side and
/// across its end (`colors`: the sides', the rails').
fn opening(b: &mut Builder, s: &Shell, strip: (f32, f32), (v0, v1): (f32, f32), y: f32, (side, rail): (LinearRgba, LinearRgba)) {
    for (p, q, want) in [
        (s.p(strip.1, y, v0), s.p(strip.1, y, v1), -s.d3()),
        (s.p(strip.0, y, v1), s.p(strip.0, y, v0), s.d3()),
        (s.p(strip.0, y, v0), s.p(strip.1, y, v0), s.n3()),
        (s.p(strip.1, y, v1), s.p(strip.0, y, v1), -s.n3()),
    ] {
        b.poly(Mat::Concrete, &[p, q, q - Vec3::Y * SLAB, p - Vec3::Y * SLAB], want, side, Uv::World, true);
    }
    partition(b, s, (Vec2::new(strip.1 + PARTITION * 0.5, v0), Vec2::new(strip.1 + PARTITION * 0.5, v1)), (y, y + RAIL), &[], (Mat::Plain, rail));
    partition(b, s, (Vec2::new(strip.0, v0 - PARTITION * 0.5), Vec2::new(strip.1 + PARTITION, v0 - PARTITION * 0.5)), (y, y + RAIL), &[], (Mat::Plain, rail));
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

/// A space to light in `s`'s frame: `u` along the front, `v` in from it,
/// from height `ys.0` to `ys.1`.
fn space(b: &mut Builder, s: &Shell, u: (f32, f32), v: (f32, f32), ys: (f32, f32)) -> u32 {
    b.lights.space(Space { o: s.o, d: s.d, n: s.n, u, v, y: ys, round: None })
}

/// Lamps of `fixture` on the ceiling (at `ceiling`) over the floor `u` × `v`
/// (in `s`'s frame, inside its walls), about one each 20 m², in a grid,
/// lighting `space`.
#[allow(clippy::too_many_arguments)]
fn light_room(b: &mut Builder, s: &Shell, (u0, u1): (f32, f32), (v0, v1): (f32, f32), ceiling: f32, fixture: Fixture, space: u32) {
    let (w, d) = (u1 - u0, v1 - v0);
    if w < 0.5 || d < 0.5 {
        return;
    }
    let n = (w * d / 20.0).round().max(1.0);
    let nx = (n * w / d).sqrt().round().clamp(1.0, n);
    let nz = (n / nx).ceil();
    let along = if w >= d { s.d } else { s.n };
    for i in 0..nx as usize {
        for j in 0..nz as usize {
            let p = s.p(u0 + w * (i as f32 + 0.5) / nx, 0.0, v0 + d * (j as f32 + 0.5) / nz);
            hang(b, Vec2::new(p.x, p.z), ceiling, along, fixture, space);
        }
    }
}

/// Build the shell into `b`.
pub fn build(b: &mut Builder, s: &Shell, rng: &mut Rng) -> Made {
    let mut made = Made::default();
    let top = s.base + s.height();
    // (Of the walls put up so far, those on the roof it stands on, if it
    // does: the rails round the stairs coming up onto it, for its plan.)
    b.indoors.walls.retain(|w| s.base > 0.05 && (w.y.0 - s.base).abs() < 0.3);
    let stairs = s.stairs();
    let flights = if stairs.is_some() { s.flights() } else { 0 };
    let corners = [(0.0, 0.0), (s.w, 0.0), (s.w, s.dep), (0.0, s.dep)];
    let (door_w, door_h) = if s.wide_door { (s.w.min(14.0) * 0.4, (s.storey * 0.6).clamp(2.5, 5.0)) } else { ENTRANCE };
    let strip = (THICK, THICK + STAIR);
    let corridor = match stairs {
        Some(_) => strip.1 + PARTITION + CORRIDOR,
        None => THICK,
    };
    // (Its wall on a bay's edge, the corridor no narrower for it.)
    let corridor = match (stairs, s.glazing) {
        (Some(_), Some(_)) => {
            let bay = s.w / (s.w / s.outside.facade.map_or(s.storey, |f| f.0)).round().max(1.0);
            let edge = ((corridor - PARTITION * 0.5) / bay).ceil() * bay;
            if edge + PARTITION * 0.5 < s.w - THICK - ROOM { edge + PARTITION * 0.5 } else { corridor }
        }
        _ => corridor,
    };
    // The door: in the middle of its side (the front or the back), but
    // clear of the corridor wall.
    let u = (s.w * 0.5).max(corridor + door_w * 0.5 + 0.3).min(s.w - THICK - door_w * 0.5 - 0.1);
    let door_at = if s.door_side == 2 { s.w - u } else { u };
    let (bay, floor_h) = s.outside.facade.unwrap_or((s.storey, s.storey));
    let low = scale(s.outside.color, s.outside.foot);
    // (Its windows cut out, if it has any, for the glass behind.)
    let facade_mat = if s.glazing.is_some() { s.outside.mat.cut() } else { s.outside.mat };
    // Where the walls meet the outside ones: between windows, so on a bay's
    // edge (with no windows, anywhere). Along the front (and back) and the
    // sides, each wall's bays as long as fit it.
    let bays = |len: f32| (len / bay).round().max(1.0);
    let (bay_w, bay_d) = (s.w / bays(s.w), s.dep / bays(s.dep));
    let between = |x: f32, bay: f32, lo: f32, hi: f32| {
        if s.glazing.is_none() {
            return x;
        }
        let snapped = (x / bay).round() * bay;
        if (lo..=hi).contains(&snapped) { snapped } else { x }
    };
    // Window `j` of storey `k` on `side` (along it from its first corner,
    // and heights), if it has one: one the inside can match, a gap in the
    // wall lined right through to the facade, clear of the corners (where
    // the walls meet), the floor above and the door. Where there isn't, the
    // facade's walled over too.
    let window = |side: usize, k: usize, j: usize| -> Option<(f32, f32, f32, f32)> {
        let g = s.glazing?;
        let len = if side.is_multiple_of(2) { s.w } else { s.dep };
        let bay_len = len / bays(len);
        let (t0, t1) = ((j as f32 + g.across.0) * bay_len, (j as f32 + g.across.1) * bay_len);
        let y0 = s.base + k as f32 * s.storey;
        let (h0, h1) = (y0 + g.up.0 * s.storey, y0 + g.up.1 * s.storey);
        let by_door = side == s.door_side && k == 0 && t1 > door_at - door_w * 0.5 - 0.2 && t0 < door_at + door_w * 0.5 + 0.2;
        let fits = t0 >= THICK + 0.05 && t1 <= len - THICK - 0.05 && h1 <= y0 + s.storey - SLAB + 1e-3;
        (fits && !by_door && t1 - t0 > 0.3 && h1 - h0 > 0.3).then_some((t0, t1, h0, h1))
    };
    let shade = |y: f32| mix(low, s.outside.color, ((y - s.base) / s.height().max(1e-3)).clamp(0.0, 1.0));
    // Which way a side faces: away from the middle (whichever way round
    // the frame is).
    let centre = s.p(s.w * 0.5, s.base, s.dep * 0.5);
    let outward = |pa: Vec3, pc: Vec3| ((pa + pc) * 0.5 - centre).normalize_or(Vec3::X);

    // The facade: each side one face (or pieces round the door), outward.
    for side in 0..4 {
        let (a, c) = (corners[side], corners[(side + 1) % 4]);
        let (pa, pc) = (s.p(a.0, s.base, a.1), s.p(c.0, s.base, c.1));
        let len = pa.distance(pc);
        let along = (pc - pa) / len.max(1e-6);
        let out = outward(pa, pc);
        let uv = match s.outside.facade {
            Some(_) => Uv::facade(pa, along, len / (len / bay).round().max(1.0), floor_h),
            None => Uv::World,
        };
        // (With its windows cut out, it's solid only round them: they're
        // openings, with panes of glass in them that can break.)
        let mut face = |mat: Mat, t0: f32, t1: f32, y0: f32, y1: f32| {
            if t1 - t0 < 1e-3 || y1 - y0 < 1e-3 {
                return;
            }
            let pts = [pa + along * t0 + Vec3::Y * y0, pa + along * t1 + Vec3::Y * y0, pa + along * t1 + Vec3::Y * y1, pa + along * t0 + Vec3::Y * y1];
            let colors = pts.map(|p| shade(p.y));
            let cut = mat == s.outside.mat.cut() && s.glazing.is_some();
            b.poly_colors(mat, &pts, out, &colors, uv, !cut);
            if cut {
                let n = bays(len) as usize;
                let holes: Vec<(f32, f32, f32, f32)> = (0..s.storeys)
                    .flat_map(|k| (0..n).filter_map(move |j| window(side, k, j)))
                    .map(|(w0, w1, h0, h1)| (w0, w1, h0 - s.base, h1 - s.base))
                    .filter(|h| h.0 < t1 - 1e-4 && h.1 > t0 + 1e-4 && h.2 < y1 - 1e-4 && h.3 > y0 + 1e-4)
                    .collect();
                b.collide_around(pa, along, (t0, t1), (y0, y1), &holes, out);
            }
        };
        // (Round the door, a face up from the ground to `y1` from `t0` to
        // `t1` along.)
        let (d0, d1) = (door_at - door_w * 0.5, door_at + door_w * 0.5);
        let round_door = |face: &mut dyn FnMut(Mat, f32, f32, f32, f32), mat: Mat, t0: f32, t1: f32, y1: f32| {
            if side != s.door_side || t1 <= d0 || t0 >= d1 {
                face(mat, t0, t1, 0.0, y1);
                return;
            }
            face(mat, t0, d0.max(t0), 0.0, y1);
            face(mat, d1.min(t1), t1, 0.0, y1);
            face(mat, d0.max(t0), d1.min(t1), door_h, y1);
        };
        if s.glazing.is_none() {
            round_door(&mut face, facade_mat, 0.0, len, top - s.base);
            continue;
        }
        // Storey by storey, runs of bays with windows (cut out) and without
        // (walled over).
        let n = bays(len) as usize;
        let bay_len = len / n as f32;
        for k in 0..s.storeys {
            let (y0, y1) = (k as f32 * s.storey, (k + 1) as f32 * s.storey);
            let mut j = 0;
            while j < n {
                let open = window(side, k, j).is_some();
                let mut e = j + 1;
                while e < n && window(side, k, e).is_some() == open {
                    e += 1;
                }
                let mat = if open { s.outside.mat.cut() } else { s.outside.mat.blank() };
                let (t0, t1) = (j as f32 * bay_len, e as f32 * bay_len);
                if k == 0 {
                    round_door(&mut face, mat, t0, t1, y1);
                } else {
                    face(mat, t0, t1, y0, y1);
                }
                j = e;
            }
        }
    }

    // Inside each wall: its face, storey by storey, with gaps for the
    // windows, lined, glass in them; and the door's lining.
    for side in 0..4 {
        let (a, c) = (corners[side], corners[(side + 1) % 4]);
        let (pa, pc) = (s.p(a.0, s.base, a.1), s.p(c.0, s.base, c.1));
        let len = pa.distance(pc);
        let along = (pc - pa) / len.max(1e-6);
        let inward = -outward(pa, pc);
        let start = pa + along * THICK + inward * THICK;
        let inner = len - 2.0 * THICK;
        let n_bays = bays(len);
        let door = (side == s.door_side).then_some((door_at - door_w * 0.5 - THICK, door_at + door_w * 0.5 - THICK));
        for k in 0..s.storeys {
            let y0 = s.base + k as f32 * s.storey;
            let ceiling = y0 + s.storey - SLAB;
            // The gaps: windows (where the texture has them), the door.
            let mut gaps: Vec<(f32, f32, f32, f32)> =
                (0..n_bays as usize).filter_map(|j| window(side, k, j)).map(|(t0, t1, h0, h1)| (t0 - THICK, t1 - THICK, h0, h1)).collect();
            if let (Some((d0, d1)), 0) = (door, k) {
                gaps.push((d0, d1, y0, y0 + door_h));
            }
            // The glass: a pane in each window, a little way in from the
            // facade.
            let glass = pa + inward * (THICK * 0.4);
            for (t0, t1, h0, h1) in (0..n_bays as usize).filter_map(|j| window(side, k, j)) {
                let centre = glass + along * ((t0 + t1) * 0.5) + Vec3::Y * ((h0 + h1) * 0.5 - s.base);
                b.pane(centre, along * ((t1 - t0) * 0.5), Vec3::Y * ((h1 - h0) * 0.5), -inward);
            }
            gaps.sort_by(|p, q| p.0.total_cmp(&q.0));
            let face = |b: &mut Builder, t0: f32, t1: f32, h0: f32, h1: f32| {
                if t1 - t0 < 1e-3 || h1 - h0 < 1e-3 {
                    return;
                }
                let pts = [start + along * t0 + Vec3::Y * (h0 - s.base), start + along * t1 + Vec3::Y * (h0 - s.base), start + along * t1 + Vec3::Y * (h1 - s.base), start + along * t0 + Vec3::Y * (h1 - s.base)];
                b.poly(s.finish.walls, &pts, inward, s.plaster, Uv::World, true);
            };
            // Under and over the gaps, all along; between them, piers.
            let (lo, hi) = gaps.iter().fold((ceiling, y0), |(lo, hi), g| (lo.min(g.2), hi.max(g.3)));
            if gaps.is_empty() {
                face(b, 0.0, inner, y0, ceiling);
                continue;
            }
            face(b, 0.0, inner, y0, lo);
            face(b, 0.0, inner, hi, ceiling);
            let mut t = 0.0;
            for &(t0, t1, h0, h1) in &gaps {
                face(b, t, t0, lo, hi);
                // Above and below a gap lower or shorter than the rest.
                face(b, t0, t1, lo, h0);
                face(b, t0, t1, h1, hi);
                t = t1;
                // Its lining, through to the facade.
                let at_t = |t: f32, h: f32| start + along * t + Vec3::Y * (h - s.base);
                let deep = -inward * THICK;
                let lining = scale(s.plaster, 0.9);
                for (p, q, want) in [
                    (at_t(t0, h0), at_t(t0, h1), along),
                    (at_t(t1, h1), at_t(t1, h0), -along),
                    (at_t(t0, h0), at_t(t1, h0), Vec3::Y),
                    (at_t(t1, h1), at_t(t0, h1), -Vec3::Y),
                ] {
                    if h0 <= y0 + 1e-3 && want == Vec3::Y {
                        continue;
                    }
                    b.poly(s.finish.lining(), &[p, q, q + deep, p + deep], want, lining, Uv::World, true);
                }
            }
            face(b, t, inner, lo, hi);
        }
    }

    // Floors: the ground floor's laid on the ground; the others are slabs,
    // open over the stairs; the top a ceiling, or a flat roof (open over
    // the last flight, railed round).
    let (fm, fc) = s.floor;
    let ceiling_c = scale(s.plaster, 0.95);
    let (iu, iv) = ((THICK, s.w - THICK), (THICK, s.dep - THICK));
    let ground = [s.p(iu.0, s.base + 0.02, iv.0), s.p(iu.1, s.base + 0.02, iv.0), s.p(iu.1, s.base + 0.02, iv.1), s.p(iu.0, s.base + 0.02, iv.1)];
    b.poly(fm, &ground, Vec3::Y, fc, Uv::World, s.base > 0.05);
    // (Floored otherwise, a little over the floor: a landing, a tiled
    // room.)
    let over = |b: &mut Builder, (u0, u1): (f32, f32), (v0, v1): (f32, f32), y: f32, (mat, color): (Mat, LinearRgba)| {
        let pts = [s.p(u0, y, v0), s.p(u1, y, v0), s.p(u1, y, v1), s.p(u0, y, v1)];
        b.poly(mat, &pts, Vec3::Y, color, Uv::World, false);
    };
    let landing = (LANDINGS.0, srgb(LANDINGS.1, LANDINGS.2, LANDINGS.3));
    if let Some((v0, _)) = stairs {
        over(b, strip, (iv.0, v0), s.base + 0.025, landing);
    }
    for k in 1..=s.storeys {
        let y = s.base + k as f32 * s.storey;
        let roof = k == s.storeys;
        let hole = stairs.filter(|_| k <= flights);
        // The rectangles round the hole (or the whole floor).
        let mut rects = Vec::new();
        match hole {
            Some((v0, v1)) => {
                rects.push(((strip.1, iu.1), iv));
                rects.push((strip, (iv.0, v0)));
                rects.push((strip, (v1, iv.1)));
            }
            None => rects.push((iu, iv)),
        }
        for (u, v) in rects {
            if roof {
                // The ceiling under it; the roof over it (and over the walls).
                let pts = [s.p(u.0, y - SLAB, v.0), s.p(u.1, y - SLAB, v.0), s.p(u.1, y - SLAB, v.1), s.p(u.0, y - SLAB, v.1)];
                b.poly(s.finish.ceiling, &pts, Vec3::NEG_Y, ceiling_c, Uv::World, true);
            } else {
                // (A box's underside is drawn darker: the ceiling as light
                // as the walls.) In the stairs' strip, a landing.
                slab(b, s, u, (y - SLAB, y), v, s.finish.ceiling, scale(s.plaster, 1.5));
                let floor = if hole.is_some() && u == strip { landing } else { (fm, fc) };
                over(b, u, v, y + 0.005, floor);
            }
        }
        // Over the stairs, where there's no slab, the outside wall's inner
        // face goes on up through the floor's thickness (the slabs round the
        // hole close its other sides).
        if let (Some((v0, v1)), false) = (hole, roof) {
            let band = [s.p(strip.0, y, v1), s.p(strip.0, y, v0), s.p(strip.0, y - SLAB, v0), s.p(strip.0, y - SLAB, v1)];
            b.poly(Mat::Concrete, &band, s.d3(), scale(s.plaster, 0.9), Uv::World, true);
        }
        if roof {
            let (rm, rc) = s.flat_roof.unwrap_or((Mat::Plain, ceiling_c));
            let mut tops = Vec::new();
            match hole {
                Some((v0, v1)) => {
                    tops.push(((0.0, strip.0), (0.0, s.dep)));
                    tops.push(((strip.1, s.w), (0.0, s.dep)));
                    tops.push((strip, (0.0, v0)));
                    tops.push((strip, (v1, s.dep)));
                }
                None => tops.push(((0.0, s.w), (0.0, s.dep))),
            }
            for (u, v) in tops {
                let pts = [s.p(u.0, y, v.0), s.p(u.1, y, v.0), s.p(u.1, y, v.1), s.p(u.0, y, v.1)];
                b.poly(rm, &pts, Vec3::Y, rc, Uv::World, true);
            }
            if let Some(hole) = hole {
                opening(b, s, strip, hole, y, (ceiling_c, scale(rc, 0.85)));
            }
        }
    }

    if let Some(hole) = stairs {
        made.flights += climb(b, s, strip, hole, flights);
    }

    // Rooms: off the far side of the corridor, front to back, each with a
    // doorway onto it. (No stairs: a few, one through to the next.) Each
    // storey's, inside their walls, for the lamps.
    let width = s.w - THICK - corridor;
    let depth = s.dep - 2.0 * THICK;
    let mut rooms_of: Vec<Vec<Rect>> = Vec::new();
    if width >= ROOM && !s.wide_door {
        for k in 0..s.storeys {
            let y0 = s.base + k as f32 * s.storey;
            let ceiling = y0 + s.storey - SLAB;
            let most = ((depth / ROOM) as usize).max(1);
            let count = ((depth / rand(rng, 4.5, 7.0)).round() as usize).clamp(1, most);
            let mut cuts: Vec<f32> = (1..count)
                .map(|j| THICK + depth * j as f32 / count as f32 + rand(rng, -0.6, 0.6))
                .map(|c| between(c, bay_d, THICK + ROOM * 0.8, s.dep - THICK - ROOM * 0.8))
                .collect();
            cuts.retain(|c| *c > THICK + ROOM * 0.8 && *c < s.dep - THICK - ROOM * 0.8);
            cuts.dedup_by(|a, b| (*a - *b).abs() < ROOM);
            let mut edges = vec![THICK];
            edges.extend(cuts.iter().copied());
            edges.push(s.dep - THICK);
            if stairs.is_some() {
                // The corridor wall, with a doorway into each room (and
                // the front door's room, at the front, has one anyway).
                let doors: Vec<(f32, f32, f32)> = edges
                    .windows(2)
                    .map(|e| {
                        let mid = (e[0] + e[1]) * 0.5 - THICK;
                        (mid - DOOR.0 * 0.5, mid + DOOR.0 * 0.5, DOOR.1)
                    })
                    .collect();
                let u = corridor - PARTITION * 0.5;
                partition(b, s, (Vec2::new(u, THICK), Vec2::new(u, s.dep - THICK)), (y0, ceiling), &doors, (s.finish.walls, s.plaster));
            }
            // Between the rooms, a doorway too, off to one side.
            let doors: Vec<f32> = cuts.iter().map(|_| rand(rng, 0.3, (width - DOOR.0 - 0.3).max(0.31))).collect();
            // A wide floor's rooms split across too, a doorway through
            // each wall into the next.
            let columns = if width > 13.0 { ((width / rand(rng, 7.0, 10.0)).round() as usize).max(2) } else { 1 };
            let across: Vec<f32> = (1..columns)
                .map(|k| between(corridor + width * k as f32 / columns as f32, bay_w, corridor + ROOM * 0.8, s.w - THICK - ROOM * 0.8))
                .collect();
            for (&c, &door) in cuts.iter().zip(&doors) {
                // (Not where a wall across meets it: beside that.)
                let mut door = door;
                for &u in &across {
                    let (lo, hi) = (u - corridor - PARTITION * 0.5 - 0.15, u - corridor + PARTITION * 0.5 + 0.15);
                    if door < hi && door + DOOR.0 > lo {
                        door = if lo - DOOR.0 >= 0.3 { lo - DOOR.0 } else { hi };
                    }
                }
                partition(b, s, (Vec2::new(corridor, c), Vec2::new(s.w - THICK, c)), (y0, ceiling), &[(door, door + DOOR.0, DOOR.1)], (s.finish.walls, s.plaster));
            }
            for &u in &across {
                // (In front of the door, on the ground floor, it stops short
                // of the wall: with no corridor, the middle's where the door
                // is.)
                let at_door = y0 <= s.base + 1e-3 && (u - door_at).abs() < door_w * 0.5 + 0.2;
                for e in edges.windows(2) {
                    let clear = |v: f32| if v > THICK + 0.01 && v < s.dep - THICK - 0.01 { PARTITION * 0.5 } else { 0.0 };
                    let (mut v0, mut v1) = (e[0] + clear(e[0]), e[1] - clear(e[1]));
                    if at_door && s.door_side == 0 && e[0] <= THICK + 0.01 {
                        v0 += 1.5;
                    }
                    if at_door && s.door_side == 2 && e[1] >= s.dep - THICK - 0.01 {
                        v1 -= 1.5;
                    }
                    let mid = (v1 - v0) * 0.5;
                    partition(b, s, (Vec2::new(u, v0), Vec2::new(u, v1)), (y0, ceiling), &[(mid - DOOR.0 * 0.5, mid + DOOR.0 * 0.5, DOOR.1)], (s.finish.walls, s.plaster));
                }
            }
            made.rooms += (edges.len() - 1) * columns;
            // One room a storey floored otherwise, if any is (tiled, a
            // flat's kitchen), never the same one storey after storey.
            let mut us = vec![corridor];
            us.extend(&across);
            us.push(s.w - THICK);
            let rooms: Vec<Rect> = us.windows(2).flat_map(|u| edges.windows(2).map(move |v| ((u[0], u[1]), (v[0], v[1])))).collect();
            if let (Some(wet), true) = (s.finish.wet, rooms.len() >= 2) {
                let (u, v) = rooms[(k * 3 + 1) % rooms.len()];
                over(b, u, v, y0 + if k == 0 { 0.025 } else { 0.01 }, wet);
            }
            rooms_of.push(rooms);
        }
    } else {
        made.rooms += s.storeys;
    }
    // The lamps (see [`super::lighting`]), storey by storey: a strip at the
    // foot of each flight, more along the corridor every few metres, and in
    // each room (or the one hall a storey with none), each lighting its own
    // space, from wall to wall (the rooms' out to the facade, for their
    // windows' linings).
    let wall_u = strip.1 + PARTITION * 0.5;
    let hall = if stairs.is_some() { corridor - PARTITION * 0.5 } else { 0.0 };
    for k in 0..s.storeys {
        let y0 = s.base + k as f32 * s.storey;
        let (ys, ceiling) = ((y0, y0 + s.storey), y0 + s.storey - SLAB);
        if let Some((v0, _)) = stairs {
            let id = space(b, s, (0.0, wall_u), (0.0, s.dep), ys);
            let at = s.p((strip.0 + strip.1) * 0.5, 0.0, (v0 - 0.7).max(THICK + 0.3));
            hang(b, Vec2::new(at.x, at.z), ceiling, s.d, Fixture::Strip, id);
            let id = space(b, s, (wall_u, hall), (0.0, s.dep), ys);
            let n = ((s.dep - 2.0 * THICK) / 5.0).round().max(1.0) as usize;
            for j in 0..n {
                let at = s.p((wall_u + hall) * 0.5, 0.0, THICK + (s.dep - 2.0 * THICK) * (j as f32 + 0.5) / n as f32);
                hang(b, Vec2::new(at.x, at.z), ceiling, s.n, Fixture::Strip, id);
            }
        }
        let rooms = rooms_of.get(k).cloned().unwrap_or_else(|| vec![((hall.max(THICK), s.w - THICK), (THICK, s.dep - THICK))]);
        for ((u0, u1), (v0, v1)) in rooms {
            // (Out to the walls' middles between rooms, to the facade at
            // the outside walls, to the corridor's wall on its side.)
            let edge = |x: f32, inner: f32, outer: f32| if (x - inner).abs() < 0.01 { outer } else { x };
            let (bu0, bu1) = (if (u0 - corridor).abs() < 0.01 { hall } else { u0 }, edge(u1, s.w - THICK, s.w));
            let (bv0, bv1) = (edge(v0, THICK, 0.0), edge(v1, s.dep - THICK, s.dep));
            let id = space(b, s, (bu0, bu1), (bv0, bv1), ys);
            let inside = |a: f32, z: f32| (a + PARTITION * 0.5, z - PARTITION * 0.5);
            light_room(b, s, inside(u0, u1), inside(v0, v1), ceiling, s.finish.lamps, id);
        }
    }
    // Its ways about (see [`super::floorplan`]): storey by storey, the
    // flights from one to the next, the door, the roof.
    let flat = |u: f32, v: f32| {
        let p = s.p(u, 0.0, v);
        Vec2::new(p.x, p.z)
    };
    let rect = |(u0, u1): (f32, f32), (v0, v1): (f32, f32)| vec![flat(u0, v0), flat(u1, v0), flat(u1, v1), flat(u0, v1)];
    let inside = |v: f32| if s.door_side == 2 { s.dep - v } else { v };
    let (walk, way_in, way_out) = (rect(iu, iv), flat(u, inside(THICK + 0.8)), s.p(u, s.base, inside(-1.2)));
    let mid = (strip.0 + strip.1) * 0.5;
    let up = stairs.map(|(v0, v1)| (rect(strip, (v0, v1)), flat(mid, v0 - 0.6), flat(mid, v1 + 0.6), [mid, v0, v1]));
    let well = up.as_ref().map(|u| [u.0[0], u.0[1], u.0[2], u.0[3]]);
    let head = plan(b, (s.base, s.storey, s.storeys), walk, up, flights, (way_in, way_out, door_w), None, |u, y, v| s.p(u, y, v));
    made.head = head.zip(well);
    // The roof, if it's flat and the stairs come up onto it.
    // (In from its edge as far as the walls under it are thick: the stairs
    // come up by one.)
    if let (Some((head, well)), Some(_)) = (made.head, s.flat_roof) {
        roof_plan(b, top, rect((THICK, s.w - THICK), (THICK, s.dep - THICK)), well, head);
    }
    // (Those on its roof kept for what's built on it.)
    b.indoors.walls.retain(|w| (w.y.0 - top).abs() < 0.3);
    made
}

/// The plan of a flat roof at `y` within `outline` (across), round the
/// `well` its stairs come up through, onto it at `head`: laid when all's
/// built (see [`super::floorplan::merge`]).
fn roof_plan(b: &mut Builder, y: f32, outline: Vec<Vec2>, well: [Vec2; 4], head: u32) {
    let roof = Floor { y, outline, holes: vec![well.to_vec()], wanted: Vec::new(), there: vec![head] };
    let walls = b.indoors.walls.iter().filter(|w| (w.y.0 - y).abs() < 0.3).cloned().collect();
    b.indoors.pending.push((roof, walls));
}

/// The nodes and edges about a building's storeys (see
/// [`super::floorplan`]): each storey from `base`, `storey` apart, `walk`
/// its floor's outline across; its stairs (where their flight is across,
/// the foot and the head of each, and where it is in the building's frame:
/// across, front, back) for `flights` flights up from the ground floor; its
/// way in (inside it and outside, and how wide); a node already there on
/// the ground floor (the head of a flight coming up into it from below)
/// and the well that flight comes up through; `p` placing a point in its
/// frame. The node at the head of the last flight (on its roof), if any.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn plan(
    b: &mut Builder,
    (base, storey, storeys): (f32, f32, usize),
    walk: Vec<Vec2>,
    stairs: Option<(Vec<Vec2>, Vec2, Vec2, [f32; 3])>,
    flights: usize,
    (way_in, way_out, door_w): (Vec2, Vec3, f32),
    arrive: Option<(u32, [Vec2; 4])>,
    p: impl Fn(f32, f32, f32) -> Vec3,
) -> Option<u32> {
    let walls = std::mem::take(&mut b.indoors.walls);
    let mut head: Option<u32> = arrive.map(|a| a.0);
    for k in 0..storeys {
        let y = base + k as f32 * storey;
        let mut wanted = Vec::new();
        let mut holes = Vec::new();
        if let Some((well, foot, _, _)) = &stairs {
            // (A flight going up from it, or the well coming up into it.)
            if k < flights || (k >= 1 && k <= flights) {
                holes.push(well.clone());
            }
            if k < flights {
                wanted.push(*foot);
            }
        }
        if k == 0 {
            wanted.push(way_in);
            holes.extend(arrive.map(|a| a.1.to_vec()));
        }
        let floor = Floor { y, outline: walk.clone(), holes, wanted, there: head.into_iter().collect() };
        let nodes = floor.lay(&mut b.indoors, &walls);
        head = None;
        if k == 0 && let Some(inside) = found(&nodes, way_in) {
            let outside = b.indoors.node(way_out);
            b.indoors.edge(outside, inside, Vec::new(), door_w);
            b.indoors.doors.push(outside);
        }
        // Up the flight to the storey above (its head there before it's
        // laid, to be joined into it).
        if let Some((_, foot, top, [u, v0, v1])) = &stairs
            && k < flights
            && let Some(from) = found(&nodes, *foot)
        {
            let to = b.indoors.node(Vec3::new(top.x, y + storey, top.y));
            b.indoors.edge(from, to, vec![p(*u, y, v0 + 0.05), p(*u, y + storey, v1 - 0.05)], STAIR);
            head = Some(to);
        }
    }
    b.indoors.walls = walls;
    head
}

// ---------------------------------------------------------------------------
// Round towers

/// A round tower to be gone into: a regular polygon of `sides` facets
/// round `c`, `r` out to its corners (the first at angle `turn`), its door
/// on the facet facing `front` (towards the street); otherwise as a
/// [`Shell`] is (`stairs`: stairs up through it; `floor`: a floor of its
/// own, rather than standing on one, as a crown on a tower's roof does).
#[derive(Clone, Copy)]
pub struct Round {
    pub c: Vec2,
    pub r: f32,
    pub sides: usize,
    pub turn: f32,
    pub front: Vec2,
    pub storeys: usize,
    pub storey: f32,
    pub base: f32,
    pub outside: Walls,
    pub glazing: Option<Glazing>,
    pub plaster: LinearRgba,
    pub floor: (Mat, LinearRgba),
    pub finish: Finish,
    pub flat_roof: Option<(Mat, LinearRgba)>,
    pub stairs: bool,
    pub grounded: bool,
    /// The node where the stairs below come up into it, and the well
    /// they come up through, across (a crown's).
    pub head: Option<(u32, [Vec2; 4])>,
}

/// A round tower's core: a rectangle in its middle, `CORE_W` across, with
/// the stairs along its left side and the corridor beside them, landings
/// before and after the flight ([`LANDING`] each).
const CORE_W: f32 = STAIR + PARTITION + CORRIDOR;
const LANDING: f32 = 1.3;

impl Round {
    /// Its corners, out at the facade, and in at the inside face of its
    /// walls (as far in as the walls are thick, facet by facet).
    fn corners(&self, inside: bool) -> Vec<Vec2> {
        let n = self.sides.max(3);
        let r = if inside { self.r - THICK / (std::f32::consts::PI / n as f32).cos() } else { self.r };
        (0..n).map(|k| self.c + Vec2::from_angle(self.turn + std::f32::consts::TAU * k as f32 / n as f32) * r).collect()
    }

    fn height(&self) -> f32 {
        self.storeys as f32 * self.storey
    }

    /// The facet facing the street.
    fn front_facet(&self) -> usize {
        let o = self.corners(false);
        let n = o.len();
        (0..n).max_by(|&a, &b| {
            let mid = |k: usize| ((o[k] + o[(k + 1) % n]) * 0.5 - self.c).normalize_or_zero().dot(self.front);
            mid(a).total_cmp(&mid(b))
        })
        .unwrap_or(0)
    }

    /// The core as a [`Shell`]: its frame (front-left corner, across,
    /// back from the street) and size; its stairs' strip and flight (or
    /// none, if there's no room for it, or no need).
    fn core(&self) -> (Shell, Option<(f32, f32)>) {
        let n = -self.front.normalize_or(Vec2::Y);
        let d = Vec2::new(-n.y, n.x);
        let run = self.storey / PITCH;
        let dep = run + 2.0 * LANDING;
        let o = self.c - d * (CORE_W * 0.5) - n * (dep * 0.5);
        let shell = Shell {
            o,
            d,
            n,
            w: CORE_W,
            dep,
            storeys: self.storeys,
            storey: self.storey,
            base: self.base,
            outside: self.outside,
            glazing: None,
            plaster: self.plaster,
            floor: self.floor,
            finish: self.finish,
            flat_roof: self.flat_roof,
            door_side: 0,
            wide_door: false,
            stairs: self.stairs,
        };
        // Room round the core for rooms, a metre and more all round it.
        let apothem = (self.r - THICK / (std::f32::consts::PI / self.sides.max(3) as f32).cos()) * (std::f32::consts::PI / self.sides.max(3) as f32).cos();
        let fits = Vec2::new(CORE_W * 0.5, dep * 0.5).length() + 1.5 < apothem;
        let flights = self.storeys - 1 + self.flat_roof.is_some() as usize;
        (shell, (self.stairs && fits && flights > 0).then_some((LANDING, LANDING + run)))
    }
}

/// The part of convex `poly` where `keep` is at least 0 (it being linear).
fn clip(poly: &[Vec2], keep: impl Fn(Vec2) -> f32) -> Vec<Vec2> {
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

/// Build round tower `s` into `b`: its walls facet by facet and storey by
/// storey (the facade's window in the middle of each, glazed, and lined
/// through to the inside face; the door in the one facing the street);
/// floors that are the polygon with the stairwell cut out of them; in the
/// middle a rectangular core with the stairs and a corridor beside them
/// (straight flights stacked up to the roof); partitions running out from
/// the core to the corners between some of the facets, each with a doorway,
/// for rooms like slices round it.
pub fn build_round(b: &mut Builder, s: &Round, rng: &mut Rng) -> Made {
    let _ = rng;
    let mut made = Made::default();
    let top = s.base + s.height();
    b.indoors.walls.retain(|w| s.base > 0.05 && (w.y.0 - s.base).abs() < 0.3);
    let (outer, inner) = (s.corners(false), s.corners(true));
    let n = outer.len();
    let front = s.front_facet();
    let (core, stairs) = s.core();
    let flights = if stairs.is_some() { s.storeys - 1 + s.flat_roof.is_some() as usize } else { 0 };
    let (door_w, door_h) = ENTRANCE;
    let (bay_h, floor_h) = s.outside.facade.unwrap_or((s.storey, s.storey));
    let _ = bay_h;
    let low = scale(s.outside.color, s.outside.foot);
    let shade = |y: f32| mix(low, s.outside.color, ((y - s.base) / s.height().max(1e-3)).clamp(0.0, 1.0));
    let (cut, blank) = match s.glazing {
        Some(_) => (s.outside.mat.cut(), s.outside.mat.blank()),
        None => (s.outside.mat, s.outside.mat),
    };
    // Each facet's window (from its start along it, and heights) in storey
    // `k`, if it has one: one bay of the facade a little in from either end
    // (the corners, walled over), its window where the texture has it.
    let margin = THICK + 0.1;
    let window = |len: f32, k: usize| -> Option<(f32, f32, f32, f32)> {
        let g = s.glazing?;
        let bay = len - 2.0 * margin;
        let (t0, t1) = (margin + g.across.0 * bay, margin + g.across.1 * bay);
        let y0 = s.base + k as f32 * s.storey;
        let (h0, h1) = (y0 + g.up.0 * s.storey, y0 + g.up.1 * s.storey);
        (bay > 0.8 && t1 - t0 > 0.3 && h1 <= y0 + s.storey - SLAB + 1e-3).then_some((t0, t1, h0, h1))
    };
    for f in 0..n {
        let (a, c) = (outer[f], outer[(f + 1) % n]);
        let (pa, pc) = (at(a, s.base), at(c, s.base));
        let len = pa.distance(pc);
        let along = (pc - pa) / len.max(1e-6);
        let out = at(((a + c) * 0.5 - s.c).normalize_or(Vec2::X), 0.0);
        let inward = -out;
        // The door, centred on the street's facet (a narrower one if it
        // won't fit).
        let (dw, dh) = if len - 2.0 * margin >= door_w { (door_w, door_h) } else { DOOR };
        let door = (f == front).then_some((len * 0.5 - dw * 0.5, len * 0.5 + dw * 0.5));
        // Outside: blank margins, the bay between (its window cut out, or
        // walled over), round the door.
        let face = |b: &mut Builder, mat: Mat, (t0, t1): (f32, f32), (y0, y1): (f32, f32), uv: Uv, hole: Option<(f32, f32, f32, f32)>| {
            if t1 - t0 < 1e-3 || y1 - y0 < 1e-3 {
                return;
            }
            let pts = [pa + along * t0 + Vec3::Y * y0, pa + along * t1 + Vec3::Y * y0, pa + along * t1 + Vec3::Y * y1, pa + along * t0 + Vec3::Y * y1];
            let colors = pts.map(|p| shade(p.y));
            b.poly_colors(mat, &pts, out, &colors, uv, hole.is_none());
            if let Some(h) = hole {
                b.collide_around(pa, along, (t0, t1), (y0, y1), &[h], out);
            }
        };
        let bay = (len - 2.0 * margin).max(0.1);
        let bay_uv = Uv::facade(pa + along * margin, along, bay, floor_h);
        let edge_uv = Uv::facade(pa, along, bay, floor_h);
        for k in 0..s.storeys {
            let (y0, y1) = (k as f32 * s.storey, (k + 1) as f32 * s.storey);
            let win = window(len, k).filter(|_| !(k == 0 && door.is_some()));
            face(b, blank, (0.0, margin), (y0, y1), edge_uv, None);
            face(b, blank, (len - margin, len), (y0, y1), edge_uv, None);
            match (k, door) {
                (0, Some((d0, d1))) => {
                    face(b, blank, (margin, d0), (y0, y1), edge_uv, None);
                    face(b, blank, (d1, len - margin), (y0, y1), edge_uv, None);
                    face(b, blank, (d0, d1), (dh, y1), edge_uv, None);
                }
                _ => match win {
                    Some((t0, t1, h0, h1)) => face(b, cut, (margin, len - margin), (y0, y1), bay_uv, Some((t0, t1, h0 - s.base, h1 - s.base))),
                    None => face(b, blank, (margin, len - margin), (y0, y1), edge_uv, None),
                },
            }
        }
        // Inside: the inner face, a wall's thickness in (shorter, between the
        // inner corners), storey by storey, with gaps for the window and the
        // door, lined through to the facade; the glass in the window.
        let (ia, ic) = (at(inner[f], s.base), at(inner[(f + 1) % n], s.base));
        let shift = (len - ia.distance(ic)) * 0.5;
        let start = ia;
        let inner_len = ia.distance(ic);
        for k in 0..s.storeys {
            let y0 = s.base + k as f32 * s.storey;
            let ceiling = y0 + s.storey - SLAB;
            let mut gaps: Vec<(f32, f32, f32, f32)> = Vec::new();
            if let Some((t0, t1, h0, h1)) = window(len, k).filter(|_| !(k == 0 && door.is_some())) {
                gaps.push((t0 - shift, t1 - shift, h0, h1));
                let centre = pa + inward * (THICK * 0.4) + along * ((t0 + t1) * 0.5) + Vec3::Y * ((h0 + h1) * 0.5 - s.base);
                b.pane(centre, along * ((t1 - t0) * 0.5), Vec3::Y * ((h1 - h0) * 0.5), -inward);
            }
            if let (0, Some((d0, d1))) = (k, door) {
                gaps.push((d0 - shift, d1 - shift, y0, y0 + dh));
            }
            let wall = |b: &mut Builder, t0: f32, t1: f32, h0: f32, h1: f32| {
                if t1 - t0 < 1e-3 || h1 - h0 < 1e-3 {
                    return;
                }
                let p = |t: f32, h: f32| start + along * t + Vec3::Y * (h - s.base);
                b.poly(s.finish.walls, &[p(t0, h0), p(t1, h0), p(t1, h1), p(t0, h1)], inward, s.plaster, Uv::World, true);
            };
            let (lo, hi) = gaps.iter().fold((ceiling, y0), |(lo, hi), g| (lo.min(g.2), hi.max(g.3)));
            if gaps.is_empty() {
                wall(b, 0.0, inner_len, y0, ceiling);
                continue;
            }
            wall(b, 0.0, inner_len, y0, lo);
            wall(b, 0.0, inner_len, hi, ceiling);
            let mut t = 0.0;
            for &(t0, t1, h0, h1) in &gaps {
                wall(b, t, t0, lo, hi);
                wall(b, t0, t1, lo, h0);
                wall(b, t0, t1, h1, hi);
                t = t1;
                let at_t = |t: f32, h: f32| start + along * t + Vec3::Y * (h - s.base);
                let deep = -inward * THICK;
                let lining = scale(s.plaster, 0.9);
                for (p, q, want) in [
                    (at_t(t0, h0), at_t(t0, h1), along),
                    (at_t(t1, h1), at_t(t1, h0), -along),
                    (at_t(t0, h0), at_t(t1, h0), Vec3::Y),
                    (at_t(t1, h1), at_t(t0, h1), -Vec3::Y),
                ] {
                    if h0 <= y0 + 1e-3 && want == Vec3::Y {
                        continue;
                    }
                    b.poly(s.finish.lining(), &[p, q, q + deep, p + deep], want, lining, Uv::World, true);
                }
            }
            wall(b, t, inner_len, lo, hi);
        }
    }

    // Floors: the polygon, the stairwell cut out (in the core's frame, the
    // pieces in front of it, behind it, and either side); the ground
    // floor's its own unless it stands on one; the top a ceiling under a
    // flat roof (open over the last flight, railed round).
    let (fm, fc) = s.floor;
    let ceiling_c = scale(s.plaster, 0.95);
    let local = |p: Vec2| Vec2::new((p - core.o).dot(core.d), (p - core.o).dot(core.n));
    let inside: Vec<Vec2> = inner.iter().map(|p| local(*p)).collect();
    let outside: Vec<Vec2> = outer.iter().map(|p| local(*p)).collect();
    let strip = (0.0, STAIR);
    let pieces = |poly: &[Vec2], hole: Option<(f32, f32)>| -> Vec<Vec<Vec2>> {
        match hole {
            None => vec![poly.to_vec()],
            Some((v0, v1)) => vec![
                clip(poly, |p| v0 - p.y),
                clip(poly, |p| p.y - v1),
                clip(&clip(&clip(poly, |p| p.y - v0), |p| v1 - p.y), |p| strip.0 - p.x),
                clip(&clip(&clip(poly, |p| p.y - v0), |p| v1 - p.y), |p| p.x - strip.1),
            ]
            .into_iter()
            .filter(|q| q.len() >= 3)
            .collect(),
        }
    };
    let flat = |b: &mut Builder, poly: &[Vec2], y: f32, want: Vec3, mat: Mat, color: LinearRgba, solid: bool| {
        let pts: Vec<Vec3> = poly.iter().map(|p| core.p(p.x, y, p.y)).collect();
        b.poly(mat, &pts, want, color, Uv::World, solid);
    };
    if s.grounded {
        flat(b, &inside, s.base + 0.02, Vec3::Y, fm, fc, s.base > 0.05);
    }
    for k in 1..=s.storeys {
        let y = s.base + k as f32 * s.storey;
        let roof = k == s.storeys;
        let hole = stairs.filter(|_| k <= flights);
        for piece in pieces(&inside, hole) {
            flat(b, &piece, y - SLAB, Vec3::NEG_Y, s.finish.ceiling, ceiling_c, true);
            if !roof {
                let top: Vec<Vec3> = piece.iter().map(|p| core.p(p.x, y, p.y)).collect();
                b.collide(&top, Vec3::Y);
                flat(b, &piece, y + 0.005, Vec3::Y, fm, fc, false);
            }
        }
        if let Some((v0, v1)) = hole.filter(|_| !roof) {
            // The stairwell's sides, through the slab.
            for (p, q, want) in [((strip.1, v0), (strip.1, v1), -core.d3()), ((strip.0, v1), (strip.0, v0), core.d3()), ((strip.0, v0), (strip.1, v0), core.n3()), ((strip.1, v1), (strip.0, v1), -core.n3())] {
                let (p, q) = (core.p(p.0, y, p.1), core.p(q.0, y, q.1));
                b.poly(Mat::Concrete, &[p, q, q - Vec3::Y * SLAB, p - Vec3::Y * SLAB], want, ceiling_c, Uv::World, true);
            }
        }
        if roof {
            let (rm, rc) = s.flat_roof.unwrap_or((Mat::Plain, ceiling_c));
            for piece in pieces(&outside, hole) {
                flat(b, &piece, y, Vec3::Y, rm, rc, true);
            }
            if let Some(hole) = hole {
                opening(b, &core, strip, hole, y, (ceiling_c, scale(rc, 0.85)));
            }
        }
    }

    // The core: the stairs, walled on their open side and the corridor's
    // far side (a doorway through it on each storey).
    if let Some((v0, v1)) = stairs {
        made.flights += climb(b, &core, strip, (v0, v1), flights);
        for k in 0..s.storeys.min(flights + 1) {
            let y = s.base + k as f32 * s.storey;
            let ceiling = y + s.storey - SLAB;
            partition(b, &core, (Vec2::new(-PARTITION * 0.5, v0), Vec2::new(-PARTITION * 0.5, v1)), (y, ceiling), &[], (Mat::Concrete, scale(s.plaster, 0.9)));
            let mid = (v1 - v0) * 0.5;
            partition(b, &core, (Vec2::new(CORE_W + PARTITION * 0.5, v0), Vec2::new(CORE_W + PARTITION * 0.5, v1)), (y, ceiling), &[(mid - DOOR.0 * 0.5, mid + DOOR.0 * 0.5, DOOR.1)], (s.finish.walls, s.plaster));
        }
    }

    // Rooms: partitions out from the core (or from the middle, with none)
    // to some of the corners, a doorway in each, slices of the floor
    // between them; never the corners either side of the door.
    let count = (n / 3).clamp(3, 6);
    let hub = stairs.map(|(v0, v1)| (Vec2::new(-PARTITION, v0 - 0.1), Vec2::new(CORE_W + PARTITION, v1 + 0.1)));
    let core_edge = |from: Vec2| -> Vec2 {
        // Where the way in from a corner to the middle meets the core.
        let to = local(s.c);
        match hub {
            Some((lo, hi)) => {
                let d = to - from;
                let mut t = 1.0f32;
                for axis in 0..2 {
                    if d[axis].abs() > 1e-6 {
                        for edge in [lo[axis], hi[axis]] {
                            let u = (edge - from[axis]) / d[axis];
                            let p = from + d * u;
                            let other = 1 - axis;
                            if u > 0.0 && u < t && p[other] >= lo[other] - 1e-3 && p[other] <= hi[other] + 1e-3 {
                                t = u;
                            }
                        }
                    }
                }
                from + d * t
            }
            None => from + (to - from) * 0.75,
        }
    };
    let mut walls = 0;
    for j in 0..count {
        let corner = (j * n / count + front + n / (2 * count)) % n;
        // (Not at the door's facet.)
        if corner == front || corner == (front + 1) % n {
            continue;
        }
        let from = local(inner[corner]);
        let to = core_edge(from);
        let len = from.distance(to);
        if len < 1.5 {
            continue;
        }
        walls += 1;
        for k in 0..s.storeys {
            let y = s.base + k as f32 * s.storey;
            let mid = len * 0.5;
            partition(b, &core, (from, to), (y, y + s.storey - SLAB), &[(mid - DOOR.0 * 0.5, mid + DOOR.0 * 0.5, DOOR.1)], (s.finish.walls, s.plaster));
        }
    }
    made.rooms += walls.max(1) * s.storeys;
    // The lamps (see [`super::lighting`]): each storey a ring of them round
    // the core (out of it), strips in the core at the stairs' foot and
    // along its corridor, all lighting one space, the floor inside the
    // walls.
    let reach = s.r - THICK / (std::f32::consts::PI / n as f32).cos();
    let (lo, hi) = outer.iter().map(|p| local(*p)).fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
    let ring = (std::f32::consts::PI * reach * reach / 28.0).round().clamp(4.0, 24.0) as usize;
    for k in 0..s.storeys {
        let y0 = s.base + k as f32 * s.storey;
        let ceiling = y0 + s.storey - SLAB;
        let id = b.lights.space(Space { o: core.o, d: core.d, n: core.n, u: (lo.x, hi.x), v: (lo.y, hi.y), y: (y0, y0 + s.storey), round: Some((s.c, reach)) });
        for j in 0..ring {
            let a = s.turn + std::f32::consts::TAU * (j as f32 + 0.5) / ring as f32;
            let p = s.c + Vec2::from_angle(a) * reach * 0.62;
            let q = local(p);
            if hub.is_some_and(|(h0, h1)| q.cmpge(h0 - Vec2::splat(0.5)).all() && q.cmple(h1 + Vec2::splat(0.5)).all()) {
                continue;
            }
            hang(b, p, ceiling, Vec2::from_angle(a + std::f32::consts::FRAC_PI_2), s.finish.lamps, id);
        }
        if let Some((v0, v1)) = stairs {
            let foot = core.p(STAIR * 0.5, 0.0, (v0 - 0.6).max(0.4));
            hang(b, Vec2::new(foot.x, foot.z), ceiling, core.d, Fixture::Strip, id);
            let along = core.p(STAIR + PARTITION + CORRIDOR * 0.5, 0.0, (v0 + v1) * 0.5);
            hang(b, Vec2::new(along.x, along.z), ceiling, core.n, Fixture::Strip, id);
        }
    }
    // Its ways about (see [`super::floorplan`]): the floor inside its walls
    // storey by storey, the core's flights, the door on the street.
    let world = |p: Vec2| {
        let q = core.p(p.x, 0.0, p.y);
        Vec2::new(q.x, q.z)
    };
    let rect = |(u0, u1): (f32, f32), (v0, v1): (f32, f32)| vec![world(Vec2::new(u0, v0)), world(Vec2::new(u1, v0)), world(Vec2::new(u1, v1)), world(Vec2::new(u0, v1))];
    let (a, c) = (outer[front], outer[(front + 1) % n]);
    let (mid, out) = ((a + c) * 0.5, ((a + c) * 0.5 - s.c).normalize_or(Vec2::Y));
    let dw = if a.distance(c) - 2.0 * margin >= door_w { door_w } else { DOOR.0 };
    // (A crown's door's on the roof it stands on.)
    let door = (mid - out * (THICK + 0.8), at(mid + out * 1.2, s.base), dw);
    let half = STAIR * 0.5;
    let up = stairs.map(|(v0, v1)| (rect(strip, (v0, v1)), world(Vec2::new(half, v0 - 0.6)), world(Vec2::new(half, v1 + 0.6)), [half, v0, v1]));
    let well = up.as_ref().map(|u| [u.0[0], u.0[1], u.0[2], u.0[3]]);
    let head = plan(b, (s.base, s.storey, s.storeys), inner.clone(), up, flights, door, s.head, |u, y, v| core.p(u, y, v));
    made.head = head.zip(well);
    // Its flat roof, if the stairs come up onto it (in from its edge; what
    // goes up on it after, a crown, is allowed for then).
    if let (Some((head, well)), Some(_)) = (made.head, s.flat_roof) {
        let outline = outer.iter().map(|p| s.c + (*p - s.c) * ((s.r - 0.6) / s.r).max(0.0)).collect();
        roof_plan(b, s.base + s.height(), outline, well, head);
    }
    // (Those on its roof kept for what's built on it.)
    b.indoors.walls.retain(|w| (w.y.0 - top).abs() < 0.3);
    made
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;
    use crate::procedural::NavGraph;
    use crate::procedural::mesh::srgb;

    fn shell(storeys: usize, roof: bool) -> Shell {
        Shell {
            o: Vec2::ZERO,
            d: Vec2::X,
            n: Vec2::Y,
            w: 16.0,
            dep: 12.0,
            storeys,
            storey: 3.0,
            base: 0.0,
            outside: Walls { mat: Mat::Flats, color: srgb(0.9, 0.9, 0.9), foot: 0.8, facade: Some((3.2, 3.0)) },
            glazing: Some(FLATS_GLASS),
            plaster: srgb(0.9, 0.9, 0.86),
            floor: (Mat::Planks, srgb(0.6, 0.45, 0.3)),
            finish: Finish::PLAIN,
            flat_roof: roof.then_some((Mat::Plain, srgb(0.5, 0.5, 0.5))),
            door_side: 0,
            wide_door: false,
            stairs: true,
        }
    }

    /// The building `build` puts up on the ground in `b`, its ways put in
    /// with a street along `street` (z) to join, in the street's nav: the
    /// nav, the collision world, and how many nodes were laid.
    fn ways(mut b: Builder, street: f32) -> (NavGraph, CollisionWorld, usize) {
        let laid = b.indoors.nodes.len() + b.indoors.pending.len();
        let mut nav = NavGraph::default();
        let (a, c) = (nav.add_node(Vec3::new(-60.0, 0.0, street)), nav.add_node(Vec3::new(60.0, 0.0, street)));
        nav.add_edge(a, c, Vec::new());
        let world = CollisionWorld::new(b.collision.clone(), 2.0);
        super::super::floorplan::merge(&mut nav, &mut b);
        (nav, world, laid)
    }

    /// Where in a building someone could stand (`at` heights, across
    /// `lo` to `hi` every half metre) that no node on that floor is in clear
    /// sight of, 6 m or nearer (a room without a way about it); and how
    /// many places were looked at.
    fn out_of_the_way(nav: &NavGraph, world: &mut CollisionWorld, at: &[f32], (lo, hi): (Vec2, Vec2)) -> (Vec<Vec3>, usize) {
        use super::super::floorplan::room_for;
        let mut near = Vec::new();
        let mut lost = Vec::new();
        let mut checked = 0;
        for &y in at {
            let (nx, nz) = (((hi.x - lo.x) / 0.5) as usize, ((hi.y - lo.y) / 0.5) as usize);
            for (i, j) in (0..=nx).flat_map(|i| (0..=nz).map(move |j| (i, j))) {
                let p = Vec3::new(lo.x + i as f32 * 0.5, y, lo.y + j as f32 * 0.5);
                // On a floor there (not a ramp), under a roof, with room.
                let Some(hit) = world.ray(p + Vec3::Y, p - Vec3::Y * 0.3) else { continue };
                let feet = p + Vec3::Y * (1.0 - 1.3 * hit.t);
                if hit.normal.y < 0.99 || (feet.y - y).abs() > 0.05 || world.ray(feet + Vec3::Y * 0.3, feet + Vec3::Y * 5.0).is_none() || !room_for(world, feet, &mut near) {
                    continue;
                }
                checked += 1;
                let seen = |world: &mut CollisionWorld, q: Vec3| [0.5, 1.3].iter().all(|h| world.clear(feet + Vec3::Y * *h, q + Vec3::Y * *h));
                let mut by = nav.near(feet, 6.0).into_iter().filter(|k| (nav.nodes[*k as usize].y - feet.y).abs() < 0.1);
                if !by.any(|k| seen(world, nav.nodes[k as usize])) {
                    lost.push(feet);
                }
            }
        }
        (lost, checked)
    }

    #[test]
    fn a_buildings_ways_go_from_the_street_to_every_room_storey_and_roof() {
        // A street along the front (or the back, with the door there): every
        // node's put in and reached from it, there are nodes on every storey
        // and the roof, and wherever there's room to stand inside, one in
        // sight close by.
        let wide = Shell { w: 30.0, dep: 22.0, ..shell(3, true) };
        for (s, street) in [(shell(3, true), -5.0), (Shell { door_side: 2, ..shell(4, true) }, 17.0), (wide, -5.0)] {
            let mut b = Builder::default();
            let g = [Vec3::new(-80.0, 0.0, -80.0), Vec3::new(80.0, 0.0, -80.0), Vec3::new(80.0, 0.0, 80.0), Vec3::new(-80.0, 0.0, 80.0)];
            b.poly(Mat::Plain, &g, Vec3::Y, srgb(0.4, 0.5, 0.3), Uv::World, true);
            build(&mut b, &s, &mut Rng::new(3));
            let (nav, mut world, _) = ways(b, street);
            let label = format!("{} by {}, door side {}", s.w, s.dep, s.door_side);
            let (dist, _) = nav.dijkstra(0);
            assert!(dist.iter().all(|d| d.is_finite()), "{label}: some can't be got to");
            for k in 0..=s.storeys {
                let on = (0..nav.nodes.len()).filter(|i| nav.indoor[*i] && (nav.nodes[*i].y - k as f32 * s.storey).abs() < 0.01).count();
                assert!(on >= 4, "{label}: {on} on storey {k}");
            }
            let at: Vec<f32> = (0..s.storeys).map(|k| k as f32 * s.storey).collect();
            let (lost, of) = out_of_the_way(&nav, &mut world, &at, (Vec2::splat(0.1), Vec2::new(s.w, s.dep) - 0.1));
            assert!(lost.is_empty() && of > 300 * s.storeys, "{label}: {} of {of} places nowhere near a way: {:?}", lost.len(), &lost[..lost.len().min(8)]);
        }
        // A round tower and the crown on its roof: up through the tower,
        // into the crown and out onto the roof round it.
        let tower = round(3);
        let mut b = Builder::default();
        let g = [Vec3::new(-80.0, 0.0, -80.0), Vec3::new(80.0, 0.0, -80.0), Vec3::new(80.0, 0.0, 80.0), Vec3::new(-80.0, 0.0, 80.0)];
        b.poly(Mat::Plain, &g, Vec3::Y, srgb(0.4, 0.5, 0.3), Uv::World, true);
        let made = build_round(&mut b, &tower, &mut Rng::new(3));
        let h = tower.height();
        let crown = Round { r: 9.6, turn: 0.2, storeys: 1, storey: 3.0, base: h, glazing: None, stairs: false, grounded: false, head: made.head, ..tower };
        build_round(&mut b, &crown, &mut Rng::new(3));
        let (nav, mut world, _) = ways(b, -20.0);
        let (dist, _) = nav.dijkstra(0);
        assert!(dist.iter().all(|d| d.is_finite()), "round: some can't be got to");
        let roofed = |k: usize, covered: bool| nav.indoor[k] && (nav.nodes[k].y - h).abs() < 0.01 && nav.covered[k] == covered;
        let (inside, out) = ((0..nav.nodes.len()).filter(|k| roofed(*k, true)).count(), (0..nav.nodes.len()).filter(|k| roofed(*k, false)).count());
        assert!(inside >= 3 && out >= 6, "round: {inside} in the crown, {out} on the roof round it");
        let at: Vec<f32> = (0..=tower.storeys).map(|k| k as f32 * tower.storey).collect();
        let (lost, of) = out_of_the_way(&nav, &mut world, &at, (Vec2::splat(-12.0), Vec2::splat(12.0)));
        assert!(lost.is_empty() && of > 1500, "round: {} of {of} places nowhere near a way: {:?}", lost.len(), &lost[..lost.len().min(8)]);
    }

    #[test]
    fn every_room_corridor_and_flight_has_a_lamp_and_its_light_stays_in() {
        use crate::procedural::lighting::{bake, from_rgb9e5};
        // A small building, a wide one (its floors split across too), a
        // warehouse (one hall a storey) and a round tower: every space has
        // a lamp, hanging in it, under its ceiling; baked, the walls inside
        // are lit and the facade isn't.
        let warehouse = Shell { wide_door: true, finish: Finish::BARE, ..shell(2, true) };
        let shells = [shell(3, true), Shell { w: 30.0, dep: 22.0, ..shell(3, true) }, warehouse];
        for (k, s) in shells.iter().enumerate() {
            let mut b = Builder::default();
            build(&mut b, s, &mut Rng::new(3));
            let rooms = b.lights.spaces.len();
            assert!(rooms >= s.storeys * 2, "building {k}: {rooms} spaces");
            for (j, space) in b.lights.spaces.iter().enumerate() {
                let lamps: Vec<_> = b.lights.lamps.iter().filter(|l| l.space == j as u32).collect();
                assert!(!lamps.is_empty(), "building {k}: space {j} has no lamp");
                assert!(lamps.iter().all(|l| space.contains(l.at) && l.at.y > space.y.1 - 1.2), "building {k}: a lamp outside space {j}");
            }
            let baked = bake(&mut b).expect("baked");
            let light = |m: Mat| -> Vec<f32> {
                let buf = &b.bufs[m as usize];
                let at = |uv: [f32; 2]| ((uv[1] * baked.height as f32) as usize) * baked.width as usize + (uv[0] * baked.width as f32) as usize;
                buf.uv1.iter().map(|uv| from_rgb9e5(baked.texels[at(*uv)])[0]).collect()
            };
            let walls = light(s.finish.walls);
            let facade: Vec<f32> = [Mat::FlatsCut, Mat::FlatsBlank, Mat::Flats].into_iter().flat_map(light).collect();
            // (Some, under partitions, face the floor they stand on.)
            let lit = walls.iter().filter(|l| **l > 20.0).count();
            assert!(lit * 10 > walls.len() * 9, "building {k}: {} of {} of the walls inside dark", walls.len() - lit, walls.len());
            assert!(!facade.is_empty() && facade.iter().all(|l| *l == 0.0), "building {k}: the facade lit");
        }
        let mut b = Builder::default();
        build_round(&mut b, &round(3), &mut Rng::new(3));
        assert_eq!(b.lights.spaces.len(), 3);
        assert!(b.lights.lamps.len() >= 3 * 5);
    }

    /// The ground, as a city has it, and the shell on it.
    fn world(s: &Shell) -> (CollisionWorld, Made) {
        let mut b = Builder::default();
        let g = [Vec3::new(-50.0, 0.0, -50.0), Vec3::new(50.0, 0.0, -50.0), Vec3::new(50.0, 0.0, 50.0), Vec3::new(-50.0, 0.0, 50.0)];
        b.poly(Mat::Plain, &g, Vec3::Y, srgb(0.4, 0.5, 0.3), Uv::World, true);
        let made = build(&mut b, s, &mut Rng::new(3));
        (CollisionWorld::new(b.collision, 2.0), made)
    }

    /// A round tower 12 m across its corners' circle, 4 storeys, its door
    /// facing -z; on the ground.
    fn round(storeys: usize) -> Round {
        let s = shell(storeys, true);
        Round {
            c: Vec2::ZERO,
            r: 12.0,
            sides: 14,
            turn: 0.3,
            front: Vec2::NEG_Y,
            storeys,
            storey: 3.6,
            base: 0.0,
            outside: Walls { mat: Mat::Office, color: srgb(0.7, 0.8, 0.9), foot: 0.8, facade: Some((3.0, 3.6)) },
            glazing: Some(OFFICE_GLASS),
            plaster: s.plaster,
            floor: s.floor,
            finish: s.finish,
            flat_roof: s.flat_roof,
            stairs: true,
            grounded: true,
            head: None,
        }
    }

    #[test]
    fn a_round_tower_has_a_door_windows_floors_and_stairs_to_its_roof() {
        let s = round(4);
        let mut b = Builder::default();
        let g = [Vec3::new(-50.0, 0.0, -50.0), Vec3::new(50.0, 0.0, -50.0), Vec3::new(50.0, 0.0, 50.0), Vec3::new(-50.0, 0.0, 50.0)];
        b.poly(Mat::Plain, &g, Vec3::Y, srgb(0.4, 0.5, 0.3), Uv::World, true);
        let made = build_round(&mut b, &s, &mut Rng::new(3));
        assert_eq!(made.flights, 4, "a flight a storey and one onto the roof");
        assert!(made.rooms >= 3 * 4, "{} rooms", made.rooms);
        let panes = b.panes.len();
        assert!(panes >= 13 * 4 - 1, "{panes} panes");
        let mut w = CollisionWorld::new(b.collision.clone(), 2.0);
        // In at the door from the street (its facet the one facing -z),
        // through the wall; beside it, the wall.
        let outer = s.corners(false);
        let f = s.front_facet();
        let mid = (outer[f] + outer[(f + 1) % 14]) * 0.5;
        assert!(mid.y < -10.0, "the door's facet is at {mid}");
        let (out, door) = (at(mid * 1.3, 1.5), at(mid * 0.8, 1.5));
        assert!(w.clear(out, door), "the door's shut");
        let beside = at(mid + (outer[(f + 1) % 14] - outer[f]).normalize() * 2.0, 1.5);
        assert!(!w.clear(beside * Vec3::new(1.3, 1.0, 1.3), beside * Vec3::new(0.8, 1.0, 0.8)), "the wall by the door's open");
        // A window, through the wall, on the far side, up a storey.
        let back = (outer[(f + 7) % 14] + outer[(f + 8) % 14]) * 0.5;
        let up = 3.6 + 1.8;
        assert!(w.clear(at(back * 1.2, up), at(back * 0.9, up)), "no window through the wall");
        // A floor every storey, and the roof, off to one side of the core.
        let spot = Vec3::new(6.0, 0.0, 0.0);
        for k in 1..=4 {
            let y = k as f32 * 3.6;
            let hit = w.ray(spot + Vec3::Y * (y + 1.0), spot + Vec3::Y * (y - 1.0)).map(|h| y + 1.0 - 2.0 * h.t);
            assert!(hit.is_some_and(|h| (h - y).abs() < 0.05), "no floor at {y}: {hit:?}");
        }
        // Up the stairs: a ray down onto each flight's middle meets it
        // halfway up its storey.
        let (core, stairs) = s.core();
        let (v0, v1) = stairs.expect("stairs");
        for k in 0..4 {
            let middle = core.p(STAIR * 0.5, 0.0, (v0 + v1) * 0.5);
            let want = k as f32 * 3.6 + 1.8;
            let from = middle + Vec3::Y * (want + 1.0);
            let hit = w.ray(from, from - Vec3::Y * 2.0).map(|h| from.y - 2.0 * h.t);
            assert!(hit.is_some_and(|y| (y - want).abs() < 0.2), "flight {k}: {hit:?}");
        }
    }

    #[test]
    fn the_crown_on_a_round_tower_is_a_room_with_a_door_onto_the_roof() {
        let tower = round(3);
        let mut b = Builder::default();
        build_round(&mut b, &tower, &mut Rng::new(3));
        let h = 3.0 * 3.6;
        let crown = Round { r: 9.6, turn: 0.2, storeys: 1, storey: 3.0, base: h, glazing: None, stairs: false, grounded: false, ..tower };
        let made = build_round(&mut b, &crown, &mut Rng::new(3));
        assert_eq!(made.flights, 0);
        let mut w = CollisionWorld::new(b.collision.clone(), 2.0);
        // From the roof outside it, in at its door; a ceiling over the
        // stairs coming up inside it.
        let outer = crown.corners(false);
        let f = crown.front_facet();
        let mid = (outer[f] + outer[(f + 1) % 14]) * 0.5;
        assert!(w.clear(at(mid * 1.15, h + 1.4), at(mid * 0.8, h + 1.4)), "its door's shut");
        let over = Vec3::new(0.0, h + 0.5, 0.0);
        let hit = w.ray(over, over + Vec3::Y * 5.0).map(|h| over.y + 5.0 * h.t);
        assert!(hit.is_some_and(|y| (y - (h + 3.0 - SLAB)).abs() < 0.05), "no ceiling: {hit:?}");
    }

    #[test]
    fn the_door_is_open_and_the_walls_are_shut() {
        let s = shell(3, true);
        let (mut w, made) = world(&s);
        assert_eq!(made.flights, 3);
        // Through the door, at head height: nothing in the way to the
        // middle of the ground floor; through a wall beside it, the wall.
        let door = s.p(s.w * 0.5, 1.6, -2.0);
        assert!(w.clear(door, s.p(s.w * 0.5, 1.6, 4.0)), "the door's shut");
        assert!(!w.clear(s.p(3.0, 0.5, -2.0), s.p(3.0, 0.5, 4.0)), "a wall's open");
        // Up the stairs: a ray down onto each flight's middle meets it
        // halfway up its storey.
        let (v0, v1) = s.stairs().expect("stairs");
        for k in 0..3 {
            let mid = s.p(THICK + STAIR * 0.5, 0.0, (v0 + v1) * 0.5);
            let want = k as f32 * s.storey + s.storey * 0.5;
            let from = mid + Vec3::Y * (want + 1.0);
            let hit = w.ray(from, from - Vec3::Y * 2.0).map(|h| from.y - 2.0 * h.t);
            assert!(hit.is_some_and(|y| (y - want).abs() < 0.2), "flight {k}: {hit:?}");
        }
        // The roof is shut but over the stairs.
        let over = s.p(s.w * 0.7, 20.0, s.dep * 0.5);
        assert!(w.ray(over, over - Vec3::Y * 30.0).is_some_and(|h| (20.0 - 30.0 * h.t - 9.0).abs() < 0.05));
    }

    #[test]
    fn the_stairs_and_the_wall_by_them_have_no_holes() {
        // Drawn: the stairs' sides (seen through the windows beside them),
        // and the outside wall's inner face up through each floor's
        // thickness where the floor is open over the stairs.
        let s = shell(3, true);
        let mut b = Builder::default();
        build(&mut b, &s, &mut Rng::new(5));
        let drawn: Vec<[Vec3; 3]> = b
            .bufs
            .iter()
            .flat_map(|buf| buf.indices.chunks(3).map(|t| [0, 1, 2].map(|i| Vec3::from_array(buf.positions[t[i] as usize]))).collect::<Vec<_>>())
            .collect();
        let crosses = |a: Vec3, c: Vec3| {
            drawn.iter().any(|t| {
                let (e1, e2, d) = (t[1] - t[0], t[2] - t[0], c - a);
                let p = d.cross(e2);
                let det = e1.dot(p);
                if det.abs() < 1e-9 {
                    return false;
                }
                let o = a - t[0];
                let (u, q) = (o.dot(p) / det, o.cross(e1));
                let (v, w) = (d.dot(q) / det, e2.dot(q) / det);
                u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&w)
            })
        };
        let (v0, v1) = s.stairs().expect("stairs");
        for k in 0..s.flights() {
            let y = k as f32 * s.storey;
            for f in [0.2, 0.5, 0.8] {
                let v = v0 + (v1 - v0) * f;
                // Between the underside and the treads, on either side (just
                // in from the walls either side, not through them).
                let mid = y + s.storey * f - 0.1;
                for (from, to) in [(THICK + 0.005, THICK + 0.1), (THICK + STAIR - 0.005, THICK + STAIR - 0.1)] {
                    assert!(crosses(s.p(from, mid, v), s.p(to, mid, v)), "flight {k}: no side at {f} along (from u {from})");
                }
            }
            // The wall's face over the stairs, in the floor above's thickness.
            let band = y + s.storey - SLAB * 0.5;
            if k + 1 < s.storeys {
                assert!(crosses(s.p(THICK + 0.2, band, (v0 + v1) * 0.5), s.p(THICK - 0.05, band, (v0 + v1) * 0.5)), "floor {}: the wall's open over the stairs", k + 1);
            }
        }
    }

    #[test]
    fn every_window_cut_in_the_facade_looks_through_the_wall() {
        let tris = |b: &Builder, m: Mat| -> Vec<[Vec3; 3]> {
            let buf = &b.bufs[m as usize];
            buf.indices.chunks(3).map(|t| [0, 1, 2].map(|i| Vec3::from_array(buf.positions[t[i] as usize]))).collect()
        };
        // Whether the segment from `a` to `c` goes through triangle `t`.
        let crosses = |a: Vec3, c: Vec3, t: &[Vec3; 3]| {
            let (e1, e2, d) = (t[1] - t[0], t[2] - t[0], c - a);
            let p = d.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-9 {
                return false;
            }
            let s = a - t[0];
            let (u, q) = (s.dot(p) / det, s.cross(e1));
            let (v, w) = (d.dot(q) / det, e2.dot(q) / det);
            u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&w)
        };
        for (w, dep, storeys, door_side) in [(16.0, 12.0, 3, 0), (25.0, 19.0, 2, 2), (9.6, 9.6, 2, 0)] {
            let s = Shell { w, dep, door_side, ..shell(storeys, true) };
            let mut b = Builder::default();
            build(&mut b, &s, &mut Rng::new(5));
            let cut = tris(&b, Mat::FlatsCut);
            let walls: Vec<[Vec3; 3]> = [Mat::Plain, Mat::Plaster, Mat::Concrete].into_iter().flat_map(|m| tris(&b, m)).collect();
            let g = s.glazing.expect("windows");
            let centre = s.p(s.w * 0.5, 0.0, s.dep * 0.5);
            let corners = [(0.0, 0.0), (s.w, 0.0), (s.w, s.dep), (0.0, s.dep)];
            let mut windows = 0;
            for side in 0..4 {
                let (a, c) = (corners[side], corners[(side + 1) % 4]);
                let (pa, pc) = (s.p(a.0, 0.0, a.1), s.p(c.0, 0.0, c.1));
                let len = pa.distance(pc);
                let along = (pc - pa) / len;
                let inward = (centre - (pa + pc) * 0.5).normalize();
                let bays = (len / 3.2f32).round().max(1.0);
                for k in 0..storeys {
                    for j in 0..bays as usize {
                        let t = (j as f32 + (g.across.0 + g.across.1) * 0.5) * len / bays;
                        let y = (k as f32 + (g.up.0 + g.up.1) * 0.5) * s.storey;
                        let at = pa + along * t + Vec3::Y * y;
                        // A window cut out here (the facade's cut face in
                        // front of it): nothing of the wall behind it.
                        let outside = at - inward * 0.05;
                        if !cut.iter().any(|tri| crosses(outside, at + inward * 0.05, tri)) {
                            continue;
                        }
                        windows += 1;
                        let blocked = walls.iter().any(|tri| crosses(at + inward * 0.02, at + inward * (THICK + 0.1), tri));
                        assert!(!blocked, "{w}x{dep}: window {j} of storey {k} on side {side} looks into the wall");
                        // And a pane of glass in it, a little way in.
                        let glass = b.panes.iter().any(|p| {
                            let d = at + inward * (THICK * 0.4) - p.centre;
                            d.dot(p.normal).abs() < 1e-3 && d.dot(p.along.normalize()).abs() < p.along.length() && d.y.abs() < p.up.length()
                        });
                        assert!(glass, "{w}x{dep}: window {j} of storey {k} on side {side} has no glass");
                    }
                }
            }
            assert!(windows > 4, "{w}x{dep}: only {windows} windows");
            // As many panes as windows; none of them in the meshes.
            assert_eq!(b.panes.len(), windows);
            assert!(b.bufs[Mat::Glass as usize].indices.is_empty());
        }
    }

    #[test]
    fn a_broken_window_lets_you_into_the_room() {
        let s = Shell { w: 16.0, dep: 12.0, door_side: 2, ..shell(2, true) };
        let mut b = Builder::default();
        build(&mut b, &s, &mut Rng::new(5));
        let panes = b.panes.clone();
        let mut world = crate::collision::CollisionWorld::with_panes(b.collision, b.panes, 2.0);
        // From 2 m outside each pane, straight in, 2 m past the facade.
        let mut into = 0;
        for (k, p) in panes.iter().enumerate() {
            let (from, to) = (p.centre + p.normal * 2.0, p.centre - p.normal * (2.0 + THICK));
            let hit = world.ray(from, to).expect("the glass");
            assert_eq!(hit.tri.and_then(|t| world.pane_of(t)), Some(k as u32), "pane {k} not in its window");
            world.break_pane(k as u32, from.lerp(to, hit.t), -p.normal);
            // Broken: on into the room, nothing in the way (a wall inside
            // could be there, but not the facade, nor the window's sides).
            if world.ray(from, to).is_none() {
                into += 1;
            } else {
                let t = world.ray(from, to).unwrap().t * from.distance(to);
                assert!(t > 2.0 + THICK, "pane {k}: stopped {t} m in, at the wall");
            }
        }
        assert!(into * 2 > panes.len(), "only {into} of {} windows open into a room", panes.len());
        // And a body can't get past a window's sides: they're lined.
        let p = panes[0];
        let side = p.centre + p.along.normalize() * (p.along.length() + 0.05) + p.normal * 0.5;
        assert!(world.ray(side, side - p.normal * (1.0 + THICK)).is_some(), "no lining at the window's side");
    }

    #[test]
    fn walls_inside_meet_the_outside_ones_between_windows() {
        // Wide and deep enough for rooms off the corridor and across.
        for (w, dep, seed) in [(16.0, 12.0, 1), (25.0, 19.0, 2), (31.0, 15.0, 3), (19.0, 26.0, 4)] {
            let s = Shell { w, dep, ..shell(2, true) };
            let mut b = Builder::default();
            build(&mut b, &s, &mut Rng::new(seed));
            let mut world = CollisionWorld::new(b.collision, 2.0);
            let g = s.glazing.expect("windows");
            let y = s.storey * (g.up.0 + g.up.1) * 0.5;
            // Just inside each wall with rooms against it, along each
            // window: nothing in the way (a wall meeting it there would be).
            let bays = |len: f32| (len / 3.2f32).round().max(1.0);
            for side in 0..3 {
                let len = if side == 0 { s.dep } else { s.w };
                let at = |t: f32| match side {
                    0 => Vec2::new(s.w - THICK - 0.05, t),
                    1 => Vec2::new(t, THICK + 0.05),
                    _ => Vec2::new(s.w - t, s.dep - THICK - 0.05),
                };
                let bay = len / bays(len);
                for j in 0..bays(len) as usize {
                    let (t0, t1) = ((j as f32 + g.across.0) * bay + 0.05, (j as f32 + g.across.1) * bay - 0.05);
                    let (a, c) = (at(t0), at(t1));
                    let along = side;
                    if a.x.min(c.x) < THICK + STAIR + 0.5 {
                        continue;
                    }
                    let (p, q) = (s.p(a.x, y, a.y), s.p(c.x, y, c.y));
                    assert!(world.clear(p, q), "{w}x{dep}: a wall meets window {j} along {along} ({p} to {q})");
                }
            }
        }
    }

    #[test]
    fn facades_face_out_and_walls_inside_face_in_whichever_way_round() {
        // The frame one way round and the other (along the front, into it).
        for n in [Vec2::Y, Vec2::NEG_Y] {
            let s = Shell { n, ..shell(2, true) };
            let mut b = Builder::default();
            build(&mut b, &s, &mut Rng::new(1));
            let centre = s.p(s.w * 0.5, 0.0, s.dep * 0.5);
            let out = |m: Mat| {
                let buf = &b.bufs[m as usize];
                buf.positions.iter().zip(&buf.normals).filter(|(_, n)| n[1].abs() < 0.5).map(|(p, n)| (Vec3::from_array(*p) - centre).dot(Vec3::from_array(*n)) > 0.0).collect::<Vec<_>>()
            };
            let facade: Vec<bool> = [Mat::FlatsCut, Mat::FlatsBlank].into_iter().flat_map(out).collect();
            assert!(!facade.is_empty() && facade.iter().all(|o| *o), "a facade faces in ({n})");
            // Inside, the walls' faces (and the partitions') mostly face in.
            let inner = out(s.finish.walls);
            let facing_in = inner.iter().filter(|o| !**o).count();
            assert!(facing_in * 2 > inner.len(), "{facing_in} of {} face in ({n})", inner.len());
        }
    }
}
