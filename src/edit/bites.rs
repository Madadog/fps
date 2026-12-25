//! Bites taken out of the world as it's played: a blast's crater
//! ([`crate::destruction`]), the "Cut" tool's hole. What a bite is, and how
//! it's taken out of triangles, is [`crate::procedural::carve`]'s; here
//! it's taken out of everything that makes up the world at once ([`bite`]):
//! what's solid of it, what's drawn (its own meshes, the pieces put up,
//! the buildings kept as rooms, in full and from afar), what's drawn over
//! the ground, the glass; and the ways creatures find are let down into it.
//!
//! The surfaces a bite lays bare are solid triangles like any others, and
//! they're drawn from those ([`Raw`]): each has a colour, and those of a
//! square are drawn as one mesh ([`Bowl`]), made again whenever any of
//! them change. So whatever's done to them after (a brush over a crater,
//! another bite, a piece taken down, a cut taken back) needs doing only to
//! what's solid.
//!
//! What a bite leaves hanging in the air ([`carve::adrift`]) is taken out
//! of the world, solid and drawn, and handed back as it looked, for
//! whoever took the bite to have it fall.
//!
//! What it costs: a millisecond or few for a crater, by how many triangles
//! it cuts; and, the first time anything's done to a stretch of the world,
//! what a brush's first touch there costs too (its squares taken out of
//! the world's meshes: [`take_out`]).

use super::*;
use crate::procedural::carve::{self, Bite};
use crate::procedural::mesh::world_uv;
use crate::rooms::{Standing, TAG};

/// A solid triangle that a bite laid bare: its colour (linear), and the
/// square it's drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Raw {
    pub(super) color: [f32; 4],
    square: IVec2,
}

/// The bare triangles of a square as they're drawn: which they are (those
/// since taken out among them), and the entity drawing them.
pub(super) struct Bowl {
    tris: Vec<u32>,
    entity: Entity,
    mesh: Handle<Mesh>,
}

/// What of the world may be bitten: its own ground, walls and all; and
/// what's built on it, pieces put up and buildings of rooms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Soft {
    pub ground: bool,
    pub built: bool,
}

impl Soft {
    pub const ALL: Soft = Soft { ground: true, built: true };

    /// Whether what's tagged `tag` may be.
    fn allows(self, tag: u32) -> bool {
        if tag == SHAPED { self.ground } else { self.built }
    }
}

/// Something cut loose: how it looked, where it was, drawn with this.
pub struct Loose {
    pub buf: MeshBuf,
    pub look: Handle<StandardMaterial>,
    /// What it's like inside.
    pub inner: Color,
}

/// What a bite came to: how what it went through looks inside (for its
/// dust), how much of the world's surface went (m², about), and what it
/// cut loose.
pub struct Bitten {
    pub inner: Color,
    pub area: f32,
    pub loose: Vec<Loose>,
}

/// What a bite's taken with besides what's changed: what's built of rooms,
/// and what draws it; what the world's drawn with.
pub(crate) struct Built<'a, 'qw, 'qs> {
    pub standing: Option<&'a mut Standing>,
    pub parts: &'a Query<'qw, 'qs, &'static Mesh3d, With<crate::rooms::Part>>,
    pub assets: &'a MazeAssets,
}

/// What's cut loose reaches no further than this from the bite (m), and
/// has no more triangles than this: what's bigger stays up. (A building of
/// plain pieces, [`crate::demolition`]'s keep, has up to 1200 once it's been
/// bitten all round; looking through all of it takes a few ms.)
const HUNG: (f32, usize) = (14.0, 1500);

/// What stuff made of `mat` is like inside, where it's broken.
pub fn inside_of(mat: Mat) -> Color {
    let (r, g, b) = match mat {
        Mat::Brick => (0.56, 0.31, 0.24),
        Mat::Stone => (0.47, 0.45, 0.42),
        Mat::Planks | Mat::Parquet => (0.66, 0.5, 0.32),
        Mat::Plaster | Mat::Wallpaper => (0.74, 0.7, 0.63),
        Mat::Ceramic => (0.7, 0.62, 0.54),
        Mat::Panels => (0.36, 0.38, 0.41),
        Mat::Glass => (0.7, 0.8, 0.8),
        _ => (0.52, 0.51, 0.49),
    };
    Color::srgb(r, g, b)
}

/// What ground that looks like `top` (linear) is like dug into: earth,
/// under grass or leaves; much the same but duller, for rock, sand or snow.
fn earth(top: [f32; 3]) -> Color {
    let top = Color::linear_rgb(top[0], top[1], top[2]);
    let s = top.to_srgba();
    let green = (s.green - s.red.max(s.blue)).max(0.0) * 6.0;
    let dug = top.mix(&Color::srgb(0.4, 0.33, 0.27), 0.45);
    dug.mix(&Color::srgb(0.36, 0.26, 0.17), green.clamp(0.0, 1.0)).darker(0.03)
}

impl Edits {
    /// How high the bottom of the world is ([`CurrentWorld::bottom`]).
    pub(crate) fn bottom(&self) -> Option<f32> {
        self.bottom
    }

