//! The sky over open worlds: the sun crossing it with the time of day,
//! lighting the world as it goes (warm and low at either end of the day),
//! the sky going from blue through the colours of sunset to night, with
//! the moon and the stars out; and the time of day going round by itself,
//! if the settings say so (how long a day takes, too). Enclosed mazes stay
//! dark under their ceilings whatever the time, as caves do: dimly lit all
//! the same, unless the settings have them pitch dark (then there's the
//! lamp carried, the flashlight, and whatever shines there).
//!
//! The sun and the moon are discs far off in the sky (the sun with a glow
//! round it), and the stars a dome of points, all following the camera so
//! they're never any nearer; the fog doesn't touch them.
//!
//! What the sky's like is the settings' ([`SkySettings`], with a few made
//! up ready: [`SkyPreset`]): how high the sun gets and where it rises, how
//! bright it, the moon and the light all round are, how big the sun and
//! the moon look and how many stars there are, the sky's colours by day,
//! at sunset and by night, how much deeper it is overhead than at the
//! horizon (a dome behind everything, coloured from the one to the
//! other), and clouds: a deck of them drifting over, covering as much of
//! the sky as asked, dimming the sun and greying the sky as they close in.

use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::combat::WeaponSet;
use crate::maze::Rng;
use crate::{CurrentWorld, GameState, MainCamera, PlayerSettings, Sun, Underwater};

/// How far off the sun, the moon and the stars are drawn (m), and how wide
/// the sun and the moon look (their radius, in radians: bigger than real).
const DISTANCE: f32 = 2500.0;
const SUN_SIZE: f32 = 0.03;
const MOON_SIZE: f32 = 0.022;
/// How far from straight overhead the sun passes at noon, as it usually
/// does (rad).
const TILT: f32 = 0.6;
/// The sun at its brightest, and the moon (lux); the light all round, by
/// day and by night.
const SUN_LUX: f32 = 9000.0;
const MOON_LUX: f32 = 450.0;
const DAY_AMBIENT: f32 = 600.0;
const NIGHT_AMBIENT: f32 = 110.0;
/// What lights the worlds with no sun (mazes with ceilings, caves): a
/// light with no shadow (lux) and the light all round; none of either,
/// with the settings' pitch dark.
const ENCLOSED: (f32, f32) = (2500.0, 250.0);
/// How many times brighter than white the sun's disc is drawn, so it comes
/// out white after tone mapping (and stays brighter than its glow at dusk).
const SUN_DISC: f32 = 2000.0;
/// The clouds: their picture's size (texels, square: it repeats), how far
/// across the sky one of it reaches (m), how far out from over the camera
/// the deck of them goes (m), and which way they drift.
const CLOUD_TEXELS: usize = 256;
const CLOUD_SPAN: f32 = 1400.0;
const CLOUD_REACH: f32 = 5000.0;
const WIND: Vec2 = Vec2::new(0.94, 0.34);
/// Under clouds covering this much of the sky and more, the sun dims and
/// the sky greys (all the way, covered over).
const CLOSING_IN: f32 = 0.45;

/// The sky's colours as they usually are: by day, by night, at sunset.
const DAY: [f32; 3] = [0.58, 0.72, 0.9];
const NIGHT: [f32; 3] = [0.015, 0.02, 0.05];
const DUSK: [f32; 3] = [0.93, 0.52, 0.32];
/// The light's colours as they usually are: the sun's, the moon's, and
/// the light all round by night (by day it's white).
const SUN_COLOR: [f32; 3] = [1.0, 0.98, 0.95];
const MOON_COLOR: [f32; 3] = [0.7, 0.78, 1.0];
const SKYLIGHT_NIGHT: [f32; 3] = [0.62, 0.7, 1.0];

/// What the sky's like (over open worlds).
#[derive(Clone, Debug, PartialEq)]
pub struct SkySettings {
    /// How high the sun is at noon (degrees above the horizon), and how
    /// far round from the east it rises (degrees, towards where it is at
    /// noon).
    pub noon: f32,
    pub sunrise: f32,
    /// How bright the sun, the moon and the light all round are (times as
    /// bright as usual).
    pub sunlight: f32,
    pub moonlight: f32,
    pub skylight: f32,
    /// The colour of the sun's light (high up: low down it reddens) and
    /// of the moon's; and of the light all round, by day and by night
    /// (sRGB).
    pub sun_color: [f32; 3],
    pub moon_color: [f32; 3],
    pub skylight_day: [f32; 3],
    pub skylight_night: [f32; 3],
    /// How big the sun and the moon look (times as big as usual), and how
    /// many stars there are.
    pub sun_size: f32,
    pub moon_size: f32,
    pub stars: u32,
    /// What shape the stars are, and how big (times as big as usual).
    pub star_shape: StarShape,
    pub star_size: f32,
    /// Its colours by day, at sunrise and sunset, and by night (sRGB).
    pub day: [f32; 3],
    pub dusk: [f32; 3],
    pub night: [f32; 3],
    /// How much deeper its colour is overhead than at the horizon: 0 (all
    /// one colour) to 1.
    pub depth: f32,
    /// Clouds: how much of the sky they cover (0: none; 1: all of it), how
    /// fast they drift (m/s) and how high over the world's highest ground
    /// they are (m).
    pub clouds: f32,
    pub wind: f32,
    pub cloud_height: f32,
    /// The clouds' colour by day (sRGB): greyer as they close in, lit
    /// from under at sunset and dark by night, whatever it is.
    pub cloud_color: [f32; 3],
}

/// What shape the stars are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StarShape {
    #[default]
    Round,
    Square,
    Diamond,
    /// A star of four points, and of five.
    Four,
    Five,
}

impl StarShape {
    pub const ALL: [StarShape; 5] = [StarShape::Round, StarShape::Square, StarShape::Diamond, StarShape::Four, StarShape::Five];

    pub fn name(self) -> &'static str {
        match self {
            StarShape::Round => "Round",
            StarShape::Square => "Square",
            StarShape::Diamond => "Diamond",
            StarShape::Four => "Four points",
            StarShape::Five => "Five points",
        }
    }

    /// Its outline, round its middle: how far out each corner is (for a
    /// square reaching 1 each way; each shape covers about as much as
    /// that square, the pointed ones less), the first straight up, the
    /// rest evenly round from it.
    fn outline(self) -> &'static [f32] {
        match self {
            StarShape::Round => &[1.13; 10],
            StarShape::Square => &[std::f32::consts::SQRT_2; 4],
            StarShape::Diamond => &[1.5, 1.2, 1.5, 1.2],
            StarShape::Four => &[2.1, 0.55, 2.1, 0.55, 2.1, 0.55, 2.1, 0.55],
            StarShape::Five => &[1.9, 0.75, 1.9, 0.75, 1.9, 0.75, 1.9, 0.75, 1.9, 0.75],
        }
    }
}

