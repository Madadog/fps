//! What there is to bring down in Demolition ([`crate::minigames`]): four
//! buildings ([`Design`]), each of the pieces the spawn menu puts up
//! ([`Plan`]), standing on open ground; and how much of one is still up
//! ([`standing`]).
//!
//! What holds a building up is only what reaches the ground: once that's
//! blown out, everything over it comes down by itself, as whatever a blast
//! leaves hanging does ([`crate::destruction`]). So each is a puzzle of
//! what that is, and where a charge ([`crate::charges`]) gets the most of
//! it: the water tower's four legs, the chimney's one stack, the car park's
//! five columns, the keep's walls all round and the pillar inside them. The
//! charges given are a few more than it can be done with: few enough used is
//! a better result.
//!
//! What's cut loose falls only if it's all within so far of the bite that
//! did it, and of so many triangles (`edit::bites`): so none of these is
//! further than that from any part of its foot to its furthest corner, and
//! they're built of few, plain pieces.

use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::minigames::Board;
use crate::procedural::Mat;
use crate::procedural::additions::{Addition, Plan};

/// The ground it all stands on is this big each way (m), and the player
/// starts this far from the middle of what's on it.
pub const GROUND: f32 = 96.0;
pub const OFF: f32 = 17.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Design {
    #[default]
    Tower,
    Chimney,
    CarPark,
    Keep,
}

impl Design {
    pub const ALL: [Design; 4] = [Design::Tower, Design::Chimney, Design::CarPark, Design::Keep];

    pub fn name(self) -> &'static str {
        match self {
            Design::Tower => "Water tower",
            Design::Chimney => "Chimney",
            Design::CarPark => "Car park",
            Design::Keep => "Keep",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Design::Tower => "A tank on four thin legs: while one of them stands, so does the tank",
            Design::Chimney => "A brick stack, tall and hollow: one side blown out of it isn't enough",
            Design::CarPark => "Three decks of concrete on a column at each corner and a thick one in the middle",
            Design::Keep => "Stone walls all round, and a pillar inside that's got at through the door: whatever of it still reaches the ground holds up all the rest",
        }
    }

    /// How many charges there are to do it with.
    pub fn charges(self) -> u32 {
        match self {
            Design::Tower => 4,
            Design::Chimney => 5,
            Design::CarPark => 7,
            Design::Keep => 12,
        }
    }

    /// The board its results go on.
    pub fn board(self) -> Board {
        match self {
            Design::Tower => Board::Tower,
            Design::Chimney => Board::Chimney,
            Design::CarPark => Board::CarPark,
            Design::Keep => Board::Keep,
        }
    }

    /// The one named `name` (by its start, any case, with or without its
    /// spaces: tower too).
    pub fn named(name: &str) -> Option<Design> {
        let plain = |s: &str| s.to_lowercase().replace(' ', "");
        let name = plain(name);
        Design::ALL.into_iter().find(|d| !name.is_empty() && (plain(d.name()).starts_with(&name) || plain(d.name()).ends_with(&name)))
    }

    /// What it's built of, about `foot`, the middle of the ground it
    /// stands on.
    pub fn pieces(self, foot: Vec3) -> Vec<Plan> {
        let mut b = Yard { foot, plans: Vec::new() };
        match self {
            Design::Tower => tower(&mut b),
            Design::Chimney => chimney(&mut b),
            Design::CarPark => car_park(&mut b),
            Design::Keep => keep(&mut b),
        }
        b.plans
    }
}

/// Where one's being built, and what of it there is so far.
struct Yard {
    foot: Vec3,
    plans: Vec<Plan>,
}

impl Yard {
    /// A piece `size` across, up and along, the middle of its underside at
    /// `at` from the foot.
    fn put(&mut self, kind: Addition, mat: Mat, size: Vec3, at: Vec3) {
        // (A wall's thickness is along, a floor's is up.)
        let thick = if kind == Addition::Floor { size.y } else { size.z };
        self.plans.push(Plan { kind, mat, size, thick, base: self.foot + at, yaw: 0.0, tilt: Quat::IDENTITY });
    }

    fn block(&mut self, mat: Mat, size: Vec3, at: Vec3) {
        self.put(Addition::Block, mat, size, at);
    }

