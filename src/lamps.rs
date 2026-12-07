//! The lamps inside buildings ([`crate::procedural::lighting`]): their light,
//! baked as the world's made, shown through Bevy's lightmaps on the world's
//! meshes; the "Interior lights" setting ([`PlayerSettings::interior_lights`])
//! scaling it, and the lamps' glow; and a pool of real lights kept on the
//! lamps nearest the camera, lighting what moves (creatures, props,
//! vehicles, the gun in hand) and not the world's faces, lit already. (No
//! shadows: through a wall, they light only what moves on the far side,
//! and only so far off.)

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::procedural::Mat;
use crate::procedural::lighting::{Baked, Lamp};
use crate::{CurrentWorld, Level, MainCamera, MazeAssets, PlayerSettings};

pub struct LampsPlugin;

impl Plugin for LampsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_pool).add_systems(Update, (brightness, pool));
    }
}

/// How many real lights there are for the lamps nearest the camera, how
/// far each lights (m), and how far off a lamp may be to have one.
const POOL: usize = 10;
const REACH: f32 = 9.0;
const NEAR: f32 = 25.0;
/// A lamp stronger than a room's (a hall's, high up and far from the
/// next) lights further, and has a light from further off: as many times
/// as far as it's times as strong, by the square root ([`further`]).
const ROOM: f32 = 2200.0;

/// How many times as far `lamp` lights as a room's does.
fn further(lamp: &Lamp) -> f32 {
    (lamp.power / ROOM).sqrt().max(1.0)
}

/// One of the pool's lights.
#[derive(Component)]
pub(crate) struct Pooled;

/// How far the light of `lamp` reaches (m), as a real light has it.
pub(crate) fn reach(lamp: &Lamp) -> f32 {
    REACH * further(lamp)
}

/// A real light as strong as `lamp`'s baked light (straight below it: see
/// `procedural::lighting`), scaled by the setting `k`: how strong, what
/// colour, and how far it reaches.
pub(crate) fn real(lamp: &Lamp, k: f32) -> (f32, Color, f32) {
    (4.0 * std::f32::consts::PI * std::f32::consts::PI * lamp.power * k, Color::linear_rgb(lamp.color[0], lamp.color[1], lamp.color[2]), reach(lamp))
}

/// The baked atlas as an image to go with [`bevy::pbr::Lightmap`]: packed
/// shared-exponent floats, filtered (each patch has gutters).
pub fn lightmap_image(baked: &Baked) -> Image {
    let data: Vec<u8> = baked.texels.iter().flat_map(|t| t.to_le_bytes()).collect();
    let size = Extent3d { width: baked.width, height: baked.height, depth_or_array_layers: 1 };
    let mut image = Image::new(size, TextureDimension::D2, data, TextureFormat::Rgb9e5Ufloat, RenderAssetUsages::RENDER_WORLD);
    image.sampler = ImageSampler::linear();
    image
}

fn spawn_pool(mut commands: Commands) {
    for _ in 0..POOL {
        commands.spawn((
            Pooled,
            crate::shadows::Shadowless,
            PointLight { intensity: 0.0, range: REACH, shadow_maps_enabled: false, affects_lightmapped_mesh_diffuse: false, ..default() },
            Transform::default(),
            Visibility::Hidden,
        ));
    }
}

/// The setting on the world's materials: the baked light scaled by it, and
/// the lamps' glow (dim, with it at 0).
fn brightness(settings: Res<PlayerSettings>, current: Option<Res<CurrentWorld>>, assets: Option<Res<MazeAssets>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let (Some(current), Some(assets)) = (current, assets) else { return };
    if !settings.is_changed() && !current.is_changed() {
        return;
    }
    let k = settings.interior_lights.max(0.0);
    let glow = if k <= 1.0 { 0.06 + 0.94 * k } else { k };
    for (mat, handle) in Mat::ALL.into_iter().zip(&assets.procedural) {
        let Some(mut m) = materials.get_mut(handle) else { continue };
        match mat {
            Mat::Lamp => m.base_color = Color::linear_rgb(glow, glow, glow),
            _ => m.lightmap_exposure = k,
        }
    }
}

/// The `n` lamps nearest `eye` (no further than [`NEAR`]; a strong one,
/// [`further`]), nearest first: those on other storeys count three times
/// as far up and down.
fn nearest(lamps: &[Lamp], eye: Vec3, n: usize) -> Vec<usize> {
    let mut best: Vec<(f32, usize)> = Vec::with_capacity(n + 1);
    for (k, lamp) in lamps.iter().enumerate() {
        let d = lamp.at - eye;
        let key = d.x * d.x + d.z * d.z + 9.0 * d.y * d.y;
        // (Not one put out: its building's been built again without it.
        // Nor one too far off, as most are: a room's lamp beyond [`NEAR`]
        // is, before anything else is asked of it, being no [`further`]
        // than 1; how much further a strong one counts from is worked out
        // only for those out there.)
        let far = || {
            let near = NEAR * further(lamp);
            key > near * near
        };
        let full = || best.len() == n && best.last().is_some_and(|b| key >= b.0);
        if if key > NEAR * NEAR { lamp.power <= ROOM || full() || far() } else { lamp.power <= 0.0 || full() } {
            continue;
        }
        let at = best.partition_point(|b| b.0 <= key);
        best.insert(at, (key, k));
        best.truncate(n);
    }
    best.into_iter().map(|(_, k)| k).collect()
}

