//! Blueprints: things to be put up at once, each several of the pieces the
//! world can be added to with ([`crate::additions`]). There are some ready
//! made ([`Kit`]: a hut, a watchtower, a fort...), and a player's own are
//! the pieces they've put up, copied: all that they are is a list of
//! [`Plan`]s stood on the ground about the origin, their front towards +z,
//! to be put somewhere ([`placed`]) or written down and read back
//! ([`written`], [`read`]).

use std::f32::consts::{FRAC_PI_2, PI};

use bevy_math::{Quat, Vec3};

use crate::additions::{Addition, Plan};
use crate::mesh::Mat;
use crate::snap::Place;

/// The blueprints there are to begin with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kit {
    Hut,
    Bunker,
    Watchtower,
    StairTower,
    Footbridge,
    Gatehouse,
    Fort,
}

/// Walls this thick (m), but for a bunker's and a fort's; floors, this.
const WALL: f32 = 0.25;
const SLAB: f32 = 0.2;

/// A blueprint being drawn up.
struct Draught {
    walls: Mat,
    plans: Vec<Plan>,
}

impl Draught {
    fn add(&mut self, kind: Addition, mat: Mat, at: [f32; 3], size: [f32; 3], thick: f32, yaw: f32) {
        self.plans.push(Plan { kind, mat, size: Vec3::from_array(size), thick, base: Vec3::from_array(at), yaw, tilt: Quat::IDENTITY });
    }

    /// Something that's a wall of one kind or another, `wide` across and
    /// `high`, its middle at `at`; `along` z rather than x.
    fn wall(&mut self, kind: Addition, at: [f32; 3], (wide, high): (f32, f32), thick: f32, along: bool) {
        self.add(kind, self.walls, at, [wide, high, 1.0], thick, if along { FRAC_PI_2 } else { 0.0 });
    }

    fn floor(&mut self, mat: Mat, at: [f32; 3], (wide, long): (f32, f32), thick: f32) {
        self.add(Addition::Floor, mat, at, [wide, 1.0, long], thick, 0.0);
    }

    fn block(&mut self, at: [f32; 3], size: [f32; 3]) {
        self.add(Addition::Block, self.walls, at, size, 1.0, 0.0);
    }
}

impl Kit {
    pub const ALL: [Kit; 7] = [Kit::Hut, Kit::Bunker, Kit::Watchtower, Kit::StairTower, Kit::Footbridge, Kit::Gatehouse, Kit::Fort];

