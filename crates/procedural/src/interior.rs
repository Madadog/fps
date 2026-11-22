//! Buildings that can be gone into, planned: a rectangular shell
//! ([`Shell`], [`plan`]) of storeys with a door at the front, rooms off a
//! corridor on each, and stairs up through them all (to the roof, if it's
//! flat); and a round tower ([`Round`], [`plan_round`]). Planned, each is a
//! [`Building`]: rooms and what joins them, from which everything's built
//! ([`super::building`]).
//!
//! A shell may start above the ground ([`Shell::base`]): a stepped tower's
//! upper tiers stand on the roof below, and a room on a roof (a plant room,
//! a hut) is a one-storey shell with no stairs, gone into from the roof.
//! (All of a lot's shells are taken into one building:
//! [`Building::absorb`].)
//!
//! A shell's stairs are one straight flight a storey, all stacked in a
//! strip along the left-hand wall (seen from the front), a room of their
//! own on each storey: each flight starts at the strip's front end and
//! comes up at its back end onto the floor above, a storey over the start
//! of the next. Before and behind them are landings, open to the corridor
//! that runs beside the strip, front to back; the rooms are off its other
//! side, each with a doorway onto it, in a row from front to back (and,
//! on a wide floor, side by side too, a doorway through each wall into
//! the next). The walls between rooms meet the outside ones between
//! windows (on a bay's edge), never across one.
//!
//! A round tower is a polygon of facets, each one bay of the facade (its
//! margins by the corners walled over), the door in the facet facing the
//! street. In the middle, a rectangular core: the same stairs, and a
//! corridor beside them; round it, four rooms, the walls between them
//! running out from the core's corners to the tower's, a doorway in each;
//! the one at the front, where the door is, and the one at the back are
//! open to the core. Its crown is a room on its roof, the stairs coming up
//! inside it, a door out onto the roof.
//!
//! Inside, a building's done in a [`Finish`] that suits its kind (plaster,
//! wallpaper or bare concrete; carpet, boards, parquet or tiles; suspended
//! panels overhead in offices), and lit by lamps hung from its ceilings
//! ([`Fixture`]).

use bevy_color::LinearRgba;
use bevy_math::Vec2;

pub use super::building::{FLATS_GLASS, Finish, Fixture, Glazing, OFFICE_GLASS, THICK};
use super::building::{Building, DOOR, ENTRANCE, LANDINGS, Link, Look, OUTSIDE, PARTITION, PITCH, Room, STAIR, Trim, Use, Way};
use super::mesh::{Mat, Walls, rand, scale, signed_area, srgb};
use crate::maze::Rng;

/// The corridor's width, beside the stairs.
const CORRIDOR: f32 = 1.4;
/// Rooms no smaller than this each way (m).
const ROOM: f32 = 3.2;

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
    /// The roof: flat (the stairs come up through it), or with something
    /// else to go on it (a gable: no stairs up onto it).
    pub flat_roof: Option<(Mat, LinearRgba)>,
    /// The way in: in the middle of the front (0) or the back (2); a big
    /// one (a warehouse's) or a door.
    pub door_side: usize,
    pub wide_door: bool,
    /// Stairs up through it (none in a room on a roof, gone into from the
    /// roof itself).
    pub stairs: bool,
}

impl Shell {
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

    fn look(&self) -> Look {
        Look {
            outside: self.outside,
            glazing: self.glazing,
            margin: 0.0,
            plaster: self.plaster,
            floor: self.floor,
            finish: self.finish,
            roof: self.flat_roof.unwrap_or((Mat::Plain, scale(self.plaster, 0.95))),
        }
    }
}

/// A room of `kind` over `u` × `v` on the storey from `y.0` to `y.1`,
/// floored otherwise than the rest if `floor` says.
fn room(kind: Use, u: (f32, f32), v: (f32, f32), y: (f32, f32), floor: Option<(Mat, LinearRgba)>) -> Room {
    Room { kind, floor, ..Room::rect(u, v, y) }
}

