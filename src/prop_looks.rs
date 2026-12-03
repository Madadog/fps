//! How the props look ([`crate::props`]): each shape's surface made in
//! parts, each wearing a tile of its own (`assets/tiles`), laid out by the
//! prop's size so the tiles repeat rather than stretch.
//!
//! In wood (and crate wood): a crate (a box of crate wood, unless it's as
//! thin as a board) has a framed side on each face, and on a long face a
//! side whose frames repeat along it; a plank (any other box much longer
//! one way) has grain along its length and end grain on its ends; any other
//! box is boarded. A ramp has a boarded
//! slope (treads across it), framed triangular sides and boarded ends. A
//! cylinder is a barrel (staves round it, a lid on each end), or, if it's
//! short, a cartwheel (spokes on its faces, grain round its rim). A cone is
//! carved: grain from its base to its tip, end grain on its base. A ball has
//! grain round it; a capsule is a log (grain along it, end grain on its
//! ends). The other stuffs wear their own picture, a tile to the metre.
//!
//! However many tiles it wears, a prop is one mesh with one material: the
//! tiles are the layers of one picture ([`TileArray`]), and each corner of
//! the mesh names its layer (its second picture coordinates) for the
//! props' shader (`assets/shaders/props.wesl`, [`PropMaterial`]) to pick;
//! a corner's colour tints its part (crate wood's own colour, on a tile
//! drawn in greys).

use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension};
use bevy::shader::ShaderRef;

use crate::collision::wedge_points;
use crate::physics::{Shape, Stuff};
use crate::shards::Tris;

/// What the props wear: their stuff's look (its tint, how rough or metal)
/// with the picture taken, corner by corner, from a layer of the props'
/// tiles.
pub type PropMaterial = ExtendedMaterial<StandardMaterial, PropTiles>;

/// The props' tiles, for [`PropMaterial`]: see [`TileArray`].
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct PropTiles {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    pub tiles: Handle<Image>,
}

impl MaterialExtension for PropTiles {
    fn fragment_shader() -> ShaderRef {
        "shaders/props.wesl".into()
    }
}

/// The pictures the props wear, as layers of one picture (in the order of
/// [`Tile`], a stuff's own after: see [`Tile::layer`]), made once they've
/// all loaded or failed to (one that failed is left grey); until then the
/// props aren't drawn.
#[derive(Resource)]
pub struct TileArray {
    pub array: Handle<Image>,
    layers: Vec<(String, Handle<Image>)>,
    made: bool,
}

/// The tiles' files, layer by layer (`assets/tiles`): those drawn for wood,
/// in the order of [`Tile`], then stone's and the rest's own.
const LAYERS: [&str; 12] = ["crate", "crate_long", "planks", "grain", "endgrain", "slope", "ramp_side", "staves", "lid", "wheel", "cobblestone", "noise"];

impl TileArray {
    /// Asks for the tiles, and keeps a place for the picture they'll make.
    pub fn load(server: &AssetServer, images: &Assets<Image>) -> TileArray {
        TileArray::load_named(server, images, &LAYERS)
    }

    fn load_named(server: &AssetServer, images: &Assets<Image>, names: &[&str]) -> TileArray {
        let layers = names.iter().map(|name| (name.to_string(), crate::textures::tile(server, name))).collect();
        TileArray { array: images.reserve_handle(), layers, made: false }
    }
}

