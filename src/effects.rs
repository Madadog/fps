//! What shots leave behind: a line along each gunshot from the muzzle to
//! where it hit, fading fast; a hole where bullets (and javelins) hit
//! walls and cubes, which stays on the cube as it moves; and a burst of
//! particles: sparks and dust off walls, splinters off cubes, splashes off
//! creatures (red off enemies, blue off allies), and crackles of light where
//! energy balls hit.

use std::collections::VecDeque;
use std::f32::consts::FRAC_PI_2;

use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::combat::WeaponSet;
use crate::cubes::{self, Cubes};
use crate::enemies::{COLORS, Side};
use crate::maze::Rng;
use crate::{CurrentWorld, GameState, MainCamera, MazeEntity};

/// Holes kept; more and the oldest go.
const HOLES: usize = 250;
/// How long the line along a gunshot shows (s).
const TRACER_TIME: f32 = 0.12;

/// What a shot hit, for how it looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Struck {
    Wall,
    /// One of [`CollisionWorld::boxes`].
    Cube(u32),
    /// An enemy or an ally.
    Creature(Side),
    /// An energy ball, wherever it hit.
    Energy,
}

struct Impact {
    point: Vec3,
    normal: Vec3,
    dir: Vec3,
    struck: Struck,
    hole: bool,
}

struct Tracer {
    from: Vec3,
    to: Vec3,
    age: f32,
}

/// Effects asked for this frame, the lines still showing and the holes.
#[derive(Resource)]
pub struct Effects {
    impacts: Vec<Impact>,
    tracers: Vec<Tracer>,
    /// Oldest first.
    holes: VecDeque<Entity>,
    rng: Rng,
}

impl Default for Effects {
    fn default() -> Self {
        Effects { impacts: Vec::new(), tracers: Vec::new(), holes: VecDeque::new(), rng: Rng::new(0x5EED) }
    }
}

impl Effects {
    /// A shot going along `dir` hit `struck` at `point`, on a surface facing
    /// `normal` (back the way the shot came); `hole`: leave a hole there.
    pub fn impact(&mut self, point: Vec3, normal: Vec3, dir: Vec3, struck: Struck, hole: bool) {
        self.impacts.push(Impact { point, normal, dir, struck, hole });
    }

    /// A gunshot from `from` (the muzzle) to `to`.
    pub fn tracer(&mut self, from: Vec3, to: Vec3) {
        self.tracers.push(Tracer { from, to, age: 0.0 });
    }
}

/// Lines drawn for effects (and the javelin's aim guide): thinner than the
/// other gizmos.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct EffectGizmos;

/// Kinds of particle, in the order of [`EffectAssets::bits`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum Bit {
    Spark,
    Dust,
    Splinter,
    /// Off an enemy, and off an ally.
    Splash,
    Drop,
    /// Off an energy ball.
    Zap,
}

/// A bit of something flying off, shrinking away.
#[derive(Component)]
struct Particle {
    vel: Vec3,
    spin: Vec3,
    age: f32,
    life: f32,
    size: f32,
    gravity: f32,
    drag: f32,
    /// Stretched out along its way (sparks).
    streak: bool,
}

#[derive(Resource)]
struct EffectAssets {
    /// A square facing +z, for holes.
    quad: Handle<Mesh>,
    holes: Vec<Handle<StandardMaterial>>,
    /// A cube, for particles.
    bit: Handle<Mesh>,
    bits: [Handle<StandardMaterial>; 6],
}

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Effects>()
            .init_gizmo_group::<EffectGizmos>()
            .add_systems(Startup, load)
            .add_systems(PostStartup, warm_up)
            .add_systems(
                Update,
                (clear.run_if(resource_exists_and_changed::<CurrentWorld>), burst, particles, tracers).chain().after(WeaponSet),
            );
    }
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut gizmos: ResMut<GizmoConfigStore>,
) {
    let holes = (1..=5)
        .map(|k| {
            let image = server
                .load_builder()
                .with_settings(|s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest())
                .load(format!("decals/hole_{k}.png"));
            let (base_color_texture, alpha_mode) = (Some(image), AlphaMode::Blend);
            materials.add(StandardMaterial { base_color_texture, alpha_mode, unlit: true, ..default() })
        })
        .collect();
    let lit = |color: Color, glow: LinearRgba| StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.9,
        reflectance: 0.1,
        emissive: glow,
        ..default()
    };
    let bits = [
        // Sparks glow through the fog.
        StandardMaterial { base_color: Color::srgb(1.0, 0.86, 0.5), unlit: true, fog_enabled: false, ..default() },
        lit(Color::srgb(0.62, 0.6, 0.57), LinearRgba::rgb(0.03, 0.03, 0.03)),
        // The crates' wood, the enemies' red and the allies' blue.
        lit(Color::srgb_u8(172, 124, 72), LinearRgba::rgb(0.03, 0.02, 0.01)),
        lit(Color::srgb_u8(COLORS[0][0], COLORS[0][1], COLORS[0][2]), LinearRgba::rgb(0.25, 0.03, 0.035)),
        lit(Color::srgb_u8(COLORS[1][0], COLORS[1][1], COLORS[1][2]), LinearRgba::rgb(0.035, 0.11, 0.28)),
        // The energy balls' light.
        StandardMaterial { base_color: Color::srgb(0.8, 0.97, 1.0), unlit: true, fog_enabled: false, ..default() },
    ]
    .map(|m| materials.add(m));
    commands.insert_resource(EffectAssets {
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        holes,
        bit: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        bits,
    });
    let (config, _) = gizmos.config_mut::<EffectGizmos>();
    config.line.width = 2.5;
}