    pub fn name(self) -> &'static str {
        match self {
            Kit::Hut => "Hut",
            Kit::Bunker => "Bunker",
            Kit::Watchtower => "Watchtower",
            Kit::StairTower => "Stair tower",
            Kit::Footbridge => "Footbridge",
            Kit::Gatehouse => "Gatehouse",
            Kit::Fort => "Fort",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Kit::Hut => "a hut 6 m by 5, a door in the front of it, windows in the other walls, a pitched roof",
            Kit::Bunker => "a low bunker with thick walls and a flat roof: slits to shoot from on three sides, the way in at the back",
            Kit::Watchtower => "a deck five metres up on four pillars, a battlement round it and a roof over it, stairs up the front",
            Kit::StairTower => "flights of stairs round a solid core, up to its top six metres up",
            Kit::Footbridge => "a bridge going away from you, with a ramp up at each end and fences along it: 22 m, clear by 2.5 m under the middle",
            Kit::Gatehouse => "an arched gate between two towers, battlements along the top, stairs up at the back",
            Kit::Fort => "a walled yard 24 m across: a gate, a tower at each corner, a walk round the top of the walls behind battlements, stairs up to it",
        }
    }

    /// What its walls are of unless the player says otherwise.
    pub fn mat(self) -> Mat {
        match self {
            Kit::Hut | Kit::Footbridge => Mat::Planks,
            Kit::Bunker | Kit::StairTower => Mat::Concrete,
            Kit::Watchtower | Kit::Gatehouse | Kit::Fort => Mat::Stone,
        }
    }

    /// The pieces it is, its walls made of `walls`.
    pub fn plans(self, walls: Mat) -> Vec<Plan> {
        use Addition::*;
        let mut d = Draught { walls, plans: Vec::new() };
        match self {
            Kit::Hut => {
                let (w, l, high) = (6.0, 5.0, 2.8);
                d.floor(Mat::Planks, [0.0, 0.0, 0.0], (w, l), SLAB);
                d.add(Slope, Mat::Planks, [0.0, 0.0, l * 0.5 + 0.35], [1.6, SLAB, 0.7], 1.0, 0.0);
                let (x, z) = ((w - WALL) * 0.5, (l - WALL) * 0.5);
                d.wall(Doorway, [0.0, SLAB, z], (w, high), WALL, false);
                d.wall(Window, [0.0, SLAB, -z], (w, high), WALL, false);
                d.wall(Window, [x, SLAB, 0.0], (l - 2.0 * WALL, high), WALL, true);
                d.wall(Window, [-x, SLAB, 0.0], (l - 2.0 * WALL, high), WALL, true);
                d.add(Roof, Mat::Ceramic, [0.0, SLAB + high, 0.0], [w + 0.8, 1.6, l + 0.8], 1.0, 0.0);
            }
            Kit::Bunker => {
                let (w, l, high, thick) = (7.0, 5.0, 2.5, 0.6);
                let (x, z) = ((w - thick) * 0.5, (l - thick) * 0.5);
                d.wall(Window, [0.0, 0.0, z], (w, high), thick, false);
                d.wall(Doorway, [0.0, 0.0, -z], (w, high), thick, false);
                d.wall(Window, [x, 0.0, 0.0], (l - 2.0 * thick, high), thick, true);
                d.wall(Window, [-x, 0.0, 0.0], (l - 2.0 * thick, high), thick, true);
                d.floor(walls, [0.0, high, 0.0], (w + 0.6, l + 0.6), 0.45);
            }
            Kit::Watchtower => {
                let (w, deck, thick) = (5.0, 5.0, 0.3);
                for (x, z) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                    let at = w * 0.5 - 0.4;
                    d.add(Pillar, walls, [x * at, 0.0, z * at], [0.7, deck, 1.0], 1.0, 0.0);
                    d.add(Pillar, Mat::Planks, [x * (at - 0.15), deck + thick, z * (at - 0.15)], [0.18, 2.6, 1.0], 1.0, 0.0);
                }
                d.floor(Mat::Planks, [0.0, deck, 0.0], (w, w), thick);
                let (rail, top) = (0.25, deck + thick);
                let edge = (w - rail) * 0.5;
                d.wall(Battlement, [0.0, top, -edge], (w, 1.4), rail, false);
                d.wall(Battlement, [edge, top, 0.0], (w - 2.0 * rail, 1.4), rail, true);
                d.wall(Battlement, [-edge, top, 0.0], (w - 2.0 * rail, 1.4), rail, true);
                // (A gap in the front one, at the top of the stairs.)
                let (way, side) = (1.6, (w - 1.6) * 0.5);
                d.wall(Wall, [(way + side) * 0.5, top, edge], (side, 1.0), rail, false);
                d.wall(Wall, [-(way + side) * 0.5, top, edge], (side, 1.0), rail, false);
                d.add(Roof, Mat::Ceramic, [0.0, top + 2.6, 0.0], [w + 0.6, 1.5, w + 0.6], 1.0, 0.0);
                d.add(Stairs, walls, [0.0, 0.0, w * 0.5 + 3.4], [way, top, 6.8], 1.0, 0.0);
            }
            Kit::StairTower => {
                let (run, wide, rise) = (3.6, 1.5, 1.5);
                let out = (run + wide) * 0.5;
                d.block([0.0, 0.0, 0.0], [run, 4.0 * rise, run]);
                // Each flight along a side of the core, from the corner
                // before it to a landing at the one after.
                for k in 0..4 {
                    let turn = Quat::from_rotation_y(k as f32 * FRAC_PI_2);
                    let foot = turn * Vec3::new(out, 0.0, 0.0) + Vec3::Y * (k as f32 * rise);
                    d.add(Stairs, walls, foot.to_array(), [wide, rise, run], 1.0, k as f32 * FRAC_PI_2);
                    // (The last runs on along the core, to get onto it by.)
                    let on = if k == 3 { 1.5 } else { 0.0 };
                    let corner = turn * Vec3::new(out, 0.0, -out) + Vec3::new(0.0, (k + 1) as f32 * rise - SLAB, -on * 0.5);
                    d.floor(walls, corner.to_array(), (wide, wide + on), SLAB);
                }
            }
            Kit::Footbridge => {
                let (wide, high, deck, ramp) = (2.6, 2.8, 12.0, 5.0);
                d.floor(Mat::Planks, [0.0, high - 0.3, 0.0], (wide, deck), 0.3);
                d.add(Slope, walls, [0.0, 0.0, (deck + ramp) * 0.5], [wide, high, ramp], 1.0, 0.0);
                d.add(Slope, walls, [0.0, 0.0, -(deck + ramp) * 0.5], [wide, high, ramp], 1.0, PI);
                for z in [-2.0, 2.0] {
                    d.block([0.0, 0.0, z], [wide - 0.4, high - 0.3, 0.6]);
                }
                for x in [-1.0, 1.0] {
                    d.add(Fence, Mat::Planks, [x * (wide * 0.5 - 0.06), high, 0.0], [deck, 1.1, 1.0], 1.0, FRAC_PI_2);
                }
            }
            Kit::Gatehouse => {
                let (tower, tall, way, over, deep) = (3.4, 6.5, 5.0, 5.0, 2.4);
                let (x, rail, top) = ((way + tower) * 0.5, 0.3, 1.3);
                d.add(Arch, walls, [0.0, 0.0, 0.0], [way, over, 1.0], deep, 0.0);
                d.wall(Battlement, [0.0, over, (deep - rail) * 0.5], (way, top), rail, false);
                for side in [-1.0, 1.0] {
                    d.block([side * x, 0.0, 0.0], [tower, tall, tower]);
                    let e = (tower - rail) * 0.5;
                    d.wall(Battlement, [side * x, tall, e], (tower, top), rail, false);
                    d.wall(Battlement, [side * x, tall, -e], (tower, top), rail, false);
                    d.wall(Battlement, [side * x + e, tall, 0.0], (tower - 2.0 * rail, top), rail, true);
                    d.wall(Battlement, [side * x - e, tall, 0.0], (tower - 2.0 * rail, top), rail, true);
                }
                // Up to the top of the arch, beside the way through it.
                d.add(Stairs, walls, [-(way * 0.5 - 0.5), 0.0, -deep * 0.5 - 3.2], [1.0, over, 6.4], 1.0, PI);
            }
            Kit::Fort => {
                let (across, high, thick, walk, top) = (24.0, 4.0, 0.8, 1.8, 1.4);
                let (tower, gate, rail) = (3.0, 6.0, 0.3);
                let (reach, edge, outside) = (across * 0.5 - tower * 0.5, across * 0.5 - thick * 0.5, across * 0.5 - rail * 0.5);
                let long = across - 2.0 * tower;
                // A turret at each corner, its floor as high as the walk's.
                for (x, z) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                    d.block([x * reach, 0.0, z * reach], [tower, high, tower]);
                    d.wall(Battlement, [x * reach, high, z * outside], (tower, top), rail, false);
                    d.wall(Battlement, [x * outside, high, z * (reach - rail * 0.5)], (tower - rail, top), rail, true);
                    for (i, j) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                        let at = tower * 0.5 - rail - 0.12;
                        d.add(Pillar, Mat::Planks, [x * reach + i * at, high, z * reach + j * at], [0.2, 2.7, 1.0], 1.0, 0.0);
                    }
                    d.add(Roof, Mat::Ceramic, [x * reach, high + 2.7, z * reach], [tower + 0.6, 1.5, tower + 0.6], 1.0, 0.0);
                }
                // The front: the gate, and the wall either side of it.
                d.wall(Arch, [0.0, 0.0, edge], (gate, high), thick, false);
                let side = (long - gate) * 0.5;
                for x in [-1.0, 1.0] {
                    d.wall(Wall, [x * (gate + side) * 0.5, 0.0, edge], (side, high), thick, false);
                }
                d.wall(Wall, [0.0, 0.0, -edge], (long, high), thick, false);
                d.wall(Wall, [edge, 0.0, 0.0], (long, high), thick, true);
                d.wall(Wall, [-edge, 0.0, 0.0], (long, high), thick, true);
                // The battlements along the outside of their tops, and the
                // walk behind, let into the yard.
                let inside = across * 0.5 - thick - walk * 0.5;
                for s in [-1.0, 1.0] {
                    d.wall(Battlement, [0.0, high, s * outside], (long, top), rail, false);
                    d.wall(Battlement, [s * outside, high, 0.0], (long, top), rail, true);
                    d.floor(Mat::Planks, [0.0, high - SLAB, s * inside], (long, walk), SLAB);
                    d.floor(Mat::Planks, [s * inside, high - SLAB, 0.0], (walk, long), SLAB);
                }
                // (Up to it at the back, along the yard.)
                d.add(Stairs, walls, [0.0, 0.0, -(across * 0.5 - thick - walk) + 2.7], [1.6, high, 5.4], 1.0, 0.0);
            }
        }
        d.plans
    }
}

