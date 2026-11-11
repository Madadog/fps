//! The player as a sprite, seen in third person when the creatures are
//! sprites too (3D models off): from behind, in front or from the side,
//! whichever way the body faces the camera (turned about when it faces
//! left), stepping as it walks, arms up off the ground, red for a moment
//! when hurt. In a vehicle the 3D body stays, sitting in its seat.

use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;

use crate::combat::Combat;
use crate::player::{EYE, MoveMode, Player, PlayerSet};
use crate::{GameState, MainCamera};

/// How tall the picture is (m): as a walker's, the body's height and a bit.
const SIZE: f32 = 1.8;
/// How far it goes for each step shown (m).
const STRIDE: f32 = 0.85;

/// Which way it's seen from, in the order of the pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    Front,
    Back,
    Side,
}

#[derive(Component)]
struct PlayerSprite {
    /// Per view: two of walking and one in the air; plain, and hurt.
    looks: [[Handle<StandardMaterial>; 3]; 3],
    hurt: [[Handle<StandardMaterial>; 3]; 3],
    walked: f32,
}

pub struct PlayerSpritePlugin;

impl Plugin for PlayerSpritePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load).add_systems(Update, show.after(PlayerSet));
    }
}

fn load(mut commands: Commands, server: Res<AssetServer>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut look = |view: &str, frame: &str, tint: Color| {
        let nearest = |s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest();
        let image: Handle<Image> = server.load_builder().with_settings(nearest).load(format!("entities/player_{view}_{frame}.png"));
        materials.add(StandardMaterial {
            base_color: tint,
            base_color_texture: Some(image),
            alpha_mode: AlphaMode::Mask(0.5),
            unlit: true,
            double_sided: true,
            cull_mode: None,
            ..default()
        })
    };
    let views = ["front", "back", "side"];
    let frames = ["1", "2", "air"];
    let looks = views.map(|v| frames.map(|f| look(v, f, Color::WHITE)));
    let hurt = views.map(|v| frames.map(|f| look(v, f, Color::srgb(1.0, 0.35, 0.35))));
    let quad = meshes.add(Rectangle::new(SIZE, SIZE));
    // Always there, tiny when not seen: a picture shown only now and then
    // can miss its first frames while it gets ready to draw.
    commands.spawn((
        PlayerSprite { looks: looks.clone(), hurt, walked: 0.0 },
        Mesh3d(quad),
        MeshMaterial3d(looks[0][0].clone()),
        Transform::from_scale(Vec3::splat(1e-4)),
    ));
}

/// Which way the body is seen from the camera: from behind when it faces
/// the way the camera looks, in front when it faces the camera, from the
/// side between (true: facing left as seen, so turned about).
fn view(heading: f32, camera_yaw: f32) -> (View, bool) {
    let off = (heading - camera_yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    match off.abs() {
        a if a < std::f32::consts::FRAC_PI_4 => (View::Back, false),
        a if a > 3.0 * std::f32::consts::FRAC_PI_4 => (View::Front, false),
        // Turned left of the way the camera looks: facing left on screen.
        _ => (View::Side, off > 0.0),
    }
}

fn show(
    time: Res<Time>,
    game: Res<GameState>,
    player: Res<Player>,
    combat: Res<Combat>,
    cameras: Query<&Transform, (With<MainCamera>, Without<PlayerSprite>)>,
    mut sprites: Query<(&mut PlayerSprite, &mut Transform, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let (Ok(camera), Ok((mut sprite, mut tf, mut material))) = (cameras.single(), sprites.single_mut()) else { return };
    // (Driving a creature, the body left standing shows too.)
    let seen = (player.third_person || player.puppet) && player.boom > 0.6 && !game.models && player.seat.is_none();
    if !seen {
        tf.scale = Vec3::splat(1e-4);
        return;
    }
    let (yaw, _, _) = camera.rotation.to_euler(EulerRot::YXZ);
    let (view, flip) = view(player.heading, yaw);
    let speed = Vec2::new(player.vel.x, player.vel.z).length();
    if game.playing() {
        sprite.walked += speed * time.delta_secs();
    }
    let air = player.mode != MoveMode::Walk || !(player.grounded || player.hover.is_some()) || player.swimming;
    let frame = match (air, player.striding()) {
        (true, _) => 2,
        (false, true) => (sprite.walked / STRIDE) as usize % 2,
        (false, false) => 0,
    };
    let looks = if combat.flash > 0.25 { &sprite.hurt } else { &sprite.looks };
    let look = &looks[view as usize][frame];
    if material.0 != *look {
        material.0 = look.clone();
    }
    // Standing on its feet where the body's middle is (the eye, flying).
    let middle = if player.mode == MoveMode::Walk { player.pos } else { player.pos - Vec3::Y * EYE };
    tf.translation = middle + Vec3::Y * 0.03;
    tf.rotation = Quat::from_rotation_y(yaw);
    tf.scale = Vec3::new(if flip { -1.0 } else { 1.0 }, 1.0, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seen_from_behind_in_front_or_the_side() {
        // Facing the way the camera looks: its back.
        assert_eq!(view(0.3, 0.2), (View::Back, false));
        // Facing the camera: its front, whichever way round.
        assert_eq!(view(3.0, -0.1), (View::Front, false));
        assert_eq!(view(-3.0, 0.1), (View::Front, false));
        // Turned left (yaw grows to the left) of where the camera looks: it
        // faces left on screen, so it's turned about; right, it isn't.
        assert_eq!(view(1.5, 0.0), (View::Side, true));
        assert_eq!(view(-1.5, 0.0), (View::Side, false));
        // Every picture is there.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/entities");
        for v in ["front", "back", "side"] {
            for f in ["1", "2", "air"] {
                assert!(dir.join(format!("player_{v}_{f}.png")).is_file(), "no picture of the player {v} {f}");
            }
        }
    }
}
