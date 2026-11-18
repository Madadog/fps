//! Probes: lines printed from deep in the game's workings while looking into
//! how something behaves, each under a tag, those of the tags `MAZE_PROBE`
//! names (comma-separated, or `all`) printed to stderr, in tests and in the
//! game itself (the harness's runs too), in debug builds:
//!
//! ```ignore
//! crate::probe!("tread", "foot {k} pace {pace:.2} room {room:.2}");
//! ```
//!
//! `MAZE_PROBE=tread cargo test the_arthropods -- --nocapture` then shows
//! them, each line starting `[tread]`. Off, a probe costs a check of a flag;
//! in a release build it's gone (what it prints is still checked, so it
//! can't go stale unnoticed, and the names it uses count as used).

use std::sync::OnceLock;

/// The tags `MAZE_PROBE` names (read once).
fn tags() -> &'static [String] {
    static TAGS: OnceLock<Vec<String>> = OnceLock::new();
    TAGS.get_or_init(|| read(&std::env::var("MAZE_PROBE").unwrap_or_default()))
}

/// The tags in a comma-separated list.
fn read(list: &str) -> Vec<String> {
    list.split(',').map(str::trim).filter(|t| !t.is_empty()).map(str::to_string).collect()
}

/// Whether `tags` asks for those tagged `tag`.
fn wanted(tags: &[String], tag: &str) -> bool {
    tags.iter().any(|t| t == tag || t == "all")
}

/// Whether probes tagged `tag` are to print (see [`probe!`]). (Only probes
/// call it, and there may be none in the game at a time.)
#[allow(dead_code)]
pub fn on(tag: &str) -> bool {
    wanted(tags(), tag)
}

/// Prints a line (formatted as `eprintln!`'s are) tagged `tag`, if
/// `MAZE_PROBE` asks for it, in a debug build: see [`crate::probe`].
#[macro_export]
macro_rules! probe {
    ($tag:literal, $($arg:tt)+) => {
        if cfg!(debug_assertions) && $crate::probe::on($tag) {
            eprintln!("[{}] {}", $tag, format_args!($($arg)+));
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probes_print_only_what_is_asked_for() {
        let tags = read(" tread,swing ,,");
        assert_eq!(tags, ["tread", "swing"]);
        assert!(wanted(&tags, "tread") && wanted(&tags, "swing") && !wanted(&tags, "hang"));
        assert!(wanted(&read("all"), "hang") && !wanted(&read(""), "hang"));
        // (It's written as it's used, and fine off.)
        let k = 3;
        crate::probe!("a-tag-no-one-asks-for", "foot {k} pace {:.2}", 0.5);
    }
}
