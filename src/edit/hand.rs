//! The building tools as they're worked. What's to be put up shows where
//! it'd go before it's there: the thing itself, seen through ([`Ghost`]),
//! red where it can't be. Pieces are drawn to those already up, by
//! [`crate::procedural::snap`], and a piece in the spawn tool's hand is
//! turned, raised, made taller, and what's put up copied, without going
//! back to the menu ([`steer`]).
//!
//! What's up can be moved, painted, made whole where it's been blown or cut
//! into, and taken down: a piece at a time, or all that's joined on to it
//! with the sprint key held ([`Edits::picked`]). Each is a piece (or
//! several) in place of another, and so is taking that back
//! ([`Undo::Changed`]): the piece that was there is then put back to the
//! last triangle ([`Taken`]), so that what was done to it before can be
//! taken back too. A piece with holes in it keeps them wherever it's moved
//! to and whatever it's painted ([`Kept`]).
//!
//! And several pieces go up at once as a blueprint, one of those there are
//! to begin with ([`crate::procedural::kits`]) or one of the player's own:
//! what they've copied, which can be kept under a name from one run to the
//! next ([`Library`]).

use std::path::PathBuf;
use std::sync::Arc;

use bevy::light::{NotShadowCaster, NotShadowReceiver};

use super::*;
use crate::input::Action;
use crate::procedural::additions::{MATS, mat_name, tint};
use crate::procedural::kits;
use crate::spawn::Hole;

/// How it's turned at a press (radians) and raised at a step of the wheel
/// (m), with "grid align" on, and without.
const TURNS: (f32, f32) = (TURN, TURN / 3.0);
const RAISED: (f32, f32) = (GRID, GRID * 0.5);
/// Pieces this near each other (m) are joined.
const JOINED: f32 = 0.03;
/// No more pieces than this are taken as one thing, or kept in a blueprint.
pub(crate) const MANY: usize = 400;
/// A blueprint longer than this away (m) goes from the crosshair on, not
/// about it.
const LONG: f32 = 3.0;

/// A piece as it's kept while it isn't up: how it's planned; and if it
/// isn't as it was built any more (there are holes in it), what there is of
/// it.
#[derive(Clone)]
pub(super) struct Kept {
    pub(super) plan: Plan,
    marred: Option<Arc<Marred>>,
}

/// What there is of a piece with holes in it, where it stood (as `plan`
/// has it): what's drawn of it, and what's solid, with the colour of what's
/// bare of that.
struct Marred {
    plan: Plan,
    meshes: Vec<(Mat, MeshBuf)>,
    solid: Vec<([Vec3; 3], Option<[f32; 4]>)>,
}

/// What a piece is built of: what's drawn, what's solid, and the colours
/// of what's bare.
type Makings = (Vec<(Mat, MeshBuf)>, Vec<[Vec3; 3]>, Vec<Option<[f32; 4]>>);

impl Kept {
    pub(super) fn of(plan: Plan) -> Kept {
        Kept { plan, marred: None }
    }

    pub(super) fn is_marred(&self) -> bool {
        self.marred.is_some()
    }

    /// All there is of it, where it's planned.
    pub(super) fn build(&self) -> Makings {
        let Some(marred) = &self.marred else {
            let built = self.plan.build();
            let bare = vec![None; built.collision.len()];
            return (built.meshes, built.collision, bare);
        };
        // From where it stood to where it's to; and from the colour it was
        // to the one it's to be.
        let (was, now) = (&marred.plan, &self.plan);
        let still = was.base == now.base && was.yaw == now.yaw && was.tilt == now.tilt;
        let turn = now.rot() * was.rot().inverse();
        let at = |p: Vec3| if still { p } else { now.base + turn * (p - was.base) };
        let (from, to) = (tint(was.mat), tint(now.mat));
        let dye = [to.red / from.red, to.green / from.green, to.blue / from.blue];
        let meshes = marred.meshes.iter().map(|(mat, buf)| {
            let mut buf = buf.clone();
            if !still {
                buf.positions.iter_mut().for_each(|p| *p = at(Vec3::from_array(*p)).to_array());
                buf.normals.iter_mut().for_each(|n| *n = (turn * Vec3::from_array(*n)).to_array());
            }
            if was.mat != now.mat {
                buf.colors.iter_mut().for_each(|c| (0..3).for_each(|k| c[k] *= dye[k]));
            }
            (if *mat == was.mat { now.mat } else { *mat }, buf)
        });
        // (What's bare is of what it's made of now, as light or as dark.)
        let (inside, out) = (bites::inside_of(was.mat).to_linear(), bites::inside_of(now.mat).to_linear());
        let bare = |c: [f32; 4]| if was.mat == now.mat { c } else { [c[0] / inside.red * out.red, c[1] / inside.green * out.green, c[2] / inside.blue * out.blue, c[3]] };
        (meshes.collect(), marred.solid.iter().map(|(t, _)| t.map(at)).collect(), marred.solid.iter().map(|(_, c)| c.map(bare)).collect())
    }
}

/// A piece out of the world that can be put back just as it was: with what
/// was solid of it there, and the colour of what of that was bare.
pub struct Taken {
    piece: Piece,
    marred: bool,
    solid: Vec<(u32, [Vec3; 3], Option<[f32; 4]>)>,
}

impl Taken {
    /// It as it's kept, to be put up elsewhere or otherwise.
    fn kept(&self, meshes: &Assets<Mesh>) -> Kept {
        let marred = self.marred.then(|| {
            Arc::new(Marred {
                plan: self.piece.plan,
                meshes: self.piece.meshes.iter().filter_map(|(mesh, mat)| Some((*mat, bites::buf_of(meshes.get(mesh)?)?))).collect(),
                solid: self.solid.iter().map(|(_, tri, color)| (*tri, *color)).collect(),
            })
        });
        Kept { plan: self.piece.plan, marred }
    }
}

/// What's been picked up by the "Move" tool: its pieces as they're to be
/// put down (about the middle of its underside), and as they were.
pub(super) struct Carried {
    parts: Vec<Kept>,
    was: Vec<Taken>,
}

/// Where a blueprint goes: its origin there, turned `yaw` about the upright
/// there (`tilt`: [`Plan::tilt`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stand {
    pub at: Vec3,
    pub yaw: f32,
    pub tilt: Quat,
}

impl Edits {
    /// Which of the pieces up are joined to piece number `from` of them, by
    /// touching it, or one that touches it, and so on; it first.
    fn joined(&self, from: usize) -> Vec<usize> {
        let places: Vec<Place> = self.pieces.iter().map(|p| place_of(&p.plan)).collect();
        let reach: Vec<f32> = places.iter().map(|p| p.half.length()).collect();
        let (mut found, mut left) = (vec![from], (0..places.len()).filter(|k| *k != from).collect::<Vec<_>>());
        let mut k = 0;
        while k < found.len() && found.len() < MANY {
            let (a, r) = (places[found[k]], reach[found[k]]);
            left.retain(|&i| {
                let on = a.middle.distance(places[i].middle) <= r + reach[i] + JOINED && a.meets(&places[i], JOINED);
                if on {
                    found.push(i);
                }
                !on
            });
            k += 1;
        }
        found.truncate(MANY);
        found
    }

