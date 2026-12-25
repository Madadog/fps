//! The world's buildings that are kept as rooms and what joins them
//! ([`crate::procedural::building`]), as the game has them: each drawn on
//! its own, in full near the camera (its insides, its windows cut out,
//! lit by its own lightmap) and as its outside alone from further off
//! ([`detail`]); what's solid of each tagged as its own in the collision
//! world, so that the tools that reshape the ground leave it standing.
//!
//! And the spawn menu's "Rooms" page ([`Fit`]), the tools that change
//! them, used by right click where the crosshair points: "Room" puts a
//! room up against an outside wall (a doorway through to it) or on a roof,
//! or, on open ground, a room on its own, the start of a new building
//! (where there's a room already, the new one's put up round it and the
//! two are one room, open to each other: so a room's made any shape, a
//! rectangle at a time); "Room wall" puts a wall up across the room whose
//! floor's pointed at (or back between two rooms opened to each other,
//! or where an outside wall was taken down); "Room stairs" puts a flight
//! of stairs in the room whose floor's pointed at, along the wall nearest
//! there, up to the storey above or onto the roof; "Doorway" and "Window"
//! put one in the wall pointed at; "Knock out" fills in the doorway or
//! window pointed at, or takes down the wall (an outside one: that
//! stretch of it, from corner to corner or as far as the next room built
//! against it), or (pointed at a floor, a ceiling or a roof) takes the
//! room away, or the stairs out of a room of stairs. What a tool would do
//! is drawn as it's aimed ([`show`]), through whatever's in front of it.
//!
//! A room, a doorway or a window can be dragged to size (the options'
//! "drag to size": the button held from one corner of it to the other.
//! A room is dragged out over the ground or the roof it's to stand on:
//! across for how wide, away for how long; against a wall, along the wall
//! and out from it; as high as the options have it. A doorway or a window
//! is dragged out on its wall: along it and up). And with "grid align"
//! what's put up is on a grid of half metres in its building's own frame,
//! a building begun square to the world ([`aimed`]).
//!
//! A change is made to the building's rooms and links, and the building
//! is built again from them ([`rebuild`]): its meshes and its lightmap
//! take the old ones' place, its solid triangles and its glass the old
//! ones' in the collision world (and the simulation's world is made again
//! about it: `edit`), its lamps the old ones', and the ways about it are
//! laid again and joined to the streets. Z takes a change back.
//!
//! A building is laid out on the level, in the world's own axes, and the
//! tools aren't used where down isn't the same way everywhere (a world of
//! planetoids: [`OFF_LEVEL`] is what they say there).

use std::collections::HashMap;
use std::ops::Range;

use bevy::pbr::Lightmap;
use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::edit::Edits;
use crate::player::Player;
use crate::procedural::building::{Building, Built, DOOR, Finish, Flight, Look, Lot, OUTSIDE, On, Pull, Spot, Use, WINDOW, Way};
use crate::procedural::mesh::{Walls, srgb};
use crate::procedural::{self, Mat};
use crate::spawn::{REACH, SpawnSettings, Spawnable, Undo};
use crate::{CurrentWorld, GameState, Level, MainCamera, MazeAssets, MazeEntity};

/// What the room tools say on a world where down isn't the same way
/// everywhere (a world of planetoids): buildings of rooms aren't put up
/// there.
pub const OFF_LEVEL: &str = "Rooms are built only where down is the same way everywhere";

/// What the collision world's triangles of building number `k` are tagged:
/// this and `k`. (Pieces put up are tagged from one up: `edit`. And so
/// the buildings' are apart from the rest in the simulation too.)
pub const TAG: u32 = crate::physics::APART;

/// A building's drawn in full while the camera's this near it (m), and
/// from afar once it's this much further off than that, as the settings
/// are to begin with ([`PlayerSettings::building_detail`],
/// [`PlayerSettings::building_slack`]).
pub const NEAR: f32 = 70.0;
pub const SLACK: f32 = 12.0;
/// How long a building near an eye that looked through a warp is still
/// drawn in full once no eye's there (s): a picture that's gone for a
/// moment (its end out of sight behind something, then seen again) doesn't
/// change what's in it back and forth.
const LINGER: f32 = 1.0;

/// How near the camera a building's drawn in full (m), where it isn't
/// what the settings say: the scripted runs' `near` (0: every one as from
/// afar).
#[derive(Resource)]
pub struct Near(pub f32);

/// Part of a building as it's drawn: one of its meshes in full, or one of
/// those seen from afar.
#[derive(Component)]
pub struct Part;

/// A building standing in the world: from where to where it reaches, the
/// entities that draw it in full and from afar, whether it's shown in
/// full, its lightmap, and which of the collision world's triangles, its
/// panes and the world's lamps are its own; what its walls are made of;
/// and the bites taken out of it (each with a point of it that was in the
/// open, and the cut it was, to be taken back by, or 0), to be taken again
/// out of it when it's built again: `bitten`, once they have been.
pub struct Stood {
    pub bounds: (Vec3, Vec3),
    pub full: Vec<Entity>,
    pub far: Vec<Entity>,
    pub near: bool,
    pub lightmap: Option<Handle<Image>>,
    pub solid: Vec<Range<u32>>,
    pub panes: Range<u32>,
    pub lamps: Range<u32>,
    pub mat: Mat,
    pub bites: Vec<(u32, procedural::carve::Bite, Vec3)>,
    pub bitten: bool,
}

/// What a building's walls are made of, for the most part.
fn walls_of(building: Option<&Building>) -> Mat {
    building.and_then(|b| b.looks.first()).map_or(Mat::Brick, |l| l.outside.mat)
}

/// The world's buildings, in the order the world has them.
#[derive(Resource, Default)]
pub struct Standing(pub Vec<Stood>);

/// A building's meshes spawned as it's `built`: those in full
/// (lit by its lightmap) and those from afar, the ones shown that go with
/// its being `near` or not.
pub fn draw(near: bool, built: &mut Built, commands: &mut Commands, meshes: &mut Assets<Mesh>, images: &mut Assets<Image>, assets: &MazeAssets) -> (Vec<Entity>, Vec<Entity>, Option<Handle<Image>>) {
    let lightmap = built.lightmap.take().map(|baked| images.add(crate::lamps::lightmap_image(&baked)));
    let mut part = |far: bool, mat: procedural::Mat, buf: procedural::build::MeshBuf| {
        let lit = buf.lightmapped();
        let look = (Mesh3d(meshes.add(crate::models::into_mesh(buf))), MeshMaterial3d(assets.procedural[mat as usize].clone()));
        let mut e = commands.spawn((MazeEntity, crate::overlay::LevelMesh, Part, look, if far != near { Visibility::Inherited } else { Visibility::Hidden }));
        if let (Some(image), true) = (&lightmap, lit) {
            e.insert(Lightmap { image: image.clone(), uv_rect: Rect::new(0.0, 0.0, 1.0, 1.0), bicubic_sampling: false });
        }
        e.id()
    };
    let full = std::mem::take(&mut built.meshes).into_iter().map(|(mat, buf)| part(false, mat, buf)).collect();
    let far = std::mem::take(&mut built.far).into_iter().map(|(mat, buf)| part(true, mat, buf)).collect();
    (full, far, lightmap)
}

/// A new world's buildings: drawn ([`draw`]), and what's solid of each
/// tagged its own in `collision`.
pub fn stand(world: &mut procedural::World, collision: &mut CollisionWorld, commands: &mut Commands, meshes: &mut Assets<Mesh>, images: &mut Assets<Image>, assets: &MazeAssets) -> Standing {
    let mut standing = Standing::default();
    for (k, built) in world.built.iter_mut().enumerate() {
        let (full, far, lightmap) = draw(false, built, commands, meshes, images, assets);
        collision.tag_range(built.collision.clone(), TAG + k as u32);
        standing.0.push(Stood { bounds: built.bounds, full, far, near: false, lightmap, solid: vec![built.collision.clone()], panes: built.panes.clone(), lamps: built.lamps.clone(), mat: walls_of(world.buildings.get(k)), bites: Vec::new(), bitten: true });
    }
    standing
}

/// Each building shown in full while the camera's near it (or one of those
/// looking through warps, or one that did within [`LINGER`]:
/// [`crate::warp_view::Eyes`]), and as its outside alone from further off:
/// how near, the settings say ([`PlayerSettings::building_detail`]), and
/// as many times further as the view's magnified, aiming (what's brought
/// near is seen as what's near).
#[allow(clippy::too_many_arguments)]
pub fn detail(
    camera: Query<&GlobalTransform, With<MainCamera>>,
    standing: Option<ResMut<Standing>>,
    reach: Option<Res<Near>>,
    (settings, player): (Option<Res<crate::PlayerSettings>>, Option<Res<crate::player::Player>>),
    time: Option<Res<Time>>,
    mut shown: Query<&mut Visibility, With<Part>>,
    eyes: Option<Res<crate::warp_view::Eyes>>,
    mut lingering: Local<Vec<(Vec3, f32)>>,
) {
    let (Some(mut standing), Ok(eye)) = (standing, camera.single().map(|t| t.translation())) else { return };
    let (set, slack) = settings.map_or((NEAR, SLACK), |s| (s.building_detail, s.building_slack.max(0.0)));
    let reach = reach.map_or(set, |r| r.0) * player.map_or(1.0, |p| p.magnified());
    // (The eyes through warps, and where there were any a moment ago.)
    let dt = time.map_or(0.0, |t| t.delta_secs());
    lingering.retain_mut(|l| {
        l.1 -= dt;
        l.1 > 0.0
    });
    for e in eyes.as_deref().map_or(&[][..], |e| &e.0[..]) {
        match lingering.iter_mut().find(|l| l.0.distance_squared(e.at) < 1.0) {
            Some(l) => *l = (e.at, LINGER),
            None => lingering.push((e.at, LINGER)),
        }
    }
    for stood in standing.bypass_change_detection().0.iter_mut() {
        let off = |eye: Vec3| (eye - eye.clamp(stood.bounds.0, stood.bounds.1)).length();
        let off = lingering.iter().fold(off(eye), |o, e| o.min(off(e.0)));
        let near = reach > 0.0 && off < if stood.near { reach + slack } else { reach };
        if near == stood.near {
            continue;
        }
        stood.near = near;
        for (parts, show) in [(&stood.full, near), (&stood.far, !near)] {
            for &e in parts {
                if let Ok(mut vis) = shown.get_mut(e) {
                    *vis = if show { Visibility::Inherited } else { Visibility::Hidden };
                }
            }
        }
    }
}

/// The tools that change buildings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fit {
    Room,
    Wall,
    Stairs,
    Doorway,
    Window,
    Remove,
}

impl Fit {
    pub const ALL: [Fit; 6] = [Fit::Room, Fit::Wall, Fit::Stairs, Fit::Doorway, Fit::Window, Fit::Remove];

    pub fn name(self) -> &'static str {
        match self {
            Fit::Room => "Room",
            Fit::Wall => "Room wall",
            Fit::Stairs => "Room stairs",
            Fit::Doorway => "Doorway",
            Fit::Window => "Window",
            Fit::Remove => "Knock out",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Fit::Room => "{alt} an outside wall to put a room up against it (a doorway through to it), a roof to put one on top, or open ground to start a building. Put up where there's a room already, it's one room with that one",
            Fit::Wall => "{alt} a room's floor to put a wall up across it there, across the way you're looking; or, where two rooms are open to each other or an outside wall's been taken down, to put the wall back",
            Fit::Stairs => "{alt} a room's floor near a wall to put a flight of stairs along that wall, rising the way you're looking: up to the storey above, or onto the roof. Where a flight comes up from below, the next goes on top of it",
            Fit::Doorway => "{alt} a wall to put a doorway through it there: into the next room, or out of doors",
            Fit::Window => "{alt} a wall to put a window in it there",
            Fit::Remove => "{alt} a doorway or a window to fill it in, a wall to take it down, stairs to take them out, or a floor, a ceiling or a roof to take the whole room away",
        }
    }
}

