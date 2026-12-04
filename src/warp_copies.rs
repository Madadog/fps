//! Things part-way through a warp, drawn at both ends: as if the two ends
//! were one doorway, the part of a thing that hasn't gone into the end it
//! stands across (the near end) is seen there, and the part that has is
//! seen coming out of the other (the far end), and nothing of it behind
//! either end's plane. (Where it *is* doesn't change: it's on the side its
//! middle is, all of it, and goes through whole: see
//! [`crate::procedural::warp`].)
//!
//! A thing stands across an open end when its middle (the point that says
//! which side it's on: a prop's or a vehicle's centre of mass, a body's
//! middle, a seated rider's vehicle's, each of a centipede's segments its
//! own) is in front of the end's rectangle, or near it, and no further
//! from its plane than the thing reaches ([`across`]); the nearest such
//! end, if there are several. A one-way pair's closed end is crossed as if
//! it weren't there, so nothing stands across one, but for what's just
//! come out of it: that's across it until it's clear of it, its part not
//! yet out still seen going into the open end.
//!
//! Each part of such a thing near enough the end's plane is drawn twice,
//! by copies of it ([`Double`]: the same mesh, its look made over as a
//! [`CutLook`] or a [`CutPropLook`], `assets/shaders/warp_cut.wesl`): one
//! where it is, cut away behind the near end's plane; one taken through
//! the warp ([`Warps::map`]), cut away behind the far end's (in the shadow
//! passes too: `warp_cut_prepass.wesl`). The part itself isn't drawn
//! meanwhile (on no render layer: [`Doubles::hidden`] has the ones it was
//! on); nothing else of it is touched, so when its copies go it's drawn
//! as it was. The copies are made a little before the part reaches the
//! plane (further ahead the faster it goes) and the part hidden only once
//! they're ready to draw: a few frames on ([`READY`]: a look or a copy made
//! fresh isn't drawn at once), and once the render world has what draws
//! them (the first time a look's cut, that's made while the game goes on,
//! and may take a while: [`Readiness`]). Till then the part's drawn whole,
//! where it is, as it was before.
//!
//! The copies are pictures and nothing more: nothing meets them, nothing
//! sees them but the cameras, nothing keeps them. Each frame, once the
//! transforms are worked out and before what's seen is, they're put where
//! the parts and the ends are now (an end may be moving), shown as the
//! parts are, with the meshes and looks the parts have now (a hit's flash,
//! a lamp come on); a part gone, or no longer near an end, takes its copies
//! with it. With no warps, nothing's done.
//!
//! The player's body is on its own render layer ([`BODY_LAYER`]), which the
//! main camera doesn't see in first person: its eye's in the body. Its
//! copies are seen as the body would be, by the main camera too (an arm
//! reaching out of the other end), but each by no camera whose eye is in
//! it: the main one, or one looking through a warp from where the eye
//! would be beyond it (looking through the near end from inside the body,
//! the far copy's there; with the eye through already, looking back through
//! the far end, the near copy and the rest of the body are). While the eye's
//! through an end and a camera's looking back at the body from inside it,
//! the parts of the body not hidden for copies are kept from that one too.
//! See [`seen_by`].

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use bevy::asset::AssetEventSystems;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::math::Affine3A;
use bevy::mesh::{MeshTag, MeshVertexBufferLayoutRef};
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline, SpecializedMaterialPipelineCache};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, PipelineCache, RenderPipelineDescriptor, SpecializedMeshPipelineError};
use bevy::render::sync_world::MainEntity;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::ShaderRef;
use bevy::transform::TransformSystems;

use crate::MainCamera;
use crate::collision::CollisionWorld;
use crate::enemies::{Creature, Species};
use crate::facing::{self, FacingLook};
use crate::models::{Avatar, BODY_LAYER, Onlookers, Rig};
use crate::player::Player;
use crate::player_sprite::PlayerSprite;
use crate::procedural::warp::{Gate, Map, Warps};
use crate::prop_looks::PropMaterial;
use crate::props::{Prop, Props};
use crate::ragdoll::Ragdolls;
use crate::vehicles::{Driving, Ride};
use crate::warp_view::{AWAY_LAYER, Peek, SKY_LAYER};

/// What a part of a thing part-way through a warp is drawn with at one end:
/// its own look (the standard material), cut away behind that end's plane.
pub type CutLook = ExtendedMaterial<StandardMaterial, Cut>;

/// A prop's look ([`PropMaterial`]: its stuff, its tiles) cut so.
pub type CutPropLook = ExtendedMaterial<StandardMaterial, CutTiles>;

/// Where a [`CutLook`] is cut: what's at `p` is drawn where
/// `plane.xyz · p + plane.w` is above nought; and whether it's a picture
/// standing in the world (`sheet.x` 1: its back is seen as its front, not as
/// its inside: see `assets/shaders/warp_cut.wesl`). It's turned to face each
/// camera if the part it's a copy of is ([`crate::facing`]).
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Cut {
    #[uniform(200)]
    pub plane: Vec4,
    #[uniform(201)]
    pub sheet: Vec4,
}

impl MaterialExtension for Cut {
    fn vertex_shader() -> ShaderRef {
        facing::SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/warp_cut.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "shaders/warp_cut_prepass.wesl".into()
    }
}

/// A [`CutPropLook`]'s tiles (as the prop's own look has them, see
/// [`crate::prop_looks::PropTiles`]) and where it's cut (as [`Cut`]).
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct CutTiles {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    pub tiles: Handle<Image>,
    #[uniform(200)]
    pub plane: Vec4,
}

impl MaterialExtension for CutTiles {
    fn fragment_shader() -> ShaderRef {
        "shaders/warp_cut.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "shaders/warp_cut_prepass.wesl".into()
    }

    // (The tiles taken as the props' own shader takes them.)
    fn specialize(_: &MaterialExtensionPipeline, descriptor: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: MaterialExtensionKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment.shader_defs.push("CUT_TILES".into());
        }
        Ok(())
    }
}

/// Whether things part-way through warps are drawn at both ends (else as
/// before: whole, where their middles are).
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct CopySettings {
    pub on: bool,
}

impl Default for CopySettings {
    fn default() -> Self {
        CopySettings { on: true }
    }
}

/// A copy of a part of a thing part-way through a warp: of the part `of`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Double {
    pub of: Entity,
}

/// How many frames a part's copies are drawn before the part itself is
/// hidden (a copy, or a look, made fresh may not be drawn at once).
pub const READY: u32 = 3;

/// How much further ahead (m) than a part reaches it's copied: so much, and
/// as far as it goes in this long (s).
const AHEAD: (f32, f32) = (0.5, 0.3);

/// A middle this far (m) off an end's rectangle, beside it, still counts as
/// in front of it.
const NEAR: f32 = 0.15;

/// How far (m) from its middle each kind of thing reaches (a prop by its own
/// size): a creature, a centipede's segment, the player's body (with the
/// board or the glider), a vehicle (a helicopter's blades).
const CREATURE: f32 = 3.0;
const SEGMENT: f32 = 1.0;
const BODY: f32 = 2.6;
const VEHICLE: f32 = 7.5;

/// A camera this near (m) where the eye is in the player's body, or would be
/// in one of its copies, may be taken to be in it: the nearest such (and any
/// within [`TIE`] of being as near). The two ends of a pair may be no
/// further apart than a wall's thick, and a camera looking through one from
/// the eye no further from it than that.
const INSIDE: f32 = 0.5;

/// How much further (m) than the nearest camera to an eye another may be,
/// and be in it too.
const TIE: f32 = 0.02;

/// A look made over for one end goes once it's gone unused this many frames.
const IDLE: u32 = 300;

/// The parts drawn at both ends, their copies, and what's needed to draw
/// them.
#[derive(Resource, Default)]
pub struct Doubles {
    copies: HashMap<Entity, Copies>,
    /// The parts not drawn themselves while their copies are, and those of
    /// the player's body kept from a camera whose eye is in it: each with
    /// the render layers it was on and those it's on now.
    hidden: HashMap<Entity, Moved>,
    /// The open end each thing (by its first part) stood across last frame:
    /// gone into, or come out of the closed twin of.
    entered: HashMap<Entity, u64>,
    looks: Looks,
    /// How many things stand across ends now, and how long (µs) working
    /// out how they're drawn took this frame (for the log).
    things: usize,
    took: f32,
}

impl Doubles {
    /// How many things stand across ends, how many of their parts are
    /// copied, and how many of those are hidden for their copies.
    pub fn census(&self) -> (usize, usize, usize) {
        (self.things, self.copies.len(), self.hidden.values().filter(|m| m.now == RenderLayers::none()).count())
    }

    /// How long (µs) working out how they're drawn took, the last frame it
    /// was.
    pub fn took(&self) -> f32 {
        self.took
    }

    fn is_empty(&self) -> bool {
        self.copies.is_empty() && self.hidden.is_empty() && self.entered.is_empty()
    }
}

/// A part put on other render layers: those it was on (none: the world's),
/// and those it's on now (none at all: hidden for its copies).
#[derive(Clone, Debug, PartialEq)]
struct Moved {
    was: Option<RenderLayers>,
    now: RenderLayers,
}

/// A part's two copies, each with the end it's cut at (by its
/// [`Gate::id`]: going through, the one cut at the end gone into is cut at
/// it still, as the part comes out of the other, so it goes on as it was);
/// how many frames they've been drawn, and whether they're wanted this
/// frame.
struct Copies {
    ends: [(u64, Entity); 2],
    prop: bool,
    age: u32,
    wanted: bool,
}

impl Copies {
    /// The copies to cut at the ends `near` and `far`, in that order: those
    /// already cut at them, if they are.
    fn at(&mut self, near: u64, far: u64) -> [Entity; 2] {
        let [a, b] = self.ends;
        let [n, f] = if a.0 == near || b.0 == far { [a.1, b.1] } else if b.0 == near || a.0 == far { [b.1, a.1] } else { [a.1, b.1] };
        self.ends = [(near, n), (far, f)];
        [n, f]
    }

