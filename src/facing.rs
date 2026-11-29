//! Pictures standing in the world that turn to face whoever looks at them
//! (billboards): the creatures' sprites, the player's, energy balls, balls of
//! fire, the pieces of a torn picture, the boxes lying about. Each camera
//! sees each one turned to face it, worked out as it's drawn for that camera
//! (`assets/shaders/facing.wesl`, the vertex shader of [`FacingLook`] and of
//! the warps' cut looks, [`crate::warp_copies::CutLook`]): so a camera
//! looking through a warp (whose picture shows what's beyond it: see
//! [`crate::warp_view`]) sees them facing it, as the main camera does,
//! however the warp turns the view, however many warps deep; and so do the
//! harness's onlookers.
//!
//! The game still turns each one to face the main camera itself, as it
//! always has: its transform is what everything else goes by (its shadow,
//! which way a torn one's pieces fly, its copies at a warp). The shader
//! leaves one that faces the camera it's drawing for already as it is (so
//! the main view is drawn as it always was, to the last bit), and turns any
//! other about its own middle (its origin) as its [`Way`] says: a
//! [`MeshTag`] on it.
//!
//! Which picture it shows (the player's from behind, in front or from the
//! side; a sheep turned about to go left) is still chosen for the main
//! camera: only which way it faces is each camera's own.

use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoAutoAabb, VisibilitySystems};
use bevy::mesh::MeshTag;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

/// What a picture that turns to face whoever looks at it is drawn with: the
/// standard material, turned to face each camera as its [`Way`] says.
pub type FacingLook = ExtendedMaterial<StandardMaterial, Facing>;

/// The part of a [`FacingLook`] that turns it: nothing but its vertex
/// shader.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug, Default)]
pub struct Facing {}

impl MaterialExtension for Facing {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// The vertex shader that turns pictures to face each camera (for the cut
/// looks too).
pub const SHADER: &str = "shaders/facing.wesl";

/// How a picture turns to face whoever looks at it (its [`MeshTag`]: see
/// [`Way::tag`]; none, or another number, it's drawn as it's placed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Facing the way the camera looks, upright on the screen (as turned
    /// as the camera is): a ball of fire, an energy ball, a fly.
    Face = 1,
    /// Standing along its own up as it's placed, turned about that to face
    /// the way the camera looks: a creature, the player, a box lying about.
    Upright = 2,
    /// Facing the way the camera looks, turned in the picture's plane as
    /// far as it's turned for the main camera, as near as that camera sees
    /// it: a piece of a torn picture, spinning as it flies.
    Spin = 3,
}

impl Way {
    /// The tag that says so.
    pub fn tag(self) -> MeshTag {
        MeshTag::new(self as u32)
    }

    /// The way a tag says, if it says one.
    pub fn of(tag: &MeshTag) -> Option<Way> {
        match tag.value {
            1 => Some(Way::Face),
            2 => Some(Way::Upright),
            3 => Some(Way::Spin),
            _ => None,
        }
    }
}

/// A [`FacingLook`] of `base`.
pub fn look(base: StandardMaterial) -> FacingLook {
    ExtendedMaterial { base, extension: Facing {} }
}

pub struct FacingPlugin;

impl Plugin for FacingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<FacingLook>::default())
            .add_systems(PostUpdate, (bounded.after(VisibilitySystems::CalculateBounds).before(VisibilitySystems::CheckVisibility),));
    }
}

/// The bounds of something drawn `bounds` big that's turned any way about
/// its own middle: a box round all it could reach.
pub fn turned_any_way(bounds: &Aabb) -> Aabb {
    let reach = (bounds.center.abs() + bounds.half_extents).length();
    Aabb::from_min_max(Vec3::splat(-reach), Vec3::splat(reach))
}

/// Pictures that turn to face whoever looks at them, once their bounds are
/// worked out from their meshes: bounds big enough for any way they're
/// turned, so a camera they're turned to face that they weren't placed
/// facing doesn't leave them out (a flat picture's bounds are flat), kept
/// from then on.
fn bounded(mut commands: Commands, mut found: Query<(Entity, &MeshTag, &mut Aabb), Without<NoAutoAabb>>) {
    for (e, tag, mut bounds) in &mut found {
        if Way::of(tag).is_some() {
            *bounds = turned_any_way(&bounds);
            commands.entity(e).insert(NoAutoAabb);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::Schedule;

    #[test]
    fn a_way_is_told_by_its_tag_and_nothing_else_is_one() {
        for way in [Way::Face, Way::Upright, Way::Spin] {
            assert_eq!(Way::of(&way.tag()), Some(way));
        }
        assert_eq!(Way::of(&MeshTag::new(0)), None);
        assert_eq!(Way::of(&MeshTag::new(7)), None);
    }

    #[test]
    fn a_flat_picture_that_turns_is_bounded_all_round_and_others_are_left_alone() {
        let mut w = World::new();
        let flat = Aabb::from_min_max(Vec3::new(-0.9, -0.9, 0.0), Vec3::new(0.9, 0.9, 0.0));
        let turning = w.spawn((Way::Upright.tag(), flat)).id();
        let tagged_else = w.spawn((MeshTag::new(9), flat)).id();
        let plain = w.spawn(flat).id();
        let mut s = Schedule::default();
        s.add_systems(bounded);
        s.run(&mut w);
        // (As far as its corners reach, every way.)
        let b = *w.get::<Aabb>(turning).unwrap();
        let reach = 0.9 * std::f32::consts::SQRT_2;
        assert!((Vec3::from(b.half_extents) - Vec3::splat(reach)).length() < 1e-5 && Vec3::from(b.center).length() < 1e-6, "{b:?}");
        assert!(w.get::<NoAutoAabb>(turning).is_some());
        for e in [tagged_else, plain] {
            assert_eq!(*w.get::<Aabb>(e).unwrap(), flat);
            assert!(w.get::<NoAutoAabb>(e).is_none());
        }
        // (Kept so: not done again.)
        s.run(&mut w);
        assert_eq!(*w.get::<Aabb>(turning).unwrap(), b);
    }
}