    /// Whether the collision world's triangle `i`, tagged `tag`, is of
    /// something that's still there to be put back as it was: the world's
    /// own always is; not a piece since taken down, nor what a building
    /// built again had.
    pub(super) fn stands(&self, tag: u32, i: u32) -> bool {
        match tag {
            SHAPED => true,
            t if t < TAG => self.pieces.iter().any(|p| p.id == t && p.tris.contains(&i)),
            _ => false,
        }
    }

    /// The triangles `new`, put in tagged `tag`, are now part of what has
    /// that tag.
    pub(super) fn belong(&mut self, tag: u32, new: std::ops::Range<u32>) {
        if tag == SHAPED || new.is_empty() {
            return;
        }
        if tag < TAG {
            if let Some(piece) = self.pieces.iter_mut().find(|p| p.id == tag) {
                piece.tris.extend(new);
            }
        } else {
            self.grown.push(((tag - TAG) as usize, new));
        }
    }

    /// Triangle `i` (which is `tri`) is bare, `color`.
    pub(super) fn lay_bare(&mut self, i: u32, tri: &[Vec3; 3], color: [f32; 4]) {
        let square = reshape::tile_at(((tri[0] + tri[1] + tri[2]) / 3.0).xz());
        self.raw.insert(i, Raw { color, square });
        self.bared.entry(square).or_default().push(i);
    }

    /// If triangle `i` is bare, it's changed (or gone): to be drawn as it
    /// is now.
    pub(crate) fn stirred(&mut self, i: u32) {
        if let Some(raw) = self.raw.get(&i) {
            self.bared.entry(raw.square).or_default();
        }
    }
}

/// The squares' bare surfaces that have changed drawn as they are now.
pub(super) fn redraw_bare(edits: &mut Edits, world: &CollisionWorld, assets: &MazeAssets, commands: &mut Commands, meshes: &mut Assets<Mesh>) {
    if edits.bared.is_empty() {
        return;
    }
    // (What's gone for good needn't be gone through again: nothing's kept
    // that could put it back.)
    let settled = edits.strokes.is_empty() && edits.stroke.is_none();
    for (square, more) in std::mem::take(&mut edits.bared) {
        let mut tris = edits.bowls.get_mut(&square).map(|b| std::mem::take(&mut b.tris)).unwrap_or_default();
        tris.extend(more);
        if settled {
            let raw = &mut edits.raw;
            tris.retain(|i| !world.removed(*i) || raw.remove(i).is_none());
        }
        let mut buf = MeshBuf::default();
        for i in tris.iter().filter(|i| !world.removed(**i)) {
            let (Some(raw), t) = (edits.raw.get(i), world.tri(*i)) else { continue };
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or(Vec3::Y);
            for p in t {
                buf.indices.push(buf.positions.len() as u32);
                buf.positions.push(p.to_array());
                buf.normals.push(n.to_array());
                buf.uvs.push(world_uv(p, n));
                buf.colors.push(raw.color);
            }
        }
        let (lo, hi) = buf.positions.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(Vec3::from_array(*p)), hi.max(Vec3::from_array(*p))));
        let empty = buf.positions.is_empty();
        match edits.bowls.get_mut(&square) {
            Some(bowl) => {
                bowl.tris = tris;
                if let Some(mut mesh) = meshes.get_mut(&bowl.mesh) {
                    *mesh = crate::models::into_mesh(buf);
                }
                if !empty {
                    commands.entity(bowl.entity).insert(Aabb::from_min_max(lo, hi));
                }
            }
            None if empty => {}
            None => {
                let mesh = meshes.add(crate::models::into_mesh(buf));
                let look = (Mesh3d(mesh.clone()), MeshMaterial3d(assets.procedural[Mat::Plain as usize].clone()));
                let entity = commands.spawn((MazeEntity, crate::overlay::LevelMesh, look, Transform::default())).id();
                edits.bowls.insert(square, Bowl { tris, entity, mesh });
            }
        }
    }
}

/// A mesh as it's kept to be drawn, as it was made: to be changed, and put
/// back.
pub(super) fn buf_of(mesh: &Mesh) -> Option<MeshBuf> {
    let from = source(mesh)?;
    let Some(Indices::U32(indices)) = mesh.indices() else { return None };
    Some(MeshBuf { positions: from.positions.to_vec(), normals: from.normals.to_vec(), uvs: from.uvs.to_vec(), colors: from.colors.to_vec(), indices: indices.clone(), uv1: from.uv1.map(|uv| uv.to_vec()).unwrap_or_default() })
}

/// Whether anything of `mesh` could be within the box from `lo` to `hi`.
fn reaches(mesh: &Mesh, lo: Vec3, hi: Vec3) -> bool {
    let Some(positions) = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()) else { return false };
    let (low, high) = positions.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(Vec3::from_array(*p)), hi.max(Vec3::from_array(*p))));
    low.cmple(hi).all() && high.cmpge(lo).all()
}

/// The solid triangles about the box from `lo` to `hi` that a bite may be
/// taken out of, each with whose it is.
fn soft_about(world: &mut CollisionWorld, soft: Soft, lo: Vec3, hi: Vec3) -> Vec<(u32, u32)> {
    let mut near = Vec::new();
    world.query(lo, hi, &mut near);
    near.into_iter()
        .filter_map(|i| {
            if world.of_floor(i) || world.pane_of(i).is_some() || world.removed(i) {
                return None;
            }
            let tag = world.tag(i).unwrap_or(SHAPED);
            let t = world.tri(i);
            let here = t[0].max(t[1]).max(t[2]).cmpge(lo).all() && t[0].min(t[1]).min(t[2]).cmple(hi).all();
            (here && tag < crate::trees::TAG && soft.allows(tag)).then_some((i, tag))
        })
        .collect()
}

