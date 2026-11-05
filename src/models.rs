//! 3D models standing in for the sprites: the enemies and the gun, switched
//! on and off with M or the switch in the menu. They're built in code from
//! a few flat-shaded primitives in the sprites' colours and animated by
//! moving their parts. Walkers walk, reach out when they give chase and
//! swing when they hit; flies spin their rings and keep an eye on you; the
//! gun bobs, kicks and flashes. Shot, they flash; killed, they fly apart.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::build::MeshBuf;
use crate::combat::Combat;
use crate::enemies::{Enemy, EnemySprite, Species};
use crate::player::{MoveMode, Player};
use crate::{GameState, MainCamera, PlayerSettings};

pub struct ModelPlugin;

impl Plugin for ModelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load)
            .add_systems(PostStartup, spawn_gun)
            .add_systems(Update, (rig_new_enemies, switch, animate_enemies, animate_gun).chain().after(crate::cubes::PhysicsSet));
    }
}

// ---------------------------------------------------------------------------
// Meshes

/// A flat-shaded, vertex-coloured mesh in the making.
#[derive(Default)]
struct Shape(MeshBuf);

impl Shape {
    /// A triangle facing away from `inside`.
    fn tri(&mut self, a: Vec3, mut b: Vec3, mut c: Vec3, inside: Vec3, color: Color) {
        let mut n = (b - a).cross(c - a);
        if n.dot(a - inside) < 0.0 {
            std::mem::swap(&mut b, &mut c);
            n = -n;
        }
        let n = n.normalize_or_zero().to_array();
        let rgba = color.to_linear().to_f32_array();
        let base = self.0.positions.len() as u32;
        for p in [a, b, c] {
            self.0.positions.push(p.to_array());
            self.0.normals.push(n);
            self.0.uvs.push([0.0, 0.0]);
            self.0.colors.push(rgba);
        }
        self.0.indices.extend([base, base + 1, base + 2]);
    }

    fn quad(&mut self, q: [Vec3; 4], inside: Vec3, color: Color) {
        self.tri(q[0], q[1], q[2], inside, color);
        self.tri(q[0], q[2], q[3], inside, color);
    }

