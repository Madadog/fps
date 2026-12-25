use super::*;

const DT: f32 = 1.0 / 60.0;

thread_local! {
    /// How hard everything falls as the vehicles of the test on this thread
    /// reckon it ([`gee`]), if it's said so: the game's gravity is one for
    /// the whole process, every test's at once, and no test may set it.
    pub(super) static GEE: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

/// A closed box from `lo` to `hi`, wound outwards.
fn block(lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
    let c = |x: usize, y: usize, z: usize| Vec3::new([lo.x, hi.x][x], [lo.y, hi.y][y], [lo.z, hi.z][z]);
    let quads = [
        [c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)],
        [c(1, 0, 0), c(1, 1, 0), c(1, 1, 1), c(1, 0, 1)],
        [c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)],
        [c(0, 1, 0), c(0, 1, 1), c(1, 1, 1), c(1, 1, 0)],
        [c(0, 0, 0), c(0, 1, 0), c(1, 1, 0), c(1, 0, 0)],
        [c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)],
    ];
    quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect()
}

/// The simulation and the collision world, both of the same surfaces.
struct Rig {
    physics: Physics,
    world: CollisionWorld,
}

impl Rig {
    fn new(tris: Vec<[Vec3; 3]>) -> Rig {
        let mut physics = Physics::new();
        physics.set_world(&tris);
        Rig { physics, world: CollisionWorld::new(tris, 2.0) }
    }

    /// A frame of `v`, driven or not, asked to do `c`.
    fn frame(&mut self, v: &mut Vehicle, c: Controls, driven: bool) {
        if v.body.is_none() {
            v.enter(&mut self.physics);
        }
        v.begin(c);
        let water = self.world.water;
        self.physics.step_with(DT, |p, h| v.step(p, water, c, driven, h));
        if let Some((_, p)) = self.physics.warped.iter().find(|(b, _)| Some(*b) == v.body) {
            v.warped(p);
        }
        v.follow(&self.physics);
    }

    /// `seconds` of several, none driven, asked to do `c`.
    fn frames(&mut self, vs: &mut [Vehicle], c: Controls, seconds: f32) {
        for _ in 0..(seconds / DT).round().max(1.0) as usize {
            for v in vs.iter_mut() {
                if v.body.is_none() {
                    v.enter(&mut self.physics);
                }
                v.begin(c);
            }
            let water = self.world.water;
            self.physics.step_with(DT, |p, h| {
                for v in vs.iter_mut() {
                    v.step(p, water, c, false, h);
                }
            });
            for v in vs.iter_mut() {
                v.follow(&self.physics);
            }
        }
    }

    /// Puts what's been changed of `v` by hand into the simulation.
    fn put(&mut self, v: &mut Vehicle) {
        v.enter(&mut self.physics);
    }
}

/// A floor 2 km across at 0, and whatever else.
/// Whether the arthropod `v`'s foot `k` is where its leg's joints let it
/// reach ([`bend`]).
fn jointed(v: &Vehicle, k: usize) -> bool {
    bend(leg(k).0, v.rot.inverse() * (v.feet[k].at - v.pos), coxa(k), Vec3::Y).is_some()
}

/// Whether anything in `world` is where the arthropod `v`'s leg `k` could
/// set its foot down, as its joints let it: looking every way from its hip.
fn footing(v: &Vehicle, world: &Rig, k: usize) -> bool {
    let (hip, me) = (v.pos + v.rot * leg(k).0, v.body.unwrap());
    (0..40).flat_map(|i| (0..20).map(move |j| (i as f32 / 40.0 * TAU, (j as f32 / 19.0 - 0.5) * PI))).any(|(round, up)| {
        let dir = Vec3::new(up.cos() * round.cos(), up.sin(), up.cos() * round.sin());
        world.physics.cast(hip, dir, SET_DOWN, me).is_some_and(|(t, n, _)| {
            let at = v.rot.inverse() * (hip + dir * t - v.pos);
            n.length() > 0.5 && bend(leg(k).0, at, coxa(k), Vec3::Y).is_some()
        })
    })
}

fn floor(extra: Vec<[Vec3; 3]>) -> Rig {
    let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    let (a, b, c, d) = (at(-1000.0, -1000.0), at(1000.0, -1000.0), at(1000.0, 1000.0), at(-1000.0, 1000.0));
    let mut tris = vec![[a, c, b], [a, d, c]];
    tris.extend(extra);
    Rig::new(tris)
}

fn run(v: &mut Vehicle, world: &mut Rig, c: Controls, seconds: f32) {
    for _ in 0..(seconds / DT) as usize {
        world.frame(v, c, true);
    }
}

const AHEAD: Controls = Controls {
    throttle: 1.0,
    steer: 0.0,
    lift: 0.0,
    handbrake: false,
    boost: false,
    shift: 0,
    manual: false,
    handling: Handling::DEFAULT,
    stick: 0.0,
    indicate: false,
    turn: 0.0,
    pitch: 0.0,
    kneel: false,
    flip: false,
};
const BRAKE: Controls = Controls { throttle: -1.0, ..AHEAD };
const NOTHING: Controls = Controls { throttle: 0.0, ..AHEAD };

#[test]
fn wheels_speed_up_steer_stop_and_stay_stopped() {
    for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.3, 0.0), Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 1.0);
        assert!(v.grounded && v.pos.y.abs() < 0.05 && v.vel.length() < 0.05, "{kind:?} settled at {} going {}", v.pos, v.vel);
        run(&mut v, &mut world, AHEAD, 6.0);
        let top = kind.spec().top;
        assert!(v.speed() > 0.6 * top && v.grounded && v.pos.y.abs() < 0.1, "{kind:?}: {} m/s at {}", v.speed(), v.pos);
        assert!(v.ahead().distance(Vec3::NEG_Z) < 0.02 && v.pos.x.abs() < 0.1, "{kind:?} wandered to {}", v.pos);
        // Steering right turns it right; the motorcycle leans into it.
        run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 1.0);
        assert!(v.ahead().x > 0.25, "{kind:?} heading {}", v.ahead());
        if kind == Kind::Motorcycle {
            assert!(v.lean < -0.1, "leaning {}", v.lean);
        }
        // Braking stops it, and stopped it stays.
        let mut t = 0.0;
        while v.speed() > 0.05 {
            run(&mut v, &mut world, BRAKE, DT);
            t += DT;
            assert!(t < 4.0, "{kind:?} still going {}", v.vel);
        }
        run(&mut v, &mut world, NOTHING, 0.5);
        assert!(v.vel.length() < 0.05, "{kind:?} still going {}", v.vel);
        let at = v.pos;
        run(&mut v, &mut world, NOTHING, 2.0);
        assert!(v.pos.distance(at) < 0.05 && v.grounded, "{kind:?} crept from {at} to {}", v.pos);
        // Backing up.
        run(&mut v, &mut world, BRAKE, 2.0);
        assert!(v.speed() < -2.0, "{kind:?} reversing at {}", v.speed());
    }
}

#[test]
fn walls_stop_cars_however_fast() {
    // A maze's thin wall across the way, far enough to get going.
    for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
        let mut world = floor(block(Vec3::new(-30.0, 0.0, -300.25), Vec3::new(30.0, 3.0, -300.0)));
        let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        let mut fastest = 0.0f32;
        for _ in 0..(20.0 / DT) as usize {
            world.frame(&mut v, Controls { boost: true, ..AHEAD }, true);
            fastest = fastest.max(v.speed());
            let nose = v.boxes().map(|b| b.pos.z - b.half.z).fold(f32::MAX, f32::min);
            assert!(nose > -300.05, "{kind:?} through the wall: nose at {nose} going {}", v.speed());
        }
        // Flat out with Shift, faster than its top speed without.
        assert!(fastest > kind.spec().top && v.speed().abs() < 0.5, "{kind:?}: fastest {fastest}, now {}", v.speed());
    }
}

#[test]
fn gearboxes_change_up_through_the_gears_and_back_down() {
    for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
        let s = kind.spec();
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.0, 950.0), Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 0.5);
        assert!(v.gear == 1 && (v.rev - IDLE).abs() < 0.02, "{kind:?} idling in {} at {}", v.gear, v.rev);
        // Flat out: up a gear at a time, each one pulling less than the
        // last, the revs never over the red line; in top, its top speed.
        let (mut gear, mut changes, mut t) = (1, Vec::new(), 0.0);
        let mut pulls = vec![0.0f32; s.gears.len()];
        while t < 40.0 {
            let before = v.speed();
            run(&mut v, &mut world, AHEAD, DT);
            t += DT;
            assert!(v.rev < 1.0 && v.gear >= gear && v.gear <= gear + 1, "{kind:?}: gear {} at {} revs", v.gear, v.rev);
            if v.gear != gear {
                changes.push((t, before));
                gear = v.gear;
            }
            let k = v.gear as usize - 1;
            pulls[k] = pulls[k].max((v.speed() - before) / DT);
        }
        assert_eq!(gear as usize, s.gears.len(), "{kind:?} changed at {changes:?}");
        assert!(pulls.windows(2).all(|p| p[1] < p[0]), "{kind:?} pulls {pulls:?}");
        assert!((v.speed() - s.top).abs() < 0.03 * s.top, "{kind:?} tops out at {} not {}", v.speed(), s.top);
        // To 100 km/h in a few seconds; the motorcycle first.
        let to_100 = changes.iter().map(|c| c.0).zip(changes.iter().map(|c| c.1)).find(|(_, v)| *v > 27.8).map(|c| c.0);
        eprintln!("{kind:?}: changes at {changes:.1?}, pulls {pulls:.1?}, past 100 km/h by {to_100:?}");
        // Let go: it slows, coming down through the gears to a stop.
        let mut t = 0.0;
        while v.speed() > 0.05 {
            let gear = v.gear;
            run(&mut v, &mut world, NOTHING, DT);
            t += DT;
            assert!(v.gear <= gear && v.gear >= 1 && t < 60.0, "{kind:?} coasting in {} at {} m/s", v.gear, v.speed());
        }
        assert_eq!(v.gear, 1, "{kind:?} stopped in gear {}", v.gear);
        // Back: reverse; ahead again, first.
        run(&mut v, &mut world, BRAKE, 1.5);
        assert!(v.gear == -1 && v.speed() < -1.0, "{kind:?} backing in {} at {}", v.gear, v.speed());
        run(&mut v, &mut world, AHEAD, 2.0);
        assert!(v.gear >= 1 && v.speed() > 1.0, "{kind:?} ahead again in {} at {}", v.gear, v.speed());
    }
    // The motorcycle's the quickest away, then the sedan, then the jeep
    // (which wins the first few metres).
    let time_to = |kind: Kind, speed: f32| {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        let mut t = 0.0;
        while v.speed() < speed && t < 60.0 {
            run(&mut v, &mut world, AHEAD, DT);
            t += DT;
        }
        t
    };
    let [bike, sedan, jeep] = [Kind::Motorcycle, Kind::Sedan, Kind::Jeep].map(|k| time_to(k, 25.0));
    assert!(bike < sedan && sedan < jeep && bike > 2.0 && jeep < 12.0, "to 90 km/h: {bike:.1} {sedan:.1} {jeep:.1} s");
    assert!(time_to(Kind::Jeep, 6.0) < time_to(Kind::Sedan, 6.0));
}

#[test]
fn gears_changed_by_hand_stay_where_they_are_put() {
    let mut world = floor(Vec::new());
    let manual = Controls { manual: true, ..AHEAD };
    let s = Kind::Sedan.spec();
    // Left in first, it runs up to the red line and no faster.
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, manual, 6.0);
    assert!(v.gear == 1 && (v.speed() - s.gears[0]).abs() < 0.6 && v.rev > 0.9, "in {} at {} m/s, {} revs", v.gear, v.speed(), v.rev);
    // Up one: it pulls on; down again at speed, the engine holds it back.
    world.frame(&mut v, Controls { shift: 1, ..manual }, true);
    run(&mut v, &mut world, manual, 4.0);
    assert!(v.gear == 2 && v.speed() > s.gears[0] + 3.0, "in {} at {} m/s", v.gear, v.speed());
    // Pulling away in top: it does, slowly, the clutch slipping.
    let mut top = Vehicle::new(Kind::Sedan, Vec3::new(10.0, 0.0, 0.0), Quat::IDENTITY);
    for _ in 0..s.gears.len() {
        world.frame(&mut top, Controls { shift: 1, throttle: 0.0, ..manual }, true);
    }
    run(&mut top, &mut world, manual, 3.0);
    let mut first = Vehicle::new(Kind::Sedan, Vec3::new(20.0, 0.0, 0.0), Quat::IDENTITY);
    run(&mut first, &mut world, AHEAD, 3.0);
    assert!(top.gear as usize == s.gears.len() && top.speed() > 2.0 && top.speed() < 0.6 * first.speed(), "{} against {}", top.speed(), first.speed());
    // No further than the gears go.
    world.frame(&mut top, Controls { shift: 1, ..manual }, true);
    world.frame(&mut v, Controls { shift: -1, ..manual }, true);
    world.frame(&mut v, Controls { shift: -1, ..manual }, true);
    assert_eq!((top.gear as usize, v.gear), (s.gears.len(), 1));
}

/// A slope up from z = -5, `degrees` steep and 400 m wide (z up to -200).
fn slope(degrees: f32) -> Vec<[Vec3; 3]> {
    let rise = degrees.to_radians().tan();
    let at = |x: f32, z: f32| Vec3::new(x, (-5.0 - z) * rise, z);
    let (a, b, c, d) = (at(-200.0, -5.0), at(200.0, -5.0), at(200.0, -200.0), at(-200.0, -200.0));
    vec![[a, b, c], [a, c, d]]
}

#[test]
fn steep_slopes_spin_wheels_and_slide_parked_cars() {
    // From a standstill at the foot of the slope: how high each gets.
    let climb = |kind: Kind, degrees: f32| {
        let mut world = floor(slope(degrees));
        let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.0, -1.0), Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 6.0);
        v.pos.y
    };
    // All three get up 20°; the jeep, with all its wheels pulling, 35°,
    // where the sedan's spin.
    for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
        assert!(climb(kind, 20.0) > 6.0, "{kind:?} got {} m up 20°", climb(kind, 20.0));
    }
    let (sedan, jeep) = (climb(Kind::Sedan, 35.0), climb(Kind::Jeep, 35.0));
    assert!(jeep > 6.0 && sedan < 2.0, "up 35°: the jeep {jeep} m, the sedan {sedan} m");
    // Parked across a slope it stays; across one too steep it slides
    // down sideways.
    for (degrees, slides) in [(30.0f32, false), (50.0, true)] {
        let mut world = floor(slope(degrees));
        let rise = degrees.to_radians().tan();
        let mut v = Vehicle::new(Kind::Jeep, Vec3::new(0.0, 45.0 * rise + 0.3, -50.0), Quat::from_rotation_y(PI / 2.0));
        run(&mut v, &mut world, NOTHING, 1.5);
        let at = v.pos;
        run(&mut v, &mut world, NOTHING, 2.0);
        let slid = v.pos.distance(at);
        assert!(v.grounded || slides, "off the {degrees}° slope at {}", v.pos);
        assert_eq!(slid > 1.0, slides, "{degrees}°: slid {slid} m (from {at} to {})", v.pos);
        assert!(slides || slid < 0.05, "{degrees}°: crept {slid} m");
    }
}

#[test]
fn tyres_only_hold_so_much() {
    // Going sideways fast (thrown, landed askew): it slides to a stop
    // over a second or so, not at once.
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, NOTHING, 0.5);
    v.vel = Vec3::X * 18.0;
    world.put(&mut v);
    let (mut t, mut most) = (0.0, 0.0f32);
    while v.vel.length() > 0.5 && t < 20.0 {
        run(&mut v, &mut world, NOTHING, DT);
        most = most.max(v.slide);
        t += DT;
    }
    assert!(v.ahead().distance(Vec3::NEG_Z) < 0.05 && v.grounded, "turned to {}", v.ahead());
    assert!((0.6..1.5).contains(&t) && (5.0..14.0).contains(&v.pos.x) && most > 15.0, "slid {} m in {t} s (sliding at {most})", v.pos.x);
    // Round a bend at speed it holds its line: little sliding. With the
    // handbrake pulled, the back steps out and it comes round further.
    let bend = |handbrake: bool| {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 5.0);
        let (before, mut most) = (heading(&v), 0.0f32);
        for _ in 0..(1.0 / DT) as usize {
            world.frame(&mut v, Controls { steer: 1.0, handbrake, ..AHEAD }, true);
            most = most.max(v.slide);
        }
        let across = v.vel.dot(v.ahead().cross(Vec3::Y)).abs();
        (before - heading(&v), across, most, v.speed())
    };
    let (turned, across, slid, speed) = bend(false);
    assert!(slid < 2.5 && across < 2.5 && speed > 15.0, "sliding at {slid} ({across} across) round the bend at {speed}");
    let (pulled, _, skid, _) = bend(true);
    assert!(skid > 4.0 && pulled > turned * 1.2, "with the handbrake: turned {pulled} (not {turned}), sliding at {skid}");
    // Pulling away hard, the sedan's wheels spin a little; the jeep's don't.
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, Controls { boost: true, ..AHEAD }, 0.5);
    let mut world = floor(Vec::new());
    let mut jeep = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
    run(&mut jeep, &mut world, AHEAD, 0.5);
    assert!(v.slide > 0.5 && jeep.slide < 0.2, "spinning at {} and {}", v.slide, jeep.slide);
}

#[test]
fn a_glancing_wall_turns_it_along_the_wall() {
    // A long wall along x = 6; coming at it at 30°.
    let mut world = floor(block(Vec3::new(6.0, 0.0, -400.0), Vec3::new(7.0, 3.0, 100.0)));
    for kind in [Kind::Sedan, Kind::Jeep] {
        let mut v = Vehicle::new(kind, Vec3::new(-12.0, 0.0, 0.0), Quat::from_rotation_y(-PI / 6.0));
        run(&mut v, &mut world, AHEAD, 4.0);
        // Along it now (heading -z, near enough), still going.
        let f = v.ahead();
        assert!(f.z < -0.95 && v.speed() > 8.0, "{kind:?} heading {f} at {} m/s", v.speed());
        assert!(v.pos.x < 6.0 && v.pos.x > 3.0 && v.pos.z < -30.0, "{kind:?} at {}", v.pos);
    }
}

#[test]
fn what_it_rams_gives_way_by_its_weight() {
    // Into a crate in its way at 15 m/s: it hardly slows, and the crate
    // flies off.
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, NOTHING, 0.3);
    let cube = world.physics.add(physics::Shape::Box(Vec3::ONE), physics::Stuff::Crate, Vec3::new(0.0, 0.5, -6.0), Quat::IDENTITY);
    v.vel = Vec3::NEG_Z * 15.0;
    world.put(&mut v);
    let mut flung = 0.0f32;
    for _ in 0..30 {
        world.frame(&mut v, NOTHING, true);
        flung = flung.max(-world.physics.velocity_at(cube, world.physics.pose(cube).expect("there").0).z);
    }
    assert!(v.speed() > 12.5 && flung > 15.0, "going {} after, the crate {flung}", v.speed());
    // Into a parked car: they go on together, at about half the speed.
    let mut world = floor(Vec::new());
    let mut cars = [Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY), Vehicle::new(Kind::Sedan, Vec3::new(0.0, 0.0, -7.0), Quat::IDENTITY)];
    world.frames(&mut cars, NOTHING, 0.3);
    cars[0].vel = Vec3::NEG_Z * 15.0;
    world.put(&mut cars[0]);
    let (mut fastest, mut then) = (0.0f32, 0.0);
    for _ in 0..40 {
        world.frames(&mut cars, NOTHING, DT);
        if cars[1].speed() > fastest {
            (fastest, then) = (cars[1].speed(), cars[0].speed());
        }
    }
    assert!((5.0..11.0).contains(&fastest) && then < 10.0, "shoved to {fastest} m/s, the other at {then}");
    // Knocked on the corner, it's shoved and set turning.
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, NOTHING, 0.3);
    v.knock(Vec3::new(0.0, 0.6, -2.2), Vec3::X * 6.0);
    let before = heading(&v);
    run(&mut v, &mut world, NOTHING, 0.3);
    assert!(v.pos.x > 0.3 && heading(&v) < before - 0.1, "at {} turned {}", v.pos, heading(&v) - before);
}

#[test]
fn water_drags_and_drowns_engines() {
    let speed = |water: f32| {
        let mut world = floor(Vec::new());
        world.world.water = water;
        let mut v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 8.0);
        (v.speed(), v.rev)
    };
    let ((dry, _), (ford, _), (deep, revs)) = (speed(f32::NEG_INFINITY), speed(0.4), speed(1.6));
    assert!(dry > 20.0 && (3.0..0.6 * dry).contains(&ford), "dry {dry}, fording {ford}");
    assert!(deep < 0.05 && revs < 0.01, "in deep water {deep} m/s at {revs} revs");
    // The helicopter can't take off from under it, nor fly through it.
    let mut world = floor(Vec::new());
    world.world.water = 3.0;
    let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, Controls { lift: 1.0, ..NOTHING }, 6.0);
    assert!(v.pos.y < 0.1 && v.rotor < 0.05, "at {} rotor {}", v.pos, v.rotor);
}

#[test]
fn rotors_hit_what_they_reach() {
    let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
    let who = Who::Creature(Entity::from_raw_u32(3).unwrap());
    let side = crate::enemies::Side::Enemy;
    let fly = |x: f32, y: f32| Hitbox { who, part: 0, side, a: Vec3::new(x, y, 0.0), b: Vec3::new(x, y, 0.0), r: 0.5 };
    // At the rotor's height within its reach; beyond it; under it.
    let boxes = [fly(3.0, 2.5), fly(6.0, 2.5), fly(3.0, 1.0)].map(|h| (h, Vec3::ZERO));
    assert!(v.strikes(&boxes).is_empty(), "the rotor's still");
    v.rotor = 1.0;
    let hits = v.strikes(&boxes);
    assert!(hits.len() == 1 && hits[0].0 == 0 && hits[0].1 > 30.0 && hits[0].2.x > 3.0, "{hits:?}");
    // Its tips stop at walls: it can't be flown into one, rotor first.
    let mut world = floor(block(Vec3::new(-30.0, 0.0, -40.5), Vec3::new(30.0, 30.0, -40.0)));
    let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, Controls { lift: 1.0, ..NOTHING }, 4.0);
    run(&mut v, &mut world, AHEAD, 8.0);
    assert!(v.pos.z > -40.0 + ROTOR - 0.3 && v.pos.z < -30.0, "at {}", v.pos);
}

#[test]
fn helicopters_sit_on_slopes_as_they_lie() {
    let mut world = floor(slope(15.0));
    let rise = 15f32.to_radians().tan();
    let mut v = Vehicle::new(Kind::Helicopter, Vec3::new(0.0, 45.0 * rise + 2.0, -50.0), Quat::IDENTITY);
    v.rotor = 1.0;
    for _ in 0..(6.0 / DT) as usize {
        world.frame(&mut v, Controls { lift: -1.0, ..NOTHING }, true);
    }
    let up = v.rot * Vec3::Y;
    let normal = Vec3::new(0.0, 1.0, rise).normalize();
    assert!(v.grounded && up.angle_between(normal) < 0.03, "lying {up}, the slope {normal}");
}

#[test]
fn cars_climb_ramps_and_park_on_them() {
    // A 15° ramp up from z = -5 to -35, and level beyond.
    let slope = 15f32.to_radians().tan();
    let at = |x: f32, z: f32| Vec3::new(x, ((-5.0 - z).max(0.0) * slope).min(30.0 * slope), z);
    let mut tris = Vec::new();
    for (z0, z1) in [(-5.0, -35.0), (-35.0, -90.0)] {
        let (a, b, c, d) = (at(-10.0, z0), at(10.0, z0), at(10.0, z1), at(-10.0, z1));
        tris.extend([[a, b, c], [a, c, d]]);
    }
    let mut world = floor(tris);
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, AHEAD, 2.5);
    assert!(v.pos.z < -10.0 && v.pos.z > -30.0 && v.grounded, "at {}", v.pos);
    assert!((v.rot * Vec3::Y).y < 0.98, "not tilted with the ramp");
    // Let go on the slope: it stops, and stays.
    run(&mut v, &mut world, NOTHING, 3.0);
    let at = v.pos;
    run(&mut v, &mut world, NOTHING, 2.0);
    assert!(v.pos.distance(at) < 0.05, "rolled from {at} to {}", v.pos);
    // And on up to the top.
    let mut t = 0.0;
    while v.pos.z > -40.0 {
        run(&mut v, &mut world, AHEAD, DT);
        t += DT;
        assert!(t < 5.0, "only got to {}", v.pos);
    }
    assert!((v.pos.y - 30.0 * slope).abs() < 0.1, "at {}", v.pos);
}

/// A ledge: level ground at 0 where `x` < `edge` (or `z`, if `along`),
/// 30 m above more of it.
fn ledge(edge: f32, along: bool) -> Rig {
    let (lo, hi) = (Vec3::new(-100.0, -2.0, -100.0), Vec3::new(edge, 0.0, 100.0));
    let (lo, hi) = if along { (Vec3::new(-100.0, -2.0, edge), Vec3::new(100.0, 0.0, 100.0)) } else { (lo, hi) };
    let below = |x: f32, z: f32| Vec3::new(x, -30.0, z);
    let (a, b, c, d) = (below(-500.0, -500.0), below(500.0, -500.0), below(500.0, 500.0), below(-500.0, 500.0));
    let mut tris = block(lo, hi);
    tris.extend([[a, c, b], [a, d, c]]);
    Rig::new(tris)
}

#[test]
fn upside_down_they_scrape_to_a_stop() {
    // Sliding along on its roof, it stops much sooner than rolling
    // along on its wheels.
    let coast = |rot: Quat, y: f32| {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::new(0.0, y, 0.0), rot);
        run(&mut v, &mut world, NOTHING, 1.0);
        v.vel = Vec3::NEG_Z * 12.0;
        world.put(&mut v);
        run(&mut v, &mut world, NOTHING, 2.0);
        (v.vel.length(), -v.pos.z)
    };
    let (rolling, _) = coast(Quat::IDENTITY, 0.0);
    let (scraping, far) = coast(Quat::from_rotation_z(PI), 1.8);
    assert!(rolling > 5.0 && scraping < 0.3 && far < 10.0, "on its wheels {rolling} m/s, on its roof {scraping} m/s after {far} m");
}

#[test]
fn half_off_an_edge_they_tip_over_it() {
    // Two wheels over the edge of a ledge: with its weight still over
    // the ledge it stays, leaning on its body; past it, it tips over and
    // falls.
    for (past, falls) in [(-0.3f32, false), (0.2, true)] {
        let mut world = ledge(0.0, false);
        let mut v = Vehicle::new(Kind::Sedan, Vec3::new(past, 0.0, 0.0), Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 3.0);
        assert_eq!(v.pos.y < -5.0, falls, "{past} m past the edge, it ended at {} up {}", v.pos, v.rot * Vec3::Y);
    }
    // Driven off the side at an angle, it doesn't carry on as if on the
    // ground with the wheels still on it: it goes over.
    let mut world = ledge(0.0, false);
    let mut v = Vehicle::new(Kind::Jeep, Vec3::new(-6.0, 0.0, 0.0), Quat::from_rotation_y(-0.35));
    let mut t = 0.0;
    while v.pos.y > -5.0 {
        run(&mut v, &mut world, Controls { throttle: 0.4, ..AHEAD }, DT);
        t += DT;
        assert!(t < 10.0, "still up at {} (up {})", v.pos, v.rot * Vec3::Y);
    }
}

#[test]
fn the_engine_drives_only_its_own_wheels() {
    // Beached on an edge, the front wheels over the drop: the sedan's
    // front wheels (the driven ones) spin in the air and it stays; the
    // jeep's back ones and the motorcycle's back one push them over.
    for (kind, goes) in [(Kind::Sedan, false), (Kind::Jeep, true), (Kind::Motorcycle, true)] {
        let edge = kind.spec().com.z - 0.4;
        let mut world = ledge(edge, true);
        let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        run(&mut v, &mut world, NOTHING, 1.5);
        let at = v.pos;
        assert!(at.y > -1.0 && at.y < 0.0, "{kind:?} not beached: at {at}");
        run(&mut v, &mut world, AHEAD, 3.0);
        assert_eq!(v.pos.y < -5.0, goes, "{kind:?} went from {at} to {}", v.pos);
    }
}

#[test]
fn crates_ride_on_vehicles_and_are_shoved_out_of_their_way() {
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, NOTHING, 0.5);
    let cube = |world: &mut Rig, at: Vec3| world.physics.add(physics::Shape::Box(Vec3::splat(0.8)), physics::Stuff::Crate, at, Quat::IDENTITY);
    // (On the back of its tub, behind the roll bar.)
    let (on, ahead) = (cube(&mut world, Vec3::new(0.0, 3.0, 1.3)), cube(&mut world, Vec3::new(0.0, 0.4, -6.0)));
    run(&mut v, &mut world, NOTHING, 1.5);
    let at = |world: &Rig, b| world.physics.pose(b).expect("there").0;
    let top = v.pos.y + 1.4 + 0.4;
    assert!((at(&world, on).y - top).abs() < 0.05, "the crate on it at {}, not {top}", at(&world, on));
    // Driven off: the one on it rides along, and isn't thrown off; the
    // one ahead is pushed along in front.
    let mut fastest = 0.0f32;
    for _ in 0..(2.5 / DT) as usize {
        world.frame(&mut v, Controls { throttle: 0.4, ..AHEAD }, true);
        fastest = fastest.max(world.physics.velocity_at(on, at(&world, on)).y.abs());
    }
    let rode = at(&world, on) - v.pos;
    assert!(fastest < 2.0 && rode.z.abs() < 1.5 && (rode.y - 1.8).abs() < 0.1, "the crate on it is {rode} from it, at up to {fastest} m/s");
    let nose = at(&world, ahead).z - (v.pos.z - 2.05);
    assert!(nose < -0.3 && at(&world, ahead).z < -8.0, "the crate in its way is {nose} from its nose, at {}", at(&world, ahead));
}

#[test]
fn sticky_wheels_hold_to_walls() {
    // Put on the face of a wall, its wheels against it: it falls off,
    // unless they're pulling towards it hard enough.
    for stick in [0.0, 0.3, 1.0] {
        let below = Vec3::new(0.0, -30.0, 0.0);
        let mut tris = block(Vec3::new(0.0, -30.0, -50.0), Vec3::new(10.0, 20.0, 50.0));
        tris.extend(block(below - Vec3::new(100.0, 1.0, 100.0), below + Vec3::new(100.0, 0.0, 100.0)));
        let mut world = Rig::new(tris);
        let mut v = Vehicle::new(Kind::Jeep, Vec3::new(0.0, 10.0, 0.0), Quat::from_rotation_z(PI / 2.0));
        run(&mut v, &mut world, Controls { stick, ..NOTHING }, 2.0);
        assert_eq!(v.pos.y > 9.0, stick == 1.0, "sticking {stick}: at {}", v.pos);
        if stick == 1.0 {
            // And drives along it.
            run(&mut v, &mut world, Controls { stick, ..AHEAD }, 2.0);
            assert!(v.pos.z < -10.0 && v.pos.y > 7.0 && v.pos.x.abs() < 0.2, "drove to {}", v.pos);
        }
    }
}

/// Which way it faces, as an angle about y.
fn heading(v: &Vehicle) -> f32 {
    let f = v.ahead();
    (-f.x).atan2(-f.z)
}

#[test]
fn in_the_air_they_keep_turning() {
    // Thrown up spinning: it keeps spinning about its middle, which
    // falls straight down; down, it lands on its wheels.
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Sedan, Vec3::new(0.0, 30.0, 0.0), Quat::IDENTITY);
    v.ang = Vec3::new(0.0, 1.5, 0.0);
    let mid = |v: &Vehicle| v.pos + v.rot * v.spec().middle();
    let start = mid(&v);
    run(&mut v, &mut world, NOTHING, 0.5);
    assert!((heading(&v) - 0.75).abs() < 0.05, "turned {}", heading(&v));
    assert!(Vec2::new(mid(&v).x - start.x, mid(&v).z - start.z).length() < 0.01, "its middle moved to {}", mid(&v));
    run(&mut v, &mut world, NOTHING, 4.0);
    assert!(v.grounded && (v.rot * Vec3::Y).y > 0.99, "landed {:?}", v.rot);
    // Turning on the ground, then off the edge of it: on turning.
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, AHEAD, 2.0);
    run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 1.0);
    let rate = v.turning;
    assert!(rate < -0.2 && (v.ang.y - rate).abs() < 0.05, "turning {rate}, spinning {}", v.ang);
    v.pos.y += 8.0;
    world.put(&mut v);
    let before = heading(&v);
    run(&mut v, &mut world, NOTHING, 0.3);
    let turned = heading(&v) - before;
    assert!(!v.grounded && (turned - rate * 0.3).abs() < 0.05, "turned {turned} in the air, at {rate} before");
}

#[test]
fn each_wheel_turns_as_it_rolls_spins_or_is_held() {
    // Rolling along: every wheel turning as fast as it goes over the
    // ground (the sedan's are 0.34 m: v / r).
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, AHEAD, 3.0);
    run(&mut v, &mut world, NOTHING, 0.5);
    let rate = v.speed() / 0.34;
    assert!(v.speed() > 8.0 && v.spins[..4].iter().all(|s| (s - rate).abs() < 0.05 * rate), "{:?} at {} m/s", v.spins, v.speed());
    let before = v.rolled;
    run(&mut v, &mut world, NOTHING, 0.1);
    assert!((0..4).all(|k| v.rolled[k] > before[k] + 0.05 * rate), "{:?} from {before:?}", v.rolled);
    // The handbrake locks the back ones: they slide, not turning; the
    // front ones roll on.
    run(&mut v, &mut world, Controls { handbrake: true, ..NOTHING }, 0.2);
    assert!(v.speed() > 4.0 && v.spins[2] == 0.0 && v.spins[3] == 0.0 && v.spins[0] > 0.5 * v.speed() / 0.34, "{:?} at {} m/s", v.spins, v.speed());
    // Off the ground with the throttle down: the wheels the engine
    // drives (the sedan's front ones) spin up; the back ones don't.
    let mut v = Vehicle::new(Kind::Sedan, Vec3::new(0.0, 40.0, 0.0), Quat::IDENTITY);
    world.put(&mut v);
    run(&mut v, &mut world, AHEAD, 0.6);
    assert!(!v.grounded && v.spins[0] > 15.0 && v.spins[1] > 15.0 && v.spins[2].abs() < 0.1 && v.rolled[0] > 3.0 && v.rolled[2].abs() < 0.1, "{:?}", v.spins);
    // Let go, they turn on, slowing only little by little; braked, they stop.
    let fast = v.spins[0];
    run(&mut v, &mut world, NOTHING, 0.3);
    assert!(!v.grounded && v.spins[0] > 0.8 * fast && v.spins[0] < fast, "{} from {fast}", v.spins[0]);
    run(&mut v, &mut world, BRAKE, 0.3);
    assert!(!v.grounded && v.spins[0].abs() < 0.05 * fast, "{}", v.spins[0]);
    // Driving off an edge at speed, they're still turning in the air.
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, AHEAD, 3.0);
    let rate = v.spins[2];
    v.pos.y += 30.0;
    world.put(&mut v);
    run(&mut v, &mut world, NOTHING, 0.2);
    assert!(!v.grounded && rate > 10.0 && v.spins[..4].iter().all(|s| *s > 0.8 * rate), "{:?} from {rate}", v.spins);
}

#[test]
fn the_tail_rotor_turns_evenly_all_the_way_round() {
    // The main rotor's turn is kept within so many turns; the tail
    // rotor's is that times [`TAIL`]: where the one wraps round, the
    // other must come round whole too, not jump.
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, NOTHING, 3.0);
    let tail = |v: &Vehicle| Quat::from_rotation_x(v.spin * TAIL);
    let (mut last, mut wrapped) = ((v.spin, tail(&v)), false);
    for _ in 0..600 {
        world.frame(&mut v, NOTHING, true);
        let turned = last.1.angle_between(tail(&v));
        assert!((turned - v.rotor * 28.0 * DT * TAIL).abs() < 0.02, "the tail rotor turned {turned} in a frame at {}", v.rotor);
        wrapped |= v.spin < last.0;
        last = (v.spin, tail(&v));
    }
    assert!(wrapped && v.rotor > 0.99);
}

#[test]
fn upside_down_they_stay_until_turned_back_over() {
    for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(kind, Vec3::new(0.0, 2.5, 0.0), Quat::from_rotation_z(PI * 0.97));
        // Left alone, it lies there (the motorcycle on its side).
        run(&mut v, &mut world, NOTHING, 4.0);
        assert!(v.overturned() && (v.rot * Vec3::Y).y < 0.1, "{kind:?} up {}", v.rot * Vec3::Y);
        v.flip();
        let mut t = 0.0;
        while !(v.grounded && (v.rot * Vec3::Y).y > 0.95) {
            run(&mut v, &mut world, NOTHING, DT);
            t += DT;
            assert!(t < 8.0, "{kind:?} still upset at {} up {}", v.pos, v.rot * Vec3::Y);
        }
        run(&mut v, &mut world, NOTHING, 2.0);
        assert!(v.pos.y.abs() < 0.05 && v.vel.length() < 0.1, "{kind:?} at {}", v.pos);
        assert!(!v.overturned() && !v.flipping(), "{kind:?} still flipping");
    }
}

#[test]
fn the_jeeps_cage_box_follows_its_roof() {
    // The top of its upper box along the grille roof's rails, as drawn:
    // lower at the windscreen's frame than at the roll bar.
    let cage = JEEP.boxes[1];
    let top = |z: f32| {
        // (Where the box's top face is over z.)
        let up = cage.turn * Vec3::Y;
        let on = cage.at + up * cage.half.y;
        on.y - (z - on.z) * up.z / up.y
    };
    for (z, rail) in [(screen(0.0, 2.0).z, 2.0f32 + 0.033), (0.62, 2.05 + 0.04)] {
        assert!((top(z) - rail).abs() < 0.03, "top {} over z {z}, rail at {rail}", top(z));
    }
    // Standing on the roof at its front, the player stands as high as it
    // is there.
    let v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
    let mut world = floor(Vec::new()).world;
    world.boxes_mut().extend(v.boxes());
    let mut p = Player::default();
    p.pos = Vec3::new(0.0, 3.5, -0.6);
    let settings = PlayerSettings::default();
    for _ in 0..120 {
        player::step(&mut p, &mut world, &settings, player::MoveInput::default(), DT);
    }
    let feet = p.pos.y - HALF - RADIUS;
    assert!(p.grounded && (feet - top(-0.6)).abs() < 0.05, "feet at {feet}, roof at {}", top(-0.6));
}

#[test]
fn they_turn_faster_at_speed_with_more_grip() {
    // Flat out round a bend for a second: how far round it gets.
    let turned = |grip: f32| {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
        let fast = Controls { handling: Handling { grip, ..Handling::DEFAULT }, ..AHEAD };
        run(&mut v, &mut world, fast, 5.0);
        let (speed, before) = (v.speed(), heading(&v));
        run(&mut v, &mut world, Controls { steer: 1.0, ..fast }, 1.0);
        (before - heading(&v), speed)
    };
    let (slow, speed) = turned(10.0);
    let (fast, _) = turned(Handling::DEFAULT.grip);
    let (faster, _) = turned(40.0);
    assert!(speed > 20.0 && fast > slow * 1.6 && faster > fast * 1.3, "at {speed} m/s: {slow} {fast} {faster} rad");
}

#[test]
fn steering_by_the_camera_brings_the_nose_round_to_it() {
    for (kind, look) in [(Kind::Sedan, 1.2f32), (Kind::Sedan, -2.5), (Kind::Motorcycle, 2.0), (Kind::Helicopter, -1.5)] {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        let lift = if kind == Kind::Helicopter { 1.0 } else { 0.0 };
        run(&mut v, &mut world, Controls { lift, ..NOTHING }, 3.0);
        let mut worst: f32 = 0.0;
        for k in 0..(8.0 / DT) as usize {
            let c = Controls { steer: v.steer_toward(look), lift: 0.0, ..AHEAD };
            world.frame(&mut v, c, true);
            let off = (look - heading(&v) + PI).rem_euclid(TAU) - PI;
            if k as f32 * DT > 5.0 {
                worst = worst.max(off.abs());
            }
        }
        assert!(worst < 0.05, "{kind:?} looking {look}: still {worst} rad off, heading {}", heading(&v));
    }
}

#[test]
fn helicopters_take_off_hover_fly_and_land() {
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
    // Spinning up on the ground, it stays put.
    run(&mut v, &mut world, NOTHING, 3.0);
    assert!(v.grounded && v.pos.y.abs() < 0.02 && v.rotor > 0.99, "at {} rotor {}", v.pos, v.rotor);
    run(&mut v, &mut world, Controls { lift: 1.0, ..NOTHING }, 2.0);
    assert!(v.pos.y > 6.0 && !v.grounded, "only up to {}", v.pos.y);
    // Left alone, it hovers.
    run(&mut v, &mut world, NOTHING, 2.0);
    let high = v.pos.y;
    run(&mut v, &mut world, NOTHING, 2.0);
    assert!((v.pos.y - high).abs() < 0.3, "drifted from {high} to {}", v.pos.y);
    // Ahead, nose down; then turning right.
    run(&mut v, &mut world, AHEAD, 4.0);
    assert!(v.pos.z < -40.0 && (v.pos.y - high).abs() < 1.0 && v.tilt.x < -0.05, "at {} tilt {}", v.pos, v.tilt);
    run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 1.0);
    assert!(v.ahead().x > 0.5, "heading {}", v.ahead());
    // Down to land.
    let mut t = 0.0;
    while !v.grounded {
        run(&mut v, &mut world, Controls { lift: -1.0, ..NOTHING }, DT);
        t += DT;
        assert!(t < 8.0, "still up at {}", v.pos);
    }
    run(&mut v, &mut world, NOTHING, 1.0);
    assert!(v.pos.y.abs() < 0.02 && v.vel.length() < 0.3, "landed at {} going {}", v.pos, v.vel);
    // Empty, high up: the rotor winds down and it drops.
    let mut v = Vehicle::new(Kind::Helicopter, Vec3::new(0.0, 30.0, 0.0), Quat::IDENTITY);
    v.rotor = 1.0;
    for _ in 0..(12.0 / DT) as usize {
        world.frame(&mut v, NOTHING, false);
    }
    assert!(v.grounded && v.pos.y.abs() < 0.05 && v.rotor < 0.01, "at {} rotor {}", v.pos, v.rotor);
}

/// `seconds` of a creature driving `v` to stop short of `to` (none: to
/// stop), as `a` has its driving gone, as [`drive`] has it (the
/// arthropod's facing its yaw): true once it's there (near it, and
/// still), as soon as it is.
fn chauffeur(v: &mut Vehicle, rig: &mut Rig, to: Option<Vec3>, a: &mut Autopilot, seconds: f32) -> bool {
    for _ in 0..(seconds / DT) as usize {
        if v.kind.walks() {
            v.facing = v.yaw();
        }
        let goal = to.map(|at| Goal { at, vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) });
        let mut c = v.autopilot(&mut rig.world, goal, &[], a, DT);
        c.handling = Handling::DEFAULT;
        rig.frame(v, c, true);
        // (The helicopter lands well short of it, clear of its rotor.)
        let near = to.is_some_and(|to| (to - v.pos).xz().length() < ARRIVE.0 * if v.kind == Kind::Helicopter { 3.5 } else { 1.5 });
        if near && v.vel.length() < 0.3 && v.grounded {
            return true;
        }
    }
    false
}

#[test]
fn creatures_drive_each_kind_where_they_mean_to_and_stop_there() {
    // Off behind it and to its right (the helicopter's further: it's
    // got to take off and land).
    for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep, Kind::Helicopter, Kind::Arthropod, Kind::Tank] {
        let mut rig = floor(Vec::new());
        let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        let to = Vec3::new(40.0, 0.0, 30.0) * if kind == Kind::Helicopter { 2.0 } else { 1.0 };
        let mut a = Autopilot::default();
        // (The arthropod unfolds first, stood still.)
        let there = chauffeur(&mut v, &mut rig, Some(to), &mut a, 45.0);
        assert!(there && !a.beaten, "{kind:?} at {} going {} (from {to})", v.pos, v.vel);
        // (Not on top of it: the helicopter's rotor would hit it.)
        let short = (to - v.pos).xz().length();
        assert!(kind != Kind::Helicopter || short > ROTOR + 4.0, "landed {short} m from it");
        // Asked to stop, it stays stopped (the helicopter on the ground).
        chauffeur(&mut v, &mut rig, None, &mut a, 2.0);
        let at = v.pos;
        chauffeur(&mut v, &mut rig, None, &mut a, 2.0);
        // (The arthropod stands on its legs.)
        let low = v.pos.y < if kind.walks() { STANCE.1 + 0.2 } else { 0.3 };
        assert!(v.pos.distance(at) < 0.1 && v.grounded && low, "{kind:?} went on from {at} to {}", v.pos);
    }
}

/// `seconds` of a creature driving `v` as `goal` says, keeping clear of
/// those at `clear`, `each` told how it is after every frame.
fn drive_for(v: &mut Vehicle, rig: &mut Rig, goal: Goal, clear: &[(Vec3, f32)], a: &mut Autopilot, seconds: f32, mut each: impl FnMut(&Vehicle, &Autopilot)) {
    for _ in 0..(seconds / DT) as usize {
        let mut c = v.autopilot(&mut rig.world, Some(goal), clear, a, DT);
        c.handling = Handling::DEFAULT;
        rig.frame(v, c, true);
        each(v, a);
    }
}

/// How near `v`'s boxes come to someone standing at `at` (their feet).
fn gap(v: &Vehicle, at: Vec3) -> f32 {
    v.boxes().map(|b| closest_segment_box(at, at + Vec3::Y * 1.6, &b)).map(|(p, q)| p.distance(q)).fold(f32::INFINITY, f32::min)
}

#[test]
fn creatures_run_down_whoever_theyre_after_and_go_round_their_own() {
    for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
        // Someone standing 40 m off: into them fast enough to hurt, on
        // past, round and back again; so many goes and it gives up.
        let mut rig = floor(Vec::new());
        let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        let mut a = Autopilot::default();
        let them = Vec3::new(10.0, 0.0, -40.0);
        let goal = Goal { at: them, vel: Vec3::ZERO, how: Approach::Ram };
        let mut hits: Vec<f32> = Vec::new();
        let mut on = false;
        drive_for(&mut v, &mut rig, goal, &[], &mut a, 60.0, |v, a| {
            let near = gap(v, them);
            if near < 0.4 && !on && !a.beaten {
                hits.push(v.vel.length());
            }
            on = near < 0.4;
        });
        assert!(a.beaten && hits.len() >= 2, "{kind:?}: {} goes, hit {hits:?}", a.passes);
        assert!(hits.iter().all(|s| *s > crate::gravity::CRUSH && *s <= kind.spec().top + 0.5), "{kind:?}: hit at {hits:?} m/s");
    }
    // Someone of its own standing in its way: round them, not into them,
    // on to where it's going.
    let mut rig = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    let mut a = Autopilot::default();
    let friend = Vec3::new(0.3, 0.0, -25.0);
    let goal = Goal { at: Vec3::new(0.0, 0.0, -70.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) };
    let mut nearest = f32::INFINITY;
    drive_for(&mut v, &mut rig, goal, &[(friend + Vec3::Y * 0.9, RADIUS)], &mut a, 30.0, |v, _| {
        nearest = nearest.min(gap(v, friend));
    });
    assert!(nearest > 0.5 && (goal.at - v.pos).xz().length() < ARRIVE.0 * 1.5, "came within {nearest} m of them, ended at {}", v.pos);
}

#[test]
fn a_helicopter_put_on_a_slope_is_lifted_till_its_skids_are_clear_of_it() {
    // Level ground: where it's put. A slope rising to one side (and one
    // rising ahead): the skid (or the ends) on the high side would be
    // under it; lifted by what it says, none of it is.
    let mut level = floor(Vec::new());
    let v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
    assert_eq!(v.sunk(&mut level.world, Vec3::Y), 0.0);
    for rise in [Vec3::new(0.35, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.3), Vec3::new(-0.2, 0.0, -0.25)] {
        let at = |x: f32, z: f32| Vec3::new(x, rise.x * x + rise.z * z, z);
        let (a, b, c, d) = (at(-100.0, -100.0), at(100.0, -100.0), at(100.0, 100.0), at(-100.0, 100.0));
        let mut rig = Rig::new(vec![[a, c, b], [a, d, c]]);
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
        let lift = v.sunk(&mut rig.world, Vec3::Y);
        assert!(lift > 0.2 && lift < 1.5, "{rise}: lifted {lift}");
        v.pos += Vec3::Y * lift;
        assert_eq!(v.sunk(&mut rig.world, Vec3::Y), 0.0, "{rise}");
        // (And no higher than it needs: a little less, and it's in again.)
        v.pos -= Vec3::Y * 0.06;
        assert!(v.sunk(&mut rig.world, Vec3::Y) > 0.0, "{rise}");
    }
}

#[test]
fn creatures_drive_flat_out_between_trees_and_not_into_water() {
    // Open ground: as fast as it goes, near enough, stopping where it's
    // going all the same.
    for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
        let mut rig = floor(Vec::new());
        let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        let mut a = Autopilot::default();
        let goal = Goal { at: Vec3::new(0.0, 0.0, -600.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) };
        let mut fastest = 0.0f32;
        drive_for(&mut v, &mut rig, goal, &[], &mut a, 45.0, |v, _| fastest = fastest.max(v.vel.length()));
        assert!(fastest > kind.spec().top * 0.85, "{kind:?}: {fastest} m/s at most, of {}", kind.spec().top);
        assert!((goal.at - v.pos).xz().length() < ARRIVE.0 * 1.5 && v.vel.length() < 0.5 && !a.beaten, "{kind:?}: ended at {} going {}", v.pos, v.vel);
    }
    // Trunks in rows across its way, a gap in each wide enough for it,
    // not in line: through them without touching one, and on to where
    // it's going.
    let trunk = |x: f32, z: f32| block(Vec3::new(x - 0.25, -0.3, z - 0.25), Vec3::new(x + 0.25, 4.0, z + 0.25));
    let mut trunks = Vec::new();
    let mut at = Vec::new();
    for (z, gap) in [(-30.0, 5.0), (-55.0, -6.0), (-80.0, 2.0)] {
        for k in -12..=12 {
            let x = k as f32 * 1.5;
            if (x - gap).abs() > 2.4 {
                trunks.extend(trunk(x, z));
                at.push(Vec3::new(x, 0.0, z));
            }
        }
    }
    for kind in [Kind::Sedan, Kind::Jeep] {
        let mut rig = floor(trunks.clone());
        let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        let mut a = Autopilot::default();
        let goal = Goal { at: Vec3::new(0.0, 0.0, -110.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) };
        let mut nearest = f32::INFINITY;
        drive_for(&mut v, &mut rig, goal, &[], &mut a, 60.0, |v, _| {
            let near = at.iter().map(|t| v.boxes().map(|b| closest_segment_box(*t, *t + Vec3::Y * 2.0, &b)).map(|(p, q)| p.distance(q)).fold(f32::INFINITY, f32::min));
            nearest = nearest.min(near.fold(f32::INFINITY, f32::min));
        });
        assert!(nearest > 0.3 && (goal.at - v.pos).xz().length() < ARRIVE.0 * 1.5 && !a.beaten, "{kind:?}: within {nearest} m of a trunk's middle, ended at {} beaten {}", v.pos, a.beaten);
    }
    // Water across its way too deep to drive through (the ground dips
    // under it from 20 m on): it doesn't go in; shallow enough, it does
    // (and with no water there, down the step and on).
    for (depth, wet, goes) in [(1.0, true, false), (0.2, true, true), (1.0, false, true)] {
        let mut tris = block(Vec3::new(-200.0, -3.0, -20.0), Vec3::new(200.0, 0.0, 200.0));
        tris.extend(block(Vec3::new(-200.0, -3.0, -400.0), Vec3::new(200.0, -depth, -20.0)));
        let mut rig = Rig::new(tris);
        rig.world.water = if wet { 0.0 } else { f32::NEG_INFINITY };
        let mut v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
        let mut a = Autopilot::default();
        let goal = Goal { at: Vec3::new(0.0, 0.0, -80.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) };
        let mut furthest = 0.0f32;
        drive_for(&mut v, &mut rig, goal, &[], &mut a, 40.0, |v, _| furthest = furthest.min(v.pos.z));
        assert_eq!(furthest < -40.0, goes, "water {depth} m deep: got to {furthest}, beaten {}", a.beaten);
        assert!(goes || (furthest > -20.0 && a.beaten), "water {depth} m deep: got to {furthest}, beaten {}", a.beaten);
    }
}

#[test]
fn creatures_drive_round_a_wall_in_their_way_but_not_off_an_edge() {
    let wall = block(Vec3::new(-10.0, 0.0, -21.0), Vec3::new(10.0, 3.0, -20.0));
    for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep] {
        let mut rig = floor(wall.clone());
        let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        let mut a = Autopilot::default();
        let to = Vec3::new(0.0, 0.0, -50.0);
        assert!(chauffeur(&mut v, &mut rig, Some(to), &mut a, 60.0) && !a.beaten, "{kind:?} at {} beaten {}", v.pos, a.beaten);
    }
    // A skateboard round a curb, a ledge and a rail in its way (lower
    // than a car's nose feels for walls; the rail over its deck), its
    // rider never thrown off.
    for (top, kerb) in [(0.15, "curb"), (0.45, "ledge"), (0.5, "rail")] {
        let low = top - if kerb == "rail" { 0.08 } else { top };
        let mut rig = floor(block(Vec3::new(-3.0, low, -21.0), Vec3::new(3.0, top, -20.0)));
        let mut v = Vehicle::new(Kind::Skateboard, Vec3::ZERO, Quat::IDENTITY);
        let mut a = Autopilot::default();
        let to = Some(Vec3::new(0.0, 0.0, -40.0));
        let (mut thrown, mut there) = (None, false);
        for _ in 0..(30.0 / DT) as usize {
            there = chauffeur(&mut v, &mut rig, to, &mut a, DT);
            thrown = thrown.or(v.bails(&mut rig.world).map(|_| v.pos));
            if there {
                break;
            }
        }
        assert!(there && thrown.is_none() && !a.beaten, "{kerb}: thrown off at {thrown:?}, at {}", v.pos);
    }
    // Over an edge (the ground ends 20 m ahead): it stops short of it,
    // backs and tries again, and gives up.
    let mut rig = ledge(-20.0, true);
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    let mut a = Autopilot::default();
    chauffeur(&mut v, &mut rig, Some(Vec3::new(0.0, 0.0, -60.0)), &mut a, 60.0);
    assert!(a.beaten && v.pos.y > -0.2 && v.pos.z > -19.0, "at {} beaten {}", v.pos, a.beaten);
}

/// `v` (an arthropod) driven for `seconds`, asked to do `c`, eprinting
/// where it is now and then if `log`.
fn walk(v: &mut Vehicle, world: &mut Rig, c: Controls, seconds: f32, log: bool) {
    for k in 0..(seconds / DT).round() as usize {
        world.frame(v, c, true);
        if log && k % 15 == 0 {
            eprintln!("at {:.2} up {:.2} ahead {:.2} height {:.2} held {} vel {:.2}", v.pos, v.rot * Vec3::Y, v.ahead(), v.height, v.grounded, v.vel);
        }
    }
}

#[test]
fn the_arthropods_fittings_sit_on_its_shell() {
    // Its spotlights, eyes and turrets' sockets on its front (where a
    // line straight ahead through them leaves the shell), and its legs'
    // hips under its belly's edge (out from its middle).
    let pod = shell();
    let on = |at: Vec3, from: Vec3, dir: Vec3| pod.exit(from, dir, 0.0).distance(at);
    let ahead = |p: Vec3| p * Vec3::new(1.0, 1.0, 0.0);
    for (name, at) in [("spotlight", SPOTS[1]), ("eye", EYES[1])] {
        assert!(on(at, ahead(at), Vec3::NEG_Z) < 2e-3, "{name} at {at}, the shell at {}", pod.exit(ahead(at), Vec3::NEG_Z, 0.0));
    }
    // (A turret's ball stands out a little from the shell.)
    let skin = TURRETS[1] - pod.exit_normal(ahead(TURRETS[1]), Vec3::NEG_Z) * 0.035;
    assert!(on(skin, ahead(skin), Vec3::NEG_Z) < 2e-3, "turret at {}, the shell under it at {}", TURRETS[1], pod.exit(ahead(skin), Vec3::NEG_Z, 0.0));
    let bulb = SPOTS[1] + pod.exit_normal(ahead(SPOTS[1]), Vec3::NEG_Z) * 0.025;
    assert!(bulb.distance(SPOTLIGHTS[1]) < 2e-3, "bulb at {}, not {bulb}", SPOTLIGHTS[1]);
    // (A leg's hinged at the end of a stub standing out from the shell.)
    for (k, &(hip, ..)) in LEGS.iter().enumerate() {
        let out = (hip * Vec3::new(1.0, 0.0, 1.0)).normalize();
        let base = hip - out * COXA;
        assert!(on(base, Vec3::Y * hip.y, out) < 2e-3, "hip {k} at {hip}, the shell at {}", pod.exit(Vec3::Y * hip.y, out, 0.0));
    }
}

#[test]
fn the_arthropods_legs_keep_up_steadily_rather_than_overreach() {
    // Walking every way (and turning), low down, as high as it starts and
    // as high as it goes, level and tilted after its driver looking right
    // up or right down: no foot planted is ever further from its hip than
    // its leg reaches, nor any left hanging, nor stood on beyond its
    // joints' reach a moment longer than it takes to step off (a frame).
    // It walks as fast as it's
    // asked, steadily: the higher it stands, the shorter and quicker its
    // steps. Running (Shift), as high as it goes, its feet can't keep up
    // with it going ahead, and it goes slower, but steadily so.
    let fast = |c: &Controls| WALK.0 * if c.throttle < 0.0 { WALK.1 } else if c.throttle == 0.0 { WALK.2 } else { 1.0 } * if c.boost { WALK.3 } else { 1.0 };
    let turning = Controls { turn: 1.0, ..NOTHING };
    let mut wrong = Vec::new();
    for stance in [STANCE.0, STANCE.1, STANCE.2] {
        for look in [0.0, 1.5, -1.5] {
            for c in [AHEAD, Controls { boost: true, ..AHEAD }, Controls { steer: 1.0, ..NOTHING }, Controls { steer: 1.0, boost: true, ..NOTHING }, BRAKE, turning] {
                let c = Controls { pitch: look, ..c };
                let mut world = floor(Vec::new());
                let mut v = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY);
                v.stance = stance;
                walk(&mut v, &mut world, Controls { pitch: look, ..NOTHING }, 2.5, false);
                let (mut speeds, mut worst, mut hanging, from) = (Vec::new(), 0.0f32, 0, v.pos);
                let (mut bent, mut longest) = ([0; 6], 0);
                for k in 0..240 {
                    world.frame(&mut v, c, true);
                    if k >= 120 {
                        speeds.push(v.vel.length());
                    }
                    for (k, foot) in v.feet.iter().enumerate() {
                        if foot.planted && foot.step.is_none() {
                            worst = worst.max(foot.at.distance(v.pos + v.rot * leg(k).0));
                        }
                        hanging += (!foot.planted && foot.step.is_none()) as usize;
                        bent[k] = if foot.planted && foot.step.is_none() && !jointed(&v, k) { bent[k] + 1 } else { 0 };
                        longest = longest.max(bent[k]);
                    }
                }
                let speed = speeds.iter().sum::<f32>() / speeds.len() as f32;
                let swing = speeds.iter().map(|s| (s - speed).abs()).fold(0.0, f32::max);
                let label = format!("stance {stance}, looking {look}, {c:?}");
                if worst > THIGH + SHIN - LEG_SPARE.0 + 0.01 || hanging > 0 || longest > 1 {
                    wrong.push(format!("{label}: a foot {worst} m from its hip, {hanging} hanging, one beyond its joints {longest} frames running"));
                } else if c.turn != 0.0 {
                    if v.pos.distance(from) > 0.5 {
                        wrong.push(format!("{label}: wandered to {}", v.pos));
                    }
                } else if swing > 0.05 {
                    wrong.push(format!("{label}: going {speed}, give or take {swing}"));
                } else if stance == STANCE.2 && look == 0.0 && c.boost && c.throttle > 0.0 {
                    if speed > fast(&c) - 0.5 || speed < fast(&c) * 0.6 {
                        wrong.push(format!("{label}: going {speed}"));
                    }
                } else if !c.boost && (speed - fast(&c)).abs() > 0.05 {
                    wrong.push(format!("{label}: going {speed}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_arthropods_legs_bend_only_as_their_joints_let_them() {
    // Every leg, its foot anywhere round its hip: where its joints let it
    // reach, its thigh and shin as long as they are, the thigh no further
    // round from its stub than its cone, the knee folded no tighter than
    // it goes and bent up (and out), never down nor in under; as drawn,
    // reaching anywhere, its thigh never out of its cone nor its knee
    // folded back further than it goes. And as it lies
    // folded, and stands at every height, every foot where they let it.
    let mut reached = 0;
    for k in 0..6 {
        let (hip, out) = (leg(k).0, coxa(k));
        for x in -12..=12 {
            for y in -12..=6 {
                for z in -12..=12 {
                    let foot = hip + Vec3::new(x as f32, y as f32, z as f32) * 0.25;
                    let (upper, lower) = leg_pose(k, foot);
                    let (thigh, shin) = (upper.rotation * Vec3::Z, lower.rotation * Vec3::Z);
                    let drawn = (thigh.angle_between(out), PI - thigh.angle_between(shin));
                    assert!(drawn.0 < HIP_CONE + 1e-3 && drawn.1 > KNEE.0 - 1e-3, "leg {k} drawn reaching {foot}: its thigh {} rad round, its knee folded to {} rad", drawn.0, drawn.1);
                    let Some(knee) = bend(hip, foot, out, Vec3::Y) else { continue };
                    reached += 1;
                    let (thigh, shin) = (knee - hip, foot - knee);
                    let way = (foot - hip).normalize();
                    let lift = (Vec3::Y + out - way * (Vec3::Y + out).dot(way)).normalize_or_zero();
                    let off = knee - hip - way * (knee - hip).dot(way);
                    let side = if off.length() < 1e-3 || lift == Vec3::ZERO { 0.0 } else { off.angle_between(lift) };
                    assert!((thigh.length() - THIGH).abs() < 1e-3 && (shin.length() - SHIN).abs() < 1e-3, "leg {k} reaching {foot}: {thigh} {shin}");
                    assert!(thigh.angle_between(out) < HIP_CONE + 1e-3, "leg {k} reaching {foot}: its thigh {} rad round", thigh.angle_between(out));
                    assert!(PI - thigh.angle_between(shin) > KNEE.0 - 1e-3 && side < KNEE.1 + 1e-3, "leg {k} reaching {foot}: its knee folded to {} rad, {side} round", PI - thigh.angle_between(shin));
                }
            }
        }
        let (_, stand, folded) = leg(k);
        for (rest, low) in [(folded, 0.0), (stand, STANCE.0), (stand, STANCE.1), (stand, STANCE.2)] {
            assert!(bend(hip, Vec3::new(rest.x, -low, rest.y), out, Vec3::Y).is_some(), "leg {k} resting at {rest} {low} m down");
        }
    }
    assert!(reached > 10_000, "only {reached} places reached");
}

#[test]
fn the_arthropod_keeps_its_legs_some_length_spare() {
    // As high as it goes, tilted right up or right down after where its
    // driver looks: held lower, each hip no further over the ground than
    // leaves its leg its spare, reaching down as its joints let it (its
    // stub tilted up or down with it: [`deepest`]), the most stretched
    // just so; every foot down, where its joints let it reach. Level
    // again, as high as it goes again.
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY);
    v.stance = STANCE.2;
    for look in [1.5, -1.5, 0.0] {
        walk(&mut v, &mut world, Controls { pitch: look, ..NOTHING }, 2.5, false);
        let spare = (0..6).map(|k| deepest((v.rot * coxa(k)).y) - LEG_SPARE.3 - (v.pos + v.rot * leg(k).0).y).fold(f32::MAX, f32::min);
        let level = (v.untilt(v.pos, v.rot).0.y - STANCE.2).abs() < 0.05;
        assert!(spare > -0.02 && (look == 0.0 || spare < 0.05) && (look != 0.0 || level), "looking {look}: {spare} m to spare, at {}", v.pos);
        assert!((0..6).all(|k| v.feet[k].planted && jointed(&v, k)), "looking {look}: {:?}", v.feet);
    }
}

#[test]
fn the_arthropods_feet_find_footing_round_an_edge_and_over_a_wall() {
    // Over the end of a block (5 m high, its end at z = -4) and down its
    // face; and up walls (thin to thick, low and high, their near face at
    // z = -6), over their tops and down their far sides: no foot's left
    // hanging in the air more than a moment (8 frames) with anything its
    // joints let it reach to stand on (those past an edge swing down
    // round it onto the face beyond, or the top, or the far side, or
    // reach out from the hip for it), nor planted further than its leg
    // reaches, nor stood on beyond its joints' reach a moment longer than
    // it takes to step off (a frame); and it's round each within 7 s, and
    // round them all as soon as it was with its feet left hanging there
    // (2030 frames: coming round, it turns over more than it walks, and
    // its feet don't hold it back).
    let mut ways = vec![("the end of a block".to_string(), block(Vec3::new(-10.0, 0.0, -4.0), Vec3::new(10.0, 5.0, 10.0)), Vec3::new(0.0, 5.0, 0.0))];
    for (thick, high) in [(0.3, 3.5), (0.3, 6.0), (0.5, 3.5), (0.5, 6.0), (4.0, 3.5), (4.0, 6.0)] {
        ways.push((format!("a wall {thick} m thick, {high} m high"), block(Vec3::new(-10.0, 0.0, -6.0 - thick), Vec3::new(10.0, high, -6.0)), Vec3::ZERO));
    }
    let (mut wrong, mut took) = (Vec::new(), 0);
    for (name, tris, from) in ways {
        let mut world = floor(tris);
        let mut v = Vehicle::new(Kind::Arthropod, from, Quat::IDENTITY);
        walk(&mut v, &mut world, NOTHING, 2.0, false);
        let far = if from.y > 0.0 { -6.0 } else { -6.0 - (v.pos.z - from.z).abs() };
        let (mut hanging, mut worst, mut round) = (0, 0.0f32, None);
        let (mut bent, mut longest, mut hung) = ([0; 6], 0, [0; 6]);
        for k in 0..480 {
            world.frame(&mut v, AHEAD, true);
            for (j, foot) in v.feet.iter().enumerate() {
                hung[j] = if !foot.planted && foot.step.is_none() && footing(&v, &world, j) { hung[j] + 1 } else { 0 };
                hanging = hanging.max(hung[j]);
                if foot.planted && foot.step.is_none() {
                    worst = worst.max(foot.at.distance(v.pos + v.rot * leg(j).0));
                }
                bent[j] = if foot.planted && foot.step.is_none() && !jointed(&v, j) { bent[j] + 1 } else { 0 };
                longest = longest.max(bent[j]);
            }
            // (Down off it, past it.)
            if round.is_none() && v.grounded && v.pos.y < STANCE.1 + 0.2 && v.pos.z < far - 2.0 {
                round = Some(k);
            }
        }
        if hanging > 8 || worst > THIGH + SHIN || longest > 1 || round.is_none_or(|k| k > 420) {
            wrong.push(format!("{name}: a foot hanging with footing in reach {hanging} frames running, a foot planted {worst} m from its hip, one beyond its joints {longest} frames running, round it by {round:?}"));
        }
        took += round.unwrap_or(480);
    }
    assert!(wrong.is_empty() && took < 2100, "round them all in {took} frames\n{}", wrong.join("\n"));
}

#[test]
fn the_arthropod_stands_walks_turns_and_folds() {
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY);
    // Empty, it lies on its belly.
    for _ in 0..30 {
        world.frame(&mut v, NOTHING, false);
    }
    assert!(v.grounded && v.pos.y.abs() < 0.02 && v.fold == 0.0, "at {}", v.pos);
    // Someone in it: up on its legs, as high as it's asked.
    walk(&mut v, &mut world, NOTHING, 2.5, false);
    assert!(v.grounded && v.fold == 1.0 && (v.pos.y - STANCE.1).abs() < 0.05 && v.vel.length() < 0.05, "at {} going {}", v.pos, v.vel);
    // Space lifts it, C lets it down, within limits.
    walk(&mut v, &mut world, Controls { lift: 1.0, ..NOTHING }, 2.0, false);
    walk(&mut v, &mut world, NOTHING, 1.0, false);
    assert!((v.stance - STANCE.2).abs() < 1e-4 && (v.pos.y - STANCE.2).abs() < 0.05, "at {}", v.pos);
    walk(&mut v, &mut world, Controls { lift: -1.0, ..NOTHING }, 3.0, false);
    walk(&mut v, &mut world, NOTHING, 1.0, false);
    assert!((v.stance - STANCE.0).abs() < 1e-4 && (v.pos.y - STANCE.0).abs() < 0.05, "at {}", v.pos);
    // Walking ahead, back, sideways: as fast as it walks that way, level.
    for (c, speed) in [(AHEAD, WALK.0), (BRAKE, WALK.0 * WALK.1), (Controls { steer: 1.0, ..NOTHING }, WALK.0 * WALK.2)] {
        walk(&mut v, &mut world, c, 2.0, false);
        assert!((v.vel.length() - speed).abs() < 0.1 && (v.rot * Vec3::Y).y > 0.999 && (v.pos.y - STANCE.0).abs() < 0.05, "{c:?}: going {} at {}", v.vel, v.pos);
    }
    assert!(v.vel.x > 0.0);
    walk(&mut v, &mut world, NOTHING, 1.0, false);
    assert!(v.vel.length() < 0.05);
    // Asked to turn left (its driver looking that way), it comes round
    // to face there; its facing goes round with it.
    let (yaw, facing) = (v.yaw(), v.facing);
    for _ in 0..90 {
        let turn = wrap(yaw + 1.0 - v.facing);
        world.frame(&mut v, Controls { turn, ..NOTHING }, true);
    }
    assert!((wrap(v.yaw() - yaw) - 1.0).abs() < 0.02 && (wrap(v.facing - facing) - 1.0).abs() < 0.02, "yaw {} facing {}", v.yaw(), v.facing);
    // Let down to get out of: folded, on its belly; and so with no one in it.
    walk(&mut v, &mut world, Controls { kneel: true, ..NOTHING }, 1.5, false);
    assert!(v.fold == 0.0 && v.pos.y.abs() < 0.03, "at {}", v.pos);
    walk(&mut v, &mut world, NOTHING, 2.0, false);
    for _ in 0..120 {
        world.frame(&mut v, NOTHING, false);
    }
    assert!(v.fold == 0.0 && v.pos.y.abs() < 0.03 && v.grounded && v.vel.length() < 0.05, "at {}", v.pos);
}

#[test]
fn the_arthropod_tilts_after_where_its_driver_looks() {
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY);
    let nose = |v: &Vehicle| (v.rot * Vec3::NEG_Z).y.asin();
    let middle = |v: &Vehicle| v.pos + v.rot * v.spec().com;
    // (No foot planted any further from its hip than its leg reaches,
    // all the while.)
    let mut worst = 0.0f32;
    let mut go = |v: &mut Vehicle, world: &mut Rig, c: Controls, seconds: f32| {
        for _ in 0..(seconds / DT).round() as usize {
            world.frame(v, c, true);
            for (k, foot) in v.feet.iter().enumerate().filter(|(_, f)| f.planted && f.step.is_none()) {
                worst = worst.max(foot.at.distance(v.pos + v.rot * leg(k).0));
            }
        }
    };
    go(&mut v, &mut world, NOTHING, 2.5);
    // Its driver looking up a little, a long way, down a long way: it
    // tilts its front up half as far, as far as it goes at the most,
    // about its middle, standing as high and as still as it did, level
    // as it stands. Looking ahead again, it's level again.
    let was = middle(&v);
    for (look, tilt) in [(0.4, 0.2), (1.5, TILT.1), (-1.5, -TILT.1), (0.0, 0.0)] {
        go(&mut v, &mut world, Controls { pitch: look, ..NOTHING }, 2.0);
        let (at, level) = v.untilt(v.pos, v.rot);
        assert!((nose(&v) - tilt).abs() < 0.01 && (v.pitch - tilt).abs() < 1e-3, "looking {look}: tilted {} ({})", nose(&v), v.pitch);
        assert!((level * Vec3::Y).y > 0.9999 && at.y < STANCE.1 + 0.05 && at.y > STANCE.1 - 0.1 && v.vel.length() < 0.05, "looking {look}: at {at} going {}", v.vel);
        assert!(middle(&v).distance(was) < 0.1, "looking {look}: its middle at {}, not {was}", middle(&v));
    }
    // Looking down, walking ahead and sideways as fast as it walks, as
    // high; and asked to turn left, coming round to face there, its
    // facing going round with it, tilted as it is.
    for (c, speed) in [(AHEAD, WALK.0), (Controls { steer: 1.0, ..NOTHING }, WALK.0 * WALK.2)] {
        go(&mut v, &mut world, Controls { pitch: -1.0, ..c }, 2.0);
        let (at, level) = v.untilt(v.pos, v.rot);
        assert!((v.vel.length() - speed).abs() < 0.1 && (level * Vec3::Y).y > 0.999 && (at.y - STANCE.1).abs() < 0.05, "{c:?}: going {} at {at}", v.vel);
        assert!((nose(&v) + 0.5).abs() < 0.02, "{c:?}: tilted {}", nose(&v));
    }
    // Walking ahead, its driver looking right up and right down by turns:
    // as fast, as high and as level as it stands all the while (it's
    // turned as it tilts).
    go(&mut v, &mut world, AHEAD, 1.0);
    let (mut slowest, mut level, mut off) = (f32::MAX, 1.0f32, 0.0f32);
    for k in 0..360 {
        go(&mut v, &mut world, Controls { pitch: if (k / 30) % 2 == 0 { 1.5 } else { -1.5 }, ..AHEAD }, DT);
        let (at, rot) = v.untilt(v.pos, v.rot);
        (slowest, level, off) = (slowest.min(v.vel.length()), level.min((rot * Vec3::Y).y), off.max((at.y - STANCE.1).abs()));
    }
    assert!(slowest > WALK.0 - 0.1 && level > 0.998 && off < 0.1, "as slow as {slowest}, up as low as {level}, {off} m off its stance");
    go(&mut v, &mut world, Controls { pitch: -1.0, ..NOTHING }, 1.0);
    let (yaw, facing) = (v.yaw(), v.facing);
    for _ in 0..90 {
        let turn = wrap(yaw + 1.0 - v.facing);
        go(&mut v, &mut world, Controls { turn, pitch: -1.0, ..NOTHING }, DT);
    }
    assert!((wrap(v.yaw() - yaw) - 1.0).abs() < 0.02 && (wrap(v.facing - facing) - 1.0).abs() < 0.02, "yaw {} facing {}", v.yaw(), v.facing);
    // Let down to get out of, looking up: folded, level, on its belly.
    go(&mut v, &mut world, Controls { kneel: true, pitch: 1.0, ..NOTHING }, 1.5);
    assert!(v.fold == 0.0 && v.pos.y.abs() < 0.03 && nose(&v).abs() < 0.01 && v.pitch.abs() < 0.01, "at {} tilted {} ({})", v.pos, nose(&v), v.pitch);
    assert!(worst < THIGH + SHIN - LEG_SPARE.0 + 0.01, "a foot {worst} m from its hip");
}

#[test]
fn the_arthropod_straightens_up_to_climb_onto_something_and_tilts_again_on_it() {
    // Walking at a wall (its face at z = -14) looking down: straightened
    // up by the time it starts to come round onto it, and so till it's
    // nearly round; on it, tilted down (towards it) again, as high off it
    // as it stood.
    let mut world = floor(block(Vec3::new(-20.0, 0.0, -18.0), Vec3::new(20.0, 30.0, -14.0)));
    let mut v = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY);
    walk(&mut v, &mut world, Controls { pitch: -0.6, ..NOTHING }, 2.0, false);
    assert!((v.pitch + 0.3).abs() < 1e-3, "tilted {}", v.pitch);
    let mut most = 0.0f32;
    for _ in 0..300 {
        world.frame(&mut v, Controls { pitch: -0.6, ..AHEAD }, true);
        let up = v.untilt(v.pos, v.rot).1 * Vec3::Y;
        if up.y < UPRIGHT.1.cos() && up.z < UPRIGHT.1.cos() {
            most = most.max(v.pitch.abs());
        }
    }
    let (at, level) = v.untilt(v.pos, v.rot);
    assert!(most < 0.05, "tilted {most} coming round onto it");
    assert!((level * Vec3::Y).z > 0.999 && v.grounded && (at.z + 14.0 - STANCE.1).abs() < 0.05 && at.y > 5.0, "at {at} up {}", level * Vec3::Y);
    assert!((v.pitch + 0.3).abs() < 1e-3 && ((v.rot * Vec3::NEG_Z).z + 0.3f32.sin()).abs() < 0.01, "tilted {} ({})", v.pitch, v.rot * Vec3::NEG_Z);
}

#[test]
fn the_arthropod_climbs_a_wall_onto_the_ceiling_and_hangs_there() {
    // A wall ahead (its face at z = -6), a ceiling out from its top (its
    // underside 8 m up).
    let mut tris = block(Vec3::new(-20.0, 0.0, -10.0), Vec3::new(20.0, 12.0, -6.0));
    tris.extend(block(Vec3::new(-20.0, 8.0, -6.0), Vec3::new(20.0, 9.0, 20.0)));
    let mut world = floor(tris);
    let mut v = Vehicle::new(Kind::Arthropod, Vec3::ZERO, Quat::IDENTITY);
    walk(&mut v, &mut world, NOTHING, 2.0, false);
    // Up the wall, not stopping at its foot...
    let (mut on_wall, mut slowest) = (false, f32::MAX);
    walk(&mut v, &mut world, AHEAD, 0.5, false);
    for _ in 0..200 {
        world.frame(&mut v, AHEAD, true);
        let up = v.rot * Vec3::Y;
        on_wall |= up.z > 0.98 && v.pos.y > 3.0 && v.grounded;
        slowest = slowest.min(v.vel.length());
    }
    assert!(on_wall && slowest > 2.0, "at {} up {}, as slow as {slowest}", v.pos, v.rot * Vec3::Y);
    // ...and onto the ceiling, walking along it upside down.
    walk(&mut v, &mut world, AHEAD, 2.5, false);
    let up = v.rot * Vec3::Y;
    assert!(up.y < -0.98 && v.grounded && v.pos.z > 0.0 && v.pos.z < 18.5 && (v.pos.y - (8.0 - STANCE.1)).abs() < 0.1, "at {} up {up}", v.pos);
    // Let go of the keys, it hangs there.
    walk(&mut v, &mut world, NOTHING, 2.0, false);
    let at = v.pos;
    walk(&mut v, &mut world, NOTHING, 2.0, false);
    assert!(v.pos.distance(at) < 0.02 && v.grounded, "from {at} to {}", v.pos);
    // With no one in it, it lets go and drops.
    for _ in 0..240 {
        world.frame(&mut v, NOTHING, false);
    }
    assert!(v.pos.y < 2.0, "still up at {}", v.pos);
}

#[test]
fn the_arthropod_walks_round_an_edge_and_down_the_far_side() {
    // A block 5 m high, the arthropod on top of it, walking off its end
    // (at z = -4): round the edge, down its face to the floor.
    let mut world = floor(block(Vec3::new(-10.0, 0.0, -4.0), Vec3::new(10.0, 5.0, 10.0)));
    let mut v = Vehicle::new(Kind::Arthropod, Vec3::new(0.0, 5.0, 0.0), Quat::IDENTITY);
    walk(&mut v, &mut world, NOTHING, 2.0, false);
    assert!((v.pos.y - 5.0 - STANCE.1).abs() < 0.05);
    let mut on_face = false;
    for _ in 0..360 {
        world.frame(&mut v, AHEAD, true);
        let up = v.rot * Vec3::Y;
        on_face |= up.z < -0.98 && v.grounded && v.pos.y < 4.0;
        assert!(v.grounded || v.pos.y > 4.5, "let go at {} up {up}", v.pos);
    }
    let up = v.rot * Vec3::Y;
    assert!(on_face && up.y > 0.98 && v.pos.y < STANCE.1 + 0.2 && v.pos.z < -6.0, "at {} up {up}", v.pos);
}

/// Do two triangles in one plane (in its coordinates) overlap by more
/// than their edges?
fn overlap(a: &[Vec2; 3], b: &[Vec2; 3]) -> bool {
    for (s, o) in [(a, b), (b, a)] {
        for k in 0..3 {
            let e = s[(k + 1) % 3] - s[k];
            let axis = Vec2::new(-e.y, e.x);
            let range = |t: &[Vec2; 3]| {
                t.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.dot(axis)), hi.max(p.dot(axis))))
            };
            let ((alo, ahi), (blo, bhi)) = (range(s), range(o));
            if ahi <= blo || bhi <= alo {
                return false;
            }
        }
    }
    true
}

#[test]
fn nothing_in_the_models_is_drawn_twice() {
    // Faces in one plane, facing one way (glass both ways, as it's
    // drawn), overlapping: they'd flicker.
    let mut wrong = Vec::new();
    for (kind, build) in Kind::ALL.into_iter().zip(BUILDS) {
        let mut tris: Vec<[Vec3; 3]> = Vec::new();
        for part in build() {
            for (k, layer) in part.layers.iter().enumerate() {
                for t in layer.triangles() {
                    tris.push(t);
                    if k == GLASS {
                        tris.push([t[0], t[2], t[1]]);
                    }
                }
            }
        }
        let mut planes: std::collections::BTreeMap<(i64, i64, i64, i64), Vec<[Vec3; 3]>> = Default::default();
        for t in tris {
            let Some(n) = (t[1] - t[0]).cross(t[2] - t[0]).try_normalize() else { continue };
            let q = |v: f32| (v * 500.0).round() as i64;
            planes.entry((q(n.x), q(n.y), q(n.z), q(n.dot(t[0])))).or_default().push(t);
        }
        let mut found = Vec::new();
        for tris in planes.values() {
            let n = (tris[0][1] - tris[0][0]).cross(tris[0][2] - tris[0][0]).normalize();
            let (u, v) = (n.any_orthonormal_vector(), n.cross(n.any_orthonormal_vector()));
            let flat: Vec<[Vec2; 3]> = tris
                .iter()
                .map(|t| {
                    let c = (t[0] + t[1] + t[2]) / 3.0;
                    // (Drawn in a little from its edges, so those sharing
                    // one don't count: a small one by a share of itself.)
                    t.map(|p| {
                        let p = p + (c - p) * (0.005 / (c - p).length().max(1e-6)).min(0.3);
                        Vec2::new(p.dot(u), p.dot(v))
                    })
                })
                .collect();
            for i in 0..flat.len() {
                for j in i + 1..flat.len() {
                    if overlap(&flat[i], &flat[j]) {
                        found.push(format!("{:?} and {:?}", tris[i], tris[j]));
                    }
                }
            }
        }
        if !found.is_empty() {
            let some: Vec<String> = found.iter().take(4).cloned().collect();
            wrong.push(format!("{kind:?}: {} pairs, e.g.\n{}", found.len(), some.join("\n")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn running_into_creatures_hurts_them_only_at_speed() {
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    let who = Who::Creature(Entity::from_raw_u32(3).unwrap());
    let side = crate::enemies::Side::Enemy;
    let walker = |z: f32| Hitbox { who, part: 0, side, a: Vec3::new(0.0, 0.4, z), b: Vec3::new(0.0, 1.5, z), r: 0.45 };
    let boxes = [(walker(-2.6), Vec3::ZERO), (walker(-6.0), Vec3::ZERO)];
    v.vel = Vec3::NEG_Z * 15.0;
    let hits = v.strikes(&boxes);
    assert_eq!(hits.len(), 1, "{hits:?}");
    let (k, damage, throw) = hits[0];
    assert!(k == 0 && damage > 40.0 && throw.z < -5.0 && throw.y > 0.0, "{hits:?}");
    // Slowly, it only shoves them (as their boxes do).
    v.vel = Vec3::NEG_Z * 4.0;
    assert!(v.strikes(&boxes).is_empty());
    // Going away from one, or parked with one running into it: no harm.
    v.vel = Vec3::Z * 15.0;
    assert!(v.strikes(&boxes).is_empty());
    v.vel = Vec3::ZERO;
    assert!(v.strikes(&[(walker(-2.6), Vec3::Z * 10.0)]).is_empty());
    // A heavier one hits harder at the same speed.
    let mut jeep = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
    (jeep.vel, v.vel) = (Vec3::NEG_Z * 15.0, Vec3::NEG_Z * 15.0);
    let near = [(walker(-2.3), Vec3::ZERO)];
    assert!(jeep.strikes(&near)[0].1 > v.strikes(&near)[0].1);
}

#[test]
fn shots_and_crashes_wear_a_vehicle_down_and_a_burning_one_burns_down() {
    let mut settings = PlayerSettings::default();
    let mut ride = Ride {
        v: Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY),
        controls: Controls::default(),
        driven: false,
        wheels: Vec::new(),
        rotors: None,
        blades: Vec::new(),
        lights: Vec::new(),
        struck: Vec::new(),
        dust: 0.0,
        needles: Vec::new(),
        health: 1.0,
        wrecked: None,
        apart: None,
        fumes: 0.0,
        blow: None,
        pieces: Vec::new(),
        rims: Vec::new(),
        paint: 0,
        was: Vec3::ZERO,
        lamps: true,
        signal: 0.0,
        aim: 0.0,
        blink: 0.0,
        cabin: 0.0,
        glow: None,
        puff: 0.0,
        legs: Vec::new(),
        flashes: Vec::new(),
        gun: 0,
        reload: 0.0,
        loading: 0.0,
        links: Vec::new(),
        insides: Vec::new(),
        laid: None,
        look: Kind::Sedan as usize,
        crew: Vec::new(),
        player: None,
        sways: Vec::new(),
    };
    // Ten pistol shots' worth, and nothing from a bump.
    ride.harm(10.0 * settings.gun_damage, &settings);
    let shot = 1.0 - ride.health;
    assert!(shot > 0.2 && shot < 0.8, "{shot}");
    let before = ride.health;
    ride.harm((5.0 - CRASH_SAFE).max(0.0).powi(2) * CRASH_WEAR, &settings);
    assert_eq!(ride.health, before);
    // Twice as tough, half the wear; with wear off, none.
    settings.vehicle_toughness = 2.0;
    ride.harm(10.0 * settings.gun_damage, &settings);
    assert!((before - ride.health - shot / 2.0).abs() < 1e-4);
    settings.vehicle_damage = false;
    let before = ride.health;
    ride.harm(1000.0, &settings);
    assert_eq!(ride.health, before);
    // Nearly done, it's on fire; a wreck, not for ever.
    ride.health = BURNING * 0.5;
    assert!(ride.burning());
    ride.wrecked = Some(WRECK_FIRE + 1.0);
    assert!(!ride.burning());
}

#[test]
fn the_steering_wheel_turns_with_the_steering_and_the_hands_with_it() {
    for kind in [Kind::Sedan, Kind::Jeep] {
        let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        let (hub, straight) = v.wheel_turn().expect("a steering wheel");
        let rest = v.seat().reach;
        assert!(straight.angle_between(Quat::IDENTITY) < 1e-5, "{kind:?}: turned at rest");
        for steer in [-1.0f32, -0.5, 0.5, 1.0] {
            v.steer = steer;
            let (_, turn) = v.wheel_turn().unwrap();
            // About its column, as far as the steering goes (±120° at
            // full lock); the grips turned round the hub likewise.
            assert!((turn.angle_between(Quat::IDENTITY) - steer.abs() * WHEEL_LOCK).abs() < 1e-3, "{kind:?} steer {steer}");
            let hips = v.spec().hips;
            let grip = v.seat().reach[0] + hips;
            let want = hub + turn * (rest[0] + hips - hub);
            assert!(grip.distance(want) < 1e-4, "{kind:?} steer {steer}: left hand at {grip}, not {want}");
        }
    }
    // The motorcycle and the helicopter have none.
    assert!(Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY).wheel_turn().is_none());
}

/// `v`'s cab worked as `c` asks (driven) for `secs`.
fn work(v: &mut Vehicle, c: Controls, secs: f32) {
    for _ in 0..(secs * 60.0) as usize {
        v.work(c, true, 1.0 / 60.0);
    }
}

#[test]
fn the_pedals_go_down_with_the_controls_and_the_right_foot_to_whichever_is_pressed() {
    for kind in [Kind::Sedan, Kind::Jeep] {
        let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        let s = v.spec();
        let foot = |v: &Vehicle| v.seat().reach[3] + s.hips;
        let pad = |v: &Vehicle, k: usize| v.on(Role::Pedal(k), s.feet[k]);
        // Pulling away: the throttle down, the foot on it.
        work(&mut v, Controls { throttle: 1.0, ..default() }, 0.5);
        assert!(v.cab.pedals[1] > 0.95 && v.cab.pedals[0] < 0.05, "{kind:?} {:?}", v.cab);
        assert!(foot(&v).distance(pad(&v, 1)) < 1e-3 && pad(&v, 1).distance(s.feet[1]) > 0.02);
        // Slowing (going ahead in a gear): the brake, the foot moving over.
        work(&mut v, Controls { throttle: -1.0, ..default() }, 0.5);
        assert!(v.cab.pedals[0] > 0.95 && v.cab.pedals[1] < 0.05 && foot(&v).distance(pad(&v, 0)) < 1e-2, "{kind:?} {:?}", v.cab);
        // Backing up (in reverse), it's the throttle again.
        v.gear = -1;
        work(&mut v, Controls { throttle: -1.0, ..default() }, 0.5);
        assert!(v.cab.pedals[1] > 0.95 && foot(&v).distance(pad(&v, 1)) < 1e-2, "{kind:?} {:?}", v.cab);
        // Let go, they come up; the left foot rests beside them.
        work(&mut v, Controls::default(), 0.5);
        assert!(v.cab.pedals.iter().all(|p| *p < 0.01));
        assert!((v.seat().reach[2] + s.hips).distance(s.feet[0]) > 0.1);
    }
}

#[test]
fn the_handbrake_comes_up_with_the_right_hand_on_it_and_the_gear_stick_moves_through_its_gate() {
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    let s = v.spec();
    let hand = |v: &Vehicle| v.seat().reach[1] + s.hips;
    work(&mut v, Controls::default(), 0.5);
    assert!(v.cab.knob.distance(GATE[0]) < 1e-3 && v.cab.hand < 0.01, "in first, the hand on the wheel: {:?}", v.cab);
    let wheel = hand(&v);
    // Held: up, the hand on it; let go, down, the hand back.
    work(&mut v, Controls { handbrake: true, ..default() }, 0.5);
    let grip = v.on(Role::Handbrake, s.lever + Vec3::new(0.0, 0.03, 0.2));
    assert!(v.cab.handbrake > 0.95 && hand(&v).distance(grip) < 1e-2 && grip.y > s.lever.y + 0.08, "{:?}", v.cab);
    work(&mut v, Controls::default(), 0.5);
    assert!(v.cab.handbrake < 0.01 && hand(&v).distance(wheel) < 1e-2);
    // Changing up: the hand to the stick, the knob back through the
    // middle and on to second; then the hand back on the wheel.
    (v.gear, v.shifting) = (2, s.shift);
    let (mut middle, mut on_knob) = (false, false);
    for _ in 0..30 {
        v.work(Controls::default(), true, 1.0 / 60.0);
        v.shifting = (v.shifting - 1.0 / 60.0).max(0.0);
        middle |= v.cab.knob.y.abs() < 0.005;
        on_knob |= hand(&v).distance(v.on(Role::Gear, s.stick.1)) < 0.03;
    }
    assert!(middle && on_knob && v.cab.knob.distance(GATE[1]) < 1e-3, "{:?}", v.cab);
    work(&mut v, Controls::default(), 0.5);
    assert!(hand(&v).distance(wheel) < 1e-2);
    // The stick leans with its knob: second is back from first.
    let knob = v.on(Role::Gear, s.stick.1);
    assert!(knob.z > s.stick.1.z + 0.02, "{knob}");
}

#[test]
fn the_helicopter_cyclic_tilts_with_it_and_the_collective_and_pedals_go_with_its_climb_and_turn() {
    let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
    let s = v.spec();
    let [lever, stick] = s.grips;
    // Nose down (going ahead): the cyclic forward, the right hand with it.
    v.tilt = Vec2::new(-0.2, 0.0);
    let top = v.on(Role::Cyclic, stick);
    assert!(top.z < stick.z - 0.05 && (v.seat().reach[1] + s.hips).distance(top) < 1e-4, "{top}");
    // Banking left: it leans left.
    v.tilt = Vec2::new(0.0, 0.2);
    assert!(v.on(Role::Cyclic, stick).x < stick.x - 0.05);
    // Climbing: the collective up, the left hand with it.
    work(&mut v, Controls { lift: 1.0, ..default() }, 1.0);
    let up = v.on(Role::Collective, lever);
    assert!(up.y > lever.y + 0.05 && (v.seat().reach[0] + s.hips).distance(up) < 1e-4, "{up}");
    // Turning left: the left pedal forward, the right back.
    v.veer = TURN;
    work(&mut v, Controls::default(), 1.0);
    let feet = [0, 1].map(|k| v.on(Role::Pedal(k), s.feet[k]));
    assert!(feet[0].z < s.feet[0].z - 0.02 && feet[1].z > s.feet[1].z + 0.02, "{feet:?}");
    assert!((v.seat().reach[2] + s.hips).distance(feet[0]) < 1e-4);
}

#[test]
fn the_motorcycle_bars_fork_and_front_wheel_turn_as_one_with_the_hands_on_the_grips() {
    use bevy::ecs::system::RunSystemOnce;
    let mut w = World::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(16));
    w.insert_resource(time);
    w.insert_resource(GameState { menu_open: false, ..default() });
    w.insert_resource(Driving::default());
    let mut v = Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY);
    v.steer = 0.8;
    let e = spawned(&mut w, v.clone());
    w.run_system_once(animate).unwrap();
    let ride = w.get::<Ride>(e).unwrap();
    let (head, turn) = ride.v.control(Role::Bars).unwrap();
    let bars = ride.pieces.iter().find(|p| p.role == Role::Bars).unwrap();
    assert_eq!(bars.pivot, head);
    assert!(w.get::<Transform>(bars.entity).unwrap().rotation.angle_between(turn) < 1e-3);
    let wheel = w.get::<Transform>(ride.wheels[0]).unwrap().rotation * Quat::from_rotation_x(ride.v.rolled[0]);
    assert!(wheel.angle_between(turn) < 1e-3 && turn.angle_between(Quat::IDENTITY) > 0.3);
    // About the steering head: the axle stays where it is; the grips
    // turn with the bars, and the hands with them.
    assert!((head + turn * (AXLE - head)).distance(AXLE) < 1e-4);
    let s = v.spec();
    let grip = head + turn * (s.grips[1] - head);
    assert!(grip.distance(s.grips[1]) > 0.1 && (v.seat().reach[1] + s.hips).distance(grip) < 1e-4);
}

/// A world where E can be pressed by a sedan (with what [`drive`],
/// [`ride_along`] and [`animate`] need, the game running), the player
/// standing on the floor at `at` (x, z: in the sedan's frame), and
/// `extra` in the world.
fn by_a_sedan(x: f32, z: f32, extra: Vec<[Vec3; 3]>) -> (World, Entity) {
    by_a(Kind::Sedan, x, z, extra)
}

/// The same, by a vehicle of `kind`.
fn by_a(kind: Kind, x: f32, z: f32, extra: Vec<[Vec3; 3]>) -> (World, Entity) {
    let mut w = World::new();
    w.insert_resource(Time::<()>::default());
    w.insert_resource(GameState { menu_open: false, ..default() });
    w.insert_resource(PlayerSettings::default());
    w.insert_resource(ButtonInput::<KeyCode>::default());
    w.insert_resource(floor(extra).world);
    let mut player = Player::default();
    player.pos = Vec3::new(x, HALF + RADIUS, z);
    w.insert_resource(player);
    w.insert_resource(Driving::default());
    w.insert_resource(Combat::default());
    w.insert_resource(Effects::default());
    w.insert_resource(Sfx::default());
    w.insert_resource(crate::hands::Hands::default());
    w.insert_resource(Grip::default());
    w.insert_resource(Props::default());
    w.insert_resource(ButtonInput::<MouseButton>::default());
    w.insert_resource(crate::ragdoll::Ragdolls::default());
    w.insert_resource(crate::enemies::EnemySettings::default());
    w.insert_resource(crate::enemies::Attacks::default());
    let e = spawned(&mut w, Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY));
    // (Its boxes among the world's, as they are from its first frame.)
    bevy::ecs::system::RunSystemOnce::run_system_once(&mut w, register).unwrap();
    (w, e)
}

/// A frame of `w`, the keys `held` (each just pressed).
fn frame(w: &mut World, held: &[KeyCode]) {
    use bevy::ecs::system::RunSystemOnce;
    w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
    let mut keys = w.resource_mut::<ButtonInput<KeyCode>>();
    keys.clear();
    keys.release_all();
    for k in held {
        keys.press(*k);
    }
    w.run_system_once(drive).unwrap();
    w.run_system_once(register).unwrap();
    w.run_system_once(jostle).unwrap();
    w.run_system_once(ride_along).unwrap();
    w.run_system_once(carry).unwrap();
    w.run_system_once(gunnery).unwrap();
    w.run_system_once(animate).unwrap();
    w.run_system_once(stride).unwrap();
}

/// Frames of `w` (the keys `held` each one) until whoever's getting in
/// or out of a vehicle is done: how many it took.
fn until_done(w: &mut World, held: &[KeyCode]) -> usize {
    let mut frames = 0;
    while w.resource::<Driving>().boarding.is_some() {
        frame(w, held);
        frames += 1;
        assert!(frames < 200, "never done getting in (or out)");
    }
    frames
}

#[test]
fn getting_in_goes_by_the_door_and_getting_out_ends_where_the_way_out_is() {
    let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
    let standing = w.resource::<Player>().eye();
    frame(&mut w, &[KeyCode::KeyE]);
    let door = |w: &World| {
        let ride = w.get::<Ride>(e).unwrap();
        ride.pieces.iter().filter(|p| p.role == Role::Door(-1.0)).min_by(|a, b| a.pivot.z.total_cmp(&b.pivot.z)).unwrap().open
    };
    // Seated from the start, but standing where they were.
    let p = w.resource::<Player>();
    assert!(p.seat.is_some_and(|s| s.sitting < 0.1) && p.eye().distance(standing) < 0.2, "{}", p.eye());
    assert!(w.resource::<Driving>().boarding.is_some_and(|b| !b.out && b.side < 0.0));
    // On the way in: first to the door, standing clear of it as it
    // opens (not past the car's side until it's wide); then stooped in
    // through the doorway; the keys not heeded (E nor W) till it's done.
    let (mut stooped, mut frames) = (false, 0);
    while w.resource::<Driving>().boarding.is_some() {
        frame(&mut w, &[KeyCode::KeyW, KeyCode::KeyE]);
        frames += 1;
        let seat = w.resource::<Player>().seat.expect("seated");
        if seat.hips.x > -1.2 {
            assert!(door(&w) > 0.9, "in at the doorway (hips at {}) with the door {} rad open", seat.hips, door(&w));
        }
        stooped |= seat.stoop > 0.8 && seat.hips.x < -0.85;
        let boarding = w.resource::<Driving>().boarding.is_some();
        assert!(!boarding || w.get::<Ride>(e).unwrap().controls.throttle == 0.0);
        assert!(frames < 200);
    }
    assert!(stooped && frames > 50, "in after {frames} frames, stooped at the doorway: {stooped}");
    // Done in its time: sat down, driving; the door shuts behind.
    let seat = w.get::<Ride>(e).unwrap().v.seat();
    let p = w.resource::<Player>();
    assert!(p.seat.is_some_and(|s| s.sitting == 1.0 && s.stoop == 0.0) && p.eye().distance(seat.eye) < 1e-3);
    frame(&mut w, &[KeyCode::KeyW]);
    assert!(w.get::<Ride>(e).unwrap().controls.throttle > 0.0);
    for _ in 0..40 {
        frame(&mut w, &[]);
    }
    assert!(door(&w) < 0.05, "{}", door(&w));
    // Out: still seated until it's done, then standing at the way out,
    // by the door (clear of it: it's open still, and shuts by itself).
    let v = w.get::<Ride>(e).unwrap().v.clone();
    let out = v.way_out(&mut w.resource_mut::<CollisionWorld>(), 0).unwrap();
    assert_eq!(v.beside(out), Some(-1.0));
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Player>().seat.is_some() && w.resource::<Driving>().boarding.is_some_and(|b| b.out));
    until_done(&mut w, &[]);
    let p = w.resource::<Player>();
    assert!(p.seat.is_none() && w.resource::<Driving>().vehicle.is_none() && p.pos.distance(out) < 0.05, "{} {out}", p.pos);
    assert!(door(&w) > 0.5);
    for _ in 0..40 {
        frame(&mut w, &[]);
    }
    assert!(door(&w) < 0.05);
    // Going fast, in and out at once.
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().boarding.is_some());
    until_done(&mut w, &[]);
    w.get_mut::<Ride>(e).unwrap().v.vel = Vec3::NEG_Z * 10.0;
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Player>().seat.is_none() && w.resource::<Driving>().boarding.is_none());
}

/// `sway` in seat `k` of `v` on for `secs` of frames, `go` putting it
/// where it is and how it's going each (by the time since they began).
fn sway_for(sway: &mut Sway, v: &mut Vehicle, k: usize, secs: f32, go: impl Fn(&mut Vehicle, f32)) {
    for n in 0..(secs * 60.0).round() as usize {
        go(v, n as f32 / 60.0);
        sway.feel(v, k, 1.0 / 60.0);
    }
}

#[test]
fn riders_are_thrown_about_as_it_goes() {
    let car = || Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    let thrown = |v: &mut Vehicle, k: usize, secs: f32, go: &dyn Fn(&mut Vehicle, f32)| {
        let mut sway = Sway::default();
        sway_for(&mut sway, v, k, secs, go);
        sway
    };
    // Standing still: sat as the seat has it.
    let still = thrown(&mut car(), 0, 1.0, &|_, _| {});
    assert!(still.over.length() < 1e-5 && still.sink.abs() < 1e-5, "{still:?}");
    // Braking hard (0.8 g): thrown forward, the driver and those behind.
    for k in [0, 2] {
        let braking = thrown(&mut car(), k, 0.6, &|v, t| v.vel = Vec3::NEG_Z * (20.0 - 0.8 * gee() * t));
        assert!(braking.over.x < -0.12 && braking.over.y.abs() < 1e-3 && braking.sink.abs() < 1e-3, "seat {k}: {braking:?}");
    }
    // Speeding up: back into the seat's back, and no further.
    let speeding = thrown(&mut car(), 0, 0.6, &|v, t| v.vel = Vec3::NEG_Z * 0.5 * gee() * t);
    assert!(speeding.over.x > 0.05 && speeding.over.x <= Kind::Sedan.sways(0).1, "{speeding:?}");
    // Round a bend to the left (15 m/s, pulled 0.6 g sideways): thrown out
    // of it, to the right.
    let bend = |v: &mut Vehicle, t: f32| {
        let turning = 0.6 * gee() / 15.0;
        v.rot = Quat::from_rotation_y(turning * t);
        (v.vel, v.ang) = (v.rot * Vec3::NEG_Z * 15.0, Vec3::Y * turning);
    };
    let out = thrown(&mut car(), 0, 1.0, &bend);
    assert!(out.over.y < -0.09 && out.over.x.abs() < 0.02, "{out:?}");
    // On the motorcycle, leaning into the bend (half as far as it
    // pulls, as it does): the rider leans in further.
    let bike = &|v: &mut Vehicle, t: f32| {
        bend(v, t);
        v.lean = (15.0 * v.ang.y / gee()).atan() * 0.5;
    };
    let rider = thrown(&mut Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY), 0, 1.0, bike);
    assert!(rider.over.y > 0.1, "{rider:?}");
    // Dropping, lifted off the seat; landing, pressed into it, slumped.
    let (mut sway, mut v) = (Sway::default(), car());
    sway_for(&mut sway, &mut v, 0, 0.3, |v, t| v.vel = Vec3::NEG_Y * gee() * t);
    assert!(sway.sink < -0.02 && sway.over.length() < 0.02, "{sway:?}");
    sway_for(&mut sway, &mut v, 0, 0.05, |v, _| v.vel = Vec3::ZERO);
    assert!(sway.sink > 0.02 && sway.over.x < -0.02, "{sway:?}");
    // Settling back as it was.
    sway_for(&mut sway, &mut v, 0, 3.0, |_, _| {});
    assert!(sway.over.length() < 1e-3 && sway.sink.abs() < 1e-3, "{sway:?}");
    // The arthropod up a wall: its own down's the floor.
    let wall = Quat::from_rotation_z(FRAC_PI_2);
    let up = thrown(&mut Vehicle::new(Kind::Arthropod, Vec3::ZERO, wall), 0, 1.0, &|_, _| {});
    assert!(up.over.length() < 1e-4 && up.sink.abs() < 1e-4, "{up:?}");
}

#[test]
fn whoever_rides_in_it_is_thrown_about_in_their_seat() {
    let brake = |w: &mut World, e: Entity| {
        for n in 0..30 {
            w.get_mut::<Ride>(e).unwrap().v.vel = Vec3::NEG_Z * (20.0 - 0.8 * gee() * n as f32 / 60.0);
            frame(w, &[]);
        }
    };
    // The player at the wheel: forward, the view held steady; with the
    // setting, going with their head.
    let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    assert_eq!(w.resource::<Driving>().vehicle, Some(e));
    brake(&mut w, e);
    let (seat, sat) = (w.resource::<Player>().seat.unwrap(), w.get::<Ride>(e).unwrap().v.seat());
    assert!(seat.sway.x < -0.1 && seat.eye.distance(sat.eye) < 1e-4, "{:?}: eye at {}, not {}", seat.sway, seat.eye, sat.eye);
    w.resource_mut::<PlayerSettings>().view_sway = true;
    brake(&mut w, e);
    let (seat, sat) = (w.resource::<Player>().seat.unwrap(), w.get::<Ride>(e).unwrap().v.seat());
    assert!(seat.sway.x < -0.1 && seat.eye.z < sat.eye.z - 0.05, "{:?}: eye at {}, not {}", seat.sway, seat.eye, sat.eye);
    // A walker at the wheel: the same.
    let (mut w, e) = by_a_sedan(6.0, 6.0, Vec::new());
    let who = walker_by(&mut w, (-1.5, -0.3), e, true);
    for _ in 0..200 {
        frame(&mut w, &[]);
    }
    assert!(w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.who == who && c.boarding.is_none()));
    brake(&mut w, e);
    let seat = brain(&mut w, who).body.seat.unwrap();
    assert!(seat.sway.x < -0.1, "{:?}", seat.sway);
}

/// A walker standing at `at` (x, z: in the vehicle's frame) in `w`,
/// meaning to get into `e` if `mount`.
fn walker_by(w: &mut World, at: (f32, f32), e: Entity, mount: bool) -> Entity {
    let mut brain = crate::enemies::Brain::new(crate::enemies::Species::Walker, Vec3::new(at.0, HALF + RADIUS, at.1), 1.0, &mut Rng::new(2));
    brain.mount = mount.then_some(e);
    w.spawn((Creature::bare(brain), Transform::default())).id()
}

fn brain(w: &mut World, who: Entity) -> Mut<'_, crate::enemies::Brain> {
    w.get_mut::<Creature>(who).unwrap().map_unchanged(|c| &mut c.brain)
}

#[test]
fn creatures_get_in_by_the_door_drive_and_get_out_again() {
    // (The player well out of the way.)
    let (mut w, e) = by_a_sedan(6.0, 6.0, Vec::new());
    // Before its nose, near as it is: not got into.
    let ahead = walker_by(&mut w, (0.3, -3.2), e, true);
    frames(&mut w, &[], 5);
    assert!(w.get::<Ride>(e).unwrap().crew.is_empty() && brain(&mut w, ahead).vehicle.is_none());
    w.despawn(ahead);
    // By the driver's door: in through it, seated from the start, the
    // door opening; the vehicle asked nothing till it's sat down.
    let who = walker_by(&mut w, (-1.5, -0.3), e, true);
    frame(&mut w, &[]);
    assert!(w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.who == who && c.boarding.is_some()));
    let b = brain(&mut w, who);
    assert!(b.vehicle == Some(e) && b.mount.is_none() && b.body.seat.is_some_and(|s| s.sitting < 0.1), "{:?}", b.body.seat);
    brain(&mut w, who).drive = Some(Goal { at: Vec3::new(0.0, 0.0, -60.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) });
    let (mut opened, mut frames_in) = (0.0f32, 0);
    while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
        let ride = w.get::<Ride>(e).unwrap();
        opened = opened.max(ride.pieces.iter().filter(|p| p.role == Role::Door(-1.0)).map(|p| p.open).fold(0.0, f32::max));
        assert!(ride.controls.throttle == 0.0);
        frame(&mut w, &[]);
        frames_in += 1;
        assert!(frames_in < 200, "never in");
    }
    assert!(opened > 0.9 && frames_in > 40, "in after {frames_in} frames, the door {opened} rad open at most");
    // In: sat down, driving it off where it means to go, its lights on.
    let seat = w.get::<Ride>(e).unwrap().v.seat();
    let b = brain(&mut w, who);
    assert!(b.body.seat.is_some_and(|s| s.sitting == 1.0) && b.body.eye().distance(seat.eye) < 1e-3);
    frame(&mut w, &[]);
    let ride = w.get::<Ride>(e).unwrap();
    assert!(ride.driven && ride.controls.throttle > 0.0 && ride.lit(Lamp::Head(0)).iter().all(|l| *l), "{:?}", ride.controls);
    // Its engine heard from it.
    crate::sfx::SfxAssets::silent(&mut w);
    let engines = |w: &mut World| {
        bevy::ecs::system::RunSystemOnce::run_system_once(&mut *w, crate::sfx::engines).unwrap();
        w.query::<&crate::sfx::Engine>().iter(w).filter(|on| on.0 == e).count()
    };
    assert_eq!(engines(&mut w), 1);
    assert_eq!(engines(&mut w), 1);
    // Not to be got into by the player meanwhile.
    w.resource_mut::<Player>().pos = Vec3::new(1.5, HALF + RADIUS, -0.3);
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().vehicle.is_none() && w.resource::<Player>().seat.is_none());
    assert!(w.resource::<Driving>().note.as_ref().is_some_and(|(n, _)| n.starts_with("Someone")));
    // Out: stopped, by its door; out of it once that's done, standing by
    // it, no longer in it.
    brain(&mut w, who).alight = true;
    frame(&mut w, &[]);
    assert!(w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some_and(|b| b.out)));
    let mut frames_out = 0;
    while !w.get::<Ride>(e).unwrap().crew.is_empty() {
        frame(&mut w, &[]);
        frames_out += 1;
        assert!(frames_out < 200, "never out");
    }
    let v = w.get::<Ride>(e).unwrap().v.clone();
    let b = brain(&mut w, who);
    assert!(b.vehicle.is_none() && b.body.seat.is_none() && v.beside(b.body.pos) == Some(-1.0), "out at {}", b.body.pos);
    assert_eq!(engines(&mut w), 0);
    frame(&mut w, &[]);
    assert!(!w.get::<Ride>(e).unwrap().driven);
    // In again, and killed in it: left where it sat, the vehicle let go.
    brain(&mut w, who).mount = Some(e);
    frame(&mut w, &[]);
    assert!(brain(&mut w, who).vehicle == Some(e));
    brain(&mut w, who).wound(0, 1e6, Who::Player);
    frame(&mut w, &[]);
    let b = brain(&mut w, who);
    assert!(b.vehicle.is_none() && b.body.seat.is_some() && w.get::<Ride>(e).unwrap().crew.is_empty());
}

#[test]
fn e_gets_into_the_nearest_seat_or_the_drivers_unless_another_is_looked_at() {
    let v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    let all = [0, 1, 2, 3];
    // Stood by its left side, towards its back, looking straight at
    // one seat or another, or at none.
    let at = Vec3::new(-1.6, HALF + RADIUS, 1.2);
    let eye = at + Vec3::Y * EYE;
    let look = |k: usize| (eye, (v.seat_at(k).hips + Vec3::Y * AIM_SEAT_UP - eye).normalize());
    assert_eq!(choose_seat(&v, &all, at, Some(look(0)), SeatPick::Nearest), Some(2));
    assert_eq!(choose_seat(&v, &all, at, Some((eye, Vec3::X)), SeatPick::Aimed), Some(0));
    for k in all {
        assert_eq!(choose_seat(&v, &all, at, Some(look(k)), SeatPick::Aimed), Some(k), "looking at {k}");
    }
    // The driver's taken and nothing looked at: the nearest. None free:
    // none.
    assert_eq!(choose_seat(&v, &[1, 2, 3], at, Some((eye, Vec3::Y)), SeatPick::Aimed), Some(2));
    assert_eq!(choose_seat(&v, &[1, 3], at, Some(look(2)), SeatPick::Aimed), Some(3));
    assert_eq!(choose_seat(&v, &[], at, Some(look(2)), SeatPick::Aimed), None);
}

#[test]
fn passengers_go_in_by_their_own_doors_and_ride_along_without_driving() {
    // By the sedan's left side, towards its back, nearest the back seat.
    let (mut w, e) = by_a_sedan(-1.5, 1.4, Vec::new());
    w.resource_mut::<PlayerSettings>().seat_pick = SeatPick::Nearest;
    frame(&mut w, &[]);
    assert_eq!(w.resource::<Driving>().place, Some("back left"));
    // In by the back door on that side (not the front one).
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().seat == 2 && w.resource::<Driving>().boarding.is_some_and(|b| b.seat == 2 && b.side < 0.0));
    let doors = |w: &World| {
        let ride = w.get::<Ride>(e).unwrap();
        let mut doors: Vec<&Piece> = ride.pieces.iter().filter(|p| p.role == Role::Door(-1.0)).collect();
        doors.sort_by(|a, b| a.pivot.z.total_cmp(&b.pivot.z));
        (doors[0].open, doors[1].open)
    };
    let mut opened = (0.0f32, 0.0f32);
    while w.resource::<Driving>().boarding.is_some() {
        frame(&mut w, &[KeyCode::KeyW]);
        let (front, back) = doors(&w);
        opened = (opened.0.max(front), opened.1.max(back));
        assert!(w.get::<Ride>(e).unwrap().controls.throttle == 0.0);
    }
    assert!(opened.1 > 0.9 && opened.0 < 0.01, "the doors opened {opened:?}");
    // Sat there: no one's driving it, W or not; it lies still.
    let seat = w.get::<Ride>(e).unwrap().v.seat_at(2);
    assert!(w.resource::<Player>().eye().distance(seat.eye) < 1e-3);
    frames(&mut w, &[KeyCode::KeyW], 30);
    let ride = w.get::<Ride>(e).unwrap();
    assert!(ride.controls.throttle == 0.0 && !ride.driven && ride.player == Some(2) && ride.v.vel.length() < 0.1);
    assert!(!w.resource::<Driving>().running && w.resource::<Driving>().place == Some("back left"));
    // Out by the same door, to stand beside its back.
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().boarding.is_some_and(|b| b.out && b.seat == 2));
    until_done(&mut w, &[]);
    let (p, v) = (w.resource::<Player>().pos, w.get::<Ride>(e).unwrap().v.clone());
    assert!(w.resource::<Player>().seat.is_none() && v.beside(p) == Some(-1.0) && p.z > 1.0, "out at {p}");
    // From there, looking ahead, the other way of picking: the driver's.
    w.resource_mut::<PlayerSettings>().seat_pick = SeatPick::Aimed;
    frames(&mut w, &[], 2);
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().seat == 0 && w.resource::<Driving>().boarding.is_some_and(|b| b.seat == 0));
}

#[test]
fn the_player_changes_seats_with_an_ally_and_takes_one_looked_at() {
    // An ally driving the sedan, the player in beside it (the driver's
    // seat taken: the nearest, by the right front door).
    let (mut w, e) = by_a_sedan(1.5, -0.3, Vec::new());
    let ally = walker_by(&mut w, (-1.5, -0.3), e, true);
    brain(&mut w, ally).side = Side::Ally;
    frame(&mut w, &[]);
    while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
        frame(&mut w, &[]);
    }
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    frame(&mut w, &[]);
    let seats = |w: &World| (w.resource::<Driving>().seat, w.get::<Ride>(e).unwrap().player, w.get::<Ride>(e).unwrap().crew.iter().map(|c| c.seat).collect::<Vec<_>>());
    assert_eq!(seats(&w), (1, Some(1), vec![0]));
    assert!(w.resource::<Driving>().change);
    // U: into the driver's seat, the ally into the one left, riding along
    // from now on; the player drives.
    frame(&mut w, &[KeyCode::KeyU]);
    assert_eq!(seats(&w), (0, Some(0), vec![1]));
    assert!(brain(&mut w, ally).passenger && brain(&mut w, ally).vehicle == Some(e));
    let v = w.get::<Ride>(e).unwrap().v.clone();
    assert!(w.resource::<Player>().eye().distance(v.seat_at(0).eye) < 1e-3 && brain(&mut w, ally).body.eye().distance(v.seat_at(1).eye) < 1e-3);
    frame(&mut w, &[KeyCode::KeyW]);
    assert!(w.get::<Ride>(e).unwrap().controls.throttle > 0.0 && w.get::<Ride>(e).unwrap().driven);
    // U again (from the driver's seat: the next one along): back as they
    // were, the ally driving.
    frame(&mut w, &[KeyCode::KeyU]);
    assert_eq!(seats(&w), (1, Some(1), vec![0]));
    assert!(!brain(&mut w, ally).passenger);
    // An enemy's seat isn't changed to, nor one a creature's still getting
    // into.
    let (mut w, e) = by_a_sedan(6.0, 6.0, Vec::new());
    let enemy = walker_by(&mut w, (-1.5, -0.3), e, true);
    frame(&mut w, &[]);
    assert!(w.get::<Ride>(e).unwrap().allied_seats(&[(enemy, Side::Enemy)]).is_empty());
    assert!(w.get::<Ride>(e).unwrap().allied_seats(&[(enemy, Side::Ally)]).is_empty(), "still getting in");
    while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
        frame(&mut w, &[]);
    }
    assert_eq!(w.get::<Ride>(e).unwrap().allied_seats(&[(enemy, Side::Ally)]), [0]);
    // From beside it, looking straight at the seat an ally's in: E takes
    // it, the ally moving to the nearest free one (behind it); looking
    // elsewhere, the nearest free one as ever.
    for aimed in [true, false] {
        let (mut w, e) = by_a_sedan(6.0, 6.0, Vec::new());
        let ally = walker_by(&mut w, (-1.5, -0.3), e, true);
        brain(&mut w, ally).side = Side::Ally;
        frame(&mut w, &[]);
        while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
            frame(&mut w, &[]);
        }
        let v = w.get::<Ride>(e).unwrap().v.clone();
        {
            let mut p = w.resource_mut::<Player>();
            p.pos = Vec3::new(-1.5, HALF + RADIUS, -0.3);
            let to = (v.seat_at(0).hips + Vec3::Y * AIM_SEAT_UP - p.eye()).normalize();
            (p.yaw, p.pitch) = if aimed { ((-to.x).atan2(-to.z), to.y.asin()) } else { (0.0, 0.0) };
        }
        frame(&mut w, &[]);
        assert_eq!(w.resource::<Driving>().taking, aimed);
        frame(&mut w, &[KeyCode::KeyE]);
        let ride = w.get::<Ride>(e).unwrap();
        let crew: Vec<usize> = ride.crew.iter().map(|c| c.seat).collect();
        match aimed {
            true => assert!(w.resource::<Driving>().seat == 0 && crew == [2] && brain(&mut w, ally).passenger, "{crew:?}"),
            false => assert!(w.resource::<Driving>().seat == 2 && crew == [0], "in seat {}, {crew:?}", w.resource::<Driving>().seat),
        }
    }
}

#[test]
fn the_motorcycles_pillion_is_left_be_with_no_one_on_it_to_ride_behind() {
    // Behind it, nearer its pillion than its seat, no one on it: onto
    // its seat all the same (the pillion's not even offered).
    let (mut w, e) = by_a(Kind::Motorcycle, 0.6, 1.4, Vec::new());
    w.resource_mut::<PlayerSettings>().seat_pick = SeatPick::Nearest;
    assert_eq!(w.get::<Ride>(e).unwrap().open_seats().collect::<Vec<_>>(), [0]);
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().seat == 0 && w.resource::<Driving>().boarding.is_some_and(|b| b.seat == 0));
    // An ally on it: the pillion's offered, and got onto from there;
    // the rider waits for them.
    let (mut w, e) = by_a(Kind::Motorcycle, 0.6, 1.4, Vec::new());
    w.resource_mut::<PlayerSettings>().seat_pick = SeatPick::Nearest;
    let who = walker_by(&mut w, (-0.7, 0.0), e, true);
    brain(&mut w, who).side = Side::Ally;
    frame(&mut w, &[]);
    assert!(w.get::<Ride>(e).unwrap().driver().is_some_and(|c| c.who == who));
    assert_eq!(w.get::<Ride>(e).unwrap().open_seats().collect::<Vec<_>>(), [1]);
    brain(&mut w, who).drive = Some(Goal { at: Vec3::new(0.0, 0.0, -60.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) });
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().seat == 1 && w.resource::<Driving>().place == Some("pillion"));
    while w.resource::<Driving>().boarding.is_some() || w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
        assert!(w.get::<Ride>(e).unwrap().controls.throttle == 0.0);
        frame(&mut w, &[]);
    }
    let seat = w.get::<Ride>(e).unwrap().v.seat_at(1);
    assert!(w.resource::<Player>().eye().distance(seat.eye) < 1e-3);
    // Off it goes, with them on the back.
    frame(&mut w, &[]);
    assert!(w.get::<Ride>(e).unwrap().controls.throttle > 0.0);
}

#[test]
fn creatures_ride_along_in_a_free_seat_with_their_own_side_and_drivers_wait_for_them() {
    // The player driving the sedan: an ally meaning to ride along, by
    // its right side, gets into the seat there; an enemy, nowhere.
    let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    let ally = walker_by(&mut w, (1.5, -0.3), e, true);
    let enemy = walker_by(&mut w, (1.6, 1.4), e, true);
    {
        let mut b = brain(&mut w, ally);
        (b.side, b.passenger) = (Side::Ally, true);
    }
    brain(&mut w, enemy).passenger = true;
    frame(&mut w, &[]);
    let ride = w.get::<Ride>(e).unwrap();
    assert!(ride.crew.len() == 1 && ride.crew[0].who == ally && ride.crew[0].seat == 1, "{:?}", ride.crew.iter().map(|c| (c.who, c.seat)).collect::<Vec<_>>());
    assert!(brain(&mut w, ally).vehicle == Some(e) && brain(&mut w, ally).passenger && brain(&mut w, enemy).vehicle.is_none());
    // In by the front door on that side; sat there as it goes, the
    // player driving it.
    let mut opened = 0.0f32;
    while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
        let ride = w.get::<Ride>(e).unwrap();
        opened = opened.max(ride.pieces.iter().filter(|p| p.role == Role::Door(1.0)).map(|p| p.open).fold(0.0, f32::max));
        frame(&mut w, &[]);
    }
    let seat = w.get::<Ride>(e).unwrap().v.seat_at(1);
    assert!(opened > 0.9 && brain(&mut w, ally).body.eye().distance(seat.eye) < 1e-3);
    frame(&mut w, &[KeyCode::KeyW]);
    assert!(w.get::<Ride>(e).unwrap().controls.throttle > 0.0 && w.get::<Ride>(e).unwrap().driven);
    // Meaning to get out: once it's stopped, out by its door.
    brain(&mut w, ally).alight = true;
    frames(&mut w, &[], 60);
    let mut frames_out = 0;
    while !w.get::<Ride>(e).unwrap().crew.is_empty() {
        frame(&mut w, &[]);
        frames_out += 1;
        assert!(frames_out < 300, "never out");
    }
    let (at, v) = (brain(&mut w, ally).body.pos, w.get::<Ride>(e).unwrap().v.clone());
    assert!(brain(&mut w, ally).vehicle.is_none() && !brain(&mut w, ally).passenger && v.beside(at) == Some(1.0), "out at {at}");
    // A creature driving: it waits a while (from getting in) for one on
    // its way to ride along with it, then goes.
    let (mut w, e) = by_a_sedan(6.0, 6.0, Vec::new());
    let driver = walker_by(&mut w, (-1.5, -0.3), e, true);
    let rider = walker_by(&mut w, (-6.0, 4.0), e, true);
    brain(&mut w, rider).passenger = true;
    frame(&mut w, &[]);
    brain(&mut w, driver).drive = Some(Goal { at: Vec3::new(0.0, 0.0, -60.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) });
    let mut waited = 1;
    while w.get::<Ride>(e).unwrap().controls.throttle == 0.0 {
        frame(&mut w, &[]);
        waited += 1;
        assert!(waited < 600, "never went");
    }
    assert!(waited as f32 / 60.0 > WAIT.1 - 0.2, "went after {waited} frames");
    // (With no one coming, at once.)
    let (mut w, e) = by_a_sedan(6.0, 6.0, Vec::new());
    let driver = walker_by(&mut w, (-1.5, -0.3), e, true);
    frame(&mut w, &[]);
    brain(&mut w, driver).drive = Some(Goal { at: Vec3::new(0.0, 0.0, -60.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) });
    while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
        frame(&mut w, &[]);
    }
    frame(&mut w, &[]);
    assert!(w.get::<Ride>(e).unwrap().controls.throttle > 0.0);
}

#[test]
fn a_creature_in_the_arthropod_fires_its_guns_at_what_its_after_in_bursts() {
    let (mut w, e) = by_a(Kind::Arthropod, 6.0, 6.0, Vec::new());
    let who = walker_by(&mut w, (-2.0, 0.0), e, true);
    let mut frames_in = 0;
    while !(brain(&mut w, who).vehicle == Some(e) && w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_none())) {
        frame(&mut w, &[]);
        frames_in += 1;
        assert!(frames_in < 300, "never in");
    }
    // After someone 20 m ahead: its guns at them, by turns, in bursts.
    let target = Vec3::new(0.0, 1.5, -20.0);
    {
        let mut b = brain(&mut w, who);
        b.alert(Who::Player);
        b.focus = Some(target);
    }
    let mut shots = Vec::new();
    for k in 0..180 {
        frame(&mut w, &[]);
        let fired = std::mem::take(&mut w.resource_mut::<crate::enemies::Attacks>().0);
        shots.extend(fired.into_iter().map(|(by, side, attack)| (k, by, side, attack)));
    }
    let (pos, rot) = (w.get::<Ride>(e).unwrap().v.pos, w.get::<Ride>(e).unwrap().v.shown());
    for (_, by, side, attack) in &shots {
        let crate::enemies::Attack::Shot { from, dir, .. } = *attack else { panic!("{attack:?}") };
        let off = dir.angle_between(target - from);
        let turret = TURRETS.iter().map(|t| from.distance(pos + rot * *t)).fold(f32::INFINITY, f32::min);
        assert!(*by == who && *side == crate::enemies::Side::Enemy && off < 0.12 && turret < BARREL + 0.1, "off {off} rad, {turret} m from a turret");
    }
    // (Three seconds: one burst and some of the next; never two at once.)
    let firing = BURST.0 / CREW_GUNS.0;
    assert!(shots.len() as f32 > firing * 0.8 && (shots.len() as f32) < 3.0 / CREW_GUNS.0 * 0.8, "{} shots", shots.len());
    // Nothing to go after: they're quiet.
    brain(&mut w, who).calm();
    frames(&mut w, &[], 30);
    assert!(w.resource::<crate::enemies::Attacks>().0.is_empty());
}

#[test]
fn it_is_got_into_by_its_sides_only_with_room_at_the_door() {
    // In front of its nose, or behind its tail, near as it is: E does
    // nothing (and the hint says to go round).
    for (x, z) in [(0.3, -3.2), (-0.4, 3.2)] {
        let (mut w, _) = by_a_sedan(x, z, Vec::new());
        frame(&mut w, &[KeyCode::KeyE]);
        let d = w.resource::<Driving>();
        assert!(d.near == Some(Kind::Sedan) && !d.door && d.vehicle.is_none() && w.resource::<Player>().seat.is_none(), "at {x}, {z}");
    }
    // By either side: in, by that side's door.
    for (x, side) in [(-1.5, -1.0), (1.5, 1.0)] {
        let (mut w, _) = by_a_sedan(x, 1.2, Vec::new());
        frame(&mut w, &[]);
        assert!(w.resource::<Driving>().door);
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().boarding.is_some_and(|b| b.side == side) && w.resource::<Player>().seat.is_some());
        until_done(&mut w, &[]);
        assert!(w.resource::<Player>().seat.is_some_and(|s| s.sitting == 1.0));
    }
    // A wall where they'd stand to open the door (they're beside its
    // nose, this side of the wall): no room, said so; not in.
    let (mut w, _) = by_a_sedan(-1.4, -1.6, block(Vec3::new(-3.0, 0.0, -0.4), Vec3::new(-1.0, 3.0, 1.4)));
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Player>().seat.is_none() && w.resource::<Driving>().note.is_some());
    // Every kind, either side, on the level and lying on a slope (rolled
    // over towards one side), its own boxes solid in the world as any's
    // are that isn't being driven: room at its door, clear of it.
    for kind in Kind::ALL {
        for roll in [0.0f32, 0.2] {
            let slope = |x: f32, z: f32| Vec3::new(x, -roll.tan() * x, z);
            let (a, b, c, d) = (slope(-50.0, -50.0), slope(50.0, -50.0), slope(50.0, 50.0), slope(-50.0, 50.0));
            let mut rig = Rig::new(vec![[a, c, b], [a, d, c]]);
            let v = Vehicle::new(kind, Vec3::ZERO, Quat::from_rotation_z(-roll));
            rig.world.boxes_mut().extend(v.boxes());
            for side in [-1.0f32, 1.0] {
                let from = slope(side * (kind.doorway(0).by.0 + 0.5), -0.4) + Vec3::Y * (HALF + RADIUS);
                let spot = v.door_spot(&mut rig.world, side, from, 0);
                assert!(spot.is_some_and(|p| v.beside(p) == Some(side)), "{kind:?}, rolled {roll}, side {side}: {spot:?}");
                let spot = spot.unwrap();
                let (near, _) = v.boxes().map(|o| closest_segment_box(spot - Vec3::Y * HALF, spot + Vec3::Y * HALF, &o)).map(|(p, q)| (p.distance(q), 0)).fold((f32::MAX, 0), |m, d| if d.0 < m.0 { d } else { m });
                assert!(near > RADIUS - 0.03, "{kind:?}, rolled {roll}, side {side}: {near} m from it");
            }
            // (And out again by the driver's door, driven: rays go
            // through it then.)
            rig.world.skip = 0..rig.world.boxes().len();
            assert!(v.way_out(&mut rig.world, 0).is_some_and(|p| v.beside(p) == Some(-1.0)), "{kind:?}, rolled {roll}: out at {:?}", v.way_out(&mut rig.world, 0));
        }
    }
    // A thin wall between them and the door (room at it, the other
    // side): the same.
    let (mut w, _) = by_a_sedan(-2.35, 0.45, block(Vec3::new(-2.0, 0.0, -2.0), Vec3::new(-1.9, 3.0, 3.0)));
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().near == Some(Kind::Sedan) && w.resource::<Driving>().door);
    assert!(w.resource::<Player>().seat.is_none() && w.resource::<Driving>().note.is_some());
}

#[test]
fn getting_in_and_out_nothing_jumps() {
    // Standing to the sedan's left, facing it (it faces -z: so facing
    // +x, a quarter turn to its right), looking a little down, crouched
    // and with the glider open.
    let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
    w.resource_mut::<PlayerSettings>().glider = true;
    let facing = -PI / 2.0;
    {
        let mut p = w.resource_mut::<Player>();
        (p.yaw, p.heading, p.pitch) = (facing, facing, -0.4);
        p.crouch = player::CROUCH;
        p.pos.y -= player::CROUCH;
        p.glider = Some(player::Glider::new(facing));
        p.trail.push(Vec3::ZERO);
    }
    let (eye, feet) = (w.resource::<Player>().eye(), w.resource::<Player>().pos.y - (HALF - player::CROUCH + RADIUS));
    frame(&mut w, &[KeyCode::KeyE]);
    // The first frame: the glider's folded; the body's hips where they
    // were standing (its middle [`HIPS`] over them, that far over its
    // feet as ever), upright, still turned as it stood; the eye where
    // it was.
    let p = w.resource::<Player>();
    let seat = p.seat.expect("seated");
    assert!(p.glider.is_none(), "the glider's still open");
    assert!((seat.hips.y + HIPS - (feet + HALF + RADIUS)).abs() < 0.03, "hips at {}, feet at {feet}", seat.hips.y);
    assert!((seat.turned - facing).abs() < 0.05 && seat.rot.angle_between(Quat::IDENTITY) < 0.05, "turned {} rot {}", seat.turned, seat.rot);
    assert!(seat.eye.distance(eye) < 0.08, "the eye went from {eye} to {}", seat.eye);
    // On in: nothing moves far in a frame (the eye, the hips, the way
    // the body's turned, the view), and it's up out of the crouch soon.
    let mut last = (seat, p.yaw, p.pitch);
    for k in 0..100 {
        frame(&mut w, &[]);
        let p = w.resource::<Player>();
        let seat = p.seat.expect("seated");
        assert!(seat.eye.distance(last.0.eye) < 0.12 && seat.hips.distance(last.0.hips) < 0.1, "frame {k}: the eye {} m, the hips {} m", seat.eye.distance(last.0.eye), seat.hips.distance(last.0.hips));
        assert!((seat.turned - last.0.turned).abs() < 0.2 && wrap(p.yaw - last.1).abs() < 0.15 && (p.pitch - last.2).abs() < 0.05, "frame {k}: turned {} from {}", seat.turned, last.0.turned);
        last = (seat, p.yaw, p.pitch);
    }
    // Sat down: facing as the seat does, the view ahead and level (first
    // person), the crouch gone.
    let v = w.get::<Ride>(e).unwrap().v.clone();
    let p = w.resource::<Player>();
    assert!(w.resource::<Driving>().boarding.is_none() && last.0.turned == 0.0 && last.0.rot.angle_between(v.shown()) < 1e-4);
    assert!(wrap(p.yaw - v.yaw()).abs() < 1e-3 && p.pitch.abs() < 1e-3 && p.crouch == 0.0, "yaw {} pitch {} crouch {}", p.yaw, p.pitch, p.crouch);
    assert!((p.eye() - last.0.eye).length() < 1e-4);
    // Out, looking off to the side and up: the view's left as it is, all
    // the way out, and so's the trail.
    {
        let mut p = w.resource_mut::<Player>();
        (p.yaw, p.pitch) = (p.yaw + 1.0, 0.3);
    }
    let look = (w.resource::<Player>().yaw, 0.3);
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    let p = w.resource::<Player>();
    assert!(p.seat.is_none() && (p.yaw, p.pitch) == look && p.trail.len() == 1, "yaw {} pitch {} (was {look:?})", p.yaw, p.pitch);
    // In third person the view's left alone getting in, too; the body
    // ends up facing as the vehicle does, stepping out.
    let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
    {
        let mut p = w.resource_mut::<Player>();
        (p.third_person, p.yaw, p.heading, p.pitch) = (true, 2.0, facing, -0.4);
    }
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    let p = w.resource::<Player>();
    assert!(p.seat.is_some() && (p.yaw, p.pitch) == (2.0, -0.4));
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    let p = w.resource::<Player>();
    assert!(p.seat.is_none() && (p.yaw, p.pitch) == (2.0, -0.4) && wrap(p.heading - w.get::<Ride>(e).unwrap().v.yaw()).abs() < 1e-3);
}

#[test]
fn stood_beside_a_tilted_vehicle_the_body_and_the_view_are_upright() {
    // A sedan rolled 0.3 rad to its right: getting in, the body (and the
    // view with it) starts upright and leans over with it as it sits
    // down; getting out, it ends upright.
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::from_rotation_z(-0.3));
    v.vel = Vec3::ZERO;
    let stand = Vec3::new(-1.5, HALF + RADIUS, 0.2);
    for out in [false, true] {
        let mut b = Boarding::new(&v, 0, stand, stand + Vec3::Y * EYE, 0.4, None, out);
        let standing = if out { 1.0 } else { 0.0 };
        b.t = standing;
        let seat = b.seat(&v, v.seat(), 3.5);
        assert!((seat.rot * Vec3::Y).angle_between(Vec3::Y) < 1e-3 && seat.sitting < 1e-3, "out {out}: {}", seat.rot * Vec3::Y);
        assert!((seat.pivot - (stand + Vec3::Y * (EYE + PIVOT))).length() < 1e-3 && (seat.distance - 3.5).abs() < 1e-3);
        b.t = 1.0 - standing;
        let seat = b.seat(&v, v.seat(), 3.5);
        assert!(seat.rot.angle_between(v.shown()) < 1e-3 && seat.turned.abs() < 1e-4 && seat.pivot == v.seat().pivot && seat.distance == v.seat().distance);
    }
}

#[test]
fn stepping_onto_a_skateboard_the_head_turns_round_only_as_they_do() {
    // Stood beside it, facing it, the head's straight on the body; on
    // it, sideways, turned back round to look ahead along it.
    let v = Vehicle::new(Kind::Skateboard, Vec3::ZERO, Quat::IDENTITY);
    let stand = Vec3::new(0.7, HALF + RADIUS, 0.0);
    for out in [false, true] {
        let mut b = Boarding::new(&v, 0, stand, stand + Vec3::Y * EYE, FRAC_PI_2, None, out);
        b.t = if out { 1.0 } else { 0.0 };
        let seat = b.seat(&v, v.seat(), 3.5);
        assert!(seat.look.abs() < 1e-3, "out {out}: {}", seat.look);
        b.t = 1.0 - b.t;
        let seat = b.seat(&v, v.seat(), 3.5);
        assert!((seat.look - v.seat().look).abs() < 1e-3 && seat.look > 1.0, "out {out}: {}", seat.look);
    }
    // Getting off partway through a kickflip: from where they are, up
    // off it as they hop, not dropped back onto it at once.
    let mut v = v;
    v.flip = 0.5;
    let b = Boarding::new(&v, 0, stand, stand + Vec3::Y * EYE, FRAC_PI_2, None, true);
    let seat = b.seat(&v, v.seat(), 3.5);
    assert!(seat.hips.distance(v.seat().hips) < 1e-3 && seat.eye.distance(v.seat().eye) < 1e-3, "{} {}", seat.hips, v.seat().hips);
}

/// The triangles of `kind`'s model that a body getting in by `side`
/// mustn't go through, the door on that side for the seats in `row`
/// open by `open` (rad: the front one, or for those behind, the back
/// one): its bodywork (the paint: sides, pillars, roof, the doors), its
/// glass, its steering wheel, and what's over the cab (of the shell's
/// own layer, what's all above `over`: a roof's lining, a cage's bars;
/// not the seats, the floor and the dashboard, which whoever's in it
/// sits up against).
fn in_the_way(kind: Kind, side: f32, row: usize, open: f32, over: f32) -> Vec<[Vec3; 3]> {
    let parts = BUILDS[kind as usize]();
    let mut doors: Vec<f32> = parts.iter().filter(|p| p.role == Role::Door(side)).map(|p| p.pivot.z).collect();
    doors.sort_by(f32::total_cmp);
    let opened = doors.get(row).or(doors.first()).copied();
    let mut tris = Vec::new();
    for part in &parts {
        let turn = match part.role {
            Role::Door(s) if s == side && Some(part.pivot.z) == opened => Quat::from_axis_angle(Vec3::Y * side, open),
            _ => Quat::IDENTITY,
        };
        let placed = |t: [Vec3; 3]| t.map(|p| part.pivot + turn * (p - part.pivot));
        let layers: &[usize] = match part.role {
            Role::Shell(_) | Role::Door(_) | Role::Bonnet | Role::Boot | Role::Pane => &[BODY, PAINT, GLASS],
            Role::Steering | Role::Bars => &[BODY],
            _ => &[],
        };
        for &layer in layers {
            let inside = layer == BODY && matches!(part.role, Role::Shell(_));
            tris.extend(part.layers[layer].triangles().into_iter().filter(|t| !inside || t.iter().all(|p| p.y > over)).map(placed));
        }
    }
    tris
}

/// How far `p` is from the nearest of `tris`.
fn clear_of(tris: &[[Vec3; 3]], p: Vec3) -> f32 {
    tris.iter().map(|[a, b, c]| crate::collision::closest_point_triangle(p, *a, *b, *c).distance(p)).fold(f32::MAX, f32::min)
}

#[test]
fn the_way_in_and_out_goes_through_the_doorway() {
    use crate::models::{HEAD_ROUND, body_in};
    // (Each way's first fault, if any.)
    let mut wrong = Vec::new();
    for kind in Kind::ALL {
        let v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        let main = v.spec().boxes[0];
        // Into every seat, by its own doorway.
        for (k, place) in kind.seats().iter().enumerate() {
            let way = kind.doorway(place.row);
            let wide = way.door.unwrap_or(0.0);
            let over = place.eye.y - 0.05;
            // How it sits when it's in: the head as near what's over it
            // as it'll be (in the helicopter, a little through its low
            // dome).
            let sat = clear_of(&in_the_way(kind, 1.0, place.row, 0.0, over), body_in(&v.seat_at(k))[0]) - HEAD_ROUND;
            for side in [-1.0f32, 1.0] {
                let middle = |x: f32, z: f32| Vec3::new(side * x, HALF + RADIUS, z);
                // In from by the door, from up by its nose and from back
                // by its tail; out to where it's stood by.
                // Onto the motorcycle (or the skateboard) from behind its
                // tail or before its nose too, round that end to where
                // it's stood by.
                let mut ways = vec![
                    ("in", false, middle(way.by.0 + 0.15, way.by.1 - 0.5), None),
                    ("in from the nose", false, middle(way.by.0, main.at.z - main.half.z), None),
                    ("in from the tail", false, middle(way.by.0 + 0.3, main.at.z + main.half.z), None),
                    ("out", true, middle(way.by.0, way.by.1), None),
                ];
                if kind.doorway(0).door.is_none() {
                    let by = Some(middle(way.by.0, way.by.1));
                    ways.push(("round from behind its tail", false, middle(0.1, main.at.z + main.half.z + 0.7), by));
                    ways.push(("round from before its nose", false, middle(0.25, main.at.z - main.half.z - 0.9), by));
                }
                'ways: for (label, out, stand, door) in ways {
                    let label = format!("{kind:?} {}, side {side}, {label}", place.name);
                    assert_eq!(v.way_in(stand), Some(side), "{label}");
                    let mut b = Boarding::new(&v, k, stand, stand + Vec3::Y * EYE, v.yaw() + 0.4 * side, door, out);
                    // (The tank's further to go round, and up.)
                    let long = if kind.tracked() { 2.5 } else { 2.2 };
                    assert!(b.count >= 3 && b.total() < long, "{label}: {} moments, {} s", b.count, b.total());
                    let frames = (b.total() * 60.0).ceil() as usize;
                    let mut last: Option<Seat> = None;
                    // (The head's furthest into anything, and where.)
                    let mut worst: Option<(f32, f32, Vec3)> = None;
                    for f in 0..=frames {
                        b.t = f as f32 / frames as f32;
                        let seat = b.seat(&v, v.seat_at(k), 3.5);
                        let [head, hips] = body_in(&seat);
                        let tris = in_the_way(kind, side, place.row, b.door() * wide, over);
                        // The head through nothing (no further than it
                        // is sat), nor the hips; the view's own point
                        // well clear of everything.
                        let (head, hips, view) = (clear_of(&tris, head) - HEAD_ROUND, clear_of(&tris, hips) - 0.08, clear_of(&tris, seat.eye));
                        let through = b.t * 100.0;
                        if head < sat.min(0.0) - 0.02 && worst.is_none_or(|(w, ..)| -head > w) {
                            worst = Some((-head, through, seat.hips));
                        }
                        if hips < 0.0 || view < 0.08 {
                            wrong.push(format!("{label}, {through:.0}% through: hips {hips:.3} (at {}), view {view:.3}", seat.hips));
                        }
                        // Nothing jumps from one frame to the next.
                        if let Some(was) = last {
                            let moved = (seat.hips.distance(was.hips), seat.eye.distance(was.eye), (seat.turned - was.turned).abs());
                            if moved.0 > 0.13 || moved.1 > 0.13 || moved.2 > 0.3 {
                                wrong.push(format!("{label}, {through:.0}% through: moved {moved:?} in a frame"));
                            }
                        }
                        last = Some(seat);
                        if wrong.last().is_some_and(|w| w.starts_with(&label)) {
                            continue 'ways;
                        }
                    }
                    if let Some((into, through, hips)) = worst {
                        wrong.push(format!("{label}, {through:.0}% through: the head's {into:.3} m into something (hips at {hips})"));
                        continue 'ways;
                    }
                    // It starts and ends standing there, or sat.
                    let (first, end) = ({ b.t = 0.0; b.seat(&v, v.seat_at(k), 3.5) }, last.unwrap());
                    let (afoot, sat) = if out { (end, first) } else { (first, end) };
                    assert!((afoot.hips + Vec3::Y * HIPS).distance(stand) < 1e-4 && afoot.sitting == 0.0 && afoot.stoop == 0.0, "{label}: standing at {}", afoot.hips);
                    let there = v.seat_at(k);
                    assert!(sat.hips.distance(there.hips) < 1e-4 && sat.eye.distance(there.eye) < 1e-4 && sat.sitting == 1.0 && sat.stoop == 0.0 && sat.turned == place.turned, "{label}");
                }
            }
        }
        // Not beside it in front of its nose, behind its tail or on top
        // of it: a car isn't got into from there, the motorcycle (and
        // the skateboard) is.
        for at in [Vec3::new(0.3, 0.85, main.at.z - main.half.z - 0.8), Vec3::new(-0.3, 0.85, main.at.z + main.half.z + 0.8), Vec3::new(main.half.x * 0.4, 2.6, 0.0)] {
            assert_eq!(v.beside(at), None, "{kind:?}: beside it at {at}");
            assert_eq!(v.way_in(at).is_some(), kind.doorway(0).door.is_none(), "{kind:?}: in from {at}");
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_arthropod_is_got_into_folded_its_guns_in_hand_and_lets_itself_down_to_be_got_out_of() {
    let (mut w, e) = by_a(Kind::Arthropod, -1.6, 0.3, Vec::new());
    w.resource_mut::<PlayerSettings>().weapon = Weapon::Gun;
    let ride = |w: &World| w.get::<Ride>(e).unwrap().v.clone();
    let controls = |w: &World| w.get::<Ride>(e).unwrap().controls;
    // Got into folded, by its door: kept folded down meanwhile, the gun
    // put away (the hands are for its sticks).
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().boarding.is_some_and(|b| !b.out && b.side < 0.0));
    assert!(controls(&w).kneel && w.resource::<Player>().seat.is_some_and(|s| s.armed && s.framed));
    until_done(&mut w, &[]);
    assert!(w.resource::<PlayerSettings>().weapon == Weapon::Empty && w.resource::<Driving>().stowed == Some(Weapon::Gun));
    frame(&mut w, &[KeyCode::KeyW]);
    assert!(!controls(&w).kneel && controls(&w).throttle == 1.0);
    // Stood up: E lets it down on its belly first (its keys let go of
    // meanwhile), and once it's down, out by the door.
    w.get_mut::<Ride>(e).unwrap().v.fold = 1.0;
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().kneeling && w.resource::<Driving>().boarding.is_none() && w.resource::<Player>().seat.is_some());
    frame(&mut w, &[KeyCode::KeyW, KeyCode::KeyE]);
    assert!(controls(&w).kneel && controls(&w).throttle == 0.0 && w.resource::<Driving>().kneeling);
    w.get_mut::<Ride>(e).unwrap().v.fold = 0.0;
    frame(&mut w, &[]);
    assert!(!w.resource::<Driving>().kneeling && w.resource::<Driving>().boarding.is_some_and(|b| b.out));
    until_done(&mut w, &[]);
    frame(&mut w, &[]);
    let p = w.resource::<Player>();
    assert!(p.seat.is_none() && ride(&w).beside(p.pos) == Some(-1.0), "out at {}", p.pos);
    assert!(w.resource::<PlayerSettings>().weapon == Weapon::Gun && w.resource::<Driving>().stowed.is_none());
}

#[test]
fn the_arthropod_holds_the_view_in_its_frame_and_aims_and_fires_its_guns_where_it_looks() {
    let (mut w, e) = by_a(Kind::Arthropod, -1.6, 0.3, Vec::new());
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    // Up a wall (its nose straight up, its belly to the wall at its
    // back): the view, ahead and level in its frame, looks up the wall,
    // in third person as in first; and a little to its left, as far
    // round in its frame.
    let wall = Quat::from_rotation_x(PI / 2.0);
    for third in [false, true] {
        w.resource_mut::<Player>().third_person = third;
        {
            let mut ride = w.get_mut::<Ride>(e).unwrap();
            (ride.v.rot, ride.v.facing) = (wall, 0.7);
        }
        let mut p = w.resource_mut::<Player>();
        (p.yaw, p.pitch) = (0.7, 0.0);
        frame(&mut w, &[]);
        let p = w.resource::<Player>();
        assert!((p.look_rotation() * Vec3::NEG_Z).distance(Vec3::Y) < 1e-3, "third {third}: looking {}", p.look_rotation() * Vec3::NEG_Z);
        assert!((p.heading - 0.7).abs() < 1e-5 && w.get::<Ride>(e).unwrap().controls.turn.abs() < 1e-5);
        w.resource_mut::<Player>().yaw = 0.9;
        frame(&mut w, &[]);
        let p = w.resource::<Player>();
        let look = p.look_rotation() * Vec3::NEG_Z;
        assert!((look - Vec3::new(-0.2f32.sin(), 0.2f32.cos(), 0.0)).length() < 1e-3, "{look}");
        assert!((w.get::<Ride>(e).unwrap().controls.turn - 0.2).abs() < 1e-4);
    }
    // Back upright, its facing comes to its yaw, the view kept where it
    // looks.
    {
        let mut ride = w.get_mut::<Ride>(e).unwrap();
        (ride.v.rot, ride.v.facing) = (Quat::from_rotation_y(0.3), 1.0);
    }
    w.resource_mut::<Player>().third_person = false;
    frame(&mut w, &[]);
    let before = w.resource::<Player>().look_rotation() * Vec3::NEG_Z;
    frame(&mut w, &[]);
    let (v, p) = (w.get::<Ride>(e).unwrap().v.clone(), w.resource::<Player>());
    assert!((v.facing - 0.3).abs() < 1e-4 && (p.look_rotation() * Vec3::NEG_Z).distance(before) < 1e-4);
    // Looking down and to its right: its turrets come round to that
    // (together, as far as they go: at the ground where the view meets
    // it, from low on its front, a little down); holding the trigger,
    // they fire by turns, each with a flash.
    {
        let mut p = w.resource_mut::<Player>();
        (p.yaw, p.pitch) = (v.facing - 0.3, -0.25);
    }
    for _ in 0..30 {
        frame(&mut w, &[]);
    }
    let aim = w.get::<Ride>(e).unwrap().v.aim;
    assert!(aim.x < -0.3 && aim.y < -0.04 && aim.y > TRAVERSE.1, "{aim}");
    w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
    let mut fired = [0usize; 2];
    for _ in 0..30 {
        let was = w.get::<Ride>(e).unwrap().gun;
        frame(&mut w, &[]);
        let ride = w.get::<Ride>(e).unwrap();
        if ride.gun != was {
            fired[was] += 1;
            assert!(ride.flashes[was].1 > 0.0);
        }
    }
    assert!(fired[0] >= 2 && fired[1] >= 2 && fired[0].abs_diff(fired[1]) <= 1, "{fired:?}");
}

#[test]
fn the_arthropod_tilts_after_where_its_driver_looks_the_view_staying_where_it_looks() {
    let (mut w, e) = by_a(Kind::Arthropod, -1.6, 0.3, Vec::new());
    let controls = |w: &World| w.get::<Ride>(e).unwrap().controls;
    // Not while they get in.
    frame(&mut w, &[KeyCode::KeyE]);
    w.resource_mut::<Player>().pitch = 0.5;
    frame(&mut w, &[]);
    assert!(w.resource::<Driving>().boarding.is_some() && controls(&w).pitch == 0.0);
    until_done(&mut w, &[]);
    // In, looking up and to its left: it's asked to tilt after that.
    // Tilted so (about its middle), the view looks just where it did
    // untilted, in first person as in third (the camera over it as it
    // stands); the seat, and the eye in first person, tilted with it.
    let yaw = 0.3;
    let (level, tilted) = (Quat::from_rotation_y(yaw), Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.25));
    let want = Quat::from_euler(EulerRot::YXZ, yaw + 0.4, 0.5, 0.0) * Vec3::NEG_Z;
    let stood = w.get::<Ride>(e).unwrap().v.pos;
    for third in [false, true] {
        {
            let mut ride = w.get_mut::<Ride>(e).unwrap();
            (ride.v.pos, ride.v.rot, ride.v.facing, ride.v.pitch) = (stood, level, yaw, 0.0);
            let mut p = w.resource_mut::<Player>();
            (p.third_person, p.yaw, p.pitch) = (third, yaw + 0.4, 0.5);
        }
        frame(&mut w, &[]);
        let (before, look) = (w.resource::<Player>().seat.unwrap(), w.resource::<Player>().look_rotation() * Vec3::NEG_Z);
        assert!(controls(&w).pitch == 0.5 && look.distance(want) < 1e-4, "third {third}: looking {look}, not {want}");
        {
            let mut ride = w.get_mut::<Ride>(e).unwrap();
            let com = ride.v.spec().com;
            (ride.v.pos, ride.v.rot, ride.v.pitch) = (stood + level * com - tilted * com, tilted, 0.25);
        }
        frame(&mut w, &[]);
        let p = w.resource::<Player>();
        let (seat, look) = (p.seat.unwrap(), p.look_rotation() * Vec3::NEG_Z);
        assert!(look.distance(want) < 1e-4 && (p.yaw - yaw - 0.4).abs() < 1e-5, "third {third}: looking {look}, not {want}");
        assert!(seat.pivot.distance(before.pivot) < 1e-4 && seat.rot.angle_between(tilted) < 1e-4 && seat.tilt == 0.25, "third {third}: {seat:?}");
        assert!(third || seat.eye.distance(before.eye) > 0.1, "the eye at {}, as it was", seat.eye);
    }
}

/// `n` frames of `w`, the keys `held` each one.
fn frames(w: &mut World, held: &[KeyCode], n: usize) {
    for _ in 0..n {
        frame(w, held);
    }
}

#[test]
fn its_lamps_are_lit_as_it_is_driven() {
    use Lamp::*;
    let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
    // Every lamp of that kind is lit (or none is).
    let all = |w: &World, lamp: Lamp, on: bool| {
        let lit = w.get::<Ride>(e).unwrap().lit(lamp);
        !lit.is_empty() && lit.iter().all(|l| *l == on)
    };
    let beams = |w: &World| w.get::<Ride>(e).unwrap().lights.iter().map(|l| w.get::<SpotLight>(*l).unwrap().intensity > 0.0).collect::<Vec<_>>();
    let glow = |w: &World| w.get::<PointLight>(w.get::<Ride>(e).unwrap().glow.unwrap()).unwrap().intensity;
    let every = [Head(0), Head(1), Tail, Brake, Reverse, Turn(-1.0), Turn(1.0), Dash, Handbrake, Warning, Cabin];
    // Parked: all out.
    frame(&mut w, &[]);
    assert!(every.iter().all(|l| all(&w, *l, false)) && beams(&w) == [false, false] && glow(&w) == 0.0);
    // Getting in: the light in the roof comes on as the door opens.
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    assert!(all(&w, Cabin, true) && glow(&w) > 0.0);
    // Sat in it: its lights on (their beams with them), the dashboard
    // lit; no brake lamps, reversing lamps, indicators nor warnings.
    assert!([Head(0), Head(1), Tail, Dash].iter().all(|l| all(&w, *l, true)) && beams(&w) == [true, true]);
    assert!([Brake, Reverse, Turn(-1.0), Turn(1.0), Handbrake, Warning].iter().all(|l| all(&w, *l, false)));
    // The door shut, the light in the roof stays on a while, then goes out.
    frames(&mut w, &[], 30);
    assert!(all(&w, Cabin, true));
    frames(&mut w, &[], (CABIN_STAYS.0 * 60.0) as usize);
    assert!(all(&w, Cabin, false) && glow(&w) == 0.0);
    // Braking (S, in a gear ahead): the brake lamps, all three; let go, out.
    frames(&mut w, &[KeyCode::KeyS], 12);
    assert!(all(&w, Brake, true) && w.get::<Ride>(e).unwrap().lit(Brake).len() == 3 && all(&w, Reverse, false));
    frames(&mut w, &[], 30);
    assert!(all(&w, Brake, false));
    // Backing up: the reversing lamps, and S is the throttle (no brake lamps).
    w.get_mut::<Ride>(e).unwrap().v.gear = -1;
    frames(&mut w, &[KeyCode::KeyS], 12);
    assert!(all(&w, Reverse, true) && all(&w, Brake, false));
    w.get_mut::<Ride>(e).unwrap().v.gear = 1;
    // The handbrake held: its light on the dashboard.
    frames(&mut w, &[KeyCode::Space], 12);
    assert!(all(&w, Handbrake, true) && all(&w, Reverse, false));
    frames(&mut w, &[], 30);
    assert!(all(&w, Handbrake, false));
    // O switches the lights off, and on again: the dashboard stays lit.
    frame(&mut w, &[KeyCode::KeyO]);
    assert!([Head(0), Head(1), Tail].iter().all(|l| all(&w, *l, false)) && beams(&w) == [false, false] && all(&w, Dash, true));
    frame(&mut w, &[KeyCode::KeyO]);
    assert!([Head(0), Head(1), Tail].iter().all(|l| all(&w, *l, true)) && beams(&w) == [true, true]);
    // The steering held over: as the settings are at first, the
    // indicators don't flash by themselves.
    frames(&mut w, &[KeyCode::KeyA], 90);
    assert!(w.get::<Ride>(e).unwrap().signal == 0.0 && all(&w, Turn(-1.0), false) && all(&w, Turn(1.0), false));
    frames(&mut w, &[], (INDICATE_OFF * 60.0) as usize + 2);
    w.resource_mut::<PlayerSettings>().auto_indicators = true;
    // Set to: held over to the left, after a moment the left
    // indicators flash, all four together (front, back, side, and the
    // arrow on the dashboard); never the right ones.
    frames(&mut w, &[KeyCode::KeyA], 6);
    assert!(w.get::<Ride>(e).unwrap().signal == 0.0, "at a touch");
    let (mut on, mut off) = (0, 0);
    for _ in 0..90 {
        frame(&mut w, &[KeyCode::KeyA]);
        assert!(all(&w, Turn(1.0), false) && w.get::<Ride>(e).unwrap().lit(Turn(-1.0)).len() == 4);
        on += all(&w, Turn(-1.0), true) as usize;
        off += all(&w, Turn(-1.0), false) as usize;
    }
    assert!(on > 25 && off > 25 && on + off == 90, "lit {on} frames, unlit {off}");
    // Let go, they stop soon after; to the right, the right ones.
    frames(&mut w, &[], (INDICATE_OFF * 60.0) as usize + 2);
    assert!(w.get::<Ride>(e).unwrap().signal == 0.0 && all(&w, Turn(-1.0), false));
    frames(&mut w, &[KeyCode::KeyD], 30);
    assert!(w.get::<Ride>(e).unwrap().signal == 1.0 && all(&w, Turn(-1.0), false));
    // Worn, the engine's warning; a lamp that's broken stays dark.
    w.get_mut::<Ride>(e).unwrap().health = 0.5;
    let mut ride = w.get_mut::<Ride>(e).unwrap();
    let head = ride.pieces.iter().position(|p| p.role == Role::Lamp(Head(0))).unwrap();
    ride.pieces[head].dark = true;
    frame(&mut w, &[]);
    assert!(all(&w, Warning, true) && all(&w, Head(0), false) && all(&w, Head(1), true) && beams(&w) == [false, true]);
    // Out of it: all out again, but the light in the roof.
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    frame(&mut w, &[]);
    assert!(every.iter().filter(|l| **l != Cabin).all(|l| all(&w, *l, false)) && beams(&w) == [false, false]);
    assert!(all(&w, Cabin, true));
}

#[test]
fn its_bonnet_and_boot_are_opened_and_shut_from_its_ends() {
    let open = |w: &World, e: Entity, role: Role| w.get::<Ride>(e).unwrap().pieces.iter().find(|p| p.role == role).unwrap().open;
    // Stood behind its tail: E opens the boot, which stays open; no
    // one's got in.
    let (mut w, e) = by_a_sedan(0.3, 3.0, Vec::new());
    frame(&mut w, &[]);
    assert_eq!((w.resource::<Driving>().lid, w.resource::<Driving>().door), (Some(("boot", false)), false));
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().vehicle.is_none() && w.resource::<Player>().seat.is_none());
    assert!(w.resource::<Sfx>().asked(Sound::Door));
    frames(&mut w, &[], 60);
    assert!((open(&w, e, Role::Boot) - LID_OPEN).abs() < 1e-4 && open(&w, e, Role::Bonnet) == 0.0);
    assert_eq!(w.resource::<Driving>().lid, Some(("boot", true)));
    // Again: shut.
    frame(&mut w, &[KeyCode::KeyE]);
    frames(&mut w, &[], 60);
    assert!(open(&w, e, Role::Boot) == 0.0 && w.resource::<Driving>().lid == Some(("boot", false)));
    // Before its nose: the bonnet.
    w.resource_mut::<Player>().pos = Vec3::new(-0.2, HALF + RADIUS, -3.0);
    frame(&mut w, &[]);
    assert_eq!(w.resource::<Driving>().lid, Some(("bonnet", false)));
    frame(&mut w, &[KeyCode::KeyE]);
    frames(&mut w, &[], 60);
    assert!((open(&w, e, Role::Bonnet) - LID_OPEN).abs() < 1e-4 && open(&w, e, Role::Boot) == 0.0);
    // Its latch gone, it's not opened or shut by hand: it swings as it will.
    let mut ride = w.get_mut::<Ride>(e).unwrap();
    let bonnet = ride.pieces.iter().position(|p| p.role == Role::Bonnet).unwrap();
    ride.pieces[bonnet].loose = true;
    frame(&mut w, &[]);
    assert_eq!(w.resource::<Driving>().lid, None);
    // By its side there's no lid to open: E gets in. (The jeep's is a
    // tailgate; the motorcycle has none.)
    w.resource_mut::<Player>().pos = Vec3::new(-1.5, HALF + RADIUS, -0.3);
    frame(&mut w, &[]);
    assert!(w.resource::<Driving>().lid.is_none() && w.resource::<Driving>().door);
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().vehicle == Some(e));
    for (kind, lid) in [(Kind::Jeep, Some(("tailgate", false))), (Kind::Motorcycle, None)] {
        let (mut w, e) = by_a_sedan(0.3, 3.0, Vec::new());
        w.despawn(e);
        let v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        w.resource_mut::<Player>().pos.z = v.spec().boxes[0].half.z + 0.6;
        spawned(&mut w, v);
        frame(&mut w, &[]);
        assert_eq!((w.resource::<Driving>().near, w.resource::<Driving>().lid), (Some(kind), lid));
    }
}

#[test]
fn the_horn_is_heard_and_frightens_wildlife_in_earshot() {
    use crate::enemies::{Brain, Species};
    let (mut w, _) = by_a_sedan(-1.5, -0.3, Vec::new());
    let mut rng = Rng::new(3);
    let mut sheep = |w: &mut World, at: Vec3| w.spawn(Creature::bare(Brain::new(Species::Sheep, at, 1.0, &mut rng))).id();
    let (near, far) = (sheep(&mut w, Vec3::new(4.0, 0.5, -8.0)), sheep(&mut w, Vec3::new(4.0, 0.5, -8.0 - 2.0 * HORN)));
    // Not from outside it.
    frame(&mut w, &[KeyCode::KeyJ]);
    assert!(!w.resource::<Sfx>().asked(Sound::Horn));
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    frame(&mut w, &[KeyCode::KeyJ]);
    assert!(w.resource::<Sfx>().asked(Sound::Horn));
    assert!(w.get::<Creature>(near).unwrap().brain.afraid() && !w.get::<Creature>(far).unwrap().brain.afraid());
}

#[test]
fn the_clutch_goes_down_for_each_change_of_gear_with_the_left_foot_on_it() {
    for kind in [Kind::Sedan, Kind::Jeep] {
        let mut v = Vehicle::new(kind, Vec3::ZERO, Quat::IDENTITY);
        let s = v.spec();
        let left = |v: &Vehicle| v.seat().reach[2] + s.hips;
        let pad = |v: &Vehicle| v.on(Role::Pedal(2), s.pedal(2));
        let pulling = Controls { throttle: 1.0, ..default() };
        // In gear: up, the foot waiting over it.
        work(&mut v, pulling, 0.5);
        assert!(v.cab.clutch < 0.01 && pad(&v).distance(s.pedal(2)) < 1e-3 && left(&v).distance(pad(&v)) > 0.04, "{kind:?} {:?}", v.cab);
        // Changing: down, the foot on it.
        (v.gear, v.shifting) = (2, s.shift);
        work(&mut v, pulling, 0.2);
        assert!(v.cab.clutch > 0.9 && pad(&v).distance(s.pedal(2)) > 0.02 && left(&v).distance(pad(&v)) < 0.01, "{kind:?} {:?}", v.cab);
        // Changed (the stick in its place): up again.
        v.shifting = 0.0;
        work(&mut v, pulling, 0.6);
        assert!(v.cab.clutch < 0.01 && v.cab.knob.distance(GATE[1]) < 1e-3, "{kind:?} {:?}", v.cab);
    }
    // Their models have it, left of the brake; the helicopter's two only.
    for (kind, pedals) in [(Kind::Sedan, 3), (Kind::Jeep, 3), (Kind::Helicopter, 2), (Kind::Motorcycle, 0)] {
        let parts = BUILDS[kind as usize]();
        assert_eq!(parts.iter().filter(|p| matches!(p.role, Role::Pedal(_))).count(), pedals, "{kind:?}");
        if let Some(clutch) = parts.iter().find(|p| p.role == Role::Pedal(2)) {
            assert!(clutch.pivot.x < kind.spec().pedal_hinge(0).x - 0.1 && clutch.pivot == kind.spec().pedal_hinge(2));
        }
    }
}

#[test]
fn the_sedan_has_its_lamps_its_mirrors_on_its_doors_and_its_arches_clear_of_its_tyres() {
    use Lamp::*;
    let parts = sedan();
    let count = |lamp: Lamp| parts.iter().filter(|p| p.role == Role::Lamp(lamp)).count();
    // Headlamps; tail lamps (and their light on the dashboard); brake
    // lamps (and the high one); reversing lamps; each side's indicators
    // (front, back, on the wing, and the arrow on the dashboard).
    assert_eq!([count(Head(0)), count(Head(1)), count(Tail), count(Brake), count(Reverse), count(Turn(-1.0)), count(Turn(1.0))], [1, 1, 3, 3, 2, 4, 4]);
    assert_eq!([count(Dash), count(Handbrake), count(Warning), count(Cabin)], [1; 4]);
    let reach = |part: &Part, layer: usize| part.layers[layer].bounds().map_or(Vec3::ZERO, |(c, h)| c.abs() + h);
    for part in &parts {
        match part.role {
            // A lamp's all lamp (nothing of it stays as it is when it's lit);
            // the dashboard's lights are the small ones.
            Role::Lamp(lamp) => {
                assert!(part.layers[BODY].is_empty() && part.layers[PAINT].is_empty() && !part.layers[LAMPS].is_empty(), "{lamp:?}");
                let small = part.layers[LAMPS].bounds().unwrap().1.max_element() <= SPECK;
                assert_eq!(small, matches!(lamp, Handbrake | Warning) || (small && matches!(lamp, Tail | Turn(_))), "{lamp:?}");
            }
            // The mirrors are on the front doors (and go with them), out
            // beyond the car's sides; nothing of the shell's that far out.
            Role::Door(side) => assert_eq!(reach(part, BODY).x > 1.05, part.pivot.z == SEDAN_DOORS[0].0, "door {side} at {}", part.pivot.z),
            Role::Shell(zone) => assert!(reach(part, BODY).x < 0.95 && reach(part, PAINT).x < 0.91, "zone {zone}"),
            _ => {}
        }
    }
    assert_eq!(parts.iter().filter(|p| p.role == Role::Aerial).count(), 1);
    // The wings come down over the wheels, and none of the paintwork's
    // inside the arches: clear of the tyres all round.
    let s = &SEDAN;
    assert!(ARCH > s.wheel.0 + 0.03 && ARCH < s.wheel.0 + 0.08);
    let paint: Vec<Vec3> = parts.iter().filter(|p| matches!(p.role, Role::Shell(_))).flat_map(|p| p.layers[PAINT].triangles()).flatten().collect();
    for &(x, z) in s.wheels {
        let hub = Vec2::new(z, s.wheel.0);
        let by = |p: &&Vec3| (p.x - x).abs() < 0.15 && p.y < 0.75;
        let nearest = paint.iter().filter(by).map(|p| Vec2::new(p.z, p.y).distance(hub)).fold(f32::MAX, f32::min);
        // (The arch is so many straight pieces: a hair inside the round.)
        assert!(nearest > ARCH - 0.003 && nearest < ARCH + 1e-3, "wheel at {x}, {z}: paint {nearest} from its hub");
        let low = paint.iter().filter(by).filter(|p| (p.z - z).abs() > ARCH).map(|p| p.y).fold(f32::MAX, f32::min);
        assert!(low < s.wheel.0, "wheel at {x}, {z}: the wing comes down to {low}");
    }
    // The steering column runs along the wheel's own axis.
    let v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    let (hub, _) = v.wheel_turn().unwrap();
    let axis = Quat::from_rotation_x(WHEEL_TILT) * Vec3::Y;
    let shell: Vec<Vec3> = parts.iter().filter(|p| p.role == Role::Shell(1)).flat_map(|p| p.layers[BODY].triangles()).flatten().collect();
    // (Its far end is there, down in the knee panel under the dials.)
    let end = hub - axis * 0.61;
    assert!(shell.iter().any(|p| p.distance(end) < 0.03) && end.z < -0.74 && end.y < 0.9, "{end}");
    // The dials sit on the binnacle's face, clear of each other.
    let dials = DIALS[Kind::Sedan as usize];
    for (k, (at, r, _)) in dials.iter().enumerate() {
        assert!(at.z == -0.6 && at.y + r * 1.18 < 1.115 && at.y - r * 1.18 > 0.935, "dial {k}");
        assert!(dials.iter().skip(k + 1).all(|(o, q, _)| o.distance(*at) > (r + q) * 1.18));
    }
}

#[test]
fn the_jeep_has_its_lamps_its_spare_on_its_tailgate_and_its_tyres_clear_of_it() {
    use Lamp::*;
    let parts = jeep();
    let count = |lamp: Lamp| parts.iter().filter(|p| p.role == Role::Lamp(lamp)).count();
    // Headlamps; tail lamps (and their light on the dashboard); brake
    // and reversing lamps; each side's indicators (front, back, on the
    // wing, and the arrow on the dashboard); no light in its open top.
    assert_eq!([count(Head(0)), count(Head(1)), count(Tail), count(Brake), count(Reverse), count(Turn(-1.0)), count(Turn(1.0))], [1, 1, 3, 2, 2, 4, 4]);
    assert_eq!([count(Dash), count(Handbrake), count(Warning), count(Cabin)], [1, 1, 1, 0]);
    for p in parts.iter().filter(|p| matches!(p.role, Role::Lamp(_))) {
        assert!(p.layers[BODY].is_empty() && p.layers[PAINT].is_empty() && !p.layers[LAMPS].is_empty(), "{:?}", p.role);
    }
    // Parked, nothing of either car glows: all that's lit is its lamps'.
    for (kind, parts) in [(Kind::Sedan, sedan()), (Kind::Jeep, jeep())] {
        assert!(parts.iter().filter(|p| !matches!(p.role, Role::Lamp(_))).all(|p| p.layers[LAMPS].is_empty()), "{kind:?}");
    }
    // Nothing of it in the way of a tyre (the axles' ends and knuckles,
    // in the wheel's middle, aside).
    let s = &JEEP;
    let shell: Vec<Vec3> = parts.iter().filter(|p| p.role != Role::Boot).flat_map(|p| p.layers.iter().flat_map(|l| l.triangles())).flatten().collect();
    for &(x, z) in s.wheels {
        for p in &shell {
            let round = Vec2::new(p.z - z, p.y - s.wheel.0).length();
            let beside = (p.x - x).abs() < s.wheel.1 * 0.5 + 0.02;
            assert!(!beside || round < s.wheel.0 * 0.56 || round > s.wheel.0 + 0.02, "wheel at {x}, {z}: {p} is {round} from its hub");
        }
    }
    assert!(JEEP_ARCH > s.wheel.0 + 0.05);
    // The steering column runs along the wheel's own axis, into the
    // dashboard; the dials are on its face, clear of each other.
    let v = Vehicle::new(Kind::Jeep, Vec3::ZERO, Quat::IDENTITY);
    let (hub, _) = v.wheel_turn().unwrap();
    let end = hub - Quat::from_rotation_x(WHEEL_TILT) * Vec3::Y * 0.5;
    assert!(end.z < -0.58 && (1.08..1.32).contains(&end.y), "{end}");
    let dials = DIALS[Kind::Jeep as usize];
    for (k, (at, r, _)) in dials.iter().enumerate() {
        assert!(at.z == -0.58 && at.y + r * 1.18 < 1.32 && at.y - r * 1.18 > 1.08, "dial {k}");
        assert!(dials.iter().skip(k + 1).all(|(o, q, _)| o.distance(*at) > (r + q) * 1.18));
    }
    // The windscreen leans back, its top behind its foot.
    let glass = parts.iter().find(|p| p.role == Role::Pane).unwrap().layers[GLASS].triangles();
    let (low, high) = glass.iter().flatten().fold((Vec3::splat(9.0), Vec3::splat(-9.0)), |(l, h), p| (if p.y < l.y { *p } else { l }, if p.y > h.y { *p } else { h }));
    assert!(high.z > low.z + 0.05, "foot {low}, top {high}");
    // The spare's on the tailgate, which swings out round its left
    // edge (not down, which would put the spare through the bumper).
    let gate = parts.iter().find(|p| p.role == Role::Boot).unwrap();
    let (middle, half) = gate.layers[BODY].bounds().unwrap();
    assert!(middle.z + half.z > 2.4 && half.y > 0.4, "{middle} {half}");
    let (axis, _) = hinge(Role::Boot, middle - gate.pivot).unwrap();
    assert!(axis.y.abs() > 0.99 && gate.pivot.x < -0.7);
    let swung = gate.pivot + Quat::from_axis_angle(axis, GATE_OPEN) * (Vec3::new(0.7, 1.0, 2.05) - gate.pivot);
    assert!(swung.z > 2.5, "the gate's free edge swings to {swung}");
}

#[test]
fn the_aerial_whips_back_as_it_pulls_away_and_stands_again() {
    let (mut w, e) = by_a_sedan(-4.0, 6.0, Vec::new());
    let bent = |w: &World| w.get::<Ride>(e).unwrap().pieces.iter().find(|p| p.role == Role::Aerial).unwrap().open;
    frames(&mut w, &[], 10);
    assert!(bent(&w).abs() < 1e-3, "{}", bent(&w));
    // Speeding up ahead at 12 m/s² for a third of a second: bent back.
    let mut most = 0.0f32;
    for k in 1..=20 {
        w.get_mut::<Ride>(e).unwrap().v.vel = Vec3::NEG_Z * (0.2 * k as f32);
        frame(&mut w, &[]);
        most = most.max(bent(&w));
    }
    assert!(most > 0.1 && most < WHIP_MOST, "{most}");
    // Going steadily, it settles (leaning a little in the wind).
    frames(&mut w, &[], 240);
    assert!(bent(&w).abs() < 0.02, "{}", bent(&w));
    // Slowing hard: forward.
    let mut least = 0.0f32;
    for k in (0..20).rev() {
        w.get_mut::<Ride>(e).unwrap().v.vel = Vec3::NEG_Z * (0.2 * k as f32);
        frame(&mut w, &[]);
        least = least.min(bent(&w));
    }
    assert!(least < -0.1, "{least}");
}

#[test]
fn getting_out_ends_where_theres_room_by_then() {
    // A wall 3 m to the left: room to get out on the left at first; then,
    // rolled over to it as they get out, not into it but out the other
    // side.
    let (mut w, e) = by_a_sedan(-1.5, -0.3, block(Vec3::new(-4.0, 0.0, -5.0), Vec3::new(-3.0, 3.0, 5.0)));
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    assert!(w.resource::<Driving>().boarding.is_none() && w.resource::<Player>().seat.is_some());
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().boarding.is_some_and(|b| b.out && b.side < 0.0));
    w.get_mut::<Ride>(e).unwrap().v.pos.x = -1.6;
    until_done(&mut w, &[]);
    let p = w.resource::<Player>();
    assert!(p.seat.is_none() && p.pos.x > -3.0 + RADIUS && p.pos.x > -1.6, "out at {}", p.pos);
    // With no room anywhere by then, still in it.
    let (mut w, e) = by_a_sedan(-1.5, -0.3, Vec::new());
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    frame(&mut w, &[KeyCode::KeyE]);
    let shut = [block(Vec3::new(-4.0, 0.0, -9.0), Vec3::new(-1.0, 3.0, 9.0)), block(Vec3::new(1.0, 0.0, -9.0), Vec3::new(4.0, 3.0, 9.0))].concat();
    let shut = [shut, block(Vec3::new(-4.0, 0.0, -9.0), Vec3::new(4.0, 3.0, -2.4)), block(Vec3::new(-4.0, 0.0, 2.4), Vec3::new(4.0, 3.0, 9.0))].concat();
    let shut = [shut, block(Vec3::new(-4.0, 1.9, -9.0), Vec3::new(4.0, 2.2, 9.0))].concat();
    w.insert_resource(floor(shut).world);
    let _ = e;
    until_done(&mut w, &[]);
    assert!(w.resource::<Player>().seat.is_some() && w.resource::<Driving>().note.is_some());
}

#[test]
fn on_a_slope_the_door_is_stood_by_on_the_ground_as_it_is_there() {
    // Ground rising to its left (0.15 m a metre), the sedan lying on it.
    let slope = |x: f32, z: f32| Vec3::new(x, -0.15 * x, z);
    let (a, b, c, d) = (slope(-50.0, -50.0), slope(50.0, -50.0), slope(50.0, 50.0), slope(-50.0, 50.0));
    let mut rig = Rig::new(vec![[a, c, b], [a, d, c]]);
    let v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::from_rotation_z(-(0.15f32).atan()));
    let standing = |at: Vec3| at.y - slope(at.x, at.z).y - (HALF + RADIUS);
    for side in [-1.0f32, 1.0] {
        // Room at either door, stood on the ground there: up the slope
        // and down it (not level with the vehicle's middle, in the
        // ground or over it).
        let from = slope(side * 1.9, -1.2) + Vec3::Y * (HALF + RADIUS);
        let spot = v.door_spot(&mut rig.world, side, from, 0).expect("room at the door");
        assert!(v.beside(spot) == Some(side) && (0.0..0.1).contains(&standing(spot)), "side {side}: {spot}, {} m over standing there", standing(spot));
        // The way in stands them there (not floating, nor sunk in).
        let mut b = Boarding::new(&v, 0, from, from + Vec3::Y * EYE, 0.0, Some(spot), false);
        b.t = b.keys[1].time / b.total();
        let by = b.seat(&v, v.seat(), 3.5);
        assert!((by.hips + Vec3::Y * HIPS).distance(spot) < 1e-3 && by.sitting == 0.0, "side {side}: hips {} by the door at {spot}", by.hips);
    }
    // Out by the driver's door likewise, though the ground's higher there.
    let out = v.way_out(&mut rig.world, 0).expect("room");
    assert!(v.beside(out) == Some(-1.0) && (0.0..0.1).contains(&standing(out)), "out at {out}");
    // Past a drop too far to step down, it's level with the vehicle.
    let ledge = block(Vec3::new(-1.2, -3.0, -4.0), Vec3::new(50.0, 0.0, 4.0));
    let mut rig = Rig::new(ledge);
    let v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    assert!((v.stand_by(&mut rig.world, -1.42, 0.45).y - (HALF + RADIUS + 0.05)).abs() < 1e-4);
    assert!((v.stand_by(&mut rig.world, 1.42, 0.45).y - (HALF + RADIUS + 0.05)).abs() < 1e-4);
}

#[test]
fn the_motorcycle_rider_swings_a_leg_over() {
    let mut v = Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY);
    v.steer = 0.0;
    let stand = Vec3::new(-1.0, HALF + RADIUS, 0.2);
    let mut b = Boarding::new(&v, 0, stand, stand + Vec3::Y * EYE, 0.0, None, false);
    let seat = v.seat();
    // Over the seat on the way: the hips well above where they end up.
    let highest = (0..=100).map(|k| { b.t = k as f32 / 100.0; b.seat(&v, seat, 3.5).hips.y }).fold(f32::MIN, f32::max);
    assert!(highest > seat.hips.y + 0.2, "{highest} over a seat at {}", seat.hips.y);
    b.t = 1.0;
    assert!(b.seat(&v, seat, 3.5).hips.distance(seat.hips) < 1e-5 && b.door() < 1e-5);
}

#[test]
fn the_motorcycle_is_got_onto_from_anywhere_near_it() {
    // From behind its tail or before its nose: E (the hint says so),
    // round that end to the nearer side, and a leg over.
    for (x, z, side) in [(0.2f32, 2.2f32, 1.0f32), (-0.3, -2.3, -1.0)] {
        let (mut w, _) = by_a(Kind::Motorcycle, x, z, Vec::new());
        frame(&mut w, &[]);
        assert!(w.resource::<Driving>().door, "at {x}, {z}");
        frame(&mut w, &[KeyCode::KeyE]);
        assert!(w.resource::<Driving>().boarding.is_some_and(|b| b.side == side && b.count == 5), "at {x}, {z}");
        until_done(&mut w, &[]);
        assert!(w.resource::<Player>().seat.is_some_and(|s| s.sitting == 1.0), "at {x}, {z}");
    }
    // A wall along the nearer side: round to the other. Walled in on
    // both: no room beside it, said so; not on.
    let wall = |side: f32| block(Vec3::new(side * 0.3, 0.0, -1.5), Vec3::new(side * 0.6, 3.0, 1.5));
    let (mut w, _) = by_a(Kind::Motorcycle, 0.2, 2.2, wall(1.0));
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().boarding.is_some_and(|b| b.side == -1.0));
    let (mut w, _) = by_a(Kind::Motorcycle, 0.2, 2.2, [wall(1.0), wall(-1.0)].concat());
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Player>().seat.is_none() && w.resource::<Driving>().note.as_ref().is_some_and(|(n, _)| n == "No room beside it"));
    // Stood on a crate beside it as high as its seat: straight down
    // onto it.
    let (mut w, _) = by_a(Kind::Motorcycle, 0.9, 0.2, block(Vec3::new(0.55, 0.0, -0.5), Vec3::new(1.5, 1.0, 0.9)));
    w.resource_mut::<Player>().pos.y = 1.0 + HALF + RADIUS;
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().boarding.is_some_and(|b| b.count == 2));
    until_done(&mut w, &[]);
    assert!(w.resource::<Player>().seat.is_some_and(|s| s.sitting == 1.0));
}

#[test]
fn the_motorcycle_leans_on_its_stand_parked_and_its_levers_fork_and_swingarm_go_as_it_is_ridden() {
    use Lamp::*;
    let (mut w, e) = by_a(Kind::Motorcycle, -1.2, 0.2, Vec::new());
    w.get_mut::<Ride>(e).unwrap().v.grounded = true;
    let piece = |w: &World, role: Role| {
        let ride = w.get::<Ride>(e).unwrap();
        let p = ride.pieces.iter().find(|p| p.role == role).unwrap();
        *w.get::<Transform>(p.entity).unwrap()
    };
    // Parked: over on its stand, its foot on the ground; the dials dark.
    frames(&mut w, &[], 40);
    let v = w.get::<Ride>(e).unwrap().v.clone();
    assert!(v.stand == 1.0 && (v.shown() * STAND.1).y.abs() < 0.002, "{}", v.stand);
    assert!(piece(&w, Role::Stand).rotation.angle_between(Quat::IDENTITY) < 1e-4);
    assert_eq!(w.get::<Ride>(e).unwrap().lit(Dash), [false]);
    // Getting on, it stays on its stand; on, it's lifted off it, the
    // stand folded up clear of the ground; the dials lit.
    frame(&mut w, &[KeyCode::KeyE]);
    frames(&mut w, &[], 20);
    assert_eq!(w.get::<Ride>(e).unwrap().v.stand, 1.0);
    until_done(&mut w, &[]);
    frames(&mut w, &[], 40);
    let v = w.get::<Ride>(e).unwrap().v.clone();
    assert!(v.stand == 0.0 && v.shown().angle_between(v.rot) < 1e-5);
    let (pivot, foot) = STAND;
    assert!(v.on(Role::Stand, foot).y > 0.25 && piece(&w, Role::Stand).rotation.angle_between(Quat::IDENTITY) > 1.0);
    assert_eq!(w.get::<Ride>(e).unwrap().lit(Dash), [true]);
    assert!(v.on(Role::Stand, pivot).distance(pivot) < 1e-5);
    // The back brake (Space) lights the brake lamp.
    frames(&mut w, &[KeyCode::Space], 12);
    assert_eq!(w.get::<Ride>(e).unwrap().lit(Brake), [true]);
    frames(&mut w, &[], 30);
    assert_eq!(w.get::<Ride>(e).unwrap().lit(Brake), [false]);
    // The front brake squeezes its lever back towards the right grip,
    // the clutch its own towards the left; each the other one not.
    let mut v = Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY);
    let tips = [Vec3::new(0.335, 1.155, -0.462), Vec3::new(-0.335, 1.155, -0.462)];
    let back = |v: &Vehicle, k: usize| v.on(Role::Lever(k), tips[k]).z - tips[k].z;
    v.cab.pedals[0] = 1.0;
    assert!(back(&v, 0) > 0.03 && back(&v, 1).abs() < 1e-5);
    (v.cab.pedals[0], v.cab.clutch) = (0.0, 1.0);
    assert!(back(&v, 1) > 0.03 && back(&v, 0).abs() < 1e-5);
    // Steered, the levers go round with the bars.
    v.steer = 1.0;
    let (_, bars) = v.control(Role::Bars).unwrap();
    assert!(v.on(Role::Lever(0), LEVERS[0]).distance(HEAD + bars * (LEVERS[0] - HEAD)) < 1e-5);
    // The fork's sliders ride up and down with the front wheel, along
    // the fork; the swingarm's end with the back one. No further than
    // they go.
    let rear = Vec3::new(0.0, MOTORCYCLE.wheel.0, MOTORCYCLE.wheels[1].1);
    for (travel, shown) in [(0.05f32, 0.05f32), (-0.08, -0.08), (0.3, SPRUNG.1), (-REACH_DOWN, -SPRUNG.0)] {
        v.travel = [travel; WHEELS];
        assert!((v.hub(0).y - AXLE.y - shown).abs() < 1e-5 && (v.hub(1).y - rear.y - shown).abs() < 1e-5, "{travel}");
        assert!((v.hub(0) - AXLE).cross(HEAD - AXLE).length() < 1e-5);
        assert!(v.on(Role::Fork, AXLE).distance(v.hub(0)) < 1e-4 && v.on(Role::Swingarm, rear).distance(v.hub(1)) < 1e-4, "{travel}");
    }
    // As shown: the wheel and the fork where they are.
    w.get_mut::<Ride>(e).unwrap().v.travel = [0.06; WHEELS];
    frame(&mut w, &[]);
    let ride = w.get::<Ride>(e).unwrap();
    let hub = ride.v.hub(0);
    assert!(w.get::<Transform>(ride.wheels[0]).unwrap().translation.distance(hub) < 1e-4);
    assert!(piece(&w, Role::Fork).translation.distance(HEAD + hub - AXLE) < 1e-4);
}

#[test]
fn the_motorcycle_has_its_lamps_its_dials_on_its_bars_and_nothing_in_its_tyres_way() {
    use Lamp::*;
    let parts = motorcycle();
    let count = |lamp: Lamp| parts.iter().filter(|p| p.role == Role::Lamp(lamp)).count();
    // A headlamp; the tail lamp, the plate's and the lights' tell-tale;
    // a brake lamp; each side's indicators (front, back and the arrow
    // by the dials); the dials and the engine's warning.
    let lamps = [Head(0), Tail, Brake, Reverse, Turn(-1.0), Turn(1.0), Dash, Handbrake, Warning, Cabin];
    assert_eq!(lamps.map(count), [1, 3, 1, 0, 3, 3, 1, 0, 1, 0]);
    for p in &parts {
        let lamp = matches!(p.role, Role::Lamp(_));
        assert!(!lamp || (p.layers[BODY].is_empty() && p.layers[PAINT].is_empty()), "{:?}", p.role);
        assert_eq!(lamp, !p.layers[LAMPS].is_empty(), "{:?}", p.role);
    }
    // Unlit, all but the tell-tales and the plate's lamp show their lenses
    // (they're no specks).
    let big = |p: &&Part| p.layers[LAMPS].bounds().is_some_and(|(_, half)| half.max_element() > SPECK);
    assert_eq!(parts.iter().filter(|p| matches!(p.role, Role::Lamp(_))).filter(big).count(), 8);
    // The lamps in front (the headlamp, the indicators, the dials and
    // their tell-tales) turn with the bars; those behind stay.
    let mut v = Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY);
    v.steer = 1.0;
    let (_, bars) = v.control(Role::Bars).unwrap();
    for p in parts.iter().filter(|p| matches!(p.role, Role::Lamp(_))) {
        let (middle, _) = p.layers[LAMPS].bounds().unwrap();
        let turned = v.placed(p.role, p.pivot).map(|(_, turn)| turn);
        assert_eq!(turned, (middle.z < 0.0).then_some(bars), "{:?} at {middle}", p.role);
    }
    // The dials look up at the rider's eyes.
    let s = &MOTORCYCLE;
    for &(at, _, _) in DIALS[Kind::Motorcycle as usize] {
        assert!((dial_face(Kind::Motorcycle) * Vec3::Z).dot((s.eye - at).normalize()) > 0.9, "{at}");
    }
    // Nothing of it in the way of a tyre, however far the wheels ride
    // up or down and the bars turn (the tyre's as wide as its profile
    // so far out from its hub).
    let (r, h) = (s.wheel.0, s.wheel.1 * 0.5);
    let profile = [(0.215, h), (0.265, h), (0.296, 0.88 * h), (0.316, 0.6 * h), (r, 0.25 * h)];
    let width = |round: f32| {
        let k = profile.iter().position(|(o, _)| *o >= round).unwrap_or(profile.len() - 1).max(1);
        let ((a, wa), (b, wb)) = (profile[k - 1], profile[k]);
        wa + (wb - wa) * ((round - a) / (b - a)).clamp(0.0, 1.0)
    };
    for (travel, steer) in [(-SPRUNG.0, -1.0), (0.0, 0.0), (SPRUNG.1, 1.0), (SPRUNG.1, -1.0), (-SPRUNG.0, 1.0), (SPRUNG.1, 0.0)] {
        (v.travel, v.steer) = ([travel; WHEELS], steer);
        let wheels = [(v.hub(0), v.control(Role::Bars).unwrap().1), (v.hub(1), Quat::IDENTITY)];
        for part in &parts {
            let placed = v.placed(part.role, part.pivot);
            for p in part.layers.iter().flat_map(|l| l.triangles()).flatten() {
                let p = placed.map_or(p, |(at, turn)| at + turn * (p - part.pivot));
                for (k, &(hub, turn)) in wheels.iter().enumerate() {
                    let q = turn.inverse() * (p - hub);
                    let round = Vec2::new(q.y, q.z).length();
                    let clear = round < 0.215 || round > r + 0.004 || q.x.abs() > width(round) + 0.002;
                    assert!(clear, "{:?} at {p} is in wheel {k}'s way ({travel} up, steered {steer})", part.role);
                }
            }
        }
    }
    // Its stand's foot is flat on the ground as it leans on it.
    assert!((Quat::from_rotation_z(STAND_LEAN) * STAND.1).y.abs() < 0.002);
}

#[test]
fn the_helicopter_has_its_lamps_its_dials_on_its_panel_and_its_rotors_clear_of_it() {
    use Lamp::*;
    let parts = helicopter();
    let count = |lamp: Lamp| parts.iter().filter(|p| p.role == Role::Lamp(lamp)).count();
    // The searchlight; the lights on the stabiliser's tips and the
    // tail, and the lights' tell-tale; the dials (and the map's screen
    // and the radios' windows); the engine's warning; a beacon on top
    // and one under.
    let lamps = [Head(0), Tail, Brake, Reverse, Turn(-1.0), Turn(1.0), Dash, Handbrake, Warning, Cabin, Beacon];
    assert_eq!(lamps.map(count), [1, 4, 0, 0, 0, 0, 1, 0, 1, 0, 2]);
    for p in &parts {
        let lamp = matches!(p.role, Role::Lamp(_));
        assert!(!lamp || (p.layers[BODY].is_empty() && p.layers[PAINT].is_empty()), "{:?}", p.role);
        assert_eq!(lamp, !p.layers[LAMPS].is_empty(), "{:?}", p.role);
    }
    // Unlit, all but the tell-tales show their lenses.
    let big = |p: &&Part| p.layers[LAMPS].bounds().is_some_and(|(_, half)| half.max_element() > SPECK);
    assert_eq!(parts.iter().filter(|p| matches!(p.role, Role::Lamp(_))).filter(big).count(), 7);
    // The dials are on the panel's face, looking at the pilot's eyes.
    let s = &HELICOPTER;
    let out = dial_face(Kind::Helicopter) * Vec3::Z;
    for &(at, _, _) in DIALS[Kind::Helicopter as usize] {
        assert!((at - PANEL).dot(out).abs() < 1e-4, "{at}");
        assert!(out.dot((s.eye - at).normalize()) > 0.8, "{at}");
    }
    // Nothing of it is in the main rotor's way, even with its blades
    // drooping at rest (their tips lowest), nor in the tail rotor's
    // (however it's turned); and the two never meet.
    let (_, _, tail) = rotors();
    let tail: Vec<Vec3> = tail.triangles().into_iter().flatten().filter(|p| Vec2::new(p.y, p.z).length() > 0.05).collect();
    let (lo, hi) = tail.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.x), hi.max(p.x)));
    let reach = tail.iter().map(|p| Vec2::new(p.y, p.z).length()).fold(0.0, f32::max);
    assert!(Vec2::new(TAIL_HUB.x - HUB.x, TAIL_HUB.z - reach - HUB.z).length() > ROTOR);
    for part in &parts {
        for p in part.layers.iter().flat_map(|l| l.triangles()).flatten() {
            let out = Vec2::new(p.x - HUB.x, p.z - HUB.z).length();
            let under = HUB.y + (out - BLADE_ROOT) * DROOP.tan() - 0.04;
            assert!(out < BLADE_ROOT + 0.1 || out > ROTOR || p.y < under, "{:?} at {p} is in the blades' way", part.role);
            let q = p - TAIL_HUB;
            let round = Vec2::new(q.y, q.z).length();
            assert!(round < 0.05 || round > reach + 0.01 || q.x < lo - 0.01 || q.x > hi + 0.01, "{:?} at {p} is in the tail rotor's way", part.role);
        }
    }
    // The blades droop parked, and cone up spun up, the more as the
    // collective lifts.
    let mut v = Vehicle::new(Kind::Helicopter, Vec3::ZERO, Quat::IDENTITY);
    assert!(v.flap() < -0.03);
    v.rotor = 1.0;
    let level = v.flap();
    v.cab.collective = 1.0;
    assert!(level > 0.02 && v.flap() > level, "{level}, {}", v.flap());
    let tip = |v: &Vehicle| v.blade(1).transform_point(Vec3::X * (ROTOR - BLADE_ROOT));
    assert!(tip(&v).y > 0.1 && Vec2::new(tip(&v).x, tip(&v).z).length() > ROTOR - 0.01, "{}", tip(&v));
}

#[test]
fn the_helicopters_beacons_flash_while_it_runs_and_its_blades_follow_its_rotor() {
    use Lamp::*;
    let (mut w, e) = by_a(Kind::Helicopter, -1.8, -0.2, Vec::new());
    let lit = |w: &World| w.get::<Ride>(e).unwrap().lit(Beacon);
    let tip = |w: &World| {
        let ride = w.get::<Ride>(e).unwrap();
        (w.get::<Transform>(ride.blades[0]).unwrap().rotation * Vec3::X).y
    };
    frame(&mut w, &[]);
    assert!(lit(&w) == [false, false] && tip(&w) < -0.03, "{}", tip(&w));
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    // In it: both flash together, about once a second, briefly; with its
    // lights switched off too.
    let (mut on, mut flashes, mut was) = (0, 0, false);
    for k in 0..240 {
        frame(&mut w, if k == 120 { &[KeyCode::KeyO] } else { &[] });
        let now = lit(&w);
        assert_eq!(now[0], now[1]);
        flashes += (now[0] && !was) as usize;
        (on, was) = (on + now[0] as usize, now[0]);
    }
    assert!((4..=5).contains(&flashes) && (25..70).contains(&on), "{flashes} flashes, lit {on} frames");
    assert!(!w.get::<Ride>(e).unwrap().lamps);
    // Spun up (as it would be by now, flying), the blades rise.
    w.get_mut::<Ride>(e).unwrap().v.rotor = 1.0;
    frame(&mut w, &[]);
    assert!(tip(&w) > 0.02, "{}", tip(&w));
    // Out of it, they're dark.
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    frame(&mut w, &[]);
    assert_eq!(lit(&w), [false, false]);
}

/// The models' assets, none of them made into meshes (each wreck in
/// three pieces).
fn fake_assets() -> VehicleAssets {
    let mut a = assets(&mut |_| Handle::default(), &mut |_| Handle::default());
    a.wreck = std::array::from_fn(|_| (0..3).map(|k| ((Handle::default(), Vec3::X * k as f32, Vec3::splat(0.3)), vec![(Handle::default(), Vec3::X * k as f32, Vec3::splat(0.1))])).collect());
    a
}

/// `v` put in the world `w` (with the models' assets, if it has none
/// yet) as [`spawn`] puts it.
fn spawned(w: &mut World, v: Vehicle) -> Entity {
    if !w.contains_resource::<VehicleAssets>() {
        w.insert_resource(fake_assets());
    }
    let assets = w.remove_resource::<VehicleAssets>().unwrap();
    let e = spawn(&mut w.commands(), &assets, v, &mut Rng::new(1));
    w.flush();
    w.insert_resource(assets);
    e
}

/// A world with what [`wear`] needs, the game running, a sedan in it
/// worn to `health` (driven, if `seated`), and the player at `at`.
fn wearing(health: f32, seated: bool, at: Vec3) -> (World, Entity) {
    wearing_a(Kind::Sedan, health, seated, at)
}

/// As [`wearing`], a vehicle of `kind`.
fn wearing_a(kind: Kind, health: f32, seated: bool, at: Vec3) -> (World, Entity) {
    let mut w = World::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(16));
    w.insert_resource(time);
    w.insert_resource(GameState { menu_open: false, ..default() });
    w.insert_resource(PlayerSettings::default());
    w.insert_resource(Props::default());
    w.insert_resource(floor(Vec::new()).world);
    w.insert_resource(Combat::default());
    w.insert_resource(crate::explosives::Blasts::default());
    w.insert_resource(Effects::default());
    w.insert_resource(crate::effects::Gibs::default());
    w.insert_resource(Sfx::default());
    let v = Vehicle::new(kind, Vec3::new(10.0, 0.0, 0.0), Quat::IDENTITY);
    let seat = v.seat();
    let e = spawned(&mut w, v);
    w.get_mut::<Ride>(e).unwrap().driven = seated;
    w.get_mut::<Ride>(e).unwrap().health = health;
    // (Blown up, it leaves a wreck, as one in a few do.)
    w.get_mut::<Ride>(e).unwrap().apart = Some(false);
    let mut player = Player::default();
    (player.pos, player.seat) = (at, seated.then_some(seat));
    w.insert_resource(player);
    // (Still down as driving it this frame, either way: only [`drive`]
    // notices next frame that the driver's gone.)
    w.insert_resource(Driving { vehicle: Some(e), ..default() });
    (w, e)
}

#[test]
fn a_prop_going_fast_into_a_vehicle_dents_it() {
    // An iron ball (0.3 m across, 110 kg) sent at a sedan's side: at 30
    // m/s, it's dented, about where it hit, much as by a rocket; at 5
    // m/s, not at all. (The sedan hardly moves either way: by how
    // suddenly it's set going, it wouldn't be hurt.)
    use bevy::ecs::system::RunSystemOnce;
    let mut dented = Vec::new();
    for speed in [30.0, 5.0] {
        let (mut w, e) = by_a_sedan(-20.0, 0.0, Vec::new());
        w.resource_mut::<Props>().physics = floor(Vec::new()).physics;
        w.insert_resource(physics::PhysicsSettings::default());
        w.insert_resource(crate::props::PhysicsReadout::default());
        w.insert_resource(crate::props::PropAssets::blank());
        w.insert_resource(Assets::<Mesh>::default());
        let frames = |w: &mut World, n: usize| {
            for _ in 0..n {
                w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
                w.run_system_once(crate::props::simulate).unwrap();
                w.run_system_once(register).unwrap();
            }
        };
        frames(&mut w, 30);
        w.resource_mut::<Props>().dents.clear();
        let side = w.get::<Ride>(e).unwrap().v.pos + Vec3::new(-3.0, 0.75, 0.0);
        w.run_system_once(move |mut commands: Commands, assets: Res<crate::props::PropAssets>, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>| {
            let ball = physics::Shape::Ball(0.15);
            crate::props::launch(&mut commands, &assets, &mut meshes, &mut props, ball, physics::Stuff::Steel, (side, Quat::IDENTITY), Vec3::X * speed);
        })
        .unwrap();
        frames(&mut w, 60);
        let dents: Vec<(Vec3, f32)> = w.resource::<Props>().dents.iter().filter(|d| d.0 == e).map(|d| (d.1, d.2)).collect();
        if let Some((at, _)) = dents.first() {
            assert!(at.x < 0.0 && at.y > 0.3 && at.z.abs() < 1.0, "at {speed} m/s, dented at {at}");
        }
        dented.push(dents.iter().map(|d| d.1).sum::<f32>());
    }
    assert!(dented[0] > 40.0 && dented[0] < 150.0 && dented[1] == 0.0, "dented {dented:?}");
}

#[test]
fn the_joint_tools_hold_a_vehicle_as_they_hold_a_prop() {
    // A sedan on the floor, the player beside it: the weld tool, right
    // clicked on its side and then on the floor, holds it where it is
    // however hard it's driven; Unjoin on it lets it go, and it drives
    // off.
    use crate::spawn::{SpawnSettings, Spawnable};
    use bevy::ecs::system::RunSystemOnce;
    let (mut w, e) = by_a_sedan(3.5, 0.0, Vec::new());
    w.resource_mut::<Props>().physics = floor(Vec::new()).physics;
    w.insert_resource(physics::PhysicsSettings::default());
    w.insert_resource(crate::props::PhysicsReadout::default());
    w.insert_resource(SpawnSettings::default());
    let frames = |w: &mut World, throttle: f32, n: usize| {
        for _ in 0..n {
            w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            let mut ride = w.get_mut::<Ride>(e).unwrap();
            (ride.controls, ride.driven) = (Controls { throttle, ..default() }, throttle != 0.0);
            w.run_system_once(crate::props::simulate).unwrap();
            w.run_system_once(register).unwrap();
        }
    };
    // Right clicked with `tool` on what's at `at`: what it says.
    let click = |w: &mut World, tool: Spawnable, at: Vec3| -> String {
        {
            let mut p = w.resource_mut::<Player>();
            let d = (at - p.eye()).normalize();
            (p.yaw, p.pitch) = (Frame::LEVEL.yaw(d), d.y.asin());
        }
        let used = move |mut s: ResMut<SpawnSettings>,
                         mut world: ResMut<CollisionWorld>,
                         p: Res<Player>,
                         mut props: ResMut<Props>,
                         bodies: Query<&crate::props::Prop>,
                         creatures: Query<(Entity, &crate::enemies::Creature)>| {
            crate::spawn::use_tool(tool, &mut s, &mut world, &p, &mut props, &bodies, &creatures)
        };
        w.run_system_once(used).unwrap()
    };
    frames(&mut w, 0.0, 30);
    let at = |w: &World| w.get::<Ride>(e).unwrap().v.pos;
    let start = at(&w);
    let weld = Spawnable::Joint(physics::Joint::Weld);
    assert_eq!(click(&mut w, weld, start + Vec3::Y * 0.8), "Weld: now right click what to join it to (or the world)");
    assert_eq!(click(&mut w, weld, Vec3::new(3.5, 0.0, -1.5)), "Weld made");
    let joins = &w.resource::<Props>().joins;
    assert!(joins.len() == 1 && joins[0].a == e && joins[0].b.is_none());
    frames(&mut w, 1.0, 120);
    assert!(at(&w).distance(start) < 0.05, "welded, it went from {start} to {}", at(&w));
    let side = at(&w) + Vec3::Y * 0.8;
    assert_eq!(click(&mut w, Spawnable::Unjoin, side), "1 joint taken off");
    frames(&mut w, 1.0, 120);
    assert!(at(&w).distance(start) > 3.0, "let go, it only went from {start} to {}", at(&w));
}

#[test]
fn a_driver_killed_as_the_vehicle_blows_up_stays_where_they_came_back() {
    use bevy::ecs::system::RunSystemOnce;
    // Still in it: thrown out beside it, the vehicle a wreck.
    let (mut w, e) = wearing(0.0, true, Vec3::new(10.0, 1.0, 0.0));
    w.run_system_once(wear).unwrap();
    let (p, ride) = (w.resource::<Player>(), w.get::<Ride>(e).unwrap());
    assert!(ride.wrecked.is_some() && p.seat.is_none() && p.pos.distance(Vec3::new(10.0, 1.0, 0.0)) < 4.0, "{}", p.pos);
    assert!(w.resource::<Driving>().vehicle.is_none());
    // Killed by the same blow (back at the start, out of the seat, the
    // same frame): left there.
    let start = Vec3::new(-50.0, 1.0, 30.0);
    let (mut w, e) = wearing(0.0, false, start);
    w.run_system_once(wear).unwrap();
    assert!(w.get::<Ride>(e).unwrap().wrecked.is_some());
    assert_eq!(w.resource::<Player>().pos, start);
}

#[test]
fn a_worn_out_skateboard_breaks_without_burning_or_blowing_up() {
    use bevy::ecs::system::RunSystemOnce;
    // Nearly worn out: no smoke, no fire, not burning down.
    let (mut w, e) = wearing_a(Kind::Skateboard, BURNING * 0.5, false, Vec3::new(-50.0, 1.0, 0.0));
    assert!(!w.get::<Ride>(e).unwrap().burning());
    for _ in 0..30 {
        w.run_system_once(wear).unwrap();
    }
    // (A puff sets the time till the next one; none, it runs down.)
    let ride = w.get::<Ride>(e).unwrap();
    assert!(ride.health == BURNING * 0.5 && ride.fumes < 0.0, "{} {}", ride.health, ride.fumes);
    // Worn out under its rider: they're off it, beside it, and it's in
    // pieces (gone), with no blast.
    let (mut w, e) = wearing_a(Kind::Skateboard, 0.0, true, Vec3::new(10.0, 1.0, 0.0));
    w.run_system_once(wear).unwrap();
    assert!(w.get::<Ride>(e).is_none(), "still whole");
    assert!(w.resource::<crate::explosives::Blasts>().0.is_empty(), "it blew up");
    let p = w.resource::<Player>();
    assert!(p.seat.is_none() && p.pos.distance(Vec3::new(10.0, 1.0, 0.0)) < 2.0, "{}", p.pos);
    assert!(w.resource::<Driving>().vehicle.is_none());
    // A sedan worn out blows up, as ever.
    let (mut w, e) = wearing(0.0, false, Vec3::new(-50.0, 1.0, 0.0));
    w.run_system_once(wear).unwrap();
    assert!(w.get::<Ride>(e).unwrap().wrecked.is_some() && !w.resource::<crate::explosives::Blasts>().0.is_empty());
}

/// The sedan's part that's `role`, nearest `near` (its pivot).
fn part_of(ride: &Ride, role: Role, near: Vec3) -> &Piece {
    let parts = ride.pieces.iter().filter(|p| p.role == role);
    parts.min_by(|a, b| a.pivot.distance(near).total_cmp(&b.pivot.distance(near))).expect("no such part")
}

/// A pistol shot into the vehicle `e` at `local` (in its frame), and what
/// comes of it.
fn shoot(w: &mut World, e: Entity, local: Vec3) {
    use bevy::ecs::system::RunSystemOnce;
    let settings = PlayerSettings::default();
    let mut ride = w.get_mut::<Ride>(e).unwrap();
    let at = ride.v.pos + ride.v.rot * local;
    ride.harm_at(settings.gun_damage, at, &settings);
    w.run_system_once(wear).unwrap();
}

#[test]
fn a_hit_on_the_left_door_wears_it_more_than_the_right() {
    let (mut w, e) = wearing(1.0, false, Vec3::new(-50.0, 1.0, 0.0));
    let settings = PlayerSettings::default();
    let mut ride = w.get_mut::<Ride>(e).unwrap();
    let at = ride.v.pos + Vec3::new(-0.9, 0.7, -0.3);
    ride.harm_at(settings.gun_damage, at, &settings);
    let door = |side: f32| part_of(&ride, Role::Door(side), Vec3::new(side, 0.7, -0.9)).harm;
    let (left, right) = (door(-1.0), door(1.0));
    assert!(left > 0.1 && right < left * 0.2, "{left} {right}");
    // Nothing at the far end; from a blast off to the left, the nearest
    // side of it; from nowhere in particular, a little everywhere.
    let boot = |ride: &Ride| part_of(ride, Role::Boot, Vec3::ZERO).harm;
    assert_eq!(boot(&ride), 0.0);
    let left_back = |ride: &Ride| part_of(ride, Role::Door(-1.0), Vec3::new(-1.0, 0.7, 0.3)).harm;
    let (before, right) = (left_back(&ride), door(1.0));
    let off = ride.v.pos + Vec3::new(-4.0, 0.7, 0.6);
    ride.harm_at(settings.gun_damage, off, &settings);
    let door = |side: f32| part_of(&ride, Role::Door(side), Vec3::new(side, 0.7, -0.9)).harm;
    assert!(left_back(&ride) > before + 0.1 && boot(&ride) < left_back(&ride) * 0.5 && door(1.0) == right, "{}", left_back(&ride));
    ride.harm(settings.gun_damage, &settings);
    assert!(boot(&ride) > 0.0 && boot(&ride) < 0.1, "{}", boot(&ride));
}

#[test]
fn parts_break_in_stages_that_only_go_forward() {
    use bevy::ecs::system::RunSystemOnce;
    let (mut w, e) = wearing(1.0, false, Vec3::new(-50.0, 1.0, 0.0));
    let shards = |w: &mut World| w.query::<&Debris>().iter(w).count();
    let door = |w: &World| {
        let p = part_of(w.get::<Ride>(e).unwrap(), Role::Door(-1.0), Vec3::new(-1.0, 0.7, -0.9));
        (p.worn, p.shattered, p.loose, p.gone)
    };
    // The driver's door's window: whole after one shot, after two in
    // shards.
    let window = Vec3::new(-0.8, 1.3, -0.4);
    shoot(&mut w, e, window);
    assert_eq!((door(&w), shards(&mut w)), ((0, false, false, false), 0));
    shoot(&mut w, e, window);
    assert!(door(&w).1 && shards(&mut w) > 3, "{:?}", door(&w));
    // On: the paint battered, the latch gone (it swings), then off it
    // (whole, on debris of its own).
    while !door(&w).2 {
        shoot(&mut w, e, window);
    }
    assert_eq!(door(&w).0, 2);
    while !door(&w).3 {
        shoot(&mut w, e, window);
    }
    let gone = part_of(w.get::<Ride>(e).unwrap(), Role::Door(-1.0), Vec3::new(-1.0, 0.7, -0.9)).entity;
    let on = w.get::<ChildOf>(gone).unwrap().parent();
    assert!(on != e && w.get::<Debris>(on).is_some());
    // A headlight shot out goes dark, its light with it.
    let lamp = Vec3::new(-0.62, 0.83, -2.3);
    shoot(&mut w, e, lamp);
    shoot(&mut w, e, lamp);
    let ride = w.get::<Ride>(e).unwrap();
    assert!(part_of(ride, Role::Lamp(Lamp::Head(0)), lamp).dark && !part_of(ride, Role::Lamp(Lamp::Head(1)), lamp).dark);
    w.resource_mut::<Driving>().vehicle = Some(e);
    w.get_mut::<Ride>(e).unwrap().driven = true;
    w.run_system_once(animate).unwrap();
    let ride = w.get::<Ride>(e).unwrap();
    let lit = ride.lights.iter().map(|l| w.get::<SpotLight>(*l).unwrap().intensity > 0.0).collect::<Vec<_>>();
    assert_eq!(lit, [false, true]);
    // Only forward: all that harm forgotten, they stay as they came to be.
    let was: Vec<_> = ride.pieces.iter().map(|p| (p.worn, p.shattered, p.dark, p.loose, p.gone)).collect();
    for p in &mut w.get_mut::<Ride>(e).unwrap().pieces {
        p.harm = 0.0;
    }
    w.run_system_once(wear).unwrap();
    let now: Vec<_> = w.get::<Ride>(e).unwrap().pieces.iter().map(|p| (p.worn, p.shattered, p.dark, p.loose, p.gone)).collect();
    assert_eq!(was, now);
}

#[test]
fn a_half_worn_vehicle_shows_several_broken_things_and_a_burning_one_is_battered_all_over() {
    for seed in 1..9 {
        let (mut w, e) = wearing(1.0, false, Vec3::new(-50.0, 1.0, 0.0));
        let mut rng = Rng::new(seed);
        let mut unit = || (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        // Shots from all round (not from under it), landing anywhere on it.
        let mut anywhere = || {
            let boxes = SEDAN.boxes;
            let b = boxes[(unit() * boxes.len() as f32) as usize % boxes.len()];
            let mut p = Vec3::new(unit(), unit(), unit()) * 2.0 - Vec3::ONE;
            let axis = (unit() * 3.0) as usize % 3;
            p[axis] = if unit() < 0.5 && axis != 1 { -1.0 } else { 1.0 };
            b.point(p)
        };
        let health = |w: &World| w.get::<Ride>(e).unwrap().health;
        while health(&w) > 0.5 {
            shoot(&mut w, e, anywhere());
        }
        let ride = w.get::<Ride>(e).unwrap();
        let broken = ride.pieces.iter().filter(|p| p.shattered || p.dark || p.loose).count() + ride.rims.iter().filter(|r| r.off).count();
        assert!(broken >= 3, "seed {seed}: {broken} broken at half");
        while !w.get::<Ride>(e).unwrap().burning() {
            shoot(&mut w, e, anywhere());
        }
        let ride = w.get::<Ride>(e).unwrap();
        assert!(ride.pieces.iter().filter(|p| p.layers[PAINT].is_some() && !p.gone).all(|p| p.worn == 2));
    }
}

#[test]
fn most_vehicles_blown_up_are_in_pieces_at_once_their_driver_thrown_clear() {
    use bevy::ecs::system::RunSystemOnce;
    let (mut w, e) = wearing(0.0, true, Vec3::new(10.0, 1.0, 0.0));
    w.get_mut::<Ride>(e).unwrap().apart = Some(true);
    w.run_system_once(wear).unwrap();
    // Gone, with its blast, its pieces flying; whoever drove it out of it.
    assert!(w.get_entity(e).is_err(), "still there");
    assert_eq!(w.resource::<crate::explosives::Blasts>().0.len(), 1);
    let pieces = w.query::<&Debris>().iter(&w).count();
    assert!(pieces > 4, "{pieces} pieces");
    let p = w.resource::<Player>();
    assert!(p.seat.is_none() && p.pos.distance(Vec3::new(10.0, 1.0, 0.0)) < 4.0 && w.resource::<Driving>().vehicle.is_none(), "{}", p.pos);
    // Left to chance, four in five go that way.
    let (mut w, first) = wearing(0.0, false, Vec3::new(-50.0, 1.0, 0.0));
    let mut all = vec![first];
    for k in 1..200 {
        let e = spawned(&mut w, Vehicle::new(Kind::Sedan, Vec3::new(10.0, 0.0, 30.0 * k as f32), Quat::IDENTITY));
        w.get_mut::<Ride>(e).unwrap().health = 0.0;
        all.push(e);
    }
    w.get_mut::<Ride>(first).unwrap().apart = None;
    w.run_system_once(wear).unwrap();
    let gone = all.iter().filter(|e| w.get_entity(**e).is_err()).count();
    assert!((140..=180).contains(&gone), "{gone} of 200");
}

#[test]
fn in_a_team_game_a_wrecked_vehicle_is_parked_afresh_after_a_while_once_theres_room() {
    use bevy::ecs::system::RunSystemOnce;
    let home = Vec3::new(10.0, 0.0, 0.0);
    let rides = |w: &mut World| w.query::<&Ride>().iter(w).filter(|r| r.wrecked.is_none()).count();
    let set = |after: f32| {
        // (Nobody near: the player 40 m off.)
        let (mut w, e) = wearing(1.0, false, Vec3::new(-30.0, 1.0, 0.0));
        w.insert_resource(crate::enemies::CreatureRng(Rng::new(5)));
        w.insert_resource(crate::modes::ModeSettings { vehicles_after: after, ..default() });
        w.insert_resource(Lot { bays: vec![Bay { kind: Kind::Sedan, pos: home, rot: Quat::IDENTITY, held: Some(e), left: 0.0 }] });
        (w, e)
    };
    let run = |w: &mut World, seconds: f32| {
        for _ in 0..(seconds / 0.016).ceil() as usize {
            w.run_system_once(restock).unwrap();
            w.flush();
        }
    };
    // Whole, nothing's due. Wrecked, another's due in a second: not while
    // its wreck's still on the spot, but as soon as that's gone.
    let (mut w, e) = set(1.0);
    run(&mut w, 2.0);
    assert_eq!((w.resource::<Lot>().due().0, rides(&mut w)), (0, 1));
    w.get_mut::<Ride>(e).unwrap().wrecked = Some(1.0);
    run(&mut w, 0.5);
    assert_eq!((w.resource::<Lot>().due().0, rides(&mut w)), (1, 0));
    run(&mut w, 2.0);
    assert_eq!((w.resource::<Lot>().due().0, rides(&mut w)), (1, 0), "parked on its own wreck");
    w.despawn(e);
    run(&mut w, 0.1);
    assert_eq!((w.resource::<Lot>().due().0, rides(&mut w)), (0, 1));
    let new = w.query::<&Ride>().single(&w).unwrap();
    assert!(new.v.kind == Kind::Sedan && new.v.pos.distance(home) < 1.0 && new.health == 1.0, "{} at {}", new.v.kind.name(), new.v.pos);
    // Gone altogether (in pieces): the same, but not with someone stood
    // there; and that one's wrecked in its turn, another after it.
    let (mut w, e) = set(1.0);
    w.despawn(e);
    w.resource_mut::<Player>().pos = home + Vec3::new(1.0, 1.0, 0.0);
    run(&mut w, 2.0);
    assert_eq!((w.resource::<Lot>().due().0, rides(&mut w)), (1, 0), "parked on the player");
    w.resource_mut::<Player>().pos = Vec3::new(-30.0, 1.0, 0.0);
    run(&mut w, 0.1);
    assert_eq!(rides(&mut w), 1);
    let again = w.query::<(Entity, &Ride)>().single(&w).unwrap().0;
    w.despawn(again);
    run(&mut w, 0.5);
    assert_eq!(rides(&mut w), 0);
    run(&mut w, 1.0);
    assert_eq!(rides(&mut w), 1);
    // Set to never, they don't come back.
    let (mut w, e) = set(0.0);
    w.despawn(e);
    run(&mut w, 5.0);
    assert_eq!((w.resource::<Lot>().due().0, rides(&mut w)), (1, 0));
}

#[test]
fn blown_up_its_glass_shatters_its_doors_spring_open_and_its_rims_come_off() {
    use bevy::ecs::system::RunSystemOnce;
    let (mut w, e) = wearing(0.0, false, Vec3::new(-50.0, 1.0, 0.0));
    w.run_system_once(wear).unwrap();
    let ride = w.get::<Ride>(e).unwrap();
    assert!(ride.wrecked.is_some());
    assert!(ride.pieces.iter().filter(|p| p.layers[GLASS].is_some()).all(|p| p.shattered));
    assert!(ride.pieces.iter().filter(|p| p.hinge.is_some()).all(|p| p.loose && p.swing > 3.0));
    assert!(ride.rims.len() == 4 && ride.rims.iter().all(|r| r.off));
    // And they swing open.
    w.run_system_once(animate).unwrap();
    let ride = w.get::<Ride>(e).unwrap();
    assert!(ride.pieces.iter().filter(|p| p.hinge.is_some()).all(|p| p.open > 0.0));
}

#[test]
fn loose_doors_and_lids_swing_with_how_it_moves() {
    let assets = fake_assets();
    let looks = &assets.looks[Kind::Sedan as usize];
    let loose = |role: Role, near: Vec3| {
        let look = looks.iter().filter(|l| l.role == role).min_by(|a, b| a.pivot.distance(near).total_cmp(&b.pivot.distance(near))).unwrap();
        let mut p = Piece::new(look, Entity::PLACEHOLDER, [None; 4]);
        p.loose = true;
        p
    };
    let run = |p: &mut Piece, feel: Vec3, wind: Vec3| {
        for _ in 0..60 {
            p.swing(feel, wind, 1.0 / 60.0);
        }
        p.open
    };
    let parked = Vec3::NEG_Y * gee();
    // Parked level, a door stays shut and the bonnet down.
    let mut door = loose(Role::Door(1.0), Vec3::new(1.0, 0.7, -0.9));
    let mut bonnet = loose(Role::Bonnet, Vec3::ZERO);
    assert_eq!((run(&mut door, parked, Vec3::ZERO), run(&mut bonnet, parked, Vec3::ZERO)), (0.0, 0.0));
    // Ajar, braking hard (pushed forwards, -z), the doors swing open;
    // turning left (pushed right, +x), the right one does.
    let mut left = loose(Role::Door(-1.0), Vec3::new(-1.0, 0.7, -0.9));
    (door.open, left.open) = (0.15, 0.15);
    let braking = parked + Vec3::NEG_Z * 8.0;
    assert!(run(&mut door, braking, Vec3::ZERO) > 0.5 && run(&mut left, braking, Vec3::ZERO) > 0.5);
    let mut door = loose(Role::Door(1.0), Vec3::new(1.0, 0.7, -0.9));
    door.open = 0.15;
    assert!(run(&mut door, parked + Vec3::X * 6.0, Vec3::ZERO) > 0.5);
    // At speed the wind lifts a loose bonnet ajar; the doors it pushes
    // shut.
    bonnet.open = 0.05;
    assert!(run(&mut bonnet, parked, Vec3::Z * 25.0) > 0.3, "{}", bonnet.open);
    let mut door = loose(Role::Door(1.0), Vec3::new(1.0, 0.7, -0.9));
    door.open = 0.8;
    assert!(run(&mut door, parked, Vec3::Z * 25.0) < 0.3);
    // Never past its stops.
    assert!(door.open >= 0.0 && bonnet.open <= LID_OPEN);
}

#[test]
fn with_the_simulation_paused_nothing_on_them_moves() {
    use bevy::ecs::system::RunSystemOnce;
    // A loose bonnet lifted (as by the wind at speed), the car now
    // standing: it falls shut; but not while the simulation's paused.
    let (mut w, e) = wearing(1.0, false, Vec3::new(-50.0, 1.0, 0.0));
    let lifted = |w: &mut World| {
        let mut ride = w.get_mut::<Ride>(e).unwrap();
        let bonnet = ride.pieces.iter_mut().find(|p| p.role == Role::Bonnet).unwrap();
        if !bonnet.loose {
            (bonnet.loose, bonnet.open) = (true, 0.6);
        }
        bonnet.open
    };
    lifted(&mut w);
    w.resource_mut::<GameState>().frozen = true;
    for _ in 0..30 {
        w.run_system_once(animate).unwrap();
    }
    assert_eq!(lifted(&mut w), 0.6);
    w.resource_mut::<GameState>().frozen = false;
    for _ in 0..30 {
        w.run_system_once(animate).unwrap();
    }
    assert!(lifted(&mut w) < 0.5, "{}", lifted(&mut w));
}

#[test]
fn a_crash_dents_the_side_that_hit() {
    let mut v = Vehicle::new(Kind::Sedan, Vec3::new(5.0, 0.0, 0.0), Quat::IDENTITY);
    // Thrown back (+z): it hit something ahead.
    v.crashed(Vec3::Z * 12.0);
    let at = v.crashed_at() - v.pos;
    assert!(at.z < -2.0 && at.x.abs() < 0.5, "{at}");
    v.crashed(Vec3::X * 3.0);
    assert!(v.crashed_at().z - v.pos.z < -2.0, "the hardest one counts");
    v.crashed(Vec3::NEG_X * 20.0);
    assert!(v.crashed_at().x - v.pos.x > 0.8, "{}", v.crashed_at());
}

#[test]
fn wrecks_fall_apart_when_their_time_is_up_or_they_take_enough() {
    use bevy::ecs::system::RunSystemOnce;
    let pieces = |w: &mut World| w.query::<&Debris>().iter(w).count();
    // A wreck that has smoked its last: in pieces (its body's, and its
    // four wheels), slumping, and gone.
    let (mut w, e) = wearing(0.3, false, Vec3::new(-50.0, 1.0, 0.0));
    w.get_mut::<Ride>(e).unwrap().wrecked = Some(WRECK_FIRE + WRECK_SMOKE - 0.005);
    let on_it = |p: &&Piece| !matches!(p.role, Role::Shell(_) | Role::Pane);
    let ride = w.get::<Ride>(e).unwrap();
    let (whole, specks) = (ride.pieces.iter().filter(on_it).count(), ride.pieces.iter().filter(on_it).filter(|p| p.half.max_element() <= SPECK).count());
    w.run_system_once(wear).unwrap();
    assert!(w.get_entity(e).is_err(), "still there");
    // (Its shell in pieces, and what's on it whole: its wheels; its
    // doors, lids and lamps, the aerial, and the controls inside; all
    // but the lights on the dashboard, too small to see go.)
    assert_eq!((whole, specks, pieces(&mut w)), (35, 5, 3 + 4 + 30));
    let slow = w.query::<&Debris>().iter(&w).map(|d| d.vel.length()).fold(0.0, f32::max);
    assert!(slow < 2.0, "{slow}");
    // One that isn't yet: still there, burning then smoking.
    let (mut w, e) = wearing(0.3, false, Vec3::new(-50.0, 1.0, 0.0));
    w.get_mut::<Ride>(e).unwrap().wrecked = Some(WRECK_FIRE + 1.0);
    w.run_system_once(wear).unwrap();
    assert!(w.get_entity(e).is_ok() && pieces(&mut w) == 0);
    // Shot to pieces: thrown from where it was hit, harder.
    let mut ride = w.get_mut::<Ride>(e).unwrap();
    ride.harm_at(10_000.0, Vec3::new(8.0, 0.5, 0.0), &PlayerSettings::default());
    assert!(ride.done());
    w.run_system_once(wear).unwrap();
    assert!(w.get_entity(e).is_err());
    let fast = w.query::<&Debris>().iter(&w).map(|d| d.vel.x).fold(0.0, f32::max);
    assert!(fast > 2.0, "{fast}");
    // A new wreck holds a share of a new vehicle's health, and its own
    // blast doesn't take it.
    let (mut w, e) = wearing(0.0, false, Vec3::new(-50.0, 1.0, 0.0));
    w.run_system_once(wear).unwrap();
    let mut ride = w.get_mut::<Ride>(e).unwrap();
    assert_eq!((ride.wrecked.is_some(), ride.health), (true, WRECK_HEALTH));
    ride.harm(1000.0, &PlayerSettings::default());
    assert_eq!(ride.health, WRECK_HEALTH);
}

#[test]
fn getting_out_finds_room() {
    // Out of the driver's door, unless there's a wall there.
    let mut world = floor(Vec::new());
    let v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    let out = v.way_out(&mut world.world, 0).expect("room");
    assert!(out.x < -1.0 && (out.y - (HALF + RADIUS)).abs() < 0.1, "{out}");
    let mut world = floor(block(Vec3::new(-1.6, 0.0, -5.0), Vec3::new(-1.0, 3.0, 5.0)));
    let out = v.way_out(&mut world.world, 0).expect("room");
    assert!(out.x > 1.0, "{out}");
}

#[test]
fn parking_finds_level_room_for_each() {
    // A big block beside the start, and the start on the floor.
    let mut world = floor(block(Vec3::new(3.0, 0.0, -20.0), Vec3::new(30.0, 4.0, 20.0))).world;
    let spots = parking(&mut world, Vec3::ZERO, Vec3::NEG_Z, &Kind::ALL, &fake_assets().swings());
    assert_eq!(spots.len(), Kind::ALL.len(), "{spots:?}");
    let mut scratch = Vec::new();
    for (k, (kind, at, rot)) in spots.iter().enumerate() {
        assert!(at.y.abs() < 0.01 && at.length() > 5.0, "{kind:?} at {at}");
        let v = Vehicle::new(*kind, *at, *rot);
        for b in v.boxes() {
            assert!(!physics::overlaps(&mut world, &b, &mut scratch), "{kind:?} in the block at {at}");
            for (other, oat, orot) in &spots[k + 1..] {
                let o = Vehicle::new(*other, *oat, *orot);
                *world.boxes_mut() = o.boxes().collect();
                assert!(!physics::overlaps(&mut world, &b, &mut scratch), "{kind:?} on top of {other:?}");
                world.boxes_mut().clear();
            }
        }
    }
    // Each can be got into by every door, the others parked round it
    // (nor does it stop them being got into).
    let swings = fake_assets().swings();
    for (k, (kind, at, rot)) in spots.iter().enumerate() {
        *world.boxes_mut() = spots.iter().enumerate().filter(|(j, _)| *j != k).flat_map(|(_, (o, p, r))| Vehicle::new(*o, *p, *r).boxes().collect::<Vec<_>>()).collect();
        let v = Vehicle::new(*kind, *at, *rot);
        assert!(v.doors_clear(&mut world, &swings[*kind as usize], &mut scratch), "{kind:?} at {at} blocked: {spots:?}");
    }
}

#[test]
fn doors_are_kept_clear() {
    // Every kind with a door has one that swings out past where it's
    // stood by to get in.
    let swings = fake_assets().swings();
    for kind in Kind::ALL {
        let doored = kind.seats().iter().any(|s| kind.doorway(s.row).door.is_some());
        assert_eq!(!swings[kind as usize].is_empty(), doored, "{kind:?}");
    }
    // A sedan with a jeep beside it, a stride from its side: in by
    // neither door on that side. Further off, the sedan's doors clear
    // it, and room to stand by them.
    let mut world = floor(Vec::new()).world;
    let mut scratch = Vec::new();
    let sedan = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    for (x, clear) in [(2.6, false), (3.4, true)] {
        *world.boxes_mut() = Vehicle::new(Kind::Jeep, Vec3::new(x, 0.0, 0.0), Quat::IDENTITY).boxes().collect();
        assert_eq!(sedan.doors_clear(&mut world, &swings[Kind::Sedan as usize], &mut scratch), clear, "the jeep {x} m off");
    }
    // A post where its right front door would be, open (out of the way
    // of where it's stood by to get in): room to stand, but no way in.
    let open = swings[Kind::Sedan as usize].iter().filter(|s| s.at.z < 0.0).max_by(|a, b| a.at.x.total_cmp(&b.at.x)).unwrap().at;
    let mut world = floor(block(open - Vec3::splat(0.05), open + Vec3::splat(0.05))).world;
    assert!((0..SEDAN_SEATS.len()).all(|k| [-1.0, 1.0].into_iter().all(|side| sedan.by_door(&mut world, side, k).is_some())));
    assert!(!sedan.doors_clear(&mut world, &swings[Kind::Sedan as usize], &mut scratch), "the door at {open} opens into the post");
}

#[test]
fn parking_drops_them_over_what_is_in_the_way() {
    // Low posts all over the ground: nowhere to put a wheel down
    // between them (narrower than the skateboard), so they're parked
    // just over the posts, to drop.
    let mut tris = Vec::new();
    for i in -45..=45 {
        for j in -45..=45 {
            let at = Vec3::new(i as f32, 0.0, j as f32);
            tris.extend(block(at - Vec3::new(0.45, 0.0, 0.45), at + Vec3::new(0.45, 0.3, 0.45)));
        }
    }
    let mut world = floor(tris).world;
    let spots = parking(&mut world, Vec3::ZERO, Vec3::NEG_Z, &Kind::ALL, &fake_assets().swings());
    assert_eq!(spots.len(), Kind::ALL.len(), "{spots:?}");
    let mut scratch = Vec::new();
    for (kind, at, rot) in &spots {
        assert!(at.y > 0.29 && at.y < LIFT, "{kind:?} at {at}");
        assert!(Vehicle::new(*kind, *at, *rot).boxes().all(|b| !physics::overlaps(&mut world, &b, &mut scratch)), "{kind:?} at {at}");
    }
}

/// Vehicles where down isn't straight down: on a ball, between two, in
/// a can.
mod round {
    use super::*;
    use crate::procedural::pull::Mass;

    /// The simulation and the collision world of `tris`, both pulled by
    /// `field`.
    fn pulled(tris: Vec<[Vec3; 3]>, field: Field) -> Rig {
        let mut rig = Rig::new(tris);
        rig.physics.set_field(field.clone());
        rig.world.pull = field;
        rig
    }

    /// A smooth ball `r` round at the middle of the world, pulling.
    fn ball(r: f32) -> Rig {
        pulled(crate::physics::tests::globe(Vec3::ZERO, r, 48, false), Field::new(vec![Mass::ball(Vec3::ZERO, r)]))
    }

    /// A `kind` stood on the ground of `rig` under `over` (along the
    /// way up there), facing along `facing` as near as it can there.
    fn stood(rig: &mut Rig, kind: Kind, over: Vec3, facing: Vec3) -> Vehicle {
        let pull = rig.world.pull.at(over);
        let frame = Frame::upright(pull.up);
        let reach = pull.height + 5.0;
        let hit = rig.world.ray(over, over - pull.up * reach).expect("ground under it");
        let at = over - pull.up * reach * hit.t;
        let mut v = Vehicle::new(kind, at + pull.up * 0.03, frame.turned(frame.yaw(facing)));
        v.stand_in(&rig.world.pull);
        v
    }

    /// How far round from `b` `a` is (radians), however small.
    fn apart(a: Vec3, b: Vec3) -> f32 {
        a.cross(b).length().atan2(a.dot(b))
    }

    #[test]
    fn parked_on_the_top_the_side_and_the_underside_of_a_ball_each_rests_upright() {
        let r = 16.0;
        let ways = [Vec3::Y, Vec3::X, Vec3::new(-1.0, -1.0, 0.5).normalize(), Vec3::NEG_Y];
        for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep, Kind::Helicopter] {
            for way in ways {
                let mut rig = ball(r);
                let facing = way.any_orthonormal_vector();
                let mut v = stood(&mut rig, kind, way * (r + 1.0), facing);
                rig.frames(std::slice::from_mut(&mut v), NOTHING, 1.5);
                let (at, mut rocking) = (v.pos, 0.0f32);
                for _ in 0..120 {
                    rig.frames(std::slice::from_mut(&mut v), NOTHING, DT);
                    rocking = rocking.max(v.ang.length());
                }
                let label = format!("{kind:?} parked on the ball at {way}");
                assert!(rocking < 0.02, "{label}: rocking at {rocking} rad/s");
                let up = v.pos.normalize();
                assert!(apart(up, way) < 0.02 && v.pos.distance(at) < 0.03, "{label}: crept from {at} to {}", v.pos);
                assert!((v.pos.length() - r).abs() < 0.12, "{label}: {} m from the middle", v.pos.length());
                assert!(apart(v.rot * Vec3::Y, up) < 0.08 && v.up().distance(up) < 1e-3, "{label}: its up {}", v.rot * Vec3::Y);
                assert!(v.grounded && v.vel.length() < 0.05 && !v.overturned(), "{label}: going {}, on the ground {}", v.vel, v.grounded);
            }
        }
    }

    /// Ahead at about `speed` (m/s), the throttle eased to hold it.
    fn cruise(v: &Vehicle, speed: f32) -> Controls {
        Controls { throttle: ((speed - v.speed()) * 0.5).clamp(-1.0, 1.0), ..AHEAD }
    }

    #[test]
    fn driven_ahead_round_a_ball_it_comes_back_where_it_started_on_its_wheels() {
        // Over the top, down its side, along under it and up again, at
        // a steady pace, its driver holding the heading it set off on (in
        // its frame, carried round with it: straight on), on the same
        // great circle; the motorcycle round a small one too, kept up by
        // its rider all the way.
        for (kind, r, speed) in [(Kind::Jeep, 40.0, 14.0), (Kind::Sedan, 40.0, 12.0), (Kind::Motorcycle, 40.0, 12.0), (Kind::Motorcycle, 16.0, 8.0)] {
            let mut rig = ball(r);
            let mut v = stood(&mut rig, kind, Vec3::Y * (r + 1.0), Vec3::NEG_Z);
            rig.frames(std::slice::from_mut(&mut v), NOTHING, 0.5);
            let (start, yaw) = (v.pos, v.yaw());
            let (mut round, mut last, mut t) = (0.0, start, 0.0);
            while round < TAU {
                let c = Controls { steer: v.steer_toward(yaw), ..cruise(&v, speed) };
                rig.frame(&mut v, c, true);
                (round, last, t) = (round + apart(last, v.pos), v.pos, t + DT);
                let label = format!("{kind:?} round a ball {r} m round, {:.0}° round at {}", round.to_degrees(), v.pos);
                let up = v.pos.normalize();
                assert!(v.pos.x.abs() < 0.75 && (v.pos.length() - r).abs() < 0.2, "{label}: strayed");
                assert!(v.grounded && apart(v.rot * Vec3::Y, up) < 0.12, "{label}: off its wheels, its up {}", v.rot * Vec3::Y);
                assert!(apart(v.up(), up) < 0.01, "{label}: its frame's up {}", v.up());
                assert!(wrap(v.yaw() - yaw).abs() < 0.05, "{label}: heading {} from {yaw}", v.yaw());
                if t > 3.0 {
                    assert!((v.speed() - speed).abs() < 1.0, "{label}: going {}", v.speed());
                }
                assert!(t < 3.0 + TAU * r / speed * 1.2, "{label}: never got round");
            }
            assert!(v.pos.distance(start) < 1.5, "{kind:?}: back at {} from {start}", v.pos);
        }
    }

    /// Two balls `r` round, their middles `apart` along x.
    fn two(r: f32, apart: f32) -> Rig {
        let (a, b) = (Vec3::ZERO, Vec3::X * apart);
        let mut tris = crate::physics::tests::globe(a, r, 48, false);
        tris.extend(crate::physics::tests::globe(b, r, 48, false));
        pulled(tris, Field::new(vec![Mass::ball(a, r), Mass::ball(b, r)]))
    }

    #[test]
    fn let_go_between_two_balls_it_falls_to_the_nearer_and_lands_on_its_wheels() {
        // Ten metres between them; let go of three metres from the one
        // or the other, turned any way, it comes down on that one and
        // turns over onto its wheels (E, if it lands wrong).
        let r = 10.0;
        for (kind, from, onto) in [(Kind::Sedan, 13.0, 0.0), (Kind::Jeep, 17.0, 30.0), (Kind::Motorcycle, 13.5, 0.0), (Kind::Sedan, 15.5, 30.0)] {
            let mut rig = two(r, 30.0);
            let turn = Quat::from_rotation_z(0.6) * Quat::from_rotation_x(-0.4);
            let mut v = Vehicle::new(kind, Vec3::new(from, 0.5, 0.0), turn);
            v.stand_in(&rig.world.pull);
            rig.frames(std::slice::from_mut(&mut v), NOTHING, 4.0);
            if v.overturned() {
                v.flip();
                rig.frames(std::slice::from_mut(&mut v), NOTHING, 3.0);
            }
            let middle = Vec3::X * onto;
            let (out, label) = ((v.pos - middle).normalize(), format!("{kind:?} let go of at x = {from}"));
            assert!((v.pos.distance(middle) - r).abs() < 0.2, "{label}: at {}, {} m from the middle of the one at x = {onto}", v.pos, v.pos.distance(middle));
            assert!(v.grounded && apart(v.rot * Vec3::Y, out) < 0.12 && v.vel.length() < 0.2, "{label}: at {} its up {} going {} on its wheels {}", v.pos, v.rot * Vec3::Y, v.vel, v.grounded);
            assert!(apart(v.up(), out) < 0.01, "{label}: its frame's up {} at {}", v.up(), v.pos);
        }
    }

    #[test]
    fn on_its_roof_on_the_side_of_a_ball_it_stays_till_turned_back_over_for_the_way_up_there() {
        // Upside down on the side of a ball (up along x): wrong way up
        // for there, it stays so; turned back over, it's on its wheels,
        // upright for there.
        let r = 16.0;
        let mut rig = ball(r);
        let mut v = Vehicle::new(Kind::Sedan, Vec3::X * (r + 2.2), Quat::from_rotation_arc(Vec3::Y, Vec3::NEG_X));
        v.stand_in(&rig.world.pull);
        rig.frames(std::slice::from_mut(&mut v), NOTHING, 3.0);
        assert!(v.overturned() && apart(v.rot * Vec3::Y, Vec3::NEG_X) < 0.3, "at {} its up {}", v.pos, v.rot * Vec3::Y);
        v.flip();
        rig.frames(std::slice::from_mut(&mut v), NOTHING, 4.0);
        let up = v.pos.normalize();
        assert!(!v.overturned() && !v.flipping() && v.grounded && apart(v.rot * Vec3::Y, up) < 0.1, "at {} its up {}", v.pos, v.rot * Vec3::Y);
    }

    #[test]
    fn the_helicopter_lifts_off_the_side_of_a_ball_hovers_and_comes_back_down() {
        // On the side of a ball (up along x): up along x as it climbs,
        // upright for it; held there, it hovers; and down again.
        let r = 16.0;
        let mut rig = ball(r);
        let mut v = stood(&mut rig, Kind::Helicopter, Vec3::X * (r + 1.0), Vec3::NEG_Z);
        rig.frames(std::slice::from_mut(&mut v), NOTHING, 0.5);
        let sat = v.pos;
        let lift = |k: f32| Controls { throttle: 0.0, lift: k, ..AHEAD };
        run(&mut v, &mut rig, lift(0.0), 3.0);
        assert!(v.rotor > 0.9 && v.grounded && v.pos.distance(sat) < 0.1, "spun up on its skids, at {} from {sat}", v.pos);
        run(&mut v, &mut rig, lift(1.0), 2.0);
        let high = v.pos.length() - r;
        assert!(high > 8.0 && !v.grounded, "climbed to {} ({high} m up)", v.pos);
        assert!(Vec2::new(v.pos.y, v.pos.z).length() < 0.5, "climbed along its up, to {}", v.pos);
        assert!(apart(v.rot * Vec3::Y, Vec3::X) < 0.1 && apart(v.up(), Vec3::X) < 0.01, "its up {}", v.rot * Vec3::Y);
        // (Held, it stops climbing and stays there.)
        run(&mut v, &mut rig, lift(0.0), 2.0);
        let held = v.pos;
        run(&mut v, &mut rig, lift(0.0), 3.0);
        assert!(v.pos.distance(held) < 0.5 && v.vel.length() < 0.3, "drifted from {held} to {} going {}", v.pos, v.vel);
        // Down onto its skids.
        run(&mut v, &mut rig, lift(-1.0), 6.0);
        run(&mut v, &mut rig, lift(0.0), 1.0);
        assert!(v.grounded && (v.pos.length() - r).abs() < 0.2 && apart(v.rot * Vec3::Y, v.pos.normalize()) < 0.1, "landed at {} its up {}", v.pos, v.rot * Vec3::Y);
    }

    #[test]
    fn the_helicopter_flies_round_a_ball_and_hovers_where_the_pull_between_two_is_weak() {
        // Ahead, round a ball, a steady height over its ground all the way
        // round; and between two balls, where their pulls all but cancel
        // out, it hangs there, neither flung off nor spun about.
        let r = 16.0;
        let mut rig = ball(r);
        let mut v = stood(&mut rig, Kind::Helicopter, Vec3::Y * (r + 1.0), Vec3::NEG_Z);
        run(&mut v, &mut rig, Controls { throttle: 0.0, lift: 1.0, ..AHEAD }, 4.0);
        let (start, yaw) = (v.pos.length(), v.yaw());
        let (mut round, mut last, mut t) = (0.0, v.pos, 0.0);
        while round < TAU {
            // (Holding its height over the ground: climbing as it sinks.)
            let lift = ((start - v.pos.length()) * 0.5 - v.frame.rise(v.vel) * 0.3).clamp(-1.0, 1.0);
            let c = Controls { throttle: 0.6, lift, steer: v.steer_toward(yaw), ..AHEAD };
            run(&mut v, &mut rig, c, DT);
            (round, last, t) = (round + apart(last, v.pos), v.pos, t + DT);
            let label = format!("{:.0}° round at {}", round.to_degrees(), v.pos);
            assert!((v.pos.length() - start).abs() < 3.0 && v.pos.x.abs() < 3.0, "{label}: strayed from {start} m out");
            assert!(apart(v.up(), v.pos.normalize()) < 0.15 && apart(v.rot * Vec3::Y, v.pos.normalize()) < 0.5, "{label}: its up {}", v.rot * Vec3::Y);
            assert!(t < 30.0, "{label}: never got round");
        }
        let mut rig = two(10.0, 30.0);
        let mut v = Vehicle::new(Kind::Helicopter, Vec3::new(15.0, 0.0, 0.0), Quat::from_rotation_z(-FRAC_PI_2));
        (v.rotor, v.vel) = (1.0, Vec3::new(1.0, 0.5, 0.0));
        v.stand_in(&rig.world.pull);
        for k in 0..(5.0 / DT) as usize {
            run(&mut v, &mut rig, Controls { throttle: 0.0, lift: 0.0, ..AHEAD }, DT);
            assert!(v.vel.length() < 8.0 && v.ang.length() < 5.0 && v.pos.is_finite(), "frame {k}: at {} going {} turning {}", v.pos, v.vel, v.ang);
        }
        assert!(v.pos.distance(Vec3::new(15.0, 0.0, 0.0)) < 6.0 && v.vel.length() < 1.5, "wandered off to {} going {}", v.pos, v.vel);
    }

    #[test]
    fn the_helicopter_climbs_from_one_ball_over_to_another_and_lands_on_it() {
        // The other ball overhead, 20 m off (room for its rotor as it
        // turns over): climbing on and on, it's carried well over the way
        // up turning over between them (its frame turning after it), and
        // let down, it lands on the other.
        let r = 10.0;
        let mut rig = two(r, 40.0);
        let mut v = stood(&mut rig, Kind::Helicopter, Vec3::X * (r + 1.0), Vec3::NEG_Z);
        let lift = |k: f32| Controls { throttle: 0.0, lift: k, ..AHEAD };
        run(&mut v, &mut rig, lift(0.0), 3.0);
        let mut t = 0.0;
        while v.pos.x < 24.0 {
            run(&mut v, &mut rig, lift(1.0), DT);
            t += DT;
            assert!(t < 6.0 && v.pos.y.abs() < 2.0 && v.pos.z.abs() < 2.0, "climbing, at {} after {t:.1} s", v.pos);
            assert!(v.pos.x < 13.0 || v.vel.x > 5.0, "turned back, at {} going {}", v.pos, v.vel);
        }
        run(&mut v, &mut rig, lift(-1.0), 6.0);
        run(&mut v, &mut rig, lift(0.0), 1.0);
        let out = (v.pos - Vec3::X * 40.0).normalize();
        assert!(v.grounded && (v.pos.distance(Vec3::X * 40.0) - r).abs() < 0.3, "down at {}", v.pos);
        assert!(apart(v.rot * Vec3::Y, out) < 0.1 && apart(v.up(), out) < 0.02, "its up {} at {}", v.rot * Vec3::Y, v.pos);
    }

    #[test]
    fn sticky_wheels_on_the_side_of_a_ball_press_as_hard_as_on_its_top() {
        // (Pulled towards the ground as much more as the field doesn't
        // press them onto it: on the side of a ball, it does, all of it.)
        let r = 16.0;
        let sticky = Controls { stick: 1.0, ..NOTHING };
        let rest = |way: Vec3| {
            let mut rig = ball(r);
            let mut v = stood(&mut rig, Kind::Sedan, way * (r + 1.0), way.any_orthonormal_vector());
            run(&mut v, &mut rig, sticky, 2.0);
            v.pos.length()
        };
        let (top, side) = (rest(Vec3::Y), rest(Vec3::X));
        assert!((top - side).abs() < 0.01, "{top} m out on top, {side} on its side");
    }

    #[test]
    fn the_arthropod_falling_beside_a_ball_comes_round_upright_for_it_before_it_lands() {
        // Let go of over the side of a ball (up along x), turned over a
        // long way, its legs out: it comes round to the way up there as
        // it falls, and lands on its feet.
        let r = 16.0;
        let mut rig = ball(r);
        let mut v = Vehicle::new(Kind::Arthropod, Vec3::X * (r + 7.0), Quat::from_rotation_arc(Vec3::Y, Vec3::new(0.3, 1.0, 0.0).normalize()));
        v.stand_in(&rig.world.pull);
        run(&mut v, &mut rig, NOTHING, 1.0);
        let mut t = 0.0;
        while !v.grounded {
            run(&mut v, &mut rig, NOTHING, DT);
            t += DT;
            assert!(t < 3.0, "never landed, at {}", v.pos);
        }
        assert!(apart(v.rot * Vec3::Y, Vec3::X) < 0.4, "landed at {} its up {}", v.pos, v.rot * Vec3::Y);
    }

    #[test]
    fn the_arthropod_stands_and_walks_on_the_underside_of_a_ball() {
        // Under a ball (up along -y), it gets up off its belly, stands as
        // high as it's asked, upright for the way up there, and walks.
        let r = 16.0;
        let mut rig = ball(r);
        let mut v = stood(&mut rig, Kind::Arthropod, Vec3::NEG_Y * (r + 1.0), Vec3::NEG_Z);
        rig.frames(std::slice::from_mut(&mut v), NOTHING, 1.0);
        assert!(v.grounded && v.vel.length() < 0.1 && apart(v.rot * Vec3::Y, Vec3::NEG_Y) < 0.1, "on its belly at {} going {}", v.pos, v.vel);
        run(&mut v, &mut rig, NOTHING, 2.0);
        let label = |v: &Vehicle| format!("at {} up {} standing {}", v.pos, v.rot * Vec3::Y, v.height);
        assert!(v.fold == 1.0 && (v.height - STANCE.1).abs() < 0.15 && apart(v.rot * Vec3::Y, v.pos.normalize()) < 0.1, "stood: {}", label(&v));
        let from = v.pos;
        run(&mut v, &mut rig, AHEAD, 3.0);
        let up = v.pos.normalize();
        assert!(apart(from, v.pos) * r > 6.0 && (v.height - STANCE.1).abs() < 0.3, "walked: {}", label(&v));
        assert!(apart(v.rot * Vec3::Y, up) < 0.15 && apart(v.up(), up) < 0.01 && v.grounded, "walked: {}", label(&v));
        // Let down, it lies on its belly where it is.
        run(&mut v, &mut rig, Controls { kneel: true, ..NOTHING }, 2.0);
        rig.frames(std::slice::from_mut(&mut v), NOTHING, 1.0);
        assert!(v.fold == 0.0 && v.grounded && v.vel.length() < 0.1 && (v.pos.length() - r).abs() < 0.3, "let down: {}", label(&v));
    }

    /// What [`by_a`] sets up, on the side of a ball `r` round (up along
    /// x): a `kind` there, facing -z, and the player standing upright
    /// on the ground beside it, `x` to its right and `z` behind its
    /// middle, facing it.
    fn by_a_on_the_side(kind: Kind, r: f32, x: f32, z: f32) -> (World, Entity) {
        let (mut w, e) = by_a(kind, 0.0, 0.0, Vec::new());
        let mut rig = ball(r);
        let v = stood(&mut rig, kind, Vec3::X * (r + 1.0), Vec3::NEG_Z);
        let over = v.pos + v.heading() * Vec3::new(x, 0.0, z) + v.up() * 2.0;
        let up = rig.world.pull.up(over);
        let hit = rig.world.ray(over, over - up * 4.0).expect("ground beside it");
        let mut p = Player::default();
        p.frame = v.frame;
        p.frame.snap(up);
        p.pos = over - up * 4.0 * hit.t + up * (HALF + RADIUS);
        (p.yaw, p.heading) = (p.frame.yaw(v.pos - p.pos), p.frame.yaw(v.pos - p.pos));
        w.insert_resource(p);
        w.insert_resource(rig.world);
        w.get_mut::<Ride>(e).unwrap().v = v;
        bevy::ecs::system::RunSystemOnce::run_system_once(&mut w, register).unwrap();
        (w, e)
    }

    #[test]
    fn on_the_side_of_a_ball_it_is_got_into_and_out_of_standing_upright_there() {
        let r = 16.0;
        for third in [false, true] {
            let (mut w, e) = by_a_on_the_side(Kind::Sedan, r, -1.5, -0.3);
            w.resource_mut::<Player>().third_person = third;
            let v = w.get::<Ride>(e).unwrap().v.clone();
            let looked = w.resource::<Player>().look_rotation() * Vec3::NEG_Z;
            frame(&mut w, &[KeyCode::KeyE]);
            // In by the door, its frame the body's from the start, the view
            // still looking where it looked.
            let p = w.resource::<Player>();
            assert!(p.seat.is_some() && w.resource::<Driving>().boarding.is_some_and(|b| !b.out && b.side < 0.0), "third person {third}");
            assert!(p.frame == v.frame && (p.look_rotation() * Vec3::NEG_Z).angle_between(looked) < 0.02, "third person {third}: looking {}, not {looked}", p.look_rotation() * Vec3::NEG_Z);
            until_done(&mut w, &[]);
            // Sat: in first person, looking ahead out of it, upright as
            // it is; in third, from behind and over it as the planet's up
            // has it.
            let p = w.resource::<Player>();
            let seat = v.seat();
            assert!(p.seat.is_some_and(|s| s.sitting == 1.0) && p.eye().distance(seat.eye) < 1e-3, "third person {third}: at {}", p.eye());
            let (look, up) = (p.look_rotation(), v.pos.normalize());
            if third {
                assert!(p.pivot.distance(v.pos + up * Kind::Sedan.spec().camera.0) < 1e-3 && apart(p.frame.up(), up) < 0.01, "the camera over {}", p.pivot);
            } else {
                assert!((look * Vec3::NEG_Z).angle_between(v.ahead()) < 0.03 && apart(look * Vec3::Y, up) < 0.03, "looking {} up {}", look * Vec3::NEG_Z, look * Vec3::Y);
            }
            // Gone on ahead round the ball, a third of the way to its
            // top: the view (and the body's frame) round with it.
            let (was, turn) = (p.look_rotation(), Quat::from_rotation_y(0.6));
            {
                let mut ride = w.get_mut::<Ride>(e).unwrap();
                let v = &mut ride.v;
                (v.pos, v.rot, v.frame) = (turn * v.pos, turn * v.rot, Frame(turn * v.frame.0));
            }
            frame(&mut w, &[]);
            let (p, up) = (w.resource::<Player>(), turn * up);
            let label = format!("third person {third}, gone on round");
            assert!(p.frame == w.get::<Ride>(e).unwrap().v.frame && apart(p.up(), up) < 0.01, "{label}: its up {}", p.up());
            assert!((p.look_rotation() * Vec3::NEG_Z).angle_between(turn * (was * Vec3::NEG_Z)) < 0.01, "{label}: looking {}", p.look_rotation() * Vec3::NEG_Z);
            let v = w.get::<Ride>(e).unwrap().v.clone();
            // Out: stood on the ground by its door, upright for there,
            // facing as it does.
            frame(&mut w, &[KeyCode::KeyE]);
            until_done(&mut w, &[]);
            let mut p = std::mem::take(&mut *w.resource_mut::<Player>());
            let label = format!("third person {third}: out at {}, up {}", p.pos, p.up());
            assert!(p.seat.is_none() && w.resource::<Driving>().vehicle.is_none(), "{label}");
            assert!(v.beside(p.pos) == Some(-1.0) && (p.pos.length() - (r + HALF + RADIUS)).abs() < 0.12, "{label}");
            assert!(apart(p.up(), p.pos.normalize()) < 0.01 && (wrap(p.heading - v.yaw_in(p.frame))).abs() < 0.05, "{label}: heading {}", p.heading);
            // And it stands there.
            let (settings, mut world) = (PlayerSettings::default(), w.remove_resource::<CollisionWorld>().unwrap());
            for _ in 0..30 {
                crate::player::step(&mut p, &mut world, &settings, crate::player::MoveInput::default(), DT);
            }
            assert!(p.grounded && (p.pos.length() - (r + HALF + RADIUS)).abs() < 0.05 && apart(p.up(), p.pos.normalize()) < 0.01, "{label}: then at {}", p.pos);
        }
    }

    #[test]
    fn on_the_side_of_a_ball_a_creature_gets_in_rides_round_and_gets_out_upright_there() {
        let r = 16.0;
        let (mut w, e) = by_a_on_the_side(Kind::Sedan, r, 6.0, 6.0);
        // (A walker stood by its driver's door, upright there.)
        let v = w.get::<Ride>(e).unwrap().v.clone();
        let over = v.pos + v.heading() * Vec3::new(-1.5, 0.0, -0.3) + v.up() * 2.0;
        let mut world = w.resource_mut::<CollisionWorld>();
        let up = world.pull.up(over);
        let ground = over - up * 4.0 * world.ray(over, over - up * 4.0).expect("ground by its door").t;
        let walker = crate::enemies::Brain::new(crate::enemies::Species::Walker, ground + up * (HALF + RADIUS), 1.0, &mut Rng::new(2));
        let mut frame_there = v.frame;
        frame_there.snap(up);
        let mut walker = crate::spawn::standing(walker, frame_there);
        walker.mount = Some(e);
        let who = w.spawn((Creature::bare(walker), Transform::default())).id();
        frame(&mut w, &[]);
        assert!(brain(&mut w, who).vehicle == Some(e), "not in");
        let mut frames_in = 0;
        while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
            frame(&mut w, &[]);
            frames_in += 1;
            assert!(frames_in < 200, "never in");
        }
        // Sat in it, its frame the body's; gone on round with it, still.
        let turn = Quat::from_rotation_y(0.6);
        {
            let mut ride = w.get_mut::<Ride>(e).unwrap();
            let v = &mut ride.v;
            (v.pos, v.rot, v.frame) = (turn * v.pos, turn * v.rot, Frame(turn * v.frame.0));
        }
        frame(&mut w, &[]);
        let v = w.get::<Ride>(e).unwrap().v.clone();
        let b = brain(&mut w, who);
        assert!(b.body.frame == v.frame, "seated in {:?}, not {:?}", b.body.frame, v.frame);
        assert!(b.body.eye().distance(v.seat().eye) < 0.05, "seated at {}, not {}", b.body.eye(), v.seat().eye);
        assert!(wrap(b.body.yaw - v.yaw()).abs() < 1e-3, "facing {} in it, not {}", b.body.yaw, v.yaw());
        // Out by its door, stood upright there.
        brain(&mut w, who).alight = true;
        let mut frames_out = 0;
        while !w.get::<Ride>(e).unwrap().crew.is_empty() {
            frame(&mut w, &[]);
            frames_out += 1;
            assert!(frames_out < 200, "never out");
        }
        let b = brain(&mut w, who);
        let label = format!("out at {} up {}", b.body.pos, b.body.up());
        assert!(b.vehicle.is_none() && v.beside(b.body.pos) == Some(-1.0) && (b.body.pos.length() - (r + HALF + RADIUS)).abs() < 0.12, "{label}");
        assert!(apart(b.body.up(), b.body.pos.normalize()) < 0.01 && wrap(b.body.yaw - v.yaw_in(b.body.frame)).abs() < 0.05, "{label}");
    }

    /// A world of planetoids as the game makes one, `size` across (one
    /// smooth ball, unless `count` says more), in the simulation.
    fn planetoids(count: u32, size: f32, seed: u64) -> (crate::procedural::World, Rig) {
        within(crate::procedural::PlanetoidSettings { count, size, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, ..default() }, seed)
    }

    /// The same, as `planetoids` has it.
    fn within(planetoids: crate::procedural::PlanetoidSettings, seed: u64) -> (crate::procedural::World, Rig) {
        use crate::procedural::ProcSettings;
        let w = crate::procedural::generate(&ProcSettings { kind: crate::procedural::Kind::Planetoids, planetoids, ..default() }, seed).expect("world");
        let rig = pulled(w.collision.clone(), w.pull.clone());
        (w, rig)
    }

    /// A creature driving `v` to stop short of `to` for up to `seconds`:
    /// whether it got there (near it over the ground, and stopped).
    fn chauffeured(v: &mut Vehicle, rig: &mut Rig, to: Vec3, a: &mut Autopilot, seconds: f32, mut each: impl FnMut(&Vehicle)) -> bool {
        for _ in 0..(seconds / DT) as usize {
            if v.kind.walks() {
                v.facing = v.yaw();
            }
            let goal = Goal { at: to, vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) };
            let mut c = v.autopilot(&mut rig.world, Some(goal), &[], a, DT);
            c.handling = Handling::DEFAULT;
            rig.frame(v, c, true);
            each(v);
            let (near, same) = v.apart(&rig.world.pull, to);
            if same && near < ARRIVE.0 * if v.kind == Kind::Helicopter { 3.5 } else { 1.5 } && v.vel.length() < 0.3 && v.grounded {
                return true;
            }
        }
        false
    }

    #[test]
    fn creatures_drive_each_kind_round_a_ball_where_they_mean_to_and_stop_there() {
        // A good way round a ball from its top, the ground falling away
        // ahead all the way (no drop, for all that), on its wheels; the
        // helicopter flying over it, the arthropod walking.
        let r = 16.0;
        let round = 2.4f32;
        let to = Vec3::new(0.0, round.cos(), -round.sin()) * (r + 1.0);
        for kind in Kind::ALL {
            let mut rig = ball(r);
            let mut v = stood(&mut rig, kind, Vec3::Y * (r + 1.0), Vec3::NEG_Z);
            let mut a = Autopilot::default();
            let there = chauffeured(&mut v, &mut rig, to, &mut a, 60.0, |v| {
                assert!(v.pos.length() < r + 30.0 && v.pos.x.abs() < 3.0, "{kind:?} strayed to {}", v.pos);
            });
            assert!(there && !a.beaten, "{kind:?} at {} going {} (for {to})", v.pos, v.vel);
            let up = v.pos.normalize();
            assert!(apart(v.rot * Vec3::Y, up) < 0.2 && apart(v.up(), up) < 0.01, "{kind:?} at {}: its up {}", v.pos, v.rot * Vec3::Y);
        }
    }

    #[test]
    fn the_ground_falling_away_ahead_round_a_ball_is_no_drop_to_a_creature_driving() {
        // Going fast over the top of a small ball, somewhere a good way
        // on round it: it keeps going (no braking for a drop), where off
        // the edge of a block, it stops.
        let r = 12.0;
        let mut rig = ball(r);
        let mut v = stood(&mut rig, Kind::Sedan, Vec3::Y * (r + 1.0), Vec3::NEG_Z);
        v.vel = v.ahead() * 10.0;
        let round = 3.0f32;
        let goal = Goal { at: Vec3::new(0.0, round.cos(), -round.sin()) * (r + 1.0), vel: Vec3::ZERO, how: Approach::Stop(ARRIVE.0) };
        let c = v.autopilot(&mut rig.world, Some(goal), &[], &mut Autopilot::default(), DT);
        assert!(c.throttle >= 0.0 && !c.handbrake, "{c:?}");
        let mut rig = floor(block(Vec3::new(-20.0, 0.0, -10.0), Vec3::new(20.0, 10.0, 10.0)));
        let mut v = Vehicle::new(Kind::Sedan, Vec3::new(0.0, 10.0, 0.0), Quat::IDENTITY);
        v.vel = v.ahead() * 15.0;
        let goal = Goal { at: Vec3::new(0.0, 0.0, -60.0), ..goal };
        let c = v.autopilot(&mut rig.world, Some(goal), &[], &mut Autopilot::default(), DT);
        assert!(c.throttle < 0.0, "{c:?}");
    }

    #[test]
    fn a_car_driven_to_another_planetoid_gives_up_and_the_helicopter_flies_there() {
        // Two balls 20 m apart: on wheels there's no way from the one to
        // the other, and it stays put; the helicopter flies over and
        // lands on the other.
        let r = 10.0;
        let to = Vec3::new(40.0, r + 1.0, 0.0);
        for kind in [Kind::Sedan, Kind::Helicopter] {
            let mut rig = two(r, 40.0);
            let mut v = stood(&mut rig, kind, Vec3::Y * (r + 1.0), Vec3::X);
            let (from, mut a) = (v.pos, Autopilot::default());
            let there = chauffeured(&mut v, &mut rig, to, &mut a, 40.0, |v| {
                assert!(v.pos.is_finite() && v.vel.length() < 40.0, "{kind:?} at {} going {}", v.pos, v.vel);
            });
            match kind {
                Kind::Helicopter => assert!(there && v.pos.distance(Vec3::X * 40.0) < r + 0.3, "{kind:?} at {} for {to}", v.pos),
                _ => assert!(!there && a.beaten && v.pos.distance(from) < 0.5, "{kind:?} at {} from {from}, given up {}", v.pos, a.beaten),
            }
        }
    }

    #[test]
    fn in_a_can_it_drives_along_its_wall_and_up_round_onto_its_end() {
        // A can 30 m round and 90 long (along z), rounded 9 m where its
        // wall meets its ends: from the wall at its bottom, ahead towards
        // an end, round the corner and up the end as it goes on, on its
        // wheels all the way.
        use crate::procedural::{PlanetoidSettings, Shell};
        let can = PlanetoidSettings { count: 1, size: 6.0, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, shell: Shell::Capped, shell_radius: 30.0, shell_length: 90.0, shell_bumps: 0.0, ..default() };
        for kind in [Kind::Jeep, Kind::Sedan] {
            let (_, mut rig) = within(can.clone(), 2);
            let mut v = stood(&mut rig, kind, Vec3::new(0.0, -28.0, 15.0), Vec3::Z);
            assert!(apart(v.up(), Vec3::Y) < 0.01, "{kind:?}: up {} on the can's wall", v.up());
            rig.frames(std::slice::from_mut(&mut v), NOTHING, 0.5);
            let yaw = v.yaw();
            let mut t = 0.0;
            while !(v.pos.z > 44.0 && v.pos.y > -18.0) {
                let c = Controls { steer: v.steer_toward(yaw), ..cruise(&v, 7.0) };
                rig.frame(&mut v, c, true);
                t += DT;
                let label = format!("{kind:?} at {} its up {}, after {t:.1} s", v.pos, v.rot * Vec3::Y);
                assert!(v.grounded && v.pos.x.abs() < 0.5 && apart(v.rot * Vec3::Y, v.up()) < 0.15, "{label}");
                assert!(t < 12.0, "{label}: never got onto the end");
            }
            // On the end (its up along -z), upright for it.
            assert!(apart(v.rot * Vec3::Y, Vec3::NEG_Z) < 0.1 && apart(v.up(), Vec3::NEG_Z) < 0.05, "{kind:?} at {} its up {}", v.pos, v.rot * Vec3::Y);
        }
    }

    #[test]
    fn parked_at_the_start_of_a_planetoid_world_each_stands_on_the_ground_round_it_with_room() {
        // Round the start on top of the first planetoid, each upright for
        // the way up where it is, clear of the others with room by its
        // doors, about level with the start; and they stay so.
        for (size, seed) in [(16.0, 3), (40.0, 5)] {
            let (w, mut rig) = planetoids(1, size, seed);
            assert!(w.park, "parking on");
            let start = w.nav.nodes[w.start as usize];
            let swings = fake_assets().swings();
            let spots = parking(&mut rig.world, start, w.facing, &Kind::PARKED, &swings);
            assert_eq!(spots.len(), Kind::PARKED.len(), "{size}: {spots:?}");
            let mut vs: Vec<Vehicle> = spots.iter().map(|&(kind, at, rot)| Vehicle::new(kind, at, rot)).collect();
            let mut scratch = Vec::new();
            for (k, v) in vs.iter_mut().enumerate() {
                v.stand_in(&rig.world.pull);
                let label = format!("{size}: {:?} at {}", v.kind, v.pos);
                let up = rig.world.pull.up(v.pos);
                assert!(apart(v.rot * Vec3::Y, up) < 0.05 && rig.world.pull.height(v.pos).abs() < 0.2 && v.pos.distance(start) > 4.0, "{label}");
                // (Clear of the world, and the others, with room by its doors.)
                *rig.world.boxes_mut() = spots.iter().enumerate().filter(|(j, _)| *j != k).flat_map(|(_, &(kind, at, rot))| {
                    let mut o = Vehicle::new(kind, at, rot);
                    o.stand_in(&rig.world.pull);
                    o.boxes().collect::<Vec<_>>()
                }).collect();
                assert!(v.boxes().all(|b| !physics::overlaps(&mut rig.world, &b, &mut scratch)), "{label}: in the way");
                assert!(v.doors_clear(&mut rig.world, &swings[v.kind as usize], &mut scratch), "{label}: no room by its doors");
            }
            rig.world.boxes_mut().clear();
            let at: Vec<Vec3> = vs.iter().map(|v| v.pos).collect();
            rig.frames(&mut vs, NOTHING, 3.0);
            for (v, was) in vs.iter().zip(at) {
                let up = rig.world.pull.up(v.pos);
                assert!(v.pos.distance(was) < 0.15 && v.grounded && apart(v.rot * Vec3::Y, up) < 0.1, "{size}: {:?} from {was} to {}", v.kind, v.pos);
            }
        }
    }
}


#[test]
fn a_skateboard_is_pushed_along_and_kickflips() {
    // Pushed: up to its top speed, no faster; let roll, it rolls on,
    // slowing only a little.
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Skateboard, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, AHEAD, 1.0);
    let early = v.speed();
    run(&mut v, &mut world, AHEAD, 5.0);
    let top = v.speed();
    assert!(early > 1.5 && early < 5.0 && top > 0.85 * SKATEBOARD.top && top < 1.05 * SKATEBOARD.top, "{early} m/s after a second, {top} after six");
    run(&mut v, &mut world, NOTHING, 2.0);
    assert!(v.speed() > top - 1.0 && v.grounded, "rolled on at {} m/s from {top}", v.speed());
    // Let roll up a bank, it comes back down it (nothing holds it where
    // it stops, as a parked car's brakes hold it); held, it stays.
    for held in [false, true] {
        let mut world = floor(slope(20.0));
        let mut bank = Vehicle::new(Kind::Skateboard, Vec3::new(0.0, 0.0, -1.0), Quat::IDENTITY);
        bank.vel = Vec3::NEG_Z * 6.0;
        run(&mut bank, &mut world, Controls { handbrake: held, ..NOTHING }, 4.0);
        let back = bank.pos.z > -5.0 && bank.vel.z > 2.0;
        assert!(back != held, "held {held}: at {} going {}", bank.pos, bank.vel);
    }
    // Space: popped up off the ground, the board spinning round under the
    // rider's feet (their seat not), back on its wheels once it's round,
    // going as fast as it was.
    let (going, y0) = (v.speed(), v.pos.y);
    world.frame(&mut v, Controls { flip: true, ..NOTHING }, true);
    let (mut high, mut spun, mut asked) = (0.0f32, 0.0f32, false);
    for k in 0..(FLIP.1 * 60.0) as usize + 30 {
        // (Asked again in the air: nothing.)
        let again = k == 5;
        world.frame(&mut v, Controls { flip: again, ..NOTHING }, true);
        asked |= again && v.flip > 0.0 && v.flip < 0.2;
        high = high.max(v.pos.y - y0);
        if v.flip > 0.4 && v.flip < 0.6 {
            let (_, drawn) = v.drawn();
            spun = spun.max(drawn.angle_between(v.shown()));
            assert!(v.seat().rot.angle_between(v.shown()) < 1e-4 && v.seat().hips.y > v.pos.y + SKATEBOARD.hips.y + 0.05);
        }
    }
    assert!(!asked && high > 0.4 && high < 1.2 && spun > 2.5, "up {high} m, spun {spun} rad");
    assert!(v.flip == 0.0 && v.grounded && v.drawn().1.angle_between(v.shown()) < 1e-4 && (v.speed() - going).abs() < 0.05 * going, "{} m/s from {going}", v.speed());
    // Off the ground, no kickflip; nor in any other vehicle.
    v.pos.y += 2.0;
    world.put(&mut v);
    world.frame(&mut v, Controls { flip: true, ..NOTHING }, true);
    assert!(v.flip == 0.0 && v.vel.y < 0.5);
    let mut car = Vehicle::new(Kind::Sedan, Vec3::new(10.0, 0.0, 0.0), Quat::IDENTITY);
    run(&mut car, &mut world, NOTHING, 0.5);
    world.frame(&mut car, Controls { flip: true, ..NOTHING }, true);
    assert!(car.flip == 0.0 && car.vel.y < 0.5);
}

#[test]
fn parked_vehicles_are_kept_apart_as_seen_from_above_but_not_round_a_ball() {
    // A skateboard under a motorcycle (their boxes apart): crowded; a
    // metre off to its side, not.
    let bike = Vehicle::new(Kind::Motorcycle, Vec3::ZERO, Quat::IDENTITY);
    let board = |at: Vec3| Vehicle::new(Kind::Skateboard, at, Quat::IDENTITY);
    assert!(crowded(&board(Vec3::ZERO), &bike, PARK_GAP) && crowded(&bike, &board(Vec3::ZERO), PARK_GAP));
    assert!(!crowded(&board(Vec3::X * 1.0), &bike, PARK_GAP));
    // Round a ball 10 m across from each other, each upright on it: not.
    let mut far = Vehicle::new(Kind::Sedan, Vec3::NEG_Y * 10.0, Quat::from_rotation_x(PI));
    far.frame = Frame::upright(Vec3::NEG_Y);
    let mut near = Vehicle::new(Kind::Sedan, Vec3::Y * 10.0, Quat::IDENTITY);
    near.frame = Frame::upright(Vec3::Y);
    assert!(!crowded(&near, &far, PARK_GAP) && !crowded(&far, &near, PARK_GAP));
}

#[test]
fn a_skateboard_dropped_lands_on_its_wheels_and_rolls_on() {
    // Off a ledge as high as a man, or further: down on its wheels, not
    // thrown back up off them (its deck and its springs both stopping
    // it), nor over; going on as it went.
    for high in [0.5, 1.0, 2.0, 3.0] {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(Kind::Skateboard, Vec3::new(0.0, high, 0.0), Quat::IDENTITY);
        v.vel = Vec3::NEG_Z * 5.0;
        let (mut down, mut back) = (false, 0.0f32);
        for _ in 0..120 {
            world.frame(&mut v, NOTHING, true);
            down |= v.pos.y < 0.02;
            if down {
                back = back.max(v.pos.y);
            }
        }
        let rolling = -v.vel.z;
        assert!(back < 0.1 && (v.rot * Vec3::Y).y > 0.97 && rolling > 4.0, "from {high} m: back up {back} m, up {}, going {rolling}", v.rot * Vec3::Y);
    }
}

#[test]
fn a_skateboard_lying_wheels_up_is_overturned_and_turned_back_over() {
    // (Thin as it is, the ground's where its wheels start feeling from:
    // they don't feel it from underneath.) Turned back over: on its
    // wheels again.
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Skateboard, Vec3::new(0.0, 1.0, 0.0), Quat::from_rotation_z(PI));
    run(&mut v, &mut world, NOTHING, 2.0);
    assert!(v.overturned() && !v.grounded && v.pos.y < 0.2, "at {} grounded {} travel {:?}", v.pos, v.grounded, v.travel);
    // (In a small hop, as with a foot: not lifted up past a knee.)
    v.flip();
    let mut high = 0.0f32;
    for _ in 0..180 {
        world.frame(&mut v, NOTHING, true);
        high = high.max(v.pos.y);
    }
    assert!(high < 0.5, "lifted {high} m");
    assert!(!v.overturned() && !v.flipping() && v.grounded && (v.rot * Vec3::Y).y > 0.97, "at {} up {}", v.pos, v.rot * Vec3::Y);
    // Left be on its wheels, it stays put.
    let at = v.pos;
    run(&mut v, &mut world, NOTHING, 10.0);
    assert!(v.pos.distance(at) < 0.02, "crept from {at} to {}", v.pos);
}

#[test]
fn a_skateboard_is_parked_at_the_start_of_a_skate_park_and_nowhere_else() {
    use crate::procedural::Kind as World;
    assert_eq!(Kind::parked_in(World::Skate).first(), Some(&Kind::Skateboard));
    for world in World::ALL.into_iter().filter(|w| *w != World::Skate) {
        assert_eq!(Kind::parked_in(world), Kind::PARKED.to_vec(), "{world:?}");
    }
}

#[test]
fn a_skateboards_rider_bails_when_their_body_runs_into_something() {
    // A bar across the way, as high as their knees to their chest: the
    // board rolls under it, its rider doesn't. Nothing in the way, no
    // bail, kickflips and all; nor in any other vehicle.
    let ride = |extra: Vec<[Vec3; 3]>, c: Controls| {
        let mut world = floor(extra);
        let mut v = Vehicle::new(Kind::Skateboard, Vec3::new(0.0, 0.0, 6.0), Quat::IDENTITY);
        v.vel = Vec3::NEG_Z * 5.0;
        for k in 0..150 {
            world.frame(&mut v, Controls { flip: c.flip && k % 40 == 0, ..c }, true);
            if let Some(clear) = v.bails(&mut world.world) {
                return Some((v.pos, clear));
            }
        }
        None
    };
    assert_eq!(ride(Vec::new(), Controls { flip: true, ..AHEAD }), None);
    let bar = block(Vec3::new(-2.0, 0.45, -0.1), Vec3::new(2.0, 0.6, 0.1));
    let (at, clear) = ride(bar.clone(), NOTHING).expect("never ran into the bar");
    assert!(at.z > 0.0 && at.z < 0.6 && clear.length() < 0.3, "off at {at}, moved {clear}");
    // Into a wall: the board stops dead, and they're thrown off it.
    let wall = block(Vec3::new(-2.0, 0.0, -0.3), Vec3::new(2.0, 2.0, 0.0));
    let (at, _) = ride(wall, AHEAD).expect("never ran into the wall");
    assert!(at.z > 0.0 && at.z < 1.0, "off at {at}");
    let mut world = floor(bar);
    let mut bike = Vehicle::new(Kind::Motorcycle, Vec3::new(0.0, 0.0, 0.2), Quat::IDENTITY);
    world.frame(&mut bike, NOTHING, true);
    assert_eq!(bike.bails(&mut world.world), None);
    // Stopped dead, whoever's on it goes on as it went; landing hard
    // (straight down onto its wheels), they stay on.
    let mut v = Vehicle::new(Kind::Skateboard, Vec3::ZERO, Quat::IDENTITY);
    v.vel = Vec3::Z * 0.5;
    v.crashed(Vec3::Z * 6.0);
    assert_eq!(v.thrown_off(Vec3::NEG_Z * 5.5), Vec3::NEG_Z * 5.5);
    let mut world = floor(Vec::new());
    assert_eq!(v.bails(&mut world.world), Some(Vec3::ZERO));
    let mut v = Vehicle::new(Kind::Skateboard, Vec3::ZERO, Quat::IDENTITY);
    v.crashed(Vec3::Y * 6.0);
    assert_eq!(v.bails(&mut world.world), None);
    // Into water over their shins, they're off it; a puddle, not.
    let into = |deep: f32| {
        let mut v = Vehicle::new(Kind::Skateboard, Vec3::new(0.0, 0.0, 6.0), Quat::IDENTITY);
        let mut world = floor(Vec::new());
        world.world.water = deep;
        v.vel = Vec3::NEG_Z * 4.0;
        world.frame(&mut v, NOTHING, true);
        v.bails(&mut world.world)
    };
    assert!(into(0.5).is_some() && into(0.1).is_none());
}

#[test]
fn no_getting_onto_a_skateboard_where_its_rider_wouldnt_fit() {
    // Against a wall, or under a slab lower than their head: not on it
    // (it'd throw them off at once), and they're told why; in the open,
    // on it, and still on it after.
    let wall = block(Vec3::new(-0.6, 0.0, -1.0), Vec3::new(-0.12, 2.0, 1.0));
    let slab = block(Vec3::new(-1.0, 1.55, -1.0), Vec3::new(0.45, 1.7, 1.0));
    for (extra, room) in [(wall, false), (slab, false), (Vec::new(), true)] {
        let (mut w, e) = by_a(Kind::Skateboard, 0.8, 0.0, extra);
        frame(&mut w, &[KeyCode::KeyE]);
        let told = w.resource::<Driving>().note.as_ref().map(|n| n.0.clone());
        until_done(&mut w, &[]);
        frame(&mut w, &[]);
        let on = w.resource::<Driving>().vehicle == Some(e) && w.resource::<Player>().seat.is_some();
        assert!(on == room && (room || told.as_deref() == Some("No room to stand on it")), "room {room}: {told:?}");
    }
}

#[test]
fn thrown_off_a_skateboard_whoever_rode_it_goes_limp_and_it_rolls_on() {
    // On it, standing sideways (turned to the right, the head turned
    // back round to look ahead); then a bar through their middle.
    let (mut w, e) = by_a(Kind::Skateboard, 0.8, 0.0, Vec::new());
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    let seat = w.resource::<Player>().seat.expect("on it");
    assert!(seat.turned == SIDEWAYS && seat.look > 1.0 && seat.sitting == 1.0 && w.resource::<Driving>().vehicle == Some(e));
    // Halfway through a kickflip, the board's drawn spun round under
    // them, upside down; they aren't.
    w.get_mut::<Ride>(e).unwrap().v.flip = 0.5;
    frame(&mut w, &[]);
    let shown = w.get::<Ride>(e).unwrap().v.shown();
    let (drawn, sat) = (w.get::<Transform>(e).unwrap().rotation, w.resource::<Player>().seat.unwrap().rot);
    assert!(drawn.angle_between(shown) > 3.0 && sat.angle_between(shown) < 1e-4, "{} {}", drawn.angle_between(shown), sat.angle_between(shown));
    w.get_mut::<Ride>(e).unwrap().v.flip = 0.0;
    frame(&mut w, &[]);
    let seat = w.resource::<Player>().seat.expect("on it");
    let middle = seat.hips + Vec3::Y * 0.3;
    let bar = block(middle - Vec3::new(1.0, 0.1, 0.1), middle + Vec3::new(1.0, 0.1, 0.1));
    w.resource_mut::<CollisionWorld>().add_triangles(&bar, 0);
    w.get_mut::<Ride>(e).unwrap().v.vel = Vec3::NEG_Z * 4.0;
    frame(&mut w, &[]);
    let p = w.resource::<Player>();
    assert!(p.seat.is_none() && p.knocked && p.vel.z < -3.5 && p.pos.distance(seat.eye - Vec3::Y * EYE) < 0.4, "{} {}", p.pos, p.vel);
    // (Its seat let go of at the next frame's start, as ever.)
    frame(&mut w, &[]);
    assert!(w.resource::<Driving>().vehicle.is_none() && w.get::<Ride>(e).unwrap().player.is_none());
    // A walker riding it, likewise.
    let (mut w, e) = by_a(Kind::Skateboard, 6.0, 6.0, Vec::new());
    let who = walker_by(&mut w, (0.8, 0.0), e, true);
    frame(&mut w, &[]);
    while w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_some()) {
        frame(&mut w, &[]);
    }
    assert!(brain(&mut w, who).vehicle == Some(e));
    // (Stood sideways, its head turned to look ahead along it: it sees
    // what's ahead of it, not only what's off to its side.)
    let v = w.get::<Ride>(e).unwrap().v.clone();
    let ahead = v.pos + v.rot * Vec3::new(0.0, 1.5, -12.0);
    assert!(w.resource_scope(|w, mut world: Mut<CollisionWorld>| brain(w, who).can_see(&mut world, ahead, 30.0)));
    w.resource_mut::<CollisionWorld>().add_triangles(&bar, 0);
    frame(&mut w, &[]);
    let b = brain(&mut w, who);
    assert!(b.vehicle.is_none() && b.body.seat.is_none() && b.knocked, "{:?}", b.vehicle);
    assert!(w.get::<Ride>(e).unwrap().crew.is_empty());
}

#[test]
fn a_car_driven_through_a_doorway_of_warps_drives_on_from_the_other_end() {
    // Driven at a pair of warps' ends 4 m wide stood on the floor, the
    // first across its way 40 m ahead, the other 100 m east facing
    // east: out of that one going east as fast, no crash, its wheels
    // still turning, on its wheels, and driving on that way.
    use crate::procedural::warp::{Gate, Warps, facing};
    let mut world = floor(Vec::new());
    let half = Vec2::new(2.0, 1.5);
    let door = |at: Vec3, front: Vec3| Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), half);
    world.physics.set_warps(&Warps::with_pairs(&[(door(Vec3::new(0.0, 1.5, -40.0), Vec3::Z), door(Vec3::new(100.0, 1.5, 0.0), Vec3::X))]));
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, NOTHING, 0.5);
    let mut through = None;
    for frame in 0..600 {
        let (speed, spins) = (v.speed(), v.spins);
        world.frame(&mut v, AHEAD, true);
        if !world.physics.warped.is_empty() {
            through = Some((frame, speed, spins));
            break;
        }
    }
    let (_, speed, spins) = through.expect("went through");
    assert!(speed > 8.0 && v.pos.x > 99.0 && v.pos.z.abs() < 1.0, "{speed} {}", v.pos);
    assert!((v.speed() - speed).abs() < 1.0 && v.ahead().distance(Vec3::X) < 0.02, "going {} ({}) after {speed}", v.speed(), v.ahead());
    assert!(v.crash < CRASH_SAFE * 0.3 && v.spins.iter().zip(spins).take(4).all(|(s, was)| (s - was).abs() < 3.0 && s.abs() > 5.0), "crash {} spins {:?} from {spins:?}", v.crash, v.spins);
    run(&mut v, &mut world, AHEAD, 2.0);
    assert!(v.grounded && v.pos.x > 120.0 && v.pos.z.abs() < 1.0 && v.ahead().distance(Vec3::X) < 0.05, "{} heading {}", v.pos, v.ahead());
    assert!(v.frame == Frame::LEVEL && v.pos.y.abs() < 0.1, "{:?} at {}", v.frame, v.pos);
}

#[test]
fn a_car_driven_onto_a_big_warp_in_the_floor_drops_in() {
    // A warp's end 6 m by 8 m lying on the floor ahead, its twin up on
    // its own facing east: driven onto it, the car's wheels find no
    // floor there and it falls in, and out of the other end.
    use crate::procedural::warp::{Gate, Warps, facing};
    let mut world = floor(Vec::new());
    let half = Vec2::new(3.0, 4.0);
    let hole = Gate::new(Vec3::new(0.0, 0.0, -30.0), facing(Vec3::Y, Vec3::Y, Vec3::NEG_Z), half);
    let out = Gate::new(Vec3::new(80.0, 6.0, 0.0), facing(Vec3::X, Vec3::Y, Vec3::NEG_Z), half);
    world.physics.set_warps(&Warps::with_pairs(&[(hole, out)]));
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, NOTHING, 0.5);
    let mut went = false;
    for _ in 0..600 {
        world.frame(&mut v, Controls { throttle: 0.5, ..AHEAD }, true);
        went |= !world.physics.warped.is_empty();
        if went {
            break;
        }
        // (Not driving on over it.)
        assert!(v.pos.z > -34.5, "drove over it to {}", v.pos);
    }
    assert!(went && v.pos.x > 79.0, "at {}", v.pos);
}

#[test]
fn a_car_towing_a_crate_on_a_rope_through_a_doorway_of_warps_takes_it_along() {
    // A crate roped behind a car driven through a doorway of warps: the
    // two go through together, in the same step and the same way (once
    // the middle of them both has), the crate coming out behind the
    // far end as far as it was short of the near one, and is towed on
    // after the car.
    use crate::physics::{End, JointSettings};
    use crate::procedural::warp::{Gate, Warps, facing};
    let mut world = floor(Vec::new());
    let half = Vec2::new(2.0, 1.5);
    let door = |at: Vec3, front: Vec3| Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), half);
    world.physics.set_warps(&Warps::with_pairs(&[(door(Vec3::new(0.0, 1.5, -40.0), Vec3::Z), door(Vec3::new(100.0, 1.5, 0.0), Vec3::X))]));
    let mut v = Vehicle::new(Kind::Sedan, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, NOTHING, 0.5);
    let car = v.body.unwrap();
    let towed = world.physics.add_built(crate::physics::Shape::Box(Vec3::splat(0.5)), crate::physics::Stuff::Crate, Vec3::new(0.0, 0.25, 6.0), Quat::IDENTITY, false);
    let rope = (End { body: car, point: Vec3::new(0.0, 0.5, 2.3), normal: Vec3::Z }, End { body: towed, point: Vec3::new(0.0, 0.25, 5.75), normal: Vec3::NEG_Z });
    world.physics.join(crate::physics::Joint::Rope, rope.0, rope.1, &JointSettings::default()).expect("roped");
    let mut went = None;
    for _ in 0..900 {
        world.frame(&mut v, Controls { throttle: 0.6, ..AHEAD }, true);
        if !world.physics.warped.is_empty() {
            went = Some(world.physics.warped.clone());
            break;
        }
    }
    let went = went.expect("went through");
    assert!(went.len() == 2 && went.iter().any(|w| w.0 == car) && went.iter().any(|w| w.0 == towed) && went[0].1 == went[1].1, "{went:?}");
    // (Behind the far end, as it was in front of the near one.)
    let behind = world.physics.pose(towed).unwrap().0;
    assert!(behind.x < 100.0 && behind.z.abs() < 1.0, "{behind}");
    run(&mut v, &mut world, Controls { throttle: 0.6, ..AHEAD }, 3.0);
    let (at, car_at) = (world.physics.pose(towed).unwrap().0, v.pos);
    assert!(at.x > 105.0 && at.distance(car_at) < 6.5 && at.z.abs() < 1.5, "the crate's at {at}, the car at {car_at}");
}

#[test]
fn a_scraps_fragments_are_where_they_were_on_the_vehicle() {
    // A fragment's mesh is in a frame of its own, placed so in the vehicle's (a door swung on its hinge, a leg, a wheel); the scrap it's
    // a piece of has its middle elsewhere, and may be turned (one that rolls). Wherever a corner of the mesh was on the vehicle, it is
    // as the scrap's fragment, thrown from the scrap as it lies.
    let frame = Transform::from_xyz(0.4, 0.9, -1.2).with_rotation(Quat::from_euler(EulerRot::YXZ, 0.7, -0.3, 0.2));
    let centre = Vec3::new(0.8, 0.5, -1.0);
    let made: Vec<WreckPiece> = vec![(Handle::default(), Vec3::new(0.1, 0.2, 0.3), Vec3::splat(0.1)), (Handle::default(), Vec3::new(-0.3, 0.0, 0.25), Vec3::splat(0.2))];
    for turn in [Quat::IDENTITY, rolling()] {
        let splinters = splinters_of(&made, &Handle::default(), frame, centre, turn);
        assert_eq!(splinters.len(), 2);
        for (s, (_, at, half)) in splinters.iter().zip(&made) {
            assert_eq!(s.half, *half);
            for corner in [*at, *at + Vec3::new(0.05, -0.02, 0.07), Vec3::ZERO] {
                let thrown = centre + turn * (s.middle + s.placed.transform_point(corner));
                assert!(thrown.distance(frame.transform_point(corner)) < 1e-5, "{corner}: {thrown}");
            }
            // (Its own middle is where it's thrown from.)
            assert!(s.placed.transform_point(*at).length() < 1e-5);
        }
    }
    // (A scrap that rolls is a cylinder about its own y: the vehicle's x, the way its wheels turn.)
    assert!((rolling() * Vec3::Y).abs().distance(Vec3::X) < 1e-6);
}

#[test]
fn with_no_gravity_nothing_of_theirs_is_divided_by_it() {
    // (The Physics page's gravity goes down to none. A tyre's grip for the
    // weight on it was then without end, and times no weight that's not a
    // number: the game stopped at the first wheel to touch the ground. The
    // motorcycle's lean came out not a number as well, and so did how
    // whoever's in a seat is thrown about, for good. Here only the vehicles
    // reckon with none: the simulation's own pulls them down as ever, so
    // their wheels are on the ground.)
    GEE.set(Some(0.0));
    for kind in Kind::ALL {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.3, 0.0), Quat::IDENTITY);
        run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 1.0);
        run(&mut v, &mut world, Controls { handbrake: true, ..BRAKE }, 0.5);
        let whole = v.pos.is_finite() && v.rot.is_finite() && v.vel.is_finite() && v.ang.is_finite() && v.lean.is_finite();
        assert!(whole, "{kind:?} at {} turned {} going {} leaning {}", v.pos, v.rot, v.vel, v.lean);
        // (Whoever's in it: at rest, weightless, then as it's knocked.)
        let mut sway = Sway::default();
        (v.vel, v.ang, v.gravity) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
        for knock in [Vec3::ZERO, Vec3::new(0.4, 0.2, -3.0)] {
            v.vel += knock;
            for _ in 0..20 {
                sway.feel(&v, 0, DT);
            }
            assert!(sway.over.is_finite() && sway.sink.is_finite(), "{kind:?} rider thrown {} sunk {}", sway.over, sway.sink);
            assert!(sway.on(v.seat()).eye.is_finite(), "{kind:?}");
        }
    }
    GEE.set(None);
}

#[test]
fn turned_back_over_with_no_room_overhead_its_let_go_of() {
    // (Turned back over, it's lifted and turned until it's upright: under a
    // roof too low for that it was held up against the roof for good, never
    // at rest, not to be turned over again, nor driven.)
    for (kind, high) in [(Kind::Motorcycle, 2.3), (Kind::Sedan, 2.3), (Kind::Sedan, 3.0), (Kind::Jeep, 3.0)] {
        // A roof over the middle, the floor bare beyond 20 m.
        let mut world = floor(block(Vec3::new(-20.0, high, -20.0), Vec3::new(20.0, high + 1.0, 20.0)));
        let lowest = |v: &Vehicle, world: &Rig| {
            let colliders = world.physics.world.bodies[v.body.unwrap()].colliders();
            colliders.iter().map(|&c| world.physics.world.colliders[c].compute_aabb().mins.y).fold(f32::INFINITY, f32::min)
        };
        let mut v = Vehicle::new(kind, Vec3::new(0.0, 1.9, 0.0), Quat::from_rotation_z(PI * 0.97));
        run(&mut v, &mut world, NOTHING, 4.0);
        assert!(v.overturned() && lowest(&v, &world) < 0.05, "{kind:?} under {high}: at {}", v.pos);
        v.flip();
        run(&mut v, &mut world, NOTHING, 1.5);
        assert!(v.flipping() && lowest(&v, &world) > 0.3, "{kind:?} under {high}: at {}", v.pos);
        // Let go of, it lies on the floor again, to be tried again.
        run(&mut v, &mut world, NOTHING, 6.0);
        assert!(!v.flipping() && v.overturned(), "{kind:?} under {high}: at {} up {}", v.pos, v.rot * Vec3::Y);
        assert!(lowest(&v, &world) < 0.05 && v.vel.length() < 0.1, "{kind:?} under {high}: at {} going {}", v.pos, v.vel);
        // Out from under the roof, that goes as it ever did: as long as
        // it's given each time, not what was left of the last.
        v.pos += Vec3::X * 40.0;
        world.put(&mut v);
        v.flip();
        run(&mut v, &mut world, NOTHING, 5.0);
        assert!(!v.flipping() && !v.overturned() && v.grounded, "{kind:?} at {} up {}", v.pos, v.rot * Vec3::Y);
        assert!((v.rot * Vec3::Y).y > 0.95, "{kind:?} up {}", v.rot * Vec3::Y);
    }
}

/// Whether `v` is asleep in the simulation.
fn asleep(v: &Vehicle, world: &Rig) -> bool {
    world.physics.world.bodies[v.body.unwrap()].is_sleeping()
}

#[test]
fn parked_and_at_rest_they_sleep_until_theres_something_doing() {
    // (What its wheels, its skids or its legs do was given to the simulation
    // each step in a way that woke it: none ever came to rest there. Every
    // parked one's wheels felt for the ground and pushed off it for good,
    // and all its model's parts were placed again every frame.)
    for kind in Kind::ALL {
        let mut world = floor(Vec::new());
        let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.3, 0.0), Quat::IDENTITY);
        for _ in 0..180 {
            world.frame(&mut v, NOTHING, false);
        }
        assert!(asleep(&v, &world), "{kind:?} at {} going {}", v.pos, v.vel);
        // Asleep it stays, where it is.
        let lay = (v.pos, v.rot);
        for _ in 0..300 {
            world.frame(&mut v, NOTHING, false);
            assert!(asleep(&v, &world) && (v.pos, v.rot) == lay, "{kind:?} at {}", v.pos);
        }
        // Knocked, it's off.
        v.knock(v.pos + v.rot * v.spec().com, Vec3::NEG_Z * 2.0);
        world.frame(&mut v, NOTHING, false);
        assert!(!asleep(&v, &world) && v.vel.length() > 0.5, "{kind:?} going {}", v.vel);
        // At rest again, asleep again: and once it is, for good.
        let mut slept = 0;
        for k in 0..2400 {
            world.frame(&mut v, NOTHING, false);
            assert!(slept == 0 || asleep(&v, &world), "{kind:?} woke again at frame {k}");
            slept += asleep(&v, &world) as usize;
            if slept > 300 {
                break;
            }
        }
        assert!(slept > 300, "{kind:?} at {} going {}", v.pos, v.vel);
        // With someone in it, it wakes and goes.
        let lay = v.pos;
        for _ in 0..360 {
            world.frame(&mut v, Controls { lift: 1.0, ..AHEAD }, true);
        }
        assert!(!asleep(&v, &world) && v.pos.distance(lay) > 0.5, "{kind:?} at {} from {lay}", v.pos);
    }
}

#[test]
fn asleep_again_somewhere_else_it_isnt_woken_by_how_the_ground_lay_where_it_slept_before() {
    // Asleep it looks under its wheels now and then, for whether what's there is as it was at the last look.
    // The last look was kept through being awake: one that had slept on the level and came to rest again
    // across a slope, its wheels sunk otherwise there, took the slope at its first look for the level having
    // moved, and woke for it.
    for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep, Kind::Skateboard] {
        // Level ground north of z = 0, and south of it ground rising 0.14 to the east.
        let level = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let tilted = |x: f32, z: f32| Vec3::new(x, x * 0.14, z);
        let (a, b, c, d) = (level(-500.0, -1000.0), level(500.0, -1000.0), level(500.0, 0.0), level(-500.0, 0.0));
        let (e, f, g, h) = (tilted(-500.0, 0.0), tilted(500.0, 0.0), tilted(500.0, 1000.0), tilted(-500.0, 1000.0));
        let mut world = Rig::new(vec![[a, c, b], [a, d, c], [e, g, f], [e, h, g]]);
        let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.3, -50.0), Quat::IDENTITY);
        for _ in 0..240 {
            world.frame(&mut v, NOTHING, false);
        }
        assert!(asleep(&v, &world), "{kind:?} on the level at {} going {}", v.pos, v.vel);
        // Put across the slope: at rest again there, asleep again, and once it is, for good.
        v.pos = Vec3::new(0.0, 0.3, 50.0);
        world.put(&mut v);
        let mut slept = 0;
        for k in 0..2400 {
            world.frame(&mut v, NOTHING, false);
            assert!(slept == 0 || asleep(&v, &world), "{kind:?} woke again at frame {k}, asleep for {slept}");
            slept += asleep(&v, &world) as usize;
            if slept > 300 {
                break;
            }
        }
        assert!(slept > 300 && v.pos.z > 40.0, "{kind:?} at {} going {}", v.pos, v.vel);
    }
}

#[test]
fn asleep_on_its_wheels_it_wakes_when_whats_under_them_is_gone() {
    // (Its wheels aren't the simulation's to know of: what they stand on
    // going wakes what lies on it, not what stands over it on its springs.)
    for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep, Kind::Skateboard] {
        let slab = |world: &mut Rig| world.physics.add(physics::Shape::Box(Vec3::new(5.0, 0.4, 9.0)), physics::Stuff::Crate, Vec3::new(0.0, 0.2, 0.0), Quat::IDENTITY);
        // Parked on a slab that's fixed to the floor, it sleeps.
        let mut world = floor(Vec::new());
        let under = slab(&mut world);
        world.physics.freeze(under, true);
        let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.7, 0.0), Quat::IDENTITY);
        for _ in 0..180 {
            world.frame(&mut v, NOTHING, false);
        }
        assert!(asleep(&v, &world) && (v.pos.y - 0.4).abs() < 0.05, "{kind:?} at {}", v.pos);
        // The slab gone (and nothing woken for it), it's soon down on the
        // floor, and asleep there.
        world.physics.remove(under);
        for _ in 0..60 {
            world.frame(&mut v, NOTHING, false);
        }
        assert!(v.pos.y < 0.2, "{kind:?} at {}", v.pos);
        for _ in 0..180 {
            world.frame(&mut v, NOTHING, false);
        }
        assert!(asleep(&v, &world) && v.pos.y.abs() < 0.05, "{kind:?} at {}", v.pos);
        // On one that's free to move it doesn't sleep at all: it's down as
        // soon as that's away.
        let mut world = floor(Vec::new());
        let under = slab(&mut world);
        let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.7, 0.0), Quat::IDENTITY);
        for _ in 0..180 {
            world.frame(&mut v, NOTHING, false);
            assert!(!asleep(&v, &world), "{kind:?} at {}", v.pos);
        }
        assert!((v.pos.y - 0.4).abs() < 0.05, "{kind:?} at {}", v.pos);
        world.physics.set_motion(under, Vec3::new(40.0, 0.2, 0.0), Quat::IDENTITY, Vec3::ZERO, Vec3::ZERO);
        for _ in 0..20 {
            world.frame(&mut v, NOTHING, false);
        }
        assert!(v.pos.y < 0.2, "{kind:?} at {}", v.pos);
    }
}

#[test]
fn run_into_asleep_it_feels_how_hard() {
    // A sedan asleep, and another coming at it from behind at 15 m/s.
    let mut world = floor(Vec::new());
    let mut vs = [Vehicle::new(Kind::Sedan, Vec3::new(0.0, 0.3, 0.0), Quat::IDENTITY), Vehicle::new(Kind::Sedan, Vec3::new(0.0, 0.3, 60.0), Quat::IDENTITY)];
    world.frames(&mut vs, NOTHING, 3.0);
    assert!(asleep(&vs[0], &world) && asleep(&vs[1], &world));
    (vs[1].pos.z, vs[1].vel) = (9.0, Vec3::NEG_Z * 15.0);
    world.put(&mut vs[1]);
    let mut hardest = 0.0f32;
    for _ in 0..60 {
        world.frames(&mut vs, NOTHING, DT);
        hardest = hardest.max(vs[0].crash);
    }
    // (All but stopped dead, the other sends it off about as fast as it came.)
    assert!(vs[0].vel.z < -3.0 && hardest > 3.0, "going {} hit at {hardest}", vs[0].vel);
}

#[test]
fn parked_across_a_slope_they_stay_where_they_stopped() {
    // (Never at rest, a motorcycle parked across a slope of 8° crept down it
    // sideways, 4 cm a second, a skateboard 8 mm a second.)
    for kind in [Kind::Motorcycle, Kind::Sedan, Kind::Jeep, Kind::Skateboard] {
        let at = |x: f32, z: f32| Vec3::new(x, x * 0.14, z);
        let (a, b, c, d) = (at(-1000.0, -1000.0), at(1000.0, -1000.0), at(1000.0, 1000.0), at(-1000.0, 1000.0));
        let mut world = Rig::new(vec![[a, c, b], [a, d, c]]);
        let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.3, 0.0), Quat::IDENTITY);
        for _ in 0..180 {
            world.frame(&mut v, NOTHING, false);
        }
        let lay = v.pos;
        for _ in 0..1200 {
            world.frame(&mut v, NOTHING, false);
        }
        assert!(v.pos.distance(lay) < 1e-3, "{kind:?} went {} m in 20 s", v.pos.distance(lay));
    }
}

#[test]
fn a_parked_ones_model_is_left_as_it_is_from_frame_to_frame() {
    // (Every part that's placed by what the vehicle's doing (its body, its
    // doors, wheels, controls, needles, rotors, legs) was put where it
    // already was, every frame: taken for moved, each one and all that's on
    // it had its place in the world reckoned and sent to be drawn again.)
    for kind in Kind::ALL {
        let (mut w, _) = by_a(kind, 30.0, 30.0, Vec::new());
        // (Its needles and pedals come to rest.)
        frames(&mut w, &[], 300);
        let mut parts = w.query::<(Entity, Ref<Transform>)>();
        let placed = |w: &World, parts: &mut QueryState<(Entity, Ref<Transform>)>| parts.iter(w).map(|(e, t)| (e, t.last_changed())).collect::<Vec<_>>();
        let before = placed(&w, &mut parts);
        frames(&mut w, &[], 20);
        let after = placed(&w, &mut parts);
        let again = before.iter().zip(&after).filter(|(a, b)| a != b).count();
        assert!(before.len() > 10 && again == 0, "{kind:?}: {again} of {} placed again", before.len());
    }
}

// --- the tank

#[test]
fn the_tank_turns_on_the_spot_by_its_tracks_and_keeps_its_heading_without_them() {
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Tank, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, NOTHING, 1.0);
    assert!(v.grounded && v.pos.y.abs() < 0.03 && v.vel.length() < 0.02, "settled at {} going {}", v.pos, v.vel);
    // Away heavily, straight, up to its top speed.
    run(&mut v, &mut world, AHEAD, 1.0);
    assert!((1.0..6.0).contains(&v.speed()), "{} m/s after a second", v.speed());
    run(&mut v, &mut world, AHEAD, 9.0);
    assert!((v.speed() - TANK.top).abs() < 0.1 * TANK.top && v.pos.x.abs() < 0.1 && v.gear == 4, "{} m/s in {} at {}", v.speed(), v.gear, v.pos);
    // Asked to turn, it does, going ahead or backing up, the same way
    // round; let be, it goes straight.
    run(&mut v, &mut world, Controls { steer: 1.0, ..AHEAD }, 2.0);
    assert!(heading(&v) < -0.6, "heading {}", heading(&v));
    run(&mut v, &mut world, NOTHING, 6.0);
    run(&mut v, &mut world, BRAKE, 2.0);
    let before = heading(&v);
    run(&mut v, &mut world, Controls { steer: 1.0, ..BRAKE }, 1.0);
    assert!(v.speed() < -2.0 && wrap(heading(&v) - before) < -0.3, "backing at {}, turned {}", v.speed(), wrap(heading(&v) - before));
    run(&mut v, &mut world, NOTHING, 4.0);
    // Stood still: round on the spot, one track ahead and one back, no
    // sliding to be seen; and still again when it's let go.
    let (at, before) = (v.pos, heading(&v));
    let (rolled, mut slide) = (v.rolled, 0.0f32);
    for _ in 0..(2.0 / DT) as usize {
        world.frame(&mut v, Controls { steer: -1.0, ..NOTHING }, true);
        slide = slide.max(v.slide);
    }
    let round = wrap(heading(&v) - before);
    assert!((1.2..2.2).contains(&round) && v.pos.distance(at) < 0.15, "turned {round}, {} m off", v.pos.distance(at));
    let run_on = [MIDDLE, MIDDLE + 1].map(|k| v.rolled[k] - rolled[k]);
    assert!(run_on[0] < -2.0 && run_on[1] > 2.0 && (run_on[0] + run_on[1]).abs() < 0.3, "tracks run {run_on:?}");
    assert!(slide < 1.5, "sliding at {slide} m/s");
    run(&mut v, &mut world, NOTHING, 1.0);
    let (at, before) = (v.pos, heading(&v));
    run(&mut v, &mut world, NOTHING, 1.0);
    assert!(v.pos.distance(at) < 0.01 && (heading(&v) - before).abs() < 0.005, "went on turning");
}

/// Flat ground with a round pit in it, `r` across the middle to its edge
/// and `deep` in the middle, its sides as steep as a crater's: steepest
/// halfway up.
fn pit(r: f32, deep: f32) -> Rig {
    let n = 24;
    let level = |t: f32| -deep * (0.5 + 0.5 * (PI * t.min(1.0)).cos());
    let rings: Vec<f32> = (0..=8).map(|k| k as f32 / 8.0).chain([40.0]).collect();
    let at = |t: f32, k: usize| {
        let a = TAU * k as f32 / n as f32;
        Vec3::new(t * r * a.cos(), level(t), t * r * a.sin())
    };
    let mut tris = Vec::new();
    for pair in rings.windows(2) {
        for k in 0..n {
            let (a, b, c, d) = (at(pair[0], k), at(pair[1], k), at(pair[1], k + 1), at(pair[0], k + 1));
            tris.extend([[a, c, b], [a, d, c]]);
        }
    }
    Rig::new(tris.into_iter().filter(|t| (t[1] - t[0]).cross(t[2] - t[0]).length() > 1e-6).collect())
}

#[test]
fn the_tank_climbs_steep_ground_steps_and_out_of_craters() {
    // From a standstill, up what the jeep's wheels spin on.
    let climb = |kind: Kind, degrees: f32| {
        let mut world = floor(slope(degrees));
        let mut v = Vehicle::new(kind, Vec3::new(0.0, 0.0, -1.0), Quat::IDENTITY);
        run(&mut v, &mut world, AHEAD, 8.0);
        v.pos.y
    };
    assert!(climb(Kind::Tank, 45.0) > 8.0 && climb(Kind::Jeep, 45.0) < 5.0, "up 45°: {} m, the jeep {} m", climb(Kind::Tank, 45.0), climb(Kind::Jeep, 45.0));
    // Stopped on it, it stays; and turns there without sliding off.
    let mut world = floor(slope(35.0));
    let rise = 35f32.to_radians().tan();
    let mut v = Vehicle::new(Kind::Tank, Vec3::new(0.0, 45.0 * rise + 0.6, -50.0), Quat::from_rotation_x(35f32.to_radians()));
    run(&mut v, &mut world, NOTHING, 1.5);
    let at = v.pos;
    run(&mut v, &mut world, NOTHING, 2.0);
    assert!(v.pos.distance(at) < 0.05, "crept {} m", v.pos.distance(at));
    run(&mut v, &mut world, Controls { steer: 1.0, ..NOTHING }, 2.0);
    assert!(v.pos.distance(at) < 1.0 && heading(&v) < -0.8 && v.grounded, "{} m off, heading {}", v.pos.distance(at), heading(&v));
    // Up a step as high as its wheels.
    let mut world = floor(block(Vec3::new(-20.0, -1.0, -60.0), Vec3::new(20.0, 0.6, -6.0)));
    let mut v = Vehicle::new(Kind::Tank, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, AHEAD, 6.0);
    assert!((v.pos.y - 0.6).abs() < 0.1 && v.pos.z < -12.0, "at {}", v.pos);
    // Out of a pit such as its own shells leave (deeper than they do),
    // whichever way it lies in it, ahead and backing out.
    for (turn, c) in [(0.0, AHEAD), (0.7, AHEAD), (0.0, BRAKE)] {
        let mut world = pit(5.0, 2.6);
        let mut v = Vehicle::new(Kind::Tank, Vec3::new(0.0, -2.2, 0.0), Quat::from_rotation_y(turn));
        run(&mut v, &mut world, NOTHING, 1.0);
        assert!(v.pos.y < -1.2, "never in it: at {}", v.pos);
        run(&mut v, &mut world, c, 6.0);
        assert!(v.pos.y > -0.1 && v.pos.xz().length() > 8.0 && v.up().y > 0.99, "still in it at {}", v.pos);
    }
}

#[test]
fn the_tank_shoves_cars_and_crates_out_of_its_way() {
    let mut world = floor(Vec::new());
    let mut two = [Vehicle::new(Kind::Tank, Vec3::ZERO, Quat::IDENTITY), Vehicle::new(Kind::Sedan, Vec3::new(0.4, 0.0, -9.0), Quat::from_rotation_y(FRAC_PI_2))];
    world.frames(&mut two, NOTHING, 0.3);
    let cube = world.physics.add(physics::Shape::Box(Vec3::ONE), physics::Stuff::Crate, Vec3::new(-0.6, 0.5, -5.0), Quat::IDENTITY);
    // (The one driven on, the other let be.)
    for _ in 0..(5.0 / DT) as usize {
        for v in &mut two {
            v.begin(NOTHING);
        }
        let water = world.world.water;
        world.physics.step_with(DT, |p, h| {
            two[0].step(p, water, AHEAD, true, h);
            two[1].step(p, water, NOTHING, false, h);
        });
        for v in &mut two {
            v.follow(&world.physics);
        }
    }
    let crate_at = world.physics.pose(cube).expect("there").0;
    assert!(two[0].pos.z < -22.0 && two[0].speed() > 5.0, "held up at {} going {}", two[0].pos, two[0].speed());
    assert!(two[1].pos.distance(Vec3::new(0.4, 0.0, -9.0)) > 5.0 && crate_at.distance(Vec3::new(-0.6, 0.5, -5.0)) > 3.0, "the car at {}, the crate at {crate_at}", two[1].pos);
}

#[test]
fn the_tanks_tracks_lie_round_its_wheels_and_run_as_it_goes() {
    let mut world = floor(Vec::new());
    let mut v = Vehicle::new(Kind::Tank, Vec3::ZERO, Quat::IDENTITY);
    run(&mut v, &mut world, NOTHING, 1.0);
    // Its links evenly round, end to end, on the ground and under the
    // guards; as many to a side.
    let lie = |v: &Vehicle| belts(v).into_iter().map(|t| v.pos + v.rot * t.translation).collect::<Vec<_>>();
    let links = lie(&v);
    let (left, right) = links.split_at(links.len() / 2);
    for side in [left, right] {
        assert!(side.iter().all(|p| (p.x.abs() - 1.08).abs() < 0.02 && (0.0..1.1).contains(&p.y)), "{side:?}");
        for k in 0..side.len() {
            let far = side[k].distance(side[(k + 1) % side.len()]);
            assert!((0.16..0.25).contains(&far), "{far} m from link {k} to the next");
        }
        assert!(side.iter().filter(|p| p.y < 0.06).count() >= 14, "on the ground: {side:?}");
    }
    // Going, those on the ground stay where they are on it, and those on
    // top go twice as fast.
    run(&mut v, &mut world, AHEAD, 2.0);
    let (before, at) = (lie(&v), v.pos);
    world.frame(&mut v, AHEAD, true);
    let (after, went) = (lie(&v), at.distance(v.pos));
    // (Each to the nearest: a link further on's the same.)
    let moved = |p: Vec3| after.iter().map(|q| *q - p).min_by(|a, b| a.length().total_cmp(&b.length())).unwrap();
    for p in &before {
        if p.y < 0.06 && (p.z - at.z).abs() < 1.5 {
            assert!(moved(*p).length() < went * 0.25, "slid {} as it went {went}", moved(*p));
        }
    }
    assert!(went > 0.05, "went {went}");
    // (No others have any.)
    assert!(Kind::ALL.iter().filter(|k| !k.tracked()).all(|k| belts(&Vehicle::new(*k, Vec3::ZERO, Quat::IDENTITY)).is_empty()));
}

/// The player at the wheel of a tank, in `extra`, looking `yaw` and
/// `pitch`, its shells flying and bursting.
fn in_a_tank(yaw: f32, pitch: f32, extra: Vec<[Vec3; 3]>) -> (World, Entity) {
    let (mut w, e) = by_a(Kind::Tank, -2.0, 0.4, extra);
    w.insert_resource(crate::explosives::ShellAssets::blank());
    w.insert_resource(crate::explosives::Blasts::default());
    frame(&mut w, &[KeyCode::KeyE]);
    assert!(w.resource::<Driving>().vehicle == Some(e), "not in it");
    until_done(&mut w, &[]);
    let mut p = w.resource_mut::<Player>();
    (p.yaw, p.pitch) = (yaw, pitch);
    (w, e)
}

/// Frames of `w` with the shells in it flying: what bursts, where and when.
fn firing(w: &mut World, held: &[KeyCode], n: usize) -> Vec<(usize, crate::explosives::Blast)> {
    use bevy::ecs::system::RunSystemOnce;
    let mut burst = Vec::new();
    for k in 0..n {
        frame(w, held);
        w.run_system_once(crate::explosives::fly).unwrap();
        burst.extend(w.resource_mut::<crate::explosives::Blasts>().0.drain(..).map(|b| (k, b)));
    }
    burst
}

#[test]
fn the_tanks_turret_comes_round_to_where_its_driver_looks_as_fast_as_it_turns() {
    // Looking behind it to the left, and a little up.
    let (mut w, e) = in_a_tank(2.4, 0.2, Vec::new());
    let aim = |w: &World| w.get::<Ride>(e).unwrap().v.aim;
    let (mut was, mut frames_on) = (aim(&w), 0);
    // (At the sky: straight at it, not over it for how far a shell'd drop.)
    let there = |aim: Vec2| (aim.x - 2.4).abs() < 0.02 && (aim.y - 0.2).abs() < 0.02;
    while !there(aim(&w)) {
        frame(&mut w, &[]);
        let now = aim(&w);
        assert!(now.x >= was.x - 1e-4 && now.x - was.x < LAYING.2 / 60.0 + 1e-4 && (now.y - was.y).abs() < LAYING.3 / 60.0 + 1e-4, "from {was} to {now}");
        (was, frames_on) = (now, frames_on + 1);
        assert!(frames_on < 200, "never round: {was}");
    }
    assert!(frames_on as f32 / 60.0 > 2.4 / LAYING.2 * 0.9, "round in {frames_on} frames");
    // The short way on past straight behind; no further up or down than
    // its gun goes; the view where it's looked, not turned with the hull.
    w.resource_mut::<Player>().yaw = -2.6;
    frames(&mut w, &[], 90);
    assert!((wrap(aim(&w).x + 2.6)).abs() < 0.03, "{}", aim(&w));
    for (pitch, y) in [(1.3, LAYING.1), (-1.3, LAYING.0)] {
        w.resource_mut::<Player>().pitch = pitch;
        frames(&mut w, &[], 90);
        assert!((aim(&w).y - y).abs() < 0.07, "looking {pitch}: {}", aim(&w));
    }
    {
        let mut ride = w.get_mut::<Ride>(e).unwrap();
        ride.v.rot = Quat::from_rotation_y(0.5);
    }
    frame(&mut w, &[]);
    assert!((w.resource::<Player>().yaw + 2.6).abs() < 1e-3, "the view turned to {}", w.resource::<Player>().yaw);
    // It stays as it's left once they're out.
    let left = aim(&w);
    frame(&mut w, &[KeyCode::KeyE]);
    until_done(&mut w, &[]);
    frames(&mut w, &[], 30);
    assert!(w.resource::<Driving>().vehicle.is_none() && aim(&w).distance(left) < 0.05, "{left}, then {}", aim(&w));
}

#[test]
fn the_tanks_shell_bursts_where_it_was_aimed_and_the_next_waits_for_it_to_load() {
    // A wall 90 m off, a little to the left; aimed high up on it, and low
    // (its gun near enough level).
    for pitch in [0.1, 0.0] {
        bursts_where_aimed(pitch);
    }
}

fn bursts_where_aimed(pitch: f32) {
    let wall = block(Vec3::new(-60.0, 0.0, -91.0), Vec3::new(60.0, 40.0, -90.0));
    let (mut w, e) = in_a_tank(0.2, pitch, wall);
    frames(&mut w, &[], 60);
    let (eye, dir) = w.resource::<Player>().sight();
    let at = eye + dir * ((90.0 + eye.z) / -dir.z);
    w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
    let burst = firing(&mut w, &[], 1);
    assert!(burst.is_empty());
    let ride = w.get::<Ride>(e).unwrap();
    assert!(ride.loading > CANNON.0 - 0.1 && ride.v.recoil > 0.2 && ride.flashes[1].1 > 0.0, "loading {}", ride.loading);
    let burst = firing(&mut w, &[], 90);
    let [(k, blast)] = burst[..] else { panic!("{burst:?}") };
    assert!(blast.at.distance(at) < 0.5 && blast.radius > crate::explosives::ROCKET.2 && !blast.splat, "burst at {}, aimed at {at}", blast.at);
    assert!((40..80).contains(&k), "after {k} frames");
    assert!(blast.by == Who::Player && w.get::<Ride>(e).unwrap().v.recoil < 0.01);
    // Held, the next goes as soon as it's loaded: one each time.
    let more = firing(&mut w, &[], (CANNON.0 * 60.0 * 2.0) as usize);
    assert_eq!(more.len(), 2, "{more:?}");
}

#[test]
fn what_the_tank_fires_starts_clear_of_its_own_barrel_however_thats_laid_and_it_goes() {
    // Standing, backing up looking ahead, and driving on looking back.
    for (yaw, keys) in [(0.0, &[][..]), (0.0, &[KeyCode::KeyS][..]), (PI, &[KeyCode::KeyW][..])] {
        let (mut w, e) = in_a_tank(yaw, 0.0, Vec::new());
        frames(&mut w, &[], 180);
        for pitch in [-0.08, -0.04, -0.02, 0.0, 0.02, 0.04, 0.08, 0.2] {
            w.resource_mut::<Player>().pitch = pitch;
            frames(&mut w, keys, 20);
            for k in 0..2 {
                let (from, way) = w.get::<Ride>(e).unwrap().v.muzzle(k);
                let hit = w.resource_mut::<CollisionWorld>().ray_breaking(from, from + way * 4.0, Vec3::ZERO);
                assert!(hit.is_none(), "gun {k}, looking {yaw} and {pitch}, {keys:?}: met {} m on", hit.unwrap().t * 4.0);
            }
        }
    }
}

#[test]
fn the_tanks_shell_goes_off_on_this_side_of_a_wall_its_barrel_is_through() {
    // Right up against a wall: its gun through it.
    let (mut w, _) = in_a_tank(0.0, 0.0, block(Vec3::new(-9.0, 0.0, -3.0), Vec3::new(9.0, 5.0, -2.7)));
    w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
    let burst = firing(&mut w, &[], 6);
    assert!(matches!(burst[..], [(_, b)] if (b.at.z + 2.5).abs() < 0.3), "{burst:?}");
}

#[test]
fn the_tanks_machine_gun_fires_beside_its_cannon() {
    let (mut w, e) = in_a_tank(0.0, 0.0, Vec::new());
    let mut shots = 0;
    for _ in 0..60 {
        let was = w.get::<Ride>(e).unwrap().reload;
        frame(&mut w, &[KeyCode::Space]);
        let ride = w.get::<Ride>(e).unwrap();
        shots += (ride.reload > was) as usize;
        assert!(ride.loading == 0.0 && ride.gun == 0 && !ride.controls.handbrake);
    }
    assert!((8..=11).contains(&shots), "{shots} shots in a second");
}

#[test]
fn a_creature_in_the_tank_shells_those_far_off_and_guns_down_those_near() {
    let (mut w, e) = by_a(Kind::Tank, 8.0, 8.0, Vec::new());
    let who = walker_by(&mut w, (-2.0, 0.4), e, true);
    let mut frames_in = 0;
    while !(brain(&mut w, who).vehicle == Some(e) && w.get::<Ride>(e).unwrap().crew.iter().any(|c| c.boarding.is_none())) {
        frame(&mut w, &[]);
        frames_in += 1;
        assert!(frames_in < 300, "never in");
    }
    for (off, shells) in [(40.0, true), (8.0, false)] {
        let target = Vec3::new(3.0, 1.0, -off);
        {
            let mut b = brain(&mut w, who);
            b.alert(Who::Player);
            b.focus = Some(target);
        }
        w.resource_mut::<crate::enemies::Attacks>().0.clear();
        frames(&mut w, &[], 260);
        let fired = std::mem::take(&mut w.resource_mut::<crate::enemies::Attacks>().0);
        let shelled: Vec<(Vec3, Vec3)> = fired
            .iter()
            .filter_map(|(_, _, a)| match a {
                crate::enemies::Attack::Shell { kind: ShellKind::Cannon, from, vel, .. } => Some((*from, *vel)),
                _ => None,
            })
            .collect();
        if shells {
            assert!((1..=2).contains(&shelled.len()) && shelled.len() == fired.len(), "{} m off: {fired:?}", off);
            for (from, vel) in shelled {
                // (Where it is as it goes by them, fallen as it goes.)
                let t = (target - from).dot(vel) / vel.length_squared();
                let by = from + vel * t - Vec3::Y * (0.5 * crate::explosives::CANNON.1 * t * t);
                assert!(by.distance(target) < 2.5, "went by at {by}");
            }
        } else {
            assert!(shelled.is_empty() && fired.len() >= 6, "{off} m off: {} shells of {} shots", shelled.len(), fired.len());
        }
    }
}

#[test]
fn the_tank_takes_far_more_than_the_sedan_and_blows_up_like_it() {
    // As many rockets as it takes.
    let settings = PlayerSettings::default();
    let rockets = |kind: Kind| {
        let (mut w, e) = wearing_a(kind, 1.0, false, Vec3::new(60.0, 0.8, 0.0));
        let mut n = 0;
        while w.get::<Ride>(e).unwrap().health > 0.0 {
            w.get_mut::<Ride>(e).unwrap().harm(settings.rocket_damage * 1.5, &settings);
            n += 1;
            assert!(n < 1000);
        }
        n
    };
    let (sedan, tank) = (rockets(Kind::Sedan), rockets(Kind::Tank));
    assert!(tank > sedan * 3 && tank < 40, "{tank} for the tank, {sedan} for the sedan");
}
