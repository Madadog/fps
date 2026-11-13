//! Shadows, as the settings have them: the sun's (the moon's by night) in
//! open worlds, out to so far from the eye, in so many cascades (nearer
//! ones sharper), on a map so big, softened or sharp; and, if they say so,
//! the lamps' too (the light behind the eye, the goal's, creatures' and
//! vehicles' lamps, blasts'). Enclosed mazes are lit by a fixed light for
//! their faces' shading alone: it casts none (they'd be black inside).
//! The flashlight has its own setting ([`crate::flashlight`]).
//!
//! Nothing hung in front of the eye (the weapon in hand, the arm) casts
//! one, nor the sky's sun, moon and stars, nor what flies off a blast.

use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, ShadowFilteringMethod};
use bevy::prelude::*;

use crate::{CurrentWorld, MainCamera, PlayerSettings, Sun};

/// The shadow map sizes offered (texels across).
pub const MAP_SIZES: [usize; 3] = [1024, 2048, 4096];

pub struct ShadowsPlugin;

impl Plugin for ShadowsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (cast, lamps, uncast));
    }
}

/// The sun's (and moon's) shadows, and the camera's filtering, as the
/// settings say.
#[allow(clippy::too_many_arguments)]
fn cast(
    mut commands: Commands,
    settings: Res<PlayerSettings>,
    current: Option<Res<CurrentWorld>>,
    mut map: ResMut<DirectionalLightShadowMap>,
    mut sun: Query<(Entity, &mut DirectionalLight), With<Sun>>,
    camera: Query<Entity, With<MainCamera>>,
    mut point: Query<&mut PointLight>,
    mut spot: Query<&mut SpotLight, Without<crate::flashlight::Lamp>>,
) {
    // (Only when the settings or the world change.)
    if !settings.is_changed() && !current.as_ref().is_some_and(|c| c.is_changed()) {
        return;
    }
    let open = current.is_some_and(|c| !c.settings.enclosed());
    let size = MAP_SIZES[settings.shadow_quality.min(MAP_SIZES.len() - 1)];
    if map.size != size {
        map.size = size;
    }
    for (e, mut light) in &mut sun {
        light.shadow_maps_enabled = settings.shadows && open;
        let far = settings.shadow_distance.clamp(10.0, 1000.0);
        let cascades = settings.shadow_cascades.clamp(1, 4) as usize;
        // (The first cascade a few metres out, so what's near is sharpest.)
        let first = if cascades == 1 { far } else { (far / 8.0).clamp(4.0, far) };
        let config = CascadeShadowConfigBuilder { num_cascades: cascades, minimum_distance: 0.1, maximum_distance: far, first_cascade_far_bound: first, overlap_proportion: 0.2 };
        commands.entity(e).insert(config.build());
    }
    let filter = if settings.soft_shadows { ShadowFilteringMethod::Gaussian } else { ShadowFilteringMethod::Hardware2x2 };
    for e in &camera {
        commands.entity(e).insert(filter);
    }
    for mut light in &mut point {
        light.shadow_maps_enabled = settings.lamp_shadows;
    }
    for mut light in &mut spot {
        light.shadow_maps_enabled = settings.lamp_shadows;
    }
}

/// Lamps lit since (a blast's flash, a vehicle's headlights) cast shadows
/// as the settings say.
fn lamps(settings: Res<PlayerSettings>, mut point: Query<&mut PointLight, Added<PointLight>>, mut spot: Query<&mut SpotLight, (Added<SpotLight>, Without<crate::flashlight::Lamp>)>) {
    for mut light in &mut point {
        light.shadow_maps_enabled = settings.lamp_shadows;
    }
    for mut light in &mut spot {
        light.shadow_maps_enabled = settings.lamp_shadows;
    }
}

/// What's hung off the camera (seen up close in first person) casts no
/// shadow: it'd fall across the view from right in front of the eye.
fn uncast(
    mut commands: Commands,
    fresh: Query<Entity, (Added<Mesh3d>, Without<NotShadowCaster>)>,
    parents: Query<&ChildOf>,
    camera: Query<(), With<MainCamera>>,
) {
    for e in &fresh {
        if parents.iter_ancestors(e).any(|a| camera.contains(a)) {
            commands.entity(e).insert(NotShadowCaster);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_offer_the_map_sizes() {
        let s = PlayerSettings::default();
        assert!(s.shadow_quality < MAP_SIZES.len());
        assert!(s.shadow_cascades >= 1 && s.shadow_cascades <= 4);
    }
}
