//! Changing the world once it's made, from the spawn menu
//! ([`crate::spawn`]). Its "Building" page's pieces are put up as part of
//! the world (a block, a wall, a floor, a slope, stairs, a pillar, an arch,
//! a fence: [`crate::procedural::additions`]), where the crosshair points
//! and square to the view, and taken down again with "Erase". Its
//! "Terrain" page's tools reshape the world's own surfaces
//! ([`crate::procedural::reshape`]): "Raise", "Lower", "Flatten" and
//! "Smooth" work on what's under the brush for as long as right click is
//! held, and "Cut" takes a ball out of the world at a click.
//!
//! A change is a change for everything at once. What walks and what's
//! aimed go by the collision world, which has its triangles put in, moved
//! and taken out as they change; so does what's drawn just over the ground
//! for holes to be laid over ([`crate::effects::Decals`]: a city's roads).
//! What's drawn of the world is a mesh for
//! each thing it's made of (in parts by where they are, if that's not too
//! many parts: [`surfaces`]): what's reshaped is first taken out of them
//! into small ones, by squares, and only those are sent to be drawn again
//! as they change. The props and vehicles go by Rapier's meshes of the
//! world, one for each plot of it ([`physics::PLOT`]): those of the plots
//! anything changed in are made again as it changes, there and then. The
//! ways creatures find go up and down with the ground under a brush; a
//! piece put up across one isn't known to them (they walk into it, and
//! round it as they would anything).
//!
//! What it costs is by how much is under the tool: a brush leaves the
//! ground under it in triangles as fine as its lattice (several thousand
//! of them, with what they were cut from), and each touch goes over those
//! again (drawn and solid) and has their squares drawn again. A few
//! milliseconds a frame, however much ground has been reshaped before:
//! what's drawn of each square is that square's alone (a great flat thing
//! too, a terrain's base: [`take_out`]), and the simulation's plots are
//! made again as they change only where something's by that goes by them
//! ([`solidify`]: otherwise once the brush has moved on). And the first
//! touch of a square takes it out of the world's meshes, which has each
//! mesh it's taken from sent to be drawn again whole: nothing to notice
//! for a part of a mesh; a few hundredths of a second for a city's
//! ground, in the wide parts it's drawn in.
//!
//! A stroke done (the button let go), what it left lying flat in pieces is
//! put back together, drawn and solid ([`tidy`]): a floor raised is left
//! as the lattice's own triangles under the bump and a few round it,
//! whatever it was cut into on the way.
//!
//! A brush moves everything in its column together, so trees and walls
//! keep their shape as the ground under them moves; the pieces put up stay
//! as they were built, whatever's done to the ground about them, and so
//! do the buildings that are kept as rooms ([`crate::rooms`]: drawn and
//! solid on their own, and changed with tools of their own), with the
//! ways inside them: the ground can be raised into one, or dug out from
//! under it.
//! What stands on rising ground goes up with it (the props and vehicles
//! moved by as much as the ground under them, each frame: it rises faster
//! than they could be pushed out of it); whatever ends up under ground
//! that came up all at once (a pit taken back with something in it) is set
//! down on top of it. Glass by a cut breaks. Z takes back a piece put up
//! or taken down, and a stroke of a brush or a cut, as it does anything
//! spawned.
//!
//! Where down isn't the same way everywhere (a world of planetoids:
//! [`crate::procedural::pull`]), the brushes work in axes of their own,
//! upright where they touch the ground (the top of [`reshape`] says how):
//! Raise pushes the ground out along the up there, out of a ball, in from
//! the inside of a hollow one, and what stands on it goes with it that
//! way, and what's under it comes up through it that way; Flatten brings
//! the ground to the height over the planetoid that it had where its
//! stroke began (round a ball, as round as the ball is: level, to whoever
//! walks on it), and Smooth wears down bumps on the planetoid's shape, not
//! the shape itself. A piece is put up standing along the upright where
//! it's put, square to the view about it. Buildings of rooms aren't put up
//! there at all ([`crate::rooms`]).

pub(crate) mod bites;
pub(crate) mod hand;

use std::collections::{HashMap, HashSet};

use bevy::camera::primitives::Aabb;
use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::pbr::Lightmap;
use bevy::prelude::*;

use crate::input::Keys;
use crate::build::MeshBuf;
use crate::collision::{CollisionWorld, Form, Obb};
use crate::physics;
use crate::player::{HALF, MoveMode, Player, RADIUS};
use crate::possess::Possession;
use crate::procedural::Mat;
use crate::procedural::additions::{Addition, Plan};
use crate::procedural::kits::{bounds, place_of};
use crate::procedural::pull::{Field, Frame};
use crate::procedural::reshape::{self, Dab, Grid, TILE};
use crate::props::Props;
use crate::procedural::snap::{self, Place};
use crate::spawn::{Brush, REACH, SpawnPage, SpawnSettings, Spawnable, Spawned, Undo};
use crate::{CurrentWorld, GameState, Level, MazeAssets, MazeEntity, PlayerSettings};

use bites::{Built, Soft};
use hand::{Carried, Ghost, Kept, Of, Stand};

/// One of the world's meshes as it was made (all but its water), from
/// where to where across it reaches: what the terrain tools take the part
/// they reshape out of.
#[derive(Component)]
pub struct Surface {
    pub span: (Vec2, Vec2),
}

/// A mesh of the world's as it's drawn: in parts by where they are, each
/// to be drawn as a mesh of its own, with the [`Surface`] it is (see
/// [`reshape::tracts`]); in one, if it'd be more than [`PARTS`]. Taking a
/// square out of a mesh has all of that mesh sent to be drawn again: of a
/// part, that's nothing; of a whole terrain's ground, a fifth of a second
/// with nothing moving.
pub(crate) fn surfaces(buf: MeshBuf) -> impl Iterator<Item = (MeshBuf, Surface)> {
    reshape::tracts(buf, PARTS).into_iter().map(|(part, span)| (part, Surface { span }))
}

/// A mesh of the world's is drawn in no more parts than this.
const PARTS: usize = 160;

/// What the collision world's triangles cut from the world's own by a
/// brush are tagged (a piece's are tagged its number, from one up).
const SHAPED: u32 = 0;
/// No more strokes than this are kept to take back.
const STROKES: usize = 40;
/// A piece is squared up to turns of this (radians) and to a grid of this
/// (m), with [`SpawnSettings::snap`] on.
const TURN: f32 = std::f32::consts::FRAC_PI_4;
pub(crate) const GRID: f32 = 0.5;
/// A piece is dragged at least this far (m) across or away for that to
/// be how wide or how long it is.
const DRAGGED: f32 = 0.3;

/// A square's part of one of the world's meshes, taken out of it to be
/// reshaped: what it draws, the entity drawing it, from where to where it
/// reaches across, and whether it's changed since it was last sent to be
/// drawn. (Or, by [`reshape::REST`] and not a square, what's been taken
/// out of the mesh that's in no square yet: what's left of its big
/// triangles.)
struct Tile {
    buf: MeshBuf,
    entity: Entity,
    mesh: Handle<Mesh>,
    span: (Vec2, Vec2),
    dirty: bool,
}

/// A piece put up: its number, the entity it's drawn under (gone: the
/// piece is to go), how it was planned, which of the collision world's
/// triangles are its own (and how many of them, the first, it was put up
/// with), whether it had holes in it even then ([`hand::Kept`]), and the
/// meshes that draw it (with what each is made of).
pub(crate) struct Piece {
    id: u32,
    root: Entity,
    plan: Plan,
    tris: Vec<u32>,
    whole: usize,
    marred: bool,
    meshes: Vec<(Handle<Mesh>, Mat)>,
}

impl Piece {
    /// Whether anything's been taken out of it since it was built.
    fn marred(&self, world: &CollisionWorld) -> bool {
        self.marred || self.tris[..self.whole].iter().any(|i| world.removed(*i))
    }
}

/// A stroke of a brush (or a cut), and what it changed as it was before:
/// the drawn squares, the solid triangles (and which it put in), likewise
/// what's drawn over the ground ([`crate::effects::Decals`]), where the
/// ways' places were. For a brush that levels, the height it levels to
/// (off the level, the height over the nearest surface). And the stretch
/// across it changed anything in. Of a cut, which may go through what's
/// built, the meshes it changed that draw pieces, and which buildings it
/// went through. (With `keeps` off, it's not to be taken back, and what's
/// drawn isn't kept as it was, which is most of what a stroke costs.)
#[derive(Default)]
struct Stroke {
    id: u32,
    keeps: bool,
    meshes: HashMap<AssetId<Mesh>, (Handle<Mesh>, MeshBuf)>,
    built: Vec<usize>,
    level: f32,
    span: Option<(Vec2, Vec2)>,
    tiles: HashMap<(IVec2, Entity), MeshBuf>,
    solid: HashMap<u32, [Vec3; 3]>,
    added: Vec<u32>,
    decals: HashMap<u32, [Vec3; 3]>,
    decals_added: Vec<u32>,
    nodes: HashMap<u32, Vec3>,
    vias: HashMap<(u32, u32), Vec3>,
}

impl Stroke {
    fn idle(&self) -> bool {
        self.solid.is_empty() && self.added.is_empty() && self.tiles.is_empty() && self.decals.is_empty()
    }
}

/// One of the world's meshes' big triangles: which, and from where to
/// where across each reaches ([`reshape::big`]).
type Big = Vec<(u32, Vec2, Vec2)>;

/// What's been changed of the world, and how far each thing that goes by
/// it has caught up.
#[derive(Resource, Default)]
pub struct Edits {
    /// The reshaped part of what's drawn: by square, and by which of the
    /// world's meshes it was taken out of.
    tiles: HashMap<(IVec2, Entity), Tile>,
    /// The squares taken out of the world's meshes so far; and each mesh's
    /// triangles too big to go by the squares their corners are in (those
    /// still in it), once they've been looked for (the first time
    /// anything near it's reshaped).
    taken: HashSet<IVec2>,
    big: HashMap<Entity, Big>,
    /// The plots of the simulation's world ([`physics::PLOT`]) that what's
    /// solid has changed in since the simulation was last looked to
    /// ([`solidify`]); those still to be made again in it (with nothing
    /// by them that goes by them, they wait their turn); and the stretch
    /// across changed since then.
    plots: HashSet<IVec2>,
    waiting: HashSet<IVec2>,
    /// And those where what stands on its own there has changed (a
    /// building built again: `rooms`), to have those meshes made again.
    built: HashSet<IVec2>,
    touched: Option<(Vec2, Vec2)>,
    /// The stretch across where the ground has moved since the bodies on
    /// it were last looked at (those under it now, set down on it); the
    /// brushes' touches since then, for what's over them to go up with the
    /// ground; and whether the world's floors have their undersides back to
    /// back with them (a 2D maze's).
    risen: Option<(Vec2, Vec2)>,
    lifts: Vec<Dab>,
    two_faced: bool,
    /// The pieces put up, and how many there have ever been.
    pieces: Vec<Piece>,
    numbered: u32,
    /// What the "Move" tool has picked up, and how many times it's picked
    /// anything up.
    carried: Option<Carried>,
    lifted: u32,
    /// The stroke being made, those made (to take back), and how many
    /// there have ever been.
    stroke: Option<Stroke>,
    strokes: Vec<Stroke>,
    strokes_made: u32,
    /// How many times what's solid has been said to have changed, ever
    /// ([`Edits::changes`]).
    changes: u32,
    /// The solid triangles that bites have laid bare, what draws them by
    /// squares, and the squares where any have changed since they were
    /// last drawn (with those that are new there): [`bites`].
    raw: HashMap<u32, bites::Raw>,
    bowls: HashMap<IVec2, bites::Bowl>,
    bared: HashMap<IVec2, Vec<u32>>,
    /// Triangles put in that are part of a building (which, and which
    /// triangles), for it to be told; and buildings to be built again.
    grown: Vec<(usize, std::ops::Range<u32>)>,
    pub(crate) rebuilds: Vec<usize>,
    /// How high the bottom of the world is, as it was made: what's bitten
    /// out of it stops short of that.
    bottom: Option<f32>,
}

impl Edits {
    /// A brush is at work on the world.
    pub fn brushing(&self) -> bool {
        self.stroke.as_ref().is_some_and(|s| !s.idle())
    }

    /// How many pieces are up, squares are drawn on their own, plots of
    /// the simulation's world are waiting to be made again, and strokes are
    /// kept.
    pub fn census(&self) -> (usize, usize, usize, usize) {
        (self.pieces.len(), self.tiles.len(), self.plots.union(&self.waiting).count() + self.built.len(), self.strokes.len())
    }

    /// [`Edits::unsettle`], of triangles of what stands on its own in the
    /// simulation (a building's: [`physics::APART`]); and
    /// [`Edits::stretch`], likewise.
    pub(crate) fn unsettle_built<'a>(&mut self, tris: impl IntoIterator<Item = &'a [Vec3; 3]>) {
        self.changes = self.changes.wrapping_add(1);
        self.built.extend(tris.into_iter().map(physics::plot_of));
    }

    pub(crate) fn stretch_built(&mut self, lo: Vec2, hi: Vec2) {
        self.changes = self.changes.wrapping_add(1);
        (self.touched, self.risen) = (wider(self.touched, (lo, hi)), wider(self.risen, (lo, hi)));
        self.built.extend(physics::plots_over(lo, hi));
    }

    /// [`Edits::unsettle`] or [`Edits::unsettle_built`], as triangles tagged
    /// `tag` are part of the simulation's world or stand on their own in it.
    fn unsettle_of<'a>(&mut self, tag: u32, tris: impl IntoIterator<Item = &'a [Vec3; 3]>) {
        if tag >= physics::APART { self.unsettle_built(tris) } else { self.unsettle(tris) }
    }

    /// The solid triangles `tris` have changed (they're new, or about to
    /// go or be moved, or just have been): the simulation's to have the
    /// plots they're part of made again.
    pub(crate) fn unsettle<'a>(&mut self, tris: impl IntoIterator<Item = &'a [Vec3; 3]>) {
        self.changes = self.changes.wrapping_add(1);
        // (One after another they're mostly in the same plot.)
        let mut last = None;
        for t in tris {
            let plot = physics::plot_of(t);
            if last != Some(plot) {
                self.plots.insert(plot);
                last = Some(plot);
            }
        }
    }

    /// What's solid has changed over the stretch from `lo` to `hi` across:
    /// the simulation's to have its plots there made again (whatever in
    /// them didn't change itself may be next to something that did, which
    /// its plot's mesh has a lip of: [`physics::Physics::remake_plot`]).
    pub(crate) fn stretch(&mut self, lo: Vec2, hi: Vec2) {
        self.changes = self.changes.wrapping_add(1);
        (self.touched, self.risen) = (wider(self.touched, (lo, hi)), wider(self.risen, (lo, hi)));
        self.plots.extend(physics::plots_over(lo, hi));
    }

    /// What stands on its own ([`physics::APART`]: a tree) has changed over
    /// the stretch from `lo` to `hi` across: the simulation's to have those
    /// of its plots there made again.
    pub(crate) fn stood(&mut self, lo: Vec2, hi: Vec2) {
        self.changes = self.changes.wrapping_add(1);
        self.touched = wider(self.touched, (lo, hi));
        self.built.extend(physics::plots_over(lo, hi));
    }

    /// A count that's different whenever what's solid has changed since it
    /// was last asked for (by the brushes, pieces put up or taken down, a
    /// building built again): for whoever keeps something worked out from
    /// the world as it stood (the ways through warps: `enemies`).
    pub(crate) fn changes(&self) -> u32 {
        self.changes
    }

    /// The piece the collision world's triangle `tri` is part of.
    fn piece_of(&self, world: &CollisionWorld, tri: u32) -> Option<&Piece> {
        let id = world.tag(tri).filter(|t| *t != SHAPED)?;
        self.pieces.iter().find(|p| p.id == id)
    }

    /// Piece number `k` of those up is no longer part of the world: its
    /// triangles out of the collision world, and the simulation's to drop
    /// it.
    fn take_down(&mut self, k: usize, world: &mut CollisionWorld) -> Piece {
        let piece = self.pieces.remove(k);
        for &i in &piece.tris {
            if world.removed(i) {
                continue;
            }
            self.unsettle([&world.tri(i)]);
            self.stirred(i);
            world.remove_triangle(i);
        }
        let (half, middle) = (piece.plan.half().length(), piece.plan.middle());
        self.stretch(middle.xz() - Vec2::splat(half), middle.xz() + Vec2::splat(half));
        piece
    }
}

/// The world's meshes as they were made, for the terrain tools.
pub(crate) type Surfaces<'w, 's> =
    Query<'w, 's, (Entity, &'static Mesh3d, (Option<&'static MeshMaterial3d<StandardMaterial>>, Option<&'static MeshMaterial3d<crate::edged::EdgedLook>>), Option<&'static Lightmap>, &'static Surface)>;

/// What the tools draw with; and what's drawn just over the ground, as
/// holes find it ([`crate::effects::Decals`]), reshaped with it.
struct Draw<'a, 'w, 's, 'qw, 'qs> {
    commands: &'a mut Commands<'w, 's>,
    meshes: &'a mut Assets<Mesh>,
    surfaces: &'a Surfaces<'qw, 'qs>,
    decals: &'a mut CollisionWorld,
}