    /// Four walls round a square `wide` outside, `thick` and `high`, their
    /// feet at `y` (those at the ends the whole way across, the others
    /// between them).
    fn walls(&mut self, mat: Mat, (wide, thick, high): (f32, f32, f32), y: f32) {
        let mid = 0.5 * (wide - thick);
        for side in [-1.0, 1.0] {
            self.block(mat, Vec3::new(wide, high, thick), Vec3::new(0.0, y, side * mid));
            self.block(mat, Vec3::new(thick, high, wide - 2.0 * thick), Vec3::new(side * mid, y, 0.0));
        }
    }
}

const CORNERS: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

fn tower(b: &mut Yard) {
    let (legs, high) = (1.5, 6.2);
    for (x, z) in CORNERS {
        b.put(Addition::Pillar, Mat::Concrete, Vec3::new(0.7, high, 0.7), Vec3::new(x * legs, 0.0, z * legs));
    }
    // (Braced halfway up: they hold a leg cut through under them to the
    // rest.)
    for side in [-1.0, 1.0] {
        let long = 2.0 * legs - 0.5;
        b.block(Mat::Concrete, Vec3::new(long, 0.3, 0.25), Vec3::new(0.0, 3.0, side * legs));
        b.block(Mat::Concrete, Vec3::new(0.25, 0.3, long), Vec3::new(side * legs, 3.0, 0.0));
    }
    b.put(Addition::Floor, Mat::Concrete, Vec3::new(6.0, 0.35, 6.0), Vec3::Y * high);
    b.put(Addition::Pillar, Mat::Planks, Vec3::new(4.8, 3.2, 4.8), Vec3::Y * (high + 0.35));
    b.put(Addition::Roof, Mat::Ceramic, Vec3::new(5.2, 1.3, 5.2), Vec3::Y * (high + 3.55));
}

fn chimney(b: &mut Yard) {
    // Three lengths of stack, a course that stands out between each two
    // and round the top.
    let (wide, long, course) = (2.6, 3.6, 0.3);
    for k in 0..3 {
        let y = k as f32 * (long + course);
        b.walls(Mat::Brick, (wide, 0.45, long), y);
        b.put(Addition::Floor, if k == 2 { Mat::Concrete } else { Mat::Brick }, Vec3::new(wide + 0.5, course, wide + 0.5), Vec3::Y * (y + long));
    }
}

fn car_park(b: &mut Yard) {
    let (wide, storey, deck) = (6.8, 2.6, 0.35);
    for k in 0..3 {
        let y = k as f32 * (storey + deck);
        for (x, z) in CORNERS {
            b.block(Mat::Concrete, Vec3::new(0.6, storey, 0.6), Vec3::new(x * 2.95, y, z * 2.95));
        }
        b.block(Mat::Plaster, Vec3::new(1.5, storey, 1.5), Vec3::Y * y);
        let top = y + storey;
        b.put(Addition::Floor, Mat::Concrete, Vec3::new(wide, deck, wide), Vec3::Y * top);
        // A parapet round the deck, open to the front (which is how they'd
        // drive on).
        let (tall, thin) = (0.75, 0.16);
        let edge = 0.5 * (wide - thin);
        b.block(Mat::Concrete, Vec3::new(wide, tall, thin), Vec3::new(0.0, top + deck, -edge));
        for side in [-1.0, 1.0] {
            b.block(Mat::Concrete, Vec3::new(thin, tall, wide - thin), Vec3::new(side * edge, top + deck, 0.5 * thin));
        }
    }
}

fn keep(b: &mut Yard) {
    let (wide, thick, high) = (6.0, 0.6, 7.6);
    let (inside, mid) = (wide - 2.0 * thick, 0.5 * (wide - thick));
    b.block(Mat::Stone, Vec3::new(wide, high, thick), Vec3::new(0.0, 0.0, -mid));
    b.put(Addition::Doorway, Mat::Stone, Vec3::new(wide, high, thick), Vec3::new(0.0, 0.0, mid));
    for side in [-1.0, 1.0] {
        b.block(Mat::Stone, Vec3::new(thick, high, inside), Vec3::new(side * mid, 0.0, 0.0));
    }
    // A floor halfway up and one at the top, on a pillar.
    for (y, up) in [(3.4, 0.0), (high - 0.3, 3.7)] {
        b.block(Mat::Stone, Vec3::new(1.0, y - up, 1.0), Vec3::Y * up);
        b.put(Addition::Floor, Mat::Planks, Vec3::new(inside, 0.3, inside), Vec3::Y * y);
    }
    // Teeth round the top: one at each corner and two along each side.
    let corner = 0.5 * (wide - 1.0);
    for (x, z) in CORNERS {
        b.block(Mat::Stone, Vec3::new(1.0, 0.9, 1.0), Vec3::new(x * corner, high, z * corner));
    }
    for side in [-1.0, 1.0] {
        for along in [-0.85, 0.85] {
            b.block(Mat::Stone, Vec3::new(0.9, 0.9, thick), Vec3::new(along, high, side * mid));
            b.block(Mat::Stone, Vec3::new(thick, 0.9, 0.9), Vec3::new(side * mid, high, along));
        }
    }
}

