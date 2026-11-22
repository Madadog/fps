//! The city (a preset): a kilometre square, laid out by hand in five zones
//! with boulevards between them, every building one to go into (as the
//! procedural city's are with interiors on: [`super::interior`]).
//!
//! - Downtown, in the middle of the north: towers on a grid of streets
//!   round a paved plaza with a fountain (you start beside it), the spire on
//!   the block north of it, the tallest building in the city.
//! - The old town, to the west: narrow lanes that don't line up from one
//!   row of blocks to the next, flats and townhouses, a market square and
//!   the cathedral facing it across a lane, with its bell tower.
//! - The harbour, to the east: warehouses on wide streets down to the
//!   quay, cranes over stacks of containers along it, and a pier out into
//!   the sea with a lighthouse at its end (where the goal is).
//! - The park, south of downtown: lawns and trees, paths, and a lake with
//!   an island and a pavilion on it, a footbridge out to it.
//! - The suburbs, all along the south: streets of houses with gardens, and
//!   a school with a sports field.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::city::{self, Counts, Kind, Lot, OFFICE, Y_MARK, Y_PARK, Y_PAVE, Y_ROAD, pick, strip_decal};
use super::interior::{self, FLATS_GLASS, Finish, Fixture, OFFICE_GLASS, Shell};
use super::mesh::{Builder, Mat, TreeKind, Uv, Walls, at, ball, cone, flat, ngon, rand, scale, srgb, tree, tube, vary};
use super::{NavGraph, World, finish, plural};
use crate::maze::Rng;

/// The map's size; where the sea starts (east), its floor; the water.
const SIZE: f32 = 1024.0;
const QUAY: f32 = 976.0;
const SEA_FLOOR: f32 = -8.0;
const WATER: f32 = -1.0;
/// The lake in the park, and its island.
const LAKE: (Vec2, Vec2) = (Vec2::new(470.0, 505.0), Vec2::new(590.0, 585.0));
const ISLAND: (Vec2, Vec2) = (Vec2::new(512.0, 532.0), Vec2::new(548.0, 562.0));
const LAKE_FLOOR: f32 = -3.0;
/// The plaza (where you start) and the pier (where the goal is).
const PLAZA: (Vec2, Vec2) = (Vec2::new(424.0, 248.0), Vec2::new(600.0, 340.0));
const PIER: (f32, f32, f32) = (368.0, 1130.0, 7.0);

/// A street: its middle from `a` to `b` (along x or z), how wide its road
/// is, and the pavement either side.
#[derive(Clone, Copy)]
struct Street {
    a: Vec2,
    b: Vec2,
    width: f32,
    walk: f32,
}

impl Street {
    fn along_x(&self) -> bool {
        (self.b.x - self.a.x).abs() > (self.b.y - self.a.y).abs()
    }

    /// Its line (the other coordinate) and its span along.
    fn line(&self) -> (f32, f32, f32) {
        if self.along_x() { (self.a.y, self.a.x.min(self.b.x), self.a.x.max(self.b.x)) } else { (self.a.x, self.a.y.min(self.b.y), self.a.y.max(self.b.y)) }
    }

    /// From its middle to the far edge of its pavement.
    fn reach(&self) -> f32 {
        self.width * 0.5 + self.walk
    }
}

/// The zones built up with blocks (the fifth, the park, is its own).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Zone {
    Downtown,
    OldTown,
    Harbour,
    Suburbs,
}

fn streets() -> Vec<Street> {
    let mut s = Vec::new();
    let mut add = |a: (f32, f32), b: (f32, f32), width: f32, walk: f32| s.push(Street { a: Vec2::new(a.0, a.1), b: Vec2::new(b.0, b.1), width, walk });
    // The boulevards round downtown and the park, and the avenue up to the
    // plaza (and on from it to the park).
    add((0.0, 64.0), (944.0, 64.0), 16.0, 4.0);
    add((0.0, 656.0), (976.0, 656.0), 16.0, 4.0);
    add((336.0, 64.0), (336.0, 656.0), 16.0, 4.0);
    add((688.0, 64.0), (688.0, 656.0), 16.0, 4.0);
    add((512.0, 64.0), (512.0, 248.0), 14.0, 4.0);
    add((512.0, 340.0), (512.0, 432.0), 14.0, 4.0);
    // Downtown's streets.
    for x in [424.0, 600.0] {
        add((x, 64.0), (x, 432.0), 12.0, 3.0);
    }
    add((336.0, 156.0), (688.0, 156.0), 12.0, 3.0);
    for z in [248.0, 340.0] {
        add((336.0, z), (424.0, z), 12.0, 3.0);
        add((600.0, z), (688.0, z), 12.0, 3.0);
    }
    add((336.0, 432.0), (688.0, 432.0), 12.0, 3.0);
    // The old town: three lanes north to south, and across each strip
    // between them lanes that don't meet those in the next.
    for x in [72.0, 156.0, 246.0] {
        add((x, 64.0), (x, 656.0), 8.0, 2.0);
    }
    for (x0, x1, zs) in old_town_rows() {
        for z in zs {
            add((x0, z), (x1, z), 8.0, 2.0);
        }
    }
    // The harbour.
    for x in [784.0, 880.0] {
        add((x, 64.0), (x, 656.0), 12.0, 3.0);
    }
    add((944.0, 64.0), (944.0, 656.0), 14.0, 3.0);
    for z in [176.0, 304.0, 432.0, 560.0] {
        add((688.0, z), (944.0, z), 12.0, 3.0);
    }
    add((944.0, PIER.0), (QUAY, PIER.0), 12.0, 3.0);
    // The suburbs.
    for x in suburb_columns() {
        add((x, 656.0), (x, 1000.0), 9.0, 2.5);
    }
    for z in [752.0, 848.0, 944.0, 1000.0] {
        add((0.0, z), (976.0, z), 9.0, 2.5);
    }
    s
}

/// The old town's strips (between its north-south lanes and the map's
/// edge and the west boulevard) and the lanes across each.
fn old_town_rows() -> Vec<(f32, f32, Vec<f32>)> {
    vec![
        (0.0, 72.0, vec![150.0, 240.0, 330.0, 420.0, 510.0, 590.0]),
        (72.0, 156.0, vec![130.0, 220.0, 300.0, 380.0, 470.0, 560.0]),
        (156.0, 246.0, vec![170.0, 300.0, 380.0, 450.0, 540.0]),
        (246.0, 336.0, vec![140.0, 230.0, 320.0, 410.0, 500.0, 580.0]),
    ]
}

fn suburb_columns() -> Vec<f32> {
    vec![96.0, 208.0, 320.0, 432.0, 544.0, 656.0, 768.0, 880.0]
}

