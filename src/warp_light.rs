//! Light through warps: a lamp near an open end lights what's beyond its
//! twin, as through a hole into the place the twin is at.
//!
//! No light of Bevy's goes through anything, so each light that reaches an
//! open end gets another beyond the twin ([`Through`], from a pool of
//! [`MOST`]): a spot light where the light itself would be seen from there
//! (its place taken through the warp), shining out of the twin's opening.
//! A lamp that lights all round (a blast's flash, a vehicle's glow, the
//! goal's) is a cone from there wide enough for the whole opening
//! ([`point_through`]); a beam (the flashlight, headlights) is the same
//! beam, turned as the warp turns things ([`beam_through`]). Only what
//! goes through the opening is to light anything, and a cone lights all
//! that's in it from its tip on: so each has a shade ([`Shade`]) just in
//! front of it, a sheet with a hole the shape the opening has seen from
//! there ([`hole`]), which casts its shadow on everything else; nothing
//! else casts a shadow in it (the shade's on a layer of its own, the
//! light's on that and [`LIT_LAYER`], which every camera sees and nothing
//! drawn is on), unless the beam it's for casts shadows: then the world
//! does in it too. So the light out of a warp is the opening's shape, a
//! beam half on the opening comes out as half a beam, and the ground
//! behind an end stood in the open stays dark. The lamps in buildings,
//! whose light is baked into the world's faces ([`crate::lamps`]), shine
//! through too: the strongest few near each end ([`LAMPS`]), lighting the
//! world's faces beyond as well as what moves there (nothing's baked of
//! them on that side).
//!
//! What's left: the light that went into an end still lights what's behind
//! that end too (a beam's spot on the ground beyond an end stood in the
//! open), unless the wall it's on is in the way; light goes through one
//! warp, not on through the next; what stands between a light out of a
//! warp and its opening, behind the end, is lit by it; and the sun's
//! doesn't go through at all.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::light::NotShadowReceiver;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::collision::CollisionWorld;
use crate::models::BODY_LAYER;
use crate::procedural::lighting::Lamp;
use crate::procedural::warp::{Gate, Warps};
use crate::warp_view::LIT_LAYER;
use crate::{CurrentWorld, Level, PlayerSettings};

/// The most lights there may be shining out of warps at once: those that
/// light the most beyond.
pub const MOST: usize = 12;
/// How many of the lamps in buildings near an end shine through it.
const LAMPS: usize = 2;
/// The widest a cone out of an opening may be (its half angle).
const WIDEST: f32 = 1.5;
/// A shade: how far in front of its light it is (m), nothing nearer the
/// light than [`NEAR`] casting a shadow in it; and how far out from the
/// light's middle line it reaches, for each metre along it (wider than
/// the widest cone).
const SHADE: f32 = 0.05;
const NEAR: f32 = 0.02;
const EDGE: f32 = 16.0;
/// The shade of the light in slot `k` is on this layer plus `k`: its own
/// light's alone to cast a shadow of.
const SHADE_LAYER: usize = 48;

/// A light shining out of a warp, for one that reaches its other end: which
/// of the pool it is, its shade, and the hole in that as it was last made.
#[derive(Component)]
pub struct Through {
    slot: usize,
    shade: Entity,
    mesh: Handle<Mesh>,
    hole: Vec<Vec2>,
}

/// The sheet in front of a light out of a warp, with the opening's shape
/// cut out of it.
#[derive(Component)]
pub struct Shade;

pub struct WarpLightPlugin;

impl Plugin for WarpLightPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            shine.after(TransformSystems::Propagate).before(bevy::light::SimulationLightSystems::UpdateBounds).before(bevy::light::SimulationLightSystems::AssignLightsToClusters),
        );
    }
}

/// A light out of a warp, as it's to be: where it is and which way it
/// shines, how wide (its half angle), and the rest as a [`SpotLight`] has
/// it; whether the world casts shadows in it; the hole in its shade
/// ([`hole`]); and how much it lights (what's chosen by, with too many).
#[derive(Clone, Debug)]
struct Beam {
    at: Vec3,
    turn: Quat,
    outer: f32,
    inner: f32,
    color: Color,
    intensity: f32,
    range: f32,
    casts: bool,
    faces: bool,
    hole: Vec<Vec2>,
    worth: f32,
}