impl Default for SkySettings {
    fn default() -> Self {
        Self {
            noon: 90.0 - TILT.to_degrees(),
            sunrise: 0.0,
            sunlight: 1.0,
            moonlight: 1.0,
            skylight: 1.0,
            sun_color: SUN_COLOR,
            moon_color: MOON_COLOR,
            skylight_day: [1.0, 1.0, 1.0],
            skylight_night: SKYLIGHT_NIGHT,
            sun_size: 1.0,
            moon_size: 1.0,
            stars: 500,
            star_shape: StarShape::Round,
            star_size: 1.0,
            day: DAY,
            dusk: DUSK,
            night: NIGHT,
            depth: 0.0,
            clouds: 0.0,
            wind: 6.0,
            cloud_height: 700.0,
            cloud_color: [1.0, 1.0, 1.0],
        }
    }
}

/// Skies made up ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkyPreset {
    Usual,
    Fair,
    Overcast,
    Tropics,
    RedPlanet,
    Airless,
    Alien,
}

impl SkyPreset {
    pub const ALL: [SkyPreset; 7] = [SkyPreset::Usual, SkyPreset::Fair, SkyPreset::Overcast, SkyPreset::Tropics, SkyPreset::RedPlanet, SkyPreset::Airless, SkyPreset::Alien];

    pub fn name(self) -> &'static str {
        match self {
            SkyPreset::Usual => "As usual",
            SkyPreset::Fair => "Fair",
            SkyPreset::Overcast => "Overcast",
            SkyPreset::Tropics => "Tropics",
            SkyPreset::RedPlanet => "Red planet",
            SkyPreset::Airless => "Airless",
            SkyPreset::Alien => "Alien",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            SkyPreset::Usual => "A clear sky, all one blue: as it always was",
            SkyPreset::Fair => "Deep blue overhead, white clouds drifting over",
            SkyPreset::Overcast => "Grey from end to end, the sun dim behind it",
            SkyPreset::Tropics => "The sun straight overhead at noon, and strong; a few high clouds; bright nights",
            SkyPreset::RedPlanet => "A dusty butterscotch sky, a small sun, blue sunsets",
            SkyPreset::Airless => "A black sky by day, the stars out, a harsh sun and deep shade",
            SkyPreset::Alien => "A green sky, a great moon, violet nights thick with stars",
        }
    }

    /// The sky's settings as it has them.
    pub fn settings(self) -> SkySettings {
        let usual = SkySettings::default();
        match self {
            SkyPreset::Usual => usual,
            SkyPreset::Fair => SkySettings { depth: 0.65, clouds: 0.35, ..usual },
            SkyPreset::Overcast => SkySettings { depth: 0.15, clouds: 0.95, wind: 10.0, cloud_height: 450.0, ..usual },
            SkyPreset::Tropics => SkySettings { noon: 88.0, sunlight: 1.25, moonlight: 2.5, depth: 0.8, clouds: 0.22, wind: 3.0, cloud_height: 1100.0, stars: 1500, ..usual },
            SkyPreset::RedPlanet => SkySettings {
                noon: 50.0,
                sunlight: 0.8,
                skylight: 0.85,
                sun_size: 0.6,
                moon_size: 0.4,
                stars: 1200,
                day: [0.8, 0.62, 0.44],
                dusk: [0.36, 0.5, 0.78],
                night: [0.03, 0.022, 0.02],
                depth: 0.35,
                ..usual
            },
            SkyPreset::Airless => SkySettings { sunlight: 1.4, skylight: 0.2, stars: 4000, day: [0.0, 0.0, 0.004], dusk: [0.0, 0.0, 0.004], night: [0.0, 0.0, 0.004], ..usual },
            SkyPreset::Alien => SkySettings {
                noon: 38.0,
                moonlight: 3.0,
                moon_size: 3.5,
                stars: 3000,
                day: [0.42, 0.74, 0.6],
                dusk: [0.85, 0.3, 0.72],
                night: [0.06, 0.01, 0.1],
                depth: 0.55,
                clouds: 0.15,
                cloud_height: 1500.0,
                ..usual
            },
        }
    }
}

/// The sky turned red ([`Sky::alarm`]).
const ALARM: [f32; 3] = [0.62, 0.03, 0.02];

pub fn alarm() -> Color {
    Color::srgb(ALARM[0], ALARM[1], ALARM[2])
}
/// The colour the sun's light and the light all round turn with it, and
/// how much of each is lost.
const ALARM_LIGHT: [f32; 3] = [0.55, 0.12, 0.1];
const ALARM_DIM: f32 = 0.55;

/// The sky's colour now (the fog's too): see [`crate::update_fog`].
#[derive(Resource)]
pub struct Sky {
    pub color: Color,
    /// How far it's turned red (0 to 1: [`crate::minigames`], at someone
    /// out of bounds).
    pub alarm: f32,
}

impl Default for Sky {
    fn default() -> Self {
        Sky { color: Color::srgb(DAY[0], DAY[1], DAY[2]), alarm: 0.0 }
    }
}

/// Something in the sky, drawn far off round the camera.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Body {
    Sun,
    Glow,
    Moon,
    Stars,
    /// The sky itself, where it's deeper overhead: behind all the rest.
    Dome,
    Clouds,
}

/// The materials whose colours change with the time of day; and what's
/// made afresh as the settings change (the stars' mesh, the dome's
/// colours, the clouds' picture), with what each was last made for.
#[derive(Resource)]
struct SkyLooks {
    sun: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
    stars: Handle<StandardMaterial>,
    clouds: Handle<StandardMaterial>,
    star_mesh: Handle<Mesh>,
    stars_made: (u32, StarShape, f32),
    dome: Handle<Mesh>,
    dome_made: Option<[LinearRgba; 2]>,
    cloud_image: Handle<Image>,
    cloud_shapes: Clouds,
    cover_made: f32,
}

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sky>().add_systems(Startup, setup).add_systems(Update, show.after(WeaponSet));
    }
}

/// Where the sun is at `hour` (0 to 24): a unit vector towards it. As it
/// usually is, it rises in the east (+x) at 6, is highest (towards +z) at
/// 12, and sets in the west at 18, below the horizon the rest of the time;
/// the settings have how high it is at noon, and how far round it rises.
pub fn sun_way(hour: f32, s: &SkySettings) -> Vec3 {
    let a = (hour - 6.0) / 24.0 * TAU;
    let tilt = (90.0 - s.noon.clamp(1.0, 90.0)).to_radians();
    let (x, z) = (a.cos(), a.sin() * tilt.sin());
    let (turn_sin, turn_cos) = s.sunrise.to_radians().sin_cos();
    Vec3::new(x * turn_cos - z * turn_sin, a.sin() * tilt.cos(), x * turn_sin + z * turn_cos)
}

/// How much it's day (0 at night, 1 in daylight) with the sun this high
/// (the sine of how far up it is).
fn daylight(up: f32) -> f32 {
    smoothstep(-0.12, 0.2, up)
}

