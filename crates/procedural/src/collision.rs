//! Static triangle-soup collision: a uniform grid for broad phase and
//! capsule / sphere vs triangle tests for narrow phase. Moving solids (the
//! props, simulated in the game's `physics`, and the vehicles) sit on top:
//! characters are pushed out of them like out of walls, and rays stop at
//! them. Boxes are tested here; other shapes by parry's queries. With many
//! about, a ray or a body looks only at those binned into the columns about
//! it.

use bevy_math::prelude::*;
use bevy_platform::collections::HashMap;
use parry3d::math::Pose;
use parry3d::query::{self, Ray};
use parry3d::shape::{Cylinder, Segment, SharedShape, Triangle};

use crate::Pane;
use crate::warp::{CUT, Map, Reach};

/// What shape a moving solid is (centred on its middle, upright along y).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Form {
    /// A box, [`Obb::half`] each way.
    #[default]
    Cuboid,
    Ball(f32),
    /// Half the length of its straight middle, and its radius.
    Capsule { half: f32, radius: f32 },
    Cylinder { half: f32, radius: f32 },
    /// The point up.
    Cone { half: f32, radius: f32 },
    /// A ramp in the box [`Obb::half`] each way: nothing at +z, its full
    /// height at -z.
    Wedge,
}

/// The corners of a wedge `half` each way.
pub fn wedge_points(half: Vec3) -> [Vec3; 6] {
    let h = half;
    [
        Vec3::new(-h.x, -h.y, h.z),
        Vec3::new(h.x, -h.y, h.z),
        Vec3::new(-h.x, -h.y, -h.z),
        Vec3::new(h.x, -h.y, -h.z),
        Vec3::new(-h.x, h.y, -h.z),
        Vec3::new(h.x, h.y, -h.z),
    ]
}

/// A solid that moves (a box, or [`Form`] another shape inside the box).
#[derive(Clone, Copy, Debug)]
pub struct Obb {
    pub pos: Vec3,
    pub rot: Quat,
    /// Half its size each way (the box it fits in).
    pub half: Vec3,
    /// How it's moving, so whatever stands on it can ride along.
    pub vel: Vec3,
    pub spin: Vec3,
    /// How heavy it is (kg), for what runs into it.
    pub mass: f32,
    pub form: Form,
}

impl Obb {
    /// Velocity of the point of the box at `p`.
    pub fn point_velocity(&self, p: Vec3) -> Vec3 {
        self.vel + self.spin.cross(p - self.pos)
    }

    fn pose(&self) -> Pose {
        Pose::from_parts(self.pos, self.rot)
    }

    /// Its shape for parry's queries (None: a plain box, tested here).
    fn shape(&self) -> Option<SharedShape> {
        Some(match self.form {
            Form::Cuboid => return None,
            Form::Ball(r) => SharedShape::ball(r),
            Form::Capsule { half, radius } => SharedShape::capsule_y(half, radius),
            Form::Cylinder { half, radius } => SharedShape::cylinder(half, radius),
            Form::Cone { half, radius } => SharedShape::cone(half, radius),
            Form::Wedge => SharedShape::convex_hull(&wedge_points(self.half))?,
        })
    }
}

/// How segment `pq` and solid `b` (of `shape`) touch: how far apart, the
/// nearest points on each, and the way out of the solid (below zero apart:
/// how deep the segment's in). None if further apart than `within`.
fn segment_contact(p: Vec3, q: Vec3, b: &Obb, shape: &SharedShape, within: f32) -> Option<(f32, Vec3, Vec3, Vec3)> {
    let q = if p.distance_squared(q) < 1e-10 { p + Vec3::Y * 1e-4 } else { q };
    let c = query::contact(&Pose::IDENTITY, &Segment::new(p, q), &b.pose(), shape.as_ref(), within).ok()??;
    Some((c.dist, c.point1, c.point2, c.normal2))
}

/// Where something pushed a character out of it.
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    /// Out of the surface, towards the character.
    pub normal: Vec3,
    /// On the surface.
    pub point: Vec3,
    /// Which of [`CollisionWorld::boxes`] it was (None: the static world).
    pub body: Option<u32>,
    /// Met through a warp (by the part of the character that's through an
    /// end, at the far end: see [`depenetrate_along`]): the map from the
    /// character's side to where what it met really is. `normal` and
    /// `point` are as the character has them, on its side, brought back
    /// through the end. None, nearly always.
    pub through: Option<Map>,
}

/// What a ray ran into.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    /// How far along the segment (0..1).
    pub t: f32,
    /// Facing open space.
    pub normal: Vec3,
    /// Which of [`CollisionWorld::boxes`] it was (None: the static world).
    pub body: Option<u32>,
    /// Which of the world's triangles (None: a box).
    pub tri: Option<u32>,
}

/// A vehicle's shell, as what's shot or swung meets it
/// ([`CollisionWorld::ray_breaking`]): not its boxes (which are what
/// everything else meets of it), but what's drawn of it, panel by panel and
/// pane by pane, so that a shot goes out of (or into) it where there's a
/// way: an open side, a window that's broken, a door that's come off.
#[derive(Clone, Debug)]
pub struct Shell {
    /// Whose it is, for whoever put it here to know it by.
    pub tag: u64,
    /// Which of [`CollisionWorld::boxes`] are its.
    pub boxes: std::ops::Range<usize>,
    /// Where it is, and how it's turned: its parts are in its frame.
    pub pos: Vec3,
    pub rot: Quat,
    pub parts: Vec<ShellPart>,
}

/// A part of a [`Shell`] that's there to be hit: which of the vehicle's
/// parts it's of, whether it's that part's glass, its triangles as it was
/// built and what they lie within (`lo` to `hi`), and how it's turned
/// since about its `pivot` (a door swung open).
#[derive(Clone, Debug)]
pub struct ShellPart {
    pub piece: u32,
    pub glass: bool,
    pub tris: std::sync::Arc<Vec<[Vec3; 3]>>,
    pub lo: Vec3,
    pub hi: Vec3,
    pub pivot: Vec3,
    pub turn: Quat,
}

/// Where a ray met a [`Shell`]: how far along it (0..1), the normal there
/// (facing back along the ray), which shell (by its place among them) and
/// which part of the vehicle, and whether that's glass.
#[derive(Clone, Copy, Debug)]
pub struct ShellHit {
    pub t: f32,
    pub normal: Vec3,
    pub shell: usize,
    pub piece: u32,
    pub glass: bool,
}

impl Shell {
    /// Where the segment `from → to` first meets it, if it does.
    fn ray(&self, shell: usize, from: Vec3, to: Vec3) -> Option<ShellHit> {
        let inv = self.rot.inverse();
        let (o, d) = (inv * (from - self.pos), inv * (to - from));
        let mut best: Option<ShellHit> = None;
        for part in &self.parts {
            // (As the part was built: turned back about its pivot.)
            let (o, d) = match part.turn == Quat::IDENTITY {
                true => (o, d),
                false => (part.pivot + part.turn.inverse() * (o - part.pivot), part.turn.inverse() * d),
            };
            // (Only if it goes through what the part lies within.)
            let (mut t0, mut t1) = (0.0f32, best.map_or(1.0, |b| b.t));
            for a in 0..3 {
                let (lo, hi) = (part.lo[a] - 1e-3, part.hi[a] + 1e-3);
                if d[a].abs() < 1e-12 {
                    if o[a] < lo || o[a] > hi {
                        t1 = -1.0;
                    }
                    continue;
                }
                let (a0, a1) = ((lo - o[a]) / d[a], (hi - o[a]) / d[a]);
                (t0, t1) = (t0.max(a0.min(a1)), t1.min(a0.max(a1)));
            }
            if t0 > t1 {
                continue;
            }
            for tri in part.tris.iter() {
                let Some(t) = ray_triangle(o, d, *tri).filter(|t| best.is_none_or(|b| *t < b.t)) else { continue };
                let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or_zero();
                let n = if n.dot(d) > 0.0 { -n } else { n };
                best = Some(ShellHit { t, normal: self.rot * (part.turn * n), shell, piece: part.piece, glass: part.glass });
            }
        }
        best
    }
}

/// A pane of glass broken: which, where it was hit, and which way (and how
/// hard: m/s) its pieces go.
#[derive(Clone, Copy, Debug)]
pub struct Broken {
    pub pane: u32,
    pub at: Vec3,
    pub blow: Vec3,
}

/// What the triangles of a pane of glass put in after the world was made
/// are tagged: this and the pane's number.
pub const PANE: u32 = 0xC000_0000;

/// A broken triangle is put here, far below anything, out of the way.
const PARKED: f32 = -1.0e6;

/// Whether `t` is one put out of the way.
fn parked(t: &[Vec3; 3]) -> bool {
    t[0].y < PARKED * 0.5
}

/// Where a triangle being listed in the grid's cells is known to be listed
/// already: nowhere (it's new), in the cells from one to another (those it
/// reached before it moved), or it may be anywhere.
#[derive(Clone, Copy, PartialEq)]
enum Listed {
    Nowhere,
    Within(IVec3, IVec3),
    Anywhere,
}

/// The grid's cells reach this many beyond the triangles once something's
/// been put outside it; and it's made afresh once this many triangles have
/// come to be in cells since (or an eighth of its own entries, if that's
/// more).
const GROWN: f32 = 6.0;
const EXTRA: usize = 4096;

#[derive(Default)]
#[cfg_attr(feature = "bevy", derive(bevy_ecs::prelude::Resource))]
pub struct CollisionWorld {
    /// The height of the water's surface, wherever there's water (none:
    /// minus infinity). Water isn't solid: things swim in it.
    pub water: f32,
    /// A surf map's: steep slopes are slid on (the game's `player`).
    pub surf: bool,
    /// Which way is down in it ([`crate::pull`]): straight down everywhere
    /// (level), but in a world with masses of its own. Whatever moves
    /// through the world has it from here.
    pub pull: crate::pull::Field,
    /// The warps' ends in it ([`crate::warp`]): none, in most. Whatever
    /// moves through the world, or looks through it, has them from here;
    /// the game sets them each frame. An open one is a hole in what's
    /// behind it for what's in front: a plain ray stops at it ([`Self::ray`]
    /// and the rest), and a character's pushed out of nothing beyond it
    /// ([`depenetrate_along`]). [`Self::ray_through`] and the like follow a
    /// line on through.
    pub warps: crate::warp::Warps,
    /// Moving boxes, refreshed every frame by the physics
    /// ([`Self::boxes`]), and where they are for finding those about
    /// something quickly (none: not worked out for them as they are now).
    boxes: Vec<Obb>,
    box_grid: Option<BoxGrid>,
    box_scratch: Vec<u32>,
    /// What's at the far ends of the warps a character's pushed out of
    /// things reaches through, as it's gathered.
    far: Far,
    /// Those of [`Self::boxes`] that rays go through (they're solid to
    /// everything else): the vehicle being driven, which its driver sees
    /// and shoots out of from inside.
    pub skip: std::ops::Range<usize>,
    /// More of them that rays go through for now: the vehicle a creature
    /// sits in, while it looks out of it (the game's `enemies`).
    pub inside: std::ops::Range<usize>,
    /// The vehicles' shells: what a shot or a blade meets of each, rather
    /// than its boxes ([`Self::ray_breaking`]; put in afresh with their
    /// boxes). Those of [`Self::boxes`] that such rays go through, shell
    /// and all, for now ([`Self::apart`]: the vehicle someone swings a
    /// blade in, who's seen to its shell themselves). And the panes of
    /// glass such rays have hit ([`Self::shattered`]: whose shell, which
    /// part), for whoever's they are to break.
    pub shells: Vec<Shell>,
    pub apart: std::ops::Range<usize>,
    pub shattered: Vec<(u64, u32)>,
    /// Whether rays meet the vehicles' shells rather than their boxes just
    /// now (within [`Self::ray_breaking`]).
    fine: bool,
    /// What's drawn of the world and isn't solid ([`unsolid`]: a wall's
    /// outer skin nobody can get to, trim), in a world of its own: nothing
    /// meets it, but whoever asks what's to be seen somewhere (the game's
    /// `warp_view`) must ask it too. None: nothing's drawn that isn't
    /// solid, or nobody's said.
    pub drawn: Option<Box<CollisionWorld>>,
    tris: Vec<[Vec3; 3]>,
    origin: Vec3,
    inv_cell: f32,
    dims: IVec3,
    /// CSR layout: triangles of grid cell `i` are `items[starts[i]..starts[i + 1]]`.
    starts: Vec<u32>,
    items: Vec<u32>,
    stamp: Vec<u32>,
    stamp_id: u32,
    /// Panes of glass: their triangles come after all the others (four
    /// each, both ways round, the first at `pane_first`), solid until
    /// they're broken; and those broken, for the world's drawing and the
    /// simulation to catch up with (the game's `windows`, `props`).
    panes: Vec<Pane>,
    pane_first: u32,
    broken: Vec<bool>,
    pub breaks: Vec<Broken>,
    pub unsimulated: Vec<u32>,
    /// Panes put in since the world was made ([`Self::add_panes`]: those
    /// after the first `glazed`): where each one's four triangles begin
    /// (among those put in, tagged [`PANE`] and its number). And those
    /// put in or taken out since the drawing last caught up.
    glazed: u32,
    pane_tris: Vec<u32>,
    pub repaned: Vec<u32>,
    /// A floor that moves (see the game's `swell`): its triangles the first
    /// so many, binned over all the heights they reach, rewritten as it
    /// moves.
    floor: Option<FloorTris>,
    /// How many of the first triangles are a moving floor's, and the
    /// heights they go between (what they're binned over).
    moving: (usize, f32, f32),
    /// Triangles put in since it was made ([`Self::add_triangles`]): after
    /// all the others (the panes' too), the first at `added_first`, each
    /// with a tag from whoever put it in.
    added_first: u32,
    tags: Vec<u32>,
    /// Stretches of the world's own triangles tagged as well
    /// ([`Self::tag_range`]: a building's): from, to, the tag; in order.
    owned: Vec<(u32, u32, u32)>,
    /// Where triangles came to be since the grid was last made (those put
    /// in, those moved: [`Self::set_triangle`]): by grid cell, looked
    /// through as the cell's own are; and how many entries in all. Past a
    /// share of the grid's own, the grid is made afresh.
    extra: HashMap<u32, Vec<u32>>,
    extra_len: usize,
    /// How many cells the grid reaches beyond the triangles every way: one,
    /// until something's put outside it (then more, so the next thing
    /// needn't have it made afresh again).
    margin: f32,
}

/// A moving floor's triangles: where its points are across, and each
/// triangle's corners among them.
#[derive(Clone, Debug, Default)]
pub struct FloorTris {
    pub across: Vec<Vec2>,
    pub corners: Vec<[u32; 3]>,
    /// How far it reaches above and below the height it's at in the middle
    /// (and that height).
    pub reach: f32,
    pub middle: f32,
}

/// The triangles of `meshes` (what's drawn) that aren't among `solid`: the
/// same three corners, to the bit, whichever comes first (a face drawn and
/// solid is put in both from the same numbers). As they're drawn: wound
/// the way they face. None with no area.
pub fn unsolid<'a>(meshes: impl IntoIterator<Item = &'a crate::build::MeshBuf>, solid: &[[Vec3; 3]]) -> Vec<[Vec3; 3]> {
    // (Its corners in one order, 0 and -0 the same.)
    let key = |t: &[Vec3; 3]| {
        let mut k = t.map(|p| (p + Vec3::ZERO).to_array().map(f32::to_bits));
        k.sort_unstable();
        k
    };
    // (A number for a triangle, the same for the same corners in any order.)
    let print = |t: &[Vec3; 3]| {
        let corner = |p: Vec3| {
            let [x, y, z] = (p + Vec3::ZERO).to_array().map(|v| v.to_bits() as u64);
            (x << 32 | y).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ z.wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        };
        corner(t[0]).wrapping_add(corner(t[1])).wrapping_add(corner(t[2]))
    };
    let meshes: Vec<&crate::build::MeshBuf> = meshes.into_iter().filter(|buf| buf.indices.len() >= 3).collect();
    let drawn = |m: usize, k: usize| {
        let corner = |i: u32| meshes[m].positions.get(i as usize).copied().map(Vec3::from_array);
        match meshes[m].indices.as_chunks::<3>().0.get(k)?.map(corner) {
            [Some(a), Some(b), Some(c)] => Some([a, b, c]),
            _ => None,
        }
    };
    // Most of what's drawn is solid, and put in both in the same order,
    // mesh by mesh: going through the solid ones once, each is looked for
    // where the meshes have got to (in the one the last was found in, a
    // few on as well, past what isn't solid). Those found so are solid
    // without a table of all the solid ones, which was most of the time
    // this took.
    const AHEAD: usize = 8;
    let mut found: Vec<Vec<bool>> = meshes.iter().map(|buf| vec![false; buf.indices.len() / 3]).collect();
    let mut next = vec![0; meshes.len()];
    let mut last = 0;
    for s in solid {
        for turn in 0..meshes.len() {
            let m = (last + turn) % meshes.len();
            let ahead = if turn == 0 { AHEAD } else { 1 };
            if let Some(k) = (next[m]..next[m] + ahead).find(|&k| drawn(m, k) == Some(*s)) {
                found[m][k] = true;
                (next[m], last) = (k + 1, m);
                break;
            }
        }
    }
    // The rest are looked for among all the solid ones, in whatever order
    // their corners and they are: by their numbers first, which few if any
    // of the solid ones have.
    let found = &found;
    let all = (0..meshes.len()).flat_map(|m| (0..found[m].len()).filter(move |&k| !found[m][k]).map(move |k| (m, k)));
    let rest: Vec<[Vec3; 3]> = all.filter_map(|(m, k)| drawn(m, k)).filter(|[a, b, c]| (*b - *a).cross(*c - *a).length_squared() > 1e-10).collect();
    let prints: bevy_platform::collections::HashSet<u64> = rest.iter().map(print).collect();
    let known: bevy_platform::collections::HashSet<[[u32; 3]; 3]> = solid.iter().filter(|s| prints.contains(&print(s))).map(key).collect();
    if known.is_empty() {
        return rest;
    }
    rest.into_iter().filter(|t| !known.contains(&key(t))).collect()
}