/// How far `at` is from the opening of `g` (m): from the nearest point of
/// it.
fn off(g: &Gate, at: Vec3) -> f32 {
    let l = g.local(at);
    (l - Vec3::new(l.x.clamp(-g.half.x, g.half.x), l.y.clamp(-g.half.y, g.half.y), 0.0)).length()
}

/// The share of the opening of `g` that's lit from `at`: of its middle and
/// the middles of its quarters, how many have nothing of the world between.
fn lit(world: &mut CollisionWorld, g: &Gate, at: Vec3) -> f32 {
    let spots = [(0.0, 0.0), (-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    let clear = spots.iter().filter(|(x, y)| world.raycast_static(at, g.out(Vec3::new(x * g.half.x, y * g.half.y, 0.0))).is_none()).count();
    clear as f32 / spots.len() as f32
}

/// The part of the polygon `of` where `side` is nought or more.
fn kept<T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<f32, Output = T>>(of: &[T], side: impl Fn(T) -> f32) -> Vec<T> {
    let mut out = Vec::with_capacity(of.len() + 2);
    for (k, &a) in of.iter().enumerate() {
        let b = of[(k + 1) % of.len()];
        let (sa, sb) = (side(a), side(b));
        if sa >= 0.0 {
            out.push(a);
        }
        if (sa >= 0.0) != (sb >= 0.0) {
            out.push(a + (b - a) * (sa / (sa - sb)));
        }
    }
    out
}

/// The opening of `exit` as a light at `from`, turned `turn`, has it before
/// it: its outline a metre along the light's middle line, across and up as
/// the light's own axes go, round anticlockwise seen from the light; no
/// further out than [`EDGE`]. Nothing, if none of it is ahead of the light.
fn hole(exit: &Gate, from: Vec3, turn: Quat) -> Vec<Vec2> {
    let back = turn.inverse();
    let ahead = kept(&exit.corners().map(|c| back * (c - from)), |p: Vec3| -p.z - 1e-3);
    let mut flat: Vec<Vec2> = ahead.iter().map(|p| Vec2::new(p.x, p.y) / -p.z).collect();
    for (axis, sign) in [(Vec2::X, 1.0), (Vec2::X, -1.0), (Vec2::Y, 1.0), (Vec2::Y, -1.0)] {
        flat = kept(&flat, |p: Vec2| EDGE - sign * p.dot(axis));
    }
    let area: f32 = (0..flat.len()).map(|k| flat[k].perp_dot(flat[(k + 1) % flat.len()])).sum();
    if flat.len() < 3 || area.abs() < 1e-9 {
        return Vec::new();
    }
    if area < 0.0 {
        flat.reverse();
    }
    flat
}

/// A shade's mesh, in its light's own axes: a sheet [`SHADE`] in front of
/// the light, out to past [`EDGE`], but for `hole` ([`hole`]: convex, round
/// anticlockwise). All that's outside each of the hole's sides in turn
/// (overlapping: it's only there to cast a shadow).
fn shade(hole: &[Vec2]) -> Mesh {
    let big = EDGE * 1.25;
    let sheet = vec![Vec2::new(-big, -big), Vec2::new(big, -big), Vec2::new(big, big), Vec2::new(-big, big)];
    let mut parts: Vec<Vec<Vec2>> = Vec::new();
    for k in 0..hole.len() {
        let (a, b) = (hole[k], hole[(k + 1) % hole.len()]);
        let part = kept(&sheet, |p: Vec2| -(b - a).perp_dot(p - a));
        if part.len() >= 3 {
            parts.push(part);
        }
    }
    if hole.len() < 3 {
        parts.push(sheet);
    }
    let (mut positions, mut indices) = (Vec::new(), Vec::new());
    for part in parts {
        let first = positions.len() as u32;
        positions.extend(part.iter().map(|p| [p.x * SHADE, p.y * SHADE, -SHADE]));
        for k in 1..part.len() as u32 - 1 {
            indices.extend([first, first + k, first + k + 1]);
        }
    }
    let n = positions.len();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; n])
        .with_inserted_indices(Indices::U32(indices))
}

