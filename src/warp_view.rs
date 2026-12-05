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
//! wall the twin is flat on, the room behind that); but with the camera
//! right behind the twin and nothing there to be seen ([`bare`]), its near
//! plane's left the main camera's own ([`View::plain`]: a slanted near
//! plane right by the camera leaves the depth buffer too coarse far off).
//! It draws into a picture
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
//! alone; an end's flat look every camera that shows no picture on it
//! ([`flat_layers`]: under a picture, it would be one more thing for the
//! depth buffer to tell from the picture, a few millimetres apart); the
//! player's body ([`BODY_LAYER`]) the others, and the main camera when it's
//! to be seen from it; the sky round the main eye ([`SKY_LAYER`]) the main
//! camera and the harness's onlookers, each camera looking through a warp
//! having the sky round its own eye (its own layer), so the sun and the
//! stars are where they are outside. See [`layers`].
//!
//! Pictures go on through the ends seen in them, [`ViewSettings::depth`]
//! warps deep at most: an end seen in a picture gets a camera of its own
//! too, the camera it's seen from taken through it in turn and cut off at
//! its twin's plane, and a picture of its own on it, seen by that camera
//! alone (on that camera's own layer); the cameras are drawn deepest first,
//! so each picture is there for the one that shows it. So two ends facing
//! each other are a corridor of doorways going off into the distance, and
//! an end seen through another shows its own far side. All the cameras
//! have the main one's projection and are drawn as parts of the main view,
//! so wherever a picture is on a screen, what's behind it is in its
//! camera's picture just there, however deep. Which views are drawn is how
//! much each is worth ([`choose`]): an end in sight what [`weight`] says,
//! found as [`in_sight`] finds it; one seen in a picture what it would be
//! worth seen from that picture's camera, for the share of it that's seen
//! through the openings before it, and never more than the view it's seen
//! in; the [`ViewSettings::views`] worth most are drawn, so a doorway far
//! down a corridor loses to another end filling half the screen. A picture
//! seen in another is drawn as deep as its end is for the camera seeing it,
//! with that camera's own projection, whose depths, its near plane slanted
//! along the far end's, don't go as one over the distance.
//!
//! In the deepest pictures, and where a view's not worth drawing, an end
//! shows a picture kept from the frame before ([`kept`], while
//! [`ViewSettings::endless`]): what a camera looking out of its twin drew
//! then, the twin's opening in it laid onto the end; so a corridor of
//! doorways goes on without end, each doorway past the deepest live one a
//! frame older than the one before. Each camera draws into one of two
//! pictures in turn, so what it drew the frame before is never drawn into
//! while it's shown. With no such picture to keep (the first frames, an end
//! just come into sight), or with none kept, the end shows its flat look
//! (dimmed by the fog with how far off it is along the way there, as
//! everything in a picture is).
//!
//! What's left as the main view has it: the light carried with the eye
//! (it's where the eye is), the pool of lamps' lights round it
//! ([`crate::lamps`]), things that turn to face the main camera (sprites,
//! sparks). The sun's shadows in a picture are worked out for its camera
//! (cascades of its own: a pass over what casts them, each). What's hung in
//! front of the eye ([`hang`]) reaches through the ends in sight only, and
//! only their pictures are blown up ([`blown`]): one seen in a picture is
//! beyond the plane its camera's cut off at, never too near it.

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
use crate::procedural::warp::{Gate, Map, Warps};
use crate::warps::{Surface, Warp, entity_of};

/// The flat look under a live picture: seen by every camera but the main
/// one (those looking through warps, the harness's onlookers).
pub const AWAY_LAYER: usize = 4;
/// The sky round the main eye: seen by the main camera and the harness's
/// onlookers, not by those looking through warps (theirs is their own).
pub const SKY_LAYER: usize = 5;
/// The flat look of an end some camera looking through a warp shows a
/// picture on: seen by the harness's onlookers, and by the other cameras
/// only as it's put on their own layers too ([`flat_layers`]).
pub const FLAT_LAYER: usize = 6;
/// The lights shining out of warps ([`crate::warp_light`]): every camera
/// sees by them, and nothing drawn is on it (so nothing casts a shadow in
/// them but their own shades).
pub const LIT_LAYER: usize = 7;
/// The sky round the eye of the camera looking through a warp in slot `k`
/// is on this layer plus `k`.
const PEEK_LAYER: usize = 16;

/// The most cameras looking through warps there may be.
pub const MOST: usize = 16;

/// The most warps deep a picture may go ([`ViewSettings::depth`]).
pub const DEEPEST: usize = 8;

/// How far beyond the twin's plane (m) a picture starts: what's flush with
/// the twin (the wall it's flat on, a floor under it) isn't in it.
const CLIP: f32 = 0.003;
/// How much nearer than the end its picture's drawn (m), so what it's flat
/// on stays behind it.
const PULL: f32 = 0.004;
/// An end that looks smaller than this (about the share of the view in
/// steradians of a hundred pixels) isn't worth a picture: in a view as wide
/// as [`USUAL`]; in one narrower (aiming, what's ahead magnified) or wider,
/// as much smaller or bigger as the view is ([`smallest`]), so it's the
/// same share of the screen.
const SMALLEST: f32 = 1e-4;
/// How far across and up a view 85° high and 16:9 reaches a step ahead of
/// its eye ([`lens`]).
const USUAL: Vec2 = Vec2::new(1.629, 0.9163);

/// [`SMALLEST`] for a view that reaches `lens` across and up.
fn smallest(lens: Vec2) -> f32 {
    SMALLEST * lens.x * lens.y / (USUAL.x * USUAL.y)
}

/// Where on an end (or on any outline, from its middle to its corners) to
/// look for a way to it: the middle and the corners a little in first
/// (what's wholly in sight is found at once), then between them. An end
/// half hidden, with only a strip of it seen past a crate or through a
/// gap, is still seen.
const LOOKS: [(f32, f32); 25] = [
    (0.0, 0.0), (-0.9, -0.9), (0.9, -0.9), (0.9, 0.9), (-0.9, 0.9),
    (0.0, -0.9), (0.9, 0.0), (0.0, 0.9), (-0.9, 0.0),
    (-0.45, -0.45), (0.45, -0.45), (0.45, 0.45), (-0.45, 0.45),
    (0.0, -0.45), (0.45, 0.0), (0.0, 0.45), (-0.45, 0.0),
    (-0.45, -0.9), (0.45, -0.9), (0.9, -0.45), (0.9, 0.45), (0.45, 0.9), (-0.45, 0.9), (-0.9, 0.45), (-0.9, -0.45),
];
/// How much nearer than the end a picture seen in another's drawn, for each
/// metre it is from the camera seeing it (far off, [`PULL`] is too little
/// for the depth buffer to tell from the flat look under it, which only the
/// main camera doesn't see).
const PULL_FAR: f32 = 4e-5;
/// How near the plane it's cut off at (m) a camera looking through a warp
/// may be for its near plane to be left the main camera's own, where
/// nothing's drawn between it and that plane ([`bare`]): see [`View::plain`].
const PLAIN: f32 = 0.6;
/// How far ahead of an eye (m) a point must be to be put on its screen.
const AHEAD: f32 = 1e-4;
/// How many frames the pictures' look is drawn somewhere out of sight before
/// any picture's shown (it's readied for drawing meanwhile: shown at once,
/// the first frames would be missed).
const WARM: u32 = 20;

/// How the pictures on the warps are made.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct ViewSettings {
    /// How many live pictures there may be at once, however deep (those
    /// that come to the most of the screen first); none at 0.
    pub views: usize,
    /// How big each picture is, for the main view's size: 0.25 to 1 (each
    /// is another pass over the world, and the bigger the dearer).
    pub detail: f32,
    /// How many warps deep a picture goes at most: 1, the ends in sight
    /// show what's beyond them, and the ends seen in those pictures their
    /// flat look; 2, those show what's beyond them too; and so on.
    pub depth: usize,
    /// Where the live pictures run out (too many, or too deep), whether an
    /// end shows a picture made from what was drawn the frame before
    /// ([`kept`]) rather than its flat look: so two ends facing each other
    /// are a corridor without end, each doorway down it a frame later than
    /// the one before.
    pub endless: bool,
}

impl Default for ViewSettings {
    fn default() -> Self {
        ViewSettings { views: 6, detail: 0.5, depth: 2, endless: true }
    }
}

impl ViewSettings {
    /// The least and the most detail.
    pub const DETAIL: (f32, f32) = (0.25, 1.0);

    /// As it says, within the limits.
    pub fn limited(self) -> ViewSettings {
        let detail = if self.detail.is_finite() { self.detail.clamp(Self::DETAIL.0, Self::DETAIL.1) } else { 0.5 };
        ViewSettings { views: self.views.min(MOST), detail, depth: self.depth.clamp(1, DEEPEST), endless: self.endless }
    }
}

/// What an end's picture is drawn with (`assets/shaders/warp_view.wesl`):
/// `picture` taken where each point is on the screen, or, for one kept from
/// the frame before (`how.z` 1), where `earlier` puts it; `how` is how much
/// the quad's blown up about the eye ([`blown`]) and how much nearer than
/// the end it's drawn (m). `earlier` takes a point on the end to where the
/// matching point on its twin was on the screen of the camera that drew
/// `picture` (see [`kept`]).
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct PictureLook {
    #[uniform(0)]
    pub how: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub picture: Handle<Image>,
    #[uniform(3)]
    pub earlier: Mat4,
}

impl PictureLook {
    /// Showing `picture` as it's drawn this frame.
    fn live(picture: Handle<Image>, scale: f32, pull: f32) -> PictureLook {
        PictureLook { how: Vec4::new(scale, pull, 0.0, 0.0), picture, earlier: Mat4::IDENTITY }
    }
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
    /// What the cameras drew the frame before, for the pictures kept from
    /// it ([`kept`]); and those pictures' quads, each with its own look,
    /// shown by [`show`] in the order [`Plan::kept`] has them.
    drawn: Vec<Drawn>,
    keeping: Vec<(Entity, Handle<PictureLook>)>,
}

struct Slot {
    camera: Entity,
    /// The picture it draws into this frame and the look that shows it;
    /// while pictures are kept from the frame before, another of each,
    /// for the picture it drew then (it draws into each in turn, so that
    /// one's never drawn into while it's being shown).
    image: Handle<Image>,
    look: Handle<PictureLook>,
    spare: Option<(Handle<Image>, Handle<PictureLook>)>,
    /// For how many frames its pictures have been there (one just made
    /// has nothing in it worth keeping).
    age: u32,
    size: UVec2,
    /// The view it's drawing: the ends it looks through (last frame, then
    /// this one).
    end: Option<Chain>,
    /// The sky's copies round its eye, each with what it's a copy of; and
    /// what hangs in front of the main eye, hung from it, by what it's a
    /// copy of (shown while it's reaching through), each frame's own.
    sky: Vec<(Entity, Entity)>,
    hung: HashMap<Entity, Entity>,
    reaching: bool,
    /// How much its end's picture's blown up and how much nearer than the
    /// end it's drawn, as its look has it.
    scale: f32,
    pull: f32,
    /// Its picture on the end it looks through while that's seen in
    /// another camera's picture (the main camera's are the ends' own,
    /// [`Pictured`]).
    shown: Option<Entity>,
}

impl Slot {
    /// Draws into the other picture this frame, shown by the other look:
    /// the one it drew into the frame before is kept as it is.
    fn turn(&mut self) {
        if let Some((image, look)) = &mut self.spare {
            std::mem::swap(&mut self.image, image);
            std::mem::swap(&mut self.look, look);
        }
    }

    /// Its pictures and their looks, as they're to be taken away.
    fn pictures(&self) -> impl Iterator<Item = (&Handle<Image>, &Handle<PictureLook>)> {
        std::iter::once((&self.image, &self.look)).chain(self.spare.as_ref().map(|(i, l)| (i, l)))
    }
}