/// Once every tile's loaded (or failed to): the tiles made into one
/// picture of layers, each with its mipmaps (the props are drawn from then
/// on). One that can't be had, or used, is plain grey, and said so.
pub fn make_array(mut tiles: ResMut<TileArray>, mut images: ResMut<Assets<Image>>, server: Res<AssetServer>) {
    if tiles.made {
        return;
    }
    let mut loaded: Vec<Option<&Image>> = Vec::with_capacity(tiles.layers.len());
    for (_, handle) in &tiles.layers {
        match images.get(handle) {
            Some(image) => loaded.push(Some(image)),
            None if matches!(server.load_state(handle), bevy::asset::LoadState::Failed(_)) => loaded.push(None),
            None => return,
        }
    }
    // (As big as the first there is.)
    let (w, h) = loaded.iter().flatten().next().map_or((32, 32), |i| (i.width(), i.height()));
    let mut data = Vec::new();
    let mut levels = 1;
    let grey = vec![160; (w * h * 4) as usize];
    for (image, (name, _)) in loaded.iter().zip(&tiles.layers) {
        let Some(image) = image else {
            warn!("tile {name} didn't load: a prop tile left grey");
            let (chain, count) = crate::textures::mip_chain(&grey, (w as usize, h as usize), true);
            data.extend(chain);
            levels = count;
            continue;
        };
        let pixels = image.data.as_ref().filter(|d| d.len() >= (w * h * 4) as usize);
        let fits = image.width() == w && image.height() == h && image.texture_descriptor.format == TextureFormat::Rgba8UnormSrgb;
        let base = match pixels.filter(|_| fits) {
            Some(d) => &d[..(w * h * 4) as usize],
            None => {
                warn!("tile {name} isn't a {w}x{h} sRGB picture: a prop tile left grey");
                &grey
            }
        };
        let (chain, count) = crate::textures::mip_chain(base, (w as usize, h as usize), true);
        data.extend(chain);
        levels = count;
    }
    // (One more, grey and never drawn, if they come to a multiple of six:
    // WebGL, which the game's drawn with in a browser, is told nothing of
    // what a texture's for, and wgpu takes six layers or a multiple for
    // the faces of cubes.)
    let mut layers = tiles.layers.len() as u32;
    if layers.is_multiple_of(6) {
        data.extend(crate::textures::mip_chain(&grey, (w as usize, h as usize), true).0);
        layers += 1;
    }
    let size = Extent3d { width: w, height: h, depth_or_array_layers: layers };
    let mut array = Image::new_uninit(size, TextureDimension::D2, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    array.data = Some(data);
    array.texture_descriptor.mip_level_count = levels;
    array.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
    array.sampler = crate::textures::sampler();
    let id = tiles.array.id();
    if images.insert(id, array).is_ok() {
        tiles.made = true;
    }
}

/// The pictures a prop's parts wear: those drawn for wooden props, and a
/// stuff's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Crate,
    CrateLong,
    Planks,
    Grain,
    EndGrain,
    Slope,
    RampSide,
    Staves,
    Lid,
    Wheel,
    Own,
}

impl Tile {
    /// Drawn in colour (worn as it is), not in greys for the stuff to tint.
    pub fn coloured(self) -> bool {
        matches!(self, Tile::Crate | Tile::CrateLong)
    }

    /// Its layer of [`TileArray`], worn by `stuff` (a stuff's own: stone's
    /// cobbles, the rest's speckle; crate wood's and wood's own are the
    /// crate's side and the planks).
    pub fn layer(self, stuff: Stuff) -> u32 {
        match (self, stuff) {
            (Tile::Own, Stuff::Crate) => Tile::Crate as u32,
            (Tile::Own, Stuff::Wood) => Tile::Planks as u32,
            (Tile::Own, Stuff::Stone) => 10,
            (Tile::Own, _) => 11,
            (tile, _) => tile as u32,
        }
    }

    /// What a part wearing it is tinted when made of `stuff` (on top of
    /// the stuff's own tint): crate wood's tiles drawn in greys take crate
    /// wood's colour, as its crate's side is drawn in.
    fn tint(self, stuff: Stuff) -> [f32; 4] {
        if stuff == Stuff::Crate && !self.coloured() { Color::srgb(0.95, 0.7, 0.44).to_linear().to_f32_array() } else { [1.0; 4] }
    }
}

/// `shape` made of `stuff` as it's drawn: one mesh, its middle at the
/// origin (see [`surface`]).
pub fn mesh(shape: Shape, stuff: Stuff) -> Mesh {
    let parts = surface(shape, stuff);
    worn(parts.iter().map(|(t, tile)| (t, *tile)), stuff)
}

/// Parts of a prop made of `stuff`, each wearing its tile, as one mesh:
/// each corner naming its tile's layer and tinted for it.
pub fn worn<'a>(parts: impl IntoIterator<Item = (&'a Tris, Tile)>, stuff: Stuff) -> Mesh {
    let (mut positions, mut normals, mut uvs, mut layers, mut tints, mut indices) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (t, tile) in parts {
        let base = positions.len() as u32;
        positions.extend(t.positions.iter().map(|p| p.to_array()));
        normals.extend(t.normals.iter().map(|n| n.to_array()));
        uvs.extend(t.uvs.iter().map(|u| u.to_array()));
        layers.extend(std::iter::repeat_n([tile.layer(stuff) as f32, 0.0], t.positions.len()));
        tints.extend(std::iter::repeat_n(tile.tint(stuff), t.positions.len()));
        indices.extend(t.indices.iter().map(|k| k + base));
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, layers)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, tints)
        .with_inserted_indices(Indices::U32(indices))
}

