//! The picture on a warp: looking at an open end, what's seen in it is what's
//! beyond its twin, live, as through a hole into the place the twin is at,
//! and right for where the eye is (move, and the view through it shifts as
//! through a window), so that going through is seamless.
//!
//! Each end the main camera sees gets, while it's among the nearest and
//! biggest on the screen (at most [`ViewSettings::views`] of them), a camera
//! of its own ([`Peek`]): where the main camera would be seen from beyond
//! the twin (its place and turn taken through the warp, [`beyond`]), with
//! the main camera's projection but for its near plane, which is the twin's
//! ([`clip_plane`]): nothing between it and the twin's opening is drawn (the
//! wall the twin is flat on, the room behind that). It draws into a picture
//! [`ViewSettings::detail`] times the main view's size, and the end's
//! [`Picture`] (a quad as big as the end, seen by the main camera alone)
//! shows that picture where the quad is on the screen ([`PictureLook`]):
//! just the part of the far view that's behind the opening, unlit, unfogged
//! and not tone mapped again (it has all that in it already). Ends with no
//! picture this frame show their flat look ([`crate::warps::Flat`]), closed
//! ones always; the cameras not wanted aren't drawn.
//!
//! As the eye comes right up to an end, the quad would be cut by the main
//! camera's near plane and, for a frame, what's behind it seen instead: so
//! it's blown up about the eye ([`blown`]) to be beyond the near plane,
//! just as big on the screen, and drawn as deep as the end really is. What
//! hangs in front of the eye (the weapon in hand) then reaches through the
//! end before the eye does: it's hung from the far camera too ([`hang`]),
//! so the part of it that's through is seen coming out of the twin.
//!
//! Who sees what, by render layers: the world (0) all; the pictures and
//! what hangs in front of the main eye ([`FIRST_LAYER`]) the main camera
//! alone; the flat look under a live picture ([`AWAY_LAYER`]) every camera
//! but the main one; the player's body ([`BODY_LAYER`]) the others, and the
//! main camera when it's to be seen from it; the sky round the main eye
//! ([`SKY_LAYER`]) the main camera and the harness's onlookers, each camera
//! looking through a warp having the sky round its own eye (its own layer),
//! so the sun and the stars are where they are outside. See [`layers`].
//! In a picture other warps' ends show their flat look: one warp deep.
//!
//! What's left as the main view has it: the light carried with the eye
//! (it's where the eye is), the pool of lamps' lights round it
//! ([`crate::lamps`]), things that turn to face the main camera (sprites,
//! sparks). The sun's shadows in a picture are worked out for its camera
//! (cascades of its own: a pass over what casts them, each).

use std::collections::HashMap;

use bevy::camera::primitives::{Aabb, Frustum};
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{CameraProjection, CameraUpdateSystems, RenderTarget, SubCameraView};
use bevy::image::ImageSampler;
use bevy::light::{NotShadowCaster, ShadowFilteringMethod};
use bevy::math::{Affine3A, Vec3A};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError, TextureFormat};
use bevy::shader::ShaderRef;
use bevy::transform::TransformSystems;

use crate::MainCamera;
use crate::collision::CollisionWorld;
use crate::models::{Avatar, BODY_LAYER, FIRST_LAYER, Onlookers};
use crate::procedural::warp::{Gate, Map};
use crate::warps::{Surface, Warp, entity_of};

/// The flat look under a live picture: seen by every camera but the main
/// one (those looking through warps, the harness's onlookers).
pub const AWAY_LAYER: usize = 4;
/// The sky round the main eye: seen by the main camera and the harness's
/// onlookers, not by those looking through warps (theirs is their own).
pub const SKY_LAYER: usize = 5;
/// The sky round the eye of the camera looking through a warp in slot `k`
/// is on this layer plus `k`.
const PEEK_LAYER: usize = 16;

/// The most cameras looking through warps there may be.
pub const MOST: usize = 8;

/// How far beyond the twin's plane (m) a picture starts: what's flush with
/// the twin (the wall it's flat on, a floor under it) isn't in it.
const CLIP: f32 = 0.003;
/// How much nearer than the end its picture's drawn (m), so what it's flat
/// on stays behind it.
const PULL: f32 = 0.004;
/// An end that looks smaller than this (about the share of the view in
/// steradians of a hundred pixels) isn't worth a picture.
const SMALLEST: f32 = 1e-4;
/// How many frames the pictures' look is drawn somewhere out of sight before
/// any picture's shown (it's readied for drawing meanwhile: shown at once,
/// the first frames would be missed).
const WARM: u32 = 20;

/// How the pictures on the warps are made.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct ViewSettings {
    /// How many ends may show a live picture at once (the nearest and
    /// biggest on the screen first); none at 0.
    pub views: usize,
    /// How big each picture is, for the main view's size: 0.25 to 1 (each
    /// is another pass over the world, and the bigger the dearer).
    pub detail: f32,
}

impl Default for ViewSettings {
    fn default() -> Self {
        ViewSettings { views: 4, detail: 0.5 }
    }
}

impl ViewSettings {
    /// The least and the most detail.
    pub const DETAIL: (f32, f32) = (0.25, 1.0);

    /// As it says, within the limits.
    pub fn limited(self) -> ViewSettings {
        let detail = if self.detail.is_finite() { self.detail.clamp(Self::DETAIL.0, Self::DETAIL.1) } else { 0.5 };
        ViewSettings { views: self.views.min(MOST), detail }
    }
}

/// What an end's picture is drawn with (`assets/shaders/warp_view.wesl`):
/// `picture` taken where each point is on the screen; `how` is how much the
/// quad's blown up about the eye ([`blown`]) and how much nearer than the end
/// it's drawn (m).
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct PictureLook {
    #[uniform(0)]
    pub how: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub picture: Handle<Image>,
}

