//! The valley (a preset): a long green valley between two ridges, closed
//! at both ends by hills, with a base at each end: blue at the north,
//! where you start, red at the south, where the goal is. Each base is a
//! walled compound, its gate facing up the valley, a tower at each corner,
//! a headquarters to go into (up onto its roof) and a flag.
//!
//! Three ways from one to the other: the road along the valley floor,
//! winding, over the stream that crosses the middle by a bridge; a path
//! along the lower western slope, through the forest; and a trail that
//! climbs the eastern ridge and runs along its crest, with the view.

use std::f32::consts::{PI, TAU};

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::interior::{self, FLATS_GLASS, Finish, Shell};
use super::mesh::{Builder, Mat, TreeKind, Uv, Walls, at, mix, ngon, rand, scale, srgb, tree, vary};
use super::noise::perlin;
use super::{NavGraph, World, finish, plural};
use crate::maze::Rng;

/// Half the map's size, the grid's step.
const HALF: f32 = 320.0;
const STEP: f32 = 2.5;
/// The valley floor's height, the bases', the water's.
const FLOOR: f32 = 5.0;
const BASE_Y: f32 = 6.0;
const WATER: f32 = 1.6;
/// The bases: where (z: north negative), how big (half), their walls.
const BASE_Z: f32 = 232.0;
const COMPOUND: f32 = 28.0;
const WALL: (f32, f32) = (1.0, 4.5);
const GATE: f32 = 10.0;

/// The two sides.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Team {
    Blue,
    Red,
}

impl Team {
    fn color(self) -> LinearRgba {
        match self {
            Team::Blue => srgb(0.18, 0.36, 0.86),
            Team::Red => srgb(0.86, 0.2, 0.17),
        }
    }