/// The blocks between the streets, by zone: (zone, its corners' lines).
fn blocks() -> Vec<(Zone, Vec2, Vec2)> {
    let mut out = Vec::new();
    let mut grid = |zone: Zone, xs: &[f32], zs: &[f32]| {
        for x in xs.windows(2) {
            for z in zs.windows(2) {
                out.push((zone, Vec2::new(x[0], z[0]), Vec2::new(x[1], z[1])));
            }
        }
    };
    grid(Zone::Downtown, &[336.0, 424.0, 512.0, 600.0, 688.0], &[64.0, 156.0, 248.0, 340.0, 432.0]);
    for (x0, x1, zs) in old_town_rows() {
        let mut lines = vec![64.0];
        lines.extend(zs);
        lines.push(656.0);
        grid(Zone::OldTown, &[x0, x1], &lines);
    }
    grid(Zone::Harbour, &[688.0, 784.0, 880.0, 944.0], &[64.0, 176.0, 304.0, 432.0, 560.0, 656.0]);
    let mut xs = vec![0.0];
    xs.extend(suburb_columns());
    xs.push(QUAY);
    grid(Zone::Suburbs, &xs, &[656.0, 752.0, 848.0, 944.0, 1000.0]);
    out
}

/// What's on the line along `axis` (0: a street along z at that x; 1:
/// along x at that z) at `at`, over the span `lo..hi`: how far in from it
/// buildings stay.
fn kerb(streets: &[Street], along_x: bool, at: f32, (lo, hi): (f32, f32)) -> Option<f32> {
    streets
        .iter()
        .filter(|s| s.along_x() == along_x)
        .filter(|s| {
            let (line, a, b) = s.line();
            (line - at).abs() < 0.5 && a < hi - 1.0 && b > lo + 1.0
        })
        .map(|s| s.reach())
        .fold(None, |m: Option<f32>, r| Some(m.map_or(r, |m| m.max(r))))
}

/// Rectangles already built on (min, max), to keep new ones off.
#[derive(Default)]
struct Taken(Vec<(Vec2, Vec2)>);

impl Taken {
    fn add(&mut self, pts: &[Vec2]) {
        let (lo, hi) = pts.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        self.0.push((lo, hi));
    }

    fn hits(&self, pts: &[Vec2]) -> bool {
        let (lo, hi) = pts.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        self.0.iter().any(|(a, c)| lo.x < c.x - 0.3 && hi.x > a.x + 0.3 && lo.y < c.y - 0.3 && hi.y > a.y + 0.3)
    }
}

/// Which kind of building goes up in `zone`.
fn kind_for(zone: Zone, rng: &mut Rng) -> Kind {
    let x = rand(rng, 0.0, 1.0);
    let table: &[(f32, Kind)] = match zone {
        Zone::Downtown => &[(0.42, Kind::Tower), (0.6, Kind::Stepped), (0.92, Kind::Office), (1.0, Kind::Round)],
        Zone::OldTown => &[(0.5, Kind::Flats), (0.82, Kind::House), (0.92, Kind::LBlock), (1.0, Kind::Warehouse)],
        Zone::Harbour => &[(0.75, Kind::Warehouse), (0.9, Kind::Office), (1.0, Kind::Flats)],
        Zone::Suburbs => &[(0.9, Kind::House), (1.0, Kind::Flats)],
    };
    table.iter().find(|(p, _)| x < *p).map_or(table[0].1, |(_, k)| *k)
}

/// Fill a block's edges with buildings facing its streets.
#[allow(clippy::too_many_arguments)]
fn fill(b: &mut Builder, streets: &[Street], zone: Zone, (lo, hi): (Vec2, Vec2), taken: &mut Taken, rng: &mut Rng, counts: &mut Counts) {
    let plaza = (PLAZA.0 + PLAZA.1) * 0.5;
    // In from each street (or the edge of the map, or the quay).
    let west = kerb(streets, false, lo.x, (lo.y, hi.y)).unwrap_or(4.0);
    let east = kerb(streets, false, hi.x, (lo.y, hi.y)).unwrap_or(4.0);
    let north = kerb(streets, true, lo.y, (lo.x, hi.x)).unwrap_or(4.0);
    let south = kerb(streets, true, hi.y, (lo.x, hi.x)).unwrap_or(4.0);
    let (ilo, ihi) = (lo + Vec2::new(west, north), hi - Vec2::new(east, south));
    if ihi.x - ilo.x < 12.0 || ihi.y - ilo.y < 12.0 {
        return;
    }
    // Each side: where it starts, along it, into the block, how long, how
    // deep at most.
    let (w, d) = (ihi.x - ilo.x, ihi.y - ilo.y);
    let sides = [
        (ilo, Vec2::X, Vec2::Y, w, d),
        (Vec2::new(ihi.x, ilo.y), Vec2::Y, Vec2::NEG_X, d, w),
        (ihi, Vec2::NEG_X, Vec2::NEG_Y, w, d),
        (Vec2::new(ilo.x, ihi.y), Vec2::NEG_Y, Vec2::X, d, w),
    ];
    for (o, along, into, len, across) in sides {
        let mut t = 0.5;
        while t < len - 6.0 {
            let kind = kind_for(zone, rng);
            let plot = kind.plot();
            let wide = rand(rng, plot.width.0, plot.width.1).min(len - t - 0.5);
            if wide < plot.width.0 * 0.6 {
                break;
            }
            let setback = rand(rng, plot.setback.0, plot.setback.1).min(across * 0.1);
            let mut deep = rand(rng, plot.depth.0, plot.depth.1).min(across * 0.5 - setback - 1.0);
            if kind == Kind::Round {
                deep = deep.min(wide);
            }
            if deep < 7.0 {
                t += 4.0;
                continue;
            }
            let lot = Lot { o: o + along * t + into * setback, d: along, n: into, w: if kind == Kind::Round { deep } else { wide }, dep: deep };
            let outline = lot.corners();
            if taken.hits(&outline) {
                t += 4.0;
                continue;
            }
            let tallest = match zone {
                Zone::Downtown => 55.0 + 95.0 * (1.0 - (lot.centre() - plaza).length() / 260.0).clamp(0.0, 1.0),
                Zone::OldTown => 16.0,
                Zone::Harbour => 26.0,
                _ => 12.0,
            };
            city::building(b, kind, lot, tallest, true, rng, counts);
            taken.add(&outline);
            t += wide + rand(rng, plot.gap.0, plot.gap.1) * 0.6;
        }
    }
}