/// What's to be shown this frame: each view with a live picture, the
/// pictures kept from the frame before, and where the main eye is.
#[derive(Resource, Default)]
pub struct Plan {
    live: Vec<Live>,
    kept: Vec<Kept>,
    eye: Vec3,
    size: UVec2,
}

impl Plan {
    /// How many live pictures there are (as last drawn) at each depth: the
    /// ends in sight first, then those seen in their pictures, and so on.
    pub fn depths(&self) -> Vec<usize> {
        let mut n = Vec::new();
        for live in &self.live {
            if n.len() < live.depth {
                n.resize(live.depth, 0);
            }
            n[live.depth - 1] += 1;
        }
        n
    }

    /// How many pictures kept from the frame before there are at each
    /// depth (where they'd be live, were there views enough).
    pub fn kept(&self) -> Vec<usize> {
        let mut n = Vec::new();
        for kept in &self.kept {
            if n.len() < kept.depth {
                n.resize(kept.depth, 0);
            }
            n[kept.depth - 1] += 1;
        }
        n
    }
}

/// What a camera looking through warps drew: the view (its ends), into
/// which picture, from where, and with what projection (the main
/// camera's then: where a point was on its screen).
#[derive(Clone, Debug)]
struct Drawn {
    chain: Chain,
    image: Handle<Image>,
    at: Transform,
    lens: Mat4,
}

/// A picture kept from the frame before, on an end with no live view: the
/// end, whose picture it's seen in (the slot's; none: the main camera's),
/// how much nearer than the end it's drawn, the picture, where on it each
/// point is ([`PictureLook::earlier`]), and how many warps deep it is.
#[derive(Clone, Debug)]
struct Kept {
    end: Entity,
    viewer: Option<usize>,
    pull: f32,
    image: Handle<Image>,
    earlier: Mat4,
    depth: usize,
}

/// A view with a live picture: its camera's slot, where that camera is and
/// its near plane; the end it looks through, how much that end's picture's
/// blown up and how much nearer than the end it's drawn, and where the eye
/// it's seen from is in the end's own axes; how many warps deep it is, and
/// whose picture it's seen in (the slot's; none: the main camera's).
#[derive(Clone, Copy, Debug)]
struct Live {
    end: Entity,
    /// The end it looks out of, and whether its near plane's left the main
    /// camera's own ([`View::plain`]).
    exit: Entity,
    plain: bool,
    slot: usize,
    far: Transform,
    clip: Vec4,
    scale: f32,
    pull: f32,
    eye: Vec3,
    depth: usize,
    viewer: Option<usize>,
}

/// The ends a view looks through, one after another from the main eye's:
/// which view it is, from one frame to the next. (One more than the deepest
/// live view: a picture kept from the frame before may be on an end seen in
/// the deepest.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Chain {
    ends: [Entity; DEEPEST + 1],
    len: usize,
}

impl Chain {
    /// Looking through `end` alone.
    fn of(end: Entity) -> Chain {
        let mut ends = [Entity::PLACEHOLDER; DEEPEST + 1];
        ends[0] = end;
        Chain { ends, len: 1 }
    }

    /// Looking on through `end` (as deep as it may go).
    fn then(&self, end: Entity) -> Chain {
        let mut c = *self;
        if c.len < DEEPEST + 1 {
            c.ends[c.len] = end;
            c.len += 1;
        }
        c
    }

    /// The end it looks through last.
    fn last(&self) -> Entity {
        self.ends[self.len - 1]
    }
}

/// A view through one end after another as it's chosen ([`choose`]): the
/// ends (`chain`), the last's place among the warps' ends (`gate`), and
/// the view it's seen in (`from`, by its place among those chosen; none:
/// the main view); where its camera is and its near plane; how much its
/// end's picture's blown up and how much nearer than the end it's drawn,
/// and where the eye it's seen from is in the end's own axes; what it's
/// worth, and where it's seen on the screen (`seen`, round the way the
/// screen's axes go: -1 to 1 across and up).
#[derive(Clone, Debug)]
struct View {
    chain: Chain,
    gate: u32,
    from: Option<usize>,
    far: Transform,
    clip: Vec4,
    /// Its camera's near plane may be left the main camera's own, not
    /// slanted along the end it looks out of: the camera's within [`PLAIN`]
    /// of that end's plane, with nothing between to be seen ([`bare`]). (A
    /// slanted near plane makes the depth buffer's steps far off the
    /// coarser the nearer the camera is to it: with the eye in a warp's
    /// opening, lamps flat on a ceiling, or an end flat on a wall, 15 m
    /// beyond the far end were drawn through what they're on.)
    plain: bool,
    scale: f32,
    pull: f32,
    eye: Vec3,
    worth: f32,
    seen: Vec<Vec2>,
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

/// Whether nothing's to be seen between a camera at `far` and the opening
/// of `exit`, the end it looks out of, so that drawn with no near plane
/// along the end its picture would be the same: the camera's within
/// [`PLAIN`] of the end's plane, no face of the world's turned to it
/// anywhere between it and the opening ([`faces_between`]: inside the wall
/// the end is flat on, the wall's faces are seen from behind, and not
/// drawn), none that's drawn and not solid either ([`CollisionWorld::drawn`]:
/// a wall's outer skin, half a metre behind its face, filled the picture
/// from just beyond it), and no line from it to the opening meets a body.
fn bare(world: &mut CollisionWorld, far: Vec3, exit: &Gate) -> bool {
    if exit.front(far).abs() > PLAIN || faces_between(world, far, exit) || world.drawn.as_deref_mut().is_some_and(|drawn| faces_between(drawn, far, exit)) {
        return false;
    }
    const ACROSS: [f32; 5] = [-0.98, -0.5, 0.0, 0.5, 0.98];
    ACROSS.iter().all(|x| {
        ACROSS.iter().all(|y| {
            let to = exit.out(Vec3::new(x * exit.half.x, y * exit.half.y, 0.0));
            // (Bodies: a plain ray, which stops just short of the end.)
            world.ray(far, to).is_none_or(|h| h.body.is_none())
        })
    })
}

/// Whether any of the world's triangles has its front (the face its winding
/// has: the one that's drawn) turned to a camera at `far` and some of
/// itself between that camera and the opening of `exit`: in the pyramid
/// from the camera to the opening's four corners, short of the end's
/// plane, [`INSIDE`] in from its sides (what only touches it, the ground
/// along the opening's foot, isn't in it). Every such triangle, however
/// little of it: a sliver of the next wall seen past a corner, between any
/// lines that might be tried, is in the picture all the same.
fn faces_between(world: &mut CollisionWorld, far: Vec3, exit: &Gate) -> bool {
    let corners = exit.corners();
    // (The pyramid's sides, each through the camera and two corners, and
    // the end's plane: what's in it is on the inner side of all five.)
    let mut planes: Vec<(Vec3, f32)> = (0..4)
        .filter_map(|k| {
            let n = (corners[k] - far).cross(corners[(k + 1) % 4] - far).try_normalize()?;
            let n = if n.dot(exit.pos - far) < 0.0 { -n } else { n };
            Some((n, n.dot(far) + INSIDE))
        })
        .collect();
    if planes.len() < 4 {
        return false;
    }
    let side = exit.front(far).signum();
    let n = exit.normal() * side;
    planes.push((n, n.dot(exit.pos) + INSIDE));
    let (lo, hi) = corners.iter().fold((far, far), |(lo, hi), c| (lo.min(*c), hi.max(*c)));
    let mut near = Vec::new();
    world.query(lo, hi, &mut near);
    let (mut poly, mut next): (Vec<Vec3>, Vec<Vec3>) = (Vec::with_capacity(8), Vec::with_capacity(8));
    near.into_iter().any(|i| {
        let [a, b, c] = world.tri(i);
        let normal = (b - a).cross(c - a);
        if normal.dot(far - a) <= 0.0 {
            return false;
        }
        poly.clear();
        poly.extend([a, b, c]);
        for &(n, d) in &planes {
            next.clear();
            for k in 0..poly.len() {
                let (p, q) = (poly[k], poly[(k + 1) % poly.len()]);
                let (dp, dq) = (n.dot(p) - d, n.dot(q) - d);
                if dp >= 0.0 {
                    next.push(p);
                }
                if (dp >= 0.0) != (dq >= 0.0) {
                    next.push(p + (q - p) * (dp / (dp - dq)));
                }
            }
            std::mem::swap(&mut poly, &mut next);
            if poly.len() < 3 {
                return false;
            }
        }
        // (More than a hair's breadth of it.)
        let area: f32 = (1..poly.len() - 1).map(|k| (poly[k] - poly[0]).cross(poly[k + 1] - poly[0]).length()).sum();
        area > 1e-6
    })
}

/// How far in from the sides of the way between a camera and an opening
/// a face must reach to be in it (m): see [`faces_between`].
const INSIDE: f32 = 0.001;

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
/// eye's off its plane, and the way to some place on it ([`LOOKS`]: its
/// middle, its corners a little in, and between) meets it first and nothing
/// but glass on the way.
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
    LOOKS.into_iter().any(|(x, y)| {
        let p = g.out(Vec3::new(x * g.half.x, y * g.half.y, 0.0)) + past;
        world.warps.meet(eye, p).is_some_and(|(j, _)| j == i) && world.clear_past_glass(eye, p)
    })
}

/// The screen, as [`View::seen`] has it: -1 to 1 across and up, round
/// the way its axes go.
const SCREEN: [Vec2; 4] = [Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0)];

/// How far across and up the screen of a camera with `p` one step ahead
/// of its eye reaches.
fn lens(p: &PerspectiveProjection) -> Vec2 {
    let t = (p.fov * 0.5).tan();
    Vec2::new(t * p.aspect_ratio, t)
}

/// Which views through the warps are drawn, the main eye at `tf` seeing
/// `frustum` with `p`: the ends it sees, then the ends seen in their
/// pictures, and so on, `depth` warps deep at most; `views` of them at
/// most, those worth most first, each worth no more than the one it's seen
/// in (so each is chosen after the one it's seen in, and is in it). The
/// ends in sight are found as [`in_sight`] finds them (some of them ahead
/// of the eye) and are worth what [`weight`] says, those worth the same in
/// the order of the warps' ends (so one warp deep, it's as it was before
/// pictures went deeper); one seen in a picture is worth what it would be
/// in sight of that picture's camera, for the share of it on the screen
/// that's seen through the openings before it ([`further`]). And, if the
/// views `left` are wanted, those not chosen: the ends seen (in sight or in
/// the pictures of those chosen, the deepest too) with no view drawn.
fn choose(world: &mut CollisionWorld, tf: &Transform, p: &PerspectiveProjection, frustum: &Frustum, views: usize, depth: usize, left: bool) -> (Vec<View>, Vec<View>) {
    let eye = tf.translation;
    let (lens, near) = (lens(p), least(p));
    // (The frustum's near plane is as far behind the eye as the near plane's
    // ahead of it: an end the eye's just come out of, looking away, would
    // be taken for one in sight.)
    let back = tf.rotation.inverse();
    let ahead = |g: &Gate| g.corners().iter().any(|c| (back * (*c - eye)).z < -AHEAD);
    // The ends seen, heaviest first.
    let mut seen: Vec<(Entity, u32, f32)> = Vec::new();
    for i in 0..world.warps.gates().len() as u32 {
        let Some(g) = world.warps.gate(i).copied() else { continue };
        let Some(end) = entity_of(&g) else { continue };
        if !world.warps.open(i) {
            continue;
        }
        let w = weight(&g, eye);
        if w >= smallest(lens) && ahead(&g) && in_sight(world, eye, i, &g, frustum) {
            seen.push((end, i, w));
        }
    }
    seen.sort_by(|a, b| b.2.total_cmp(&a.2));
    let mut open: Vec<View> = Vec::with_capacity(seen.len());
    for (end, i, worth) in seen {
        let warps = &world.warps;
        let (Some(g), Some(exit)) = (warps.gate(i).copied(), warps.gate(warps.gates()[i as usize].twin).copied()) else { continue };
        let far = beyond(&warps.map(i), tf);
        let local = g.local(eye);
        let clip = clip_plane(&far, &exit, local.z > 0.0);
        let plain = bare(world, far.translation, &exit);
        // (Where it's seen on the screen, wanted only to see further.)
        let shown = if depth > 1 || left { within(&outline(&g, tf, lens, None), &SCREEN) } else { Vec::new() };
        open.push(View { chain: Chain::of(end), gate: i, from: None, far, clip, plain, scale: blown(local.z, near), pull: PULL, eye: local, worth, seen: shown });
    }
    // The worth most, one by one (the first of those worth the same), and
    // what's seen in each in turn.
    let mut chosen: Vec<View> = Vec::with_capacity(views.min(open.len()));
    while chosen.len() < views && !open.is_empty() {
        let best = (1..open.len()).fold(0, |b, k| if open[k].worth > open[b].worth { k } else { b });
        chosen.push(open.remove(best));
        let k = chosen.len() - 1;
        if chosen[k].chain.len < depth {
            open.extend(further(world, &chosen[k], k, lens));
        }
    }
    if !left {
        return (chosen, Vec::new());
    }
    for (k, view) in chosen.iter().enumerate() {
        if view.chain.len >= depth {
            open.extend(further(world, view, k, lens));
        }
    }
    (chosen, open)
}

