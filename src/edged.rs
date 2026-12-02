//! How a maze's own surfaces are drawn: the standard material, darkened
//! along the creases about each polygon (`assets/shaders/edged.wesl`), so
//! the shapes of the cells read without real shadows. The darkening is
//! worked out pixel by pixel from the creases the maze's mesher lists
//! ([`crate::procedural::mesher`]), handed to the shader as a picture
//! ([`picture`]); so a wall's rectangle is drawn as two triangles, where
//! once it took ten to draw the band along its edges.

use bevy::asset::RenderAssetUsages;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;

use crate::procedural::mesher::Edge;

/// What a maze's own surfaces are drawn with.
pub type EdgedLook = ExtendedMaterial<StandardMaterial, Edges>;

/// The creases a maze's surfaces are darkened along: [`picture`].
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Edges {
    #[texture(100, sample_type = "float", filterable = false)]
    pub edges: Handle<Image>,
}

impl MaterialExtension for Edges {
    fn fragment_shader() -> ShaderRef {
        "shaders/edged.wesl".into()
    }
}

/// How many texels across the creases' picture is (as the shader has it).
const ACROSS: usize = 256;

/// A maze's creases as the shader takes them: two texels each, row after
/// row (never no texels at all).
pub fn picture(edges: &[Edge]) -> Image {
    let rows = (edges.len() * 2).div_ceil(ACROSS).max(1);
    let mut data = vec![0u8; rows * ACROSS * 16];
    for (k, value) in edges.iter().flatten().enumerate() {
        data[4 * k..4 * k + 4].copy_from_slice(&value.to_le_bytes());
    }
    let size = Extent3d { width: ACROSS as u32, height: rows as u32, depth_or_array_layers: 1 };
    Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba32Float, RenderAssetUsages::RENDER_WORLD)
}

/// A look for something of the world's: the standard material, or a
/// maze's own.
#[derive(Clone, PartialEq)]
pub enum Look {
    Plain(Handle<StandardMaterial>),
    Edged(Handle<EdgedLook>),
}

impl Look {
    /// The look two of a mesh's components say it has, if either does.
    pub fn of(plain: Option<&MeshMaterial3d<StandardMaterial>>, edged: Option<&MeshMaterial3d<EdgedLook>>) -> Option<Look> {
        plain.map(|m| Look::Plain(m.0.clone())).or(edged.map(|m| Look::Edged(m.0.clone())))
    }

    /// Given to an entity to be drawn with.
    pub fn put_on(&self, entity: &mut EntityCommands) {
        match self {
            Look::Plain(look) => entity.insert(MeshMaterial3d(look.clone())),
            Look::Edged(look) => entity.insert(MeshMaterial3d(look.clone())),
        };
    }
}

pub struct EdgedPlugin;

impl Plugin for EdgedPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<EdgedLook>::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_creases_picture_has_two_texels_for_each_in_rows() {
        let edges: Vec<Edge> = (0..300).map(|k| [k as f32, 1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0]).collect();
        let image = picture(&edges);
        assert_eq!((image.width(), image.height()), (256, 3));
        let data = image.data.as_ref().expect("a picture with something in it");
        let number = |texel: usize, k: usize| f32::from_le_bytes(std::array::from_fn(|b| data[texel * 16 + k * 4 + b]));
        // (The 200th: its ends in texel 400, on the second row; how far it
        // reaches in the next.)
        assert_eq!((number(400, 0), number(400, 3), number(401, 0)), (200.0, 3.0, 4.0));
        assert_eq!(picture(&[]).height(), 1);
    }
}