/// The world as [`carve::adrift`] goes through it: everything solid that
/// stays put but the trees and the glass (nothing's held up by a leaf).
struct Whole<'a>(&'a mut CollisionWorld, Soft);

impl carve::Solids for Whole<'_> {
    fn about(&mut self, lo: Vec3, hi: Vec3, out: &mut Vec<u32>) {
        self.0.query(lo, hi, out);
        let world = &*self.0;
        out.retain(|&i| !world.removed(i) && world.pane_of(i).is_none() && world.tag(i).is_none_or(|t| t < crate::trees::TAG));
    }

    fn triangle(&self, i: u32) -> [Vec3; 3] {
        self.0.tri(i)
    }

    fn fixed(&self, i: u32) -> bool {
        self.0.of_floor(i) || !self.1.allows(self.0.tag(i).unwrap_or(SHAPED))
    }
}

/// The surface nearest `at` within `reach` that a bite may be taken out
/// of: where on it, and which way it faces there (towards `at`, if that's
/// off its edge).
pub(crate) fn nearest(world: &mut CollisionWorld, soft: Soft, at: Vec3, reach: f32) -> Option<(Vec3, Vec3)> {
    let mut best: Option<(f32, Vec3, Vec3)> = None;
    for (i, _) in soft_about(world, soft, at - Vec3::splat(reach), at + Vec3::splat(reach)) {
        let [a, b, c] = world.tri(i);
        let n = (b - a).cross(c - a).normalize_or_zero();
        // (Not one it's behind: that's the far side of something.)
        if (at - a).dot(n) < -1e-3 {
            continue;
        }
        let p = crate::collision::closest_point_triangle(at, a, b, c);
        let d = p.distance(at);
        // (Of two as near, by an edge they share, the one that faces it
        // more.)
        let facing = (at - p).dot(n);
        if d <= reach && best.is_none_or(|(than, _, m)| d < than - 1e-4 || d < than + 1e-4 && facing > (at - p).dot(m)) {
            best = Some((d, p, n));
        }
    }
    best.map(|(d, p, n)| (p, if d > 0.03 { ((at - p) / d + n * 0.5).normalize() } else { n }))
}