/// The views through the ends seen in the picture of `view` (the `k`th
/// chosen): an open end other than the twin it looks out of (that's where
/// it's cut off), some of it on the screen beyond that twin's plane and
/// within where `view` is seen ([`View::seen`]), and a way to it from the
/// twin's opening that meets it first with nothing but glass on the way
/// ([`seen_through`]). Each is worth what [`weight`] says it is from the
/// view's camera, for the share of it on the screen that's within where
/// `view` is seen; never more than `view`.
fn further(world: &mut CollisionWorld, view: &View, k: usize, lens: Vec2) -> Vec<View> {
    let (out, at) = (world.warps.gates()[view.gate as usize].twin, view.far.translation);
    let Some(exit) = world.warps.gate(out).copied() else { return Vec::new() };
    let mut found = Vec::new();
    for j in 0..world.warps.gates().len() as u32 {
        if j == out || !world.warps.open(j) {
            continue;
        }
        let Some(g) = world.warps.gate(j).copied() else { continue };
        let (Some(end), Some(twin)) = (entity_of(&g), world.warps.gate(g.twin).copied()) else { continue };
        let off = g.front(at);
        if off == 0.0 {
            continue;
        }
        let whole = outline(&g, &view.far, lens, Some(view.clip));
        let part = within(&whole, &view.seen);
        let (all, some) = (area(&whole), area(&part));
        if !(some > 0.0 && all > 0.0) {
            continue;
        }
        let worth = (weight(&g, at) * (some / all).min(1.0)).min(view.worth);
        if worth < smallest(lens) || !seen_through(world, view, &exit, j, &g, &part, lens) {
            continue;
        }
        let far = beyond(&world.warps.map(j), &view.far);
        let clip = clip_plane(&far, &twin, off > 0.0);
        let reach = g.corners().iter().map(|c| c.distance(at)).fold(0.0, f32::max);
        let pull = PULL.max(reach * PULL_FAR);
        let plain = bare(world, far.translation, &twin);
        found.push(View { chain: view.chain.then(end), gate: j, from: Some(k), far, clip, plain, scale: 1.0, pull, eye: g.local(at), worth, seen: part });
    }
    found
}

/// Where end `g` is on the screen of a camera at `cam` with `lens`
/// ([`lens`]), as much of it as is ahead of the eye and on the side of
/// `clip` that's drawn (a near plane as [`clip_plane`] gives one), if
/// there's one: its outline, round the way the screen's axes go.
fn outline(g: &Gate, cam: &Transform, lens: Vec2, clip: Option<Vec4>) -> Vec<Vec2> {
    let back = cam.rotation.inverse();
    let mut corners: Vec<Vec3> = g.corners().iter().map(|c| back * (*c - cam.translation)).collect();
    if let Some(clip) = clip {
        corners = cut(&corners, |v| clip.dot(v.extend(1.0)));
    }
    corners = cut(&corners, |v| -v.z - AHEAD);
    let mut flat: Vec<Vec2> = corners.iter().map(|v| Vec2::new(v.x / (-v.z * lens.x), v.y / (-v.z * lens.y))).collect();
    if signed_area(&flat) < 0.0 {
        flat.reverse();
    }
    flat
}

/// What of the outline `of` is within the outline `by` (one that bulges
/// nowhere in), both round the way the axes go.
fn within(of: &[Vec2], by: &[Vec2]) -> Vec<Vec2> {
    let mut part = of.to_vec();
    for (k, &a) in by.iter().enumerate() {
        if part.len() < 3 {
            return Vec::new();
        }
        let edge = by[(k + 1) % by.len()] - a;
        part = cut(&part, |p| edge.perp_dot(p - a));
    }
    if part.len() < 3 { Vec::new() } else { part }
}

/// What of the outline `of` is where `side` is nought or more, cut along
/// where it's nought (`side` going evenly between two points: a plane's).
fn cut<T>(of: &[T], side: impl Fn(T) -> f32) -> Vec<T>
where
    T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<f32, Output = T>,
{
    let mut kept = Vec::with_capacity(of.len() + 2);
    for (k, &a) in of.iter().enumerate() {
        let b = of[(k + 1) % of.len()];
        let (sa, sb) = (side(a), side(b));
        if sa >= 0.0 {
            kept.push(a);
        }
        if (sa > 0.0 && sb < 0.0) || (sa < 0.0 && sb > 0.0) {
            kept.push(a + (b - a) * (sa / (sa - sb)));
        }
    }
    kept
}

/// How much is inside an outline, above nought if it goes round the way
/// the axes do.
fn signed_area(of: &[Vec2]) -> f32 {
    (0..of.len()).map(|k| of[k].perp_dot(of[(k + 1) % of.len()])).sum::<f32>() * 0.5
}

/// How much is inside an outline, either way round.
fn area(of: &[Vec2]) -> f32 {
    if of.len() < 3 { 0.0 } else { signed_area(of).abs() }
}

/// Whether end `j` (`g`) is seen in the picture of `view`, which looks out
/// of `exit`, within `part` of the screen: the way from just beyond
/// `exit`'s plane to where `part`'s middle is on the end (or one of its
/// corners, a little in from them, or the middle of one of its sides, or
/// halfway to any of those) meets it first, with nothing but glass on the
/// way (what's nearer than `exit`'s plane isn't drawn).
fn seen_through(world: &mut CollisionWorld, view: &View, exit: &Gate, j: u32, g: &Gate, part: &[Vec2], lens: Vec2) -> bool {
    let at = view.far.translation;
    let middle = part.iter().copied().sum::<Vec2>() / part.len() as f32;
    let past = g.normal() * -g.front(at).signum() * 0.01;
    let sides = (0..part.len()).map(|k| (part[k] + part[(k + 1) % part.len()]) * 0.5);
    let about: Vec<Vec2> = part.iter().copied().chain(sides).collect();
    let mut looks = std::iter::once(middle).chain(about.iter().map(|c| middle + (*c - middle) * 0.9)).chain(about.iter().map(|c| middle + (*c - middle) * 0.45));
    looks.any(|s| {
        let d = view.far.rotation * Vec3::new(s.x * lens.x, s.y * lens.y, -1.0);
        let (Some(from), Some(to)) = (along(exit, at, d), along(g, at, d)) else { return false };
        // (Beyond where the picture's cut off.)
        let from = from + 2.0 * CLIP / exit.normal().dot(d).abs();
        if from >= to {
            return false;
        }
        let (a, b) = (at + d * from, at + d * to + past);
        world.warps.meet(a, b).is_some_and(|(i, _)| i == j) && world.clear_past_glass(a, b)
    })
}

/// How far along `d` from `from` (in steps of `d`) end `g`'s plane is, if
/// it's ahead.
fn along(g: &Gate, from: Vec3, d: Vec3) -> Option<f32> {
    let n = g.normal();
    let t = n.dot(g.pos - from) / n.dot(d);
    (t.is_finite() && t > 0.0).then_some(t)
}