impl CollisionWorld {
    /// A world of `tris` and `panes` of glass, its broad phase's cells
    /// `cell` across.
    pub fn with_panes(tris: Vec<[Vec3; 3]>, panes: Vec<Pane>, cell: f32) -> Self {
        Self::with_floor(tris, panes, cell, None)
    }

    /// [`CollisionWorld::with_panes`], the first of `tris` a floor that
    /// moves, as `floor` says.
    pub fn with_floor(mut tris: Vec<[Vec3; 3]>, panes: Vec<Pane>, cell: f32, floor: Option<FloorTris>) -> Self {
        let pane_first = tris.len() as u32;
        for p in &panes {
            let [a, b, c, d] = p.corners();
            tris.extend([[a, b, c], [a, c, d], [a, c, b], [a, d, c]]);
        }
        let mut world = Self::binned(tris, cell, floor.as_ref().map(|f| (f.corners.len(), f.middle - f.reach, f.middle + f.reach)));
        world.floor = floor;
        world.pane_first = pane_first;
        world.broken = vec![false; panes.len()];
        world.glazed = panes.len() as u32;
        world.panes = panes;
        world
    }

    pub fn new(tris: Vec<[Vec3; 3]>, cell: f32) -> Self {
        Self::binned(tris, cell, None)
    }

    /// A world of `tris`, the first so many of them (if `moving` says) a
    /// floor that moves between two heights: binned over all of them.
    fn binned(tris: Vec<[Vec3; 3]>, cell: f32, moving: Option<(usize, f32, f32)>) -> Self {
        let mut world = Self {
            water: f32::NEG_INFINITY,
            surf: false,
            pull: Default::default(),
            warps: Default::default(),
            boxes: Vec::new(),
            skip: 0..0,
            inside: 0..0,
            shells: Vec::new(),
            apart: 0..0,
            shattered: Vec::new(),
            fine: false,
            drawn: None,
            origin: Vec3::ZERO,
            inv_cell: 1.0 / cell,
            dims: IVec3::ONE,
            starts: Vec::new(),
            items: Vec::new(),
            stamp: Vec::new(),
            stamp_id: 0,
            box_grid: None,
            box_scratch: Vec::new(),
            far: Far::default(),
            pane_first: tris.len() as u32,
            panes: Vec::new(),
            broken: Vec::new(),
            breaks: Vec::new(),
            unsimulated: Vec::new(),
            glazed: 0,
            pane_tris: Vec::new(),
            repaned: Vec::new(),
            floor: None,
            moving: moving.unwrap_or((0, 0.0, 0.0)),
            added_first: tris.len() as u32,
            tags: Vec::new(),
            owned: Vec::new(),
            extra: HashMap::default(),
            extra_len: 0,
            margin: 1.0,
            tris,
        };
        world.bin();
        world
    }