impl Material for PictureLook {
    fn fragment_shader() -> ShaderRef {
        "shaders/warp_view.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    // (Seen from either face.)
    fn specialize(_: &MaterialPipeline, descriptor: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// A camera looking through a warp: the one in slot `slot` ([`Slots`]).
#[derive(Component)]
pub struct Peek {
    pub slot: usize,
}

/// An end's picture: a child of the end, its surface's quad, seen by the
/// main camera alone, shown while the end has a camera looking through it.
#[derive(Component)]
pub struct Picture;

/// Which of an end's children is its [`Picture`].
#[derive(Component)]
struct Pictured(Entity);

/// The pictures' look, drawn out of sight so it's ready when it's wanted.
#[derive(Component)]
struct Warm;

/// A copy of something in the sky, round the eye of the camera in a slot.
#[derive(Component)]
struct SkyCopy;

/// A copy of what hangs in front of the main eye (the weapon in hand, the
/// arm), hung as it is from a camera looking through an end the eye's right
/// up against: what's reached through the end is seen coming out of the
/// other (the rest of it's on this side of the twin's plane, not drawn).
#[derive(Component)]
struct HungCopy;

/// How near the eye (m) an end must be for what hangs in front of the eye to
/// reach through it.
const REACH: f32 = 1.5;

/// The cameras looking through warps, by slot, and what's needed to show
/// what they see.
#[derive(Resource, Default)]
pub struct Slots {
    slots: Vec<Slot>,
    /// The look of a picture with nothing to show (the one drawn out of
    /// sight to have it ready), and for how many frames it's been drawn.
    idle: Option<Handle<PictureLook>>,
    warm: u32,
}

struct Slot {
    camera: Entity,
    image: Handle<Image>,
    look: Handle<PictureLook>,
    size: UVec2,
    /// The end it's looking through (last frame, then this one).
    end: Option<Entity>,
    /// The sky's copies round its eye, each with what it's a copy of; and
    /// what hangs in front of the main eye, hung from it, by what it's a
    /// copy of (shown while it's reaching through), each frame's own.
    sky: Vec<(Entity, Entity)>,
    hung: HashMap<Entity, Entity>,
    reaching: bool,
    /// How much its end's picture's blown up, as its look has it.
    scale: f32,
}

/// What's to be shown this frame: each end with a live picture, and where
/// the main eye is.
#[derive(Resource, Default)]
struct Plan {
    live: Vec<Live>,
    eye: Vec3,
    size: UVec2,
}

/// An end with a live picture: its camera's slot, where that camera is and
/// its near plane; how much the end's picture's blown up, and where the eye
/// is in the end's own axes.
#[derive(Clone, Copy, Debug)]
struct Live {
    end: Entity,
    slot: usize,
    far: Transform,
    clip: Vec4,
    scale: f32,
    eye: Vec3,
}

/// The cameras looking through warps this frame (as the last frame left
/// them): where each eye is and what it sees, for whatever's drawn only
/// where it's seen (buildings in detail, creatures posed).
#[derive(Resource, Default)]
pub struct Eyes(pub Vec<Eye>);

#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub at: Vec3,
    pub frustum: Frustum,
}

pub struct WarpViewPlugin;

impl Plugin for WarpViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<PictureLook>::default())
            .init_resource::<ViewSettings>()
            .init_resource::<Slots>()
            .init_resource::<Plan>()
            .init_resource::<Eyes>()
            .add_systems(PostUpdate, (layers, plan, aim, show, sky, hang).chain().before(TransformSystems::Propagate).before(CameraUpdateSystems));
    }
}

/// Where a camera seeing out of the far end is, for one at `eye` on this
/// side of the end gone into (`map` going into it): `eye` taken through.
pub fn beyond(map: &Map, eye: &Transform) -> Transform {
    Transform { translation: map.point(eye.translation), rotation: map.rot(eye.rotation), scale: eye.scale }
}

/// The near plane of a camera at `far` seeing out of `exit`, from behind it
/// (`behind`: the main eye's in front of the end gone into, so this one's
/// behind the end it comes out of) or in front, in the camera's own view's
/// terms (as [`PerspectiveProjection::near_clip_plane`] has it): the exit's
/// plane, [`CLIP`] on beyond it, facing on away from the camera. Nothing
/// nearer is drawn.
pub fn clip_plane(far: &Transform, exit: &Gate, behind: bool) -> Vec4 {
    let way = if behind { exit.normal() } else { -exit.normal() };
    let distance = (-exit.front(far.translation) * if behind { 1.0 } else { -1.0 }).max(0.0) + CLIP;
    let normal = (far.rotation.inverse() * way).normalize();
    // (Square on, the projection would take it for its usual near plane and
    // leave that be: a hair off square, it's taken.)
    let normal = if normal.x == 0.0 && normal.y == 0.0 { Vec3::new(1e-6, 0.0, normal.z) } else { normal };
    normal.extend(-distance)
}

/// How many times an end's picture is blown up about the eye (1, or more)
/// for it to be no nearer the eye than `least` (m), the eye being `off` from
/// the end's plane: just as big on the screen, but never cut by the main
/// camera's near plane.
pub fn blown(off: f32, least: f32) -> f32 {
    let off = off.abs();
    if off >= least { 1.0 } else { least / off.max(least * 1e-3) }
}

/// How near (m) a plane may come to the eye before what's on it, in view,
/// may be cut by the near plane of `p`: the near plane's distance out to its
/// corners, with a little to spare.
fn least(p: &PerspectiveProjection) -> f32 {
    let t = (p.fov * 0.5).tan();
    p.near * (1.0 + t * t * (1.0 + p.aspect_ratio * p.aspect_ratio)).sqrt() * 1.2
}

/// How big end `g` looks from `eye`: its share of all round, near enough
/// (its area as it faces the eye, over the distance squared); the most there
/// is if the eye's right up against it, in front of its opening.
fn weight(g: &Gate, eye: Vec3) -> f32 {
    let l = g.local(eye);
    if l.z.abs() < 1.0 && l.x.abs() <= g.half.x + 0.1 && l.y.abs() <= g.half.y + 0.1 {
        return f32::MAX;
    }
    let d = eye - g.pos;
    let dist = d.length().max(0.3);
    4.0 * g.half.x * g.half.y * (l.z.abs() / dist) / (dist * dist)
}

/// Whether the main eye at `eye` sees end `i` (`g`): it's in `frustum`, the
/// eye's off its plane, and the way to its middle or to one of its corners
/// (a little in from them) meets it first and nothing but glass on the way.
fn in_sight(world: &mut CollisionWorld, eye: Vec3, i: u32, g: &Gate, frustum: &Frustum) -> bool {
    let bounds = Aabb { center: Vec3A::ZERO, half_extents: Vec3A::new(g.half.x, g.half.y, 0.01) };
    if !frustum.intersects_obb(&bounds, &Affine3A::from_rotation_translation(g.rot, g.pos), true, false) {
        return false;
    }
    let off = g.front(eye);
    if off == 0.0 {
        return false;
    }
    // (A centimetre past it, so the way's sure to cross it.)
    let past = g.normal() * -off.signum() * 0.01;
    [(0.0, 0.0), (-0.9, -0.9), (0.9, -0.9), (0.9, 0.9), (-0.9, 0.9)].into_iter().any(|(x, y)| {
        let p = g.out(Vec3::new(x * g.half.x, y * g.half.y, 0.0)) + past;
        world.warps.meet(eye, p).is_some_and(|(j, _)| j == i) && world.clear_past_glass(eye, p)
    })
}

/// Which end each of the cameras looks through: `wanted` (heaviest first,
/// no more than there may be cameras) each keeping the camera it had (`had`,
/// by slot), the rest given the free ones, lowest first; slot by slot, as
/// many as are needed.
fn assign(wanted: &[Entity], had: &[Option<Entity>]) -> Vec<Option<Entity>> {
    let mut slots: Vec<Option<Entity>> = had.iter().map(|h| h.filter(|e| wanted.contains(e))).collect();
    for e in wanted {
        if slots.contains(&Some(*e)) {
            continue;
        }
        match slots.iter().position(Option::is_none) {
            Some(k) => slots[k] = Some(*e),
            None => slots.push(Some(*e)),
        }
    }
    slots
}