    fn entities(&self) -> [Entity; 2] {
        self.ends.map(|e| e.1)
    }
}

/// The looks made over to be cut at the ends, by the look they're made from
/// and the end and side they're cut at; each with where it's cut now and
/// for how many frames it's gone unused.
#[derive(Default)]
struct Looks {
    plain: HashMap<(AssetId<StandardMaterial>, u64, bool), Made<CutLook>>,
    props: HashMap<(AssetId<PropMaterial>, u64, bool), Made<CutPropLook>>,
    facing: HashMap<(AssetId<FacingLook>, u64, bool), Made<CutLook>>,
}

struct Made<M: Asset> {
    handle: Handle<M>,
    plane: Vec4,
    idle: u32,
}

/// The looks of each kind that have changed this frame.
type Altered<'a> = (&'a HashSet<AssetId<StandardMaterial>>, &'a HashSet<AssetId<PropMaterial>>, &'a HashSet<AssetId<FacingLook>>);

/// The looks of each kind there are.
type Originals<'a> = (&'a Assets<StandardMaterial>, &'a Assets<PropMaterial>, &'a Assets<FacingLook>);

/// A part's own look.
#[derive(Clone, PartialEq)]
enum Own {
    Plain(Handle<StandardMaterial>),
    Prop(Handle<PropMaterial>),
    Facing(Handle<FacingLook>),
}

/// A copy's look.
#[derive(Clone)]
enum CopyLook {
    Plain(Handle<CutLook>),
    Prop(Handle<CutPropLook>),
}

pub struct WarpCopiesPlugin;

impl Plugin for WarpCopiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((MaterialPlugin::<CutLook>::default(), MaterialPlugin::<CutPropLook>::default()))
            .init_resource::<CopySettings>()
            .init_resource::<Doubles>()
            .init_resource::<Readiness>()
            .add_systems(
                PostUpdate,
                // (Before the assets' changes are sent on, so the looks made or
                // moved go to be drawn this frame, as do the copies given them.)
                copy.after(TransformSystems::Propagate)
                    .before(AssetEventSystems)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .before(VisibilitySystems::CalculateBounds),
            );
        let readiness = app.world().resource::<Readiness>().clone();
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.insert_resource(readiness).add_systems(Render, drawable.in_set(RenderSystems::Queue));
        }
    }
}

/// Which copies can be drawn, as the render world last found (shared by
/// the two worlds): the game asks after the copies it would hide parts for,
/// the render world says which of them it has the pipelines made to draw
/// in every view they're in (or that are in none).
#[derive(Resource, Clone, Default)]
pub struct Readiness(Arc<Mutex<Ready>>);

#[derive(Default)]
struct Ready {
    asked: Vec<Entity>,
    drawable: HashSet<Entity>,
}

impl Readiness {
    /// Those of the copies last asked after that can be drawn.
    fn drawable(&self) -> HashSet<Entity> {
        self.0.lock().map(|r| r.drawable.clone()).unwrap_or_default()
    }

    /// The copies to ask after from now on.
    fn ask(&self, copies: Vec<Entity>) {
        if let Ok(mut r) = self.0.lock() {
            r.asked = copies;
        }
    }
}

/// In the render world: of the copies asked after, those whose pipelines
/// are made in every view they're specialized for, or that aren't in any.
fn drawable(readiness: Res<Readiness>, specialized: Res<SpecializedMaterialPipelineCache>, pipelines: Res<PipelineCache>) {
    let Ok(mut r) = readiness.0.lock() else { return };
    let asked = std::mem::take(&mut r.asked);
    r.drawable = asked
        .into_iter()
        .filter(|e| specialized.values().filter_map(|view| view.get(&MainEntity::from(*e))).all(|id| pipelines.get_render_pipeline(*id).is_some()))
        .collect();
}

/// The plane an end cuts a copy at, keeping what's on the `side` of it
/// (1: in front, -1: behind), as [`Cut::plane`] has it.
pub fn plane(g: &Gate, side: f32) -> Vec4 {
    let n = g.normal() * side;
    n.extend(-n.dot(g.pos))
}

/// The end a thing whose middle is at `middle`, reaching `reach` from it,
/// stands across (by its place in [`Warps::gates`]): of the open ends whose
/// rectangle (or a little more, [`NEAR`]) it's in front of or behind, no
/// further from the plane than it reaches, the nearest. And a closed end it
/// came out of, if it was across that one's open twin (`entered`, its
/// [`Gate::id`]) last frame.
pub fn across(warps: &Warps, middle: Vec3, reach: f32, entered: Option<u64>) -> Option<u32> {
    let mut best: Option<(u32, f32)> = None;
    for (i, g) in warps.gates().iter().enumerate() {
        let i = i as u32;
        let came_out = || entered.is_some_and(|id| g.twin != i && warps.gate(g.twin).is_some_and(|t| t.id == id && t.open));
        if !warps.open(i) && !came_out() {
            continue;
        }
        let l = g.local(middle);
        let off = l.z.abs();
        if off < reach && l.x.abs() <= g.half.x + NEAR && l.y.abs() <= g.half.y + NEAR && best.is_none_or(|(_, o)| off < o) {
            best = Some((i, off));
        }
    }
    best.map(|b| b.0)
}

/// The open end a thing across end `i` went into (or came out of the
/// closed twin of): its [`Gate::id`].
fn entered_by(warps: &Warps, i: u32) -> Option<u64> {
    let g = warps.gate(i)?;
    if warps.open(i) { Some(g.id) } else { warps.gate(g.twin).map(|t| t.id) }
}

/// Where a copy of something at `at` is beyond the warp `map` goes
/// through.
pub fn taken(map: &Map, at: &GlobalTransform) -> GlobalTransform {
    GlobalTransform::from(Affine3A::from_rotation_translation(map.turn, map.shift) * at.affine())
}

/// A look made over to be cut at an end: as it is, but drawn where it may
/// be cut away (an opaque one with a mask that keeps all of it, so the
/// shadow passes cut it too), and from inside as well as out (so, cut open,
/// it's seen to be solid: see `assets/shaders/warp_cut.wesl`).
fn made_over(base: &StandardMaterial) -> StandardMaterial {
    let mut base = base.clone();
    if base.alpha_mode == AlphaMode::Opaque {
        base.alpha_mode = AlphaMode::Mask(0.0);
    }
    if base.cull_mode == Some(bevy::render::render_resource::Face::Back) {
        base.cull_mode = None;
    }
    base
}

impl Looks {
    fn plain(&mut self, assets: &mut Assets<CutLook>, originals: &Assets<StandardMaterial>, of: &Handle<StandardMaterial>, (end, front): (u64, bool), plane: Vec4) -> Option<Handle<CutLook>> {
        let key = (of.id(), end, front);
        if let Some(made) = self.plain.get_mut(&key) {
            made.idle = 0;
            if made.plane != plane {
                made.plane = plane;
                if let Some(mut look) = assets.get_mut(&made.handle) {
                    look.extension.plane = plane;
                }
            }
            return Some(made.handle.clone());
        }
        let base = made_over(originals.get(of)?);
        let handle = assets.add(ExtendedMaterial { base, extension: Cut { plane, sheet: Vec4::ZERO } });
        self.plain.insert(key, Made { handle: handle.clone(), plane, idle: 0 });
        Some(handle)
    }

    /// A picture that turns to face whoever sees it, cut so (turned as it
    /// is: its copies have its tag).
    fn facing(&mut self, assets: &mut Assets<CutLook>, originals: &Assets<FacingLook>, of: &Handle<FacingLook>, (end, front): (u64, bool), plane: Vec4) -> Option<Handle<CutLook>> {
        let key = (of.id(), end, front);
        if let Some(made) = self.facing.get_mut(&key) {
            made.idle = 0;
            if made.plane != plane {
                made.plane = plane;
                if let Some(mut look) = assets.get_mut(&made.handle) {
                    look.extension.plane = plane;
                }
            }
            return Some(made.handle.clone());
        }
        let base = made_over(&originals.get(of)?.base);
        let handle = assets.add(ExtendedMaterial { base, extension: Cut { plane, sheet: Vec4::X } });
        self.facing.insert(key, Made { handle: handle.clone(), plane, idle: 0 });
        Some(handle)
    }

    fn prop(&mut self, assets: &mut Assets<CutPropLook>, originals: &Assets<PropMaterial>, of: &Handle<PropMaterial>, (end, front): (u64, bool), plane: Vec4) -> Option<Handle<CutPropLook>> {
        let key = (of.id(), end, front);
        if let Some(made) = self.props.get_mut(&key) {
            made.idle = 0;
            if made.plane != plane {
                made.plane = plane;
                if let Some(mut look) = assets.get_mut(&made.handle) {
                    look.extension.plane = plane;
                }
            }
            return Some(made.handle.clone());
        }
        let own = originals.get(of)?;
        let look = ExtendedMaterial { base: made_over(&own.base), extension: CutTiles { tiles: own.extension.tiles.clone(), plane } };
        let handle = assets.add(look);
        self.props.insert(key, Made { handle: handle.clone(), plane, idle: 0 });
        Some(handle)
    }

    /// Those made from looks that have changed made again from them.
    fn refresh(&mut self, (plain, props, faced): Altered<'_>, assets: (&mut Assets<CutLook>, &mut Assets<CutPropLook>), originals: Originals<'_>) {
        for ((id, ..), made) in self.plain.iter().filter(|(k, _)| plain.contains(&k.0)) {
            if let (Some(own), Some(mut look)) = (originals.0.get(*id), assets.0.get_mut(&made.handle)) {
                look.base = made_over(own);
            }
        }
        for ((id, ..), made) in self.facing.iter().filter(|(k, _)| faced.contains(&k.0)) {
            if let (Some(own), Some(mut look)) = (originals.2.get(*id), assets.0.get_mut(&made.handle)) {
                look.base = made_over(&own.base);
            }
        }
        for ((id, ..), made) in self.props.iter().filter(|(k, _)| props.contains(&k.0)) {
            if let (Some(own), Some(mut look)) = (originals.1.get(*id), assets.1.get_mut(&made.handle)) {
                look.base = made_over(&own.base);
                look.extension.tiles = own.extension.tiles.clone();
            }
        }
    }