    /// A box around `c` with half extents `h`, turned by `rot`.
    fn cuboid(&mut self, c: Vec3, h: Vec3, rot: Quat, color: Color) {
        let p = |x: f32, y: f32, z: f32| c + rot * (h * Vec3::new(x, y, z));
        for (a, b) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] {
            let n = a.cross(b);
            for s in [-1.0, 1.0] {
                let f = |u: f32, v: f32| {
                    let q = n * s + a * u + b * v;
                    p(q.x, q.y, q.z)
                };
                self.quad([f(-1.0, -1.0), f(1.0, -1.0), f(1.0, 1.0), f(-1.0, 1.0)], c, color);
            }
        }
    }

    /// A prism from `a` to `b`, `sides` sided, its radius going from `ra`
    /// to `rb`.
    fn tube(&mut self, a: Vec3, b: Vec3, (ra, rb): (f32, f32), sides: usize, color: Color) {
        let Some(d) = (b - a).try_normalize() else { return };
        let side = (if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).cross(d).normalize();
        let up = d.cross(side);
        let ring = |c: Vec3, r: f32| -> Vec<Vec3> {
            (0..sides)
                .map(|k| {
                    let t = TAU * (k as f32 + 0.5) / sides as f32;
                    c + (side * t.cos() + up * t.sin()) * r
                })
                .collect()
        };
        let (ea, eb) = (ring(a, ra), ring(b, rb));
        let mid = (a + b) * 0.5;
        for k in 0..sides {
            let j = (k + 1) % sides;
            self.quad([ea[k], ea[j], eb[j], eb[k]], mid, color);
        }
        for k in 1..sides - 1 {
            self.tri(ea[0], ea[k], ea[k + 1], mid, color);
            self.tri(eb[0], eb[k], eb[k + 1], mid, color);
        }
    }

    /// A faceted ball (an icosahedron split `detail` times) with radii `r`.
    fn ball(&mut self, c: Vec3, r: Vec3, detail: u32, color: Color) {
        let t = (1.0 + 5f32.sqrt()) / 2.0;
        let mut verts: Vec<Vec3> = [
            (-1.0, t, 0.0),
            (1.0, t, 0.0),
            (-1.0, -t, 0.0),
            (1.0, -t, 0.0),
            (0.0, -1.0, t),
            (0.0, 1.0, t),
            (0.0, -1.0, -t),
            (0.0, 1.0, -t),
            (t, 0.0, -1.0),
            (t, 0.0, 1.0),
            (-t, 0.0, -1.0),
            (-t, 0.0, 1.0),
        ]
        .into_iter()
        .map(|(x, y, z)| Vec3::new(x, y, z).normalize())
        .collect();
        let mut faces: Vec<[usize; 3]> = vec![
            [0, 11, 5],
            [0, 5, 1],
            [0, 1, 7],
            [0, 7, 10],
            [0, 10, 11],
            [1, 5, 9],
            [5, 11, 4],
            [11, 10, 2],
            [10, 7, 6],
            [7, 1, 8],
            [3, 9, 4],
            [3, 4, 2],
            [3, 2, 6],
            [3, 6, 8],
            [3, 8, 9],
            [4, 9, 5],
            [2, 4, 11],
            [6, 2, 10],
            [8, 6, 7],
            [9, 8, 1],
        ];
        for _ in 0..detail {
            let mut split = Vec::with_capacity(faces.len() * 4);
            let mut mid = std::collections::HashMap::new();
            let mut middle = |a: usize, b: usize, verts: &mut Vec<Vec3>| {
                *mid.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    verts.push((verts[a] + verts[b]).normalize());
                    verts.len() - 1
                })
            };
            for [a, b, c] in faces {
                let (ab, bc, ca) = (middle(a, b, &mut verts), middle(b, c, &mut verts), middle(c, a, &mut verts));
                split.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
            }
            faces = split;
        }
        for [a, b, d] in faces {
            self.tri(c + verts[a] * r, c + verts[b] * r, c + verts[d] * r, c, color);
        }
    }

    /// A ring round the axis `rot·Y` through `c`.
    fn ring(&mut self, c: Vec3, rot: Quat, (major, minor): (f32, f32), (segments, sides): (usize, usize), color: Color) {
        let at = |i: usize, j: usize| {
            let (u, v) = (TAU * i as f32 / segments as f32, TAU * j as f32 / sides as f32);
            let out = Vec3::new(u.cos(), 0.0, u.sin());
            c + rot * (out * (major + minor * v.cos()) + Vec3::Y * (minor * v.sin()))
        };
        for i in 0..segments {
            let u = TAU * (i as f32 + 0.5) / segments as f32;
            let inside = c + rot * (Vec3::new(u.cos(), 0.0, u.sin()) * major);
            for j in 0..sides {
                self.quad([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], inside, color);
            }
        }
    }

    /// A flat star facing +z: `points` points from radius `inner` to `outer`.
    fn star(&mut self, points: usize, inner: f32, outer: f32, color: Color) {
        let at = |k: usize| {
            let t = PI * k as f32 / points as f32;
            let r = if k.is_multiple_of(2) { outer } else { inner };
            Vec3::new(t.cos() * r, t.sin() * r, 0.0)
        };
        for k in 0..2 * points {
            self.tri(Vec3::ZERO, at(k), at(k + 1), Vec3::NEG_Z, color);
        }
    }

    fn mesh(self) -> Mesh {
        self.0.into_mesh()
    }
}

fn srgb(r: u8, g: u8, b: u8) -> Color {
    Color::srgb_u8(r, g, b)
}

/// The sprites' red.
fn red() -> Color {
    srgb(226, 64, 70)
}

// ---------------------------------------------------------------------------
// Assets

/// Walker parts, in the order of [`ModelAssets::walker`].
mod walker {
    pub const PELVIS: usize = 0;
    pub const TORSO: usize = 1;
    pub const HEAD: usize = 2;
    pub const EYES: usize = 3;
    pub const ARMS: [usize; 2] = [4, 5];
    pub const FOREARMS: [usize; 2] = [6, 7];
    pub const THIGHS: [usize; 2] = [8, 9];
    pub const SHINS: [usize; 2] = [10, 11];
    pub const COUNT: usize = 12;
}

/// Fly parts, in the order of [`ModelAssets::fly`].
mod fly {
    pub const CORE: usize = 0;
    pub const PUPIL: usize = 1;
    pub const RINGS: [usize; 2] = [2, 3];
    pub const COUNT: usize = 4;
}

/// Where each part hangs off its parent, and which parent (index, or None
/// for the model's root).
type Joints = [(Option<usize>, Vec3)];

