//! What's usually unseen, drawn over the world when the settings say
//! ([`crate::PlayerSettings::show_hitboxes`], `show_nav`):
//!
//! * Hitboxes, within [`HITBOXES`] of the player: creatures' capsules and
//!   head spheres, the player's capsule, vehicles' boxes, props' shapes and
//!   ragdolls' parts.
//! * The nav, within [`NAV`]: in a procedural world its graph's nodes and
//!   edges (those taken by jumping, and one-way drops, in colours of their
//!   own) and the ways through warps; in a maze, the open ways between
//!   cells; and each creature's route.

use bevy::pbr::wireframe::{Wireframe, WireframeColor};
use bevy::prelude::*;

use crate::collision::{CollisionWorld, Form};
use crate::enemies::{Creature, Hitbox, Who};
use crate::player::Player;
use crate::props::{PhysicsSet, Props};
use crate::ragdoll::Ragdolls;
use crate::vehicles::Ride;
use crate::{CurrentWorld, Level, PlayerSettings};

/// How far off hitboxes are drawn (m), and the nav.
pub const HITBOXES: f32 = 60.0;
pub const NAV: f32 = 80.0;

/// Lines drawn over everything (not hidden by what's in front).
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct OverlayGizmos;

pub struct OverlayPlugin;

impl Plugin for OverlayPlugin {
    fn build(&self, app: &mut App) {
        app.init_gizmo_group::<OverlayGizmos>().add_systems(Startup, setup).add_systems(Update, (draw.after(PhysicsSet), wire));
    }
}

/// One of the meshes the world itself is made of (its ground, its walls,
/// its buildings, what's been built or reshaped in it): what's drawn as a
/// wireframe too with [`crate::PlayerSettings::show_wireframe`] on.
#[derive(Component)]
pub struct LevelMesh;

/// The colour the world's wireframe is drawn in.
const WIRE: Color = Color::srgb(0.1, 1.0, 0.75);

/// The world's meshes drawn as wireframes over themselves too
/// ([`bevy::pbr::wireframe`]: every triangle's edges), while the setting's
/// on: those there are, and those made meanwhile.
#[allow(clippy::type_complexity)]
fn wire(
    mut commands: Commands,
    settings: Res<crate::PlayerSettings>,
    plain: Query<Entity, (With<LevelMesh>, Without<Wireframe>)>,
    wired: Query<Entity, (With<LevelMesh>, With<Wireframe>)>,
) {
    if settings.show_wireframe {
        for e in &plain {
            commands.entity(e).try_insert((Wireframe, WireframeColor { color: WIRE }));
        }
    } else {
        for e in &wired {
            commands.entity(e).try_remove::<(Wireframe, WireframeColor)>();
        }
    }
}

fn setup(mut gizmos: ResMut<GizmoConfigStore>) {
    let (config, _) = gizmos.config_mut::<OverlayGizmos>();
    (config.line.width, config.depth_bias) = (1.5, -1.0);
}

const CREATURE: Color = Color::srgb(1.0, 0.35, 0.3);
const HEAD: Color = Color::srgb(1.0, 0.85, 0.2);
const PLAYER: Color = Color::srgb(0.3, 0.9, 1.0);
const VEHICLE: Color = Color::srgb(0.95, 0.6, 1.0);
const PROP: Color = Color::srgb(0.9, 0.9, 0.9);
const LIMB: Color = Color::srgb(1.0, 0.55, 0.85);
const WALK: Color = Color::srgb(0.35, 1.0, 0.45);
const JUMP: Color = Color::srgb(1.0, 0.6, 0.15);
const DROP: Color = Color::srgb(0.8, 0.3, 1.0);
const ROUTE: Color = Color::srgb(0.2, 0.75, 1.0);
const LINK: Color = Color::srgb(1.0, 1.0, 0.3);

