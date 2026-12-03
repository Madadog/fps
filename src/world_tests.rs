//! Tests of the worlds (crates/procedural) with the game's player and
//! physics in them, which that crate can't run itself, not having the game:
//! a body walked up the mountain and out of the canyon, one surfing a ramp,
//! and the towers, the proving ground and the other structures standing
//! and falling as they should.

use bevy::prelude::*;
use procedural::{Kind, ProcSettings, World};

/// A world of `kind`, with the rest of `s`.
fn make(kind: Kind, s: &ProcSettings, seed: u64) -> World {
    procedural::generate(&ProcSettings { kind, ..s.clone() }, seed).expect("made")
}

/// A body walked along the way from the world's start to its goal, steered
/// at each point along it in turn, for `seconds` at most: how near the goal
/// it got (m), and the lowest it ever was.
fn walked(w: &World, seconds: f32) -> (f32, f32) {
    use crate::collision::CollisionWorld;
    use crate::player::{MoveInput, Player, step};
    let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
    world.water = w.water.unwrap_or(f32::NEG_INFINITY);
    let settings = crate::PlayerSettings::default();
    let way = w.nav.route_points(&w.nav.path(w.start, w.goal));
    let mut p = Player::default();
    p.place(way[0] + Vec3::Y * 1.0, Vec3::NEG_Z);
    let (mut next, mut lowest) = (1, f32::MAX);
    for _ in 0..(seconds * 60.0) as usize {
        let Some(target) = way.get(next) else { break };
        let to = Vec3::new(target.x - p.pos.x, 0.0, target.z - p.pos.z);
        if to.length() < 0.8 {
            next += 1;
            continue;
        }
        p.yaw = (-to.x).atan2(-to.z);
        step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::new(0.0, 1.0), ..MoveInput::default() }, 1.0 / 60.0);
        lowest = lowest.min(p.pos.y);
    }
    (p.pos.distance(w.nav.nodes[w.goal as usize] + Vec3::Y * 0.85), lowest)
}

mod canyon {
    use super::*;
    use procedural::CanyonSettings;

    #[test]
    fn the_way_out_of_the_gorge_is_walked() {
        // From the floor at the gorge's head: along it (through the stream
        // where the way crosses), up a side canyon to the rim, and over the
        // plateau (by a bridge, where that's the way) to the goal.
        for seed in [0, 2] {
            let s = CanyonSettings { bridges: 3, ..CanyonSettings::default() };
            let w = make(Kind::Canyon, &ProcSettings { canyon: s.clone(), ..ProcSettings::default() }, seed);
            let goal = w.nav.nodes[w.goal as usize];
            assert!(goal.y > s.depth * 0.9, "seed {seed}: the goal's at {goal}");
            let (off, lowest) = walked(&w, w.route / 2.0 + 30.0);
            assert!(off < 1.5 && lowest > -1.0, "seed {seed}: ended {off} m from the goal, having been down to {lowest}");
        }
    }
}

mod mountain {
    use super::*;
    use crate::collision::CollisionWorld;
    use procedural::MountainSettings;

    fn mountain(s: &MountainSettings, seed: u64) -> World {
        make(Kind::Mountain, &ProcSettings { mountain: s.clone(), ..ProcSettings::default() }, seed)
    }

