//! A world's trees, each a thing of its own: it takes harm (shots, blades,
//! blasts: whatever of those hits the world leaves word with
//! [`Props::harm_world`] and [`Props::blast_world`]), and with none of its
//! health left it's felled: gone from the world, drawn and solid, in
//! fragments of itself that fly, land and lie about a while as a broken
//! prop's do ([`Props::scrap`]). [`REGROW`] seconds on it's back as it was
//! (once nothing stands where its trunk goes).
//!
//! The generators say which trees there are and what of the world is each
//! one's ([`crate::procedural::mesh::Tree`]). What's drawn of them is taken
//! out of the world's own meshes as it's made ([`split`]) into meshes of
//! their own, one for all the trees of each square of [`GROVE`] m (a mesh
//! for each tree would cost a frame more than they're worth, by the
//! thousand): felling one draws its corners together into a point, and its
//! grove's mesh is sent to be drawn again. What's solid of them is tagged
//! ([`TAG`] and its number, which also keeps it apart in the simulation's
//! world: [`crate::physics::APART`]), taken out as it's felled and put back
//! as it grows again. The terrain tools leave them be: a tree stays where
//! it stood, whatever's done to the ground under it.

use std::ops::Range;
use std::sync::Arc;

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use crate::build::MeshBuf;
use crate::models::Shape;
use crate::collision::CollisionWorld;
use crate::effects::{Burst, Debris, Effects, Gibs};
use crate::player::Player;
use crate::procedural::mesh::Tree as Stood;
use crate::props::{PropAssets, Props, Splinter};
use crate::sfx::{Sfx, Sound};
use crate::{MazeAssets, MazeEntity};

/// What a tree's solid triangles are tagged: this and its number.
pub const TAG: u32 = 0x8000_0000;
/// The trees of each square this big (m) are drawn as one mesh.
const GROVE: f32 = 32.0;
/// A tree this tall (m) or less has this much health; a taller one more, by
/// its height to the power of [`TALLER`].
pub const SMALL: (f32, f32) = (4.0, 200.0);
const TALLER: f32 = 1.5;
/// How long after it's felled a tree grows again (s); and how long it waits
/// to try again with something in its way.
pub const REGROW: f32 = 300.0;
const WAIT: f32 = 2.0;
/// A tree comes apart into about this many fragments for each metre of its
/// height, no fewer nor more than these.
const PIECES: (f32, usize, usize) = (1.1, 5, 10);
/// A fragment at least this big (m, half its longest side) lands and lies
/// about ([`Props::scrap`]: wood, as it lands and sounds), for this long
/// and a bit (s); how heavy it is for a block of wood its size, of the
/// trunk and of the crown (leaves, mostly air).
const SCRAP: f32 = 0.15;
const LIFE: f32 = 6.0;
const SHARE: (f32, f32) = (1.0, 0.1);
/// What shows where a trunk's broken across: pale wood.
const HEART: Color = Color::srgb(0.62, 0.47, 0.30);

/// A tree: where it stands and how tall, its health and what it's worth
/// whole; how long till it grows again, felled; which grove it's drawn in,
/// its corners and indices there; and what's solid of it (the collision
/// world's triangles, and what they are while it stands).
pub struct Tree {
    pub base: Vec3,
    pub up: Vec3,
    pub height: f32,
    pub health: f32,
    pub full: f32,
    pub down: Option<f32>,
    grove: usize,
    corners: Range<u32>,
    indices: Range<u32>,
    solid: Range<u32>,
    tris: Vec<[Vec3; 3]>,
    /// The last blow it took: where, and which way.
    blow: (Vec3, Vec3),
    /// All of it's solid, one thing with no crown (a cactus): the colour
    /// of it (sRGB). It breaks up as a trunk and a crown do between them,
    /// in bits of that colour, not a wood's.
    flesh: Option<[u8; 3]>,
}

impl Tree {
    /// One of the collision world's triangles that are its own.
    pub fn solid(&self) -> Option<u32> {
        (!self.solid.is_empty()).then_some(self.solid.start)
    }