/// A picture `size` big to draw a far view into.
fn canvas(images: &mut Assets<Image>, size: UVec2) -> Handle<Image> {
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.sampler = ImageSampler::linear();
    images.add(image)
}

/// How big the pictures are for a main view `size` big.
fn picture_size(size: UVec2, detail: f32) -> UVec2 {
    (size.as_vec2() * detail).round().as_uvec2().max(UVec2::splat(16))
}

/// While there are cameras on the world besides the main one (the
/// harness's onlookers, the cameras looking through warps), and from then
/// on: the player's body on its own layer ([`BODY_LAYER`]: seen by them, and
/// by the main camera only when it's to be seen from it), what's hung in
/// front of the main camera's eye on another ([`FIRST_LAYER`]: seen by it
/// alone, as the pictures are), the sky round the main eye on a third
/// ([`SKY_LAYER`]: for the main camera and the onlookers; those looking
/// through warps have their own); the lights on the body's layer too, so it
/// casts its shadow as it would with no others: when the main view sees it
/// (third person), not when it doesn't (in first person there's no body to
/// cast one).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn layers(
    mut commands: Commands,
    onlookers: Res<Onlookers>,
    mut begun: Local<bool>,
    (fresh, unlayered): (Query<Entity, (Added<Mesh3d>, Without<RenderLayers>)>, Query<Entity, (With<Mesh3d>, Without<RenderLayers>)>),
    parents: Query<&ChildOf>,
    bodies: Query<(), With<Avatar>>,
    mut main: Query<(Entity, Option<&mut RenderLayers>), (With<MainCamera>, Without<Mesh3d>)>,
    lights: Query<Entity, (Or<(With<DirectionalLight>, With<PointLight>, With<SpotLight>)>, Without<RenderLayers>)>,
    parts: Query<(Entity, &RenderLayers, Has<NotShadowCaster>), With<Mesh3d>>,
    sky: Query<(Entity, &crate::sky::Body), Without<RenderLayers>>,
) {
    if !*begun && !onlookers.any && !onlookers.warps {
        return;
    }
    let first = !std::mem::replace(&mut *begun, true);
    for e in &lights {
        commands.entity(e).insert(RenderLayers::from_layers(&[0, BODY_LAYER]));
    }
    let body = RenderLayers::layer(BODY_LAYER);
    for (e, l, shadowless) in &parts {
        if *l == body && shadowless == onlookers.main_sees {
            if onlookers.main_sees {
                commands.entity(e).remove::<NotShadowCaster>();
            } else {
                commands.entity(e).insert(NotShadowCaster);
            }
        }
    }
    // (Begun once things are about, all that's there; then what's new.)
    let new: Vec<Entity> = if first { unlayered.iter().collect() } else { fresh.iter().collect() };
    for e in new {
        let mut up = parents.iter_ancestors(e);
        if let Some(top) = up.find(|a| bodies.contains(*a) || main.contains(*a)) {
            commands.entity(e).insert(RenderLayers::layer(if bodies.contains(top) { BODY_LAYER } else { FIRST_LAYER }));
        }
    }
    // (The clouds are where they are for every camera.)
    for (e, b) in &sky {
        if *b != crate::sky::Body::Clouds {
            commands.entity(e).insert(RenderLayers::layer(SKY_LAYER));
        }
    }
    let wanted = match onlookers.main_sees {
        true => RenderLayers::from_layers(&[0, FIRST_LAYER, BODY_LAYER, SKY_LAYER]),
        false => RenderLayers::from_layers(&[0, FIRST_LAYER, SKY_LAYER]),
    };
    for (e, l) in &mut main {
        match l {
            Some(mut l) if *l != wanted => *l = wanted.clone(),
            Some(_) => {}
            None => {
                commands.entity(e).insert(wanted.clone());
            }
        }
    }
}