/// The pool's lights on the lamps nearest the camera (those on other
/// storeys counted further), as strong as the lamps' baked light, scaled
/// by the setting; the rest put out.
fn pool(
    settings: Res<PlayerSettings>,
    current: Option<Res<CurrentWorld>>,
    camera: Query<&GlobalTransform, With<MainCamera>>,
    mut lights: Query<(&mut PointLight, &mut Transform, &mut Visibility), With<Pooled>>,
) {
    let lamps = match current.as_deref().map(|c| &c.level) {
        Some(Level::Procedural(w)) if settings.interior_lights > 0.0 => &w.lamps[..],
        _ => &[],
    };
    let Ok(eye) = camera.single().map(|t| t.translation()) else { return };
    let mut chosen = nearest(lamps, eye, POOL).into_iter().map(|k| &lamps[k]);
    for (mut light, mut tf, mut vis) in &mut lights {
        match chosen.next() {
            Some(lamp) => {
                let (intensity, color, range) = real(lamp, settings.interior_lights);
                if light.intensity != intensity || light.color != color || light.range != range {
                    (light.intensity, light.color, light.range) = (intensity, color, range);
                }
                if tf.translation != lamp.at {
                    tf.translation = lamp.at;
                }
                vis.set_if_neq(Visibility::Inherited);
            }
            None => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pool_goes_to_the_nearest_lamps_on_this_storey_first() {
        // Lamps in a row on this storey, 3 m apart, and right overhead on
        // the next one up: those on this one first, nearest first; none
        // too far off.
        let lamp = |x: f32, y: f32| Lamp { at: Vec3::new(x, y, 0.0), color: [1.0; 3], power: 1.0, space: 0 };
        let mut lamps: Vec<Lamp> = (0..12).map(|k| lamp(k as f32 * 3.0, 2.6)).collect();
        lamps.push(lamp(0.5, 5.6));
        let eye = Vec3::new(0.0, 1.6, 0.0);
        assert_eq!(nearest(&lamps, eye, 4), vec![0, 1, 2, 3]);
        let all = nearest(&lamps, eye, 20);
        assert!(all.contains(&12) && all.len() < lamps.len() && !all.contains(&11), "{all:?}");
    }

    #[test]
    fn a_halls_lamps_high_up_light_what_is_on_its_floor() {
        // A hall's lamp 16 m up, as strong as lights 500 m² as a room's
        // lamp lights its 20: it has a light though it's far overhead, one
        // that reaches the floor well to the side; a room's lamp put as
        // high has none.
        let lamp = |power: f32| Lamp { at: Vec3::new(8.0, 16.0, 0.0), color: [1.0; 3], power, space: 0 };
        let eye = Vec3::new(0.0, 1.6, 0.0);
        assert_eq!(nearest(&[lamp(50_000.0)], eye, 4), vec![0]);
        assert!(REACH * further(&lamp(50_000.0)) > 16.0 * 1.5 && further(&lamp(1900.0)) == 1.0);
        assert!(nearest(&[lamp(2200.0)], eye, 4).is_empty());
    }

    #[test]
    fn the_nearest_lamps_are_those_each_weighed_in_full_would_be() {
        // Lamps weak, strong and put out, scattered about near and far (some
        // as far off as counts, to the bit): the same ones chosen, in the
        // same order, as with every one's reach worked out.
        let plain = |lamps: &[Lamp], eye: Vec3, n: usize| {
            let mut all: Vec<(f32, usize)> = Vec::new();
            for (k, lamp) in lamps.iter().enumerate() {
                let d = lamp.at - eye;
                let key = d.x * d.x + d.z * d.z + 9.0 * d.y * d.y;
                let near = NEAR * further(lamp);
                if lamp.power > 0.0 && key <= near * near {
                    all.push((key, k));
                }
            }
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            all.into_iter().take(n).map(|(_, k)| k).collect::<Vec<_>>()
        };
        let mut seed = 7u64;
        let mut random = |n: u32| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as u32 % n
        };
        let (mut weak, mut strong) = (0, 0);
        for round in 0..200 {
            let lamps: Vec<Lamp> = (0..40)
                .map(|_| {
                    let power = [0.0, -1.0, 1.0, 1900.0, ROOM, ROOM * 1.0001, 9000.0, 50_000.0][random(8) as usize];
                    let far = [3.0, 20.0, NEAR, NEAR * 1.0001, 40.0, 90.0][random(6) as usize] + random(1000) as f32 * 0.001 * (round % 2) as f32;
                    let turn = random(628) as f32 * 0.01;
                    Lamp { at: Vec3::new(far * turn.cos(), random(3) as f32 * 2.0, far * turn.sin()), color: [1.0; 3], power, space: 0 }
                })
                .collect();
            let eye = Vec3::new(0.0, random(3) as f32 * 2.0, 0.0);
            for n in [1, 4, POOL, 40] {
                let chosen = nearest(&lamps, eye, n);
                assert_eq!(chosen, plain(&lamps, eye, n), "round {round}, {n}");
                weak += chosen.iter().filter(|&&k| lamps[k].power <= ROOM).count();
                strong += chosen.iter().filter(|&&k| lamps[k].power > ROOM && lamps[k].at.distance(eye) > NEAR).count();
            }
        }
        assert!(weak > 1000 && strong > 1000, "{weak} weak, {strong} strong ones far off");
    }
}