const WALKER_JOINTS: [(Option<usize>, Vec3); walker::COUNT] = [
    (None, Vec3::new(0.0, -0.18, 0.0)),
    (Some(walker::PELVIS), Vec3::ZERO),
    (Some(walker::TORSO), Vec3::new(0.0, 0.44, 0.0)),
    (Some(walker::HEAD), Vec3::ZERO),
    (Some(walker::TORSO), Vec3::new(-0.09, 0.38, 0.0)),
    (Some(walker::TORSO), Vec3::new(0.09, 0.38, 0.0)),
    (Some(walker::ARMS[0]), Vec3::new(0.0, -0.3, 0.0)),
    (Some(walker::ARMS[1]), Vec3::new(0.0, -0.3, 0.0)),
    (Some(walker::PELVIS), Vec3::new(-0.1, 0.0, 0.0)),
    (Some(walker::PELVIS), Vec3::new(0.1, 0.0, 0.0)),
    (Some(walker::THIGHS[0]), Vec3::new(0.0, -0.34, 0.0)),
    (Some(walker::THIGHS[1]), Vec3::new(0.0, -0.34, 0.0)),
];

const FLY_JOINTS: [(Option<usize>, Vec3); fly::COUNT] =
    [(None, Vec3::ZERO), (Some(fly::CORE), Vec3::new(0.0, 0.0, -0.15)), (None, Vec3::ZERO), (None, Vec3::ZERO)];

#[derive(Resource)]
struct ModelAssets {
    walker: Vec<Handle<Mesh>>,
    fly: Vec<Handle<Mesh>>,
    /// Lit, coloured by the meshes, glowing a little so they show in the
    /// dark like the sprites do.
    body: Handle<StandardMaterial>,
    /// Eyes: always bright.
    glow: Handle<StandardMaterial>,
    /// Flashing after being shot.
    hurt: Handle<StandardMaterial>,
    gun: [Handle<Mesh>; 4],
    metal: Handle<StandardMaterial>,
    flash: Handle<StandardMaterial>,
}

fn walker_meshes() -> Vec<Mesh> {
    let red = red();
    let joint = red.darker(0.08);
    let mut parts: Vec<Shape> = (0..walker::COUNT).map(|_| Shape::default()).collect();
    parts[walker::PELVIS].ball(Vec3::ZERO, Vec3::new(0.12, 0.07, 0.07), 1, joint);
    parts[walker::TORSO].tube(Vec3::ZERO, Vec3::new(0.0, 0.44, 0.0), (0.06, 0.055), 6, red);
    parts[walker::TORSO].tube(Vec3::new(-0.1, 0.38, 0.0), Vec3::new(0.1, 0.38, 0.0), (0.045, 0.045), 6, red);
    let head = &mut parts[walker::HEAD];
    head.tube(Vec3::ZERO, Vec3::new(0.0, 0.08, 0.0), (0.04, 0.04), 6, red);
    head.ball(Vec3::new(0.0, 0.27, 0.0), Vec3::splat(0.25), 1, red);
    head.tube(Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 0.62, 0.0), (0.018, 0.014), 5, red);
    head.ball(Vec3::new(0.0, 0.64, 0.0), Vec3::splat(0.035), 0, red);
    for x in [-0.085, 0.085] {
        parts[walker::EYES].ball(Vec3::new(x, 0.3, -0.215), Vec3::new(0.045, 0.05, 0.03), 1, Color::WHITE);
    }
    for k in 0..2 {
        parts[walker::ARMS[k]].tube(Vec3::ZERO, Vec3::new(0.0, -0.3, 0.0), (0.05, 0.045), 6, red);
        parts[walker::ARMS[k]].ball(Vec3::new(0.0, -0.3, 0.0), Vec3::splat(0.05), 0, joint);
        parts[walker::FOREARMS[k]].tube(Vec3::ZERO, Vec3::new(0.0, -0.26, 0.0), (0.045, 0.04), 6, red);
        parts[walker::FOREARMS[k]].ball(Vec3::new(0.0, -0.3, 0.0), Vec3::splat(0.065), 1, red);
        parts[walker::THIGHS[k]].tube(Vec3::ZERO, Vec3::new(0.0, -0.34, 0.0), (0.06, 0.05), 6, red);
        parts[walker::THIGHS[k]].ball(Vec3::new(0.0, -0.34, 0.0), Vec3::splat(0.055), 0, joint);
        parts[walker::SHINS[k]].tube(Vec3::ZERO, Vec3::new(0.0, -0.3, 0.0), (0.05, 0.045), 6, red);
        parts[walker::SHINS[k]].ball(Vec3::new(0.0, -0.33, -0.05), Vec3::new(0.06, 0.04, 0.1), 1, joint);
    }
    parts.into_iter().map(Shape::mesh).collect()
}