    /// The grid made afresh for the triangles as they are now, reaching
    /// [`Self::margin`] cells beyond them every way. (Not for those taken
    /// out, parked far below.)
    fn bin(&mut self) {
        // (A world made of nothing, with no cells to speak of.)
        if self.inv_cell <= 0.0 || !self.inv_cell.is_finite() {
            self.inv_cell = 0.5;
        }
        self.margin = self.margin.max(1.0);
        let cell = 1.0 / self.inv_cell;
        let (moving, low, high) = self.moving;
        // (Each triangle's reach: a moving one's as high and low as it goes.)
        let span = |k: usize, t: &[Vec3; 3]| {
            let (mut lo, mut hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
            if k < moving {
                (lo.y, hi.y) = (lo.y.min(low), hi.y.max(high));
            }
            (lo, hi)
        };
        let mut min = Vec3::splat(f32::MAX);
        let mut max = Vec3::splat(f32::MIN);
        for (k, t) in self.tris.iter().enumerate().filter(|(_, t)| !parked(t)) {
            let (lo, hi) = span(k, t);
            min = min.min(lo);
            max = max.max(hi);
        }
        if min.x > max.x {
            min = Vec3::ZERO;
            max = Vec3::ONE;
        }
        self.origin = min - Vec3::splat(cell * self.margin);
        self.dims = ((max - self.origin + Vec3::splat(cell * self.margin)) / cell).ceil().as_ivec3().max(IVec3::ONE);
        let ncells = (self.dims.x * self.dims.y * self.dims.z) as usize;
        let mut counts = vec![0u32; ncells + 1];
        let ranges: Vec<Option<(IVec3, IVec3)>> = self
            .tris
            .iter()
            .enumerate()
            .map(|(k, t)| {
                let (lo, hi) = span(k, t);
                self.cell_range(lo, hi)
            })
            .collect();
        for r in ranges.iter().flatten() {
            self.for_cells(*r, |i| counts[i] += 1);
        }
        let mut acc = 0;
        for c in counts.iter_mut() {
            let n = *c;
            *c = acc;
            acc += n;
        }
        let mut fill = counts.clone();
        let mut items = vec![0u32; acc as usize];
        for (ti, r) in ranges.iter().enumerate() {
            if let Some(r) = r {
                self.for_cells(*r, |i| {
                    items[fill[i] as usize] = ti as u32;
                    fill[i] += 1;
                });
            }
        }
        self.starts = counts;
        self.items = items;
        self.stamp = vec![0; self.tris.len()];
        self.stamp_id = 0;
        self.extra.clear();
        self.extra_len = 0;
    }

    /// The moving boxes, refreshed every frame by the physics.
    pub fn boxes(&self) -> &[Obb] {
        &self.boxes
    }

    /// The moving boxes, to change (where they are is worked out afresh
    /// when next wanted).
    pub fn boxes_mut(&mut self) -> &mut Vec<Obb> {
        self.box_grid = None;
        &mut self.boxes
    }

    /// Which of the boxes might reach into the stretch from `lo` to `hi`
    /// across (x and z), going by the squares about their bounding spheres,
    /// in order; all of them if there are only a few. Into `out`.
    fn boxes_about(&mut self, lo: Vec2, hi: Vec2, out: &mut Vec<u32>) {
        out.clear();
        if self.boxes.len() < BOX_GRID_FROM {
            out.extend(0..self.boxes.len() as u32);
            return;
        }
        let grid = self.box_grid.get_or_insert_with(|| BoxGrid::new(&self.boxes));
        if !grid.near(lo, hi, out) {
            out.clear();
            out.extend(0..self.boxes.len() as u32);
        }
    }

    fn cell_range(&self, min: Vec3, max: Vec3) -> Option<(IVec3, IVec3)> {
        let lo = ((min - self.origin) * self.inv_cell).floor().as_ivec3().max(IVec3::ZERO);
        let hi = ((max - self.origin) * self.inv_cell).floor().as_ivec3().min(self.dims - IVec3::ONE);
        (lo.cmple(hi).all()).then_some((lo, hi))
    }

    fn for_cells(&self, (lo, hi): (IVec3, IVec3), mut f: impl FnMut(usize)) {
        for z in lo.z..=hi.z {
            for y in lo.y..=hi.y {
                for x in lo.x..=hi.x {
                    f(((z * self.dims.y + y) * self.dims.x + x) as usize);
                }
            }
        }
    }

    /// Indices of triangles whose grid cells overlap the box.
    pub fn query(&mut self, min: Vec3, max: Vec3, out: &mut Vec<u32>) {
        out.clear();
        let Some(range) = self.cell_range(min, max) else { return };
        self.stamp_id = self.stamp_id.wrapping_add(1);
        if self.stamp_id == 0 {
            self.stamp.fill(0);
            self.stamp_id = 1;
        }
        let id = self.stamp_id;
        let (starts, items, stamp) = (&self.starts, &self.items, &mut self.stamp);
        let dims = self.dims;
        for z in range.0.z..=range.1.z {
            for y in range.0.y..=range.1.y {
                for x in range.0.x..=range.1.x {
                    let i = ((z * dims.y + y) * dims.x + x) as usize;
                    let more = if self.extra.is_empty() { None } else { self.extra.get(&(i as u32)) };
                    for &t in items[starts[i] as usize..starts[i + 1] as usize].iter().chain(more.into_iter().flatten()) {
                        if stamp[t as usize] != id {
                            stamp[t as usize] = id;
                            out.push(t);
                        }
                    }
                }
            }
        }
    }

    /// Triangles put in (a wall built, a floor laid: the game's `edit`),
    /// each tagged `tag`: where the first is among [`Self::triangles`] (the
    /// rest follow it), after all there were.
    pub fn add_triangles(&mut self, tris: &[[Vec3; 3]], tag: u32) -> u32 {
        let first = self.tris.len() as u32;
        self.tris.extend_from_slice(tris);
        self.tags.resize(self.tris.len() - self.added_first as usize, tag);
        self.stamp.resize(self.tris.len(), 0);
        for i in first..self.tris.len() as u32 {
            if !self.place(i, Listed::Nowhere) {
                break;
            }
        }
        first
    }

    /// Triangle `i` is `tri` from now on (moved, reshaped).
    pub fn set_triangle(&mut self, i: u32, tri: [Vec3; 3]) {
        let t = self.tris[i as usize];
        let was = if parked(&t) { None } else { self.cell_range(t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2])) };
        self.tris[i as usize] = tri;
        self.place(i, was.map_or(Listed::Anywhere, |(lo, hi)| Listed::Within(lo, hi)));
    }

    /// Triangle `i` taken out for good: rays and bodies go through where it
    /// was. (Tiny and far below, but still a triangle: the indices stay as
    /// they were.)
    pub fn remove_triangle(&mut self, i: u32) {
        let t = &mut self.tris[i as usize];
        let p = Vec3::new(t[0].x, PARKED, t[0].z);
        *t = [p, p + Vec3::X * 1e-3, p + Vec3::Z * 1e-3];
    }

    /// Whether triangle `i` has been taken out (a broken pane's too).
    pub fn removed(&self, i: u32) -> bool {
        self.tris.get(i as usize).is_none_or(parked)
    }

    /// The tag triangle `i` was put in with, if it was put in after the
    /// world was made ([`Self::add_triangles`]), or has been given since
    /// ([`Self::tag_range`]).
    pub fn tag(&self, i: u32) -> Option<u32> {
        match i.checked_sub(self.added_first) {
            Some(k) => self.tags.get(k as usize).copied(),
            None => {
                let k = self.owned.partition_point(|r| r.1 <= i);
                self.owned.get(k).filter(|r| r.0 <= i).map(|r| r.2)
            }
        }
    }

    /// The world's own triangles from `range.start` up to `range.end`
    /// tagged `tag` (as if put in with it: a building's, kept apart from
    /// the ground it stands on).
    pub fn tag_range(&mut self, range: std::ops::Range<u32>, tag: u32) {
        if range.start < range.end && range.end <= self.added_first {
            let at = self.owned.partition_point(|r| r.0 < range.start);
            self.owned.insert(at, (range.start, range.end, tag));
        }
    }

    /// Whether triangle `i` is one of a moving floor's.
    pub fn of_floor(&self, i: u32) -> bool {
        (i as usize) < self.moving.0
    }

    /// The triangles put in after the world was made, those taken out
    /// again among them (see [`Self::removed`]).
    pub fn added_triangles(&self) -> &[[Vec3; 3]] {
        &self.tris[self.added_first as usize..]
    }

    /// Triangle `i`, where it is now, listed in the grid cells it reaches
    /// (those it isn't in already, going by where it's `listed`). False if
    /// the grid was made afresh instead, every triangle's place with it: it
    /// reached beyond the grid, or enough have been listed since it was
    /// made.
    fn place(&mut self, i: u32, listed: Listed) -> bool {
        let t = self.tris[i as usize];
        if parked(&t) {
            return true;
        }
        let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
        let top = self.origin + self.dims.as_vec3() / self.inv_cell;
        if lo.cmplt(self.origin).any() || hi.cmpgt(top).any() {
            self.margin = GROWN;
            self.bin();
            return false;
        }
        let Some((from, to)) = self.cell_range(lo, hi) else { return true };
        for z in from.z..=to.z {
            for y in from.y..=to.y {
                for x in from.x..=to.x {
                    let cell = IVec3::new(x, y, z);
                    // (In the cells it reached before it moved, it's listed.)
                    if matches!(listed, Listed::Within(a, b) if cell.cmpge(a).all() && cell.cmple(b).all()) {
                        continue;
                    }
                    let c = ((z * self.dims.y + y) * self.dims.x + x) as usize;
                    let known = listed != Listed::Nowhere && self.items[self.starts[c] as usize..self.starts[c + 1] as usize].contains(&i);
                    let more = self.extra.entry(c as u32).or_default();
                    if !known && (listed == Listed::Nowhere || !more.contains(&i)) {
                        more.push(i);
                        self.extra_len += 1;
                    }
                }
            }
        }
        if self.extra_len > EXTRA.max(self.items.len() / 8) {
            self.bin();
            return false;
        }
        true
    }

    /// All its triangles (panes of glass after the world's own, broken
    /// ones far away; then those put in since: [`Self::add_triangles`]).
    pub fn triangles(&self) -> &[[Vec3; 3]] {
        &self.tris
    }

    /// Its triangles but the panes of glass'.
    pub fn solid_triangles(&self) -> &[[Vec3; 3]] {
        &self.tris[..self.pane_first as usize]
    }

    /// Those that stay put: not the panes of glass, nor a moving floor's.
    pub fn still_triangles(&self) -> &[[Vec3; 3]] {
        let first = self.floor.as_ref().map_or(0, |f| f.corners.len());
        &self.tris[first..self.pane_first as usize]
    }

    /// [`CollisionWorld::still_triangles`] in two lots: those tagged less
    /// than `apart` or not at all, and those tagged `apart` or more.
    pub fn still_apart(&self, apart: u32) -> (Vec<[Vec3; 3]>, Vec<[Vec3; 3]>) {
        let first = self.floor.as_ref().map_or(0, |f| f.corners.len());
        let (mut rest, mut own) = (Vec::new(), Vec::new());
        for i in first..self.pane_first as usize {
            if self.tag(i as u32).is_some_and(|tag| tag >= apart) { own.push(self.tris[i]) } else { rest.push(self.tris[i]) }
        }
        (rest, own)
    }

    /// The moving floor, if there is one.
    pub fn floor(&self) -> Option<&FloorTris> {
        self.floor.as_ref()
    }

    /// The moving floor's points at these heights now (in the order of
    /// [`FloorTris::across`]): its triangles rewritten where they are.
    pub fn move_floor(&mut self, heights: &[f32]) {
        let Some(floor) = &self.floor else { return };
        if heights.len() != floor.across.len() {
            return;
        }
        // (Only its heights change; kept within those it was binned for.)
        let (lo, hi) = (floor.middle - floor.reach, floor.middle + floor.reach);
        for (t, c) in self.tris.iter_mut().zip(&floor.corners) {
            for (v, k) in t.iter_mut().zip(c) {
                v.y = heights[*k as usize].clamp(lo, hi);
            }
        }
    }

    /// Its panes of glass, broken or not.
    pub fn panes(&self) -> &[Pane] {
        &self.panes
    }

    pub fn pane_broken(&self, pane: u32) -> bool {
        self.broken.get(pane as usize).copied().unwrap_or(true)
    }

    /// The pane of glass triangle `tri` is part of, if it is.
    pub fn pane_of(&self, tri: u32) -> Option<u32> {
        if tri >= self.added_first {
            return self.tag(tri).and_then(|t| t.checked_sub(PANE)).filter(|k| (*k as usize) < self.panes.len());
        }
        tri.checked_sub(self.pane_first).map(|k| k / 4).filter(|k| *k < self.glazed)
    }

    /// Where pane `pane`'s four triangles begin.
    fn pane_at(&self, pane: u32) -> Option<usize> {
        match pane.checked_sub(self.glazed) {
            None => Some((self.pane_first + 4 * pane) as usize),
            Some(k) => self.pane_tris.get(k as usize).map(|t| *t as usize),
        }
    }

    /// More panes of glass put in (a building's, built again): the number
    /// of the first (the rest follow it).
    pub fn add_panes(&mut self, panes: &[Pane]) -> u32 {
        let first = self.panes.len() as u32;
        for (k, p) in panes.iter().enumerate() {
            let [a, b, c, d] = p.corners();
            let pane = first + k as u32;
            let at = self.add_triangles(&[[a, b, c], [a, c, d], [a, c, b], [a, d, c]], PANE + pane);
            self.pane_tris.push(at);
            self.panes.push(*p);
            self.broken.push(false);
            self.repaned.push(pane);
        }
        first
    }

    /// Panes `panes` taken out, without a sound (the building they were in
    /// is built again without them): gone as broken ones are.
    pub fn retire_panes(&mut self, panes: std::ops::Range<u32>) {
        for pane in panes {
            let Some(first) = self.pane_at(pane).filter(|_| self.broken.get(pane as usize) == Some(&false)) else { continue };
            self.broken[pane as usize] = true;
            for t in first..first + 4 {
                self.remove_triangle(t as u32);
            }
            self.repaned.push(pane);
            self.unsimulated.push(pane);
        }
    }

    /// Break pane `pane`, hit at `at`, its pieces going along `blow`: its
    /// triangles out of the way for good (rays and bodies go through where
    /// it was), and noted for the drawing and the simulation. False if it
    /// already was.
    pub fn break_pane(&mut self, pane: u32, at: Vec3, blow: Vec3) -> bool {
        let Some(gone) = self.broken.get_mut(pane as usize).filter(|b| !**b) else { return false };
        *gone = true;
        // (Tiny and far below, but still a triangle: the grid and the
        // indices stay as they were.)
        let c = self.panes[pane as usize].centre;
        let Some(first) = self.pane_at(pane) else { return false };
        for t in &mut self.tris[first..first + 4] {
            let p = Vec3::new(c.x, PARKED, c.z);
            *t = [p, p + Vec3::X * 1e-3, p + Vec3::Z * 1e-3];
        }
        self.breaks.push(Broken { pane, at, blow });
        self.unsimulated.push(pane);
        true
    }

    /// As [`Self::ray`], but panes of glass in the way break (hit along
    /// `blow`) and it goes on through them. This is what's shot, thrown or
    /// swung: of a vehicle it meets the shell ([`Shell`]) rather than the
    /// boxes, whoever's driving it, so it goes out of one (or into one)
    /// where there's a way and is stopped where there's none (the hit's
    /// body is the vehicle's first box). A pane of a vehicle's glass stops
    /// it and is noted to be broken ([`Self::shattered`]): the next one
    /// goes through.
    pub fn ray_breaking(&mut self, from: Vec3, to: Vec3, blow: Vec3) -> Option<Hit> {
        self.fine = true;
        let hit = loop {
            let Some(hit) = self.ray(from, to) else { break None };
            let Some(pane) = hit.tri.and_then(|t| self.pane_of(t)) else { break Some(hit) };
            self.break_pane(pane, from.lerp(to, hit.t), blow);
        };
        self.fine = false;
        hit
    }

    /// Where the segment `from → to` first meets the shell of the vehicle
    /// whose boxes are `boxes`, if it does (nothing comes of it: for
    /// someone in it to see whether there's a way out for a shot).
    pub fn shell_ray(&self, boxes: &std::ops::Range<usize>, from: Vec3, to: Vec3) -> Option<ShellHit> {
        let k = self.shells.iter().position(|s| s.boxes == *boxes)?;
        self.shells[k].ray(k, from, to)
    }

    /// As [`Self::ray`], seeing through panes of glass (none broken): where
    /// something would end up if they broke as it went.
    pub fn ray_past_glass(&mut self, from: Vec3, to: Vec3) -> Option<Hit> {
        let len = from.distance(to).max(1e-6);
        let mut start = 0.0;
        loop {
            let hit = self.ray(from.lerp(to, start), to)?;
            let t = start + (1.0 - start) * hit.t;
            if hit.tri.and_then(|tri| self.pane_of(tri)).is_none() {
                return Some(Hit { t, ..hit });
            }
            start = t + 1e-3 / len;
            if start >= 1.0 {
                return None;
            }
        }
    }

    /// Breaks the panes of glass from `from` to `to`, up to whatever else
    /// is in the way: how many.
    pub fn break_along(&mut self, from: Vec3, to: Vec3, blow: Vec3) -> usize {
        let mut n = 0;
        while let Some((t, _, tri)) = self.raycast_static_tri(from, to)
            && let Some(pane) = self.pane_of(tri)
        {
            self.break_pane(pane, from.lerp(to, t), blow);
            n += 1;
        }
        n
    }

    /// Something going at `vel` from `points` (on it) for `dt`, reaching
    /// `reach` beyond them: the panes of glass in its way break (only if
    /// it's going faster than `fast`, m/s).
    pub fn smash(&mut self, points: &[Vec3], vel: Vec3, dt: f32, reach: f32, fast: f32) {
        let speed = vel.length();
        if speed <= fast || self.panes.is_empty() {
            return;
        }
        let ahead = vel / speed * (speed * dt + reach);
        for &p in points {
            self.break_along(p, p + ahead, vel * 0.6);
        }
    }

    /// A blast at `at` reaching `radius`: every pane of glass within it
    /// breaks, blown outwards (at up to `push`, m/s).
    pub fn break_near(&mut self, at: Vec3, radius: f32, push: f32) {
        if self.panes.is_empty() {
            return;
        }
        // Only those with triangles in the grid's cells about it (a city
        // has tens of thousands).
        let mut tris = Vec::new();
        self.query(at - Vec3::splat(radius), at + Vec3::splat(radius), &mut tris);
        let mut panes: Vec<u32> = tris.into_iter().filter_map(|t| self.pane_of(t)).collect();
        panes.sort_unstable();
        panes.dedup();
        for k in panes {
            let k = k as usize;
            let near = self.panes[k].nearest(at);
            let d = near.distance(at);
            if !self.broken[k] && d < radius {
                let out = (near - at).normalize_or(self.panes[k].normal);
                self.break_pane(k as u32, near, out * push * (1.0 - d / radius).max(0.3));
            }
        }
    }

    pub fn tri(&self, i: u32) -> [Vec3; 3] {
        self.tris[i as usize]
    }

    /// Nearest surface crossed by the segment `from → to`, boxes included:
    /// how far along it (0..1) and its normal, which faces open space.
    pub fn raycast(&mut self, from: Vec3, to: Vec3) -> Option<(f32, Vec3)> {
        self.ray(from, to).map(|h| (h.t, h.normal))
    }

    /// Like [`Self::raycast`], also telling which box (if any) was hit.
    /// (Every plain ray stops short of the first open warp in its way, and
    /// sees nothing beyond it: [`crate::warp::Warps::stop`].)
    pub fn ray(&mut self, from: Vec3, to: Vec3) -> Option<Hit> {
        match self.warps.stop(from, to) {
            None => self.ray_plain(from, to),
            Some(s) if s > 0.0 => self.ray_plain(from, from.lerp(to, s)).map(|h| Hit { t: h.t * s, ..h }),
            Some(_) => None,
        }
    }

    /// [`Self::ray`], as if there were no warps.
    fn ray_plain(&mut self, from: Vec3, to: Vec3) -> Option<Hit> {
        let mut best = self.static_tri_plain(from, to).map(|(t, normal, tri)| Hit { t, normal, body: None, tri: Some(tri) });
        // (Only those in the squares it crosses, and of those, those it comes
        // within the bounding sphere of: with many about, most are nowhere
        // near.)
        let mut near = std::mem::take(&mut self.box_scratch);
        self.boxes_about(from.xz().min(to.xz()), from.xz().max(to.xz()), &mut near);
        // (The shells to be met in place of their boxes: a bit for each of
        // the first so many, which is more than there ever are near a ray.)
        let mut shells = 0u64;
        for &i in &near {
            let (i, b) = (i as usize, &self.boxes[i as usize]);
            if self.fine
                && let Some(k) = self.shells.iter().position(|s| s.boxes.contains(&i))
                && k < 64
            {
                if !self.apart.contains(&i) && passes_within(from, to - from, b.pos, b.half.length() + SHELL_OUT) {
                    shells |= 1 << k;
                }
                continue;
            }
            if self.skip.contains(&i) || self.inside.contains(&i) || !passes_within(from, to - from, b.pos, b.half.length()) {
                continue;
            }
            if let Some((t, normal)) = ray_box(b, from, to - from)
                && best.is_none_or(|h| t < h.t)
            {
                best = Some(Hit { t, normal, body: Some(i as u32), tri: None });
            }
        }
        self.box_scratch = near;
        let mut glass = None;
        for k in (0..self.shells.len().min(64)).filter(|k| shells & (1 << k) != 0) {
            let shell = &self.shells[k];
            if let Some(h) = shell.ray(k, from, to).filter(|h| best.is_none_or(|b| h.t < b.t)) {
                best = Some(Hit { t: h.t, normal: h.normal, body: Some(shell.boxes.start as u32), tri: None });
                glass = h.glass.then_some((shell.tag, h.piece));
            }
        }
        if let Some(pane) = glass.filter(|g| !self.shattered.contains(g)) {
            self.shattered.push(pane);
        }
        best
    }

    /// Nearest triangle crossed by the segment `from → to`: how far along
    /// it (0..1) and the triangle's normal from its winding, which faces open
    /// space. Walks the grid cells along the segment (3D DDA) and stops at
    /// the first cell that holds a hit, so long rays stay cheap.
    pub fn raycast_static(&mut self, from: Vec3, to: Vec3) -> Option<(f32, Vec3)> {
        self.raycast_static_tri(from, to).map(|(t, n, _)| (t, n))
    }

    /// Whether `p` is under the ground of one of the world's masses
    /// ([`CollisionWorld::pull`]) with no way back up: well below where its
    /// surface would be, and straight up from it the underside of that
    /// ground (the back of a triangle: they face open space), not open sky
    /// (a hollow among hills, a pit dug) nor something built over it.
    /// Whatever let it through, inside a planetoid it would hang at the
    /// middle for good: nothing falls off the bottom of such a world. Never,
    /// in a level world.
    pub fn buried(&mut self, p: Vec3) -> bool {
        if self.pull.level() {
            return false;
        }
        let pull = self.pull.at(p);
        if pull.height > -BURIED {
            return false;
        }
        // (As far up as the ground's ever heaped over its smooth surface.)
        let reach = 12.0 - pull.height;
        self.raycast_static(p, p + pull.up * reach).is_some_and(|(_, normal)| normal.dot(pull.up) > 0.0)
    }

    /// As [`Self::raycast_static`], also telling which triangle.
    pub fn raycast_static_tri(&mut self, from: Vec3, to: Vec3) -> Option<(f32, Vec3, u32)> {
        match self.warps.stop(from, to) {
            None => self.static_tri_plain(from, to),
            Some(s) if s > 0.0 => self.static_tri_plain(from, from.lerp(to, s)).map(|(t, normal, tri)| (t * s, normal, tri)),
            Some(_) => None,
        }
    }

    /// [`Self::raycast_static_tri`], as if there were no warps.
    fn static_tri_plain(&mut self, from: Vec3, to: Vec3) -> Option<(f32, Vec3, u32)> {
        self.static_tri_where(from, to, false)
    }

    /// Whether the segment `from → to` crosses the front of any of the
    /// world's triangles (the face its winding has: the one that's drawn),
    /// as if there were no warps. Their backs don't count, though two lie
    /// back to back (a floor with no thickness): from inside a wall, its
    /// faces aren't in the way of what's seen.
    pub fn faced(&mut self, from: Vec3, to: Vec3) -> bool {
        self.static_tri_where(from, to, true).is_some()
    }

    /// [`Self::static_tri_plain`]; `fronts`: only triangles met from the
    /// side their winding faces.
    fn static_tri_where(&mut self, from: Vec3, to: Vec3, fronts: bool) -> Option<(f32, Vec3, u32)> {
        let d = to - from;
        let cell = 1.0 / self.inv_cell;
        // Clip the segment to the grid.
        let (lo, hi) = (self.origin, self.origin + self.dims.as_vec3() * cell);
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for a in 0..3 {
            if d[a].abs() < 1e-12 {
                if from[a] < lo[a] || from[a] > hi[a] {
                    return None;
                }
                continue;
            }
            let (ta, tb) = ((lo[a] - from[a]) / d[a], (hi[a] - from[a]) / d[a]);
            t0 = t0.max(ta.min(tb));
            t1 = t1.min(ta.max(tb));
        }
        if t0 > t1 || self.tris.is_empty() {
            return None;
        }
        self.stamp_id = self.stamp_id.wrapping_add(1);
        if self.stamp_id == 0 {
            self.stamp.fill(0);
            self.stamp_id = 1;
        }
        let id = self.stamp_id;
        let start = from + d * t0;
        let mut c = ((start - self.origin) * self.inv_cell).floor().as_ivec3().clamp(IVec3::ZERO, self.dims - IVec3::ONE);
        let step = IVec3::from_array(d.to_array().map(|v| if v > 1e-12 { 1 } else if v < -1e-12 { -1 } else { 0 }));
        let mut t_next = Vec3::INFINITY;
        let mut t_step = Vec3::INFINITY;
        for a in 0..3 {
            if step[a] != 0 {
                let edge = self.origin[a] + (c[a] + (step[a] > 0) as i32) as f32 * cell;
                t_next[a] = (edge - from[a]) / d[a];
                t_step[a] = cell / d[a].abs();
            }
        }
        let mut best: Option<(f32, Vec3, u32)> = None;
        loop {
            let i = ((c.z * self.dims.y + c.y) * self.dims.x + c.x) as usize;
            let more = if self.extra.is_empty() { None } else { self.extra.get(&(i as u32)) };
            for &ti in self.items[self.starts[i] as usize..self.starts[i + 1] as usize].iter().chain(more.into_iter().flatten()) {
                let ti = ti as usize;
                if self.stamp[ti] == id {
                    continue;
                }
                self.stamp[ti] = id;
                if let Some(t) = ray_triangle(from, d, self.tris[ti])
                    && best.is_none_or(|(bt, ..)| t < bt)
                {
                    let [a, b, c] = self.tris[ti];
                    let normal = (b - a).cross(c - a);
                    if !fronts || normal.dot(d) < 0.0 {
                        best = Some((t, normal.normalize_or_zero(), ti as u32));
                    }
                }
            }
            // A hit inside this cell can't be beaten by anything further on.
            let exit = t_next.min_element().min(t1);
            if best.is_some_and(|(t, ..)| t <= exit) || exit >= t1 {
                break;
            }
            let a = if t_next.x <= t_next.y && t_next.x <= t_next.z { 0 } else if t_next.y <= t_next.z { 1 } else { 2 };
            c[a] += step[a];
            if c[a] < 0 || c[a] >= self.dims[a] {
                break;
            }
            t_next[a] += t_step[a];
        }
        best
    }

    /// Nothing solid between `a` and `b`.
    pub fn clear(&mut self, a: Vec3, b: Vec3) -> bool {
        self.raycast(a, b).is_none()
    }

    /// Nothing but glass between `a` and `b` (in sight, through windows).
    pub fn clear_past_glass(&mut self, a: Vec3, b: Vec3) -> bool {
        self.ray_past_glass(a, b).is_none()
    }

    /// Is `p` inside something solid? Looks straight up: seeing the back of
    /// the first surface above means it's the top of whatever `p` is in.
    /// Needs surfaces wound to face open space.
    pub fn inside_solid(&mut self, p: Vec3) -> bool {
        let top = self.origin.y + self.dims.y as f32 / self.inv_cell;
        if p.y >= top {
            return false;
        }
        self.raycast(p, Vec3::new(p.x, top, p.z)).is_some_and(|(_, n)| n.y > 0.0)
    }

    /// A ray from `from` to `to` followed on through the warps it goes into
    /// ([`crate::warp::Warps::legs`]), leg by leg, as [`Self::ray`] would
    /// see each: what it hit first, if anything. With no warps in the way,
    /// [`Self::ray`] exactly.
    pub fn ray_through(&mut self, from: Vec3, to: Vec3) -> Through {
        let legs = self.warps.legs(from, to);
        for leg in &legs {
            if let Some(hit) = self.ray(leg.from, leg.to) {
                return Through { hit: Some(hit), leg: *leg, at: leg.at(hit.t), legs };
            }
        }
        let leg = *legs.last();
        Through { hit: None, leg, at: leg.to, legs }
    }

    /// Nothing solid on the straight line from `a` to `b` (where it ends,
    /// as it goes on from `a`, not where `b` is), followed on through the
    /// warps it goes into. Not if it goes into more in a row than are
    /// followed ([`crate::warp::Legs::cut`]): it can't be seen that far.
    pub fn clear_through(&mut self, a: Vec3, b: Vec3) -> bool {
        let legs = self.warps.legs(a, b);
        !legs.cut() && legs.iter().all(|leg| self.clear(leg.from, leg.to))
    }

    /// Whether something at `a` sees `b` (both real places), past glass
    /// ([`Self::clear_past_glass`]), and where it sees it: straight, or
    /// through one warp (see [`Self::sees_with`]).
    pub fn sees(&mut self, a: Vec3, b: Vec3) -> Option<Seen> {
        self.sees_with(a, b, |world, p, q| world.clear_past_glass(p, q))
    }

    /// [`Self::sees`], `clear` saying whether there's nothing in the way
    /// from one point to another (a plain ray's test: [`Self::clear`],
    /// [`Self::clear_past_glass`]). Straight on, if no open warp's in the
    /// way and it's clear; else through the open warp it's seen through
    /// shortest, if any: `b`'s image seen from `a` (where it seems to be:
    /// aim there and a shot gets to it) is such that the line from `a` to it
    /// goes into that warp first, and it's clear up to the warp and from
    /// its other end to `b` (with no other warp on the way). One warp deep.
    pub fn sees_with(&mut self, a: Vec3, b: Vec3, mut clear: impl FnMut(&mut CollisionWorld, Vec3, Vec3) -> bool) -> Option<Seen> {
        if self.warps.stop(a, b).is_none() && clear(self, a, b) {
            return Some(Seen { at: b, via: None, map: crate::warp::Map::SAME, dist: a.distance(b) });
        }
        let mut best: Option<Seen> = None;
        for i in 0..self.warps.gates().len() as u32 {
            if !self.warps.open(i) {
                continue;
            }
            let image = self.warps.map(self.warps.gates()[i as usize].twin).point(b);
            let dist = a.distance(image);
            if best.is_some_and(|s| s.dist <= dist) {
                continue;
            }
            let Some(p) = self.warps.pass(a, image).filter(|p| p.gate == i) else { continue };
            let out = p.landed(p.at);
            if self.warps.stop(out, b).is_none() && clear(self, a, p.at) && clear(self, out, b) {
                best = Some(Seen { at: image, via: Some(i), map: p.map, dist });
            }
        }
        best
    }
}