/// Which ends get live pictures this frame, and from where: those the main
/// camera sees, nearest and biggest on the screen first, as many as the
/// settings let; each given a camera (the one it had, if it had one), made
/// if there aren't enough, the pictures as big as the settings say for the
/// main view's size. With no warps, nothing (and no cameras wanted).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn plan(
    mut commands: Commands,
    settings: Res<ViewSettings>,
    mut world: ResMut<CollisionWorld>,
    mut onlookers: ResMut<Onlookers>,
    (mut slots, mut plan): (ResMut<Slots>, ResMut<Plan>),
    (mut images, mut looks, mut meshes): (ResMut<Assets<Image>>, ResMut<Assets<PictureLook>>, ResMut<Assets<Mesh>>),
    main: Query<(Entity, &Transform, &Projection, &Camera, Option<&RenderLayers>), With<MainCamera>>,
    sky: Query<(Entity, &crate::sky::Body, &Mesh3d, &MeshMaterial3d<StandardMaterial>), Without<SkyCopy>>,
) {
    let settings = settings.limited();
    plan.live.clear();
    let wanted = !world.warps.is_empty() && settings.views > 0;
    if onlookers.warps != wanted {
        onlookers.warps = wanted;
    }
    // Fewer cameras wanted than there are: the rest taken away.
    while slots.slots.len() > settings.views {
        let Some(slot) = slots.slots.pop() else { break };
        commands.entity(slot.camera).despawn();
        for copy in slot.sky.into_iter().map(|c| c.0).chain(slot.hung.into_values()) {
            commands.entity(copy).try_despawn();
        }
        images.remove(&slot.image);
        looks.remove(&slot.look);
    }
    // (Which end each looked through last frame; none, unless it's seen.)
    let had: Vec<Option<Entity>> = slots.slots.iter().map(|s| s.end).collect();
    for slot in &mut slots.slots {
        slot.end = None;
    }
    if !wanted {
        return;
    }
    let Ok((camera, tf, Projection::Perspective(p), cam, seen)) = main.single() else { return };
    // The pictures' look made ready, drawn out of sight in front of the
    // main eye, before any's shown.
    if slots.idle.is_none() {
        let blank = canvas(&mut images, UVec2::splat(1));
        let idle = looks.add(PictureLook { how: Vec4::new(1.0, 0.0, 0.0, 0.0), picture: blank });
        let quad = meshes.add(Rectangle::from_size(Vec2::ONE));
        let out_of_sight = Transform::from_xyz(0.0, 0.0, -1.0).with_scale(Vec3::splat(1e-6));
        commands.spawn((Warm, Mesh3d(quad), MeshMaterial3d(idle.clone()), out_of_sight, RenderLayers::layer(FIRST_LAYER), NotShadowCaster, ChildOf(camera)));
        slots.idle = Some(idle);
    }
    slots.warm = slots.warm.saturating_add(1);
    let (Some(size), true) = (cam.physical_viewport_size(), seen.is_some_and(|l| l.intersects(&RenderLayers::layer(FIRST_LAYER)))) else { return };
    if slots.warm < WARM || size.x == 0 || size.y == 0 {
        return;
    }
    let eye = tf.translation;
    let frustum = p.compute_frustum(&GlobalTransform::from(*tf));
    // The ends seen, heaviest first.
    let mut seen: Vec<(Entity, u32, f32)> = Vec::new();
    for i in 0..world.warps.gates().len() as u32 {
        let Some(g) = world.warps.gate(i).copied() else { continue };
        let Some(end) = entity_of(&g) else { continue };
        if !world.warps.open(i) {
            continue;
        }
        let w = weight(&g, eye);
        if w >= SMALLEST && in_sight(&mut world, eye, i, &g, &frustum) {
            seen.push((end, i, w));
        }
    }
    seen.sort_by(|a, b| b.2.total_cmp(&a.2));
    seen.truncate(settings.views);
    let given = assign(&seen.iter().map(|s| s.0).collect::<Vec<_>>(), &had);
    let shape = picture_size(size, settings.detail);
    // Cameras made as more are wanted, each with a picture to draw into, the
    // look that shows it, and copies of the sky round its eye.
    while slots.slots.len() < given.len() {
        let k = slots.slots.len();
        let image = canvas(&mut images, shape);
        let look = looks.add(PictureLook { how: Vec4::new(1.0, PULL, 0.0, 0.0), picture: image.clone() });
        let own = RenderLayers::layer(PEEK_LAYER + k);
        let camera = commands
            .spawn((
                Peek { slot: k },
                Camera3d::default(),
                Camera { order: -1 - k as isize, is_active: false, ..default() },
                RenderTarget::Image(image.clone().into()),
                Projection::Perspective(p.clone()),
                DistanceFog::default(),
                RenderLayers::from_layers(&[0, BODY_LAYER, AWAY_LAYER, PEEK_LAYER + k]),
                Transform::default(),
            ))
            .id();
        let copies = sky
            .iter()
            .filter(|(_, b, ..)| **b != crate::sky::Body::Clouds)
            .map(|(of, _, mesh, material)| (commands.spawn((SkyCopy, mesh.clone(), material.clone(), Transform::default(), Visibility::Hidden, own.clone(), NotShadowCaster)).id(), of))
            .collect();
        slots.slots.push(Slot { camera, image, look, size: shape, end: None, sky: copies, hung: HashMap::new(), reaching: false, scale: 1.0 });
    }
    // (The main view's size changed, or the detail: pictures as big as
    // they're now to be.)
    for slot in &mut slots.slots {
        if slot.size != shape {
            images.remove(&slot.image);
            slot.image = canvas(&mut images, shape);
            slot.size = shape;
            if let Some(mut look) = looks.get_mut(&slot.look) {
                look.picture = slot.image.clone();
            }
        }
    }
    let near = least(p);
    for (k, end) in given.into_iter().enumerate() {
        slots.slots[k].end = end;
        let Some(&(end, i, _)) = end.and_then(|e| seen.iter().find(|s| s.0 == e)) else { continue };
        let (Some(g), Some(exit)) = (world.warps.gate(i).copied(), world.warps.gate(world.warps.gates()[i as usize].twin).copied()) else { continue };
        let far = beyond(&world.warps.map(i), tf);
        let local = g.local(eye);
        let clip = clip_plane(&far, &exit, local.z > 0.0);
        plan.live.push(Live { end, slot: k, far, clip, scale: blown(local.z, near), eye: local });
    }
    (plan.eye, plan.size) = (eye, size);
}

/// The cameras looking through warps put where the plan has them, with the
/// main camera's projection but for their near planes, seeing the fog and
/// the shadows as it does; the rest not drawn. And where their eyes are,
/// for the rest of the game ([`Eyes`]).
#[allow(clippy::type_complexity)]
fn aim(
    mut commands: Commands,
    plan: Res<Plan>,
    slots: Res<Slots>,
    mut eyes: ResMut<Eyes>,
    main: Query<(&Projection, Option<&DistanceFog>, Option<&ShadowFilteringMethod>), (With<MainCamera>, Without<Peek>)>,
    mut cams: Query<(Entity, &Peek, &mut Camera, &mut Transform, &mut Projection, &mut DistanceFog, Option<&ShadowFilteringMethod>, &mut RenderTarget), Without<MainCamera>>,
) {
    if cams.is_empty() {
        if !eyes.0.is_empty() {
            eyes.0.clear();
        }
        return;
    }
    let Ok((Projection::Perspective(p), fog, filter)) = main.single() else { return };
    let mut seen = Vec::with_capacity(plan.live.len());
    for (e, peek, mut camera, mut tf, mut projection, mut own_fog, own_filter, mut target) in &mut cams {
        let Some(live) = plan.live.iter().find(|l| l.slot == peek.slot) else {
            if camera.is_active {
                camera.is_active = false;
            }
            continue;
        };
        let Some(slot) = slots.slots.get(peek.slot) else { continue };
        camera.is_active = true;
        // (Drawn as the main view would be, the picture a part of it: the
        // same frustum to the last bit, however the picture's size rounds.)
        let whole = SubCameraView { full_size: plan.size, offset: Vec2::ZERO, size: plan.size };
        if camera.sub_camera_view != Some(whole) {
            camera.sub_camera_view = Some(whole);
        }
        *tf = live.far;
        let far = PerspectiveProjection { near_clip_plane: live.clip, ..p.clone() };
        seen.push(Eye { at: live.far.translation, frustum: far.compute_frustum(&GlobalTransform::from(live.far)) });
        *projection = Projection::Perspective(far);
        if let Some(fog) = fog {
            *own_fog = fog.clone();
        }
        if let Some(filter) = filter
            && own_filter != Some(filter)
        {
            commands.entity(e).insert(*filter);
        }
        if !matches!(&*target, RenderTarget::Image(i) if i.handle == slot.image) {
            *target = RenderTarget::Image(slot.image.clone().into());
        }
    }
    eyes.0 = seen;
}