/// `bite` taken out of the world, out of what of it is `soft` (or `only`
/// what has that tag: a building built again, for one). `open` is a point
/// in the bite that's in the open. What it changes is put down in
/// `stroke`. With `falls`, what it cuts loose is taken out too and handed
/// back. None: it reached nothing.
#[allow(clippy::too_many_arguments)]
pub(super) fn bite(edits: &mut Edits, stroke: &mut Stroke, bite: &Bite, open: Vec3, (soft, only): (Soft, Option<u32>), falls: bool, world: &mut CollisionWorld, draw: &mut Draw, built: &mut Built) -> Option<Bitten> {
    let mut cut: Vec<([Vec3; 3], u32)> = Vec::new();
    let mut cuts = Vec::new();
    let mut left = Vec::new();
    for (i, tag) in soft_about(world, soft, bite.lo, bite.hi) {
        if only.is_some_and(|only| only != tag) {
            continue;
        }
        let t = world.tri(i);
        if let Some(rest) = carve::bitten(&t, bite) {
            cut.push((t, tag));
            cuts.extend(rest.cuts.iter().copied());
            left.push((i, rest.triangles().collect::<Vec<_>>()));
        }
    }
    if cut.is_empty() {
        return None;
    }
    // (What `open` is inside of, of what's built: a piece put up through
    // another, or a building.)
    let mut tags: Vec<u32> = cut.iter().map(|c| c.1).collect();
    tags.sort_unstable();
    tags.dedup();
    let there: Vec<(u32, i32)> = tags
        .iter()
        .filter(|t| **t != SHAPED && **t < TAG)
        .filter_map(|tag| {
            let piece = edits.pieces.iter().find(|p| p.id == *tag)?;
            let tris: Vec<[Vec3; 3]> = piece.tris.iter().filter(|i| !world.removed(**i)).map(|i| world.tri(*i)).collect();
            Some((*tag, carve::inside(open, &tris))).filter(|t| t.1 != 0)
        })
        .collect();
    let bare = carve::insides(bite, &cut, &cuts, open, &there);
    let across = |v: Vec3| v.xz();
    let over = (across(bite.lo), across(bite.hi));
    // What's drawn: first, for what it looks like where it's bitten.
    let own = tags.contains(&SHAPED);
    let mut top = (0.0f32, [0.0f32; 3], HashMap::<usize, f32>::new());
    if own {
        take_out(edits, draw, over);
        for (key, tile) in edits.tiles.iter_mut().filter(|(key, t)| key.0 != reshape::REST && meet(t.span, over)) {
            let was = (stroke.keeps && !stroke.tiles.contains_key(key)).then(|| tile.buf.clone());
            // (The world's own as it was there: what of it is up against
            // the bite, by how much of it is.)
            let look = draw.surfaces.get(key.1).ok().and_then(|s| s.2.0.map(|m| m.0.id()));
            let mat = look.and_then(|id| built.assets.procedural.iter().position(|m| m.id() == id));
            weigh(&tile.buf, bite, mat.unwrap_or(Mat::Stone as usize), &mut top);
            if carve::bite_mesh(&mut tile.buf, bite) {
                tile.dirty = true;
                if let Some(was) = was {
                    stroke.tiles.insert(*key, was);
                }
            }
        }
        redraw(edits, draw);
    }
    let mat = top.2.iter().max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0))).map_or(Mat::Plain as usize, |m| *m.0);
    let plain = [Mat::Plain, Mat::Water].iter().any(|m| *m as usize == mat);
    let ground = if plain { earth(top.1.map(|c| c / top.0.max(1e-6))) } else { inside_of(Mat::ALL[mat]) };
    let buildings = built.standing.as_deref();
    let flesh = |tag: u32| match tag {
        SHAPED => ground,
        t if t < TAG => edits.pieces.iter().find(|p| p.id == t).map_or(ground, |p| inside_of(p.plan.mat)),
        t => buildings.and_then(|b| b.0.get((t - TAG) as usize)).map_or(ground, |b| inside_of(b.mat)),
    };
    let fleshes: HashMap<u32, Color> = tags.iter().map(|t| (*t, flesh(*t))).collect();
    // What's solid.
    let mut spans = over;
    for (i, parts) in &left {
        resolid(edits, stroke, world, *i, parts);
    }
    for tag in &tags {
        let theirs: Vec<(usize, [Vec3; 3])> = bare.iter().filter(|b| b.0 == *tag).map(|b| (b.1, b.2)).collect();
        if theirs.is_empty() {
            continue;
        }
        let tris: Vec<[Vec3; 3]> = theirs.iter().map(|t| t.1).collect();
        let first = world.add_triangles(&tris, *tag);
        let new = first..first + tris.len() as u32;
        edits.unsettle_of(*tag, &tris);
        stroke.added.extend(new.clone());
        for (i, (side, t)) in new.clone().zip(&theirs) {
            edits.lay_bare(i, t, shade(fleshes[tag], bite, *side));
        }
        edits.belong(*tag, new);
    }
    mend(edits, stroke, bite, (soft, only), world);
    // What's drawn of the pieces and the buildings.
    let mut struck: Vec<Handle<Mesh>> = Vec::new();
    for tag in tags.iter().filter(|t| **t != SHAPED) {
        if *tag < TAG {
            let Some(piece) = edits.pieces.iter().find(|p| p.id == *tag) else { continue };
            let (half, middle) = (Vec2::splat(piece.plan.half().length()), piece.plan.middle().xz());
            spans = (spans.0.min(middle - half), spans.1.max(middle + half));
            struck.extend(piece.meshes.iter().map(|m| m.0.clone()));
        } else if let Some(stood) = built.standing.as_deref().and_then(|s| s.0.get((*tag - TAG) as usize)) {
            struck.extend(stood.full.iter().chain(&stood.far).filter_map(|e| built.parts.get(*e).ok()).map(|m| m.0.clone()));
            if stroke.keeps {
                stroke.built.push((*tag - TAG) as usize);
            }
        }
    }
    for handle in struck {
        let Some(mut buf) = draw.meshes.get(&handle).filter(|m| reaches(m, bite.lo, bite.hi)).and_then(buf_of) else { continue };
        let was = (stroke.keeps && !stroke.meshes.contains_key(&handle.id())).then(|| buf.clone());
        if carve::bite_mesh(&mut buf, bite) {
            if let Some(mut mesh) = draw.meshes.get_mut(&handle) {
                *mesh = crate::models::into_mesh(buf);
            }
            if let Some(was) = was {
                stroke.meshes.insert(handle.id(), (handle, was));
            }
        }
    }
    // What's drawn over the ground, which has no inside.
    if own {
        for i in solid_about(draw.decals, bite.lo, bite.hi) {
            if let Some(rest) = carve::bitten(&draw.decals.tri(i), bite) {
                redecal(stroke, draw.decals, i, &rest.triangles().collect::<Vec<_>>());
            }
        }
    }
    settle(edits, &tags, over);
    stroke.span = wider(stroke.span, spans);
    // What's left hanging.
    let mut loose = Vec::new();
    if falls {
        let about = (bite.lo + bite.hi) * 0.5;
        let round: Vec<u32> = soft_about(world, soft, bite.lo - Vec3::splat(0.05), bite.hi + Vec3::splat(0.05)).into_iter().map(|t| t.0).collect();
        for lot in carve::adrift(&mut Whole(world, soft), &round, about, HUNG.0, HUNG.1) {
            loose.extend(drop_out(edits, stroke, &lot, world, draw, built));
        }
    }
    // What's of a building, it's told of.
    let grown = std::mem::take(&mut edits.grown);
    if let Some(standing) = built.standing.as_deref_mut() {
        for (k, new) in grown {
            standing.0.get_mut(k).into_iter().for_each(|s| s.solid.push(new.clone()));
        }
        for tag in tags.iter().filter(|t| **t >= TAG && only.is_none()) {
            standing.0.get_mut((*tag - TAG) as usize).into_iter().for_each(|s| s.bites.push((if stroke.keeps { stroke.id } else { 0 }, bite.clone(), open)));
        }
    }
    let area = cut.iter().map(|(t, _)| (t[1] - t[0]).cross(t[2] - t[0]).length()).sum::<f32>() * 0.5;
    let left: f32 = left.iter().flat_map(|l| &l.1).map(|t| (t[1] - t[0]).cross(t[2] - t[0]).length()).sum::<f32>() * 0.5;
    let most = tags.iter().max_by_key(|t| cut.iter().filter(|c| c.1 == **t).count()).copied().unwrap_or(SHAPED);
    Some(Bitten { inner: fleshes[&most], area: (area - left).max(0.0), loose })
}