/// A ray followed through the warps ([`CollisionWorld::ray_through`]):
/// what it hit (its `t` along `leg`, the leg it hit on), where it ended (the
/// hit, or the end of the last leg; in that leg's space), and all its legs.
/// It went `leg.before + hit.t * leg.length()` in all.
#[derive(Clone, Copy, Debug)]
pub struct Through {
    pub hit: Option<Hit>,
    pub leg: crate::warp::Leg,
    pub at: Vec3,
    pub legs: crate::warp::Legs,
}

/// How something's seen ([`CollisionWorld::sees`]): where it seems to be
/// (itself, or its image through a warp); through which warp's end, if
/// one; from the looker's space to its; and how far along the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub at: Vec3,
    pub via: Option<u32>,
    pub map: crate::warp::Map,
    pub dist: f32,
}

/// How far under a mass's smooth surface (m) something's looked at for
/// being under its ground for good ([`CollisionWorld::buried`]): nearer
/// it than this it's standing on it, or in a dip of it.
const BURIED: f32 = 1.5;

/// With fewer boxes than this, looking at every one is as quick as working
/// out where they are.
const BOX_GRID_FROM: usize = 48;

/// [`CollisionWorld::boxes`] binned into square columns by where their
/// bounding spheres reach across (x and z), so a ray or a body need only
/// look at those in the columns about it.
struct BoxGrid {
    /// The corner of the first column, how wide each is (its inverse), and
    /// how many there are each way; none if a box isn't finite.
    min: Vec2,
    inv_cell: f32,
    dims: Option<(usize, usize)>,
    /// Column `i`'s boxes are `items[starts[i]..starts[i + 1]]`.
    starts: Vec<u32>,
    items: Vec<u32>,
    /// Marks those already met in this look (one can be in a few columns).
    stamp: Vec<u32>,
    stamp_id: u32,
}

impl BoxGrid {
    fn new(boxes: &[Obb]) -> BoxGrid {
        // (A centimetre over, for rounding.)
        let reach = |b: &Obb| (b.pos.xz() - Vec2::splat(b.half.length() + 0.01), b.pos.xz() + Vec2::splat(b.half.length() + 0.01));
        let mut grid = BoxGrid { min: Vec2::ZERO, inv_cell: 1.0, dims: None, starts: Vec::new(), items: Vec::new(), stamp: vec![0; boxes.len()], stamp_id: 0 };
        if !boxes.iter().all(|b| b.pos.is_finite() && b.half.is_finite()) {
            return grid;
        }
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for b in boxes {
            let (a, c) = reach(b);
            (lo, hi) = (lo.min(a), hi.max(c));
        }
        // Columns about twice as wide as the boxes are apart, but no more
        // of them than a few for each box.
        let size = (hi - lo).max(Vec2::ONE);
        let mut cell = (size.x * size.y * 4.0 / boxes.len() as f32).sqrt().clamp(1.0, 8.0);
        while (size.x / cell + 1.0) * (size.y / cell + 1.0) > (4 * boxes.len() + 64) as f32 {
            cell *= 1.5;
        }
        let dims = ((size.x / cell) as usize + 1, (size.y / cell) as usize + 1);
        (grid.min, grid.inv_cell, grid.dims) = (lo, 1.0 / cell, Some(dims));
        let mut counts = vec![0u32; dims.0 * dims.1 + 1];
        let spans: Vec<_> = boxes.iter().map(reach).map(|(a, c)| grid.span(a, c)).collect();
        for &((x0, z0), (x1, z1)) in &spans {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    counts[z * dims.0 + x + 1] += 1;
                }
            }
        }
        for c in 0..dims.0 * dims.1 {
            counts[c + 1] += counts[c];
        }
        let mut fill = counts.clone();
        grid.items = vec![0; counts[dims.0 * dims.1] as usize];
        for (k, &((x0, z0), (x1, z1))) in spans.iter().enumerate() {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    grid.items[fill[z * dims.0 + x] as usize] = k as u32;
                    fill[z * dims.0 + x] += 1;
                }
            }
        }
        grid.starts = counts;
        grid
    }

    /// The columns from `lo` to `hi` across (those beyond the ends taken as
    /// the end ones).
    fn span(&self, lo: Vec2, hi: Vec2) -> ((usize, usize), (usize, usize)) {
        let (nx, nz) = self.dims.unwrap_or((1, 1));
        let at = |p: Vec2| {
            let i = ((p - self.min) * self.inv_cell).max(Vec2::ZERO);
            ((i.x as usize).min(nx - 1), (i.y as usize).min(nz - 1))
        };
        (at(lo), at(hi))
    }

    /// The boxes in the columns from `lo` to `hi` across (a centimetre
    /// over), each once, in order, into `out`. False if it can't say (then
    /// any might be).
    fn near(&mut self, lo: Vec2, hi: Vec2, out: &mut Vec<u32>) -> bool {
        let Some((nx, _)) = self.dims else { return false };
        if !(lo.is_finite() && hi.is_finite()) {
            return false;
        }
        let ((x0, z0), (x1, z1)) = self.span(lo - Vec2::splat(0.01), hi + Vec2::splat(0.01));
        // (A long way across, as many columns as boxes: no quicker.)
        if (x1 - x0 + 1) * (z1 - z0 + 1) > self.stamp.len() / 2 {
            return false;
        }
        self.stamp_id = self.stamp_id.wrapping_add(1);
        if self.stamp_id == 0 {
            self.stamp.fill(0);
            self.stamp_id = 1;
        }
        for z in z0..=z1 {
            for x in x0..=x1 {
                let c = z * nx + x;
                for &k in &self.items[self.starts[c] as usize..self.starts[c + 1] as usize] {
                    if self.stamp[k as usize] != self.stamp_id {
                        self.stamp[k as usize] = self.stamp_id;
                        out.push(k);
                    }
                }
            }
        }
        out.sort_unstable();
        true
    }
}

/// How far a vehicle's shell may reach out of its boxes (m): mirrors,
/// bumpers, an open door.
const SHELL_OUT: f32 = 1.2;

/// Whether the segment `from + t·d` (t in 0..1) comes within `r` of `c`.
fn passes_within(from: Vec3, d: Vec3, c: Vec3, r: f32) -> bool {
    let t = ((c - from).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
    let r = r + 1e-3;
    (from + d * t).distance_squared(c) <= r * r
}

/// Where the ray `from + t·d` (t in 0..1) crosses a triangle, either side
/// (Möller–Trumbore).
fn ray_triangle(from: Vec3, d: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let pv = d.cross(e2);
    let det = e1.dot(pv);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let tv = from - a;
    let u = tv.dot(pv) * inv;
    let qv = tv.cross(e1);
    let v = d.dot(qv) * inv;
    let t = e2.dot(qv) * inv;
    // (By an edge, closer to it than these sums can be out, they're done
    // again more finely: a ray through a corner or along an edge that
    // triangles share mustn't slip between them, as a long one otherwise
    // can; nor be stopped by the end of a needle it goes metres past.)
    let slack = 8.0 * f32::EPSILON * (tv.length() * pv.length().max(d.length() * e1.length()) * inv.abs()).max(1.0);
    let within = u.min(v).min(1.0 - u - v);
    if within < -slack || !(0.0..=1.0).contains(&t) {
        return None;
    }
    if within > slack { Some(t) } else { ray_triangle_finely(from, d, [a, b, c]) }
}

/// [`ray_triangle`], in twice as many figures: a hair over its edges.
#[cold]
fn ray_triangle_finely(from: Vec3, d: Vec3, tri: [Vec3; 3]) -> Option<f32> {
    let (from, d, [a, b, c]) = (from.as_dvec3(), d.as_dvec3(), tri.map(|p| p.as_dvec3()));
    let (e1, e2) = (b - a, c - a);
    let pv = d.cross(e2);
    let det = e1.dot(pv);
    if det == 0.0 {
        return None;
    }
    let (tv, inv) = (from - a, 1.0 / det);
    let qv = tv.cross(e1);
    let (u, v, t) = (tv.dot(pv) * inv, d.dot(qv) * inv, (e2.dot(qv) * inv) as f32);
    (u >= -FINE && v >= -FINE && u + v <= 1.0 + FINE && (0.0..=1.0).contains(&t)).then_some(t)
}

/// How far over a triangle's edge a ray may go and still meet it, as a
/// share of how far across the triangle is.
const FINE: f64 = 1e-6;

/// Where the ray `from + t·d` (t in 0..1) enters a box, or leaves it if it
/// starts inside, with that face's outward normal (so from inside a ray sees
/// the back of a face, as with the triangles).
pub fn ray_box(b: &Obb, from: Vec3, d: Vec3) -> Option<(f32, Vec3)> {
    if let Some(shape) = b.shape() {
        let hit = shape.cast_ray_and_get_normal(&b.pose(), &Ray::new(from, d), 1.0, false)?;
        return Some((hit.time_of_impact, hit.normal));
    }
    let inv = b.rot.inverse();
    let (o, dir) = (inv * (from - b.pos), inv * d);
    let (mut t0, mut t1) = (f32::NEG_INFINITY, f32::INFINITY);
    let (mut n0, mut n1) = (Vec3::ZERO, Vec3::ZERO);
    for a in 0..3 {
        let h = b.half[a];
        if dir[a].abs() < 1e-12 {
            if o[a].abs() > h {
                return None;
            }
            continue;
        }
        let axis = Vec3::AXES[a];
        // Crossing the -h face, then the +h one (swapped going the other way).
        let (mut ta, mut tb, mut na, mut nb) = ((-h - o[a]) / dir[a], (h - o[a]) / dir[a], -axis, axis);
        if ta > tb {
            std::mem::swap(&mut ta, &mut tb);
            std::mem::swap(&mut na, &mut nb);
        }
        if ta > t0 {
            (t0, n0) = (ta, na);
        }
        if tb < t1 {
            (t1, n1) = (tb, nb);
        }
    }
    if t0 > t1 {
        return None;
    }
    if (0.0..=1.0).contains(&t0) {
        Some((t0, b.rot * n0))
    } else if t0 < 0.0 && (0.0..=1.0).contains(&t1) {
        Some((t1, b.rot * n1))
    } else {
        None
    }
}

/// Closest points between segment `pq` and a box: (on segment, on box).
/// Inside the box they're the same point.
pub fn closest_segment_box(p: Vec3, q: Vec3, b: &Obb) -> (Vec3, Vec3) {
    if let Some(shape) = b.shape() {
        return match segment_contact(p, q, b, &shape, f32::MAX) {
            Some((dist, on_seg, on_solid, _)) if dist > 0.0 => (on_seg, on_solid),
            Some((_, on_seg, _, _)) => (on_seg, on_seg),
            None => (p, b.pos),
        };
    }
    let inv = b.rot.inverse();
    let (a, d, h) = (inv * (p - b.pos), inv * (q - p), b.half);
    // The squared distance to the box along the segment is convex and
    // quadratic between the points where a coordinate crosses a face's
    // plane: minimise each piece.
    let mut ts = [0.0f32; 8];
    let mut n = 2;
    ts[1] = 1.0;
    for i in 0..3 {
        if d[i].abs() > 1e-12 {
            for s in [-1.0, 1.0] {
                let t = (s * h[i] - a[i]) / d[i];
                if t > 0.0 && t < 1.0 {
                    ts[n] = t;
                    n += 1;
                }
            }
        }
    }
    let ts = &mut ts[..n];
    ts.sort_by(f32::total_cmp);
    let mut best = (f32::INFINITY, 0.0);
    for w in ts.windows(2) {
        let (t0, t1) = (w[0], w[1]);
        let mid = 0.5 * (t0 + t1);
        // f(t) = qa·t² + qb·t + qc on this piece.
        let (mut qa, mut qb, mut qc) = (0.0, 0.0, 0.0);
        for i in 0..3 {
            let x = a[i] + mid * d[i];
            let off = if x > h[i] {
                a[i] - h[i]
            } else if x < -h[i] {
                a[i] + h[i]
            } else {
                continue;
            };
            qa += d[i] * d[i];
            qb += 2.0 * off * d[i];
            qc += off * off;
        }
        let t = if qa > 1e-12 { (-qb / (2.0 * qa)).clamp(t0, t1) } else { t0 };
        let f = (qa * t + qb) * t + qc;
        if f < best.0 {
            best = (f, t);
        }
    }
    let on_seg = a + d * best.1;
    (b.pos + b.rot * on_seg, b.pos + b.rot * on_seg.clamp(-h, h))
}

/// Shortest way to push a capsule (segment `p0 p1`, radius `r`) whose core
/// is inside a box out through one of its faces: direction and distance.
fn out_of_box(b: &Obb, p0: Vec3, p1: Vec3, r: f32) -> (Vec3, f32) {
    let inv = b.rot.inverse();
    let (l0, l1) = (inv * (p0 - b.pos), inv * (p1 - b.pos));
    let mut best = (Vec3::Y, f32::INFINITY);
    for a in 0..3 {
        for s in [-1.0f32, 1.0] {
            let push = b.half[a] + r - (s * l0[a]).min(s * l1[a]);
            if push < best.1 {
                best = (b.rot * (Vec3::AXES[a] * s), push);
            }
        }
    }
    best
}

/// Closest point on triangle `abc` to `p` (Ericson, Real-Time Collision Detection 5.1.5).
pub fn closest_point_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}