    /// Its base's middle, and which way its gate faces (towards the other).
    fn base(self) -> (Vec2, Vec2) {
        match self {
            Team::Blue => (Vec2::new(0.0, -BASE_Z), Vec2::Y),
            Team::Red => (Vec2::new(0.0, BASE_Z), Vec2::NEG_Y),
        }
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where the road is across the valley, `z` along it (out of each base's
/// gate, straight at first).
fn road_x(z: f32) -> f32 {
    22.0 * (z / 85.0 + 0.5).sin() * smoothstep(204.0, 170.0, z.abs())
}

/// Where the stream is along the valley, `x` across it.
fn stream_z(x: f32) -> f32 {
    14.0 * (x / 55.0).sin()
}

/// The ways from base to base (the road, the forest path, the ridge
/// trail), as points in plan, and how wide each is.
fn ways() -> Vec<(Vec<Vec2>, f32)> {
    let road: Vec<Vec2> = (0..=41).map(|k| -204.0 + k as f32 * 10.2).map(|z| Vec2::new(road_x(z), z)).collect();
    let mut forest = vec![Vec2::new(0.0, -198.0), Vec2::new(-30.0, -190.0), Vec2::new(-70.0, -176.0)];
    forest.extend((0..=30).map(|k| -160.0 + k as f32 * 320.0 / 30.0).map(|z| Vec2::new(-96.0 + 12.0 * (z / 60.0).sin(), z)));
    forest.extend([Vec2::new(-70.0, 176.0), Vec2::new(-30.0, 190.0), Vec2::new(0.0, 198.0)]);
    let mut ridge = vec![Vec2::new(0.0, -198.0), Vec2::new(40.0, -201.0), Vec2::new(80.0, -207.0), Vec2::new(118.0, -199.0), Vec2::new(142.0, -178.0)];
    ridge.extend((1..=17).map(|k| -178.0 + k as f32 * 356.0 / 18.0).map(|z| Vec2::new(152.0 + 6.0 * (z / 45.0).sin(), z)));
    ridge.extend([Vec2::new(142.0, 178.0), Vec2::new(118.0, 199.0), Vec2::new(80.0, 207.0), Vec2::new(40.0, 201.0), Vec2::new(0.0, 198.0)]);
    vec![(road, 7.0), (forest, 3.5), (ridge, 3.0)]
}

/// How far `p` is from the polyline `line`.
fn from_line(p: Vec2, line: &[Vec2]) -> f32 {
    line.windows(2)
        .map(|w| {
            let (a, c) = (w[0], w[1]);
            let t = ((p - a).dot(c - a) / a.distance_squared(c).max(1e-6)).clamp(0.0, 1.0);
            p.distance(a.lerp(c, t))
        })
        .fold(f32::MAX, f32::min)
}

/// The ground's height at `p`.
fn height(p: Vec2, seed: u32) -> f32 {
    let (ax, az) = (p.x.abs(), p.y.abs());
    let mut h = FLOOR + 1.6 * perlin(p / 70.0, seed) + 0.6 * perlin(p / 18.0, seed ^ 3);
    // The ridges either side, the mountains behind them, the hills closing
    // either end.
    h += 52.0 * smoothstep(45.0, 165.0, ax) + 6.0 * perlin(p / 40.0, seed ^ 5) * smoothstep(60.0, 160.0, ax);
    h += 45.0 * smoothstep(175.0, 300.0, ax) + 45.0 * smoothstep(268.0, 315.0, az);
    // The stream's bed, across the floor.
    let ds = (p.y - stream_z(p.x)).abs();
    let bed = smoothstep(7.5, 3.0, ds) * smoothstep(88.0, 62.0, ax);
    h = h + (WATER - 1.3 - h) * bed;
    // The bases, levelled.
    for team in [Team::Blue, Team::Red] {
        let (c, _) = team.base();
        let d = (p - c).abs().max_element();
        h += (BASE_Y - h) * smoothstep(COMPOUND + 22.0, COMPOUND + 6.0, d);
    }
    h
}

pub fn generate() -> Result<World, String> {
    let mut rng = Rng::new(0x7A11E1);
    let seed = 0x5EED;
    let n = (2.0 * HALF / STEP) as usize + 1;
    let ways = ways();
    let grass = srgb(0.38, 0.58, 0.26);
    let forest = srgb(0.25, 0.44, 0.2);
    let rock = srgb(0.5, 0.48, 0.45);
    let dirt = srgb(0.56, 0.46, 0.33);
    let mud = srgb(0.42, 0.38, 0.3);

    // The ground: the grid, coloured by what's there (grass, the forest
    // floor to the west, rock where it's steep, mud by the water, the ways
    // worn into it).
    let mut b = Builder::default();
    let (mut pos, mut normals, mut colors) = (Vec::with_capacity(n * n), Vec::with_capacity(n * n), Vec::with_capacity(n * n));
    for j in 0..n {
        for i in 0..n {
            let p = Vec2::new(-HALF + i as f32 * STEP, -HALF + j as f32 * STEP);
            let y = height(p, seed);
            let e = 0.6;
            let nrm = Vec3::new(height(p - Vec2::X * e, seed) - height(p + Vec2::X * e, seed), 2.0 * e, height(p - Vec2::Y * e, seed) - height(p + Vec2::Y * e, seed)).normalize();
            let woods = smoothstep(40.0, 70.0, -p.x) * smoothstep(175.0, 150.0, -p.x);
            let mut c = mix(grass, forest, woods + 0.25 * perlin(p / 30.0, seed ^ 9));
            c = mix(c, rock, smoothstep(0.84, 0.66, nrm.y));
            c = mix(mud, c, smoothstep(WATER + 0.2, WATER + 1.5, y));
            let worn = ways.iter().map(|(line, w)| smoothstep(w * 0.5 + 1.2, w * 0.5 - 0.3, from_line(p, line))).fold(0.0, f32::max);
            c = mix(c, dirt, worn);
            pos.push(at(p, y));
            normals.push(nrm);
            colors.push(vary(c, &mut rng, 0.03));
        }
    }
    b.grid(Mat::Plain, n, &pos, &normals, &colors, true);
    let water = [Vec3::new(-HALF, WATER, -HALF), Vec3::new(HALF, WATER, -HALF), Vec3::new(HALF, WATER, HALF), Vec3::new(-HALF, WATER, HALF)];
    b.poly(Mat::Water, &water, Vec3::Y, LinearRgba::WHITE, Uv::World, false);

    // The bridge where the road crosses the stream; stepping stones would
    // be wet feet, but the other ways stay out of the water.
    let zc = (-30..=30).map(|k| k as f32).min_by(|a, c| (a - stream_z(road_x(*a))).abs().total_cmp(&(c - stream_z(road_x(*c))).abs())).unwrap_or(0.0);
    let over = Vec2::new(road_x(zc), zc);
    let deck = bridge(&mut b, over, seed);

    // The bases.
    let mut rooms = 0;
    for team in [Team::Blue, Team::Red] {
        rooms += base(&mut b, team, &mut rng);
    }

    // Trees: thick in the western forest, scattered elsewhere; none on the
    // ways, in the bases or in the water.
    let mut trees = 0;
    let spacing = 7.0;
    let k = (2.0 * HALF / spacing) as usize;
    for c in 0..k {
        for a in 0..k {
            let p = Vec2::new(-HALF, -HALF) + (Vec2::new(a as f32, c as f32) + Vec2::new(rand(&mut rng, 0.1, 0.9), rand(&mut rng, 0.1, 0.9))) * spacing;
            let woods = smoothstep(40.0, 70.0, -p.x) * smoothstep(180.0, 150.0, -p.x);
            let chance = 0.05 + 0.6 * woods + 0.1 * smoothstep(120.0, 200.0, p.x.abs());
            if !rng.chance(chance) {
                continue;
            }
            let y = height(p, seed);
            let clear = ways.iter().all(|(line, w)| from_line(p, line) > w * 0.5 + 3.0);
            let in_base = [Team::Blue, Team::Red].iter().any(|t| (p - t.base().0).abs().max_element() < COMPOUND + 8.0);
            if !clear || in_base || y < WATER + 1.0 || y > 95.0 || p.x.abs() > HALF - 10.0 || p.y.abs() > HALF - 10.0 {
                continue;
            }
            let conifer = y > 30.0 || woods > 0.5 && rng.chance(0.6);
            tree(&mut b, at(p, y), rand(&mut rng, 5.0, 10.0), if conifer { TreeKind::Conifer } else { TreeKind::Round }, &mut rng);
            trees += 1;
        }
    }
    // Boulders here and there on the slopes.
    for _ in 0..60 {
        let p = Vec2::new(rand(&mut rng, -HALF + 20.0, HALF - 20.0), rand(&mut rng, -HALF + 20.0, HALF - 20.0));
        if ways.iter().any(|(line, w)| from_line(p, line) < w * 0.5 + 3.0) || p.x.abs() < 40.0 {
            continue;
        }
        let r = rand(&mut rng, 0.8, 2.4);
        let y = height(p, seed);
        let foot = ngon(p, r, 7, rand(&mut rng, 0.0, TAU));
        b.prism(&foot, y - 1.0, y + r * 1.2, Walls { mat: Mat::Stone, color: vary(rock, &mut rng, 0.1), foot: 0.7, facade: None }, Some((Mat::Stone, scale(rock, 1.1))), None, true);
    }

    // The route: each base's middle, out of its gate, along each way.
    let mut nav = NavGraph::default();
    // (Out of a base only by its gate: a node before it, which the ways
    // start from, and one off each of the compound's corners and sides,
    // joined round it, for whoever's outside its walls to go by.)
    let ends: Vec<u32> = [Team::Blue, Team::Red].iter().map(|t| nav.add_node(at(t.base().0, BASE_Y))).collect();
    let gates: Vec<u32> = [Team::Blue, Team::Red]
        .iter()
        .zip(&ends)
        .map(|(t, &middle)| {
            let (c, front) = t.base();
            // (Nearer the walls than any tree stands.)
            let out = COMPOUND + 6.0;
            let ring: Vec<u32> = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0)]
                .iter()
                .map(|(f, s)| c + front * (f * out) + front.perp() * (s * out))
                .map(|p| nav.add_node(at(p, height(p, seed))))
                .collect();
            for k in 0..ring.len() {
                nav.add_edge(ring[k], ring[(k + 1) % ring.len()], Vec::new());
            }
            nav.add_edge(middle, ring[0], Vec::new());
            ring[0]
        })
        .collect();
    for (k, (line, _)) in ways.iter().enumerate() {
        let mut prev = gates[0];
        let mut since = 0.0;
        // (The road over its bridge, not along the stream's bed under it:
        // onto it at one end, along its deck's middle, off it at the other.)
        let reach = BRIDGE.0 + BRIDGE.1 + 1.0;
        let on_bridge = |p: Vec2| k == 0 && (p.y - over.y).abs() < reach + 4.0;
        let mut crossed = false;
        for w in line.windows(2) {
            since += w[0].distance(w[1]);
            if on_bridge(w[1]) {
                if !std::mem::replace(&mut crossed, true) {
                    for (z, y) in [(-reach, None), (0.0, Some(deck)), (reach, None)] {
                        let p = over + Vec2::Y * z;
                        let id = nav.add_node(at(p, y.unwrap_or_else(|| height(p, seed))));
                        nav.add_edge(prev, id, Vec::new());
                        prev = id;
                    }
                    since = 0.0;
                }
                continue;
            }
            // (Not one nearer a base than its gate's.)
            let clear = [Team::Blue, Team::Red].iter().all(|t| (w[1] - t.base().0).abs().max_element() > COMPOUND + 8.0);
            if since >= 18.0 && clear {
                let id = nav.add_node(at(w[1], height(w[1], seed)));
                nav.add_edge(prev, id, Vec::new());
                (prev, since) = (id, 0.0);
            }
        }
        nav.add_edge(prev, gates[1], Vec::new());
    }

    let summary = format!("{:.0} m long", 2.0 * HALF);
    let details = format!(
        "{:.0} m long · a blue base (the start) and a red one (the goal) · the road, the forest path and the ridge trail between them \
         · {} · {} inside the headquarters",
        2.0 * HALF,
        plural(trees, "tree", "trees"),
        plural(rooms, "room", "rooms"),
    );
    // The ways about the headquarters, joined to the road.
    super::floorplan::merge(&mut nav, &mut b);
    let mut world = finish(b, nav, ends[0], Some(ends[1]), summary, details);
    world.water = Some(WATER);
    Ok(world)
}

/// How far along z from its middle a bridge's deck goes, and its ramps.
const BRIDGE: (f32, f32) = (13.0, 4.0);

/// A wooden bridge over the stream at `c` (on the road), along z: how high
/// its deck is.
fn bridge(b: &mut Builder, c: Vec2, seed: u32) -> f32 {
    let planks = srgb(0.55, 0.4, 0.26);
    let span = BRIDGE.0;
    let (a, e) = (c - Vec2::Y * span, c + Vec2::Y * span);
    let deck = height(a, seed).max(height(e, seed)).max(FLOOR) + 0.25;
    let half = 3.5;
    b.post(Mat::Planks, c, Vec2::Y, Vec2::new(span, half), deck - 0.4, deck, planks, true);
    // Ramps down onto the banks at either end.
    for (end, dir) in [(a, -1.0f32), (e, 1.0)] {
        let ground = height(end + Vec2::Y * (dir * BRIDGE.1), seed);
        let (p, q) = (at(end, deck), at(end + Vec2::Y * (dir * BRIDGE.1), ground.min(deck)));
        let side = Vec3::X * half;
        b.poly(Mat::Planks, &[p - side, p + side, q + side, q - side], Vec3::Y, planks, Uv::World, true);
    }
    for x in [-half, half] {
        for k in 0..=6 {
            let z = -span + k as f32 * span / 3.0;
            b.post(Mat::Planks, c + Vec2::new(x, z), Vec2::Y, Vec2::splat(0.12), deck, deck + 1.1, scale(planks, 0.8), true);
        }
        b.post(Mat::Planks, c + Vec2::X * x, Vec2::Y, Vec2::new(span, 0.08), deck + 0.95, deck + 1.1, scale(planks, 0.9), true);
    }
    // Piers down into the water.
    for z in [-span * 0.4, span * 0.4] {
        b.post(Mat::Stone, c + Vec2::Y * z, Vec2::X, Vec2::new(half, 0.6), WATER - 3.0, deck - 0.4, srgb(0.5, 0.5, 0.5), true);
    }
    deck
}

/// A team's base: paving, walls round it with a gate towards the other
/// base, a tower at each corner, the headquarters at the back (to go into),
/// a flag on a pole, crates about the yard. The rooms in it.
fn base(b: &mut Builder, team: Team, rng: &mut Rng) -> usize {
    let (c, front) = team.base();
    let side = front.perp();
    let color = team.color();
    let stone = srgb(0.68, 0.66, 0.62);
    let paving = [c - front * COMPOUND - side * COMPOUND, c - front * COMPOUND + side * COMPOUND, c + front * COMPOUND + side * COMPOUND, c + front * COMPOUND - side * COMPOUND];
    b.poly(Mat::Stone, &paving.map(|p| at(p, BASE_Y + 0.02)), Vec3::Y, srgb(0.6, 0.58, 0.54), Uv::World, false);
    let (thick, high) = WALL;
    let edge = COMPOUND - thick * 0.5;
    // Walls: the back and the sides whole; the front either side of the gate.
    let wall = |b: &mut Builder, mid: Vec2, along: Vec2, len: f32| {
        b.post(Mat::Brick, mid, along, Vec2::new(len * 0.5, thick * 0.5), BASE_Y - 1.0, BASE_Y + high, stone, true);
        // The team's colour along the top, and battlements.
        b.post(Mat::Plain, mid, along, Vec2::new(len * 0.5, thick * 0.5 + 0.02), BASE_Y + high - 0.6, BASE_Y + high - 0.3, color, false);
        let teeth = (len / 2.0) as i32;
        for k in 0..teeth {
            if k % 2 == 0 {
                let p = mid + along * (-len * 0.5 + (k as f32 + 0.5) * len / teeth as f32);
                b.post(Mat::Brick, p, along, Vec2::new(len / teeth as f32 * 0.5, thick * 0.5), BASE_Y + high, BASE_Y + high + 0.7, stone, true);
            }
        }
    };
    wall(b, c - front * edge, side, COMPOUND * 2.0);
    wall(b, c - side * edge, front, COMPOUND * 2.0);
    wall(b, c + side * edge, front, COMPOUND * 2.0);
    let piece = COMPOUND - GATE * 0.5;
    for s in [-1.0f32, 1.0] {
        wall(b, c + front * edge + side * (s * (GATE * 0.5 + piece * 0.5)), side, piece);
    }
    // The towers at the corners, their tops in the team's colour.
    for (fs, ss) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let p = c + front * (fs * edge) + side * (ss * edge);
        b.post(Mat::Brick, p, front, Vec2::splat(3.0), BASE_Y - 1.0, BASE_Y + 11.0, scale(stone, 0.95), true);
        b.post(Mat::Plain, p, front, Vec2::splat(3.3), BASE_Y + 11.0, BASE_Y + 12.2, color, true);
    }
    // Gateposts with the team's colour.
    for s in [-1.0f32, 1.0] {
        let p = c + front * edge + side * (s * (GATE * 0.5 + 0.6));
        b.post(Mat::Plain, p, front, Vec2::splat(0.8), BASE_Y, BASE_Y + high + 1.5, color, true);
    }
    // The headquarters, at the back, its door facing the gate.
    let (w, dep) = (20.0, 13.0);
    let o = c - front * (edge - 3.0 - dep) - side * (w * 0.5);
    let hq = Shell {
        o: o + side * w,
        d: -side,
        n: -front,
        w,
        dep,
        storeys: 2,
        storey: 3.4,
        base: BASE_Y,
        outside: Walls { mat: Mat::Flats, color: mix(srgb(0.86, 0.85, 0.82), color, 0.18), foot: 0.8, facade: Some((3.2, 3.4)) },
        glazing: Some(FLATS_GLASS),
        plaster: srgb(0.9, 0.9, 0.88),
        floor: (Mat::Concrete, srgb(0.5, 0.5, 0.52)),
        finish: Finish::PLAIN,
        flat_roof: Some((Mat::Plain, scale(color, 0.8))),
        door_side: 0,
        wide_door: false,
        stairs: true,
    };
    let mark = b.mark();
    let planned = interior::plan(&hq, rng);
    let rooms = planned.census().0;
    super::city::put(b, planned);
    super::city::raise(b, mark);
    // The flag, on a pole in the yard.
    let pole = c - front * 2.0 + side * 9.0;
    b.post(Mat::Plain, pole, front, Vec2::splat(0.12), BASE_Y, BASE_Y + 16.0, srgb(0.85, 0.85, 0.85), true);
    let top = at(pole, BASE_Y + 15.6);
    let fly = at(side, 0.0) * 4.0;
    let flag = [top, top + fly, top + fly - Vec3::Y * 2.6, top - Vec3::Y * 2.6];
    for want in [at(front, 0.0), at(-front, 0.0)] {
        b.poly(Mat::Plain, &flag, want, color, Uv::World, false);
    }
    // Crates about the yard, in twos and threes, for cover.
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU + rand(rng, -0.2, 0.2);
        let p = c + Vec2::from_angle(a) * rand(rng, 12.0, 19.0);
        let s = rand(rng, 0.6, 0.9);
        for j in 0..1 + rng.below(3) {
            let q = p + Vec2::from_angle(a + PI * 0.5) * (j as f32 * s * 2.1);
            // (None in the way from the yard's middle to the gate.)
            if (q - c).dot(side).abs() < s + 1.5 && (q - c).dot(front) > 0.0 {
                continue;
            }
            b.post(Mat::Planks, q, Vec2::from_angle(a), Vec2::splat(s), BASE_Y, BASE_Y + s * 2.0, srgb(0.62, 0.46, 0.28), true);
        }
    }
    rooms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ways_stay_out_of_the_water_and_the_bases_are_level() {
        let seed = 0x5EED;
        for (line, _) in ways() {
            for w in line.windows(2) {
                for k in 0..10 {
                    let p = w[0].lerp(w[1], k as f32 / 10.0);
                    // (But the road, over the bridge.)
                    if (p.y - stream_z(p.x)).abs() < 16.0 && p.x.abs() < 40.0 {
                        continue;
                    }
                    assert!(height(p, seed) > WATER + 0.3, "{p} is under water");
                }
            }
        }
        for team in [Team::Blue, Team::Red] {
            let (c, _) = team.base();
            for d in [Vec2::ZERO, Vec2::new(20.0, 20.0), Vec2::new(-25.0, 10.0)] {
                assert!((height(c + d, seed) - BASE_Y).abs() < 0.05);
            }
        }
        let w = generate().expect("valley");
        assert!(w.route > 400.0, "{}", w.route);
    }

    /// The ways out of doors run past the compounds' walls and towers, not
    /// through them (out of a base by its gate): nothing that can't be
    /// walked up stands across any of them at the height of a body's
    /// middle.
    #[test]
    fn no_way_goes_through_a_wall() {
        let w = generate().expect("valley");
        let mut world = crate::collision::CollisionWorld::new(w.collision.clone(), w.cell);
        let mut checked = 0;
        for e in w.nav.edges.iter().filter(|e| !w.nav.indoor[e.a as usize] && !w.nav.indoor[e.b as usize]) {
            let points: Vec<Vec3> = std::iter::once(w.nav.nodes[e.a as usize]).chain(e.via.iter().copied()).chain(std::iter::once(w.nav.nodes[e.b as usize])).collect();
            for p in points.windows(2) {
                let hit = world.ray(p[0] + Vec3::Y * 0.9, p[1] + Vec3::Y * 0.9);
                assert!(hit.is_none_or(|h| h.normal.y > 0.5), "from {} to {}: {hit:?}", p[0], p[1]);
            }
            checked += 1;
        }
        assert!(checked > 80, "{checked}");
    }
}