/// The simulation told that what's tagged `tags` has changed over the
/// stretch `over`.
fn settle(edits: &mut Edits, tags: &[u32], over: (Vec2, Vec2)) {
    if tags.iter().any(|t| *t < TAG) {
        edits.stretch(over.0 - 0.1, over.1 + 0.1);
    }
    if tags.iter().any(|t| *t >= TAG) {
        edits.stretch_built(over.0 - 0.1, over.1 + 0.1);
    }
}

/// How what's drawn in `buf` (made of material number `mat`) looks where
/// `bite` meets it, added to `top`: how much of it there is, its colour,
/// and what's how much of what.
fn weigh(buf: &MeshBuf, bite: &Bite, mat: usize, top: &mut (f32, [f32; 3], HashMap<usize, f32>)) {
    for t in buf.indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| Vec3::from_array(buf.positions[i as usize]));
        let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
        if !bite.near(lo, hi) {
            continue;
        }
        // (About as much of it as can be in the bite.)
        let n = (b - a).cross(c - a);
        let size = (n.length() * 0.5).min((bite.hi - bite.lo).element_product().abs().powf(2.0 / 3.0));
        top.0 += size;
        for k in 0..3 {
            top.1[k] += t.iter().map(|i| buf.colors[*i as usize][k]).sum::<f32>() / 3.0 * size;
        }
        *top.2.entry(mat).or_default() += size;
    }
}

/// The colour of a bite's side number `side` where it's through stuff that
/// looks like `inner`: darker towards the bottom, and no two just alike.
fn shade(inner: Color, bite: &Bite, side: usize) -> [f32; 4] {
    let (n, middle) = bite.side(side);
    let deep = ((bite.at - middle).dot(n).abs() / (bite.hi - bite.lo).max_element().max(1e-3) * 1.4).clamp(0.0, 1.0);
    // (A number from which side it is and where.)
    let mark = (middle.x * 12.9898 + middle.y * 37.719 + middle.z * 78.233 + side as f32).sin() * 43758.547;
    let shade = 1.0 - 0.28 * deep + 0.12 * (mark - mark.floor() - 0.5);
    let c = inner.to_linear();
    [c.red * shade, c.green * shade, c.blue * shade, 1.0]
}

/// What a bite cut up put back together where it lies flat together, as
/// few triangles as will do ([`carve::mend`]).
fn mend(edits: &mut Edits, stroke: &mut Stroke, bite: &Bite, (soft, only): (Soft, Option<u32>), world: &mut CollisionWorld) {
    const HAIR: Vec3 = Vec3::splat(0.02);
    let near = soft_about(world, soft, bite.lo - HAIR, bite.hi + HAIR);
    let near: Vec<(u32, u32)> = near.into_iter().filter(|t| only.is_none_or(|only| only == t.1)).collect();
    let tris: Vec<([Vec3; 3], (u32, Option<[f32; 4]>))> = near.iter().map(|(i, tag)| (world.tri(*i), (*tag, edits.raw.get(i).map(|r| r.color)))).collect();
    let (lo, hi) = (bite.lo - HAIR * 0.5, bite.hi + HAIR * 0.5);
    for (members, parts) in carve::mend(&tris, |p| p.cmpgt(lo).all() && p.cmplt(hi).all()) {
        for (k, m) in members.iter().enumerate() {
            resolid(edits, stroke, world, near[*m].0, parts.get(k).map_or(&[], std::slice::from_ref));
        }
    }
}