/// How many metres one repeat of a tile covers: the boards, the grain, the
/// slope's treads, the staves; a stuff's own picture.
const PLANKS: f32 = 0.64;
const GRAIN: f32 = 0.5;
const SLOPE: f32 = 0.64;
const STAVES: f32 = 0.6;
const OWN: f32 = 1.0;
/// How far a slope's treads run across it at most before the next ones
/// (they're nailed at their ends).
const TREAD: f32 = 1.5;
/// A box this many times longer one way than the next is a plank; a crate's
/// side this much longer one way than the other is a long one; a cylinder
/// shorter than this share of its radius is a wheel; a box of crate wood
/// thinner than this share of its middle side is a board, not a crate.
const PLANK: f32 = 3.0;
const LONG: f32 = 1.6;
const WHEEL: f32 = 1.0;
const BOARD: f32 = 0.25;
/// How many sides round a round shape has, and how many rings (a ball's
/// and a capsule's ends).
const ROUND: usize = 28;
const RINGS: usize = 16;

/// Whether `stuff` wears the wooden tiles.
pub fn wooden(stuff: Stuff) -> bool {
    matches!(stuff, Stuff::Crate | Stuff::Wood)
}

/// A box's faces, in the order +x, -x, +y, -y, +z, -z: each one's way out,
/// and the ways right and down across it as seen from outside (the sides
/// upright, the top and bottom with x across).
const FACES: [(Vec3, Vec3, Vec3); 6] = [
    (Vec3::X, Vec3::NEG_Z, Vec3::NEG_Y),
    (Vec3::NEG_X, Vec3::Z, Vec3::NEG_Y),
    (Vec3::Y, Vec3::X, Vec3::Z),
    (Vec3::NEG_Y, Vec3::X, Vec3::NEG_Z),
    (Vec3::Z, Vec3::X, Vec3::NEG_Y),
    (Vec3::NEG_Z, Vec3::NEG_X, Vec3::NEG_Y),
];

/// How a crate's face `k` (of [`FACES`]) wears its tile: the way across
/// its boards (the tile's own across: they run up and down it), and how
/// far it goes each way; whether it's a long side.
fn crate_face(size: Vec3, k: usize) -> (Vec3, Vec3, bool) {
    let (_, right, down) = FACES[k];
    let (across, along) = ((right * size).length(), (down * size).length());
    // (A face longer up and down than across wears its tile turned.)
    if along > across * LONG { (down, right, true) } else { (right, down, across > along * LONG) }
}

/// The way across each of a crate's faces' boards (in the order of
/// [`FACES`]): where it splits in two, between boards.
pub fn crate_boards(size: Vec3) -> [Vec3; 6] {
    std::array::from_fn(|k| crate_face(size, k).0)
}

/// Is `size` a plank's (much longer one way than either other)? Which way
/// it's long.
fn plank(size: Vec3) -> Option<usize> {
    let long = size.max_position();
    let (a, b) = ((long + 1) % 3, (long + 2) % 3);
    (size[long] >= PLANK * size[a].max(size[b])).then_some(long)
}