/// Everything effects draw, tiny and out of the way in front of the camera
/// from the start: drawn for the first time only when needed, they'd miss
/// their first few frames.
fn warm_up(mut commands: Commands, assets: Res<EffectAssets>, camera: Single<Entity, With<MainCamera>>) {
    let tiny = Transform::from_xyz(0.0, 0.0, -0.5).with_scale(Vec3::splat(1e-4));
    commands.spawn((Mesh3d(assets.quad.clone()), MeshMaterial3d(assets.holes[0].clone()), tiny, ChildOf(*camera)));
    for bit in &assets.bits {
        commands.spawn((Mesh3d(assets.bit.clone()), MeshMaterial3d(bit.clone()), tiny, ChildOf(*camera)));
    }
}

/// A new world: the old holes went with the old one.
fn clear(mut effects: ResMut<Effects>) {
    effects.holes.clear();
    effects.tracers.clear();
    effects.impacts.clear();
}

/// Holes and bursts of particles where shots hit.
fn burst(
    mut commands: Commands,
    mut effects: ResMut<Effects>,
    assets: Option<Res<EffectAssets>>,
    world: Res<CollisionWorld>,
    cubes: Res<Cubes>,
    camera: Query<&Transform, With<MainCamera>>,
) {
    let Some(assets) = assets else { return };
    let eye = camera.single().ok().map(|c| c.translation);
    let effects = &mut *effects;
    for impact in std::mem::take(&mut effects.impacts) {
        if impact.hole
            && let Some(hole) = hole(&mut commands, &assets, &mut effects.rng, &world, &cubes, &impact)
        {
            effects.holes.push_back(hole);
        }
        spray(&mut commands, &assets, &mut effects.rng, &impact, eye);
    }
    while effects.holes.len() > HOLES {
        if let Some(old) = effects.holes.pop_front() {
            // It may have gone with its cube.
            commands.entity(old).try_despawn();
        }
    }
}

/// A random number from `lo` to `hi`.
fn range(rng: &mut Rng, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32
}

/// A random direction.
fn any_way(rng: &mut Rng) -> Vec3 {
    loop {
        let v = Vec3::new(range(rng, -1.0, 1.0), range(rng, -1.0, 1.0), range(rng, -1.0, 1.0));
        if (0.01..=1.0).contains(&v.length_squared()) {
            return v.normalize();
        }
    }
}

/// A hole where `impact` hit a wall or a cube: flat on the surface, turned a
/// quarter at a time (it's pixel art), stuck to the cube if it's one.
fn hole(
    commands: &mut Commands,
    assets: &EffectAssets,
    rng: &mut Rng,
    world: &CollisionWorld,
    cubes: &Cubes,
    impact: &Impact,
) -> Option<Entity> {
    let size = range(rng, 0.15, 0.21);
    let turn = Quat::from_rotation_z(rng.below(4) as f32 * FRAC_PI_2);
    let rotation = Quat::from_rotation_arc(Vec3::Z, impact.normal) * turn;
    let at = Transform { translation: impact.point + impact.normal * 0.004, rotation, scale: Vec3::new(size, size, 1.0) };
    let look = (Mesh3d(assets.quad.clone()), MeshMaterial3d(assets.holes[rng.below(assets.holes.len())].clone()));
    match impact.struck {
        Struck::Wall => Some(commands.spawn((MazeEntity, look, at)).id()),
        Struck::Cube(body) => {
            let (obb, cube) = (world.boxes.get(body as usize)?, cubes.entity(body)?);
            Some(commands.spawn((look, cubes::local(obb, at), ChildOf(cube))).id())
        }
        Struck::Creature(_) | Struck::Energy => None,
    }
}

impl Bit {
    /// How fast it flies off (m/s) and how long it lasts (s), from and to;
    /// how big it is (m), from and to; how hard it falls (m/s², below zero
    /// rising) and how quickly the air slows it (1/s).
    #[allow(clippy::type_complexity)]
    fn flight(self) -> ((f32, f32), (f32, f32), (f32, f32), f32, f32) {
        match self {
            Bit::Spark => ((4.0, 9.0), (0.1, 0.25), (0.02, 0.03), 14.0, 2.0),
            Bit::Dust => ((0.6, 2.2), (0.35, 0.7), (0.04, 0.08), -0.4, 3.0),
            Bit::Splinter => ((2.0, 5.0), (0.4, 0.8), (0.03, 0.06), 14.0, 1.0),
            Bit::Splash | Bit::Drop => ((2.0, 5.5), (0.25, 0.5), (0.035, 0.07), 12.0, 1.0),
            Bit::Zap => ((2.5, 6.0), (0.12, 0.3), (0.02, 0.035), 0.0, 4.0),
        }
    }
}

