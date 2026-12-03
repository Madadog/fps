//! The preset worlds, made and baked as the game was built (see build.rs),
//! for the game to read when one's played rather than make it all over
//! again.

/// A preset's baked bytes, by its key (`procedural::Preset::key`), for
/// `procedural::baked::read`: none if the build was told not to bake them
/// (`MAZE_NO_BAKE`).
pub fn get(key: &str) -> Option<&'static [u8]> {
    BAKED.iter().find(|(k, _)| *k == key).map(|(_, bytes)| *bytes)
}

const BAKED: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/baked.rs"));

#[cfg(test)]
mod tests {
    use super::*;
    use procedural::{Preset, World};

    #[test]
    fn every_preset_is_baked_as_the_code_makes_it() {
        if option_env!("MAZE_NO_BAKE").is_some() {
            assert!(BAKED.is_empty());
            return;
        }
        for preset in Preset::ALL.into_iter().filter(|p| p.baked()) {
            let baked = get(preset.key()).unwrap_or_else(|| panic!("{} isn't baked", preset.name()));
            let world = procedural::baked::read(baked).unwrap_or_else(|e| panic!("{}: {e}", preset.name()));
            assert!(world.nav.path(world.start, world.goal).len() > 1, "{}", preset.name());
        }
        // The valley (quick to make) baked just as it's made now, but for
        // how long its light took to bake, which it keeps.
        let bake = |mut w: World| {
            if let Some(light) = &mut w.lightmap {
                light.ms = 0.0;
            }
            procedural::baked::write(&w).unwrap()
        };
        let baked = procedural::baked::read(get("valley").unwrap()).unwrap();
        assert!(bake(baked) == bake(Preset::Valley.generate().unwrap()));
    }
}