/// The stairs' column on the storey from `y.0` to `y.1`, `u` across and
/// the flight from `v.0` to `v.1` (the building `dep` deep): the room of
/// stairs, the landings before and behind it (tiled), each open to
/// `beside` (a corridor) if there is one; a flight up from it if `up`
/// says, to what (the next room of stairs, as yet unbuilt, or
/// [`OUTSIDE`]: the roof); with no flight up, a rail across its foot.
/// The rooms' numbers: the stairs, the landing before, the landing
/// behind.
#[allow(clippy::too_many_arguments)]
fn stair_column(b: &mut Building, u: (f32, f32), v: (f32, f32), dep: (f32, f32), y: (f32, f32), up: Option<u32>, rail: bool) -> (u32, u32, u32) {
    let landing = Some((LANDINGS.0, srgb(LANDINGS.1, LANDINGS.2, LANDINGS.3)));
    let first = b.rooms.len() as u32;
    b.rooms.push(room(Use::Stairs { head: 2 }, u, v, y, None));
    b.rooms.push(room(Use::Hall, u, (dep.0, v.0), y, landing));
    b.rooms.push(room(Use::Hall, u, (v.1, dep.1), y, landing));
    let (stairs, before, behind) = (first, first + 1, first + 2);
    let mid = (u.0 + u.1) * 0.5;
    b.links.push(Link { a: stairs, b: behind, at: Vec2::new(mid, v.1), way: Way::Open });
    match up {
        Some(to) => {
            b.links.push(Link { a: stairs, b: before, at: Vec2::new(mid, v.0), way: Way::Open });
            b.links.push(Link { a: stairs, b: to, at: Vec2::new(mid, (v.0 + v.1) * 0.5), way: Way::Flight });
        }
        None if rail => b.links.push(Link { a: stairs, b: before, at: Vec2::new(mid, v.0), way: Way::Rail }),
        None => b.links.push(Link { a: stairs, b: before, at: Vec2::new(mid, v.0), way: Way::Open }),
    }
    (stairs, before, behind)
}

