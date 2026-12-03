//! The presets made ahead of time ("baked"), so that picking one reads it
//! rather than making it all over again: the `presets` crate's build script
//! makes each one and bakes it ([`write()`]) as the game's built, and the
//! game reads it back ([`read`]) when it's played.
//!
//! A baked world is a header (what it is, which version of this format,
//! how long the world is uncompressed, and each compressed piece's
//! length), then the world, compressed (zstd) in pieces
//! (`CHUNK`) so they can be compressed and uncompressed over the
//! threads at once. The world is every part of it written out in turn
//! (`put`), most of it as it is; what's much the same over and over is
//! written more shortly first: the faces' normals and colours in runs, the
//! triangles' corners by how far each is on from the last, the texture
//! coordinates that can be worked out again left out, and the collision
//! triangles that are the meshes' own as which ones they are.
//!
//! Its buildings that are kept as rooms and what joins them
//! ([`super::building`]) are written as that, not as they're built: read
//! back, they're built again (over the threads, quicker than reading all
//! that's in them would be).

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy_color::LinearRgba;
use bevy_math::{Vec2, Vec3};

use super::building::{Building, Finish, Fixture, Glazing, Link, Look, Room, Trim, Use, Way};
use super::lighting::{Baked, Lamp};
use super::mesh::{Mat, Pane, Tree, Walls, world_uv};
use super::{MAT_COUNT, NavEdge, NavGraph, World};
use crate::build::MeshBuf;

const MAGIC: [u8; 8] = *b"mazeworl";
/// Which version of the format (written after the magic): a world baked
/// in another isn't read.
const FORMAT: u32 = 5;
/// How much of the world (uncompressed) is compressed on its own.
const CHUNK: usize = 1 << 22;

/// `w` baked.
pub fn write(w: &World) -> Result<Vec<u8>, String> {
    let mut o = Out(Vec::new());
    put(&mut o, w, false)?;
    let raw = o.0;
    let chunks: Vec<&[u8]> = raw.chunks(CHUNK).collect();
    let packed = over_threads(chunks.len(), |k| ruzstd::encoding::compress_to_vec(chunks[k], ruzstd::encoding::CompressionLevel::Fastest));
    let mut file = Vec::from(MAGIC);
    file.extend(FORMAT.to_le_bytes());
    file.extend((raw.len() as u64).to_le_bytes());
    for p in &packed {
        file.extend((p.len() as u64).to_le_bytes());
    }
    for p in packed {
        file.extend(p);
    }
    Ok(file)
}

/// The world baked in `bytes` (see [`write()`]).
pub fn read(bytes: &[u8]) -> Result<World, String> {
    let mut i = In { bytes, at: 0 };
    if i.take(8)? != MAGIC {
        return Err("not a baked world".into());
    }
    let format = i.u32()?;
    if format != FORMAT {
        return Err(format!("format {format}, not {FORMAT}"));
    }
    let size = i.u64().ok().filter(|n| *n <= 1 << 34).and_then(|n| usize::try_from(n).ok()).ok_or("too big")?;
    let lengths: Vec<u64> = (0..size.div_ceil(CHUNK)).map(|_| i.u64()).collect::<Result<_, _>>()?;
    let packed: Vec<&[u8]> = lengths.into_iter().map(|n| i.take(usize::try_from(n).map_err(|_| "too big")?)).collect::<Result<_, _>>()?;
    if i.at != bytes.len() {
        return Err(format!("{} bytes left over", bytes.len() - i.at));
    }
    let mut raw = vec![0; size];
    let outs: Vec<Mutex<&mut [u8]>> = raw.chunks_mut(CHUNK).map(Mutex::new).collect();
    let unpacked = over_threads(packed.len(), |k| {
        let out = &mut *outs[k].lock().unwrap();
        match ruzstd::decoding::FrameDecoder::new().decode_all(packed[k], out) {
            Ok(n) if n == out.len() => Ok(()),
            Ok(n) => Err(format!("a piece {n} bytes long, not {}", out.len())),
            Err(e) => Err(e.to_string()),
        }
    });
    unpacked.into_iter().collect::<Result<(), String>>()?;
    drop(outs);
    let mut i = In { bytes: &raw, at: 0 };
    let mut w = get(&mut i)?;
    w.raise();
    if i.at != raw.len() {
        return Err(format!("{} bytes left over", raw.len() - i.at));
    }
    Ok(w)
}

/// `f` of each of `0..n`, worked out over the threads.
fn over_threads<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism().map_or(4, |t| t.get()).clamp(1, 16).min(n.max(1));
    let next = AtomicUsize::new(0);
    let mut out: Vec<(usize, T)> = crate::threads::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let k = next.fetch_add(1, Ordering::Relaxed);
                        if k >= n {
                            break done;
                        }
                        done.push((k, f(k)));
                    }
                })
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().expect("a thread baking or reading a world")).collect()
    });
    out.sort_by_key(|(k, _)| *k);
    out.into_iter().map(|(_, t)| t).collect()
}