fn fly_meshes() -> Vec<Mesh> {
    let red = red();
    let mut parts: Vec<Shape> = (0..fly::COUNT).map(|_| Shape::default()).collect();
    let core = &mut parts[fly::CORE];
    core.ball(Vec3::ZERO, Vec3::splat(0.17), 1, red);
    core.tube(Vec3::new(0.0, 0.15, 0.0), Vec3::new(0.0, 0.3, 0.02), (0.02, 0.014), 5, red);
    core.ball(Vec3::new(0.0, 0.32, 0.025), Vec3::splat(0.035), 0, red);
    parts[fly::PUPIL].ball(Vec3::ZERO, Vec3::new(0.075, 0.075, 0.035), 1, Color::WHITE);
    parts[fly::RINGS[0]].ring(Vec3::ZERO, Quat::IDENTITY, (0.36, 0.028), (24, 5), red);
    parts[fly::RINGS[1]].ring(Vec3::ZERO, Quat::IDENTITY, (0.26, 0.022), (20, 5), red);
    parts.into_iter().map(Shape::mesh).collect()
}

/// The gun: frame and grip, slide, an energy strip, the muzzle flash. The
/// barrel points along -z; the grip is at the origin.
fn gun_meshes() -> [Mesh; 4] {
    let (light, mid, dark) = (srgb(190, 190, 190), srgb(151, 151, 151), srgb(95, 95, 95));
    let mut frame = Shape::default();
    frame.cuboid(Vec3::new(0.0, 0.008, -0.06), Vec3::new(0.014, 0.011, 0.085), Quat::IDENTITY, mid);
    frame.cuboid(Vec3::new(0.0, -0.05, 0.008), Vec3::new(0.015, 0.055, 0.022), Quat::from_rotation_x(-0.28), dark);
    frame.cuboid(Vec3::new(0.0, -0.022, -0.05), Vec3::new(0.004, 0.003, 0.026), Quat::IDENTITY, dark);
    frame.cuboid(Vec3::new(0.0, -0.011, -0.074), Vec3::new(0.004, 0.012, 0.003), Quat::IDENTITY, dark);
    frame.cuboid(Vec3::new(0.0, -0.01, -0.043), Vec3::new(0.003, 0.009, 0.003), Quat::from_rotation_x(0.3), dark);
    let mut slide = Shape::default();
    slide.cuboid(Vec3::new(0.0, 0.035, -0.07), Vec3::new(0.016, 0.017, 0.095), Quat::IDENTITY, light);
    slide.cuboid(Vec3::new(0.0, 0.056, 0.012), Vec3::new(0.012, 0.005, 0.006), Quat::IDENTITY, dark);
    slide.cuboid(Vec3::new(0.0, 0.055, -0.155), Vec3::new(0.003, 0.005, 0.004), Quat::IDENTITY, dark);
    slide.tube(Vec3::new(0.0, 0.032, -0.16), Vec3::new(0.0, 0.032, -0.178), (0.01, 0.01), 8, dark);
    let mut strip = Shape::default();
    for x in [-0.0165, 0.0165] {
        strip.cuboid(Vec3::new(x, 0.03, -0.075), Vec3::new(0.0015, 0.004, 0.065), Quat::IDENTITY, Color::WHITE);
    }
    let mut flash = Shape::default();
    flash.star(5, 0.022, 0.075, Color::WHITE);
    [frame.mesh(), slide.mesh(), strip.mesh(), flash.mesh()]
}