/// The surface of `shape` made of `stuff`, its middle at the origin: in
/// parts, each with the tile it wears (those wearing the same together).
pub fn surface(shape: Shape, stuff: Stuff) -> Vec<(Tris, Tile)> {
    let wood = wooden(stuff);
    let mut parts: Vec<(Tris, Tile)> = Vec::new();
    let mut part = |tile: Tile| -> usize {
        match parts.iter().position(|(_, t)| *t == tile) {
            Some(k) => k,
            None => {
                parts.push((Tris::default(), tile));
                parts.len() - 1
            }
        }
    };
    let mut built: Vec<(usize, Tris)> = Vec::new();
    match shape {
        Shape::Box(size) => {
            let half = size * 0.5;
            // (Crate wood's a crate, however long, unless it's a board.)
            let mut sides = size.to_array();
            sides.sort_by(f32::total_cmp);
            let crated = stuff == Stuff::Crate && sides[0] >= BOARD * sides[1];
            let long = plank(size).filter(|_| !crated);
            for (k, &(out, right, down)) in FACES.iter().enumerate() {
                let middle = out * half;
                let (w, h) = ((right * size).length(), (down * size).length());
                let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| middle + right * (a * w * 0.5) + down * (b * h * 0.5));
                // Where each corner is in the tile.
                let (tile, uv): (Tile, Box<dyn Fn(Vec3) -> Vec2>) = match (wood, long) {
                    (true, Some(l)) if out.abs()[l] > 0.5 => {
                        // A plank's end: its rings, middling.
                        let m = w.max(h) * 1.4;
                        (Tile::EndGrain, Box::new(move |p: Vec3| Vec2::new(0.5 + p.dot(right) / m, 0.5 + p.dot(down) / m)))
                    }
                    (true, Some(l)) => {
                        // A plank's long side: the grain along it.
                        let along = Vec3::AXES[l];
                        let across = if right.abs()[l] > 0.5 { down } else { right };
                        (Tile::Grain, Box::new(move |p: Vec3| Vec2::new(p.dot(along) / GRAIN, p.dot(across) / GRAIN)))
                    }
                    (true, None) if crated => {
                        let (across, along, long) = crate_face(size, k);
                        let (wa, wd) = ((across * size).length(), (along * size).length());
                        let n = if long { (wa / wd).round().max(1.0) } else { 1.0 };
                        let tile = if long { Tile::CrateLong } else { Tile::Crate };
                        (tile, Box::new(move |p: Vec3| Vec2::new((0.5 + p.dot(across) / wa) * n, 0.5 + p.dot(along) / wd)))
                    }
                    (true, None) => {
                        // Boards along the face's longer side.
                        let (u, v) = if w >= h { (right, down) } else { (down, right) };
                        (Tile::Planks, Box::new(move |p: Vec3| Vec2::new(p.dot(u) / PLANKS, p.dot(v) / PLANKS)))
                    }
                    (false, _) => (Tile::Own, Box::new(move |p: Vec3| Vec2::new(p.dot(right) / OWN, p.dot(down) / OWN))),
                };
                let mut t = Tris::default();
                quad(&mut t, corners, out, &*uv);
                built.push((part(tile), t));
            }
        }
        Shape::Ball(r) => {
            let (around, down) = if wood { (GRAIN, GRAIN) } else { (OWN, OWN) };
            let n = ((TAU * r / around).round().max(1.0), (PI * r / down).round().max(1.0));
            let t = sphere(r, Vec3::ZERO, (0.0, PI), |a, b, _| Vec2::new(a / TAU * n.0, b / PI * n.1));
            built.push((part(if wood { Tile::Grain } else { Tile::Own }), t));
        }
        Shape::Capsule(r, len) => {
            let (side, end) = if wood { (Tile::Grain, Tile::EndGrain) } else { (Tile::Own, Tile::Own) };
            let tile_m = if wood { GRAIN } else { OWN };
            let n = (TAU * r / tile_m).round().max(1.0);
            // The body: the grain along it (a log), or the picture round it.
            let body = tube(r, r, len, |a, y| if wood { Vec2::new(y / GRAIN, a / TAU * n) } else { Vec2::new(a / TAU * n, -y / OWN) });
            built.push((part(side), body));
            // The ends: rings, seen end on.
            let ring = |p: Vec3| if wood { Vec2::new(0.5 + p.x / (2.4 * r), 0.5 + p.z / (2.4 * r)) } else { Vec2::new(p.x / OWN, p.z / OWN) };
            for (from, to, y) in [(0.0, PI * 0.5, len * 0.5), (PI * 0.5, PI, -len * 0.5)] {
                let cap = sphere(r, Vec3::Y * y, (from, to), |_, _, p| ring(p));
                built.push((part(end), cap));
            }
        }
        Shape::Cylinder(r, h) => {
            let wheel = wood && h < r * WHEEL;
            let disc_uv = |p: Vec3| if wood { Vec2::new(0.5 + p.x / (2.0 * r), 0.5 + p.z / (2.0 * r)) } else { Vec2::new(p.x / OWN, p.z / OWN) };
            let (side, face) = match (wood, wheel) {
                (true, true) => (Tile::Grain, Tile::Wheel),
                (true, false) => (Tile::Staves, Tile::Lid),
                _ => (Tile::Own, Tile::Own),
            };
            let around = match side {
                Tile::Grain => GRAIN,
                Tile::Staves => STAVES,
                _ => OWN,
            };
            let n = (TAU * r / around).round().max(if side == Tile::Staves { 3.0 } else { 1.0 });
            let body = tube(r, r, h, |a, y| match side {
                // (The staves up and down it, a hoop near each end.)
                Tile::Staves => Vec2::new(a / TAU * n, 0.5 - y / h),
                // (A wheel's rim: the grain round it.)
                _ => Vec2::new(a / TAU * n, -y / around),
            });
            built.push((part(side), body));
            for (y, up) in [(h * 0.5, Vec3::Y), (-h * 0.5, Vec3::NEG_Y)] {
                built.push((part(face), disc(r, y, up, disc_uv)));
            }
        }
        Shape::Cone(r, h) => {
            let (side, base) = if wood { (Tile::Grain, Tile::EndGrain) } else { (Tile::Own, Tile::Own) };
            let tile_m = if wood { GRAIN } else { OWN };
            let n = (TAU * r / tile_m).round().max(1.0);
            let slant = (r * r + h * h).sqrt();
            // (Its grain from the base up to the tip.)
            let body = tube(r, 0.0, h, |a, y| {
                let s = (y + h * 0.5) / h * slant;
                if wood { Vec2::new(s / GRAIN, a / TAU * n) } else { Vec2::new(a / TAU * n, -s / OWN) }
            });
            built.push((part(side), body));
            let ring = |p: Vec3| if wood { Vec2::new(0.5 + p.x / (2.4 * r), 0.5 + p.z / (2.4 * r)) } else { Vec2::new(p.x / OWN, p.z / OWN) };
            built.push((part(base), disc(r, -h * 0.5, Vec3::NEG_Y, ring)));
        }
        Shape::Wedge(size) => {
            let half = size * 0.5;
            let p = wedge_points(half);
            let flat = |u: Vec3, v: Vec3, m: f32| move |q: Vec3| Vec2::new(q.dot(u) / m, q.dot(v) / m);
            // The bottom and the tall end: boarded (along their longer
            // side); the slope: treads across it; the sides: framed
            // triangles.
            let (board, tread, side) = if wood { (Tile::Planks, Tile::Slope, Tile::RampSide) } else { (Tile::Own, Tile::Own, Tile::Own) };
            let (m_board, m_tread) = if wood { (PLANKS, SLOPE) } else { (OWN, OWN) };
            let mut bottom = Tris::default();
            let (bu, bv) = if size.x >= size.z { (Vec3::X, Vec3::Z) } else { (Vec3::Z, Vec3::X) };
            quad(&mut bottom, [p[0], p[2], p[3], p[1]], Vec3::NEG_Y, &flat(bu, bv, m_board));
            built.push((part(board), bottom));
            let mut back = Tris::default();
            let (eu, ev) = if size.x >= size.y { (Vec3::NEG_X, Vec3::NEG_Y) } else { (Vec3::NEG_Y, Vec3::NEG_X) };
            quad(&mut back, [p[2], p[4], p[5], p[3]], Vec3::NEG_Z, &flat(eu, ev, m_board));
            built.push((part(board), back));
            let mut slope = Tris::default();
            let up = (p[4] - p[0]).normalize_or(Vec3::Y);
            let normal = Vec3::X.cross(up).normalize_or(Vec3::Y);
            let normal = if normal.y < 0.0 { -normal } else { normal };
            let top = p[4];
            // (Its treads right across it, or as many lengths of them as fit.)
            let across = if wood { (size.x / TREAD).round().max(1.0) / size.x } else { 1.0 / OWN };
            quad(&mut slope, [p[0], p[1], p[5], p[4]], normal, &move |q: Vec3| Vec2::new((q.x + half.x) * across, (top - q).dot(up) / m_tread));
            built.push((part(tread), slope));
            for (tri, out) in [([p[0], p[4], p[2]], Vec3::NEG_X), ([p[1], p[3], p[5]], Vec3::X)] {
                let mut t = Tris::default();
                // (The tall end at the tile's right, the low end at its
                // bottom left: one triangle of the tile.)
                let uv = |q: Vec3| match wood {
                    true => Vec2::new((half.z - q.z) / size.z, (half.y - q.y) / size.y),
                    false => Vec2::new(q.z / OWN, -q.y / OWN),
                };
                t.tri(tri, tri.map(uv), out);
                built.push((part(side), t));
            }
        }
    }
    for (k, t) in built {
        append(&mut parts[k].0, t);
    }
    parts
}