/// The box a piece fills.
pub fn place_of(plan: &Plan) -> Place {
    Place { middle: plan.middle(), rot: plan.rot(), half: plan.half() }
}

/// The box round all of `plans`, square to the world: its low corner and
/// its high one.
pub fn bounds(plans: &[Plan]) -> (Vec3, Vec3) {
    plans.iter().map(place_of).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| {
        let reach = (0..3).map(|k| (p.rot * Vec3::AXES[k]).abs() * p.half[k]).sum::<Vec3>();
        (lo.min(p.middle - reach), hi.max(p.middle + reach))
    })
}

/// A blueprint's pieces with its origin at `at`, turned `yaw` about the
/// upright there (`tilt`: [`Plan::tilt`]).
pub fn placed(plans: &[Plan], at: Vec3, yaw: f32, tilt: Quat) -> Vec<Plan> {
    let rot = tilt * Quat::from_rotation_y(yaw);
    plans.iter().map(|p| Plan { base: at + rot * p.base, yaw: p.yaw + yaw, tilt, ..*p }).collect()
}

/// Pieces that are up, as a blueprint: about the middle of the underside of
/// them all, turned back `yaw` (so that way's its front).
pub fn drawn_up(up: &[Plan], yaw: f32) -> Vec<Plan> {
    let Some(tilt) = up.first().map(|p| p.tilt) else { return Vec::new() };
    let back = Quat::from_rotation_y(-yaw) * tilt.inverse();
    let from = up[0].base;
    let flat: Vec<Plan> = up.iter().map(|p| Plan { base: back * (p.base - from), yaw: p.yaw - yaw, tilt: Quat::IDENTITY, ..*p }).collect();
    let (lo, hi) = bounds(&flat);
    let off = Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
    flat.into_iter().map(|p| Plan { base: p.base - off, ..p }).collect()
}