/// Where a piece of the world would go, put up now as the options say:
/// against what the crosshair's on (standing on a floor, off a wall by its
/// own depth, in mid-air if nothing's in reach), square to the view and
/// turned from that as far as it's been turned; and why it can't go there,
/// if it can't (the player, or something that moves, is in the way). Dragged
/// (`from`: the sight when the button went down), it goes from what the
/// crosshair was on then, square to the view then, to where the sight
/// now meets the level through there: as wide as it's been dragged across
/// and, if it has a length, as long as it's been dragged away. (A wall, a
/// fence or an arch: from there to there, whichever way that is.) With the
/// magnet on it's turned square to a piece that's by it, and drawn to it
/// and to those round it ([`snap::fit`]). Seen
/// through warps, it goes where it's seen, on the far side, square to the
/// view there; dragged, only as far as the sight goes on through the same
/// warps (dragged out through others, or out of them: it can't be).
pub(crate) fn planned(kind: Addition, s: &SpawnSettings, from: Option<(Vec3, Vec3)>, edits: &Edits, world: &mut CollisionWorld, player: &Player) -> Result<(Plan, Option<&'static str>), &'static str> {
    let aimed = crate::spawn::aim_through(world, from.unwrap_or(player.sight()));
    let (point, normal, map) = (aimed.point, aimed.normal, aimed.map);
    // (Upright where it's put: off the level, along the field's up there,
    // and square to the view about that; on the grid of a frame standing
    // there.)
    let frame = world.pull.frame(point);
    let level = frame.level();
    let up = if level { Vec3::Y } else { frame.up() };
    let flat = |v: Vec3| if level { v } else { frame.local(v) };
    // How far it's been dragged, over the level through there (the sight
    // as it goes on beyond the warps the point's seen through).
    let drawn = from.and_then(|_| {
        let (eye, dir) = player.sight();
        let (eye, dir) = if map.is_same() { (eye, dir) } else { (map.point(eye), map.dir(dir)) };
        let reach = if level { (point.y - eye.y) / dir.y } else { frame.rise(point - eye) / frame.rise(dir) };
        (reach.is_finite() && reach > 0.0 && reach < 4.0 * crate::spawn::REACH).then(|| (reach, eye + dir * reach - point))
    });
    if let Some((reach, _)) = drawn
        && !world.warps.is_empty()
    {
        let (eye, dir) = player.sight();
        if world.warps.legs(eye, eye + dir * reach).last().map != map {
            return Err("Can't drag through a warp");
        }
    }
    let drawn = drawn.map(|(_, off)| off);
    // (A wall, a fence or an arch runs from where it began to where it's
    // dragged to, whichever way that is.)
    let run = drawn.map(flat).filter(|off| kind.runs() && off.xz().length() >= DRAGGED);
    let facing = if map.is_same() { player.frame.facing(player.yaw) } else { map.dir(player.frame.facing(player.yaw)) };
    let turned = match (run, from) {
        (Some(off), _) => (-off.z).atan2(off.x),
        (None, Some(_)) if level => (-aimed.way.x).atan2(-aimed.way.z) + s.turn,
        (None, Some(_)) => frame.yaw(aimed.way) + s.turn,
        (None, None) if level && player.frame.level() && map.is_same() => player.yaw + s.turn,
        (None, None) => frame.yaw(facing) + s.turn,
    };
    let yaw = if s.snap { (turned / TURN).round() * TURN } else { turned };
    let mut plan = Plan { kind, mat: s.mat, size: s.span, thick: s.thick, base: Vec3::ZERO, yaw, tilt: frame.0 };
    // (Square to what's by where it's put; a wall being dragged out, only if
    // that's all but the way it's dragged.)
    let near = if s.magnet && !edits.pieces.is_empty() {
        let long = drawn.map_or(0.0, Vec3::length);
        edits.near(&Place { middle: point, rot: plan.rot(), half: plan.half().max(Vec3::splat(long)) })
    } else {
        Vec::new()
    };
    let square = hand::square(&Place { middle: point, rot: plan.rot(), half: plan.half() }, point, &near, if run.is_some() { ALONG } else { SQUARE });
    if let Some(rot) = square {
        (plan.tilt, plan.yaw) = hand::pose(rot, level);
    }
    // Across, and away: as far as it's dragged; its middle, for that. (On
    // the grid, if it's to be: across, in the frame's own axes.)
    let lay = |grid: bool| {
        let step = |v: f32| if grid { (v / GRID).round() * GRID } else { v };
        let (across, away) = (plan.rot() * Vec3::X, plan.rot() * Vec3::NEG_Z);
        let far = |way: Vec3| drawn.map(|off| off.dot(way)).filter(|d| d.abs() >= DRAGGED).map(|d| step(d).abs().max(0.25).copysign(d));
        let (wide, long) = (far(across), far(away).filter(|_| kind.has_length()));
        let mut plan = plan;
        (plan.size.x, plan.size.z) = (wide.map_or(plan.size.x, f32::abs), long.map_or(plan.size.z, f32::abs));
        let (half, rot) = (plan.half(), plan.rot());
        let reach: f32 = (0..3).map(|i| half[i] * (rot * Vec3::AXES[i]).dot(normal).abs()).sum();
        let mut middle = point + normal * reach + up * s.lift;
        let squared = |p: Vec3, high: Vec3| {
            let (l, h) = (flat(p), flat(high));
            let on = Vec3::new(step(l.x), h.y, step(l.z));
            if level { on } else { frame.out(on) }
        };
        if wide.is_some() || long.is_some() {
            // (A corner of it where it began, on the grid; what of it wasn't
            // dragged, about there.)
            let corner = squared(point, middle);
            middle = corner + across * (wide.unwrap_or(0.0) * 0.5) + away * (long.unwrap_or(0.0) * 0.5);
        } else if grid {
            middle = squared(middle, middle);
        }
        (plan, middle, (wide.is_some(), long.is_some()))
    };
    let (mut plan, mut middle, stretched) = lay(s.snap && square.is_none());
    if square.is_some() {
        let held = Place { middle, rot: plan.rot(), half: plan.half() };
        match snap::fit(&held, stretched, &near, s.snap.then_some(GRID)) {
            Some(place) => {
                middle = place.middle;
                if stretched.0 {
                    plan.size.x = place.half.x * 2.0;
                }
                if stretched.1 {
                    plan.size.z = place.half.z * 2.0;
                }
            }
            None if s.snap => (plan, middle, _) = lay(true),
            None => {}
        }
    }
    plan.base = middle - up * plan.half().y;
    let why = hand::blocked(&Place { middle, rot: plan.rot(), half: plan.half() }, world, player);
    Ok((plan, why))
}

/// What's put up is turned no further than this (radians) to be square to
/// what's by it; one dragged out along the way it's dragged, than this.
const SQUARE: f32 = 0.7;
const ALONG: f32 = 0.21;

/// A piece put up as planned: part of the collision world, solid to the
/// simulation, and drawn (a mesh for each thing it's made of, under one
/// entity at its middle that's counted as spawned: when that goes, so does
/// the piece).
pub(crate) fn put_up(edits: &mut Edits, plan: Plan, world: &mut CollisionWorld, assets: &MazeAssets, commands: &mut Commands, meshes: &mut Assets<Mesh>) -> Entity {
    put_back(edits, &Kept::of(plan), world, assets, commands, meshes)
}

/// [`put_up`], of a piece as it's been kept: with the holes there were in
/// it, if there were any.
fn put_back(edits: &mut Edits, kept: &Kept, world: &mut CollisionWorld, assets: &MazeAssets, commands: &mut Commands, meshes: &mut Assets<Mesh>) -> Entity {
    let plan = kept.plan;
    let (drawn, solid, bare) = kept.build();
    edits.numbered += 1;
    let id = edits.numbered;
    let first = world.add_triangles(&solid, id);
    let tris: Vec<u32> = (first..first + solid.len() as u32).collect();
    for ((i, tri), color) in tris.iter().zip(&solid).zip(bare) {
        if let Some(color) = color {
            edits.lay_bare(*i, tri, color);
        }
    }
    edits.unsettle(&solid);
    // (Its meshes are made where it stands in the world.)
    let parts: Vec<(Handle<Mesh>, Mat)> = drawn.into_iter().filter(|(_, buf)| !buf.indices.is_empty()).map(|(mat, buf)| (meshes.add(crate::models::into_mesh(buf)), mat)).collect();
    let root = stand_up(edits, &plan, &parts, assets, commands);
    edits.pieces.push(Piece { id, root, plan, whole: tris.len(), marred: kept.is_marred(), tris, meshes: parts });
    root
}

/// What draws a piece, and the stretch it stands on looked to again.
fn stand_up(edits: &mut Edits, plan: &Plan, parts: &[(Handle<Mesh>, Mat)], assets: &MazeAssets, commands: &mut Commands) -> Entity {
    let (half, middle) = (plan.half().length(), plan.middle());
    edits.stretch(middle.xz() - Vec2::splat(half), middle.xz() + Vec2::splat(half));
    let root = commands.spawn((MazeEntity, Spawned(Spawnable::Addition(plan.kind)), Transform::from_translation(middle), Visibility::default())).id();
    for (mesh, mat) in parts {
        let look = (Mesh3d(mesh.clone()), MeshMaterial3d(assets.procedural[*mat as usize].clone()));
        commands.spawn((crate::overlay::LevelMesh, look, Transform::from_translation(-middle), ChildOf(root)));
    }
    root
}

/// Where the crosshair is on the world itself (not on what moves about in
/// it): the point, and which of its triangles. (Seen through warps, where
/// it really is.)
fn pointed(world: &mut CollisionWorld, player: &Player) -> Option<(Vec3, u32)> {
    pointed_through(world, player).map(|(point, tri, _)| (point, tri))
}

/// [`pointed`], and from the eye's space to the point's.
fn pointed_through(world: &mut CollisionWorld, player: &Player) -> Option<(Vec3, u32, crate::procedural::warp::Map)> {
    for s in crate::spawn::stretches(world, player.sight(), REACH) {
        if let Some((t, _, tri)) = world.raycast_static_tri(s.from, s.to) {
            return Some((s.from + s.way * (s.long * t), tri, s.map));
        }
    }
    None
}

/// Where a brush is at work: where the crosshair is on the world; but for
/// one that raises or lowers, once its stroke's begun (at the height
/// `level`), where the crosshair is on the level the stroke began at. (On
/// the ground itself, the brush would creep towards the eye as a hill grew
/// under it, and away as a pit sank.) Off the level, a stroke's level is
/// how high it began over the nearest surface ([`level_of`]): where the
/// crosshair's that high, round a ball as round as it is. (With the
/// crosshair on ground seen through a warp: on the ground there, its level
/// not kept to; nor is it ever at a level seen through one.)
fn brushed(brush: Brush, level: Option<f32>, world: &mut CollisionWorld, player: &Player) -> Option<Vec3> {
    let aimed = pointed_through(world, player);
    let on_ground = aimed.map(|(point, ..)| point);
    let Some(level) = level.filter(|_| matches!(brush, Brush::Raise | Brush::Lower)) else { return on_ground };
    if aimed.is_some_and(|(.., map)| !map.is_same()) {
        return on_ground;
    }
    let (eye, dir) = player.sight();
    let at = if !world.pull.level() {
        on_height(&world.pull, eye, dir, level)?
    } else {
        let t = (level - eye.y) / dir.y;
        if dir.y.abs() < 1e-4 || !(0.0..=REACH).contains(&t) {
            return None;
        }
        eye + dir * t
    };
    world.warps.stop(eye, at).is_none().then_some(at)
}

/// The height a stroke at `p` is at work about: its y; off the level, how
/// high it is over the nearest surface (what the ground's brought to, a
/// stroke of Flatten).
fn level_of(field: &Field, p: Vec3) -> f32 {
    if field.level() { p.y } else { field.height(p) }
}

/// The first point along the sight from `eye` along `dir`, within reach,
/// that `field` has `height` over the nearest surface: where it goes from
/// over that to under it, or from under to over.
fn on_height(field: &Field, eye: Vec3, dir: Vec3, height: f32) -> Option<Vec3> {
    const STEP: f32 = 0.5;
    let off = |t: f32| field.height(eye + dir * t) - height;
    let (mut lo, mut was) = (0.0, off(0.0));
    for k in 1..=(REACH / STEP) as i32 {
        let t = k as f32 * STEP;
        let now = off(t);
        if now.signum() != was.signum() {
            let mut hi = t;
            for _ in 0..12 {
                let mid = (lo + hi) * 0.5;
                if off(mid).signum() == was.signum() { lo = mid } else { hi = mid }
            }
            return Some(eye + dir * ((lo + hi) * 0.5));
        }
        (lo, was) = (t, now);
    }
    None
}

/// A stretch across (none yet, or from somewhere to somewhere), reaching
/// over `more` as well.
fn wider(was: Option<(Vec2, Vec2)>, more: (Vec2, Vec2)) -> Option<(Vec2, Vec2)> {
    Some(was.map_or(more, |(lo, hi)| (lo.min(more.0), hi.max(more.1))))
}

/// A stretch across, from `lo` to `hi`, reaches into another.
fn meet(a: (Vec2, Vec2), b: (Vec2, Vec2)) -> bool {
    a.0.cmple(b.1).all() && a.1.cmpge(b.0).all()
}

/// One of the world's meshes as it's kept to be drawn: where its corners
/// are, and the rest of what [`reshape::take`] takes.
fn source(mesh: &Mesh) -> Option<reshape::Source<'_>> {
    let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?;
    let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else { return None };
    let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else { return None };
    let uv1 = match mesh.attribute(Mesh::ATTRIBUTE_UV_1) {
        Some(VertexAttributeValues::Float32x2(uv1)) => Some(uv1.as_slice()),
        _ => None,
    };
    Some(reshape::Source { positions, normals, uvs, colors, uv1 })
}

/// What's drawn of the world over the stretch `over` (across) taken out of
/// the world's meshes into squares of its own, if it hasn't been: every
/// triangle with a corner in a square the stretch (and a square's width
/// about it) reaches. The triangles too big for a square that reach
/// there are taken out too, and cut along the squares' lines there: what
/// of them is then in one of the squares goes with it, and the rest is
/// kept apart ([`reshape::REST`]) for when the squares it reaches into
/// are taken. (A square with all that's ever been cut of some great flat
/// thing in it, a terrain's base, would have every touch anywhere go over
/// all of that, and send it to be drawn again.)
fn take_out(edits: &mut Edits, draw: &mut Draw, over: (Vec2, Vec2)) {
    let middle = (over.0 + over.1) * 0.5;
    let new: HashSet<IVec2> = reshape::blocks_about(middle, (over.1 - over.0).max_element() * 0.5 + TILE).filter(|t| !edits.taken.contains(t)).collect();
    let Some(fresh) = new.iter().fold(None, |span, tile| wider(span, (tile.as_vec2() * TILE, (*tile + IVec2::ONE).as_vec2() * TILE))) else { return };
    for (entity, mesh, _, _, surface) in draw.surfaces.iter() {
        // (Only the meshes that reach there are looked through; and one's
        // only changed if something's taken, as changing it sends all of
        // it to be drawn again: about a microsecond for each of its
        // corners, with nothing moving meanwhile.)
        if !meet(surface.span, fresh) {
            continue;
        }
        let picked = {
            let Some(mesh) = draw.meshes.get(&mesh.0) else { continue };
            let (Some(positions), Some(Indices::U32(indices))) = (mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()), mesh.indices()) else { continue };
            let wide = edits.big.entry(entity).or_insert_with(|| reshape::big(positions, indices));
            let big: HashSet<u32> = wide.iter().filter(|(_, lo, hi)| meet((*lo, *hi), fresh)).map(|(k, ..)| *k).collect();
            let mut picked = reshape::pick(positions, indices, fresh, &|tile| new.contains(&tile));
            picked.retain(|(k, _)| !big.contains(k));
            picked.extend(big.into_iter().map(|k| (k, reshape::REST)));
            picked.sort_unstable_by_key(|(k, _)| *k);
            picked
        };
        if picked.is_empty() {
            continue;
        }
        let Some(mut whole) = draw.meshes.get_mut(&mesh.0) else { continue };
        let Some(Indices::U32(mut indices)) = whole.remove_indices() else { continue };
        let taken = source(&whole).map(|from| reshape::take(&from, &mut indices, &picked)).unwrap_or_default();
        whole.insert_indices(Indices::U32(indices));
        drop(whole);
        if let Some(wide) = edits.big.get_mut(&entity) {
            let gone: HashSet<u32> = picked.iter().map(|(k, _)| *k).collect();
            wide.retain(|(k, ..)| !gone.contains(k));
        }
        for (tile, buf) in taken {
            put(edits, draw, (tile, entity), buf);
        }
    }
    // What's kept apart of the big ones, where it reaches over the new
    // squares: cut along their lines, and what's then in a square (one
    // taken now or before), put with it.
    let mut apart: Vec<Entity> = edits.tiles.iter().filter(|(key, tile)| key.0 == reshape::REST && meet(tile.span, fresh)).map(|(key, _)| key.1).collect();
    apart.sort_unstable();
    for entity in apart {
        let Some(rest) = edits.tiles.get_mut(&(reshape::REST, entity)) else { continue };
        let cut = reshape::dice_by_squares(&mut rest.buf, fresh);
        let sorted = reshape::sort_out(&mut rest.buf, &|tile| new.contains(&tile) || edits.taken.contains(&tile));
        rest.dirty |= cut || !sorted.is_empty();
        for (tile, buf) in sorted {
            put(edits, draw, (tile, entity), buf);
        }
    }
    edits.taken.extend(new);
}

/// `buf`, taken out of the world's mesh that `of` draws, put with what's
/// drawn of that mesh in the square `tile` (drawn as the mesh is: the
/// first of it there, in a mesh of its own).
fn put(edits: &mut Edits, draw: &mut Draw, (tile, of): (IVec2, Entity), buf: MeshBuf) {
    if let Some(there) = edits.tiles.get_mut(&(tile, of)) {
        reshape::append(&mut there.buf, buf);
        there.dirty = true;
        return;
    }
    let Ok((_, _, (plain, edged), lightmap, _)) = draw.surfaces.get(of) else { return };
    let Some(look) = crate::edged::Look::of(plain, edged) else { return };
    let handle = draw.meshes.add(crate::models::into_mesh(buf.clone()));
    let mut drawn = draw.commands.spawn((MazeEntity, crate::overlay::LevelMesh, Mesh3d(handle.clone()), Transform::default()));
    look.put_on(&mut drawn);
    if let Some(l) = lightmap.filter(|_| buf.lightmapped()) {
        drawn.insert(Lightmap { image: l.image.clone(), uv_rect: l.uv_rect, bicubic_sampling: l.bicubic_sampling });
    }
    let span = reshape::across(&buf).unwrap_or((Vec2::ZERO, Vec2::ZERO));
    edits.tiles.insert((tile, of), Tile { buf, entity: drawn.id(), mesh: handle, span, dirty: false });
}

/// The squares changed sent to be drawn as they are now.
fn redraw(edits: &mut Edits, draw: &mut Draw) {
    for tile in edits.tiles.values_mut().filter(|t| t.dirty) {
        tile.dirty = false;
        tile.span = reshape::across(&tile.buf).unwrap_or(tile.span);
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in &tile.buf.positions {
            (lo, hi) = (lo.min(Vec3::from_array(*p)), hi.max(Vec3::from_array(*p)));
        }
        if let Some(mut mesh) = draw.meshes.get_mut(&tile.mesh) {
            *mesh = crate::models::into_mesh(tile.buf.clone());
        }
        if lo.x <= hi.x {
            draw.commands.entity(tile.entity).insert(Aabb::from_min_max(lo, hi));
        }
    }
}

/// The world's own solid triangles about the box from `lo` to `hi` that a
/// tool may change: not a moving floor's, nor a pane of glass's, nor a
/// piece's, nor one taken out.
fn solid_about(world: &mut CollisionWorld, lo: Vec3, hi: Vec3) -> Vec<u32> {
    let mut near = Vec::new();
    world.query(lo, hi, &mut near);
    near.retain(|&i| {
        let own = !world.of_floor(i) && world.pane_of(i).is_none() && !world.removed(i) && world.tag(i).is_none_or(|t| t == SHAPED);
        let t = world.tri(i);
        own && t[0].max(t[1]).max(t[2]).cmpge(lo).all() && t[0].min(t[1]).min(t[2]).cmple(hi).all()
    });
    near
}

/// Solid triangle `i` is `parts` from now on (none: it's gone), for
/// `stroke` to take back.
fn resolid(edits: &mut Edits, stroke: &mut Stroke, world: &mut CollisionWorld, i: u32, parts: &[[Vec3; 3]]) {
    let (was, tag) = (world.tri(i), world.tag(i).unwrap_or(SHAPED));
    stroke.solid.entry(i).or_insert(was);
    edits.unsettle_of(tag, [&was]);
    edits.unsettle_of(tag, parts);
    edits.stirred(i);
    match parts.split_first() {
        None => world.remove_triangle(i),
        Some((first, rest)) => {
            world.set_triangle(i, *first);
            if !rest.is_empty() {
                let from = world.add_triangles(rest, tag);
                let new = from..from + rest.len() as u32;
                stroke.added.extend(new.clone());
                // (What's cut from a bare one is as bare.)
                if let Some(raw) = edits.raw.get(&i).copied() {
                    new.clone().zip(rest).for_each(|(i, t)| edits.lay_bare(i, t, raw.color));
                }
                edits.belong(tag, new);
            }
        }
    }
}