    /// How far its trunk reaches from its middle line, and how far up it.
    fn trunk(&self) -> (f32, f32) {
        let along = |p: &Vec3| (*p - self.base).dot(self.up);
        let top = self.tris.iter().flatten().map(along).fold(0.0, f32::max);
        let wide = self.tris.iter().flatten().map(|p| (*p - self.base - self.up * along(p)).length()).fold(0.0, f32::max);
        (wide, top)
    }

    /// Whether `p` (a corner of what's drawn of it) is its trunk's, that
    /// reaching `wide` and `top` ([`Tree::trunk`]).
    fn of_trunk(&self, p: Vec3, (wide, top): (f32, f32)) -> bool {
        let along = (p - self.base).dot(self.up);
        along <= top + 0.02 && (p - self.base - self.up * along).length() <= wide + 0.02
    }

    /// How far `p` is from its trunk (its middle line, from its foot to
    /// its top).
    fn off_trunk(&self, p: Vec3, top: f32) -> f32 {
        let along = (p - self.base).dot(self.up).clamp(0.0, top);
        p.distance(self.base + self.up * along)
    }
}

/// How much health a tree `height` tall has.
pub fn health(height: f32) -> f32 {
    SMALL.1 * (height / SMALL.0).max(1.0).powf(TALLER)
}

/// The trees of a square, drawn as one: the entity and its mesh, and what
/// it draws with every tree standing.
struct Grove {
    mesh: Handle<Mesh>,
    buf: MeshBuf,
    dirty: bool,
}

/// The world's trees.
#[derive(Resource, Default)]
pub struct Trees {
    pub all: Vec<Tree>,
    groves: Vec<Grove>,
    /// How many are felled.
    down: usize,
}

impl Trees {
    /// The tree the collision world's triangle `tri` is part of.
    pub fn of(&self, world: &CollisionWorld, tri: u32) -> Option<usize> {
        world.tag(tri).and_then(|t| t.checked_sub(TAG)).map(|k| k as usize).filter(|k| *k < self.all.len())
    }

    /// How many stand.
    #[cfg(test)]
    pub fn standing(&self) -> usize {
        self.all.len() - self.down
    }
}

/// What's drawn of `trees` taken out of `plain` (the world's mesh they're
/// drawn in): a mesh for those of each square, with which trees those are
/// and where each one's corners and indices are in it.
pub type Split = Vec<(MeshBuf, Vec<(usize, Range<u32>, Range<u32>)>)>;

pub fn split(plain: &mut MeshBuf, trees: &[Stood]) -> Split {
    if trees.is_empty() {
        return Vec::new();
    }
    let lit = plain.lightmapped();
    let mut order: Vec<usize> = (0..trees.len()).collect();
    let square = |t: &Stood| (t.base / GROVE).floor().as_ivec3();
    order.sort_by_key(|k| (square(&trees[*k]).to_array(), *k));
    let mut out: Split = Vec::new();
    let mut last = None;
    for k in order {
        let t = &trees[k];
        if last != Some(square(t)) {
            out.push((MeshBuf::default(), Vec::new()));
            last = Some(square(t));
        }
        let (buf, theirs) = out.last_mut().expect("a grove");
        let (c, i) = (t.corners.start as usize..t.corners.end as usize, t.indices.start as usize..t.indices.end as usize);
        let (first, from) = (buf.positions.len() as u32, buf.indices.len() as u32);
        buf.positions.extend_from_slice(&plain.positions[c.clone()]);
        buf.normals.extend_from_slice(&plain.normals[c.clone()]);
        buf.uvs.extend_from_slice(&plain.uvs[c.clone()]);
        buf.colors.extend_from_slice(&plain.colors[c.clone()]);
        if lit {
            buf.uv1.extend_from_slice(&plain.uv1[c.clone()]);
        }
        buf.indices.extend(plain.indices[i].iter().map(|x| x - t.corners.start + first));
        theirs.push((k, first..buf.positions.len() as u32, from..buf.indices.len() as u32));
    }
    // What's left of the mesh, its corners numbered as they are now.
    let mut by_corner: Vec<&Stood> = trees.iter().collect();
    by_corner.sort_by_key(|t| t.corners.start);
    let mut before = Vec::with_capacity(by_corner.len());
    let mut gone = 0;
    for t in &by_corner {
        gone += t.corners.end - t.corners.start;
        before.push((t.corners.start, gone));
    }
    let renumber = |i: u32| i - before.partition_point(|(start, _)| *start <= i).checked_sub(1).map_or(0, |n| before[n].1);
    let mut by_index: Vec<&Stood> = trees.iter().collect();
    by_index.sort_by_key(|t| t.indices.start);
    let mut indices = Vec::with_capacity(plain.indices.len());
    let mut at = 0;
    for t in by_index {
        indices.extend(plain.indices[at..t.indices.start as usize].iter().map(|i| renumber(*i)));
        at = t.indices.end as usize;
    }
    indices.extend(plain.indices[at..].iter().map(|i| renumber(*i)));
    plain.indices = indices;
    fn keep<T: Copy>(all: &mut Vec<T>, by_corner: &[&Stood]) {
        let mut kept = Vec::with_capacity(all.len());
        let mut at = 0;
        for t in by_corner {
            kept.extend_from_slice(&all[at..t.corners.start as usize]);
            at = t.corners.end as usize;
        }
        kept.extend_from_slice(&all[at..]);
        *all = kept;
    }
    keep(&mut plain.positions, &by_corner);
    keep(&mut plain.normals, &by_corner);
    keep(&mut plain.uvs, &by_corner);
    keep(&mut plain.colors, &by_corner);
    if lit {
        keep(&mut plain.uv1, &by_corner);
    }
    out
}