/// How near the sun is to the horizon (1 on it, 0 well away from it).
fn twilight(up: f32) -> f32 {
    (1.0 - up.abs() / 0.25).clamp(0.0, 1.0)
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far the clouds have closed in: 0 with the sky mostly clear, 1
/// covered over.
fn closed_in(s: &SkySettings) -> f32 {
    smoothstep(CLOSING_IN, 1.0, s.clouds)
}

/// The sky's colour (at the horizon) with the sun this high: its own by
/// day, at sunset and by night; greyer as the clouds close in.
pub fn sky_color(up: f32, s: &SkySettings) -> Color {
    let day = daylight(up);
    let [by_day, at_dusk, by_night] = [s.day, s.dusk, s.night].map(|c| Color::srgb(c[0], c[1], c[2]));
    let clear = by_night.mix(&by_day, day).mix(&at_dusk, twilight(up) * (0.35 + 0.45 * day));
    let closed = closed_in(s);
    if closed <= 0.0 {
        return clear;
    }
    let lit = clear.to_linear();
    let grey = (lit.red + lit.green + lit.blue) / 3.0 * 0.85;
    clear.mix(&Color::linear_rgb(grey, grey, grey * 1.06), 0.8 * closed)
}

/// The sky's colour straight overhead, where it's `sky` at the horizon:
/// deeper (darker, and bluer) by as much as the settings say.
fn overhead(sky: LinearRgba, depth: f32) -> LinearRgba {
    let deep = LinearRgba::rgb(sky.red * 0.32, sky.green * 0.46, sky.blue * 0.8);
    sky.mix(&deep, depth.clamp(0.0, 1.0))
}

/// The light with the sun towards `way`: which way the sun's or the moon's
/// comes from, how strong (lux) and its colour; and the light all round,
/// how strong and its colour.
fn light(way: Vec3, s: &SkySettings) -> (Vec3, f32, Color, f32, Color) {
    let up = way.y;
    let day = daylight(up);
    let closed = closed_in(s);
    let (from, lux, color) = if up >= 0.0 {
        let low = 1.0 - smoothstep(0.0, 0.35, up);
        (way, SUN_LUX * smoothstep(-0.02, 0.3, up) * s.sunlight, rgb(s.sun_color).mix(&Color::srgb(1.0, 0.62, 0.38), low * (1.0 - 0.7 * closed)))
    } else {
        (-way, MOON_LUX * smoothstep(0.0, 0.25, -up) * s.moonlight, rgb(s.moon_color))
    };
    // (Through thick cloud, a quarter of it comes straight; by day, more
    // of it comes from all round.)
    let about = (NIGHT_AMBIENT + (DAY_AMBIENT - NIGHT_AMBIENT) * day) * s.skylight * (1.0 + 0.6 * closed * day);
    (from, (lux * (1.0 - 0.75 * closed)).max(1.0), color, about, rgb(s.skylight_night).mix(&rgb(s.skylight_day), day))
}

fn rgb(c: [f32; 3]) -> Color {
    Color::srgb(c[0], c[1], c[2])
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let far = |color: Color, texture: Option<Handle<Image>>, alpha_mode: AlphaMode| StandardMaterial {
        base_color: color,
        base_color_texture: texture,
        unlit: true,
        fog_enabled: false,
        alpha_mode,
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    let glow = images.add(glow_image());
    let cloud_shapes = Clouds::new();
    let cloud_image = images.add(cloud_shapes.image(0.0));
    let usual = SkySettings::default();
    let stars = (usual.stars, usual.star_shape, usual.star_size);
    let looks = SkyLooks {
        sun: materials.add(far(Color::srgb(1.0, 0.96, 0.86), None, AlphaMode::Opaque)),
        glow: materials.add(far(Color::srgba(1.0, 0.85, 0.6, 0.5), Some(glow), AlphaMode::Add)),
        stars: materials.add(far(Color::srgba(1.0, 1.0, 1.0, 0.0), None, AlphaMode::Blend)),
        clouds: materials.add(far(Color::WHITE, Some(cloud_image.clone()), AlphaMode::Blend)),
        star_mesh: meshes.add(star_mesh(stars.0, stars.1, stars.2)),
        stars_made: stars,
        dome: meshes.add(dome_mesh()),
        dome_made: None,
        cloud_image,
        cloud_shapes,
        cover_made: 0.0,
    };
    let disc = meshes.add(Circle::new(1.0).mesh().resolution(32));
    let hidden = Visibility::Hidden;
    commands.spawn((Body::Sun, Mesh3d(disc.clone()), MeshMaterial3d(looks.sun.clone()), Transform::default(), hidden, NotShadowCaster));
    commands.spawn((Body::Glow, Mesh3d(meshes.add(Rectangle::new(2.0, 2.0))), MeshMaterial3d(looks.glow.clone()), Transform::default(), hidden, NotShadowCaster));
    let moon = materials.add(far(Color::srgb(0.86, 0.89, 0.96), None, AlphaMode::Opaque));
    commands.spawn((Body::Moon, Mesh3d(disc), MeshMaterial3d(moon), Transform::default(), hidden, NotShadowCaster));
    commands.spawn((Body::Stars, Mesh3d(looks.star_mesh.clone()), MeshMaterial3d(looks.stars.clone()), Transform::default(), hidden, NotShadowCaster));
    let sky = materials.add(far(Color::WHITE, None, AlphaMode::Opaque));
    commands.spawn((Body::Dome, Mesh3d(looks.dome.clone()), MeshMaterial3d(sky), Transform::default(), hidden, NotShadowCaster));
    commands.spawn((Body::Clouds, Mesh3d(meshes.add(cloud_mesh())), MeshMaterial3d(looks.clouds.clone()), Transform::default(), hidden, NotShadowCaster));
    commands.insert_resource(looks);
}

/// A soft round glow, brightest in the middle, for round the sun.
fn glow_image() -> Image {
    const N: usize = 64;
    let mut data = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / N as f32 * 2.0 - Vec2::ONE;
            let a = (1.0 - d.length()).max(0.0).powi(3);
            data.extend([255, 255, 255, (a * 255.0) as u8]);
        }
    }
    let size = Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 };
    Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

