# Sourced by the other tools: where things are, and how to build.
#
# From the environment: CARGO_TARGET_DIR (as cargo reads it, relative to the
# repository; else its target), MAZE_CARGO_CONFIG (a file of cargo settings
# every build's given with --config, relative to the repository, e.g.
# tools/lean.toml) and MAZE_SHOTS (where pictures go; else TARGET/shots).

set -euo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT"
TARGET=$(realpath -m "${CARGO_TARGET_DIR:-target}")
export CARGO_TARGET_DIR=$TARGET
SHOTS=$(realpath -m "${MAZE_SHOTS:-$TARGET/shots}")
CONFIG=()
if [ -n "${MAZE_CARGO_CONFIG:-}" ]; then
    CONFIG=(--config "$(realpath "$MAZE_CARGO_CONFIG")")
fi

# Its own usage: the comment at the top of the script, after the #! line.
usage() {
    sed -n '2,/^$/p' "$0" | sed -E 's/^# ?//'
    exit 2
}

# `cargo SUBCOMMAND ARGS...` in another copy of the source ($1) without
# disturbing this tree's builds. Cargo hashes a package's builds the same
# wherever its source is and judges them fresh by the files' times, so
# another tree's build into the same target would be taken for this one's
# (`cargo build` here would then say it's fresh and leave the other's game
# in place). A setting of its own for the game's packages alone (and the
# worlds' crates, where the tree has them) keeps its builds apart while the
# dependencies' are shared: codegen-units ($2, one number for each kind of
# tree, not 256), which changes nothing they do.
apart() {
    local tree=$1 units=$2 sub=$3
    shift 3
    local own=()
    for p in maze procedural presets; do
        if [ $p = maze ] || [ -d "$tree/crates/$p" ]; then
            own+=(--config "profile.dev.package.$p.codegen-units=$units")
        fi
    done
    (cd "$tree" && cargo "$sub" "${CONFIG[@]}" "${own[@]}" "$@")
}
