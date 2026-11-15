//! Loads the tile textures (in `assets/tiles`) with a repeating, pixel-crisp
//! sampler and adds mipmaps (Bevy doesn't generate them for PNGs) so distant
//! walls don't shimmer.

use bevy::asset::AssetEvent;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

#[derive(Resource)]
pub struct Textures {
    pub floor: Handle<Image>,
    pub wall: Handle<Image>,
    pub ceiling: Handle<Image>,
    /// For procedural worlds. Glass curtain wall: one window bay (with its
    /// floor slab) per repeat.
    pub office: Handle<Image>,
    /// A punched window in a rendered wall, one bay per repeat.
    pub flats: Handle<Image>,
    /// Both with their glass cut out (transparent), and walled over.
    pub office_cut: Handle<Image>,
    pub flats_cut: Handle<Image>,
    pub office_blank: Handle<Image>,
    pub flats_blank: Handle<Image>,
    /// Four wooden planks.
    pub planks: Handle<Image>,
    /// Inside buildings (see [`crate::procedural::Mat`]).
    pub plaster: Handle<Image>,
    pub wallpaper: Handle<Image>,
    pub carpet: Handle<Image>,
    pub ceramic: Handle<Image>,
    pub concrete: Handle<Image>,
    pub panels: Handle<Image>,
    pub parquet: Handle<Image>,
    /// A lamp's diffuser.
    pub lamp: Handle<Image>,
}

pub fn sampler() -> ImageSampler {
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        address_mode_w: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    })
}

/// The tile `tiles/<name>.png`, repeating (and given mipmaps once it's
/// loaded: see [`add_mipmaps`]).
pub fn tile(asset_server: &AssetServer, name: &str) -> Handle<Image> {
    asset_server.load_builder().with_settings(|s: &mut ImageLoaderSettings| s.sampler = sampler()).load(format!("{TILES}/{name}.png"))
}

/// Where the tiles are, in the assets.
const TILES: &str = "tiles";

pub fn load(asset_server: &AssetServer) -> Textures {
    let load = |name: &str| tile(asset_server, name);
    Textures {
        floor: load("cobblestone"),
        wall: load("brick"),
        ceiling: load("noise"),
        office: load("office"),
        flats: load("flats"),
        office_cut: load("office_cut"),
        flats_cut: load("flats_cut"),
        office_blank: load("office_blank"),
        flats_blank: load("flats_blank"),
        planks: load("planks"),
        plaster: load("plaster"),
        wallpaper: load("wallpaper"),
        carpet: load("carpet"),
        ceramic: load("ceramic"),
        concrete: load("concrete"),
        panels: load("panels"),
        parquet: load("parquet"),
        lamp: load("lamp"),
    }
}

/// Which way a picture standing in the world (a creature's, the player's, a
/// box's) faces as far as the light is concerned: mostly up, a little
/// towards the camera. So it's lit as the ground it stands on is, in the sun
/// or in the dark, from whichever side it's seen, never black against a sun
/// behind it, and a flashlight still shows it.
const SPRITE_NORMAL: Vec3 = Vec3::new(0.0, 0.93, 0.37);

/// [`SPRITE_NORMAL`] made a unit vector, for a mesh.
pub fn sprite_normal() -> [f32; 3] {
    SPRITE_NORMAL.normalize().to_array()
}

/// A square picture `size` across, facing +z, lit as [`SPRITE_NORMAL`] says.
pub fn sprite_quad(size: f32) -> Mesh {
    let h = size / 2.0;
    let n = sprite_normal();
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[-h, -h, 0.0], [h, -h, 0.0], [h, h, 0.0], [-h, h, 0.0]])
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![n; 4])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]])
        .with_inserted_indices(bevy::mesh::Indices::U32(vec![0, 1, 2, 0, 2, 3]))
}

/// The look of a picture standing in the world: `image` tinted `tint`, cut
/// out where it's clear, seen from both sides, taking the light where it is
/// (its normals aren't turned round from behind: see [`SPRITE_NORMAL`]).
pub fn sprite_material(image: Handle<Image>, tint: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: tint,
        base_color_texture: Some(image),
        alpha_mode: AlphaMode::Mask(0.5),
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        double_sided: false,
        cull_mode: None,
        ..default()
    }
}

/// Every tile gets its mipmaps as it's loaded.
pub fn add_mipmaps(mut events: MessageReader<AssetEvent<Image>>, mut images: ResMut<Assets<Image>>, server: Res<AssetServer>) {
    for event in events.read() {
        let AssetEvent::LoadedWithDependencies { id } = event else { continue };
        if !server.get_path(*id).is_some_and(|path| path.path().starts_with(TILES)) {
            continue;
        }
        if let Some(mut image) = images.get_mut(*id) {
            generate_mips(&mut image);
        }
    }
}

fn to_linear(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(l: f32) -> u8 {
    let c = if l <= 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
    (c * 255.0).round().clamp(0.0, 255.0) as u8
}

fn generate_mips(image: &mut Image) {
    let format = image.texture_descriptor.format;
    let srgb = match format {
        TextureFormat::Rgba8UnormSrgb => true,
        TextureFormat::Rgba8Unorm => false,
        _ => return,
    };
    if image.texture_descriptor.mip_level_count > 1 || image.texture_descriptor.size.depth_or_array_layers != 1 {
        return;
    }
    let Some(data) = image.data.as_ref() else { return };
    let (out, count) = mip_chain(data, (image.width() as usize, image.height() as usize), srgb);
    image.data = Some(out);
    image.texture_descriptor.mip_level_count = count;
}

/// `data` (a picture `w` by `h`, four bytes a pixel, the colours in sRGB if
/// `srgb`) followed by each of its mipmaps, halving down to a pixel; and
/// how many levels that makes.
pub fn mip_chain(data: &[u8], (mut w, mut h): (usize, usize), srgb: bool) -> (Vec<u8>, u32) {
    let decode = |b: u8, channel: usize| if srgb && channel < 3 { to_linear(b) } else { b as f32 / 255.0 };
    let encode = |v: f32, channel: usize| {
        if srgb && channel < 3 { to_srgb(v) } else { (v * 255.0).round().clamp(0.0, 255.0) as u8 }
    };
    let mut level: Vec<f32> = data[..w * h * 4].iter().enumerate().map(|(i, b)| decode(*b, i % 4)).collect();
    let mut out = data[..w * h * 4].to_vec();
    let mut count = 1;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = vec![0.0f32; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                for ch in 0..4 {
                    let mut sum = 0.0;
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let sx = (x * 2 + dx).min(w - 1);
                        let sy = (y * 2 + dy).min(h - 1);
                        sum += level[(sy * w + sx) * 4 + ch];
                    }
                    next[(y * nw + x) * 4 + ch] = sum / 4.0;
                }
            }
        }
        out.extend(next.iter().enumerate().map(|(i, v)| encode(*v, i % 4)));
        level = next;
        w = nw;
        h = nh;
        count += 1;
    }
    (out, count)
}
