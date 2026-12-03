//! A floor that moves (the waves world's: [`crate::procedural::Floor`]).
//! Its time is the simulation's: it goes on while the game does and holds
//! while it's paused (K) or in the menu. Each frame, before anyone moves,
//! its heights now are worked out once and put to everything that meets
//! it: the collision world (what the player and the creatures move
//! against: its triangles, binned once over all the heights they reach,
//! rewritten in place), its mesh (heights and facings, on the CPU; its
//! bounds cover the most it rises and falls), and the props' simulation
//! (see [`crate::physics::Physics::put_floor`]).

use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use crate::collision::{CollisionWorld, FloorTris};
use crate::enemies::CreatureSet;
use crate::player::PlayerSet;
use crate::procedural::Floor;
use crate::procedural::mesh::{TEX, scale};
use crate::props::PhysicsSet;
use crate::{CurrentWorld, GameState, Level};

/// The moving floor's mesh.
#[derive(Component)]
pub struct FloorMesh;

/// The moving floor's time now, and its points' heights then and how it
/// slopes there (x fastest).
#[derive(Resource, Default)]
pub struct Swell {
    pub time: f32,
    pub heights: Vec<f32>,
    pub slopes: Vec<Vec2>,
    /// They've changed since the props' simulation last had them.
    pub fresh: bool,
}

pub struct SwellPlugin;

impl Plugin for SwellPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Swell>().add_systems(Update, roll.after(crate::regenerate).before(PlayerSet).before(CreatureSet).before(PhysicsSet));
    }
}

/// The floor's triangles for the collision world: its points across, its
/// triangles' corners, how far it rises and falls.
pub fn floor_tris(floor: &Floor) -> FloorTris {
    let (nx, nz) = floor.size;
    let across = (0..nz).flat_map(|j| (0..nx).map(move |i| (i, j))).map(|(i, j)| floor.point(i, j)).collect();
    FloorTris { across, corners: floor.corners(), reach: floor.reach() + 0.01, middle: 0.0 }
}

/// The floor's mesh's bounds: all of it, as high and low as it goes.
pub fn floor_bounds(floor: &Floor) -> Aabb {
    let (nx, nz) = floor.size;
    let far = floor.point(nx - 1, nz - 1);
    let reach = floor.reach() + 0.01;
    Aabb::from_min_max(Vec3::new(floor.origin.x, -reach, floor.origin.y), Vec3::new(far.x, reach, far.y))
}

/// On with the floor's time (if it's moving and the game's going), and
/// everything that meets it put to its heights now.
fn roll(
    time: Res<Time>,
    game: Res<GameState>,
    current: Option<Res<CurrentWorld>>,
    mut swell: ResMut<Swell>,
    world: Option<ResMut<CollisionWorld>>,
    floors: Query<&Mesh3d, With<FloorMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(current) = current else { return };
    let Level::Procedural(w) = &current.level else { return };
    let Some(floor) = &w.floor else { return };
    if current.is_changed() {
        swell.time = 0.0;
        floor.set_now(0.0);
        floor.heights(0.0, &mut swell.heights);
        swell.fresh = true;
        return;
    }
    let (Some(mut world), true, true) = (world, floor.dynamic, game.simulating()) else { return };
    swell.time += time.delta_secs().min(0.05);
    let t = swell.time;
    floor.set_now(t);
    let Swell { heights, slopes, .. } = &mut *swell;
    floor.surface(t, heights, slopes);
    world.move_floor(heights);
    for mesh in &floors {
        if let Some(mesh) = meshes.get_mut(&mesh.0) {
            reshape(mesh.into_inner(), heights, slopes);
        }
    }
    swell.fresh = true;
}

/// `mesh` (made by [`floor_mesh`]) put to `heights`, facing as `slopes` say.
fn reshape(mesh: &mut Mesh, heights: &[f32], slopes: &[Vec2]) {
    if let Some(VertexAttributeValues::Float32x3(positions)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
        for (p, h) in positions.iter_mut().zip(heights) {
            p[1] = *h;
        }
    }
    if let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
        for (n, s) in normals.iter_mut().zip(slopes) {
            *n = Vec3::new(-s.x, 1.0, -s.y).normalize().to_array();
        }
    }
}