    /// The piece the crosshair's on (which of those up); with `whole`, and
    /// all that's joined to it. None, with it on none.
    pub(super) fn picked(&self, world: &mut CollisionWorld, player: &Player, whole: bool) -> Vec<usize> {
        let id = pointed(world, player).and_then(|(_, tri)| self.piece_of(world, tri)).map(|p| p.id);
        let Some(k) = id.and_then(|id| self.pieces.iter().position(|p| p.id == id)) else { return Vec::new() };
        if whole { self.joined(k) } else { vec![k] }
    }

    /// Where the pieces up are that something put up in `held` could be
    /// drawn to.
    pub(super) fn near(&self, held: &Place) -> Vec<Place> {
        let reach = held.half.length() + held.reach() * 2.0;
        self.pieces.iter().map(|p| place_of(&p.plan)).filter(|p| p.middle.distance_squared(held.middle) <= (reach + p.half.length()).powi(2)).collect()
    }

    /// Something's picked up to be moved.
    pub(super) fn carrying(&self) -> bool {
        self.carried.is_some()
    }
}

/// How something held about `point` (what the crosshair's on) that takes up
/// `held` is turned to be square to the nearest of `near`; none, if there's
/// none by it, or it's turned further from it than `most`.
pub(super) fn square(held: &Place, point: Vec3, near: &[Place], most: f32) -> Option<Quat> {
    let reach = held.reach() + held.half.x.max(held.half.z);
    let off = |p: &Place| {
        let l = p.rot.inverse() * (point - p.middle);
        l.distance(l.clamp(-p.half, p.half))
    };
    let (by, nearest) = near.iter().map(|p| (off(p), p)).min_by(|a, b| a.0.total_cmp(&b.0))?;
    if by > reach { None } else { snap::squared(held.rot, nearest.rot, most) }
}

/// Whether something can't go into the box `place`, and why: the player's
/// there, or something that moves.
pub(super) fn blocked(place: &Place, world: &CollisionWorld, player: &Player) -> Option<&'static str> {
    let obb = Obb { pos: place.middle, rot: place.rot, half: place.half, vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 1.0, form: Form::Cuboid };
    if !player.clear_of(&obb) {
        Some("You're in the way")
    } else if physics::overlaps_boxes(world, &obb) {
        Some("Something's in the way")
    } else {
        None
    }
}

/// Where `parts` (a blueprint: about the middle of its underside, its front
/// towards +z) would go put down where the crosshair points, as a piece
/// would ([`planned`]): its front to the view, turned and raised as `s`
/// says, drawn to what's there; and if it can't go there, why.
pub(crate) fn stand(parts: &[Plan], s: &SpawnSettings, edits: &Edits, world: &mut CollisionWorld, player: &Player) -> Option<(Stand, Option<&'static str>)> {
    if parts.is_empty() {
        return None;
    }
    let (lo, hi) = kits::bounds(parts);
    let (half, off) = ((hi - lo) * 0.5, (lo + hi) * 0.5);
    let aimed = crate::spawn::aim_through(world, player.sight());
    let frame = world.pull.frame(aimed.point);
    let facing = if aimed.map.is_same() { player.frame.facing(player.yaw) } else { aimed.map.dir(player.frame.facing(player.yaw)) };
    let yaw = frame.yaw(facing) + s.turn;
    let yaw = if s.snap { (yaw / TURN).round() * TURN } else { yaw };
    let level = frame.level();
    let up = if level { Vec3::Y } else { frame.up() };
    let lay = |rot: Quat| {
        let reach: f32 = (0..3).map(|i| half[i] * (rot * Vec3::AXES[i]).dot(aimed.normal).abs()).sum();
        let mut middle = aimed.point + aimed.normal * reach + up * s.lift;
        // (Something long, on the ground: from the crosshair on.)
        if half.z * 2.0 > LONG && aimed.normal.dot(up) > 0.7 {
            middle += rot * Vec3::NEG_Z * half.z;
        }
        Place { middle, rot, half }
    };
    let mut held = lay(frame.turned(yaw));
    let near = if s.magnet { edits.near(&held) } else { Vec::new() };
    let drawn = square(&held, aimed.point, &near, 0.7).map(lay).and_then(|held| snap::fit(&held, (false, false), &near, s.snap.then_some(GRID)));
    match drawn {
        Some(place) => held = place,
        None if s.snap => {
            let on = |v: f32| (v / GRID).round() * GRID;
            let l = if level { held.middle } else { frame.local(held.middle) };
            let l = Vec3::new(on(l.x), l.y, on(l.z));
            held.middle = if level { l } else { frame.out(l) };
        }
        None => {}
    }
    let (tilt, yaw) = pose(held.rot, level);
    let stand = Stand { at: held.middle - held.rot * off, yaw, tilt };
    let why = kits::placed(parts, stand.at, yaw, tilt).iter().find_map(|p| blocked(&place_of(p), world, player));
    Some((stand, why))
}

/// `rot` as a piece has it ([`Plan::tilt`], [`Plan::yaw`]).
pub(super) fn pose(rot: Quat, level: bool) -> (Quat, f32) {
    if level { (Quat::IDENTITY, Frame::LEVEL.yaw(rot * Vec3::NEG_Z)) } else { (rot, 0.0) }
}

/// What's put up at once by what's picked, as it's drawn up, if it's a
/// blueprint (or what's being moved).
pub(super) fn drawn_up(kind: Spawnable, s: &SpawnSettings, edits: &Edits) -> Option<Vec<Kept>> {
    match kind {
        Spawnable::Kit(kit) => Some(kit.plans(s.mat).into_iter().map(Kept::of).collect()),
        Spawnable::Blueprint => Some(s.blueprint.iter().cloned().map(Kept::of).collect()),
        Spawnable::Move => edits.carried.as_ref().map(|c| c.parts.clone()),
        _ => None,
    }
}

/// `parts` put down at `stand`: what draws each.
#[allow(clippy::too_many_arguments)]
pub(super) fn put_down(edits: &mut Edits, parts: &[Kept], stand: Stand, world: &mut CollisionWorld, current: &mut CurrentWorld, assets: &MazeAssets, commands: &mut Commands, meshes: &mut Assets<Mesh>) -> Vec<Entity> {
    let plans: Vec<Plan> = parts.iter().map(|p| p.plan).collect();
    let up = kits::placed(&plans, stand.at, stand.yaw, stand.tilt);
    let roots = parts.iter().zip(&up).map(|(part, plan)| put_back(edits, &Kept { plan: *plan, marred: part.marred.clone() }, world, assets, commands, meshes)).collect();
    let (lo, hi) = kits::bounds(&up);
    grow(current, lo, hi);
    roots
}

/// The world reaches at least from `lo` to `hi`, now that there's something
/// put up there.
pub(super) fn grow(current: &mut CurrentWorld, lo: Vec3, hi: Vec3) {
    if let Level::Procedural(w) = &mut current.level {
        (w.min, w.max) = (w.min.min(lo), w.max.max(hi));
    }
}