/// The shell, planned: its rooms and what joins them.
pub fn plan(s: &Shell, rng: &mut Rng) -> Building {
    let mut b = Building { o: s.o, d: s.d, n: s.n, base: s.base, grounded: s.base <= 0.05, looks: vec![s.look()], rooms: Vec::new(), links: Vec::new(), trim: Trim::default() };
    let stairs = s.stairs();
    let flights = if stairs.is_some() { s.flights() } else { 0 };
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
    let door_u = (s.w * 0.5).max(corridor + door_w * 0.5 + 0.3).min(s.w - THICK - door_w * 0.5 - 0.1);
    let (bay, _) = s.outside.facade.unwrap_or((s.storey, s.storey));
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
    // The middles of the walls either side of the corridor: the stairs',
    // and the rooms'.
    let (by_stairs, by_rooms) = (strip.1 + PARTITION * 0.5, corridor - PARTITION * 0.5);
    let left = if stairs.is_some() { by_rooms } else { 0.0 };
    let width = s.w - THICK - corridor;
    let depth = s.dep - 2.0 * THICK;
    for k in 0..s.storeys {
        let y = (k as f32 * s.storey, (k + 1) as f32 * s.storey);
        let first = b.rooms.len();
        // The stairs' column and the corridor beside it.
        let hall = stairs.map(|v| {
            // (The next storey's stairs are the first room put up for it.)
            let up = (k < flights).then(|| if k + 1 < s.storeys { u32::MAX - 1 } else { OUTSIDE });
            let (stairs, before, behind) = stair_column(&mut b, (0.0, by_stairs), v, (0.0, s.dep), y, up, k >= 1);
            let hall = b.rooms.len() as u32;
            b.rooms.push(room(Use::Hall, (by_stairs, by_rooms), (0.0, s.dep), y, None));
            b.links.push(Link { a: before, b: hall, at: Vec2::new(by_stairs, v.0 * 0.5), way: Way::Open });
            b.links.push(Link { a: behind, b: hall, at: Vec2::new(by_stairs, (v.1 + s.dep) * 0.5), way: Way::Open });
            (stairs, hall)
        });
        // Rooms: off the far side of the corridor, front to back, each with
        // a doorway onto it. (No stairs: a few, one through to the next.)
        if width >= ROOM && !s.wide_door {
            let most = ((depth / ROOM) as usize).max(1);
            let count = ((depth / rand(rng, 4.5, 7.0)).round() as usize).clamp(1, most);
            let mut cuts: Vec<f32> = (1..count)
                .map(|j| THICK + depth * j as f32 / count as f32 + rand(rng, -0.6, 0.6))
                .map(|c| between(c, bay_d, THICK + ROOM * 0.8, s.dep - THICK - ROOM * 0.8))
                .collect();
            cuts.retain(|c| *c > THICK + ROOM * 0.8 && *c < s.dep - THICK - ROOM * 0.8);
            cuts.dedup_by(|a, b| (*a - *b).abs() < ROOM);
            // Between the rooms, a doorway too, off to one side.
            let doors: Vec<f32> = cuts.iter().map(|_| rand(rng, 0.3, (width - DOOR.0 - 0.3).max(0.31))).collect();
            // A wide floor's rooms split across too, a doorway through
            // each wall into the next.
            let columns = if width > 13.0 { ((width / rand(rng, 7.0, 10.0)).round() as usize).max(2) } else { 1 };
            let mut across: Vec<f32> = (1..columns)
                .map(|k| between(corridor + width * k as f32 / columns as f32, bay_w, corridor + ROOM * 0.8, s.w - THICK - ROOM * 0.8))
                .collect();
            // (On the ground floor, none where the door is.)
            across.retain(|u| k > 0 || (u - door_u).abs() > door_w * 0.5 + 0.3);
            let mut us = vec![left];
            us.extend(&across);
            us.push(s.w);
            let mut vs = vec![0.0];
            vs.extend(&cuts);
            vs.push(s.dep);
            let (cols, rows) = (us.len() - 1, vs.len() - 1);
            let rooms = b.rooms.len() as u32;
            let at = |col: usize, row: usize| rooms + (col * rows + row) as u32;
            // One room a storey floored otherwise, if any is (tiled, a
            // flat's kitchen), never the same one storey after storey.
            let wet = s.finish.wet.filter(|_| cols * rows >= 2).map(|wet| ((k * 3 + 1) % (cols * rows), wet));
            for col in 0..cols {
                for row in 0..rows {
                    let floor = wet.filter(|(which, _)| *which == col * rows + row).map(|(_, wet)| wet);
                    b.rooms.push(room(Use::Room, (us[col], us[col + 1]), (vs[row], vs[row + 1]), y, floor));
                }
            }
            if let Some((_, hall)) = hall {
                for row in 0..rows {
                    let mid = (vs[row].max(THICK) + vs[row + 1].min(s.dep - THICK)) * 0.5;
                    b.links.push(Link { a: hall, b: at(0, row), at: Vec2::new(by_rooms, mid), way: Way::Door { w: DOOR.0, h: DOOR.1 } });
                }
            }
            for (row, (&c, &door)) in cuts.iter().zip(&doors).enumerate() {
                // (Not where a wall across meets it: beside that.)
                let mut door = door;
                for &u in &across {
                    let (lo, hi) = (u - corridor - PARTITION * 0.5 - 0.15, u - corridor + PARTITION * 0.5 + 0.15);
                    if door < hi && door + DOOR.0 > lo {
                        door = if lo - DOOR.0 >= 0.3 { lo - DOOR.0 } else { hi };
                    }
                }
                let u = corridor + door + DOOR.0 * 0.5;
                let col = (0..cols).find(|col| u < us[col + 1]).unwrap_or(cols - 1);
                b.links.push(Link { a: at(col, row), b: at(col, row + 1), at: Vec2::new(u, c), way: Way::Door { w: DOOR.0, h: DOOR.1 } });
            }
            for (col, &u) in across.iter().enumerate() {
                for row in 0..rows {
                    let mid = (vs[row].max(THICK) + vs[row + 1].min(s.dep - THICK)) * 0.5;
                    b.links.push(Link { a: at(col, row), b: at(col + 1, row), at: Vec2::new(u, mid), way: Way::Door { w: DOOR.0, h: DOOR.1 } });
                }
            }
        } else {
            // One hall a storey, the corridor (if there is one) open to it.
            let it = b.rooms.len() as u32;
            b.rooms.push(room(Use::Room, (left, s.w), (0.0, s.dep), y, None));
            if let Some((_, hall)) = hall {
                b.links.push(Link { a: hall, b: it, at: Vec2::new(by_rooms, s.dep * 0.5), way: Way::Open });
            }
        }
        // (The flight below comes up to this storey's stairs.)
        if let Some((stairs, _)) = hall {
            for l in b.links.iter_mut().filter(|l| l.way == Way::Flight && l.b == u32::MAX - 1) {
                // (Its own flight, just put in, goes to the next storey's.)
                if l.a != stairs {
                    l.b = stairs;
                }
            }
        }
        // The door, on the ground floor; and the windows: every bay of
        // the facade on every side that a room's behind (those that don't
        // fit, by a corner, the door or the end of a wall inside, are
        // left walled over when it's built).
        let within = |b: &Building, p: Vec2| (first..b.rooms.len()).find(|r| b.rooms[*r].holds(p, 1e-3)).map(|r| r as u32);
        if k == 0 {
            let (at, inside) = if s.door_side == 2 { (Vec2::new(door_u, s.dep), Vec2::new(door_u, s.dep - 0.5)) } else { (Vec2::new(door_u, 0.0), Vec2::new(door_u, 0.5)) };
            if let Some(r) = within(&b, inside) {
                b.links.push(Link { a: r, b: OUTSIDE, at, way: Way::Door { w: door_w, h: door_h } });
            }
        }
        if let Some(g) = s.glazing {
            let corners = [Vec2::ZERO, Vec2::new(s.w, 0.0), Vec2::new(s.w, s.dep), Vec2::new(0.0, s.dep)];
            for side in 0..4 {
                let (a, c) = (corners[side], corners[(side + 1) % 4]);
                let (len, dir) = (a.distance(c), (c - a).normalize_or_zero());
                let (n, into) = (bays(len) as usize, Vec2::new(-dir.y, dir.x));
                let bay = len / n as f32;
                for j in 0..n {
                    let at = a + dir * ((j as f32 + (g.across.0 + g.across.1) * 0.5) * bay);
                    if let Some(r) = within(&b, at + into * 0.5) {
                        let way = Way::Window { w: (g.across.1 - g.across.0) * bay, sill: g.up.0 * s.storey, head: g.up.1 * s.storey, glass: true };
                        b.links.push(Link { a: r, b: OUTSIDE, at, way });
                    }
                }
            }
        }
    }
    b
}