/// The world, written out (see [`get`]); or with its meshes and collision
/// `plain`, as they are (for the tests to compare worlds by).
fn put(o: &mut Out, w: &World, plain: bool) -> Result<(), String> {
    // (Every field named, so that a new one can't be missed.)
    let World {
        meshes,
        collision,
        decals,
        panes,
        nav,
        start,
        goal,
        facing,
        min,
        max,
        cell,
        summary,
        details,
        route,
        water,
        surf,
        build,
        lightmap,
        lamps,
        park,
        fall,
        sight,
        floor,
        buildings,
        built,
        trees,
        pull,
        tutorial,
    } = w;
    if tutorial.is_some() {
        return Err("the tutorial isn't baked".into());
    }
    if !build.pieces.is_empty() || !build.links.is_empty() || floor.is_some() {
        return Err("a world with props or a moving floor can't be baked yet".into());
    }
    if !pull.level() || nav.even {
        return Err("a world with masses of its own to pull can't be baked yet".into());
    }
    if built.len() != buildings.len() {
        return Err("a world with buildings not built can't be baked".into());
    }
    // (What's the buildings' own of the world is left out: built again,
    // it's there again.)
    fn rest<T: Clone>(all: &[T], theirs: impl Iterator<Item = std::ops::Range<u32>>) -> Result<Vec<T>, String> {
        let mut keep = vec![true; all.len()];
        for range in theirs {
            keep.get_mut(range.start as usize..range.end as usize).ok_or("a building's share of the world isn't there")?.fill(false);
        }
        Ok(all.iter().zip(keep).filter(|(_, keep)| *keep).map(|(x, _)| x.clone()).collect())
    }
    // (The trees' own triangles, as they're numbered with those left out.)
    let mut theirs: Vec<_> = built.iter().map(|b| b.collision.clone()).collect();
    theirs.sort_by_key(|r| r.start);
    let numbered = |i: u32| i - theirs.iter().take_while(|r| r.start < i).map(|r| r.end.min(i) - r.start).sum::<u32>();
    let trees: Vec<Tree> = trees.iter().map(|t| Tree { solid: numbered(t.solid.start)..numbered(t.solid.end), ..t.clone() }).collect();
    let collision = &rest(collision, built.iter().map(|b| b.collision.clone()))?;
    let panes = &rest(panes, built.iter().map(|b| b.panes.clone()))?;
    let lamps = &rest(lamps, built.iter().map(|b| b.lamps.clone()))?;
    for m in meshes {
        o.mesh(m, plain)?;
    }
    if plain {
        for tris in [collision, decals] {
            o.floats(&tris.iter().flatten().map(|p| p.to_array()).collect::<Vec<_>>())?;
        }
    } else {
        o.collision(meshes, &[collision, decals])?;
    }
    o.len(panes.len())?;
    for &Pane { centre, along, up, normal } in panes {
        for v in [centre, along, up, normal] {
            o.vec3(v);
        }
    }
    o.len(buildings.len())?;
    for b in buildings {
        o.building(b, plain)?;
    }
    let NavGraph { nodes, edges, adj, indoor, covered, building, even: _, links: _, cut: _, grid: _, free: _ } = nav;
    o.vec3s(nodes)?;
    o.len(edges.len())?;
    for NavEdge { a, b, via, cost, jumps, width } in edges {
        o.u32(*a);
        o.u32(*b);
        o.vec3s(via)?;
        o.f32(*cost);
        o.u8(*jumps as u8);
        o.f32(*width);
    }
    o.len(adj.len())?;
    for a in adj {
        o.steps(&a.iter().flat_map(|(e, n)| [*e, *n]).collect::<Vec<_>>())?;
    }
    o.bools(indoor)?;
    o.bools(covered)?;
    o.steps(building)?;
    for k in [*start, *goal] {
        o.u32(k);
    }
    for v in [*facing, *min, *max] {
        o.vec3(v);
    }
    o.f32(*cell);
    o.str(summary)?;
    o.str(details)?;
    o.f32(*route);
    o.some(*water);
    o.u8(*surf as u8);
    o.u8(lightmap.is_some() as u8);
    if let Some(Baked { width, height, texels, texel, patches, ms }) = lightmap {
        o.u32(*width);
        o.u32(*height);
        o.u32s(texels)?;
        o.f32(*texel);
        o.len(*patches)?;
        o.f32(*ms);
    }
    o.len(lamps.len())?;
    for &Lamp { at, color, power, space } in lamps {
        o.vec3(at);
        for c in color {
            o.f32(c);
        }
        o.f32(power);
        o.u32(space);
    }
    o.u8(*park as u8);
    o.some(*fall);
    o.some(*sight);
    o.len(trees.len())?;
    for Tree { base, up, height, corners, indices, solid } in &trees {
        o.vec3(*base);
        o.vec3(*up);
        o.f32(*height);
        for r in [corners, indices, solid] {
            o.u32(r.start);
            o.u32(r.end);
        }
    }
    Ok(())
}