/// What a tool would do where it's aimed.
#[derive(Clone, Debug, PartialEq)]
enum Deed {
    /// A building begun: a room at this point of the ground (the middle
    /// of its front), its front across `right` and the rest of it `away`,
    /// so big.
    Begin { at: Vec3, right: Vec2, away: Vec2, size: Vec3 },
    /// A room put up against building `k`'s wall, or on its roof.
    Room { k: usize, lot: Lot },
    /// A wall across a room, through `at` along `along` (in the building's
    /// frame); or put back between two rooms, or where an outside wall
    /// was taken down (at `at`).
    Split { k: usize, room: u32, at: Vec2, along: Vec2 },
    Close { k: usize, room: u32, to: u32, at: Vec2 },
    /// A doorway or a window in the wall between `spot`'s room and `to`,
    /// its middle at `at` (in the building's frame).
    Opening { k: usize, spot: Spot, to: u32, at: Vec2, way: Way },
    /// A doorway or a window filled in (which of the building's links), a
    /// wall taken down, a room taken away.
    Fill { k: usize, spot: Spot, to: u32, link: usize },
    Open { k: usize, spot: Spot, to: u32 },
    Remove { k: usize, room: u32 },
    /// A flight of stairs put in a room; the stairs taken out of one.
    Stairs { k: usize, room: u32, flight: Flight },
    Unstair { k: usize, room: u32 },
}

/// A tool's dragged at least this far (m) one way for that to be what it
/// sizes that way: less, and it's a click, sized as the options have it.
const DRAGGED: f32 = 0.3;
/// With the options' grid on: rooms' corners are on a grid of this (m),
/// in their building's own frame (a building begun is square to the
/// world's); the edges of doorways and windows, on one of half that.
const GRID: f32 = crate::edit::GRID;

/// What a room put up on its own looks like: walls of `mat`, plastered
/// inside, boards underfoot.
fn plain(mat: Mat) -> Look {
    let color = match mat {
        Mat::Brick => srgb(0.74, 0.62, 0.55),
        Mat::Stone => srgb(0.68, 0.66, 0.62),
        Mat::Concrete => srgb(0.6, 0.6, 0.59),
        Mat::Planks => srgb(0.58, 0.43, 0.28),
        _ => srgb(0.9, 0.86, 0.78),
    };
    let mat = if mat == Mat::Glass { Mat::Plaster } else { mat };
    Look { outside: Walls { mat, color, foot: 0.85, facade: None }, glazing: None, margin: 0.0, plaster: srgb(0.92, 0.9, 0.84), floor: (Mat::Planks, srgb(0.6, 0.45, 0.3)), finish: Finish::PLAIN, roof: (Mat::Plain, srgb(0.5, 0.5, 0.52)) }
}

/// The size of a room the options ask for: across, up and away, no
/// smaller than a room can be.
fn room_size(s: &SpawnSettings) -> Vec3 {
    s.span.max(Vec3::new(1.5, 2.2, 1.5)).min(Vec3::new(40.0, 12.0, 40.0))
}

/// Which building the collision world's triangle `tri` is part of.
fn building_of(world: &CollisionWorld, standing: &Standing, tri: u32) -> Option<usize> {
    if let Some(pane) = world.pane_of(tri) {
        return standing.0.iter().position(|s| s.panes.contains(&pane));
    }
    world.tag(tri).and_then(|t| t.checked_sub(TAG)).map(|k| k as usize).filter(|k| *k < standing.0.len())
}

/// What `tool` would do where `sight` points (from where, which way); or
/// why it can't. Dragged (`to`: the sight now, `sight` being the one when
/// the button went down): a room goes from where it began to where the
/// sight now meets the level it's to stand on (the ground, the roof; the
/// floor in front of the wall it's put up against), across and away; a
/// doorway or a window, to where the sight now meets its wall, along and
/// up.
fn aimed(tool: Fit, world: &mut CollisionWorld, standing: &Standing, buildings: &[Building], s: &SpawnSettings, sight: (Vec3, Vec3), to: Option<(Vec3, Vec3)>) -> Result<Deed, &'static str> {
    // (A building's laid out on the level: its floors flat, its walls
    // upright, all in the world's own axes. Where down isn't the same way
    // everywhere, there's none, and none's begun.)
    if !world.pull.level() {
        return Err(OFF_LEVEL);
    }
    let (eye, dir) = sight;
    // (Let go where it went down: a click, not a drag to nowhere.)
    let to = to.filter(|(from, way)| from.distance(eye) > 0.02 || way.angle_between(dir) > 0.004);
    // (Nothing's done through a warp: a plain ray stops at one, and what's
    // dragged to with the sight through one isn't where it's seen.)
    if let Some(now) = to
        && !world.warps.is_empty()
        && !crate::spawn::aim_through(world, now).map.is_same()
    {
        return Err("Can't drag through a warp");
    }
    let Some((t, normal, tri)) = world.raycast_static_tri(eye, eye + dir * REACH) else { return Err("Nothing there") };
    let (point, normal) = (eye + dir * (REACH * t), if normal.dot(dir) > 0.0 { -normal } else { normal });
    let level = |v: Vec3| Vec2::new(v.x, v.z).normalize_or(Vec2::Y);
    let step = |v: f32| if s.snap { (v / GRID).round() * GRID } else { v };
    // How far it's been dragged from there over the level at height `y`
    // (where the sight now meets it); and along `along` and up, on the
    // upright plane through there that `out` is square to (each, if it's
    // far enough to count).
    let over = |y: f32| -> Option<Vec3> {
        let (from, way) = to?;
        let reach = (y - from.y) / way.y;
        (reach.is_finite() && reach > 0.0 && reach < 4.0 * REACH).then(|| from + way * reach - point)
    };
    let dragged = |far: f32| far.abs() >= DRAGGED;
    let pulled = |along: Vec3, out: Vec3| -> (Option<f32>, Option<f32>) {
        let Some((from, way)) = to else { return (None, None) };
        let reach = (point - from).dot(out) / way.dot(out);
        if !reach.is_finite() || reach <= 0.0 || reach > 4.0 * REACH {
            return (None, None);
        }
        let off = from + way * reach - point;
        (Some(off.dot(along)).filter(|d| dragged(*d)), Some(off.y).filter(|d| dragged(*d)))
    };
    // (The ground inside a building is its floor, where the building has
    // none of its own, or one lying on it.)
    let floor_of = || {
        let about = |s: &Stood| point.cmpge(s.bounds.0 - 0.05).all() && point.cmple(s.bounds.1 + 0.05).all();
        let on_floor = |k: usize| buildings.get(k)?.spot(point, normal).filter(|spot| spot.on == On::Floor).map(|spot| (k, spot));
        (0..standing.0.len()).filter(|k| about(&standing.0[*k])).find_map(on_floor)
    };
    let Some((k, spot)) = building_of(world, standing, tri).and_then(|k| Some((k, buildings.get(k)?.spot(point, normal)?))).or_else(floor_of) else {
        // Not a building: open ground, to begin one on.
        return match tool {
            Fit::Room if normal.y > 0.7 => {
                // (On the grid, square to the world.)
                let away = match level(dir) {
                    v if !s.snap => v,
                    v if v.x.abs() > v.y.abs() => Vec2::new(v.x.signum(), 0.0),
                    v => Vec2::new(0.0, v.y.signum()),
                };
                let right = Vec2::new(-away.y, away.x);
                let (across, ahead) = (Vec3::new(right.x, 0.0, right.y), Vec3::new(away.x, 0.0, away.y));
                let drawn = over(point.y);
                let (along, deep) = (drawn.map(|d| d.dot(across)).filter(|d| dragged(*d)), drawn.map(|d| d.dot(ahead)).filter(|d| dragged(*d)));
                let mut size = room_size(s);
                // From where it began as far as it's dragged, across and
                // away (or towards); what it isn't dragged, as the options
                // have it, its front about there.
                let far = |pulled: Option<f32>, usual: f32| match pulled {
                    Some(far) => step(far).abs().clamp(1.5, 40.0).copysign(far),
                    None => step(usual).max(1.5),
                };
                let (wide, long) = (far(along, size.x), far(deep, size.z));
                let corner = if along.is_some() { point } else { point - across * (wide * 0.5) };
                let corner = Vec3::new(step(corner.x), corner.y, step(corner.z));
                // (Its front, and the door in it, on the nearer side.)
                let front = corner + ahead * long.min(0.0);
                (size.x, size.z) = (wide.abs(), long.abs());
                // (Where a building has a room already, it's a room of
                // that building: one with the room it's in the way of.)
                let corners = [front, front + across * wide, front + across * wide + ahead * size.z, front + ahead * size.z];
                let (lo, hi) = corners.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p + Vec3::Y * size.y)));
                let near = |k: &usize| standing.0.get(*k).is_some_and(|s| s.bounds.0.cmple(hi).all() && lo.cmple(s.bounds.1).all());
                if let Some((k, lot)) = (0..buildings.len()).filter(near).find_map(|k| Some((k, buildings[k].lot_over(&corners, (front.y, front.y + size.y))?))) {
                    return Ok(Deed::Room { k, lot });
                }
                // (Its floor as high as the highest of the ground under
                // it: none of that comes up through it.)
                let ground = |i: usize| {
                    let from = front + across * (wide * (i % 3) as f32 * 0.5) + ahead * (size.z * (i / 3) as f32 * 0.5) + Vec3::Y * 3.0;
                    world.raycast_static_tri(from, from - Vec3::Y * 6.0).map_or(front.y, |(t, ..)| from.y - 6.0 * t)
                };
                let front = Vec3::new(front.x, (0..9).map(ground).fold(front.y, f32::max), front.z);
                Ok(Deed::Begin { at: front + across * (wide * 0.5), right, away, size })
            }
            Fit::Room => Err("Point at the ground, an outside wall or a roof"),
            _ => Err("Point at a building"),
        };
    };
    let b = &buildings[k];
    let size = room_size(s);
    let grid = s.snap.then_some(GRID);
    match tool {
        Fit::Room => {
            let pull = match spot.on {
                On::Wall { side, to: OUTSIDE } => {
                    // Out over the floor in front of the wall: along it,
                    // and out from it. (Along the wall itself: that alone.)
                    // (From inside the room, there's no pointing at the
                    // floor beyond its wall: along it is all that's
                    // dragged.)
                    let (_, along, out, _) = b.side(spot.room as usize, side as usize);
                    let floor = b.base + b.rooms[spot.room as usize].y.0;
                    let outside = (eye - point).dot(b.dir(out)) > 0.0;
                    match over(floor).filter(|d| outside && d.dot(b.dir(out)) >= DRAGGED) {
                        Some(drawn) => Pull { along: Some(drawn.dot(b.dir(along))).filter(|d| dragged(*d)), deep: Some(drawn.dot(b.dir(out))), ways: (along, out) },
                        None => Pull { along: pulled(b.dir(along), b.dir(out)).0, deep: None, ways: (along, out) },
                    }
                }
                On::Roof => {
                    // Across the view and away, as the building's frame has
                    // them.
                    let frame = |v: Vec3| Vec2::new(v.x * b.d.x + v.z * b.d.y, v.x * b.n.x + v.z * b.n.y);
                    let ways = Building::square(frame(Vec3::new(-dir.z, 0.0, dir.x)), frame(dir));
                    let drawn = over(point.y);
                    let far = |way: Vec2| drawn.map(|d| d.dot(b.dir(way))).filter(|d| dragged(*d));
                    Pull { along: far(ways.0), deep: far(ways.1), ways }
                }
                _ => return Err("Point at an outside wall, a roof, or open ground"),
            };
            b.lot(&spot, size, Some(pull), grid).map(|lot| Deed::Room { k, lot }).ok_or("Point at an outside wall, a roof, or open ground")
        }
        Fit::Wall => match spot.on {
            On::Floor | On::Ceiling => match b.open_to(spot.room, spot.at, spot.y, 0.6) {
                Some(to) => Ok(Deed::Close { k, room: spot.room, to, at: spot.at }),
                None => {
                    // Across the view, as the building's frame has it.
                    let across = Vec3::new(-dir.z, 0.0, dir.x);
                    Ok(Deed::Split { k, room: spot.room, at: Vec2::new(step(spot.at.x), step(spot.at.y)), along: Vec2::new(across.x * b.d.x + across.z * b.d.y, across.x * b.n.x + across.z * b.n.y) })
                }
            },
            _ => Err("Point at the floor of the room to wall across"),
        },
        Fit::Stairs => match spot.on {
            On::Floor | On::Ceiling => {
                let facing = Vec2::new(dir.x * b.d.x + dir.z * b.d.y, dir.x * b.n.x + dir.z * b.n.y).normalize_or(Vec2::Y);
                b.flight_at(spot.room, spot.at, facing, grid).map(|flight| Deed::Stairs { k, room: spot.room, flight })
            }
            _ => Err("Point at the floor of the room to put stairs in, near a wall"),
        },
        Fit::Doorway | Fit::Window => {
            let On::Wall { side, to } = spot.on else { return Err("Point at a wall") };
            let (a, along, out, _) = b.side(spot.room as usize, side as usize);
            let (far, up) = pulled(b.dir(along), b.dir(out));
            // Where on the wall: along it, and over the room's floor.
            let (at, y) = ((spot.at - a).dot(along), spot.y - b.rooms[spot.room as usize].y.0);
            let snap = |t: f32| if s.snap { Building::squared(a, along, t, GRID * 0.5) } else { t };
            let raised = |y: f32| if s.snap { (y / (GRID * 0.5)).round() * (GRID * 0.5) } else { y };
            let usual = if tool == Fit::Doorway { DOOR.0 } else { WINDOW.0 };
            let (from, till) = match far {
                Some(far) => (snap(at).min(snap(at + far)), snap(at).max(snap(at + far))),
                None => (snap(at - usual * 0.5), snap(at - usual * 0.5) + usual),
            };
            let (from, till) = if till - from < 0.4 { ((from + till) * 0.5 - 0.2, (from + till) * 0.5 + 0.2) } else { (from, till) };
            // (A doorway's from the floor up to the higher end of what's
            // dragged; a window's from the lower end to the higher.)
            let (low, top) = up.map_or((None, None), |up| (Some(raised(y.min(y + up)).max(0.0)), Some(raised(y.max(y + up)))));
            let way = match tool {
                Fit::Doorway => Way::Door { w: till - from, h: top.filter(|top| *top >= 1.0).unwrap_or(DOOR.1) },
                _ => match (low, top) {
                    (Some(sill), Some(head)) if head - sill >= 0.3 => Way::Window { w: till - from, sill, head, glass: true },
                    _ => Way::Window { w: till - from, sill: WINDOW.1, head: WINDOW.2, glass: true },
                },
            };
            Ok(Deed::Opening { k, spot, to, at: a + along * ((from + till) * 0.5), way })
        }
        Fit::Remove => match spot.on {
            On::Wall { to, .. } => Ok(match b.opening_at(spot.room, to, spot.at) {
                Some(link) => Deed::Fill { k, spot, to, link },
                None => Deed::Open { k, spot, to },
            }),
            _ if matches!(b.rooms[spot.room as usize].kind, Use::Stairs { .. }) => Ok(Deed::Unstair { k, room: spot.room }),
            _ => Ok(Deed::Remove { k, room: spot.room }),
        },
    }
}