// ---------------------------------------------------------------------------
// Round towers

/// A round tower to be gone into: a regular polygon of `sides` facets
/// round `c`, `r` out to its corners (the first at angle `turn`), its door
/// on the facet facing `front` (towards the street); otherwise as a
/// [`Shell`] is (`stairs`: stairs up through it; without, it's one room:
/// a crown on a tower's roof).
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
}

/// A round tower's core: a rectangle in its middle, `CORE_W` across, with
/// the stairs along its left side and the corridor beside them; the floor
/// before and after the flight [`LANDING`] deep each, before the core's
/// frame's edge.
const CORE_W: f32 = STAIR + PARTITION + CORRIDOR;
const LANDING: f32 = 1.3;

impl Round {
    /// Its corners, out at the facade.
    fn corners(&self) -> Vec<Vec2> {
        let n = self.sides.max(3);
        (0..n).map(|k| self.c + Vec2::from_angle(self.turn + std::f32::consts::TAU * k as f32 / n as f32) * self.r).collect()
    }

    /// The facet facing the street.
    fn front_facet(&self) -> usize {
        let o = self.corners();
        let n = o.len();
        (0..n).max_by(|&a, &b| {
            let mid = |k: usize| ((o[k] + o[(k + 1) % n]) * 0.5 - self.c).normalize_or_zero().dot(self.front);
            mid(a).total_cmp(&mid(b))
        })
        .unwrap_or(0)
    }