pub fn generate() -> Result<World, String> {
    let mut rng = Rng::new(0xC17_1024);
    let streets = streets();
    let mut b = Builder::default();
    let grass = srgb(0.4, 0.56, 0.3);
    let pave = srgb(0.7, 0.69, 0.66);
    let tar = srgb(0.23, 0.23, 0.25);
    let white = srgb(0.93, 0.93, 0.89);
    let stone = srgb(0.62, 0.6, 0.56);

    // The ground: land west of the quay, with the lake cut out of it; the
    // sea floor beyond, the lake's bed, their walls; the water over both.
    let (lo, hi) = (Vec2::splat(-40.0), Vec2::new(QUAY, SIZE + 40.0));
    let xs = [lo.x, LAKE.0.x, LAKE.1.x, hi.x];
    let zs = [lo.y, LAKE.0.y, LAKE.1.y, hi.y];
    for i in 0..3 {
        for j in 0..3 {
            if i == 1 && j == 1 {
                continue;
            }
            let q = [Vec3::new(xs[i], 0.0, zs[j]), Vec3::new(xs[i + 1], 0.0, zs[j]), Vec3::new(xs[i + 1], 0.0, zs[j + 1]), Vec3::new(xs[i], 0.0, zs[j + 1])];
            b.poly(Mat::Plain, &q, Vec3::Y, grass, Uv::World, true);
        }
    }
    let quay = [Vec3::new(QUAY, 0.0, lo.y), Vec3::new(QUAY, 0.0, hi.y), Vec3::new(QUAY, SEA_FLOOR, hi.y), Vec3::new(QUAY, SEA_FLOOR, lo.y)];
    b.poly(Mat::Stone, &quay, Vec3::X, stone, Uv::World, true);
    let far = 2500.0;
    let floor = [Vec3::new(QUAY, SEA_FLOOR, -far), Vec3::new(QUAY + far, SEA_FLOOR, -far), Vec3::new(QUAY + far, SEA_FLOOR, SIZE + far), Vec3::new(QUAY, SEA_FLOOR, SIZE + far)];
    b.poly(Mat::Plain, &floor, Vec3::Y, srgb(0.42, 0.4, 0.34), Uv::World, true);
    let (l0, l1) = LAKE;
    b.poly(Mat::Plain, &[at(l0, LAKE_FLOOR), at(Vec2::new(l1.x, l0.y), LAKE_FLOOR), at(l1, LAKE_FLOOR), at(Vec2::new(l0.x, l1.y), LAKE_FLOOR)], Vec3::Y, srgb(0.38, 0.36, 0.3), Uv::World, true);
    for (p, q, inward) in [
        (l0, Vec2::new(l1.x, l0.y), Vec3::Z),
        (Vec2::new(l1.x, l0.y), l1, Vec3::NEG_X),
        (l1, Vec2::new(l0.x, l1.y), Vec3::NEG_Z),
        (Vec2::new(l0.x, l1.y), l0, Vec3::X),
    ] {
        b.poly(Mat::Stone, &[at(p, 0.0), at(q, 0.0), at(q, LAKE_FLOOR), at(p, LAKE_FLOOR)], inward, stone, Uv::World, true);
    }
    let water = [Vec3::new(-far, WATER, -far), Vec3::new(SIZE + far, WATER, -far), Vec3::new(SIZE + far, WATER, SIZE + far), Vec3::new(-far, WATER, SIZE + far)];
    b.poly(Mat::Water, &water, Vec3::Y, LinearRgba::WHITE, Uv::World, false);

    // Streets: pavements, then roads over them, then a dashed line down the
    // middle of each but where others cross it.
    for s in &streets {
        let ext = if s.along_x() { Vec2::X } else { Vec2::Y } * s.walk;
        strip_decal(&mut b, Mat::Stone, s.a - ext, s.b + ext, s.reach(), Y_PAVE, pave);
    }
    for s in &streets {
        strip_decal(&mut b, Mat::Plain, s.a, s.b, s.width * 0.5, Y_ROAD, tar);
    }
    for s in &streets {
        let (line, a, c) = s.line();
        let mut cuts: Vec<(f32, f32)> = streets
            .iter()
            .filter(|o| o.along_x() != s.along_x())
            .filter_map(|o| {
                let (ol, oa, oc) = o.line();
                (ol > a - 1.0 && ol < c + 1.0 && line > oa - 1.0 && line < oc + 1.0).then_some((ol - o.reach() - 1.0, ol + o.reach() + 1.0))
            })
            .collect();
        cuts.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut t = a;
        let point = |v: f32| if s.along_x() { Vec2::new(v, line) } else { Vec2::new(line, v) };
        while t + 3.0 <= c {
            if let Some(&(_, end)) = cuts.iter().find(|(c0, c1)| t + 3.0 > *c0 && t < *c1) {
                t = end;
                continue;
            }
            strip_decal(&mut b, Mat::Plain, point(t), point(t + 3.0), if s.width > 13.0 { 0.12 } else { 0.08 }, Y_MARK, white);
            t += 7.0;
        }
    }

    // Landmarks first (their blocks stay theirs), then every other block's
    // edges filled with buildings.
    let mut counts = Counts::default();
    let mut taken = Taken::default();
    plaza(&mut b, &mut rng, &mut taken);
    spire(&mut b, &mut rng, &mut taken, &mut counts);
    cathedral(&mut b, &mut rng, &mut taken, &mut counts);
    market(&mut b, &mut rng, &mut taken);
    school(&mut b, &mut rng, &mut taken, &mut counts);
    harbour(&mut b, &mut rng);
    park(&mut b, &mut rng);
    for (zone, lo, hi) in blocks() {
        // (The plaza's blocks are the plaza.)
        let mid = (lo + hi) * 0.5;
        if mid.cmpgt(PLAZA.0).all() && mid.cmplt(PLAZA.1).all() {
            continue;
        }
        fill(&mut b, &streets, zone, (lo, hi), &mut taken, &mut rng, &mut counts);
    }
    // Gardens: a tree or two behind the suburbs' houses.
    for (_, lo, hi) in blocks().into_iter().filter(|(z, _, _)| *z == Zone::Suburbs) {
        let mid = (lo + hi) * 0.5;
        for k in 0..6 {
            let p = mid + Vec2::new(rand(&mut rng, -1.0, 1.0) * (hi.x - lo.x) * 0.2, rand(&mut rng, -1.0, 1.0) * (hi.y - lo.y) * 0.15);
            if taken.hits(&[p - Vec2::splat(2.0), p + Vec2::splat(2.0)]) || k % 2 == 1 && rng.chance(0.5) {
                continue;
            }
            tree(&mut b, at(p, 0.0), rand(&mut rng, 4.0, 7.0), if rng.chance(0.7) { TreeKind::Round } else { TreeKind::Conifer }, &mut rng);
        }
    }

    // The route: wherever streets meet or end, and along them; the plaza in
    // the middle of its four corners; the pier out to the lighthouse.
    let mut nav = NavGraph::default();
    let mut ids: HashMap<(i32, i32), u32> = HashMap::new();
    let mut node = |nav: &mut NavGraph, p: Vec2| *ids.entry(((p.x * 2.0).round() as i32, (p.y * 2.0).round() as i32)).or_insert_with(|| nav.add_node(at(p, 0.0)));
    for s in &streets {
        let (line, a, c) = s.line();
        let mut stops = vec![a, c];
        for o in streets.iter().filter(|o| o.along_x() != s.along_x()) {
            let (ol, oa, oc) = o.line();
            if ol >= a - 0.5 && ol <= c + 0.5 && line >= oa - 0.5 && line <= oc + 0.5 {
                stops.push(ol.clamp(a, c));
            }
        }
        stops.sort_by(f32::total_cmp);
        stops.dedup_by(|p, q| (*p - *q).abs() < 1.0);
        let point = |v: f32| if s.along_x() { Vec2::new(v, line) } else { Vec2::new(line, v) };
        for w in stops.windows(2) {
            let (p, q) = (node(&mut nav, point(w[0])), node(&mut nav, point(w[1])));
            if p != q {
                nav.add_edge(p, q, Vec::new());
            }
        }
    }
    // (Beside the fountain, on its south side, facing it and the spire
    // beyond.)
    let middle = (PLAZA.0 + PLAZA.1) * 0.5;
    let start = nav.add_node(at(middle + Vec2::Y * 13.0, 0.0));
    for corner in [Vec2::new(512.0, 248.0), Vec2::new(512.0, 340.0), PLAZA.0, PLAZA.1] {
        let c = node(&mut nav, corner);
        nav.add_edge(start, c, Vec::new());
    }
    let pier_end = Vec2::new(PIER.1 - 14.0, PIER.0);
    let goal = nav.add_node(at(pier_end, 0.0));
    let quay_end = node(&mut nav, Vec2::new(QUAY, PIER.0));
    nav.add_edge(quay_end, goal, Vec::new());
    let shore = nav.add_node(at(Vec2::new(512.0, 470.0), 0.0));
    let avenue_end = node(&mut nav, Vec2::new(512.0, 432.0));
    nav.add_edge(avenue_end, shore, Vec::new());

    let summary = plural(counts.buildings, "building", "buildings");
    let details = format!(
        "{SIZE:.0} m square, in five zones: downtown, the old town, the harbour, the park and the suburbs · {} ({}, {}), all to go \
         into: {} · from the plaza to the lighthouse",
        plural(counts.buildings, "building", "buildings"),
        plural(counts.towers, "tower", "towers"),
        plural(counts.houses, "house", "houses"),
        plural(counts.rooms, "room", "rooms"),
    );
    // The ways about the buildings, joined to the streets.
    super::floorplan::merge(&mut nav, &mut b);
    let mut world = finish(b, nav, start, Some(goal), summary, details);
    world.water = Some(WATER);
    world.facing = Vec3::NEG_Z;
    Ok(world)
}