/// Closest points between segments `p1q1` and `p2q2` (Ericson 5.1.9).
pub fn closest_segments(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> (Vec3, Vec3) {
    let d1 = q1 - p1;
    let d2 = q2 - p2;
    let r = p1 - p2;
    let a = d1.dot(d1);
    let e = d2.dot(d2);
    let f = d2.dot(r);
    const EPS: f32 = 1e-10;
    if a <= EPS && e <= EPS {
        return (p1, p2);
    }
    let (s, t);
    if a <= EPS {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = d1.dot(r);
        if e <= EPS {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let mut ss = if denom > EPS { ((b * f - c * e) / denom).clamp(0.0, 1.0) } else { 0.0 };
            let mut tt = (b * ss + f) / e;
            if tt < 0.0 {
                tt = 0.0;
                ss = (-c / a).clamp(0.0, 1.0);
            } else if tt > 1.0 {
                tt = 1.0;
                ss = ((b - c) / a).clamp(0.0, 1.0);
            }
            s = ss;
            t = tt;
        }
    }
    (p1 + d1 * s, p2 + d2 * t)
}

/// Closest points between segment `pq` and triangle `abc`: (on segment, on triangle).
pub fn closest_segment_triangle(p: Vec3, q: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, Vec3) {
    if p == q {
        return (p, closest_point_triangle(p, a, b, c));
    }
    let n = (b - a).cross(c - a);
    let dp = n.dot(p - a);
    let dq = n.dot(q - a);
    if (dp > 0.0) != (dq > 0.0) {
        let x = p + (q - p) * (dp / (dp - dq));
        // (Through it if it's inside every edge: the nearest point worked
        // out afresh can be off by more than the hair asked for, out on a
        // big triangle, and the segment then taken to be beside it, to be
        // pushed out of it by its far end the wrong way. As a body can be
        // that's come out of a warp with its feet under the floor there.)
        let inside = || [(a, b), (b, c), (c, a)].into_iter().all(|(u, v)| (v - u).cross(x - u).dot(n) >= 0.0);
        if closest_point_triangle(x, a, b, c).distance_squared(x) < 1e-10 || inside() {
            return (x, x);
        }
    }
    let mut best = (p, closest_point_triangle(p, a, b, c));
    let mut best_d = best.0.distance_squared(best.1);
    let mut consider = |pair: (Vec3, Vec3)| {
        let d = pair.0.distance_squared(pair.1);
        if d < best_d {
            best_d = d;
            best = pair;
        }
    };
    consider((q, closest_point_triangle(q, a, b, c)));
    consider(closest_segments(p, q, a, b));
    consider(closest_segments(p, q, b, c));
    consider(closest_segments(p, q, c, a));
    best
}

/// Most contacts [`depenetrate`] resolves per call.
const MAX_PUSHES: usize = 8;

/// What's at the far ends of the warps a character reaches through, found
/// once before it's pushed out of things ([`Far::gather`]).
#[derive(Default)]
struct Far {
    ends: Vec<Reach>,
    /// The far sides' triangles about the part that's through, cut down to
    /// what's past the far end's plane ([`Reach::cut`]: not what the far
    /// end's flat on, nor what's behind it); and which of `ends` each is at.
    tris: Vec<([Vec3; 3], usize)>,
    /// The far sides' boxes about it (by their places in
    /// [`CollisionWorld::boxes`]), their shapes if they're not plain boxes,
    /// and which end.
    boxes: Vec<(u32, Option<SharedShape>, usize)>,
    found: Vec<u32>,
}

impl Far {
    /// What's at the far end of each open end a body (its middle at `pos`,
    /// within `r` of `pos ± half·up`) reaches through, about where the part
    /// that's through is, within `reach` of it (as far as the body may be
    /// pushed meanwhile): from the world's own (taken, to be put back).
    fn gather(world: &mut CollisionWorld, pos: Vec3, up: Vec3, half: f32, r: f32, reach: f32) -> Far {
        let mut far = std::mem::take(&mut world.far);
        far.ends.clear();
        far.tris.clear();
        far.boxes.clear();
        far.ends.extend(world.warps.reaching(pos, pos - up * half, pos + up * half, r + reach));
        if far.ends.is_empty() {
            return far;
        }
        let mut about = std::mem::take(&mut world.box_scratch);
        for (k, end) in far.ends.iter().enumerate() {
            let at = end.map.point(pos);
            let ext = Vec3::splat(half + r + reach);
            world.query(at - ext, at + ext, &mut far.found);
            for &ti in &far.found {
                end.cut(world.tri(ti), |t| far.tris.push((t, k)));
            }
            world.boxes_about(at.xz() - ext.xz(), at.xz() + ext.xz(), &mut about);
            for &i in &about {
                let b = &world.boxes[i as usize];
                let (size, near) = (b.half.length(), half + r + reach);
                if b.pos.distance_squared(at) < (size + near).powi(2) && end.out_of(b.pos) > -size {
                    far.boxes.push((i, b.shape(), k));
                }
            }
        }
        world.box_scratch = about;
        far
    }
}

/// Push a vertical capsule (segment `pos ± half·Y`, radius `r`; `half = 0`
/// gives a sphere) out of all triangles and boxes. Adds the contacts.
/// ([`depenetrate_along`], for one that stands along another way.)
///
/// Contacts are resolved one at a time, deepest first. Next to the triangle
/// under the capsule, a neighbour's closest point is often the edge they
/// share, and its normal leans away from that edge: pushing along it would
/// shove the capsule sideways at every seam of a flat floor, and towards the
/// middle at the top edges of walls. The deepest contact is the closest
/// point of the whole surface, so its normal is right, and pushing out along
/// it clears such edge contacts.
pub fn depenetrate(
    world: &mut CollisionWorld,
    scratch: &mut Vec<u32>,
    pos: &mut Vec3,
    half: f32,
    r: f32,
    contacts: &mut Vec<Contact>,
) {
    depenetrate_along(world, scratch, pos, Vec3::Y, half, r, contacts);
}

/// [`depenetrate`] for a capsule standing along `up` (a unit vector: the
/// way up is for it, see [`crate::pull`]) rather than y: segment
/// `pos ± half·up`.
pub fn depenetrate_along(
    world: &mut CollisionWorld,
    scratch: &mut Vec<u32>,
    pos: &mut Vec3,
    up: Vec3,
    half: f32,
    r: f32,
    contacts: &mut Vec<Contact>,
) {
    let ext = up.abs() * half + Vec3::splat(r + 0.25);
    world.query(*pos - ext, *pos + ext, scratch);
    // Boxes within reach (by bounding sphere); a pile of small cubes could
    // hold more than this, but then the nearest few are what matter. Those
    // of other shapes, with their shapes.
    let mut near = [0u32; 32];
    let mut shapes: [Option<SharedShape>; 32] = Default::default();
    let mut n_near = 0;
    let mut about = std::mem::take(&mut world.box_scratch);
    let around = Vec2::splat(half + r + 0.25);
    world.boxes_about(pos.xz() - around, pos.xz() + around, &mut about);
    for &i in &about {
        let b = &world.boxes[i as usize];
        let reach = b.half.length() + half + r + 0.25;
        if b.pos.distance_squared(*pos) < reach * reach && n_near < near.len() {
            near[n_near] = i;
            shapes[n_near] = b.shape();
            n_near += 1;
        }
    }
    world.box_scratch = about;
    // (What's through an open warp's opening from its middle is in the
    // warp's hole, and doesn't count: see [`crate::warp::Warps::beyond`].
    // The part of it that's through one is at the far end, though, and what
    // it meets there counts instead: [`crate::warp::Warps::past`].)
    let holes = !world.warps.is_empty();
    let far = if holes { Far::gather(world, *pos, up, half, r, 0.25) } else { Far::default() };
    for _ in 0..MAX_PUSHES {
        let p0 = *pos - up * half;
        let p1 = *pos + up * half;
        let mut best = (r - 1e-4) * (r - 1e-4);
        let mut deepest = None;
        // (Only triangles whose bounds come within its reach: in a busy part
        // of the world most of those in the grid cells about it are well
        // away. A centimetre over, for rounding.)
        let (lo, hi) = (p0.min(p1) - Vec3::splat(r + 0.01), p0.max(p1) + Vec3::splat(r + 0.01));
        for &ti in scratch.iter() {
            let [a, b, c] = world.tri(ti);
            if a.max(b).max(c).cmplt(lo).any() || a.min(b).min(c).cmpgt(hi).any() {
                continue;
            }
            let (ps, pt) = closest_segment_triangle(p0, p1, a, b, c);
            let d2 = ps.distance_squared(pt);
            if d2 < best && !(holes && world.warps.beyond(*pos, pt)) {
                best = d2;
                deepest = Some((None, ti, ps, pt));
            }
        }
        // (For other shapes, the way out and how far, worked out here.)
        let mut out = None;
        for (j, &k) in near[..n_near].iter().enumerate() {
            let b = &world.boxes[k as usize];
            if let Some(shape) = &shapes[j] {
                let Some((dist, ps, pb, n)) = segment_contact(p0, p1, b, shape, r) else { continue };
                let d2 = dist.max(0.0).powi(2);
                if dist < r - 1e-4 && d2 < best && !(holes && world.warps.beyond(*pos, pb)) {
                    best = d2;
                    deepest = Some((Some(k), 0, ps, pb));
                    out = Some((n, r - dist));
                }
                continue;
            }
            let (ps, pb) = closest_segment_box(p0, p1, b);
            let d2 = ps.distance_squared(pb);
            if d2 < best && !(holes && world.warps.beyond(*pos, pb)) {
                best = d2;
                deepest = Some((Some(k), 0, ps, pb));
                out = None;
            }
        }
        // What the part of it through an end meets at the far end: the
        // same, of its image there (each the far end's of `far.ends`).
        let mut via = None;
        for (e, end) in far.ends.iter().enumerate() {
            let (q0, q1) = (end.map.point(p0), end.map.point(p1));
            let (lo, hi) = (q0.min(q1) - Vec3::splat(r + 0.01), q0.max(q1) + Vec3::splat(r + 0.01));
            for (j, ([a, b, c], _)) in far.tris.iter().enumerate().filter(|(_, t)| t.1 == e) {
                if a.max(*b).max(*c).cmplt(lo).any() || a.min(*b).min(*c).cmpgt(hi).any() {
                    continue;
                }
                let (ps, pt) = closest_segment_triangle(q0, q1, *a, *b, *c);
                let d2 = ps.distance_squared(pt);
                if d2 < best && world.warps.past(end.gate, *pos, end.back.point(pt)) {
                    best = d2;
                    (deepest, out, via) = (Some((None, j as u32, ps, pt)), None, Some(e));
                }
            }
            // (A box isn't cut down as the triangles are: one stood right
            // against the far end is met on its plane. Whether what's met is
            // past the end is asked of a point a hair inside it.)
            for (k, shape, _) in far.boxes.iter().filter(|b| b.2 == e) {
                let b = &world.boxes[*k as usize];
                if let Some(shape) = shape {
                    let Some((dist, ps, pb, n)) = segment_contact(q0, q1, b, shape, r) else { continue };
                    let d2 = dist.max(0.0).powi(2);
                    if dist < r - 1e-4 && d2 < best && world.warps.past(end.gate, *pos, end.back.point(pb - n * CUT)) {
                        best = d2;
                        (deepest, out, via) = (Some((Some(*k), 0, ps, pb)), Some((n, r - dist)), Some(e));
                    }
                    continue;
                }
                let (ps, pb) = closest_segment_box(q0, q1, b);
                let d2 = ps.distance_squared(pb);
                let inside = if d2 > 1e-10 { (pb - ps) / d2.sqrt() } else { -out_of_box(b, q0, q1, r).0 };
                if d2 < best && world.warps.past(end.gate, *pos, end.back.point(pb + inside * CUT)) {
                    best = d2;
                    (deepest, out, via) = (Some((Some(*k), 0, ps, pb)), None, Some(e));
                }
            }
        }
        let Some((body, ti, ps, pt)) = deepest else { break };
        let d = best.sqrt();
        // (Where it is, as what it met has it: at the far end, if it met it
        // through one.)
        let (middle, (p0, p1)) = match via {
            Some(e) => (far.ends[e].map.point(*pos), (far.ends[e].map.point(p0), far.ends[e].map.point(p1))),
            None => (*pos, (p0, p1)),
        };
        let (n, push) = if let Some(out) = out.filter(|_| body.is_some()) {
            out
        } else if d > 1e-5 {
            ((ps - pt) / d, r - d)
        } else if let Some(k) = body {
            out_of_box(&world.boxes[k as usize], p0, p1, r)
        } else {
            let [a, b, c] = if via.is_some() { far.tris[ti as usize].0 } else { world.tri(ti) };
            let tn = (b - a).cross(c - a).normalize_or_zero();
            (if tn.dot(middle - a) >= 0.0 { tn } else { -tn }, r - d)
        };
        // (Brought back through the end, if it was met through one.)
        let (n, pt, through) = match via {
            Some(e) => (far.ends[e].back.dir(n), far.ends[e].back.point(pt), Some(far.ends[e].map)),
            None => (n, pt, None),
        };
        *pos += n * push;
        contacts.push(Contact { normal: n, point: pt, body, through });
    }
    world.far = far;
}

/// [`depenetrate`] for an upright cylinder in place of the capsule: as tall
/// (`half + r` up and down from `pos`) and as wide, but flat underneath, so
/// it stands square at an edge a capsule would roll off. Contacts are
/// resolved deepest first here too: on a floor of many triangles, the one
/// it's sunk into is deeper than the sliver of the next one over, so seams
/// don't shove it sideways.
pub fn depenetrate_cylinder(
    world: &mut CollisionWorld,
    scratch: &mut Vec<u32>,
    pos: &mut Vec3,
    half: f32,
    r: f32,
    contacts: &mut Vec<Contact>,
) {
    depenetrate_cylinder_along(world, scratch, pos, Vec3::Y, half, r, contacts);
}

/// [`depenetrate_cylinder`] for a cylinder standing along `up` (a unit
/// vector) rather than y.
pub fn depenetrate_cylinder_along(
    world: &mut CollisionWorld,
    scratch: &mut Vec<u32>,
    pos: &mut Vec3,
    up: Vec3,
    half: f32,
    r: f32,
    contacts: &mut Vec<Contact>,
) {
    let me = Cylinder::new(half + r, r);
    // (Upright, it's turned no way at all: exactly as it ever was.)
    let turn = if up == Vec3::Y { Quat::IDENTITY } else { Quat::from_rotation_arc(Vec3::Y, up) };
    let ext = if up == Vec3::Y { Vec3::new(r, r + half, r) + Vec3::splat(0.25) } else { Vec3::splat((half + r).hypot(r) + 0.25) };
    world.query(*pos - ext, *pos + ext, scratch);
    let mut near: Vec<(u32, SharedShape)> = Vec::new();
    let mut about = std::mem::take(&mut world.box_scratch);
    let around = Vec2::splat((half + r).hypot(r) + 0.25);
    world.boxes_about(pos.xz() - around, pos.xz() + around, &mut about);
    for &i in &about {
        let b = &world.boxes[i as usize];
        let reach = b.half.length() + (half + r).hypot(r) + 0.25;
        if b.pos.distance_squared(*pos) < reach * reach && near.len() < 32 {
            near.push((i, b.shape().unwrap_or_else(|| SharedShape::cuboid(b.half.x, b.half.y, b.half.z))));
        }
    }
    world.box_scratch = about;
    // (Nor here does what's in an open warp's hole count; and what the part
    // of it through one meets at the far end does.)
    let holes = !world.warps.is_empty();
    // (Its rims are r·√2 from the ends of its middle line.)
    let far = if holes { Far::gather(world, *pos, up, half, r * std::f32::consts::SQRT_2, 0.25) } else { Far::default() };
    for _ in 0..MAX_PUSHES {
        let at = Pose::from_parts(*pos, turn);
        // How deep, the way out, where on the surface, whose, and through
        // which of `far.ends`.
        type Met = (f32, Vec3, Vec3, Option<u32>, Option<usize>);
        let mut deepest: Option<Met> = None;
        let (middle, warps) = (*pos, &world.warps);
        let mut meet = |depth: f32, normal: Vec3, point: Vec3, body: Option<u32>| {
            if depth > 1e-4 && deepest.is_none_or(|d| depth > d.0) && !(holes && warps.beyond(middle, point)) {
                deepest = Some((depth, normal, point, body, None));
            }
        };
        for &ti in scratch.iter() {
            let [a, b, c] = world.tri(ti);
            if let Ok(Some(ct)) = query::contact(&at, &me, &Pose::IDENTITY, &Triangle::new(a, b, c), 0.0) {
                meet(-ct.dist, ct.normal2, ct.point2, None);
            }
        }
        for (k, shape) in &near {
            let b = &world.boxes[*k as usize];
            if let Ok(Some(ct)) = query::contact(&at, &me, &b.pose(), shape.as_ref(), 0.0) {
                meet(-ct.dist, ct.normal2, ct.point2, Some(*k));
            }
        }
        for (e, end) in far.ends.iter().enumerate() {
            let there = Pose::from_parts(end.map.point(*pos), end.map.rot(turn));
            // (Whether it's past the end asked of a hair inside what's met:
            // see [`depenetrate_along`].)
            let mut meet = |depth: f32, normal: Vec3, point: Vec3, body: Option<u32>| {
                if depth > 1e-4 && deepest.is_none_or(|d| depth > d.0) && warps.past(end.gate, middle, end.back.point(point - normal * CUT)) {
                    deepest = Some((depth, normal, point, body, Some(e)));
                }
            };
            for ([a, b, c], _) in far.tris.iter().filter(|t| t.1 == e) {
                if let Ok(Some(ct)) = query::contact(&there, &me, &Pose::IDENTITY, &Triangle::new(*a, *b, *c), 0.0) {
                    meet(-ct.dist, ct.normal2, ct.point2, None);
                }
            }
            for (k, shape, _) in far.boxes.iter().filter(|b| b.2 == e) {
                let b = &world.boxes[*k as usize];
                let shape = shape.clone().unwrap_or_else(|| SharedShape::cuboid(b.half.x, b.half.y, b.half.z));
                if let Ok(Some(ct)) = query::contact(&there, &me, &b.pose(), shape.as_ref(), 0.0) {
                    meet(-ct.dist, ct.normal2, ct.point2, Some(*k));
                }
            }
        }
        let Some((depth, n, point, body, via)) = deepest else { break };
        // (Brought back through the end, if it was met through one.)
        let (n, point, through) = match via {
            Some(e) => (far.ends[e].back.dir(n), far.ends[e].back.point(point), Some(far.ends[e].map)),
            None => (n, point, None),
        };
        *pos += n * depth;
        contacts.push(Contact { normal: n, point, body, through });
    }
    world.far = far;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What's drawn and not solid, found the plain way: every solid
    /// triangle in a table, every one drawn looked up in it.
    fn unsolid_by_table(meshes: &[crate::build::MeshBuf], solid: &[[Vec3; 3]]) -> Vec<[Vec3; 3]> {
        let key = |t: &[Vec3; 3]| {
            let mut k = t.map(|p| (p + Vec3::ZERO).to_array().map(f32::to_bits));
            k.sort_unstable();
            k
        };
        let known: std::collections::HashSet<[[u32; 3]; 3]> = solid.iter().map(key).collect();
        let mut left = Vec::new();
        for buf in meshes {
            let corner = |i: u32| buf.positions.get(i as usize).copied().map(Vec3::from_array);
            for t in buf.indices.as_chunks::<3>().0 {
                let [Some(a), Some(b), Some(c)] = t.map(corner) else { continue };
                if (b - a).cross(c - a).length_squared() > 1e-10 && !known.contains(&key(&[a, b, c])) {
                    left.push([a, b, c]);
                }
            }
        }
        left
    }

    #[test]
    fn what_is_drawn_and_not_solid_is_found_the_same_in_step_as_by_a_table() {
        let bits = |tris: Vec<[Vec3; 3]>| tris.into_iter().map(|t| t.map(|p| p.to_array().map(f32::to_bits))).collect::<Vec<_>>();
        // Made-up meshes, their corners on a coarse lattice (so some
        // triangles come twice, and some have no area): of each one's
        // triangles some solid and in the mesh's order, some solid with
        // their corners in another order, some solid but put in late, some
        // not solid, some solid and not drawn; a 0 here and there -0 in
        // one and not the other, and a corner now and then that isn't there.
        let mut seed = 12345u64;
        let mut random = |n: u32| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as u32 % n
        };
        let (mut drawn, mut left) = (0, 0);
        for round in 0..60 {
            let mut meshes = vec![crate::build::MeshBuf::default(); 1 + round % 4];
            let (mut solid, mut late) = (Vec::new(), Vec::new());
            for _ in 0..300 {
                let m = random(meshes.len() as u32) as usize;
                let t = [(); 3].map(|_| Vec3::new(random(7) as f32 - 3.0, random(4) as f32 * 0.5, random(7) as f32 - 3.0));
                let other = t.map(|p| if random(6) == 0 { Vec3::from_array(p.to_array().map(|v| if v == 0.0 { -v } else { v })) } else { p });
                let kind = random(10);
                if kind != 9 {
                    let from = meshes[m].positions.len() as u32;
                    meshes[m].positions.extend(t.map(|p| p.to_array()));
                    meshes[m].indices.extend([from, from + 1, if random(40) == 0 { 9999 } else { from + 2 }]);
                    drawn += 1;
                }
                match kind {
                    0..=4 => solid.push(other),
                    5 => solid.push([other[1], other[2], other[0]]),
                    6 => solid.push([other[0], other[2], other[1]]),
                    7 => late.push(other),
                    9 => solid.push(t),
                    _ => {}
                }
            }
            solid.extend(late);
            let found = unsolid(&meshes, &solid);
            left += found.len();
            assert_eq!(bits(found), bits(unsolid_by_table(&meshes, &solid)), "round {round}");
        }
        assert!(left > 300 && left < drawn / 2, "{left} of {drawn}");
        // And worlds as they're made.
        for kind in [crate::Kind::Terrain, crate::Kind::Flat, crate::Kind::Castle, crate::Kind::Skate, crate::Kind::Towers, crate::Kind::Planetoids] {
            let w = crate::generate(&crate::ProcSettings { kind, ..Default::default() }, 3).expect("made");
            assert_eq!(bits(unsolid(&w.meshes, &w.collision)), bits(unsolid_by_table(&w.meshes, &w.collision)), "{kind:?}");
        }
    }

    #[test]
    fn sphere_rests_on_floor() {
        let tris = vec![
            [Vec3::new(-5.0, 0.0, -5.0), Vec3::new(5.0, 0.0, 5.0), Vec3::new(5.0, 0.0, -5.0)],
            [Vec3::new(-5.0, 0.0, -5.0), Vec3::new(-5.0, 0.0, 5.0), Vec3::new(5.0, 0.0, 5.0)],
        ];
        let mut world = CollisionWorld::new(tris, 1.0);
        let mut scratch = Vec::new();
        let mut contacts = Vec::new();
        let mut pos = Vec3::new(0.3, 0.7, 0.2);
        depenetrate(&mut world, &mut scratch, &mut pos, 0.5, 0.35, &mut contacts);
        assert!((pos.y - 0.85).abs() < 1e-3, "{pos}");
        assert!(contacts.iter().all(|c| c.normal.y > 0.99 && c.body.is_none()));
    }

    /// A flat floor at y = 0 cut into squares of side `step`, each split
    /// along a diagonal: full of seams.
    fn tiled_floor(n: i32, step: f32) -> Vec<[Vec3; 3]> {
        let mut tris = Vec::new();
        for i in -n..n {
            for j in -n..n {
                let p = |di: i32, dj: i32| Vec3::new((i + di) as f32 * step, 0.0, (j + dj) as f32 * step);
                tris.push([p(0, 0), p(0, 1), p(1, 1)]);
                tris.push([p(0, 0), p(1, 1), p(1, 0)]);
            }
        }
        tris
    }

    /// A wall along z, `w` thick on either side of x = 0 and `h` tall. The
    /// sides come before the top.
    fn wall(w: f32, h: f32) -> Vec<[Vec3; 3]> {
        let quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| [[a, b, c], [a, c, d]];
        let v = Vec3::new;
        let mut tris = Vec::new();
        tris.extend(quad(v(w, 0.0, -5.0), v(w, h, -5.0), v(w, h, 5.0), v(w, 0.0, 5.0)));
        tris.extend(quad(v(-w, 0.0, -5.0), v(-w, 0.0, 5.0), v(-w, h, 5.0), v(-w, h, -5.0)));
        tris.extend(quad(v(-w, h, -5.0), v(-w, h, 5.0), v(w, h, 5.0), v(w, h, -5.0)));
        tris
    }

    #[test]
    fn floor_seams_push_straight_up() {
        // However the triangles are ordered, a capsule sunk into a floor is
        // pushed straight up, never away from a seam next to it.
        let (half, r) = (0.5, 0.35);
        let mut tris = tiled_floor(4, 0.5);
        for _ in 0..2 {
            tris.reverse();
            let mut world = CollisionWorld::new(tris.clone(), 1.0);
            let (mut scratch, mut contacts) = (Vec::new(), Vec::new());
            for k in 0..400 {
                let x = -1.0 + (k % 20) as f32 * 0.1037;
                let z = -1.0 + (k / 20) as f32 * 0.0971;
                let start = Vec3::new(x, half + r - 0.05, z);
                let mut pos = start;
                contacts.clear();
                depenetrate(&mut world, &mut scratch, &mut pos, half, r, &mut contacts);
                let moved = pos - start;
                assert!(
                    Vec2::new(moved.x, moved.z).length() < 1e-5 && (pos.y - (half + r)).abs() < 1e-4,
                    "pushed from {start} to {pos}"
                );
                assert!(contacts.iter().all(|c| c.normal.y > 0.9999), "tilted contact at {start}: {contacts:?}");
            }
        }
    }

    #[test]
    fn wall_top_edges_only_push_off_the_wall() {
        let (half, r, w, h) = (0.5, 0.35, 0.36, 3.0);
        let mut world = CollisionWorld::new(wall(w, h), 1.0);
        let (mut scratch, mut contacts) = (Vec::new(), Vec::new());
        // Standing on top near either edge: straight up, not towards the middle.
        for x in [-0.34, -0.3, -0.25, -0.15, 0.0, 0.15, 0.25, 0.3, 0.34] {
            let start = Vec3::new(x, h + half + r - 0.05, 0.37);
            let mut pos = start;
            contacts.clear();
            depenetrate(&mut world, &mut scratch, &mut pos, half, r, &mut contacts);
            assert!(
                (pos.x - x).abs() < 1e-5 && (pos.z - start.z).abs() < 1e-5 && (pos.y - (h + half + r)).abs() < 1e-4,
                "pushed from {start} to {pos}"
            );
        }
        // Past the edge the capsule rests on the edge itself and gets pushed
        // away from it, outwards.
        for x in [0.38, 0.45, 0.52] {
            let start = Vec3::new(x, h + half + r - 0.05, 0.37);
            let mut pos = start;
            depenetrate(&mut world, &mut scratch, &mut pos, half, r, &mut contacts);
            let edge = Vec3::new(w, h, start.z);
            let bottom = pos - Vec3::Y * half;
            assert!(pos.x > x && (bottom.distance(edge) - r).abs() < 1e-4, "pushed from {start} to {pos}");
        }
    }

    #[test]
    fn inside_solid_sees_the_back_of_the_lid() {
        // The wall's sides and top face outwards.
        let mut world = CollisionWorld::new(wall(0.36, 3.0), 1.0);
        assert!(world.inside_solid(Vec3::new(0.1, 1.5, 0.0)));
        assert!(!world.inside_solid(Vec3::new(0.1, 3.5, 0.0)));
        assert!(!world.inside_solid(Vec3::new(1.0, 1.5, 0.0)));
        let hit = world.raycast(Vec3::new(2.0, 1.0, 0.0), Vec3::new(-2.0, 1.0, 0.0));
        let (t, n) = hit.expect("hits the wall");
        assert!((t - (2.0 - 0.36) / 4.0).abs() < 1e-5 && n.x > 0.99, "{t} {n}");
    }

    #[test]
    fn rays_through_the_corners_triangles_share_dont_slip_between_them() {
        // A ball's ground: every corner of it is one that several triangles
        // meet at. A ray from well off, straight through one (square on, or
        // at a slant), stops there.
        let one = crate::PlanetoidSettings { count: 1, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, size: 20.0, ..Default::default() };
        let w = crate::generate(&crate::ProcSettings { kind: crate::Kind::Planetoids, planetoids: one, ..Default::default() }, 1).expect("made");
        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
        let mut tried = 0;
        for corner in w.collision.iter().step_by(7).map(|t| t[0]) {
            let out = corner.normalize();
            let (across, along) = out.any_orthonormal_pair();
            for way in [out, (out + across * 0.5).normalize(), (out + along * 0.8 - across * 0.3).normalize()] {
                for far in [6.0, 60.0, 400.0] {
                    let (from, to) = (corner + way * far, corner - way * 3.0);
                    let hit = world.raycast(from, to).map(|(t, _)| from.lerp(to, t));
                    assert!(hit.is_some_and(|p| p.distance(corner) < 0.01), "from {far} m off through {corner}: {hit:?}");
                    tried += 1;
                }
            }
        }
        assert!(tried > 3000, "{tried}");
    }

    #[test]
    fn grid_walk_finds_the_nearest_hit() {
        // Against testing every triangle, over a floor of many triangles
        // and a wall standing on it, with rays in all directions.
        let mut tris = tiled_floor(6, 0.7);
        tris.extend(wall(0.36, 3.0).into_iter().map(|t| t.map(|p| p + Vec3::new(1.3, 0.0, 0.4))));
        let mut world = CollisionWorld::new(tris.clone(), 0.9);
        let mut rng = crate::maze::Rng::new(5);
        let mut r = || (rng.below(10_001) as f32 / 5000.0 - 1.0) * 5.0;
        for _ in 0..2000 {
            let from = Vec3::new(r(), r().abs() * 0.8 + 0.01, r());
            let to = Vec3::new(r(), r() * 0.8, r());
            let brute = tris.iter().filter_map(|t| ray_triangle(from, to - from, *t)).min_by(f32::total_cmp);
            let walked = world.raycast(from, to).map(|(t, _)| t);
            match (brute, walked) {
                (Some(a), Some(b)) => assert!((a - b).abs() < 1e-5, "{from} -> {to}: {a} vs {b}"),
                (None, None) => {}
                other => panic!("{from} -> {to}: {other:?}"),
            }
        }
    }

    fn tilted_box() -> Obb {
        let rot = Quat::from_euler(EulerRot::YXZ, 0.6, 0.3, -0.2);
        Obb { pos: Vec3::new(0.4, 1.0, -0.3), rot, half: Vec3::new(0.5, 0.3, 0.7), vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form: Form::Cuboid }
    }

    #[test]
    fn segment_box_matches_sampling() {
        // Against the distance from many points along the segment to the box.
        let b = tilted_box();
        let inv = b.rot.inverse();
        let dist = |x: Vec3| {
            let l = inv * (x - b.pos);
            (l - l.clamp(-b.half, b.half)).length()
        };
        let mut rng = crate::maze::Rng::new(11);
        let mut r = || (rng.below(10_001) as f32 / 5000.0 - 1.0) * 2.5;
        for _ in 0..500 {
            let p = b.pos + Vec3::new(r(), r(), r());
            let q = b.pos + Vec3::new(r(), r(), r());
            let (ps, pb) = closest_segment_box(p, q, &b);
            let sampled = (0..=2000).map(|k| dist(p.lerp(q, k as f32 / 2000.0))).fold(f32::MAX, f32::min);
            let found = ps.distance(pb);
            assert!(found <= sampled + 1e-4 && found >= sampled - 3e-3, "{p} {q}: {found} vs {sampled}");
            assert!((dist(ps) - found).abs() < 1e-4 && dist(pb) < 1e-4, "points don't match the distance");
        }
    }

    #[test]
    fn rays_hit_boxes_and_see_their_backs_from_inside() {
        let mut world = CollisionWorld::new(wall(0.36, 3.0), 1.0);
        let b = Obb { pos: Vec3::new(2.0, 1.0, 0.0), rot: Quat::IDENTITY, half: Vec3::splat(0.5), vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form: Form::Cuboid };
        world.boxes_mut().push(b);
        // From the right: the box comes before the wall.
        let hit = world.ray(Vec3::new(4.0, 1.0, 0.0), Vec3::new(-4.0, 1.0, 0.0)).expect("hit");
        assert!(hit.body == Some(0) && (hit.t - 1.5 / 8.0).abs() < 1e-5 && hit.normal.x > 0.99, "{hit:?}");
        // Inside it, looking up: the back of its top face.
        assert!(world.inside_solid(Vec3::new(2.0, 0.8, 0.1)));
        assert!(!world.inside_solid(Vec3::new(3.0, 0.8, 0.1)));
        // A tilted one, from all sides.
        let t = tilted_box();
        for k in 0..64 {
            let dir = Vec3::new((k as f32 * 0.7).cos(), (k as f32 * 1.3).sin(), (k as f32 * 0.7).sin()).normalize();
            let from = t.pos + dir * 3.0;
            let (tt, n) = ray_box(&t, from, -dir * 6.0).expect("aimed at the middle");
            let p = from - dir * 6.0 * tt;
            let l = t.rot.inverse() * (p - t.pos);
            let on_face = (0..3).any(|a| (l[a].abs() - t.half[a]).abs() < 1e-4);
            assert!(on_face && n.dot(dir) > 0.0, "{k}: {p} {n}");
        }
    }

    #[test]
    fn capsules_stand_on_and_get_out_of_boxes() {
        let mut world = CollisionWorld::new(Vec::new(), 1.0);
        let half = Vec3::splat(0.5);
        world.boxes_mut().push(Obb { pos: Vec3::new(0.0, 0.5, 0.0), rot: Quat::IDENTITY, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form: Form::Cuboid });
        let (mut scratch, mut contacts) = (Vec::new(), Vec::new());
        // Sunk into the top: straight up, onto it.
        let mut pos = Vec3::new(0.2, 1.0 + 0.85 - 0.05, -0.1);
        depenetrate(&mut world, &mut scratch, &mut pos, 0.5, 0.35, &mut contacts);
        assert!((pos.y - 1.85).abs() < 1e-4 && contacts.iter().all(|c| c.body == Some(0) && c.normal.y > 0.999), "{pos} {contacts:?}");
        // Core inside, near the +x face: out through that face.
        contacts.clear();
        let mut pos = Vec3::new(0.4, 0.5, 0.0);
        depenetrate(&mut world, &mut scratch, &mut pos, 0.0, 0.35, &mut contacts);
        assert!((pos.x - 0.85).abs() < 1e-3 && (pos.y - 0.5).abs() < 1e-4, "{pos}");
    }

    #[test]
    fn cylinders_stand_flat_and_square_at_edges() {
        let (mut scratch, mut contacts) = (Vec::new(), Vec::new());
        // Sunk into a floor of many triangles, across its seams: straight up.
        let mut world = CollisionWorld::new(tiled_floor(6, 0.5), 1.0);
        for start in [Vec3::new(0.0, 0.83, 0.0), Vec3::new(0.24, 0.8, 0.51), Vec3::new(-0.5, 0.84, 0.25)] {
            let mut pos = start;
            depenetrate_cylinder(&mut world, &mut scratch, &mut pos, 0.5, 0.35, &mut contacts);
            assert!((pos.y - 0.85).abs() < 1e-3 && (pos.xz() - start.xz()).length() < 1e-3, "{start} went to {pos}");
            assert!(contacts.iter().all(|c| c.normal.y > 0.99), "{contacts:?}");
            contacts.clear();
        }
        // Into a wall: straight back out of it.
        let mut world = CollisionWorld::new(wall(0.1, 3.0), 1.0);
        let mut pos = Vec3::new(0.3, 1.2, 0.0);
        depenetrate_cylinder(&mut world, &mut scratch, &mut pos, 0.5, 0.35, &mut contacts);
        assert!((pos.x - 0.45).abs() < 2e-3 && (pos.y - 1.2).abs() < 1e-3, "{pos}");
        // Half over the edge of a box, it stands on it as a capsule wouldn't.
        let mut world = CollisionWorld::new(Vec::new(), 1.0);
        let half = Vec3::splat(0.5);
        world.boxes_mut().push(Obb { pos: Vec3::new(0.0, 0.5, 0.0), rot: Quat::IDENTITY, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form: Form::Cuboid });
        contacts.clear();
        let mut pos = Vec3::new(0.7, 1.84, 0.0);
        depenetrate_cylinder(&mut world, &mut scratch, &mut pos, 0.5, 0.35, &mut contacts);
        assert!((pos - Vec3::new(0.7, 1.85, 0.0)).length() < 1e-3 && contacts.iter().all(|c| c.normal.y > 0.99), "{pos} {contacts:?}");
    }

    #[test]
    fn segment_triangle_distance() {
        let (a, b, c) = (Vec3::ZERO, Vec3::X, Vec3::Z);
        // Segment above the triangle, parallel to it.
        let (ps, pt) = closest_segment_triangle(Vec3::new(0.2, 1.0, 0.2), Vec3::new(0.3, 1.0, 0.2), a, b, c);
        assert!((ps.distance(pt) - 1.0).abs() < 1e-5);
        // Segment piercing the triangle.
        let (ps, pt) = closest_segment_triangle(Vec3::new(0.2, -1.0, 0.2), Vec3::new(0.2, 1.0, 0.2), a, b, c);
        assert!(ps.distance(pt) < 1e-5);
        // Segment passing beside an edge.
        let (ps, pt) = closest_segment_triangle(Vec3::new(-1.0, -1.0, -0.5), Vec3::new(-1.0, 1.0, -0.5), a, b, c);
        assert!((ps.distance(pt) - (1.0f32 + 0.25).sqrt()).abs() < 1e-5, "{}", ps.distance(pt));
    }

    #[test]
    fn what_is_shot_meets_a_vehicles_shell_not_its_boxes() {
        // A vehicle's box 2 m across at (10, 1, 0), turned a quarter; its
        // shell a door across its right side (0.9 m out, a panel up to
        // 1 m with a pane over it up to 1.6) and nothing else.
        let mut world = CollisionWorld::new(Vec::new(), 4.0);
        let (pos, rot) = (Vec3::new(10.0, 0.0, 0.0), Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        world.boxes_mut().push(Obb { pos: pos + Vec3::Y, rot, half: Vec3::ONE, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 1.0, form: Form::Cuboid });
        let sheet = |y0: f32, y1: f32| {
            let c = |y: f32, z: f32| Vec3::new(0.9, y, z);
            std::sync::Arc::new(vec![[c(y0, -1.0), c(y0, 1.0), c(y1, 1.0)], [c(y0, -1.0), c(y1, 1.0), c(y1, -1.0)]])
        };
        let part = |piece: u32, glass: bool, y0: f32, y1: f32| ShellPart {
            piece,
            glass,
            tris: sheet(y0, y1),
            lo: Vec3::new(0.9, y0, -1.0),
            hi: Vec3::new(0.9, y1, 1.0),
            pivot: Vec3::new(0.9, 0.0, -1.0),
            turn: Quat::IDENTITY,
        };
        world.shells = vec![Shell { tag: 7, boxes: 0..1, pos, rot, parts: vec![part(3, false, 0.0, 1.0), part(3, true, 1.0, 1.6)] }];
        // (Its right is the world's -z, turned so: the door's at z = -0.9.)
        let seat = |y: f32| Vec3::new(10.0, y, 0.0);
        let out = |y: f32| Vec3::new(10.0, y, -6.0);
        // From inside, a plain ray leaves by the box's wall; a shot meets
        // the panel where it is, and is the vehicle's first box's.
        let plain = world.ray(seat(0.5), out(0.5)).expect("the box");
        assert!((plain.t * 6.0 - 1.0).abs() < 1e-3 && plain.body == Some(0));
        let shot = world.ray_breaking(seat(0.5), out(0.5), Vec3::NEG_Z).expect("the door");
        assert!((shot.t * 6.0 - 0.9).abs() < 1e-3 && shot.body == Some(0) && shot.normal.z > 0.99, "{shot:?}");
        assert!(world.shattered.is_empty());
        // Its glass stops one too, and is noted to be broken (once).
        for _ in 0..2 {
            let shot = world.ray_breaking(seat(1.3), out(1.3), Vec3::NEG_Z).expect("the pane");
            assert!((shot.t * 6.0 - 0.9).abs() < 1e-3);
        }
        assert_eq!(world.shattered, vec![(7, 3)]);
        // Over the door, and out of the side it has nothing on, there's a
        // way: nothing's hit (where the box would be). And into it from
        // outside the same.
        assert!(world.ray_breaking(seat(1.8), out(1.8), Vec3::NEG_Z).is_none());
        assert!(world.ray_breaking(seat(0.5), Vec3::new(10.0, 0.5, 6.0), Vec3::Z).is_none());
        assert!(world.ray_breaking(Vec3::new(10.0, 0.5, 6.0), out(0.5), Vec3::NEG_Z).is_some_and(|h| (h.t * 12.0 - 6.9).abs() < 1e-3));
        // The pane gone (as whoever's it is has it), a shot goes out there.
        world.shells[0].parts.pop();
        assert!(world.ray_breaking(seat(1.3), out(1.3), Vec3::NEG_Z).is_none());
        // The door swung open about its front edge: out where it was.
        world.shells[0].parts[0].turn = Quat::from_rotation_y(-1.2);
        assert!(world.ray_breaking(seat(0.5), out(0.5), Vec3::NEG_Z).is_none());
        world.shells[0].parts[0].turn = Quat::IDENTITY;
        // Asked of the shell alone, nothing comes of it; and set apart, a
        // shot goes through shell and boxes both.
        let own = world.shell_ray(&(0..1), seat(0.5), out(0.5)).expect("the door");
        assert!((own.t * 6.0 - 0.9).abs() < 1e-3 && !own.glass && own.piece == 3);
        world.apart = 0..1;
        assert!(world.ray_breaking(seat(0.5), out(0.5), Vec3::NEG_Z).is_none());
    }

    #[test]
    fn rays_meet_the_same_box_through_the_grid_as_looking_at_every_one() {
        // A crowd of boxes (and other shapes), turned every which way, some
        // skipped: rays long and short, through it and from inside it.
        let mut rng = crate::maze::Rng::new(3);
        let mut r = |lo: f32, hi: f32| lo + (hi - lo) * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        let mut world = CollisionWorld::new(Vec::new(), 4.0);
        let forms = [Form::Cuboid, Form::Ball(0.4), Form::Cylinder { half: 0.4, radius: 0.3 }, Form::Wedge];
        for k in 0..300 {
            let (pos, half) = (Vec3::new(r(-30.0, 30.0), r(0.0, 6.0), r(-30.0, 30.0)), Vec3::new(r(0.1, 1.5), r(0.1, 1.5), r(0.1, 1.5)));
            let rot = Quat::from_euler(EulerRot::YXZ, r(0.0, 6.0), r(-1.0, 1.0), r(-1.0, 1.0));
            world.boxes_mut().push(Obb { pos, rot, half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 1.0, form: forms[k % 7 / 2 % 4] });
        }
        world.skip = 40..44;
        let mut hits = 0;
        for k in 0..20000 {
            let from = Vec3::new(r(-35.0, 35.0), r(-1.0, 7.0), r(-35.0, 35.0));
            let to = from + Vec3::new(r(-1.0, 1.0), r(-1.0, 1.0), r(-1.0, 1.0)) * [0.5, 3.0, 20.0, 80.0][k % 4];
            let every = world.boxes().iter().enumerate().fold(None, |best: Option<(f32, Vec3, usize)>, (i, b)| {
                if world.skip.contains(&i) || !passes_within(from, to - from, b.pos, b.half.length()) {
                    return best;
                }
                match ray_box(b, from, to - from) {
                    Some((t, n)) if best.is_none_or(|h| t < h.0) => Some((t, n, i)),
                    _ => best,
                }
            });
            let hit = world.ray(from, to).map(|h| (h.t, h.normal, h.body.unwrap() as usize));
            assert_eq!(format!("{hit:?}"), format!("{every:?}"), "from {from} to {to}");
            hits += hit.is_some() as usize;
        }
        assert!(hits > 1000, "only {hits} hit anything");
    }

    /// A square of side `2 * half` about `at`, flat, facing up.
    fn square(at: Vec3, half: f32) -> [[Vec3; 3]; 2] {
        let p = |x: f32, z: f32| at + Vec3::new(x * half, 0.0, z * half);
        [[p(-1.0, -1.0), p(1.0, 1.0), p(1.0, -1.0)], [p(-1.0, -1.0), p(-1.0, 1.0), p(1.0, 1.0)]]
    }

    /// How far down from 50 m up over `(x, z)` the first triangle is, and
    /// which it is.
    fn under(world: &mut CollisionWorld, x: f32, z: f32) -> Option<(f32, u32)> {
        let (from, to) = (Vec3::new(x, 50.0, z), Vec3::new(x, -50.0, z));
        world.raycast_static_tri(from, to).map(|(t, _, tri)| (50.0 - 100.0 * t, tri))
    }

    #[test]
    fn triangles_put_in_moved_and_taken_out_are_met_where_they_are() {
        // A floor, a pane of glass in it; then a ledge put in over it, inside
        // the grid: rays and bodies meet it at once, and it has its tag.
        let pane = Pane { centre: Vec3::new(3.0, 1.0, 0.0), along: Vec3::Z, up: Vec3::Y, normal: Vec3::X };
        let mut world = CollisionWorld::with_panes(tiled_floor(6, 1.0), vec![pane], 2.0);
        let before = world.triangles().len() as u32;
        let first = world.add_triangles(&square(Vec3::new(0.5, 1.0, 0.5), 1.0), 7);
        assert_eq!((first, world.triangles().len() as u32, world.added_triangles().len()), (before, before + 2, 2));
        assert_eq!([world.tag(first), world.tag(first + 1), world.tag(first - 1), world.tag(0)], [Some(7), Some(7), None, None]);
        let (y, tri) = under(&mut world, 0.4, 0.6).unwrap();
        assert!((y - 1.0).abs() < 1e-4 && tri >= first, "{y} {tri}");
        assert!(under(&mut world, 3.5, 3.5).is_some_and(|(y, tri)| y.abs() < 1e-4 && tri < first));
        let (mut scratch, mut contacts, mut pos) = (Vec::new(), Vec::new(), Vec3::new(0.5, 1.7, 0.5));
        depenetrate(&mut world, &mut scratch, &mut pos, 0.5, 0.35, &mut contacts);
        assert!((pos.y - 1.85).abs() < 1e-3, "{pos}");
        // The pane's still the pane, by its triangles.
        let hit = world.ray(Vec3::new(5.0, 1.0, 0.0), Vec3::new(1.0, 1.0, 0.0)).unwrap();
        assert_eq!(world.pane_of(hit.tri.unwrap()), Some(0));
        assert_eq!(world.pane_of(first), None);
        // Moved along (to cells it wasn't in): met there, and no longer
        // where it was.
        for (k, t) in square(Vec3::new(-3.5, 2.0, 3.5), 1.0).into_iter().enumerate() {
            world.set_triangle(first + k as u32, t);
        }
        assert!(under(&mut world, 0.4, 0.6).is_some_and(|(y, _)| y.abs() < 1e-4));
        assert!(under(&mut world, -3.4, 3.6).is_some_and(|(y, tri)| (y - 2.0).abs() < 1e-4 && tri >= first));
        let mut near = Vec::new();
        world.query(Vec3::new(-4.0, 1.5, 3.0), Vec3::new(-3.0, 2.5, 4.0), &mut near);
        assert!(near.contains(&first) && near.contains(&(first + 1)), "{near:?}");
        // Taken out: gone, the indices as they were.
        world.remove_triangle(first);
        world.remove_triangle(first + 1);
        assert!(world.removed(first) && !world.removed(0) && world.triangles().len() as u32 == before + 2);
        assert!(under(&mut world, -3.4, 3.6).is_some_and(|(y, _)| y.abs() < 1e-4));
        // One of the floor's own moved up, and taken out.
        let (_, floor) = under(&mut world, 2.3, 2.6).unwrap();
        world.set_triangle(floor, world.tri(floor).map(|p| p + Vec3::Y * 0.5));
        assert!(under(&mut world, 2.3, 2.6).is_some_and(|(y, tri)| (y - 0.5).abs() < 1e-4 && tri == floor));
        world.remove_triangle(floor);
        assert!(under(&mut world, 2.3, 2.6).is_none());
    }

    use crate::warp::{FLUSH, Gate, Warps, facing};

    /// A warp's end at `at` facing `front` (stood like a door, or lying
    /// with its length north), as big as a door, and its twin far off.
    fn hung(at: Vec3, front: Vec3) -> Warps {
        let half = Vec2::new(0.7, 1.1);
        let far = Gate::new(Vec3::new(500.0, 50.0, 500.0), Quat::IDENTITY, half);
        Warps::with_pairs(&[(Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), half), far)])
    }

    /// The same, closed (as a one-way pair's second end is).
    fn closed(at: Vec3, front: Vec3) -> Warps {
        let mut w = hung(at, front);
        let mut gates = w.gates().to_vec();
        gates[0].open = false;
        w.set(gates);
        w
    }

    #[test]
    fn walked_into_a_warp_on_a_wall_a_body_sinks_in_till_its_middle_is_through() {
        // A wall a metre thick, its face at x = 0.5, a warp's end flat on
        // the face: walking into it, nothing pushes back until the body's
        // middle is through. Beside it, or with it closed, or with none,
        // the wall stops it as ever.
        let (half, r) = (0.5, 0.35);
        // Walked in from 2 m off at `z` till its middle's past `till` (where
        // it would be put at the other end, before it's pushed out of
        // anything there).
        let walk = |warps: Warps, z: f32, till: f32| -> (f32, bool) {
            let mut world = CollisionWorld::new(wall(0.5, 3.0), 1.0);
            world.warps = warps;
            let (mut scratch, mut contacts) = (Vec::new(), Vec::new());
            let (mut pos, mut pushed) = (Vec3::new(2.0, 1.2, z), false);
            for _ in 0..300 {
                pos.x -= 0.01;
                if pos.x <= till {
                    break;
                }
                let was = pos;
                depenetrate(&mut world, &mut scratch, &mut pos, half, r, &mut contacts);
                pushed |= pos != was;
            }
            (pos.x, pushed)
        };
        let on_it = Vec3::new(0.5, 1.2, 0.0);
        let (x, pushed) = walk(hung(on_it, Vec3::X), 0.0, 0.5);
        assert!(x <= 0.5 && !pushed, "got to {x}, pushed {pushed}");
        for (warps, z) in [(hung(on_it, Vec3::X), 3.0), (closed(on_it, Vec3::X), 0.0), (Warps::default(), 0.0)] {
            let (x, pushed) = walk(warps, z, 0.5);
            assert!((x - 0.85).abs() < 2e-3 && pushed, "at z = {z}: got to {x}");
        }
        // A hair behind the face, the face is flush with it: the same.
        let r = walk(hung(on_it - Vec3::X * FLUSH * 0.5, Vec3::X), 0.0, 0.5);
        assert!(r == (x, false), "{r:?} vs {x}");
        // A few centimetres in front of the face: the same again, up to it.
        assert!(!walk(hung(on_it + Vec3::X * 0.04, Vec3::X), 0.0, 0.54).1);
    }

    #[test]
    fn on_a_warp_lying_on_the_floor_a_body_falls_through_and_beside_it_stands() {
        let (half, r) = (0.5, 0.35);
        let floor = square(Vec3::ZERO, 10.0).to_vec();
        // Let go of a little over where it'd stand at `x`: where it is after
        // `steps` of falling 2 cm.
        let fall = |warps: Warps, x: f32, steps: usize, cylinder: bool| -> f32 {
            let mut world = CollisionWorld::new(floor.clone(), 1.0);
            world.warps = warps;
            let (mut scratch, mut contacts) = (Vec::new(), Vec::new());
            let mut pos = Vec3::new(x, half + r + 0.01, 0.3);
            for _ in 0..steps {
                pos.y -= 0.02;
                if cylinder {
                    depenetrate_cylinder(&mut world, &mut scratch, &mut pos, half, r, &mut contacts);
                } else {
                    depenetrate(&mut world, &mut scratch, &mut pos, half, r, &mut contacts);
                }
            }
            pos.y
        };
        let up = Vec3::Y;
        for cylinder in [false, true] {
            // Over it: through the floor (its middle through, and on down).
            assert!(fall(hung(Vec3::ZERO, up), 0.0, 60, cylinder) < -0.3, "{cylinder}");
            // Beside it, or it closed: stood on the floor.
            for (warps, x) in [(hung(Vec3::ZERO, up), 2.0), (closed(Vec3::ZERO, up), 0.0), (Warps::default(), 0.0)] {
                let y = fall(warps, x, 60, cylinder);
                assert!((y - (half + r)).abs() < 2e-3, "{cylinder} at {x}: {y}");
            }
        }
        // Half on and half off its edge (at x = 0.7): held up by the floor
        // beyond the edge only while its middle's over the floor (a shade
        // over: the hole's a little smaller than the end).
        for (x, held) in [(0.4, false), (0.6, false), (0.67, false), (0.69, true), (0.75, true), (0.9, true)] {
            let y = fall(hung(Vec3::ZERO, up), x, 30, false);
            assert_eq!((y - (half + r)).abs() < 2e-3, held, "at {x}: {y}");
        }
        // A closed one changes nothing at all, to the last bit.
        for x in [-0.5, 0.0, 0.3, 0.69, 0.71, 1.5] {
            assert_eq!(fall(closed(Vec3::ZERO, up), x, 30, false).to_bits(), fall(Warps::default(), x, 30, false).to_bits());
        }
    }

    #[test]
    fn a_crate_just_behind_a_warp_doesnt_push_what_comes_through() {
        // A crate right behind an end stood at x = 0 facing +x, and a ball
        // coming through, its front already in the crate: not pushed back.
        // Beside the end (or with none), it is.
        let block = |at: Vec3| Obb { pos: at, rot: Quat::IDENTITY, half: Vec3::splat(0.25), vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form: Form::Cuboid };
        let ball = Obb { form: Form::Ball(0.25), ..block(Vec3::ZERO) };
        for shape in [block(Vec3::ZERO), ball] {
            let push = |warps: Warps, z: f32| -> f32 {
                let mut world = CollisionWorld::new(Vec::new(), 1.0);
                world.boxes_mut().push(Obb { pos: Vec3::new(-0.3, 1.0, z), ..shape });
                world.warps = warps;
                let (mut scratch, mut contacts, mut pos) = (Vec::new(), Vec::new(), Vec3::new(0.2, 1.0, z));
                depenetrate(&mut world, &mut scratch, &mut pos, 0.0, 0.35, &mut contacts);
                pos.x
            };
            let end = hung(Vec3::new(0.0, 1.0, 0.0), Vec3::X);
            assert_eq!(push(end.clone(), 0.0), 0.2);
            assert!(push(end, 2.0) > 0.25 && push(Warps::default(), 0.0) > 0.25);
        }
    }

    /// A room: a floor 20 m across, a wall 0.4 m thick across it at x = 0
    /// (its faces at x = ±0.2), and a pair of warps' ends flat on its
    /// faces, facing out: one on the +x side at z = 0, its twin on the -x
    /// side at z = 4.
    fn room(two_way: bool) -> CollisionWorld {
        let mut tris = square(Vec3::ZERO, 10.0).to_vec();
        tris.extend(wall(0.2, 3.0));
        let mut world = CollisionWorld::new(tris, 1.0);
        let face = |x: f32, z: f32, front: Vec3| Gate::new(Vec3::new(x, 1.2, z), facing(front, Vec3::Y, Vec3::NEG_Z), Vec2::new(0.7, 1.1));
        world.warps = Warps::with_pairs(&[(face(0.2, 0.0, Vec3::X), Gate { open: two_way, ..face(-0.2, 4.0, Vec3::NEG_X) })]);
        world
    }

    fn block(at: Vec3) -> Obb {
        Obb { pos: at, rot: Quat::IDENTITY, half: Vec3::splat(0.25), vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 30.0, form: Form::Cuboid }
    }

    #[test]
    fn plain_rays_stop_at_an_open_warp_and_see_nothing_beyond_it() {
        let (from, to) = (Vec3::new(3.0, 1.5, 0.0), Vec3::new(-3.0, 1.5, 0.0));
        let mut world = room(true);
        // Into the end: nothing (not the wall it's on); beside it, the wall.
        assert!(world.ray(from, to).is_none() && world.raycast_static(from, to).is_none() && world.clear(from, to));
        let beside = |z: f32| (Vec3::new(3.0, 1.5, z), Vec3::new(-3.0, 1.5, z));
        let (a, b) = beside(2.0);
        assert!(world.raycast(a, b).is_some_and(|(t, n)| (t - 2.8 / 6.0).abs() < 1e-5 && n.x > 0.99));
        // A crate before it is hit; one straight on behind it isn't.
        world.boxes_mut().push(block(Vec3::new(-2.0, 1.5, 0.0)));
        assert!(world.ray(from, to).is_none());
        world.boxes_mut().push(block(Vec3::new(1.5, 1.5, 0.0)));
        assert!(world.ray(from, to).is_some_and(|h| h.body == Some(1) && (h.t - 1.25 / 6.0).abs() < 1e-5));
        // From inside the wall looking up, from under the floor: the ends
        // are no part of it.
        let mut world = room(true);
        assert!(world.inside_solid(Vec3::new(0.0, 1.5, 3.0)) && !world.inside_solid(Vec3::new(1.0, 1.5, 0.0)));
        // Its twin on the far side likewise, open; closed, it's as if it
        // weren't there.
        let (a, b) = (Vec3::new(-3.0, 1.5, 4.0), Vec3::new(3.0, 1.5, 4.0));
        assert!(world.ray(a, b).is_none());
        assert!(room(false).raycast(a, b).is_some_and(|(t, _)| (t - 2.8 / 6.0).abs() < 1e-5));
        // A ray ending on the end's plane (a leg of a line through it) sees
        // nothing there either; one ending short of it sees it all.
        assert!(world.ray(from, Vec3::new(0.2, 1.5, 0.0)).is_none() && world.ray(from, Vec3::new(0.2 + 2.0 * FLUSH, 1.5, 0.0)).is_none());
        world.boxes_mut().push(block(Vec3::new(0.5, 1.5, 0.0)));
        assert!(world.ray(from, Vec3::new(0.4, 1.5, 0.0)).is_some_and(|h| h.body == Some(0)));
    }

    #[test]
    fn breaking_rays_break_no_glass_beyond_a_warp() {
        let pane = |x: f32| Pane { centre: Vec3::new(x, 1.5, 0.0), along: Vec3::Z * 0.5, up: Vec3::Y * 0.5, normal: Vec3::X };
        let mut tris = square(Vec3::ZERO, 10.0).to_vec();
        tris.extend(wall(0.2, 3.0));
        let mut world = CollisionWorld::with_panes(tris, vec![pane(1.5), pane(-2.0)], 1.0);
        world.warps = room(true).warps.clone();
        let (from, to) = (Vec3::new(3.0, 1.5, 0.0), Vec3::new(-3.0, 1.5, 0.0));
        assert!(world.ray_breaking(from, to, Vec3::NEG_X).is_none());
        assert!(world.pane_broken(0) && !world.pane_broken(1));
        assert_eq!(world.break_along(from, to, Vec3::NEG_X), 0);
        assert!(!world.pane_broken(1) && world.ray_past_glass(from, to).is_none());
    }

    #[test]
    fn rays_followed_through_a_warp_go_on_from_its_twin() {
        let (from, to) = (Vec3::new(3.0, 1.5, 0.0), Vec3::new(-3.0, 1.5, 0.0));
        let mut world = room(true);
        // On through the wall, out of the twin 4 m along, on west.
        let through = world.ray_through(from, to);
        assert!(through.hit.is_none() && through.legs.len() == 2 && through.leg == through.legs[1]);
        assert!(through.at.distance(Vec3::new(-3.401, 1.5, 4.0)) < 1e-4, "{}", through.at);
        assert!(world.clear_through(from, to));
        // A crate there is hit, so far along.
        world.boxes_mut().push(block(Vec3::new(-2.0, 1.5, 4.0)));
        let through = world.ray_through(from, to);
        let hit = through.hit.expect("hit the crate");
        assert!(hit.body == Some(0) && through.at.distance(Vec3::new(-1.75, 1.5, 4.0)) < 1e-4, "{through:?}");
        let gone = through.leg.before + hit.t * through.leg.length();
        assert!((gone - (2.8 + 1.549)).abs() < 1e-3, "{gone}");
        assert!(!world.clear_through(from, to) && world.clear(from, to));
        // With no warps, just the ray.
        let mut plain = room(true);
        plain.warps = Warps::default();
        let through = plain.ray_through(from, to);
        assert!(through.legs.len() == 1 && through.hit.map(|h| h.t) == plain.ray(from, to).map(|h| h.t));
    }

    #[test]
    fn what_is_seen_through_a_warp_is_seen_where_its_image_is() {
        let (a, b) = (Vec3::new(3.0, 1.5, 0.0), Vec3::new(-2.0, 1.5, 4.0));
        let mut world = room(true);
        // Across the wall, through the warp: its image is 1.8 m behind the
        // near end, as it's 1.8 m in front of the far one.
        let seen = world.sees(a, b).expect("seen");
        assert!(seen.via == Some(0) && seen.at.distance(Vec3::new(-1.6, 1.5, 0.0)) < 1e-4 && (seen.dist - 4.6).abs() < 1e-4, "{seen:?}");
        assert!(seen.map.point(seen.at).distance(b) < 1e-4);
        // Aimed at, a shot gets there.
        assert!(world.ray_through(a, seen.at).at.distance(b) < 2e-3);
        // On the same side: straight.
        let near = world.sees(a, Vec3::new(2.0, 1.5, -3.0)).expect("seen");
        assert!(near.via.is_none() && near.map == crate::warp::Map::SAME && near.at == Vec3::new(2.0, 1.5, -3.0));
        // Behind a crate on the far side: not at all; nor with the far end
        // closed (nothing goes into it, nor's anything seen out of it...
        // the near one still sees out of it: one way).
        world.boxes_mut().push(block(Vec3::new(-1.0, 1.5, 4.0)));
        assert!(world.sees(a, b).is_none());
        let mut one_way = room(false);
        assert!(one_way.sees(a, b).is_some_and(|s| s.via == Some(0)) && one_way.sees(b, a).is_none());
        // Sight that's only clear without glass, as asked.
        let mut world = room(true);
        assert!(world.sees_with(a, b, |w, p, q| w.clear(p, q)).is_some_and(|s| s.via == Some(0)));
    }

    /// A floor 80 m across, and a doorway's two ends on it as big as doors:
    /// one at the origin facing +z (gone into walking along -z), the other
    /// at (20, 1.1, 5) facing +x, so what goes in comes out going +x; and
    /// `more` triangles.
    fn doorway(more: &[[Vec3; 3]]) -> CollisionWorld {
        let mut tris = square(Vec3::ZERO, 40.0).to_vec();
        tris.extend_from_slice(more);
        let mut world = CollisionWorld::new(tris, 1.0);
        let door = |at: Vec3, front: Vec3| Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), Vec2::new(0.7, 1.1));
        world.warps = Warps::with_pairs(&[(door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(20.0, 1.1, 5.0), Vec3::X))]);
        world
    }

    /// A wall across x at `x`, 4 m wide and 3 m high about z = 5, facing
    /// `facing` (along x, either way).
    fn across(x: f32, facing: f32) -> [[Vec3; 3]; 2] {
        let p = |y: f32, z: f32| Vec3::new(x, y, 5.0 - z * facing);
        [[p(0.0, -2.0), p(0.0, 2.0), p(3.0, 2.0)], [p(0.0, -2.0), p(3.0, 2.0), p(3.0, -2.0)]]
    }

    /// A body (a capsule, or a cylinder) walked into [`doorway`]'s first end
    /// from 1 m out, a centimetre at a time, till its middle gets to the
    /// end's plane or it's held back: where its middle got to (z), and the
    /// last push through the warp, if any.
    fn walk_in(world: &mut CollisionWorld, cylinder: bool) -> (f32, Option<Contact>) {
        let (mut scratch, mut contacts) = (Vec::new(), Vec::new());
        let (mut pos, mut through) = (Vec3::new(0.2, 0.86, 1.0), None);
        for _ in 0..200 {
            pos.z -= 0.01;
            if pos.z <= 0.0 {
                break;
            }
            contacts.clear();
            if cylinder {
                depenetrate_cylinder(world, &mut scratch, &mut pos, 0.5, 0.35, &mut contacts);
            } else {
                depenetrate(world, &mut scratch, &mut pos, 0.5, 0.35, &mut contacts);
            }
            through = contacts.iter().rev().find(|c| c.through.is_some()).copied().or(through);
        }
        (pos.z, through)
    }

    #[test]
    fn part_way_through_a_warp_a_body_meets_what_is_at_the_far_end() {
        // A crate, or a wall, `gap` out from the far end: the part of the
        // body through the near end meets it, and the body's held back as
        // far out of the near end as it's short of it; pushed straight back
        // out of the near end, the push said to be through the warp (the
        // way out of it, where it really is, back towards the far end).
        for cylinder in [false, true] {
            for gap in [0.1, 0.2, 0.3] {
                let mut walled = doorway(&across(20.0 + gap, -1.0));
                let mut crated = doorway(&[]);
                crated.boxes_mut().push(Obb { half: Vec3::new(0.5, 0.5, 1.0), ..block(Vec3::new(20.5 + gap, 0.5, 5.0)) });
                for (what, world) in [("wall", &mut walled), ("crate", &mut crated)] {
                    let (z, met) = walk_in(world, cylinder);
                    let c = met.unwrap_or_else(|| panic!("{cylinder} {what} {gap}: never met it"));
                    let m = c.through.unwrap();
                    assert!((z - (0.35 - gap)).abs() < 0.012, "{cylinder} {what} {gap}: held back at {z}");
                    assert!(c.normal.distance(Vec3::Z) < 1e-3 && m.dir(c.normal).distance(Vec3::NEG_X) < 1e-3, "{cylinder} {what} {gap}: {c:?}");
                    assert!((m.point(c.point).x - (20.0 + gap)).abs() < 2e-3 && c.body.is_some() == (what == "crate"), "{c:?}");
                }
            }
            // A crate right up against the far end (as a wall it's on isn't:
            // see below): held back before the near end's plane.
            let mut world = doorway(&[]);
            world.boxes_mut().push(Obb { half: Vec3::new(0.5, 0.5, 1.0), ..block(Vec3::new(20.5, 0.5, 5.0)) });
            let (z, met) = walk_in(&mut world, cylinder);
            assert!((z - 0.35).abs() < 0.012 && met.is_some(), "{cylinder}: held back at {z}");
            // A body's width out (and more), nothing's met: in to the plane.
            for gap in [0.36, 1.0] {
                let mut world = doorway(&across(20.0 + gap, -1.0));
                assert!(walk_in(&mut world, cylinder).0 <= 0.0, "{cylinder} {gap}");
            }
        }
    }

    #[test]
    fn what_the_far_end_is_flat_on_or_has_beside_it_is_not_in_the_way() {
        for cylinder in [false, true] {
            // Flat on a wall (as one hung on a wall is), or with a wall a
            // hair in front of it: in to the plane, nothing met.
            for at in [20.0, 20.0 + FLUSH * 0.5] {
                let mut world = doorway(&across(at, 1.0));
                let (z, met) = walk_in(&mut world, cylinder);
                assert!(z <= 0.0 && met.is_none(), "{cylinder} {at}: {z} {met:?}");
            }
            // The near end closed: nothing's through it, so nothing's met
            // beyond it (a wall in front of the far end makes no odds).
            let mut world = doorway(&across(20.1, -1.0));
            let mut gates = world.warps.gates().to_vec();
            gates[0].open = false;
            world.warps.set(gates);
            let (z, met) = walk_in(&mut world, cylinder);
            assert!(z <= 0.0 && met.is_none(), "{cylinder}: {z} {met:?}");
        }
        // Gone into from behind, the part through comes out of the back of
        // the far end: a crate 0.1 m behind it is met, one in front isn't.
        for (x, met) in [(19.65, true), (20.6, false)] {
            let mut world = doorway(&[]);
            world.boxes_mut().push(block(Vec3::new(x, 0.5, 5.0)));
            let (mut scratch, mut contacts, mut pos) = (Vec::new(), Vec::new(), Vec3::new(0.2, 0.86, -1.0));
            for _ in 0..200 {
                pos.z += 0.01;
                if pos.z >= 0.0 {
                    break;
                }
                depenetrate(&mut world, &mut scratch, &mut pos, 0.5, 0.35, &mut contacts);
            }
            assert_eq!(contacts.iter().any(|c| c.through.is_some()), met, "{x}: {pos}");
            assert!(!met || (pos.z - -0.25).abs() < 0.012, "{x}: held at {pos}");
        }
    }

    #[test]
    #[ignore]
    fn how_long_rays_and_pushes_take_with_and_without_warps() {
        // A floor of many triangles with a wall on it; rays every which way
        // and bodies pushed out of it, with no warps, then with four pairs
        // about (none in the way, and one in the middle of it all).
        let mut tris = tiled_floor(20, 0.5);
        tris.extend(wall(0.36, 3.0));
        let mut rng = crate::maze::Rng::new(7);
        let mut r = |lo: f32, hi: f32| lo + (hi - lo) * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        let rays: Vec<(Vec3, Vec3)> = (0..200_000).map(|_| (Vec3::new(r(-9.0, 9.0), r(0.1, 3.0), r(-9.0, 9.0)), Vec3::new(r(-9.0, 9.0), r(-1.0, 3.0), r(-9.0, 9.0)))).collect();
        let bodies: Vec<Vec3> = (0..20_000).map(|_| Vec3::new(r(-9.0, 9.0), r(0.6, 0.9), r(-9.0, 9.0))).collect();
        let half = Vec2::new(0.7, 1.1);
        let pairs: Vec<(Gate, Gate)> = (0..4).map(|k| (Gate::new(Vec3::new(30.0 + k as f32 * 3.0, 1.0, 0.0), Quat::IDENTITY, half), Gate::new(Vec3::new(-30.0, 1.0, k as f32 * 3.0), Quat::IDENTITY, half))).collect();
        let mut near = pairs.clone();
        near[0].0 = Gate::new(Vec3::new(2.0, 0.0, 2.0), facing(Vec3::Y, Vec3::Y, Vec3::NEG_Z), half);
        for (name, warps) in [("none", Warps::default()), ("four pairs off to the side", Warps::with_pairs(&pairs)), ("one in the middle", Warps::with_pairs(&near))] {
            let mut world = CollisionWorld::new(tris.clone(), 1.0);
            world.warps = warps;
            let t = bevy_platform::time::Instant::now();
            let hits = rays.iter().filter(|(a, b)| world.ray(*a, *b).is_some()).count();
            let ray = t.elapsed().as_secs_f64() * 1e9 / rays.len() as f64;
            let (mut scratch, mut contacts) = (Vec::new(), Vec::new());
            let t = bevy_platform::time::Instant::now();
            for p in &bodies {
                let mut pos = *p;
                depenetrate(&mut world, &mut scratch, &mut pos, 0.5, 0.35, &mut contacts);
                contacts.clear();
            }
            let push = t.elapsed().as_secs_f64() * 1e9 / bodies.len() as f64;
            eprintln!("{name}: a ray {ray:.0} ns ({hits} hit), a push {push:.0} ns");
        }
    }

    #[test]
    fn the_grid_grows_for_what_is_put_beyond_it() {
        // Well above the grid, and off to one side of it: met all the same,
        // with everything that was there (the grid made afresh about it
        // all); and with room for the next thing near it.
        let mut world = CollisionWorld::new(tiled_floor(4, 1.0), 2.0);
        let high = world.add_triangles(&square(Vec3::new(0.0, 30.0, 0.0), 1.0), 1);
        assert!(under(&mut world, 0.2, 0.4).is_some_and(|(y, tri)| (y - 30.0).abs() < 1e-3 && tri >= high));
        let dims = world.dims;
        let far = world.add_triangles(&square(Vec3::new(40.0, 2.0, -25.0), 1.0), 2);
        assert!(under(&mut world, 40.3, -25.2).is_some_and(|(y, tri)| (y - 2.0).abs() < 1e-3 && tri >= far));
        assert!(under(&mut world, 3.5, 3.5).is_some_and(|(y, _)| y.abs() < 1e-4));
        assert!(world.extra.is_empty() && world.dims != dims);
        let dims = world.dims;
        world.add_triangles(&square(Vec3::new(44.0, 6.0, -29.0), 1.0), 2);
        assert!(under(&mut world, 44.3, -29.2).is_some_and(|(y, _)| (y - 6.0).abs() < 1e-3));
        assert!(world.dims == dims && !world.extra.is_empty());
        // Enough put in or moved, the grid's made afresh: every ray sees
        // just what one through all the triangles would.
        let mut rng = crate::maze::Rng::new(11);
        let mut r = |lo: f32, hi: f32| lo + (hi - lo) * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        let mut made_afresh = false;
        for k in 0..3000 {
            let at = Vec3::new(r(-20.0, 45.0), r(0.5, 28.0), r(-30.0, 20.0));
            if k % 3 == 0 {
                let i = (r(0.0, 1.0) * (world.triangles().len() - 1) as f32) as u32;
                world.set_triangle(i, square(at, r(0.3, 2.0))[0]);
            } else {
                world.add_triangles(&square(at, r(0.3, 2.0)), 3);
            }
            made_afresh |= world.extra.is_empty();
        }
        assert!(made_afresh);
        for _ in 0..4000 {
            let from = Vec3::new(r(-25.0, 50.0), r(-2.0, 32.0), r(-35.0, 25.0));
            let to = from + Vec3::new(r(-1.0, 1.0), r(-1.0, 1.0), r(-1.0, 1.0)) * r(1.0, 40.0);
            let every = world.triangles().iter().filter_map(|t| ray_triangle(from, to - from, *t)).reduce(f32::min);
            let hit = world.raycast_static(from, to).map(|(t, _)| t);
            assert_eq!(hit, every, "from {from} to {to}");
        }
    }
}
