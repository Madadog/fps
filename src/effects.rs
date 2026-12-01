//! What shots leave behind: a line along each gunshot from the muzzle to
//! where it hit, fading fast (the railgun's a beam with a spiral round it,
//! slower to go); a hole where bullets (and javelins) hit walls and cubes,
//! which stays on the cube as it moves; and a burst of particles: sparks and
//! dust off walls, splinters off cubes, splashes off creatures (red off
//! enemies, blue off allies), and crackles of light where energy balls hit.
//! Blasts are a ball of fire (a few pictures, one after another), a flash of
//! light, sparks, embers and smoke, and a scorch on whatever's nearest;
//! rockets trail smoke; tyres and hard landings kick up dust.
//!
//! Creatures killed fly apart ([`Debris`]): their models' parts (with 3D
//! models on), or their pictures in pieces, flat and facing the view (with
//! sprites). The pieces bounce off the world and whatever's in it, tumbling,
//! then lie a while and shrink away.
//!
//! Holes and scorches on the world are laid over it like a sticker: the
//! picture is projected onto the surfaces under it that face it, cut off at
//! their edges ([`decal_mesh`]), so they don't hang off a wall's corner into
//! the air, and follow the bumps of the ground; and onto what's drawn just
//! over the ground ([`Decals`]: a city's roads and paving), or they'd be
//! under that.
//!
//! What falls (pieces, sparks, splinters) falls towards whatever's nearest,
//! and what rises (smoke, flames) rises away from it, as the world pulls
//! where each is ([`pulled`]): straight down in most worlds, round a
//! planetoid on one of those.

use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::collision::CollisionWorld;
use crate::combat::WeaponSet;
use crate::props::{self, Props};
use crate::enemies::{COLORS, Side};
use crate::explosives::ShellAssets;
use crate::facing::{self, FacingLook, Way};
use crate::maze::Rng;
use crate::player::GRAVITY;
use crate::procedural::pull::Field;
use crate::{CurrentWorld, GameState, MainCamera, MazeEntity, PlayerSettings};

/// Holes kept; more and the oldest go.
const HOLES: usize = 250;

/// How something at `p` that falls at `gravity` (m/s²) on level ground is
/// sped up there by `field`: towards whatever's nearest, less between
/// surfaces that pull different ways ([`Field::at`]); below zero, away
/// from it (smoke rising). In a level world, straight down at `gravity`.
pub fn pulled(field: &Field, p: Vec3, gravity: f32) -> Vec3 {
    let pull = field.at(p);
    pull.up * (-gravity * pull.strength)
}

/// What the world draws just over its solid surfaces, not solid itself (a
/// city's paving, asphalt, markings and grass: `procedural::World::decals`),
/// to be found as the world's own surfaces are: holes and scorches are laid
/// over these too ([`decal_mesh`]). A new world's are put in with it.
#[derive(Resource)]
pub struct Decals(pub CollisionWorld);

impl Default for Decals {
    fn default() -> Self {
        Decals(CollisionWorld::new(Vec::new(), 1.0))
    }
}

/// Pieces of what's been torn apart ([`Debris`]): how many are kept (as the
/// settings have it, [`crate::PlayerSettings::gibs`]: more, and the oldest
/// go; none, and none are made), and how many have been made this frame. No
/// more are made in a frame than are kept, so a blast through a glass front
/// doesn't make hundreds of shards only for most of them to go again at
/// once; but new ones still put out the oldest, so what breaks now always
/// shows its pieces.
#[derive(Resource)]
pub struct Gibs {
    most: usize,
    made: usize,
}

impl Default for Gibs {
    fn default() -> Self {
        Gibs::new(PlayerSettings::default().gibs as usize)
    }
}

impl Gibs {
    /// `most` kept, none made yet this frame.
    pub fn new(most: usize) -> Gibs {
        Gibs { most, made: 0 }
    }

    /// How many more may be made this frame.
    pub fn left(&self) -> usize {
        self.most.saturating_sub(self.made)
    }

    /// How many pieces one thing coming apart may make, of the `n` it would:
    /// no more than a quarter of what's kept, nor than may still be made
    /// this frame (none, if none are kept).
    pub fn budget(&self, n: usize) -> usize {
        if self.most == 0 { 0 } else { n.min((self.most / 4).max(1)).min(self.left()) }
    }

    /// `n` pieces made this frame (another kind than [`tear_off`]'s: a
    /// corpse's parts).
    pub fn spend(&mut self, n: usize) {
        self.made += n;
    }

    /// A new frame: `most` kept, and as many may be made.
    fn renew(&mut self, most: usize) {
        (self.most, self.made) = (most, 0);
    }
}
/// How much of its speed into a surface a piece keeps bouncing off it, and
/// of its speed along it; slower than this (m/s), it comes to rest there
/// (if the surface is a floor).
const BOUNCE: f32 = 0.3;
const SCRAPE: f32 = 0.65;
const SETTLE: f32 = 0.7;
/// How long the line along a gunshot shows (s), and the railgun's beam.
const TRACER_TIME: f32 = 0.12;
const BEAM_TIME: f32 = 0.5;
/// How long a blast's ball of fire lasts (s), and its flash of light.
const FIRE_TIME: f32 = 0.42;
const FLASH_TIME: f32 = 0.22;

/// What a shot hit, for how it looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Struck {
    Wall,
    /// One of [`CollisionWorld::boxes`] (a prop).
    Prop(u32),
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
    /// The railgun's.
    beam: bool,
    /// The rest of it, a piece on from each warp it went through (none,
    /// through none).
    more: Vec<(Vec3, Vec3)>,
}

/// A little puff of something, not from a shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Burst {
    /// Smoke behind a rocket.
    Trail,
    /// A crackle of light (the gravity gun's shove).
    Zap,
    /// Dust kicked up (tyres sliding, something heavy landing).
    Dust,
    /// A puff from a running engine's exhaust: small, grey, soon gone.
    Exhaust,
    /// A worn vehicle's engine smoking: pale, then black; flames, burning.
    Fumes,
    Soot,
    Flames,
    /// A crate breaking.
    Splinters,
    /// Sparks and a puff of dust (a vehicle's part breaking, coming loose).
    Sparks,
}

/// Effects asked for this frame, the lines still showing and the holes.
#[derive(Resource)]
pub struct Effects {
    impacts: Vec<Impact>,
    tracers: Vec<Tracer>,
    bursts: Vec<(Burst, Vec3, Vec3)>,
    /// Blasts: where, how far they reach, and whether it's a glob's splash.
    blasts: Vec<(Vec3, f32, bool)>,
    /// Oldest first.
    holes: VecDeque<Entity>,
    rng: Rng,
}

impl Default for Effects {
    fn default() -> Self {
        Effects {
            impacts: Vec::new(),
            tracers: Vec::new(),
            bursts: Vec::new(),
            blasts: Vec::new(),
            holes: VecDeque::new(),
            rng: Rng::new(0x5EED),
        }
    }
}

impl Effects {
    /// A shot going along `dir` hit `struck` at `point`, on a surface facing
    /// `normal` (back the way the shot came); `hole`: leave a hole there.
    pub fn impact(&mut self, point: Vec3, normal: Vec3, dir: Vec3, struck: Struck, hole: bool) {
        self.impacts.push(Impact { point, normal, dir, struck, hole });
    }

    /// A gunshot from `from` (the muzzle) to `to`, straight (through no
    /// warp).
    // (The guns draw along their shots' legs now; this is for a line
    // that's known to go through none.)
    #[allow(dead_code)]
    pub fn tracer(&mut self, from: Vec3, to: Vec3) {
        self.tracer_along([(from, to)]);
    }

    /// The railgun's beam from `from` to `to`, straight.
    #[allow(dead_code)]
    pub fn beam(&mut self, from: Vec3, to: Vec3) {
        self.beam_along([(from, to)]);
    }

    /// A gunshot along `pieces`: from the muzzle to the first warp it went
    /// into, then on from that one's far end, and so on to where it ended
    /// (one piece, straight, through none: see [`crate::combat::Shot::drawn`]).
    pub fn tracer_along(&mut self, pieces: impl IntoIterator<Item = (Vec3, Vec3)>) {
        self.line_along(pieces, false);
    }

    /// The railgun's beam along `pieces`, as [`Effects::tracer_along`]'s,
    /// its spiral going on round it from one to the next.
    pub fn beam_along(&mut self, pieces: impl IntoIterator<Item = (Vec3, Vec3)>) {
        self.line_along(pieces, true);
    }

    fn line_along(&mut self, pieces: impl IntoIterator<Item = (Vec3, Vec3)>, beam: bool) {
        let mut pieces = pieces.into_iter();
        let Some((from, to)) = pieces.next() else { return };
        self.tracers.push(Tracer { from, to, age: 0.0, beam, more: pieces.collect() });
    }