/// `b`'s triangles added to `a`'s.
fn append(a: &mut Tris, b: Tris) {
    let base = a.positions.len() as u32;
    a.positions.extend(b.positions);
    a.normals.extend(b.normals);
    a.uvs.extend(b.uvs);
    a.indices.extend(b.indices.into_iter().map(|i| i + base));
}

/// A flat four-cornered face facing `out`, its corners where `uv` puts them
/// in the tile.
fn quad(t: &mut Tris, c: [Vec3; 4], out: Vec3, uv: &dyn Fn(Vec3) -> Vec2) {
    let uvs = c.map(uv);
    t.tri([c[0], c[1], c[2]], [uvs[0], uvs[1], uvs[2]], out);
    t.tri([c[0], c[2], c[3]], [uvs[0], uvs[2], uvs[3]], out);
}

/// Part of a ball `r` round about `centre`: from `rings.0` to `rings.1`
/// down from its top (radians), smooth; each corner where `uv` puts it (by
/// how far round, how far down, and where it is).
fn sphere(r: f32, centre: Vec3, rings: (f32, f32), uv: impl Fn(f32, f32, Vec3) -> Vec2) -> Tris {
    let mut t = Tris::default();
    let n_rings = ((RINGS as f32 * (rings.1 - rings.0) / PI).round() as usize).max(2);
    for i in 0..=n_rings {
        let b = rings.0 + (rings.1 - rings.0) * i as f32 / n_rings as f32;
        for j in 0..=ROUND {
            let a = TAU * j as f32 / ROUND as f32;
            let dir = Vec3::new(b.sin() * a.cos(), b.cos(), b.sin() * a.sin());
            let p = centre + dir * r;
            t.positions.push(p);
            t.normals.push(dir);
            t.uvs.push(uv(a, b, p - centre));
        }
    }
    let row = ROUND as u32 + 1;
    for i in 0..n_rings as u32 {
        for j in 0..ROUND as u32 {
            let (a, b, c, d) = (i * row + j, i * row + j + 1, (i + 1) * row + j + 1, (i + 1) * row + j);
            // (Wound to face out: down then round.)
            t.indices.extend([a, b, c, a, c, d]);
        }
    }
    fix_winding(&mut t, centre);
    t
}