/// The world's trees stood in it: their groves drawn (lit by `lightmap`,
/// if they're made to be), and what's solid of each tagged its own.
pub fn stand(
    trees: &[Stood],
    groves: Split,
    world: &mut CollisionWorld,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    look: &Handle<StandardMaterial>,
    lightmap: Option<&Handle<Image>>,
) -> Trees {
    let mut out = Trees::default();
    let mut place: Vec<(usize, Range<u32>, Range<u32>)> = vec![(0, 0..0, 0..0); trees.len()];
    for (g, (buf, theirs)) in groves.into_iter().enumerate() {
        for (k, corners, indices) in theirs {
            place[k] = (g, corners, indices);
        }
        let mesh = meshes.add(crate::models::into_mesh(buf.clone()));
        let mut drawn = commands.spawn((MazeEntity, crate::overlay::LevelMesh, Mesh3d(mesh.clone()), MeshMaterial3d(look.clone())));
        if let (Some(image), true) = (lightmap, buf.lightmapped()) {
            drawn.insert(bevy::pbr::Lightmap { image: image.clone(), uv_rect: Rect::new(0.0, 0.0, 1.0, 1.0), bicubic_sampling: false });
        }
        out.groves.push(Grove { mesh, buf, dirty: false });
    }
    for (k, t) in trees.iter().enumerate() {
        world.tag_range(t.solid.clone(), TAG + k as u32);
        let tris = t.solid.clone().map(|i| world.tri(i)).collect();
        let (grove, corners, indices) = place[k].clone();
        let full = health(t.height);
        let mut tree = Tree { base: t.base, up: t.up, height: t.height, health: full, full, down: None, grove, corners, indices, solid: t.solid.clone(), tris, blow: (t.base, Vec3::ZERO), flesh: None };
        // (All of it its trunk's: its colour, all its corners' together.)
        if let Some(buf) = out.groves.get(tree.grove).map(|g| &g.buf) {
            let reach = tree.trunk();
            let theirs = tree.corners.start as usize..tree.corners.end as usize;
            if !theirs.is_empty() && buf.positions[theirs.clone()].iter().all(|p| tree.of_trunk(Vec3::from_array(*p), reach)) {
                let mean = buf.colors[theirs.clone()].iter().fold(Vec4::ZERO, |sum, c| sum + Vec4::from_array(*c)) / theirs.len() as f32;
                let [r, g, b, _] = Color::LinearRgba(LinearRgba::from_f32_array(mean.to_array())).to_srgba().to_u8_array();
                tree.flesh = Some([r, g, b]);
            }
        }
        out.all.push(tree);
    }
    out
}

/// What's needed to fell a tree and throw its fragments.
pub struct Felling<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub meshes: &'a mut Assets<Mesh>,
    pub props: &'a mut Props,
    pub looks: Option<&'a PropAssets>,
    pub gibs: &'a mut Gibs,
    pub look: Handle<StandardMaterial>,
}