fn load(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut add = |m: Mesh| meshes.add(m);
    let walker = walker_meshes().into_iter().map(&mut add).collect();
    let fly = fly_meshes().into_iter().map(&mut add).collect();
    let gun = gun_meshes().map(&mut add);
    commands.insert_resource(ModelAssets {
        walker,
        fly,
        body: materials.add(StandardMaterial {
            perceptual_roughness: 0.85,
            reflectance: 0.15,
            emissive: LinearRgba::rgb(0.25, 0.03, 0.035),
            ..default()
        }),
        glow: materials.add(StandardMaterial { base_color: srgb(255, 214, 96), unlit: true, ..default() }),
        hurt: materials.add(StandardMaterial { emissive: LinearRgba::rgb(6.0, 2.4, 2.2), ..default() }),
        gun,
        metal: materials.add(StandardMaterial { perceptual_roughness: 0.45, metallic: 0.2, reflectance: 0.5, ..default() }),
        flash: materials.add(StandardMaterial {
            base_color: srgb(255, 225, 158),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        }),
    });
}

// ---------------------------------------------------------------------------
// Enemies

/// The model of an [`Enemy`] (on the enemy's entity).
#[derive(Component)]
pub struct Rig {
    root: Entity,
    parts: Vec<Entity>,
    /// Through the walk cycle.
    phase: f32,
    /// How much it's chasing (eased).
    hunt: f32,
    time: f32,
    flashing: bool,
    /// Which way each part flies when it dies, and how it tumbles.
    scatter: Vec<(Vec3, Vec3)>,
    /// Where the fly's eye looks.
    gaze: Quat,
}

#[derive(Component)]
struct RigRoot;

#[derive(Component)]
struct Part;