/// The world written out by [`put`].
fn get(i: &mut In) -> Result<World, String> {
    let mut meshes: [MeshBuf; MAT_COUNT] = Default::default();
    for m in &mut meshes {
        *m = i.mesh()?;
    }
    let (collision, decals) = (i.collision(&meshes)?, i.collision(&meshes)?);
    let panes = (0..i.many(48)?).map(|_| Ok(Pane { centre: i.vec3()?, along: i.vec3()?, up: i.vec3()?, normal: i.vec3()? })).collect::<Result<_, String>>()?;
    let buildings = (0..i.many(40)?).map(|_| i.building()).collect::<Result<Vec<_>, String>>()?;
    let nodes = i.vec3s()?;
    let edges = (0..i.many(21)?)
        .map(|_| Ok(NavEdge { a: i.u32()?, b: i.u32()?, via: i.vec3s()?, cost: i.f32()?, jumps: i.u8()? != 0, width: i.f32()? }))
        .collect::<Result<Vec<_>, String>>()?;
    let mut adj: Vec<Vec<(u32, u32)>> = Vec::new();
    for _ in 0..i.many(4)? {
        match i.steps()?.as_chunks::<2>() {
            (pairs, []) => adj.push(pairs.iter().map(|&[e, k]| (e, k)).collect()),
            _ => return Err("the ways about not all there".into()),
        }
    }
    let nav = NavGraph { nodes, edges, adj, indoor: i.bools()?, covered: i.bools()?, building: i.steps()?, even: false, links: Vec::new(), cut: Vec::new(), grid: Default::default(), free: Vec::new() };
    let (start, goal) = (i.u32()?, i.u32()?);
    let (facing, min, max) = (i.vec3()?, i.vec3()?, i.vec3()?);
    let (cell, summary, details, route, water, surf) = (i.f32()?, i.str()?, i.str()?, i.f32()?, i.some()?, i.u8()? != 0);
    let lightmap = match i.u8()? {
        0 => None,
        _ => Some(Baked { width: i.u32()?, height: i.u32()?, texels: i.u32s()?, texel: i.f32()?, patches: i.len()?, ms: i.f32()? }),
    };
    let lamps = (0..i.many(32)?).map(|_| Ok(Lamp { at: i.vec3()?, color: [i.f32()?, i.f32()?, i.f32()?], power: i.f32()?, space: i.u32()? })).collect::<Result<_, String>>()?;
    let (park, fall, sight) = (i.u8()? != 0, i.some()?, i.some()?);
    let range = |i: &mut In| Ok::<_, String>(i.u32()?..i.u32()?);
    let trees = (0..i.many(52)?)
        .map(|_| Ok(Tree { base: i.vec3()?, up: i.vec3()?, height: i.f32()?, corners: range(i)?, indices: range(i)?, solid: range(i)? }))
        .collect::<Result<Vec<_>, String>>()?;
    let plain = &meshes[Mat::Plain as usize];
    if trees.iter().any(|t| t.corners.end as usize > plain.positions.len() || t.indices.end as usize > plain.indices.len() || t.solid.end as usize > collision.len() || t.corners.start > t.corners.end) {
        return Err("a tree's share of the world isn't there".into());
    }
    let (n, e) = (nav.nodes.len(), nav.edges.len());
    let node = |k: u32| (k as usize) < n;
    if !node(start) || !node(goal) || nav.edges.iter().any(|x| !node(x.a) || !node(x.b)) {
        return Err("a way to or from a place that isn't there".into());
    }
    if [nav.adj.len(), nav.indoor.len(), nav.covered.len(), nav.building.len()].iter().any(|l| *l != n) || nav.adj.iter().flatten().any(|(x, k)| *x as usize >= e || !node(*k)) {
        return Err("the ways about not all there".into());
    }
    if lightmap.as_ref().is_some_and(|l| l.texels.len() as u64 != l.width as u64 * l.height as u64) {
        return Err("the lightmap not all there".into());
    }
    Ok(World {
        meshes,
        collision,
        decals,
        panes,
        nav,
        start,
        goal,
        facing,
        min,
        max,
        cell,
        summary,
        details,
        route,
        water,
        surf,
        build: Default::default(),
        lightmap,
        lamps,
        park,
        fall,
        sight,
        floor: None,
        buildings,
        built: Vec::new(),
        trees,
        pull: Default::default(),
        tutorial: None,
    })
}

fn bits<const N: usize>(v: [f32; N]) -> [u32; N] {
    v.map(f32::to_bits)
}

/// Zigzag: small numbers either side of nought to small numbers.
fn zig(d: i64) -> u64 {
    ((d << 1) ^ (d >> 63)) as u64
}

fn unzig(z: u64) -> i64 {
    (z >> 1) as i64 ^ -((z & 1) as i64)
}

/// Mesh `m`'s triangle `t`.
fn triangle(m: &MeshBuf, t: usize) -> Option<[Vec3; 3]> {
    let corners = m.indices.get(3 * t..3 * t + 3)?;
    let mut tri = [Vec3::ZERO; 3];
    for (p, k) in tri.iter_mut().zip(corners) {
        *p = Vec3::from_array(*m.positions.get(*k as usize)?);
    }
    Some(tri)
}

/// What's written, in order.
struct Out(Vec<u8>);