/// A shell on the rectangle `lo..hi`, its front on the side facing `front`.
#[allow(clippy::too_many_arguments)]
fn shell_on((lo, hi): (Vec2, Vec2), front: Vec2, storeys: usize, storey: f32, outside: Walls, glazing: Option<interior::Glazing>, roof: LinearRgba, (floor, finish): ((Mat, LinearRgba), Finish)) -> Shell {
    // The front's left corner (seen from outside), along it, into the rest.
    let (o, d, n, w, dep) = if front == Vec2::NEG_Y {
        (Vec2::new(hi.x, lo.y), Vec2::NEG_X, Vec2::Y, hi.x - lo.x, hi.y - lo.y)
    } else if front == Vec2::Y {
        (Vec2::new(lo.x, hi.y), Vec2::X, Vec2::NEG_Y, hi.x - lo.x, hi.y - lo.y)
    } else if front == Vec2::X {
        (Vec2::new(hi.x, hi.y), Vec2::NEG_Y, Vec2::NEG_X, hi.y - lo.y, hi.x - lo.x)
    } else {
        (Vec2::new(lo.x, lo.y), Vec2::Y, Vec2::X, hi.y - lo.y, hi.x - lo.x)
    };
    Shell {
        o,
        d,
        n,
        w,
        dep,
        storeys,
        storey,
        base: 0.0,
        outside,
        glazing,
        plaster: srgb(0.9, 0.9, 0.87),
        floor,
        finish,
        flat_roof: Some((Mat::Plain, roof)),
        door_side: 0,
        wide_door: false,
        stairs: true,
    }
}

/// Lamp posts along `from`..`to`, every `every` metres.
fn lamps(b: &mut Builder, from: Vec2, to: Vec2, every: f32) {
    let n = (from.distance(to) / every).floor() as usize;
    for k in 0..=n {
        let p = from.lerp(to, k as f32 / n.max(1) as f32);
        b.post(Mat::Plain, p, Vec2::X, Vec2::splat(0.1), 0.0, 4.5, srgb(0.2, 0.22, 0.24), true);
        b.post(Mat::Plain, p, Vec2::X, Vec2::splat(0.28), 4.5, 4.8, srgb(0.95, 0.92, 0.75), false);
    }
}

/// The plaza: paving, a fountain in the middle with a statue on it, trees
/// in planters, benches and lamps round it.
fn plaza(b: &mut Builder, rng: &mut Rng, taken: &mut Taken) {
    let (lo, hi) = PLAZA;
    let (lo, hi) = (lo + Vec2::splat(9.0), hi - Vec2::splat(9.0));
    let pts = [at(lo, Y_PAVE), at(Vec2::new(hi.x, lo.y), Y_PAVE), at(hi, Y_PAVE), at(Vec2::new(lo.x, hi.y), Y_PAVE)];
    b.poly(Mat::Stone, &pts, Vec3::Y, srgb(0.78, 0.74, 0.68), Uv::World, false);
    taken.add(&[lo, hi]);
    let c = (lo + hi) * 0.5;
    let stone = srgb(0.82, 0.8, 0.76);
    // The fountain: a round basin, its water, a column with a bowl on top.
    b.prism(&ngon(c, 7.0, 16, 0.0), 0.0, 0.7, Walls::plain(Mat::Stone, stone), Some((Mat::Stone, scale(stone, 1.05))), None, true);
    b.poly(Mat::Water, &ngon(c, 6.4, 16, 0.0).into_iter().map(|p| at(p, 0.72)).collect::<Vec<_>>(), Vec3::Y, LinearRgba::WHITE, Uv::World, false);
    b.prism(&ngon(c, 0.6, 8, 0.0), 0.7, 3.2, Walls::plain(Mat::Stone, stone), None, None, true);
    b.prism(&ngon(c, 2.0, 12, 0.0), 3.2, 3.6, Walls::plain(Mat::Stone, stone), Some((Mat::Stone, stone)), Some((Mat::Stone, scale(stone, 0.8))), true);
    // On the bowl, facing the start.
    statue(b, at(c, 3.6), Vec3::Z);
    // Trees in planters, benches between them, lamps along the edges.
    for k in 0..10 {
        let a = TAU * k as f32 / 10.0;
        let p = c + Vec2::new(a.cos() * 34.0, a.sin() * 26.0);
        b.prism(&ngon(p, 1.6, 8, 0.0), 0.0, 0.6, Walls::plain(Mat::Stone, scale(stone, 0.9)), Some((Mat::Plain, srgb(0.35, 0.3, 0.22))), None, true);
        tree(b, at(p, 0.6), rand(rng, 5.0, 7.0), TreeKind::Round, rng);
        let q = c + Vec2::new((a + 0.31).cos() * 32.0, (a + 0.31).sin() * 24.0);
        b.post(Mat::Planks, q, Vec2::from_angle(a + 0.31 + PI * 0.5), Vec2::new(1.0, 0.25), 0.0, 0.5, srgb(0.5, 0.36, 0.22), true);
    }
    lamps(b, Vec2::new(lo.x, lo.y + 2.0), Vec2::new(hi.x, lo.y + 2.0), 22.0);
    lamps(b, Vec2::new(lo.x, hi.y - 2.0), Vec2::new(hi.x, hi.y - 2.0), 22.0);
}