/// The solid triangles `lot`, cut loose, taken out of the world, and
/// what's drawn of them: that, as it looked (none, if nothing's drawn
/// there).
fn drop_out(edits: &mut Edits, stroke: &mut Stroke, lot: &[u32], world: &mut CollisionWorld, draw: &mut Draw, built: &mut Built) -> Option<Loose> {
    let tris: Vec<[Vec3; 3]> = lot.iter().map(|i| world.tri(*i)).collect();
    let mut tags: Vec<u32> = lot.iter().map(|i| world.tag(*i).unwrap_or(SHAPED)).collect();
    let (lo, hi) = tris.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    let over = (lo.xz(), hi.xz());
    // Its bare surfaces first, drawn from what's solid.
    let mut parts: Vec<(Handle<StandardMaterial>, Color, MeshBuf)> = Vec::new();
    let mut bare = MeshBuf::default();
    for (i, t) in lot.iter().zip(&tris) {
        if let Some(raw) = edits.raw.get(i) {
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or(Vec3::Y);
            for p in t {
                bare.indices.push(bare.positions.len() as u32);
                bare.positions.push(p.to_array());
                bare.normals.push(n.to_array());
                bare.uvs.push(world_uv(*p, n));
                bare.colors.push(raw.color);
            }
        }
    }
    let inner = bare.colors.first().map_or(inside_of(Mat::Stone), |c| Color::linear_rgb(c[0], c[1], c[2]));
    for i in lot {
        resolid(edits, stroke, world, *i, &[]);
    }
    tags.sort_unstable();
    tags.dedup();
    let near = Near::of(&tris);
    for tag in &tags {
        if *tag == SHAPED {
            take_out(edits, draw, over);
            for (key, tile) in edits.tiles.iter_mut().filter(|(key, t)| key.0 != reshape::REST && meet(t.span, over)) {
                let was = (stroke.keeps && !stroke.tiles.contains_key(key)).then(|| tile.buf.clone());
                if let Some(part) = near.take(&mut tile.buf) {
                    tile.dirty = true;
                    if let Some(was) = was {
                        stroke.tiles.insert(*key, was);
                    }
                    let look = draw.surfaces.get(key.1).ok().and_then(|s| s.2.0.map(|m| m.0.clone()));
                    parts.push((look.unwrap_or_else(|| built.assets.procedural[Mat::Plain as usize].clone()), inner, part));
                }
            }
            redraw(edits, draw);
        } else if *tag < TAG {
            let Some(k) = edits.pieces.iter().position(|p| p.id == *tag) else { continue };
            // (All of it gone: the piece is.)
            let gone = edits.pieces[k].tris.iter().all(|i| world.removed(*i));
            for (handle, mat) in edits.pieces[k].meshes.clone() {
                let Some(mut buf) = draw.meshes.get(&handle).and_then(buf_of) else { continue };
                let look = built.assets.procedural[mat as usize].clone();
                let part = if gone { Some(buf) } else { near.take(&mut buf).inspect(|_| if let Some(mut mesh) = draw.meshes.get_mut(&handle) { *mesh = crate::models::into_mesh(buf) }) };
                parts.extend(part.map(|part| (look, inside_of(mat), part)));
            }
            if gone && !stroke.keeps {
                let piece = edits.take_down(k, world);
                draw.commands.entity(piece.root).try_despawn();
            }
        } else if let Some(stood) = built.standing.as_deref().and_then(|s| s.0.get((*tag - TAG) as usize)) {
            for (full, e) in stood.full.iter().map(|e| (true, e)).chain(stood.far.iter().map(|e| (false, e))) {
                let Ok(handle) = built.parts.get(*e).map(|m| m.0.clone()) else { continue };
                let Some(mut buf) = draw.meshes.get(&handle).filter(|m| reaches(m, lo, hi)).and_then(buf_of) else { continue };
                if let Some(part) = near.take(&mut buf) {
                    if let Some(mut mesh) = draw.meshes.get_mut(&handle) {
                        *mesh = crate::models::into_mesh(buf);
                    }
                    // (Once: as it's drawn in full.)
                    if full {
                        parts.push((built.assets.procedural[stood.mat as usize].clone(), inside_of(stood.mat), part));
                    }
                }
            }
        }
    }
    settle(edits, &tags, over);
    // All one thing to look at, made of what most of it is.
    let size = |buf: &MeshBuf| buf.indices.as_chunks::<3>().0.iter().map(|t| t.map(|i| Vec3::from_array(buf.positions[i as usize]))).map(|[a, b, c]| (b - a).cross(c - a).length()).sum::<f32>();
    let (look, inner, _) = parts.iter().max_by(|a, b| size(&a.2).total_cmp(&size(&b.2))).cloned()?;
    let mut whole = bare;
    for (.., mut part) in parts {
        // (It's no longer lit as part of what it was.)
        part.uv1.clear();
        reshape::append(&mut whole, part);
    }
    Some(Loose { buf: whole, look, inner })
}

/// The triangles of something cut loose, to find what's drawn of it by.
struct Near<'a> {
    tris: &'a [[Vec3; 3]],
    reach: Vec<(Vec3, Vec3)>,
    lo: Vec3,
    hi: Vec3,
}

impl Near<'_> {
    /// What's drawn this near its surface (m) is of it.
    const BY: f32 = 0.02;
    /// And so is what has its middle this near, though it's not solid
    /// itself (a ledge, a sill).
    const ON: f32 = 0.12;

    fn of(tris: &[[Vec3; 3]]) -> Near<'_> {
        let reach: Vec<(Vec3, Vec3)> = tris.iter().map(|t| (t[0].min(t[1]).min(t[2]) - Self::ON, t[0].max(t[1]).max(t[2]) + Self::ON)).collect();
        let (lo, hi) = reach.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), r| (lo.min(r.0), hi.max(r.1)));
        Near { tris, reach, lo, hi }
    }

    /// Whether a triangle drawn facing `n` with its middle at `p` is of it.
    fn has(&self, p: Vec3, n: Vec3) -> bool {
        if p.cmplt(self.lo).any() || p.cmpgt(self.hi).any() {
            return false;
        }
        self.tris.iter().zip(&self.reach).filter(|(_, r)| p.cmpge(r.0).all() && p.cmple(r.1).all()).any(|(t, _)| {
            let off = crate::collision::closest_point_triangle(p, t[0], t[1], t[2]).distance(p);
            let facing = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero().dot(n);
            off < Self::BY && facing > 0.9 || off < Self::ON && off > Self::BY
        })
    }

    /// What's drawn of it in `buf`, taken out of that; none, if nothing is.
    fn take(&self, buf: &mut MeshBuf) -> Option<MeshBuf> {
        let mut part = MeshBuf::default();
        let mut kept = Vec::with_capacity(buf.indices.len());
        for t in buf.indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| Vec3::from_array(buf.positions[i as usize]));
            if t[0] == t[1] || !self.has((a + b + c) / 3.0, (b - a).cross(c - a).normalize_or_zero()) {
                kept.extend_from_slice(t);
                continue;
            }
            for i in t.map(|i| i as usize) {
                part.indices.push(part.positions.len() as u32);
                part.positions.push(buf.positions[i]);
                part.normals.push(buf.normals[i]);
                part.uvs.push(buf.uvs[i]);
                part.colors.push(buf.colors[i]);
            }
        }
        if part.indices.is_empty() {
            return None;
        }
        buf.indices = kept;
        reshape::compact(buf);
        Some(part)
    }
}