/// As [`resolid`], for triangle `i` of what's drawn over the ground
/// (`decals`).
fn redecal(stroke: &mut Stroke, decals: &mut CollisionWorld, i: u32, parts: &[[Vec3; 3]]) {
    stroke.decals.entry(i).or_insert(decals.tri(i));
    match parts.split_first() {
        None => decals.remove_triangle(i),
        Some((first, rest)) => {
            decals.set_triangle(i, *first);
            if !rest.is_empty() {
                let from = decals.add_triangles(rest, SHAPED);
                stroke.decals_added.extend(from..from + rest.len() as u32);
            }
        }
    }
}

/// Where a point across is, to the millimetre: for looking up what's known
/// of the ground there.
fn spot(p: Vec2) -> [i32; 2] {
    [(p.x * 1000.0).round() as i32, (p.y * 1000.0).round() as i32]
}

/// One touch of a brush, at work about the height `level`: what's under
/// it cut along the brush's lattice and moved, in what's drawn and what's
/// solid alike; the ways through it moved with the ground. Whether
/// anything moved.
fn dab(edits: &mut Edits, stroke: &mut Stroke, dab: &Dab, level: f32, world: &mut CollisionWorld, current: &mut CurrentWorld, draw: &mut Draw) -> bool {
    // (Off the level, as far across as its column reaches.)
    let over = if dab.bent() { dab.span() } else { (dab.centre - Vec2::splat(dab.radius), dab.centre + Vec2::splat(dab.radius)) };
    take_out(edits, draw, over);
    // First everything's cut, as it lies: what's drawn, then what's solid.
    // (What a touch before this one cut is left as it is, and quickly:
    // there's no more to it than looking.)
    let mut drawn = Vec::new();
    for (key, tile) in edits.tiles.iter_mut().filter(|(key, t)| key.0 != reshape::REST && meet(t.span, over)) {
        let was = (!stroke.tiles.contains_key(key)).then(|| tile.buf.clone());
        let cut = reshape::refine(&mut tile.buf, dab) | reshape::dice_mesh(&mut tile.buf, dab);
        drawn.push((*key, was, cut));
    }
    let (lo, hi) = dab.reach();
    // (Each solid triangle's pieces, one after another in one list; and
    // the same of what's drawn over the ground.)
    let mut coarse = Vec::new();
    let mut cut_up = |world: &mut CollisionWorld, pieces: &mut Vec<[Vec3; 3]>| {
        let mut each: Vec<(u32, std::ops::Range<usize>)> = Vec::new();
        for i in solid_about(world, lo, hi) {
            let first = pieces.len();
            coarse.clear();
            reshape::split(world.tri(i), dab, &mut coarse);
            for t in &coarse {
                reshape::dice(*t, dab, pieces);
            }
            each.push((i, first..pieces.len()));
        }
        each
    };
    let (mut pieces, mut laid_pieces) = (Vec::new(), Vec::new());
    let solid = cut_up(world, &mut pieces);
    let laid = cut_up(draw.decals, &mut laid_pieces);
    // A brush that goes by the ground finds where it is under every
    // corner it may move (before anything has): the same for corners one
    // over another, so they move together; but where the ground steps
    // (a wall's top and its foot, one over the other), each of them by
    // how high it is itself, so the step closes up.
    // (Across, and up, in the brush's own axes: off the level, its up the
    // field's where it is.)
    let (axes, up) = (dab.axes(), dab.up());
    let upward = |v: Vec3| if dab.bent() { v.dot(up) } else { v.y };
    let mut heights: HashMap<[i32; 2], Option<Standing>> = HashMap::new();
    if dab.levels() {
        let reach = dab.radius * dab.radius;
        let tiles = &edits.tiles;
        // (How high the corners of what faces up are at each place:
        // those are ground themselves. And whether a wall's face has a
        // corner there, one that faces neither up nor down: the ground
        // may step there.)
        let facing = |n: f32| if n > FACING { 1 } else if n < -FACING { -1 } else { 0 };
        let drawn = drawn.iter().flat_map(|(key, ..)| tiles[key].buf.positions.iter().zip(&tiles[key].buf.normals).map(|(p, n)| (Vec3::from_array(*p), facing(upward(Vec3::from_array(*n))))));
        let faces = |t: [Vec3; 3]| facing(upward((t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero()));
        let solid = solid.iter().flat_map(|(i, parts)| pieces[parts.clone()].iter().flatten().map(|p| (*p, faces(world.tri(*i)))));
        let laid = laid.iter().flat_map(|(i, parts)| laid_pieces[parts.clone()].iter().flatten().map(|p| (*p, faces(draw.decals.tri(*i)))));
        let mut spots: HashMap<[i32; 2], (Vec2, Vec<f32>, bool)> = HashMap::new();
        // (Off the level, only what's in its column: not the far side of a
        // ball, under the brush's middle across as it is.)
        for (p, faces) in drawn.chain(solid).chain(laid).filter(|(p, _)| dab.across(*p).distance_squared(dab.centre) < reach && dab.reaches(*p)) {
            let (across, high) = (dab.across(p), dab.height(p));
            let at = spots.entry(spot(across)).or_insert((across, Vec::new(), false));
            if faces > 0 && !at.1.contains(&high) {
                at.1.push(high);
            }
            at.2 |= faces == 0;
        }
        for (key, (p, facing_up, walled)) in spots {
            heights.insert(key, standing(world, axes, p, dab.ground_about(p).unwrap_or(level), dab.radius, facing_up, walled));
        }
    }
    // (What's solid, each corner as it stands; what's drawn, by what's
    // solid there, where it's on it.)
    let ground = |p: Vec3, on: bool| heights.get(&spot(dab.across(p))).copied().flatten().map(|ground| ground.under(dab.height(p), on));
    let by = |p: Vec3| dab.by(p, || ground(p, true));
    let by_solid = |p: Vec3| dab.by(p, || ground(p, false));
    // Then moved: what's drawn (and faced as it now slopes), and what's
    // solid.
    let (mut bufs, mut moved) = (Vec::new(), Vec::new());
    for (key, was, cut) in drawn {
        let Some(tile) = edits.tiles.get_mut(&key) else { continue };
        let lifted = reshape::lift_along(&mut tile.buf, up, by);
        if cut || !lifted.is_empty() {
            tile.dirty = true;
            if let Some(was) = was {
                stroke.tiles.insert(key, was);
            }
        }
        moved.push((key, lifted));
    }
    for (key, tile) in edits.tiles.iter_mut() {
        if let Some((_, lifted)) = moved.iter_mut().find(|(k, _)| k == key) {
            bufs.push((&mut tile.buf, std::mem::take(lifted)));
        }
    }
    let (mut bufs, lifted): (Vec<&mut MeshBuf>, Vec<Vec<u32>>) = bufs.into_iter().unzip();
    reshape::reface(&mut bufs, &lifted);
    redraw(edits, draw);
    let (mut any, mut reach) = (false, (Vec3::MAX, Vec3::MIN));
    for (i, parts) in solid {
        let parts = &mut pieces[parts];
        let mut changed = parts.len() > 1;
        for t in parts.iter_mut() {
            changed |= reshape::lift_triangle_along(t, up, by_solid);
        }
        if changed {
            for p in parts.iter().flatten() {
                reach = (reach.0.min(*p), reach.1.max(*p));
            }
            resolid(edits, stroke, world, i, parts);
            any = true;
        }
    }
    for (i, parts) in laid {
        let parts = &mut laid_pieces[parts];
        let mut changed = parts.len() > 1;
        for t in parts.iter_mut() {
            changed |= reshape::lift_triangle_along(t, up, by);
        }
        if changed {
            redecal(stroke, draw.decals, i, parts);
        }
    }
    // (Out to the last of its lattice's points, a step past its rim at
    // most: what's between one that moves and one that doesn't moves.)
    let span = dab.span();
    if any {
        edits.stretch(span.0, span.1);
        stroke.span = wider(stroke.span, span);
        edits.lifts.push(dab.clone());
        rise(current, stroke, dab, reach);
    }
    any
}

/// The ways through a brush moved up and down with the ground under it
/// (off the level, along the brush's up), and the world's reach kept to
/// what's in it (from `reach.0` to `reach.1` at least: on the level, up
/// and down).
fn rise(current: &mut CurrentWorld, stroke: &mut Stroke, dab: &Dab, reach: (Vec3, Vec3)) {
    let Level::Procedural(w) = &mut current.level else { return };
    if dab.bent() {
        (w.min, w.max) = (w.min.min(reach.0), w.max.max(reach.1));
    } else {
        (w.min.y, w.max.y) = (w.min.y.min(reach.0.y), w.max.y.max(reach.1.y));
    }
    // (A floor that moves carries its own.)
    if w.floor.is_some() {
        return;
    }
    // (Of a city's hundred thousand, the few under the brush: the rest are
    // seen to be elsewhere at a glance.)
    let span = dab.span();
    let under = |p: &Vec3| p.x >= span.0.x && p.x <= span.1.x && p.z >= span.0.y && p.z <= span.1.y;
    // (Not those in buildings: a building stays where it stands.)
    let indoor = &w.nav.indoor;
    for (k, p) in w.nav.nodes.iter_mut().enumerate().filter(|(k, p)| under(p) && !indoor[*k]) {
        let by = dab.shift(*p);
        if by != Vec3::ZERO {
            stroke.nodes.entry(k as u32).or_insert(*p);
            *p += by;
        }
    }
    for (e, edge) in w.nav.edges.iter_mut().enumerate() {
        for (k, p) in edge.via.iter_mut().enumerate().filter(|(_, p)| under(p)) {
            let by = dab.shift(*p);
            if by != Vec3::ZERO {
                stroke.vias.entry((e as u32, k as u32)).or_insert(*p);
                *p += by;
            }
        }
    }
}

/// A stroke taken back: what it changed, as it was before.
fn unstroke(edits: &mut Edits, stroke: Stroke, world: &mut CollisionWorld, current: &mut CurrentWorld, draw: &mut Draw) {
    for (key, buf) in stroke.tiles {
        if let Some(tile) = edits.tiles.get_mut(&key) {
            (tile.buf, tile.dirty) = (buf, true);
        }
    }
    redraw(edits, draw);
    for (_, (handle, buf)) in stroke.meshes {
        if let Some(mut mesh) = draw.meshes.get_mut(&handle) {
            *mesh = crate::models::into_mesh(buf);
        }
    }
    // (Only what's still there of it to be put back: a piece it went
    // through may have been taken down, and a building's built again.)
    for (i, was) in stroke.solid {
        let tag = world.tag(i).unwrap_or(SHAPED);
        if !edits.stands(tag, i) {
            continue;
        }
        if !world.removed(i) {
            edits.unsettle_of(tag, [&world.tri(i)]);
        }
        edits.unsettle_of(tag, [&was]);
        edits.stirred(i);
        world.set_triangle(i, was);
    }
    for i in stroke.added {
        let tag = world.tag(i).unwrap_or(SHAPED);
        if !world.removed(i) && edits.stands(tag, i) {
            edits.unsettle_of(tag, [&world.tri(i)]);
            edits.stirred(i);
            world.remove_triangle(i);
        }
    }
    edits.rebuilds.extend(stroke.built);
    for (i, was) in stroke.decals {
        draw.decals.set_triangle(i, was);
    }
    for i in stroke.decals_added {
        if !draw.decals.removed(i) {
            draw.decals.remove_triangle(i);
        }
    }
    if let Level::Procedural(w) = &mut current.level {
        for (k, p) in stroke.nodes {
            w.nav.nodes[k as usize] = p;
        }
        for ((e, k), p) in stroke.vias {
            w.nav.edges[e as usize].via[k as usize] = p;
        }
    }
    if let Some((lo, hi)) = stroke.span {
        edits.stretch(lo, hi);
    }
}

/// How high the ground is over `p` (along `up`: what that is of a point,
/// on the level its y), if `p` is under it: the first of the world's
/// surfaces straight up from it is one seen from behind (the top of
/// whatever it's in), no further up than [`BURIED`]. Where floors have
/// their undersides back to back with them (`two_faced`: nothing's under
/// such a floor), an underside with nothing below `p` is the floor's.
fn buried(world: &mut CollisionWorld, p: Vec3, up: Vec3, two_faced: bool) -> Option<f32> {
    let (t, n) = world.raycast_static(p, p + up * BURIED)?;
    let under = along(n, up) > 0.2 || (two_faced && world.raycast_static(p, p - up * BURIED).is_none());
    under.then_some(along(p, up) + BURIED * t)
}

/// How much of `v` is along `up` (on the level, its y).
fn along(v: Vec3, up: Vec3) -> f32 {
    if up == Vec3::Y { v.y } else { v.dot(up) }
}

/// What's under ground that's come up over it is looked for no deeper
/// than this (m).
const BURIED: f32 = 80.0;

/// The point `y` up from `p` across a brush's `axes` (on the level, the
/// world's: `p`'s x and z, `y` its y).
fn column(axes: Frame, p: Vec2, y: f32) -> Vec3 {
    if axes.level() { Vec3::new(p.x, y, p.y) } else { axes.out(Vec3::new(p.x, y, p.y)) }
}

/// How high the ground a brush `radius` wide is at work on is at `p`
/// (across its `axes`, and up them), the brush about the height `level`:
/// of the world's surfaces that face up there (a floor, the land: not a
/// ceiling, nor the underside of anything), the nearest in height to the
/// brush's level, looking up and down from a little over it. None: there's
/// none, as far as the brush looks. (Looked for a hair off `p`, [`ASIDE`]:
/// `p` is as often as not a corner of the ground, and straight down onto
/// a corner, between the triangles that meet there, can find none of
/// them.)
fn ground_at(world: &mut CollisionWorld, axes: Frame, p: Vec2, level: f32, radius: f32) -> Option<f32> {
    ground_by(world, axes, p + ASIDE, level, radius)
}

/// As [`ground_at`], right at `p`.
fn ground_by(world: &mut CollisionWorld, axes: Frame, p: Vec2, level: f32, radius: f32) -> Option<f32> {
    let (reach, up) = (reach(radius), axes.up());
    let mut facing_up = |way: f32| {
        let (mut y, end) = (level + OVER, level + OVER + way * reach);
        // (Past whatever faces down on the way: a few of them, at most.)
        for _ in 0..6 {
            if (end - y) * way < 1e-3 {
                break;
            }
            let (t, n) = world.raycast_static(column(axes, p, y), column(axes, p, end))?;
            let hit = y + (end - y) * t;
            if along(n, up) > FACING {
                return Some(hit);
            }
            y = hit + way * 1e-3;
        }
        None
    };
    match (facing_up(-1.0), facing_up(1.0)) {
        (Some(below), Some(above)) => Some(if (level - below).abs() <= (above - level).abs() { below } else { above }),
        (below, above) => below.or(above),
    }
}

/// The ground's looked for from this far over a brush's level (m).
const OVER: f32 = 0.75;

/// How far up and down from its level a brush `radius` wide looks for
/// the ground, and for what stands on it (m): as far as its column
/// reaches up, off the level.
fn reach(radius: f32) -> f32 {
    reshape::above(radius)
}

/// A surface that faces up at least this much (of its length, the way it
/// faces) is ground to a brush: all but a wall's face, even a crag's.
const FACING: f32 = 0.05;

/// The ground's looked for this far off where it's asked after (m,
/// across): not along any line triangles are cut on.
const ASIDE: Vec2 = Vec2::new(0.0007, 0.0003);

/// What's this near over or under the ground (m) is one with it to a
/// brush: paving on the land under it, and they stay as far apart as
/// they are. More than this is a step in the ground.
const STEP: f32 = 0.01;

/// Whether the ground at the heights `a` and `b` at `p` (across) is all
/// one thing: nothing between them faces down, as the underside of an
/// upper floor does over a lower one. (A wall's top and the floor at its
/// foot are; so are the land and a rock on it.) Not counting what's
/// right over the lower of them ([`BACKED`]): a floor's own underside,
/// which a brush leaves over it here and there, where the two aren't cut
/// alike (and by a wall the underside goes on under it, with its top).
fn joined(world: &mut CollisionWorld, axes: Frame, p: Vec2, a: f32, b: f32) -> bool {
    let (low, high) = (a.min(b) + BACKED, a.max(b) - 1e-3);
    [ASIDE, -ASIDE].into_iter().all(|aside| {
        let (p, mut y) = (p + aside, low);
        for _ in 0..6 {
            if high - y < 1e-3 {
                break;
            }
            let Some((t, n)) = world.raycast_static(column(axes, p, y), column(axes, p, high)) else { break };
            if along(n, axes.up()) < -FACING {
                return false;
            }
            y += (high - y) * t + 1e-3;
        }
        true
    })
}

/// A floor's own underside is no further over it than this (m), however
/// a brush has left the two; another floor's underside is further up.
const BACKED: f32 = 1.0;

/// Where the ground a brush is at work on is at one place across: from
/// how high to how high. One height, on a floor or a hillside; where it
/// steps (at the edge of a wall, both its top and the floor at its foot),
/// from the lowest to the highest.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Standing {
    low: f32,
    high: f32,
    /// As [`ground_at`] found it, if it found any.
    found: Option<f32>,
}

impl Standing {
    /// How high the ground is here to what's at the height `y` there: the
    /// top of a step to what's at its top or over it, the foot of it to
    /// what's at its foot or under it, itself to what's between. (So the
    /// brush moves each by how far that is from where it wants the
    /// ground, and a step is brought together; what's over or under the
    /// ground, with it.) `on`: what's as good as on the ground found here
    /// ([`STEP`]) goes by that, just as that does, wherever its own
    /// corners are, and no nearer to it or further from it than it was:
    /// what's drawn, which is to stay where what's solid is, and paving
    /// drawn over the land. (Not what's solid itself: a corner of it that
    /// went by another thing's height would stop short of where the
    /// brush wants it when that got there, and what's drawn there, going
    /// by it, would never stop.)
    fn under(&self, y: f32, on: bool) -> f32 {
        let at = y.clamp(self.low, self.high);
        self.found.filter(|found| on && (at - found).abs() <= STEP).unwrap_or(at)
    }
}