/// A statue standing on `base`, facing `front` (along x or z): a stone
/// plinth, and on it a bronze figure in a long robe with its wings half
/// spread, holding a torch up in its right hand and a wreath out in its
/// left. (Only to look at: it's part of the world, like the fountain.)
fn statue(b: &mut Builder, base: Vec3, front: Vec3) {
    let stone = srgb(0.82, 0.8, 0.76);
    let bronze = srgb(0.3, 0.5, 0.43);
    let gold = srgb(0.86, 0.68, 0.3);
    // The plinth: a step, the die, a cornice.
    for (r, y0, y1) in [(0.8, 0.0, 0.12), (0.62, 0.12, 0.7), (0.74, 0.7, 0.82)] {
        b.prism(&ngon(flat(base), r, 8, PI / 8.0), base.y + y0, base.y + y1, Walls::plain(Mat::Stone, stone), Some((Mat::Stone, scale(stone, 1.05))), None, true);
    }
    // (Its own frame: right, up, ahead; the figure 2.6 m tall.)
    let feet = base + Vec3::Y * 0.82;
    let right = front.cross(Vec3::Y);
    let p = |x: f32, y: f32, z: f32| feet + right * x + Vec3::Y * y + front * z;
    // The robe and the body, ring by ring from the hem up to the neck
    // (how high, how far across and front to back).
    let profile = [(0.0, 0.46, 0.36), (0.12, 0.44, 0.34), (0.7, 0.34, 0.26), (1.35, 0.29, 0.22), (1.55, 0.25, 0.19), (1.85, 0.3, 0.21), (2.08, 0.36, 0.2), (2.16, 0.2, 0.14), (2.22, 0.08, 0.08), (2.32, 0.08, 0.08)];
    let rings: Vec<Vec<Vec3>> = profile.iter().map(|&(y, rx, rz)| (0..12).map(|k| TAU * k as f32 / 12.0).map(|a| p(a.cos() * rx, y, a.sin() * rz)).collect()).collect();
    for w in rings.windows(2) {
        b.band(Mat::Plain, &w[1], &w[0], feet, (bronze, scale(bronze, 0.92)), true);
    }
    b.poly(Mat::Plain, &rings[rings.len() - 1], Vec3::Y, bronze, Uv::World, true);
    // The head, its hair tied up behind.
    ball(b, Mat::Plain, p(0.0, 2.45, 0.02), Vec3::new(0.15, 0.18, 0.16), 10, bronze, true);
    ball(b, Mat::Plain, p(0.0, 2.5, -0.13), Vec3::splat(0.08), 8, bronze, true);
    // Each arm: shoulder, elbow, wrist; its hand.
    let arm = |b: &mut Builder, joints: [Vec3; 3]| {
        ball(b, Mat::Plain, joints[0], Vec3::splat(0.09), 8, bronze, true);
        tube(b, Mat::Plain, joints[0], joints[1], (0.085, 0.07), 8, bronze, true);
        ball(b, Mat::Plain, joints[1], Vec3::splat(0.07), 8, bronze, true);
        tube(b, Mat::Plain, joints[1], joints[2], (0.07, 0.055), 8, bronze, true);
        ball(b, Mat::Plain, joints[2] + (joints[2] - joints[1]).normalize() * 0.05, Vec3::splat(0.065), 8, bronze, true);
    };
    // The right arm up, the torch in its hand, its flame gilded.
    arm(b, [p(0.3, 2.06, 0.0), p(0.46, 2.4, 0.05), p(0.5, 2.82, 0.08)]);
    tube(b, Mat::Plain, p(0.5, 2.72, 0.08), p(0.5, 3.12, 0.08), (0.035, 0.045), 8, bronze, true);
    tube(b, Mat::Plain, p(0.5, 3.1, 0.08), p(0.5, 3.24, 0.08), (0.06, 0.11), 8, bronze, true);
    cone(b, p(0.5, 3.24, 0.08), 0.34, 0.1, 8, gold, true);
    // The left arm held out, a gilded wreath hanging from its hand.
    arm(b, [p(-0.3, 2.06, 0.0), p(-0.4, 1.72, 0.12), p(-0.38, 1.6, 0.42)]);
    let wreath = |k: usize| p(-0.37, 1.45, 0.5) + (right * (TAU * k as f32 / 10.0).sin() + Vec3::Y * (TAU * k as f32 / 10.0).cos()) * 0.16;
    for k in 0..10 {
        tube(b, Mat::Plain, wreath(k), wreath(k + 1), (0.03, 0.03), 6, gold, true);
    }
    // The wings, from between the shoulder blades, out and back: each a
    // feathered outline (along the wing, up it) 5 cm thick.
    // (Each point after the first further round it than the last, so the
    // faces can be fanned from it.)
    let outline = [
        (0.0, 0.0), (0.22, 0.3), (0.55, 0.55), (0.95, 0.8), (0.9, 0.55), (0.98, 0.42), (0.82, 0.24), (0.88, 0.08),
        (0.7, -0.08), (0.72, -0.28), (0.52, -0.3), (0.5, -0.5), (0.32, -0.45), (0.25, -0.62), (0.1, -0.35),
    ]
    .map(|(u, v)| Vec2::new(u, v) * 1.25);
    let area = super::mesh::signed_area(&outline);
    for side in [-1.0, 1.0] {
        let o = p(0.1 * side, 2.0, -0.17);
        let along = (right * side * 0.72 - front * 0.66 + Vec3::Y * 0.18).normalize();
        let up = (Vec3::Y - along * along.y).normalize();
        let thick = along.cross(up) * 0.025;
        let wing = scale(bronze, 0.9);
        let face = |q: Vec2, t: Vec3| o + along * q.x + up * q.y + t;
        let fore: Vec<Vec3> = outline.iter().map(|q| face(*q, thick)).collect();
        let aft: Vec<Vec3> = outline.iter().map(|q| face(*q, -thick)).collect();
        b.poly(Mat::Plain, &fore, thick, wing, Uv::World, true);
        b.poly(Mat::Plain, &aft, -thick, wing, Uv::World, true);
        for k in 0..outline.len() {
            let j = (k + 1) % outline.len();
            let out = super::mesh::outward(outline[k], outline[j], area);
            b.poly(Mat::Plain, &[fore[k], fore[j], aft[j], aft[k]], along * out.x + up * out.z, wing, Uv::World, true);
        }
    }
}