impl Trees {
    /// Tree `k` takes `damage` at `at`, along `blow`. Whether it's had all
    /// it can take.
    pub fn harm(&mut self, k: usize, at: Vec3, blow: Vec3, damage: f32) -> bool {
        let Some(t) = self.all.get_mut(k).filter(|t| t.down.is_none()) else { return false };
        t.health -= damage;
        t.blow = (at, blow);
        t.health <= 0.0
    }

    /// Tree `k` felled: out of the collision world and no longer drawn
    /// (its grove's to be sent again: [`Trees::redraw`]); what it reached
    /// over, for the simulation's world to be made again there. Its
    /// fragments thrown, with `f` to make them with.
    pub fn fell(&mut self, k: usize, world: &mut CollisionWorld, f: Option<&mut Felling>) -> Option<(Vec2, Vec2)> {
        let t = self.all.get_mut(k).filter(|t| t.down.is_none())?;
        (t.down, t.health) = (Some(REGROW), 0.0);
        self.down += 1;
        for i in t.solid.clone() {
            world.remove_triangle(i);
        }
        let grove = &mut self.groves[t.grove];
        grove.dirty = true;
        if let Some(f) = f {
            throw(t, &grove.buf, f);
        }
        Some(reach(t))
    }

    /// Tree `k` standing again, as it was.
    pub fn regrow(&mut self, k: usize, world: &mut CollisionWorld) -> Option<(Vec2, Vec2)> {
        let t = self.all.get_mut(k).filter(|t| t.down.is_some())?;
        (t.down, t.health) = (None, t.full);
        self.down -= 1;
        for (i, tri) in t.solid.clone().zip(&t.tris) {
            world.set_triangle(i, *tri);
        }
        self.groves[t.grove].dirty = true;
        Some(reach(t))
    }

    /// The groves a tree's been felled in or grown again in, sent to be
    /// drawn as they are now.
    fn redraw(&mut self, meshes: &mut Assets<Mesh>) {
        for g in 0..self.groves.len() {
            if !std::mem::take(&mut self.groves[g].dirty) {
                continue;
            }
            let grove = &self.groves[g];
            let mut positions = grove.buf.positions.clone();
            for t in self.all.iter().filter(|t| t.grove == g && t.down.is_some()) {
                positions[t.corners.start as usize..t.corners.end as usize].fill(t.base.to_array());
            }
            if let Some(mut mesh) = meshes.get_mut(&grove.mesh)
                && let Some(VertexAttributeValues::Float32x3(drawn)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
            {
                *drawn = positions;
            }
        }
    }
}

/// From where to where across a tree's trunk reaches.
fn reach(t: &Tree) -> (Vec2, Vec2) {
    let ps = t.tris.iter().flatten().map(|p| p.xz());
    ps.fold((t.base.xz(), t.base.xz()), |(lo, hi), p| (lo.min(p), hi.max(p)))
}

/// A trunk's ends closed (it's made as a tube: nothing's drawn of where it
/// goes into the ground, nor of its top up in the crown), so its pieces
/// aren't seen through: each end's corners, round `base` along `up`, fanned
/// from their middle. An end that's closed already is left be.
fn capped(mut trunk: Shape, base: Vec3, up: Vec3, heart: Color) -> Shape {
    let tris = trunk.triangles();
    let along = |p: Vec3| (p - base).dot(up);
    let (lo, hi) = tris.iter().flatten().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(along(*p)), hi.max(along(*p))));
    if hi - lo < 1e-3 {
        return trunk;
    }
    let (u, v) = up.any_orthonormal_pair();
    for (level, out) in [(lo, -up), (hi, up)] {
        let at = |p: &Vec3| (along(*p) - level).abs() < 2e-3;
        if tris.iter().any(|t| t.iter().all(at)) {
            continue;
        }
        let mut ring: Vec<Vec3> = Vec::new();
        for p in tris.iter().flatten().filter(|p| at(p)) {
            if ring.iter().all(|q| q.distance_squared(*p) > 1e-8) {
                ring.push(*p);
            }
        }
        if ring.len() < 3 {
            continue;
        }
        let middle = ring.iter().sum::<Vec3>() / ring.len() as f32;
        ring.sort_by(|a, b| {
            let turn = |p: &Vec3| (*p - middle).dot(v).atan2((*p - middle).dot(u));
            turn(a).total_cmp(&turn(b))
        });
        for k in 0..ring.len() {
            trunk.tri(middle, ring[k], ring[(k + 1) % ring.len()], middle - out, heart);
        }
    }
    trunk
}