/// Particles flying off what `impact` hit: off walls, sparks glancing away
/// and a puff of dust; off cubes, splinters and a spark or two; off
/// creatures, a splash, some of it carried on through. Right by the `eye` they'd fill
/// the view (shooting an enemy in your face): there they're smaller, or none.
fn spray(commands: &mut Commands, assets: &EffectAssets, rng: &mut Rng, impact: &Impact, eye: Option<Vec3>) {
    let n = impact.normal;
    let at = impact.point + n * 0.03;
    let near = eye.map_or(1.0, |eye| (eye.distance(at) / 1.5).min(1.0));
    if near < 0.25 {
        return;
    }
    let glance = (impact.dir - 2.0 * impact.dir.dot(n) * n + n).normalize_or(n);
    // What flies off, how much of it, which way and how widely spread.
    let bursts = match impact.struck {
        Struck::Wall => [(Bit::Spark, 5, glance, 0.6), (Bit::Dust, 6, n, 0.8)],
        Struck::Cube(_) => [(Bit::Splinter, 7, glance, 0.8), (Bit::Spark, 2, glance, 0.5)],
        Struck::Creature(side) => {
            let bit = if side == Side::Ally { Bit::Drop } else { Bit::Splash };
            [(bit, 9, n, 0.9), (bit, 4, impact.dir, 0.5)]
        }
        Struck::Energy => [(Bit::Zap, 7, n, 1.0), (Bit::Zap, 3, -impact.dir, 0.8)],
    };
    for (bit, count, aim, spread) in bursts {
        let (speed, life, size, gravity, drag) = bit.flight();
        for _ in 0..count {
            let dir = (aim + any_way(rng) * spread).normalize_or(n);
            let size = range(rng, size.0, size.1);
            let spin = any_way(rng) * 14.0;
            let vel = dir * range(rng, speed.0, speed.1);
            let life = range(rng, life.0, life.1);
            let streak = matches!(bit, Bit::Spark | Bit::Zap);
            let particle = Particle { vel, spin, age: 0.0, life, size, gravity, drag, streak };
            let tf = Transform::from_translation(at).with_rotation(Quat::from_scaled_axis(spin));
            let tf = tf.with_scale(Vec3::splat(size * near));
            let look = (Mesh3d(assets.bit.clone()), MeshMaterial3d(assets.bits[bit as usize].clone()));
            commands.spawn((MazeEntity, look, tf, particle));
        }
    }
}

/// Particles fly, fall, tumble and shrink away (sparks stretch out along
/// their way); close to the eye, they look no bigger than from 1.5 m off.
/// Frozen while paused.
fn particles(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    camera: Query<&Transform, (With<MainCamera>, Without<Particle>)>,
    mut bits: Query<(Entity, &mut Particle, &mut Transform)>,
) {
    if !game.playing() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let eye = camera.single().ok().map(|c| c.translation);
    for (entity, mut p, mut tf) in &mut bits {
        let p = &mut *p;
        p.age += dt;
        if p.age >= p.life {
            commands.entity(entity).try_despawn();
            continue;
        }
        p.vel.y -= p.gravity * dt;
        p.vel *= (-p.drag * dt).exp();
        tf.translation += p.vel * dt;
        let near = eye.map_or(1.0, |eye| (eye.distance(tf.translation) / 1.5).min(1.0));
        let size = p.size * (1.0 - p.age / p.life).sqrt() * near;
        match p.vel.try_normalize().filter(|_| p.streak) {
            Some(along) => {
                tf.rotation = Quat::from_rotation_arc(Vec3::Z, along);
                tf.scale = Vec3::new(0.5 * size, 0.5 * size, size + 0.015 * p.vel.length());
            }
            None => {
                tf.rotation = Quat::from_scaled_axis(p.spin * dt) * tf.rotation;
                tf.scale = Vec3::splat(size);
            }
        }
    }
}

/// Lines along gunshots, fading away.
fn tracers(mut gizmos: Gizmos<EffectGizmos>, time: Res<Time>, game: Res<GameState>, mut effects: ResMut<Effects>) {
    // Always something to draw, unseen, so these lines are ready to show
    // from the first shot (else the first misses its first frames).
    gizmos.line(Vec3::ZERO, Vec3::splat(1e-3), Color::NONE);
    let dt = if game.playing() { time.delta_secs() } else { 0.0 };
    effects.tracers.retain_mut(|t| {
        t.age += dt;
        t.age < TRACER_TIME
    });
    for t in &effects.tracers {
        let fade = (1.0 - t.age / TRACER_TIME).powf(1.5);
        gizmos.line(t.from, t.to, Color::srgba(1.0, 0.92, 0.66, 0.9 * fade));
    }
}