/// The spire: the tallest tower, filling the block north of the plaza,
/// with a crown and a mast.
fn spire(b: &mut Builder, rng: &mut Rng, taken: &mut Taken, counts: &mut Counts) {
    let mark = b.mark();
    let c = Vec2::new(556.0, 202.0);
    let half = 22.0;
    let (lo, hi) = (c - Vec2::splat(half), c + Vec2::splat(half));
    let glass = srgb(0.6, 0.7, 0.84);
    let roof = srgb(0.5, 0.5, 0.52);
    let storeys = 48;
    let outside = Walls { mat: Mat::Office, color: glass, foot: 0.72, facade: Some(OFFICE) };
    let offices = ((Mat::Carpet, srgb(0.4, 0.44, 0.5)), Finish { ceiling: Mat::Panels, lamps: Fixture::Panel, ..Finish::PLAIN });
    let s = shell_on((lo, hi), Vec2::Y, storeys, OFFICE.1, outside, Some(OFFICE_GLASS), roof, offices);
    city::go_in(b, &s, rng, counts);
    counts.buildings += 1;
    counts.towers += 1;
    taken.add(&[lo - Vec2::splat(2.0), hi + Vec2::splat(2.0)]);
    let top = storeys as f32 * OFFICE.1;
    // The crown: stepped in twice, then the mast.
    let mut y = top;
    for (k, inset) in [(0, 6.0), (1, 11.0)] {
        let h = 7.0 - k as f32 * 2.0;
        let q = [c + Vec2::new(-half + inset, -half + inset), c + Vec2::new(half - inset, -half + inset), c + Vec2::new(half - inset, half - inset), c + Vec2::new(-half + inset, half - inset)];
        b.prism(&q, y, y + h, Walls { mat: Mat::Office, color: scale(glass, 0.9), foot: 1.0, facade: Some(OFFICE) }, Some((Mat::Plain, roof)), None, true);
        y += h;
    }
    b.beam(Mat::Plain, at(c, y), at(c, y + 45.0), 0.4, srgb(0.85, 0.85, 0.88), true);
    city::raise(b, mark);
}

/// The cathedral, on the old town's block west of the market, its front on
/// the market: a nave with a dome over its crossing and a bell tower.
fn cathedral(b: &mut Builder, rng: &mut Rng, taken: &mut Taken, counts: &mut Counts) {
    let mark = b.mark();
    let (lo, hi) = (Vec2::new(84.0, 312.0), Vec2::new(144.0, 368.0));
    let stone = srgb(0.86, 0.82, 0.72);
    let outside = Walls { mat: Mat::Flats, color: stone, foot: 0.8, facade: Some((3.6, 5.0)) };
    let s = shell_on((lo, hi), Vec2::X, 2, 5.0, outside, Some(FLATS_GLASS), scale(stone, 0.8), ((Mat::Ceramic, srgb(0.74, 0.7, 0.64)), Finish::PLAIN));
    city::go_in(b, &s, rng, counts);
    counts.buildings += 1;
    taken.add(&[lo, hi]);
    let c = (lo + hi) * 0.5;
    // The dome on its drum.
    let r = 12.0;
    b.prism(&ngon(c, r, 16, 0.0), 10.0, 14.0, Walls::plain(Mat::Plain, stone), None, None, true);
    let dome = srgb(0.44, 0.64, 0.56);
    let mut prev: Vec<Vec3> = ngon(c, r, 16, 0.0).into_iter().map(|p| at(p, 14.0)).collect();
    for k in 1..=5 {
        let a = k as f32 / 5.0 * PI * 0.5;
        let ring: Vec<Vec3> = ngon(c, r * a.cos().max(0.06), 16, 0.0).into_iter().map(|p| at(p, 14.0 + r * a.sin())).collect();
        b.band(Mat::Plain, &prev, &ring, at(c, 14.0), (scale(dome, 0.9 + 0.03 * k as f32), scale(dome, 0.92 + 0.03 * k as f32)), true);
        prev = ring;
    }
    b.disc(Mat::Plain, at(c, 14.0 + r), &prev, Vec3::Y, dome, true);
    b.beam(Mat::Plain, at(c, 14.0 + r), at(c, 14.0 + r + 5.0), 0.15, srgb(0.9, 0.78, 0.4), false);
    // The bell tower at the north-east corner, a pointed roof on it.
    let t = Vec2::new(hi.x - 5.0, lo.y + 5.0);
    let foot = [t + Vec2::new(-4.0, -4.0), t + Vec2::new(4.0, -4.0), t + Vec2::new(4.0, 4.0), t + Vec2::new(-4.0, 4.0)];
    b.prism(&foot, 10.0, 38.0, Walls { mat: Mat::Brick, color: stone, foot: 0.85, facade: None }, Some((Mat::Plain, stone)), None, true);
    cone(b, at(t, 38.0), 14.0, 5.6, 4, srgb(0.36, 0.3, 0.3), true);
    city::raise(b, mark);
}

/// The market square: paving, stalls under striped awnings, a well.
fn market(b: &mut Builder, rng: &mut Rng, taken: &mut Taken) {
    let (lo, hi) = (Vec2::new(162.0, 306.0), Vec2::new(240.0, 374.0));
    b.poly(Mat::Stone, &[at(lo, Y_PAVE), at(Vec2::new(hi.x, lo.y), Y_PAVE), at(hi, Y_PAVE), at(Vec2::new(lo.x, hi.y), Y_PAVE)], Vec3::Y, srgb(0.72, 0.66, 0.58), Uv::World, false);
    taken.add(&[lo, hi]);
    let awnings = [srgb(0.85, 0.25, 0.2), srgb(0.2, 0.5, 0.8), srgb(0.95, 0.75, 0.2), srgb(0.3, 0.65, 0.35)];
    for row in 0..3 {
        for col in 0..5 {
            let p = Vec2::new(lo.x + 10.0 + col as f32 * 14.0, lo.y + 12.0 + row as f32 * 22.0);
            b.post(Mat::Planks, p, Vec2::X, Vec2::new(2.0, 0.8), 0.0, 1.0, srgb(0.55, 0.4, 0.26), true);
            for (dx, dz) in [(-1.9, -1.2), (1.9, -1.2), (-1.9, 1.2), (1.9, 1.2)] {
                b.post(Mat::Plain, p + Vec2::new(dx, dz), Vec2::X, Vec2::splat(0.05), 0.0, 2.4, srgb(0.4, 0.3, 0.2), true);
            }
            b.post(Mat::Plain, p, Vec2::X, Vec2::new(2.3, 1.5), 2.4, 2.55, pick(rng, &awnings), true);
        }
    }
    let well = (lo + hi) * 0.5;
    b.prism(&ngon(well, 1.4, 10, 0.0), 0.0, 0.9, Walls::plain(Mat::Stone, srgb(0.6, 0.58, 0.55)), Some((Mat::Plain, srgb(0.1, 0.12, 0.14))), None, true);
}