/// Which view each of the cameras draws: `wanted` (heaviest first, no more
/// than there may be cameras) each keeping the camera it had (`had`, by
/// slot), the rest given the free ones, lowest first; slot by slot, as many
/// as are needed.
fn assign<T: PartialEq + Copy>(wanted: &[T], had: &[Option<T>]) -> Vec<Option<T>> {
    let mut slots: Vec<Option<T>> = had.iter().map(|h| h.filter(|e| wanted.contains(e))).collect();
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

/// The pictures kept from the frame before for views not drawn (`left`, as
/// [`choose`] leaves them; those worth most first, [`MOST`] at most). Each
/// is on the end F it looks through last, seen by the camera of the view
/// it's seen in (`chosen`, in the slots `given` has them in; none: the main
/// camera), and shows what one of the cameras that drew the frame before
/// (`drawn`) saw through F's twin F': one looking out of it as the view
/// would, from the same face, the nearest to where the view's camera would
/// be (the view itself, drawn then, but for how far it's moved since). With
/// none, there's no picture (the end shows its flat look).
///
/// What the view would see beyond a point p on F is what's beyond the
/// matching point on F' (p taken through the warp); and that's taken to be
/// what the camera that drew saw there, as it was then (it's moved since:
/// [`PictureLook::earlier`]). Just so for what's at F''s opening, near
/// enough for what's beyond it, the nearer that camera's eye is to the
/// view's the nearer. Two ends facing each other: the deepest view's own
/// picture, its far end's opening in it shrunk onto the near end, so each
/// frame the corridor goes a doorway further, each deeper doorway a frame
/// older; what's in the corridor is seen down it as if it were all at the
/// far end's opening, which it is only for the doorways (they're where
/// they should be), less so the further from it.
fn kept(warps: &Warps, chosen: &[View], given: &[Option<Chain>], mut left: Vec<View>, drawn: &[Drawn]) -> Vec<Kept> {
    if drawn.is_empty() {
        return Vec::new();
    }
    left.sort_by(|a, b| b.worth.total_cmp(&a.worth));
    let mut kept = Vec::new();
    for view in left {
        if kept.len() >= MOST {
            break;
        }
        let viewer = match view.from {
            None => None,
            Some(f) => match given.iter().position(|g| *g == Some(chosen[f].chain)) {
                Some(k) => Some(k),
                None => continue,
            },
        };
        let (end, Some(twin)) = (view.chain.last(), warps.gate(warps.gates()[view.gate as usize].twin).copied()) else { continue };
        let side = twin.front(view.far.translation) > 0.0;
        let nearest = (drawn.iter())
            .filter(|d| d.chain.last() == end && (twin.front(d.at.translation) > 0.0) == side)
            .min_by(|a, b| a.at.translation.distance_squared(view.far.translation).total_cmp(&b.at.translation.distance_squared(view.far.translation)));
        let Some(then) = nearest else { continue };
        let map = warps.map(view.gate);
        let earlier = then.lens * Mat4::from(then.at.compute_affine().inverse() * Affine3A::from_rotation_translation(map.turn, map.shift));
        kept.push(Kept { end, viewer, pull: view.pull, image: then.image.clone(), earlier, depth: view.chain.len });
    }
    kept
}

/// The layers an end's flat look is on: `main` whether the main camera
/// shows a picture on it, `by` the slots of the cameras looking through
/// warps that do, of `slots`. Seen by every camera that shows none, and the
/// harness's onlookers (none: on the world's layer, as with no pictures).
/// (Under a picture, it would be another thing for the depth buffer to tell
/// apart from the picture, a few millimetres apart; for a camera looking
/// through a warp, whose near plane is slanted along the far end's, the
/// depth buffer's steps out there may be many times coarser than that, the
/// more so the nearer the main eye is to the end it looks through.)
fn flat_layers(main: bool, by: &[usize], slots: usize) -> Option<RenderLayers> {
    match (main, by.is_empty()) {
        (false, true) => None,
        (true, true) => Some(RenderLayers::layer(AWAY_LAYER)),
        _ => {
            let seen = (0..slots).filter(|k| !by.contains(k)).map(|k| PEEK_LAYER + k);
            Some(RenderLayers::from_layers(&std::iter::once(FLAT_LAYER).chain((!main).then_some(FIRST_LAYER)).chain(seen).collect::<Vec<_>>()))
        }
    }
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
        true => RenderLayers::from_layers(&[0, FIRST_LAYER, BODY_LAYER, SKY_LAYER, LIT_LAYER]),
        false => RenderLayers::from_layers(&[0, FIRST_LAYER, SKY_LAYER, LIT_LAYER]),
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

/// Which views get live pictures this frame, and from where: those through
/// the ends the main camera sees and on through the ends seen in their
/// pictures, as deep as the settings let, those that come to the most of
/// the screen first, as many as the settings let ([`choose`]); each given a
/// camera (the one it had, if it had one), made if there aren't enough, the
/// pictures as big as the settings say for the main view's size. Where the
/// views run out, if the settings say so, pictures kept from the frame
/// before ([`kept`]): each camera drawing then draws into its other picture
/// now, and what it drew is kept for the frame after. With no warps,
/// nothing (and no cameras wanted).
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
    ends: Query<&Warp>,
) {
    let settings = settings.limited();
    plan.live.clear();
    plan.kept.clear();
    let mut drawn = std::mem::take(&mut slots.drawn);
    let wanted = !world.warps.is_empty() && settings.views > 0;
    if onlookers.warps != wanted {
        onlookers.warps = wanted;
    }
    // Fewer cameras wanted than there are: the rest taken away.
    while slots.slots.len() > settings.views {
        let Some(slot) = slots.slots.pop() else { break };
        commands.entity(slot.camera).despawn();
        for copy in slot.sky.iter().map(|c| c.0).chain(slot.hung.values().copied()).chain(slot.shown) {
            commands.entity(copy).try_despawn();
        }
        for (image, look) in slot.pictures() {
            images.remove(image);
            looks.remove(look);
        }
    }
    drawn.retain(|d| images.contains(&d.image));
    // (Which view each drew last frame; none, unless it's seen.)
    let had: Vec<Option<Chain>> = slots.slots.iter().map(|s| s.end).collect();
    for slot in &mut slots.slots {
        slot.end = None;
    }
    // (Nothing kept, or nothing to keep it for: the kept pictures' quads
    // taken away.)
    if !wanted || !settings.endless {
        for (quad, look) in std::mem::take(&mut slots.keeping) {
            commands.entity(quad).try_despawn();
            looks.remove(&look);
        }
    }
    if !wanted {
        return;
    }
    let Ok((camera, tf, Projection::Perspective(p), cam, seen)) = main.single() else { return };
    // The pictures' look made ready, drawn out of sight in front of the
    // main eye, before any's shown.
    if slots.idle.is_none() {
        let blank = canvas(&mut images, UVec2::splat(1));
        let idle = looks.add(PictureLook::live(blank, 1.0, 0.0));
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
    let (views, left) = choose(&mut world, tf, p, &frustum, settings.views, settings.depth, settings.endless);
    let given = assign(&views.iter().map(|v| v.chain).collect::<Vec<_>>(), &had);
    let shape = picture_size(size, settings.detail);
    // Cameras made as more are wanted, each with a picture to draw into, the
    // look that shows it, and copies of the sky round its eye.
    while slots.slots.len() < given.len() {
        let k = slots.slots.len();
        let image = canvas(&mut images, shape);
        let look = looks.add(PictureLook::live(image.clone(), 1.0, PULL));
        let own = RenderLayers::layer(PEEK_LAYER + k);
        let camera = commands
            .spawn((
                Peek { slot: k },
                Camera3d::default(),
                Camera { order: -1 - k as isize, is_active: false, ..default() },
                RenderTarget::Image(image.clone().into()),
                Projection::Perspective(p.clone()),
                DistanceFog::default(),
                RenderLayers::from_layers(&[0, BODY_LAYER, AWAY_LAYER, LIT_LAYER, PEEK_LAYER + k]),
                Transform::default(),
            ))
            .id();
        let copies = sky
            .iter()
            .filter(|(_, b, ..)| **b != crate::sky::Body::Clouds)
            .map(|(of, _, mesh, material)| (commands.spawn((SkyCopy, mesh.clone(), material.clone(), Transform::default(), Visibility::Hidden, own.clone(), NotShadowCaster)).id(), of))
            .collect();
        let slot = Slot { camera, image, look, spare: None, age: 0, size: shape, end: None, sky: copies, hung: HashMap::new(), reaching: false, scale: 1.0, pull: PULL, shown: None };
        slots.slots.push(slot);
    }
    for slot in &mut slots.slots {
        // (The main view's size changed, or the detail: pictures as big as
        // they're now to be, and none kept of the old size.)
        if slot.size != shape {
            for (image, look) in slot.pictures() {
                images.remove(image);
                looks.remove(look);
            }
            slot.image = canvas(&mut images, shape);
            slot.look = looks.add(PictureLook::live(slot.image.clone(), slot.scale, slot.pull));
            (slot.spare, slot.size, slot.age) = (None, shape, 0);
            drawn.clear();
        }
        // (Another picture to draw into while the one drawn before's kept.)
        match (settings.endless, &slot.spare) {
            (true, None) => {
                let image = canvas(&mut images, shape);
                slot.spare = Some((image.clone(), looks.add(PictureLook::live(image, slot.scale, slot.pull))));
                slot.age = 0;
            }
            (false, Some(_)) => {
                if let Some((image, look)) = slot.spare.take() {
                    images.remove(&image);
                    looks.remove(&look);
                }
            }
            _ => {}
        }
        slot.age = slot.age.saturating_add(1);
    }
    for (k, chain) in given.iter().enumerate() {
        slots.slots[k].end = *chain;
        let Some(v) = chain.and_then(|c| views.iter().find(|v| v.chain == c)) else { continue };
        slots.slots[k].turn();
        // (Seen in the picture of the view it's seen from: that one's slot.)
        let viewer = v.from.and_then(|f| given.iter().position(|g| *g == Some(views[f].chain)));
        // (A framed end's bars reach behind its plane, and would be seen
        // across its opening: its near plane's kept along it.)
        let exit = ends.get(v.chain.last()).ok().and_then(|w| w.twin);
        let plain = v.plain && exit.is_some_and(|e| ends.get(e).is_ok_and(|w| !w.pair.frame));
        let exit = exit.unwrap_or(Entity::PLACEHOLDER);
        plan.live.push(Live { end: v.chain.last(), exit, plain, slot: k, far: v.far, clip: v.clip, scale: v.scale, pull: v.pull, eye: v.eye, depth: v.chain.len, viewer });
    }
    (plan.eye, plan.size) = (eye, size);
    if !settings.endless {
        return;
    }
    plan.kept = kept(&world.warps, &views, &given, left, &drawn);
    // What's drawn this frame, kept for the next (once its pictures have
    // been drawn into: a picture just made has nothing in it).
    let lens = p.get_clip_from_view();
    slots.drawn = (plan.live.iter())
        .filter_map(|l| {
            let slot = &slots.slots[l.slot];
            (slot.age > 2).then_some(Drawn { chain: given[l.slot]?, image: slot.image.clone(), at: l.far, lens })
        })
        .collect();
}

/// The cameras looking through warps put where the plan has them, with the
/// main camera's projection but for their near planes, seeing the fog and
/// the shadows as it does, drawn deepest first (so each picture's there
/// before the one it's seen in); the rest not drawn. And where their eyes
/// are, for the rest of the game ([`Eyes`]).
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
        // (Those one warp deep just before the main camera, those deeper
        // before them, each depth's in order of their slots.)
        let order = -1 - peek.slot as isize - (live.depth as isize - 1) * MOST as isize;
        if camera.order != order {
            camera.order = order;
        }
        // (Drawn as the main view would be, the picture a part of it: the
        // same frustum to the last bit, however the picture's size rounds.)
        let whole = SubCameraView { full_size: plan.size, offset: Vec2::ZERO, size: plan.size };
        if camera.sub_camera_view != Some(whole) {
            camera.sub_camera_view = Some(whole);
        }
        *tf = live.far;
        // (Its near plane along the end it looks out of; or left as the
        // main camera's, where that's all the same: `View::plain`.)
        let far = if live.plain { p.clone() } else { PerspectiveProjection { near_clip_plane: live.clip, ..p.clone() } };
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
/// camera sees. Otherwise the picture hidden. And the pictures seen in
/// pictures, each on the end its camera looks through, seen by the camera
/// whose picture it's in alone; and those kept from the frame before, each
/// seen by the camera whose picture it's in (or the main one). An end's flat
/// look is seen by the cameras that show no picture on it ([`flat_layers`]).
#[allow(clippy::type_complexity)]
fn show(
    mut commands: Commands,
    plan: Res<Plan>,
    mut slots: ResMut<Slots>,
    mut looks: ResMut<Assets<PictureLook>>,
    ends: Query<(Entity, &Children, Option<&Pictured>), With<Warp>>,
    surfaces: Query<(&Mesh3d, Option<&RenderLayers>), (With<Surface>, Without<Picture>)>,
    mut pictures: Query<(&mut Transform, &mut Visibility, &mut Mesh3d, &mut MeshMaterial3d<PictureLook>, &mut RenderLayers, Option<&ChildOf>), With<Picture>>,
) {
    for live in &plan.live {
        let Some(slot) = slots.slots.get_mut(live.slot) else { continue };
        if slot.scale != live.scale || slot.pull != live.pull {
            (slot.scale, slot.pull) = (live.scale, live.pull);
            for (_, look) in slot.pictures() {
                if let Some(mut look) = looks.get_mut(look) {
                    (look.how.x, look.how.y) = (live.scale, live.pull);
                }
            }
        }
    }
    let count = slots.slots.len();
    for (end, children, pictured) in &ends {
        let Some((surface, (quad, layers))) = children.iter().find_map(|c| surfaces.get(c).ok().map(|s| (c, s))) else { continue };
        // (Which cameras show a picture on it: the main one; those looking
        // through warps, by slot.)
        let viewers = plan.live.iter().filter(|l| l.end == end).map(|l| l.viewer).chain(plan.kept.iter().filter(|k| k.end == end).map(|k| k.viewer));
        let (main, by): (Vec<_>, Vec<_>) = viewers.partition(Option::is_none);
        // (Nor is it seen by a camera looking out of it with no near plane
        // along it to cut it off: from behind, it would be all that's seen.)
        let out = plan.live.iter().filter(|l| l.plain && l.exit == end).map(|l| l.slot);
        let by: Vec<usize> = by.into_iter().flatten().chain(out).collect();
        match (flat_layers(!main.is_empty(), &by, count), layers) {
            (None, Some(_)) => {
                commands.entity(surface).remove::<RenderLayers>();
            }
            (Some(wanted), had) if had != Some(&wanted) => {
                commands.entity(surface).insert(wanted);
            }
            _ => {}
        }
        let live = plan.live.iter().find(|l| l.end == end && l.viewer.is_none());
        let Some(live) = live else {
            if let Some(Ok((_, mut vis, ..))) = pictured.map(|p| pictures.get_mut(p.0)) {
                vis.set_if_neq(Visibility::Hidden);
            }
            continue;
        };
        let Some(slot) = slots.slots.get(live.slot) else { continue };
        // (Blown up about the eye, in the end's own axes.)
        let placed = Transform { translation: live.eye * (1.0 - live.scale), rotation: Quat::IDENTITY, scale: Vec3::splat(live.scale) };
        match pictured.map(|p| pictures.get_mut(p.0)) {
            Some(Ok((mut tf, mut vis, mut mesh, mut look, ..))) => {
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
    // (An end's quad, while the end's there.)
    let quad_of = |end: Entity| ends.get(end).ok().and_then(|(_, children, _)| children.iter().find_map(|c| surfaces.get(c).ok().map(|s| s.0.clone())));
    for (k, slot) in slots.slots.iter_mut().enumerate() {
        let live = plan.live.iter().find(|l| l.slot == k).and_then(|l| Some((l, l.viewer?)));
        let (Some((live, viewer)), Some(quad)) = (live, live.and_then(|(l, _)| quad_of(l.end))) else {
            if let Some(Ok((_, mut vis, ..))) = slot.shown.map(|p| pictures.get_mut(p)) {
                vis.set_if_neq(Visibility::Hidden);
            }
            continue;
        };
        let (layer, placed) = (RenderLayers::layer(PEEK_LAYER + viewer), Transform::from_scale(Vec3::splat(live.scale)).with_translation(live.eye * (1.0 - live.scale)));
        slot.shown = Some(place(&mut commands, &mut pictures, slot.shown, live.end, quad, &slot.look, layer, placed));
    }
    // The pictures kept from the frame before, each on a quad of its own
    // with a look of its own (made as more are wanted, kept for later).
    let mut used = 0;
    for kept in &plan.kept {
        let Some(quad) = quad_of(kept.end) else { continue };
        let layer = RenderLayers::layer(kept.viewer.map_or(FIRST_LAYER, |v| PEEK_LAYER + v));
        let how = Vec4::new(1.0, kept.pull, 1.0, 0.0);
        if used == slots.keeping.len() {
            let look = looks.add(PictureLook { how, picture: kept.image.clone(), earlier: kept.earlier });
            let shown = place(&mut commands, &mut pictures, None, kept.end, quad, &look, layer, Transform::IDENTITY);
            slots.keeping.push((shown, look));
        } else {
            let (shown, look) = slots.keeping[used].clone();
            if looks.get(&look).is_some_and(|l| l.how != how || l.picture != kept.image || l.earlier != kept.earlier)
                && let Some(mut l) = looks.get_mut(&look)
            {
                (l.how, l.picture, l.earlier) = (how, kept.image.clone(), kept.earlier);
            }
            slots.keeping[used].0 = place(&mut commands, &mut pictures, Some(shown), kept.end, quad, &look, layer, Transform::IDENTITY);
        }
        used += 1;
    }
    for &(shown, _) in slots.keeping.iter().skip(used) {
        if let Ok((_, mut vis, ..)) = pictures.get_mut(shown) {
            vis.set_if_neq(Visibility::Hidden);
        }
    }
}

/// A picture `shown` (made, if there's none yet, or it went with an end it
/// was on) put on `end`, its quad `quad`, shown with `look`, seen on
/// `layer`, placed so on the end: which it is.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn place(
    commands: &mut Commands,
    pictures: &mut Query<(&mut Transform, &mut Visibility, &mut Mesh3d, &mut MeshMaterial3d<PictureLook>, &mut RenderLayers, Option<&ChildOf>), With<Picture>>,
    shown: Option<Entity>,
    end: Entity,
    quad: Mesh3d,
    look: &Handle<PictureLook>,
    layer: RenderLayers,
    placed: Transform,
) -> Entity {
    match shown.map(|p| (p, pictures.get_mut(p))) {
        Some((picture, Ok((mut tf, mut vis, mut mesh, mut material, mut layers, on)))) => {
            if on.map(ChildOf::parent) != Some(end) {
                commands.entity(picture).insert(ChildOf(end));
            }
            tf.set_if_neq(placed);
            vis.set_if_neq(Visibility::Inherited);
            if mesh.0 != quad.0 {
                mesh.0 = quad.0;
            }
            if material.0 != *look {
                material.0 = look.clone();
            }
            if *layers != layer {
                *layers = layer;
            }
            picture
        }
        _ => commands.spawn((Picture, quad, MeshMaterial3d(look.clone()), placed, Visibility::Inherited, layer, NotShadowCaster, ChildOf(end))).id(),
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
/// looking through an end in sight the eye's within [`REACH`] of; from the
/// rest, hidden. (Lights left out: they're where the eye is.)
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
        let reaching = plan.live.iter().any(|l| l.slot == k && l.viewer.is_none() && l.eye.z.abs() < REACH);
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
    use crate::procedural::warp::facing;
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
    fn a_camera_near_the_end_it_looks_out_of_keeps_a_plain_near_plane_with_nothing_between() {
        // The far end flat on a wall 0.4 m thick (its faces wound to face
        // the rooms either side), 3 mm off it; the camera 0.2 m behind the
        // end is inside the wall, the wall's faces seen from behind: bare.
        let wall = |z: f32, n: f32| {
            let (a, b, c, d) = (Vec3::new(-5.0, 0.0, z), Vec3::new(5.0, 0.0, z), Vec3::new(5.0, 4.0, z), Vec3::new(-5.0, 4.0, z));
            if n > 0.0 { vec![[a, b, c], [a, c, d]] } else { vec![[a, c, b], [a, d, c]] }
        };
        let exit = door(Vec3::new(0.0, 1.1, 0.003), Vec3::Z);
        let pairs = [(door(Vec3::new(0.0, 1.1, 50.0), Vec3::Z), exit)];
        let thick: Vec<[Vec3; 3]> = wall(0.0, 1.0).into_iter().chain(wall(-0.4, -1.0)).collect();
        let mut world = warped(thick.clone(), &pairs);
        assert!(bare(&mut world, Vec3::new(0.3, 1.5, -0.2), &exit));
        // Further back than the wall is thick, its other face is in the
        // way; and further than `PLAIN`, it's not asked.
        assert!(!bare(&mut world, Vec3::new(0.3, 1.5, -0.5), &exit));
        assert!(!bare(&mut warped(Vec::new(), &pairs), Vec3::new(0.0, 1.5, -PLAIN - 0.1), &exit));
        // The wall's other face drawn and not solid (an outer skin nobody
        // gets to): in the way just the same, from beyond it; and what's
        // drawn and solid isn't taken for it.
        let skin = crate::procedural::build::MeshBuf { positions: thick.iter().flatten().map(|p| p.to_array()).collect(), indices: (0..12).collect(), ..default() };
        let skinned = crate::collision::unsolid([&skin], &wall(0.0, 1.0));
        assert_eq!(skinned, wall(-0.4, -1.0));
        assert!(crate::collision::unsolid([&skin], &thick).is_empty());
        let mut inner = warped(wall(0.0, 1.0), &pairs);
        assert!(bare(&mut inner, Vec3::new(0.3, 1.5, -0.5), &exit));
        inner.drawn = Some(Box::new(CollisionWorld::new(skinned, 2.0)));
        assert!(!bare(&mut inner, Vec3::new(0.3, 1.5, -0.5), &exit) && bare(&mut inner, Vec3::new(0.3, 1.5, -0.2), &exit));
        // A wall with no thickness, a face each way in one place: the one
        // facing the camera is in the way, whichever a ray would meet.
        let thin: Vec<[Vec3; 3]> = wall(0.0, 1.0).into_iter().chain(wall(0.0, -1.0)).collect();
        assert!(!bare(&mut warped(thin, &pairs), Vec3::new(0.3, 1.5, -0.2), &exit));
        let flipped: Vec<[Vec3; 3]> = wall(0.0, -1.0).into_iter().chain(wall(0.0, 1.0)).collect();
        assert!(!bare(&mut warped(flipped, &pairs), Vec3::new(0.3, 1.5, -0.2), &exit));
        // Inside the thick wall with a strip of some other face 2 cm wide
        // turned to it, halfway to the opening, between any lines to the
        // opening five across would try: in the way all the same. (Turned
        // away from it, it's not.)
        let strip = |n: f32| {
            let (a, b, c, d) = (Vec3::new(0.16, 0.0, -0.1), Vec3::new(0.18, 0.0, -0.1), Vec3::new(0.18, 4.0, -0.1), Vec3::new(0.16, 4.0, -0.1));
            if n > 0.0 { vec![[a, b, c], [a, c, d]] } else { vec![[a, c, b], [a, d, c]] }
        };
        let eye = Vec3::new(0.3, 1.5, -0.2);
        let mut slivered = warped([thick.clone(), strip(-1.0)].concat(), &pairs);
        for x in [-0.98f32, -0.5, 0.0, 0.5, 0.98] {
            for y in [-0.98f32, -0.5, 0.0, 0.5, 0.98] {
                assert!(!slivered.faced(eye, exit.out(Vec3::new(x * exit.half.x, y * exit.half.y, 0.0))), "{x} {y}");
            }
        }
        assert!(!bare(&mut slivered, eye, &exit));
        assert!(bare(&mut warped([thick.clone(), strip(1.0)].concat(), &pairs), eye, &exit));
        // The ground the end stands on, under the wall too, is under the
        // way to the opening's foot, not in it.
        let ground = vec![[Vec3::new(-5.0, 0.0, -5.0), Vec3::new(-5.0, 0.0, 5.0), Vec3::new(5.0, 0.0, 5.0)], [Vec3::new(-5.0, 0.0, -5.0), Vec3::new(5.0, 0.0, 5.0), Vec3::new(5.0, 0.0, -5.0)]];
        assert!(bare(&mut warped([thick.clone(), ground].concat(), &pairs), eye, &exit));
        // An end stood in the open: bare; with a box just behind it, not.
        let mut open = warped(Vec::new(), &pairs);
        assert!(bare(&mut open, Vec3::new(0.3, 1.5, -0.2), &exit));
        open.boxes_mut().push(crate::collision::Obb { pos: Vec3::new(0.0, 1.1, -0.1), rot: Quat::IDENTITY, half: Vec3::new(0.3, 0.3, 0.05), vel: Vec3::ZERO, spin: Vec3::ZERO, mass: 10.0, form: crate::collision::Form::Cuboid });
        assert!(!bare(&mut open, Vec3::new(0.0, 1.1, -0.3), &exit));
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
        assert_eq!(ViewSettings { views: 30, detail: 3.0, depth: 30, endless: true }.limited(), ViewSettings { views: MOST, detail: 1.0, depth: DEEPEST, endless: true });
        assert_eq!(ViewSettings { views: 2, detail: f32::NAN, depth: 0, endless: false }.limited(), ViewSettings { views: 2, detail: 0.5, depth: 1, endless: false });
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

    /// The main view's projection in these tests.
    fn lens70() -> PerspectiveProjection {
        PerspectiveProjection { fov: 70f32.to_radians(), near: 0.03, aspect_ratio: 16.0 / 9.0, ..default() }
    }

    /// The entity whose bits are the `k`th end's id (none spawned).
    fn id(k: usize) -> Entity {
        Entity::from_raw_u32(k as u32 + 1).unwrap()
    }

    /// A world of `tris` with pairs of ends, the `k`th end the entity
    /// `id(k)`.
    fn warped(tris: Vec<[Vec3; 3]>, pairs: &[(Gate, Gate)]) -> CollisionWorld {
        let mut world = CollisionWorld::new(tris, 2.0);
        let named: Vec<(Gate, Gate)> = pairs.iter().enumerate().map(|(k, (a, b))| (Gate { id: id(2 * k).to_bits(), ..*a }, Gate { id: id(2 * k + 1).to_bits(), ..*b })).collect();
        world.warps = Warps::with_pairs(&named);
        world
    }

    /// The views chosen from an eye at `eye`.
    fn views(world: &mut CollisionWorld, eye: &Transform, views: usize, depth: usize) -> Vec<View> {
        let p = lens70();
        choose(world, eye, &p, &p.compute_frustum(&GlobalTransform::from(*eye)), views, depth, false).0
    }

    /// Each view's ends, by their places among the ends.
    fn chains(views: &[View]) -> Vec<Vec<usize>> {
        views.iter().map(|v| v.chain.ends[..v.chain.len].iter().map(|e| e.index_u32() as usize - 1).collect()).collect()
    }

    /// Where `p` is on the screen of a camera at `tf` (-1 to 1 across and
    /// up).
    fn on_screen(tf: &Transform, p: Vec3) -> Vec2 {
        let (v, lens) = (tf.rotation.inverse() * (p - tf.translation), lens(&lens70()));
        Vec2::new(v.x / (-v.z * lens.x), v.y / (-v.z * lens.y))
    }

    /// Whether `p` is inside the outline `of` (or on it, near enough).
    fn inside(p: Vec2, of: &[Vec2]) -> bool {
        (0..of.len()).all(|k| (of[(k + 1) % of.len()] - of[k]).perp_dot(p - of[k]) >= -1e-5)
    }

    /// Two ends 7 m apart facing each other across the eye, which looks
    /// into the one ahead of it (the first).
    fn facing_pair() -> (CollisionWorld, Transform) {
        let world = warped(Vec::new(), &[(door(Vec3::new(0.0, 1.1, -3.5), Vec3::Z), door(Vec3::new(0.0, 1.1, 3.5), Vec3::NEG_Z))]);
        (world, Transform::from_xyz(0.1, 1.6, 0.0).looking_to(Vec3::NEG_Z, Vec3::Y))
    }

    #[test]
    fn two_ends_facing_each_other_are_a_corridor_each_view_seen_in_the_last() {
        let (mut world, eye) = facing_pair();
        let corridor = views(&mut world, &eye, 8, 4);
        assert_eq!(chains(&corridor), vec![vec![0], vec![0, 0], vec![0, 0, 0], vec![0, 0, 0, 0]]);
        for (k, v) in corridor.iter().enumerate() {
            // Each camera 7 m further back than the last, looking the same
            // way, seeing out of the end behind the eye; each in the view
            // before it, and seen there smaller.
            assert!(v.far.translation.distance(eye.translation + Vec3::Z * 7.0 * (k + 1) as f32) < 1e-4, "{k}: {}", v.far.translation);
            assert!(v.far.rotation.angle_between(eye.rotation) < 1e-4);
            assert_eq!(v.from, k.checked_sub(1));
            if k > 0 {
                let before = &corridor[k - 1];
                assert!(v.worth < before.worth && area(&v.seen) < area(&before.seen), "{k}");
                assert!(v.seen.iter().all(|p| inside(*p, &before.seen)), "{k}");
                assert!(v.scale == 1.0 && v.pull >= PULL);
            }
        }
        // As deep as it may go, and no more views than it may have.
        assert_eq!(chains(&views(&mut world, &eye, 8, 2)), vec![vec![0], vec![0, 0]]);
        assert_eq!(chains(&views(&mut world, &eye, 3, 8)), vec![vec![0], vec![0, 0], vec![0, 0, 0]]);
        assert_eq!(chains(&views(&mut world, &eye, 8, 1)), vec![vec![0]]);
        // Deeper, it goes on until the doorways are too small to be worth one.
        let all = views(&mut world, &eye, MOST, DEEPEST);
        assert_eq!(all.len(), DEEPEST);
        // Big ends far apart: the doorway seen in the first picture, some
        // 300 m off, has its picture drawn nearer than it by a share of that
        // (a few millimetres would be lost in the depth buffer's grain).
        let big = |z: f32, front: Vec3| Gate::new(Vec3::new(0.0, 6.0, z), facing(front, Vec3::Y, Vec3::NEG_Z), Vec2::splat(6.0));
        let mut world = warped(Vec::new(), &[(big(-75.0, Vec3::Z), big(75.0, Vec3::NEG_Z))]);
        let chosen = views(&mut world, &eye, 8, 2);
        assert_eq!(chains(&chosen), vec![vec![0], vec![0, 0]]);
        let off = world.warps.gates()[0].pos.distance(chosen[0].far.translation);
        assert!(off > 200.0 && chosen[1].pull > PULL && chosen[1].pull >= off * PULL_FAR, "{off} {}", chosen[1].pull);
        assert_eq!(chosen[0].pull, PULL);
    }

    #[test]
    fn an_end_seen_only_in_part_or_only_aiming_still_has_its_picture() {
        // An end 6 m ahead with a wall a metre before it: its middle and its
        // corners are hidden from the eye, but a gap in the wall 30 cm wide,
        // to one side of the middle, shows a strip of it. It's in sight, and
        // has its picture; with the gap walled up it's not.
        let sheet = |x0: f32, x1: f32| {
            let c = [Vec3::new(x0, 0.0, 1.0), Vec3::new(x1, 0.0, 1.0), Vec3::new(x1, 3.0, 1.0), Vec3::new(x0, 3.0, 1.0)];
            vec![[c[0], c[1], c[2]], [c[0], c[2], c[3]]]
        };
        let pair = [(door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(40.0, 1.1, 0.0), Vec3::Z))];
        let eye = Transform::from_xyz(0.0, 1.1, 6.0).looking_to(Vec3::NEG_Z, Vec3::Y);
        let gapped = [sheet(-3.0, 0.15), sheet(0.45, 3.0)].concat();
        let mut world = warped(gapped.clone(), &pair);
        // (As it was looked for before: the middle and the corners, hidden.)
        let g = world.warps.gates()[0];
        for (x, y) in [(0.0, 0.0), (-0.9, -0.9), (0.9, -0.9), (0.9, 0.9), (-0.9, 0.9)] {
            assert!(!world.clear(eye.translation, g.out(Vec3::new(x * g.half.x, y * g.half.y, 0.0))), "{x} {y}");
        }
        assert_eq!(chains(&views(&mut world, &eye, 8, 1)), vec![vec![0]]);
        let mut world = warped([gapped, sheet(0.15, 0.45)].concat(), &pair);
        assert!(views(&mut world, &eye, 8, 1).is_empty());
        // One 300 m off is too small on the screen for a picture; aiming,
        // the view a quarter as wide, it's as big on it as one 75 m off,
        // and has one.
        let pair = [(door(Vec3::new(0.0, 1.1, -300.0), Vec3::Z), door(Vec3::new(40.0, 1.1, 0.0), Vec3::Z))];
        let mut world = warped(Vec::new(), &pair);
        assert!(views(&mut world, &eye, 8, 1).is_empty());
        let aiming = PerspectiveProjection { fov: 2.0 * ((35f32.to_radians()).tan() / 4.0).atan(), ..lens70() };
        let chosen = choose(&mut world, &eye, &aiming, &aiming.compute_frustum(&GlobalTransform::from(eye)), 8, 1, false).0;
        assert_eq!(chains(&chosen), vec![vec![0]]);
        assert!((smallest(lens(&PerspectiveProjection { fov: 85f32.to_radians(), aspect_ratio: 16.0 / 9.0, ..default() })) / SMALLEST - 1.0).abs() < 1e-3);
    }

    #[test]
    fn an_end_just_come_out_of_is_not_in_sight_looking_away_from_it() {
        // Just out of the end behind (3 cm in front of it), walking on into
        // the corridor: the frustum takes it in, but it's behind the eye.
        let (mut world, _) = facing_pair();
        let eye = Transform::from_xyz(0.1, 1.6, 3.5 - 0.03).looking_to(Vec3::NEG_Z, Vec3::Y);
        let p = lens70();
        let behind = world.warps.gates()[1];
        assert!(in_sight(&mut world, eye.translation, 1, &behind, &p.compute_frustum(&GlobalTransform::from(eye))));
        let chosen = views(&mut world, &eye, 8, 1);
        assert_eq!(chains(&chosen), vec![vec![0]]);
        // Turned round to face it, it's in sight, right up against the eye.
        let back = Transform::from_translation(eye.translation).looking_to(Vec3::Z, Vec3::Y);
        assert_eq!(chains(&views(&mut world, &back, 8, 1)), vec![vec![1]]);
        assert_eq!(views(&mut world, &back, 8, 1)[0].worth, f32::MAX);
    }

    #[test]
    fn a_far_doorway_down_a_corridor_loses_to_another_end_near_the_eye() {
        // The corridor, and another pair's end ahead to the right, nearer
        // and bigger on the screen, its twin far off facing away.
        let (_, eye) = facing_pair();
        let near = door(Vec3::new(1.2, 1.1, -2.0), Vec3::Z);
        let off = door(Vec3::new(50.0, 1.1, 50.0), Vec3::X);
        let mut world = warped(Vec::new(), &[(door(Vec3::new(0.0, 1.1, -3.5), Vec3::Z), door(Vec3::new(0.0, 1.1, 3.5), Vec3::NEG_Z)), (near, off)]);
        let two = views(&mut world, &eye, 2, 4);
        assert_eq!(chains(&two), vec![vec![2], vec![0]], "{:?}", two.iter().map(|v| v.worth).collect::<Vec<_>>());
        // More, and the corridor goes on after them.
        let more = chains(&views(&mut world, &eye, 8, 4));
        assert!(more.len() > 3 && more[..2] == chains(&two) && more.contains(&vec![0, 0]), "{more:?}");
    }

    #[test]
    fn one_warp_deep_the_ends_in_sight_are_chosen_as_they_always_were() {
        // Ends about the eye, some facing it, one edge on, one behind a
        // wall, one behind the eye, one far off; the eye moved about.
        let at = |x: f32, z: f32| Vec3::new(x, 1.1, z);
        let pairs = [
            (door(at(0.0, -4.0), Vec3::Z), door(at(-6.0, 6.0), Vec3::X)),
            (door(at(3.0, -6.0), Vec3::NEG_X), door(at(9.0, 0.0), Vec3::Z)),
            (door(at(-3.0, -9.0), Vec3::Z), door(at(0.0, 5.0), Vec3::NEG_Z)),
            (door(at(-1.0, -60.0), Vec3::Z), door(at(4.0, -12.0), Vec3::new(-1.0, 0.0, 1.0))),
        ];
        let (p, q, r, s) = (Vec3::new(-6.0, -1.0, -7.0), Vec3::new(-1.5, -1.0, -7.0), Vec3::new(-1.5, 5.0, -7.0), Vec3::new(-6.0, 5.0, -7.0));
        let mut world = warped(vec![[p, q, r], [p, r, s]], &pairs);
        let eyes = [Vec3::new(0.0, 1.6, 0.0), Vec3::new(1.0, 1.5, -1.0), Vec3::new(-0.5, 1.7, 2.0), Vec3::new(0.2, 1.2, -3.9)];
        let mut differ = false;
        for (k, at) in eyes.into_iter().enumerate() {
            let eye = Transform::from_translation(at).looking_to(Vec3::new(0.1 * k as f32, -0.05, -1.0), Vec3::Y);
            let p = lens70();
            let frustum = p.compute_frustum(&GlobalTransform::from(eye));
            for budget in 1..=4 {
                // As it was: the ends seen, heaviest first, so many of them.
                let mut seen: Vec<(Entity, u32, f32)> = Vec::new();
                for i in 0..world.warps.gates().len() as u32 {
                    let g = world.warps.gates()[i as usize];
                    let w = weight(&g, at);
                    if world.warps.open(i) && w >= SMALLEST && in_sight(&mut world, at, i, &g, &frustum) {
                        seen.push((entity_of(&g).unwrap(), i, w));
                    }
                }
                seen.sort_by(|a, b| b.2.total_cmp(&a.2));
                seen.truncate(budget);
                let one = views(&mut world, &eye, budget, 1);
                assert_eq!(one.iter().map(|v| (v.chain.last(), v.gate, v.worth)).collect::<Vec<_>>(), seen, "{k} {budget}");
                for v in &one {
                    let (g, exit) = (world.warps.gates()[v.gate as usize], world.warps.gates()[world.warps.gates()[v.gate as usize].twin as usize]);
                    let far = beyond(&world.warps.map(v.gate), &eye);
                    assert!(v.far == far && v.clip == clip_plane(&far, &exit, g.local(at).z > 0.0) && v.scale == blown(g.local(at).z, least(&p)) && v.pull == PULL && v.eye == g.local(at) && v.from.is_none());
                }
                differ |= views(&mut world, &eye, budget, 4).len() > one.len();
            }
        }
        // (And deeper, there was more to see.)
        assert!(differ);
    }

    #[test]
    fn a_point_seen_through_two_warps_is_on_the_screen_where_the_line_to_it_through_them_is() {
        // Into an end ahead, out of one far off facing east; in front of
        // that, a second pair's end facing back, whose twin faces south.
        let pairs = [
            (door(Vec3::new(0.0, 1.1, -4.0), Vec3::Z), door(Vec3::new(20.0, 1.3, 0.0), Vec3::X)),
            (door(Vec3::new(26.0, 1.0, 0.5), Vec3::NEG_X), door(Vec3::new(-3.0, 1.1, 40.0), Vec3::new(0.3, 0.0, 1.0))),
        ];
        let mut world = warped(Vec::new(), &pairs);
        let eye = Transform::from_xyz(0.3, 1.5, 0.0).looking_to(Vec3::new(0.05, -0.02, -1.0), Vec3::Y);
        let chosen = views(&mut world, &eye, 4, 3);
        assert_eq!(chains(&chosen), vec![vec![0], vec![0, 2]]);
        let deep = &chosen[1];
        let p = lens70();
        let lens = lens(&p);
        let middle = deep.seen.iter().copied().sum::<Vec2>() / deep.seen.len() as f32;
        for s in std::iter::once(middle).chain(deep.seen.iter().map(|c| middle.lerp(*c, 0.9))) {
            // The line from the eye through that point of the screen,
            // followed through the warps: through both ends, and on.
            let d = eye.rotation * Vec3::new(s.x * lens.x, s.y * lens.y, -1.0);
            let legs = world.warps.legs(eye.translation, eye.translation + d.normalize() * 60.0);
            assert_eq!(legs.passed(), 2, "{s}");
            // Where it goes on to, beyond the second's twin: just there on
            // the screen of the camera looking through both, and drawn.
            let x = legs.last().at(0.5);
            assert!(world.warps.gates()[3].front(x) > 0.0);
            assert!(on_screen(&deep.far, x).distance(s) < 1e-3, "{s} {}", on_screen(&deep.far, x));
            assert!(kept(&deep.far, deep.clip, x));
        }
        // (And the camera's the eye taken through the one, then the other.)
        let twice = beyond(&world.warps.map(2), &beyond(&world.warps.map(0), &eye));
        assert!(deep.far.translation.distance(twice.translation) < 1e-4 && deep.far.rotation.angle_between(twice.rotation) < 1e-4);
    }

    #[test]
    fn only_ends_seen_through_the_opening_beyond_it_get_views_of_their_own() {
        // Into an end ahead, out of one facing east at x 20: its camera
        // looks east from x 16, and sees what's beyond x 20 through it.
        let way = (door(Vec3::new(0.0, 1.1, -4.0), Vec3::Z), door(Vec3::new(20.0, 1.1, 0.0), Vec3::X));
        let eye = Transform::from_xyz(0.0, 1.6, 0.0).looking_to(Vec3::NEG_Z, Vec3::Y);
        // (The other end of the pair tried, out of everyone's sight.)
        let far = door(Vec3::new(30.0, 1.1, 40.0), Vec3::Z);
        let deeper = |other: Gate, closed: bool, tris: Vec<[Vec3; 3]>| {
            let mut world = warped(tris, &[way, (far, other)]);
            if closed {
                let mut gates = world.warps.gates().to_vec();
                gates[3].open = false;
                world.warps.set(gates);
            }
            chains(&views(&mut world, &eye, 8, 3))
        };
        let wall = |x: f32| {
            let (p, q, r, s) = (Vec3::new(x, -1.0, -5.0), Vec3::new(x, -1.0, 5.0), Vec3::new(x, 5.0, 5.0), Vec3::new(x, 5.0, -5.0));
            vec![[p, q, r], [p, r, s]]
        };
        let ahead = door(Vec3::new(28.0, 1.1, 0.3), Vec3::NEG_X);
        // Seen through it, facing it or not: a view of its own.
        assert_eq!(deeper(ahead, false, Vec::new()), vec![vec![0], vec![0, 3]]);
        assert_eq!(deeper(door(Vec3::new(28.0, 1.1, 0.3), Vec3::X), false, Vec::new()), vec![vec![0], vec![0, 3]]);
        // Beyond it but off to the side, out of the opening's sight; this
        // side of it; closed; behind a wall: none.
        assert_eq!(deeper(door(Vec3::new(30.0, 1.1, 15.0), Vec3::NEG_X), false, Vec::new()), vec![vec![0]]);
        assert_eq!(deeper(door(Vec3::new(18.0, 1.1, 0.0), Vec3::NEG_X), false, Vec::new()), vec![vec![0]]);
        assert_eq!(deeper(ahead, true, Vec::new()), vec![vec![0]]);
        assert_eq!(deeper(ahead, false, wall(24.0)), vec![vec![0]]);
        // (A wall behind it hides nothing.)
        assert_eq!(deeper(ahead, false, wall(32.0)), vec![vec![0], vec![0, 3]]);
        // Across the twin's plane, half through its opening: only what's
        // beyond the plane is seen.
        let across = Gate::new(Vec3::new(20.3, 1.1, 0.0), facing(Vec3::new(-1.0, 0.0, 1.0).normalize(), Vec3::Y, Vec3::NEG_Z), DOOR);
        let mut world = warped(Vec::new(), &[way, (far, across)]);
        let chosen = views(&mut world, &eye, 8, 3);
        assert_eq!(chains(&chosen), vec![vec![0], vec![0, 3]]);
        // (Where it's seen, on the screen of the camera looking through the
        // first: on it, beyond the plane, every corner.)
        let (seen, from, lens) = (&chosen[1].seen, chosen[0].far, lens(&lens70()));
        for s in seen {
            let d = from.rotation * Vec3::new(s.x * lens.x, s.y * lens.y, -1.0);
            let on = from.translation + d * along(&across, from.translation, d).unwrap();
            assert!(on.x > 20.0 && across.local(on).abs().max_element() < 1.2, "{s} {on}");
        }
    }

    /// The live views by depth, each with its slot and the slot whose
    /// picture it's seen in.
    fn live(w: &World) -> Vec<(usize, usize, Option<usize>)> {
        w.resource::<Plan>().live.iter().map(|l| (l.depth, l.slot, l.viewer)).collect()
    }

    #[test]
    fn a_picture_seen_in_another_is_seen_by_that_ones_camera_whatever_its_slot() {
        // The corridor two deep; then another pair's end opens nearer the
        // eye, worth more, and takes the next free camera.
        let eye = Transform::from_xyz(0.1, 1.6, 0.0).looking_to(Vec3::NEG_Z, Vec3::Y);
        let (mut w, _) = yard(eye, 8);
        w.resource_mut::<ViewSettings>().depth = 2;
        let shut = |g: Gate| Gate { open: false, ..g };
        let corridor = (door(Vec3::new(0.0, 1.1, -3.5), Vec3::Z), door(Vec3::new(0.0, 1.1, 3.5), Vec3::NEG_Z));
        let e = ends(&mut w, &[corridor, (shut(door(Vec3::new(1.2, 1.1, -2.0), Vec3::Z)), shut(door(Vec3::new(50.0, 1.1, 50.0), Vec3::X)))]);
        for _ in 0..WARM + 1 {
            frame(&mut w);
        }
        assert_eq!(live(&w), vec![(1, 0, None), (2, 1, Some(0))]);
        let mut gates = w.resource::<CollisionWorld>().warps.gates().to_vec();
        gates[2].open = true;
        w.resource_mut::<CollisionWorld>().warps.set(gates);
        frame(&mut w);
        // Each kept its camera: the corridor's second doorway's picture is
        // still the first doorway's camera's to see.
        let mut now = live(&w);
        now.sort();
        assert!(now.contains(&(1, 0, None)) && now.contains(&(2, 1, Some(0))) && now.contains(&(1, 2, None)), "{now:?}");
        let picture = w.resource::<Slots>().slots[1].shown.unwrap();
        assert_eq!(w.get::<RenderLayers>(picture), Some(&RenderLayers::layer(PEEK_LAYER)));
        assert_eq!(w.get::<ChildOf>(picture).map(ChildOf::parent), Some(e[0]));
    }

    #[test]
    fn views_seen_in_pictures_get_cameras_drawn_before_them_and_pictures_only_they_see() {
        let eye = Transform::from_xyz(0.1, 1.6, 0.0).looking_to(Vec3::NEG_Z, Vec3::Y);
        let (mut w, _) = yard(eye, 8);
        w.resource_mut::<ViewSettings>().depth = 3;
        let [a, b] = ends(&mut w, &[(door(Vec3::new(0.0, 1.1, -3.5), Vec3::Z), door(Vec3::new(0.0, 1.1, 3.5), Vec3::NEG_Z))])[..] else { panic!() };
        for _ in 0..WARM + 1 {
            frame(&mut w);
        }
        // Three deep down the corridor, each in the picture of the one
        // before, on cameras drawn deepest first.
        assert_eq!(live(&w), vec![(1, 0, None), (2, 1, Some(0)), (3, 2, Some(1))]);
        assert_eq!(w.resource::<Plan>().depths(), vec![1, 1, 1]);
        let orders: Vec<(usize, isize, bool)> = w.query::<(&Peek, &Camera)>().iter(&w).map(|(p, c)| (p.slot, c.order, c.is_active)).collect();
        let order = |k: usize| orders.iter().find(|o| o.0 == k).unwrap().1;
        assert!(orders.iter().all(|o| o.2) && order(0) == -1 && order(1) < order(0) && order(2) < order(1), "{orders:?}");
        assert_eq!(w.resource::<Eyes>().0.len(), 3);
        // The main camera's picture on the end as it was; the deeper
        // ones on the same end, each seen by the camera it's seen from.
        let main_picture = w.get::<Pictured>(a).unwrap().0;
        assert_eq!(w.get::<RenderLayers>(main_picture), Some(&RenderLayers::layer(FIRST_LAYER)));
        for k in 1..3 {
            let slot = &w.resource::<Slots>().slots[k];
            let (picture, look) = (slot.shown.expect("a picture"), slot.look.clone());
            assert_eq!(w.get::<ChildOf>(picture).map(ChildOf::parent), Some(a));
            assert_eq!(w.get::<RenderLayers>(picture), Some(&RenderLayers::layer(PEEK_LAYER + k - 1)));
            assert_eq!(w.get::<Visibility>(picture), Some(&Visibility::Inherited));
            assert_eq!(w.get::<MeshMaterial3d<PictureLook>>(picture).map(|m| m.0.clone()), Some(look));
        }
        assert!(w.resource::<Slots>().slots[0].shown.is_none() && w.get::<Pictured>(b).is_none());
        // One deep: the others not drawn, their pictures hidden.
        w.resource_mut::<ViewSettings>().depth = 1;
        frame(&mut w);
        assert_eq!(live(&w), vec![(1, 0, None)]);
        let deeper: Vec<Entity> = w.resource::<Slots>().slots[1..].iter().filter_map(|s| s.shown).collect();
        assert!(deeper.len() == 2 && deeper.iter().all(|p| w.get::<Visibility>(*p) == Some(&Visibility::Hidden)));
        assert_eq!(cameras(&mut w).iter().filter(|c| c.0).count(), 1);
        // The pair taken away, with the pictures on its ends; then another
        // put up: pictures made again for the cameras there were.
        w.resource_mut::<ViewSettings>().depth = 3;
        w.despawn(a);
        w.despawn(b);
        w.insert_resource(CollisionWorld::default());
        frame(&mut w);
        assert!(live(&w).is_empty() && deeper.iter().all(|p| w.get_entity(*p).is_err()));
        let [c, _] = ends(&mut w, &[(door(Vec3::new(0.3, 1.1, -3.0), Vec3::Z), door(Vec3::new(0.3, 1.1, 4.0), Vec3::NEG_Z))])[..] else { panic!() };
        frame(&mut w);
        frame(&mut w);
        assert_eq!(live(&w), vec![(1, 0, None), (2, 1, Some(0)), (3, 2, Some(1))]);
        assert!(w.resource::<Slots>().slots[1..].iter().all(|s| s.shown.is_some_and(|p| w.get::<ChildOf>(p).map(ChildOf::parent) == Some(c))));
        // No pictures wanted: the cameras gone, and their pictures.
        let pictures: Vec<Entity> = w.resource::<Slots>().slots.iter().filter_map(|s| s.shown).collect();
        w.resource_mut::<ViewSettings>().views = 0;
        frame(&mut w);
        assert!(cameras(&mut w).is_empty() && pictures.iter().all(|p| w.get_entity(*p).is_err()));
    }

    #[test]
    fn an_ends_flat_look_is_left_to_the_cameras_that_show_no_picture_on_it() {
        let peek = |k: usize| RenderLayers::layer(PEEK_LAYER + k);
        // No picture on it: everyone's; on the main camera's alone: the others'.
        assert_eq!(flat_layers(false, &[], 3), None);
        assert_eq!(flat_layers(true, &[], 3), Some(RenderLayers::layer(AWAY_LAYER)));
        // Its picture seen by the cameras in slots 0 and 2 too: not theirs.
        let l = flat_layers(true, &[0, 2], 3).unwrap();
        assert!(!l.intersects(&peek(0)) && !l.intersects(&peek(2)) && !l.intersects(&RenderLayers::layer(FIRST_LAYER)) && !l.intersects(&RenderLayers::layer(AWAY_LAYER)));
        assert!(l.intersects(&peek(1)) && l.intersects(&RenderLayers::layer(FLAT_LAYER)));
        // Not the main camera's: the main camera sees it.
        assert!(flat_layers(false, &[1], 3).unwrap().intersects(&RenderLayers::layer(FIRST_LAYER)));
        // Down the corridor three deep: the near end's flat look isn't seen
        // by the main camera or the two cameras showing pictures on it, but
        // by the deepest (whose picture shows it flat) and the onlookers.
        let eye = Transform::from_xyz(0.1, 1.6, 0.0).looking_to(Vec3::NEG_Z, Vec3::Y);
        let (mut w, _) = yard(eye, 8);
        (w.resource_mut::<ViewSettings>().depth, w.resource_mut::<ViewSettings>().endless) = (3, false);
        let [a, _] = ends(&mut w, &[(door(Vec3::new(0.0, 1.1, -3.5), Vec3::Z), door(Vec3::new(0.0, 1.1, 3.5), Vec3::NEG_Z))])[..] else { panic!() };
        for _ in 0..WARM + 2 {
            frame(&mut w);
        }
        assert_eq!(live(&w), vec![(1, 0, None), (2, 1, Some(0)), (3, 2, Some(1))]);
        let surface = w.get::<Children>(a).unwrap().iter().find(|c| w.get::<Surface>(*c).is_some()).unwrap();
        let l = w.get::<RenderLayers>(surface).unwrap().clone();
        assert!(!l.intersects(&RenderLayers::from_layers(&[0, FIRST_LAYER, AWAY_LAYER, PEEK_LAYER, PEEK_LAYER + 1])), "{l:?}");
        assert!(l.intersects(&peek(2)) && l.intersects(&RenderLayers::layer(FLAT_LAYER)), "{l:?}");
    }

    /// The corridor one deep (the end ahead seen again in its own picture)
    /// and the pictures kept for what's left of it, the view through the
    /// end ahead drawn the frame before into `image` by a camera at `at`.
    fn kept_corridor(at: impl Fn(&View) -> Transform, image: &Handle<Image>) -> (CollisionWorld, Transform, Vec<View>, Vec<Kept>) {
        let (mut world, eye) = facing_pair();
        let p = lens70();
        let (chosen, left) = choose(&mut world, &eye, &p, &p.compute_frustum(&GlobalTransform::from(eye)), 8, 1, true);
        assert_eq!((chains(&chosen), chains(&left)), (vec![vec![0]], vec![vec![0, 0]]));
        let drawn = vec![Drawn { chain: chosen[0].chain, image: image.clone(), at: at(&chosen[0]), lens: p.get_clip_from_view() }];
        let kept = super::kept(&world.warps, &chosen, &[Some(chosen[0].chain)], left, &drawn);
        (world, eye, chosen, kept)
    }

    /// A picture's handle, told apart from others by `k`.
    fn picture(k: u128) -> Handle<Image> {
        Handle::Uuid(bevy::asset::uuid::Uuid::from_u128(k + 1), std::marker::PhantomData)
    }

    #[test]
    fn a_picture_kept_from_the_frame_before_lays_the_far_ends_opening_on_the_end() {
        let (world, eye, chosen, kept) = kept_corridor(|v| v.far, &picture(0));
        // On the end ahead as the camera through it sees it, seen by that
        // camera alone, from what it drew.
        assert_eq!(kept.len(), 1);
        let k = &kept[0];
        assert!(k.end == id(0) && k.viewer == Some(0) && k.depth == 2 && k.image == picture(0) && k.pull >= PULL, "{k:?}");
        // Each corner of the end, taken from where that camera saw the
        // matching corner of the twin it looks out of: which is where the
        // main eye sees the end (the doorway it looks through, laid onto
        // the next one down), not where that camera sees the end (the next
        // doorway itself: the picture would only ever show itself again).
        let g = world.warps.gates()[0];
        for c in g.corners() {
            let was = k.earlier * c.extend(1.0);
            let at = was.truncate().truncate() / was.w;
            assert!(was.w > 0.0 && at.distance(on_screen(&eye, c)) < 1e-4, "{c} {at} {}", on_screen(&eye, c));
            assert!(at.distance(on_screen(&chosen[0].far, c)) > 0.1);
        }
        // The camera moved since: where it was then, not where it is now.
        let then = |v: &View| v.far * Transform::from_xyz(0.2, -0.1, 0.3);
        let (_, _, chosen, kept) = kept_corridor(then, &picture(0));
        let c = world.warps.gates()[0].corners()[1];
        let was = kept[0].earlier * c.extend(1.0);
        let twin = world.warps.map(0).point(c);
        assert!((was.truncate().truncate() / was.w).distance(on_screen(&then(&chosen[0]), twin)) < 1e-4);
    }

    #[test]
    fn a_kept_picture_is_from_the_nearest_camera_that_looked_out_of_the_twin_from_the_same_face() {
        let (mut world, eye) = facing_pair();
        let p = lens70();
        let (chosen, left) = choose(&mut world, &eye, &p, &p.compute_frustum(&GlobalTransform::from(eye)), 8, 1, true);
        let given = [Some(chosen[0].chain)];
        let drawn = |chain: Chain, z: f32, k: u128| Drawn { chain, image: picture(k), at: Transform::from_xyz(0.1, 1.6, z), lens: p.get_clip_from_view() };
        // (The view wanted looks out of the twin, at z 3.5, from z 14.)
        let wanted = left[0].far.translation.z;
        assert!((wanted - 14.0).abs() < 1e-3, "{wanted}");
        let (through, other) = (chosen[0].chain, Chain::of(id(1)));
        let from = |d: Vec<Drawn>| super::kept(&world.warps, &chosen, &given, left.clone(), &d).first().map(|k| k.image.clone());
        // Out of the twin, the nearest; not one through the other end, nor
        // one on the twin's other face, however near.
        assert_eq!(from(vec![drawn(through, 30.0, 0), drawn(through, 12.0, 1), drawn(through, 7.0, 2)]), Some(picture(1)));
        assert_eq!(from(vec![drawn(other, 14.0, 0), drawn(through, 3.0, 1), drawn(through, 20.0, 2)]), Some(picture(2)));
        assert_eq!(from(vec![drawn(other, 14.0, 0), drawn(through, 3.0, 1)]), None);
        assert_eq!(from(Vec::new()), None);
    }

    /// The picture each camera looking through warps draws into, by slot.
    fn targets(w: &mut World) -> Vec<(usize, Handle<Image>)> {
        let mut t: Vec<(usize, Handle<Image>)> = (w.query::<(&Peek, &RenderTarget)>().iter(w))
            .filter_map(|(p, t)| match t {
                RenderTarget::Image(i) => Some((p.slot, i.handle.clone())),
                _ => None,
            })
            .collect();
        t.sort_by_key(|t| t.0);
        t
    }

    #[test]
    fn where_the_views_run_out_ends_show_pictures_kept_from_the_frame_before_never_one_being_drawn_into() {
        // The corridor one deep, with pictures kept.
        let eye = Transform::from_xyz(0.1, 1.6, 0.0).looking_to(Vec3::NEG_Z, Vec3::Y);
        let (mut w, _) = yard(eye, 8);
        (w.resource_mut::<ViewSettings>().depth, w.resource_mut::<ViewSettings>().endless) = (1, true);
        let [a, _] = ends(&mut w, &[(door(Vec3::new(0.0, 1.1, -3.5), Vec3::Z), door(Vec3::new(0.0, 1.1, 3.5), Vec3::NEG_Z))])[..] else { panic!() };
        // (Nothing kept the first frames: nothing worth keeping drawn yet.)
        for _ in 0..WARM + 1 {
            frame(&mut w);
            assert!(w.resource::<Plan>().kept.is_empty());
        }
        let mut drew = Vec::new();
        for _ in 0..4 {
            frame(&mut w);
            drew.push(targets(&mut w)[0].1.clone());
        }
        assert_eq!((live(&w), w.resource::<Plan>().kept()), (vec![(1, 0, None)], vec![0, 1]));
        // The camera draws into one picture, then the other.
        assert!(drew[0] != drew[1] && drew[0] == drew[2] && drew[1] == drew[3]);
        // Kept on the end ahead, seen by that camera alone, showing what it
        // drew the frame before: not what any camera draws into now.
        let (quad, look) = w.resource::<Slots>().keeping[0].clone();
        assert_eq!(w.get::<ChildOf>(quad).map(ChildOf::parent), Some(a));
        assert_eq!(w.get::<RenderLayers>(quad), Some(&RenderLayers::layer(PEEK_LAYER)));
        assert_eq!(w.get::<Visibility>(quad), Some(&Visibility::Inherited));
        assert_eq!(w.get::<MeshMaterial3d<PictureLook>>(quad).map(|m| m.0.clone()), Some(look.clone()));
        let shown = w.resource::<Assets<PictureLook>>().get(&look).unwrap().clone();
        assert!(shown.how.z == 1.0 && shown.picture == drew[2] && targets(&mut w).iter().all(|t| t.1 != shown.picture));
        // That camera doesn't see the end's flat look under it; the main
        // camera has its own picture on it.
        let surface = w.get::<Children>(a).unwrap().iter().find(|c| w.get::<Surface>(*c).is_some()).unwrap();
        assert!(!w.get::<RenderLayers>(surface).unwrap().intersects(&RenderLayers::from_layers(&[0, FIRST_LAYER, PEEK_LAYER, AWAY_LAYER])));
        // None kept: the quads gone, one picture a camera drawn into as
        // before, the flat look back for the others.
        w.resource_mut::<ViewSettings>().endless = false;
        frame(&mut w);
        assert!(w.get_entity(quad).is_err() && w.resource::<Plan>().kept.is_empty() && w.resource::<Slots>().slots.iter().all(|s| s.spare.is_none()));
        let once = targets(&mut w);
        frame(&mut w);
        assert_eq!(targets(&mut w), once);
        assert_eq!(w.get::<RenderLayers>(surface), Some(&RenderLayers::layer(AWAY_LAYER)));
    }
}