    #[test]
    fn walking_up_the_road_stays_on_it() {
        // A body walked along the way up (steering at each next node) gets a
        // good way up without falling off.
        use crate::player::{MoveInput, Player, step};
        let s = MountainSettings { height: 60.0, ..MountainSettings::default() };
        let w = mountain(&s, 2);
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        let settings = crate::PlayerSettings::default();
        let path = w.nav.path(w.start, w.goal);
        let mut p = Player::default();
        let first = w.nav.nodes[path[0] as usize];
        p.place(first + Vec3::Y * 1.0, Vec3::NEG_Z);
        let mut next = 1;
        for _ in 0..60 * 120 {
            let Some(&k) = path.get(next) else { break };
            let target = w.nav.nodes[k as usize];
            let to = Vec3::new(target.x - p.pos.x, 0.0, target.z - p.pos.z);
            if to.length() < 1.5 {
                next += 1;
                continue;
            }
            p.yaw = (-to.x).atan2(-to.z);
            step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::new(0.0, 1.0), ..MoveInput::default() }, 1.0 / 60.0);
            assert!(p.pos.y > -2.0, "fell off at {}", p.pos);
        }
        assert!(p.pos.y > s.height * 0.5, "only got to {}", p.pos);
    }

    #[test]
    #[ignore]
    fn how_long_walking_on_ten_kilometres_takes() {
        // A body walking up the road at the foot of the highest mountain.
        use crate::player::{MoveInput, Player, step};
        let t = bevy::platform::time::Instant::now();
        let w = mountain(&MountainSettings { height: 10_000.0, ..MountainSettings::default() }, 1);
        eprintln!("made in {:.0} ms, {} triangles, cell {:.0} m", t.elapsed().as_secs_f64() * 1000.0, w.collision.len(), w.cell);
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        let settings = crate::PlayerSettings::default();
        let mut p = Player::default();
        let at = w.nav.nodes[w.start as usize];
        p.place(at + Vec3::Y, Vec3::Z);
        let t = bevy::platform::time::Instant::now();
        for _ in 0..600 {
            step(&mut p, &mut world, &settings, MoveInput { dir: Vec2::new(0.0, 1.0), ..MoveInput::default() }, 1.0 / 60.0);
        }
        eprintln!("a step: {:.1} µs; from {at} got to {}", t.elapsed().as_secs_f64() * 1e6 / 600.0, p.pos);
    }
}

mod surf {
    use super::*;
    use crate::collision::CollisionWorld;
    use crate::player::{MoveInput, Player, step};
    use procedural::SurfSettings;
    use procedural::mesh::Builder;
    use procedural::surf::Ramp;

    #[test]
    fn strafing_into_a_ramp_holds_the_body_up_on_it() {
        // A ramp along -z, level, its faces at 56°; the body put on its
        // right face going along it at 20 m/s.
        let s = SurfSettings::default();
        let angle = s.angle.to_radians();
        let half = s.width * 0.5;
        let height = half * angle.tan();
        let mut b = Builder::default();
        let ramp = Ramp { a: Vec3::new(0.0, height, 0.0), b: Vec3::new(0.0, height, -400.0), half, height, faces: (true, true) };
        ramp.build(&mut b, LinearRgba::WHITE);
        let mut world = CollisionWorld::new(b.collision, 4.0);
        world.surf = true;
        let settings = crate::PlayerSettings::default();
        let mut fly = |strafe: f32| {
            let mut p = Player::default();
            // Halfway down the right face, just off it.
            let on = Vec3::new(half * 0.5, height * 0.5, -10.0);
            let n = Vec3::new(angle.sin(), angle.cos(), 0.0);
            p.place(on, Vec3::NEG_Z);
            p.pos = on + n * 1.0;
            p.vel = Vec3::new(0.0, 0.0, -20.0);
            let input = MoveInput { dir: Vec2::new(strafe, 0.0), ..MoveInput::default() };
            for _ in 0..240 {
                step(&mut p, &mut world, &settings, input, 1.0 / 60.0);
            }
            p
        };
        // Holding the strafe key into it (left, as it's on the right face):
        // still on the face 4 s on, and still going along it.
        let held = fly(-1.0);
        assert!(held.pos.y > height * 0.15 && held.pos.x > 0.0, "fell off: {}", held.pos);
        assert!(-held.vel.z > 18.0, "lost speed: {}", held.vel);
        // Not: slid down off it.
        let slid = fly(0.0);
        assert!(slid.pos.y < 0.0, "stayed on: {}", slid.pos);
    }
}