/// Pieces `which` of those up out of the world, in that order.
fn taken(edits: &mut Edits, which: &[usize], world: &mut CollisionWorld, commands: &mut Commands) -> Vec<Taken> {
    let ids: Vec<u32> = which.iter().map(|k| edits.pieces[*k].id).collect();
    let out = ids.into_iter().filter_map(|id| {
        let k = edits.pieces.iter().position(|p| p.id == id)?;
        let marred = edits.pieces[k].marred(world);
        let solid = edits.pieces[k].tris.iter().filter(|i| !world.removed(**i)).map(|i| (*i, world.tri(*i), edits.raw.get(i).map(|r| r.color))).collect();
        let piece = edits.take_down(k, world);
        commands.entity(piece.root).try_despawn();
        Some(Taken { piece, marred, solid })
    });
    out.collect()
}

/// Pieces that were taken out of the world, back just as they were (each
/// drawn by a new entity: whatever's been done that spoke of the one that
/// drew it speaks of that now).
pub(super) fn restore(edits: &mut Edits, was: Vec<Taken>, history: &mut [Undo], world: &mut CollisionWorld, assets: &MazeAssets, commands: &mut Commands) {
    for Taken { mut piece, solid, .. } in was {
        edits.unsettle(solid.iter().map(|t| &t.1));
        for (i, tri, color) in &solid {
            world.set_triangle(*i, *tri);
            match color {
                Some(color) if !edits.raw.contains_key(i) => edits.lay_bare(*i, tri, *color),
                _ => edits.stirred(*i),
            }
        }
        let root = stand_up(edits, &piece.plan, &piece.meshes, assets, commands);
        for entry in history.iter_mut() {
            if let Undo::Spawned(_, things) | Undo::Changed { now: things, .. } = entry {
                things.iter_mut().filter(|e| **e == piece.root).for_each(|e| *e = root);
            }
        }
        piece.root = root;
        edits.pieces.push(piece);
    }
}

/// "the wall", or "7 pieces".
fn counted(was: &[Taken]) -> String {
    match was {
        [one] => format!("the {}", one.piece.plan.kind.name().to_lowercase()),
        all => format!("{} pieces", all.len()),
    }
}

/// One of these tools used, `kind`, at a click: what to say about it.
/// (`whole`: on everything joined to what it's on.)
#[allow(clippy::too_many_arguments)]
pub(super) fn used(edits: &mut Edits, settings: &mut SpawnSettings, kind: Spawnable, whole: bool, world: &mut CollisionWorld, current: &mut CurrentWorld, built: &mut Built, draw: &mut Draw, player: &Player) -> Option<String> {
    let parts = drawn_up(kind, settings, edits);
    if let Some(parts) = parts {
        // A blueprint, or what's being moved: down it goes.
        let plans: Vec<Plan> = parts.iter().map(|p| p.plan).collect();
        let Some((stand, why)) = stand(&plans, settings, edits, world, player) else {
            return Some(crate::input::worded("Nothing copied yet: with a building tool in hand, {build_copy} copies the piece the crosshair's on ({sprint} too: all that's joined to it)"));
        };
        if let Some(why) = why {
            return Some(why.to_string());
        }
        let now = put_down(edits, &parts, stand, world, current, built.assets, draw.commands, draw.meshes);
        match edits.carried.take() {
            Some(carried) => {
                settings.carrying = None;
                crate::spawn::remember(&mut settings.history, Undo::Changed { now, was: carried.was, what: "Moved it back" });
            }
            None => crate::spawn::remember(&mut settings.history, Undo::Spawned(kind, now)),
        }
        return None;
    }
    let mut which = edits.picked(world, player, whole);
    if kind == Spawnable::Mend {
        which.retain(|k| edits.pieces[*k].marred(world));
        if which.is_empty() {
            return mended(edits, world, built, player);
        }
    }
    if which.is_empty() {
        let what = match kind {
            Spawnable::Erase => "Erase: {alt} a piece you've put up",
            Spawnable::Paint => "Paint: {alt} a piece you've put up",
            _ => "Move: {alt} a piece you've put up, then where it's to go",
        };
        return Some(crate::input::worded(what));
    }
    let was = taken(edits, &which, world, draw.commands);
    let mut changed = |edits: &mut Edits, history: &mut Vec<Undo>, was: Vec<Taken>, to: &dyn Fn(Kept) -> Kept, what: &'static str| {
        let now = was.iter().map(|t| put_back(edits, &to(t.kept(draw.meshes)), world, built.assets, draw.commands, draw.meshes)).collect();
        crate::spawn::remember(history, Undo::Changed { now, was, what });
    };
    match kind {
        Spawnable::Erase => {
            let note = (was.len() > 1).then(|| format!("Took down {}", counted(&was)));
            crate::spawn::remember(&mut settings.history, Undo::Changed { now: Vec::new(), was, what: "Put it back up" });
            note
        }
        Spawnable::Move => {
            let plans: Vec<Plan> = was.iter().map(|t| t.piece.plan).collect();
            // (Its front as the first piece's: a wall's own, a slope's low
            // end.)
            let about = kits::drawn_up(&plans, plans[0].yaw);
            let parts = was.iter().zip(about).map(|(t, plan)| Kept { plan, ..t.kept(draw.meshes) }).collect();
            settings.carrying = Some(counted(&was));
            edits.carried = Some(Carried { parts, was });
            edits.lifted = edits.lifted.wrapping_add(1);
            None
        }
        Spawnable::Paint => {
            let mat = settings.mat;
            changed(edits, &mut settings.history, was, &|k| Kept { plan: Plan { mat, ..k.plan }, ..k }, "Painted it back");
            None
        }
        _ => {
            let note = format!("Mended {}", counted(&was));
            changed(edits, &mut settings.history, was, &|k| Kept::of(k.plan), "Unmended it");
            Some(note)
        }
    }
}

/// The building of rooms the crosshair's on made whole, if there's a hole
/// in it: what to say about that. (Not to be taken back.)
fn mended(edits: &mut Edits, world: &mut CollisionWorld, built: &mut Built, player: &Player) -> Option<String> {
    let tag = pointed(world, player).and_then(|(_, tri)| world.tag(tri)).filter(|t| (crate::rooms::TAG..crate::trees::TAG).contains(t));
    let k = tag.map(|t| (t - crate::rooms::TAG) as usize);
    let stood = k.and_then(|k| built.standing.as_deref_mut()?.0.get_mut(k)).filter(|s| !s.bites.is_empty());
    match (stood, k) {
        (Some(stood), Some(k)) => {
            stood.bites.clear();
            edits.rebuilds.push(k);
            Some("Mended the building".to_string())
        }
        _ => Some(crate::input::worded("Mend: {alt} a piece or a building with a hole in it")),
    }
}

/// What's being moved put back where it was, or let go of for good
/// (`forget`: everything's been cleared away).
pub(super) fn put_away(edits: &mut Edits, forget: bool, history: &mut [Undo], world: &mut CollisionWorld, assets: &MazeAssets, commands: &mut Commands) {
    if let Some(carried) = edits.carried.take().filter(|_| !forget) {
        restore(edits, carried.was, history, world, assets, commands);
    }
}