/// The ways creatures find where `bite` has taken the ground from under
/// them, let down onto what's there now (as far down as a crater goes);
/// put down in `stroke`.
pub(super) fn sink(current: &mut CurrentWorld, stroke: &mut Stroke, bite: &Bite, world: &mut CollisionWorld) {
    let Level::Procedural(w) = &mut current.level else { return };
    if w.floor.is_some() {
        return;
    }
    let (lo, hi) = (bite.lo, bite.hi);
    let deep = (hi - lo).max_element();
    let mut down = |p: Vec3| {
        let up = world.pull.up(p);
        // (A place's on the ground, or as good as.)
        let foot = p - up * 0.15;
        if !(foot.cmpge(lo).all() && foot.cmple(hi).all()) || !(bite.holds(foot) || bite.holds(p + up * 0.05)) {
            return None;
        }
        let (t, n) = world.raycast_static(p + up * 0.3, p - up * deep)?;
        (n.dot(up) > 0.2).then(|| p + up * (0.3 - t * (deep + 0.3))).filter(|q| q.distance_squared(p) > 1e-4)
    };
    for (k, p) in w.nav.nodes.iter_mut().enumerate() {
        if let Some(to) = down(*p) {
            stroke.nodes.entry(k as u32).or_insert(*p);
            *p = to;
        }
    }
    for (e, edge) in w.nav.edges.iter_mut().enumerate() {
        for (k, p) in edge.via.iter_mut().enumerate() {
            if let Some(to) = down(*p) {
                stroke.vias.entry((e as u32, k as u32)).or_insert(*p);
                *p = to;
            }
        }
    }
}

/// What the "Cut" tool would cut where the crosshair points (what's drawn
/// red about it), and a point of that in the open. None, with nothing in
/// reach.
///
/// A ball's about the point itself. A block or a round hole goes in
/// square to the surface: in a wall, upright (and, near the floor, down to
/// it: a doorway), in a floor or a ceiling square to the view; in a piece
/// put up, square to the piece. With `through`, as deep as what it's in is
/// thick there. With "grid align", on a grid of half metres.
pub(super) fn cutter(edits: &Edits, s: &SpawnSettings, world: &mut CollisionWorld, player: &Player) -> Option<(Bite, Vec3)> {
    use crate::spawn::Hole;
    /// It reaches this far out of the surface (m).
    const PROUD: f32 = 0.06;
    /// And no deeper than this, going right through (m).
    const THROUGH: f32 = 6.0;
    /// Its sides are this far (m) off where they're said to be: not quite
    /// along a side of what it's cut in.
    const HAIR: f32 = 0.0037;
    let (point, tri, map) = pointed_through(world, player)?;
    let t = world.tri(tri);
    let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
    let toward = map.dir(player.sight().1);
    // (A floor with a back to back underside may be met from behind.)
    let n = if n.dot(toward) > 0.0 { -n } else { n };
    let seed = (point.x.to_bits() ^ point.z.to_bits().rotate_left(11)) as u64;
    if s.hole == Hole::Ball {
        return Some((Bite::ball(point, s.brush.max(0.2), seed)?, point + n * 0.02));
    }
    let up = world.pull.up(point);
    let piece = edits.piece_of(world, tri).map(|p| p.plan);
    // Its axes: z out of the surface; y up it, or on the flat away from
    // whoever's cutting.
    let upright = n.dot(up).abs() < 0.7;
    let high = if upright {
        up
    } else if let Some(plan) = piece {
        plan.rot() * Vec3::NEG_Z
    } else {
        let frame = world.pull.frame(point);
        let yaw = frame.yaw(toward);
        let yaw = if s.snap { (yaw / TURN).round() * TURN } else { yaw };
        frame.turned(yaw) * Vec3::NEG_Z
    };
    let y = (high - n * high.dot(n)).normalize_or(n.any_orthonormal_vector());
    let rot = Quat::from_mat3(&Mat3::from_cols(y.cross(n), y, n));
    // (Across a floor, as long as it'd be deep in a wall.)
    let size = s.opening.max(Vec3::splat(0.1));
    let (wide, tall) = (size.x, size.y);
    let deep = if s.through {
        let to = point - n * THROUGH;
        // (To the back of whatever it's in: the first surface from behind,
        // past any it goes into on the way.)
        let mut from = point - n * 0.02;
        let mut back = None;
        for _ in 0..8 {
            let Some((t, m)) = world.raycast_static(from, to) else { break };
            let hit = from + (to - from) * t;
            if m.dot(n) < -0.2 {
                back = Some((point - hit).dot(n));
                break;
            }
            from = hit - n * 0.02;
        }
        back.map_or(size.z, |b| b + PROUD)
    } else {
        size.z
    };
    let (mut middle, mut low) = (point, 0.0);
    if s.snap {
        // On the grid of what it's in: the piece's own, or the world's.
        let (o, on) = piece.map_or((Vec3::ZERO, Quat::IDENTITY), |p| (p.middle() - p.rot() * p.half(), p.rot()));
        let l = on.inverse() * (middle - o);
        let l = (l / (GRID * 0.5)).round() * (GRID * 0.5);
        let snapped = o + on * l;
        middle = snapped + n * (point - snapped).dot(n);
    }
    if upright {
        // Down to the floor, if it'd stop just short of it or go through.
        let out = middle + n * 0.15;
        let reach = tall * 0.5 + 0.4;
        if let Some((t, m)) = world.raycast_static(out, out - y * reach)
            && m.dot(y) > 0.6
        {
            middle += y * (tall * 0.5 - t * reach);
            low = 2.0 * HAIR;
        }
    }
    let half = Vec3::new(wide * 0.5 + HAIR, tall * 0.5 + HAIR - low * 0.5, (deep + PROUD) * 0.5);
    let centre = middle + y * (low * 0.5) + n * (PROUD - half.z);
    let open = middle + n * (PROUD * 0.5);
    let bite = match s.hole {
        // (A shaft's round about its y: along the way in.)
        Hole::Round => Bite::shaft(centre, rot * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2), Vec3::new(half.x, half.z, half.y)),
        _ => Bite::block(centre, rot, half),
    }?;
    Some((bite, open))
}