mod testbed {
    use super::*;
    use crate::physics::{End, JointSettings, Physics, Shape, Stuff};
    use crate::structures;
    use procedural::TowerSettings;
    use rapier3d::prelude::RigidBodyHandle;

    /// The world's own props made in a simulation of it, as the game makes
    /// them (before its ground, which is made off to the side): their bodies.
    fn simulate(w: &World) -> (Physics, Vec<RigidBodyHandle>) {
        let mut physics = Physics::new();
        let bodies: Vec<RigidBodyHandle> = w.build.pieces.iter().map(|p| physics.add_built(p.shape, p.stuff, p.pos, p.rot, p.asleep)).collect();
        for l in &w.build.links {
            let end = |t: structures::Tie| End { body: t.piece.map_or(physics.ground, |k| bodies[k]), point: t.point, normal: t.normal };
            let (a, b) = (end(l.a), end(l.b));
            physics.join_built(l.kind, a, b, &JointSettings::default()).expect("joined");
        }
        physics.set_world(&w.collision);
        physics.settle();
        (physics, bodies)
    }

    fn run(physics: &mut Physics, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            physics.step(1.0 / 60.0);
        }
    }

    fn at(physics: &Physics, h: RigidBodyHandle) -> Vec3 {
        physics.pose(h).map_or(Vec3::NAN, |p| p.0)
    }

    #[test]
    fn towers_stand_asleep_until_knocked_down() {
        let ice = TowerSettings { count: 6, height: 14.0, brick: 0.6, stuff: Some(Stuff::Ice), walls: false };
        for (seed, s) in [(1, TowerSettings::default()), (2, ice)] {
            let w = make(Kind::Towers, &ProcSettings { towers: s.clone(), ..ProcSettings::default() }, seed);
            let (mut physics, bodies) = simulate(&w);
            assert!(w.build.pieces.iter().all(|p| p.asleep) && !w.build.pieces.is_empty());
            run(&mut physics, 4.0);
            // Untouched, every piece is where it was put (but for the
            // centimetre or so it came down as it settled), asleep.
            assert_eq!(physics.world.islands.num_active_bodies(), 0, "seed {seed}");
            for (k, (p, h)) in w.build.pieces.iter().zip(&bodies).enumerate() {
                let b = &physics.world.bodies[*h];
                assert!(b.is_sleeping() && at(&physics, *h).distance(p.pos) < 0.03, "seed {seed}: piece {k} at {} from {}", at(&physics, *h), p.pos);
            }
            // The bottom third of the tallest blown out sideways: its top
            // comes down, and only it (and what it falls on) wakes. (Not so
            // with towers of ice: what flies off one brings the others down.)
            let top = (0..bodies.len()).max_by(|a, b| w.build.pieces[*a].pos.y.total_cmp(&w.build.pieces[*b].pos.y)).unwrap();
            let (tower, high) = (w.build.pieces[top].pos, w.build.pieces[top].pos.y);
            let near = |p: Vec3| Vec2::new(p.x - tower.x, p.z - tower.z).length() < 4.0;
            for (k, p) in w.build.pieces.iter().enumerate().filter(|(_, p)| near(p.pos) && p.pos.y < high / 3.0) {
                let m = physics.world.bodies[bodies[k]].mass().max(1.0);
                physics.kick(bodies[k], p.pos, Vec3::X * m * 10.0);
            }
            run(&mut physics, 5.0);
            let fell = high - at(&physics, bodies[top]).y;
            assert!(fell > 1.0, "seed {seed}: the top of the tallest only came down {fell} m");
            let (awake, asleep) = physics.awake();
            assert!(s.stuff == Some(Stuff::Ice) || asleep > bodies.len() / 2, "seed {seed}: {awake} awake, {asleep} asleep");
        }
    }

    #[test]
    fn the_proving_ground_stands_ready_and_its_tests_go_as_they_should() {
        let w = make(Kind::Proving, &ProcSettings::default(), 5);
        let (mut physics, bodies) = simulate(&w);
        let pieces = &w.build.pieces;
        run(&mut physics, 6.0);
        // What's built to stand is where it was put, asleep; the heap has
        // landed (none fell through the ground or rolled off far).
        for (k, (p, h)) in pieces.iter().zip(&bodies).enumerate() {
            let now = at(&physics, *h);
            if p.asleep {
                // (What's on the slope a few centimetres down it.)
                assert!(physics.world.bodies[*h].is_sleeping() && now.distance(p.pos) < 0.06, "piece {k} at {now} from {}", p.pos);
            } else {
                let near = Vec2::new(now.x - p.pos.x, now.z - p.pos.z).length() < 12.0;
                assert!(now.y > 0.0 && now.y < 6.0 && near, "heap crate {k} at {now} from {}", p.pos);
            }
        }
        // Everything woken: ice and steel slide down the slope, the rest of
        // the blocks hold; the balls and the wheel roll off it.
        physics.rouse(true);
        run(&mut physics, 3.0);
        for (k, p) in pieces.iter().enumerate().filter(|(_, p)| p.pos.y > 1.0 && p.pos.x < -10.0 && p.pos.z < -30.0) {
            let moved = at(&physics, bodies[k]).distance(p.pos);
            let goes = matches!(p.shape, Shape::Ball(_) | Shape::Cylinder(..) | Shape::Capsule(..)) || matches!(p.stuff, Stuff::Ice | Stuff::Steel);
            assert!(if goes { moved > 1.0 } else { moved < 0.1 }, "{:?} {:?} on the slope moved {moved} m", p.stuff, p.shape);
        }
        // The first domino knocked over away from the start knocks over
        // the last.
        let dominoes: Vec<usize> = (0..pieces.len()).filter(|k| matches!(pieces[*k].shape, Shape::Box(s) if s.y == 1.0 && s.z < 0.2)).collect();
        assert_eq!(dominoes.len(), 40);
        let first = pieces[dominoes[0]];
        let m = physics.world.bodies[bodies[dominoes[0]]].mass();
        physics.kick(bodies[dominoes[0]], first.pos + Vec3::Y * 0.45, first.rot * Vec3::NEG_Z * m * 3.0);
        run(&mut physics, 12.0);
        let last = bodies[*dominoes.last().unwrap()];
        let up = physics.pose(last).unwrap().1 * Vec3::Y;
        assert!(up.y < 0.7, "the last domino's still up ({up})");
    }
}