/// The side of a tube (or a cone) `h` long up y, `r0` round at the bottom
/// and `r1` at the top, smooth: each corner where `uv` puts it (by how far
/// round and how far up from the middle).
fn tube(r0: f32, r1: f32, h: f32, uv: impl Fn(f32, f32) -> Vec2) -> Tris {
    let mut t = Tris::default();
    // (Facing out from the slant: for a cone, tipped up.)
    let rise = (r0 - r1) / h;
    for (y, r) in [(-h * 0.5, r0), (h * 0.5, r1)] {
        for j in 0..=ROUND {
            let a = TAU * j as f32 / ROUND as f32;
            let (c, s) = (a.cos(), a.sin());
            t.positions.push(Vec3::new(r * c, y, r * s));
            t.normals.push(Vec3::new(c, rise, s).normalize());
            t.uvs.push(uv(a, y));
        }
    }
    let row = ROUND as u32 + 1;
    for j in 0..ROUND as u32 {
        let (a, b, c, d) = (j, j + 1, row + j + 1, row + j);
        t.indices.extend([a, c, b, a, d, c]);
    }
    fix_winding(&mut t, Vec3::ZERO);
    t
}

/// A flat round end `r` across at height `y`, facing `up`, each corner where
/// `uv` puts it.
fn disc(r: f32, y: f32, up: Vec3, uv: impl Fn(Vec3) -> Vec2) -> Tris {
    let mut t = Tris::default();
    let middle = Vec3::Y * y;
    for j in 0..ROUND {
        let (a0, a1) = (TAU * j as f32 / ROUND as f32, TAU * (j + 1) as f32 / ROUND as f32);
        let p0 = Vec3::new(r * a0.cos(), y, r * a0.sin());
        let p1 = Vec3::new(r * a1.cos(), y, r * a1.sin());
        t.tri([middle, p0, p1], [uv(middle), uv(p0), uv(p1)], up);
    }
    t
}

