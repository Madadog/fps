//! The game in a browser (built for `wasm32-unknown-unknown`, see
//! `tools/web.sh`): what's different there. The browser takes the mouse
//! back from the page at Escape, a key the page may never hear of, so the
//! mouse let go while it was the game's is taken for Escape (the menu
//! opens); and what's kept from one time to the next (the leaderboards) is
//! kept in the browser's own store for the page, there being no files.

use bevy::prelude::*;

use crate::GameState;

pub struct WebPlugin;

impl Plugin for WebPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, let_go.before(crate::global_keys));
    }
}

/// So long after the mouse was let go, an Escape heard is the one that let
/// it go (some browsers pass it on, some don't), and does no more (s).
const HEARD: f32 = 0.3;

/// The mouse was the game's and the browser has let it go while the game
/// still had a use for it: the menu opens, as at Escape.
fn let_go(mut game: ResMut<GameState>, mut keys: ResMut<ButtonInput<KeyCode>>, time: Res<Time<Real>>, (mut held, mut since): (Local<bool>, Local<Option<f32>>)) {
    let holds = web_sys::window().and_then(|w| w.document()).is_some_and(|d| d.pointer_lock_element().is_some());
    let now = time.elapsed_secs();
    if *held && !holds && game.aiming() {
        game.menu_open = true;
        *since = Some(now);
    }
    *held = holds;
    if since.is_some_and(|at| now - at <= HEARD) {
        keys.clear_just_pressed(KeyCode::Escape);
    }
}

fn store() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// What's kept under `key` (none: nothing yet, or the browser keeps nothing).
pub fn kept(key: &str) -> Option<String> {
    store()?.get_item(key).ok()?
}

/// `text` kept under `key` from now on.
pub fn keep(key: &str, text: &str) -> Result<(), String> {
    store().ok_or("the browser keeps nothing for this page")?.set_item(key, text).map_err(|_| "the browser's store is full or shut".to_string())
}

/// The time as a number that's another each time it's asked (ms since 1970).
pub fn now() -> u64 {
    js_sys::Date::now() as u64
}