mod planetoids {
    use super::*;
    use crate::physics::{Physics, Shape, Stuff};
    use procedural::{PlanetoidSettings, Shell};
    use rapier3d::prelude::RigidBodyHandle;

    #[test]
    fn crates_let_go_over_the_ground_anywhere_land_there_and_go_to_sleep() {
        // Planetoids of every shape, with beams between them, bumpy and
        // wooded, inside a hollow ball: a crate let go 2 m over every so
        // many places to stand, all over them and the shell's inside, falls
        // onto the ground under it (its own down, there), comes to rest
        // near where it landed and goes to sleep.
        for (shell, seed) in [(Shell::Sphere, 3), (Shell::Capped, 1)] {
            let s = PlanetoidSettings { shell, shell_radius: 80.0, shell_length: 200.0, ..PlanetoidSettings::default() };
            let w = make(Kind::Planetoids, &ProcSettings { planetoids: s, ..ProcSettings::default() }, seed);
            let mut physics = Physics::new();
            physics.set_world(&w.collision);
            physics.set_field(w.pull.clone());
            let places: Vec<Vec3> = w.nav.nodes.iter().step_by(w.nav.nodes.len() / 40 + 1).copied().collect();
            let crates: Vec<RigidBodyHandle> = places
                .iter()
                .map(|p| {
                    let up = w.pull.up(*p + w.pull.up(*p) * 0.5);
                    physics.add(Shape::Box(Vec3::splat(0.8)), Stuff::Crate, *p + up * 2.0, Quat::from_rotation_arc(Vec3::Y, up))
                })
                .collect();
            for _ in 0..(8.0 * 60.0) as usize {
                physics.step(1.0 / 60.0);
            }
            let mut world = crate::collision::CollisionWorld::new(w.collision.clone(), w.cell);
            let mut asleep = 0;
            for (p, b) in places.iter().zip(&crates) {
                // (On the ground near the place: half its height over it,
                // down as it is where it lies, or a little more on a slope
                // or a corner; slid a little way, at most, down a bump or
                // round a beam.)
                let at = physics.pose(*b).unwrap().0;
                let down = w.pull.down(at);
                let over = world.raycast(at, at + down * 2.0).map_or(f32::INFINITY, |(t, _)| t * 2.0);
                assert!(over > 0.3 && over < 0.8 && at.distance(*p) < 5.0, "{shell:?}: let go over {p}, came to rest {over} m over the ground, at {at}");
                asleep += physics.sleeping(*b) as usize;
            }
            assert!(asleep * 10 >= crates.len() * 9, "{shell:?}: only {asleep} of {} asleep", crates.len());
        }
    }
}

