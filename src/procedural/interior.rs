//! Buildings that can be gone into: a rectangular shell of walls a storey
//! high after storey, a door at the front, floors with rooms off a
//! corridor, and stairs up through them all (to the roof, if it's flat).
//! A shell may start above the ground ([`Shell::base`]): a stepped tower's
//! upper tiers stand on the roof below, and a room on a roof (a plant room,
//! a hut) is a one-storey shell with no stairs, gone into from the roof.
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

use bevy::color::LinearRgba;
use bevy::math::{Vec2, Vec3};

use super::mesh::{Builder, Mat, Uv, Walls, at, mix, rand, scale};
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
    /// Inside: the walls and ceilings, and the floors.
    pub plaster: LinearRgba,
    pub floor: (Mat, LinearRgba),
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

/// What [`build`] made, for the count.
#[derive(Default)]
pub struct Made {
    pub rooms: usize,
    pub flights: usize,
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

/// A box over the rectangle `u0..u1` along the front, `v0..v1` in from it,
/// from height `y0` to `y1`.
#[allow(clippy::too_many_arguments)]
fn block(b: &mut Builder, s: &Shell, (u0, u1): (f32, f32), (y0, y1): (f32, f32), (v0, v1): (f32, f32), mat: Mat, color: LinearRgba, solid: bool) {
    if u1 - u0 < 1e-3 || y1 - y0 < 1e-3 || v1 - v0 < 1e-3 {
        return;
    }
    let c = s.p((u0 + u1) * 0.5, (y0 + y1) * 0.5, (v0 + v1) * 0.5);
    b.obox(mat, c, s.d3() * ((u1 - u0) * 0.5), Vec3::Y * ((y1 - y0) * 0.5), s.n3() * ((v1 - v0) * 0.5), color, solid);
}

/// A thin wall from `a` to `c` (in the shell's frame: (along, in)) between
/// heights `ys`, with doorways (from, to along it, and how high).
fn partition(b: &mut Builder, s: &Shell, (a, c): (Vec2, Vec2), (y0, y1): (f32, f32), doors: &[(f32, f32, f32)], color: LinearRgba) {
    let len = a.distance(c);
    let Some(dir) = (c - a).try_normalize() else { return };
    let side = dir.perp() * (PARTITION * 0.5);
    let piece = |b: &mut Builder, t0: f32, t1: f32, h0: f32, h1: f32| {
        if t1 - t0 < 1e-3 || h1 - h0 < 1e-3 {
            return;
        }
        let m = a + dir * ((t0 + t1) * 0.5);
        let centre = s.p(m.x, (h0 + h1) * 0.5, m.y);
        let along = s.d3() * dir.x + s.n3() * dir.y;
        let across = s.d3() * side.x + s.n3() * side.y;
        b.obox(Mat::Plain, centre, along * ((t1 - t0) * 0.5), Vec3::Y * ((h1 - h0) * 0.5), across, color, true);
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

/// Build the shell into `b`.
pub fn build(b: &mut Builder, s: &Shell, rng: &mut Rng) -> Made {
    let mut made = Made::default();
    let top = s.base + s.height();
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
                b.poly(Mat::Plain, &pts, inward, s.plaster, Uv::World, true);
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
                    b.poly(Mat::Plain, &[p, q, q + deep, p + deep], want, lining, Uv::World, true);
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
                b.poly(Mat::Plain, &pts, Vec3::NEG_Y, ceiling_c, Uv::World, true);
            } else {
                // (A box's underside is drawn darker: the ceiling as light
                // as the walls.)
                block(b, s, u, (y - SLAB, y), v, Mat::Plain, scale(s.plaster, 1.5), true);
                let pts = [s.p(u.0, y + 0.005, v.0), s.p(u.1, y + 0.005, v.0), s.p(u.1, y + 0.005, v.1), s.p(u.0, y + 0.005, v.1)];
                b.poly(fm, &pts, Vec3::Y, fc, Uv::World, false);
            }
        }
        // Over the stairs, where there's no slab, the outside wall's inner
        // face goes on up through the floor's thickness (the slabs round the
        // hole close its other sides).
        if let (Some((v0, v1)), false) = (hole, roof) {
            let band = [s.p(strip.0, y, v1), s.p(strip.0, y, v0), s.p(strip.0, y - SLAB, v0), s.p(strip.0, y - SLAB, v1)];
            b.poly(Mat::Plain, &band, s.d3(), s.plaster, Uv::World, true);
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
            if let Some((v0, v1)) = hole {
                // The sides of the opening, and a rail along it and its end.
                for (p, q, want) in [
                    (s.p(strip.1, y, v0), s.p(strip.1, y, v1), -s.d3()),
                    (s.p(strip.0, y, v1), s.p(strip.0, y, v0), s.d3()),
                    (s.p(strip.0, y, v0), s.p(strip.1, y, v0), s.n3()),
                    (s.p(strip.1, y, v1), s.p(strip.0, y, v1), -s.n3()),
                ] {
                    b.poly(Mat::Plain, &[p, q, q - Vec3::Y * SLAB, p - Vec3::Y * SLAB], want, ceiling_c, Uv::World, true);
                }
                let rail = scale(rc, 0.85);
                partition(b, s, (Vec2::new(strip.1 + PARTITION * 0.5, v0), Vec2::new(strip.1 + PARTITION * 0.5, v1)), (y, y + RAIL), &[], rail);
                partition(b, s, (Vec2::new(strip.0, v0 - PARTITION * 0.5), Vec2::new(strip.1 + PARTITION, v0 - PARTITION * 0.5)), (y, y + RAIL), &[], rail);
            }
        }
    }

