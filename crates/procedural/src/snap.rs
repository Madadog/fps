//! A piece being put up drawn to those already there ([`fit`]), as by a
//! magnet: its faces flush with theirs, or up against them, or its middle
//! in line with theirs, whichever's nearest, each way at once; one being
//! dragged out has the edges being dragged drawn to them instead, so it's
//! made as long as the gap it's to fill. So a wall meets the one before it
//! at a corner with nothing showing, a floor ends where the wall under it
//! does, and a roof's as wide as what it's to cover, with nobody counting
//! metres.
//!
//! It goes by boxes: what's put up fills one ([`Place`]), and those near it
//! that stand the same way up, square to it ([`squared`] turns it so
//! first), are taken in its axes. Each way (across, up and away) there are a
//! few places it could go; of all the ways of putting those together it
//! goes the least way off from where it was held that doesn't leave it
//! inside something: or a little further, to rest against more of what's
//! there (a floor on the walls under it, not just inside them; a wall's end
//! full against another's, not corner to corner).

use bevy_math::{Quat, Vec3};

/// The box something put up fills: its middle, how it's turned, and half
/// how big it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub middle: Vec3,
    pub rot: Quat,
    pub half: Vec3,
}

/// How far (m) two may be into each other and still be only touching.
const HAIR: f32 = 0.01;
/// Resting against one more thing is worth going this much further for (of
/// its reach, squared), up to this many of them.
const RESTS: (f32, usize) = (0.3, 4);
/// Up or down it's drawn this many times less readily than across: it's
/// stood on whatever the crosshair's on, which is mostly just right.
const UP: f32 = 6.0;
/// Something dragged out isn't drawn to be smaller than this (m).
const LEAST: f32 = 0.2;

impl Place {
    /// How far off (m) something this big is drawn from: a small thing's
    /// to be put just where it's held.
    pub fn reach(&self) -> f32 {
        (0.3 * self.half.max_element() + 0.15).clamp(0.15, 0.8)
    }

    /// The other box as it is in this one's axes, about this one's middle:
    /// its low corner and its high one; none, if it's not square to it.
    fn seen(&self, other: &Place) -> Option<(Vec3, Vec3)> {
        let turn = self.rot.inverse() * other.rot;
        let mut half = Vec3::ZERO;
        for (k, axis) in Vec3::AXES.into_iter().enumerate() {
            let way = (turn * axis).abs();
            if way.max_element() < 0.9999 {
                return None;
            }
            half += way.round() * other.half[k];
        }
        let middle = self.rot.inverse() * (other.middle - self.middle);
        Some((middle - half, middle + half))
    }

    /// Whether the two touch, or are no further apart than `by` (m): of any
    /// way they're turned (by their boxes, apart along none of the axes two
    /// boxes can be apart along).
    pub fn meets(&self, other: &Place, by: f32) -> bool {
        let axes = |p: &Place| Vec3::AXES.map(|a| p.rot * a);
        let (a, b, off) = (axes(self), axes(other), other.middle - self.middle);
        let along = |n: Vec3| {
            let spread = |axes: &[Vec3; 3], half: Vec3| (0..3).map(|k| (axes[k] * half[k]).dot(n).abs()).sum::<f32>();
            off.dot(n).abs() <= spread(&a, self.half) + spread(&b, other.half) + by
        };
        let crossed = a.iter().flat_map(|u| b.iter().map(|v| u.cross(*v))).filter(|n| n.length_squared() > 1e-4).map(|n| n.normalize());
        a.iter().chain(&b).copied().chain(crossed).all(along)
    }
}

/// `rot` turned the least there is to be square to `to` (and stood up the
/// way it is); none, if that's further than `most` (radians), or they stand
/// too differently (round a planetoid from each other).
pub fn squared(rot: Quat, to: Quat, most: f32) -> Option<Quat> {
    let (up, theirs) = (rot * Vec3::Y, to * Vec3::Y);
    if up.dot(theirs) < 0.97 {
        return None;
    }
    let quarter = |k: i32| to * Quat::from_rotation_y(k as f32 * std::f32::consts::FRAC_PI_2);
    // (How far round from it each is, on the flat there.)
    let facing = |rot: Quat| (rot * Vec3::X).reject_from_normalized(theirs).normalize_or_zero();
    let best = (0..4).map(quarter).max_by(|a, b| facing(*a).dot(facing(rot)).total_cmp(&facing(*b).dot(facing(rot))))?;
    (facing(best).dot(facing(rot)) >= most.cos()).then_some(best)
}