/// `deed` done to `building` (the one it's of); or why it can't be.
fn done(deed: &Deed, building: &mut Building) -> Result<(), &'static str> {
    match deed {
        Deed::Begin { .. } => Ok(()),
        Deed::Room { lot, .. } => building.add_lot(lot).map(|_| ()),
        Deed::Split { room, at, along, .. } => building.split(*room, *at, *along).map(|_| ()),
        Deed::Close { room, to, at, .. } => building.close_wall(*room, *to, *at).then_some(()).ok_or("There's a wall there already"),
        Deed::Opening { spot, to, at, way, .. } => building.add_opening(spot.room, *to, *at, *way),
        Deed::Fill { spot, to, .. } => building.fill(spot.room, *to, spot.at).then_some(()).ok_or("Nothing there to fill in"),
        Deed::Open { spot, to, .. } => building.open_wall(spot.room, *to, spot.at),
        Deed::Remove { room, .. } => {
            building.remove_room(*room);
            Ok(())
        }
        Deed::Stairs { room, flight, .. } => building.add_stairs(*room, flight).map(|_| ()),
        Deed::Unstair { room, .. } => building.remove_stairs(*room).then_some(()).ok_or("No stairs there"),
    }
}

/// Building `k` of `w` built again as its rooms and links now are, in
/// place of what was there (`before`: as it was, if it was): drawn, solid,
/// its glass, its lamps, and the ways about it.
#[allow(clippy::too_many_arguments)]
fn rebuild(
    k: usize,
    before: Option<&Building>,
    w: &mut procedural::World,
    standing: &mut Standing,
    world: &mut CollisionWorld,
    edits: &mut Edits,
    commands: &mut Commands,
    (meshes, images, assets): (&mut Assets<Mesh>, &mut Assets<Image>, &MazeAssets),
) {
    let (Some(building), Some(stood)) = (w.buildings.get(k), standing.0.get_mut(k)) else { return };
    let raised = building.raise();
    // Drawn.
    for e in stood.full.drain(..).chain(stood.far.drain(..)) {
        commands.entity(e).try_despawn();
    }
    let mut built = Built { meshes: raised.meshes, far: raised.far, lightmap: raised.lightmap, ..default() };
    (stood.full, stood.far, stood.lightmap) = draw(stood.near, &mut built, commands, meshes, images, assets);
    // (Whole, till what's been bitten out of it is again: `destruction`.)
    (stood.mat, stood.bitten) = (walls_of(Some(building)), stood.bites.is_empty());
    // Solid: of the old triangles, those that aren't there any more out,
    // and of the new ones, those that weren't there in (most of a
    // building is as it was, whatever's done to a room of it); and the
    // simulation told where.
    let bits = |t: &[Vec3; 3]| t.map(|p| p.to_array().map(f32::to_bits));
    let mut was: HashMap<[[u32; 3]; 3], Vec<u32>> = HashMap::new();
    for i in stood.solid.drain(..).flatten().filter(|i| !world.removed(*i)) {
        was.entry(bits(&world.tri(i))).or_default().push(i);
    }
    let (mut kept, mut new): (Vec<u32>, Vec<[Vec3; 3]>) = (Vec::new(), Vec::new());
    for t in &raised.collision {
        match was.get_mut(&bits(t)).and_then(Vec::pop) {
            Some(i) => kept.push(i),
            None => new.push(*t),
        }
    }
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    let mut gone: Vec<u32> = was.into_values().flatten().collect();
    gone.sort_unstable();
    for i in gone {
        let t = world.tri(i);
        edits.unsettle_built([&t]);
        edits.stirred(i);
        (lo, hi) = t.iter().fold((lo, hi), |(lo, hi), p| (lo.min(p.xz()), hi.max(p.xz())));
        world.remove_triangle(i);
    }
    let first = world.add_triangles(&new, TAG + k as u32);
    edits.unsettle_built(&new);
    (lo, hi) = new.iter().flatten().fold((lo, hi), |(lo, hi), p| (lo.min(p.xz()), hi.max(p.xz())));
    if lo.x <= hi.x {
        edits.stretch_built(lo - 0.5, hi + 0.5);
    }
    // (Which are its own, in as few stretches as they come to.)
    kept.sort_unstable();
    for i in kept {
        match stood.solid.last_mut() {
            Some(last) if last.end == i => last.end += 1,
            _ => stood.solid.push(i..i + 1),
        }
    }
    if !new.is_empty() {
        stood.solid.push(first..first + new.len() as u32);
    }
    // Its glass, and its lamps (the old ones put out).
    world.retire_panes(stood.panes.clone());
    let first = world.add_panes(&raised.panes);
    stood.panes = first..first + raised.panes.len() as u32;
    for lamp in w.lamps.get_mut(stood.lamps.start as usize..stood.lamps.end as usize).into_iter().flatten() {
        lamp.power = 0.0;
    }
    stood.lamps = w.lamps.len() as u32..(w.lamps.len() + raised.lamps.len()) as u32;
    w.lamps.extend(raised.lamps);
    // Where it reaches now, and where it did.
    let (was, now) = (stood.bounds, building.bounds());
    stood.bounds = now;
    if now.0.x < now.1.x {
        (w.min, w.max) = (w.min.min(now.0), w.max.max(now.1));
    }
    // (As the world has it built: its triangles are no longer one stretch
    // of the world's, so none are said to be.)
    if let Some(built) = w.built.get_mut(k) {
        (built.collision, built.panes, built.lamps, built.bounds) = (0..0, stood.panes.clone(), stood.lamps.clone(), now);
    }
    // The ways about it: the old ones out of the world's, the new ones in,
    // joined to the streets.
    let inside = |b: &Building, p: Vec3| {
        let (q, y) = b.local(p);
        b.rooms.iter().any(|r| r.y.0 - 0.5 <= y && y <= r.y.1 + 0.5 && r.holds(q, 1.6))
    };
    let about = |p: Vec3| [was, now].iter().any(|(lo, hi)| lo.x < hi.x && p.cmpge(*lo - 3.0).all() && p.cmple(*hi + 3.0).all());
    let nav = &mut w.nav;
    let own = |nav: &procedural::NavGraph, n: usize| nav.indoor[n] && about(nav.nodes[n]) && (inside(&w.buildings[k], nav.nodes[n]) || before.is_some_and(|b| inside(b, nav.nodes[n])));
    let roots: std::collections::HashSet<u32> = (0..nav.nodes.len()).filter(|n| own(nav, *n)).map(|n| nav.building[n]).filter(|r| *r != u32::MAX).collect();
    let gone: Vec<u32> = (0..nav.nodes.len() as u32).filter(|n| roots.contains(&nav.building[*n as usize])).collect();
    nav.retire(&gone);
    procedural::floorplan::join(nav, raised.indoors, world);
    let anchor = (0..nav.nodes.len()).find(|n| !nav.adj[*n].is_empty() && own(nav, *n)).map(|n| n as u32);
    nav.settle(anchor);
}

