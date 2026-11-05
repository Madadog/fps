//! Loads the tile textures with a repeating, pixel-crisp sampler and adds
//! mipmaps (Bevy doesn't generate them for PNGs) so distant walls don't
//! shimmer. A few more textures in the same style are drawn in code.

use bevy::asset::{AssetEvent, RenderAssetUsages};
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::maze::Rng;

#[derive(Resource)]
pub struct Textures {
    pub floor: Handle<Image>,
    pub wall: Handle<Image>,
    pub ceiling: Handle<Image>,
}

fn sampler() -> ImageSampler {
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

pub fn load(asset_server: &AssetServer) -> Textures {
    let load = |path: &'static str| -> Handle<Image> {
        asset_server
            .load_builder()
            .with_settings(|s: &mut ImageLoaderSettings| s.sampler = sampler())
            .load(path)
    };
    Textures {
        floor: load("tiles/cobblestone.png"),
        wall: load("tiles/brick.png"),
        ceiling: load("tiles/noise.png"),
    }
}

/// Textures drawn in code for procedural worlds.
pub struct Drawn {
    /// Glass curtain wall: one window bay (with its floor slab) per repeat.
    pub office: Handle<Image>,
    /// A punched window in a rendered wall, one bay per repeat.
    pub flats: Handle<Image>,
    /// Four wooden planks.
    pub planks: Handle<Image>,
}

pub fn generate(images: &mut Assets<Image>) -> Drawn {
    Drawn { office: images.add(draw(office)), flats: images.add(draw(flats)), planks: images.add(draw(planks)) }
}

const SIZE: u32 = 32;

/// A 32×32 sRGB texture from a per-pixel painter (y = 0 at the top).
fn draw(paint: fn(u32, u32, &mut Rng) -> [i32; 3]) -> Image {
    let mut rng = Rng::new(0x7E47);
    let mut data = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let c = paint(x, y, &mut rng);
            data.extend(c.map(|v| v.clamp(0, 255) as u8));
            data.push(255);
        }
    }
    let mut image = Image::new(
        Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = sampler();
    generate_mips(&mut image);
    image
}

/// A side of a wooden crate, for the cubes.
pub fn crate_side(images: &mut Assets<Image>) -> Handle<Image> {
    images.add(draw(crate_boards))
}

/// A frame of boards round the edge, boards inside running up and down,
/// and a brace across from corner to corner.
fn crate_boards(x: u32, y: u32, rng: &mut Rng) -> [i32; 3] {
    let line = [92, 60, 34];
    let (x, y) = (x as i32, y as i32);
    let edge = x.min(y).min(31 - x).min(31 - y);
    if edge == 0 || edge == 4 {
        return shade(line, grain(rng, 4));
    }
    if edge < 4 {
        // Nails near the frame's corners.
        if (x == 2 || x == 29) && (y == 2 || y == 29) {
            return shade([62, 60, 64], grain(rng, 3));
        }
        let streak = if (x * 7 + y * 3) % 13 == 0 { -12 } else { 0 };
        return shade([204, 154, 94], streak + grain(rng, 6));
    }
    let brace = (x + y - 31).abs();
    if brace <= 2 {
        return shade([196, 146, 86], grain(rng, 6));
    }
    if brace == 3 {
        return shade(line, grain(rng, 4));
    }
    if (x - 5) % 6 == 5 {
        return shade(line, 14 + grain(rng, 4));
    }
    let tone = [0, -12, 6, -6][((x - 5) / 6) as usize % 4];
    let streak = if (x * 5 + y * 11) % 17 == 0 { -10 } else { 0 };
    shade([172, 124, 72], tone + streak + grain(rng, 6))
}

fn grain(rng: &mut Rng, amount: i32) -> i32 {
    rng.below(2 * amount as usize + 1) as i32 - amount
}

fn shade(c: [i32; 3], d: i32) -> [i32; 3] {
    c.map(|v| v + d)
}

fn office(x: u32, y: u32, rng: &mut Rng) -> [i32; 3] {
    let frame = [206, 208, 213];
    if y >= 26 {
        // Floor slab between storeys, lit along its top edge.
        let slab = if y == 26 { [196, 198, 204] } else { [150, 154, 162] };
        return shade(slab, grain(rng, 5));
    }
    if x <= 1 || y == 12 {
        return shade(if x == 1 { shade(frame, -22) } else { frame }, grain(rng, 3));
    }
    // Glass: lighter towards the top, with a diagonal reflection.
    let mut glass = [76, 102, 130];
    glass = shade(glass, (26 - y as i32) / 2);
    if ((x + y) % 40) as i32 - 9 >= 0 && (x + y) % 40 < 15 {
        glass = shade(glass, 30);
    }
    shade(glass, grain(rng, 4))
}

fn flats(x: u32, y: u32, rng: &mut Rng) -> [i32; 3] {
    let wall = shade([206, 199, 188], grain(rng, 7));
    let (x, y) = (x as i32, y as i32);
    if (8..=23).contains(&x) && (22..=23).contains(&y) {
        return shade([178, 174, 168], grain(rng, 4));
    }
    if (9..=22).contains(&x) && (6..=21).contains(&y) {
        let edge = x == 9 || x == 22 || y == 6 || y == 21 || x == 15 || x == 16;
        if edge {
            return shade([238, 238, 234], grain(rng, 3));
        }
        let mut glass = shade([64, 82, 102], (21 - y) / 2);
        if x + y < 24 && x + y > 19 {
            glass = shade(glass, 34);
        }
        return shade(glass, grain(rng, 4));
    }
    // Shadow under the sill and a faint line at each floor.
    if y == 24 && (8..=23).contains(&x) {
        return shade(wall, -26);
    }
    if y == 31 {
        return shade(wall, -14);
    }
    wall
}

fn planks(x: u32, y: u32, rng: &mut Rng) -> [i32; 3] {
    let row = y / 8;
    if y.is_multiple_of(8) {
        return shade([70, 64, 58], grain(rng, 4));
    }
    // Staggered butt joints.
    if x == (row * 11 + 5) % SIZE {
        return shade([88, 80, 72], grain(rng, 4));
    }
    let tone = [0, 12, -8, 6][row as usize];
    let streak = if (x * 7 + row * 13 + y * 3).is_multiple_of(11) { -14 } else { 0 };
    let edge = if y % 8 == 7 { -16 } else if y % 8 == 1 { 10 } else { 0 };
    shade([196, 186, 176], tone + streak + edge + grain(rng, 5))
}

pub fn add_mipmaps(
    mut events: MessageReader<AssetEvent<Image>>,
    mut images: ResMut<Assets<Image>>,
    textures: Option<Res<Textures>>,
) {
    let Some(t) = textures else { return };
    for event in events.read() {
        let AssetEvent::LoadedWithDependencies { id } = event else { continue };
        if ![&t.floor, &t.wall, &t.ceiling].iter().any(|h| h.id() == *id) {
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
    let (mut w, mut h) = (image.width() as usize, image.height() as usize);
    let decode = |b: u8, channel: usize| if srgb && channel < 3 { to_linear(b) } else { b as f32 / 255.0 };
    let encode = |v: f32, channel: usize| {
        if srgb && channel < 3 { to_srgb(v) } else { (v * 255.0).round().clamp(0.0, 255.0) as u8 }
    };
    let mut level: Vec<f32> = data.iter().enumerate().map(|(i, b)| decode(*b, i % 4)).collect();
    let mut out = data.clone();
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
    image.data = Some(out);
    image.texture_descriptor.mip_level_count = count;
}