    /// A puff of `kind` at `at`, going off along `dir`.
    pub fn burst(&mut self, kind: Burst, at: Vec3, dir: Vec3) {
        self.bursts.push((kind, at, dir));
    }

    /// A blast at `at` reaching `radius` (`splat`: a glob's splash, not fire).
    pub fn blast(&mut self, at: Vec3, radius: f32, splat: bool) {
        self.blasts.push((at, radius, splat));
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
    /// From a blast: glowing bits, and the smoke after; a glob's green.
    Ember,
    Smoke,
    Goo,
    /// Pale smoke and black, and flames licking up (a worn vehicle, a
    /// burning one).
    Fume,
    Soot,
    Flame,
}

/// A blast's ball of fire: a picture facing the camera, going through its
/// frames as it swells.
#[derive(Component)]
struct Fireball {
    age: f32,
    size: f32,
    frame: usize,
}

/// A piece of something torn apart (its look a child, about its middle):
/// flying, bouncing off what it hits, tumbling (or, flat, turning in the
/// view's plane, facing it), then lying where it came to rest until it
/// shrinks away.
#[derive(Component)]
pub struct Debris {
    pub vel: Vec3,
    pub spin: Vec3,
    /// How far its surface is from its middle (m), what it collides with.
    pub radius: f32,
    pub age: f32,
    pub life: f32,
    /// A piece of a picture, facing the view: how far it's turned.
    pub flat: Option<f32>,
    pub resting: bool,
    /// A board or a panel: the way it's thin (in its own frame), which
    /// ends up straight up once it's come to rest, so it lies flat; and
    /// half its size each way (in its own frame), for lying on top of the
    /// others it comes down across ([`Lying`]).
    pub thin: Option<(Vec3, Vec3)>,
    /// Resting on one of [`CollisionWorld::boxes`] (a prop, a vehicle):
    /// which, and where that was then. Once it's moved or gone, the piece
    /// is off again.
    on: Option<(u32, Vec3, Quat)>,
    /// How far it's been lifted to lie on top of others.
    stacked: Vec3,
    /// A board's own tilt as it lies (radians, about each of the two ways
    /// it's long): never quite flat, so no two lie in the one plane.
    tilt: Vec2,
    /// Down on a floor (or on boards lying on one) this step, still
    /// sliding or not: a board that is, is there for others to come down
    /// on.
    down: bool,
}

/// The most a board lying down is tilted, each way (radians).
const TILT: f32 = 0.012;

impl Debris {
    pub fn new(vel: Vec3, spin: Vec3, radius: f32, life: f32, flat: bool) -> Debris {
        Debris { vel, spin, radius, age: 0.0, life, flat: flat.then_some(0.0), resting: false, thin: None, on: None, stacked: Vec3::ZERO, tilt: Vec2::ZERO, down: false }
    }

    /// Thin along `axis` (in its own frame), `half` its size each way
    /// there: it lies flat once it's down, or nearly (tilted a little its
    /// own way, as it happens to have been thrown).
    pub fn thin(self, axis: Vec3, half: Vec3) -> Debris {
        let bits = self.vel.to_array().into_iter().chain(self.spin.to_array()).fold(0x9E37_79B9u32, |h, x| (h ^ x.to_bits()).wrapping_mul(0x85EB_CA6B).rotate_left(13));
        let unit = |h: u32| (h & 0xFFFF) as f32 / 32767.5 - 1.0;
        Debris { thin: Some((axis, half)), tilt: Vec2::new(unit(bits), unit(bits >> 16)) * TILT, ..self }
    }

    /// Which of its own axes a board's thin along, and the two it's long
    /// along.
    fn axes(axis: Vec3) -> (usize, usize, usize) {
        let k = axis.abs().max_position();
        (k, (k + 1) % 3, (k + 2) % 3)
    }

    /// Turned `rot`, how a board's turned once it lies on what faces `n`:
    /// its thin way along that, but for its own tilt.
    fn laid(&self, rot: Quat, n: Vec3) -> Quat {
        let Some((axis, _)) = self.thin else { return rot };
        let (k, i, j) = Debris::axes(axis);
        let now = rot * Vec3::AXES[k];
        let flat = Quat::from_rotation_arc(now, if now.dot(n) >= 0.0 { n } else { -n }) * rot;
        flat * Quat::from_axis_angle(Vec3::AXES[i], self.tilt.x) * Quat::from_axis_angle(Vec3::AXES[j], self.tilt.y)
    }

    /// As it lies (or would) with its middle at `at`, turned `rot`, if it's
    /// a board or a panel (the way `up` is there telling its top from its
    /// bottom).
    fn lying_at(&self, at: Vec3, rot: Quat, up: Vec3) -> Option<Lying> {
        let (axis, half) = self.thin?;
        let (k, i, j) = Debris::axes(axis);
        let n = rot * Vec3::AXES[k];
        let n = if n.dot(up) < 0.0 { -n } else { n };
        let across = [rot * Vec3::AXES[i] * half[i], rot * Vec3::AXES[j] * half[j]];
        Some(Lying { at, n, across, thick: half[k], left: self.life - self.age, on: self.on, id: None })
    }
}

/// A board or a panel lying flat ([`Debris::thin`]): where its middle is,
/// the way its top faces, half its length and half its width (as it's
/// turned), half how thick it is, how long it has left (s), and the box
/// it's on, if it's on one ([`Debris::on`]).
#[derive(Clone, Copy, Debug)]
struct Lying {
    at: Vec3,
    n: Vec3,
    across: [Vec3; 2],
    thick: f32,
    left: f32,
    on: Option<(u32, Vec3, Quat)>,
    /// Which piece it is, among those of [`debris`].
    id: Option<Entity>,
}

impl Lying {
    /// Whether this one and `other` (lying the same way up) are over each
    /// other anywhere, looked at from above.
    fn over(&self, other: &Lying) -> bool {
        let d = other.at - self.at;
        let reach = |l: &Lying, way: Vec3| l.across[0].dot(way).abs() + l.across[1].dot(way).abs();
        self.n.dot(other.n) > 0.9
            && self.across.iter().chain(&other.across).filter_map(|a| a.try_normalize()).all(|way| d.dot(way).abs() < reach(self, way) + reach(other, way))
    }

    /// How far over the middle of `other` (along the way that one's top
    /// faces) this one's middle must be to lie on it and nowhere in it:
    /// both as thick as they are, and each tilted its own way.
    fn clearance(&self, other: &Lying) -> f32 {
        let dip = |l: &Lying, n: Vec3| l.across[0].dot(n).abs() + l.across[1].dot(n).abs();
        self.thick + other.thick + dip(self, other.n) + dip(other, self.n) + 0.001
    }

    /// How far this one's in `other` under it (m, along the way that one's
    /// top faces): how far up it would have to go to lie on it. Not over it
    /// at all, or clear of it already: none.
    fn sunk(&self, other: &Lying) -> f32 {
        if !self.over(other) {
            return 0.0;
        }
        (self.clearance(other) - (self.at - other.at).dot(other.n)).max(0.0)
    }

    /// Come down among `others`: how far it's to be lifted to lie on top of
    /// those it's come down in (one that never met the top of them on its
    /// way: come in from the side, or there before them), the box the one
    /// under it is on, and how long the one of those under it with least
    /// has left (s): it goes no later than what it lies on.
    fn onto(&self, others: &[Lying]) -> (Vec3, Option<(u32, Vec3, Quat)>, f32) {
        let mut at = *self;
        // (Over one, it may be in the next one up. One whose middle is over
        // this one's is on this, not under it.)
        for _ in 0..others.len().min(12) {
            let Some(sunk) = others.iter().map(|o| (at.sunk(o), at.clearance(o))).filter(|(sunk, clear)| *sunk > 0.0 && sunk < clear).map(|m| m.0).max_by(f32::total_cmp) else { break };
            at.at += self.n * sunk;
        }
        let under = others.iter().filter(|o| at.over(o) && (at.at - o.at).dot(o.n) > 0.0 && at.clearance(o) - (at.at - o.at).dot(o.n) > -0.01);
        let (on, left) = under.fold((None, f32::INFINITY), |(on, left), o| (on.or(o.on), left.min(o.left)));
        (at.at - self.at, on, left)
    }
}

/// A blast's flash of light, dying away.
#[derive(Component)]
struct Flash {
    age: f32,
    peak: f32,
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
    bits: [Handle<StandardMaterial>; 12],
    /// A blast's ball of fire, frame by frame (turning to face whoever sees
    /// it: see [`crate::facing`]), and the scorch it leaves.
    fire: Vec<Handle<FacingLook>>,
    scorch: Handle<StandardMaterial>,
}

/// How many pictures a ball of fire goes through (`effects/explosion_N.png`).
const FIRE_FRAMES: usize = 6;

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Effects>()
            .init_resource::<Gibs>()
            .init_resource::<Decals>()
            .init_gizmo_group::<EffectGizmos>()
            .add_systems(Startup, load)
            .add_systems(PostStartup, warm_up)
            .add_systems(First, renew_gibs)
            .add_systems(
                Update,
                (clear.run_if(resource_exists_and_changed::<CurrentWorld>), burst, particles, debris, fireballs, tracers)
                    .chain()
                    .after(WeaponSet),
            );
    }
}

fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut facing_looks: ResMut<Assets<FacingLook>>,
    mut gizmos: ResMut<GizmoConfigStore>,
) {
    let image = |path: String| -> Handle<Image> {
        server.load_builder().with_settings(|s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest()).load(path)
    };
    let mut decal = |path: String| {
        let (base_color_texture, alpha_mode) = (Some(image(path)), AlphaMode::Blend);
        // (Lit as what they're on is, or they'd show up in the dark.)
        materials.add(StandardMaterial { base_color_texture, alpha_mode, perceptual_roughness: 0.95, reflectance: 0.1, ..default() })
    };
    let holes = (1..=5).map(|k| decal(format!("decals/hole_{k}.png"))).collect();
    let scorch = decal("decals/scorch.png".to_string());
    let fire = (1..=FIRE_FRAMES)
        .map(|k| {
            facing_looks.add(facing::look(StandardMaterial {
                base_color_texture: Some(image(format!("effects/explosion_{k}.png"))),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                fog_enabled: false,
                double_sided: true,
                cull_mode: None,
                ..default()
            }))
        })
        .collect();
    // Only what gives off light glows (sparks, energy, embers, flames);
    // the rest is lit as anything else is.
    let lit = |color: Color| StandardMaterial { base_color: color, perceptual_roughness: 0.9, reflectance: 0.1, ..default() };
    let bits = [
        // Sparks glow through the fog.
        StandardMaterial { base_color: Color::srgb(1.0, 0.86, 0.5), unlit: true, fog_enabled: false, ..default() },
        lit(Color::srgb(0.62, 0.6, 0.57)),
        // The crates' wood, the enemies' red and the allies' blue.
        lit(Color::srgb_u8(172, 124, 72)),
        lit(Color::srgb_u8(COLORS[0][0], COLORS[0][1], COLORS[0][2])),
        lit(Color::srgb_u8(COLORS[1][0], COLORS[1][1], COLORS[1][2])),
        // The energy balls' light.
        StandardMaterial { base_color: Color::srgb(0.8, 0.97, 1.0), unlit: true, fog_enabled: false, ..default() },
        // Embers glow; smoke doesn't; globs are green.
        StandardMaterial { base_color: Color::srgb(1.0, 0.62, 0.2), unlit: true, fog_enabled: false, ..default() },
        lit(Color::srgb(0.3, 0.29, 0.28)),
        lit(Color::srgb_u8(150, 220, 70)),
        // Pale smoke, soot; flames glow.
        lit(Color::srgb(0.78, 0.78, 0.76)),
        lit(Color::srgb(0.07, 0.065, 0.06)),
        StandardMaterial { base_color: Color::srgb(1.0, 0.5, 0.12), unlit: true, ..default() },
    ]
    .map(|m| materials.add(m));
    commands.insert_resource(EffectAssets {
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        holes,
        bit: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        bits,
        fire,
        scorch,
    });
    let (config, _) = gizmos.config_mut::<EffectGizmos>();
    config.line.width = 2.5;
}

/// Everything effects draw, tiny and out of the way in front of the camera
/// from the start: drawn for the first time only when needed, they'd miss
/// their first few frames.
fn warm_up(
    mut commands: Commands,
    assets: Res<EffectAssets>,
    shells: Option<Res<ShellAssets>>,
    camera: Single<Entity, With<MainCamera>>,
) {
    let tiny = Transform::from_xyz(0.0, 0.0, -0.5).with_scale(Vec3::splat(1e-4));
    for flat in [&assets.holes[0], &assets.scorch] {
        commands.spawn((Mesh3d(assets.quad.clone()), MeshMaterial3d(flat.clone()), tiny, ChildOf(*camera)));
    }
    for fire in &assets.fire {
        commands.spawn((Mesh3d(assets.quad.clone()), MeshMaterial3d(fire.clone()), tiny, ChildOf(*camera)));
    }
    for bit in &assets.bits {
        commands.spawn((Mesh3d(assets.bit.clone()), MeshMaterial3d(bit.clone()), tiny, ChildOf(*camera)));
    }
    for look in shells.iter().flat_map(|s| s.looks()) {
        commands.spawn((look, tiny, ChildOf(*camera)));
    }
}

/// Each frame, as many pieces may be made as the settings keep.
fn renew_gibs(settings: Res<PlayerSettings>, mut gibs: ResMut<Gibs>) {
    gibs.renew(settings.gibs as usize);
}

/// A new world: the old holes went with the old one.
fn clear(mut effects: ResMut<Effects>) {
    effects.holes.clear();
    effects.tracers.clear();
    effects.impacts.clear();
    effects.bursts.clear();
    effects.blasts.clear();
}