    /// A frame gone by: those long unused let go.
    fn age(&mut self) {
        self.plain.retain(|_, m| {
            m.idle += 1;
            m.idle <= IDLE
        });
        self.facing.retain(|_, m| {
            m.idle += 1;
            m.idle <= IDLE
        });
        self.props.retain(|_, m| {
            m.idle += 1;
            m.idle <= IDLE
        });
    }
}

/// Something that may stand across an end: its parts (these and what hangs
/// from them), the point that says which side it's on, how far it reaches
/// from there (and ahead, as fast as it's going), and whether it's the
/// player's body.
struct Thing {
    roots: Vec<Entity>,
    middle: Vec3,
    reach: f32,
    ahead: f32,
    body: bool,
}

/// How much further ahead than it reaches something going at `speed` is
/// copied (see [`AHEAD`]).
fn ahead(speed: f32) -> f32 {
    AHEAD.0 + speed.min(100.0) * AHEAD.1
}

/// What may be drawn at both ends.
#[derive(SystemParam)]
struct Candidates<'w, 's> {
    props: Res<'w, Props>,
    player: Res<'w, Player>,
    driving: Res<'w, Driving>,
    onlookers: Res<'w, Onlookers>,
    loose: Query<'w, 's, (Entity, &'static Prop)>,
    creatures: Query<'w, 's, (Entity, &'static Creature, &'static Rig)>,
    avatars: Query<'w, 's, (Entity, &'static Avatar)>,
    sprite: Query<'w, 's, Entity, With<PlayerSprite>>,
    vehicles: Query<'w, 's, (Entity, &'static Ride)>,
    ragdolls: Option<Res<'w, Ragdolls>>,
}

impl Candidates<'_, '_> {
    /// A vehicle's middle (its body's centre of mass), and how fast it's
    /// going.
    fn vehicle(&self, e: Entity) -> Option<(Vec3, f32)> {
        let v = &self.vehicles.get(e).ok()?.1.v;
        let b = self.props.physics.world.bodies.get(v.body?)?;
        Some((b.center_of_mass(), v.vel.length()))
    }

    /// Everything that may be drawn at both ends, where it is now.
    fn gather(&self, parts: &Query<PartQuery, Without<Double>>) -> Vec<Thing> {
        let mut things = Vec::new();
        for (e, prop) in &self.loose {
            let Some(b) = self.props.physics.world.bodies.get(prop.body) else { continue };
            let Some(part) = parts.part(e) else { continue };
            let (Some(aabb), Some(at)) = (part.aabb, part.global) else { continue };
            let middle = b.center_of_mass();
            let reach = middle.distance(at.transform_point(aabb.center.into())) + at.radius_vec3a(aabb.half_extents);
            things.push(Thing { roots: vec![e], middle, reach, ahead: ahead(b.linvel().length()), body: false });
        }
        for (e, c, rig) in &self.creatures {
            let b = &c.brain;
            if b.limp {
                continue;
            }
            // (Seated, it goes as its vehicle goes.)
            let (middle, speed) = b.vehicle.and_then(|v| self.vehicle(v)).unwrap_or((b.body.pos, b.body.vel.length()));
            if b.species == Species::Centipede {
                // (Each segment where it is: a centipede part-way through is
                // at both ends already.)
                for (root, s) in rig.segment_roots().zip(&b.segments) {
                    things.push(Thing { roots: vec![root], middle: s.pos, reach: SEGMENT, ahead: ahead(speed), body: false });
                }
                continue;
            }
            things.push(Thing { roots: vec![e], middle, reach: CREATURE, ahead: ahead(speed), body: false });
        }
        for (e, avatar) in &self.avatars {
            let seated = self.driving.vehicle.filter(|_| self.player.seat.is_some()).and_then(|v| self.vehicle(v));
            let (middle, speed) = seated.unwrap_or((self.player.pos, self.player.vel.length()));
            // (And the player's picture, shown instead of the body with
            // sprites for the creatures.)
            let roots = std::iter::once(e).chain(avatar.carried()).chain(&self.sprite).collect();
            things.push(Thing { roots, middle, reach: BODY, ahead: ahead(speed), body: true });
        }
        // A ragdoll as all its limbs go (joined, they go together): by
        // their middle, as heavy as each is.
        for (pieces, bodies) in self.ragdolls.iter().flat_map(|r| r.lying()) {
            let (mut middle, mut mass, mut speed) = (Vec3::ZERO, 0.0, 0.0f32);
            for b in bodies.iter().filter_map(|h| self.props.physics.world.bodies.get(*h)) {
                (middle, mass) = (middle + b.center_of_mass() * b.mass(), mass + b.mass());
                speed = speed.max(b.linvel().length());
            }
            if pieces.is_empty() || mass <= 0.0 {
                continue;
            }
            things.push(Thing { roots: pieces, middle: middle / mass, reach: CREATURE, ahead: ahead(speed), body: false });
        }
        for (e, _) in &self.vehicles {
            let Some((middle, speed)) = self.vehicle(e) else { continue };
            things.push(Thing { roots: vec![e], middle, reach: VEHICLE, ahead: ahead(speed), body: false });
        }
        things
    }
}

type PartQuery = (
    Option<&'static ChildOf>,
    Option<&'static Children>,
    Option<&'static Visibility>,
    Option<&'static GlobalTransform>,
    Option<&'static Aabb>,
    Option<&'static Mesh3d>,
    (Option<&'static MeshMaterial3d<StandardMaterial>>, Option<&'static MeshMaterial3d<PropMaterial>>, Option<&'static MeshMaterial3d<FacingLook>>),
    Option<&'static RenderLayers>,
    (Has<NotShadowCaster>, Has<NoFrustumCulling>, Option<&'static MeshTag>),
);

/// What a part has that the walk uses, by name.
struct PartRef<'a> {
    child_of: Option<&'a ChildOf>,
    children: Option<&'a Children>,
    visibility: Option<&'a Visibility>,
    global: Option<&'a GlobalTransform>,
    aabb: Option<&'a Aabb>,
    mesh: Option<&'a Mesh3d>,
    own: Option<Own>,
    layers: Option<&'a RenderLayers>,
    shadowless: bool,
    unculled: bool,
    tag: Option<&'a MeshTag>,
}

/// A part's [`PartRef`].
trait Parts {
    fn part(&self, e: Entity) -> Option<PartRef<'_>>;
}

impl Parts for Query<'_, '_, PartQuery, Without<Double>> {
    fn part(&self, e: Entity) -> Option<PartRef<'_>> {
        let (child_of, children, visibility, global, aabb, mesh, (plain, prop, faced), layers, (shadowless, unculled, tag)) = self.get(e).ok()?;
        let own = match (plain, prop, faced) {
            (Some(m), ..) => Some(Own::Plain(m.0.clone())),
            (None, Some(m), _) => Some(Own::Prop(m.0.clone())),
            (None, None, Some(m)) => Some(Own::Facing(m.0.clone())),
            _ => None,
        };
        Some(PartRef { child_of, children, visibility, global, aabb, mesh, own, layers, shadowless, unculled, tag })
    }
}

type CopyQuery = (
    &'static mut Transform,
    &'static mut GlobalTransform,
    &'static mut Visibility,
    &'static mut Mesh3d,
    (Option<&'static mut MeshMaterial3d<CutLook>>, Option<&'static mut MeshMaterial3d<CutPropLook>>),
    Option<&'static mut RenderLayers>,
    &'static mut Aabb,
    (Has<NotShadowCaster>, Has<NoFrustumCulling>),
);

/// Whether `e` is shown, as its own visibility and its parents' have it.
fn shown(parts: &Query<PartQuery, Without<Double>>, e: Entity) -> bool {
    let mut chain = Vec::new();
    let mut at = Some(e);
    while let Some(a) = at {
        let Some(p) = parts.part(a) else { break };
        chain.push(p.visibility.copied().unwrap_or_default());
        at = p.child_of.map(|c| c.parent());
    }
    chain.into_iter().rev().fold(true, |up, v| match v {
        Visibility::Visible => true,
        Visibility::Hidden => false,
        Visibility::Inherited => up,
    })
}

/// The layers something of the player's body whose eye (where the eye would
/// be in it) is at `eye` is drawn on in first person (`main_sees` false):
/// the body where it is, the eye in it where the main camera's eye is but
/// for a warp it's through; its copy at the near end of a warp, likewise;
/// its copy at the far end, the eye taken through the warp. Seen by the
/// main camera and the harness's onlookers, and by each camera looking
/// through a warp (its own layer, the one of its layers no other camera
/// has), but by no camera whose eye is there: that's in it, as the main
/// eye is in the body. With the main camera there, the onlookers' and the
/// other cameras' layer, as the body's own layer is in first person; and
/// if one of those is there too, those of the others alone (no layer is the
/// onlookers' only). (Which are there: [`INSIDE`].)
fn seen_by(main: Option<Vec3>, eye: Vec3, peeks: &[(Vec3, RenderLayers)]) -> RenderLayers {
    let nearest = main.into_iter().chain(peeks.iter().map(|p| p.0)).map(|at| at.distance(eye)).fold(f32::INFINITY, f32::min);
    let inside = |at: Vec3| at.distance(eye) < INSIDE && at.distance(eye) <= nearest + TIE;
    let main_in = main.is_some_and(inside);
    if main_in && !peeks.iter().any(|p| inside(p.0)) {
        return RenderLayers::layer(AWAY_LAYER);
    }
    // (And the layer the lights out of warps are on, which every camera has.)
    let shared = RenderLayers::from_layers(&[0, BODY_LAYER, AWAY_LAYER, crate::warp_view::LIT_LAYER]);
    let start = if main_in { RenderLayers::none() } else { RenderLayers::layer(SKY_LAYER) };
    peeks.iter().filter(|p| !inside(p.0)).fold(start, |l, (_, own)| l.union(&own.symmetric_difference(&own.intersection(&shared))))
}

/// Where the eye is in the player's body, in first person: where the main
/// camera is, taken back through the warp it's through if that's one the
/// body's middle isn't through ([`Player::through`]: falling feet first
/// into a floor's end, the middle goes through before the eye). Driving a
/// creature (the main camera's in that one), the body's own eye.
fn eye_in_body(player: &Player, main: Option<Vec3>) -> Vec3 {
    match main.filter(|_| !player.puppet) {
        Some(m) => player.through.map_or(m, |a| a.map.inverse().point(m)),
        None => player.own_eye(),
    }
}

/// The parts drawn of a thing whose parts are these and what hangs from
/// them: those shown, with a mesh, a look of a kind that can be cut, and
/// where they're drawn and how big.
fn drawn(parts: &Query<PartQuery, Without<Double>>, roots: &[Entity]) -> Vec<Entity> {
    let mut found = Vec::new();
    let mut stack: Vec<(Entity, bool)> = roots.iter().map(|&r| (r, shown(parts, r))).collect();
    while let Some((e, up)) = stack.pop() {
        let Some(part) = parts.part(e) else { continue };
        let seen = match part.visibility {
            Some(Visibility::Visible) => true,
            Some(Visibility::Hidden) => false,
            _ => up,
        };
        if let Some(children) = part.children {
            stack.extend(children.iter().map(|c| (c, seen)));
        }
        if seen && part.mesh.is_some() && part.own.is_some() && part.global.is_some() && part.aabb.is_some() {
            found.push(e);
        }
    }
    found
}

/// The copies of each part of what stands across an end put where they're
/// to be drawn, with the looks they're to be drawn with, and the parts
/// themselves hidden meanwhile; the copies of what no longer does taken
/// away, and those parts drawn again.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn copy(
    mut commands: Commands,
    settings: Res<CopySettings>,
    world: Res<CollisionWorld>,
    mut doubles: ResMut<Doubles>,
    candidates: Candidates,
    (mut cut_looks, mut cut_prop_looks): (ResMut<Assets<CutLook>>, ResMut<Assets<CutPropLook>>),
    (originals, prop_originals, facing_originals): (Res<Assets<StandardMaterial>>, Res<Assets<PropMaterial>>, Res<Assets<FacingLook>>),
    (mut plain_changes, mut prop_changes, mut facing_changes): (MessageReader<AssetEvent<StandardMaterial>>, MessageReader<AssetEvent<PropMaterial>>, MessageReader<AssetEvent<FacingLook>>),
    parts: Query<PartQuery, Without<Double>>,
    mut copies: Query<CopyQuery, With<Double>>,
    (main, peeks): (Query<&GlobalTransform, (With<MainCamera>, Without<Double>)>, Query<(&GlobalTransform, &RenderLayers), (With<Peek>, Without<Double>)>),
    readiness: Option<Res<Readiness>>,
) {
    let begun = bevy::platform::time::Instant::now();
    let warps = &world.warps;
    let on = settings.on && !warps.is_empty();
    if !on && doubles.is_empty() {
        plain_changes.clear();
        prop_changes.clear();
        facing_changes.clear();
        return;
    }
    let doubles = &mut *doubles;
    // Looks that changed (a lamp come on, say): what's made from them too.
    let plain: HashSet<AssetId<StandardMaterial>> = plain_changes.read().filter_map(|e| if let AssetEvent::Modified { id } = e { Some(*id) } else { None }).collect();
    let props: HashSet<AssetId<PropMaterial>> = prop_changes.read().filter_map(|e| if let AssetEvent::Modified { id } = e { Some(*id) } else { None }).collect();
    let faced: HashSet<AssetId<FacingLook>> = facing_changes.read().filter_map(|e| if let AssetEvent::Modified { id } = e { Some(*id) } else { None }).collect();
    if !plain.is_empty() || !props.is_empty() || !faced.is_empty() {
        doubles.looks.refresh((&plain, &props, &faced), (&mut cut_looks, &mut cut_prop_looks), (&originals, &prop_originals, &facing_originals));
    }
    for c in doubles.copies.values_mut() {
        c.wanted = false;
    }
    let mut hide: HashMap<Entity, Moved> = HashMap::new();
    let drawable = readiness.as_ref().map(|r| r.drawable());
    let mut asked = Vec::new();
    let mut entered = HashMap::new();
    let mut count = 0;
    let things = if on { candidates.gather(&parts) } else { Vec::new() };
    let main_at = main.single().ok().map(|m| m.translation());
    let peeks: Vec<(Vec3, RenderLayers)> = peeks.iter().map(|(g, l)| (g.translation(), l.clone())).collect();
    // (In first person, where the eye is in the body.)
    let eye = (!candidates.onlookers.main_sees).then(|| eye_in_body(&candidates.player, main_at));
    let body = RenderLayers::layer(BODY_LAYER);
    let moved = &doubles.hidden;
    // (The layers a part's on itself: as it was before it was put on others,
    // unless they've been changed since.)
    let own_layers = |e: Entity, now: Option<&RenderLayers>| match (moved.get(&e), now) {
        (Some(m), Some(l)) if *l == m.now => m.was.clone(),
        (_, l) => l.cloned(),
    };
    for thing in things {
        let key = thing.roots[0];
        // (The player's body in first person, where it is: kept from a
        // camera whose eye is in it besides the main one, if there is one.)
        let kept = eye.filter(|_| thing.body).map(|eye| seen_by(main_at, eye, &peeks)).filter(|l| *l != RenderLayers::layer(AWAY_LAYER));
        let keep = |hide: &mut HashMap<Entity, Moved>, e: Entity, was: &Option<RenderLayers>| {
            if let Some(now) = kept.clone().filter(|_| was.as_ref() == Some(&body)) {
                hide.insert(e, Moved { was: was.clone(), now });
            }
        };
        let Some(i) = across(warps, thing.middle, thing.reach + thing.ahead, doubles.entered.get(&key).copied()) else {
            // (Across no end, but with a camera's eye in it all the same:
            // its eye's through an end its middle's not in front of.)
            for e in drawn(&parts, &thing.roots).into_iter().filter(|_| kept.is_some()) {
                keep(&mut hide, e, &own_layers(e, parts.part(e).and_then(|p| p.layers)));
            }
            continue;
        };
        let (Some(g), Some(far_end)) = (warps.gate(i).copied(), warps.gate(warps.gates()[i as usize].twin).copied()) else { continue };
        let Some(id) = entered_by(warps, i) else { continue };
        entered.insert(key, id);
        count += 1;
        let map = warps.map(i);
        let side = if g.front(thing.middle) >= 0.0 { 1.0 } else { -1.0 };
        let (near_cut, far_cut) = (plane(&g, side), plane(&far_end, side));
        let front = side > 0.0;
        // (The player's body's copies in first person: seen, but not from
        // inside them.)
        let body_copies = eye.filter(|_| thing.body).map(|eye| (seen_by(main_at, eye, &peeks), seen_by(main_at, map.point(eye), &peeks)));
        for e in drawn(&parts, &thing.roots) {
            let Some(part) = parts.part(e) else { continue };
            let (Some(mesh), Some(own), Some(at), Some(aabb)) = (part.mesh, part.own.clone(), part.global, part.aabb) else { continue };
            let own_layers = own_layers(e, part.layers);
            // Near enough the plane to be copied?
            let middle = at.transform_point(aabb.center.into());
            let radius = at.radius_vec3a(aabb.half_extents);
            if side * g.front(middle) >= radius + thing.ahead {
                keep(&mut hide, e, &own_layers);
                continue;
            }
            let body_part = own_layers.as_ref() == Some(&body);
            let shadowless = if body_part { !candidates.onlookers.main_sees } else { part.shadowless };
            let (near_layers, far_layers) = match (&body_copies, body_part) {
                (Some((near, far)), true) => (Some(near.clone()), Some(far.clone())),
                _ => (own_layers.clone(), own_layers.clone()),
            };
            let looks = match &own {
                Own::Plain(h) => doubles
                    .looks
                    .plain(&mut cut_looks, &originals, h, (g.id, front), near_cut)
                    .zip(doubles.looks.plain(&mut cut_looks, &originals, h, (far_end.id, front), far_cut))
                    .map(|(a, b)| (CopyLook::Plain(a), CopyLook::Plain(b))),
                Own::Prop(h) => doubles
                    .looks
                    .prop(&mut cut_prop_looks, &prop_originals, h, (g.id, front), near_cut)
                    .zip(doubles.looks.prop(&mut cut_prop_looks, &prop_originals, h, (far_end.id, front), far_cut))
                    .map(|(a, b)| (CopyLook::Prop(a), CopyLook::Prop(b))),
                Own::Facing(h) => doubles
                    .looks
                    .facing(&mut cut_looks, &facing_originals, h, (g.id, front), near_cut)
                    .zip(doubles.looks.facing(&mut cut_looks, &facing_originals, h, (far_end.id, front), far_cut))
                    .map(|(a, b)| (CopyLook::Plain(a), CopyLook::Plain(b))),
            };
            let Some((near_look, far_look)) = looks else { continue };
            let prop = matches!(own, Own::Prop(_));
            let beyond = taken(&map, at);
            let placed = [(false, *at, near_look, near_layers), (true, beyond, far_look, far_layers)];
            let fresh = doubles.copies.get(&e).is_none_or(|c| c.prop != prop || c.entities().iter().any(|&k| copies.get(k).is_err()));
            if fresh {
                if let Some(old) = doubles.copies.remove(&e) {
                    for c in old.entities() {
                        commands.entity(c).try_despawn();
                    }
                }
                let [near, far] = placed.map(|(_, at, look, layers)| {
                    let mut c = commands.spawn((Double { of: e }, mesh.clone(), at.compute_transform(), at, Visibility::Visible, *aabb));
                    match look {
                        CopyLook::Plain(h) => c.insert(MeshMaterial3d(h)),
                        CopyLook::Prop(h) => c.insert(MeshMaterial3d(h)),
                    };
                    if let Some(l) = layers {
                        c.insert(l);
                    }
                    if shadowless {
                        c.insert(NotShadowCaster);
                    }
                    if part.unculled {
                        c.insert(NoFrustumCulling);
                    }
                    if let Some(tag) = part.tag {
                        c.insert(tag.clone());
                    }
                    c.id()
                });
                doubles.copies.insert(e, Copies { ends: [(g.id, near), (far_end.id, far)], prop, age: 0, wanted: true });
                keep(&mut hide, e, &own_layers);
                continue;
            }
            let Some(c) = doubles.copies.get_mut(&e) else { continue };
            c.wanted = true;
            c.age = c.age.saturating_add(1);
            for ((_, at, look, layers), copy) in placed.into_iter().zip(c.at(g.id, far_end.id)) {
                let Ok((mut tf, mut global, mut vis, mut copy_mesh, (plain_look, prop_look), copy_layers, mut copy_aabb, (copy_shadowless, copy_unculled))) = copies.get_mut(copy) else { continue };
                tf.set_if_neq(at.compute_transform());
                global.set_if_neq(at);
                vis.set_if_neq(Visibility::Visible);
                if copy_mesh.0 != mesh.0 {
                    copy_mesh.0 = mesh.0.clone();
                }
                copy_aabb.set_if_neq(*aabb);
                match (look, plain_look, prop_look) {
                    (CopyLook::Plain(h), Some(mut m), _) if m.0 != h => m.0 = h,
                    (CopyLook::Prop(h), _, Some(mut m)) if m.0 != h => m.0 = h,
                    _ => {}
                }
                match (layers, copy_layers) {
                    (Some(l), Some(mut cl)) => {
                        cl.set_if_neq(l);
                    }
                    (Some(l), None) => {
                        commands.entity(copy).insert(l);
                    }
                    (None, Some(_)) => {
                        commands.entity(copy).remove::<RenderLayers>();
                    }
                    (None, None) => {}
                }
                if shadowless != copy_shadowless {
                    if shadowless {
                        commands.entity(copy).insert(NotShadowCaster);
                    } else {
                        commands.entity(copy).remove::<NotShadowCaster>();
                    }
                }
                if part.unculled != copy_unculled {
                    if part.unculled {
                        commands.entity(copy).insert(NoFrustumCulling);
                    } else {
                        commands.entity(copy).remove::<NoFrustumCulling>();
                    }
                }
            }
            // Its copies drawn a while, and drawable (with no render world
            // to say, taken to be): it's hidden for them, and stays hidden
            // while they're there (not drawn again for a frame as a view
            // that's new to them gets ready for them).
            let near = c.ends[0].1;
            asked.push(near);
            let hidden = doubles.hidden.get(&e).is_some_and(|m| m.now == RenderLayers::none());
            if c.age >= READY && (hidden || drawable.as_ref().is_none_or(|d| d.contains(&near))) {
                hide.insert(e, Moved { was: own_layers, now: RenderLayers::none() });
            } else {
                keep(&mut hide, e, &own_layers);
            }
        }
    }
    doubles.things = count;
    doubles.entered = entered;
    // Copies no longer wanted taken away.
    doubles.copies.retain(|_, c| {
        if !c.wanted {
            for e in c.entities() {
                commands.entity(e).try_despawn();
            }
        }
        c.wanted
    });
    // Parts no longer hidden or kept from a camera drawn again, on the
    // layers they were on; those now hidden, on none, and those kept from
    // one, on those it isn't on.
    let gone: Vec<Entity> = doubles.hidden.keys().filter(|e| !hide.contains_key(e)).copied().collect();
    for e in gone {
        let Some(moved) = doubles.hidden.remove(&e) else { continue };
        let Ok(mut part) = commands.get_entity(e) else { continue };
        match moved.was {
            Some(l) => part.try_insert(l),
            None => part.try_remove::<RenderLayers>(),
        };
    }
    for (e, moved) in hide {
        if parts.part(e).is_none_or(|p| p.layers != Some(&moved.now)) {
            commands.entity(e).try_insert(moved.now.clone());
        }
        doubles.hidden.insert(e, moved);
    }
    if let Some(r) = &readiness {
        r.ask(asked);
    }
    doubles.looks.age();
    doubles.took = begun.elapsed().as_secs_f32() * 1e6;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facing::Way;
    use crate::models::FIRST_LAYER;
    use crate::physics::{Shape, Stuff};
    use crate::procedural::warp::facing;
    use crate::prop_looks::PropTiles;
    use bevy::ecs::schedule::Schedule;

    const DOOR: Vec2 = Vec2::new(0.7, 1.1);

    /// Stood like a door at `at`, its front facing `front`.
    fn door(at: Vec3, front: Vec3) -> Gate {
        Gate::new(at, facing(front, Vec3::Y, Vec3::NEG_Z), DOOR)
    }

    /// Lying face up at `at`.
    fn floor(at: Vec3) -> Gate {
        Gate::new(at, facing(Vec3::Y, Vec3::Y, Vec3::NEG_Z), DOOR)
    }

    /// A pair of ends as the world has them, their ids 1 and 2 (the first
    /// open; the second too unless it's `one_way`).
    fn pair(a: Gate, b: Gate, one_way: bool) -> Warps {
        Warps::with_pairs(&[(Gate { id: 1, ..a }, Gate { id: 2, open: !one_way, ..b })])
    }

    #[test]
    fn a_thing_stands_across_the_open_end_its_middle_is_in_front_of_and_reaches_the_nearest() {
        let w = pair(door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(10.0, 1.1, 0.0), Vec3::NEG_X), false);
        // In front of the first's opening or behind it, a little way off
        // it: within reach, across it; out of reach, not.
        assert_eq!(across(&w, Vec3::new(0.2, 1.0, 0.4), 0.6, None), Some(0));
        assert_eq!(across(&w, Vec3::new(0.2, 1.0, -0.4), 0.6, None), Some(0));
        assert_eq!(across(&w, Vec3::new(0.2, 1.0, 0.7), 0.6, None), None);
        // Beside the opening (its middle won't go into it), or over it: not.
        assert_eq!(across(&w, Vec3::new(1.2, 1.0, 0.1), 3.0, None), None);
        assert_eq!(across(&w, Vec3::new(0.0, 2.5, 0.1), 3.0, None), None);
        // A little off its edge still counts.
        assert_eq!(across(&w, Vec3::new(0.7 + NEAR * 0.5, 1.0, 0.1), 0.6, None), Some(0));
        // Two ends it reaches: the nearer.
        let two = Warps::with_pairs(&[
            (Gate { id: 1, ..door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z) }, Gate { id: 2, ..door(Vec3::new(10.0, 1.1, 0.0), Vec3::NEG_X) }),
            (Gate { id: 3, ..door(Vec3::new(0.0, 1.1, 1.0), Vec3::Z) }, Gate { id: 4, ..door(Vec3::new(-10.0, 1.1, 0.0), Vec3::X) }),
        ]);
        assert_eq!(across(&two, Vec3::new(0.0, 1.0, 0.4), 2.0, None), Some(0));
        assert_eq!(across(&two, Vec3::new(0.0, 1.0, 0.6), 2.0, None), Some(2));
        // An end of no pair: nothing goes into it.
        let mut lone = Warps::default();
        lone.set(vec![door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z)]);
        assert_eq!(across(&lone, Vec3::new(0.0, 1.0, 0.2), 1.0, None), None);
    }

    #[test]
    fn a_thing_bigger_than_the_opening_is_across_it_by_its_middle() {
        // A 3 m van's middle in front of a 1.4 m door, 1 m off it: across
        // (it reaches 2 m); beside the door, its side across the plane: not.
        let w = pair(door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(10.0, 1.1, 0.0), Vec3::NEG_X), false);
        assert_eq!(across(&w, Vec3::new(0.3, 1.2, 1.0), 2.0, None), Some(0));
        assert_eq!(across(&w, Vec3::new(1.6, 1.2, 0.5), 2.0, None), None);
    }

    #[test]
    fn across_a_one_way_pair_only_the_open_end_counts_and_the_closed_one_only_just_come_out_of() {
        let w = pair(door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(10.0, 1.1, 0.0), Vec3::NEG_X), true);
        assert_eq!(across(&w, Vec3::new(0.0, 1.0, 0.3), 1.0, None), Some(0));
        // At the closed end: crossed as if it weren't there.
        let at_closed = Vec3::new(9.7, 1.0, 0.0);
        assert_eq!(across(&w, at_closed, 1.0, None), None);
        assert_eq!(across(&w, at_closed, 1.0, Some(7)), None);
        // But just come out of it, having gone into the open end: across it
        // till it's clear of it, still gone in by the open one.
        assert_eq!(across(&w, at_closed, 1.0, Some(1)), Some(1));
        assert_eq!(entered_by(&w, 1), Some(1));
        assert_eq!(across(&w, Vec3::new(8.5, 1.0, 0.0), 1.0, Some(1)), None);
        // (Its map takes what's not out yet back to the open end.)
        assert!(w.map(1).point(Vec3::new(10.3, 1.0, 0.0)).distance(Vec3::new(0.0, 1.0, 0.3)) < 1e-5);
    }

    #[test]
    fn a_moving_end_is_stood_across_where_it_is_now() {
        let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(10.0, 1.1, 0.0), Vec3::NEG_X));
        let w = pair(a, b, false);
        let crate_ = Vec3::new(0.0, 1.0, 0.8);
        assert_eq!(across(&w, crate_, 0.6, None), None);
        // Carried towards it: across it, cut where the end is now.
        let moved = Gate { pos: a.pos + Vec3::Z * 0.5, vel: Vec3::Z, carry: Map { turn: Quat::IDENTITY, shift: Vec3::Z * 0.5 }, ..a };
        let w = pair(moved, b, false);
        assert_eq!(across(&w, crate_, 0.6, None), Some(0));
        let cut = plane(&w.gates()[0], 1.0);
        assert!((cut.dot(crate_.extend(1.0)) - 0.3).abs() < 1e-6, "{cut}");
    }

    #[test]
    fn through_a_floor_into_a_wall_the_copy_comes_out_of_the_wall_turned_and_each_is_cut_at_its_own_end() {
        // A crate sunk 0.3 m into an end on the floor, its middle 0.2 m over
        // it; the other end on a wall facing east.
        let w = pair(floor(Vec3::ZERO), door(Vec3::new(10.0, 1.5, 0.0), Vec3::X), false);
        let at = GlobalTransform::from(Transform::from_xyz(0.1, 0.2, 0.3));
        let i = across(&w, at.translation(), 0.9, None).expect("across the floor's end");
        let (g, far) = (w.gates()[i as usize], w.gates()[w.gates()[i as usize].twin as usize]);
        let copy = taken(&w.map(i), &at);
        // Its middle 0.2 m behind the wall; its bottom, gone into the floor,
        // 0.3 m out of the wall; down for it is out of the wall.
        assert!((far.front(copy.translation()) + 0.2).abs() < 1e-5, "{}", copy.translation());
        let bottom = copy.transform_point(Vec3::new(0.0, -0.5, 0.0));
        assert!((far.front(bottom) - 0.3).abs() < 1e-5, "{bottom}");
        assert!((copy.rotation() * Vec3::NEG_Y).distance(Vec3::X) < 1e-5);
        // Each kept on the side it's seen on: the one where it is over the
        // floor, the other out of the wall.
        let side = if g.front(at.translation()) >= 0.0 { 1.0 } else { -1.0 };
        let (near_cut, far_cut) = (plane(&g, side), plane(&far, side));
        let kept = |cut: Vec4, p: Vec3| cut.dot(p.extend(1.0)) > 0.0;
        assert!(kept(near_cut, at.translation()) && !kept(near_cut, at.transform_point(Vec3::new(0.0, -0.5, 0.0))));
        assert!(kept(far_cut, bottom) && !kept(far_cut, copy.translation()));
        // Hanging under an end on a ceiling, likewise.
        let w = pair(Gate::new(Vec3::ZERO, facing(Vec3::NEG_Y, Vec3::Y, Vec3::NEG_Z), DOOR), door(Vec3::new(10.0, 1.5, 0.0), Vec3::X), false);
        let under = Vec3::new(0.1, -0.2, 0.3);
        let g = w.gates()[across(&w, under, 0.9, None).unwrap() as usize];
        let side = if g.front(under) >= 0.0 { 1.0 } else { -1.0 };
        assert!(kept(plane(&g, side), under) && !kept(plane(&g, side), under + Vec3::Y * 0.4));
        let behind = Vec3::new(0.1, 0.2, 0.3);
        let side = if g.front(behind) >= 0.0 { 1.0 } else { -1.0 };
        assert!(kept(plane(&g, side), behind) && !kept(plane(&g, side), behind - Vec3::Y * 0.4));
    }

    #[test]
    fn the_body_and_its_copies_are_seen_by_every_camera_but_one_whose_eye_is_in_them() {
        let far_eye = Vec3::new(10.0, 1.7, 3.0);
        let peek = |at: Vec3, k: usize| (at, RenderLayers::from_layers(&[0, BODY_LAYER, AWAY_LAYER, crate::warp_view::LIT_LAYER, 16 + k]));
        let peeks = [peek(far_eye + Vec3::X * 0.01, 0), peek(Vec3::new(-20.0, 1.7, 0.0), 1)];
        // The main eye elsewhere: it and the onlookers see it, and the far
        // camera that isn't in it; not the one that is.
        let l = seen_by(Some(Vec3::ZERO), far_eye, &peeks);
        assert!(l.intersects(&RenderLayers::layer(SKY_LAYER)) && l.intersects(&RenderLayers::layer(17)), "{l:?}");
        assert!(!l.intersects(&RenderLayers::from_layers(&[0, BODY_LAYER, AWAY_LAYER, 16, FIRST_LAYER])), "{l:?}");
        // The main eye in it, and no other: all but the main camera, as the
        // body's own layer is in first person.
        let elsewhere = [peek(Vec3::new(-20.0, 1.7, 0.0), 1)];
        assert_eq!(seen_by(Some(far_eye), far_eye, &elsewhere), RenderLayers::layer(AWAY_LAYER));
        // The main eye in it and a far camera's too: neither, the other far
        // camera still.
        assert_eq!(seen_by(Some(far_eye), far_eye, &peeks), RenderLayers::layer(17));
        // A pair back to back on a wall 0.3 m thick: the camera looking
        // through it from the eye is that far from the eye, the main camera
        // at it. The main camera's in the body and the copy where it is; the
        // other's in the copy beyond.
        let through = [peek(far_eye + Vec3::Z * 0.3, 0), peek(Vec3::new(-20.0, 1.7, 0.0), 1)];
        assert_eq!(seen_by(Some(far_eye), far_eye, &through), RenderLayers::layer(AWAY_LAYER));
        let l = seen_by(Some(far_eye), far_eye + Vec3::Z * 0.3, &through);
        assert!(l.intersects(&RenderLayers::layer(SKY_LAYER)) && l.intersects(&RenderLayers::layer(17)) && !l.intersects(&RenderLayers::layer(16)), "{l:?}");
    }

    #[test]
    fn the_eye_in_the_body_is_where_the_main_camera_is_taken_back_through_the_warp_the_eye_is_through() {
        let w = pair(floor(Vec3::ZERO), door(Vec3::new(10.0, 1.5, 0.0), Vec3::X), false);
        let mut p = Player::default();
        p.pos = Vec3::new(10.1, 1.5, 0.0);
        // Not through: where the camera is.
        let main = p.own_eye();
        assert_eq!(eye_in_body(&p, Some(main)), main);
        // Through the wall's end (come out of it feet first): the camera's
        // over the floor's end, the eye in the body behind the wall's.
        p.through = Some(crate::player::Across { gate: 1, end: 2, map: w.map(1) });
        let eye = Vec3::new(9.5, 1.5, 0.0);
        assert!(eye_in_body(&p, Some(w.map(1).point(eye))).distance(eye) < 1e-5);
        // Driving a creature, the body's own eye, wherever the camera is.
        p.puppet = true;
        assert_eq!(eye_in_body(&p, Some(Vec3::splat(50.0))), p.own_eye());
    }

    /// A world with what [`copy`] needs, nothing in it.
    fn yard() -> World {
        let mut w = World::new();
        w.insert_resource(CopySettings::default());
        w.init_resource::<Doubles>();
        w.insert_resource(CollisionWorld::default());
        w.insert_resource(Props::default());
        w.insert_resource(Player::default());
        w.insert_resource(Driving::default());
        w.insert_resource(Onlookers::default());
        w.insert_resource(Assets::<CutLook>::default());
        w.insert_resource(Assets::<CutPropLook>::default());
        w.insert_resource(Assets::<StandardMaterial>::default());
        w.insert_resource(Assets::<PropMaterial>::default());
        w.insert_resource(Assets::<FacingLook>::default());
        w.init_resource::<Messages<AssetEvent<StandardMaterial>>>();
        w.init_resource::<Messages<AssetEvent<PropMaterial>>>();
        w.init_resource::<Messages<AssetEvent<FacingLook>>>();
        w
    }

    /// The ends `a` and `b` in the yard's collision world.
    fn put(w: &mut World, a: Gate, b: Gate) {
        w.resource_mut::<CollisionWorld>().warps = pair(a, b, false);
    }

    /// A metre crate of crate wood at `at`, as a prop: its body, its mesh
    /// and look, where it's drawn; on `layers`, if any.
    fn crate_at(w: &mut World, at: Vec3, layers: Option<RenderLayers>) -> Entity {
        let look = w.resource_mut::<Assets<PropMaterial>>().add(PropMaterial { base: StandardMaterial::default(), extension: PropTiles { tiles: Handle::default() } });
        let shape = Shape::Box(Vec3::ONE);
        let body = w.resource_mut::<Props>().physics.add_built(shape, Stuff::Crate, at, Quat::IDENTITY, false);
        let tf = Transform::from_translation(at);
        let aabb = Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5));
        let mut e = w.spawn((Prop { body, shape, stuff: Stuff::Crate, health: 10.0 }, Mesh3d(Handle::default()), MeshMaterial3d(look), tf, GlobalTransform::from(tf), aabb));
        if let Some(l) = layers {
            e.insert(l);
        }
        e.id()
    }

    /// A copy: it, what it's of, where it's drawn, its look and its layers.
    type Made = (Entity, Entity, GlobalTransform, Handle<CutPropLook>, Option<RenderLayers>);

    /// The copies there are.
    fn copies(w: &mut World) -> Vec<Made> {
        let mut q = w.query::<(Entity, &Double, &GlobalTransform, &MeshMaterial3d<CutPropLook>, Option<&RenderLayers>)>();
        q.iter(w).map(|(e, d, g, m, l)| (e, d.of, *g, m.0.clone(), l.cloned())).collect()
    }

    fn cut_of(w: &World, look: &Handle<CutPropLook>) -> Vec4 {
        w.resource::<Assets<CutPropLook>>().get(look).expect("its look").extension.plane
    }

    /// A schedule with [`copy`] in it, run frame after frame as the game
    /// would.
    fn frames() -> Schedule {
        let mut s = Schedule::default();
        s.add_systems(copy);
        s
    }

    #[test]
    fn a_crate_across_an_end_is_drawn_at_both_ends_and_hidden_itself_once_they_are_ready() {
        let mut w = yard();
        let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(10.0, 1.5, 0.0), Vec3::NEG_X));
        put(&mut w, a, b);
        // In front of the first, a fifth of it through; on a layer of its
        // own.
        let own = RenderLayers::layer(5);
        let c = crate_at(&mut w, Vec3::new(0.1, 0.9, 0.3), Some(own.clone()));
        let look = w.get::<MeshMaterial3d<PropMaterial>>(c).unwrap().0.clone();
        let mut s = frames();
        s.run(&mut w);
        let made = copies(&mut w);
        assert_eq!(made.len(), 2);
        let at = *w.get::<GlobalTransform>(c).unwrap();
        let map = w.resource::<CollisionWorld>().warps.map(0);
        let near = made.iter().find(|m| m.2 == at).expect("one where it is");
        let far = made.iter().find(|m| m.2.translation().distance(map.point(at.translation())) < 1e-5).expect("one beyond the other end");
        assert!(near.1 == c && far.1 == c && near.4 == Some(own.clone()) && far.4 == Some(own.clone()));
        assert!(far.2.rotation().angle_between(map.rot(Quat::IDENTITY)) < 1e-4);
        assert_eq!(cut_of(&w, &near.3), plane(&a, 1.0));
        assert_eq!(cut_of(&w, &far.3), plane(&b, 1.0));
        // The looks made over: as the crate's, cut, drawn from inside too.
        let made_look = w.resource::<Assets<CutPropLook>>().get(&near.3).unwrap();
        assert!(made_look.base.alpha_mode == AlphaMode::Mask(0.0) && made_look.base.cull_mode.is_none());
        // Drawn itself till the copies have been a few frames; then not.
        for _ in 1..READY {
            s.run(&mut w);
            assert_eq!(w.get::<RenderLayers>(c), Some(&own));
        }
        s.run(&mut w);
        assert_eq!(w.get::<RenderLayers>(c), Some(&RenderLayers::none()));
        assert_eq!(w.resource::<Doubles>().census(), (1, 1, 1));
        // The same copies frame after frame, each on the layer the crate
        // was on; its own look never touched.
        let now = copies(&mut w);
        assert!(now.len() == 2 && now.iter().all(|m| made.iter().any(|n| n.0 == m.0) && m.4 == Some(own.clone())));
        assert_eq!(w.get::<MeshMaterial3d<PropMaterial>>(c).unwrap().0, look);
        // The end moved off it: drawn as it was, on its own layer.
        put(&mut w, door(Vec3::new(0.0, 1.1, -3.0), Vec3::Z), b);
        s.run(&mut w);
        assert!(copies(&mut w).is_empty() && w.get::<RenderLayers>(c) == Some(&own));
        assert_eq!(w.resource::<Doubles>().census(), (0, 0, 0));
    }

    #[test]
    fn the_copies_go_with_the_crate_the_warp_or_the_world_and_the_crate_is_drawn_as_it_was() {
        let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(10.0, 1.5, 0.0), Vec3::NEG_X));
        for gone in ["crate", "warp", "world"] {
            let mut w = yard();
            put(&mut w, a, b);
            let c = crate_at(&mut w, Vec3::new(0.0, 1.0, -0.2), None);
            let other = crate_at(&mut w, Vec3::new(0.3, 1.0, 0.1), None);
            let mut s = frames();
            for _ in 0..READY + 2 {
                s.run(&mut w);
            }
            assert_eq!(copies(&mut w).len(), 4, "{gone}");
            assert!(w.get::<RenderLayers>(c) == Some(&RenderLayers::none()), "{gone}");
            // (The one behind the end kept behind it, at both ends.)
            let at = *w.get::<GlobalTransform>(c).unwrap();
            let near = copies(&mut w).into_iter().find(|m| m.2 == at).expect("its copy where it is");
            let cut = cut_of(&w, &near.3);
            assert!(cut.dot(at.translation().extend(1.0)) > 0.0 && cut.dot((at.translation() + Vec3::Z * 0.4).extend(1.0)) < 0.0, "{cut}");
            match gone {
                // Broken while across: its copies with it, the other's kept.
                "crate" => {
                    w.despawn(c);
                    s.run(&mut w);
                    let left = copies(&mut w);
                    assert!(left.len() == 2 && left.iter().all(|m| m.1 == other), "{left:?}");
                    assert!(!w.resource::<Doubles>().hidden.contains_key(&c));
                    continue;
                }
                // The pair taken away: no copies, each drawn as it was.
                "warp" => w.resource_mut::<CollisionWorld>().warps = Warps::default(),
                // A new world: the old one's things gone, its warps too.
                _ => {
                    w.despawn(c);
                    w.despawn(other);
                    w.insert_resource(CollisionWorld::default());
                }
            }
            s.run(&mut w);
            assert!(copies(&mut w).is_empty() && w.query::<&Double>().iter(&w).next().is_none(), "{gone}");
            assert!(w.resource::<Doubles>().is_empty(), "{gone}");
            if gone == "warp" {
                assert!(w.get::<RenderLayers>(c).is_none() && w.get::<RenderLayers>(other).is_none());
            }
        }
    }

    #[test]
    fn a_part_is_hidden_only_once_the_render_world_can_draw_its_copy_and_then_stays_hidden() {
        let mut w = yard();
        put(&mut w, door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(10.0, 1.5, 0.0), Vec3::NEG_X));
        let readiness = Readiness::default();
        w.insert_resource(readiness.clone());
        let c = crate_at(&mut w, Vec3::new(0.1, 0.9, 0.3), None);
        let at = *w.get::<GlobalTransform>(c).unwrap();
        let mut s = frames();
        // Its copies a while, but not yet drawable: drawn itself.
        for _ in 0..READY + 3 {
            s.run(&mut w);
        }
        assert!(w.get::<RenderLayers>(c).is_none());
        // Asked after: the one where it is.
        let near = copies(&mut w).into_iter().find(|m| m.2 == at).expect("its copy where it is").0;
        assert_eq!(readiness.0.lock().unwrap().asked, vec![near]);
        // Said to be drawable: hidden.
        readiness.0.lock().unwrap().drawable = HashSet::from([near]);
        s.run(&mut w);
        assert_eq!(w.get::<RenderLayers>(c), Some(&RenderLayers::none()));
        // Not for a frame (a view new to it): still hidden.
        readiness.0.lock().unwrap().drawable.clear();
        s.run(&mut w);
        assert_eq!(w.get::<RenderLayers>(c), Some(&RenderLayers::none()));
    }

    /// The player's body in the yard, in first person: a part `near` the
    /// middle (by so much in the body's own axes) and one `far` from it, of
    /// a look of their own, on the body's layer; and the main camera at
    /// `main`. The body and its two parts.
    fn body_in(w: &mut World, near: Vec3, far: Vec3, main: Vec3) -> (Entity, [Entity; 2]) {
        w.insert_resource(Onlookers { any: false, main_sees: false, warps: true });
        let look = w.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
        let (pos, frame) = (w.resource::<Player>().pos, w.resource::<Player>().frame);
        let aabb = Aabb::from_min_max(Vec3::splat(-0.15), Vec3::splat(0.15));
        let part = |w: &mut World, off: Vec3| {
            let at = GlobalTransform::from(Transform::from_translation(pos + frame.out(off)));
            w.spawn((Mesh3d(Handle::default()), MeshMaterial3d(look.clone()), at.compute_transform(), at, aabb, RenderLayers::layer(BODY_LAYER))).id()
        };
        let parts = [part(w, near), part(w, far)];
        let carried = [w.spawn_empty().id(), w.spawn_empty().id()];
        let at = GlobalTransform::from(Transform::from_translation(pos));
        let body = w.spawn((Avatar::bare(parts.to_vec(), carried), at, Visibility::Visible)).id();
        for e in parts {
            w.entity_mut(e).insert(ChildOf(body));
        }
        w.spawn((MainCamera, GlobalTransform::from(Transform::from_translation(main))));
        (body, parts)
    }

    /// A camera looking through a warp, in slot `k`, its eye at `at`; and
    /// the layers it sees.
    fn peek_at(w: &mut World, at: Vec3, k: usize) -> (Entity, RenderLayers) {
        let layers = RenderLayers::from_layers(&[0, BODY_LAYER, AWAY_LAYER, 16 + k]);
        (w.spawn((Peek { slot: k }, GlobalTransform::from(Transform::from_translation(at)), layers.clone())).id(), layers)
    }

    /// The copies there are of any look: what each is of, where it's drawn
    /// and the layers it's on.
    fn doubles(w: &mut World) -> Vec<(Entity, GlobalTransform, RenderLayers)> {
        let mut q = w.query::<(&Double, &GlobalTransform, Option<&RenderLayers>)>();
        q.iter(w).map(|(d, g, l)| (d.of, *g, l.cloned().unwrap_or_default())).collect()
    }

    /// The layers `e` is drawn on (the world's, if it says none).
    fn on(w: &World, e: Entity) -> RenderLayers {
        w.get::<RenderLayers>(e).cloned().unwrap_or_default()
    }

    #[test]
    fn the_body_come_out_of_a_wall_feet_first_is_not_seen_from_the_eye_still_over_the_floor() {
        // Fallen into an end on the floor, out of one on a wall feet first:
        // the middle's just out, the eye's still behind the wall's end (the
        // body's up into the wall), so the view's over the floor's end,
        // looking down into it. The camera looking through that one is
        // where the eye is in the body.
        let mut w = yard();
        let (a, b) = (floor(Vec3::ZERO), door(Vec3::new(10.0, 1.5, 0.0), Vec3::X));
        put(&mut w, a, b);
        let map = w.resource::<CollisionWorld>().warps.map(1);
        let frame = crate::procedural::pull::Frame::upright(Vec3::NEG_X);
        let mut p = Player::default();
        (p.pos, p.frame) = (Vec3::new(10.1, 1.5, 0.0), frame);
        let eye = p.own_eye();
        assert!(b.front(eye) < 0.0 && b.front(p.pos) > 0.0);
        p.through = Some(crate::player::Across { gate: 1, end: 2, map });
        w.insert_resource(p);
        // A shoulder by the wall's plane, and the feet well out of it.
        let (body, [shoulder, feet]) = body_in(&mut w, Vec3::new(0.0, 0.3, 0.0), Vec3::new(0.0, -1.6, 0.0), map.point(eye));
        let ((back, looking_back), (_, other)) = (peek_at(&mut w, eye, 0), peek_at(&mut w, Vec3::new(-30.0, 2.0, 5.0), 1));
        let main = RenderLayers::from_layers(&[0, FIRST_LAYER, SKY_LAYER]);
        let mut s = frames();
        for _ in 0..READY + 1 {
            s.run(&mut w);
        }
        let made = doubles(&mut w);
        assert!(made.len() == 2 && made.iter().all(|m| m.0 == shoulder), "{made:?}");
        let at = *w.get::<GlobalTransform>(shoulder).unwrap();
        let near = made.iter().find(|m| m.1 == at).expect("the shoulder's copy where it is").2.clone();
        let beyond = made.iter().find(|m| m.1 != at).expect("the shoulder's copy over the floor's end").2.clone();
        // The shoulder's hidden for its copies; the copy where it is isn't
        // seen from the eye in it, but is by the main camera (the eye's
        // elsewhere) and the other far camera; the copy over the floor's end
        // is seen by the far cameras, not the main one (its eye's in it).
        assert_eq!(on(&w, shoulder), RenderLayers::none());
        assert!(!near.intersects(&looking_back) && near.intersects(&main) && near.intersects(&other), "{near:?}");
        assert!(!beyond.intersects(&main) && beyond.intersects(&other), "{beyond:?}");
        // The feet, not copied, drawn themselves: but not from the eye in the
        // body either.
        assert!(!on(&w, feet).intersects(&looking_back) && on(&w, feet).intersects(&other), "{:?}", on(&w, feet));
        // The eye back on the body's side, the main camera in it (and no
        // camera looking back from there): as ever, the feet on the body's
        // own layer.
        w.resource_mut::<Player>().through = None;
        w.despawn(back);
        let mut q = w.query_filtered::<&mut GlobalTransform, With<MainCamera>>();
        *q.single_mut(&mut w).unwrap() = GlobalTransform::from(Transform::from_translation(eye));
        s.run(&mut w);
        assert_eq!(on(&w, feet), RenderLayers::layer(BODY_LAYER));
        // The warps gone: the shoulder as it was.
        w.resource_mut::<CollisionWorld>().warps = Warps::default();
        s.run(&mut w);
        assert!(on(&w, shoulder) == RenderLayers::layer(BODY_LAYER) && on(&w, feet) == RenderLayers::layer(BODY_LAYER));
        assert!(w.resource::<Doubles>().is_empty() && w.get::<Avatar>(body).is_some());
    }

    #[test]
    fn walking_through_a_doorway_in_first_person_the_body_is_seen_as_it_always_was() {
        // Halfway through an end stood like a door, the eye over the middle:
        // the copy where the body is seen by every camera but the main one,
        // the one beyond the other end by every camera but the one looking
        // through from the eye; the parts not copied left as they were.
        let mut w = yard();
        let (a, b) = (door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(10.0, 1.1, 0.0), Vec3::X));
        put(&mut w, a, b);
        let map = w.resource::<CollisionWorld>().warps.map(0);
        w.resource_mut::<Player>().pos = Vec3::new(0.0, 1.0, 0.05);
        let eye = w.resource::<Player>().own_eye();
        let (_, [chest, feet]) = body_in(&mut w, Vec3::new(0.0, 0.3, -0.1), Vec3::new(0.0, -0.8, 2.5), eye);
        let ((_, through), (_, other)) = (peek_at(&mut w, map.point(eye), 0), peek_at(&mut w, Vec3::new(-30.0, 2.0, 5.0), 1));
        let mut s = frames();
        for _ in 0..READY + 1 {
            s.run(&mut w);
        }
        let made = doubles(&mut w);
        let at = *w.get::<GlobalTransform>(chest).unwrap();
        let near = made.iter().find(|m| m.0 == chest && m.1 == at).expect("the chest's copy where it is");
        let beyond = made.iter().find(|m| m.0 == chest && m.1 != at).expect("the chest's copy beyond the other end");
        assert_eq!(near.2, RenderLayers::layer(AWAY_LAYER));
        assert!(!beyond.2.intersects(&through) && beyond.2.intersects(&other) && beyond.2.intersects(&RenderLayers::layer(SKY_LAYER)));
        assert_eq!(on(&w, feet), RenderLayers::layer(BODY_LAYER));
    }

    #[test]
    fn a_picture_across_an_end_is_copied_turning_as_it_does_and_seen_from_behind_as_from_in_front() {
        // A crate a fifth through an end, a picture on it that turns to face
        // whoever sees it, and a plain part.
        let mut w = yard();
        put(&mut w, door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(10.0, 1.5, 0.0), Vec3::NEG_X));
        let c = crate_at(&mut w, Vec3::new(0.1, 0.9, 0.3), None);
        let at = GlobalTransform::from(Transform::from_xyz(0.1, 1.2, 0.3));
        let aabb = Aabb::from_min_max(Vec3::new(-0.4, -0.4, 0.0), Vec3::new(0.4, 0.4, 0.0));
        let picture = w.resource_mut::<Assets<FacingLook>>().add(facing::look(StandardMaterial::default()));
        let picture = w.spawn((Mesh3d(Handle::default()), MeshMaterial3d(picture), Way::Upright.tag(), at.compute_transform(), at, aabb, ChildOf(c))).id();
        let plain = w.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
        let plain = w.spawn((Mesh3d(Handle::default()), MeshMaterial3d(plain), at.compute_transform(), at, aabb, ChildOf(c))).id();
        let mut s = frames();
        for _ in 0..READY + 1 {
            s.run(&mut w);
        }
        // Each of the two drawn at both ends: the picture's copies turning
        // as it does, their look one whose back is seen as its front; the
        // plain part's not turning, its back its inside.
        let mut q = w.query::<(&Double, &MeshMaterial3d<CutLook>, Option<&MeshTag>)>();
        let made: Vec<(Entity, Vec4, Option<MeshTag>)> = q.iter(&w).map(|(d, m, t)| (d.of, w.resource::<Assets<CutLook>>().get(&m.0).unwrap().extension.sheet, t.cloned())).collect();
        let of = |e: Entity| made.iter().filter(|m| m.0 == e).collect::<Vec<_>>();
        assert!(of(picture).len() == 2 && of(picture).iter().all(|m| m.1 == Vec4::X && m.2 == Some(Way::Upright.tag())), "{made:?}");
        assert!(of(plain).len() == 2 && of(plain).iter().all(|m| m.1 == Vec4::ZERO && m.2.is_none()), "{made:?}");
        assert_eq!(w.get::<RenderLayers>(picture), Some(&RenderLayers::none()));
    }

    #[test]
    fn the_player_s_picture_is_drawn_at_both_ends_with_the_body() {
        // In third person with sprites for the creatures, the player's own
        // picture (not hung from the body) halfway through an end.
        let mut w = yard();
        put(&mut w, door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(10.0, 1.1, 0.0), Vec3::X));
        w.resource_mut::<Player>().pos = Vec3::new(0.0, 1.0, 0.05);
        w.insert_resource(Onlookers { any: false, main_sees: true, warps: true });
        let carried = [w.spawn_empty().id(), w.spawn_empty().id()];
        w.spawn((Avatar::bare(Vec::new(), carried), GlobalTransform::default(), Visibility::Hidden));
        let look = w.resource_mut::<Assets<FacingLook>>().add(facing::look(StandardMaterial::default()));
        let at = GlobalTransform::from(Transform::from_xyz(0.0, 1.0, 0.05));
        let aabb = Aabb::from_min_max(Vec3::new(-0.9, -0.9, 0.0), Vec3::new(0.9, 0.9, 0.0));
        let picture = (PlayerSprite::bare(), Mesh3d(Handle::default()), MeshMaterial3d(look), Way::Upright.tag());
        let sprite = w.spawn((picture, at.compute_transform(), at, aabb)).id();
        let mut s = frames();
        for _ in 0..READY + 1 {
            s.run(&mut w);
        }
        let made = doubles(&mut w);
        assert!(made.len() == 2 && made.iter().all(|m| m.0 == sprite), "{made:?}");
        assert_eq!(w.get::<RenderLayers>(sprite), Some(&RenderLayers::none()));
    }

    #[test]
    fn with_no_warps_or_nothing_across_nothing_is_touched() {
        // No warps: no copies, no looks made, the crate as it was.
        let mut w = yard();
        let c = crate_at(&mut w, Vec3::new(0.1, 0.9, 0.3), None);
        let mut s = frames();
        for _ in 0..READY + 2 {
            s.run(&mut w);
        }
        assert!(copies(&mut w).is_empty() && w.get::<RenderLayers>(c).is_none());
        assert!(w.resource::<Assets<CutPropLook>>().is_empty() && w.resource::<Doubles>().is_empty());
        // Warps, the crate well clear of them: likewise.
        put(&mut w, door(Vec3::new(0.0, 1.1, -4.0), Vec3::Z), door(Vec3::new(10.0, 1.5, 0.0), Vec3::NEG_X));
        for _ in 0..READY + 2 {
            s.run(&mut w);
        }
        assert!(copies(&mut w).is_empty() && w.get::<RenderLayers>(c).is_none());
        assert!(w.resource::<Assets<CutPropLook>>().is_empty());
        // Switched off, one across it: likewise.
        put(&mut w, door(Vec3::new(0.0, 1.1, 0.0), Vec3::Z), door(Vec3::new(10.0, 1.5, 0.0), Vec3::NEG_X));
        w.resource_mut::<CopySettings>().on = false;
        for _ in 0..READY + 2 {
            s.run(&mut w);
        }
        assert!(copies(&mut w).is_empty() && w.get::<RenderLayers>(c).is_none());
    }
}
