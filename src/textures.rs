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
        // (The glass towers' windows are drawn as pale as the towers
        // are from afar.)
        let office = server.get_path(*id).is_some_and(|path| path.path().file_stem().is_some_and(|name| name == "office_cut"));
        if let Some(mut image) = images.get_mut(*id) {
            generate_mips(&mut image, if office { crate::procedural::building::PALER } else { [1.0; 3] });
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

/// A tile's mipmaps (a tile with holes cut in it: [`cut_chain`], what's
/// drawn in them `glass` times as bright).
fn generate_mips(image: &mut Image, glass: [f32; 3]) {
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
    let size = (image.width() as usize, image.height() as usize);
    let cut = data[..size.0 * size.1 * 4].as_chunks::<4>().0.iter().any(|px| px[3] < 128);
    let (out, count) = if cut { cut_chain(data, size, srgb, glass) } else { mip_chain(data, size, srgb) };
    image.data = Some(out);
    image.texture_descriptor.mip_level_count = count;
}

/// From this mipmap on (an eighth the size), a tile with holes cut in it
/// has them closed: where a frame an eighth of a quarter of the tile wide,
/// as the facades' are, comes to less than half a pixel.
const CLOSED: u32 = 3;

/// [`mip_chain`] for a tile with holes cut in it (a facade with its
/// windows cut out, drawn where it's more than half there): the picture
/// and its first mipmaps as they come, holes and all; the smaller ones
/// ([`CLOSED`]) with the holes closed, what the picture has under them
/// drawn there (the glass), `glass` times as bright. Halved again and
/// again as it is, what's round the holes is soon less than half of any
/// pixel, and then none of it would be drawn: a wall seen from far off, or
/// along itself, would be gone, all but what's behind it.
pub fn cut_chain(data: &[u8], (w, h): (usize, usize), srgb: bool, glass: [f32; 3]) -> (Vec<u8>, u32) {
    let (open, count) = mip_chain(data, (w, h), srgb);
    let mut shut = data[..w * h * 4].to_vec();
    for px in shut.as_chunks_mut::<4>().0 {
        if px[3] < 128 {
            for c in 0..3 {
                px[c] = if srgb { to_srgb(to_linear(px[c]) * glass[c]) } else { (px[c] as f32 * glass[c]).round().clamp(0.0, 255.0) as u8 };
            }
        }
        px[3] = 255;
    }
    let (shut, _) = mip_chain(&shut, (w, h), srgb);
    let mut out = Vec::with_capacity(open.len());
    let (mut at, mut size) = (0, (w, h));
    for level in 0..count {
        let len = size.0 * size.1 * 4;
        out.extend_from_slice(if level < CLOSED { &open[at..at + len] } else { &shut[at..at + len] });
        (at, size) = (at + len, ((size.0 / 2).max(1), (size.1 / 2).max(1)));
    }
    (out, count)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_tiles_holes_close_in_its_small_mipmaps() {
        // A frame two pixels wide along two sides of a hole, 16 by 16: the
        // frame white, what's under the hole dark.
        let (n, frame, under) = (16usize, [255u8, 255, 255, 255], [40u8, 60, 80, 0]);
        let data: Vec<u8> = (0..n * n).flat_map(|i| if i % n < 2 || i / n < 2 { frame } else { under }).collect();
        let (chain, count) = cut_chain(&data, (n, n), true, [2.0, 2.0, 2.0]);
        assert_eq!((count, chain.len()), (5, (256 + 64 + 16 + 4 + 1) * 4));
        let level = |k: usize| {
            let from: usize = (0..k).map(|j| (n >> j) * (n >> j) * 4).sum();
            &chain[from..from + (n >> k) * (n >> k) * 4]
        };
        // As it is, and halved, and halved again: the hole's there, the
        // frame's drawn (half of each pixel along it, or more).
        assert_eq!(level(0), &data[..]);
        for k in 1..3 {
            let (m, there): (usize, Vec<u8>) = (n >> k, level(k).as_chunks::<4>().0.iter().map(|px| px[3]).collect());
            assert!(there.iter().enumerate().all(|(i, a)| (*a >= 128) == (i % m == 0 || i / m == 0)), "level {k}: {there:?}");
        }
        // Smaller: all there, the hole drawn as what's under it, brighter
        // than the picture has it and darker than the frame.
        for k in 3..5 {
            assert!(level(k).as_chunks::<4>().0.iter().all(|px| px[3] == 255), "level {k}");
        }
        let last = level(4);
        assert!(last[0] > 40 + 20 && last[0] < 200 && last[2] > last[0], "{last:?}");
        // (Plainly halved, the frame is less than half of those pixels:
        // none of it would be drawn.)
        let (plain, _) = mip_chain(&data, (n, n), true);
        assert!(plain[plain.len() - 1] < 128 && plain[plain.len() - 17] < 128);
        // A tile with no holes is halved as ever.
        let whole: Vec<u8> = data.as_chunks::<4>().0.iter().flat_map(|px| [px[0], px[1], px[2], 255]).collect();
        let mut image = Image::new(
            bevy::render::render_resource::Extent3d { width: 16, height: 16, depth_or_array_layers: 1 },
            bevy::render::render_resource::TextureDimension::D2,
            whole.clone(),
            TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::default(),
        );
        generate_mips(&mut image, [2.0; 3]);
        assert_eq!((image.texture_descriptor.mip_level_count, image.data.as_deref()), (5, Some(&mip_chain(&whole, (n, n), true).0[..])));
    }
}