impl Out {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }

    fn u32(&mut self, v: u32) {
        self.0.extend(v.to_le_bytes());
    }

    fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }

    /// A whole number in as few bytes as it takes (seven bits a byte, the
    /// top bit set on all but the last).
    fn var(&mut self, mut v: u64) {
        while v >= 0x80 {
            self.0.push(v as u8 | 0x80);
            v >>= 7;
        }
        self.0.push(v as u8);
    }

    fn len(&mut self, n: usize) -> Result<(), String> {
        self.u32(u32::try_from(n).map_err(|_| format!("{n} of something is too many"))?);
        Ok(())
    }

    fn vec3(&mut self, v: Vec3) {
        for x in v.to_array() {
            self.f32(x);
        }
    }

    fn some(&mut self, v: Option<f32>) {
        self.u8(v.is_some() as u8);
        self.f32(v.unwrap_or(0.0));
    }

    fn str(&mut self, s: &str) -> Result<(), String> {
        self.len(s.len())?;
        self.0.extend(s.as_bytes());
        Ok(())
    }

    fn floats<const N: usize>(&mut self, v: &[[f32; N]]) -> Result<(), String> {
        self.len(v.len())?;
        self.0.reserve(v.len() * N * 4);
        for x in v.as_flattened() {
            self.0.extend(x.to_le_bytes());
        }
        Ok(())
    }

    fn u32s(&mut self, v: &[u32]) -> Result<(), String> {
        self.len(v.len())?;
        self.0.reserve(v.len() * 4);
        for x in v {
            self.0.extend(x.to_le_bytes());
        }
        Ok(())
    }

    fn vec3s(&mut self, v: &[Vec3]) -> Result<(), String> {
        self.len(v.len())?;
        for p in v {
            self.vec3(*p);
        }
        Ok(())
    }

    fn vec2(&mut self, v: Vec2) {
        self.f32(v.x);
        self.f32(v.y);
    }

    /// What something's made of, and its colour.
    fn stuff(&mut self, (mat, color): (Mat, LinearRgba)) {
        self.u8(mat as u8);
        for c in [color.red, color.green, color.blue, color.alpha] {
            self.f32(c);
        }
    }

    fn maybe_stuff(&mut self, stuff: Option<(Mat, LinearRgba)>) {
        self.u8(stuff.is_some() as u8);
        if let Some(stuff) = stuff {
            self.stuff(stuff);
        }
    }

    /// A mesh: shortly, or `plain`, as it is.
    fn mesh(&mut self, m: &MeshBuf, plain: bool) -> Result<(), String> {
        let MeshBuf { positions, normals, uvs, colors, indices, uv1 } = m;
        self.floats(positions)?;
        if plain {
            self.floats(normals)?;
            self.floats(uvs)?;
            self.floats(colors)?;
            self.u32s(indices)?;
        } else {
            self.runs(normals)?;
            self.uvs(positions, normals, uvs)?;
            self.runs(colors)?;
            self.steps(indices)?;
        }
        self.floats(uv1)
    }

    /// A building, as its rooms and what joins them.
    fn building(&mut self, b: &Building, plain: bool) -> Result<(), String> {
        let Building { o, d, n, base, grounded, looks, rooms, links, trim } = b;
        for v in [*o, *d, *n] {
            self.vec2(v);
        }
        self.f32(*base);
        self.u8(*grounded as u8);
        self.len(looks.len())?;
        for &Look { outside: Walls { mat, color, foot, facade }, glazing, margin, plaster, floor, finish: Finish { walls, ceiling, wet, lamps }, roof } in looks {
            self.stuff((mat, color));
            self.f32(foot);
            self.u8(facade.is_some() as u8);
            self.vec2(facade.map_or(Vec2::ZERO, Vec2::from));
            self.u8(glazing.is_some() as u8);
            let Glazing { across, up } = glazing.unwrap_or(Glazing { across: (0.0, 0.0), up: (0.0, 0.0) });
            for x in [across.0, across.1, up.0, up.1, margin] {
                self.f32(x);
            }
            self.stuff((walls, plaster));
            self.stuff(floor);
            self.u8(ceiling as u8);
            self.maybe_stuff(wet);
            self.u8(match lamps {
                Fixture::Panel => 0,
                Fixture::Pendant => 1,
                Fixture::Strip => 2,
            });
            self.stuff(roof);
        }
        self.len(rooms.len())?;
        for Room { outline, y, kind, look, floor } in rooms {
            self.len(outline.len())?;
            for p in outline {
                self.vec2(*p);
            }
            self.vec2(Vec2::from(*y));
            self.u8(match kind {
                Use::Room => 0,
                Use::Hall => 1,
                Use::Stairs { head } => 2 + head,
            });
            self.u8(*look);
            self.maybe_stuff(*floor);
        }
        self.len(links.len())?;
        for &Link { a, b, at, way } in links {
            self.u32(a);
            self.u32(b);
            self.vec2(at);
            let (kind, sizes) = match way {
                Way::Open => (0, [0.0; 3]),
                Way::Rail => (1, [0.0; 3]),
                Way::Flight => (2, [0.0; 3]),
                Way::Door { w, h } => (3, [w, h, 0.0]),
                Way::Window { w, sill, head, glass } => (4 + glass as u8, [w, sill, head]),
            };
            self.u8(kind);
            for x in sizes {
                self.f32(x);
            }
        }
        let Trim { meshes, collision } = trim;
        self.len(meshes.len())?;
        for (mat, m) in meshes {
            self.u8(*mat as u8);
            self.mesh(m, plain)?;
        }
        self.floats(&collision.iter().flatten().map(|p| p.to_array()).collect::<Vec<_>>())
    }

    fn bools(&mut self, v: &[bool]) -> Result<(), String> {
        self.len(v.len())?;
        self.0.extend(v.iter().map(|b| *b as u8));
        Ok(())
    }

    /// Values that come in runs of the same one, and few of them: each run,
    /// how long and which (by when it first came, written out then).
    fn runs<const N: usize>(&mut self, v: &[[f32; N]]) -> Result<(), String> {
        self.len(v.len())?;
        let mut which: HashMap<[u32; N], u64> = HashMap::new();
        let mut k = 0;
        while k < v.len() {
            let x = bits(v[k]);
            let n = v[k..].iter().take_while(|y| bits(**y) == x).count();
            self.var(n as u64);
            let next = which.len() as u64;
            match which.entry(x) {
                Entry::Occupied(e) => self.var(*e.get()),
                Entry::Vacant(e) => {
                    self.var(*e.insert(next));
                    for f in v[k] {
                        self.f32(f);
                    }
                }
            }
            k += n;
        }
        Ok(())
    }

    /// Whole numbers each near the last: how far on from it each is.
    fn steps(&mut self, v: &[u32]) -> Result<(), String> {
        self.len(v.len())?;
        let mut last = 0;
        for &x in v {
            self.var(zig(x as i64 - last));
            last = x as i64;
        }
        Ok(())
    }

    /// A mesh's texture coordinates: in turn, how many from here on are
    /// those [`world_uv`] works out again from where they are and which way
    /// they face (left out), and how many aren't (and those).
    fn uvs(&mut self, positions: &[[f32; 3]], normals: &[[f32; 3]], uvs: &[[f32; 2]]) -> Result<(), String> {
        self.len(uvs.len())?;
        if uvs.len() != positions.len() || uvs.len() != normals.len() {
            return Err("a mesh's vertices not all there".into());
        }
        let again = |k: usize| bits(world_uv(Vec3::from_array(positions[k]), Vec3::from_array(normals[k]))) == bits(uvs[k]);
        let mut k = 0;
        while k < uvs.len() {
            let same = (k..uvs.len()).take_while(|j| again(*j)).count();
            let other = (k + same..uvs.len()).take_while(|j| !again(*j)).count();
            self.var(same as u64);
            self.var(other as u64);
            for uv in &uvs[k + same..k + same + other] {
                for f in uv {
                    self.f32(*f);
                }
            }
            k += same + other;
        }
        Ok(())
    }

    /// Lists of triangles, most of them the meshes' own (the collision
    /// triangles, the decals'), each in turn: how many, then runs of the
    /// meshes' triangles (twice the run's length; the mesh; how far on its
    /// first is from the last run's end in that mesh), and runs of others
    /// (twice the run's length and one; them).
    fn collision(&mut self, meshes: &[MeshBuf], lists: &[&[[Vec3; 3]]]) -> Result<(), String> {
        let key = |t: &[Vec3; 3]| t.map(|p| bits(p.to_array()));
        let mut found: HashMap<[[u32; 3]; 3], (usize, usize)> = HashMap::new();
        for (m, mesh) in meshes.iter().enumerate() {
            for t in 0..mesh.indices.len() / 3 {
                let tri = triangle(mesh, t).ok_or("a mesh's triangles not all there")?;
                found.entry(key(&tri)).or_insert((m, t));
            }
        }
        for tris in lists {
            self.triangles(meshes, &found, tris)?;
        }
        Ok(())
    }

    /// One of [`Out::collision`]'s lists, `found` saying where each of the
    /// meshes' triangles is.
    fn triangles(&mut self, meshes: &[MeshBuf], found: &HashMap<[[u32; 3]; 3], (usize, usize)>, tris: &[[Vec3; 3]]) -> Result<(), String> {
        let key = |t: &[Vec3; 3]| t.map(|p| bits(p.to_array()));
        self.len(tris.len())?;
        let mut ends = [0usize; MAT_COUNT];
        let mut k = 0;
        while k < tris.len() {
            match found.get(&key(&tris[k])) {
                Some(&(m, t)) => {
                    let n = 1 + (1..tris.len() - k).take_while(|j| triangle(&meshes[m], t + j).is_some_and(|tri| key(&tri) == key(&tris[k + j]))).count();
                    self.var(2 * n as u64);
                    self.var(m as u64);
                    self.var(zig(t as i64 - ends[m] as i64));
                    ends[m] = t + n;
                    k += n;
                }
                None => {
                    let n = 1 + tris[k + 1..].iter().take_while(|tri| !found.contains_key(&key(tri))).count();
                    self.var(2 * n as u64 + 1);
                    for tri in &tris[k..k + n] {
                        for p in tri {
                            self.vec3(*p);
                        }
                    }
                    k += n;
                }
            }
        }
        Ok(())
    }
}