    // The stairs: a flight a storey, treads and risers to be seen, a ramp
    // to walk on; walled off from the rooms along the corridor.
    if let Some((v0, v1)) = stairs {
        let steps = (s.storey / RISER).ceil() as usize;
        let tread = scale(s.floor.1, 0.9);
        let under = scale(s.plaster, 0.85);
        for k in 0..flights {
            let y = s.base + k as f32 * s.storey;
            for j in 0..steps {
                let (f0, f1) = (j as f32 / steps as f32, (j + 1) as f32 / steps as f32);
                let (va, vb) = (v0 + (v1 - v0) * f0, v0 + (v1 - v0) * f1);
                // (Each tread's middle on the slope walked up.)
                let rise = |j: f32| y + s.storey * ((j + 0.5) / steps as f32).clamp(0.0, 1.0);
                let (ya, yb) = (if j == 0 { y } else { rise(j as f32 - 1.0) }, rise(j as f32));
                b.poly(Mat::Stone, &[s.p(strip.0, yb, va), s.p(strip.1, yb, va), s.p(strip.1, yb, vb), s.p(strip.0, yb, vb)], Vec3::Y, tread, Uv::World, false);
                b.poly(Mat::Stone, &[s.p(strip.0, ya, va), s.p(strip.1, ya, va), s.p(strip.1, yb, va), s.p(strip.0, yb, va)], -s.n3(), scale(tread, 0.8), Uv::World, false);
                // Its sides, down to the underside (seen through the
                // windows beside them), a hair in from the walls either side.
                let under_at = |v: f32| (y + s.storey * (v - v0) / (v1 - v0) - 0.3).max(y);
                for (u, out) in [(strip.0 + 0.01, -s.d3()), (strip.1 - 0.01, s.d3())] {
                    let side = [s.p(u, yb, va), s.p(u, yb, vb), s.p(u, under_at(vb), vb), s.p(u, under_at(va), va)];
                    b.poly(Mat::Stone, &side, out, scale(tread, 0.7), Uv::World, false);
                }
            }
            let (lo, hi) = (s.p(strip.0, y, v0), s.p(strip.1, y + s.storey, v1));
            let ramp = [lo, s.p(strip.1, y, v0), hi, s.p(strip.0, y + s.storey, v1)];
            b.collide(&ramp, Vec3::Y);
            // Its underside, a little under the treads' noses.
            let down = Vec3::Y * 0.3;
            let below = [lo - down, s.p(strip.1, y, v0) - down, hi - down, s.p(strip.0, y + s.storey, v1) - down];
            b.poly(Mat::Plain, &below, Vec3::NEG_Y, under, Uv::World, true);
            // The wall between it and the corridor.
            let wall_u = strip.1 + PARTITION * 0.5;
            partition(b, s, (Vec2::new(wall_u, v0), Vec2::new(wall_u, v1)), (y, y + s.storey - SLAB), &[], s.plaster);
            made.flights += 1;
        }
        // On a top storey with no flight up from it (no flat roof), the
        // well the last one comes up through is walled off from the
        // corridor too, and railed across its front end.
        if flights < s.storeys {
            let y = s.base + flights as f32 * s.storey;
            let wall_u = strip.1 + PARTITION * 0.5;
            partition(b, s, (Vec2::new(wall_u, v0), Vec2::new(wall_u, v1)), (y, y + s.storey - SLAB), &[], s.plaster);
            partition(b, s, (Vec2::new(strip.0, v0 - PARTITION * 0.5), Vec2::new(strip.1 + PARTITION, v0 - PARTITION * 0.5)), (y, y + RAIL), &[], s.plaster);
        }
    }