/// One way of putting it along one of its axes: from where to where, how
/// far that is from where it was held (squared), and whether it's drawn to
/// anything there.
#[derive(Clone, Copy)]
struct Way {
    lo: f32,
    hi: f32,
    cost: f32,
    drawn: bool,
}

/// Where `place` goes, drawn to the ones near it: moved, or along the axes
/// `stretched` says are being dragged out (across, away) its edges moved
/// each on its own. Along an axis with nothing to be drawn to it stays as
/// it's held, or with `grid` goes a whole number of those from the nearest
/// one's edge. None, if there's nothing to be drawn to (or every way of it
/// is inside something).
pub fn fit(place: &Place, stretched: (bool, bool), near: &[Place], grid: Option<f32>) -> Option<Place> {
    let reach = place.reach();
    let half = place.half;
    let mut there: Vec<(Vec3, Vec3)> = near.iter().filter_map(|p| place.seen(p)).filter(|(lo, hi)| lo.cmple(half + reach).all() && hi.cmpge(-half - reach).all()).collect();
    if there.is_empty() {
        return None;
    }
    // (The nearest first: the grid's from that one's edge; and no more than
    // are ever about one place.)
    let off = |b: &(Vec3, Vec3)| (b.0 - half).max(-half - b.1).max(Vec3::ZERO).length_squared();
    there.sort_by(|a, b| off(a).total_cmp(&off(b)));
    there.truncate(12);
    let mut ways: [Vec<Way>; 3] = Default::default();
    for (k, ways) in ways.iter_mut().enumerate() {
        let h = half[k];
        let on = |v: f32| grid.filter(|_| k != 1).map_or(v, |g| there[0].0[k] + ((v - there[0].0[k]) / g).round() * g);
        let edges = there.iter().flat_map(|b| [b.0[k], b.1[k]]);
        let left = reach * reach;
        if match k { 0 => stretched.0, 2 => stretched.1, _ => false } {
            let ends = |v: f32| {
                let mut ends: Vec<(f32, f32, bool)> = edges.clone().filter(|e| (e - v).abs() <= reach).map(|e| (e, (e - v).powi(2), true)).collect();
                ends.push((on(v), left, false));
                ends.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.total_cmp(&b.0)));
                ends.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-3);
                ends.truncate(5);
                ends
            };
            for (lo, a, drawn_lo) in ends(-h) {
                for (hi, b, drawn_hi) in ends(h) {
                    if hi - lo >= LEAST {
                        ways.push(Way { lo, hi, cost: (a + b) * 0.5, drawn: drawn_lo || drawn_hi });
                    }
                }
            }
        } else {
            let dear = if k == 1 { UP } else { 1.0 };
            let moved = |by: f32, cost: f32, drawn: bool| Way { lo: by - h, hi: by + h, cost, drawn };
            for b in &there {
                let (lo, hi) = (b.0[k], b.1[k]);
                // (Its edge to theirs: flush, or up against it; or their
                // middles in line, if it's all but there.)
                for by in [lo + h, hi - h, lo - h, hi + h] {
                    if by.abs() <= reach {
                        ways.push(moved(by, by * by * dear, true));
                    }
                }
                let by = (lo + hi) * 0.5;
                if by.abs() <= reach * 0.5 {
                    ways.push(moved(by, by * by * 2.0 * dear + 1e-3, true));
                }
            }
            ways.push(moved(on(-h) + h, left, false));
        }
        ways.sort_by(|a, b| a.cost.total_cmp(&b.cost).then(a.lo.total_cmp(&b.lo)));
        ways.dedup_by(|a, b| (a.lo - b.lo).abs() < 1e-3 && (a.hi - b.hi).abs() < 1e-3);
        ways.truncate(10);
    }
    let worth = RESTS.0 * reach * reach;
    let mut best: Option<(f32, [Way; 3])> = None;
    for x in &ways[0] {
        for y in &ways[1] {
            for z in &ways[2] {
                let cost = x.cost + y.cost + z.cost;
                // (However much it'd rest against, no better.)
                if best.as_ref().is_some_and(|b| cost - worth * RESTS.1 as f32 >= b.0) {
                    break;
                }
                let (lo, hi) = (Vec3::new(x.lo, y.lo, z.lo), Vec3::new(x.hi, y.hi, z.hi));
                let (mut inside, mut rests) = (false, 0);
                for b in &there {
                    // How far into it each way: touching one way, and well
                    // into it both others, its face is against that one's.
                    let deep = hi.min(b.1) - lo.max(b.0);
                    let into = deep.cmpgt(Vec3::splat(HAIR));
                    inside |= into.all();
                    rests += (into.bitmask().count_ones() == 2 && deep.min_element() > -HAIR) as usize;
                }
                let cost = cost - worth * rests.min(RESTS.1) as f32;
                if !inside && best.as_ref().is_none_or(|b| cost < b.0) {
                    best = Some((cost, [*x, *y, *z]));
                }
            }
        }
    }
    let (_, [x, y, z]) = best.filter(|(_, ways)| ways.iter().any(|w| w.drawn))?;
    let (lo, hi) = (Vec3::new(x.lo, y.lo, z.lo), Vec3::new(x.hi, y.hi, z.hi));
    Some(Place { middle: place.middle + place.rot * ((lo + hi) * 0.5), rot: place.rot, half: (hi - lo) * 0.5 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(middle: [f32; 3], yaw: f32, size: [f32; 3]) -> Place {
        Place { middle: Vec3::from_array(middle), rot: Quat::from_rotation_y(yaw), half: Vec3::from_array(size) * 0.5 }
    }

    fn close(a: Vec3, b: [f32; 3]) -> bool {
        a.distance(Vec3::from_array(b)) < 1e-3
    }

    #[test]
    fn a_piece_held_near_another_goes_flush_with_it_and_up_against_it() {
        // A wall 4 m across, 3 high; another held past its end, a little
        // off: they make one wall, level at the top and flat along the face.
        let wall = at([0.0, 1.5, 0.0], 0.0, [4.0, 3.0, 0.3]);
        let next = fit(&at([4.3, 1.4, 0.2], 0.0, [4.0, 3.0, 0.3]), (false, false), &[wall], None).unwrap();
        assert!(close(next.middle, [4.0, 1.5, 0.0]), "{}", next.middle);
        // One turned a quarter, held by its end: a corner, flush outside.
        let side = fit(&at([1.95, 1.5, 2.4], std::f32::consts::FRAC_PI_2, [4.0, 3.0, 0.3]), (false, false), &[wall], None).unwrap();
        assert!(close(side.middle, [1.85, 1.5, 2.15]), "{}", side.middle);
        assert!(!side.meets(&at([0.0, 1.5, 0.0], 0.0, [3.99, 3.0, 0.29]), -0.01) && side.meets(&wall, 0.01));
        // Held too far off, or on its own: it's left where it is.
        assert!(fit(&at([6.0, 1.5, 0.0], 0.0, [4.0, 3.0, 0.3]), (false, false), &[wall], None).is_none_or(|p| !close(p.middle, [4.0, 1.5, 0.0])));
        assert!(fit(&at([9.0, 1.5, 0.0], 0.0, [4.0, 3.0, 0.3]), (false, false), &[wall], None).is_none());
        assert!(fit(&wall, (false, false), &[], None).is_none());
    }

    #[test]
    fn a_floor_dragged_over_four_walls_ends_where_they_do() {
        let half = std::f32::consts::FRAC_PI_2;
        let walls = [at([0.0, 1.5, 2.85], 0.0, [8.0, 3.0, 0.3]), at([0.0, 1.5, -2.85], 0.0, [8.0, 3.0, 0.3]), at([3.85, 1.5, 0.0], half, [5.4, 3.0, 0.3]), at([-3.85, 1.5, 0.0], half, [5.4, 3.0, 0.3])];
        // Dragged roughly from corner to corner, on their tops.
        let floor = fit(&at([0.1, 3.1, -0.15], 0.0, [7.5, 0.2, 5.6]), (true, true), &walls, None).unwrap();
        assert!(close(floor.middle, [0.0, 3.1, 0.0]) && close(floor.half, [4.0, 0.1, 3.0]), "{floor:?}");
        // (Not dragged, it's as big as it was.)
        let kept = fit(&at([0.1, 3.1, -0.15], 0.0, [7.5, 0.2, 5.6]), (false, false), &walls, None).unwrap();
        assert!(close(kept.half, [3.75, 0.1, 2.8]) && (kept.middle.y - 3.1).abs() < 1e-3);
    }

    #[test]
    fn a_piece_on_a_floor_keeps_to_its_grid_and_never_ends_inside_anything() {
        let floor = at([10.13, 0.1, 5.0], 0.0, [8.0, 0.2, 8.0]);
        let block = fit(&at([10.5, 0.7, 5.2], 0.0, [1.0, 1.0, 1.0]), (false, false), &[floor], Some(0.5)).unwrap();
        // (From the floor's own edge, at 6.13.)
        assert!(close(block.middle, [10.63, 0.7, 5.0]) || close(block.middle, [10.63, 0.7, 5.5]), "{}", block.middle);
        // Wherever it's held about a wall, it's up against it or clear.
        let wall = at([0.0, 1.5, 0.0], 0.0, [4.0, 3.0, 0.3]);
        for k in 0..400 {
            let p = Vec3::new((k % 20) as f32 * 0.27 - 2.6, 0.5 + (k % 7) as f32 * 0.5, (k / 20) as f32 * 0.13 - 1.3);
            let held = Place { middle: p, ..at([0.0; 3], 0.0, [1.0, 1.0, 1.0]) };
            if let Some(put) = fit(&held, (false, false), &[wall], None) {
                assert!(!put.meets(&wall, -0.011), "held at {p}: {}", put.middle);
                assert!(put.middle.distance(p) <= 3f32.sqrt() * held.reach() + 1e-3);
            }
        }
    }

    #[test]
    fn its_turned_square_to_the_other_if_its_near_enough_to_it() {
        let to = Quat::from_rotation_y(0.3);
        let turned = |yaw: f32, most: f32| squared(Quat::from_rotation_y(yaw), to, most).map(|q| q.angle_between(Quat::from_rotation_y(yaw)));
        assert!(turned(0.4, 0.6).is_some_and(|a| (a - 0.1).abs() < 1e-3));
        assert!(turned(0.4 + std::f32::consts::PI, 0.6).is_some_and(|a| (a - 0.1).abs() < 1e-3));
        assert!(turned(1.0, 0.6).is_none() && turned(1.0, 0.75).is_some());
        assert!(squared(Quat::from_rotation_x(1.0), to, 0.7).is_none());
        // On a planetoid, a neighbour stood a little differently: as it is.
        let tilted = Quat::from_rotation_z(0.1) * Quat::from_rotation_y(0.05);
        let there = Quat::from_rotation_z(0.05);
        assert!(squared(tilted, there, 0.6).is_some_and(|q| q.angle_between(there) < 1e-3));
    }

    #[test]
    fn boxes_meet_however_theyre_turned() {
        let a = at([0.0, 0.0, 0.0], 0.0, [2.0, 2.0, 2.0]);
        assert!(a.meets(&at([2.0, 0.0, 0.0], 0.0, [2.0, 2.0, 2.0]), 0.01) && !a.meets(&at([2.1, 0.0, 0.0], 0.0, [2.0, 2.0, 2.0]), 0.05));
        // (A corner towards it: 1.41 out.)
        let turned = |x: f32| at([x, 0.0, 0.0], std::f32::consts::FRAC_PI_4, [2.0, 2.0, 2.0]);
        assert!(a.meets(&turned(2.4), 0.0) && !a.meets(&turned(2.45), 0.0));
    }
}