mod structures {
    use super::*;
    use crate::maze::Rng;
    use crate::physics::{Physics, Shape, Stuff};
    use crate::structures::{Build, Piece, Tie, brick_tower, bridge, crisscross, dominoes, heap, pendulums, pyramid, stack, triangle, wall};

    /// Floor at y = 0, 120 m across, in two triangles.
    fn ground() -> Physics {
        let mut physics = Physics::new();
        let c = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        physics.set_world(&[[c(-60.0, -60.0), c(-60.0, 60.0), c(60.0, 60.0)], [c(-60.0, -60.0), c(60.0, 60.0), c(60.0, -60.0)]]);
        physics
    }

    /// No two pieces of `b` overlap (by their boxes, a little shrunk) and
    /// none sinks into the ground.
    fn apart(b: &Build, what: &str) {
        use crate::collision::Obb;
        let obb = |p: &Piece| {
            let (form, half) = p.shape.form();
            Obb { pos: p.pos, rot: p.rot, half: half - 0.004, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 1.0, form }
        };
        let mut world = crate::collision::CollisionWorld::new(Vec::new(), 4.0);
        let mut scratch = Vec::new();
        for (k, p) in b.pieces.iter().enumerate() {
            let low = (0..8).map(|c| {
                let half = p.shape.form().1;
                let sign = |bit: i32| if c & bit == 0 { -1.0 } else { 1.0 };
                (p.pos + p.rot * (half * Vec3::new(sign(1), sign(2), sign(4)))).y
            });
            let low = if matches!(p.shape, Shape::Box(_)) { low.fold(f32::MAX, f32::min) } else { p.pos.y - p.reach() };
            assert!(low > -1e-4, "{what}: piece {k} sinks to {low}");
            world.boxes_mut().clear();
            world.boxes_mut().extend(b.pieces.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, q)| obb(q)));
            if matches!(p.shape, Shape::Box(_)) {
                assert!(!crate::physics::overlaps(&mut world, &obb(p), &mut scratch), "{what}: piece {k} at {} overlaps another", p.pos);
            }
        }
    }

    #[test]
    fn what_is_built_fits_together() {
        let at = Vec3::new(1.0, 0.0, -2.0);
        apart(&stack(at, 2, 6, 0.8, Stuff::Wood, 0.3), "stack");
        apart(&crisscross(at, 8, 1.5, Stuff::Wood, 0.3), "crisscross");
        apart(&brick_tower(at, 3, 10, 1.0, Stuff::Stone, 0.4), "brick tower");
        apart(&wall(at, 6, 7, 1.0, Stuff::Stone, -0.2), "wall");
        apart(&pyramid(at, 5, 1.0, Stuff::Crate, 0.1), "pyramid");
        apart(&triangle(at, 6, 1.0, Stuff::Crate, 0.1), "triangle");
        apart(&dominoes(at, 30, Vec3::new(0.12, 1.0, 0.5), 0.55, 0.6, Stuff::Wood, 0.0), "dominoes");
        apart(&heap(at, 40, 1.0, 4.0, Stuff::Crate, &mut Rng::new(3)), "heap");
        // A brick tower's courses each have a ring of bricks round them,
        // and lap at the corners: 4n - 2 a course.
        let tower = brick_tower(Vec3::ZERO, 4, 6, 1.0, Stuff::Stone, 0.0);
        assert_eq!(tower.pieces.len(), 6 * (4 * 4 - 2));
        assert!((tower.top() - 6.0 * 0.3).abs() < 1e-4, "{}", tower.top());
        let (lo, hi) = tower.footprint();
        assert!((hi - lo).max_element() < 4.0 + 2.0 * 0.6, "{lo} {hi}");
    }

    /// Everything of `b` made in `physics` (asleep as it says), joined as it
    /// says: their bodies.
    fn put(physics: &mut Physics, b: &Build) -> Vec<rapier3d::prelude::RigidBodyHandle> {
        let bodies: Vec<_> = b.pieces.iter().map(|p| physics.add_built(p.shape, p.stuff, p.pos, p.rot, p.asleep)).collect();
        let end = |physics: &Physics, t: Tie| {
            crate::physics::End { body: t.piece.map_or(physics.ground, |k| bodies[k]), point: t.point, normal: t.normal }
        };
        for l in &b.links {
            let (a, c) = (end(physics, l.a), end(physics, l.b));
            physics.join_built(l.kind, a, c, &crate::physics::JointSettings::default()).expect("joined");
        }
        physics.settle();
        bodies
    }

    fn run(physics: &mut Physics, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            physics.step(1.0 / 60.0);
        }
    }

    #[test]
    fn bridges_and_pendulums_hang_as_they_were_built() {
        // Built, they settle (a centimetre or so) and sleep; woken, the bridge sags a little
        // (as its joints give) and holds, and the balls hang where they were.
        let mut physics = ground();
        let mut b = bridge(Vec3::new(-6.0, 3.0, 0.0), Vec3::new(6.0, 3.0, 0.0), 10, 1.6, 0.12, Stuff::Wood);
        b.add(pendulums(Vec3::new(0.0, 5.0, 8.0), Vec3::X, 5, 0.3, 2.5, Stuff::Steel));
        let bodies = put(&mut physics, &b);
        let at = |physics: &Physics| bodies.iter().map(|h| physics.pose(*h).unwrap().0).collect::<Vec<_>>();
        run(&mut physics, 2.0);
        let most = at(&physics).iter().zip(&b.pieces).map(|(now, p)| now.distance(p.pos)).fold(0.0, f32::max);
        assert!(most < 0.03 && physics.world.islands.num_active_bodies() == 0, "moved {most} m while asleep");
        // (Its middle settles some 0.6 m down by 9 s, with the solver's 4
        // iterations; 0.4 m with 8, 0.25 m with 16.)
        physics.rouse(true);
        run(&mut physics, 9.0);
        let then = at(&physics);
        run(&mut physics, 3.0);
        for (k, ((p, before), now)) in b.pieces.iter().zip(&then).zip(at(&physics)).enumerate() {
            let (most, since) = if k < 10 { (0.8, 0.05) } else { (0.02, 0.02) };
            assert!(now.distance(p.pos) < most && now.distance(*before) < since, "piece {k} from {} to {before} and {now}", p.pos);
        }
    }
}