    /// Its frame, the core's: its corner (front left, seen from the
    /// street), across, and back from the street; how deep the core is;
    /// and its stairs' flight (from, to, back from the corner), or none,
    /// if there's no room for it, or no need.
    #[allow(clippy::type_complexity)]
    fn core(&self) -> ((Vec2, Vec2, Vec2), f32, Option<(f32, f32)>) {
        let n = -self.front.normalize_or(Vec2::Y);
        let d = Vec2::new(-n.y, n.x);
        let run = self.storey / PITCH;
        let dep = run + 2.0 * LANDING;
        let o = self.c - d * (CORE_W * 0.5) - n * (dep * 0.5);
        // Room round the core for rooms, a metre and more all round it.
        let cos = (std::f32::consts::PI / self.sides.max(3) as f32).cos();
        let apothem = (self.r - THICK / cos) * cos;
        let fits = Vec2::new(CORE_W * 0.5, dep * 0.5).length() + 1.5 < apothem;
        let flights = self.storeys - 1 + self.flat_roof.is_some() as usize;
        ((o, d, n), dep, (self.stairs && fits && flights > 0).then_some((LANDING, LANDING + run)))
    }
}

/// The round tower, planned: its rooms and what joins them.
pub fn plan_round(s: &Round, rng: &mut Rng) -> Building {
    let _ = rng;
    let ((o, d, n), _, stairs) = s.core();
    let outer = s.corners();
    let sides = outer.len();
    // One bay to a facet, a little in from its corners.
    let facet = outer[0].distance(outer[1]);
    let margin = THICK + 0.1;
    let outside = Walls { facade: s.outside.facade.map(|(_, storey)| (facet.max(1.0) * 4.0, storey)), ..s.outside };
    let look = Look { outside, glazing: s.glazing, margin, plaster: s.plaster, floor: s.floor, finish: s.finish, roof: s.flat_roof.unwrap_or((Mat::Plain, scale(s.plaster, 0.95))) };
    let mut b = Building { o, d, n, base: s.base, grounded: s.base <= 0.05, looks: vec![look], rooms: Vec::new(), links: Vec::new(), trim: Trim::default() };
    // Its corners in its own frame, anticlockwise there, and the facet
    // with the door.
    let local = |p: Vec2| Vec2::new((p - o).dot(d), (p - o).dot(n));
    let mut ring: Vec<Vec2> = outer.iter().map(|p| local(*p)).collect();
    let front = s.front_facet();
    let door_at = (local(outer[front]) + local(outer[(front + 1) % sides])) * 0.5;
    if signed_area(&ring) < 0.0 {
        ring.reverse();
    }
    let flights = if stairs.is_some() { s.storeys - 1 + s.flat_roof.is_some() as usize } else { 0 };
    let door = if facet - 2.0 * margin >= ENTRANCE.0 { ENTRANCE } else { DOOR };
    // The core's corners (out to the middle of its walls), and the
    // tower's corner each wall between rooms runs out to: the one
    // furthest out its way, of those in its quarter.
    let core = stairs.map(|(v0, v1)| {
        let (u0, u1) = (-PARTITION * 0.5, CORE_W + PARTITION * 0.5);
        [(Vec2::new(u0, v0), Vec2::new(-1.0, -1.0)), (Vec2::new(u1, v0), Vec2::new(1.0, -1.0)), (Vec2::new(u1, v1), Vec2::new(1.0, 1.0)), (Vec2::new(u0, v1), Vec2::new(-1.0, 1.0))]
    });
    let spokes = core.and_then(|corners| {
        let ends: Vec<Option<usize>> = corners
            .iter()
            .map(|&(at, way)| {
                let quarter = |p: Vec2| (p.x - at.x) * way.x >= 0.3 && (p.y - at.y) * way.y >= 0.3;
                (0..sides).filter(|k| quarter(ring[*k])).max_by(|a, b| (ring[*a] - at).normalize_or_zero().dot(way).total_cmp(&(ring[*b] - at).normalize_or_zero().dot(way)))
            })
            .collect();
        ends.iter().all(|e| e.is_some()).then(|| [0, 1, 2, 3].map(|k| (corners[k].0, ends[k].unwrap())))
    });
    for k in 0..s.storeys {
        let y = (k as f32 * s.storey, (k + 1) as f32 * s.storey);
        let first = b.rooms.len();
        match (stairs, spokes) {
            (Some((v0, v1)), Some(spokes)) => {
                let up = (k < flights).then(|| if k + 1 < s.storeys { u32::MAX - 1 } else { OUTSIDE });
                // The stairs (their landings the rooms before and behind
                // the core), and the corridor beside them.
                let stair = b.rooms.len() as u32;
                let (u0, um, u1) = (-PARTITION * 0.5, STAIR + PARTITION * 0.5, CORE_W + PARTITION * 0.5);
                b.rooms.push(room(Use::Stairs { head: 2 }, (u0, um), (v0, v1), y, None));
                b.rooms.push(room(Use::Hall, (um, u1), (v0, v1), y, None));
                let hall = stair + 1;
                // Round the core: before it, to its right, behind it, to
                // its left; each from one wall between rooms round the
                // outside to the next, then back along the core.
                let rooms = b.rooms.len() as u32;
                for q in 0..4 {
                    let ((from, start), (to, end)) = (spokes[q], spokes[(q + 1) % 4]);
                    let mut outline = Vec::new();
                    let mut at = start;
                    loop {
                        outline.push(ring[at]);
                        if at == end {
                            break;
                        }
                        at = (at + 1) % sides;
                    }
                    outline.extend([to, from]);
                    b.rooms.push(Room { outline, y, kind: Use::Room, look: 0, floor: None });
                }
                let (before, right, behind) = (rooms, rooms + 1, rooms + 2);
                let mid = (STAIR * 0.5, (um + u1) * 0.5);
                b.links.push(Link { a: stair, b: behind, at: Vec2::new(mid.0, v1), way: Way::Open });
                let foot = match up {
                    Some(_) => Way::Open,
                    None if k >= 1 => Way::Rail,
                    None => Way::Open,
                };
                b.links.push(Link { a: stair, b: before, at: Vec2::new(mid.0, v0), way: foot });
                if let Some(to) = up {
                    b.links.push(Link { a: stair, b: to, at: Vec2::new(mid.0, (v0 + v1) * 0.5), way: Way::Flight });
                }
                b.links.push(Link { a: hall, b: before, at: Vec2::new(mid.1, v0), way: Way::Open });
                b.links.push(Link { a: hall, b: behind, at: Vec2::new(mid.1, v1), way: Way::Open });
                b.links.push(Link { a: hall, b: right, at: Vec2::new(u1, (v0 + v1) * 0.5), way: Way::Door { w: DOOR.0, h: DOOR.1 } });
                for (q, &(from, end)) in spokes.iter().enumerate() {
                    b.links.push(Link { a: rooms + q as u32, b: rooms + ((q + 3) % 4) as u32, at: (from + ring[end]) * 0.5, way: Way::Door { w: DOOR.0, h: DOOR.1 } });
                }
                for l in b.links.iter_mut().filter(|l| l.way == Way::Flight && l.b == u32::MAX - 1 && l.a != stair) {
                    l.b = stair;
                }
            }
            _ => b.rooms.push(Room { outline: ring.clone(), y, kind: Use::Room, look: 0, floor: None }),
        }
        let within = |b: &Building, p: Vec2| (first..b.rooms.len()).find(|r| b.rooms[*r].holds(p, 1e-3)).map(|r| r as u32);
        let middle = local(s.c);
        if k == 0
            && let Some(r) = within(&b, door_at.lerp(middle, 0.1))
        {
            b.links.push(Link { a: r, b: OUTSIDE, at: door_at, way: Way::Door { w: door.0, h: door.1 } });
        }
        if let Some(g) = s.glazing {
            for f in 0..sides {
                let at = (ring[f] + ring[(f + 1) % sides]) * 0.5;
                if let Some(r) = within(&b, at.lerp(middle, 0.1)) {
                    let way = Way::Window { w: (g.across.1 - g.across.0) * (facet - 2.0 * margin), sill: g.up.0 * s.storey, head: g.up.1 * s.storey, glass: true };
                    b.links.push(Link { a: r, b: OUTSIDE, at, way });
                }
            }
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NavGraph;
    use crate::building::{Detail, SLAB};
    use crate::collision::CollisionWorld;
    use crate::mesh::{Builder, Uv, at, srgb};
    use bevy_math::Vec3;

    impl Shell {
        /// The point `u` along the front, `v` in from it, at height `y`.
        fn p(&self, u: f32, y: f32, v: f32) -> Vec3 {
            at(self.o + self.d * u + self.n * v, y)
        }
    }

    /// `s` planned and built into `b`.
    fn build(b: &mut Builder, s: &Shell, rng: &mut Rng) -> Building {
        let planned = plan(s, rng);
        planned.build(b, Detail::Full);
        planned
    }

    /// `s` planned (with `crown` on its roof, if any) and built into `b`.
    fn build_round(b: &mut Builder, s: &Round, crown: Option<&Round>, rng: &mut Rng) -> Building {
        let mut planned = plan_round(s, rng);
        if let Some(crown) = crown {
            planned.absorb(plan_round(crown, rng));
        }
        planned.build(b, Detail::Full);
        planned
    }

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
        let h = tower.storeys as f32 * tower.storey;
        let crown = Round { r: 9.6, turn: 0.2, storeys: 1, storey: 3.0, base: h, glazing: None, stairs: false, ..tower };
        build_round(&mut b, &tower, Some(&crown), &mut Rng::new(3));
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
        use crate::lighting::{bake, from_rgb9e5};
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
                // (Under the ceiling; by the stairs, on the wall.)
                assert!(lamps.iter().all(|l| space.contains(l.at) && l.at.y > space.y.0 + 1.9), "building {k}: a lamp outside space {j}");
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
        build_round(&mut b, &round(3), None, &mut Rng::new(3));
        assert!(b.lights.spaces.len() >= 3 * 5, "{} spaces", b.lights.spaces.len());
        assert!(b.lights.lamps.len() >= 3 * 5);
    }

    /// The ground, as a city has it, and the shell on it.
    fn world(s: &Shell) -> (CollisionWorld, Building) {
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
        }
    }

    #[test]
    fn a_round_tower_has_a_door_windows_floors_and_stairs_to_its_roof() {
        let s = round(4);
        let mut b = Builder::default();
        let g = [Vec3::new(-50.0, 0.0, -50.0), Vec3::new(50.0, 0.0, -50.0), Vec3::new(50.0, 0.0, 50.0), Vec3::new(-50.0, 0.0, 50.0)];
        b.poly(Mat::Plain, &g, Vec3::Y, srgb(0.4, 0.5, 0.3), Uv::World, true);
        let made = build_round(&mut b, &s, None, &mut Rng::new(3)).census();
        assert_eq!(made.1, 4, "a flight a storey and one onto the roof");
        assert!(made.0 >= 3 * 4, "{} rooms", made.0);
        let panes = b.panes.len();
        assert!(panes >= 13 * 4 - 1, "{panes} panes");
        let mut w = CollisionWorld::new(b.collision.clone(), 2.0);
        // In at the door from the street (its facet the one facing -z),
        // through the wall; beside it, the wall.
        let outer = s.corners();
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
        let ((o, d, n), _, stairs) = s.core();
        let (v0, v1) = stairs.expect("stairs");
        for k in 0..4 {
            let middle = at(o + d * (STAIR * 0.5) + n * ((v0 + v1) * 0.5), 0.0);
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
        let h = 3.0 * 3.6;
        let crown = Round { r: 9.6, turn: 0.2, storeys: 1, storey: 3.0, base: h, glazing: None, stairs: false, ..tower };
        assert_eq!(plan_round(&crown, &mut Rng::new(3)).census(), (1, 0));
        build_round(&mut b, &tower, Some(&crown), &mut Rng::new(3));
        let mut w = CollisionWorld::new(b.collision.clone(), 2.0);
        // From the roof outside it, in at its door; a ceiling over the
        // stairs coming up inside it.
        let outer = crown.corners();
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
        assert_eq!(made.census().1, 3);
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