/// The room tools used as asked this frame, and what's been taken back
/// put back as it was.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn work(
    mut commands: Commands,
    game: Res<GameState>,
    player: Res<Player>,
    mut settings: ResMut<SpawnSettings>,
    (mut edits, mut world): (ResMut<Edits>, ResMut<CollisionWorld>),
    (current, standing, assets): (Option<ResMut<CurrentWorld>>, Option<ResMut<Standing>>, Option<Res<MazeAssets>>),
    (mut meshes, mut images): (ResMut<Assets<Mesh>>, ResMut<Assets<Image>>),
) {
    let (Some(mut current), Some(mut standing), Some(assets)) = (current, standing, assets) else { return };
    // (A new world's own are as they were made.)
    if current.is_changed() {
        return;
    }
    let (settings, standing, world, edits) = (&mut *settings, &mut *standing, &mut *world, &mut *edits);
    // (Changed without it counting as a new world to everything else.)
    let Level::Procedural(w) = &mut current.bypass_change_detection().level else {
        if matches!(settings.request, Some(Spawnable::Fit(_))) && game.playing() {
            settings.note = Some(("There are no buildings of rooms in a maze".to_string(), 2.0));
            settings.request = None;
        }
        return;
    };
    // What's been taken back: the building as it was before.
    let (mine, rest): (Vec<Undo>, Vec<Undo>) = std::mem::take(&mut settings.unmade).into_iter().partition(|u| matches!(u, Undo::Fitted(..)));
    settings.unmade = rest;
    for undone in mine {
        let Undo::Fitted(k, was) = undone else { continue };
        if k < w.buildings.len() {
            let now = std::mem::replace(&mut w.buildings[k], *was);
            rebuild(k, Some(&now), w, standing, world, edits, &mut commands, (&mut meshes, &mut images, &assets));
        }
    }
    // (And those a cut that's been taken back went through.)
    for k in std::mem::take(&mut edits.rebuilds) {
        if k < w.buildings.len() {
            rebuild(k, None, w, standing, world, edits, &mut commands, (&mut meshes, &mut images, &assets));
        }
    }
    let Some(Spawnable::Fit(tool)) = settings.request else { return };
    settings.request = None;
    // (Dragged out: from where the button went down to where it's aimed
    // now.)
    let (began, now) = (settings.dragged.take(), player.sight());
    if !game.playing() {
        return;
    }
    let deed = match aimed(tool, world, standing, &w.buildings, settings, began.unwrap_or(now), began.map(|_| now)) {
        Ok(deed) => deed,
        Err(why) => {
            settings.note = Some((why.to_string(), 2.0));
            return;
        }
    };
    let (k, was) = match deed {
        Deed::Begin { at, right, away, size } => {
            // A building of one room, where there was none.
            w.buildings.push(Building::lone(at, right, away, size, plain(settings.mat)));
            w.built.push(Built::default());
            standing.0.push(Stood { bounds: (Vec3::ZERO, Vec3::ZERO), full: Vec::new(), far: Vec::new(), near: true, lightmap: None, solid: Vec::new(), panes: 0..0, lamps: 0..0, mat: settings.mat, bites: Vec::new(), bitten: true });
            let k = w.buildings.len() - 1;
            (k, Building { rooms: Vec::new(), links: Vec::new(), ..w.buildings[k].clone() })
        }
        Deed::Room { k, .. } | Deed::Split { k, .. } | Deed::Close { k, .. } | Deed::Opening { k, .. } | Deed::Fill { k, .. } | Deed::Open { k, .. } | Deed::Remove { k, .. } | Deed::Stairs { k, .. } | Deed::Unstair { k, .. } => {
            let was = w.buildings[k].clone();
            if let Err(why) = done(&deed, &mut w.buildings[k]) {
                settings.note = Some((why.to_string(), 2.0));
                return;
            }
            (k, was)
        }
    };
    rebuild(k, Some(&was), w, standing, world, edits, &mut commands, (&mut meshes, &mut images, &assets));
    crate::spawn::remember(&mut settings.history, Undo::Fitted(k, Box::new(was)));
}

/// The lines of what a room tool would do, drawn over everything: seen
/// through the walls that are in front of them.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct Through;

/// Those lines: thinner than the ones drawn where they are, and never
/// behind anything.
pub(crate) fn through(mut gizmos: ResMut<GizmoConfigStore>) {
    let (config, _) = gizmos.config_mut::<Through>();
    (config.line.width, config.depth_bias) = (2.0, -1.0);
}

/// What the lines of a tool's doing are drawn with: where they are, as
/// anything is (hidden by what's in front of them); and again over
/// everything, fainter, so that what of them is behind a wall is seen
/// through it.
struct Pen<'a, 'w, 's> {
    seen: &'a mut Gizmos<'w, 's>,
    through: &'a mut Gizmos<'w, 's, Through>,
}

impl Pen<'_, '_, '_> {
    /// How much of a line's colour is seen through what's in front of it.
    const FAINT: f32 = 0.4;

    fn line(&mut self, a: Vec3, b: Vec3, colour: Color) {
        self.seen.line(a, b, colour);
        self.through.line(a, b, colour.with_alpha(Self::FAINT));
    }

    fn strip<const N: usize>(&mut self, points: [Vec3; N], colour: Color) {
        self.seen.linestrip(points, colour);
        self.through.linestrip(points, colour.with_alpha(Self::FAINT));
    }

    fn cross(&mut self, at: Vec3, colour: Color) {
        self.seen.cross(Isometry3d::from_translation(at), 0.3, colour);
        self.through.cross(Isometry3d::from_translation(at), 0.3, colour.with_alpha(Self::FAINT));
    }
}