/// Stars, `count` of them (one at the least: a mesh of none isn't one):
/// little flat shapes on the top half of a sphere 1 m round (none below
/// the horizon, where they'd show through the sea), facing its middle,
/// some bigger than others; all `size` times as big as usual. (Where each
/// is and how big doesn't change with its shape.)
fn star_mesh(count: u32, shape: StarShape, size: f32) -> Mesh {
    let mut rng = Rng::new(0x57A2);
    let mut rand = || (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
    let outline = shape.outline();
    let (mut positions, mut indices) = (Vec::new(), Vec::new());
    for _ in 0..count.max(1) {
        // Evenly over the top of the sphere.
        let (z, a) = (0.02 + rand() * 0.98, rand() * TAU);
        let at = Vec3::new((1.0 - z * z).sqrt() * a.cos(), z, (1.0 - z * z).sqrt() * a.sin());
        let reach = (0.0009 + 0.0018 * rand().powi(4)) * size.max(0.0);
        let (u, v) = (at.any_orthonormal_vector() * reach, at.cross(at.any_orthonormal_vector()) * reach);
        // (Its middle, then its outline: a fan of triangles.)
        let base = positions.len() as u32;
        let n = outline.len() as u32;
        positions.push(at.to_array());
        for (k, out) in outline.iter().enumerate() {
            // (A square's corners are half a step round: its sides level.)
            let turn = (k as f32 + if shape == StarShape::Square { 0.5 } else { 0.0 }) / n as f32 * TAU;
            positions.push((at + (u * turn.sin() + v * turn.cos()) * *out).to_array());
        }
        for k in 0..n {
            indices.extend([base, base + 1 + k, base + 1 + (k + 1) % n]);
        }
    }
    let normals: Vec<[f32; 3]> = positions.iter().map(|p: &[f32; 3]| (-Vec3::from_array(*p)).to_array()).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_indices(Indices::U32(indices))
}

/// The dome's corners: so many round, in so many rings from its bottom to
/// its top.
const DOME: (usize, usize) = (32, 24);

/// The sky as a sphere 1 m round, seen from inside: to be coloured from
/// the horizon's colour (all of its lower half) to the one overhead
/// ([`dome_colors`]).
fn dome_mesh() -> Mesh {
    let (round, rings) = DOME;
    let mut positions = Vec::with_capacity((round + 1) * (rings + 1));
    for j in 0..=rings {
        let up = PI * j as f32 / rings as f32 - PI * 0.5;
        for i in 0..=round {
            let a = TAU * i as f32 / round as f32;
            positions.push([up.cos() * a.cos(), up.sin(), up.cos() * a.sin()]);
        }
    }
    let mut indices = Vec::with_capacity(round * rings * 6);
    for j in 0..rings {
        for i in 0..round {
            let v = |di: usize, dj: usize| ((j + dj) * (round + 1) + i + di) as u32;
            indices.extend([v(0, 0), v(1, 0), v(1, 1), v(0, 0), v(1, 1), v(0, 1)]);
        }
    }
    let normals: Vec<[f32; 3]> = positions.iter().map(|p: &[f32; 3]| (-Vec3::from_array(*p)).to_array()).collect();
    let colors = dome_colors(&positions, LinearRgba::WHITE, LinearRgba::WHITE);
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
}

/// The dome's colours, corner by corner: the `horizon`'s at the horizon
/// and under it, deepening quickly at first to the one `overhead`.
fn dome_colors(positions: &[[f32; 3]], horizon: LinearRgba, overhead: LinearRgba) -> Vec<[f32; 4]> {
    positions.iter().map(|p| horizon.mix(&overhead, p[1].max(0.0).powf(0.6)).to_f32_array()).collect()
}

/// The clouds' shapes: heights over a square that repeats (so many texels
/// each way, each 0 to 1), lumpy at every size; and the same sorted, to
/// find the height that so much of it is over.
struct Clouds {
    heights: Vec<f32>,
    sorted: Vec<f32>,
}

impl Clouds {
    fn new() -> Clouds {
        // Noise that repeats: each layer a grid of random heights, twice
        // as fine and half as tall as the last, blended smoothly between
        // its corners and wrapped round at the picture's edge.
        let corner = |x: usize, y: usize, cells: usize, layer: u32| {
            let mut h = ((x % cells) as u32).wrapping_mul(0x8DA6_B343) ^ ((y % cells) as u32).wrapping_mul(0xD816_3841) ^ (layer + 1).wrapping_mul(0xCB1A_B31F);
            h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
            h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
            ((h ^ (h >> 15)) >> 8) as f32 / (1u32 << 24) as f32
        };
        let fade = |t: f32| t * t * (3.0 - 2.0 * t);
        let mut heights = vec![0.0f32; CLOUD_TEXELS * CLOUD_TEXELS];
        let (mut tall, mut total) = (1.0, 0.0);
        for layer in 0..5u32 {
            let cells = 4usize << layer;
            let size = CLOUD_TEXELS as f32 / cells as f32;
            for y in 0..CLOUD_TEXELS {
                for x in 0..CLOUD_TEXELS {
                    let (fx, fy) = (x as f32 / size, y as f32 / size);
                    let (ix, iy) = (fx as usize, fy as usize);
                    let (u, v) = (fade(fx.fract()), fade(fy.fract()));
                    let top = corner(ix, iy, cells, layer) * (1.0 - u) + corner(ix + 1, iy, cells, layer) * u;
                    let bottom = corner(ix, iy + 1, cells, layer) * (1.0 - u) + corner(ix + 1, iy + 1, cells, layer) * u;
                    heights[y * CLOUD_TEXELS + x] += tall * (top * (1.0 - v) + bottom * v);
                }
            }
            total += tall;
            tall *= 0.5;
        }
        for h in &mut heights {
            *h /= total;
        }
        let mut sorted = heights.clone();
        sorted.sort_by(f32::total_cmp);
        Clouds { heights, sorted }
    }

    /// The height that `cover` of the square is over (the clouds are
    /// what's over it).
    fn level(&self, cover: f32) -> f32 {
        let last = self.sorted.len() - 1;
        self.sorted[((1.0 - cover.clamp(0.0, 1.0)) * last as f32).round() as usize]
    }

    /// How thick the cloud is at each texel with `cover` of the sky under
    /// cloud: 0 where it's clear, to 1.
    fn thickness(&self, cover: f32) -> impl Iterator<Item = f32> + '_ {
        // (Soft at the edges; and nowhere clear, covered over.)
        let soft = 0.035;
        let level = self.level(cover) - soft * 4.0 * smoothstep(0.9, 1.0, cover);
        self.heights.iter().map(move |h| smoothstep(level - soft, level + soft * 5.0, *h))
    }

    /// Their picture with so much of the sky covered: white, greyer where
    /// they're thick (seen from below), clear between them. It repeats.
    fn image(&self, cover: f32) -> Image {
        let mut data = Vec::with_capacity(self.heights.len() * 4);
        for thick in self.thickness(cover) {
            let shade = (255.0 * (1.0 - 0.3 * thick * thick)) as u8;
            data.extend([shade, shade, shade.saturating_add(4), (smoothstep(0.0, 0.3, thick) * 240.0) as u8]);
        }
        let size = Extent3d { width: CLOUD_TEXELS as u32, height: CLOUD_TEXELS as u32, depth_or_array_layers: 1 };
        let mut image = Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            ..default()
        });
        image
    }
}

/// The deck of clouds: a flat sheet [`CLOUD_REACH`] out each way from its
/// middle, the clouds' picture repeating over it every [`CLOUD_SPAN`],
/// fading out towards its edge (so it's lost in the sky before it ends).
fn cloud_mesh() -> Mesh {
    const N: usize = 40;
    let (mut positions, mut uvs, mut colors) = (Vec::new(), Vec::new(), Vec::new());
    for j in 0..=N {
        for i in 0..=N {
            let p = (Vec2::new(i as f32, j as f32) / N as f32 * 2.0 - Vec2::ONE) * CLOUD_REACH;
            positions.push([p.x, 0.0, p.y]);
            uvs.push((p / CLOUD_SPAN).to_array());
            colors.push([1.0, 1.0, 1.0, smoothstep(CLOUD_REACH * 0.98, CLOUD_REACH * 0.3, p.length())]);
        }
    }
    let mut indices = Vec::with_capacity(N * N * 6);
    for j in 0..N {
        for i in 0..N {
            let v = |di: usize, dj: usize| ((j + dj) * (N + 1) + i + di) as u32;
            indices.extend([v(0, 0), v(0, 1), v(1, 1), v(0, 0), v(1, 1), v(1, 0)]);
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, -1.0, 0.0]; (N + 1) * (N + 1)])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
}