    // Rooms: off the far side of the corridor, front to back, each with a
    // doorway onto it. (No stairs: a few, one through to the next.)
    let width = s.w - THICK - corridor;
    let depth = s.dep - 2.0 * THICK;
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
                partition(b, s, (Vec2::new(u, THICK), Vec2::new(u, s.dep - THICK)), (y0, ceiling), &doors, s.plaster);
            }
            // Between the rooms, a doorway too, off to one side.
            for &c in &cuts {
                let door = rand(rng, 0.3, (width - DOOR.0 - 0.3).max(0.31));
                partition(b, s, (Vec2::new(corridor, c), Vec2::new(s.w - THICK, c)), (y0, ceiling), &[(door, door + DOOR.0, DOOR.1)], s.plaster);
            }
            // A wide floor's rooms split across too, a doorway through
            // each wall into the next.
            let columns = if width > 13.0 { ((width / rand(rng, 7.0, 10.0)).round() as usize).max(2) } else { 1 };
            for k in 1..columns {
                let u = between(corridor + width * k as f32 / columns as f32, bay_w, corridor + ROOM * 0.8, s.w - THICK - ROOM * 0.8);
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
                    partition(b, s, (Vec2::new(u, v0), Vec2::new(u, v1)), (y0, ceiling), &[(mid - DOOR.0 * 0.5, mid + DOOR.0 * 0.5, DOOR.1)], s.plaster);
                }
            }
            made.rooms += (edges.len() - 1) * columns;
        }
    } else {
        made.rooms += s.storeys;
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;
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
            flat_roof: roof.then_some((Mat::Plain, srgb(0.5, 0.5, 0.5))),
            door_side: 0,
            wide_door: false,
            stairs: true,
        }
    }

    /// The ground, as a city has it, and the shell on it.
    fn world(s: &Shell) -> (CollisionWorld, Made) {
        let mut b = Builder::default();
        let g = [Vec3::new(-50.0, 0.0, -50.0), Vec3::new(50.0, 0.0, -50.0), Vec3::new(50.0, 0.0, 50.0), Vec3::new(-50.0, 0.0, 50.0)];
        b.poly(Mat::Plain, &g, Vec3::Y, srgb(0.4, 0.5, 0.3), Uv::World, true);
        let made = build(&mut b, s, &mut Rng::new(3));
        (CollisionWorld::new(b.collision, 2.0), made)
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
            let (cut, walls) = (tris(&b, Mat::FlatsCut), tris(&b, Mat::Plain));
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
            let inner = out(Mat::Plain);
            let facing_in = inner.iter().filter(|o| !**o).count();
            assert!(facing_in * 2 > inner.len(), "{facing_in} of {} face in ({n})", inner.len());
        }
    }
}