/// How much is still up of what's been put up in `world` (m³): what's
/// inside all that's solid of the pieces, which are closed whatever's been
/// bitten out of them. `foot`, somewhere by it, is where it's reckoned
/// from.
pub fn standing(world: &CollisionWorld, foot: Vec3) -> f32 {
    let of_piece = |i: u32| world.tag(i).is_some_and(|t| t > 0 && t < crate::rooms::TAG);
    let inside: f64 = (0..world.triangles().len() as u32)
        .filter(|i| !world.removed(*i) && of_piece(*i))
        .map(|i| world.tri(i).map(|p| (p - foot).as_dvec3()))
        .map(|[a, b, c]| a.dot(b.cross(c)) / 6.0)
        .sum();
    inside.max(0.0) as f32
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::charges::RADIUS;
    use crate::destruction::{self, Wounds};
    use crate::edit::tests::{Site, site};
    use crate::procedural::{FlatSettings, Kind, ProcSettings, Surface};
    use bevy::ecs::system::SystemId;

    /// The ground, a building up on it, how much of that there is, and
    /// what breaks it.
    pub(crate) struct Yard {
        pub(crate) site: Site,
        work: SystemId,
        whole: f32,
    }

    /// With nothing up on it yet.
    pub(crate) fn bare() -> Yard {
        let flat = FlatSettings { width: GROUND, length: GROUND, surface: Surface::Grass, ..default() };
        let mut site = site(&ProcSettings { kind: Kind::Flat, flat, vehicles: false, ..default() });
        site.w.init_resource::<Wounds>();
        site.w.init_resource::<crate::effects::Gibs>();
        site.w.init_resource::<crate::effects::Effects>();
        site.w.init_resource::<crate::sfx::Sfx>();
        let work = site.w.register_system(destruction::work);
        site.w.run_system(work).unwrap();
        Yard { site, work, whole: 0.0 }
    }

    fn yard(design: Design) -> Yard {
        let mut y = bare();
        for plan in design.pieces(Vec3::ZERO) {
            y.site.put_up(plan);
        }
        y.whole = standing(y.site.w.resource::<CollisionWorld>(), Vec3::ZERO);
        y
    }

    impl Yard {
        /// Where a charge thrown from `from` at `at` sticks: where its
        /// blast is from.
        fn stuck(&mut self, (from, at): (Vec3, Vec3)) -> Vec3 {
            let to = from + (at - from) * 1.5;
            let mut world = self.site.w.resource_mut::<CollisionWorld>();
            let (t, n) = world.raycast_static(from, to).unwrap_or_else(|| panic!("nothing from {from} to {to}"));
            from.lerp(to, t) + n * 0.1
        }

        /// Charges stuck where those thrown so stick, and all set off, the
        /// first first: how much of it's gone.
        pub(crate) fn blow(&mut self, thrown: &[(Vec3, Vec3)]) -> f32 {
            let stuck: Vec<Vec3> = thrown.iter().map(|t| self.stuck(*t)).collect();
            for at in stuck {
                self.site.w.resource_mut::<Wounds>().blast(at, RADIUS);
                for _ in 0..3 {
                    self.site.w.run_system(self.work).unwrap();
                    self.site.frames(1);
                }
            }
            1.0 - standing(self.site.w.resource::<CollisionWorld>(), Vec3::ZERO) / self.whole
        }

        fn triangles(&self) -> usize {
            let world = self.site.w.resource::<CollisionWorld>();
            (0..world.triangles().len() as u32).filter(|i| !world.removed(*i) && world.tag(*i).is_some_and(|t| t > 0)).count()
        }
    }

    /// Thrown from outside at the point (`x`, `z`) of it, `up` high.
    fn at(x: f32, z: f32, up: f32) -> (Vec3, Vec3) {
        let p = Vec3::new(x, up, z);
        (p.with_y(0.0).normalize() * 14.0 + Vec3::Y * 1.6, p)
    }

    /// Where someone who's worked each out would have them stuck, `up`
    /// high: fewer than there are.
    pub(crate) fn worked_out(design: Design, up: f32) -> Vec<(Vec3, Vec3)> {
        match design {
            // On the ground between two legs, and two more.
            Design::Tower => vec![at(1.5, 0.05, 0.0), at(-1.5, 0.05, 0.0)],
            Design::Chimney => vec![at(1.3, 0.1, up), at(-1.3, 0.1, up), at(0.1, 1.3, up), at(0.1, -1.3, up)],
            Design::CarPark => CORNERS.map(|(x, z)| at(x * 2.95, z * 2.95, up)).into_iter().chain([at(0.7, 0.1, up)]).collect(),
            Design::Keep => {
                // The corners, the middles of three sides, and by the door:
                // the step, and in through it at the pillar.
                let sides = [at(3.0, 0.1, up), at(0.1, -3.0, up), at(-3.0, 0.1, up)];
                let door = [(Vec3::new(0.0, 1.6, 14.0), Vec3::new(0.05, 0.0, 2.7)), (Vec3::new(0.0, 1.0, 6.0), Vec3::new(0.0, 1.0, 0.5))];
                CORNERS.map(|(x, z)| at(x * 3.0, z * 3.0, up)).into_iter().chain(sides).chain(door).collect()
            }
        }
    }

    #[test]
    fn charges_round_its_foot_bring_every_one_of_them_down_with_some_to_spare() {
        for design in Design::ALL {
            for up in [0.4, 1.0] {
                let mut y = yard(design);
                let thrown = worked_out(design, up);
                assert!((thrown.len() as u32) < design.charges(), "{design:?}: {}", thrown.len());
                let gone = y.blow(&thrown);
                assert!(gone > 0.95, "{design:?}, {up} m up: {:.0}% gone, {} triangles left", gone * 100.0, y.triangles());
            }
        }
    }

    #[test]
    fn what_still_reaches_the_ground_holds_up_the_rest() {
        // One side of the chimney only; one short of all of the others',
        // whichever's left out: what they took themselves is gone, no more.
        let gone = yard(Design::Chimney).blow(&worked_out(Design::Chimney, 1.0)[..1]);
        assert!((0.001..0.35).contains(&gone), "the chimney: {:.0}% gone", gone * 100.0);
        for design in Design::ALL.into_iter().filter(|d| *d != Design::Chimney) {
            let all = worked_out(design, 1.0);
            for out in [0, all.len() - 1] {
                let mut y = yard(design);
                let short: Vec<_> = all.iter().enumerate().filter(|(k, _)| *k != out).map(|(_, t)| *t).collect();
                let gone = y.blow(&short);
                assert!((0.001..0.35).contains(&gone), "{design:?} without {out}: {:.0}% gone", gone * 100.0);
            }
        }
    }

    #[test]
    fn each_is_all_within_reach_of_its_foot_and_plainly_built() {
        for design in Design::ALL {
            let pieces = design.pieces(Vec3::ZERO);
            let corners: Vec<Vec3> = pieces.iter().flat_map(|p| p.build().collision).flatten().collect();
            let (lo, hi) = corners.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            // (On the ground, no further across than leaves whoever starts
            // out of the first blast; and from one corner of its foot to
            // the furthest of its top, what `edit::bites` lets fall.)
            assert!(lo.y.abs() < 1e-4 && hi.y > 8.0 && hi.z < OFF - 10.0, "{design:?}: {lo} to {hi}");
            assert!(lo.distance(hi) < 14.0, "{design:?}: {} m from corner to corner", lo.distance(hi));
            let mut y = yard(design);
            assert!(y.triangles() < 400 && y.whole > 40.0, "{design:?}: {} triangles, {} m³", y.triangles(), y.whole);
            // (Nothing's gone with nothing gone off.)
            assert!(y.blow(&[]).abs() < 1e-4);
            assert!((1..=crate::charges::MOST as u32).contains(&design.charges()) && Design::named(design.name()) == Some(design));
        }
        assert!(Design::named("tower") == Some(Design::Tower) && Design::named("carpark") == Some(Design::CarPark) && Design::named("shed").is_none() && Design::named("").is_none());
    }
}
