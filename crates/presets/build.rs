//! Makes the preset worlds and bakes them (`procedural::baked`), for the
//! crate to keep. Cargo runs it again whenever the generators change, as
//! they're what it's built with.
//!
//! With `MAZE_NO_BAKE` set it bakes none, and the game makes each when it's
//! played, as it used to: quicker to build while working on them.

use std::fmt::Write;
use std::path::PathBuf;

use procedural::Preset;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-env-changed=MAZE_NO_BAKE");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo says where"));
    // (Each preset's key and its baked bytes, for lib.rs to take in.)
    let mut list = String::from("&[\n");
    if std::env::var_os("MAZE_NO_BAKE").is_none() {
        for preset in Preset::ALL.into_iter().filter(|p| p.baked()) {
            let world = preset.generate().unwrap_or_else(|e| panic!("making {}: {e}", preset.name()));
            let bytes = procedural::baked::write(&world).unwrap_or_else(|e| panic!("baking {}: {e}", preset.name()));
            let file = format!("{}.world", preset.key());
            std::fs::write(out.join(&file), bytes).unwrap_or_else(|e| panic!("{file}: {e}"));
            let _ = writeln!(list, "    ({:?}, include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{file}\")) as &[u8]),", preset.key());
        }
    }
    list.push(']');
    std::fs::write(out.join("baked.rs"), list).expect("baked.rs written");
}