/// A blueprint as text: a line for each piece.
pub fn written(plans: &[Plan]) -> String {
    let line = |p: &Plan| {
        let (s, b) = (p.size, p.base);
        format!("{:?} {:?} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} {:.4}\n", p.kind, p.mat, s.x, s.y, s.z, p.thick, b.x, b.y, b.z, p.yaw)
    };
    plans.iter().map(line).collect()
}

/// That read back ([`written`]): the lines that can be made out, no more
/// than `most` of them, and none with anything out of reason in it.
pub fn read(text: &str, most: usize) -> Vec<Plan> {
    let one = |line: &str| {
        let mut words = line.split_whitespace();
        let (kind, mat) = (words.next()?, words.next()?);
        let kind = Addition::ALL.into_iter().find(|k| format!("{k:?}") == kind)?;
        let mat = crate::additions::MATS.into_iter().find(|m| format!("{m:?}") == mat)?;
        let n: Vec<f32> = words.map(|w| w.parse().ok()).collect::<Option<_>>()?;
        let [w, h, l, thick, x, y, z, yaw] = n[..] else { return None };
        let fair = [w, h, l, thick].iter().all(|v| (0.01..=200.0).contains(v)) && [x, y, z, yaw].iter().all(|v| v.abs() <= 1000.0);
        fair.then_some(Plan { kind, mat, size: Vec3::new(w, h, l), thick, base: Vec3::new(x, y, z), yaw, tilt: Quat::IDENTITY })
    };
    text.lines().filter_map(one).take(most).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionWorld;

    #[test]
    fn every_blueprint_stands_on_the_ground_in_one_piece_with_nothing_inside_anything() {
        for kit in Kit::ALL {
            let plans = kit.plans(kit.mat());
            let places: Vec<Place> = plans.iter().map(place_of).collect();
            let (lo, hi) = bounds(&plans);
            assert!(lo.y.abs() < 1e-4 && hi.y > 2.0 && (lo + hi).x.abs() < 1e-2, "{kit:?}: {lo} to {hi}");
            for (i, a) in places.iter().enumerate() {
                for (j, b) in places.iter().enumerate().take(i) {
                    assert!(!a.meets(b, -0.02), "{kit:?}: a {:?} at {} is in a {:?} at {}", plans[i].kind, a.middle, plans[j].kind, b.middle);
                }
            }
            // All of it joined on, from the first piece out.
            let mut on = vec![0];
            let mut k = 0;
            while k < on.len() {
                let from = places[on[k]];
                on.extend((0..places.len()).filter(|i| !on.contains(i)).filter(|i| from.meets(&places[*i], 0.02)).collect::<Vec<_>>());
                k += 1;
            }
            assert_eq!(on.len(), places.len(), "{kit:?}: {:?} on their own", (0..places.len()).filter(|i| !on.contains(i)).map(|i| plans[i].kind).collect::<Vec<_>>());
        }
    }

    /// How high the ground is walking from one point to the next of `way`
    /// over `kit`, a step (10 cm) at a time: never up or down more than a
    /// stair at once, nor into anything a player's height up.
    fn walked(kit: Kit, way: &[[f32; 3]]) {
        let mut tris: Vec<[Vec3; 3]> = kit.plans(kit.mat()).iter().flat_map(|p| p.build().collision).collect();
        let g = |x: f32, z: f32| Vec3::new(x, 0.0, z) * 60.0;
        tris.extend([[g(-1.0, -1.0), g(-1.0, 1.0), g(1.0, 1.0)], [g(-1.0, -1.0), g(1.0, 1.0), g(1.0, -1.0)]]);
        let mut world = CollisionWorld::new(tris, 2.0);
        let mut at = Vec3::from_array(way[0]);
        for to in way.iter().map(|p| Vec3::from_array(*p)) {
            let steps = ((to.xz_len(at) / 0.1).ceil() as usize).max(1);
            let from = at;
            for k in 1..=steps {
                let next = from + (to - from) * (k as f32 / steps as f32);
                let over = Vec3::new(next.x, at.y + 0.9, next.z);
                let (t, _) = world.raycast_static(over, over - Vec3::Y * 1.6).unwrap_or_else(|| panic!("{kit:?}: nothing under {next}"));
                let y = over.y - 1.6 * t;
                assert!((y - at.y).abs() < 0.3, "{kit:?}: a step of {} at {next}", y - at.y);
                let head = |p: Vec3, y: f32| Vec3::new(p.x, y + 1.7, p.z);
                assert!(world.clear(head(at, at.y), head(next, y)), "{kit:?}: a way through at {next}");
                at = Vec3::new(next.x, y, next.z);
            }
            assert!((at.y - to.y).abs() < 0.15, "{kit:?}: at {at}, for {to}");
        }
    }

    trait Flat {
        fn xz_len(self, to: Vec3) -> f32;
    }

    impl Flat for Vec3 {
        fn xz_len(self, to: Vec3) -> f32 {
            Vec3::new(self.x - to.x, 0.0, self.z - to.z).length()
        }
    }

    #[test]
    fn each_can_be_walked_into_and_up() {
        walked(Kit::Hut, &[[0.0, 0.0, 5.0], [0.0, 0.2, 0.0], [2.0, 0.2, 1.0]]);
        walked(Kit::Bunker, &[[0.0, 0.0, -5.0], [0.0, 0.0, 0.0]]);
        walked(Kit::Watchtower, &[[0.0, 0.0, 10.0], [0.0, 5.3, 0.0], [1.5, 5.3, 1.5]]);
        walked(Kit::Footbridge, &[[0.0, 0.0, 12.0], [0.0, 2.8, 0.0], [0.0, 0.0, -12.0]]);
        walked(Kit::Gatehouse, &[[0.0, 0.0, 5.0], [0.0, 0.0, -5.0]]);
        walked(Kit::Gatehouse, &[[-2.0, 0.0, -9.0], [-2.0, 5.0, 0.0], [2.0, 5.0, 0.0]]);
        walked(Kit::StairTower, &[[2.5, 0.0, 3.0], [2.5, 1.5, -2.5], [-2.5, 3.0, -2.5], [-2.5, 4.5, 2.5], [2.5, 6.0, 2.5], [2.5, 6.0, 1.2], [0.0, 6.0, 1.0]]);
        walked(Kit::Fort, &[[0.0, 0.0, 15.0], [0.0, 0.0, -2.0], [0.0, 4.0, -10.4], [10.4, 4.0, -10.4], [10.4, 4.0, 10.4], [0.0, 4.0, 10.4]]);
    }

    #[test]
    fn a_blueprint_is_the_same_put_up_copied_and_written_down() {
        let plans = Kit::Watchtower.plans(Mat::Brick);
        let same = |a: &[Plan], b: &[Plan]| {
            a.len() == b.len()
                && a.iter().zip(b).all(|(a, b)| a.kind == b.kind && a.mat == b.mat && a.middle().distance(b.middle()) < 0.005 && a.half().distance(b.half()) < 0.005 && a.rot().angle_between(b.rot()) < 0.005)
        };
        assert!(same(&read(&written(&plans), 100), &plans));
        assert_eq!(read(&written(&plans), 3).len(), 3);
        assert!(read("Block Stone 1 1\nBlock Nothing 1 1 1 1 1 1 1 1\nBlock Stone 1 1 1 1 NaN 0 0 0\nBlock Stone 1e9 1 1 1 0 0 0 0\n\nrubbish", 9).is_empty());
        // On the side of a planetoid, turned: copied from there, it's the
        // one it was (its middle its own, which this one's isn't quite).
        for tilt in [Quat::IDENTITY, Quat::from_rotation_arc(Vec3::Y, Vec3::new(0.7, 0.2, -0.4).normalize())] {
            let up = placed(&plans, Vec3::new(20.0, 3.0, -7.0), 1.1, tilt);
            assert!(up.iter().all(|p| (p.rot() * Vec3::Y).distance(tilt * Vec3::Y) < 1e-5));
            let (lo, hi) = bounds(&plans);
            let middle = Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
            let want: Vec<Plan> = plans.iter().map(|p| Plan { base: p.base - middle, ..*p }).collect();
            assert!(same(&drawn_up(&up, 1.1), &want));
        }
    }
}