/// Where the ground is at `p` (across the brush's `axes`) for a brush
/// `radius` wide, about the height `level` there. `facing_up`: how high
/// each of the corners there of what faces up is. Those are ground
/// themselves, whatever's found looking down by `p` (at a wall's edge,
/// its top or the floor at its foot, one or the other); unless they're
/// another floor's, over or under this one, or further up or down than
/// the brush looks. `walled`: a wall's face has a corner there, and the
/// ground's looked for on every side of `p`: the top of the wall has none
/// there, as often as not, nor has the floor. None: no ground there.
fn standing(world: &mut CollisionWorld, axes: Frame, p: Vec2, level: f32, radius: f32, mut facing_up: Vec<f32>, walled: bool) -> Option<Standing> {
    facing_up.retain(|y| (y - level).abs() <= reach(radius));
    // (Right at `p`, where what's drawn there is to stay on it. Unless
    // that's none of the ground with corners there, or there's none: `p`
    // is as often as not a corner of the ground, and straight down onto
    // a corner, between the triangles that meet there, can find none of
    // them, and something else under them. Then a hair off, if that's
    // any better.)
    let by_a_corner = |found: Option<f32>, corners: &[f32]| found.is_some_and(|found| corners.is_empty() || corners.iter().any(|y| (y - found).abs() < 0.05));
    let here = ground_by(world, axes, p, level, radius);
    let found = if by_a_corner(here, &facing_up) { here } else { ground_at(world, axes, p, level, radius).filter(|near| here.is_none() || by_a_corner(Some(*near), &facing_up)).or(here) };
    let stepped = facing_up.iter().any(|y| found.is_some_and(|found| (y - found).abs() > STEP));
    if walled && !stepped {
        // (Eight ways: one at least is over a wall's top from its
        // sharpest corner.)
        let sides = (0..8).map(|k| Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4).rotate(ASIDE));
        facing_up.extend(sides.filter_map(|aside| ground_by(world, axes, p + aside, level, radius)));
    }
    // (From the ground found, or failing that the nearest of the rest to
    // where it should be, outwards. What's as good as there already is
    // no step.)
    let from = found.or_else(|| facing_up.iter().copied().min_by(|a, b| (a - level).abs().total_cmp(&(b - level).abs())))?;
    facing_up.sort_by(|a, b| (a - from).abs().total_cmp(&(b - from).abs()));
    let (mut low, mut high) = (from, from);
    for y in facing_up {
        if y < low - STEP && joined(world, axes, p, y, low) {
            low = y;
        } else if y > high + STEP && joined(world, axes, p, high, y) {
            high = y;
        } else if y >= low - STEP && y <= high + STEP {
            (low, high) = (low.min(y), high.max(y));
        }
    }
    Some(Standing { low, high, found })
}

/// How high the ground is at each point of the lattice over a brush
/// ([`Grid::over`]: [`ground_at`] each), in its `axes`. Found from the
/// middle of the brush outwards, each point's looked for about as high as
/// it's been found next to it (nearest the brush's own height, of those),
/// so a steep hillside is followed up and down as far as the brush is
/// wide, and a floor isn't lost for one over or under it.
fn ground(world: &mut CollisionWorld, axes: Frame, at: Vec3, radius: f32) -> Grid {
    let (middle, high) = if axes.level() { (at.xz(), at.y) } else { (axes.local(at).xz(), axes.local(at).y) };
    let mut grid = Grid::over(middle, radius);
    let (n, points) = (grid.n as i32, grid.points().collect::<Vec<Vec2>>());
    let mut order: Vec<usize> = (0..points.len()).collect();
    order.sort_by(|a, b| points[*a].distance_squared(middle).total_cmp(&points[*b].distance_squared(middle)));
    let mut values: Vec<Option<f32>> = vec![None; points.len()];
    for k in order {
        let (i, j) = (k as i32 % n, k as i32 / n);
        let next = (-1..=1).flat_map(|dj| (-1..=1).map(move |di| (i + di, j + dj))).filter(|(i, j)| (0..n).contains(i) && (0..n).contains(j));
        let known = next.filter_map(|(i, j)| values[(j * n + i) as usize]).min_by(|a, b| (a - high).abs().total_cmp(&(b - high).abs()));
        values[k] = ground_at(world, axes, points[k], known.unwrap_or(high), radius);
    }
    grid.values = values;
    grid
}