/// What's read, in order.
struct In<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> In<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(n).filter(|e| *e <= self.bytes.len()).ok_or("cut short")?;
        let b = &self.bytes[self.at..end];
        self.at = end;
        Ok(b)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }

    fn f32(&mut self) -> Result<f32, String> {
        Ok(f32::from_bits(self.u32()?))
    }

    fn var(&mut self) -> Result<u64, String> {
        let mut v = 0;
        for shift in (0..64).step_by(7) {
            let b = self.u8()?;
            v |= ((b & 0x7f) as u64) << shift;
            if b < 0x80 {
                return Ok(v);
            }
        }
        Err("a number too long".into())
    }

    /// A count of something: no more than there's left to read could hold,
    /// `least` bytes each, so a bad one is never made room for.
    fn count(&mut self, n: u64, least: usize) -> Result<usize, String> {
        usize::try_from(n).ok().filter(|n| n.saturating_mul(least) <= self.bytes.len() - self.at).ok_or_else(|| format!("{n} of something, more than there is"))
    }

    fn len(&mut self) -> Result<usize, String> {
        Ok(self.u32()? as usize)
    }

    /// How many of something there are, each written in at least `least`
    /// bytes.
    fn many(&mut self, least: usize) -> Result<usize, String> {
        let n = self.u32()?;
        self.count(n as u64, least)
    }

    fn vec3(&mut self) -> Result<Vec3, String> {
        Ok(Vec3::new(self.f32()?, self.f32()?, self.f32()?))
    }

    fn some(&mut self) -> Result<Option<f32>, String> {
        let there = self.u8()? != 0;
        let v = self.f32()?;
        Ok(there.then_some(v))
    }

    fn str(&mut self) -> Result<String, String> {
        let n = self.len()?;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|e| e.to_string())
    }

    fn floats<const N: usize>(&mut self) -> Result<Vec<[f32; N]>, String> {
        let n = self.len()?;
        let bytes = self.take(n.checked_mul(N * 4).ok_or("too many")?)?;
        let mut v = vec![[0.0; N]; n];
        for (x, b) in v.as_flattened_mut().iter_mut().zip(bytes.as_chunks::<4>().0) {
            *x = f32::from_le_bytes(*b);
        }
        Ok(v)
    }

    fn u32s(&mut self) -> Result<Vec<u32>, String> {
        let n = self.len()?;
        let bytes = self.take(n.checked_mul(4).ok_or("too many")?)?;
        Ok(bytes.as_chunks::<4>().0.iter().map(|b| u32::from_le_bytes(*b)).collect())
    }

    fn vec2(&mut self) -> Result<Vec2, String> {
        Ok(Vec2::new(self.f32()?, self.f32()?))
    }

    fn mat(&mut self) -> Result<Mat, String> {
        Mat::ALL.get(self.u8()? as usize).copied().ok_or_else(|| "something made of nothing known".to_string())
    }

    fn stuff(&mut self) -> Result<(Mat, LinearRgba), String> {
        Ok((self.mat()?, LinearRgba { red: self.f32()?, green: self.f32()?, blue: self.f32()?, alpha: self.f32()? }))
    }

    fn maybe_stuff(&mut self) -> Result<Option<(Mat, LinearRgba)>, String> {
        Ok(if self.u8()? != 0 { Some(self.stuff()?) } else { None })
    }

    /// A mesh written shortly by [`Out::mesh`].
    fn mesh(&mut self) -> Result<MeshBuf, String> {
        let positions = self.floats()?;
        let n = positions.len();
        let normals = self.runs(n)?;
        let uvs = self.uvs(&positions, &normals)?;
        let (colors, indices, uv1) = (self.runs(n)?, self.steps()?, self.floats()?);
        if !(uv1.is_empty() || uv1.len() == n) {
            return Err("a mesh's vertices not all there".into());
        }
        if indices.len() % 3 != 0 || indices.iter().any(|k| *k as usize >= n) {
            return Err("a mesh's triangles not all there".into());
        }
        Ok(MeshBuf { positions, normals, uvs, colors, indices, uv1 })
    }

    /// A building written by [`Out::building`].
    fn building(&mut self) -> Result<Building, String> {
        let (o, d, n, base, grounded) = (self.vec2()?, self.vec2()?, self.vec2()?, self.f32()?, self.u8()? != 0);
        let mut looks = Vec::new();
        for _ in 0..self.many(60)? {
            let ((mat, color), foot) = (self.stuff()?, self.f32()?);
            let (facade, bays) = (self.u8()? != 0, self.vec2()?);
            let glazed = self.u8()? != 0;
            let (across, up, margin) = ((self.f32()?, self.f32()?), (self.f32()?, self.f32()?), self.f32()?);
            let ((walls, plaster), floor, ceiling, wet) = (self.stuff()?, self.stuff()?, self.mat()?, self.maybe_stuff()?);
            let lamps = match self.u8()? {
                0 => Fixture::Panel,
                1 => Fixture::Pendant,
                _ => Fixture::Strip,
            };
            looks.push(Look {
                outside: Walls { mat, color, foot, facade: facade.then_some((bays.x, bays.y)) },
                glazing: glazed.then_some(Glazing { across, up }),
                margin,
                plaster,
                floor,
                finish: Finish { walls, ceiling, wet, lamps },
                roof: self.stuff()?,
            });
        }
        let mut rooms = Vec::new();
        for _ in 0..self.many(16)? {
            let outline = (0..self.many(8)?).map(|_| self.vec2()).collect::<Result<Vec<_>, String>>()?;
            let (y, kind, look, floor) = (self.vec2()?, self.u8()?, self.u8()?, self.maybe_stuff()?);
            let kind = match kind {
                0 => Use::Room,
                1 => Use::Hall,
                head => Use::Stairs { head: head - 2 },
            };
            if outline.len() < 3 || look as usize >= looks.len() {
                return Err("a room not all there".into());
            }
            rooms.push(Room { outline, y: (y.x, y.y), kind, look, floor });
        }
        let mut links = Vec::new();
        for _ in 0..self.many(29)? {
            let (a, b, at, kind) = (self.u32()?, self.u32()?, self.vec2()?, self.u8()?);
            let [w, x, y] = [self.f32()?, self.f32()?, self.f32()?];
            let way = match kind {
                0 => Way::Open,
                1 => Way::Rail,
                2 => Way::Flight,
                3 => Way::Door { w, h: x },
                _ => Way::Window { w, sill: x, head: y, glass: kind == 5 },
            };
            links.push(Link { a, b, at, way });
        }
        let mut meshes = Vec::new();
        for _ in 0..self.many(21)? {
            meshes.push((self.mat()?, self.mesh()?));
        }
        let collision = match self.floats::<3>()?.as_chunks::<3>() {
            (tris, []) => tris.iter().map(|t| t.map(Vec3::from_array)).collect(),
            _ => return Err("a building's trim not all there".into()),
        };
        Ok(Building { o, d, n, base, grounded, looks, rooms, links, trim: Trim { meshes, collision } })
    }

    fn vec3s(&mut self) -> Result<Vec<Vec3>, String> {
        Ok(self.floats::<3>()?.into_iter().map(Vec3::from_array).collect())
    }

    fn bools(&mut self) -> Result<Vec<bool>, String> {
        let n = self.len()?;
        Ok(self.take(n)?.iter().map(|b| *b != 0).collect())
    }

    /// See [`Out::runs`] (`total` of them).
    fn runs<const N: usize>(&mut self, total: usize) -> Result<Vec<[f32; N]>, String> {
        if self.len()? != total {
            return Err("a mesh's vertices not all there".into());
        }
        let mut v = Vec::with_capacity(total);
        let mut values: Vec<[f32; N]> = Vec::new();
        while v.len() < total {
            let n = self.var()?;
            let n = usize::try_from(n).ok().filter(|n| *n >= 1 && *n <= total - v.len()).ok_or("a run too long")?;
            let which = self.var()?;
            if which == values.len() as u64 {
                let mut x = [0.0; N];
                for f in &mut x {
                    *f = self.f32()?;
                }
                values.push(x);
            }
            let x = *values.get(which as usize).ok_or("a value that isn't there")?;
            v.resize(v.len() + n, x);
        }
        Ok(v)
    }

    /// See [`Out::steps`].
    fn steps(&mut self) -> Result<Vec<u32>, String> {
        let n = self.len()?;
        let n = self.count(n as u64, 1)?;
        let mut v = Vec::with_capacity(n);
        let mut last = 0i64;
        for _ in 0..n {
            last += unzig(self.var()?);
            v.push(u32::try_from(last).map_err(|_| "a number out of range")?);
        }
        Ok(v)
    }

    /// See [`Out::uvs`].
    fn uvs(&mut self, positions: &[[f32; 3]], normals: &[[f32; 3]]) -> Result<Vec<[f32; 2]>, String> {
        let total = self.len()?;
        if total != positions.len() || total != normals.len() {
            return Err("a mesh's vertices not all there".into());
        }
        let mut v = Vec::with_capacity(total);
        while v.len() < total {
            let same = self.var()?;
            let other = self.var()?;
            let (same, other) = (self.count(same, 0)?, self.count(other, 8)?);
            if same.saturating_add(other) > total - v.len() || same + other == 0 {
                return Err("a run too long".into());
            }
            for k in v.len()..v.len() + same {
                v.push(world_uv(Vec3::from_array(positions[k]), Vec3::from_array(normals[k])));
            }
            for _ in 0..other {
                v.push([self.f32()?, self.f32()?]);
            }
        }
        Ok(v)
    }

    /// See [`Out::collision`].
    fn collision(&mut self, meshes: &[MeshBuf]) -> Result<Vec<[Vec3; 3]>, String> {
        let total = self.len()?;
        // (Room made for no more than a few million at first, in case
        // `total` is wrong.)
        let mut v = Vec::with_capacity(total.min(1 << 22));
        let mut ends = [0usize; MAT_COUNT];
        while v.len() < total {
            let head = self.var()?;
            let n = usize::try_from(head >> 1).ok().filter(|n| *n >= 1 && *n <= total - v.len()).ok_or("a run too long")?;
            if head & 1 == 0 {
                let m = self.var()? as usize;
                let mesh = meshes.get(m).ok_or("a mesh that isn't there")?;
                let first = usize::try_from(ends[m] as i64 + unzig(self.var()?)).map_err(|_| "a triangle that isn't there")?;
                for t in first..first + n {
                    v.push(triangle(mesh, t).ok_or("a triangle that isn't there")?);
                }
                ends[m] = first + n;
            } else {
                for _ in 0..n {
                    v.push([self.vec3()?, self.vec3()?, self.vec3()?]);
                }
            }
        }
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Preset;

    /// Everything in `w`, as it is (bit for bit), to compare two worlds by.
    fn plain(w: &World) -> Vec<u8> {
        let mut o = Out(Vec::new());
        put(&mut o, w, true).unwrap();
        o.0
    }

    #[test]
    fn a_baked_world_reads_back_as_it_was() {
        let mut w = Preset::Valley.generate().unwrap();
        // (It has no decals: some of its triangles taken for them, and one
        // of no mesh's.)
        let m = &w.meshes[Mat::Plain as usize];
        w.decals = (5..9).map(|t| triangle(m, t).unwrap()).chain([[Vec3::X, Vec3::Y, Vec3::Z]]).collect();
        let file = write(&w).unwrap();
        let back = read(&file).unwrap();
        assert!(plain(&back) == plain(&w), "not the same");
        assert!(back.decals == w.decals);
        // Its trees, each with its own share of the world as that's
        // numbered now: the same triangles as before.
        assert!(w.trees.len() > 20 && back.trees.len() == w.trees.len());
        for (a, b) in w.trees.iter().zip(&back.trees) {
            assert!((a.base, a.height, &a.corners, &a.indices) == (b.base, b.height, &b.corners, &b.indices));
            assert!(!a.solid.is_empty() && w.collision[a.solid.start as usize..a.solid.end as usize] == back.collision[b.solid.start as usize..b.solid.end as usize]);
        }
        // Its buildings are built again: what's theirs of the world is
        // there as it was, and their own meshes and lightmaps.
        assert!(w.built.len() == 2 && back.built.len() == 2 && !w.lamps.is_empty() && !w.panes.is_empty(), "the valley has lit rooms and glass to check");
        assert!(back.collision == w.collision && back.panes == w.panes && back.lamps.len() == w.lamps.len());
        for (a, b) in w.built.iter().zip(&back.built) {
            assert!(a.collision == b.collision && a.panes == b.panes && a.lamps == b.lamps && !a.collision.is_empty() && !a.lamps.is_empty());
            assert!(a.meshes.len() == b.meshes.len() && a.meshes.iter().zip(&b.meshes).all(|(x, y)| x.0 == y.0 && x.1.positions == y.1.positions && x.1.uv1 == y.1.uv1));
            assert_eq!(a.lightmap.as_ref().map(|l| &l.texels), b.lightmap.as_ref().map(|l| &l.texels));
        }
        // The shorter ways of writing some of it all came into it.
        let (mut worked_out, mut theirs, mut not) = (0, 0, 0);
        for m in &w.meshes {
            worked_out += (0..m.uvs.len()).filter(|&k| bits(world_uv(Vec3::from_array(m.positions[k]), Vec3::from_array(m.normals[k]))) == bits(m.uvs[k])).count();
        }
        let mut found = HashMap::new();
        for m in &w.meshes {
            for t in 0..m.indices.len() / 3 {
                found.insert(triangle(m, t).unwrap().map(|p| bits(p.to_array())), ());
            }
        }
        for t in &w.collision {
            if found.contains_key(&t.map(|p| bits(p.to_array()))) { theirs += 1 } else { not += 1 }
        }
        assert!(worked_out > 0 && worked_out < w.meshes.iter().map(|m| m.uvs.len()).sum::<usize>(), "{worked_out} texture coordinates worked out");
        assert!(theirs > 0 && not > 0, "collision: {theirs} the meshes' own, {not} not");
        // (And baked, a fraction of the size.)
        assert!(file.len() * 3 < plain(&w).len(), "{} bytes of {}", file.len(), plain(&w).len());
    }

    #[test]
    fn a_world_baked_otherwise_or_damaged_is_not_read() {
        let w = Preset::Valley.generate().unwrap();
        let file = write(&w).unwrap();
        let mut later = file.clone();
        later[8] ^= 2;
        assert!(read(&later).is_err_and(|e| e.contains("format")));
        assert!(read(&file[..file.len() - 1]).is_err());
        assert!(read(&file[..100]).is_err());
        assert!(read(b"not a world at all").is_err());
        // Damaged in the middle: an error, or a world, but no panic; and
        // likewise uncompressed.
        for at in [40, file.len() / 3, file.len() / 2, file.len() - 9] {
            let mut bad = file.clone();
            bad[at] ^= 0x5a;
            let _ = read(&bad);
        }
        let mut o = Out(Vec::new());
        put(&mut o, &w, false).unwrap();
        for at in (0..o.0.len()).step_by(o.0.len() / 40) {
            let mut bad = o.0.clone();
            bad[at] ^= 0x5a;
            let _ = get(&mut In { bytes: &bad, at: 0 });
        }
    }

    #[test]
    fn whole_numbers_and_runs_go_and_come_back() {
        let mut o = Out(Vec::new());
        let nums = [0, 1, 0, u32::MAX, 7, 7, 300, 2, u32::MAX - 1, 0];
        o.steps(&nums).unwrap();
        let runs = [[1.0, -0.0], [1.0, -0.0], [0.0, 0.0], [1.0, -0.0], [f32::NAN, 2.0], [f32::NAN, 2.0]];
        o.runs(&runs).unwrap();
        o.var(u64::MAX);
        let mut i = In { bytes: &o.0, at: 0 };
        assert_eq!(i.steps().unwrap(), nums);
        assert_eq!(i.runs::<2>(runs.len()).unwrap().into_iter().map(bits).collect::<Vec<_>>(), runs.map(bits));
        assert_eq!(i.var().unwrap(), u64::MAX);
        assert_eq!(i.at, o.0.len());
        assert!(zig(-1) == 1 && zig(1) == 2 && unzig(zig(i64::MIN)) == i64::MIN);
    }
}