/// `floor`'s mesh as it is at time `t`: its grid's points (a pattern of
/// patches in its colour, fixed where they are, so the waves are seen to
/// pass), facing as the slope does there.
pub fn floor_mesh(floor: &Floor, t: f32) -> Mesh {
    let (nx, nz) = floor.size;
    let mut positions = Vec::with_capacity(nx * nz);
    let mut normals = Vec::with_capacity(nx * nz);
    let mut uvs = Vec::with_capacity(nx * nz);
    let mut colours = Vec::with_capacity(nx * nz);
    for j in 0..nz {
        for i in 0..nx {
            let p = floor.point(i, j);
            positions.push([p.x, floor.height(p, t), p.y]);
            let s = floor.slope(p, t);
            normals.push(Vec3::new(-s.x, 1.0, -s.y).normalize().to_array());
            uvs.push([p.x / TEX, p.y / TEX]);
            // (Patches 8 m across, a shade lighter or darker.)
            let patch = ((p.x / 8.0).floor() as i64 + (p.y / 8.0).floor() as i64).rem_euclid(2) as f32;
            colours.push(scale(floor.colour, 0.92 + 0.12 * patch).to_f32_array());
        }
    }
    let indices: Vec<u32> = floor.corners().into_iter().flatten().collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::{HALF, MoveInput, Player, RADIUS, step};
    use crate::procedural::{self, Kind, ProcSettings, WaveSettings};

    /// The waves world as `s` makes it, and its collision world.
    fn waves(s: WaveSettings) -> (procedural::World, CollisionWorld) {
        let w = procedural::generate(&ProcSettings { kind: Kind::Waves, waves: s, ..default() }, 1).unwrap();
        let floor = w.floor.as_ref().unwrap();
        let world = CollisionWorld::with_floor(w.collision.clone(), Vec::new(), w.cell, Some(floor_tris(floor)));
        (w, world)
    }

    #[test]
    fn the_goal_and_the_ways_ride_the_floor() {
        // Standing on the goal counts in a trough and on a crest, at the
        // highest waves allowed; the goal (and its marker) and the points
        // of a way are on the floor as it is.
        let (w, _) = waves(WaveSettings { amplitude: 10.0, ..default() });
        let current = CurrentWorld { level: Level::Procedural(Box::new(w)), settings: default(), generation_ms: 0.0, triangles: 0, vertices: 0 };
        let floor = current.floor().unwrap().clone();
        let g = current.cell_floor(current.goal());
        let at = Vec2::new(g.x, g.z);
        let times: Vec<f32> = (0..400).map(|k| k as f32 * 0.05).collect();
        let low = times.iter().copied().min_by(|a, b| floor.height(at, *a).total_cmp(&floor.height(at, *b))).unwrap();
        let high = times.iter().copied().max_by(|a, b| floor.height(at, *a).total_cmp(&floor.height(at, *b))).unwrap();
        assert!(floor.height(at, high) - floor.height(at, low) > 10.0);
        for t in [low, high] {
            floor.set_now(t);
            let standing = Vec3::new(g.x, floor.height(at, t) + HALF + RADIUS, g.z);
            assert!(current.at_goal(standing, None), "on the goal at {t} s, the floor {} there, the goal at {}", floor.height(at, t), current.goal_position());
            assert!((current.goal_position().y - floor.height(at, t) - 1.3).abs() < 1e-3);
            let path = current.path_to_goal(current.start());
            for p in current.route_points(&path) {
                assert!((p.y - floor.height(Vec2::new(p.x, p.z), t) - 0.3).abs() < 1e-3, "a way's point at {p}");
            }
        }
    }

    #[test]
    fn the_floor_holds_still_while_the_game_is_paused() {
        // Its time goes on as the game does: not while paused (K), nor
        // with the floor held still; going, the collision world follows.
        for (frozen, dynamic) in [(false, true), (true, true), (false, false)] {
            let (w, world) = waves(WaveSettings { dynamic, ..default() });
            let mut app = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_millis(16));
            app.insert_resource(time);
            app.insert_resource(GameState { menu_open: false, frozen, ..default() });
            app.insert_resource(world);
            app.insert_resource(Assets::<Mesh>::default());
            app.init_resource::<Swell>();
            let first = w.collision[0];
            app.insert_resource(CurrentWorld { level: Level::Procedural(Box::new(w)), settings: default(), generation_ms: 0.0, triangles: 0, vertices: 0 });
            // (The first frame of a new world starts it at time zero. The
            // same system each frame, so it sees the world's new only once.)
            let system = app.register_system(roll);
            for _ in 0..30 {
                app.run_system(system).unwrap();
                app.resource_mut::<Time>().advance_by(std::time::Duration::from_millis(16));
                app.clear_trackers();
            }
            let moved = app.resource::<Swell>().time > 0.4;
            assert_eq!(moved, !frozen && dynamic, "frozen {frozen} dynamic {dynamic}");
            assert_eq!(app.resource::<CollisionWorld>().triangles()[0] != first, moved);
        }
    }

    #[test]
    #[ignore]
    fn how_long_moving_the_floor_takes() {
        // A frame's work for the floor (its heights and facings, the
        // collision world's triangles, the mesh, the props' height field
        // with a crate on it), at the default grid and the largest (401 by
        // 401 points, six trains).
        use crate::physics::{Physics, Shape, Stuff};
        for s in [WaveSettings::default(), WaveSettings { extent: 800.0, cell: 2.0, trains: 6, ..default() }] {
            let (w, mut world) = waves(s.clone());
            let floor = w.floor.as_ref().unwrap();
            let mut mesh = floor_mesh(floor, 0.0);
            let mut physics = Physics::new();
            let (mut heights, mut slopes) = (Vec::new(), Vec::new());
            floor.heights(0.0, &mut heights);
            physics.put_floor(Some((floor, &heights)), (0.0, 0.0));
            physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, Vec3::new(0.0, 3.0, 0.0), Quat::IDENTITY);
            let mut took = [0.0f64; 4];
            let frames = 30;
            for k in 1..=frames {
                let t = k as f32 / 60.0;
                let clock = bevy::platform::time::Instant::now();
                floor.surface(t, &mut heights, &mut slopes);
                took[0] += clock.elapsed().as_secs_f64();
                let clock = bevy::platform::time::Instant::now();
                world.move_floor(&heights);
                took[1] += clock.elapsed().as_secs_f64();
                let clock = bevy::platform::time::Instant::now();
                reshape(&mut mesh, &heights, &slopes);
                took[2] += clock.elapsed().as_secs_f64();
                let clock = bevy::platform::time::Instant::now();
                physics.put_floor(Some((floor, &heights)), (t, 1.0 / 60.0));
                took[3] += clock.elapsed().as_secs_f64();
            }
            let ms = took.map(|t| t * 1000.0 / frames as f64);
            eprintln!(
                "{:?} points, {} trains: heights {:.2} ms, collision {:.2} ms, mesh {:.2} ms, props {:.2} ms, all {:.2} ms a frame",
                floor.size,
                floor.trains.len(),
                ms[0],
                ms[1],
                ms[2],
                ms[3],
                ms.iter().sum::<f64>()
            );
        }
    }

    #[test]
    fn the_props_floor_is_the_walkers_floor() {
        // The props' height field and the collision world's floor are the
        // same surface (split the same way), anywhere, as the waves roll.
        use crate::physics::Physics;
        let (w, mut world) = waves(WaveSettings { amplitude: 2.0, ..default() });
        let floor = w.floor.as_ref().unwrap();
        let mut physics = Physics::new();
        let mut heights = Vec::new();
        let mut rng = crate::maze::Rng::new(1);
        for t in [0.0, 5.3] {
            floor.heights(t, &mut heights);
            world.move_floor(&heights);
            physics.put_floor(Some((floor, &heights)), (t, 0.0));
            physics.step(1.0 / 60.0);
            let mut worst = 0.0f32;
            for _ in 0..300 {
                let p = Vec3::new(crate::procedural::mesh::rand(&mut rng, -100.0, 100.0), 30.0, crate::procedural::mesh::rand(&mut rng, -100.0, 100.0));
                let ours = world.raycast(p, p - Vec3::Y * 60.0).map(|(f, _)| 30.0 - 60.0 * f).unwrap();
                let theirs = physics.cast(p, Vec3::NEG_Y, 60.0, physics.ground).map(|(d, ..)| 30.0 - d).unwrap();
                worst = worst.max((ours - theirs).abs());
            }
            assert!(worst < 0.01, "at {t} s they differ by {worst} m");
        }
    }

    #[test]
    fn a_crate_rides_the_waves() {
        // A crate put down on the floor stays on it for three periods of
        // the biggest train: never into a rising crest, never left hanging
        // over a falling trough (its nearest corner within a few centimetres
        // of the floor under it; it slides, rocks and tumbles as the floor
        // slopes under it).
        use crate::physics::{Physics, Shape, Stuff};
        let s = WaveSettings::default();
        let period = s.wavelength / s.speed;
        let (w, mut world) = waves(s);
        let floor = w.floor.as_ref().unwrap();
        let mut physics = Physics::new();
        let mut heights = Vec::new();
        floor.heights(0.0, &mut heights);
        physics.put_floor(Some((floor, &heights)), (0.0, 0.0));
        let start = w.nav.nodes[w.start as usize];
        let crate_ = physics.add(Shape::Box(Vec3::ONE), Stuff::Crate, start + Vec3::Y * 0.6, Quat::IDENTITY);
        let dt = 1.0 / 60.0;
        let (mut t, mut worst) = (0.0f32, (f32::MAX, f32::MIN));
        for frame in 0..(3.0 * period / dt) as usize {
            t += dt;
            floor.heights(t, &mut heights);
            world.move_floor(&heights);
            physics.put_floor(Some((floor, &heights)), (t, dt));
            physics.step(dt);
            // (The corner nearest the floor under it: on a slope, not
            // always the lowest.)
            let (pos, rot) = physics.pose(crate_).unwrap();
            let corners = (0..8).map(|k| pos + rot * (Vec3::new([-0.5, 0.5][k & 1], [-0.5, 0.5][(k >> 1) & 1], [-0.5, 0.5][k >> 2])));
            let gap = corners
                .map(|c| {
                    let top = Vec3::new(c.x, 50.0, c.z);
                    let below = world.raycast(top, top - Vec3::Y * 100.0).map_or(f32::NAN, |(f, _)| 50.0 - 100.0 * f);
                    assert!(below.is_finite(), "off the floor at {c}");
                    c.y - below
                })
                .fold(f32::MAX, f32::min);
            // (Not while it's tumbling, turning over an edge: then a corner
            // may leave the floor as it would.)
            let turning = physics.world.bodies[crate_].angvel().length();
            if frame > 60 {
                worst.0 = worst.0.min(gap);
                if turning < 1.0 {
                    worst.1 = worst.1.max(gap);
                }
            }
            assert!(!physics.sleeping(crate_) || frame < 60, "fell asleep on the waves");
        }
        assert!(worst.0 > -0.12 && worst.1 < 0.15, "its nearest corner from {} to {} above the floor", worst.0, worst.1);
    }

    #[test]
    fn a_walker_stays_on_the_waves() {
        // Standing, and walking, through three periods of the biggest
        // train: the feet never sink into a rising crest nor hang over a
        // falling trough; on the waves as they are by default, and on twice
        // as high. (Not where the floor falls away quicker than things
        // fall: there they're thrown, as they would be.)
        for (s, walking) in [(WaveSettings::default(), false), (WaveSettings::default(), true), (WaveSettings { amplitude: 3.0, ..default() }, true)] {
        let period = s.wavelength / s.speed;
        let (w, mut world) = waves(s.clone());
        let floor = w.floor.as_ref().unwrap();
        let settings = crate::PlayerSettings::default();
        let dt = 1.0 / 60.0;
        let falls: f32 = floor.trains.iter().map(|k| k.amplitude * (std::f32::consts::TAU * k.speed / k.length).powi(2)).sum();
        assert!(falls < crate::player::gee(), "{falls}");
        {
            let start = w.nav.nodes[w.start as usize];
            let mut p = Player::default();
            p.place(start + Vec3::Y * 1.8, Vec3::new(1.0, 0.0, 1.0).normalize());
            let (mut t, mut worst) = (0.0f32, (0.0f32, 0.0f32));
            let input = MoveInput { dir: Vec2::new(0.0, if walking { 1.0 } else { 0.0 }), ..MoveInput::default() };
            let mut heights = Vec::new();
            for frame in 0..(3.0 * period / dt) as usize {
                t += dt;
                floor.heights(t, &mut heights);
                world.move_floor(&heights);
                step(&mut p, &mut world, &settings, input, dt);
                // (The floor as it's built: its triangles, not the waves'
                // curves they stand for.)
                let top = Vec3::new(p.pos.x, 50.0, p.pos.z);
                let under = world.raycast(top, top - Vec3::Y * 100.0).map_or(f32::NAN, |(f, _)| 50.0 - 100.0 * f);
                let off = p.pos.y - HALF - RADIUS - under;
                if frame > 60 {
                    worst = (worst.0.min(off), worst.1.max(off));
                }
            }
            assert!(worst.0 > -0.1 && worst.1 < 0.15, "walking {walking}: feet from {} to {} off the floor", worst.0, worst.1);
            if walking {
                assert!(p.pos.distance(start) > 50.0, "didn't get anywhere: {}", p.pos);
            }
        }
        }
    }
}