/// The world tools at work: the pieces put up and taken down as asked, the
/// brushes while right click's held, the cuts; what's been taken back put
/// back; and the pieces whose entities have gone (taken back, removed)
/// taken out of the world.
#[allow(clippy::too_many_arguments)]
pub(crate) fn work(
    mut commands: Commands,
    time: Res<Time>,
    keys: Keys,
    (game, player_settings, possession): (Res<GameState>, Res<PlayerSettings>, Res<Possession>),
    mut player: ResMut<Player>,
    mut settings: ResMut<SpawnSettings>,
    mut edits: ResMut<Edits>,
    mut world: ResMut<CollisionWorld>,
    current: Option<ResMut<CurrentWorld>>,
    assets: Option<Res<MazeAssets>>,
    (mut meshes, mut decals): (ResMut<Assets<Mesh>>, ResMut<crate::effects::Decals>),
    surfaces: Surfaces,
    (mut standing, parts): (Option<ResMut<crate::rooms::Standing>>, Query<&'static Mesh3d, With<crate::rooms::Part>>),
    roots: Query<(), With<Spawned>>,
    mut creatures: Query<&mut crate::enemies::Creature>,
) {
    let (Some(mut current), Some(assets)) = (current, assets) else { return };
    let (edits, settings) = (&mut *edits, &mut *settings);
    // A new world: nothing's been changed of it yet.
    if current.is_changed() {
        *edits = Edits { bottom: current.bottom(), ..default() };
        settings.unmade.clear();
        settings.carrying = None;
    }
    edits.two_faced = current.maze().is_some_and(|m| m.geo.dim == crate::geometry::Dim::Two);
    // (The ways and the world's reach are changed without it counting as a
    // new world to everything else.)
    let current = current.bypass_change_detection();
    while let Some(k) = edits.pieces.iter().position(|p| !roots.contains(p.root)) {
        edits.take_down(k, &mut world);
    }
    let mut draw = Draw { commands: &mut commands, meshes: &mut meshes, surfaces: &surfaces, decals: &mut decals.0 };
    for done in std::mem::take(&mut settings.unmade) {
        match done {
            Undo::Changed { now, was, .. } => {
                for root in now {
                    if let Some(k) = edits.pieces.iter().position(|p| p.root == root) {
                        edits.take_down(k, &mut world);
                        draw.commands.entity(root).try_despawn();
                    }
                }
                hand::restore(edits, was, &mut settings.history, &mut world, &assets, draw.commands);
            }
            Undo::Shaped(id) => {
                if let Some(k) = edits.strokes.iter().position(|s| s.id == id) {
                    let stroke = edits.strokes.remove(k);
                    if let Some(standing) = &mut standing {
                        for k in &stroke.built {
                            standing.0.get_mut(*k).into_iter().for_each(|s| s.bites.retain(|b| b.0 != id));
                        }
                    }
                    unstroke(edits, stroke, &mut world, current, &mut draw);
                }
            }
            _ => {}
        }
    }
    // What's being moved goes back where it was, with another tool picked
    // (or Z); or with everything else, if that's all been removed.
    let wiped = std::mem::take(&mut settings.wiped);
    if edits.carrying() && (wiped || settings.carrying.is_none() || settings.chosen != Spawnable::Move) {
        settings.carrying = None;
        hand::put_away(edits, wiped, &mut settings.history, &mut world, &assets, draw.commands);
    }
    // Strokes that can't be taken back any more (what's been done was
    // cleared) needn't be kept.
    let kept: HashSet<u32> = settings.history.iter().filter_map(|u| if let Undo::Shaped(id) = u { Some(*id) } else { None }).collect();
    edits.strokes.retain(|s| kept.contains(&s.id));
    if game.playing() {
        let using = (&*game, &*player_settings, &*possession);
        let mut built = Built { standing: standing.as_deref_mut(), parts: &parts, assets: &assets };
        tools(edits, settings, &mut world, current, &mut built, &mut draw, (&time, &keys, &player), using);
    }
    bites::redraw_bare(edits, &world, &assets, draw.commands, draw.meshes);
    // Whoever's under ground that's come up over them (a pit taken back
    // with them in it) is stood on it. (The props and the vehicles:
    // [`solidify`].)
    let Some((lo, hi)) = edits.risen else { return };
    let over = |p: Vec3| p.x >= lo.x && p.x <= hi.x && p.z >= lo.y && p.z <= hi.y;
    let stand = HALF + RADIUS + 0.02;
    // (Off the level, up through the ground along the field's up there.)
    let stood = |world: &mut CollisionWorld, at: &mut Vec3| {
        let up = world.pull.up(*at);
        let Some(top) = buried(world, *at, up, edits.two_faced) else { return };
        if up == Vec3::Y { at.y = top + stand } else { *at += up * (top + stand - at.dot(up)) }
    };
    if player.mode != MoveMode::Noclip && player.seat.is_none() && over(player.pos) {
        stood(&mut world, &mut player.pos);
    }
    for mut creature in creatures.iter_mut() {
        if over(creature.brain.body.pos) {
            stood(&mut world, &mut creature.brain.body.pos);
        }
    }
}

/// The tools used as asked this frame: a piece put up or taken down, a
/// cut, a brush for as long as right click's held with one picked (and
/// nothing in hand that uses right click, and no creature driven).
#[allow(clippy::too_many_arguments)]
fn tools(
    edits: &mut Edits,
    settings: &mut SpawnSettings,
    world: &mut CollisionWorld,
    current: &mut CurrentWorld,
    built: &mut Built,
    draw: &mut Draw,
    (time, keys, player): (&Time, &Keys, &Player),
    (game, player_settings, possession): (&GameState, &PlayerSettings, &Possession),
) {
    match settings.request.filter(|k| k.edits()) {
        Some(Spawnable::Addition(kind)) => {
            let from = settings.dragged.take();
            settings.note = match planned(kind, settings, from, edits, world, player).and_then(|(plan, why)| why.map_or(Ok(plan), Err)) {
                Ok(plan) => {
                    let root = put_up(edits, plan, world, built.assets, draw.commands, draw.meshes);
                    let (middle, half) = (plan.middle(), Vec3::splat(plan.half().length()));
                    hand::grow(current, middle - half, middle + half);
                    crate::spawn::remember(&mut settings.history, Undo::Spawned(Spawnable::Addition(kind), vec![root]));
                    None
                }
                Err(why) => Some((why.to_string(), 2.0)),
            };
        }
        Some(kind @ (Spawnable::Erase | Spawnable::Move | Spawnable::Paint | Spawnable::Mend | Spawnable::Kit(_) | Spawnable::Blueprint)) => {
            let whole = keys.pressed(crate::input::Action::Sprint);
            settings.note = hand::used(edits, settings, kind, whole, world, current, built, draw, player).map(|said| (said, 2.0));
        }
        Some(Spawnable::Cut) => {
            settings.note = match bites::cutter(edits, settings, world, player) {
                Some((bite, open)) => {
                    edits.strokes_made += 1;
                    let mut stroke = Stroke { id: edits.strokes_made, keeps: true, ..default() };
                    let any = bites::bite(edits, &mut stroke, &bite, open, (Soft::ALL, None), false, world, draw, built).is_some();
                    if any {
                        world.break_near((bite.lo + bite.hi) * 0.5, (bite.hi - bite.lo).min_element() * 0.5, 1.5);
                        bites::sink(current, &mut stroke, &bite, world);
                        keep(edits, stroke, &mut settings.history);
                    }
                    (!any).then(|| ("Nothing there to cut".to_string(), 2.0))
                }
                None => Some(("Nothing there".to_string(), 2.0)),
            };
        }
        _ => {}
    }
    if settings.request.is_some_and(|k| k.edits()) {
        settings.request = None;
    }
    let brush = match settings.chosen {
        Spawnable::Brush(brush)
            if crate::spawn::button_free(game, player_settings, possession) && !player.in_death_cam() =>
        {
            Some(brush)
        }
        _ => None,
    };
    let held = brush.filter(|_| keys.pressed(crate::spawn::button(player_settings, player)));
    let Some(brush) = held else {
        if let Some(mut stroke) = edits.stroke.take().filter(|s| !s.idle()) {
            tidy(edits, &mut stroke, world, draw);
            keep(edits, stroke, &mut settings.history);
        }
        return;
    };
    let Some(point) = brushed(brush, edits.stroke.as_ref().map(|s| s.level), world, player) else { return };
    let mut stroke = edits.stroke.take().unwrap_or_else(|| {
        edits.strokes_made += 1;
        Stroke { id: edits.strokes_made, keeps: true, level: level_of(&world.pull, point), ..default() }
    });
    let (radius, dt) = (settings.brush.max(0.2), time.delta_secs().min(0.05));
    let (rate, share) = (settings.strength.max(0.0) * dt, 1.0 - (-settings.strength.max(0.0) * dt).exp());
    // (A brush that levels works on the ground at the height its stroke
    // began at; one that smooths, on the ground the crosshair's on. Off
    // the level, in its own axes, upright where it is.)
    let axes = Dab::axes_on(&world.pull, point);
    let at = match brush {
        Brush::Flatten if world.pull.level() => Vec3::new(point.x, stroke.level, point.z),
        Brush::Flatten => point + axes.up() * (stroke.level - world.pull.height(point)),
        _ => point,
    };
    let touch = match brush {
        Brush::Raise => Dab::even_on(&world.pull, point, radius, rate),
        Brush::Lower => Dab::even_on(&world.pull, point, radius, -rate),
        Brush::Flatten => {
            let ground = ground(world, axes, at, radius);
            Dab::level_on(&world.pull, point, radius, &ground, stroke.level, share)
        }
        Brush::Smooth => {
            let ground = ground(world, axes, at, radius);
            Dab::smooth_on(&world.pull, point, radius, &ground, share)
        }
    };
    // (Where nothing can be reshaped, a floor that moves for one, it says
    // so for as long as it's tried.)
    if !touch.idle() && !dab(edits, &mut stroke, &touch, touch.height(at), world, current, draw) && stroke.idle() {
        settings.note = Some(("Nothing of the world's own there to reshape".to_string(), 0.5));
    }
    edits.stroke = Some(stroke);
}

/// A stroke's tidied this far past where it changed anything (m): so
/// every corner it made is within what's looked at.
const TIDIED: f32 = 1.0;

/// A stroke of a brush done, what it left is put back together where it
/// lies flat ([`reshape::tidy`]): what's drawn and what's solid, each as
/// few triangles as will do, the same surfaces as they were. As part of
/// the stroke: taken back with it. (On the level only: off it, a brush
/// cuts no lattice to leave anything flat in pieces.)
fn tidy(edits: &mut Edits, stroke: &mut Stroke, world: &mut CollisionWorld, draw: &mut Draw) {
    let Some((lo, hi)) = stroke.span.filter(|_| world.pull.level()) else { return };
    let within = (lo - Vec2::splat(TIDIED), hi + Vec2::splat(TIDIED));
    // What's drawn: every square with anything there, together (a corner
    // goes only if it's needed by none of them).
    let mut keys: Vec<(IVec2, Entity)> = edits.tiles.iter().filter(|(key, t)| key.0 != reshape::REST && meet(t.span, within)).map(|(key, _)| *key).collect();
    keys.sort_unstable_by_key(|(tile, of)| (tile.x, tile.y, *of));
    let mut bufs: Vec<MeshBuf> = keys.iter().map(|key| edits.tiles.get_mut(key).map(|t| std::mem::take(&mut t.buf)).unwrap_or_default()).collect();
    let was: Vec<Option<MeshBuf>> = keys.iter().zip(&bufs).map(|(key, buf)| (!stroke.tiles.contains_key(key)).then(|| buf.clone())).collect();
    let changed = reshape::tidy(&mut bufs.iter_mut().collect::<Vec<_>>(), within);
    for (((key, buf), was), changed) in keys.iter().zip(bufs).zip(was).zip(changed) {
        let Some(tile) = edits.tiles.get_mut(key) else { continue };
        tile.buf = buf;
        if changed {
            tile.dirty = true;
            if let Some(was) = was {
                stroke.tiles.insert(*key, was);
            }
        }
    }
    redraw(edits, draw);
    // What's solid: each lot made one takes the places of as many of its
    // triangles as it needs, and the rest go.
    const FAR: f32 = 1.0e7;
    let ids = solid_about(world, Vec3::new(within.0.x, -FAR, within.0.y), Vec3::new(within.1.x, FAR, within.1.y));
    let tris: Vec<[Vec3; 3]> = ids.iter().map(|i| world.tri(*i)).collect();
    for (members, parts) in reshape::tidy_solid(&tris, within) {
        for (k, m) in members.iter().enumerate() {
            resolid(edits, stroke, world, ids[*m as usize], parts.get(k).map_or(&[], std::slice::from_ref));
        }
    }
}

/// A stroke made, kept to be taken back (the oldest forgotten, past
/// [`STROKES`]).
fn keep(edits: &mut Edits, stroke: Stroke, history: &mut Vec<Undo>) {
    crate::spawn::remember(history, Undo::Shaped(stroke.id));
    edits.strokes.push(stroke);
    if edits.strokes.len() > STROKES {
        let old = edits.strokes.remove(0).id;
        history.retain(|u| !matches!(u, Undo::Shaped(id) if *id == old));
    }
}

/// A plot of the simulation's world that's changed, with nothing by it
/// that goes by it, is made again once it's stopped changing: this many
/// such a frame while anything's still being changed, and this many while
/// nothing is.
const SPARE: (usize, usize) = (1, 4);

/// The simulation kept up with what's changed: what's over rising ground
/// carried up with it, and what's under ground that's come up over it set
/// down on it; the plots of its world that anything solid changed in made
/// again as they are now; and whatever's asleep over them woken (what was
/// resting on what's no longer there falls).
///
/// A plot's made again at once only where something's near that goes by
/// the simulation's world (a prop, a vehicle, a body lying about: what
/// walks and what's aimed go by the collision world, which is changed as
/// the tools change it). Elsewhere it waits: making one again takes as
/// long as there's ground in it, cut as fine as the brushes have left it,
/// and a brush held changes the same few every frame. Those are made again
/// once the brush has moved on, a few a frame; and any of them the moment
/// something comes by.
pub(crate) fn solidify(mut edits: ResMut<Edits>, mut world: ResMut<CollisionWorld>, mut props: ResMut<Props>) {
    if edits.plots.is_empty() && edits.waiting.is_empty() && edits.built.is_empty() && edits.touched.is_none() && edits.risen.is_none() {
        return;
    }
    let edits = &mut *edits;
    let lifts = std::mem::take(&mut edits.lifts);
    if let Some((lo, hi)) = edits.risen.take() {
        props.physics.carry(lo, hi, |p| lifts.iter().map(|dab| dab.up() * dab.amount(p).max(0.0)).sum());
        let two_faced = edits.two_faced;
        props.physics.unbury(lo, hi, |p| {
            let up = world.pull.up(p);
            buried(&mut world, p, up, two_faced).map(|top| (up, top))
        });
    }
    // (Not while a new world's own are still being made: those would take
    // the place of these when they came in, as the world was before.)
    if props.making() {
        return;
    }
    // (In the same order every time: the simulation goes by the order
    // things were put in.)
    let changed = std::mem::take(&mut edits.plots);
    edits.waiting.extend(changed.iter().copied());
    let used = if edits.waiting.is_empty() { HashSet::new() } else { props.physics.plots_in_use() };
    let (mut now, mut later): (Vec<IVec2>, Vec<IVec2>) = edits.waiting.iter().copied().filter(|plot| used.contains(plot) || !changed.contains(plot)).partition(|plot| used.contains(plot));
    now.sort_by_key(|plot| (plot.x, plot.y));
    later.sort_by_key(|plot| (plot.x, plot.y));
    later.truncate(if changed.is_empty() { SPARE.1 } else { SPARE.0 });
    for plot in now.into_iter().chain(later) {
        props.physics.remake_plot(plot, &mut world);
        edits.waiting.remove(&plot);
    }
    // (And those of the buildings built again.)
    let mut built: Vec<IVec2> = edits.built.drain().collect();
    built.sort_by_key(|plot| (plot.x, plot.y));
    for plot in built {
        props.physics.remake_apart(plot, &mut world);
    }
    if let Some((lo, hi)) = edits.touched.take() {
        props.physics.wake_over(lo - Vec2::splat(1.0), hi + Vec2::splat(1.0));
    }
}

/// What the tool picked would do, shown: a brush's ring on the ground
/// where the crosshair is (while it can be used), a cut's ball; a piece
/// where it would go, seen through ([`Ghost`]) and in its box, while the
/// menu's open, the spawn tool's in hand or it's being dragged to size (red,
/// if it can't go there), and a blueprint likewise; the pieces "Erase",
/// "Move", "Paint" and "Mend" would be used on.
pub(crate) fn show(
    mut gizmos: Gizmos,
    keys: Keys,
    (game, player_settings, possession): (Res<GameState>, Res<PlayerSettings>, Res<Possession>),
    (mut settings, mut ghost): (ResMut<SpawnSettings>, ResMut<Ghost>),
    edits: Res<Edits>,
    mut world: ResMut<CollisionWorld>,
    player: Res<Player>,
) {
    if !game.playing() || player.in_death_cam() {
        return;
    }
    let aiming = game.spawn_menu || crate::spawn::button_free(&game, &player_settings, &possession);
    let (good, bad) = (Color::srgb(0.35, 1.0, 0.45), Color::srgb(1.0, 0.35, 0.3));
    let showing = game.spawn_menu || settings.pressed.is_some() || settings.picker.wielded && aiming;
    let boxed = |place: &Place, more: f32| Transform { translation: place.middle, rotation: place.rot, scale: place.half * 2.0 + Vec3::splat(more) };
    match settings.chosen {
        Spawnable::Addition(kind) if showing => match planned(kind, &settings, settings.pressed, &edits, &mut world, &player) {
            Ok((plan, why)) => {
                gizmos.cube(boxed(&place_of(&plan), 0.0), if why.is_none() { good } else { bad });
                ghost.shown = Some((Stand { at: plan.base, yaw: plan.yaw, tilt: plan.tilt }, why.is_none()));
                ghost.of = Some(Of::Piece(Plan { base: Vec3::ZERO, yaw: 0.0, tilt: Quat::IDENTITY, ..plan }));
                // (Being dragged out: how big it is by now.)
                if settings.pressed.is_some() {
                    let size = if kind.has_length() { format!("{:.2} × {:.2} m", plan.size.x, plan.size.z) } else { format!("{:.2} m", plan.size.x) };
                    settings.bypass_change_detection().readout = Some(size);
                }
            }
            Err(_) => {
                let (point, _) = crate::spawn::aim(&mut world, &player);
                gizmos.cross(Isometry3d::from_translation(point), 0.3, bad);
            }
        },
        kind if hand::puts_up(kind, &settings) && (showing || aiming && kind == Spawnable::Move) => {
            let Some(parts) = hand::drawn_up(kind, &settings, &edits) else { return };
            let plans: Vec<Plan> = parts.iter().map(|p| p.plan).collect();
            if let Some((stand, why)) = hand::stand(&plans, &settings, &edits, &mut world, &player) {
                let (lo, hi) = bounds(&plans);
                let rot = stand.tilt * Quat::from_rotation_y(stand.yaw);
                let whole = Place { middle: stand.at + rot * ((lo + hi) * 0.5), rot, half: (hi - lo) * 0.5 };
                gizmos.cube(boxed(&whole, 0.0), if why.is_none() { good } else { bad });
                ghost.shown = Some((stand, why.is_none()));
                let which = match kind {
                    Spawnable::Move => edits.lifted,
                    Spawnable::Blueprint => settings.copied,
                    _ => 0,
                };
                ghost.of = Some(Of::Several(kind, settings.mat, which));
            }
        }
        kind @ (Spawnable::Erase | Spawnable::Move | Spawnable::Paint | Spawnable::Mend) if aiming => {
            for k in edits.picked(&mut world, &player, keys.pressed(crate::input::Action::Sprint)) {
                let piece = &edits.pieces[k];
                let colour = match kind {
                    Spawnable::Erase => bad,
                    Spawnable::Mend if !piece.marred(&world) => continue,
                    Spawnable::Mend => Color::srgb(0.4, 0.75, 1.0),
                    Spawnable::Paint => Color::srgb(1.0, 0.85, 0.3),
                    _ => good,
                };
                gizmos.cube(boxed(&place_of(&piece.plan), 0.04), colour);
            }
        }
        Spawnable::Cut if aiming => {
            if let Some((bite, _)) = bites::cutter(&edits, &settings, &mut world, &player) {
                bite.edges().for_each(|(a, b)| gizmos.line(a, b, bad));
            }
        }
        Spawnable::Brush(brush) if aiming => {
            let Some(point) = brushed(brush, edits.stroke.as_ref().map(|s| s.level), &mut world, &player) else { return };
            let colour = match brush {
                Brush::Raise => good,
                Brush::Lower => Color::srgb(1.0, 0.6, 0.25),
                Brush::Flatten => Color::srgb(0.4, 0.75, 1.0),
                Brush::Smooth => Color::srgb(0.95, 0.95, 0.85),
            };
            // The rim, on the ground it's over (looked for from a way up:
            // a brush that raises is at the level its stroke began, by now
            // under the hill it's made); and the middle. (Off the level, in
            // the brush's own axes, and from no further up than its column
            // reaches: not the far side of a ball.)
            let radius = settings.brush.max(0.2);
            let axes = Dab::axes_on(&world.pull, point);
            let span = if axes.level() { 4.0 * radius + 4.0 } else { reach(radius) };
            let (middle, high) = if axes.level() { (point.xz(), point.y) } else { (axes.local(point).xz(), axes.local(point).y) };
            let mut on_ground = |p: Vec2| {
                let from = column(axes, p, high + span);
                let y = world.raycast_static(from, from - axes.up() * (2.0 * span)).map_or(high, |(t, _)| high + span - 2.0 * span * t);
                column(axes, p, y + 0.06)
            };
            let rim: Vec<Vec3> = (0..=48).map(|k| on_ground(middle + Vec2::from_angle(k as f32 / 48.0 * std::f32::consts::TAU) * radius)).collect();
            let middle = on_ground(middle);
            gizmos.linestrip(rim, colour);
            gizmos.line(middle, middle + axes.up() * (0.4 + radius * 0.1), colour);
        }
        _ => {}
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use bevy::ecs::system::SystemId;
    use procedural::{Kind, Mat, ProcSettings, TerrainSettings};

    /// A world to work on, with what the tools' systems go by: the player
    /// stood at its start (looking down a little, the way the world faces
    /// them), the game going, nothing in hand that uses right click.
    pub(crate) struct Site {
        pub(crate) w: World,
        work: SystemId,
        solidify: SystemId,
    }

    pub(crate) fn site(settings: &ProcSettings) -> Site {
        let mut made = procedural::generate(settings, 3).expect("made");
        let (bufs, collision) = (std::mem::take(&mut made.meshes), std::mem::take(&mut made.collision));
        let drawn = Mat::ALL.into_iter().zip(bufs).filter(|(m, _)| *m != Mat::Water).map(|(_, b)| b).collect();
        let (eye, facing, cell) = (made.nav.nodes[made.start as usize] + Vec3::Y * 1.7, made.facing, made.cell);
        site_of(Level::Procedural(Box::new(made)), drawn, collision, cell, (eye, facing))
    }

    /// A little maze on the flat, open to the sky, the player in its first
    /// cell looking along the way out of it.
    pub(crate) fn maze_site() -> Site {
        use crate::geometry;
        let s = crate::MazeSettings { size_2d: [4, 4], cell_size_2d: 10.0, seed: 2, ..default() };
        let maze = crate::maze::Maze::generate(geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
        let bp = s.build_params();
        let built = crate::build::build(&maze, &bp);
        let level = Level::Maze { maze, build: bp, polygons: built.polygons };
        let current = CurrentWorld { level, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 };
        let (eye, facing) = (current.cell_eye(current.start()), current.start_facing());
        site_of(current.level, built.surfaces.into_iter().collect(), built.collision, 5.0, (eye, facing))
    }

    fn site_of(mut level: Level, drawn: Vec<MeshBuf>, collision: Vec<[Vec3; 3]>, cell: f32, (eye, facing): (Vec3, Vec3)) -> Site {
        let mut w = World::new();
        // (What's drawn over the ground, as the game has it: `regenerate`.)
        let decals = match &mut level {
            Level::Procedural(w) => std::mem::take(&mut w.decals),
            Level::Maze { .. } => Vec::new(),
        };
        w.insert_resource(crate::effects::Decals(CollisionWorld::new(decals, cell)));
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        w.insert_resource(time);
        w.insert_resource(ButtonInput::<MouseButton>::default());
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(Possession::default());
        w.insert_resource(SpawnSettings::default());
        w.insert_resource(Edits::default());
        // (The simulation with the world's mesh in, as when it's played.)
        let mut props = Props::default();
        props.physics.set_world(&collision);
        w.insert_resource(props);
        // (Which way's down in it: as `regenerate` has it.)
        let mut world = CollisionWorld::new(collision, cell);
        if let Level::Procedural(made) = &level {
            world.pull = made.pull.clone();
        }
        w.insert_resource(world);
        let mut meshes = Assets::<Mesh>::default();
        let drawn: Vec<(Handle<Mesh>, Surface)> = drawn.into_iter().flat_map(surfaces).map(|(b, surface)| (meshes.add(crate::models::into_mesh(b)), surface)).collect();
        w.insert_resource(meshes);
        for (handle, surface) in drawn {
            w.spawn((surface, Mesh3d(handle), MeshMaterial3d::<StandardMaterial>(Handle::default())));
        }
        w.insert_resource(MazeAssets {
            surfaces: std::array::from_fn(|_| Handle::default()),
            procedural: std::array::from_fn(|_| Handle::default()),
            goal_mesh: Handle::default(),
            goal_material: Handle::default(),
            beacon_mesh: Handle::default(),
            beacon_material: Handle::default(),
        });
        let mut player = Player::default();
        player.place(eye, facing);
        player.pitch = -0.25;
        w.insert_resource(player);
        w.insert_resource(CurrentWorld { level, settings: default(), generation_ms: 0.0, triangles: 0, vertices: 0 });
        let (work, solidify) = (w.register_system(work), w.register_system(solidify));
        let mut site = Site { w, work, solidify };
        site.frames(1);
        site
    }

    impl Site {
        /// So many frames of the tools at work.
        pub(crate) fn frames(&mut self, n: usize) {
            for _ in 0..n {
                self.w.run_system(self.work).unwrap();
                self.w.run_system(self.solidify).unwrap();
            }
        }

        /// Right click held with `tool` picked for `n` frames, then let go.
        pub(crate) fn hold(&mut self, tool: Spawnable, n: usize) {
            self.w.resource_mut::<SpawnSettings>().chosen = tool;
            self.w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
            self.frames(n);
            self.w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Right);
            self.frames(1);
        }

        /// `tool` asked for once (a click with it picked, or the Spawn
        /// button): what the menu says about it afterwards.
        pub(crate) fn ask(&mut self, tool: Spawnable) -> Option<String> {
            let mut s = self.w.resource_mut::<SpawnSettings>();
            (s.chosen, s.request, s.note) = (tool, Some(tool), None);
            self.frames(1);
            self.w.resource::<SpawnSettings>().note.clone().map(|n| n.0)
        }

        /// A piece put up as planned, whatever's in the way.
        pub(crate) fn put_up(&mut self, plan: Plan) -> Entity {
            use bevy::ecs::system::RunSystemOnce;
            let put = move |mut edits: ResMut<Edits>, mut world: ResMut<CollisionWorld>, assets: Res<MazeAssets>, mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>| put_up(&mut edits, plan, &mut world, &assets, &mut commands, &mut meshes);
            let root = self.w.run_system_once(put).unwrap();
            self.frames(2);
            root
        }

        /// Z: the last thing done taken back (as the spawn menu's own
        /// system hands it on).
        pub(crate) fn take_back(&mut self) {
            let mut s = self.w.resource_mut::<SpawnSettings>();
            let done = s.history.pop().expect("something done");
            match done {
                Undo::Spawned(_, things) => things.into_iter().for_each(|e| {
                    self.w.despawn(e);
                }),
                done => s.unmade.push(done),
            }
            self.frames(1);
        }

        /// Where the crosshair is on the world.
        pub(crate) fn aim(&mut self) -> Vec3 {
            self.w.resource_scope(|w, mut world: Mut<CollisionWorld>| pointed(&mut world, w.resource::<Player>())).expect("aimed at something").0
        }

        /// How high what's solid is at (`x`, `z`), from above; none: nothing.
        pub(crate) fn solid(&mut self, x: f32, z: f32) -> Option<f32> {
            let from = Vec3::new(x, 500.0, z);
            self.w.resource_mut::<CollisionWorld>().raycast_static(from, from - Vec3::Y * 1000.0).map(|(t, _)| 500.0 - 1000.0 * t)
        }

        /// How high what's drawn over the ground at (`x`, `z`) is (a city's
        /// asphalt...), as holes find it; none: nothing.
        fn laid(&mut self, x: f32, z: f32) -> Option<f32> {
            let from = Vec3::new(x, 500.0, z);
            self.w.resource_mut::<crate::effects::Decals>().0.raycast_static(from, from - Vec3::Y * 1000.0).map(|(t, _)| 500.0 - 1000.0 * t)
        }

        /// How high the highest thing drawn at (`x`, `z`) is; none:
        /// nothing's drawn there.
        pub(crate) fn drawn(&mut self, x: f32, z: f32) -> Option<f32> {
            self.drawn_between(x, z).map(|(_, top)| top)
        }

        /// How high the lowest thing drawn at (`x`, `z`) is, and the
        /// highest.
        fn drawn_between(&mut self, x: f32, z: f32) -> Option<(f32, f32)> {
            let handles: Vec<Handle<Mesh>> = self.w.query::<&Mesh3d>().iter(&self.w).map(|m| m.0.clone()).collect();
            let meshes = self.w.resource::<Assets<Mesh>>();
            let (p, mut top) = (Vec2::new(x, z), None::<(f32, f32)>);
            for mesh in handles.iter().filter_map(|h| meshes.get(h)) {
                let (Some(positions), Some(Indices::U32(indices))) = (mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()), mesh.indices()) else { continue };
                for t in indices.as_chunks::<3>().0.iter().filter(|t| t[0] != t[1]) {
                    let [a, b, c] = t.map(|i| Vec3::from_array(positions[i as usize]));
                    let whole = (b.xz() - a.xz()).perp_dot(c.xz() - a.xz());
                    let share = |u: Vec3, v: Vec3| (u.xz() - p).perp_dot(v.xz() - p) / whole;
                    let w = [share(b, c), share(c, a), share(a, b)];
                    if whole.abs() > 1e-9 && w.iter().all(|s| *s >= -1e-4) {
                        let y = a.y * w[0] + b.y * w[1] + c.y * w[2];
                        top = Some(top.map_or((y, y), |(low, high)| (low.min(y), high.max(y))));
                    }
                }
            }
            top
        }

        /// Points about `at`, out to `reach`: on a grid, a little off it.
        pub(crate) fn about(at: Vec3, reach: f32) -> Vec<(f32, f32)> {
            (-6..=6).flat_map(|i| (-6..=6).map(move |j| (at.x + (i as f32 + 0.13) * reach / 6.0, at.z + (j as f32 - 0.21) * reach / 6.0))).collect()
        }

        pub(crate) fn census(&self) -> (usize, usize, usize, usize) {
            self.w.resource::<Edits>().census()
        }

        /// Where a small crate dropped from a metre over (`x`, `on`, `z`)
        /// is two seconds on, in the simulation as it is.
        fn dropped(&mut self, x: f32, on: f32, z: f32) -> Vec3 {
            let b = self.w.resource_mut::<Props>().physics.add(crate::physics::Shape::Box(Vec3::splat(0.3)), crate::physics::Stuff::Wood, Vec3::new(x, on + 1.0, z), Quat::IDENTITY);
            // (As a frame goes: the simulation's world kept up with what's
            // changed, now that there's something by it, before its step.)
            self.w.run_system(self.solidify).unwrap();
            let mut props = self.w.resource_mut::<Props>();
            (0..120).for_each(|_| props.physics.step(1.0 / 60.0));
            let at = props.physics.pose(b).unwrap().0;
            props.physics.remove(b);
            at
        }

        /// Whether a crate so dropped comes to rest there.
        pub(crate) fn rests(&mut self, x: f32, on: f32, z: f32) -> bool {
            (self.dropped(x, on, z).y - on - 0.15).abs() < 0.04
        }
    }

    /// Open ground with fine triangles (terrain, bare), and with coarse
    /// ones (the proving ground's floor).
    pub(crate) fn grounds() -> [(&'static str, ProcSettings); 2] {
        let terrain = TerrainSettings { size: 128.0, height: 3.0, water: 0.0, trees: 0.0, ..default() };
        [("terrain", ProcSettings { kind: Kind::Terrain, terrain, vehicles: false, ..default() }), ("proving ground", ProcSettings { kind: Kind::Proving, vehicles: false, ..default() })]
    }

    #[test]
    fn a_piece_seen_through_a_warp_goes_up_on_the_far_side_and_none_is_dragged_through_one() {
        use crate::procedural::warp::{Gate, Warps, facing};
        // A floor 80 m square; a doorway 5 m ahead of the player, facing
        // them, its other end 20 m east, facing east.
        let p = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let mut world = CollisionWorld::new(vec![[p(-40.0, -40.0), p(-40.0, 40.0), p(40.0, 40.0)], [p(-40.0, -40.0), p(40.0, 40.0), p(40.0, -40.0)]], 2.0);
        let door = |at: Vec3, front: Vec3| Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), Vec2::new(0.7, 1.1));
        world.warps = Warps::with_pairs(&[(door(Vec3::new(0.0, 1.2, -5.0), Vec3::Z), door(Vec3::new(20.0, 1.2, 0.0), Vec3::X))]);
        let looking = |yaw: f32| {
            let mut player = Player::default();
            player.place(Vec3::new(0.0, 1.7, 0.0), Vec3::NEG_Z);
            (player.yaw, player.pitch) = (yaw, -0.12);
            player
        };
        let s = SpawnSettings { span: Vec3::new(2.0, 1.0, 3.0), ..default() };
        // Clicked: on the floor past the far end, square to the view there
        // (east); and the same with "drag to size" on, let go where it went
        // down.
        let player = looking(0.0);
        let plan = |s: &SpawnSettings, kind: Addition, from: Option<(Vec3, Vec3)>, world: &mut CollisionWorld, player: &Player| planned(kind, s, from, &Edits::default(), world, player).and_then(|(plan, why)| why.map_or(Ok(plan), Err));
        let block = plan(&s, Addition::Block, None, &mut world, &player).expect("room there");
        assert!(block.middle().x > 21.0 && block.middle().z.abs() < 1e-3 && (block.middle().y - 0.5).abs() < 1e-3, "{}", block.middle());
        assert!((block.rot() * Vec3::NEG_Z).distance(Vec3::X) < 1e-4, "{}", block.rot() * Vec3::NEG_Z);
        let clicked = plan(&s, Addition::Block, Some(player.sight()), &mut world, &player).expect("room there");
        assert!(clicked.middle().distance(block.middle()) < 1e-3 && (clicked.rot() * Vec3::NEG_Z).distance(Vec3::X) < 1e-4);
        // Dragged on from there to the floor seen straight: not.
        assert_eq!(plan(&s, Addition::Wall, Some(player.sight()), &mut world, &looking(0.8)).err(), Some("Can't drag through a warp"));
        // And the ground under the crosshair, through it, is the far side's.
        let (at, _) = pointed(&mut world, &player).expect("the floor over there");
        assert!(at.x > 21.0 && at.y.abs() < 1e-3 && at.z.abs() < 1e-3, "{at}");
    }

    #[test]
    fn a_brush_reshapes_what_is_drawn_and_what_is_solid_alike_and_a_stroke_is_taken_back() {
        for (name, settings) in grounds() {
            let mut site = site(&settings);
            let at = site.aim();
            let points = Site::about(at, 9.0);
            let before: Vec<Option<f32>> = points.iter().map(|(x, z)| site.solid(*x, *z)).collect();
            for ((x, z), was) in points.iter().zip(&before) {
                let (solid, drawn) = (was.expect("ground"), site.drawn(*x, *z).expect("drawn ground"));
                assert!((solid - drawn).abs() < 0.02, "{name}: at {x}, {z} drawn at {drawn}, solid at {solid}");
            }
            // Half a second of raising at 4 m/s, a brush of 5 m: two
            // metres up in the middle, nothing beyond the brush, smoothly
            // between; drawn where it's solid; the way through it moved.
            (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (5.0, 4.0);
            let node = |site: &Site| match &site.w.resource::<CurrentWorld>().level {
                Level::Procedural(w) => w.nav.nodes.iter().map(|n| (n.xz().distance(at.xz()), n.y)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap(),
                _ => unreachable!(),
            };
            let near = node(&site);
            let plots = site.w.resource::<Props>().physics.plots();
            site.hold(Spawnable::Brush(Brush::Raise), 31);
            let top = site.solid(at.x, at.z).unwrap();
            assert!((top - at.y - 2.0).abs() < 0.1 && top - at.y <= 31.0 * 4.0 * 0.016 + 1e-3, "{name}: raised {} m", top - at.y);
            for (k, (x, z)) in points.iter().enumerate() {
                let (solid, drawn, was) = (site.solid(*x, *z).unwrap(), site.drawn(*x, *z).expect("drawn"), before[k].unwrap());
                let far = Vec2::new(*x, *z).distance(at.xz());
                assert!((solid - drawn).abs() < 4e-3, "{name}: at {x}, {z} drawn at {drawn}, solid at {solid}");
                // (Just what the brush does there, all told: to what a ray
                // makes of a long thin triangle.)
                let by = Dab::even(at.xz(), 5.0, 31.0 * 4.0 * 0.016).at(Vec2::new(*x, *z));
                // (Nothing, a step of the brush's lattice past its rim.)
                assert!((solid - was - by).abs() < 5e-3 && (far < 5.0 + reshape::grain(5.0) || by == 0.0), "{name}: {far} m off, up {} not {by}", solid - was);
            }
            if near.0 < 4.0 {
                let now = node(&site);
                assert!(now.1 > near.1 + 0.2 && now.1 < near.1 + 2.0, "{name}: the way's at {now:?}, was at {near:?}");
            }
            // What's reshaped is drawn on its own, and one stroke's kept.
            let (pieces, tiles, _, strokes) = site.census();
            assert!(pieces == 0 && tiles > 0 && strokes == 1, "{name}: {:?}", site.census());
            assert!(matches!(site.w.resource::<SpawnSettings>().history.last(), Some(Undo::Shaped(_))));
            // The simulation has the hill the moment something's by it (a
            // crate dropped on its top rests there, and one dropped beside
            // it on the ground as it was); and the rest of it a few frames
            // after the brush is let go, with nothing by. Its world's in
            // as many plots as before (more, where a floor of a few big
            // triangles is now cut small under the brush: they're each of
            // the plot they're over).
            let beside = points.iter().copied().find(|(x, z)| Vec2::new(*x, *z).distance(at.xz()) > 7.5).unwrap();
            let ground = site.solid(beside.0, beside.1).unwrap();
            assert!(site.rests(at.x, top, at.z) && site.rests(beside.0, ground, beside.1), "{name}: on the hill");
            site.frames(3);
            assert_eq!(site.census().2, 0, "{name}: plots still waiting");
            let now = site.w.resource::<Props>().physics.plots();
            assert!(if name == "terrain" { now == plots } else { now > plots && now < plots + 40 }, "{name}: in {now} plots, {plots} before");
            // Lowered a little way off, then both taken back, latest first:
            // all as it was.
            site.w.resource_mut::<Player>().yaw += 0.5;
            let pit = site.aim();
            site.hold(Spawnable::Brush(Brush::Lower), 20);
            let bottom = site.solid(pit.x, pit.z).unwrap();
            assert!(bottom < pit.y - 0.8 && site.census().3 == 2, "{name}");
            // (And the simulation has the pit, not the ground that was over
            // it: a floor of two triangles is of other plots' meshes than
            // the ones under the brush, and those are made again too. A
            // crate dropped into it ends up on its floor, wherever in it.)
            let sunk = site.dropped(pit.x, bottom, pit.z);
            let floor = site.solid(sunk.x, sunk.z).unwrap();
            assert!(sunk.y < pit.y - 0.4 && (sunk.y - floor - 0.15).abs() < 0.08, "{name}: dropped into a pit {bottom} deep from {}, at {sunk} over {floor}", pit.y);
            site.take_back();
            assert!((site.solid(at.x, at.z).unwrap() - top).abs() < 0.3 && site.census().3 == 1, "{name}");
            site.take_back();
            for (k, (x, z)) in points.iter().enumerate() {
                let (solid, drawn) = (site.solid(*x, *z).unwrap(), site.drawn(*x, *z).unwrap());
                assert!((solid - before[k].unwrap()).abs() < 1e-3 && (solid - drawn).abs() < 0.02, "{name}: at {x}, {z} solid at {solid}, drawn at {drawn}, was {:?}", before[k]);
            }
            assert!(site.census().3 == 0 && site.w.resource::<SpawnSettings>().history.is_empty());
        }
    }

    #[test]
    fn what_is_drawn_over_the_ground_is_reshaped_with_it() {
        // A city's street (its asphalt, paving or markings a few
        // centimetres over the ground, laid over by holes): raised under a
        // brush, it rises with the ground; taken back, it's back; cut, it's
        // gone where the ground is, and back with it.
        let mut site = site(&ProcSettings { kind: Kind::City, vehicles: false, ..default() });
        let at = site.aim();
        let points: Vec<(f32, f32)> = Site::about(at, 2.5).into_iter().filter(|p| site.laid(p.0, p.1).is_some()).collect();
        let lift = |site: &mut Site, (x, z): (f32, f32)| site.laid(x, z).zip(site.solid(x, z)).map(|(laid, solid)| laid - solid);
        let (before, lifts): (Vec<_>, Vec<_>) = points.iter().map(|p| (site.laid(p.0, p.1).unwrap(), lift(&mut site, *p).unwrap())).unzip();
        assert!(points.len() > 100 && lifts.iter().all(|l| (0.005..0.05).contains(l)), "{} points, {lifts:?}", points.len());
        (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (5.0, 4.0);
        site.hold(Spawnable::Brush(Brush::Raise), 31);
        assert!(site.solid(at.x, at.z).unwrap() > at.y + 1.5);
        for (k, p) in points.iter().enumerate() {
            let now = lift(&mut site, *p).expect("laid");
            assert!((now - lifts[k]).abs() < 2e-3, "at {p:?} {now} over the ground, was {}", lifts[k]);
        }
        site.take_back();
        for (k, p) in points.iter().enumerate() {
            assert!((site.laid(p.0, p.1).unwrap() - before[k]).abs() < 1e-4, "at {p:?}");
        }
        site.w.resource_mut::<SpawnSettings>().brush = 1.0;
        assert_eq!(site.ask(Spawnable::Cut), None);
        assert!(site.laid(at.x, at.z).is_none_or(|y| y < at.y - 0.5), "{:?} in the cut", site.laid(at.x, at.z));
        site.take_back();
        assert!(points.iter().zip(&before).all(|(p, was)| site.laid(p.0, p.1) == Some(*was)));
    }

    #[test]
    fn what_stands_on_rising_ground_rides_up_on_it() {
        // A crate at rest where the brush is, on terrain, on a floor of
        // big triangles and on a maze's (which has its underside back to
        // back with it): raised 2.5 m under it, it's up there too (or has
        // slid off the hill: no lower than the ground it's on), not under
        // it; lowered again, it comes down.
        let terrain = TerrainSettings { size: 128.0, height: 3.0, water: 0.0, trees: 0.0, ..default() };
        let grounds = [("terrain", ProcSettings { kind: Kind::Terrain, terrain, vehicles: false, ..default() }), ("proving ground", ProcSettings { kind: Kind::Proving, vehicles: false, ..default() })];
        let sites = grounds.into_iter().map(|(name, s)| (name, site(&s))).chain([("maze", maze_site())]);
        for (name, mut site) in sites {
            (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (4.0, 4.0);
            let at = site.aim();
            let body = site.w.resource_mut::<Props>().physics.add(crate::physics::Shape::Box(Vec3::splat(1.0)), crate::physics::Stuff::Crate, at + Vec3::Y * 0.52, Quat::IDENTITY);
            // (Where it is at the end, and the deepest its underside was
            // in the ground on the way: as it's turned, by its lowest
            // corner over where its middle is.)
            let live = |site: &mut Site, tool: Option<Brush>, frames: usize| {
                if let Some(brush) = tool {
                    site.w.resource_mut::<SpawnSettings>().chosen = Spawnable::Brush(brush);
                    site.w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
                }
                let mut deepest = 0.0f32;
                for _ in 0..frames {
                    site.w.resource_mut::<Props>().physics.step(1.0 / 60.0);
                    site.frames(1);
                    let (p, rot) = site.w.resource::<Props>().physics.pose(body).unwrap();
                    let low = (0..8).map(|k| (rot * (Vec3::new([-0.5, 0.5][k & 1], [-0.5, 0.5][(k >> 1) & 1], [-0.5, 0.5][k >> 2]))).y).fold(0.0, f32::min);
                    deepest = deepest.max(site.solid(p.x, p.z).unwrap() - (p.y + low));
                }
                site.w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Right);
                site.frames(1);
                (site.w.resource::<Props>().physics.pose(body).unwrap().0, deepest)
            };
            let (rested, _) = live(&mut site, None, 60);
            assert!((rested.y - at.y - 0.5).abs() < 0.03, "{name}: at rest at {rested}, over {at}");
            let (up, sunk) = live(&mut site, Some(Brush::Raise), 40);
            let (settled, _) = live(&mut site, None, 150);
            let ground = site.solid(settled.x, settled.z).unwrap();
            assert!(site.solid(at.x, at.z).unwrap() > at.y + 2.4, "{name}");
            // (On a slope, a crate's middle is a little further over the
            // ground straight under it than on the flat.)
            assert!(up.y > at.y + 1.5 && settled.y > ground + 0.3 && settled.y < ground + 1.0, "{name}: up to {up}, then at {settled} on ground at {ground}");
            assert!(sunk < 0.12, "{name}: {sunk} m into the rising ground");
            let (down, _) = live(&mut site, Some(Brush::Lower), 80);
            let (low, _) = live(&mut site, None, 200);
            let ground = site.solid(low.x, low.z).unwrap();
            assert!(low.y > ground + 0.3 && low.y < ground + 1.0 && low.y < settled.y.max(at.y + 0.6), "{name}: {down}, then at {low} on ground at {ground}");
        }
    }

    #[test]
    fn a_brush_does_nothing_lying_dead_but_from_the_free_camera() {
        // Lying dead, watched as it lies: the brush held does nothing. Off
        // with the free camera, looking from where the body did: it raises
        // the ground there.
        let mut site = maze_site();
        let at = site.aim();
        site.w.resource_mut::<Player>().dead = true;
        site.hold(Spawnable::Brush(Brush::Raise), 30);
        let dead = site.solid(at.x, at.z).unwrap();
        let mut free = crate::player::FreeCam::default();
        let p = site.w.resource::<Player>();
        (free.pos, free.yaw, free.pitch, free.frame) = (p.eye(), p.yaw, p.pitch, p.frame);
        site.w.resource_mut::<Player>().free = Some(free);
        site.hold(Spawnable::Brush(Brush::Raise), 30);
        let top = site.solid(at.x, at.z).unwrap();
        assert!((dead - at.y).abs() < 1e-3 && top > at.y + 1.5, "raised {} m lying dead, then {} m from the free camera", dead - at.y, top - at.y);
    }

    #[test]
    fn what_is_under_ground_is_told_from_what_is_under_a_roof() {
        // Under a maze's floor (its underside back to back with it, the two
        // cut each its own way once raised): under the ground, by so much.
        // Over it: not.
        let mut site = maze_site();
        let at = site.aim();
        site.hold(Spawnable::Brush(Brush::Raise), 30);
        let top = site.solid(at.x, at.z).unwrap();
        let mut world = site.w.resource_mut::<CollisionWorld>();
        for off in [Vec3::ZERO, Vec3::new(1.3, 0.0, -0.7), Vec3::new(-2.2, 0.0, 1.1)] {
            let p = at + off;
            let over = world.raycast_static(p + Vec3::Y * 50.0, p - Vec3::Y * 50.0).map(|(t, _)| p.y + 50.0 - 100.0 * t).unwrap();
            let found = buried(&mut world, Vec3::new(p.x, over - 1.0, p.z), Vec3::Y, true);
            assert!(found.is_some_and(|y| (y - over).abs() < 0.1), "{off}: under ground at {over}, found {found:?}");
            assert_eq!(buried(&mut world, Vec3::new(p.x, over + 0.6, p.z), Vec3::Y, true), None, "{off}");
        }
        assert!(top > at.y + 1.5);
        // Under a floor put up over the ground (a slab, with an underside
        // of its own well under its top): under a roof, not under ground;
        // inside the slab: in it.
        let (_, settings) = &grounds()[1];
        let mut site = self::site(settings);
        let at = site.aim();
        {
            let mut s = site.w.resource_mut::<SpawnSettings>();
            (s.span, s.thick, s.lift) = (Vec3::new(6.0, 3.0, 6.0), 0.5, 3.0);
        }
        assert_eq!(site.ask(Spawnable::Addition(Addition::Floor)), None);
        let mut world = site.w.resource_mut::<CollisionWorld>();
        for two_faced in [false, true] {
            assert_eq!(buried(&mut world, at + Vec3::Y * 1.0, Vec3::Y, two_faced), None);
            assert!(buried(&mut world, at + Vec3::Y * 3.25, Vec3::Y, two_faced).is_some_and(|y| (y - at.y - 3.5).abs() < 0.01));
            assert!(buried(&mut world, at - Vec3::Y * 1.0, Vec3::Y, two_faced).is_some_and(|y| (y - at.y).abs() < 0.01));
        }
        // And the ground a brush goes by: the floor at its own height or
        // nearest it, not the roof over it nor that roof's underside; from
        // up on the slab, the slab.
        for (level, found) in [(at.y, at.y), (at.y + 1.4, at.y), (at.y - 2.0, at.y), (at.y + 3.4, at.y + 3.5), (at.y + 5.0, at.y + 3.5)] {
            assert!(ground_at(&mut world, Frame::LEVEL, at.xz(), level, 4.0).is_some_and(|y| (y - found).abs() < 0.01), "from {level}: {:?}, not {found}", ground_at(&mut world, Frame::LEVEL, at.xz(), level, 4.0));
        }
        assert_eq!(ground_at(&mut world, Frame::LEVEL, at.xz(), at.y + 40.0, 4.0), None);
    }

    #[test]
    fn what_brushes_cut_of_a_great_flat_thing_is_kept_square_by_square() {
        // A terrain's base is two triangles as wide as the terrain, and a
        // brush moves it with the ground over it, cut as fine. Strokes
        // here and there: what's drawn of the base under each is in the
        // squares it's over, like the ground. (It was all kept in one
        // square's mesh, the first: every touch went over all that had
        // ever been cut of it, wherever, and sent it to be drawn again.
        // The more ground reshaped, the slower every touch.)
        let (_, settings) = grounds().into_iter().next().unwrap();
        let mut site = site(&settings);
        (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (4.0, 4.0);
        let mut hills = Vec::new();
        for turn in 0..4 {
            site.w.resource_mut::<Player>().yaw += 0.9 * turn as f32;
            let at = site.aim();
            let base = site.drawn_between(at.x, at.z).unwrap().0;
            site.hold(Spawnable::Brush(Brush::Raise), 16);
            hills.push((at, base));
        }
        let edits = site.w.resource::<Edits>();
        let mut cut = 0;
        for ((tile, _), drawn) in edits.tiles.iter().filter(|(key, _)| key.0 != reshape::REST) {
            let (lo, hi) = (tile.as_vec2() * TILE, (*tile + IVec2::ONE).as_vec2() * TILE);
            assert!(drawn.span.0.cmpge(lo - TILE).all() && drawn.span.1.cmple(hi + TILE).all(), "the square at {lo} has what reaches from {} to {}", drawn.span.0, drawn.span.1);
            cut += drawn.buf.indices.len() / 3;
        }
        // (What's kept apart is what's left of the base beyond the squares
        // taken: little, next to what's been cut under the brushes.)
        let rest: usize = edits.tiles.iter().filter(|(key, _)| key.0 == reshape::REST).map(|(_, t)| t.buf.indices.len() / 3).sum();
        assert!(rest > 0 && rest * 8 < cut, "{rest} triangles kept apart, {cut} in squares");
        // The base under each hill went up with it, drawn where it's
        // solid; and it's still there beyond them, as it was.
        for &(at, base) in &hills {
            let (low, under) = (site.drawn_between(at.x, at.z).unwrap().0, Vec3::new(at.x, -400.0, at.z));
            let solid = site.w.resource_mut::<CollisionWorld>().raycast_static(under, under + Vec3::Y * 800.0).map(|(t, _)| -400.0 + 800.0 * t).unwrap();
            assert!(low > base + 0.9 && (low - solid).abs() < 5e-3, "the base at {at}: drawn at {low}, solid at {solid}, was at {base}");
        }
        for (x, z) in [(60.0, 60.0), (40.0, 12.0), (30.0, 30.0), (100.0, 110.0)] {
            assert!(hills.iter().all(|(at, _)| at.xz().distance(Vec2::new(x, z)) > 6.0));
            assert!((site.drawn_between(x, z).unwrap().0 - hills[0].1).abs() < 1e-3, "the base at {x}, {z}: {:?}", site.drawn_between(x, z));
        }
    }

    #[test]
    fn the_simulations_world_keeps_up_with_a_brush_only_where_something_goes_by_it() {
        // A brush held on open ground with nothing about: the simulation's
        // world isn't made again under it frame after frame (the plots
        // that changed wait; making them again is most of what a touch
        // would cost).
        let (_, settings) = grounds().into_iter().next().unwrap();
        let mut site = site(&settings);
        let at = site.aim();
        (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (4.0, 3.0);
        site.w.resource_mut::<SpawnSettings>().chosen = Spawnable::Brush(Brush::Raise);
        site.w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
        site.frames(10);
        let held = site.census().2;
        assert!(held >= 4, "{held} plots waiting");
        // With a crate lying there, they're made again as they change:
        // none wait, and the crate goes up with the ground and stays on
        // it.
        let crate_at = Vec3::new(at.x + 1.0, site.solid(at.x + 1.0, at.z).unwrap() + 0.31, at.z);
        let b = site.w.resource_mut::<Props>().physics.add(crate::physics::Shape::Box(Vec3::splat(0.3)), crate::physics::Stuff::Wood, crate_at, Quat::IDENTITY);
        // (Those further off that the first touch changed, cutting the
        // terrain's base across, still wait their turn: one a frame.)
        for frame in 0..40 {
            site.frames(1);
            let (waiting, by) = (&site.w.resource::<Edits>().waiting, physics::plot_of(&[crate_at; 3]));
            assert!(waiting.len() <= held.saturating_sub(frame + 1) && !waiting.iter().any(|plot| (*plot - by).abs().max_element() <= 1), "frame {frame}: {waiting:?} waiting, the crate over {by}");
            site.w.resource_mut::<Props>().physics.step(1.0 / 60.0);
        }
        let (on, ground) = (site.w.resource::<Props>().physics.pose(b).unwrap().0, site.solid(at.x + 1.0, at.z).unwrap());
        assert!(ground > crate_at.y + 1.0 && on.y > ground && on.y < ground + 0.6 && on.xz().distance(crate_at.xz()) < 1.0, "the crate's at {on}, the ground under it at {ground}");
        // The crate gone, they wait again; the brush let go, they're made
        // again over the next few frames.
        site.w.resource_mut::<Props>().physics.remove(b);
        site.frames(3);
        assert!(site.census().2 >= 4);
        site.w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Right);
        site.frames(1 + held.div_ceil(SPARE.1));
        assert_eq!(site.census().2, 0);
        let top = site.solid(at.x, at.z).unwrap();
        assert!(site.rests(at.x, top, at.z));
    }

    #[test]
    fn a_stroke_done_is_tidied_into_fewer_triangles_the_same_surface_and_taken_back_whole() {
        // A maze's floor (a few great polygons) raised under a brush moved
        // along it: once the button's let go, what's drawn of the squares
        // reshaped and what's solid there are in far fewer triangles, as
        // high everywhere as they were; and the stroke's taken back as it
        // ever was.
        let mut site = maze_site();
        (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (3.0, 2.0);
        site.w.resource_mut::<Player>().pitch = -0.5;
        let at = site.aim();
        let points: Vec<(f32, f32)> = Site::about(at, 4.0).into_iter().filter(|(x, z)| site.solid(*x, *z).is_some() && site.drawn(*x, *z).is_some()).collect();
        let before: Vec<f32> = points.iter().map(|(x, z)| site.solid(*x, *z).unwrap()).collect();
        assert!(points.len() > 80);
        let counts = |site: &mut Site| {
            let drawn: usize = site.w.resource::<Edits>().tiles.values().map(|t| t.buf.indices.as_chunks::<3>().0.iter().filter(|t| t[0] != t[1]).count()).sum();
            let mut world = site.w.resource_mut::<CollisionWorld>();
            (drawn, solid_about(&mut world, at - Vec3::new(8.0, 100.0, 8.0), at + Vec3::new(8.0, 100.0, 8.0)).len())
        };
        site.w.resource_mut::<SpawnSettings>().chosen = Spawnable::Brush(Brush::Raise);
        site.w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
        for _ in 0..24 {
            site.w.resource_mut::<Player>().yaw += 0.01;
            site.frames(1);
        }
        let held = counts(&mut site);
        let raised: Vec<(f32, f32)> = points.iter().map(|(x, z)| (site.solid(*x, *z).unwrap(), site.drawn(*x, *z).unwrap())).collect();
        site.w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Right);
        site.frames(1);
        let let_go = counts(&mut site);
        assert!(held.0 > 1000 && let_go.0 * 3 < held.0 * 2 && let_go.1 * 3 < held.1 * 2, "{held:?} drawn and solid while held, {let_go:?} let go");
        assert!(raised.iter().zip(&before).any(|(now, was)| now.0 > was + 0.3));
        for ((x, z), was) in points.iter().zip(&raised) {
            let (solid, drawn) = (site.solid(*x, *z).unwrap(), site.drawn(*x, *z).unwrap());
            assert!((solid - was.0).abs() < 2e-3 && (drawn - was.1).abs() < 2e-3, "at {x}, {z}: solid {solid} (was {}), drawn {drawn} (was {})", was.0, was.1);
        }
        site.take_back();
        site.frames(2);
        for ((x, z), was) in points.iter().zip(&before) {
            let (solid, drawn) = (site.solid(*x, *z).unwrap(), site.drawn(*x, *z).unwrap());
            assert!((solid - was).abs() < 1e-3 && (drawn - was).abs() < 1e-3, "taken back, at {x}, {z}: {solid}, drawn {drawn}, was {was}");
        }
    }

    #[test]
    fn flattening_levels_to_where_the_stroke_began_and_smoothing_wears_a_bump_down() {
        let (_, settings) = &grounds()[0];
        let mut site = site(settings);
        (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (6.0, 6.0);
        let at = site.aim();
        // A bump raised, then smoothed: lower in the middle, and no
        // steeper anywhere.
        site.w.resource_mut::<SpawnSettings>().brush = 2.5;
        site.hold(Spawnable::Brush(Brush::Raise), 40);
        let bump = site.solid(at.x, at.z).unwrap();
        site.w.resource_mut::<SpawnSettings>().brush = 6.0;
        let steepest = |site: &mut Site| Site::about(at, 5.0).iter().map(|(x, z)| (site.solid(*x, *z).unwrap() - site.solid(*x + 0.5, *z).unwrap()).abs()).fold(0.0, f32::max);
        let steep = steepest(&mut site);
        site.hold(Spawnable::Brush(Brush::Smooth), 90);
        let worn = site.solid(at.x, at.z).unwrap();
        assert!(bump > at.y + 3.0 && worn < bump - 0.8 && worn > at.y, "from {bump} to {worn} (the ground's at {})", at.y);
        assert!(steepest(&mut site) < steep * 0.7, "{} then {steep}", steepest(&mut site));
        // Flattened from beside the bump: all within the brush's middle
        // brought to the height the stroke began at.
        site.w.resource_mut::<Player>().pitch = -0.2;
        let begun = site.aim();
        site.hold(Spawnable::Brush(Brush::Flatten), 150);
        for (x, z) in Site::about(begun, 2.5) {
            let (y, drawn) = (site.solid(x, z).unwrap(), site.drawn(x, z).unwrap());
            // (What's drawn within a few millimetres of what's solid: the
            // strokes before left the two tidied each in its own
            // triangles, and a brush that levels moves each corner by
            // where it is itself.)
            assert!((y - begun.y).abs() < 0.01 && (drawn - y).abs() < 8e-3, "at {x}, {z}: {y} (drawn at {drawn}), not {}", begun.y);
        }
    }

    #[test]
    fn a_wall_is_levelled_and_worn_down_like_a_bump_in_the_ground() {
        // A maze's wall is a step in the ground: its top three metres
        // right over the floor at its foot. A brush that levels brings
        // both to the height its stroke began at; one that smooths, the
        // top down and the floor by it up. (Top and foot moved as one,
        // being one over the other: the wall stood as tall as ever, and
        // where one of them was found for the ground and the other moved
        // by it, spikes went up out of the floor and the walls.)
        for brush in [Brush::Flatten, Brush::Smooth] {
            for turn in [0.8, 2.4] {
                let mut site = maze_site();
                site.w.resource_mut::<Player>().yaw += turn;
                (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (4.0, 3.0);
                let at = site.aim();
                let about = |site: &mut Site, reach: f32| -> Vec<(f32, f32)> { Site::about(at, reach).into_iter().filter_map(|(x, z)| site.solid(x, z).zip(site.drawn(x, z))).collect() };
                let high = |all: &[(f32, f32)]| all.iter().fold(f32::MIN, |high, (solid, drawn)| high.max(*solid).max(*drawn));
                assert!((high(&about(&mut site, 1.5)) - 3.0).abs() < 1e-3 && at.y < 0.5, "{brush:?}, turned {turn}: a wall by {at}");
                site.hold(Spawnable::Brush(brush), 160);
                // Nothing's gone up over the walls' tops or down under
                // the floor, drawn or solid.
                let all = about(&mut site, 4.5);
                let within = |y: f32| y > -0.01 && y < 3.01;
                assert!(all.len() > 30 && all.iter().all(|(solid, drawn)| within(*solid) && within(*drawn)), "{brush:?}, turned {turn}: {:?}", all.iter().find(|(solid, drawn)| !(within(*solid) && within(*drawn))));
                // (Nor any corner of a wall's face, which stands on edge
                // and isn't found from above.)
                let handles: Vec<Handle<Mesh>> = site.w.query::<&Mesh3d>().iter(&site.w).map(|m| m.0.clone()).collect();
                let meshes = site.w.resource::<Assets<Mesh>>();
                let corners = handles.iter().filter_map(|h| meshes.get(h)?.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()).flatten();
                let highest = corners.fold(f32::MIN, |high, p| high.max(p[1]));
                assert!(highest < 3.01, "{brush:?}, turned {turn}: a corner drawn at {highest}");
                let middle = about(&mut site, 1.5);
                let level = |y: f32| (y - at.y).abs() < 0.03;
                match brush {
                    Brush::Flatten => assert!(middle.iter().all(|(solid, drawn)| level(*solid) && level(*drawn)), "turned {turn}: not all at {}: {:?}", at.y, middle.iter().find(|(solid, drawn)| !(level(*solid) && level(*drawn)))),
                    _ => assert!(high(&middle) < 2.5, "turned {turn}: still {} high", high(&middle)),
                }
            }
        }
    }

    #[test]
    fn a_cut_takes_a_ball_out_of_the_ground_and_is_put_back() {
        for (name, settings) in grounds() {
            let mut site = site(&settings);
            site.w.resource_mut::<SpawnSettings>().brush = 3.0;
            let at = site.aim();
            assert_eq!(site.ask(Spawnable::Cut), None, "{name}");
            // A hole 3 m about: nothing solid or drawn in the middle of it
            // (down to whatever's under it, if anything is), the ground as
            // it was beyond.
            for (x, z) in Site::about(at, 6.0) {
                let far = Vec2::new(x, z).distance(at.xz());
                let (solid, drawn) = (site.solid(x, z), site.drawn(x, z));
                if far < 2.3 {
                    assert!(solid.is_none_or(|y| y < at.y - 1.0) && drawn.is_none_or(|y| y < at.y - 1.0), "{name}: {far} m off, solid {solid:?}, drawn {drawn:?}");
                } else if far > 3.6 {
                    assert!(solid.is_some_and(|y| (y - at.y).abs() < 1.5) && drawn.is_some_and(|y| (y - solid.unwrap()).abs() < 0.02), "{name}: {far} m off, solid {solid:?}, drawn {drawn:?}");
                }
            }
            assert_eq!(site.census().3, 1);
            site.take_back();
            for (x, z) in Site::about(at, 6.0) {
                let (solid, drawn) = (site.solid(x, z), site.drawn(x, z));
                assert!(solid.is_some_and(|y| (y - at.y).abs() < 1.5) && drawn.is_some_and(|y| (y - solid.unwrap()).abs() < 0.02), "{name}: back, solid {solid:?}, drawn {drawn:?}");
            }
            // Up at the sky, there's nothing to cut.
            site.w.resource_mut::<Player>().pitch = 1.2;
            assert_eq!(site.ask(Spawnable::Cut).as_deref(), Some("Nothing there"), "{name}");
        }
    }

    #[test]
    fn a_piece_dragged_out_is_as_wide_and_as_high_as_its_dragged() {
        let (_, settings) = &grounds()[1];
        let mut site = site(settings);
        let at = site.aim();
        let (eye, dir) = site.w.resource::<Player>().sight();
        let across = dir.cross(Vec3::Y).normalize();
        // The button down where the crosshair is; let go with it on the
        // ground 3 m to the right of there and 2 m further off.
        let away = Vec3::new(dir.x, 0.0, dir.z).normalize();
        let drag = |site: &mut Site, piece: Addition, to: Vec3| {
            let mut s = site.w.resource_mut::<SpawnSettings>();
            (s.span, s.thick, s.mat, s.dragged) = (Vec3::new(4.0, 3.0, 4.0), 0.4, Mat::Brick, Some((eye, dir)));
            let mut player = site.w.resource_mut::<Player>();
            let way = (to - eye).normalize();
            player.place(eye, way);
            player.pitch = way.y.asin();
            assert!(player.sight().1.dot(way) > 0.9999);
            assert_eq!(site.ask(Spawnable::Addition(piece)), None);
            let plan = site.w.resource::<Edits>().pieces.last().unwrap().plan;
            // (Out of the way of the next.)
            site.take_back();
            assert!(site.w.resource::<Edits>().pieces.is_empty());
            plan
        };
        let floor = drag(&mut site, Addition::Floor, at + across * 3.0 + away * 2.0);
        assert!((floor.size.x - 3.0).abs() < 0.03 && (floor.size.z - 2.0).abs() < 0.03 && floor.size.y == 3.0, "{:?}", floor.size);
        // From where it began to where it was let go, square to the view
        // as it began.
        let level = |p: Vec3| Vec3::new(p.x, 0.0, p.z);
        assert!(level(floor.middle()).distance(level(at + across * 1.5 + away * 1.0)) < 0.05 && (floor.rot() * Vec3::X).dot(across) > 0.999, "{floor:?}");
        // The other way, and nearer: a block as high as the options have
        // it, standing on the ground. A wall has no length to drag: as
        // wide as it's dragged across.
        let block = drag(&mut site, Addition::Block, at - across * 2.0 - away * 1.5);
        assert!((block.size - Vec3::new(2.0, 3.0, 1.5)).abs().max_element() < 0.03 && block.middle().distance(at - across * 1.0 - away * 0.75 + Vec3::Y * 1.5) < 0.05, "{block:?}");
        // A wall runs from where it began to where it was let go,
        // whichever way that is (it has no length to drag).
        let wall = drag(&mut site, Addition::Wall, at + across * 4.0 + away * 3.0);
        let along = (across * 4.0 + away * 3.0).normalize();
        assert!((wall.size.x - 5.0).abs() < 0.03 && wall.size.y == 3.0 && level(wall.middle()).distance(level(at + along * 2.5)) < 0.05, "{wall:?}");
        assert!((wall.rot() * Vec3::X).dot(along) > 0.999, "{wall:?}");
        let pillar = drag(&mut site, Addition::Pillar, at + across * 0.8 + away * 3.0);
        assert!((pillar.size.x - 0.8).abs() < 0.03 && (pillar.rot() * Vec3::X).dot(across) > 0.999, "{pillar:?}");
        // On the grid: a corner on the half metres, as many across and away.
        site.w.resource_mut::<SpawnSettings>().snap = true;
        let floor = drag(&mut site, Addition::Floor, at + across * 3.2 + away * 2.2);
        let (right, ahead) = (floor.rot() * Vec3::X, floor.rot() * Vec3::NEG_Z);
        let corner = floor.middle() - right * (floor.size.x * 0.5) - ahead * (floor.size.z * 0.5);
        let on_grid = |v: f32| ((v / GRID).round() * GRID - v).abs() < 1e-3;
        assert!(on_grid(floor.size.x) && on_grid(floor.size.z) && floor.size.x >= 2.5 && on_grid(corner.x) && on_grid(corner.z), "{floor:?} {corner}");
    }

    #[test]
    fn pieces_are_put_up_as_part_of_the_world_and_taken_down_again() {
        let (_, settings) = &grounds()[1];
        let mut site = site(settings);
        let at = site.aim();
        {
            let mut s = site.w.resource_mut::<SpawnSettings>();
            (s.span, s.thick, s.mat) = (Vec3::new(4.0, 3.0, 4.0), 0.4, Mat::Brick);
        }
        // A wall where the crosshair points: stood on the ground there,
        // across the view; solid, drawn, counted as spawned.
        assert_eq!(site.ask(Spawnable::Addition(Addition::Wall)), None);
        let top = site.solid(at.x, at.z).unwrap();
        assert!((top - at.y - 3.0).abs() < 0.01 && (site.drawn(at.x, at.z).unwrap() - top).abs() < 0.01, "{top}");
        let walls = |site: &mut Site| site.w.query::<&Spawned>().iter(&site.w).filter(|s| s.0 == Spawnable::Addition(Addition::Wall)).count();
        assert_eq!((site.census().0, walls(&mut site)), (1, 1));
        let (eye, dir) = site.w.resource::<Player>().sight();
        let across = dir.cross(Vec3::Y).normalize();
        assert!(site.solid(at.x + across.x * 1.8, at.z + across.z * 1.8).unwrap() > at.y + 2.9 && site.solid(at.x + across.x * 2.3, at.z + across.z * 2.3).unwrap() < at.y + 0.1);
        assert!(site.w.resource_mut::<CollisionWorld>().raycast_static(eye, eye + dir * 30.0).is_some_and(|(t, _)| 30.0 * t < eye.distance(at) - 0.1));
        // The simulation has it: a crate dropped on top of it comes to rest
        // there.
        assert!(site.rests(at.x, top, at.z) && site.census().2 == 0);
        // Erased: gone from all of them (the crate lands on the ground),
        // and Z puts it back; taken back in turn, it's gone again.
        assert_eq!(site.ask(Spawnable::Erase), None);
        assert!((site.solid(at.x, at.z).unwrap() - at.y).abs() < 0.01 && (site.drawn(at.x, at.z).unwrap() - at.y).abs() < 0.01);
        assert_eq!((site.census().0, walls(&mut site)), (0, 0));
        assert!(site.rests(at.x, at.y, at.z));
        assert_eq!(site.ask(Spawnable::Erase).as_deref(), Some("Erase: right click a piece you've put up"));
        site.take_back();
        assert!((site.solid(at.x, at.z).unwrap() - top).abs() < 0.01 && site.census().0 == 1 && walls(&mut site) == 1);
        assert!(site.rests(at.x, top, at.z));
        site.take_back();
        assert!((site.solid(at.x, at.z).unwrap() - at.y).abs() < 0.01 && site.census().0 == 0 && walls(&mut site) == 0);
        // Where the player stands, there's no room for one.
        site.w.resource_mut::<Player>().pitch = -1.5;
        assert_eq!(site.ask(Spawnable::Addition(Addition::Block)).as_deref(), Some("You're in the way"));
        // A new world: nothing's been changed of it.
        site.w.resource_mut::<Player>().pitch = -0.25;
        site.ask(Spawnable::Addition(Addition::Pillar));
        assert_eq!(site.census().0, 1);
        site.w.resource_mut::<CurrentWorld>().generation_ms = 1.0;
        site.frames(1);
        assert_eq!(site.census(), (0, 0, 0, 0));
    }

    /// A world of one smooth ball `r` in radius about the origin; in a
    /// hollow one of `shell`, if it's given.
    fn ball_site(r: f32, shell: Option<f32>) -> Site {
        use procedural::{PlanetoidSettings, Shell};
        let kind = if shell.is_some() { Shell::Sphere } else { Shell::None };
        let planetoids = PlanetoidSettings { count: 1, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, bridges: false, size: r, shell: kind, shell_radius: shell.unwrap_or(110.0), shell_bumps: 0.0, ..default() };
        site(&ProcSettings { kind: Kind::Planetoids, planetoids, vehicles: false, ..default() })
    }

    impl Site {
        /// The player flying at `eye`, upright as `up` has it there,
        /// facing `ahead` (as near as it's across) and looking down by
        /// `pitch`.
        fn stand(&mut self, eye: Vec3, up: Vec3, ahead: Vec3, pitch: f32) {
            let mut player = self.w.resource_mut::<Player>();
            (player.mode, player.pos, player.frame) = (MoveMode::Fly, eye, Frame::upright(up));
            (player.yaw, player.pitch) = (player.frame.yaw(ahead), pitch);
        }

        /// How far from `from` towards `to` what's solid is; none:
        /// nothing's in the way.
        fn solid_along(&mut self, from: Vec3, to: Vec3) -> Option<f32> {
            self.w.resource_mut::<CollisionWorld>().raycast_static(from, to).map(|(t, _)| t * from.distance(to))
        }

        /// How far from `from` towards `to` what's drawn is.
        fn drawn_along(&mut self, from: Vec3, to: Vec3) -> Option<f32> {
            let handles: Vec<Handle<Mesh>> = self.w.query::<&Mesh3d>().iter(&self.w).map(|m| m.0.clone()).collect();
            let meshes = self.w.resource::<Assets<Mesh>>();
            let (o, dir, most) = (from.as_dvec3(), (to - from).normalize().as_dvec3(), from.distance(to) as f64);
            let mut nearest: Option<f64> = None;
            for mesh in handles.iter().filter_map(|h| meshes.get(h)) {
                let (Some(positions), Some(Indices::U32(indices))) = (mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()), mesh.indices()) else { continue };
                for t in indices.as_chunks::<3>().0.iter().filter(|t| t[0] != t[1]) {
                    let [a, b, c] = t.map(|i| Vec3::from_array(positions[i as usize]).as_dvec3());
                    let (e1, e2) = (b - a, c - a);
                    let p = dir.cross(e2);
                    let det = e1.dot(p);
                    if det.abs() < 1e-12 {
                        continue;
                    }
                    let q = (o - a).cross(e1);
                    let (u, v, t) = ((o - a).dot(p) / det, dir.dot(q) / det, e2.dot(q) / det);
                    if u >= -1e-7 && v >= -1e-7 && u + v <= 1.0 + 1e-7 && t > 0.0 && t <= most {
                        nearest = Some(nearest.map_or(t, |n| n.min(t)));
                    }
                }
            }
            nearest.map(|t| t as f32)
        }

        /// How far out from the origin the ground is along `way`, as solid
        /// and as drawn, looking in from `from` out along it (m from the
        /// origin).
        fn out_along(&mut self, way: Vec3, from: f32) -> (f32, f32) {
            let (outside, to) = (way * from, way * (from * 0.1));
            let solid = self.solid_along(outside, to).expect("solid ground");
            let drawn = self.drawn_along(outside, to).expect("drawn ground");
            (from - solid, from - drawn)
        }

        fn nodes(&self) -> Vec<Vec3> {
            match &self.w.resource::<CurrentWorld>().level {
                Level::Procedural(w) => w.nav.nodes.clone(),
                _ => unreachable!(),
            }
        }
    }

    #[test]
    fn on_a_ball_a_brush_raises_the_ground_out_from_its_middle_on_top_on_its_side_and_under_it() {
        // Stood on top of a ball, on its side and under it, looking at the
        // ground a few metres off. Raised for twenty frames at 3 m/s, the
        // ground there is that much further out from the ball's middle,
        // drawn where it's solid; the far side of the ball's as it was;
        // the ways there went out with it, and none elsewhere moved. Taken
        // back, it's all as it was; lowered, the ground's nearer.
        let r = 16.0;
        let mut site = ball_site(r, None);
        (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (3.0, 3.0);
        for (up, ahead) in [(Vec3::Y, Vec3::NEG_Z), (Vec3::X, Vec3::Z), (Vec3::NEG_Y, Vec3::X), (Vec3::new(-0.3, -0.5, 0.8).normalize(), Vec3::Y)] {
            site.stand(up * (r + 1.7), up, ahead, -0.6);
            let at = site.aim();
            let way = at.normalize();
            let ((was, shown), far) = (site.out_along(way, r + 20.0), site.out_along(-way, r + 20.0));
            assert!((was - r).abs() < 0.05 && (shown - was).abs() < 1e-3, "{up}: the ground's {was} out, drawn {shown}");
            let nodes = site.nodes();
            site.hold(Spawnable::Brush(Brush::Raise), 20);
            let (now, drawn) = site.out_along(way, r + 20.0);
            assert!((now - was - 20.0 * 3.0 * 0.016).abs() < 0.08 && (drawn - now).abs() < 1e-3, "{up}: up from {was} to {now}, drawn {drawn}");
            assert_eq!(site.out_along(-way, r + 20.0), far, "{up}: the far side");
            let moved: Vec<(Vec3, Vec3)> = nodes.iter().copied().zip(site.nodes()).filter(|(a, b)| a != b).collect();
            assert!(!moved.is_empty() && moved.iter().all(|(a, b)| (b - a).normalize().dot(way) > 0.9 && a.dot(way) > 0.0), "{up}: {} ways moved", moved.len());
            assert!(moved.iter().any(|(a, b)| a.distance(at) < 2.0 && b.length() - a.length() > 0.5), "{up}: the ways under the brush stayed");
            site.take_back();
            assert_eq!(site.out_along(way, r + 20.0).0, was, "{up}: taken back");
            assert_eq!(site.nodes(), nodes);
            site.hold(Spawnable::Brush(Brush::Lower), 20);
            let (sunk, drawn) = site.out_along(way, r + 20.0);
            assert!(sunk < was - 0.8 && (drawn - sunk).abs() < 1e-3, "{up}: down from {was} to {sunk}");
            site.take_back();
        }
    }

    #[test]
    fn on_a_ball_what_rests_on_rising_ground_rides_up_on_it_and_what_is_under_ground_is_set_on_top() {
        // A crate on the side of a ball (put there, not dropped: here what
        // the simulation does is left out), under the brush: raised, it's
        // still on the ground, and that's further out; a pit dug there,
        // the crate set down in it, and the pit taken back: the crate's on
        // the ground that came back up over it, not in it.
        let r = 16.0;
        let mut site = ball_site(r, None);
        (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (3.0, 3.0);
        site.stand(Vec3::X * (r + 1.7), Vec3::X, Vec3::Z, -0.6);
        let at = site.aim();
        let up = at.normalize();
        let turned = Quat::from_rotation_arc(Vec3::Y, up);
        let body = site.w.resource_mut::<Props>().physics.add(crate::physics::Shape::Box(Vec3::splat(1.0)), crate::physics::Stuff::Crate, at + up * 0.51, turned);
        let over = |site: &mut Site| {
            let p = site.w.resource::<Props>().physics.pose(body).unwrap().0;
            let ground = site.out_along(p.normalize(), r + 20.0).0;
            (p, p.length() - ground)
        };
        site.hold(Spawnable::Brush(Brush::Raise), 25);
        let (p, off) = over(&mut site);
        assert!(p.length() > at.length() + 0.5 + 0.9 && off > 0.45 && off < 0.6, "the crate's at {p}, {off} over the ground");
        let raised = site.out_along(up, r + 20.0).0;
        site.hold(Spawnable::Brush(Brush::Lower), 50);
        let bottom = site.out_along(up, r + 20.0).0;
        assert!(bottom < raised - 1.0 && bottom < at.length() - 0.3, "{bottom}, from {raised}");
        site.w.resource_mut::<Props>().physics.place(body, up * (bottom + 0.51), turned);
        // (And the player, walking, beside it in the pit: down in it as far
        // as the ground's to come up over it.)
        let beside = (up * (bottom + 0.3) + turned * Vec3::Z * 1.0).normalize();
        let pit = site.out_along(beside, r + 20.0).0;
        site.w.resource_mut::<Player>().pos = beside * (pit + 0.1);
        site.w.resource_mut::<Player>().mode = MoveMode::Walk;
        site.take_back();
        let (p, off) = over(&mut site);
        assert!(off > 0.45 && off < 0.6 && (p.length() - raised - 0.5).abs() < 0.1, "the crate's at {p}, {off} over the ground");
        let (at, ground) = (site.w.resource::<Player>().pos, site.out_along(beside, r + 20.0).0);
        assert!(at.normalize().distance(beside) < 1e-4 && (at.length() - ground - HALF - RADIUS - 0.02).abs() < 0.01 && ground > pit + 0.2, "the player's at {at}, the ground {ground} out, the pit was {pit}");
    }

    #[test]
    fn on_a_ball_flattening_levels_the_ground_round_it_and_smoothing_wears_a_bump_down() {
        // A bump raised on the side of a ball; then flattened from beside
        // it: all within the brush's middle as high over the ball as the
        // ground was where the stroke began (round it, as round as it
        // is). Another bump, smoothed: lower in the middle, and no lower
        // than the ball.
        let r = 16.0;
        let mut site = ball_site(r, None);
        site.stand(Vec3::X * (r + 1.7), Vec3::X, Vec3::Z, -0.6);
        let bump = site.aim();
        (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (2.0, 4.0);
        site.hold(Spawnable::Brush(Brush::Raise), 30);
        let high = site.out_along(bump.normalize(), r + 20.0).0;
        assert!(high > r + 1.5, "{high}");
        site.w.resource_mut::<Player>().pitch = -0.45;
        let begun = site.aim();
        let level = site.w.resource::<CollisionWorld>().pull.height(begun);
        (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (4.0, 6.0);
        site.hold(Spawnable::Brush(Brush::Flatten), 150);
        let frame = Frame::upright(begun.normalize());
        let mut middle = 0;
        for k in 0..40 {
            let off = Vec2::from_angle(k as f32 * 0.9) * (k as f32 * 0.05);
            let way = (begun + frame.out(Vec3::new(off.x, 0.0, off.y))).normalize();
            let (solid, drawn) = site.out_along(way, r + 20.0);
            assert!((solid - r - level).abs() < 0.04 && (drawn - solid).abs() < 1e-3, "{off}: {} over the ball, not {level}", solid - r);
            middle += 1;
        }
        assert!(middle == 40 && (site.out_along(bump.normalize(), r + 20.0).0 - r - level).abs() < 0.04, "the bump's still {} high", site.out_along(bump.normalize(), r + 20.0).0 - r);
        site.w.resource_mut::<Player>().yaw += 1.5;
        let at = site.aim();
        (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (2.0, 4.0);
        site.hold(Spawnable::Brush(Brush::Raise), 30);
        let peak = site.out_along(at.normalize(), r + 20.0).0;
        (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (5.0, 6.0);
        site.hold(Spawnable::Brush(Brush::Smooth), 90);
        let worn = site.out_along(at.normalize(), r + 20.0).0;
        assert!(peak > r + 1.5 && worn < peak - 0.5 && worn > r - 0.05, "from {peak} to {worn}");
    }

    #[test]
    fn on_a_ball_a_cut_takes_a_ball_out_of_its_side_and_is_put_back() {
        // Under the ball and on its side: a hole 2 m about where the
        // crosshair is, drawn as it's solid, and closed (a ball of ground
        // is ground all through, though there's nothing drawn or solid of
        // it but its outside); the ground beside as it was. Z: back.
        let r = 16.0;
        let mut site = ball_site(r, None);
        site.w.resource_mut::<SpawnSettings>().brush = 2.0;
        for (up, ahead) in [(Vec3::NEG_Y, Vec3::X), (Vec3::Z, Vec3::Y)] {
            site.stand(up * (r + 1.7), up, ahead, -0.6);
            let at = site.aim();
            let frame = Frame::upright(at.normalize());
            let beside = (at + frame.out(Vec3::X) * 3.5).normalize();
            let (was, aside) = (site.out_along(at.normalize(), r + 20.0), site.out_along(beside, r + 20.0));
            assert_eq!(site.ask(Spawnable::Cut), None, "{up}");
            let (solid, drawn) = (site.solid_along(at.normalize() * (r + 20.0), at * 0.2), site.drawn_along(at.normalize() * (r + 20.0), at * 0.2));
            let down = |y: Option<f32>| y.is_some_and(|y| (21.6..22.3).contains(&y));
            assert!(down(solid) && down(drawn), "{up}: down to {solid:?} and {drawn:?}");
            assert_eq!(site.out_along(beside, r + 20.0), aside, "{up}");
            site.take_back();
            assert_eq!(site.out_along(at.normalize(), r + 20.0), was, "{up}: not back");
        }
    }

    #[test]
    fn inside_a_hollow_ball_a_brush_raises_the_ground_towards_its_middle() {
        // Stood on the inside of a hollow ball, on its side: raised, the
        // ground there comes in towards the middle, and the wall across
        // the ball from it is where it was.
        let shell = 60.0;
        let mut site = ball_site(8.0, Some(shell));
        (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (3.0, 3.0);
        site.stand(Vec3::X * (shell - 1.7), Vec3::NEG_X, Vec3::Z, -0.6);
        let at = site.aim();
        let way = at.normalize();
        assert!((at.length() - shell).abs() < 0.1, "{at}");
        // (Looked at from inside: from halfway out, outwards.)
        let out = |site: &mut Site, way: Vec3| site.solid_along(way * (shell * 0.5), way * (shell * 1.5)).map(|d| shell * 0.5 + d).unwrap();
        let (was, across) = (out(&mut site, way), out(&mut site, -way));
        site.hold(Spawnable::Brush(Brush::Raise), 20);
        let now = out(&mut site, way);
        assert!((was - now - 20.0 * 3.0 * 0.016).abs() < 0.08, "from {was} in to {now}");
        assert_eq!(out(&mut site, -way), across);
    }

    /// How long a frame of a brush held takes (the tools' and the
    /// simulation's world kept up with it), on level terrain and on a
    /// planetoid: held still, then swept slowly round. (`cargo test --
    /// --ignored how_long_a_touch --nocapture`.)
    #[test]
    #[ignore]
    fn how_long_a_touch_of_a_brush_takes() {
        let made = |name: &str| match name {
            "level terrain" => site(&ProcSettings { kind: Kind::Terrain, terrain: TerrainSettings { size: 128.0, height: 3.0, water: 0.0, trees: 0.0, ..default() }, vehicles: false, ..default() }),
            "a ball" => {
                let mut ball = ball_site(16.0, None);
                ball.stand(Vec3::Y * 17.7, Vec3::Y, Vec3::NEG_Z, -0.5);
                ball
            }
            _ => {
                let mut planets = site(&ProcSettings { kind: Kind::Planetoids, vehicles: false, ..default() });
                let start = planets.w.resource::<Player>().pos;
                let up = planets.w.resource::<CollisionWorld>().pull.up(start);
                planets.stand(start + up * 0.5, up, up.any_orthonormal_vector(), -0.5);
                planets
            }
        };
        // (A smooth ball has nothing to smooth.)
        for (name, brush) in [("level terrain", Brush::Raise), ("level terrain", Brush::Smooth), ("a ball", Brush::Raise), ("planetoids", Brush::Raise), ("planetoids", Brush::Smooth)] {
            let mut site = made(name);
            (site.w.resource_mut::<SpawnSettings>().brush, site.w.resource_mut::<SpawnSettings>().strength) = (4.0, 4.0);
            {
                site.w.resource_mut::<SpawnSettings>().chosen = Spawnable::Brush(brush);
                site.w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
                let mut times = Vec::new();
                for frame in 0..120 {
                    if frame >= 60 {
                        site.w.resource_mut::<Player>().yaw += 0.015;
                    }
                    let now = bevy::platform::time::Instant::now();
                    site.frames(1);
                    times.push(now.elapsed().as_secs_f64() * 1000.0);
                }
                site.w.resource_mut::<ButtonInput<MouseButton>>().release(MouseButton::Right);
                site.frames(1);
                let mean = |t: &[f64]| t.iter().sum::<f64>() / t.len() as f64;
                let tris: usize = site.w.resource::<Edits>().tiles.values().map(|t| t.buf.indices.len() / 3).sum();
                println!("{name}, {brush:?}: first {:.1} ms, held still {:.2} ms, swept {:.2} ms (most {:.1}); {tris} triangles drawn apart", times[0], mean(&times[5..60]), mean(&times[60..]), times[60..].iter().copied().fold(0.0, f64::max));
            }
        }
    }

    #[test]
    fn on_a_ball_a_piece_stands_out_along_the_upright_where_its_put_and_is_taken_down() {
        // A wall put up on the side of a ball and under it, and stairs:
        // each stood on the ground where the crosshair is, along the
        // ball's up there (a wall's top three metres out over the ground),
        // across the view about it; erased, it's gone.
        let r = 16.0;
        let mut site = ball_site(r, None);
        {
            let mut s = site.w.resource_mut::<SpawnSettings>();
            (s.span, s.thick, s.mat) = (Vec3::new(4.0, 3.0, 4.0), 0.4, Mat::Brick);
        }
        for (up, ahead) in [(Vec3::X, Vec3::Z), (Vec3::NEG_Y, Vec3::X), (Vec3::new(0.2, -0.6, -0.7).normalize(), Vec3::Y)] {
            site.stand(up * (r + 1.7), up, ahead, -0.6);
            let at = site.aim();
            let there = at.normalize();
            assert_eq!(site.ask(Spawnable::Addition(Addition::Wall)), None, "{up}");
            let plan = site.w.resource::<Edits>().pieces.last().unwrap().plan;
            let (eye, dir) = site.w.resource::<Player>().sight();
            assert!(plan.up().dot(there) > 0.999 && plan.base.distance(at) < 0.1, "{up}: {plan:?} at {at}");
            assert!((plan.rot() * Vec3::X).dot(dir).abs() < 0.05, "{up}: not across the view");
            // (Its underside clear of the ground the crosshair's on, which
            // is a little aslant: a few centimetres over it.)
            let top = 10.0 - site.solid_along(at + there * 10.0, at - there).unwrap();
            assert!(top > 2.99 && top < 3.15 && site.solid_along(eye, eye + dir * 20.0).is_some_and(|d| d < eye.distance(at) - 0.1), "{up}: its top's {top} out");
            assert_eq!(site.ask(Spawnable::Erase), None, "{up}");
            assert!((10.0 - site.solid_along(at + there * 10.0, at - there).unwrap()).abs() < 0.05 && site.census().0 == 0, "{up}: still up");
            // Stairs climb away from where they're put, along the up there.
            assert_eq!(site.ask(Spawnable::Addition(Addition::Stairs)), None, "{up}");
            let plan = site.w.resource::<Edits>().pieces.last().unwrap().plan;
            let away = plan.rot() * Vec3::NEG_Z;
            let rise = |site: &mut Site, along: f32| {
                let foot = plan.middle() - plan.up() * plan.half().y + away * along;
                10.0 - site.solid_along(foot + plan.up() * 10.0, foot).unwrap()
            };
            let (low, high) = (rise(&mut site, -1.0), rise(&mut site, 1.0));
            assert!(plan.up().dot(there) > 0.999 && high > low + 1.0, "{up}: from {low} to {high}");
            site.take_back();
        }
    }
}