/// A light that shines all round at `at`, through end `i`: where the cone
/// beyond the twin is from, which way it shines (at the middle of the
/// twin's opening) and its half angle (all the opening in it, as wide as
/// it may be). None, if the light's in the end's own plane or no nearer its
/// opening than `range`.
fn point_through(warps: &Warps, i: u32, at: Vec3, range: f32) -> Option<(Vec3, Quat, f32)> {
    let g = warps.gate(i)?;
    let twin = warps.gate(g.twin)?;
    if g.front(at).abs() < 1e-3 || off(g, at) >= range {
        return None;
    }
    let from = warps.map(i).point(at);
    let way = (twin.pos - from).try_normalize()?;
    let angle = |p: Vec3| (p - from).try_normalize().map_or(0.0, |d| d.dot(way).clamp(-1.0, 1.0).acos());
    let widest = twin.corners().iter().map(|c| angle(*c)).fold(0.0, f32::max);
    let up = twin.rot * Vec3::Y;
    let up = if up.cross(way).length_squared() < 1e-4 { twin.rot * Vec3::X } else { up };
    Some((from, Transform::IDENTITY.looking_to(way, up).rotation, (widest + 0.03).clamp(0.05, WIDEST)))
}

/// A beam from `at`, turned `turn`, `outer` its half angle, through end
/// `i`: where it's from beyond the twin and how it's turned there, the
/// share of it that meets the opening, near enough (by where its middle
/// meets the end's plane: all of it well inside, half on an edge, none
/// well outside), and how far along it the opening is (m). None, if it
/// shines away from the end, meets its plane further off than `range`, or
/// misses the opening.
fn beam_through(warps: &Warps, i: u32, at: Vec3, turn: Quat, outer: f32, range: f32) -> Option<(Vec3, Quat, f32, f32)> {
    let g = warps.gate(i)?;
    let way = turn * Vec3::NEG_Z;
    let (front, closing) = (g.front(at), -way.dot(g.normal()));
    if front.abs() < 1e-3 || closing * front <= 1e-4 {
        return None;
    }
    let far = front / closing;
    if far >= range {
        return None;
    }
    let met = g.local(at + way * far);
    let wide = (far * outer.min(1.4).tan()).max(1e-3);
    let inside = (g.half.x - met.x.abs()).min(g.half.y - met.y.abs());
    let share = (0.5 + 0.5 * inside / wide).clamp(0.0, 1.0);
    let map = warps.map(i);
    (share > 0.0).then(|| (map.point(at), map.rot(turn), share, far))
}

/// The lamps in buildings that shine through each end, found again when
/// the ends or the lamps change: what they were found for, and each one's
/// end, which lamp, and the share of the opening it lights.
#[derive(Default)]
struct Lamps {
    ends: Vec<(Vec3, Quat, Vec2, bool)>,
    lamps: usize,
    found: Vec<(u32, usize, f32)>,
}

/// The [`LAMPS`] lamps that light the opening of end `i` most (by how
/// strong they are over how far off, squared, and the share of it they
/// light): each with that share.
fn nearby(world: &mut CollisionWorld, i: u32, lamps: &[Lamp]) -> Vec<(usize, f32)> {
    let Some(g) = world.warps.gate(i).copied() else { return Vec::new() };
    let mut best: Vec<(f32, usize, f32)> = Vec::new();
    for (k, lamp) in lamps.iter().enumerate() {
        let far = off(&g, lamp.at);
        if lamp.power <= 0.0 || far >= crate::lamps::reach(lamp) || g.front(lamp.at).abs() < 1e-3 {
            continue;
        }
        let worth = lamp.power / (far * far).max(0.25);
        if best.len() == LAMPS && best.last().is_some_and(|b| worth <= b.0) {
            continue;
        }
        let share = lit(world, &g, lamp.at);
        if share <= 0.0 {
            continue;
        }
        let at = best.partition_point(|b| b.0 >= worth * share);
        best.insert(at, (worth * share, k, share));
        best.truncate(LAMPS);
    }
    best.into_iter().map(|(_, k, share)| (k, share)).collect()
}

/// The layers a light out of a warp is on, in slot `k`: every camera's
/// ([`LIT_LAYER`]) and its shade's; the world's and the body's too if they
/// `cast` shadows in it.
fn light_layers(k: usize, casts: bool) -> RenderLayers {
    if casts { RenderLayers::from_layers(&[0, BODY_LAYER, LIT_LAYER, SHADE_LAYER + k]) } else { RenderLayers::from_layers(&[LIT_LAYER, SHADE_LAYER + k]) }
}