/// Whether the wheel is the tool's own while it's in the spawn tool's hand
/// ([`steer`]).
pub(crate) fn wheeled(kind: Spawnable, s: &SpawnSettings) -> bool {
    match kind {
        Spawnable::Addition(_) | Spawnable::Kit(_) | Spawnable::Blueprint | Spawnable::Brush(_) | Spawnable::Cut | Spawnable::Paint => true,
        Spawnable::Move => s.carrying.is_some(),
        _ => false,
    }
}

/// Whether it's something that's put up: turned, raised, drawn to what's
/// there.
pub(crate) fn puts_up(kind: Spawnable, s: &SpawnSettings) -> bool {
    match kind {
        Spawnable::Addition(_) | Spawnable::Kit(_) | Spawnable::Blueprint => true,
        Spawnable::Move => s.carrying.is_some(),
        _ => false,
    }
}

/// What a step of the wheel does with the tool in hand (and with the sprint
/// key held): for the line of help.
pub(crate) fn wheel_does(kind: Spawnable, s: &SpawnSettings) -> Option<(&'static str, Option<&'static str>)> {
    if !wheeled(kind, s) {
        return None;
    }
    Some(match kind {
        Spawnable::Addition(piece) => ("higher / lower", Some(if piece.has_height() { "taller / shorter" } else { "thicker / thinner" })),
        Spawnable::Brush(_) => ("wider / narrower", Some("stronger / weaker")),
        Spawnable::Cut if s.hole == Hole::Ball => ("bigger / smaller", None),
        Spawnable::Cut => ("wider / narrower", Some("taller / shorter")),
        Spawnable::Paint => ("what it's painted", None),
        _ => ("higher / lower", None),
    })
}

/// How big what's to be put up is, how high up it goes and how far round
/// it's turned, and what it's drawn to: for the player to see as they
/// change them.
pub(crate) fn state(kind: Spawnable, s: &SpawnSettings) -> Option<String> {
    let mut said = Vec::new();
    match kind {
        Spawnable::Addition(piece) => {
            let (w, h, l) = (s.span.x, if piece.has_height() { s.span.y } else { s.thick }, if piece.has_length() { s.span.z } else { s.thick });
            said.push(match piece {
                Addition::Pillar | Addition::Fence => format!("{w:.2} × {h:.2} m"),
                _ => format!("{w:.2} × {h:.2} × {l:.2} m"),
            });
            said.push(mat_name(s.mat).to_string());
        }
        Spawnable::Kit(_) => said.push(mat_name(s.mat).to_string()),
        Spawnable::Blueprint if s.blueprint.is_empty() => return Some("nothing copied yet".to_string()),
        Spawnable::Blueprint => said.push(format!("{} pieces", s.blueprint.len())),
        Spawnable::Paint => return Some(mat_name(s.mat).to_string()),
        Spawnable::Move => said.push(s.carrying.clone()?),
        Spawnable::Brush(_) => return Some(format!("{:.1} m · {:.1} m/s", s.brush, s.strength)),
        Spawnable::Cut if s.hole == Hole::Ball => return Some(format!("{:.1} m", s.brush)),
        Spawnable::Cut => return Some(format!("{:.2} × {:.2} m", s.opening.x, s.opening.y)),
        _ => return None,
    }
    if s.lift.abs() > 1e-3 {
        said.push(format!("{:.2} m {}", s.lift.abs(), if s.lift > 0.0 { "up" } else { "down" }));
    }
    let round = s.turn.to_degrees().rem_euclid(360.0).round() % 360.0;
    if round > 0.0 {
        said.push(format!("turned {round:.0}°"));
    }
    said.push(drawn_to(s).to_string());
    Some(said.join(" · "))
}

fn drawn_to(s: &SpawnSettings) -> &'static str {
    match (s.magnet, s.snap) {
        (true, true) => "magnet and grid",
        (true, false) => "magnet",
        (false, true) => "grid",
        (false, false) => "free",
    }
}

/// The tool in the spawn tool's hand worked without the menu: what's to be
/// put up turned, raised and lowered, made taller while it's dragged out
/// (or with the sprint key held); a brush or a hole made wider; what the
/// crosshair's on copied; the magnet and the grid turned on and off.
pub(crate) fn steer(
    keys: Keys,
    (game, player_settings, possession): (Res<GameState>, Res<PlayerSettings>, Res<Possession>),
    player: Res<Player>,
    mut settings: ResMut<SpawnSettings>,
    edits: Res<Edits>,
    mut world: ResMut<CollisionWorld>,
    mut wheel: Local<f32>,
) {
    let kind = settings.chosen;
    let mine = matches!(SpawnPage::of(kind), SpawnPage::Building | SpawnPage::Blueprints | SpawnPage::Terrain | SpawnPage::Rooms);
    let ours = mine && game.aiming() && crate::spawn::wielded(&player_settings, &player) && possession.creature.is_none() && player.seat.is_none() && !player.in_death_cam();
    if settings.steered != ours {
        settings.steered = ours;
        *wheel = 0.0;
    }
    if !ours {
        return;
    }
    let fast = keys.pressed(Action::Sprint);
    let steps = if wheeled(kind, &settings) { keys.steps(Action::BuildHigher, Action::BuildLower) } else { 0.0 };
    // (Whole steps of it: a touchpad's turns it by less.)
    *wheel += steps;
    let whole = wheel.trunc();
    *wheel -= whole;
    let (turned, grid, copied) = (keys.just_pressed(Action::BuildTurn), keys.just_pressed(Action::BuildGrid), keys.just_pressed(Action::BuildCopy));
    if whole == 0.0 && !(turned || grid || copied) {
        return;
    }
    let s = &mut *settings;
    if whole != 0.0 {
        stepped(s, kind, whole, fast);
    }
    if turned && puts_up(kind, s) {
        let by = if s.snap { TURNS.0 } else { TURNS.1 };
        s.turn = (s.turn + if fast { -by } else { by }).rem_euclid(std::f32::consts::TAU);
    }
    if grid && fast {
        (s.turn, s.lift) = (0.0, 0.0);
    } else if grid && puts_up(kind, s) {
        (s.magnet, s.snap) = match (s.magnet, s.snap) {
            (true, false) => (true, true),
            (true, true) => (false, true),
            (false, true) => (false, false),
            (false, false) => (true, false),
        };
    } else if grid {
        s.snap = !s.snap;
    }
    // (How it is now, by the crosshair for a moment.)
    s.note = state(kind, s).or_else(|| grid.then(|| if s.snap { "grid" } else { "free" }.to_string())).map(|said| (said, 1.2));
    if copied {
        let which = edits.picked(&mut world, &player, fast);
        let plans: Vec<Plan> = which.iter().map(|k| edits.pieces[*k].plan).collect();
        s.note = Some((copy(s, &plans, fast), 2.0));
    }
}