/// Holes and bursts of particles where shots hit.
fn burst(
    mut commands: Commands,
    mut effects: ResMut<Effects>,
    mut meshes: ResMut<Assets<Mesh>>,
    assets: Option<Res<EffectAssets>>,
    (mut world, mut decals): (ResMut<CollisionWorld>, ResMut<Decals>),
    cubes: Res<Props>,
    camera: Query<&Transform, With<MainCamera>>,
) {
    let Some(assets) = assets else { return };
    let eye = camera.single().ok().map(|c| c.translation);
    let effects = &mut *effects;
    let surfaces = &mut (&mut *world, &mut decals.0);
    for impact in std::mem::take(&mut effects.impacts) {
        if impact.hole
            && let Some(hole) = hole(&mut commands, &assets, &mut meshes, &mut effects.rng, surfaces, &cubes, &impact)
        {
            effects.holes.push_back(hole);
        }
        spray(&mut commands, &assets, &mut effects.rng, &impact, eye);
    }
    for (kind, at, dir) in std::mem::take(&mut effects.bursts) {
        let dir = dir.try_normalize().unwrap_or_else(|| surfaces.0.pull.up(at));
        let bursts: &[(Bit, usize, f32)] = match kind {
            Burst::Trail => &[(Bit::Smoke, 1, 0.5), (Bit::Ember, 1, 0.4)],
            Burst::Zap => &[(Bit::Zap, 8, 1.0)],
            Burst::Dust => &[(Bit::Dust, 3, 0.9)],
            Burst::Exhaust => &[(Bit::Dust, 2, 0.3)],
            Burst::Fumes => &[(Bit::Fume, 2, 0.3)],
            Burst::Soot => &[(Bit::Soot, 1, 0.3)],
            Burst::Flames => &[(Bit::Flame, 3, 0.45), (Bit::Soot, 1, 0.3)],
            Burst::Splinters => &[(Bit::Splinter, 26, 1.1), (Bit::Dust, 8, 1.0)],
            Burst::Sparks => &[(Bit::Spark, 9, 0.9), (Bit::Dust, 2, 0.8)],
        };
        for &(bit, count, spread) in bursts {
            // (The smoke over a fire comes off its top, not over it.)
            let at = if kind == Burst::Flames && bit == Bit::Soot { at + dir * 0.8 } else { at };
            scatter(&mut commands, &assets, &mut effects.rng, bit, count, at, (dir, spread), 1.0);
        }
    }
    for (at, radius, splat) in std::mem::take(&mut effects.blasts) {
        let near = eye.map_or(1.0, |eye| (eye.distance(at) / 2.0).clamp(0.3, 1.0));
        // (Up and down as the world has them there.)
        let frame = surfaces.0.pull.frame(at);
        let up = frame.up();
        if splat {
            scatter(&mut commands, &assets, &mut effects.rng, Bit::Goo, 26, at, (up, 1.2), near);
            continue;
        }
        // The ball of fire and its light; what flies off; and a scorch on
        // the nearest thing (the floor, by choice).
        let look = (Mesh3d(assets.quad.clone()), MeshMaterial3d(assets.fire[0].clone()), Way::Face.tag());
        let fire = Fireball { age: 0.0, size: radius * 1.1 * near, frame: 0 };
        commands.spawn((MazeEntity, look, Transform::from_translation(at).with_scale(Vec3::splat(0.3)), fire, NotShadowCaster));
        let light = PointLight {
            color: Color::srgb(1.0, 0.72, 0.4),
            intensity: 0.0,
            range: radius * 5.0,
            shadow_maps_enabled: false,
            ..default()
        };
        commands.spawn((MazeEntity, light, Transform::from_translation(at + up * 0.3), Flash { age: 0.0, peak: 900_000.0 * radius }));
        for (bit, count, spread) in [(Bit::Spark, 16, 1.2), (Bit::Ember, 14, 1.1), (Bit::Smoke, 12, 1.0), (Bit::Dust, 8, 1.0)] {
            scatter(&mut commands, &assets, &mut effects.rng, bit, count, at, (up * 0.5, spread), near);
        }
        let ways = [Vec3::NEG_Y, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z, Vec3::Y].map(|way| frame.out(way));
        let reach = radius * 0.45;
        let nearest = ways
            .into_iter()
            .filter_map(|way| surfaces.0.raycast_static(at, at + way * reach).map(|(t, n)| (t, way, n)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((t, way, normal)) = nearest {
            let normal = if normal.dot(way) > 0.0 { -normal } else { normal };
            let size = radius * range(&mut effects.rng, 0.7, 0.9);
            let turn = Quat::from_rotation_z(range(&mut effects.rng, 0.0, TAU));
            let (centre, rotation) = (at + way * (reach * t), Quat::from_rotation_arc(Vec3::Z, normal) * turn);
            if let Some(mesh) = decal_mesh(surfaces, centre, rotation, size * 0.5, size * 0.4, 0.008) {
                let look = (Mesh3d(meshes.add(mesh)), MeshMaterial3d(assets.scorch.clone()));
                effects.holes.push_back(commands.spawn((MazeEntity, look, Transform::from_translation(centre), NotShadowCaster)).id());
            }
        }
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

/// A hole where `impact` hit a wall or a cube, turned a quarter at a time
/// (it's pixel art): laid over the wall where it hit, or flat on the cube
/// and stuck to it.
#[allow(clippy::too_many_arguments)]
fn hole(
    commands: &mut Commands,
    assets: &EffectAssets,
    meshes: &mut Assets<Mesh>,
    rng: &mut Rng,
    surfaces: &mut (&mut CollisionWorld, &mut CollisionWorld),
    cubes: &Props,
    impact: &Impact,
) -> Option<Entity> {
    let size = range(rng, 0.15, 0.21);
    let turn = Quat::from_rotation_z(rng.below(4) as f32 * FRAC_PI_2);
    let rotation = Quat::from_rotation_arc(Vec3::Z, impact.normal) * turn;
    let at = Transform { translation: impact.point + impact.normal * 0.004, rotation, scale: Vec3::new(size, size, 1.0) };
    let material = MeshMaterial3d(assets.holes[rng.below(assets.holes.len())].clone());
    let look = (Mesh3d(assets.quad.clone()), material.clone());
    match impact.struck {
        Struck::Wall => {
            let mesh = decal_mesh(surfaces, impact.point, rotation, size * 0.5, size * 0.5, 0.004)?;
            Some(commands.spawn((MazeEntity, Mesh3d(meshes.add(mesh)), material, Transform::from_translation(impact.point), NotShadowCaster)).id())
        }
        Struck::Prop(body) => {
            let (obb, cube) = (surfaces.0.boxes().get(body as usize)?, cubes.entity(body)?);
            Some(commands.spawn((look, props::local(obb, at), ChildOf(cube), NotShadowCaster)).id())
        }
        Struck::Creature(_) | Struck::Energy => None,
    }
}

/// A picture laid over the world like a sticker: square, `half` across
/// each way from `centre` along `rotation`'s x and y, projected along its z
/// (out of the surface) onto the world's triangles within `depth` of it
/// that face that way, cut off where they end; lifted `lift` off them.
/// The world's: what's solid of it, and what it draws over that
/// ([`Decals`]), each laid over (where one's over the other, the lower is
/// hidden under the upper as what it's laid on is). Its positions are from
/// `centre`. None if there's nothing under it.
pub fn decal_mesh(
    (world, decals): &mut (&mut CollisionWorld, &mut CollisionWorld),
    centre: Vec3,
    rotation: Quat,
    half: f32,
    depth: f32,
    lift: f32,
) -> Option<Mesh> {
    let (right, up, out) = (rotation * Vec3::X, rotation * Vec3::Y, rotation * Vec3::Z);
    let reach = (right.abs() + up.abs()) * half + out.abs() * depth;
    let (mut found, mut tris) = (Vec::new(), Vec::new());
    for surfaces in [&mut **world, &mut **decals] {
        surfaces.query(centre - reach, centre + reach, &mut found);
        tris.extend(found.iter().map(|&t| surfaces.tri(t)));
    }
    let (mut positions, mut uvs, mut indices) = (Vec::<[f32; 3]>::new(), Vec::<[f32; 2]>::new(), Vec::<u32>::new());
    for [a, b, c] in tris {
        // Only what faces it (a 2D maze's floor has a back to it, and walls
        // round a corner face elsewhere).
        let n = (b - a).cross(c - a).normalize_or_zero();
        if n.dot(out) < 0.25 {
            continue;
        }
        let local = |p: Vec3| {
            let d = p - centre;
            Vec3::new(d.dot(right), d.dot(up), d.dot(out))
        };
        let mut poly = vec![local(a), local(b), local(c)];
        for (axis, bound) in [(0, half), (1, half), (2, depth)] {
            for sign in [1.0, -1.0] {
                poly = clip(&poly, axis, sign, bound);
            }
        }
        if poly.len() < 3 {
            continue;
        }
        let first = positions.len() as u32;
        for p in &poly {
            positions.push((right * p.x + up * p.y + out * (p.z + lift)).to_array());
            uvs.push([0.5 + p.x / (2.0 * half), 0.5 - p.y / (2.0 * half)]);
        }
        for k in 1..poly.len() as u32 - 1 {
            indices.extend([first, first + k, first + k + 1]);
        }
    }
    if indices.is_empty() {
        return None;
    }
    let normals = vec![out.to_array(); positions.len()];
    Some(
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
            .with_inserted_indices(Indices::U32(indices)),
    )
}

/// The part of the polygon `poly` where `sign * p[axis] <= bound`.
fn clip(poly: &[Vec3], axis: usize, sign: f32, bound: f32) -> Vec<Vec3> {
    let inside = |p: Vec3| sign * p[axis] <= bound;
    let mut out = Vec::with_capacity(poly.len() + 1);
    for (k, &p) in poly.iter().enumerate() {
        let q = poly[(k + 1) % poly.len()];
        if inside(p) {
            out.push(p);
        }
        if inside(p) != inside(q) {
            let t = (bound - sign * p[axis]) / (sign * (q[axis] - p[axis]));
            out.push(p.lerp(q, t));
        }
    }
    out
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
            Bit::Ember => ((4.0, 13.0), (0.3, 0.8), (0.03, 0.06), 12.0, 1.5),
            Bit::Smoke => ((0.5, 3.0), (0.6, 1.3), (0.12, 0.28), -1.2, 2.5),
            Bit::Goo => ((2.0, 7.0), (0.3, 0.7), (0.04, 0.09), 14.0, 1.0),
            Bit::Fume => ((0.3, 1.2), (1.0, 2.0), (0.14, 0.28), -1.6, 2.0),
            Bit::Soot => ((0.4, 1.6), (1.2, 2.4), (0.2, 0.4), -2.0, 2.0),
            Bit::Flame => ((0.3, 1.2), (0.3, 0.6), (0.18, 0.32), -7.0, 3.0),
        }
    }
}

/// `count` particles of `bit` from `at`, flying off about `aim` (spread by
/// so much), `scale` times their size.
#[allow(clippy::too_many_arguments)]
fn scatter(
    commands: &mut Commands,
    assets: &EffectAssets,
    rng: &mut Rng,
    bit: Bit,
    count: usize,
    at: Vec3,
    (aim, spread): (Vec3, f32),
    scale: f32,
) {
    let (speed, life, size, gravity, drag) = bit.flight();
    for _ in 0..count {
        let dir = (aim + any_way(rng) * spread).normalize_or(Vec3::Y);
        let size = range(rng, size.0, size.1);
        let spin = any_way(rng) * 14.0;
        let vel = dir * range(rng, speed.0, speed.1);
        let life = range(rng, life.0, life.1);
        let streak = matches!(bit, Bit::Spark | Bit::Zap | Bit::Ember);
        let particle = Particle { vel, spin, age: 0.0, life, size, gravity, drag, streak };
        let tf = Transform::from_translation(at).with_rotation(Quat::from_scaled_axis(spin));
        let tf = tf.with_scale(Vec3::splat(size * scale));
        let look = (Mesh3d(assets.bit.clone()), MeshMaterial3d(assets.bits[bit as usize].clone()));
        commands.spawn((MazeEntity, look, tf, particle, NotShadowCaster));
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
        Struck::Prop(_) => [(Bit::Splinter, 7, glance, 0.8), (Bit::Spark, 2, glance, 0.5)],
        Struck::Creature(side) => {
            let bit = if side == Side::Ally { Bit::Drop } else { Bit::Splash };
            [(bit, 9, n, 0.9), (bit, 4, impact.dir, 0.5)]
        }
        Struck::Energy => [(Bit::Zap, 7, n, 1.0), (Bit::Zap, 3, -impact.dir, 0.8)],
    };
    for (bit, count, aim, spread) in bursts {
        scatter(commands, assets, rng, bit, count, at, (aim, spread), near);
    }
}

/// Particles fly, fall, tumble and shrink away (sparks stretch out along
/// their way); close to the eye, they look no bigger than from 1.5 m off.
/// Frozen while paused.
fn particles(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    world: Res<CollisionWorld>,
    camera: Query<&Transform, (With<MainCamera>, Without<Particle>)>,
    mut bits: Query<(Entity, &mut Particle, &mut Transform)>,
) {
    if !game.simulating() {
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
        tf.translation = drift(p, tf.translation, &world.pull, dt);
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

/// A particle at `at` going on for `dt`: falling (or rising) as `field`
/// pulls there, slowed by the air. Where it gets to.
fn drift(p: &mut Particle, at: Vec3, field: &Field, dt: f32) -> Vec3 {
    if p.gravity != 0.0 {
        p.vel += pulled(field, at, p.gravity) * dt;
    }
    p.vel *= (-p.drag * dt).exp();
    at + p.vel * dt
}

/// Pieces of what was torn apart fly, bounce off what they hit, tumble,
/// settle, and shrink away at the end; flat ones face the view. Frozen while
/// paused. Too many, and the oldest go.
fn debris(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    mut world: ResMut<CollisionWorld>,
    camera: Query<&Transform, (With<MainCamera>, Without<Debris>)>,
    mut pieces: Query<(Entity, &mut Debris, &mut Transform)>,
) {
    let most = settings.gibs as usize;
    let facing = camera.single().map_or(Quat::IDENTITY, |c| c.rotation);
    let dt = if game.simulating() { time.delta_secs().min(0.05) } else { 0.0 };
    // Boards and panels down (lying, or still sliding to a stop, as they'll
    // lie): those that come down across them lie on top of them.
    let as_down = |e: Entity, d: &Debris, tf: &Transform, up: Vec3| {
        let rot = if d.resting { tf.rotation } else { d.laid(tf.rotation, up) };
        d.lying_at(tf.translation, rot, up).map(|l| Lying { id: Some(e), ..l })
    };
    let mut lying: Vec<Lying> =
        pieces.iter().filter(|(_, d, _)| d.resting || d.down).filter_map(|(e, d, tf)| as_down(e, d, tf, world.pull.up(tf.translation))).collect();
    let count = pieces.iter().len();
    if count > most {
        let mut ages: Vec<(f32, Entity)> = pieces.iter().map(|(e, d, _)| (d.age, e)).collect();
        ages.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, e) in &ages[..count - most] {
            commands.entity(*e).try_despawn();
        }
    }
    for (entity, mut d, mut tf) in &mut pieces {
        let d = &mut *d;
        d.age += dt;
        if d.age >= d.life {
            commands.entity(entity).try_despawn();
            continue;
        }
        let rested = d.resting;
        if !rested && d.thin.is_some() {
            // (Not on itself.)
            lying.retain(|l| l.id != Some(entity));
        }
        tumble(d, &mut tf, &mut world, &lying, dt);
        if !rested
            && (d.resting || d.down)
            && let Some(mut piece) = as_down(entity, d, &tf, world.pull.up(tf.translation))
        {
            if d.resting {
                let (lift, on, left) = piece.onto(&lying);
                tf.translation += lift;
                (d.stacked, d.on, d.life) = (lift, d.on.or(on), d.life.min(d.age + left.max(0.5)));
                (piece.at, piece.on) = (piece.at + lift, d.on);
            }
            lying.push(piece);
        }
        if let Some(turned) = d.flat {
            tf.rotation = facing * Quat::from_rotation_z(turned);
        }
        // Shrinking away at the end.
        let left = ((d.life - d.age) / 0.5).clamp(0.0, 1.0);
        tf.scale = Vec3::splat(left.max(1e-3));
    }
}

/// A piece moving on for `dt`: falling (towards whatever's nearest, as the
/// world pulls where it is), bouncing off what it runs into (losing most of
/// its speed into it, some along it), tumbling (turning, if flat), until it
/// comes to rest on a floor (what faces up there). A board coming down on
/// boards `lying` there meets the top of them as it would the floor, and
/// comes to rest on them.
fn tumble(d: &mut Debris, tf: &mut Transform, world: &mut CollisionWorld, lying: &[Lying], dt: f32) {
    // (What it lay on moved, or gone: off again, from where it lay on that.)
    if let Some((body, pos, rot)) = d.on.filter(|_| d.resting && dt > 0.0) {
        let still = world.boxes().get(body as usize).is_some_and(|b| b.pos.distance_squared(pos) < 1e-6 && b.rot.dot(rot).abs() > 1.0 - 1e-6);
        if !still {
            (d.resting, d.on) = (false, None);
            tf.translation -= std::mem::take(&mut d.stacked);
        }
    }
    if d.resting || dt <= 0.0 {
        return;
    }
    let from = tf.translation;
    // (As [`pulled`] has it, and the way up here, at once.)
    let pull = world.pull.at(from);
    let up = pull.up;
    d.vel += up * (-GRAVITY * pull.strength) * dt;
    let step = d.vel * dt;
    let reach = step.length() + d.radius;
    let way = step.try_normalize().unwrap_or(-up);
    // The boards under it that it would be in after this step, lying as it
    // will, and wasn't before (over them, coming down): how far in the one
    // it would be deepest in, and what that one's on.
    let fall = -step.dot(up);
    let pile = d.lying_at(from + step, d.laid(tf.rotation, up), up).filter(|_| fall > 0.0 && !lying.is_empty()).and_then(|l| {
        let met = lying.iter().map(|o| (l.sunk(o), o)).filter(|(sunk, _)| *sunk > 0.0 && *sunk <= fall + 0.01);
        met.max_by(|a, b| a.0.total_cmp(&b.0)).map(|(sunk, o)| (sunk, o.on))
    });
    // What it meets: where that leaves it, the way the surface faces, and
    // the box it is, or is on.
    let met = match pile {
        Some((sunk, on)) => Some((from + step + up * sunk, up, on)),
        None => {
            // (A board sliding along a floor goes mostly along it: the
            // floor's looked for under where it gets to as well, or it
            // would sink into it as it went.)
            let ahead = world.ray(from, from + way * reach).map(|hit| (from + way * (hit.t * reach), hit));
            let under = || world.ray(from + step, from + step - up * d.radius).map(|hit| (from + step - up * (hit.t * d.radius), hit));
            let found = if d.down { ahead.or_else(under) } else { ahead };
            found.map(|(at, hit)| {
                let n = if hit.normal.dot(way) > 0.0 { -hit.normal } else { hit.normal };
                let on = hit.body.and_then(|body| world.boxes().get(body as usize).map(|b| (body, b.pos, b.rot)));
                (at + n * (d.radius + 0.002), n, on)
            })
        }
    };
    match met {
        Some((at, n, on)) => {
            // Out to touching it, and bounce.
            tf.translation = at;
            let into = d.vel.dot(n);
            let along = d.vel - n * into;
            // (A board slaps down on a floor and slides: it doesn't bounce
            // back up through those coming down after it.)
            d.down = n.dot(up) > 0.6 && d.thin.is_some();
            d.vel = along * SCRAPE - n * into.min(0.0) * if d.down { 0.0 } else { BOUNCE };
            d.spin *= 0.6;
            if d.vel.length() < SETTLE && n.dot(up) > 0.6 {
                (d.resting, d.vel, d.on) = (true, Vec3::ZERO, on);
                // (Lying on what it came to rest on, tilted a little its
                // own way, its lowest corner on it: on other boards, as
                // far over them as that takes already.)
                if let Some((axis, half)) = d.thin {
                    let rot = d.laid(tf.rotation, n);
                    if pile.is_none() {
                        let (k, i, j) = Debris::axes(axis);
                        let stands = [k, i, j].into_iter().map(|a| (rot * Vec3::AXES[a]).dot(n).abs() * half[a]).sum::<f32>();
                        tf.translation += n * (stands - d.radius).max(0.0);
                    }
                    tf.rotation = rot;
                    return;
                }
            }
        }
        None => (tf.translation, d.down) = (from + step, false),
    }
    if let Some(turned) = &mut d.flat {
        *turned += d.spin.z * dt;
    } else {
        tf.rotation = Quat::from_scaled_axis(d.spin * dt) * tf.rotation;
    }
}

/// A piece of something torn apart: at `at`, turned by `rot`, looking like
/// `look` placed `offset` from its middle. (None, if as many have been made
/// this frame as are kept: see [`Gibs`].) Whether it was made.
pub fn tear_off(
    commands: &mut Commands,
    gibs: &mut Gibs,
    look: (Mesh3d, MeshMaterial3d<StandardMaterial>),
    offset: Transform,
    (at, rot): (Vec3, Quat),
    debris: Debris,
) -> bool {
    tear_off_parts(commands, gibs, (Some(look), None::<()>), offset, (at, rot), debris)
}

/// [`tear_off`], looking like both of `looks` that there are (each placed
/// `offset` from its middle): an outside and an inside, say, of different
/// materials.
pub fn tear_off_parts<A: Bundle, B: Bundle>(
    commands: &mut Commands,
    gibs: &mut Gibs,
    looks: (Option<A>, Option<B>),
    offset: Transform,
    (at, rot): (Vec3, Quat),
    debris: Debris,
) -> bool {
    if gibs.made >= gibs.most {
        return false;
    }
    gibs.made += 1;
    let placed = Transform::from_translation(at).with_rotation(rot);
    let root = commands.spawn((MazeEntity, placed, Visibility::default(), debris)).id();
    if let Some(look) = looks.0 {
        commands.spawn((look, offset, ChildOf(root)));
    }
    if let Some(look) = looks.1 {
        commands.spawn((look, offset, ChildOf(root)));
    }
    true
}

/// Balls of fire swell through their pictures, facing the camera, and go;
/// their flashes of light die away quicker.
#[allow(clippy::type_complexity)]
fn fireballs(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameState>,
    assets: Option<Res<EffectAssets>>,
    camera: Query<&Transform, (With<MainCamera>, Without<Fireball>)>,
    mut fires: Query<(Entity, &mut Fireball, &mut Transform, &mut MeshMaterial3d<FacingLook>)>,
    mut flashes: Query<(Entity, &mut Flash, &mut PointLight)>,
) {
    let Some(assets) = assets else { return };
    let dt = if game.simulating() { time.delta_secs().min(0.05) } else { 0.0 };
    let facing = camera.single().map_or(Quat::IDENTITY, |c| c.rotation);
    for (entity, mut fire, mut tf, mut material) in &mut fires {
        fire.age += dt;
        let k = fire.age / FIRE_TIME;
        if k >= 1.0 {
            commands.entity(entity).try_despawn();
            continue;
        }
        let frame = ((k * assets.fire.len() as f32) as usize).min(assets.fire.len() - 1);
        if frame != fire.frame {
            fire.frame = frame;
            material.0 = assets.fire[frame].clone();
        }
        tf.rotation = facing;
        tf.scale = Vec3::splat(fire.size * (0.45 + 0.55 * (k * 2.5).min(1.0)));
    }
    for (entity, mut flash, mut light) in &mut flashes {
        flash.age += dt;
        let k = flash.age / FLASH_TIME;
        if k >= 1.0 {
            commands.entity(entity).try_despawn();
            continue;
        }
        light.intensity = flash.peak * (1.0 - k).powi(2);
    }
}

/// Lines along gunshots, fading away; the railgun's beam, a line with a
/// spiral round it that widens as it goes.
fn tracers(mut gizmos: Gizmos<EffectGizmos>, time: Res<Time>, game: Res<GameState>, mut effects: ResMut<Effects>) {
    // Always something to draw, unseen, so these lines are ready to show
    // from the first shot (else the first misses its first frames).
    gizmos.line(Vec3::ZERO, Vec3::splat(1e-3), Color::NONE);
    let dt = if game.playing() { time.delta_secs() } else { 0.0 };
    effects.tracers.retain_mut(|t| {
        t.age += dt;
        t.age < if t.beam { BEAM_TIME } else { TRACER_TIME }
    });
    for t in &effects.tracers {
        // (Piece by piece, through the warps it went through.)
        let pieces = std::iter::once((t.from, t.to)).chain(t.more.iter().copied());
        if !t.beam {
            let fade = (1.0 - t.age / TRACER_TIME).powf(1.5);
            for (from, to) in pieces {
                gizmos.line(from, to, Color::srgba(1.0, 0.92, 0.66, 0.9 * fade));
            }
            continue;
        }
        let fade = (1.0 - t.age / BEAM_TIME).powf(1.3);
        let mut before = 0.0;
        for (from, to) in pieces {
            gizmos.line(from, to, Color::srgba(0.85, 0.97, 1.0, fade));
            // Round it, a turn every 0.6 m, for the first 60 m.
            let along = (to - from).normalize_or(Vec3::NEG_Z);
            let (side, up) = (along.any_orthonormal_vector(), along.cross(along.any_orthonormal_vector()));
            let length = from.distance(to).min(60.0 - before);
            let radius = 0.05 + 0.12 * t.age / BEAM_TIME;
            let at = |d: f32| {
                let a = (before + d) / 0.6 * std::f32::consts::TAU;
                from + along * d + (side * a.cos() + up * a.sin()) * radius
            };
            let color = Color::srgba(0.35, 0.8, 1.0, 0.8 * fade);
            let pieces = (length / 0.1) as usize;
            for k in 0..pieces {
                gizmos.line(at(k as f32 * 0.1), at((k + 1) as f32 * 0.1), color);
            }
            before += from.distance(to);
        }
    }
}

/// A world of one smooth ball of `radius` about the origin, as the game
/// makes it (its ground, and its pull), and with `shell` the inside of a
/// hollow ball of that radius round it too: for what falls and flies to be
/// tried on.
#[cfg(test)]
pub fn ball_world(radius: f32, shell: Option<f32>) -> CollisionWorld {
    use crate::procedural::{Kind, PlanetoidSettings, ProcSettings, Shell};
    let (shell, shell_radius) = shell.map_or((Shell::None, 0.0), |r| (Shell::Sphere, r));
    let planetoids = PlanetoidSettings { count: 1, variety: 0.0, shapes: 0.0, bumps: 0.0, trees: 0.0, size: radius, bridges: false, shell, shell_radius, shell_bumps: 0.0, ..default() };
    let w = crate::procedural::generate(&ProcSettings { kind: Kind::Planetoids, planetoids, ..default() }, 1).expect("made");
    let mut world = CollisionWorld::new(w.collision.clone(), w.cell);
    world.pull = w.pull.clone();
    world
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn positions(mesh: &Mesh) -> Vec<Vec3> {
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|p| Vec3::from_array(*p)).collect(),
            _ => Vec::new(),
        }
    }

    #[test]
    fn torn_pieces_bounce_off_the_floor_and_come_to_rest_on_it() {
        // A floor at y = 0 (two triangles, facing up), and a wall at x = 3.
        let tris = vec![
            [Vec3::new(-20.0, 0.0, -20.0), Vec3::new(-20.0, 0.0, 20.0), Vec3::new(20.0, 0.0, 20.0)],
            [Vec3::new(-20.0, 0.0, -20.0), Vec3::new(20.0, 0.0, 20.0), Vec3::new(20.0, 0.0, -20.0)],
            [Vec3::new(3.0, 0.0, -20.0), Vec3::new(3.0, 5.0, -20.0), Vec3::new(3.0, 5.0, 20.0)],
            [Vec3::new(3.0, 0.0, -20.0), Vec3::new(3.0, 5.0, 20.0), Vec3::new(3.0, 0.0, 20.0)],
        ];
        let mut world = CollisionWorld::new(tris, 2.0);
        // Flung hard at the wall and down: it stops at both, and settles on
        // the floor (as far off it as it's thick), on this side of the wall.
        let mut d = Debris::new(Vec3::new(20.0, -15.0, 0.0), Vec3::ONE * 9.0, 0.1, 10.0, false);
        let mut tf = Transform::from_xyz(0.0, 1.5, 0.0);
        let mut bounced = false;
        for _ in 0..400 {
            tumble(&mut d, &mut tf, &mut world, &[], 1.0 / 60.0);
            bounced |= d.vel.y > 0.5;
            assert!(tf.translation.y > 0.05 && tf.translation.x < 2.95, "through it, at {}", tf.translation);
        }
        assert!(bounced && d.resting && (tf.translation.y - 0.1).abs() < 0.02, "{} resting {}", tf.translation, d.resting);
    }

    #[test]
    fn a_piece_lying_on_a_box_is_off_again_once_the_box_moves_or_goes() {
        use crate::collision::Obb;
        let p = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let floor = vec![[p(-20.0, -20.0), p(-20.0, 20.0), p(20.0, 20.0)], [p(-20.0, -20.0), p(20.0, 20.0), p(20.0, -20.0)]];
        // A box 1 m high on the floor: one piece dropped on it, one beside.
        let mut world = CollisionWorld::new(floor, 2.0);
        world.boxes_mut().push(Obb { pos: Vec3::new(0.0, 0.5, 0.0), rot: Quat::IDENTITY, half: Vec3::splat(0.5), vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 10.0, form: default() });
        let mut on = (Debris::new(Vec3::ZERO, Vec3::ONE, 0.1, 10.0, false), Transform::from_xyz(0.1, 2.0, 0.0));
        let mut beside = (Debris::new(Vec3::ZERO, Vec3::ONE, 0.1, 10.0, false), Transform::from_xyz(3.0, 2.0, 0.0));
        let run = |world: &mut CollisionWorld, pieces: [&mut (Debris, Transform); 2]| {
            for (d, tf) in pieces {
                for _ in 0..200 {
                    tumble(d, tf, world, &[], 1.0 / 60.0);
                }
            }
        };
        run(&mut world, [&mut on, &mut beside]);
        assert!(on.0.resting && (on.1.translation.y - 1.1).abs() < 0.02 && beside.0.resting, "{} {}", on.1.translation, beside.1.translation);
        // The box slid out from under it: down to the floor it falls. The
        // one on the floor lies as it lay.
        let lay = beside.1;
        world.boxes_mut()[0].pos.x = 5.0;
        run(&mut world, [&mut on, &mut beside]);
        assert!(on.0.resting && (on.1.translation.y - 0.1).abs() < 0.02, "left at {}", on.1.translation);
        assert_eq!(beside.1, lay);
        // Back on a box, and the box gone altogether: the same.
        world.boxes_mut()[0].pos.x = 0.0;
        (on.0.resting, on.1.translation.y) = (false, 2.0);
        run(&mut world, [&mut on, &mut beside]);
        assert!((on.1.translation.y - 1.1).abs() < 0.02);
        world.boxes_mut().clear();
        run(&mut world, [&mut on, &mut beside]);
        assert!(on.0.resting && (on.1.translation.y - 0.1).abs() < 0.02, "left at {}", on.1.translation);
    }

    #[test]
    fn boards_that_come_down_across_each_other_lie_one_on_the_other() {
        use bevy::ecs::system::RunSystemOnce;
        let p = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let floor = vec![[p(-20.0, -20.0), p(-20.0, 20.0), p(20.0, 20.0)], [p(-20.0, -20.0), p(20.0, 20.0), p(20.0, -20.0)]];
        let mut w = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        w.insert_resource(time);
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(CollisionWorld::new(floor, 2.0));
        // Four boards (1 m by 0.6 m, 4 cm thick) dropped from different
        // heights, turned and tumbling different ways, three of them over
        // the same spot, the fourth well away.
        let half = Vec3::new(0.5, 0.02, 0.3);
        let boards: Vec<Entity> = [(0.0, 1.0), (0.3, 1.6), (-0.2, 2.2), (6.0, 1.0)]
            .into_iter()
            .enumerate()
            .map(|(k, (x, y))| {
                let debris = Debris::new(Vec3::new(0.5, 0.0, 0.3) * k as f32, Vec3::new(0.3, 1.0, 0.2) * k as f32, 0.02, 20.0 - k as f32, false).thin(Vec3::Y, half);
                w.spawn((debris, Transform::from_xyz(x, y, 0.1 * k as f32).with_rotation(Quat::from_rotation_y(0.7 * k as f32)))).id()
            })
            .collect();
        let lying = |w: &World| -> Vec<Lying> { boards
                .iter()
                .map(|e| {
                    let tf = w.get::<Transform>(*e).unwrap();
                    w.get::<Debris>(*e).unwrap().lying_at(tf.translation, tf.rotation, Vec3::Y).unwrap()
                })
                .collect() };
        let mut lowest = [f32::MAX; 4];
        for _ in 0..200 {
            w.run_system_once(debris).unwrap();
            for (low, l) in lowest.iter_mut().zip(lying(&w)) {
                *low = low.min(l.at.y);
            }
        }
        let lying = lying(&w);
        assert!(boards.iter().all(|e| w.get::<Debris>(*e).unwrap().resting));
        // Each of the three on the one before: its every corner over that
        // one's top, and not far over it; the fourth on the floor, as the
        // first is, their lowest corners on it.
        let corners = |l: &Lying| [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].map(|(a, b)| l.at + l.across[0] * a + l.across[1] * b - l.n * l.thick);
        for k in [1, 2] {
            let (under, over) = (&lying[k - 1], &lying[k]);
            let gaps = corners(over).map(|c| (c - under.at).dot(under.n) - under.thick);
            assert!(gaps.iter().all(|g| *g > 0.0 && *g < 0.05), "{k} on {}: {gaps:?}", k - 1);
        }
        for k in [0, 3] {
            let low = corners(&lying[k]).map(|c| c.y).into_iter().fold(f32::MAX, f32::min);
            assert!((0.0..0.004).contains(&low), "{k}: its lowest corner {low} off the floor");
        }
        // None of them ever lower than it came to lie (but as its tilt
        // lifts its middle, lying down): those that came down on the
        // others met the top of them, and never went down through them to
        // the floor to be put back up.
        for k in 0..4 {
            assert!(lowest[k] > lying[k].at.y - 0.01, "{k}: down to {} on its way to {}", lowest[k], lying[k].at.y);
        }
        // Nearly flat, none of them quite, and no two the same way.
        assert!(lying.iter().all(|l| l.n.y > 0.999 && l.n.y < 0.99999), "{lying:?}");
        for a in 0..4 {
            for b in a + 1..4 {
                assert!(lying[a].n.dot(lying[b].n) < 0.999_999, "{a} and {b} lie the same way");
            }
        }
        // What lies on another goes no later than it.
        let life = |k: usize| w.get::<Debris>(boards[k]).unwrap().life;
        assert!(life(1) <= life(0) && life(2) <= life(1) && life(3) == 17.0, "{:?}", [life(0), life(1), life(2), life(3)]);
    }

    #[test]
    fn torn_pieces_fall_to_whatever_is_nearest_and_rest_on_it() {
        // Beside a little planetoid, under it, and up in the shell round
        // it: each falls to the nearest ground and lies there, as far off it
        // as it's thick, near where it started round (not off down -y).
        let mut world = ball_world(10.0, Some(40.0));
        for (start, ground) in [(Vec3::new(12.5, 0.0, 0.0), 10.0), (Vec3::new(0.5, -12.0, 0.3), 10.0), (Vec3::new(0.0, 33.0, 2.0), 40.0)] {
            let mut d = Debris::new(Vec3::new(0.0, 0.0, 1.5), Vec3::ONE * 9.0, 0.1, 10.0, false);
            let mut tf = Transform::from_translation(start);
            for _ in 0..400 {
                tumble(&mut d, &mut tf, &mut world, &[], 1.0 / 60.0);
            }
            let at = tf.translation;
            let off = if ground > 20.0 { ground - at.length() } else { at.length() - ground };
            assert!(d.resting && (off - 0.1).abs() < 0.03, "from {start}: at {at} ({off} m off the ground), resting {}", d.resting);
            assert!(at.normalize().dot(start.normalize()) > 0.95, "from {start}: rolled round to {at}");
        }
    }

    #[test]
    fn sparks_fall_and_smoke_rises_as_the_world_pulls_where_they_are() {
        let spark = |gravity: f32| Particle { vel: Vec3::ZERO, spin: Vec3::ZERO, age: 0.0, life: 1.0, size: 0.1, gravity, drag: 1.0, streak: false };
        // Under a planetoid: sparks fall up onto it, smoke rises down off it.
        let ball = Field::new(vec![crate::procedural::pull::Mass::ball(Vec3::ZERO, 10.0)]);
        let under = Vec3::new(0.0, -11.0, 0.0);
        let (mut falls, mut rises) = (spark(14.0), spark(-1.2));
        let (mut a, mut b) = (under, under);
        for _ in 0..20 {
            a = drift(&mut falls, a, &ball, 1.0 / 60.0);
            b = drift(&mut rises, b, &ball, 1.0 / 60.0);
        }
        assert!(a.y > under.y + 0.05 && b.y < under.y - 0.005 && a.x.abs() + a.z.abs() < 1e-5, "{a} {b}");
        // In a level world, as they always did, to the last bit.
        let level = Field::default();
        for gravity in [14.0, -1.2, 0.0] {
            let (mut p, mut at) = (Particle { vel: Vec3::new(1.5, 2.0, -0.7), ..spark(gravity) }, Vec3::new(3.0, 1.0, 2.0));
            let (mut vel, mut was) = (p.vel, at);
            for _ in 0..30 {
                at = drift(&mut p, at, &level, 1.0 / 60.0);
                vel.y -= gravity * (1.0 / 60.0);
                vel *= (-p.drag * (1.0 / 60.0)).exp();
                was += vel * (1.0 / 60.0);
                assert_eq!((at, p.vel), (was, vel));
            }
        }
    }

    /// What [`burst`] needs, with `world` to blast in.
    fn blasting(world: CollisionWorld) -> World {
        let mut w = World::new();
        w.insert_resource(Effects::default());
        w.insert_resource(Assets::<Mesh>::default());
        let h = Handle::<StandardMaterial>::default;
        let (holes, fire) = (vec![h()], vec![Handle::<FacingLook>::default(); FIRE_FRAMES]);
        w.insert_resource(EffectAssets { quad: default(), holes, bit: default(), bits: std::array::from_fn(|_| h()), fire, scorch: h() });
        w.insert_resource(world);
        w.insert_resource(Decals::default());
        w.insert_resource(Props::default());
        w
    }

    #[test]
    fn a_blast_scorches_the_ground_under_it_and_throws_up_off_it_on_any_side_of_a_planetoid() {
        use bevy::ecs::system::RunSystemOnce;
        // Under a planetoid and over a level floor: the scorch on the
        // ground nearest (up, or down), the flash over the blast and what
        // flies off thrown up off the ground, as up is there.
        let floor = |y: f32| {
            let p = |x: f32, z: f32| Vec3::new(x, y, z);
            vec![[p(-9.0, -9.0), p(-9.0, 9.0), p(9.0, 9.0)], [p(-9.0, -9.0), p(9.0, 9.0), p(9.0, -9.0)]]
        };
        for (world, at, up, ground) in [
            (ball_world(10.0, None), Vec3::new(0.0, -10.8, 0.0), Vec3::NEG_Y, Vec3::new(0.0, -10.0, 0.0)),
            (CollisionWorld::new(floor(0.0), 2.0), Vec3::new(1.0, 0.8, 2.0), Vec3::Y, Vec3::new(1.0, 0.0, 2.0)),
        ] {
            let mut w = blasting(world);
            w.resource_mut::<Effects>().blast(at, 4.5, false);
            w.run_system_once(burst).unwrap();
            let scorches: Vec<Vec3> = w.query_filtered::<&Transform, (With<Mesh3d>, Without<Fireball>, Without<Particle>)>().iter(&w).map(|t| t.translation).collect();
            assert!(scorches.len() == 1 && scorches[0].distance(ground) < 0.05, "blast at {at}: scorches at {scorches:?}");
            let flash = w.query::<(&Flash, &Transform)>().single(&w).unwrap().1.translation;
            assert!(flash.distance(at + up * 0.3) < 1e-4, "blast at {at}: flash at {flash}");
            let thrown: Vec3 = w.query::<&Particle>().iter(&w).map(|p| p.vel.normalize()).sum();
            assert!(thrown.normalize().dot(up) > 0.25, "blast at {at}: thrown {thrown}");
        }
    }

    #[test]
    fn a_burst_makes_no_more_than_its_share_of_the_pieces_kept() {
        // (As many kept as by default: a quarter of them at once at most.)
        assert_eq!(crate::PlayerSettings::default().gibs, 400);
        let mut gibs = Gibs::default();
        assert_eq!((gibs.budget(33), gibs.budget(500), gibs.budget(0)), (33, 100, 0));
        // No more made in a frame than are kept, whoever's making them; the
        // next frame, as many again.
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        w.insert_resource(Gibs::new(30));
        let made = w
            .run_system_once(|mut commands: Commands, mut gibs: ResMut<Gibs>| {
                let piece = |commands: &mut Commands, gibs: &mut Gibs| {
                    let look = (Mesh3d(Handle::default()), MeshMaterial3d(Handle::default()));
                    tear_off(commands, gibs, look, Transform::IDENTITY, (Vec3::ZERO, Quat::IDENTITY), Debris::new(Vec3::ZERO, Vec3::ZERO, 0.1, 5.0, false))
                };
                (0..50).filter(|_| piece(&mut commands, &mut gibs)).count()
            })
            .unwrap();
        assert_eq!((made, w.query::<&Debris>().iter(&w).count()), (30, 30));
        assert_eq!(w.resource::<Gibs>().budget(5), 0);
        w.resource_mut::<Gibs>().renew(30);
        assert_eq!(w.resource::<Gibs>().budget(5), 5);
        // None kept, none made.
        gibs.renew(0);
        assert_eq!((gibs.budget(10), gibs.left()), (0, 0));
    }

    #[test]
    fn decals_stop_at_edges_and_follow_the_ground() {
        // A wall's face at z = 0 (facing +z), 2 m wide from x = -2 to 0, 3 m
        // high, and its end at x = 0 facing +x.
        let tris = vec![
            [Vec3::new(-2.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 3.0, 0.0)],
            [Vec3::new(-2.0, 0.0, 0.0), Vec3::new(0.0, 3.0, 0.0), Vec3::new(-2.0, 3.0, 0.0)],
            [Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -0.3), Vec3::new(0.0, 3.0, -0.3)],
            [Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 3.0, -0.3), Vec3::new(0.0, 3.0, 0.0)],
        ];
        let (mut world, mut none) = (CollisionWorld::new(tris, 1.0), Decals::default().0);
        let world = &mut (&mut world, &mut none);
        // A hole right on the corner: only the half on the face, none of it
        // in the air beyond, nor bent round onto the end.
        let at = Vec3::new(-0.02, 1.5, 0.0);
        let mesh = decal_mesh(world, at, Quat::IDENTITY, 0.1, 0.1, 0.004).expect("on the wall");
        let pts = positions(&mesh);
        assert!(pts.iter().all(|p| p.x + at.x <= 1e-4 && (p.z - 0.004).abs() < 1e-4), "{pts:?}");
        assert!(pts.iter().any(|p| (p.x + at.x + 0.12).abs() < 1e-4), "{pts:?}");
        // In the air: nothing.
        assert!(decal_mesh(world, Vec3::new(5.0, 1.5, 0.0), Quat::IDENTITY, 0.1, 0.1, 0.004).is_none());

        // Ground with a crease: flat for x < 0, rising 0.5 m in 1 m beyond.
        let tris = vec![
            [Vec3::new(-2.0, 0.0, -2.0), Vec3::new(-2.0, 0.0, 2.0), Vec3::new(0.0, 0.0, 2.0)],
            [Vec3::new(-2.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 2.0), Vec3::new(0.0, 0.0, -2.0)],
            [Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 2.0), Vec3::new(2.0, 1.0, 2.0)],
            [Vec3::new(0.0, 0.0, -2.0), Vec3::new(2.0, 1.0, 2.0), Vec3::new(2.0, 1.0, -2.0)],
        ];
        let (mut world, mut none) = (CollisionWorld::new(tris, 1.0), Decals::default().0);
        let flat = Quat::from_rotation_arc(Vec3::Z, Vec3::Y);
        let mesh = decal_mesh(&mut (&mut world, &mut none), Vec3::ZERO, flat, 0.8, 0.6, 0.0).expect("on the ground");
        // Every corner of it lies on the ground, on both sides of the crease.
        for p in positions(&mesh) {
            let ground = (p.x * 0.5).max(0.0);
            assert!((p.y - ground).abs() < 1e-4, "{p} off the ground at {ground}");
        }
        assert!(positions(&mesh).iter().any(|p| p.x > 0.7 && p.y > 0.35));
    }

    #[test]
    fn decals_are_laid_over_what_is_drawn_over_the_ground_too() {
        // Ground at y = 0, a road drawn 3 cm over it for x < 0, a line
        // drawn over that 4.5 cm up for -0.05 < x < 0.05.
        let flat = |x0: f32, x1: f32, y: f32| {
            let p = |x: f32, z: f32| Vec3::new(x, y, z);
            [[p(x0, -2.0), p(x0, 2.0), p(x1, 2.0)], [p(x0, -2.0), p(x1, 2.0), p(x1, -2.0)]]
        };
        let mut world = CollisionWorld::new(flat(-2.0, 2.0, 0.0).to_vec(), 1.0);
        let mut drawn = CollisionWorld::new([flat(-2.0, 0.0, 0.03), flat(-0.05, 0.05, 0.045)].concat(), 1.0);
        // A hole where the road ends: on the ground for x > 0, on the road
        // for x < 0 (and on the ground under it, hidden), and on the line.
        let up = Quat::from_rotation_arc(Vec3::Z, Vec3::Y);
        let mesh = decal_mesh(&mut (&mut world, &mut drawn), Vec3::ZERO, up, 0.1, 0.1, 0.004).expect("on the ground");
        let pts = positions(&mesh);
        let over = |y: f32, x0: f32, x1: f32| pts.iter().filter(|p| (p.y - y).abs() < 1e-4).all(|p| p.x > x0 - 1e-4 && p.x < x1 + 1e-4);
        let on = |y: f32| pts.iter().any(|p| (p.y - y).abs() < 1e-4);
        assert!(on(0.004) && on(0.034) && on(0.049), "{pts:?}");
        assert!(over(0.004, -0.1, 0.1) && over(0.034, -0.1, 0.0) && over(0.049, -0.05, 0.05), "{pts:?}");
        assert!(pts.iter().all(|p| [0.004, 0.034, 0.049].iter().any(|y| (p.y - y).abs() < 1e-4)), "{pts:?}");
    }
}