/// The lights out of warps put where the lights that reach the other ends
/// have them (made as they're wanted, [`MOST`] at most: those that light
/// the most), each with its shade; the rest put out. And every camera
/// sees by them ([`LIT_LAYER`]).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn shine(
    mut commands: Commands,
    mut world: ResMut<CollisionWorld>,
    settings: Res<PlayerSettings>,
    current: Option<Res<CurrentWorld>>,
    (mut baked, mut look): (Local<Lamps>, Local<Option<Handle<StandardMaterial>>>),
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    lights: Query<(&GlobalTransform, &InheritedVisibility, Option<&PointLight>, Option<&SpotLight>), (Or<(With<PointLight>, With<SpotLight>)>, Without<Through>, Without<Shade>, Without<crate::lamps::Pooled>)>,
    mut through: Query<(&mut Through, &mut SpotLight, &mut Transform, &mut GlobalTransform, &mut RenderLayers), Without<Shade>>,
    mut shades: Query<(&mut Transform, &mut GlobalTransform), (With<Shade>, Without<Through>)>,
    mut cameras: Query<(Entity, Option<&mut RenderLayers>), (With<Camera3d>, Without<Through>, Without<Shade>)>,
) {
    let mut beams: Vec<Beam> = Vec::new();
    let world = world.bypass_change_detection();
    let open: Vec<u32> = (0..world.warps.gates().len() as u32).filter(|i| world.warps.open(*i)).collect();
    if !open.is_empty() {
        for (tf, shown, point, spot) in &lights {
            if !shown.get() {
                continue;
            }
            let (_, turn, at) = tf.to_scale_rotation_translation();
            for &i in &open {
                let Some(g) = world.warps.gate(i).copied() else { continue };
                let Some(twin) = world.warps.gate(g.twin).copied() else { continue };
                if let Some(l) = point.filter(|l| l.intensity > 0.0)
                    && let Some((from, aim, outer)) = point_through(&world.warps, i, at, l.range)
                {
                    let share = lit(world, &g, at);
                    let worth = l.intensity * share / off(&g, at).max(0.5).powi(2);
                    beams.push(Beam { at: from, turn: aim, outer, inner: outer, color: l.color, intensity: l.intensity * share, range: l.range, casts: false, faces: l.affects_lightmapped_mesh_diffuse, hole: hole(&twin, from, aim), worth });
                }
                if let Some(l) = spot.filter(|l| l.intensity > 0.0)
                    && let Some((from, aim, share, far)) = beam_through(&world.warps, i, at, turn, l.outer_angle, l.range)
                {
                    let seen = lit(world, &g, at);
                    let worth = l.intensity * share * seen / far.max(0.5).powi(2);
                    let (outer, inner) = (l.outer_angle.min(WIDEST), l.inner_angle.min(WIDEST));
                    beams.push(Beam { at: from, turn: aim, outer, inner, color: l.color, intensity: l.intensity * seen, range: l.range, casts: l.shadow_maps_enabled, faces: l.affects_lightmapped_mesh_diffuse, hole: hole(&twin, from, aim), worth });
                }
            }
        }
    }
    // The lamps in buildings: which reach which end, found when either
    // changes.
    let lamps = match current.as_deref().map(|c| &c.level) {
        Some(Level::Procedural(w)) if settings.interior_lights > 0.0 && !open.is_empty() => &w.lamps[..],
        _ => &[],
    };
    let ends: Vec<(Vec3, Quat, Vec2, bool)> = if lamps.is_empty() { Vec::new() } else { world.warps.gates().iter().map(|g| (g.pos, g.rot, g.half, g.open)).collect() };
    if baked.ends != ends || baked.lamps != lamps.len() || current.as_ref().is_some_and(|c| c.is_changed()) {
        baked.found.clear();
        if !lamps.is_empty() {
            for &i in &open {
                baked.found.extend(nearby(world, i, lamps).into_iter().map(|(k, share)| (i, k, share)));
            }
        }
        (baked.ends, baked.lamps) = (ends, lamps.len());
    }
    for &(i, k, share) in &baked.found {
        let (Some(lamp), Some(g)) = (lamps.get(k), world.warps.gate(i)) else { continue };
        let Some(twin) = world.warps.gate(g.twin) else { continue };
        let (intensity, color, range) = crate::lamps::real(lamp, settings.interior_lights);
        let Some((from, aim, outer)) = point_through(&world.warps, i, lamp.at, range) else { continue };
        let worth = intensity * share / off(g, lamp.at).max(0.5).powi(2);
        beams.push(Beam { at: from, turn: aim, outer, inner: outer, color, intensity: intensity * share, range, casts: false, faces: true, hole: hole(twin, from, aim), worth });
    }
    beams.retain(|b| b.intensity > 0.0 && b.hole.len() >= 3);
    beams.sort_by(|a, b| b.worth.total_cmp(&a.worth));
    beams.truncate(MOST);
    // (Every camera sees by them, while there are any.)
    if !beams.is_empty() {
        for (e, layers) in &mut cameras {
            match layers {
                Some(mut l) if !l.intersects(&RenderLayers::layer(LIT_LAYER)) => *l = l.clone().with(LIT_LAYER),
                Some(_) => {}
                None => {
                    commands.entity(e).insert(RenderLayers::from_layers(&[0, LIT_LAYER]));
                }
            }
        }
    }
    let mut wanted = beams.into_iter();
    let mut there = 0;
    for (mut own, mut light, mut tf, mut global, mut layers) in &mut through {
        there += 1;
        let Some(b) = wanted.next() else {
            // (Casting nothing either: a spot light that casts has the
            // picture of its shadows drawn each frame, lit or not.)
            if light.intensity != 0.0 || light.shadow_maps_enabled {
                (light.intensity, light.shadow_maps_enabled) = (0.0, false);
            }
            continue;
        };
        if !light.shadow_maps_enabled {
            light.shadow_maps_enabled = true;
        }
        let placed = Transform::from_translation(b.at).with_rotation(b.turn);
        if *tf != placed {
            (*tf, *global) = (placed, GlobalTransform::from(placed));
            if let Ok((mut tf, mut global)) = shades.get_mut(own.shade) {
                (*tf, *global) = (placed, GlobalTransform::from(placed));
            }
        }
        let same = light.intensity == b.intensity && light.color == b.color && light.range == b.range && light.outer_angle == b.outer && light.inner_angle == b.inner && light.affects_lightmapped_mesh_diffuse == b.faces;
        if !same {
            (light.intensity, light.color, light.range, light.outer_angle, light.inner_angle, light.affects_lightmapped_mesh_diffuse) = (b.intensity, b.color, b.range, b.outer, b.inner, b.faces);
        }
        let on = light_layers(own.slot, b.casts);
        if *layers != on {
            *layers = on;
        }
        if own.hole != b.hole {
            let _ = meshes.insert(&own.mesh, shade(&b.hole));
            own.hole = b.hole;
        }
    }
    // (More wanted than there are: made, to be lit from the next frame.)
    for k in there..there + wanted.count() {
        let look = look.get_or_insert_with(|| materials.add(StandardMaterial { unlit: true, cull_mode: None, double_sided: true, ..default() })).clone();
        let mesh = meshes.add(shade(&[]));
        let sheet = commands.spawn((Shade, Mesh3d(mesh.clone()), MeshMaterial3d(look), Transform::default(), RenderLayers::layer(SHADE_LAYER + k), NoFrustumCulling, NotShadowReceiver)).id();
        let light = SpotLight { intensity: 0.0, shadow_maps_enabled: true, shadow_map_near_z: NEAR, ..default() };
        commands.spawn((Through { slot: k, shade: sheet, mesh, hole: Vec::new() }, crate::shadows::Shadowless, light, Transform::default(), light_layers(k, false)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn door(at: Vec3, front: Vec3) -> Gate {
        Gate::new(at, crate::procedural::warp::facing(front, Vec3::Y, Vec3::NEG_Z), Vec2::new(0.7, 1.1))
    }

    /// A doorway facing +z at the origin's height 1.1, its twin 40 m east
    /// facing east.
    fn pair() -> Warps {
        Warps::with_pairs(&[(door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(40.0, 1.1, 0.0), Vec3::X))])
    }

    #[test]
    fn a_lamp_before_an_end_is_a_cone_from_behind_its_twin_as_wide_as_the_opening() {
        let warps = pair();
        // 2 m in front of the near end's middle: 2 m behind the twin's, and
        // shining out of its front, between its corners and its sides.
        let (from, aim, outer) = point_through(&warps, 0, Vec3::new(0.0, 1.1, 2.0), 20.0).expect("through");
        assert!(from.distance(Vec3::new(38.0, 1.1, 0.0)) < 1e-4, "{from}");
        assert!((aim * Vec3::NEG_Z).distance(Vec3::X) < 1e-4);
        let corner = (0.7f32.hypot(1.1) / 2.0).atan();
        assert!(outer > corner && outer < corner + 0.05, "{outer}");
        // The hole in its shade is the opening as seen from there: 0.7 by
        // 1.1 at 2 m, a metre off.
        let cut = hole(warps.gate(1).unwrap(), from, aim);
        assert_eq!(cut.len(), 4);
        assert!(cut.iter().all(|p| (p.x.abs() - 0.35).abs() < 1e-4 && (p.y.abs() - 0.55).abs() < 1e-4), "{cut:?}");
        assert!((0..4).all(|k| (cut[(k + 1) % 4] - cut[k]).perp_dot(cut[(k + 2) % 4] - cut[k]) > 0.0));
        // What's lit beyond is where the light itself would light it, seen
        // through the opening: a point 3 m out of the twin, straight on, is
        // 5 m from the light, as it is by the way through.
        assert!((from.distance(Vec3::new(43.0, 1.1, 0.0)) - 5.0).abs() < 1e-4);
        // Nearer, it's wider; behind the end, it comes out of the twin's back.
        let (.., near) = point_through(&warps, 0, Vec3::new(0.0, 1.1, 0.3), 20.0).unwrap();
        assert!(near > outer && near <= WIDEST);
        let (behind, aim, _) = point_through(&warps, 0, Vec3::new(0.0, 1.1, -2.0), 20.0).unwrap();
        assert!(behind.distance(Vec3::new(42.0, 1.1, 0.0)) < 1e-4 && (aim * Vec3::NEG_Z).distance(Vec3::NEG_X) < 1e-4);
        // Too far off for its light to reach the opening, or in its plane:
        // nothing.
        assert!(point_through(&warps, 0, Vec3::new(0.0, 1.1, 25.0), 20.0).is_none());
        assert!(point_through(&warps, 0, Vec3::new(30.0, 1.1, 2.0), 20.0).is_none());
        assert!(point_through(&warps, 0, Vec3::new(0.3, 1.1, 0.0), 20.0).is_none());
    }

    #[test]
    fn a_beam_into_an_end_comes_out_of_its_twin_turned_with_it() {
        let warps = pair();
        let into = Transform::from_xyz(0.2, 1.3, 3.0).looking_to(Vec3::NEG_Z, Vec3::Y).rotation;
        let (from, turn, share, far) = beam_through(&warps, 0, Vec3::new(0.2, 1.3, 3.0), into, 0.1, 30.0).expect("through");
        // Square into the near end 3 m off: from 3 m behind the twin,
        // shining square out of it, all of it (0.3 m across there).
        assert!(from.distance(Vec3::new(37.0, 1.3, 0.2)) < 1e-4, "{from}");
        assert!((turn * Vec3::NEG_Z).distance(Vec3::X) < 1e-4 && (far - 3.0).abs() < 1e-4 && share == 1.0);
        // (Its shade's hole is off to the side its middle's off the
        // opening's: 0.2 m at 3 m.)
        let cut = hole(warps.gate(1).unwrap(), from, turn);
        let middle = cut.iter().sum::<Vec2>() / cut.len() as f32;
        assert!(cut.len() == 4 && (middle.x.abs() - 0.2 / 3.0).abs() < 1e-4 && (middle.y + 0.2 / 3.0).abs() < 1e-4, "{cut:?}");
        // Its middle on the opening's edge: half; well off it, or shining
        // away, or too far: nothing.
        let (.., half, _) = beam_through(&warps, 0, Vec3::new(0.7, 1.3, 3.0), into, 0.1, 30.0).unwrap();
        assert!((half - 0.5).abs() < 1e-3, "{half}");
        assert!(beam_through(&warps, 0, Vec3::new(1.4, 1.3, 3.0), into, 0.1, 30.0).is_none());
        let away = Transform::IDENTITY.looking_to(Vec3::Z, Vec3::Y).rotation;
        assert!(beam_through(&warps, 0, Vec3::new(0.2, 1.3, 3.0), away, 0.1, 30.0).is_none());
        assert!(beam_through(&warps, 0, Vec3::new(0.2, 1.3, 3.0), into, 0.1, 2.5).is_none());
    }

    /// Whether a shade lets through the light along `d` (across and up, a
    /// metre on): no part of its sheet is there.
    fn through(mesh: &Mesh, d: Vec2) -> bool {
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!() };
        let Some(Indices::U32(i)) = mesh.indices() else { panic!() };
        let at = |k: u32| Vec2::new(p[k as usize][0], p[k as usize][1]) / SHADE;
        !i.chunks(3).any(|t| {
            let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
            let s = [(b - a).perp_dot(d - a), (c - b).perp_dot(d - b), (a - c).perp_dot(d - c)];
            s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0)
        })
    }

    #[test]
    fn a_shade_lets_light_through_its_hole_and_nowhere_else() {
        let warps = pair();
        // A lamp up and to one side of the near end, near it: the hole's
        // askew, and wide.
        let (from, aim, outer) = point_through(&warps, 0, Vec3::new(0.9, 2.0, 0.8), 20.0).unwrap();
        let twin = warps.gate(1).unwrap();
        let cut = hole(twin, from, aim);
        let mesh = shade(&cut);
        let back = aim.inverse();
        let flat = |p: Vec3| {
            let l = back * (p - from);
            Vec2::new(l.x, l.y) / -l.z
        };
        for (x, y) in [(0.0, 0.0), (0.9, 0.9), (-0.9, 0.9), (0.9, -0.9), (-0.9, -0.9)] {
            assert!(through(&mesh, flat(twin.out(Vec3::new(x * 0.7, y * 1.1, 0.0)))), "{x}, {y}");
        }
        for (x, y) in [(1.1, 0.0), (-1.1, 0.0), (0.0, 1.1), (0.0, -1.1), (1.1, 1.1), (-3.0, -2.0)] {
            assert!(!through(&mesh, flat(twin.out(Vec3::new(x * 0.7, y * 1.1, 0.0)))), "{x}, {y}");
        }
        // All of the cone's on the sheet or in the hole: out to its edge,
        // all round.
        let reach = outer.tan();
        assert!(reach < EDGE && (0..16).all(|k| !through(&mesh, Vec2::from_angle(k as f32 * 0.4) * reach) || cut.len() >= 3));
        // With no hole, it's all sheet.
        assert!(!through(&shade(&[]), Vec2::ZERO));
    }

    #[test]
    fn a_lamp_by_an_end_gets_a_light_and_a_shade_beyond_the_twin_and_every_camera_sees_by_it() {
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        let mut world = CollisionWorld::new(Vec::new(), 2.0);
        world.warps = pair();
        w.insert_resource(world);
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        let lamp = Transform::from_xyz(0.0, 1.1, 2.0);
        let source = w.spawn((PointLight { intensity: 5000.0, range: 20.0, ..default() }, lamp, GlobalTransform::from(lamp), InheritedVisibility::VISIBLE)).id();
        // (One the settings have put out, and one too far off.)
        w.spawn((PointLight { intensity: 5000.0, range: 20.0, ..default() }, lamp, GlobalTransform::from(lamp), InheritedVisibility::HIDDEN));
        let far = Transform::from_xyz(0.0, 1.1, 30.0);
        w.spawn((PointLight { intensity: 5000.0, range: 20.0, ..default() }, far, GlobalTransform::from(far), InheritedVisibility::VISIBLE));
        let (plain, layered) = (w.spawn(Camera3d::default()).id(), w.spawn((Camera3d::default(), RenderLayers::from_layers(&[0, 3]))).id());
        // (Made in the first frame, lit from the next.)
        w.run_system_once(shine).unwrap();
        w.run_system_once(shine).unwrap();
        let lights: Vec<(Entity, f32, Vec3, RenderLayers)> = w.query::<(&Through, &SpotLight, &GlobalTransform, &RenderLayers)>().iter(&w).map(|(t, l, g, r)| (t.shade, l.intensity, g.translation(), r.clone())).collect();
        assert_eq!(lights.len(), 1, "{lights:?}");
        let (sheet, intensity, at, layers) = lights[0].clone();
        assert!(intensity == 5000.0 && at.distance(Vec3::new(38.0, 1.1, 0.0)) < 1e-4, "{intensity} at {at}");
        // The shade's where the light is, on a layer the light's on and no
        // camera is; the cameras are on one the light's on; the world's
        // layer isn't one of the light's.
        let shade_on = w.get::<RenderLayers>(sheet).unwrap().clone();
        assert!(w.get::<GlobalTransform>(sheet).unwrap().translation().distance(at) < 1e-4 && shade_on.intersects(&layers));
        for camera in [plain, layered] {
            let sees = w.get::<RenderLayers>(camera).unwrap();
            assert!(sees.intersects(&layers) && !sees.intersects(&shade_on) && sees.intersects(&RenderLayers::layer(0)), "{sees:?}");
        }
        assert!(!layers.intersects(&RenderLayers::layer(0)) && w.get::<RenderLayers>(layered).unwrap().intersects(&RenderLayers::layer(3)));
        // The lamp put out: so is the light beyond.
        w.get_mut::<PointLight>(source).unwrap().intensity = 0.0;
        w.run_system_once(shine).unwrap();
        assert!(w.query::<(&Through, &SpotLight)>().iter(&w).all(|(_, l)| l.intensity == 0.0));
    }

    #[test]
    fn a_light_out_of_a_warp_casts_only_while_it_is_lit() {
        // The lights out of warps are kept once made, and one put out went
        // on casting: the picture of its shadows was drawn each frame, of
        // everything in its reach, for a light of no brightness, for as long
        // as the game ran. Lit again, it casts again (its shade has to).
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        let mut world = CollisionWorld::new(Vec::new(), 2.0);
        world.warps = pair();
        w.insert_resource(world);
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        let lamp = Transform::from_xyz(0.0, 1.1, 2.0);
        let source = w.spawn((PointLight { intensity: 5000.0, range: 20.0, ..default() }, lamp, GlobalTransform::from(lamp), InheritedVisibility::VISIBLE)).id();
        let state = |w: &mut World| w.query::<(&Through, &SpotLight)>().iter(w).map(|(_, l)| (l.intensity > 0.0, l.shadow_maps_enabled)).collect::<Vec<_>>();
        w.run_system_once(shine).unwrap();
        w.run_system_once(shine).unwrap();
        assert_eq!(state(&mut w), [(true, true)]);
        w.get_mut::<PointLight>(source).unwrap().intensity = 0.0;
        w.run_system_once(shine).unwrap();
        assert_eq!(state(&mut w), [(false, false)]);
        w.get_mut::<PointLight>(source).unwrap().intensity = 5000.0;
        w.run_system_once(shine).unwrap();
        assert_eq!(state(&mut w), [(true, true)]);
        // (And with the warps gone, as in a new world.)
        w.resource_mut::<CollisionWorld>().warps = Warps::default();
        w.run_system_once(shine).unwrap();
        assert_eq!(state(&mut w), [(false, false)]);
    }

    #[test]
    #[ignore]
    fn how_long_shining_takes_among_many_things_that_are_no_lights() {
        // An open pair with a lamp by one end, and 20,000 things placed and
        // shown that are no lights (a world's parts, its creatures' and its
        // props'): what a frame of [`shine`] takes. (Run with `--ignored
        // --nocapture`.)
        let mut w = World::new();
        let mut world = CollisionWorld::new(Vec::new(), 2.0);
        world.warps = pair();
        w.insert_resource(world);
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        let lamp = Transform::from_xyz(0.0, 1.1, 2.0);
        w.spawn((PointLight { intensity: 5000.0, range: 20.0, ..default() }, lamp, GlobalTransform::from(lamp), InheritedVisibility::VISIBLE));
        for k in 0..20_000 {
            let at = Transform::from_xyz((k % 200) as f32, 0.0, (k / 200) as f32);
            w.spawn((at, GlobalTransform::from(at), InheritedVisibility::VISIBLE));
        }
        let mut frames = bevy::ecs::schedule::Schedule::default();
        frames.add_systems(shine);
        for _ in 0..3 {
            frames.run(&mut w);
        }
        let begun = std::time::Instant::now();
        for _ in 0..200 {
            frames.run(&mut w);
        }
        eprintln!("shine: {:.1} µs a frame", begun.elapsed().as_secs_f64() * 1e6 / 200.0);
        assert!(w.query::<(&Through, &SpotLight)>().iter(&w).any(|(_, l)| l.intensity > 0.0));
    }
}