/// Each triangle wound to face away from `inside` (the round shapes'
/// triangles are listed one way round, whatever their faces' way).
fn fix_winding(t: &mut Tris, inside: Vec3) {
    for tri in t.indices.chunks_mut(3) {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|k| t.positions[k as usize]);
        let n = (b - a).cross(c - a);
        if n.dot((a + b + c) / 3.0 - inside) < 0.0 {
            tri.swap(1, 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shards::Shard;
    use bevy::mesh::VertexAttributeValues;

    fn shapes() -> Vec<Shape> {
        vec![
            Shape::Box(Vec3::ONE),
            Shape::Box(Vec3::new(1.0, 0.8, 2.0)),
            Shape::Box(Vec3::new(0.3, 0.06, 2.0)),
            Shape::Ball(0.5),
            Shape::Capsule(0.3, 0.8),
            Shape::Cylinder(0.4, 1.2),
            Shape::Cylinder(0.5, 0.22),
            Shape::Cone(0.4, 1.0),
            Shape::Wedge(Vec3::new(1.0, 0.6, 2.0)),
        ]
    }

    #[test]
    fn every_shape_is_closed_and_faces_out() {
        for stuff in [Stuff::Crate, Stuff::Wood, Stuff::Stone] {
            for shape in shapes() {
                let parts: Vec<Tris> = surface(shape, stuff).into_iter().map(|(t, _)| t).collect();
                let held = Shard::whole(&parts).volume();
                assert!((held - shape.volume()).abs() < shape.volume() * 0.03, "{shape:?} in {stuff:?} holds {held}, not {}", shape.volume());
                // Each triangle facing out (from the middle), its corners'
                // facing with it.
                for t in &parts {
                    for tri in t.indices.chunks(3) {
                        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|k| t.positions[k as usize]);
                        let n = (b - a).cross(c - a);
                        if n.length() < 1e-9 {
                            continue;
                        }
                        let m = (a + b + c) / 3.0;
                        assert!(n.dot(m) > -1e-6 || matches!(shape, Shape::Wedge(_)), "{shape:?}: a triangle faces in");
                        assert!(tri.iter().all(|k| t.normals[*k as usize].dot(n) > 0.0), "{shape:?}: a corner faces the other way");
                    }
                }
            }
        }
    }

    #[test]
    fn a_tile_that_wont_load_is_grey_and_the_rest_are_made() {
        // One tile there's no file for: said so, and grey; the array made
        // all the same, the others as they are.
        use bevy::image::{CompressedImageFormats, ImageLoader};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Image>()
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE))
            .add_systems(Update, make_array);
        let tiles = {
            let world = app.world();
            TileArray::load_named(world.resource::<AssetServer>(), world.resource::<Assets<Image>>(), &["crate", "no_such_tile", "grain"])
        };
        let array = tiles.array.clone();
        app.insert_resource(tiles);
        let start = bevy::platform::time::Instant::now();
        while !app.world().resource::<TileArray>().made {
            assert!(start.elapsed().as_secs() < 10, "the array was never made");
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let images = app.world().resource::<Assets<Image>>();
        let image = images.get(&array).unwrap();
        assert_eq!(image.texture_descriptor.size.depth_or_array_layers, 3);
        let data = image.data.as_ref().unwrap();
        // (Each layer its mipmaps: 32 by 32 down to 1.)
        let layer: usize = (0..6).map(|k| (32usize >> k).pow(2) * 4).sum();
        assert!(data[layer..layer + 32 * 32 * 4].iter().all(|b| *b == 160), "the missing one isn't grey");
        assert!(data[..32 * 32 * 4].iter().any(|b| *b != 160) && data[2 * layer..2 * layer + 32 * 32 * 4].iter().any(|b| *b != 160));
    }

    #[test]
    fn each_tile_is_its_layer_of_the_array() {
        let named = [
            (Tile::Crate, "crate"),
            (Tile::CrateLong, "crate_long"),
            (Tile::Planks, "planks"),
            (Tile::Grain, "grain"),
            (Tile::EndGrain, "endgrain"),
            (Tile::Slope, "slope"),
            (Tile::RampSide, "ramp_side"),
            (Tile::Staves, "staves"),
            (Tile::Lid, "lid"),
            (Tile::Wheel, "wheel"),
        ];
        for (tile, name) in named {
            assert_eq!(LAYERS[tile.layer(Stuff::Wood) as usize], name);
        }
        let own = |stuff| LAYERS[Tile::Own.layer(stuff) as usize];
        assert_eq!((own(Stuff::Crate), own(Stuff::Wood), own(Stuff::Stone), own(Stuff::Steel), own(Stuff::Foam)), ("crate", "planks", "cobblestone", "noise", "noise"));
        // One mesh, each corner naming its layer and tinted: crate wood's
        // grey tiles take its colour, its crate sides don't.
        let m = mesh(Shape::Box(Vec3::new(0.3, 0.06, 2.0)), Stuff::Crate);
        let (Some(VertexAttributeValues::Float32x2(layers)), Some(VertexAttributeValues::Float32x4(tints))) = (m.attribute(Mesh::ATTRIBUTE_UV_1), m.attribute(Mesh::ATTRIBUTE_COLOR)) else { panic!("no layers") };
        assert!(layers.iter().all(|l| [Tile::Grain as u32 as f32, Tile::EndGrain as u32 as f32].contains(&l[0])));
        assert!(tints.iter().all(|t| t[2] < 0.5 * t[0]));
        let m = mesh(Shape::Box(Vec3::ONE), Stuff::Crate);
        let Some(VertexAttributeValues::Float32x4(tints)) = m.attribute(Mesh::ATTRIBUTE_COLOR) else { panic!("no tints") };
        assert!(tints.iter().all(|t| *t == [1.0; 4]));
    }

    #[test]
    fn each_shape_wears_the_tiles_drawn_for_it() {
        let tiles = |shape, stuff| -> Vec<Tile> { surface(shape, stuff).into_iter().map(|(_, t)| t).collect() };
        assert_eq!(tiles(Shape::Box(Vec3::ONE), Stuff::Crate), [Tile::Crate]);
        assert_eq!(tiles(Shape::Box(Vec3::new(1.0, 1.0, 2.0)), Stuff::Crate), [Tile::CrateLong, Tile::Crate]);
        assert_eq!(tiles(Shape::Box(Vec3::new(0.3, 0.06, 2.0)), Stuff::Wood), [Tile::Grain, Tile::EndGrain]);
        assert_eq!(tiles(Shape::Box(Vec3::ONE), Stuff::Wood), [Tile::Planks]);
        assert_eq!(tiles(Shape::Wedge(Vec3::ONE), Stuff::Wood), [Tile::Planks, Tile::Slope, Tile::RampSide]);
        assert_eq!(tiles(Shape::Cylinder(0.4, 1.0), Stuff::Wood), [Tile::Staves, Tile::Lid]);
        assert_eq!(tiles(Shape::Cylinder(0.5, 0.2), Stuff::Wood), [Tile::Grain, Tile::Wheel]);
        assert_eq!(tiles(Shape::Cone(0.4, 1.0), Stuff::Wood), [Tile::Grain, Tile::EndGrain]);
        assert_eq!(tiles(Shape::Capsule(0.3, 1.0), Stuff::Wood), [Tile::Grain, Tile::EndGrain]);
        assert_eq!(tiles(Shape::Ball(0.5), Stuff::Wood), [Tile::Grain]);
        for shape in shapes() {
            assert_eq!(tiles(shape, Stuff::Steel), [Tile::Own], "{shape:?}");
        }
    }

    #[test]
    fn tiles_repeat_with_size_rather_than_stretch() {
        // How far the picture goes across a face for each metre of it: the
        // same on a big wooden box as on a small one, and on a long plank.
        let spread = |shape: Shape, stuff: Stuff| {
            let (t, _) = surface(shape, stuff).into_iter().next().unwrap();
            let (lo, hi) = t.positions.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            let (ulo, uhi) = t.uvs.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            (uhi - ulo).max_element() / (hi - lo).max_element()
        };
        let small = spread(Shape::Box(Vec3::splat(0.5)), Stuff::Wood);
        let big = spread(Shape::Box(Vec3::splat(2.0)), Stuff::Wood);
        assert!((small - big).abs() < 0.05 && (small - 1.0 / PLANKS).abs() < 0.05, "{small} {big}");
        let long = spread(Shape::Box(Vec3::new(0.3, 0.06, 4.0)), Stuff::Wood);
        assert!((long - 1.0 / GRAIN).abs() < 0.05, "{long}");
        let stone = spread(Shape::Ball(2.0), Stuff::Stone);
        assert!(stone > 0.5, "{stone}");
        // A crate's long side: its boards repeat along it, a whole number
        // of times.
        let (t, tile) = surface(Shape::Box(Vec3::new(1.0, 1.0, 3.0)), Stuff::Crate).into_iter().next().unwrap();
        assert_eq!(tile, Tile::CrateLong);
        let most = t.uvs.iter().map(|u| u.x).fold(0.0, f32::max);
        assert!((most - 3.0).abs() < 1e-4, "{most}");
    }
}