/// `steps` of the wheel (up, or down) with `kind` in hand.
fn stepped(s: &mut SpawnSettings, kind: Spawnable, steps: f32, fast: bool) {
    // (To the nearest whole number of them, so they stay round numbers.)
    let on = |v: f32, by: f32, (least, most): (f32, f32)| (((v / by).round() + steps) * by).clamp(least, most);
    let times = |v: f32, (least, most): (f32, f32)| (v * 1.12f32.powf(steps)).clamp(least, most);
    match kind {
        Spawnable::Addition(piece) if fast || s.pressed.is_some() => {
            let by = if s.snap { GRID } else { GRID * 0.5 };
            if piece.has_height() { s.span.y = on(s.span.y, by, (0.25, 40.0)) } else { s.thick = on(s.thick, 0.05, (0.05, 3.0)) }
        }
        Spawnable::Addition(_) | Spawnable::Kit(_) | Spawnable::Blueprint | Spawnable::Move => s.lift = on(s.lift, if s.snap { RAISED.0 } else { RAISED.1 }, (-4.0, 30.0)),
        Spawnable::Brush(_) if fast => s.strength = times(s.strength, (0.5, 20.0)),
        Spawnable::Cut if s.hole != Hole::Ball => {
            let k = fast as usize;
            s.opening[k] = on(s.opening[k], 0.1, (0.2, 20.0));
        }
        Spawnable::Brush(_) | Spawnable::Cut => s.brush = times(s.brush, (0.5, 30.0)),
        Spawnable::Paint => {
            let k = MATS.iter().position(|m| *m == s.mat).unwrap_or(0) as i32;
            s.mat = MATS[(k - steps as i32).rem_euclid(MATS.len() as i32) as usize];
        }
        _ => {}
    }
}

/// The pieces `plans` copied: one, as what's picked to put up next, as big
/// and of the same; several (or one, as `whole` asks), as the player's
/// blueprint. With "Paint" in hand, only what it's made of. What to say.
fn copy(s: &mut SpawnSettings, plans: &[Plan], whole: bool) -> String {
    let Some(first) = plans.first() else { return "Copy: point at a piece you've put up".to_string() };
    if s.chosen == Spawnable::Paint {
        s.mat = first.mat;
        return format!("Painting with {}", mat_name(s.mat).to_lowercase());
    }
    if whole {
        (s.blueprint, s.copied) = (Arc::new(kits::drawn_up(plans, first.yaw)), s.copied.wrapping_add(1));
        s.pick(Spawnable::Blueprint);
        return if plans.len() == 1 { "Copied 1 piece".to_string() } else { format!("Copied {} pieces", plans.len()) };
    }
    (s.mat, s.thick) = (first.mat, if first.kind.has_thickness() { first.thick } else { s.thick });
    // (What the piece hasn't got is left as it was.)
    s.span = Vec3::new(first.size.x, if first.kind.has_height() { first.size.y } else { s.span.y }, if first.kind.has_length() { first.size.z } else { s.span.z });
    s.pick(Spawnable::Addition(first.kind));
    format!("Copied the {}", first.kind.name().to_lowercase())
}

/// The player's own blueprints, by name, and where they're saved.
#[derive(Default)]
pub struct Library {
    pub kept: Vec<(String, Arc<Vec<Plan>>)>,
    file: Option<PathBuf>,
}

impl Library {
    /// No more than this many, their names no longer than this.
    pub const MOST: usize = 60;
    pub const NAME: usize = 32;

    /// Those saved in `file`, and saved there from now on.
    pub fn kept_in(file: PathBuf) -> Library {
        let kept = crate::minigames::saved(&file).map(|text| Library::read(&text)).unwrap_or_default();
        Library { kept, file: Some(file) }
    }

    /// Each one's name, and its pieces a line each under that.
    fn written(&self) -> String {
        self.kept.iter().map(|(name, plans)| format!("[{name}]\n{}", kits::written(plans))).collect()
    }

    fn read(text: &str) -> Vec<(String, Arc<Vec<Plan>>)> {
        let mut found: Vec<(String, String)> = Vec::new();
        for line in text.lines() {
            match line.trim().strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                Some(name) => found.push((Library::named(name), String::new())),
                None => found.last_mut().into_iter().for_each(|f| f.1.extend([line, "\n"])),
            }
        }
        let read = found.into_iter().map(|(name, lines)| (name, Arc::new(kits::read(&lines, MANY))));
        read.filter(|(name, plans)| !name.is_empty() && !plans.is_empty()).take(Library::MOST).collect()
    }

    /// `name` as it can be kept: on one line, not too long.
    fn named(name: &str) -> String {
        name.chars().filter(|c| !c.is_control() && !"[]".contains(*c)).take(Library::NAME).collect::<String>().trim().to_string()
    }

    /// `plans` kept as `name` (in place of any there was of that name): what
    /// to say about it.
    pub fn keep(&mut self, name: &str, plans: Arc<Vec<Plan>>) -> String {
        let name = Library::named(name);
        if name.is_empty() || plans.is_empty() {
            return "It needs a name".to_string();
        }
        match self.kept.iter().position(|k| k.0 == name) {
            Some(k) => self.kept[k].1 = plans,
            None if self.kept.len() >= Library::MOST => return format!("There's room for {} of them", Library::MOST),
            None => self.kept.push((name.clone(), plans)),
        }
        self.kept.sort_by_key(|k| k.0.to_lowercase());
        self.save().unwrap_or(format!("Kept “{name}”"))
    }

    pub fn drop(&mut self, k: usize) {
        if k < self.kept.len() {
            self.kept.remove(k);
            self.save();
        }
    }

    /// Saved, if there's anywhere to; if it couldn't be, that.
    fn save(&self) -> Option<String> {
        let file = self.file.as_ref()?;
        crate::minigames::save(file, &self.written()).err().map(|why| format!("Couldn't save it: {why}"))
    }
}

/// The player's own blueprints, as they were kept, as the game starts.
pub(crate) fn stock(mut settings: ResMut<SpawnSettings>) {
    let scripted = std::env::var_os("MAZE_PRESET").is_some();
    if let Some(file) = crate::minigames::Records::home().filter(|_| !scripted) {
        settings.library = Library::kept_in(file.with_file_name("blueprints.txt"));
    }
}

/// What's to be put up, as it'd be, seen through: what it is (so it's made
/// again only when that changes), what draws it, and what with.
#[derive(Resource, Default)]
pub(crate) struct Ghost {
    /// Where it's to be shown, and whether it can go there: put here by
    /// [`show`] each frame there's one.
    pub(super) shown: Option<(Stand, bool)>,
    /// What it's to be made of: a piece as it would be at the origin; or
    /// which blueprint it is, of what, and the how manyth thing moved.
    pub(super) of: Option<Of>,
    made: Option<Made>,
    looks: HashMap<usize, Handle<StandardMaterial>>,
    bad: Option<Handle<StandardMaterial>>,
}

/// A ghost as it was made: of what, its root, what draws each stuff it's of
/// under that, and whether it could go where it was then.
type Made = (Of, Entity, Vec<(Entity, Mat)>, bool);

#[derive(Clone, PartialEq)]
pub(super) enum Of {
    Piece(Plan),
    Several(Spawnable, Mat, u32),
}

/// What draws several pieces, all of it that's of one stuff as one mesh.
pub(crate) fn drawn(parts: impl Iterator<Item = Vec<(Mat, MeshBuf)>>) -> Vec<(Mat, MeshBuf)> {
    let mut bufs: Vec<(Mat, MeshBuf)> = Vec::new();
    for (mat, buf) in parts.flatten() {
        match bufs.iter_mut().find(|b| b.0 == mat) {
            Some((_, whole)) => reshape::append(whole, buf),
            None => bufs.push((mat, buf)),
        }
    }
    bufs
}