/// Each end's picture shown while it's live (made the first time it is): its
/// surface's quad, blown up about the eye as near as it is, showing what its
/// camera sees; the surface's flat look then seen by the other cameras only.
/// Otherwise the flat look, the picture hidden.
#[allow(clippy::type_complexity)]
fn show(
    mut commands: Commands,
    plan: Res<Plan>,
    mut slots: ResMut<Slots>,
    mut looks: ResMut<Assets<PictureLook>>,
    ends: Query<(Entity, &Children, Option<&Pictured>), With<Warp>>,
    surfaces: Query<(&Mesh3d, Has<RenderLayers>), (With<Surface>, Without<Picture>)>,
    mut pictures: Query<(&mut Transform, &mut Visibility, &mut Mesh3d, &mut MeshMaterial3d<PictureLook>), With<Picture>>,
) {
    for (end, children, pictured) in &ends {
        let Some((surface, (quad, layered))) = children.iter().find_map(|c| surfaces.get(c).ok().map(|s| (c, s))) else { continue };
        let live = plan.live.iter().find(|l| l.end == end);
        let Some(live) = live else {
            if layered {
                commands.entity(surface).remove::<RenderLayers>();
            }
            if let Some(Ok((_, mut vis, ..))) = pictured.map(|p| pictures.get_mut(p.0)) {
                vis.set_if_neq(Visibility::Hidden);
            }
            continue;
        };
        let Some(slot) = slots.slots.get_mut(live.slot) else { continue };
        if slot.scale != live.scale {
            slot.scale = live.scale;
            if let Some(mut look) = looks.get_mut(&slot.look) {
                look.how.x = live.scale;
            }
        }
        if !layered {
            commands.entity(surface).insert(RenderLayers::layer(AWAY_LAYER));
        }
        // (Blown up about the eye, in the end's own axes.)
        let placed = Transform { translation: live.eye * (1.0 - live.scale), rotation: Quat::IDENTITY, scale: Vec3::splat(live.scale) };
        match pictured.map(|p| pictures.get_mut(p.0)) {
            Some(Ok((mut tf, mut vis, mut mesh, mut look))) => {
                tf.set_if_neq(placed);
                vis.set_if_neq(Visibility::Inherited);
                if mesh.0 != quad.0 {
                    mesh.0 = quad.0.clone();
                }
                if look.0 != slot.look {
                    look.0 = slot.look.clone();
                }
            }
            _ => {
                let picture = commands.spawn((Picture, quad.clone(), MeshMaterial3d(slot.look.clone()), placed, Visibility::Inherited, RenderLayers::layer(FIRST_LAYER), NotShadowCaster, ChildOf(end))).id();
                commands.entity(end).insert(Pictured(picture));
            }
        }
    }
}

/// The sky round each live camera's eye, as it is round the main eye (the
/// sun, the moon and the stars as far off, the same way), so a picture's
/// sky is the sky outside it; for the rest, none.
#[allow(clippy::type_complexity)]
fn sky(plan: Res<Plan>, slots: Res<Slots>, originals: Query<(&Transform, &Visibility), (With<crate::sky::Body>, Without<SkyCopy>)>, mut copies: Query<(&mut Transform, &mut Visibility), (With<SkyCopy>, Without<crate::sky::Body>)>) {
    for (k, slot) in slots.slots.iter().enumerate() {
        let live = plan.live.iter().find(|l| l.slot == k);
        for &(copy, of) in &slot.sky {
            let Ok((mut tf, mut vis)) = copies.get_mut(copy) else { continue };
            match (live, originals.get(of)) {
                (Some(live), Ok((original, shown))) => {
                    *tf = Transform { translation: original.translation - plan.eye + live.far.translation, ..*original };
                    vis.set_if_neq(*shown);
                }
                _ => {
                    vis.set_if_neq(Visibility::Hidden);
                }
            }
        }
    }
}