/// Give every new enemy its model, hidden or shown as the switch says.
fn rig_new_enemies(
    mut commands: Commands,
    assets: Option<Res<ModelAssets>>,
    game: Res<GameState>,
    enemies: Query<(Entity, &Enemy), Added<Enemy>>,
) {
    let Some(assets) = assets else { return };
    for (entity, enemy) in &enemies {
        let (meshes, joints): (&[Handle<Mesh>], &Joints) = match enemy.brain.species {
            Species::Walker => (&assets.walker, &WALKER_JOINTS),
            Species::Fly => (&assets.fly, &FLY_JOINTS),
        };
        let (sprite, model) = looks(game.models);
        commands.entity(enemy.sprite).insert(sprite);
        let root = commands.spawn((RigRoot, Transform::default(), model, ChildOf(entity))).id();
        let mut parts: Vec<Entity> = Vec::with_capacity(meshes.len());
        for (k, (parent, at)) in joints.iter().enumerate() {
            let glows = matches!((enemy.brain.species, k), (Species::Walker, walker::EYES) | (Species::Fly, fly::PUPIL));
            let material = if glows { assets.glow.clone() } else { assets.body.clone() };
            let parent = parent.map_or(root, |p| parts[p]);
            let part = (Part, Mesh3d(meshes[k].clone()), MeshMaterial3d(material), Transform::from_translation(*at), ChildOf(parent));
            parts.push(commands.spawn(part).id());
        }
        // Scattering when killed: outwards and up, tumbling, from a hash
        // of the entity so each one comes apart its own way.
        let mut seed = entity.to_bits().wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut rand = || {
            seed ^= seed >> 29;
            seed = seed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
            (seed >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
        };
        let scatter = (0..parts.len())
            .map(|_| (Vec3::new(rand(), 0.6 + 0.5 * rand().abs(), rand()) * 2.2, Vec3::new(rand(), rand(), rand()) * 9.0))
            .collect();
        let time = rand().abs() * 10.0;
        let rig = Rig { root, parts, phase: 0.0, hunt: 0.0, time, flashing: false, scatter, gaze: Quat::IDENTITY };
        commands.entity(entity).insert(rig);
    }
}

/// Whether sprites and models show: (sprite, model).
fn looks(models: bool) -> (Visibility, Visibility) {
    if models { (Visibility::Hidden, Visibility::Inherited) } else { (Visibility::Inherited, Visibility::Hidden) }
}

/// Sprites or models, as the switch says.
fn switch(
    game: Res<GameState>,
    mut was: Local<Option<bool>>,
    mut sprites: Query<&mut Visibility, (With<EnemySprite>, Without<RigRoot>)>,
    mut roots: Query<&mut Visibility, (With<RigRoot>, Without<EnemySprite>)>,
) {
    if *was == Some(game.models) {
        return;
    }
    *was = Some(game.models);
    let (sprite, model) = looks(game.models);
    for mut v in &mut sprites {
        v.set_if_neq(sprite);
    }
    for mut v in &mut roots {
        v.set_if_neq(model);
    }
}

/// Rotation about x, then y and z.
fn turn(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::ZYX, z, y, x)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_enemies(
    time: Res<Time>,
    game: Res<GameState>,
    player: Res<Player>,
    assets: Option<Res<ModelAssets>>,
    mut enemies: Query<(&Enemy, &mut Rig)>,
    mut roots: Query<&mut Transform, (With<RigRoot>, Without<Part>)>,
    mut parts: Query<(&mut Transform, &mut MeshMaterial3d<StandardMaterial>), (With<Part>, Without<RigRoot>)>,
) {
    let Some(assets) = assets else { return };
    if !game.models {
        return;
    }
    // Frozen with the game while paused.
    let dt = if game.playing() { time.delta_secs() } else { 0.0 };
    for (enemy, mut rig) in &mut enemies {
        let rig = &mut *rig;
        let b = &enemy.brain;
        rig.time += dt;
        rig.hunt += ((b.hunting() as u8 as f32) - rig.hunt) * (1.0 - (-5.0 * dt).exp());
        let hurt = (b.hurt / 0.18).clamp(0.0, 1.0);
        let flash = b.hurt > 0.0 && b.alive();
        if flash != rig.flashing {
            rig.flashing = flash;
            for (k, &part) in rig.parts.iter().enumerate() {
                let glows = matches!((b.species, k), (Species::Walker, walker::EYES) | (Species::Fly, fly::PUPIL));
                if let Ok((_, mut material)) = parts.get_mut(part)
                    && !glows
                {
                    material.0 = if flash { assets.hurt.clone() } else { assets.body.clone() };
                }
            }
        }
        let joints: &Joints = match b.species {
            Species::Walker => &WALKER_JOINTS,
            Species::Fly => &FLY_JOINTS,
        };
        let mut pose: Vec<Transform> = joints.iter().map(|(_, at)| Transform::from_translation(*at)).collect();
        let mut root = Transform::default();
        match b.species {
            Species::Walker => walker_pose(rig, enemy, dt, hurt, &mut root, &mut pose),
            Species::Fly => fly_pose(rig, enemy, player.eye(), dt, hurt, &mut root, &mut pose),
        }
        if !b.alive() {
            // Coming apart: each part flies off tumbling and shrinks away.
            let k = (1.0 - b.dying / 0.6).clamp(0.0, 1.0);
            let t = k * 0.6;
            for (p, (out, spin)) in pose.iter_mut().zip(&rig.scatter) {
                p.translation += *out * t + Vec3::Y * (-4.0 * t * t);
                p.rotation *= Quat::from_scaled_axis(*spin * t);
                p.scale = Vec3::splat((1.0 - k * k).max(0.01));
            }
        }
        if let Ok(mut tf) = roots.get_mut(rig.root) {
            *tf = root;
        }
        for (&part, p) in rig.parts.iter().zip(pose) {
            if let Ok((mut tf, _)) = parts.get_mut(part) {
                *tf = p;
            }
        }
    }
}

/// Walking, reaching out when hunting, swinging after a hit, recoiling
/// when shot.
fn walker_pose(rig: &mut Rig, enemy: &Enemy, dt: f32, hurt: f32, root: &mut Transform, pose: &mut [Transform]) {
    use walker::*;
    let b = &enemy.brain;
    let speed = Vec2::new(b.body.vel.x, b.body.vel.z).length();
    // A full stride (two steps) every 1.7 m.
    rig.phase = (rig.phase + speed * dt * TAU / 1.7) % TAU;
    let stride = (speed / 2.8).min(1.0);
    let (s, c) = rig.phase.sin_cos();
    let hunt = rig.hunt;
    let swing = (enemy.swing / 0.35).clamp(0.0, 1.0);
    let t = rig.time;
    root.rotation = Quat::from_rotation_y(b.body.yaw) * Quat::from_rotation_x(0.35 * hurt);
    pose[PELVIS].translation.y += 0.035 * stride * c.abs() - 0.02 * stride;
    pose[PELVIS].rotation = turn(0.0, 0.12 * stride * s, 0.04 * stride * s);
    pose[TORSO].rotation = turn(-0.12 - 0.22 * hunt - 0.05 * stride, -0.2 * stride * s, 0.0) * turn(0.02 * (1.6 * t).sin(), 0.0, 0.0);
    pose[HEAD].rotation = turn(0.18 * hunt + 0.05 * (1.1 * t).sin(), 0.0, 0.07 * (0.8 * t).sin());
    for side in 0..2 {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let leg = sign * s;
        let forward = sign * c;
        pose[THIGHS[side]].rotation = turn(0.55 * stride * leg, 0.0, 0.0);
        pose[SHINS[side]].rotation = turn(-stride * (0.15 + 0.85 * forward.max(0.0)), 0.0, 0.0);
        // Arms swing against the legs; chasing, they reach out in front; a
        // hit throws them forward.
        let idle = (1.0 - stride) * 0.15 * (2.3 * t + side as f32 * 1.7).sin();
        let reach = 1.25 + 0.12 * (5.0 * t + side as f32).sin();
        let pitch = (0.15 - 0.45 * stride * leg + idle) * (1.0 - hunt) + reach * hunt;
        let pitch = pitch + (1.9 - pitch) * swing;
        let spread = 0.32 * (1.0 - hunt) + 0.1;
        pose[ARMS[side]].rotation = turn(0.0, 0.0, -sign * spread) * turn(pitch, 0.0, 0.0);
        pose[FOREARMS[side]].rotation = turn(0.35 + 0.25 * stride + 0.3 * hunt - 0.3 * swing, 0.0, 0.0);
    }
}

/// Bobbing, rings spinning and pulsing, the eye on its target, swelling
/// when shot.
fn fly_pose(rig: &mut Rig, enemy: &Enemy, eye: Vec3, dt: f32, hurt: f32, root: &mut Transform, pose: &mut [Transform]) {
    use fly::*;
    let b = &enemy.brain;
    let t = rig.time;
    let hunt = rig.hunt;
    root.translation.y = 0.05 * (2.3 * t).sin();
    // The eye follows the player when after them, else looks where it goes.
    let target = if b.hunting() {
        let d = eye - b.body.pos;
        Quat::from_rotation_y((-d.x).atan2(-d.z)) * Quat::from_rotation_x(d.y.atan2(Vec2::new(d.x, d.z).length()))
    } else {
        Quat::from_rotation_y(b.body.yaw) * Quat::from_rotation_x(b.body.pitch)
    };
    rig.gaze = rig.gaze.slerp(target, 1.0 - (-8.0 * dt).exp());
    pose[CORE].rotation = rig.gaze;
    pose[CORE].scale = Vec3::splat(1.0 + 0.3 * hurt);
    let spin = 3.0 + 6.0 * hunt;
    let pulse = 1.0 + 0.07 * (14.0 * t).sin();
    pose[RINGS[0]].rotation = Quat::from_rotation_y(spin * t) * Quat::from_rotation_x(1.15);
    pose[RINGS[1]].rotation = Quat::from_rotation_x(1.3 * spin * t) * Quat::from_rotation_z(0.5);
    pose[RINGS[0]].scale = Vec3::splat(pulse * (1.0 + 0.2 * hurt));
    pose[RINGS[1]].scale = Vec3::splat((2.0 - pulse) * (1.0 + 0.2 * hurt));
}

// ---------------------------------------------------------------------------
// The gun

#[derive(Component)]
struct GunModel {
    slide: Entity,
    flash: Entity,
    light: Entity,
    bob: f32,
    sway: f32,
    /// Lagging behind the view when turning.
    lag: Vec2,
    last_look: Vec2,
    /// The last shot seen, to roll the flash afresh for each.
    since_shot: f32,
    roll: f32,
}

/// Where the gun sits in front of the eye (at the default 85° field of
/// view), and how big it is: small and close, so it never reaches into
/// walls.
const GUN_AT: Vec3 = Vec3::new(0.075, -0.085, -0.17);
const GUN_SCALE: f32 = 0.5;
/// The end of the barrel, in the gun's own frame.
const MUZZLE: Vec3 = Vec3::new(0.0, 0.032, -0.185);

fn spawn_gun(mut commands: Commands, assets: Res<ModelAssets>, camera: Single<Entity, With<MainCamera>>) {
    let root = commands.spawn((Transform::from_translation(GUN_AT), Visibility::Hidden, ChildOf(*camera))).id();
    let part = |commands: &mut Commands, mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>| {
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), ChildOf(root))).id()
    };
    part(&mut commands, &assets.gun[0], &assets.metal);
    let slide = part(&mut commands, &assets.gun[1], &assets.metal);
    part(&mut commands, &assets.gun[2], &assets.glow);
    // The flash hangs off the camera rather than the gun: see `animate_gun`.
    let flash = (Mesh3d(assets.gun[3].clone()), MeshMaterial3d(assets.flash.clone()), Visibility::Hidden, ChildOf(*camera));
    let flash = commands.spawn(flash).id();
    let light = commands
        .spawn((
            PointLight { color: srgb(255, 214, 140), intensity: 0.0, range: 12.0, shadow_maps_enabled: false, ..default() },
            Transform::from_translation(MUZZLE + Vec3::new(0.0, 0.05, -0.1)),
            ChildOf(root),
        ))
        .id();
    let lag = Vec2::ZERO;
    let gun = GunModel { slide, flash, light, bob: 0.0, sway: 0.0, lag, last_look: lag, since_shot: 10.0, roll: 0.0 };
    commands.entity(root).insert(gun);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_gun(
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    combat: Res<Combat>,
    mut guns: Query<(&mut GunModel, &mut Transform, &mut Visibility)>,
    mut parts: Query<&mut Transform, Without<GunModel>>,
    mut flashes: Query<&mut Visibility, Without<GunModel>>,
    mut lights: Query<&mut PointLight>,
) {
    let Ok((mut gun, mut tf, mut visibility)) = guns.single_mut() else { return };
    let shown = game.models && settings.gun;
    visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    let t = combat.since_shot;
    let firing = shown && t < 0.06;
    // The flash stays visible (just tiny between shots): something only
    // shown for a few frames can be gone before it's ready to draw.
    if let Ok(mut flash) = flashes.get_mut(gun.flash) {
        flash.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    }
    if let Ok(mut light) = lights.get_mut(gun.light) {
        light.intensity = if firing { 60_000.0 * (1.0 - t / 0.06) } else { 0.0 };
    }
    if !shown {
        return;
    }
    let dt = time.delta_secs();
    // Bob while walking, like the sprite.
    let speed = Vec2::new(player.vel.x, player.vel.z).length();
    let walking = player.mode == MoveMode::Walk && player.grounded && speed > 0.5;
    gun.bob += dt * speed * 1.3;
    gun.sway += ((walking as u8 as f32) - gun.sway) * (1.0 - (-8.0 * dt).exp());
    // Lag behind turns a little.
    let look = Vec2::new(player.yaw, player.pitch);
    let turned = (look - gun.last_look).clamp(Vec2::splat(-0.2), Vec2::splat(0.2));
    gun.last_look = look;
    gun.lag = (gun.lag + turned) * (-12.0 * dt).exp();
    // A sharp kick when it fires, easing back.
    let kick = if t < 0.025 { t / 0.025 } else { (-(t - 0.025) / 0.07).exp() };
    // Same size on screen at any field of view.
    let fov = (settings.fov.to_radians() * 0.5).tan() / 42.5f32.to_radians().tan();
    let bob = Vec3::new(gun.bob.sin() * 0.006, -(gun.bob * 2.0).cos().abs() * 0.005, 0.0) * gun.sway;
    let at = GUN_AT + bob + Vec3::new(-gun.lag.x * 0.04, -gun.lag.y * 0.04, 0.0) + Vec3::new(0.0, 0.004, 0.028) * kick;
    tf.translation = Vec3::new(at.x * fov, at.y * fov, at.z);
    tf.rotation = Quat::from_rotation_y(0.07 + gun.lag.x * 0.5) * Quat::from_rotation_x(0.04 + 0.32 * kick + gun.lag.y * 0.4);
    tf.scale = Vec3::splat(GUN_SCALE * fov);
    if let Ok(mut slide) = parts.get_mut(gun.slide) {
        slide.translation.z = 0.035 * kick;
    }
    // A fresh flash for each shot. The barrel points away, so at the muzzle
    // the gun would hide it: it goes nearer the eye on the way there, and
    // smaller to match, which looks the same but is in front of the gun.
    if t < gun.since_shot {
        gun.roll = (gun.roll + 2.4) % TAU;
    }
    gun.since_shot = t;
    if let Ok(mut flash) = parts.get_mut(gun.flash) {
        let size = 0.8 + 0.5 * (1.0 - t / 0.06).max(0.0) + 0.15 * (gun.roll * 3.0).sin();
        flash.translation = tf.transform_point(MUZZLE) * 0.5;
        flash.rotation = Quat::from_rotation_z(gun.roll);
        flash.scale = Vec3::splat(if firing { GUN_SCALE * fov * 0.5 * size } else { 1e-4 });
    }
}