/// What the room tool picked would do where it's aimed, drawn: the room
/// that would go up, the wall, the doorway or the window; what "Knock
/// out" would take out. Seen through whatever's in front of it
/// ([`Through`]). (While the menu's open, or the tool can be used.)
#[allow(clippy::too_many_arguments)]
pub(crate) fn show(
    (mut seen, mut through): (Gizmos, Gizmos<Through>),
    game: Res<GameState>,
    mut settings: ResMut<SpawnSettings>,
    standing: Option<Res<Standing>>,
    current: Option<Res<CurrentWorld>>,
    mut world: ResMut<CollisionWorld>,
    player: Res<Player>,
) {
    let (Spawnable::Fit(tool), Some(standing), Some(current)) = (settings.chosen, standing, current) else { return };
    let Level::Procedural(w) = &current.level else { return };
    if !game.playing() || !(game.spawn_menu || game.aiming()) || player.in_death_cam() {
        return;
    }
    let mut gizmos = Pen { seen: &mut seen, through: &mut through };
    let (good, bad) = (Color::srgb(0.35, 1.0, 0.45), Color::srgb(1.0, 0.35, 0.3));
    // (Dragging: from where the button went down.)
    let now = player.sight();
    let Ok(deed) = aimed(tool, &mut world, &standing, &w.buildings, &settings, settings.pressed.unwrap_or(now), settings.pressed.map(|_| now)) else {
        let (point, _) = crate::spawn::aim(&mut world, &player);
        gizmos.cross(point, bad);
        return;
    };
    // (Being dragged out: how big it is by now.)
    if settings.pressed.is_some() {
        let size = match &deed {
            Deed::Begin { size, .. } => Some((size.x, size.z)),
            Deed::Room { lot, .. } if lot.outline.len() == 4 => Some((lot.outline[0].distance(lot.outline[1]), lot.outline[1].distance(lot.outline[2]))),
            Deed::Opening { way: Way::Door { w, h }, .. } => Some((*w, *h)),
            Deed::Opening { way: Way::Window { w, sill, head, .. }, .. } => Some((*w, head - sill)),
            _ => None,
        };
        settings.bypass_change_detection().readout = size.map(|(a, b)| format!("{a:.2} × {b:.2} m"));
    }
    // An upright box over `floor` (its corners), `high` tall.
    let mut cage = |floor: &[Vec3], high: f32, colour: Color| {
        for (k, a) in floor.iter().enumerate() {
            let b = floor[(k + 1) % floor.len()];
            gizmos.line(*a, b, colour);
            gizmos.line(*a + Vec3::Y * high, b + Vec3::Y * high, colour);
            gizmos.line(*a, *a + Vec3::Y * high, colour);
        }
    };
    match deed {
        Deed::Begin { at, right, away, size } => {
            let p = |x: f32, z: f32| at + Vec3::new(right.x, 0.0, right.y) * x + Vec3::new(away.x, 0.0, away.y) * z;
            cage(&[p(-size.x * 0.5, 0.0), p(size.x * 0.5, 0.0), p(size.x * 0.5, size.z), p(-size.x * 0.5, size.z)], size.y, good);
        }
        Deed::Room { k, lot } => {
            let floor: Vec<Vec3> = lot.outline.iter().map(|q| w.buildings[k].p(*q, lot.y.0)).collect();
            cage(&floor, lot.y.1 - lot.y.0, good);
        }
        Deed::Split { k, room, at, along } => {
            // The line it would stand on, as far as the room reaches, and
            // up to its ceiling.
            let b = &w.buildings[k];
            let r = &b.rooms[room as usize];
            let n = r.outline.len();
            let dir = (0..n).map(|j| (r.outline[(j + 1) % n] - r.outline[j]).normalize_or_zero()).max_by(|p, q| p.dot(along).abs().total_cmp(&q.dot(along).abs())).unwrap_or(Vec2::X);
            let reach = r.outline.iter().map(|p| (*p - at).dot(dir)).fold((f32::MAX, f32::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)));
            let (from, to) = (b.p(at + dir * reach.0, r.y.0), b.p(at + dir * reach.1, r.y.0));
            cage(&[from, to], r.y.1 - r.y.0 - 0.25, good);
        }
        Deed::Close { k, room, .. } | Deed::Remove { k, room } | Deed::Unstair { k, room } => {
            let b = &w.buildings[k];
            let r = &b.rooms[room as usize];
            let floor: Vec<Vec3> = r.outline.iter().map(|q| b.p(*q, r.y.0)).collect();
            cage(&floor, r.y.1 - r.y.0, if matches!(deed, Deed::Close { .. }) { good } else { bad });
        }
        Deed::Stairs { k, flight, .. } => {
            // What it takes of the floor, and the slope of it: from its
            // foot up to its head.
            let (b, head) = (&w.buildings[k], flight.head as usize);
            let corner = |j: usize, y: f32| b.p(flight.outline[(head + j) % 4], y);
            let (low, high) = (flight.y.0, flight.y.1);
            gizmos.strip([corner(0, low), corner(1, low), corner(2, low), corner(3, low), corner(0, low)], good);
            gizmos.strip([corner(2, low), corner(3, low), corner(0, high), corner(1, high), corner(2, low)], good);
            gizmos.line(corner(0, low), corner(0, high), good);
            gizmos.line(corner(1, low), corner(1, high), good);
        }
        Deed::Opening { k, spot, at, way, .. } => {
            let On::Wall { side, .. } = spot.on else { return };
            let b = &w.buildings[k];
            let (from, to) = b.wall(spot.room, side);
            let along = (to - from).normalize_or(Vec3::X);
            let (wide, low, high) = match way {
                Way::Window { w, sill, head, .. } => (w, sill, head),
                Way::Door { w, h } => (w, 0.0, h),
                _ => return,
            };
            let floor = b.rooms[spot.room as usize].y.0 + b.base;
            let mid = b.p(at, 0.0);
            let at = |x: f32, y: f32| Vec3::new(mid.x, floor + y, mid.z) + along * x;
            gizmos.strip([at(-wide * 0.5, low), at(wide * 0.5, low), at(wide * 0.5, high), at(-wide * 0.5, high), at(-wide * 0.5, low)], good);
        }
        Deed::Fill { k, spot, link, .. } => {
            let b = &w.buildings[k];
            let l = &b.links[link];
            let On::Wall { side, .. } = spot.on else { return };
            let (from, to) = b.wall(spot.room, side);
            let along = (to - from).normalize_or(Vec3::X);
            let room = &b.rooms[spot.room as usize];
            let (wide, low, high) = match l.way {
                Way::Window { w, sill, head, .. } => (w, sill, head),
                Way::Door { w, h } => (w.min(from.distance(to)), 0.0, h.min(room.y.1 - room.y.0 - 0.25)),
                _ => return,
            };
            let floor = room.y.0 + b.base;
            // (A wall that was taken down: all of it.)
            let mid = if wide >= from.distance(to) { (from + to) * 0.5 } else { b.p(l.at, 0.0) };
            let at = |x: f32, y: f32| Vec3::new(mid.x, floor + y, mid.z) + along * x;
            gizmos.strip([at(-wide * 0.5, low), at(wide * 0.5, low), at(wide * 0.5, high), at(-wide * 0.5, high), at(-wide * 0.5, low)], bad);
            gizmos.line(at(-wide * 0.5, low), at(wide * 0.5, high), bad);
        }
        Deed::Open { k, spot, .. } => {
            let On::Wall { side, .. } = spot.on else { return };
            let b = &w.buildings[k];
            let r = &b.rooms[spot.room as usize];
            let (from, to) = b.wall(spot.room, side);
            cage(&[from + Vec3::Y * b.base * 0.0, to], r.y.1 - r.y.0 - 0.25, bad);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::SystemId;
    use procedural::{Kind, ProcSettings};

    /// A city to work on, as the game has it loaded: its buildings stood,
    /// the player to be put where a tool's to be aimed from.
    struct Site {
        w: World,
        work: SystemId,
        detail: SystemId,
    }

    fn site() -> Site {
        site_of(&ProcSettings { kind: Kind::City, ..default() })
    }

    /// Any world to work on, likewise.
    fn site_of(settings: &ProcSettings) -> Site {
        let mut made = procedural::generate(settings, 4).expect("a world");
        let mut w = World::new();
        let mut collision = CollisionWorld::with_panes(std::mem::take(&mut made.collision), std::mem::take(&mut made.panes), made.cell);
        collision.pull = made.pull.clone();
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(SpawnSettings::default());
        w.insert_resource(Edits::default());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<Image>::default());
        let assets = MazeAssets {
            surfaces: std::array::from_fn(|_| Handle::default()),
            procedural: std::array::from_fn(|_| Handle::default()),
            goal_mesh: Handle::default(),
            goal_material: Handle::default(),
            beacon_mesh: Handle::default(),
            beacon_material: Handle::default(),
        };
        let standing = w.resource_scope(|w, mut meshes: Mut<Assets<Mesh>>| w.resource_scope(|w, mut images: Mut<Assets<Image>>| stand(&mut made, &mut collision, &mut w.commands(), &mut meshes, &mut images, &assets)));
        w.flush();
        w.insert_resource(assets);
        w.insert_resource(standing);
        w.insert_resource(collision);
        w.insert_resource(Player::default());
        w.insert_resource(CurrentWorld { level: Level::Procedural(Box::new(made)), settings: default(), generation_ms: 0.0, triangles: 0, vertices: 0 });
        w.spawn((MainCamera, GlobalTransform::default()));
        let (work, detail) = (w.register_system(work), w.register_system(detail));
        let mut site = Site { w, work, detail };
        // (The first frame of a new world, nothing's done.)
        site.w.run_system(site.work).unwrap();
        site
    }

    impl Site {
        fn world(&self) -> &procedural::World {
            match &self.w.resource::<CurrentWorld>().level {
                Level::Procedural(w) => w,
                Level::Maze { .. } => unreachable!(),
            }
        }

        /// The player put at `eye`, looking at `at`; `tool` used once:
        /// what the menu says about it afterwards.
        fn aim(&mut self, eye: Vec3, at: Vec3, tool: Fit) -> Option<String> {
            let mut player = self.w.resource_mut::<Player>();
            player.mode = crate::player::MoveMode::Noclip;
            player.place(eye, (at - eye).normalize());
            let d = (at - eye).normalize();
            player.pitch = d.y.asin();
            let (from, way) = player.sight();
            assert!(from.distance(eye) < 0.01 && way.dot(d) > 0.999, "looking {way} from {from}, not {d} from {eye}");
            let mut s = self.w.resource_mut::<SpawnSettings>();
            (s.chosen, s.request, s.note) = (Spawnable::Fit(tool), Some(Spawnable::Fit(tool)), None);
            self.w.run_system(self.work).unwrap();
            self.w.resource::<SpawnSettings>().note.clone().map(|n| n.0)
        }

        /// `tool` dragged: the button down with the player at `eye`
        /// looking at `from`, and let go looking at `to`. What the menu
        /// says about it afterwards.
        fn drag(&mut self, eye: Vec3, from: Vec3, to: Vec3, tool: Fit) -> Option<String> {
            self.w.resource_mut::<SpawnSettings>().dragged = Some((eye, (from - eye).normalize()));
            self.aim(eye, to, tool)
        }

        /// Z: the last thing done taken back.
        fn take_back(&mut self) {
            let mut s = self.w.resource_mut::<SpawnSettings>();
            let done = s.history.pop().expect("something done");
            s.unmade.push(done);
            self.w.run_system(self.work).unwrap();
        }

        fn clear(&mut self, a: Vec3, b: Vec3) -> bool {
            self.w.resource_mut::<CollisionWorld>().clear_past_glass(a, b)
        }

        /// A building with a wall on the ground floor to work on: which,
        /// a point on that wall's facade 1.2 m up (in the middle of a
        /// stretch of it at least `long`), and the way out from it.
        fn wall(&self, long: f32) -> (usize, Vec3, Vec3) {
            let w = self.world();
            for (k, b) in w.buildings.iter().enumerate() {
                for (r, room) in b.rooms.iter().enumerate().filter(|(_, room)| room.y.0 == 0.0 && room.kind == procedural::building::Use::Room) {
                    for side in 0..room.outline.len() as u8 {
                        let (from, to) = b.wall(r as u32, side);
                        let (mid, out) = ((from + to) * 0.5 + Vec3::Y * 1.2, (to - from).normalize().cross(Vec3::Y) * if b.d.perp_dot(b.n) > 0.0 { -1.0 } else { 1.0 });
                        let spot = b.spot(mid, out);
                        let outside = spot.is_some_and(|s| s.room == r as u32 && matches!(s.on, On::Wall { to: OUTSIDE, .. }));
                        // (With open ground in front of it.)
                        let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
                        if outside && from.distance(to) >= long && world.clear(mid + out * 0.2, mid + out * 9.0) && b.opening_at(r as u32, OUTSIDE, spot.unwrap().at).is_none() {
                            return (k, mid, out);
                        }
                    }
                }
            }
            panic!("no wall to work on");
        }
    }

    #[test]
    fn on_a_world_where_down_changes_no_room_is_begun() {
        // A planetoid's open ground: a room isn't put up on it, and the
        // menu says why; nothing's built, and nothing's to take back.
        let planetoids = procedural::PlanetoidSettings { count: 1, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, size: 16.0, ..default() };
        let mut site = site_of(&ProcSettings { kind: Kind::Planetoids, planetoids, vehicles: false, ..default() });
        for (eye, at) in [(Vec3::new(0.0, 18.0, 0.0), Vec3::new(0.0, 16.0, -3.0)), (Vec3::new(18.0, 0.0, 0.0), Vec3::new(16.0, 0.0, 3.0))] {
            for tool in [Fit::Room, Fit::Wall, Fit::Doorway] {
                assert_eq!(site.aim(eye, at, tool).as_deref(), Some(OFF_LEVEL), "{tool:?}");
            }
            assert!(site.world().buildings.is_empty() && site.w.resource::<Standing>().0.is_empty() && site.w.resource::<SpawnSettings>().history.is_empty());
        }
    }

    #[test]
    fn a_doorway_put_in_a_wall_is_a_way_through_and_z_walls_it_up_again() {
        let mut site = site();
        let (k, mid, out) = site.wall(4.0);
        let (outside, inside) = (mid + out * 1.5, mid - out * 1.2);
        assert!(!site.clear(outside, inside), "open already");
        let (solid, lamps, nodes) = (site.w.resource::<Standing>().0[k].solid.clone(), site.world().lamps.len(), site.world().nav.nodes.len());
        let ways_in = |site: &Site| {
            let nav = &site.world().nav;
            (0..nav.nodes.len()).filter(|n| nav.indoor[*n] && !nav.covered[*n] && nav.nodes[*n].distance(mid + out * 1.2 - Vec3::Y * 1.2) < 0.8 && !nav.adj[*n].is_empty()).count()
        };
        assert_eq!(ways_in(&site), 0);
        assert_eq!(site.aim(mid + out * 5.0 + Vec3::Y * 0.4, mid, Fit::Doorway), None);
        // Through it, for whoever looks and whatever walks; the building's
        // solid triangles are other ones now, tagged its own; its lamps
        // are after the rest, the old ones put out; and there's a way in
        // from outside it, joined to the building's ways and the streets'.
        assert!(site.clear(outside, inside), "no way through");
        let stood = &site.w.resource::<Standing>().0[k];
        assert!(stood.solid != solid && !stood.full.is_empty() && !stood.far.is_empty());
        // (Most of them the ones they were: only what the doorway changed
        // went, and came.)
        let world = site.w.resource::<CollisionWorld>();
        let own: Vec<u32> = stood.solid.iter().cloned().flatten().collect();
        assert!(own.iter().all(|i| world.tag(*i) == Some(TAG + k as u32) && !world.removed(*i)));
        let (old, kept) = (solid[0].len(), own.iter().filter(|i| solid[0].contains(i)).count());
        assert!(kept * 10 > old * 7 && kept < old && solid[0].clone().filter(|i| world.removed(*i)).count() == old - kept, "{kept} of {old} kept");
        let w = site.world();
        assert!(w.lamps.len() > lamps && stood.lamps.end as usize == w.lamps.len() && w.lamps[stood.lamps.start as usize..].iter().all(|l| l.power > 0.0));
        assert_eq!(ways_in(&site), 1, "no way in at the new door");
        let nav = &site.world().nav;
        let door = (0..nav.nodes.len()).find(|n| nav.indoor[*n] && !nav.covered[*n] && nav.nodes[*n].distance(mid + out * 1.2 - Vec3::Y * 1.2) < 0.8).unwrap();
        assert!(!nav.path(site.world().start, door as u32).is_empty(), "the new door isn't joined to the streets");
        // (No more nodes than there were, or hardly: the old ones' places
        // are the new ones'.)
        assert!(nav.nodes.len() < nodes + 12, "{} nodes, from {nodes}", nav.nodes.len());
        assert!(nav.nodes.iter().all(|p| p.is_finite() && p.y > -10.0) && (0..nav.nodes.len()).all(|n| !nav.path(n as u32, site.world().start).is_empty() || nav.adj[n].is_empty()));
        // Z: a wall again, and no way in there.
        site.take_back();
        assert!(!site.clear(outside, inside), "still open");
        assert_eq!(ways_in(&site), 0);
    }

    #[test]
    fn a_window_has_glass_and_knocking_it_out_fills_it_in() {
        let mut site = site();
        // In the back wall of a room put up on open ground: from behind it.
        assert_eq!(site.aim(Vec3::new(-40.0, 4.0, -40.0), Vec3::new(-33.0, 0.0, -33.0), Fit::Room), None);
        let k = site.world().buildings.len() - 1;
        let b = site.world().buildings[k].clone();
        let size = site.w.resource::<SpawnSettings>().span.max(Vec3::new(1.5, 2.2, 1.5));
        let (at, out) = (b.p(Vec2::new(size.x * 0.5, size.z), 1.5), Vec3::new(b.n.x, 0.0, b.n.y));
        let eye = at + out * 5.0;
        let panes = |site: &Site| {
            let world = site.w.resource::<CollisionWorld>();
            site.w.resource::<Standing>().0[k].panes.clone().filter(|p| !world.pane_broken(*p)).count()
        };
        assert!(panes(&site) == 0 && !site.clear(eye, at - out));
        assert_eq!(site.aim(eye, at, Fit::Window), None);
        let glazed = site.w.resource_mut::<CollisionWorld>().ray(eye, at - out * 2.0).and_then(|h| h.tri).and_then(|t| site.w.resource::<CollisionWorld>().pane_of(t));
        assert!(glazed.is_some_and(|p| site.w.resource::<Standing>().0[k].panes.contains(&p)), "no glass where the window was put: {glazed:?}");
        assert!(panes(&site) == 1 && site.clear(eye, at - out), "{} panes", panes(&site));
        // The drawing and the simulation are told of the pane that came.
        assert_eq!(site.w.resource::<CollisionWorld>().repaned, vec![glazed.unwrap()]);
        // Knocked out (the glass itself pointed at): a wall again, the
        // pane gone without a sound.
        assert_eq!(site.aim(eye, at, Fit::Remove), None);
        assert!(!site.clear(eye, at - out) && panes(&site) == 0, "the window's still there");
        let world = site.w.resource::<CollisionWorld>();
        assert!(world.breaks.is_empty() && world.unsimulated.contains(&glazed.unwrap()) && world.repaned.len() == 2);
        // And again, there: the wall itself goes, all along.
        assert_eq!(site.aim(eye, at, Fit::Remove), None);
        assert!(site.clear(eye, at - out) && site.clear(eye + Vec3::Y, at + Vec3::Y - out));
        // In a facade of window bays, a window is the bay's own: one
        // there already, there's no putting another.
        let (_, mid, out) = site.wall(4.0);
        let said = site.aim(mid + out * 5.0, mid, Fit::Window);
        assert!(said.is_some_and(|s| s.contains("window") || s.contains("room")));
    }

    #[test]
    fn a_wall_blown_open_stays_open_as_the_building_is_worked_on_and_is_mended_by_the_tool_for_it() {
        let mut site = site();
        site.w.init_resource::<crate::destruction::Wounds>();
        site.w.init_resource::<crate::effects::Gibs>();
        site.w.init_resource::<crate::effects::Effects>();
        site.w.init_resource::<crate::sfx::Sfx>();
        site.w.init_resource::<crate::props::Props>();
        site.w.init_resource::<crate::PlayerSettings>();
        site.w.init_resource::<crate::possess::Possession>();
        site.w.init_resource::<Time>();
        site.w.init_resource::<ButtonInput<MouseButton>>();
        site.w.insert_resource(crate::effects::Decals(CollisionWorld::new(Vec::new(), 5.0)));
        let (blow, edit) = (site.w.register_system(crate::destruction::work), site.w.register_system(crate::edit::work));
        let frame = |site: &mut Site| [blow, edit, site.work, blow].into_iter().for_each(|s| site.w.run_system(s).unwrap());
        frame(&mut site);
        // A room put up on open ground, its back wall blown in from
        // outside it.
        assert_eq!(site.aim(Vec3::new(-40.0, 4.0, -40.0), Vec3::new(-33.0, 0.0, -33.0), Fit::Room), None);
        let k = site.world().buildings.len() - 1;
        let b = site.world().buildings[k].clone();
        let size = site.w.resource::<SpawnSettings>().span.max(Vec3::new(1.5, 2.2, 1.5));
        let (at, out) = (b.p(Vec2::new(size.x * 0.5, size.z), 1.4), Vec3::new(b.n.x, 0.0, b.n.y));
        let (eye, inside) = (at + out * 5.0, at - out);
        assert!(!site.clear(eye, inside), "open already");
        site.w.resource_mut::<crate::destruction::Wounds>().blast(at + out * 0.1, 4.0);
        frame(&mut site);
        assert!(site.clear(eye, inside), "no hole");
        // Worked on (a doorway put in its front), it's built again: with
        // the hole in it.
        let front = b.p(Vec2::new(size.x * 0.5, 0.0), 1.2);
        site.aim(front - out * 5.0, front, Fit::Doorway);
        frame(&mut site);
        assert!(site.clear(eye, inside) && site.w.resource::<Standing>().0[k].bites.len() == 1, "the hole's gone");
        // And mended, whole.
        let edge = [2.0, 1.5, 1.0, -1.0, -1.5, -2.0].into_iter().map(|x| at + Vec3::new(b.n.y, 0.0, -b.n.x) * x).find(|p| !site.w.resource_mut::<CollisionWorld>().clear_past_glass(*p + out, *p - out)).expect("some of the wall");
        let mut player = site.w.resource_mut::<Player>();
        let way = (edge - eye).normalize();
        player.place(eye, way);
        player.pitch = way.y.asin();
        let mut s = site.w.resource_mut::<SpawnSettings>();
        (s.chosen, s.request) = (Spawnable::Mend, Some(Spawnable::Mend));
        frame(&mut site);
        assert_eq!(site.w.resource::<SpawnSettings>().note.as_ref().map(|n| n.0.as_str()), Some("Mended the building"));
        assert!(!site.clear(eye, inside) && site.w.resource::<Standing>().0[k].bites.is_empty(), "still a hole");
    }

    #[test]
    fn a_room_begun_on_open_ground_is_built_onto_walled_across_and_taken_away() {
        let mut site = site();
        let buildings = site.world().buildings.len();
        // Out on the grass beyond the streets.
        let (eye, ground) = (Vec3::new(-40.0, 4.0, -40.0), Vec3::new(-33.0, 0.0, -33.0));
        assert_eq!(site.aim(eye, ground, Fit::Room), None);
        assert_eq!(site.world().buildings.len(), buildings + 1);
        let k = buildings;
        let b = site.world().buildings[k].clone();
        let middle = b.p(b.rooms[0].middle(), 0.0);
        // A floor underfoot and a roof overhead in the middle of it, walls
        // about it, its door towards whoever put it up.
        let size = site.w.resource::<SpawnSettings>().span.max(Vec3::new(1.5, 2.2, 1.5));
        assert!(!site.clear(middle + Vec3::Y, middle - Vec3::Y * 0.5) && !site.clear(middle + Vec3::Y, middle + Vec3::Y * (size.y + 1.0)));
        let front = b.p(Vec2::new(size.x * 0.5, 0.0), 1.2);
        let away = Vec3::new(b.n.x, 0.0, b.n.y);
        assert!(site.clear(front - away * 2.0, middle + Vec3::Y * 1.2), "its door's shut");
        assert!(!site.clear(middle + Vec3::Y * 1.2, middle + Vec3::Y * 1.2 + away * (size.z + 2.0)), "its back's open");
        assert_eq!(site.w.resource::<Standing>().0.len(), buildings + 1);
        assert!(site.w.resource::<Standing>().0[k].lamps.len() == 1 && !site.w.resource::<Standing>().0[k].full.is_empty());
        // A room onto its back wall, from outside behind it: through the
        // doorway between them from one to the other.
        let back = b.p(Vec2::new(size.x * 0.5, size.z), 1.2);
        assert_eq!(site.aim(back + away * 5.0, back, Fit::Room), None);
        assert_eq!(site.world().buildings[k].rooms.len(), 2);
        assert!(site.clear(middle + Vec3::Y * 1.2, back + away * 1.5), "no doorway through to the new room");
        // A wall across the first room (pointing at its floor from the
        // door), then the whole room taken away; Z, three times: none of
        // it was ever there.
        assert_eq!(site.aim(front - away * 1.0 + Vec3::Y * 0.4, middle, Fit::Wall), None);
        assert_eq!(site.world().buildings[k].rooms.len(), 3);
        assert_eq!(site.aim(front - away * 1.0 + Vec3::Y * 0.4, middle.lerp(front - Vec3::Y * 1.2, 0.5), Fit::Remove), None);
        assert_eq!(site.world().buildings[k].rooms.len(), 2);
        for rooms in [3, 2, 1, 0] {
            site.take_back();
            assert_eq!(site.world().buildings[k].rooms.len(), rooms);
        }
        assert!(site.clear(middle + Vec3::Y, middle + Vec3::Y * (size.y + 1.0)) && site.w.resource::<Standing>().0[k].full.is_empty());
        // Where there's nothing to do it to, it says so.
        assert!(site.aim(eye, ground, Fit::Doorway).is_some() && site.aim(eye, eye + Vec3::Y * 10.0, Fit::Room).is_some());
    }

    #[test]
    fn a_rooms_outside_walls_are_knocked_out_one_after_another_and_walled_up_again() {
        let mut site = site();
        let k = site.world().buildings.len();
        let (eye, ground) = (Vec3::new(-40.0, 4.0, -40.0), Vec3::new(-33.0, 0.0, -33.0));
        assert_eq!(site.aim(eye, ground, Fit::Room), None);
        let b = site.world().buildings[k].clone();
        let size = site.w.resource::<SpawnSettings>().span.max(Vec3::new(1.5, 2.2, 1.5));
        let (middle, right, away) = (b.p(b.rooms[0].middle(), 1.2), Vec3::new(b.d.x, 0.0, b.d.y), Vec3::new(b.n.x, 0.0, b.n.y));
        // Its back wall knocked out from behind it, then a side wall from
        // beside it, then the other: each is down, and stays down as the
        // next goes. (Pointing at the second was taken for pointing at the
        // first, which was put back up.)
        let (back, side, other) = (middle + away * (size.z * 0.5), middle + right * (size.x * 0.5), middle - right * (size.x * 0.5));
        let out = |site: &mut Site, wall: Vec3| site.clear(middle, wall + (wall - middle).normalize() * 2.0);
        assert!(!out(&mut site, back) && !out(&mut site, side) && !out(&mut site, other));
        assert_eq!(site.aim(back + away * 5.0, back, Fit::Remove), None);
        assert!(out(&mut site, back) && !out(&mut site, side));
        assert_eq!(site.aim(side + right * 5.0, side, Fit::Remove), None);
        assert!(out(&mut site, back) && out(&mut site, side) && !out(&mut site, other));
        assert_eq!(site.aim(other - right * 5.0, other, Fit::Remove), None);
        assert!(out(&mut site, back) && out(&mut site, side) && out(&mut site, other));
        // A room dragged out along the front wall from inside the room
        // (2 m along it, on its inside face) is that far along and as far
        // out as the options have it: there's no pointing at the floor
        // beyond a wall from behind it. (It was as far out as the sight
        // came down to the floor's level, past the wall.) Taken back.
        let reach = |outline: &[Vec2]| outline.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let eye = middle + Vec3::Y * 0.3;
        assert_eq!(site.drag(eye, b.p(Vec2::new(0.5, 0.3), 0.8), b.p(Vec2::new(2.5, 0.3), 0.8), Fit::Room), None);
        let (lo, hi) = reach(&site.world().buildings[k].rooms.last().unwrap().outline);
        assert!((lo - Vec2::new(0.5, -size.z)).abs().max_element() < 0.02 && (hi - Vec2::new(2.5, 0.0)).abs().max_element() < 0.02, "from {lo} to {hi}");
        site.take_back();
        // A room on the roof, and a click on its back wall from down on
        // the ground behind (the sight going up past the level of that
        // room's floor on its way to the wall): a room against it as big
        // as the options have it. (Let go where the button went down is
        // no drag: it was taken for dragged out from where the sight
        // crossed that level.) Both taken back.
        assert_eq!(site.aim(middle + away * 9.0 + Vec3::Y * 9.0, middle + Vec3::Y * (size.y - 1.2), Fit::Room), None);
        assert_eq!(site.world().buildings[k].rooms.len(), 2);
        let (from, wall) = (back + away * 5.0, back + Vec3::Y * (size.y + 0.3));
        site.w.resource_mut::<SpawnSettings>().dragged = Some((from, (wall - from).normalize()));
        assert_eq!(site.aim(from, wall, Fit::Room), None);
        let upper = site.world().buildings[k].rooms.last().unwrap().clone();
        let (lo, hi) = reach(&upper.outline);
        assert!(upper.y.0 == size.y && (hi - lo - Vec2::new(size.x, size.z)).abs().max_element() < 0.02 && (lo.y - size.z).abs() < 0.02, "{upper:?}");
        site.take_back();
        site.take_back();
        // "Room wall" by the floor's edge where a wall's down puts that
        // one back; the rest stay down. And "Knock out" on what's left of
        // a wall that's down (its end, by the corner) fills it in.
        let floor = |wall: Vec3| wall.lerp(middle, 0.25) - Vec3::Y * 1.2;
        assert_eq!(site.aim(middle + Vec3::Y * 0.3, floor(side), Fit::Wall), None);
        assert!(out(&mut site, back) && !out(&mut site, side) && out(&mut site, other) && site.world().buildings[k].rooms.len() == 1);
        let end = b.p(Vec2::new(0.02, size.z), 1.2);
        assert_eq!(site.aim(end + away * 5.0, end, Fit::Remove), None);
        assert!(!out(&mut site, back) && !out(&mut site, side) && out(&mut site, other));
    }

    #[test]
    fn rooms_doorways_and_windows_are_dragged_to_size() {
        let mut site = site();
        let k = site.world().buildings.len();
        // On open ground: from where the button went down, 5 m across the
        // view and 3.5 m away; as high as the options have it.
        let (eye, ground) = (Vec3::new(-40.0, 4.0, -40.0), Vec3::new(-33.0, 0.0, -33.0));
        let (across, ahead) = ((ground - eye).cross(Vec3::Y).normalize(), Vec3::new(1.0, 0.0, 1.0).normalize());
        assert_eq!(site.drag(eye, ground, ground + across * 5.0 + ahead * 3.5, Fit::Room), None);
        let b = site.world().buildings[k].clone();
        let span = site.w.resource::<SpawnSettings>().span;
        let deep = 3.5;
        assert_eq!(b.rooms.len(), 1);
        let reach = |outline: &[Vec2]| outline.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let (lo, hi) = reach(&b.rooms[0].outline);
        assert!(lo.abs().max_element() < 1e-3 && (hi - Vec2::new(5.0, deep)).abs().max_element() < 0.02 && b.rooms[0].y.1 == span.y, "{:?}", b.rooms[0]);
        // (One corner of it where the button went down, the far one where
        // it was let go; its door in the side towards whoever put it up.)
        let corners = [b.p(Vec2::ZERO, 0.0), b.p(Vec2::new(5.0, 0.0), 0.0), b.p(Vec2::new(0.0, deep), 0.0), b.p(Vec2::new(5.0, deep), 0.0)];
        assert!(corners[..2].iter().any(|p| p.distance(ground) < 0.05) && corners[2..].iter().any(|p| p.distance(ground + across * 5.0 + ahead * 3.5) < 0.05), "{corners:?}");
        assert!(b.links.iter().any(|l| matches!(l.way, Way::Door { .. }) && l.at.distance(Vec2::new(2.5, 0.0)) < 0.02), "{:?}", b.links);
        // Towards whoever puts it up, it's as big, its door still on the
        // nearer side: another, begun further off, to one side.
        // (Across and away are as the view has them when the button goes
        // down.)
        let far = ground + ahead * 3.5 - across * 12.0;
        let (right, on) = ((far - eye).cross(Vec3::Y).normalize(), ((far - eye) * Vec3::new(1.0, 0.0, 1.0)).normalize());
        let let_go = far + right * 4.0 - on * 3.0;
        assert_eq!(site.drag(eye, far, let_go, Fit::Room), None);
        let other = site.world().buildings[k + 1].clone();
        let (lo, hi) = reach(&other.rooms[0].outline);
        assert!(lo.abs().max_element() < 1e-3 && (hi - Vec2::new(4.0, 3.0)).abs().max_element() < 0.02, "{:?}", other.rooms[0]);
        assert!([other.p(Vec2::ZERO, 0.0), other.p(Vec2::new(4.0, 0.0), 0.0)].iter().any(|p| p.distance(let_go) < 0.05));
        assert!([other.p(Vec2::new(0.0, 3.0), 0.0), other.p(Vec2::new(4.0, 3.0), 0.0)].iter().any(|p| p.distance(far) < 0.05));
        // A window dragged out on its back wall, from outside: from corner
        // to corner. And a doorway beside it: from the floor up to as high
        // as it's dragged.
        let (out, on_wall) = (Vec3::new(b.n.x, 0.0, b.n.y), |x: f32, y: f32| b.p(Vec2::new(x, deep), y));
        let eye = on_wall(2.5, 1.5) + out * 6.0;
        assert_eq!(site.drag(eye, on_wall(0.8, 1.0), on_wall(2.4, 2.25), Fit::Window), None);
        assert_eq!(site.drag(eye, on_wall(3.0, 0.4), on_wall(4.5, 2.6), Fit::Doorway), None);
        let links = site.world().buildings[k].links.clone();
        let window = links.iter().find_map(|l| if let Way::Window { w, sill, head, .. } = l.way { Some((l.at.x, w, sill, head)) } else { None }).expect("a window");
        assert!((Vec4::from(window) - Vec4::new(1.6, 1.6, 1.0, 2.25)).abs().max_element() < 0.03, "{window:?}");
        let door = links.iter().filter(|l| l.at.y > 1.0).find_map(|l| if let Way::Door { w, h } = l.way { Some((l.at.x, w, h)) } else { None }).expect("a doorway");
        assert!((Vec3::from(door) - Vec3::new(3.75, 1.5, 2.6)).abs().max_element() < 0.03, "{door:?}");
        // Through each, as far as it goes and no further.
        let through = |site: &mut Site, x: f32, y: f32| site.clear(on_wall(x, y) + out * 2.0, on_wall(x, y) - out * 1.0);
        assert!(through(&mut site, 1.6, 1.6) && !through(&mut site, 1.6, 0.8) && !through(&mut site, 2.6, 1.6));
        assert!(through(&mut site, 3.75, 2.4) && through(&mut site, 3.1, 0.3) && !through(&mut site, 3.75, 2.8));
        // A room against its side wall, dragged from the wall out over the
        // ground: that far along the wall, that far out from it, as high
        // as the room it's built onto.
        let (side, side_out) = (|z: f32, y: f32| b.p(Vec2::new(5.0, z), y), Vec3::new(b.d.x, 0.0, b.d.y));
        let eye = side(1.5, 2.5) + side_out * 8.0;
        assert_eq!(site.drag(eye, side(0.5, 0.6), side(3.0, 0.0) + side_out * 2.5, Fit::Room), None);
        let room = site.world().buildings[k].rooms.last().unwrap().clone();
        let (lo, hi) = reach(&room.outline);
        assert!((lo - Vec2::new(5.0, 0.5)).abs().max_element() < 0.03 && (hi - Vec2::new(7.5, 3.0)).abs().max_element() < 0.03 && room.y == (0.0, span.y), "{room:?}");
        // Along its other side wall alone: that far along it, and as far
        // out as the options have it.
        let (side, side_out) = (|z: f32, y: f32| b.p(Vec2::new(0.0, z), y), -Vec3::new(b.d.x, 0.0, b.d.y));
        let eye = side(1.5, 1.5) + side_out * 8.0;
        assert_eq!(site.drag(eye, side(1.0, 1.0), side(3.0, 1.4), Fit::Room), None);
        let room = site.world().buildings[k].rooms.last().unwrap().clone();
        let (lo, hi) = reach(&room.outline);
        assert!((lo - Vec2::new(-span.z, 1.0)).abs().max_element() < 0.03 && (hi - Vec2::new(0.0, 3.0)).abs().max_element() < 0.03, "{room:?}");
        // On its roof: a room of its own, from where the button went down
        // to where it was let go.
        let eye = b.p(Vec2::new(2.5, -6.0), 9.0);
        assert_eq!(site.drag(eye, b.p(Vec2::new(1.0, 1.0), span.y), b.p(Vec2::new(3.5, 3.0), span.y), Fit::Room), None);
        let room = site.world().buildings[k].rooms.last().unwrap().clone();
        let (lo, hi) = reach(&room.outline);
        assert!((lo - Vec2::new(1.0, 1.0)).abs().max_element() < 0.03 && (hi - Vec2::new(3.5, 3.0)).abs().max_element() < 0.03 && room.y == (span.y, 2.0 * span.y), "{room:?}");
        // Begun where a building stands (in front of the first, and over
        // its front 2 m in): no building of its own, but a room of that
        // one, and one room with the room it's over, no wall between
        // them. Taken back, the wall's there again.
        let eye = Vec3::new(-40.0, 4.0, -40.0);
        let rooms = site.world().buildings[k].rooms.len();
        let (inside, before) = (b.p(Vec2::new(1.0, 1.0), 1.2), b.p(Vec2::new(1.0, -1.5), 1.2));
        assert!(!site.clear(inside, before));
        assert_eq!(site.drag(eye, ground - ahead * 3.0, ground + across * 2.0 + ahead * 2.0, Fit::Room), None);
        let now = &site.world().buildings[k];
        let porch = now.rooms.last().unwrap();
        let (lo, hi) = reach(&porch.outline);
        assert!(site.world().buildings.len() == k + 2 && now.rooms.len() == rooms + 1, "{} buildings, {:?}", site.world().buildings.len(), now.rooms.iter().map(|r| (r.outline.clone(), r.y)).collect::<Vec<_>>());
        assert!((lo - Vec2::new(0.0, -3.0)).abs().max_element() < 0.03 && (hi - Vec2::new(2.0, 0.0)).abs().max_element() < 0.03 && porch.y == now.rooms[0].y, "{porch:?}");
        assert!(site.clear(inside, before) && !site.clear(before, b.p(Vec2::new(1.0, -4.5), 1.2)), "not one room with the first");
        site.take_back();
        assert!(!site.clear(inside, before) && site.world().buildings[k].rooms.len() == rooms);
        // Hardly dragged at all, it's a click: as the options have it.
        let eye = Vec3::new(-12.0, 4.0, -40.0);
        let ground = eye + Vec3::new(7.0, -4.0, 7.0);
        assert_eq!(site.drag(eye, ground, ground + Vec3::new(0.1, 0.0, -0.1), Fit::Room), None);
        assert_eq!(site.world().buildings.len(), k + 3);
        let hut = site.world().buildings.last().unwrap().rooms[0].clone();
        assert!(((reach(&hut.outline).1 - reach(&hut.outline).0) - Vec2::new(span.x, span.z)).abs().max_element() < 0.02 && hut.y.1 == span.y, "{hut:?}");
    }

    #[test]
    fn stairs_put_in_a_room_are_a_way_up_onto_its_roof_and_knocked_out_are_gone() {
        let mut site = site();
        let k = site.world().buildings.len();
        // A room 7 m by 6 on open ground; from inside its door, the floor
        // by its back wall pointed at.
        // (By the streets: a building out on the grass, with no way to it,
        // has no ways about it.)
        site.w.resource_mut::<SpawnSettings>().span = Vec3::new(7.0, 3.0, 6.0);
        let ground = site.world().nav.nodes[site.world().start as usize] + Vec3::new(9.0, 0.0, 4.0);
        assert_eq!(site.aim(ground + Vec3::new(-7.0, 4.0, -7.0), ground, Fit::Room), None);
        let b = site.world().buildings[k].clone();
        assert!(b.base.abs() < 0.3 && b.rooms.len() == 1, "{} {:?}", b.base, b.rooms);
        let nodes = site.world().nav.nodes.len();
        assert_eq!(site.aim(b.p(Vec2::new(3.5, 1.0), 1.6), b.p(Vec2::new(3.5, 5.0), 0.0), Fit::Stairs), None);
        let now = site.world().buildings[k].clone();
        let stairs = now.rooms.iter().position(|r| matches!(r.kind, Use::Stairs { .. })).expect("a room of stairs");
        assert!(now.rooms.len() == 4 && now.links.iter().any(|l| l.a == stairs as u32 && l.way == Way::Flight), "{:?}", now.links);
        // Up it: solid under foot halfway up, halfway along; and there's a
        // way from the streets onto the roof, where there was none.
        let middle = now.rooms[stairs].middle();
        let hit = site.w.resource_mut::<CollisionWorld>().ray(now.p(middle, 2.9), now.p(middle, -1.0)).unwrap();
        assert!((2.9 - 3.9 * hit.t - 1.5).abs() < 0.1, "the flight's at {} there", 2.9 - 3.9 * hit.t);
        let world = site.world();
        let on_roof: Vec<usize> = (0..world.nav.nodes.len()).filter(|n| (world.nav.nodes[*n].y - b.base - 3.0).abs() < 0.3 && b.rooms[0].holds(b.local(world.nav.nodes[*n]).0, 0.0)).collect();
        assert!(world.nav.nodes.len() > nodes && !on_roof.is_empty(), "no nodes on the roof: {} nodes, from {nodes}", world.nav.nodes.len());
        assert!(on_roof.iter().any(|n| !world.nav.path(world.start, *n as u32).is_empty()), "no way up onto the roof");
        // Knocked out (the flight itself pointed at, from its foot): a room
        // again, no way up. Z: stairs again.
        let foot = now.p(Vec2::new(6.4, 5.2), 1.5);
        assert_eq!(site.aim(foot, now.p(Vec2::new(3.5, 5.2), 1.2), Fit::Remove), None);
        let after = site.world().buildings[k].clone();
        assert!(after.rooms.len() == 4 && !after.rooms.iter().any(|r| matches!(r.kind, Use::Stairs { .. })) && !after.links.iter().any(|l| l.way == Way::Flight), "{:?}", after.rooms);
        site.take_back();
        assert!(site.world().buildings[k].rooms.iter().any(|r| matches!(r.kind, Use::Stairs { .. })));
        // Where there's no room for any, it says so.
        site.w.resource_mut::<SpawnSettings>().span = Vec3::new(4.0, 3.0, 4.0);
        assert_eq!(site.aim(Vec3::new(-25.0, 4.0, -40.0), Vec3::new(-18.0, 0.0, -33.0), Fit::Room), None);
        let small = site.world().buildings[k + 1].clone();
        assert!(site.aim(small.p(Vec2::new(2.0, 1.0), 1.6), small.p(Vec2::new(2.0, 3.0), 0.0), Fit::Stairs).is_some_and(|s| s.contains("long enough")));
    }

    #[test]
    fn on_the_grid_what_the_tools_put_up_lines_up() {
        let mut site = site();
        site.w.resource_mut::<SpawnSettings>().snap = true;
        let k = site.world().buildings.len();
        let on_grid = |v: f32, step: f32| ((v / step).round() * step - v).abs() < 1e-3;
        // A room begun on open ground, looked at askew: square to the
        // world, its corners on the half metres.
        let (eye, ground) = (Vec3::new(-40.3, 4.0, -40.1), Vec3::new(-33.17, 0.0, -31.62));
        assert_eq!(site.aim(eye, ground, Fit::Room), None);
        let b = site.world().buildings[k].clone();
        assert!(b.d.abs().max_element() > 0.999 && b.n.abs().max_element() > 0.999 && on_grid(b.o.x, GRID) && on_grid(b.o.y, GRID), "{} {} {}", b.o, b.d, b.n);
        assert!(b.rooms[0].outline.iter().all(|q| on_grid(q.x, GRID) && on_grid(q.y, GRID)), "{:?}", b.rooms[0].outline);
        // Dragged out: as many half metres across and away as is nearest.
        let (eye, ground) = (Vec3::new(-25.3, 4.0, -40.1), Vec3::new(-18.17, 0.0, -31.62));
        assert_eq!(site.drag(eye, ground, ground + Vec3::new(-4.3, 0.0, 3.2), Fit::Room), None);
        let hut = site.world().buildings[k + 1].clone();
        assert!(hut.d.abs().max_element() > 0.999 && hut.rooms[0].outline.iter().all(|q| on_grid(q.x, GRID) && on_grid(q.y, GRID)), "{:?}", hut.rooms[0].outline);
        assert!((hut.rooms[0].outline[2] - Vec2::new(4.5, 3.0)).abs().max_element() < 1e-3 && hut.rooms[0].y.1 == 3.0, "{:?}", hut.rooms[0]);
        // A window in its back wall, dragged from anywhere to anywhere:
        // its edges on the quarter metres, along and up. A room against its
        // side: its corners on the half metres. A wall across it: likewise.
        let deep = b.rooms[0].outline[2].y;
        let (out, on_wall) = (Vec3::new(b.n.x, 0.0, b.n.y), |x: f32, y: f32| b.p(Vec2::new(x, deep), y));
        let eye = on_wall(2.0, 1.5) + out * 6.0;
        assert_eq!(site.drag(eye, on_wall(0.83, 0.93), on_wall(2.4, 2.08), Fit::Window), None);
        let window = site.world().buildings[k].links.iter().find_map(|l| if let Way::Window { w, sill, head, .. } = l.way { Some((l.at.x, w, sill, head)) } else { None }).expect("a window");
        assert!((Vec4::from(window) - Vec4::new(1.625, 1.75, 1.0, 2.0)).abs().max_element() < 1e-3, "{window:?}");
        let wide = b.rooms[0].outline[1].x;
        let (side, side_out) = (|z: f32, y: f32| b.p(Vec2::new(wide, z), y), Vec3::new(b.d.x, 0.0, b.d.y));
        assert_eq!(site.aim(side(2.13, 1.5) + side_out * 8.0, side(2.13, 1.5), Fit::Room), None);
        let rooms = site.world().buildings[k].rooms.clone();
        assert!(rooms.len() == 2 && rooms[1].outline.iter().all(|q| on_grid(q.x, GRID) && on_grid(q.y, GRID)), "{:?}", rooms[1].outline);
        let front = b.p(Vec2::new(wide * 0.5, 0.0), 0.0) - out * 1.0 + Vec3::Y * 1.6;
        assert_eq!(site.aim(front, b.p(Vec2::new(wide * 0.5 + 0.1, deep * 0.5 + 0.17), 0.0), Fit::Wall), None);
        let rooms = site.world().buildings[k].rooms.clone();
        assert!(rooms.len() == 3 && rooms.iter().all(|r| r.outline.iter().all(|q| on_grid(q.x, GRID) && on_grid(q.y, GRID))), "{rooms:?}");
    }

    #[test]
    fn buildings_are_drawn_in_full_near_by_and_from_afar_further_off() {
        let mut site = site();
        let (k, mid, out) = site.wall(4.0);
        let shown = |site: &mut Site| {
            let stood = &site.w.resource::<Standing>().0[k];
            let (full, far) = (stood.full.clone(), stood.far.clone());
            let seen = |e: &Entity| *site.w.get::<Visibility>(*e).unwrap() != Visibility::Hidden;
            (full.iter().filter(|e| seen(e)).count() == full.len(), far.iter().filter(|e| seen(e)).count() == far.len(), full.iter().any(seen), far.iter().any(seen))
        };
        let look_from = |site: &mut Site, eye: Vec3| {
            let camera = site.w.query_filtered::<Entity, With<MainCamera>>().single(&site.w).unwrap();
            *site.w.get_mut::<GlobalTransform>(camera).unwrap() = GlobalTransform::from_translation(eye);
            site.w.run_system(site.detail).unwrap();
            shown(site)
        };
        assert_eq!(look_from(&mut site, mid + out * 400.0), (false, true, false, true));
        assert_eq!(look_from(&mut site, mid + out * 10.0), (true, false, true, false));
        // (Not straight back again a little further off than it came in at.)
        assert_eq!(look_from(&mut site, mid + out * (NEAR + 5.0)), (true, false, true, false));
        assert_eq!(look_from(&mut site, mid + out * (NEAR + SLACK + 10.0)), (false, true, false, true));
        // As near as the settings say (and none in full at 0); aiming, as
        // many times further as the view's magnified.
        site.w.insert_resource(crate::PlayerSettings { building_detail: 200.0, building_slack: 0.0, ..default() });
        assert_eq!(look_from(&mut site, mid + out * 190.0), (true, false, true, false));
        assert_eq!(look_from(&mut site, mid + out * 210.0), (false, true, false, true));
        site.w.resource_mut::<crate::PlayerSettings>().building_detail = 0.0;
        assert_eq!(look_from(&mut site, mid + out * 2.0), (false, true, false, true));
        site.w.insert_resource(crate::PlayerSettings::default());
        let aim = |site: &mut Site, zoom: f32, aim: f32| {
            let mut p = site.w.resource_mut::<crate::player::Player>();
            (p.zoom, p.aim) = (zoom, aim);
        };
        aim(&mut site, 3.0, 1.0);
        assert_eq!(look_from(&mut site, mid + out * (NEAR * 3.0 - 5.0)), (true, false, true, false));
        aim(&mut site, 1.0, 0.0);
        assert_eq!(look_from(&mut site, mid + out * (NEAR * 3.0 - 5.0)), (false, true, false, true));
        // One an eye through a warp is near is in full, and for a moment
        // after no eye's there; then as from afar again.
        let eye = |at: Vec3| crate::warp_view::Eye { at, frustum: default() };
        site.w.insert_resource(crate::warp_view::Eyes(vec![eye(mid + out * 10.0)]));
        site.w.insert_resource(Time::<()>::default());
        assert_eq!(look_from(&mut site, mid + out * 400.0), (true, false, true, false));
        site.w.insert_resource(crate::warp_view::Eyes(vec![]));
        site.w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(LINGER * 0.5));
        assert_eq!(look_from(&mut site, mid + out * 400.0), (true, false, true, false));
        site.w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(LINGER));
        assert_eq!(look_from(&mut site, mid + out * 400.0), (false, true, false, true));
        // Changed while it's near, it's still drawn in full.
        look_from(&mut site, mid + out * 5.0);
        assert_eq!(site.aim(mid + out * 5.0 + Vec3::Y * 0.4, mid, Fit::Doorway), None);
        site.w.flush();
        assert_eq!(shown(&mut site), (true, false, true, false));
    }
}