/// What draws the ghost.
#[derive(Component)]
pub(crate) struct Ghostly;

/// The ghost drawn where [`show`] has it this frame, or put out of sight.
#[allow(clippy::too_many_arguments)]
pub(crate) fn haunt(
    mut commands: Commands,
    mut ghost: ResMut<Ghost>,
    (settings, edits): (Res<SpawnSettings>, Res<Edits>),
    assets: Option<Res<MazeAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut looks: ResMut<Assets<StandardMaterial>>,
    mut roots: Query<(&mut Transform, &mut Visibility), With<Ghostly>>,
) {
    if ghost.shown.is_none() && ghost.made.is_none() {
        return;
    }
    let ghost = &mut *ghost;
    let (Some((stand, fine)), Some(of), Some(assets)) = (ghost.shown.take(), ghost.of.take(), assets) else {
        // (Nothing to show: what there was goes. There's no more to it than
        // to make it again, and nothing's then left to look after.)
        if let Some((_, root, ..)) = ghost.made.take() {
            commands.entity(root).try_despawn();
        }
        return;
    };
    let place = Transform { translation: stand.at, rotation: stand.tilt * Quat::from_rotation_y(stand.yaw), ..default() };
    let same = ghost.made.as_ref().is_some_and(|m| m.0 == of && roots.contains(m.1));
    let mut look = |mat: Mat, fine: bool| -> Handle<StandardMaterial> {
        if !fine {
            return ghost.bad.get_or_insert_with(|| looks.add(StandardMaterial { base_color: Color::srgba(1.0, 0.2, 0.15, 0.45), alpha_mode: AlphaMode::Blend, unlit: true, ..default() })).clone();
        }
        // (As the piece would look in a good light, wherever the sun is, but
        // seen through and a little green: to stand out from what's there.)
        ghost.looks.entry(mat as usize).or_insert_with(|| {
            let mut seen = looks.get(&assets.procedural[mat as usize]).cloned().unwrap_or_default();
            seen.base_color = Color::srgba(0.82, 1.0, 0.86, 0.68);
            (seen.alpha_mode, seen.unlit, seen.depth_bias) = (AlphaMode::Blend, true, 4.0);
            looks.add(seen)
        }).clone()
    };
    if !same {
        if let Some((_, root, ..)) = ghost.made.take() {
            commands.entity(root).try_despawn();
        }
        let parts = match &of {
            Of::Piece(plan) => vec![Kept::of(*plan)],
            Of::Several(kind, ..) => drawn_up(*kind, &settings, &edits).unwrap_or_default(),
        };
        let bufs = drawn(parts.iter().map(|p| p.build().0));
        let root = commands.spawn((MazeEntity, Ghostly, place, Visibility::default())).id();
        let made = bufs.into_iter().map(|(mat, buf)| {
            let looks = (Mesh3d(meshes.add(crate::models::into_mesh(buf))), MeshMaterial3d(look(mat, fine)));
            (commands.spawn((looks, NotShadowCaster, NotShadowReceiver, Transform::default(), ChildOf(root))).id(), mat)
        });
        ghost.made = Some((of, root, made.collect(), fine));
        return;
    }
    let Some((_, root, parts, was)) = &mut ghost.made else { return };
    if let Ok((mut tf, _)) = roots.get_mut(*root) {
        tf.set_if_neq(place);
    }
    if *was != fine {
        *was = fine;
        for (part, mat) in parts.iter() {
            commands.entity(*part).insert(MeshMaterial3d(look(*mat, fine)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::tests::{Site, grounds, maze_site, site};
    use bevy::ecs::system::RunSystemOnce;
    use bevy::input::mouse::AccumulatedMouseScroll;

    /// A brick wall, 4 m across, 3 high and 0.4 thick, stood at `at`.
    fn wall(at: Vec3, yaw: f32) -> Plan {
        Plan { kind: Addition::Wall, mat: Mat::Brick, size: Vec3::new(4.0, 3.0, 1.0), thick: 0.4, base: at, yaw, tilt: Quat::IDENTITY }
    }

    fn plans(site: &Site) -> Vec<Plan> {
        site.w.resource::<Edits>().pieces.iter().map(|p| p.plan).collect()
    }

    /// The player looking at `at` from `from`.
    fn look(site: &mut Site, from: Vec3, at: Vec3) {
        let mut player = site.w.resource_mut::<Player>();
        let way = (at - from).normalize();
        player.place(from, way);
        player.pitch = way.y.asin();
    }

    fn sprint(site: &mut Site, on: bool) {
        site.w.init_resource::<ButtonInput<KeyCode>>();
        let mut keys = site.w.resource_mut::<ButtonInput<KeyCode>>();
        if on { keys.press(KeyCode::ShiftLeft) } else { keys.release(KeyCode::ShiftLeft) }
    }

    /// Everything solid, as bits, in order: to be told the same by.
    fn solids(site: &Site) -> Vec<[[u32; 3]; 3]> {
        let world = site.w.resource::<CollisionWorld>();
        let mut all: Vec<_> = (0..world.triangles().len() as u32).filter(|i| !world.removed(*i)).map(|i| world.tri(i).map(|p| p.to_array().map(f32::to_bits))).collect();
        all.sort_unstable();
        all
    }

    /// On a flat floor: where the crosshair is, and the way across the view.
    fn flat() -> (Site, Vec3) {
        let mut site = maze_site();
        let at = site.aim();
        (site, at)
    }

    #[test]
    fn a_wall_put_up_by_another_goes_on_from_it_and_with_the_magnet_off_goes_where_its_put() {
        let (_, settings) = &grounds()[1];
        let mut site = site(settings);
        let at = site.aim();
        let (_, dir) = site.w.resource::<Player>().sight();
        let across = dir.cross(Vec3::Y).normalize();
        // One already there, turned a little from the view; the next aimed
        // at the ground a little short of (and off to a side of) where it'd
        // carry on from its end.
        let yaw = site.w.resource::<Player>().yaw + 0.2;
        let first = wall(at - across * 4.3, yaw);
        site.put_up(first);
        let along = first.rot() * Vec3::X;
        let end = first.base + along * 4.0;
        let eye = site.w.resource::<Player>().eye();
        look(&mut site, eye, end + along * 0.25 + first.rot() * Vec3::Z * 0.2);
        {
            let mut s = site.w.resource_mut::<SpawnSettings>();
            (s.span, s.thick, s.mat) = (Vec3::new(4.0, 3.0, 4.0), 0.4, Mat::Brick);
        }
        assert_eq!(site.ask(Spawnable::Addition(Addition::Wall)), None);
        let next = plans(&site)[1];
        assert!(next.base.distance(end) < 0.02 && (next.rot() * Vec3::X).dot(along).abs() > 0.9999, "{next:?}, not at {end}");
        site.take_back();
        site.w.resource_mut::<SpawnSettings>().magnet = false;
        assert_eq!(site.ask(Spawnable::Addition(Addition::Wall)), None);
        let free = plans(&site)[1];
        assert!(free.base.distance(end) > 0.2 && (free.rot() * Vec3::X).dot(along).abs() < 0.9999, "{free:?}");
        // Turned by hand, it's that far round from the view.
        site.take_back();
        site.w.resource_mut::<SpawnSettings>().turn = 0.5;
        assert_eq!(site.ask(Spawnable::Addition(Addition::Wall)), None);
        assert!((plans(&site)[1].yaw - free.yaw - 0.5).abs() < 1e-3);
    }

    #[test]
    fn a_holed_wall_is_moved_painted_and_mended_and_all_of_it_taken_back_to_the_last_triangle() {
        let (mut site, at) = flat();
        let eye = site.w.resource::<Player>().eye();
        let yaw = site.w.resource::<Player>().yaw;
        let bare = solids(&site);
        site.put_up(wall(at, yaw));
        let whole = solids(&site);
        look(&mut site, eye, at + Vec3::Y * 1.5);
        // A hole right through it, as big as a ball 0.7 m round.
        site.w.resource_mut::<SpawnSettings>().brush = 0.7;
        let through = |site: &mut Site, from: Vec3, to: Vec3| site.w.resource_mut::<CollisionWorld>().raycast_static(from, to).is_none();
        let ahead = Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
        let hole = at + Vec3::Y * 1.5;
        assert!(!through(&mut site, hole - ahead, hole + ahead));
        assert_eq!(site.ask(Spawnable::Cut), None);
        let holed = solids(&site);
        assert!(through(&mut site, hole - ahead, hole + ahead) && holed != whole);
        // Picked up: gone from the world; and with another tool picked,
        // back just as it was.
        look(&mut site, eye, at + Vec3::Y * 2.6);
        assert_eq!(site.ask(Spawnable::Move), None);
        assert_eq!(solids(&site), bare);
        assert_eq!(site.w.resource::<SpawnSettings>().carrying.as_deref(), Some("the wall"));
        site.w.resource_mut::<SpawnSettings>().chosen = Spawnable::Erase;
        site.frames(1);
        assert!(solids(&site) == holed && site.w.resource::<SpawnSettings>().carrying.is_none());
        // Picked up, and put down nearer: there with its hole.
        assert_eq!(site.ask(Spawnable::Move), None);
        let to = at - ahead * 1.0;
        look(&mut site, eye, to);
        assert_eq!(site.ask(Spawnable::Move), None);
        let moved = plans(&site)[0].base;
        assert!(site.census().0 == 1 && moved.xz().distance(to.xz()) < 0.05, "{moved}, not at {to}");
        let hole = moved + Vec3::Y * 1.5;
        assert!(through(&mut site, hole - ahead * 0.5, hole + ahead * 0.5) && !through(&mut site, hole + Vec3::Y * 1.2 - ahead * 0.5, hole + Vec3::Y * 1.2 + ahead * 0.5));
        let there = solids(&site);
        // Painted: of planks, its hole and all as it was.
        look(&mut site, eye, moved + Vec3::Y * 2.6);
        site.w.resource_mut::<SpawnSettings>().mat = Mat::Planks;
        assert_eq!(site.ask(Spawnable::Paint), None);
        assert!(plans(&site)[0].mat == Mat::Planks && solids(&site) == there);
        // Mended: whole, of planks still; and there's nothing more to mend.
        assert_eq!(site.ask(Spawnable::Mend).as_deref(), Some("Mended the wall"));
        assert!(!through(&mut site, hole - ahead * 0.5, hole + ahead * 0.5) && plans(&site)[0].mat == Mat::Planks);
        assert!(site.ask(Spawnable::Mend).unwrap().starts_with("Mend:"));
        // All of it taken back, one after another, the cut too.
        site.take_back();
        assert!(solids(&site) == there && plans(&site)[0].mat == Mat::Planks);
        site.take_back();
        assert!(solids(&site) == there && plans(&site)[0].mat == Mat::Brick);
        site.take_back();
        assert!(solids(&site) == holed);
        site.take_back();
        assert!(solids(&site) == whole);
        site.w.resource_mut::<SpawnSettings>().chosen = Spawnable::Cube;
        site.frames(2);
        assert_eq!(site.census().0, 1);
    }

    #[test]
    fn with_the_sprint_key_all_thats_joined_is_copied_put_up_again_and_taken_down_at_once() {
        let (_, settings) = &grounds()[1];
        let mut site = site(settings);
        let at = site.aim();
        let (eye, dir) = site.w.resource::<Player>().sight();
        let yaw = site.w.resource::<Player>().yaw;
        let ahead = Vec3::new(dir.x, 0.0, dir.z).normalize();
        let across = ahead.cross(Vec3::Y);
        // Two walls that meet at a corner with a floor on them; and one that
        // stands apart.
        let corner = wall(at + across * 1.8 - ahead * 1.8, yaw + std::f32::consts::FRAC_PI_2);
        let up = [wall(at, yaw), Plan { base: corner.base - ahead * 0.4, ..corner }, Plan { kind: Addition::Floor, base: at - ahead * 1.0 + Vec3::Y * 3.0, size: Vec3::new(4.0, 1.0, 3.0), thick: 0.2, ..wall(at, yaw) }, wall(at + ahead * 4.0, yaw)];
        for plan in up {
            site.put_up(plan);
        }
        look(&mut site, eye, at + Vec3::Y * 1.0 - across);
        let (settings, controls) = (PlayerSettings { weapon: crate::combat::Weapon::Spawner, ..default() }, crate::input::Controls::default());
        site.w.insert_resource(settings);
        site.w.insert_resource(controls);
        site.w.resource_mut::<SpawnSettings>().chosen = Spawnable::Addition(Addition::Block);
        sprint(&mut site, true);
        site.w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyT);
        site.w.run_system_once(steer).unwrap();
        site.w.resource_mut::<ButtonInput<KeyCode>>().clear();
        let s = site.w.resource::<SpawnSettings>();
        assert!(s.chosen == Spawnable::Blueprint && s.blueprint.len() == 3 && s.note.as_ref().is_some_and(|n| n.0 == "Copied 3 pieces"), "{:?}", s.note);
        // Put up again, to one side, all three as they stand to each other.
        site.w.resource_mut::<SpawnSettings>().magnet = false;
        look(&mut site, eye, at - across * 9.0 - ahead * 1.0);
        assert_eq!(site.ask(Spawnable::Blueprint), None);
        let now = plans(&site);
        assert_eq!(now.len(), 7);
        let apart = |p: &[Plan]| {
            let middle = |i: usize| place_of(&p[i]).middle;
            let mut d = [middle(0).distance(middle(1)), middle(0).distance(middle(2)), middle(1).distance(middle(2))];
            d.sort_by(f32::total_cmp);
            Vec3::from_array(d)
        };
        assert!(apart(&now[..3]).distance(apart(&now[4..])) < 1e-3 && now[4..].iter().all(|p| p.base.y > at.y - 0.6), "{now:?}");
        // All that taken back at one go; and those there were taken down
        // together, and put back so.
        site.take_back();
        assert_eq!(site.census().0, 4);
        look(&mut site, eye, at + Vec3::Y * 1.0 - across);
        assert_eq!(site.ask(Spawnable::Erase).as_deref(), Some("Took down 3 pieces"));
        assert_eq!(site.census().0, 1);
        site.take_back();
        assert_eq!(site.census().0, 4);
        // Without it, one.
        sprint(&mut site, false);
        assert_eq!(site.ask(Spawnable::Erase), None);
        assert_eq!(site.census().0, 3);
    }

    #[test]
    fn the_wheel_and_the_keys_work_whats_in_hand_and_only_a_building_tool() {
        let (mut site, _) = flat();
        site.w.insert_resource(PlayerSettings { weapon: crate::combat::Weapon::Spawner, ..default() });
        site.w.insert_resource(crate::input::Controls::default());
        sprint(&mut site, false);
        let wheel = |site: &mut Site, up: f32| {
            site.w.insert_resource(AccumulatedMouseScroll { delta: Vec2::new(0.0, up), ..default() });
            site.w.run_system_once(steer).unwrap();
            site.w.insert_resource(AccumulatedMouseScroll::default());
        };
        let key = |site: &mut Site, key: KeyCode| {
            site.w.resource_mut::<ButtonInput<KeyCode>>().press(key);
            site.w.run_system_once(steer).unwrap();
            let mut keys = site.w.resource_mut::<ButtonInput<KeyCode>>();
            keys.release(key);
            keys.clear();
        };
        let s = |site: &Site| -> (f32, f32, f32, f32) { let s = site.w.resource::<SpawnSettings>(); (s.lift, s.turn, s.span.y, s.thick) };
        // Not with a crate picked: the wheel's the weapons'.
        site.w.resource_mut::<SpawnSettings>().chosen = Spawnable::Cube;
        wheel(&mut site, 2.0);
        assert!(s(&site).0 == 0.0 && !site.w.resource::<SpawnSettings>().steered);
        // A wall: raised, turned; with the sprint key, made taller, and
        // turned back.
        site.w.resource_mut::<SpawnSettings>().chosen = Spawnable::Addition(Addition::Wall);
        wheel(&mut site, 2.0);
        key(&mut site, KeyCode::KeyR);
        assert!(s(&site).0 == 2.0 * RAISED.1 && (s(&site).1 - TURNS.1).abs() < 1e-5 && site.w.resource::<SpawnSettings>().steered);
        assert_eq!(site.w.resource::<SpawnSettings>().note.as_ref().unwrap().0, "4.00 × 3.00 × 0.30 m · Stone · 0.50 m up · turned 15° · magnet");
        sprint(&mut site, true);
        wheel(&mut site, -1.0);
        key(&mut site, KeyCode::KeyR);
        assert!(s(&site).2 == 2.75 && s(&site).1.abs() < 1e-5);
        // A floor has no height: thicker. And X straightens it all out.
        site.w.resource_mut::<SpawnSettings>().chosen = Spawnable::Addition(Addition::Floor);
        wheel(&mut site, 1.0);
        assert!((s(&site).3 - 0.35).abs() < 1e-5);
        key(&mut site, KeyCode::KeyX);
        assert!(s(&site).0 == 0.0);
        sprint(&mut site, false);
        // The magnet, then both, the grid alone, neither.
        let lined = |site: &Site| { let s = site.w.resource::<SpawnSettings>(); (s.magnet, s.snap) };
        let mut seen = Vec::new();
        for _ in 0..4 {
            seen.push(lined(&site));
            key(&mut site, KeyCode::KeyX);
        }
        assert_eq!(seen, [(true, false), (true, true), (false, true), (false, false)]);
        assert_eq!(lined(&site), (true, false));
        // A brush made wider; and with the menu open, nothing.
        site.w.resource_mut::<SpawnSettings>().chosen = Spawnable::Brush(Brush::Raise);
        wheel(&mut site, 1.0);
        assert!((site.w.resource::<SpawnSettings>().brush - 4.48).abs() < 1e-4);
        site.w.resource_mut::<GameState>().spawn_menu = true;
        wheel(&mut site, 1.0);
        assert!((site.w.resource::<SpawnSettings>().brush - 4.48).abs() < 1e-4);
    }

    #[test]
    fn blueprints_are_kept_by_name_and_read_back() {
        let file = std::env::temp_dir().join(format!("maze-blueprints-{}", std::process::id())).join("blueprints.txt");
        let mut library = Library::kept_in(file.clone());
        assert!(library.kept.is_empty());
        let hut = Arc::new(kits::Kit::Hut.plans(Mat::Planks));
        assert_eq!(library.keep("  ", hut.clone()), "It needs a name");
        assert_eq!(library.keep("my [hut]\n", hut.clone()), "Kept “my hut”");
        library.keep("A wall", Arc::new(vec![wall(Vec3::ZERO, 0.0)]));
        let again = Library::kept_in(file.clone());
        assert_eq!(again.kept.iter().map(|k| (k.0.as_str(), k.1.len())).collect::<Vec<_>>(), [("A wall", 1), ("my hut", hut.len())]);
        // In place of one of that name; and thrown away.
        library.keep("my hut", Arc::new(vec![wall(Vec3::ZERO, 0.0)]));
        library.drop(0);
        let again = Library::kept_in(file.clone());
        assert_eq!(again.kept.iter().map(|k| (k.0.as_str(), k.1.len())).collect::<Vec<_>>(), [("my hut", 1)]);
        std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
        // Rubbish in the file's nothing.
        assert!(Library::read("nonsense\n[]\nWall Brick 1\n[x]\nWall Brick NaN 1 1 1 1 1 1 1\n").is_empty());
    }

    /// How long it takes each frame to say where a fort in hand would go,
    /// and what's joined to the piece the crosshair's on, by a town of
    /// forts (as this is built). `cargo test -- --ignored --nocapture
    /// how_long_a_fort_in_hand`
    #[test]
    #[ignore = "a measurement"]
    fn how_long_a_fort_in_hand_takes() {
        let (_, settings) = &grounds()[1];
        let mut site = site(settings);
        let at = site.aim();
        let fort = kits::Kit::Fort.plans(Mat::Stone);
        let (lo, hi) = kits::bounds(&fort);
        for k in 0..9 {
            let foot = at + Vec3::new((k % 3) as f32 * (hi.x - lo.x), 0.0, -((k / 3) as f32) * (hi.z - lo.z) - (hi.z - lo.z));
            kits::placed(&fort, foot, 0.0, Quat::IDENTITY).into_iter().for_each(|plan| _ = site.put_up(plan));
        }
        let first = plans(&site)[0];
        let eye = site.w.resource::<Player>().eye();
        look(&mut site, eye, place_of(&first).middle);
        site.w.run_system_once(move |settings: Res<SpawnSettings>, edits: Res<Edits>, mut world: ResMut<CollisionWorld>, player: Res<Player>| {
            let each = |n: u32, f: &mut dyn FnMut()| {
                let start = std::time::Instant::now();
                (0..n).for_each(|_| f());
                start.elapsed().as_secs_f32() * 1000.0 / n as f32
            };
            let held = each(200, &mut || assert!(stand(&fort, &settings, &edits, &mut world, &player).is_some()));
            let mut found = 0;
            let joined = each(200, &mut || found = edits.picked(&mut world, &player, true).len());
            println!("{} pieces up: {held:.3} ms a frame with one of {} in hand, {joined:.3} ms to find the {found} joined", edits.pieces.len(), fort.len());
        }).unwrap();
    }
}