/// What hangs in front of the main eye copied, as it hangs now (each part
/// as it's placed on what it hangs from, shown or not), from each camera
/// looking through an end the eye's within [`REACH`] of; from the rest,
/// hidden. (Lights left out: they're where the eye is.)
#[allow(clippy::type_complexity)]
fn hang(
    mut commands: Commands,
    plan: Res<Plan>,
    mut slots: ResMut<Slots>,
    main: Query<Entity, With<MainCamera>>,
    children: Query<&Children>,
    originals: Query<(&Transform, Option<&Visibility>, Option<&Mesh3d>, Option<&MeshMaterial3d<StandardMaterial>>), (Without<HungCopy>, Without<Warm>, Without<PointLight>, Without<SpotLight>)>,
    mut copies: Query<(&mut Transform, &mut Visibility, Option<&mut Mesh3d>, Option<&mut MeshMaterial3d<StandardMaterial>>), With<HungCopy>>,
) {
    let Ok(main) = main.single() else { return };
    for (k, slot) in slots.slots.iter_mut().enumerate() {
        let reaching = plan.live.iter().any(|l| l.slot == k && l.eye.z.abs() < REACH);
        if !reaching {
            if std::mem::take(&mut slot.reaching) {
                for &copy in slot.hung.values() {
                    if let Ok((_, mut vis, ..)) = copies.get_mut(copy) {
                        vis.set_if_neq(Visibility::Hidden);
                    }
                }
            }
            continue;
        }
        slot.reaching = true;
        let own = RenderLayers::layer(PEEK_LAYER + k);
        let mut kept = Vec::with_capacity(slot.hung.len());
        let mut stack: Vec<(Entity, Entity)> = children.get(main).map(|c| c.iter().map(|e| (e, slot.camera)).collect()).unwrap_or_default();
        while let Some((e, under)) = stack.pop() {
            let Ok((tf, vis, mesh, material)) = originals.get(e) else { continue };
            // (Drawn with a look of another kind: left out.)
            if mesh.is_some() && material.is_none() {
                continue;
            }
            let vis = vis.copied().unwrap_or_default();
            let copy = match slot.hung.get(&e).copied() {
                Some(copy) => {
                    if let Ok((mut ctf, mut cvis, cmesh, cmaterial)) = copies.get_mut(copy) {
                        ctf.set_if_neq(*tf);
                        cvis.set_if_neq(vis);
                        if let (Some(mut cmesh), Some(mesh)) = (cmesh, mesh)
                            && cmesh.0 != mesh.0
                        {
                            cmesh.0 = mesh.0.clone();
                        }
                        if let (Some(mut cmaterial), Some(material)) = (cmaterial, material)
                            && cmaterial.0 != material.0
                        {
                            cmaterial.0 = material.0.clone();
                        }
                    }
                    copy
                }
                None => {
                    let mut c = commands.spawn((HungCopy, *tf, vis, own.clone(), ChildOf(under)));
                    if let (Some(mesh), Some(material)) = (mesh, material) {
                        c.insert((mesh.clone(), material.clone(), NotShadowCaster));
                    }
                    let copy = c.id();
                    slot.hung.insert(e, copy);
                    copy
                }
            };
            kept.push(e);
            if let Ok(c) = children.get(e) {
                stack.extend(c.iter().map(|c| (c, copy)));
            }
        }
        // (What's no longer hung there: its copy gone too.)
        if kept.len() != slot.hung.len() {
            slot.hung.retain(|e, copy| {
                let keep = kept.contains(e);
                if !keep {
                    commands.entity(*copy).try_despawn();
                }
                keep
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::procedural::warp::{Warps, facing};
    use bevy::camera::RenderTargetInfo;
    use bevy::ecs::system::RunSystemOnce;

    const DOOR: Vec2 = Vec2::new(0.7, 1.1);

    /// Stood like a door at `at`, its front facing `front`.
    fn door(at: Vec3, front: Vec3) -> Gate {
        Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), DOOR)
    }

    /// Where `p` is in the view of a camera at `tf`, and whether it's on the
    /// side of `clip` that's drawn.
    fn kept(tf: &Transform, clip: Vec4, p: Vec3) -> bool {
        let v = tf.rotation.inverse() * (p - tf.translation);
        clip.dot(v.extend(1.0)) > 0.0
    }

    #[test]
    fn through_a_doorway_the_far_camera_is_the_eye_shifted_on() {
        // Two ends 10 m apart facing each other: walking north into the
        // back of the first, out of the back of the second 10 m on.
        let w = Warps::with_pairs(&[(door(Vec3::new(0.0, 1.1, 0.0), Vec3::NEG_Z), door(Vec3::new(0.0, 1.1, -10.0), Vec3::Z))]);
        let eye = Transform::from_xyz(0.4, 1.6, 3.0).looking_at(Vec3::new(-0.2, 1.0, -5.0), Vec3::Y);
        let far = beyond(&w.map(0), &eye);
        assert!(far.translation.distance(eye.translation - Vec3::Z * 10.0) < 1e-5, "{}", far.translation);
        assert!(far.rotation.angle_between(eye.rotation) < 1e-5);
    }

    #[test]
    fn through_a_floor_out_of_a_wall_the_far_camera_is_turned_to_match() {
        // Looking down into a hole in the floor: out of a wall, looking out
        // along the ground from it; what was ahead (north) is up.
        let floor = Gate::new(Vec3::ZERO, facing(Vec3::Y, Vec3::Y, Vec3::NEG_Z), DOOR);
        let w = Warps::with_pairs(&[(floor, door(Vec3::new(20.0, 1.5, 3.0), Vec3::X))]);
        let eye = Transform::from_xyz(0.1, 1.7, 0.2).looking_to(Vec3::NEG_Y, Vec3::NEG_Z);
        let far = beyond(&w.map(0), &eye);
        assert!(far.forward().distance(Vec3::X) < 1e-5 && far.up().distance(Vec3::Y) < 1e-5, "{} {}", far.forward(), far.up());
        // (1.7 m over the hole's middle: 1.7 m out of the wall's.)
        assert!((far.translation.x - (20.0 - 1.7)).abs() < 1e-4, "{}", far.translation);
    }

    #[test]
    fn the_near_plane_keeps_what_is_beyond_the_twin_and_cuts_what_is_this_side_of_it() {
        let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::NEG_Z), door(Vec3::new(30.0, 1.1, -10.0), Vec3::X));
        let w = Warps::with_pairs(&[(a, b)]);
        // From either face of the first: the camera's on the other side of
        // the second from what it sees.
        for (eye_at, behind) in [(Vec3::new(0.3, 1.5, -2.0), true), (Vec3::new(-0.2, 1.4, 4.0), false)] {
            assert_eq!(a.front(eye_at) > 0.0, behind);
            let eye = Transform::from_translation(eye_at).looking_at(a.pos, Vec3::Y);
            let far = beyond(&w.map(0), &eye);
            let clip = clip_plane(&far, &b, behind);
            let out = if behind { b.normal() } else { -b.normal() };
            assert!(b.front(far.translation) * out.dot(b.normal()) < 0.0, "the camera's this side");
            // Beyond the twin, kept, far off or a centimetre out; this side
            // of it, or flush with it (what it's flat on), cut.
            for (at, keep) in [(0.01, true), (5.0, true), (-0.01, false), (0.0, false), (-3.0, false)] {
                let p = b.out(Vec3::new(0.3, -0.4, 0.0)) + out * at;
                assert_eq!(kept(&far, clip, p), keep, "{behind} {at}");
            }
            // (Facing away from the camera, a unit normal, and as far as
            // the plane is.)
            assert!((clip.truncate().length() - 1.0).abs() < 1e-5 && clip.z < 0.0 && clip.w < 0.0);
        }
        // Looking square at it: still taken (not as the usual near plane).
        let far = Transform::from_xyz(30.0, 1.1, -10.0 + 2.0).looking_to(Vec3::NEG_Z, Vec3::Y);
        let square = door(Vec3::new(30.0, 1.1, -10.0), Vec3::Z);
        let clip = clip_plane(&far, &square, false);
        assert!(clip.x != 0.0 && (clip.w + 2.0 + CLIP).abs() < 1e-5, "{clip}");
    }

    #[test]
    fn a_picture_is_blown_up_about_the_eye_only_when_the_eye_is_near_and_looks_the_same() {
        let p = PerspectiveProjection { fov: 70f32.to_radians(), near: 0.03, aspect_ratio: 16.0 / 9.0, ..default() };
        let near = least(&p);
        assert!(near > 0.03 && near < 0.1, "{near}");
        assert_eq!(blown(0.5, near), 1.0);
        assert_eq!(blown(-near, near), 1.0);
        let s = blown(0.004, near);
        assert!((s * 0.004 - near).abs() < 1e-6);
        // A corner of the end seen from an eye 4 mm off it, blown up so: in
        // the same place on the screen, and no nearer than the near plane
        // anywhere in the view.
        let eye = Vec3::new(0.2, -0.3, 0.004);
        let corner = Vec3::new(0.7, 1.1, 0.0);
        let blown_corner = eye + (corner - eye) * s;
        assert!((blown_corner - eye).normalize().distance((corner - eye).normalize()) < 1e-5 && (eye.z - blown_corner.z - near).abs() < 1e-5);
        assert!(blown(0.0, near).is_finite() && blown(0.0, near) > 1.0);
    }

    #[test]
    fn the_biggest_ends_get_cameras_and_keep_the_ones_they_had() {
        let e = |k: u32| Entity::from_raw_u32(k + 1).unwrap();
        // None had: in order.
        assert_eq!(assign(&[e(3), e(1)], &[]), vec![Some(e(3)), Some(e(1))]);
        // Each keeps its own; a new one in the slot let go; fewer, the rest free.
        assert_eq!(assign(&[e(1), e(5), e(3)], &[Some(e(3)), Some(e(2)), Some(e(1))]), vec![Some(e(3)), Some(e(5)), Some(e(1))]);
        assert_eq!(assign(&[e(1)], &[Some(e(3)), Some(e(1))]), vec![None, Some(e(1))]);
        assert_eq!(assign(&[], &[Some(e(3))]), vec![None]);
        // Nearest and biggest first: one right up against an end outweighs
        // any; one square on outweighs one seen edge on, and one far off.
        let g = door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z);
        assert_eq!(weight(&g, Vec3::new(0.2, 1.3, 0.01)), f32::MAX);
        assert!(weight(&g, Vec3::new(0.0, 1.1, 4.0)) > weight(&g, Vec3::new(3.9, 1.1, 0.5)));
        assert!(weight(&g, Vec3::new(0.0, 1.1, 4.0)) > weight(&g, Vec3::new(0.0, 1.1, 40.0)) && weight(&g, Vec3::new(0.0, 1.1, 400.0)) < SMALLEST);
    }

    #[test]
    fn the_pictures_follow_the_main_view_in_size() {
        assert_eq!(picture_size(UVec2::new(1920, 1080), 0.5), UVec2::new(960, 540));
        assert_eq!(picture_size(UVec2::new(1920, 1080), 1.0), UVec2::new(1920, 1080));
        assert_eq!(picture_size(UVec2::new(40, 20), 0.25), UVec2::new(16, 16));
        assert_eq!(ViewSettings { views: 30, detail: 3.0 }.limited(), ViewSettings { views: MOST, detail: 1.0 });
        assert_eq!(ViewSettings { views: 2, detail: f32::NAN }.limited().detail, 0.5);
    }

    /// A world with what the pictures' systems need, a main camera at `eye`
    /// drawing a 1920×1080 view, and a pair of ends `apart` m apart facing
    /// each other across its view.
    fn yard(eye: Transform, views: usize) -> (World, [Entity; 2]) {
        let mut w = World::new();
        w.insert_resource(ViewSettings { views, ..default() });
        w.insert_resource(Onlookers::default());
        w.insert_resource(Assets::<Image>::default());
        w.insert_resource(Assets::<Mesh>::default());
        w.insert_resource(Assets::<PictureLook>::default());
        w.init_resource::<Slots>();
        w.init_resource::<Plan>();
        w.init_resource::<Eyes>();
        let mut camera = Camera::default();
        camera.computed.target_info = Some(RenderTargetInfo { physical_size: UVec2::new(1920, 1080), scale_factor: 1.0 });
        let projection = PerspectiveProjection { fov: 70f32.to_radians(), near: 0.03, aspect_ratio: 16.0 / 9.0, ..default() };
        w.spawn((MainCamera, camera, Projection::Perspective(projection), eye, DistanceFog::default()));
        let ends = ends(&mut w, &[(door(Vec3::new(0.0, 1.1, -5.0), Vec3::Z), door(Vec3::new(0.0, 1.1, -15.0), Vec3::NEG_Z))]);
        (w, [ends[0], ends[1]])
    }

    /// Pairs of ends as entities, with their surfaces, as the warps make
    /// them, and in the collision world (in place of what was there): the
    /// ends, a pair's two one after the other.
    fn ends(w: &mut World, pairs: &[(Gate, Gate)]) -> Vec<Entity> {
        let quad = w.resource_mut::<Assets<Mesh>>().add(Rectangle::from_size(DOOR * 2.0));
        let mut gates = Vec::new();
        for (k, g) in pairs.iter().flat_map(|(a, b)| [a, b]).enumerate() {
            let warp = Warp { twin: None, pair: default(), first: k % 2 == 0, body: rapier3d::prelude::RigidBodyHandle::invalid() };
            let end = w.spawn((warp, Transform::from_translation(g.pos).with_rotation(g.rot))).id();
            w.spawn((Surface, crate::warps::Flat, Mesh3d(quad.clone()), ChildOf(end)));
            gates.push(Gate { id: end.to_bits(), ..*g });
        }
        let pairs: Vec<(Gate, Gate)> = gates.chunks(2).map(|g| (g[0], g[1])).collect();
        let mut world = CollisionWorld::default();
        world.warps = Warps::with_pairs(&pairs);
        w.insert_resource(world);
        gates.iter().filter_map(entity_of).collect()
    }

    /// A frame of the pictures' systems (and the commands they leave).
    fn frame(w: &mut World) {
        w.run_system_once(layers).unwrap();
        w.run_system_once(plan).unwrap();
        w.run_system_once(aim).unwrap();
        w.run_system_once(show).unwrap();
        w.run_system_once(sky).unwrap();
        w.run_system_once(hang).unwrap();
    }

    fn cameras(w: &mut World) -> Vec<(bool, Transform)> {
        w.query_filtered::<(&Camera, &Transform), With<Peek>>().iter(w).map(|(c, t)| (c.is_active, *t)).collect()
    }

    #[test]
    fn an_end_in_view_gets_a_camera_seeing_through_it_and_its_picture_shows() {
        let eye = Transform::from_xyz(0.2, 1.6, 0.0).looking_at(Vec3::new(0.0, 1.1, -5.0), Vec3::Y);
        let (mut w, [a, b]) = yard(eye, 4);
        // (The pictures' look readied for some frames first: none yet.)
        for _ in 0..WARM - 1 {
            frame(&mut w);
            assert!(w.resource::<Plan>().live.is_empty() && cameras(&mut w).iter().all(|c| !c.0));
        }
        assert!(w.resource::<Onlookers>().warps);
        frame(&mut w);
        frame(&mut w);
        // The near end seen square on: a camera through it, where the eye
        // would be beyond the far end. The far one's behind the eye.
        let live = cameras(&mut w);
        assert_eq!(live.iter().filter(|c| c.0).count(), 1, "{live:?}");
        let map = w.resource::<CollisionWorld>().warps.map(0);
        let (_, at) = live.iter().find(|c| c.0).unwrap();
        assert!(at.translation.distance(map.point(eye.translation)) < 1e-5 && w.resource::<Eyes>().0.len() == 1);
        // Its picture shown, as big as the end, seen by the main camera
        // alone; its flat look by the others only.
        let pictured = w.get::<Pictured>(a).expect("a picture").0;
        assert_eq!(w.get::<Visibility>(pictured), Some(&Visibility::Inherited));
        assert_eq!(w.get::<RenderLayers>(pictured), Some(&RenderLayers::layer(FIRST_LAYER)));
        assert_eq!(w.get::<Transform>(pictured), Some(&Transform::IDENTITY));
        let surface = w.get::<Children>(a).unwrap().iter().find(|c| w.get::<Surface>(*c).is_some()).unwrap();
        assert_eq!(w.get::<RenderLayers>(surface), Some(&RenderLayers::layer(AWAY_LAYER)));
        assert!(w.get::<Pictured>(b).is_none());
        // The main camera sees the pictures, not the far cameras' skies.
        let main = w.query_filtered::<&RenderLayers, With<MainCamera>>().single(&w).unwrap().clone();
        assert!(main.intersects(&RenderLayers::layer(FIRST_LAYER)) && !main.intersects(&RenderLayers::layer(PEEK_LAYER)));
        // No pictures wanted: no camera drawn, the flat look back.
        w.resource_mut::<ViewSettings>().views = 0;
        frame(&mut w);
        frame(&mut w);
        assert!(cameras(&mut w).is_empty() && w.resource::<Plan>().live.is_empty() && w.resource::<Eyes>().0.is_empty());
        assert_eq!(w.get::<Visibility>(pictured), Some(&Visibility::Hidden));
        assert!(w.get::<RenderLayers>(surface).is_none());
    }

    #[test]
    fn ends_keep_their_cameras_as_they_come_and_go_and_change_places() {
        // Two ends side by side ahead, the eye nearer the left one; their
        // twins well behind it.
        let eye = Transform::from_xyz(-1.0, 1.6, 0.0).looking_to(Vec3::NEG_Z, Vec3::Y);
        let (mut w, _) = yard(eye, 2);
        let behind = |x: f32| door(Vec3::new(x, 1.1, 30.0), Vec3::Z);
        let e = ends(&mut w, &[(door(Vec3::new(-3.0, 1.1, -8.0), Vec3::Z), behind(-20.0)), (door(Vec3::new(3.0, 1.1, -8.0), Vec3::Z), behind(20.0))]);
        let (left, right) = (e[0], e[2]);
        for _ in 0..WARM + 1 {
            frame(&mut w);
        }
        let slot_of = |w: &World, end: Entity| w.resource::<Plan>().live.iter().find(|l| l.end == end).map(|l| l.slot);
        assert_eq!((slot_of(&w, left), slot_of(&w, right)), (Some(0), Some(1)));
        // Nearer the right one: now the heavier, still on its camera.
        w.query_filtered::<&mut Transform, With<MainCamera>>().single_mut(&mut w).unwrap().translation.x = 1.0;
        frame(&mut w);
        assert_eq!((slot_of(&w, left), slot_of(&w, right)), (Some(0), Some(1)));
        // One camera: the right one's, the left without.
        w.resource_mut::<ViewSettings>().views = 1;
        frame(&mut w);
        assert_eq!((slot_of(&w, left), slot_of(&w, right)), (None, Some(0)));
        assert_eq!(cameras(&mut w).len(), 1);
    }

    #[test]
    fn a_world_without_warps_is_left_as_it_was() {
        let eye = Transform::from_xyz(0.2, 1.6, 0.0).looking_at(Vec3::new(0.0, 1.1, -5.0), Vec3::Y);
        let (mut w, ends) = yard(eye, 4);
        for e in ends {
            w.despawn(e);
        }
        w.insert_resource(CollisionWorld::default());
        for _ in 0..WARM + 2 {
            frame(&mut w);
        }
        // No cameras, nothing drawn out of sight, the main camera's layers
        // untouched, nothing posed for anyone else.
        assert!(cameras(&mut w).is_empty() && w.query::<&Warm>().iter(&w).next().is_none());
        assert!(w.query_filtered::<&RenderLayers, With<MainCamera>>().iter(&w).next().is_none());
        assert!(!w.resource::<Onlookers>().warps && w.resource::<Eyes>().0.is_empty() && w.resource::<Plan>().live.is_empty());
    }

    #[test]
    fn ends_out_of_view_or_behind_a_wall_get_no_camera() {
        // Turned away from both: none.
        let away = Transform::from_xyz(0.2, 1.6, 0.0).looking_at(Vec3::new(0.0, 1.6, 5.0), Vec3::Y);
        let (mut w, _) = yard(away, 4);
        for _ in 0..WARM + 2 {
            frame(&mut w);
        }
        assert!(w.resource::<Plan>().live.is_empty() && cameras(&mut w).iter().all(|c| !c.0));
        // A wall between the eye and the near end: none.
        let eye = Transform::from_xyz(0.2, 1.6, 0.0).looking_at(Vec3::new(0.0, 1.1, -5.0), Vec3::Y);
        let (mut w, _) = yard(eye, 4);
        let at = |x: f32, y: f32| Vec3::new(x, y, -2.0);
        let (p, q, r, s) = (at(-5.0, -1.0), at(5.0, -1.0), at(5.0, 5.0), at(-5.0, 5.0));
        let warps = w.resource::<CollisionWorld>().warps.clone();
        let mut world = CollisionWorld::new(vec![[p, q, r], [p, r, s]], 2.0);
        world.warps = warps;
        w.insert_resource(world);
        for _ in 0..WARM + 2 {
            frame(&mut w);
        }
        assert!(w.resource::<Plan>().live.is_empty());
    }

    #[test]
    fn coming_right_up_to_an_end_its_picture_is_blown_up_and_stays_on_its_camera() {
        // 2 mm in front of the near end's middle, looking into it.
        let eye = Transform::from_xyz(0.1, 1.2, -5.0 + 0.002).looking_at(Vec3::new(0.1, 1.2, -9.0), Vec3::Y);
        let (mut w, [a, _]) = yard(eye, 1);
        for _ in 0..WARM + 1 {
            frame(&mut w);
        }
        let live = w.resource::<Plan>().live.clone();
        assert!(live.len() == 1 && live[0].scale > 10.0, "{live:?}");
        let pictured = w.get::<Pictured>(a).unwrap().0;
        let tf = *w.get::<Transform>(pictured).unwrap();
        assert!((tf.scale.x - live[0].scale).abs() < 1e-6 && tf.translation.z < 0.0);
        let look = w.get::<MeshMaterial3d<PictureLook>>(pictured).unwrap().0.clone();
        assert_eq!(w.resource::<Assets<PictureLook>>().get(&look).unwrap().how.x, live[0].scale);
    }

    #[test]
    fn what_hangs_in_front_of_the_eye_reaches_through_an_end_it_is_up_against() {
        // A gun hung 30 cm in front of the eye, 2 cm from the near end.
        let eye = Transform::from_xyz(0.1, 1.2, -5.0 + 0.02).looking_at(Vec3::new(0.1, 1.2, -9.0), Vec3::Y);
        let (mut w, _) = yard(eye, 1);
        let main = w.query_filtered::<Entity, With<MainCamera>>().single(&w).unwrap();
        let held = Transform::from_xyz(0.2, -0.2, -0.3);
        let root = w.spawn((held, Visibility::Inherited, ChildOf(main))).id();
        let part = w.spawn((Mesh3d(Handle::default()), MeshMaterial3d::<StandardMaterial>(Handle::default()), Transform::from_xyz(0.0, 0.0, -0.1), ChildOf(root))).id();
        w.spawn((PointLight::default(), ChildOf(main)));
        for _ in 0..WARM + 1 {
            frame(&mut w);
        }
        // Hung from the camera looking through it, as it hangs from the
        // eye, for it alone; the light left where it is.
        let camera = w.query_filtered::<Entity, With<Peek>>().single(&w).unwrap();
        let hung: Vec<Entity> = w.get::<Children>(camera).map(|c| c.iter().collect()).unwrap_or_default();
        assert_eq!(hung.len(), 1, "{hung:?}");
        assert!(w.get::<Transform>(hung[0]) == Some(&held) && w.get::<RenderLayers>(hung[0]) == Some(&RenderLayers::layer(PEEK_LAYER)));
        let copied = w.get::<Children>(hung[0]).unwrap()[0];
        assert!(w.get::<Mesh3d>(copied).is_some() && w.get::<NotShadowCaster>(copied).is_some() && w.get::<Transform>(copied) == w.get::<Transform>(part));
        // Further off: not reaching through, hidden.
        w.query_filtered::<&mut Transform, With<MainCamera>>().single_mut(&mut w).unwrap().translation.z = 2.0;
        frame(&mut w);
        assert_eq!(w.get::<Visibility>(hung[0]), Some(&Visibility::Hidden));
        // Put away: its copy goes with it.
        w.resource_mut::<Plan>().live.clear();
        w.query_filtered::<&mut Transform, With<MainCamera>>().single_mut(&mut w).unwrap().translation.z = -5.0 + 0.02;
        w.despawn(root);
        frame(&mut w);
        assert!(w.get_entity(hung[0]).is_err() && w.get_entity(copied).is_err());
    }
}
