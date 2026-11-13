//! The flashlight: I turns it on and off. A beam from just beside the eye
//! (from the head, in third person; from the seat, in a vehicle) where the
//! view looks, as bright, as far and as wide as the settings say, casting
//! shadows if they say so. The held weapon is too near it to cast one.

use bevy::prelude::*;

use crate::combat::WeaponSet;
use crate::player::Player;
use crate::sfx::{Sfx, Sound};
use crate::{GameState, PlayerSettings};

/// Where the beam comes from, from the eye, in the view's frame: a little
/// to the right and down, as if held (so its shadows show).
const HELD: Vec3 = Vec3::new(0.18, -0.16, -0.05);
/// In third person, from the head.
const WORN: Vec3 = Vec3::new(0.12, 0.1, -0.15);
/// Nothing nearer the lamp than this casts a shadow (m): not the weapon in
/// hand, nor the head it's on.
const CLEAR: f32 = 0.6;

#[derive(Resource, Default)]
pub struct Flashlight {
    pub on: bool,
    lamp: Option<Entity>,
}

pub struct FlashlightPlugin;

impl Plugin for FlashlightPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Flashlight>().add_systems(Startup, setup).add_systems(Update, shine.after(WeaponSet));
    }
}

/// The flashlight's lamp (its shadows are its own setting's).
#[derive(Component)]
pub struct Lamp;

fn setup(mut commands: Commands, mut flashlight: ResMut<Flashlight>) {
    let lamp = SpotLight { intensity: 0.0, color: Color::srgb(1.0, 0.95, 0.85), shadow_map_near_z: CLEAR, ..default() };
    flashlight.lamp = Some(commands.spawn((Lamp, lamp, Transform::default(), Visibility::Hidden)).id());
}

/// I turns it on and off; it goes where the eye does and looks where it
/// looks, as the settings have it.
fn shine(
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    mut flashlight: ResMut<Flashlight>,
    mut sfx: ResMut<Sfx>,
    mut lamps: Query<(&mut SpotLight, &mut Transform, &mut Visibility)>,
) {
    if game.playing() && keys.just_pressed(KeyCode::KeyI) {
        flashlight.on = !flashlight.on;
        sfx.cue(Sound::Flashlight, None, 1.0, if flashlight.on { 1.0 } else { 0.85 });
    }
    let Some(Ok((mut lamp, mut tf, mut visibility))) = flashlight.lamp.map(|e| lamps.get_mut(e)) else { return };
    visibility.set_if_neq(if flashlight.on { Visibility::Inherited } else { Visibility::Hidden });
    if !flashlight.on {
        return;
    }
    let look = player.look_rotation();
    let from = if player.third_person || player.puppet { WORN } else { HELD };
    *tf = Transform::from_translation(player.eye() + look * from).with_rotation(look);
    let outer = (settings.flashlight_beam.clamp(2.0, 170.0) * 0.5).to_radians();
    lamp.intensity = settings.flashlight_power;
    lamp.range = settings.flashlight_range;
    (lamp.outer_angle, lamp.inner_angle) = (outer, outer * 0.6);
    lamp.shadow_maps_enabled = settings.flashlight_shadows;
}