/// Where the deck of clouds is put (across) for an eye at `eye`, the
/// clouds having drifted `drift`: as they've drifted, and a whole number
/// of their picture's repeats on from that to be over the eye (so the
/// clouds are where they were, however far the eye's gone).
fn cloud_place(eye: Vec2, drift: Vec2) -> Vec2 {
    drift + ((eye - drift) / CLOUD_SPAN).round() * CLOUD_SPAN
}

/// How far from an eye `under` the deck of clouds (m; over it, below zero)
/// the furthest of it that's to be seen is: its middle is no further
/// across from the eye than half its picture's repeat each way
/// ([`cloud_place`]), and it's faded out by its edge ([`cloud_mesh`]).
fn cloud_reach(under: f32) -> f32 {
    Vec2::new(CLOUD_REACH + CLOUD_SPAN * std::f32::consts::FRAC_1_SQRT_2, under).length()
}

/// The clouds' colour: their own by day (white, as they usually are;
/// greyer as they close in), lit from under at sunset, dark at night.
fn cloud_color(up: f32, s: &SkySettings) -> Color {
    let own = s.cloud_color.map(|c| c.clamp(0.0, 1.0));
    let shaded = |shade: [f32; 3]| Color::srgb(own[0] * shade[0], own[1] * shade[1], own[2] * shade[2]);
    let by_day = Color::from(shaded([1.0; 3]).to_linear()).mix(&shaded([0.66, 0.68, 0.72]), closed_in(s));
    let lit = shaded([0.13, 0.15, 0.21]).mix(&by_day, daylight(up));
    lit.mix(&Color::srgb(1.0, 0.7, 0.52), twilight(up) * (0.3 + 0.4 * daylight(up)) * (1.0 - 0.6 * closed_in(s)))
}

/// The light of a world with no sun: its light with no shadow (lux) and
/// the light all round. None at all, pitch `dark`: then there's only what's
/// carried and what shines there.
fn enclosed_light(dark: bool) -> (f32, f32) {
    if dark { (0.0, 0.0) } else { ENCLOSED }
}

