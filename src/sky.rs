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

use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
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
/// How far from straight overhead the sun passes at noon (rad).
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
/// How many stars (all above the horizon).
const STARS: usize = 500;

/// The sky's colour now (the fog's too): see [`crate::update_fog`].
#[derive(Resource)]
pub struct Sky {
    pub color: Color,
}

impl Default for Sky {
    fn default() -> Self {
        Sky { color: DAY }
    }
}

const DAY: Color = Color::srgb(0.58, 0.72, 0.9);
const NIGHT: Color = Color::srgb(0.015, 0.02, 0.05);
const DUSK: Color = Color::srgb(0.93, 0.52, 0.32);

#[derive(Component)]
struct SunDisc;

#[derive(Component)]
struct SunGlow;

#[derive(Component)]
struct MoonDisc;

#[derive(Component)]
struct Stars;

/// The materials whose colours change with the time of day.
#[derive(Resource)]
struct SkyLooks {
    sun: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
    stars: Handle<StandardMaterial>,
}

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sky>().add_systems(Startup, setup).add_systems(Update, show.after(WeaponSet));
    }
}

/// Where the sun is at `hour` (0 to 24): a unit vector towards it. It rises
/// in the east (+x) at 6, is highest (towards +z) at 12, and sets in the
/// west at 18; below the horizon the rest of the time.
pub fn sun_way(hour: f32) -> Vec3 {
    let a = (hour - 6.0) / 24.0 * TAU;
    Vec3::new(a.cos(), a.sin() * TILT.cos(), a.sin() * TILT.sin())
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

/// The sky's colour with the sun this high.
pub fn sky_color(up: f32) -> Color {
    let day = daylight(up);
    NIGHT.mix(&DAY, day).mix(&DUSK, twilight(up) * (0.35 + 0.45 * day))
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
    let looks = SkyLooks {
        sun: materials.add(far(Color::srgb(1.0, 0.96, 0.86), None, AlphaMode::Opaque)),
        glow: materials.add(far(Color::srgba(1.0, 0.85, 0.6, 0.5), Some(glow), AlphaMode::Add)),
        stars: materials.add(far(Color::srgba(1.0, 1.0, 1.0, 0.0), None, AlphaMode::Blend)),
    };
    let disc = meshes.add(Circle::new(1.0).mesh().resolution(32));
    let hidden = Visibility::Hidden;
    commands.spawn((SunDisc, Mesh3d(disc.clone()), MeshMaterial3d(looks.sun.clone()), Transform::default(), hidden, NotShadowCaster));
    commands.spawn((SunGlow, Mesh3d(meshes.add(Rectangle::new(2.0, 2.0))), MeshMaterial3d(looks.glow.clone()), Transform::default(), hidden, NotShadowCaster));
    let moon = materials.add(far(Color::srgb(0.86, 0.89, 0.96), None, AlphaMode::Opaque));
    commands.spawn((MoonDisc, Mesh3d(disc), MeshMaterial3d(moon), Transform::default(), hidden, NotShadowCaster));
    commands.spawn((Stars, Mesh3d(meshes.add(star_mesh())), MeshMaterial3d(looks.stars.clone()), Transform::default(), hidden, NotShadowCaster));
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

/// Stars: little squares on the top half of a sphere 1 m round (none below
/// the horizon, where they'd show through the sea), facing its middle,
/// some bigger than others.
fn star_mesh() -> Mesh {
    let mut rng = Rng::new(0x57A2);
    let mut rand = || (rng.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
    let (mut positions, mut indices) = (Vec::new(), Vec::new());
    for _ in 0..STARS {
        // Evenly over the top of the sphere.
        let (z, a) = (0.02 + rand() * 0.98, rand() * TAU);
        let at = Vec3::new((1.0 - z * z).sqrt() * a.cos(), z, (1.0 - z * z).sqrt() * a.sin());
        let size = 0.0009 + 0.0018 * rand().powi(4);
        let (u, v) = (at.any_orthonormal_vector() * size, at.cross(at.any_orthonormal_vector()) * size);
        let base = positions.len() as u32;
        for p in [at - u - v, at + u - v, at + u + v, at - u + v] {
            positions.push(p.to_array());
        }
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let normals: Vec<[f32; 3]> = positions.iter().map(|p: &[f32; 3]| (-Vec3::from_array(*p)).to_array()).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_indices(Indices::U32(indices))
}

/// The light of a world with no sun: its light with no shadow (lux) and
/// the light all round. None at all, pitch `dark`: then there's only what's
/// carried and what shines there.
fn enclosed_light(dark: bool) -> (f32, f32) {
    if dark { (0.0, 0.0) } else { ENCLOSED }
}

/// The time of day going round (if it does, and the world isn't paused);
/// the light, the sky's colour and what's in it to match, the sun, moon and
/// stars where the camera can see them.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show(
    time: Res<Time>,
    game: Res<GameState>,
    mut settings: ResMut<PlayerSettings>,
    current: Option<Res<CurrentWorld>>,
    underwater: Res<Underwater>,
    looks: Option<Res<SkyLooks>>,
    mut sky: ResMut<Sky>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    camera: Query<&Transform, (With<MainCamera>, Without<Sun>)>,
    mut sun: Query<(&mut DirectionalLight, &mut Transform), (With<Sun>, Without<MainCamera>)>,
    mut things: Query<
        (&mut Transform, &mut Visibility, Has<SunDisc>, Has<SunGlow>, Has<MoonDisc>),
        (Or<(With<SunDisc>, With<SunGlow>, With<MoonDisc>, With<Stars>)>, Without<MainCamera>, Without<Sun>),
    >,
) {
    let (Some(current), Some(looks)) = (current, looks) else { return };
    if settings.day_cycle && game.simulating() {
        let hours = time.delta_secs() / (settings.day_length.max(0.1) * 60.0) * 24.0;
        settings.bypass_change_detection().time_of_day = (settings.time_of_day + hours).rem_euclid(24.0);
    }
    let enclosed = current.settings.enclosed();
    let sight = current.sight().unwrap_or(0.0);
    let way = sun_way(settings.time_of_day);
    let up = way.y;
    let (day, dusk) = (daylight(up), twilight(up));
    // The light: the sun's by day (warm and dim low down), the moon's
    // (opposite it) by night; dungeons have their own, always.
    if let Ok((mut light, mut tf)) = sun.single_mut() {
        if enclosed {
            (light.illuminance, light.color) = (enclosed_light(settings.pitch_dark).0, Color::WHITE);
            *tf = Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.7, -0.95, 0.0));
        } else {
            let (from, lux, color) = if up >= 0.0 {
                let low = 1.0 - smoothstep(0.0, 0.35, up);
                (way, SUN_LUX * smoothstep(-0.02, 0.3, up), Color::srgb(1.0, 0.98, 0.95).mix(&Color::srgb(1.0, 0.62, 0.38), low))
            } else {
                (-way, MOON_LUX * smoothstep(0.0, 0.25, -up), Color::srgb(0.7, 0.78, 1.0))
            };
            (light.illuminance, light.color) = (lux.max(1.0), color);
            *tf = Transform::IDENTITY.looking_to(-from, if from.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y });
        }
    }
    ambient.brightness = if enclosed { enclosed_light(settings.pitch_dark).1 } else { NIGHT_AMBIENT + (DAY_AMBIENT - NIGHT_AMBIENT) * day };
    ambient.color = if enclosed { Color::WHITE } else { Color::srgb(0.62, 0.7, 1.0).mix(&Color::WHITE, day) };
    sky.color = sky_color(up);
    // The sun (and its glow) and the moon, far off where they are, facing
    // the camera; the stars coming out as it gets dark, the sky turning.
    let Ok(eye) = camera.single() else { return };
    let shown = !enclosed && !underwater.0;
    let warm = Color::srgb(1.0, 0.97, 0.9).mix(&Color::srgb(1.0, 0.6, 0.32), dusk);
    // The disc white by day, orange low down, always far brighter than white.
    let disc = Color::WHITE.mix(&Color::srgb(1.0, 0.6, 0.32), dusk).to_linear() * SUN_DISC;
    let night = 1.0 - smoothstep(-0.25, 0.02, up);
    // (Only changed when they change, or they'd go to the GPU every frame.)
    let colours = [
        (&looks.sun, Color::from(disc)),
        (&looks.glow, warm.with_alpha(0.35 + 0.35 * dusk)),
        (&looks.stars, Color::srgba(1.0, 1.0, 1.0, 0.9 * night)),
    ];
    for (look, colour) in colours {
        if materials.get(look).is_some_and(|m| m.base_color != colour)
            && let Some(mut m) = materials.get_mut(look)
        {
            m.base_color = colour;
        }
    }
    for (mut tf, mut visible, is_sun, is_glow, is_moon) in &mut things {
        // (The glow a little further off than the sun, so they don't fight
        // over which is in front.)
        let (dir, far, size, on) = match (is_sun, is_glow, is_moon) {
            (true, ..) => (way, 1.0, SUN_SIZE, up > -0.1),
            (_, true, _) => (way, 1.02, SUN_SIZE * 5.0, up > -0.1),
            (.., true) => (-way, 1.0, MOON_SIZE, up < 0.1),
            _ => (Vec3::ZERO, 1.05, 1.0, night > 0.01),
        };
        visible.set_if_neq(if shown && on { Visibility::Inherited } else { Visibility::Hidden });
        // (Beyond all of a world that's to be seen further.)
        let distance = DISTANCE.max(sight * 0.9) * far;
        if dir == Vec3::ZERO {
            // The stars turn slowly through the night.
            let turned = Quat::from_rotation_y(settings.time_of_day / 24.0 * TAU + PI);
            *tf = Transform { translation: eye.translation, rotation: turned, scale: Vec3::splat(distance) };
        } else {
            let rotation = Quat::from_rotation_arc(Vec3::Z, -dir);
            *tf = Transform { translation: eye.translation + dir * distance, rotation, scale: Vec3::splat(distance * size) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(sun_way(6.0).y.abs() < 1e-4 && sun_way(6.0).x > 0.99, "{}", sun_way(6.0));
        assert!(sun_way(18.0).y.abs() < 1e-4 && sun_way(18.0).x < -0.99, "{}", sun_way(18.0));
        assert!((sun_way(12.0).y - TILT.cos()).abs() < 1e-4);
        assert!(sun_way(0.0).y < -0.8 && sun_way(3.0).y < 0.0 && sun_way(9.0).y > 0.0);
        // Day blue by day, near black at night, reddened at sunset.
        let [r, g, b, _] = sky_color(sun_way(12.0).y).to_srgba().to_f32_array();
        assert!(b > 0.85 && r < 0.65, "{r} {g} {b}");
        let [r, g, b, _] = sky_color(sun_way(0.0).y).to_srgba().to_f32_array();
        assert!(r.max(g).max(b) < 0.06, "{r} {g} {b}");
        let [r, _, b, _] = sky_color(sun_way(18.05).y).to_srgba().to_f32_array();
        assert!(r > b, "dusk {r} {b}");
    }
}
