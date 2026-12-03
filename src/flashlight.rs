//! The flashlight: I turns it on and off. A beam from just beside the eye
//! (from the head, in third person; from the seat, in a vehicle) where the
//! view looks, as bright, as far and as wide as the settings say, casting
//! shadows if they say so. The held weapon is too near it to cast one.
//! Dead, it's out (and I does nothing) until they're back, as it was.

use bevy::prelude::*;

use crate::input::{Action, Keys};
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
/// looks, as the settings have it. Out while the player's dead.
fn shine(
    keys: Keys,
    game: Res<GameState>,
    settings: Res<PlayerSettings>,
    player: Res<Player>,
    mut flashlight: ResMut<Flashlight>,
    mut sfx: ResMut<Sfx>,
    mut lamps: Query<(&mut SpotLight, &mut Transform, &mut Visibility)>,
) {
    if game.playing() && keys.just_pressed(Action::Flashlight) && !player.dead {
        flashlight.on = !flashlight.on;
        sfx.cue(Sound::Flashlight, None, 1.0, if flashlight.on { 1.0 } else { 0.85 });
    }
    let Some(Ok((mut lamp, mut tf, mut visibility))) = flashlight.lamp.map(|e| lamps.get_mut(e)) else { return };
    let lit = flashlight.on && !player.dead;
    visibility.set_if_neq(if lit { Visibility::Inherited } else { Visibility::Hidden });
    if !lit {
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn the_flashlight_is_out_while_the_player_is_dead_and_back_after() {
        let mut w = World::new();
        w.insert_resource(ButtonInput::<KeyCode>::default());
        w.insert_resource(GameState { menu_open: false, ..default() });
        w.insert_resource(PlayerSettings::default());
        w.insert_resource(Player::default());
        w.insert_resource(Sfx::default());
        w.insert_resource(Flashlight { on: true, lamp: None });
        w.run_system_once(setup).unwrap();
        let lamp = w.resource::<Flashlight>().lamp.unwrap();
        let shown = |w: &mut World| {
            w.run_system_once(shine).unwrap();
            *w.get::<Visibility>(lamp).unwrap() != Visibility::Hidden
        };
        assert!(shown(&mut w), "on");
        w.resource_mut::<Player>().dead = true;
        assert!(!shown(&mut w), "dead, and still shining");
        // (I does nothing meanwhile.)
        w.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyI);
        assert!(!shown(&mut w) && w.resource::<Flashlight>().on, "turned off by I while dead");
        w.resource_mut::<ButtonInput<KeyCode>>().clear();
        w.resource_mut::<Player>().dead = false;
        assert!(shown(&mut w), "back, and not on again as it was");
    }
}