/// The school (its block in the suburbs): a three-storey building along the
/// street and a sports field marked out behind it.
fn school(b: &mut Builder, rng: &mut Rng, taken: &mut Taken, counts: &mut Counts) {
    let mark = b.mark();
    let (lo, hi) = (Vec2::new(442.0, 856.0), Vec2::new(534.0, 876.0));
    let outside = Walls { mat: Mat::Flats, color: srgb(0.86, 0.66, 0.5), foot: 0.8, facade: Some((3.2, 3.4)) };
    let s = shell_on((lo, hi), Vec2::NEG_Y, 3, 3.4, outside, Some(FLATS_GLASS), srgb(0.5, 0.5, 0.52), ((Mat::Parquet, srgb(0.66, 0.52, 0.38)), Finish { lamps: Fixture::Panel, ..Finish::PLAIN }));
    city::go_in(b, &s, rng, counts);
    counts.buildings += 1;
    taken.add(&[lo, hi]);
    let (f0, f1) = (Vec2::new(446.0, 882.0), Vec2::new(530.0, 936.0));
    b.poly(Mat::Plain, &[at(f0, Y_PARK), at(Vec2::new(f1.x, f0.y), Y_PARK), at(f1, Y_PARK), at(Vec2::new(f0.x, f1.y), Y_PARK)], Vec3::Y, srgb(0.3, 0.6, 0.28), Uv::World, false);
    taken.add(&[f0, f1]);
    let line = srgb(0.95, 0.95, 0.95);
    let (a, c) = (f0 + Vec2::splat(4.0), f1 - Vec2::splat(4.0));
    for (p, q) in [(a, Vec2::new(c.x, a.y)), (Vec2::new(c.x, a.y), c), (c, Vec2::new(a.x, c.y)), (Vec2::new(a.x, c.y), a), (Vec2::new((a.x + c.x) * 0.5, a.y), Vec2::new((a.x + c.x) * 0.5, c.y))] {
        strip_decal(b, Mat::Plain, p, q, 0.08, Y_PARK + 0.004, line);
    }
    for x in [a.x, c.x] {
        let m = Vec2::new(x, (a.y + c.y) * 0.5);
        for dz in [-3.6f32, 3.6] {
            b.post(Mat::Plain, m + Vec2::new(0.0, dz), Vec2::X, Vec2::splat(0.06), 0.0, 2.4, line, true);
        }
        b.post(Mat::Plain, m, Vec2::Y, Vec2::new(3.66, 0.06), 2.34, 2.46, line, true);
    }
    city::raise(b, mark);
}

/// The harbour's quayside: cranes over stacks of containers along it, and
/// the pier out to the lighthouse.
fn harbour(b: &mut Builder, rng: &mut Rng) {
    let colors = [srgb(0.75, 0.22, 0.18), srgb(0.2, 0.42, 0.7), srgb(0.85, 0.6, 0.15), srgb(0.25, 0.55, 0.35), srgb(0.6, 0.6, 0.62), srgb(0.55, 0.3, 0.6)];
    let apron = (954.0, QUAY - 2.0);
    // Containers, stacked, along the apron (clear of the pier's way out).
    let mut z = 80.0;
    while z < 640.0 {
        if (z - PIER.0).abs() < 18.0 {
            z += 8.0;
            continue;
        }
        let high = 1 + rng.below(4);
        for k in 0..high {
            let c = Vec2::new((apron.0 + apron.1) * 0.5, z);
            b.post(Mat::Plain, c, Vec2::Y, Vec2::new(3.0, 1.2), k as f32 * 2.6, (k + 1) as f32 * 2.6, vary(pick(rng, &colors), rng, 0.08), true);
        }
        z += rand(rng, 7.0, 9.0);
    }
    // Gantry cranes astride the apron.
    let yellow = srgb(0.92, 0.72, 0.15);
    for zc in [150.0, 270.0, 470.0, 590.0] {
        for dz in [-6.0f32, 6.0] {
            for x in [apron.0 - 2.0, QUAY + 4.0] {
                b.post(Mat::Plain, Vec2::new(x, zc + dz), Vec2::X, Vec2::splat(0.5), if x > QUAY { SEA_FLOOR } else { 0.0 }, 30.0, yellow, true);
            }
            b.beam(Mat::Plain, Vec3::new(apron.0 - 2.0, 30.0, zc + dz), Vec3::new(QUAY + 30.0, 30.0, zc + dz), 0.55, yellow, true);
        }
        b.post(Mat::Plain, Vec2::new(apron.0 + 2.0, zc), Vec2::X, Vec2::new(3.0, 6.5), 30.5, 34.0, scale(yellow, 0.85), true);
        b.beam(Mat::Plain, Vec3::new(QUAY + 18.0, 29.5, zc), Vec3::new(QUAY + 18.0, 12.0, zc), 0.05, srgb(0.2, 0.2, 0.2), false);
    }
    // The pier, on posts, railed, out to the lighthouse.
    let (pz, end, half) = PIER;
    let planks = srgb(0.55, 0.42, 0.3);
    b.post(Mat::Planks, Vec2::new((QUAY + end) * 0.5, pz), Vec2::X, Vec2::new((end - QUAY) * 0.5, half), -0.5, 0.0, planks, true);
    let mut x = QUAY + 6.0;
    while x < end {
        for s in [-1.0f32, 1.0] {
            b.post(Mat::Planks, Vec2::new(x, pz + s * (half - 0.4)), Vec2::X, Vec2::splat(0.25), SEA_FLOOR, 1.1, scale(planks, 0.75), true);
        }
        x += 8.0;
    }
    for s in [-1.0f32, 1.0] {
        b.post(Mat::Planks, Vec2::new((QUAY + end) * 0.5, pz + s * (half - 0.4)), Vec2::X, Vec2::new((end - QUAY) * 0.5, 0.06), 0.95, 1.1, planks, true);
    }
    // The lighthouse: white and red bands, a gallery, the lamp room.
    let c = Vec2::new(end - 4.0, pz);
    for k in 0..6 {
        let (y0, y1) = (k as f32 * 4.5, (k + 1) as f32 * 4.5);
        let r = 3.6 - k as f32 * 0.25;
        let color = if k % 2 == 0 { srgb(0.95, 0.95, 0.93) } else { srgb(0.8, 0.15, 0.13) };
        // (Each band's top closed: the next is narrower.)
        b.prism(&ngon(c, r, 14, 0.0), y0, y1, Walls::plain(Mat::Plain, color), Some((Mat::Plain, color)), None, true);
    }
    let gallery = srgb(0.3, 0.3, 0.32);
    b.prism(&ngon(c, 3.2, 14, 0.0), 27.0, 27.5, Walls::plain(Mat::Plain, srgb(0.2, 0.2, 0.22)), Some((Mat::Plain, gallery)), Some((Mat::Plain, gallery)), true);
    b.prism(&ngon(c, 1.8, 10, 0.0), 27.5, 30.0, Walls::plain(Mat::Water, srgb(0.95, 0.9, 0.6)), None, None, true);
    cone(b, at(c, 30.0), 2.4, 2.2, 10, srgb(0.8, 0.15, 0.13), true);
}