/// The time of day going round (if it does, and the world isn't paused);
/// the light, the sky's colour and what's in it to match, the sun, moon and
/// stars where the camera can see them, the clouds drifting over.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show(
    time: Res<Time>,
    game: Res<GameState>,
    mut settings: ResMut<PlayerSettings>,
    current: Option<Res<CurrentWorld>>,
    underwater: Res<Underwater>,
    looks: Option<ResMut<SkyLooks>>,
    mut sky: ResMut<Sky>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut drift: Local<Vec2>,
    camera: Query<&Transform, (With<MainCamera>, Without<Sun>)>,
    mut sun: Query<(&mut DirectionalLight, &mut Transform), (With<Sun>, Without<MainCamera>)>,
    mut things: Query<(&mut Transform, &mut Visibility, &Body), (Without<MainCamera>, Without<Sun>)>,
) {
    let (Some(current), Some(mut looks)) = (current, looks) else { return };
    if settings.day_cycle && game.simulating() {
        let hours = time.delta_secs() / (settings.day_length.max(0.1) * 60.0) * 24.0;
        settings.bypass_change_detection().time_of_day = (settings.time_of_day + hours).rem_euclid(24.0);
    }
    let s = &settings.sky;
    let enclosed = current.settings.enclosed();
    let sight = current.sight().unwrap_or(0.0);
    let way = sun_way(settings.time_of_day, s);
    let up = way.y;
    let dusk = twilight(up);
    // The light: the sun's by day (warm and dim low down), the moon's
    // (opposite it) by night; dungeons have their own, always.
    let (from, lux, color, about, about_color) = light(way, s);
    if let Ok((mut light, mut tf)) = sun.single_mut() {
        if enclosed {
            (light.illuminance, light.color) = (enclosed_light(settings.pitch_dark).0, Color::WHITE);
            *tf = Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.7, -0.95, 0.0));
        } else {
            (light.illuminance, light.color) = (lux, color);
            *tf = Transform::IDENTITY.looking_to(-from, if from.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y });
        }
    }
    ambient.brightness = if enclosed { enclosed_light(settings.pitch_dark).1 } else { about };
    ambient.color = if enclosed { Color::WHITE } else { about_color };
    // (The sky turned red: the light with it, dark and dull.)
    let alarm = sky.alarm.clamp(0.0, 1.0);
    if alarm > 0.0 {
        let dull = Color::srgb(ALARM_LIGHT[0], ALARM_LIGHT[1], ALARM_LIGHT[2]);
        if let Ok((mut light, _)) = sun.single_mut() {
            (light.illuminance, light.color) = (light.illuminance * (1.0 - ALARM_DIM * alarm), light.color.mix(&dull, alarm));
        }
        (ambient.brightness, ambient.color) = (ambient.brightness * (1.0 - ALARM_DIM * alarm), ambient.color.mix(&dull, alarm));
    }
    sky.color = sky_color(up, s).mix(&self::alarm(), alarm);
    // The sun (and its glow) and the moon, far off where they are, facing
    // the camera; the stars coming out as it gets dark, the sky turning.
    let Ok(eye) = camera.single() else { return };
    let shown = !enclosed && !underwater.0;
    let warm = Color::srgb(1.0, 0.97, 0.9).mix(&Color::srgb(1.0, 0.6, 0.32), dusk);
    // The disc white by day, orange low down, always far brighter than white.
    let disc = Color::WHITE.mix(&Color::srgb(1.0, 0.6, 0.32), dusk).to_linear() * SUN_DISC;
    // (The stars are out by night, and whenever the sky's as dark as
    // night is: by day too, under a black sky.)
    let horizon = sky.color.to_linear();
    let dark = 1.0 - smoothstep(0.004, 0.02, (horizon.red + horizon.green + horizon.blue) / 3.0);
    let night = (1.0 - smoothstep(-0.25, 0.02, up)).max(dark);
    // (Only changed when they change, or they'd go to the GPU every frame.)
    let colours = [
        (&looks.sun, Color::from(disc)),
        (&looks.glow, warm.with_alpha(0.35 + 0.35 * dusk)),
        (&looks.stars, Color::srgba(1.0, 1.0, 1.0, 0.9 * night)),
        (&looks.clouds, cloud_color(up, s)),
    ];
    for (look, colour) in colours {
        if materials.get(look).is_some_and(|m| m.base_color != colour)
            && let Some(mut m) = materials.get_mut(look)
        {
            m.base_color = colour;
        }
    }
    // What's made afresh as the settings change: the stars, as many as
    // asked; the dome's colours, from the horizon's to the one overhead;
    // the clouds' picture, covering as much as asked (the clouds' look
    // touched, to take the new picture).
    let stars = (s.stars, s.star_shape, s.star_size);
    if looks.stars_made != stars {
        let _ = meshes.insert(&looks.star_mesh, star_mesh(stars.0, stars.1, stars.2));
        looks.stars_made = stars;
    }
    let dome = [horizon, overhead(horizon, s.depth)];
    if s.depth > 0.0 && looks.dome_made != Some(dome) {
        if let Some(mut mesh) = meshes.get_mut(&looks.dome) {
            let positions: Vec<[f32; 3]> = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).map(|p| p.to_vec()).unwrap_or_default();
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, dome_colors(&positions, dome[0], dome[1]));
        }
        looks.dome_made = Some(dome);
    }
    if s.clouds > 0.0 && looks.cover_made != s.clouds {
        let _ = images.insert(&looks.cloud_image, looks.cloud_shapes.image(s.clouds));
        let _ = materials.get_mut(&looks.clouds);
        looks.cover_made = s.clouds;
    }
    if game.simulating() {
        *drift += WIND * s.wind * time.delta_secs();
    }
    // (Beyond all of a world that's to be seen further; the sky itself
    // beyond all of any world.)
    let distance = DISTANCE.max(sight * 0.9);
    let (lo, hi) = current.bounds();
    // (And beyond all of the clouds that's to be seen: the sky any nearer
    // would hide those towards the horizon, cut off along a line.)
    let deck = hi.y + s.cloud_height.max(10.0);
    let clouds = if s.clouds > 0.0 { cloud_reach(deck - eye.translation.y) } else { 0.0 };
    for (mut tf, mut visible, body) in &mut things {
        // (The glow a little further off than the sun, so they don't fight
        // over which is in front; the stars beyond them, the sky itself
        // behind it all.)
        let (dir, far, size, on) = match body {
            Body::Sun => (way, 1.0, SUN_SIZE * s.sun_size, up > -0.1),
            Body::Glow => (way, 1.02, SUN_SIZE * 5.0 * s.sun_size, up > -0.1),
            Body::Moon => (-way, 1.0, MOON_SIZE * s.moon_size, up < 0.1),
            Body::Stars => (Vec3::ZERO, 1.05, 1.0, night > 0.01 && s.stars > 0),
            Body::Dome => (Vec3::ZERO, 1.08, 1.0, s.depth > 0.0),
            Body::Clouds => (Vec3::ZERO, 1.0, 1.0, s.clouds > 0.0),
        };
        visible.set_if_neq(if shown && on { Visibility::Inherited } else { Visibility::Hidden });
        *tf = match body {
            // The stars turn slowly through the night.
            Body::Stars => Transform { translation: eye.translation, rotation: Quat::from_rotation_y(settings.time_of_day / 24.0 * TAU + PI), scale: Vec3::splat(distance * far) },
            Body::Dome => Transform { translation: eye.translation, rotation: Quat::IDENTITY, scale: Vec3::splat(distance.max((hi - lo).length() * 1.1).max(clouds) * far) },
            // The clouds over the world, where they've drifted to.
            Body::Clouds => {
                let over = cloud_place(eye.translation.xz(), *drift);
                Transform::from_translation(Vec3::new(over.x, deck, over.y))
            }
            _ => Transform { translation: eye.translation + dir * distance * far, rotation: Quat::from_rotation_arc(Vec3::Z, -dir), scale: Vec3::splat(distance * far * size) },
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn pitch_dark_leaves_a_world_with_no_sun_no_light_of_its_own() {
        // As it is: a dim light with no shadow, and some all round. Pitch
        // dark: neither (what's left is what's carried and what shines).
        let (lit, about) = enclosed_light(false);
        assert!(lit > 1000.0 && about > 100.0 && about < DAY_AMBIENT, "{lit} {about}");
        assert_eq!(enclosed_light(true), (0.0, 0.0));
    }

    #[test]
    fn the_sun_rises_at_six_is_highest_at_noon_and_sets_at_six() {
        let s = SkySettings::default();
        let sun_way = |hour: f32| sun_way(hour, &s);
        assert!(sun_way(6.0).y.abs() < 1e-4 && sun_way(6.0).x > 0.99, "{}", sun_way(6.0));
        assert!(sun_way(18.0).y.abs() < 1e-4 && sun_way(18.0).x < -0.99, "{}", sun_way(18.0));
        assert!((sun_way(12.0).y - TILT.cos()).abs() < 1e-4);
        assert!(sun_way(0.0).y < -0.8 && sun_way(3.0).y < 0.0 && sun_way(9.0).y > 0.0);
        // Day blue by day, near black at night, reddened at sunset.
        let [r, g, b, _] = sky_color(sun_way(12.0).y, &s).to_srgba().to_f32_array();
        assert!(b > 0.85 && r < 0.65, "{r} {g} {b}");
        let [r, g, b, _] = sky_color(sun_way(0.0).y, &s).to_srgba().to_f32_array();
        assert!(r.max(g).max(b) < 0.06, "{r} {g} {b}");
        let [r, _, b, _] = sky_color(sun_way(18.05).y, &s).to_srgba().to_f32_array();
        assert!(r > b, "dusk {r} {b}");
    }

    #[test]
    fn the_settings_say_how_high_the_sun_gets_and_where_it_rises() {
        // Overhead at noon, or low; rising a quarter turn round, it's where
        // it would have been at noon... at six, and still as high at noon.
        for noon in [20.0, 55.0, 90.0] {
            let s = SkySettings { noon, ..default() };
            let high = sun_way(12.0, &s);
            assert!((high.y - noon.to_radians().sin()).abs() < 1e-4 && (high.length() - 1.0).abs() < 1e-5, "{noon}: {high}");
            assert!(sun_way(6.0, &s).y.abs() < 1e-4 && sun_way(18.0, &s).y.abs() < 1e-4);
            let turned = SkySettings { sunrise: 90.0, ..s.clone() };
            assert!(sun_way(6.0, &turned).distance(Vec3::Z) < 1e-4 && (sun_way(12.0, &turned).y - high.y).abs() < 1e-5, "{noon}: {}", sun_way(6.0, &turned));
            assert!(sun_way(12.0, &turned).x < 1e-4, "{noon}: at noon towards {}", sun_way(12.0, &turned));
        }
    }

    #[test]
    fn the_light_is_as_bright_as_the_settings_say_and_dimmer_under_cloud() {
        let usual = SkySettings::default();
        let (noon, midnight) = (sun_way(12.0, &usual), sun_way(0.0, &usual));
        // As usual: the sun by day, from where it is; the moon by night,
        // from opposite; far more light by day.
        let (from, sun, _, about, _) = light(noon, &usual);
        let (back, moon, _, dim, _) = light(midnight, &usual);
        assert!(from == noon && back == -midnight && sun == SUN_LUX && moon == MOON_LUX && about == DAY_AMBIENT && dim == NIGHT_AMBIENT, "{sun} {moon} {about} {dim}");
        // Each as many times as bright as asked.
        let s = SkySettings { sunlight: 2.0, moonlight: 5.0, skylight: 0.5, ..default() };
        assert_eq!((light(noon, &s).1, light(midnight, &s).1, light(noon, &s).3), (2.0 * SUN_LUX, 5.0 * MOON_LUX, 0.5 * DAY_AMBIENT));
        // A few clouds change nothing; covered over, a quarter of the sun
        // comes straight, more comes from all round, and the sky's grey.
        assert_eq!(light(noon, &SkySettings { clouds: 0.4, ..default() }), light(noon, &usual));
        let covered = SkySettings { clouds: 1.0, ..default() };
        assert!((light(noon, &covered).1 - SUN_LUX * 0.25).abs() < 1.0 && light(noon, &covered).3 > about * 1.5);
        let [r, g, b, _] = sky_color(noon.y, &covered).to_srgba().to_f32_array();
        let [clear_r, _, clear_b, _] = sky_color(noon.y, &usual).to_srgba().to_f32_array();
        assert!(b - r < (clear_b - clear_r) * 0.4 && (g - r).abs() < 0.08, "covered over: {r} {g} {b}");
    }

    #[test]
    fn the_sky_takes_the_settings_colours_and_deepens_overhead() {
        let s = SkySettings { day: [0.8, 0.6, 0.4], dusk: [0.3, 0.5, 0.8], night: [0.1, 0.0, 0.0], ..default() };
        let near = |c: Color, want: [f32; 3]| c.to_srgba().to_f32_array().iter().zip(want).all(|(a, b)| (a - b).abs() < 0.02);
        assert!(near(sky_color(0.9, &s), s.day) && near(sky_color(-0.9, &s), s.night), "{:?} {:?}", sky_color(0.9, &s), sky_color(-0.9, &s));
        // (At sunset: towards its colour, bluer here than by day.)
        let [r, _, b, _] = sky_color(0.02, &s).to_srgba().to_f32_array();
        assert!(b > r, "sunset {r} {b}");
        // Overhead: as at the horizon with no depth; darker with it, the
        // blue kept most.
        let sky = Color::srgb(0.58, 0.72, 0.9).to_linear();
        assert_eq!(overhead(sky, 0.0), sky);
        let deep = overhead(sky, 1.0);
        assert!(deep.red < sky.red * 0.4 && deep.blue > sky.blue * 0.7 && deep.blue < sky.blue);
        // The dome: the horizon's colour all under the horizon and on it,
        // the other at the top, between them between.
        let positions = [[1.0, -0.4, 0.0], [1.0, 0.0, 0.0], [0.8, 0.6, 0.0], [0.0, 1.0, 0.0]];
        let colors = dome_colors(&positions, sky, deep);
        assert!(colors[0] == sky.to_f32_array() && colors[1] == sky.to_f32_array() && colors[3] == deep.to_f32_array());
        assert!(colors[2][0] < sky.red && colors[2][0] > deep.red);
    }

    #[test]
    fn the_clouds_cover_as_much_of_the_sky_as_asked_and_their_picture_repeats() {
        let clouds = Clouds::new();
        let n = CLOUD_TEXELS;
        // Lumpy all over, and the same across the picture's edges as
        // inside it: no seam where it repeats.
        let (lo, hi) = clouds.heights.iter().fold((f32::MAX, f32::MIN), |(lo, hi), h| (lo.min(*h), hi.max(*h)));
        assert!(lo >= 0.0 && hi <= 1.0 && hi - lo > 0.5, "{lo} to {hi}");
        let step = |a: usize, b: usize| (clouds.heights[a] - clouds.heights[b]).abs();
        let inside = (0..n).map(|k| step(k * n + 100, k * n + 101).max(step(100 * n + k, 101 * n + k))).fold(0.0, f32::max);
        let across = (0..n).map(|k| step(k * n + n - 1, k * n).max(step((n - 1) * n + k, k))).fold(0.0, f32::max);
        assert!(across < inside * 2.0 + 0.02, "a seam: {across} across the edge, {inside} inside");
        // Their picture: four bytes a texel; as much of it cloud as asked
        // (soft at the edges); none at none, nowhere clear covered over.
        let alphas = |cover: f32| -> Vec<u8> { clouds.image(cover).data.expect("a picture").chunks(4).map(|texel| texel[3]).collect() };
        let covered = |cover: f32| alphas(cover).iter().filter(|a| **a > 120).count() as f32 / (n * n) as f32;
        assert_eq!(alphas(0.3).len(), n * n);
        for cover in [0.2, 0.5, 0.8] {
            assert!((covered(cover) - cover).abs() < 0.06, "{cover}: {} covered", covered(cover));
        }
        assert!(covered(0.0) < 0.01 && alphas(1.0).iter().all(|a| *a > 200), "{} at none", covered(0.0));
        assert!(alphas(0.3).iter().filter(|a| **a == 0).count() as f32 > 0.55 * (n * n) as f32);
    }

    #[test]
    fn the_clouds_stay_where_they_are_as_the_eye_goes_and_drift_with_the_wind() {
        // The deck's put a whole number of repeats from where the clouds
        // have drifted to, and over the eye (within half a repeat).
        for (eye, drift) in [(Vec2::ZERO, Vec2::ZERO), (Vec2::new(5310.0, -940.0), Vec2::new(120.0, 43.0)), (Vec2::new(-80_000.0, 3.0), Vec2::new(9000.0, 3300.0))] {
            let at = cloud_place(eye, drift);
            let repeats = (at - drift) / CLOUD_SPAN;
            assert!((repeats - repeats.round()).abs().max_element() < 1e-3, "{eye}: {repeats} repeats on");
            assert!((at - eye).abs().max_element() <= CLOUD_SPAN * 0.5 + 0.1, "{eye}: the deck's at {at}");
        }
        // (So a step of the eye's doesn't move them; a second of wind does.)
        assert_eq!(cloud_place(Vec2::new(10.0, 0.0), Vec2::ZERO), cloud_place(Vec2::new(11.0, 0.0), Vec2::ZERO));
        assert!(cloud_place(Vec2::ZERO, WIND * 6.0).distance(cloud_place(Vec2::ZERO, Vec2::ZERO)) > 5.0);
    }

    #[test]
    fn the_skies_made_up_ready_are_each_their_own() {
        assert_eq!(SkyPreset::Usual.settings(), SkySettings::default());
        for (k, preset) in SkyPreset::ALL.into_iter().enumerate() {
            assert!(SkyPreset::ALL[..k].iter().all(|other| other.settings() != preset.settings() && other.name() != preset.name()), "{preset:?}");
            assert!(!preset.about().is_empty());
            // (Each within what the sliders go to.)
            let s = preset.settings();
            assert!((5.0..=90.0).contains(&s.noon) && (0.0..=1.0).contains(&s.depth) && (0.0..=1.0).contains(&s.clouds) && s.stars <= 5000, "{preset:?}");
        }
        // The airless one's stars are out by day: its sky's that dark.
        let airless = SkyPreset::Airless.settings();
        let sky = sky_color(0.9, &airless).to_linear();
        assert!(sky.red + sky.green + sky.blue < 0.01);
    }

    /// A world to show the sky over: a maze (open to the sky, or under a
    /// ceiling), the camera, the sun's light, and what `setup` makes.
    fn world(ceiling: bool, sky: SkySettings) -> World {
        use crate::geometry;
        use crate::maze::Maze;
        let s = crate::MazeSettings { ceiling, size_2d: [4, 4], ..default() };
        let maze = Maze::generate(geometry::generate(&s.gen_params()), s.algorithm, s.braid, s.seed);
        let current = CurrentWorld { level: crate::Level::Maze { maze, build: s.build_params(), polygons: (0, 0) }, settings: s, generation_ms: 0.0, triangles: 0, vertices: 0 };
        let mut w = World::new();
        w.insert_resource(current);
        w.insert_resource(PlayerSettings { sky, ..default() });
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.init_resource::<Time>();
        w.init_resource::<Underwater>();
        w.init_resource::<Sky>();
        w.init_resource::<GlobalAmbientLight>();
        w.init_resource::<Assets<Mesh>>();
        w.init_resource::<Assets<StandardMaterial>>();
        w.init_resource::<Assets<Image>>();
        w.spawn((MainCamera, Transform::from_xyz(3.0, 2.0, 5.0)));
        w.spawn((Sun, DirectionalLight::default(), Transform::default()));
        w.run_system_once(setup).unwrap();
        w
    }

    /// Which of the sky's things are shown, after `show`.
    fn shown(w: &mut World) -> Vec<Body> {
        w.run_system_once(show).unwrap();
        let mut things = w.query::<(&Body, &Visibility)>();
        things.iter(w).filter(|(_, v)| **v != Visibility::Hidden).map(|(b, _)| *b).collect()
    }

    #[test]
    fn the_sky_shows_what_the_settings_ask_for_over_open_worlds_only() {
        // As usual, at one in the afternoon: the sun and its glow, nothing
        // else (no dome behind them, no clouds, no stars).
        let mut w = world(false, SkySettings::default());
        assert_eq!(shown(&mut w), vec![Body::Sun, Body::Glow]);
        assert_eq!(w.query::<&DirectionalLight>().single(&w).unwrap().illuminance, SUN_LUX * smoothstep(-0.02, 0.3, sun_way(13.0, &SkySettings::default()).y));
        // Deeper overhead, with clouds: the dome and the deck too; the
        // dome round the camera and beyond the sun, the deck over the
        // world, as high as asked.
        let s = SkySettings { depth: 0.5, clouds: 0.5, cloud_height: 300.0, ..default() };
        let mut w = world(false, s.clone());
        assert_eq!(shown(&mut w), vec![Body::Sun, Body::Glow, Body::Dome, Body::Clouds]);
        let top = w.resource::<CurrentWorld>().bounds().1.y;
        let mut places = w.query::<(&Body, &Transform)>();
        for (body, tf) in places.iter(&w) {
            match body {
                // (Beyond the furthest of the clouds too: nearer, it hid those towards the horizon.)
                Body::Dome => assert!(tf.translation == Vec3::new(3.0, 2.0, 5.0) && tf.scale.x > DISTANCE && tf.scale.x > Vec2::new(CLOUD_REACH + 0.5 * CLOUD_SPAN, top + 300.0 - 2.0).length()),
                Body::Clouds => assert!((tf.translation.y - top - 300.0).abs() < 1e-3 && tf.translation.xz().length() < CLOUD_SPAN),
                _ => {}
            }
        }
        // (The dome's corners coloured: not all one colour any more.)
        let looks = w.resource::<SkyLooks>();
        assert!(looks.dome_made.is_some_and(|[horizon, overhead]| horizon != overhead) && looks.cover_made == 0.5);
        let dome = w.resource::<Assets<Mesh>>().get(&looks.dome).unwrap();
        let Some(bevy::mesh::VertexAttributeValues::Float32x4(colors)) = dome.attribute(Mesh::ATTRIBUTE_COLOR) else { panic!("no colours") };
        assert!(colors.first() != colors.last());
        // More stars asked for: as many, out at night; none by day.
        let mut w = world(false, SkySettings { stars: 2000, ..default() });
        w.resource_mut::<PlayerSettings>().time_of_day = 0.0;
        assert_eq!(shown(&mut w), vec![Body::Moon, Body::Stars]);
        let looks = w.resource::<SkyLooks>();
        assert_eq!(w.resource::<Assets<Mesh>>().get(&looks.star_mesh).unwrap().count_vertices(), 2000 * 11);
        // (Round, unless another shape's asked for: then that.)
        w.resource_mut::<PlayerSettings>().sky.star_shape = StarShape::Square;
        shown(&mut w);
        let looks = w.resource::<SkyLooks>();
        assert_eq!(w.resource::<Assets<Mesh>>().get(&looks.star_mesh).unwrap().count_vertices(), 2000 * 5);
        // Under a ceiling: none of it, whatever's asked.
        let mut w = world(true, s);
        assert_eq!(shown(&mut w), Vec::new());
    }

    #[test]
    fn the_stars_are_the_shape_and_size_asked_for_where_they_always_were() {
        let middles = |mesh: &Mesh, corners: usize| -> Vec<Vec3> {
            let p = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).unwrap();
            p.chunks(corners + 1).map(|star| Vec3::from_array(star[0])).collect()
        };
        let reach = |mesh: &Mesh, corners: usize| -> Vec<(f32, f32)> {
            let p = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).unwrap();
            let far = |star: &[[f32; 3]]| star[1..].iter().map(|c| Vec3::from_array(*c).distance(Vec3::from_array(star[0]))).fold((f32::MAX, 0.0f32), |(lo, hi), d| (lo.min(d), hi.max(d)));
            p.chunks(corners + 1).map(far).collect()
        };
        assert_eq!(SkySettings::default().star_shape, StarShape::Round);
        let round = star_mesh(300, StarShape::Round, 1.0);
        for shape in StarShape::ALL {
            let n = shape.outline().len();
            let (mesh, big) = (star_mesh(300, shape, 1.0), star_mesh(300, shape, 3.0));
            // Each where the round one is, whatever its shape and size; three times as big, three times as far across.
            assert_eq!(middles(&mesh, n), middles(&round, 10), "{shape:?}");
            assert_eq!(middles(&big, n), middles(&round, 10), "{shape:?}");
            assert!(reach(&mesh, n).iter().zip(reach(&big, n)).all(|(a, b)| (b.1 / a.1 - 3.0).abs() < 1e-3), "{shape:?}");
            // Round: every corner as far out. With points: some much nearer its middle than others.
            let (near, far) = reach(&mesh, n)[0];
            match shape {
                StarShape::Round | StarShape::Square => assert!((far / near - 1.0).abs() < 1e-3, "{shape:?}: {near} to {far}"),
                StarShape::Diamond => assert!(far / near > 1.2),
                StarShape::Four | StarShape::Five => assert!(far / near > 2.0, "{shape:?}: {near} to {far}"),
            }
        }
    }

    #[test]
    fn the_clouds_are_the_colour_asked_for_by_day_and_dark_by_night_whatever_it_is() {
        let (usual, pink) = (SkySettings::default(), SkySettings { cloud_color: [1.0, 0.5, 0.6], ..default() });
        let noon = sun_way(12.0, &usual).y;
        // White, as they always were; or their own colour.
        let near = |c: Color, rgb: [f32; 3]| c.to_srgba().to_f32_array()[..3].iter().zip(rgb).all(|(a, b)| (a - b).abs() < 1e-4);
        assert!(near(cloud_color(noon, &usual), [1.0; 3]) && near(cloud_color(noon, &pink), [1.0, 0.5, 0.6]));
        // By night, dark: but that colour still, darkened.
        let [r, g, b, _] = cloud_color(-1.0, &pink).to_srgba().to_f32_array();
        assert!(r < 0.2 && g < r * 0.7 && b < r, "{r} {g} {b}");
        // Closed in, greyer.
        let [r, ..] = cloud_color(noon, &SkySettings { clouds: 1.0, ..pink }).to_srgba().to_f32_array();
        assert!(r < 0.7);
    }
}