/// A tree's fragments, thrown from where it stood: its trunk's and its
/// crown's, each closed over where it broke (and the trunk at its ends),
/// looking as the tree did; the big ones to land and lie about, the rest
/// only seen.
fn throw(t: &Tree, buf: &MeshBuf, f: &mut Felling) {
    let reach = t.trunk();
    let corner = |i: u32| Vec3::from_array(buf.positions[i as usize]);
    let of_trunk = |p: Vec3| t.of_trunk(p, reach);
    // (Inside, one that's all one thing is its own colour, paler.)
    let flesh = t.flesh.map(|[r, g, b]| Color::srgb_u8(r, g, b).mix(&Color::srgb(0.86, 0.9, 0.7), 0.55));
    // (Each with corners of its own, as it's drawn.)
    let mut parts = [MeshBuf::default(), MeshBuf::default()];
    for tri in buf.indices[t.indices.start as usize..t.indices.end as usize].as_chunks::<3>().0 {
        let part = &mut parts[!tri.iter().all(|i| of_trunk(corner(*i))) as usize];
        for &i in tri {
            let i = i as usize;
            part.indices.push(part.positions.len() as u32);
            part.positions.push(buf.positions[i]);
            part.normals.push(buf.normals[i]);
            part.uvs.push(buf.uvs[i]);
            part.colors.push(buf.colors[i]);
        }
    }
    let n = ((t.height * PIECES.0) as usize).clamp(PIECES.1, PIECES.2);
    let n = f.gibs.budget(n);
    let seed = (t.base.x.to_bits() as u64) << 32 | t.base.z.to_bits() as u64;
    let mut state = seed | 1;
    let mut rand = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
    };
    let (at, blow) = t.blow;
    let push = blow.normalize_or_zero() * blow.length().min(4.0);
    for (k, (part, share)) in parts.into_iter().zip([SHARE.0, SHARE.1]).enumerate() {
        if part.indices.is_empty() {
            continue;
        }
        // (The trunk's in fewer: a third of them, the crown the rest. All
        // of them, with no crown.)
        let pieces = match k {
            0 if flesh.is_some() => n.max(3),
            0 => (n / 3).max(1),
            _ => n - (n / 3).max(1).min(n),
        };
        if pieces == 0 {
            continue;
        }
        let inner = match k {
            0 => flesh.unwrap_or(HEART),
            _ => Color::LinearRgba(LinearRgba::from_f32_array(part.colors[0]) * 0.6).with_alpha(1.0),
        };
        let part = match k {
            0 => capped(Shape::of(part), t.base, t.up, inner),
            _ => Shape::of(part),
        };
        for (j, (piece, middle, half)) in part.shatter(pieces, seed ^ (k as u64 + 1), inner).into_iter().enumerate() {
            let piece = piece.textured_as_the_world();
            let out = (middle - (t.base + t.up * (middle - t.base).dot(t.up))).normalize_or(t.up.any_orthonormal_vector());
            let away = (middle - at).normalize_or(out);
            let vel = push * 0.5 + away * (0.6 + 0.8 * rand().abs()) + out * (0.5 + rand().abs()) + t.up * (0.5 + 1.5 * rand().abs());
            let spin = Vec3::new(rand(), rand(), rand()) * 2.0;
            let life = LIFE + 2.0 * rand().abs();
            // (What a piece that lies about breaks into, hurt: two of it.)
            let splinters: Vec<Splinter> = if half.max_element() >= SCRAP {
                let small = piece.clone().shatter(2, seed ^ (97 * j as u64 + 5), inner).into_iter();
                small
                    .map(|(s, m, h)| Splinter {
                        mesh: f.meshes.add(s.textured_as_the_world().mesh()),
                        material: f.look.clone(),
                        middle: m - middle,
                        half: h,
                        placed: Transform::from_translation(-m),
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let mesh = f.meshes.add(piece.mesh());
            let scrap = (!splinters.is_empty()).then_some(()).and_then(|_| {
                let looks = f.looks?;
                f.props.scrap(f.commands, looks, f.gibs, (crate::physics::Shape::Box(half * 1.6), crate::physics::Stuff::Wood, share), (middle, Quat::IDENTITY), (vel, spin), life, Arc::new(splinters))
            });
            let seen = (Mesh3d(mesh), MeshMaterial3d(f.look.clone()));
            match scrap {
                Some(root) => {
                    f.commands.spawn((seen.0, seen.1, Transform::from_translation(-middle), ChildOf(root)));
                }
                None => {
                    let debris = Debris::new(vel, spin * 2.0, half.min_element().clamp(0.05, 0.4), life * 0.7, false);
                    crate::effects::tear_off(f.commands, f.gibs, seen, Transform::from_translation(-middle), (middle, Quat::IDENTITY), debris);
                }
            }
        }
    }
}

/// The trees take what harm came to the world this frame, are felled with
/// none of their health left, and grow again in time.
#[allow(clippy::too_many_arguments)]
pub fn grow(
    mut commands: Commands,
    time: Res<Time>,
    mut trees: ResMut<Trees>,
    mut world: ResMut<CollisionWorld>,
    mut props: ResMut<Props>,
    edits: Option<ResMut<crate::edit::Edits>>,
    mut meshes: ResMut<Assets<Mesh>>,
    (assets, looks): (Option<Res<MazeAssets>>, Option<Res<PropAssets>>),
    (mut gibs, mut effects, mut sfx): (ResMut<Gibs>, ResMut<Effects>, ResMut<Sfx>),
    player: Res<Player>,
    holes: Query<(Entity, &Transform, &crate::effects::Hole), With<crate::MazeEntity>>,
) {
    let (struck, blasts) = (std::mem::take(&mut props.struck), std::mem::take(&mut props.blasts));
    if trees.all.is_empty() {
        return;
    }
    let mut done: Vec<usize> = Vec::new();
    for (tri, at, blow, damage) in struck {
        let Some(k) = trees.of(&world, tri) else { continue };
        if trees.all[k].down.is_none() {
            effects.burst(trees.all[k].flesh.map_or(Burst::Splinters, Burst::Chips), at, -blow.normalize_or(Vec3::Y));
        }
        if trees.harm(k, at, blow, damage) {
            done.push(k);
        }
    }
    for (at, radius, damage) in blasts {
        // (Those whose solid triangles are about it.)
        let mut near = Vec::new();
        world.query(at - Vec3::splat(radius), at + Vec3::splat(radius), &mut near);
        let mut hit: Vec<usize> = near.into_iter().filter_map(|i| trees.of(&world, i)).collect();
        hit.sort_unstable();
        hit.dedup();
        for k in hit {
            let t = &trees.all[k];
            let (_, top) = t.trunk();
            let nearest = t.base + t.up * (at - t.base).dot(t.up).clamp(0.0, top);
            let f = 1.0 - nearest.distance(at) / radius.max(1e-3);
            if f > 0.0 && trees.harm(k, nearest, (nearest - at).normalize_or(Vec3::Y) * (2.0 + 6.0 * f), damage * f) {
                done.push(k);
            }
        }
    }
    let mut changed: Vec<(Vec2, Vec2)> = Vec::new();
    if let Some(assets) = &assets {
        let look = assets.procedural[crate::procedural::Mat::Plain as usize].clone();
        for k in done {
            let mut felling = Felling { commands: &mut commands, meshes: &mut meshes, props: &mut props, looks: looks.as_deref(), gibs: &mut gibs, look: look.clone() };
            let t = &trees.all[k];
            let middle = t.base + t.up * t.height * 0.5;
            sfx.cue(Sound::WoodBreak, Some(middle), 1.0, (1.3 - t.height * 0.06).clamp(0.6, 1.1));
            for f in [0.2, 0.6] {
                effects.burst(t.flesh.map_or(Burst::Splinters, Burst::Chips), t.base + t.up * t.height * f, t.up);
            }
            changed.extend(trees.fell(k, &mut world, Some(&mut felling)));
            // The holes and marks on it go with it (only its trunk's
            // solid: those on it are those at its surface).
            let t = &trees.all[k];
            let (wide, top) = t.trunk();
            for (hole, at, _) in &holes {
                let along = (at.translation - t.base).dot(t.up);
                let off = (at.translation - t.base - t.up * along).length();
                if off <= wide + 0.03 && (-0.4..=top + 0.03).contains(&along) {
                    commands.entity(hole).try_despawn();
                }
            }
        }
    }
    // Those felled, growing again: once nothing's where the trunk goes.
    if trees.down > 0 {
        let dt = time.delta_secs();
        for k in 0..trees.all.len() {
            let t = &mut trees.all[k];
            let Some(left) = t.down.as_mut() else { continue };
            *left -= dt;
            if *left > 0.0 {
                continue;
            }
            let (wide, top) = t.trunk();
            let t = &trees.all[k];
            // (Nor does one with the ground gone from under it.)
            let foot = (t.base + t.up * 0.4, t.base - t.up * 0.4);
            let clear = world.raycast_static(foot.0, foot.1).is_some() && t.off_trunk(player.pos, top) > wide + 1.0 && world.boxes().iter().all(|b| t.off_trunk(b.pos, top) > wide + b.half.max_element() + 0.3);
            match clear {
                true => {
                    changed.extend(trees.regrow(k, &mut world));
                    let t = &trees.all[k];
                    effects.burst(Burst::Dust, t.base, t.up);
                }
                false => trees.all[k].down = Some(WAIT),
            }
        }
    }
    trees.redraw(&mut meshes);
    if let Some(mut edits) = edits {
        for (lo, hi) in changed {
            edits.stood(lo, hi);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::procedural::{self, Kind, Mat, ProcSettings};

    #[test]
    fn trees_take_harm_are_felled_and_grow_again() {
        let mut w = procedural::generate(&ProcSettings { kind: Kind::Terrain, ..ProcSettings::default() }, 5).expect("a terrain");
        let (corners, indices) = (w.meshes[Mat::Plain as usize].positions.len(), w.meshes[Mat::Plain as usize].indices.len());
        let groves = split(&mut w.meshes[Mat::Plain as usize], &w.trees);
        // Out of the world's mesh, all of them and no more; into fewer
        // meshes than there are trees, every corner an index points at
        // there.
        let plain = &w.meshes[Mat::Plain as usize];
        let (theirs, pointed): (usize, usize) = (w.trees.iter().map(|t| t.corners.len()).sum(), w.trees.iter().map(|t| t.indices.len()).sum());
        assert!(plain.positions.len() == corners - theirs && plain.indices.len() == indices - pointed && plain.colors.len() == plain.positions.len());
        assert!(plain.indices.iter().all(|i| (*i as usize) < plain.positions.len()));
        assert!(groves.len() > 3 && groves.len() < w.trees.len() / 2 && groves.iter().map(|g| g.1.len()).sum::<usize>() == w.trees.len());
        assert!(groves.iter().all(|(buf, _)| buf.indices.iter().all(|i| (*i as usize) < buf.positions.len())));
        let mut app = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut world = CollisionWorld::new(std::mem::take(&mut w.collision), w.cell);
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let mut trees = stand(&w.trees, groves, &mut world, &mut Commands::new(&mut queue, &app), &mut meshes, &Handle::default(), None);
        queue.apply(&mut app);
        assert_eq!(trees.standing(), w.trees.len());
        // A small one has its 200; a tall one more.
        let (small, tall) = (health(3.0), health(8.0));
        assert!(small == 200.0 && health(4.0) == 200.0 && tall > 400.0 && tall < 1000.0);
        // A ray across its trunk hits it, and says which it is.
        let k = 7;
        let (base, up, full) = (trees.all[k].base, trees.all[k].up, trees.all[k].full);
        let (wide, top) = trees.all[k].trunk();
        assert!(wide > 0.1 && wide < 0.6 && top > 1.0, "a trunk {wide} wide, {top} high");
        let (from, to) = (base + up * top * 0.6 + Vec3::X * 2.0, base + up * top * 0.6 - Vec3::X * 2.0);
        let hit = world.ray(from, to).expect("its trunk");
        assert_eq!(hit.tri.and_then(|t| trees.of(&world, t)), Some(k));
        // Harmed: not felled till it's had all it can take.
        assert!(!trees.harm(k, from, Vec3::NEG_X, full - 1.0) && trees.all[k].down.is_none());
        assert!(trees.harm(k, from, Vec3::NEG_X, 2.0));
        let reached = trees.fell(k, &mut world, None).expect("felled");
        assert!(reached.0.distance(base.xz()) < 1.0 && trees.standing() == w.trees.len() - 1 && trees.all[k].down == Some(REGROW));
        // Gone: nothing in the ray's way, nothing drawn of it; no more
        // harm to take, nor felled twice.
        assert!(world.ray(from, to).is_none() && !trees.harm(k, from, Vec3::NEG_X, 1e6) && trees.fell(k, &mut world, None).is_none());
        trees.redraw(&mut meshes);
        let drawn = |trees: &Trees, meshes: &Assets<Mesh>| {
            let t = &trees.all[k];
            let Some(VertexAttributeValues::Float32x3(p)) = meshes.get(&trees.groves[t.grove].mesh).unwrap().attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
            p[t.corners.start as usize..t.corners.end as usize].iter().map(|p| Vec3::from_array(*p).distance(t.base)).fold(0.0, f32::max)
        };
        assert!(drawn(&trees, &meshes) == 0.0);
        // And back as it was.
        assert!(trees.regrow(k, &mut world).is_some() && trees.regrow(k, &mut world).is_none());
        trees.redraw(&mut meshes);
        assert!(drawn(&trees, &meshes) > 2.0 && trees.all[k].health == full && trees.standing() == w.trees.len());
        assert_eq!(world.ray(from, to).and_then(|h| h.tri).and_then(|t| trees.of(&world, t)), Some(k));
    }

    #[test]
    fn a_cactus_is_all_one_thing_and_breaks_up_as_a_tree_does() {
        use crate::procedural::{Biome, TerrainSettings};
        let stood = |biome: Biome| {
            let terrain = TerrainSettings { biome, trees: 1.0, ..TerrainSettings::default() };
            let mut w = procedural::generate(&ProcSettings { kind: Kind::Terrain, terrain, ..ProcSettings::default() }, 5).expect("a terrain");
            let groves = split(&mut w.meshes[Mat::Plain as usize], &w.trees);
            let mut app = World::new();
            let mut meshes = Assets::<Mesh>::default();
            let mut world = CollisionWorld::new(std::mem::take(&mut w.collision), w.cell);
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let trees = stand(&w.trees, groves, &mut world, &mut Commands::new(&mut queue, &app), &mut meshes, &Handle::default(), None);
            queue.apply(&mut app);
            trees
        };
        // A tree has a crown that's no part of its trunk: its bits are wood's. A cactus is all of a piece: green, its own.
        let trees = stood(Biome::Temperate);
        assert!(trees.all.len() > 20 && trees.all.iter().all(|t| t.flesh.is_none()));
        let cacti = stood(Biome::Desert);
        assert!(cacti.all.len() > 20);
        for t in &cacti.all {
            let [r, g, b] = t.flesh.expect("a cactus, all of a piece");
            assert!(g > r && g > b, "a cactus coloured {r} {g} {b}");
        }
        // Felled, it's thrown in several pieces, as a tree's trunk and crown are between them (not whole, as a trunk alone might be).
        let mut app = World::new();
        app.insert_resource(Assets::<Mesh>::default());
        app.insert_resource(Props::default());
        app.insert_resource(Gibs::new(64));
        app.insert_resource(cacti);
        let pieces = |app: &mut World, k: usize| {
            app.run_system_once(move |mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut props: ResMut<Props>, mut gibs: ResMut<Gibs>, trees: Res<Trees>| {
                let t = &trees.all[k];
                let mut f = Felling { commands: &mut commands, meshes: &mut meshes, props: &mut props, looks: None, gibs: &mut gibs, look: Handle::default() };
                throw(t, &trees.groves[t.grove].buf, &mut f);
            })
            .unwrap();
            let n = app.query::<&Debris>().iter(app).count();
            let all: Vec<Entity> = app.query_filtered::<Entity, With<Debris>>().iter(app).collect();
            for e in all {
                app.despawn(e);
            }
            n
        };
        use bevy::ecs::system::RunSystemOnce;
        for k in [0, 3, 11] {
            let n = pieces(&mut app, k);
            assert!((3..=PIECES.2).contains(&n), "cactus {k} in {n} pieces");
        }
    }
}