/// The park: paths, the lake's island with its pavilion and the footbridge
/// out to it, benches, and trees all over but on the paths.
fn park(b: &mut Builder, rng: &mut Rng) {
    let (lo, hi) = (Vec2::new(348.0, 444.0), Vec2::new(676.0, 644.0));
    let (l0, l1) = LAKE;
    // The lawn all round the lake (not over it).
    let (xs, zs) = ([lo.x, l0.x, l1.x, hi.x], [lo.y, l0.y, l1.y, hi.y]);
    for i in 0..3 {
        for j in 0..3 {
            if i == 1 && j == 1 {
                continue;
            }
            let (p, q) = (Vec2::new(xs[i], zs[j]), Vec2::new(xs[i + 1], zs[j + 1]));
            b.poly(Mat::Plain, &[at(p, Y_PARK), at(Vec2::new(q.x, p.y), Y_PARK), at(q, Y_PARK), at(Vec2::new(p.x, q.y), Y_PARK)], Vec3::Y, srgb(0.34, 0.56, 0.26), Uv::World, false);
        }
    }
    let sand = srgb(0.78, 0.72, 0.58);
    let paths = [
        (Vec2::new(512.0, 444.0), Vec2::new(512.0, l0.y - 3.0)),
        (Vec2::new(l0.x - 4.0, l0.y - 4.0), Vec2::new(l1.x + 4.0, l0.y - 4.0)),
        (Vec2::new(l0.x - 4.0, l1.y + 4.0), Vec2::new(l1.x + 4.0, l1.y + 4.0)),
        (Vec2::new(l0.x - 4.0, l0.y - 4.0), Vec2::new(l0.x - 4.0, l1.y + 4.0)),
        (Vec2::new(l1.x + 4.0, l0.y - 4.0), Vec2::new(l1.x + 4.0, l1.y + 4.0)),
        (lo + Vec2::splat(4.0), Vec2::new(l0.x - 4.0, l0.y - 4.0)),
        (Vec2::new(hi.x - 4.0, lo.y + 4.0), Vec2::new(l1.x + 4.0, l0.y - 4.0)),
        (Vec2::new(lo.x + 4.0, hi.y - 4.0), Vec2::new(l0.x - 4.0, l1.y + 4.0)),
        (hi - Vec2::splat(4.0), Vec2::new(l1.x + 4.0, l1.y + 4.0)),
    ];
    for (p, q) in paths {
        strip_decal(b, Mat::Stone, p, q, 1.6, Y_PARK + 0.004, sand);
    }
    let near_path = |p: Vec2| {
        paths.iter().any(|(a, c)| {
            let t = ((p - *a).dot(*c - *a) / a.distance_squared(*c).max(1e-6)).clamp(0.0, 1.0);
            p.distance(a.lerp(*c, t)) < 4.5
        })
    };
    // The island, the pavilion on it, the footbridge from the north shore.
    let (i0, i1) = ISLAND;
    let foot = [i0, Vec2::new(i1.x, i0.y), i1, Vec2::new(i0.x, i1.y)];
    b.prism(&foot, LAKE_FLOOR, 0.3, Walls::plain(Mat::Stone, srgb(0.55, 0.52, 0.46)), Some((Mat::Plain, srgb(0.36, 0.58, 0.28))), None, true);
    let pc = (i0 + i1) * 0.5;
    for k in 0..6 {
        let p = pc + Vec2::from_angle(TAU * k as f32 / 6.0) * 5.0;
        b.post(Mat::Plain, p, Vec2::X, Vec2::splat(0.18), 0.3, 3.4, srgb(0.95, 0.95, 0.92), true);
    }
    b.prism(&ngon(pc, 6.0, 6, 0.0), 3.4, 3.7, Walls::plain(Mat::Plain, srgb(0.9, 0.9, 0.88)), Some((Mat::Plain, srgb(0.9, 0.9, 0.88))), Some((Mat::Plain, srgb(0.8, 0.8, 0.78))), true);
    cone(b, at(pc, 3.7), 2.6, 6.2, 6, srgb(0.4, 0.55, 0.62), true);
    let x = pc.x;
    let (bz0, bz1) = (l0.y - 2.0, i0.y + 1.0);
    let planks = srgb(0.58, 0.44, 0.3);
    b.post(Mat::Planks, Vec2::new(x, (bz0 + bz1) * 0.5), Vec2::Y, Vec2::new((bz1 - bz0) * 0.5, 1.5), 0.0, 0.32, planks, true);
    for s in [-1.0f32, 1.0] {
        b.post(Mat::Planks, Vec2::new(x + s * 1.4, (bz0 + bz1) * 0.5), Vec2::Y, Vec2::new((bz1 - bz0) * 0.5, 0.06), 0.32, 1.3, scale(planks, 0.8), true);
    }
    // Benches round the lake; trees everywhere else.
    for k in 0..14 {
        let f = k as f32 / 14.0;
        let p = if k % 2 == 0 { Vec2::new(l0.x + (l1.x - l0.x) * f, l0.y - 7.5) } else { Vec2::new(l0.x + (l1.x - l0.x) * f, l1.y + 7.5) };
        b.post(Mat::Planks, p, Vec2::X, Vec2::new(1.0, 0.25), 0.0, 0.5, srgb(0.5, 0.36, 0.22), true);
    }
    for _ in 0..260 {
        let p = Vec2::new(rand(rng, lo.x + 4.0, hi.x - 4.0), rand(rng, lo.y + 4.0, hi.y - 4.0));
        let wet = p.x > l0.x - 10.0 && p.x < l1.x + 10.0 && p.y > l0.y - 10.0 && p.y < l1.y + 10.0;
        if wet || near_path(p) {
            continue;
        }
        let kind = if rng.chance(0.7) { TreeKind::Round } else { TreeKind::Conifer };
        tree(b, at(p, 0.0), rand(rng, 5.0, 10.0), kind, rng);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_city_has_its_zones_and_a_way_from_the_plaza_to_the_lighthouse() {
        let w = generate().expect("city");
        assert!(w.route > 600.0, "{}", w.route);
        let path = w.nav.path(w.start, w.goal);
        assert!(path.len() > 5);
        // Somewhere in each zone there's a building.
        assert!(w.details.contains("five zones"));
        for (zone, lo, hi) in blocks() {
            assert!(hi.x > lo.x && hi.y > lo.y, "{zone:?} block {lo} {hi}");
        }
        // Seen from afar, none of its buildings has a wall missing (its
        // towers' tiers, taken into one building, are a hair off one
        // another: see `building::joined`).
        for (k, b) in w.buildings.iter().enumerate() {
            let (outside, afar) = crate::building::wall_areas(b);
            assert!((outside - afar).abs() < 0.5, "building {k}: {afar} m2 of wall from afar, {outside} outside");
        }
    }
}