#[allow(clippy::too_many_arguments)]
fn draw(
    mut gizmos: Gizmos<OverlayGizmos>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    current: Option<Res<CurrentWorld>>,
    world: Res<CollisionWorld>,
    props: Res<Props>,
    ragdolls: Res<Ragdolls>,
    creatures: Query<(Entity, &Creature)>,
    rides: Query<&Ride>,
) {
    // (A line every frame, nothing to see: a group first drawn only when
    // it's wanted misses its first frames.)
    gizmos.line(Vec3::ZERO, Vec3::Y * 1e-3, Color::NONE);
    let me = player.pos;
    let near = |p: Vec3, reach: f32| p.distance_squared(me) < reach * reach;
    if settings.show_hitboxes {
        capsule(&mut gizmos, &Hitbox::player(&player), PLAYER);
        let mut boxes = Vec::new();
        for (e, c) in creatures.iter().filter(|(_, c)| c.brain.alive() && near(c.brain.body.pos, HITBOXES)) {
            boxes.clear();
            c.brain.hitboxes(Who::Creature(e), &mut boxes);
            for h in &boxes {
                capsule(&mut gizmos, h, CREATURE);
            }
            if let Some((at, r)) = c.brain.head_sphere() {
                gizmos.sphere(Isometry3d::from_translation(at), r, HEAD);
            }
        }
        for ride in &rides {
            for o in ride.v.boxes().filter(|o| near(o.pos, HITBOXES)) {
                gizmos.cube(Transform::from_translation(o.pos).with_rotation(o.rot).with_scale(o.half * 2.0), VEHICLE);
            }
        }
        for o in world.boxes()[..props.count().min(world.boxes().len())].iter().filter(|o| near(o.pos, HITBOXES)) {
            let at = Isometry3d::new(o.pos, o.rot);
            match o.form {
                Form::Ball(r) => {
                    gizmos.sphere(at, r, PROP);
                }
                Form::Capsule { half, radius } => {
                    gizmos.primitive_3d(&Capsule3d::new(radius, half * 2.0), at, PROP);
                }
                Form::Cylinder { half, radius } => {
                    gizmos.primitive_3d(&Cylinder::new(radius, half * 2.0), at, PROP);
                }
                Form::Cone { half, radius } => {
                    gizmos.primitive_3d(&Cone::new(radius, half * 2.0), at, PROP);
                }
                _ => gizmos.cube(Transform::from_translation(o.pos).with_rotation(o.rot).with_scale(o.half * 2.0), PROP),
            }
        }
        for (pos, rot, half, ball) in ragdolls.shapes(&props.physics).into_iter().filter(|s| near(s.0, HITBOXES)) {
            if ball {
                gizmos.sphere(Isometry3d::new(pos, rot), half.x, LIMB);
            } else {
                gizmos.cube(Transform::from_translation(pos).with_rotation(rot).with_scale(half * 2.0), LIMB);
            }
        }
    }
    if settings.show_nav {
        let lift = Vec3::Y * 0.15;
        match current.as_deref().map(|c| &c.level) {
            Some(Level::Procedural(w)) => {
                let nav = &w.nav;
                for (k, e) in nav.edges.iter().enumerate() {
                    let (a, b) = (nav.nodes[e.a as usize], nav.nodes[e.b as usize]);
                    if !near(a, NAV) && !near(b, NAV) {
                        continue;
                    }
                    // (One way: there's no way back from its end.)
                    let back = nav.adj[e.b as usize].iter().any(|(edge, _)| *edge as usize == k);
                    let color = if e.jumps { JUMP } else if !back { DROP } else { WALK };
                    // (Just over the ground, whichever way up that is there.)
                    let lift = |p: Vec3| p + w.pull.up(p) * 0.15;
                    gizmos.linestrip(std::iter::once(a).chain(e.via.iter().copied()).chain(std::iter::once(b)).map(lift), color);
                }
                for &p in nav.nodes.iter().filter(|p| near(**p, NAV)) {
                    gizmos.sphere(Isometry3d::from_translation(p + w.pull.up(p) * 0.15), 0.12, WALK);
                }
                // The ways through warps: up to the end and past it, and
                // from where it comes down out of the other.
                let lift = |p: Vec3| p + w.pull.up(p) * 0.15;
                for link in nav.links.iter().filter(|l| near(nav.nodes[l.a as usize], NAV) || near(nav.nodes[l.b as usize], NAV)) {
                    gizmos.linestrip(std::iter::once(nav.nodes[link.a as usize]).chain(link.into.iter().copied()).map(lift), LINK);
                    gizmos.line(lift(link.out), lift(nav.nodes[link.b as usize]), LINK);
                    gizmos.sphere(Isometry3d::from_translation(lift(link.out)), 0.2, LINK);
                }
            }
            Some(Level::Maze { maze, .. }) => {
                let current = current.as_deref().expect("a world");
                for (c, links) in maze.adj.iter().enumerate() {
                    let at = current.cell_floor(c as u32);
                    if !near(at, NAV) {
                        continue;
                    }
                    for &(link, nb) in links.iter().filter(|(l, nb)| maze.open[*l as usize] && (c as u32) < *nb) {
                        let _ = link;
                        gizmos.line(at + lift, current.cell_floor(nb) + lift, WALK);
                    }
                }
            }
            None => {}
        }
        for (_, c) in creatures.iter().filter(|(_, c)| c.brain.alive() && near(c.brain.body.pos, NAV)) {
            // (In pieces where it goes through a warp, each where it is.)
            for (k, piece) in c.brain.route_pieces().into_iter().enumerate().filter(|(_, p)| !p.is_empty()) {
                let from = (k == 0).then_some(c.brain.body.pos);
                gizmos.linestrip(from.into_iter().chain(piece.iter().copied()).map(|p| p + lift), ROUTE);
            }
        }
    }
}

/// A hitbox (a capsule from `a` to `b`; a ball, if they're one point).
fn capsule(gizmos: &mut Gizmos<OverlayGizmos>, h: &Hitbox, color: Color) {
    let along = h.b - h.a;
    let middle = (h.a + h.b) * 0.5;
    if along.length() < 1e-3 {
        gizmos.sphere(Isometry3d::from_translation(middle), h.r, color);
        return;
    }
    let turn = Quat::from_rotation_arc(Vec3::Y, along.normalize());
    gizmos.primitive_3d(&Capsule3d::new(h.r, along.length()), Isometry3d::new(middle, turn), color);
}