/// What's needed to take bites out of what's drawn, by whoever isn't one
/// of the menu's tools.
pub(crate) struct Tools<'a, 'w, 's, 'qw, 'qs, 'pw, 'ps> {
    pub commands: &'a mut Commands<'w, 's>,
    pub meshes: &'a mut Assets<Mesh>,
    pub surfaces: &'a Surfaces<'qw, 'qs>,
    pub decals: &'a mut CollisionWorld,
    pub standing: Option<&'a mut Standing>,
    pub parts: &'a Query<'pw, 'ps, &'static Mesh3d, With<crate::rooms::Part>>,
    pub assets: &'a MazeAssets,
}

/// The two halves of `tools`, as [`bite`] takes them.
macro_rules! halves {
    ($tools:expr) => {
        (
            &mut Draw { commands: &mut *$tools.commands, meshes: &mut *$tools.meshes, surfaces: $tools.surfaces, decals: &mut *$tools.decals },
            &mut Built { standing: $tools.standing.as_deref_mut(), parts: $tools.parts, assets: $tools.assets },
        )
    };
}

/// A blast's `bite` taken out of the world, not to be taken back; and
/// whatever could have been, that it's gone through, can't be any more
/// (`history`: a stroke of a brush keeps what was there as it was then).
#[allow(clippy::too_many_arguments)]
pub(crate) fn blasted(edits: &mut Edits, bite: &Bite, open: Vec3, soft: Soft, falls: bool, world: &mut CollisionWorld, current: &mut CurrentWorld, tools: &mut Tools, history: &mut Vec<Undo>) -> Option<Bitten> {
    let mut stroke = Stroke::default();
    let (draw, built) = halves!(tools);
    let bitten = self::bite(edits, &mut stroke, bite, open, (soft, None), falls, world, draw, built)?;
    sink(current, &mut stroke, bite, world);
    let Some(over) = stroke.span else { return Some(bitten) };
    let through = |s: &Stroke| s.span.is_some_and(|span| meet(span, over));
    if edits.stroke.as_ref().is_some_and(through) {
        edits.stroke = None;
    }
    let gone: Vec<u32> = edits.strokes.iter().filter(|s| through(s)).map(|s| s.id).collect();
    if !gone.is_empty() {
        edits.strokes.retain(|s| !gone.contains(&s.id));
        history.retain(|u| !matches!(u, Undo::Shaped(id) if gone.contains(id)));
    }
    Some(bitten)
}

/// The bites taken out of buildings that have been built again since,
/// taken out of them again.
pub(crate) fn again(edits: &mut Edits, world: &mut CollisionWorld, tools: &mut Tools) {
    let count = tools.standing.as_ref().map_or(0, |s| s.0.len());
    for k in 0..count {
        let Some(stood) = tools.standing.as_deref_mut().and_then(|s| s.0.get_mut(k)).filter(|s| !s.bitten) else { continue };
        stood.bitten = true;
        for (_, bite, open) in stood.bites.clone() {
            let (draw, built) = halves!(tools);
            self::bite(edits, &mut Stroke::default(), &bite, open, (Soft::ALL, Some(TAG + k as u32)), false, world, draw, built);
        }
    }
}

/// What the bites laid bare drawn, as it is now.
pub(crate) fn shown(edits: &mut Edits, world: &CollisionWorld, tools: &mut Tools) {
    redraw_bare(edits, world, tools.assets, tools.commands, tools.meshes);
}
