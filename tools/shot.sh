#!/usr/bin/env bash
# Runs the game's scripted-screenshot harness (src/debug.rs) on a preset:
#
#   tools/shot.sh [-n] [-b GAME] [-t SECONDS] NAME "PRESET"
#
# Builds the game first, so the pictures are of the code as it is (`cargo
# test` doesn't build it), unless -n says not to or -b gives the GAME to
# run (a binary, such as those tools/compare.sh keeps). Saves the pictures
# in MAZE_SHOTS (see tools/common.sh) as NAME.png, NAME_FRAME.png,
# NAME_CAM_FRAME.png..., clearing that NAME's old ones first. Prints the
# log's lines for each picture and each frame `log=` asks for (`fields=`
# picks what they say), the harness's notes, the game's warnings, the
# lines of the probes MAZE_PROBE names (see src/probe.rs) and any panic;
# then how many pictures were saved. A run is stopped after SECONDS
# (300 unless -t says).

source "$(dirname "$0")/common.sh"
build=1 game=$TARGET/debug/maze seconds=300
while getopts "nb:t:" o; do
    case $o in
        n) build=0 ;;
        b) game=$(realpath "$OPTARG") build=0 ;;
        t) seconds=$OPTARG ;;
        *) usage ;;
    esac
done
shift $((OPTIND - 1))
[ $# -eq 2 ] || usage
name=$1 preset=$2

if [ $build = 1 ]; then
    cargo build -q "${CONFIG[@]}"
fi
mkdir -p "$SHOTS"
# (That NAME's pictures: the main view's and each camera's.)
shopt -s nullglob
cams=$(grep -oE '(^| )cam\.[^= ]+=' <<<"$preset" | sed -E 's/^ ?cam\.//; s/=$//' || true)
pictures() {
    local f cam
    for f in "$SHOTS/$name.png" "$SHOTS/${name}"_[0-9]*.png; do echo "$f"; done
    for cam in $cams; do
        for f in "$SHOTS/${name}_$cam.png" "$SHOTS/${name}_${cam}"_[0-9]*.png; do echo "$f"; done
    done
}
pictures | xargs -r -d '\n' rm -f

set +e
BEVY_ASSET_ROOT=$ROOT MAZE_SCREENSHOT=$SHOTS/$name.png MAZE_PRESET=$preset NO_COLOR=1 timeout "$seconds" "$game" 2>&1 |
    sed -u 's/\x1b\[[0-9;]*m//g' |
    grep -E --line-buffered ' INFO maze::debug: | (WARN|ERROR) maze|panicked|^thread |^error|^\[[a-z0-9_-]+\] ' |
    sed -E "s/^[0-9]{4}-[^ ]+ +//; s/^INFO maze::debug: //; s#$SHOTS/##g"
status=${PIPESTATUS[0]}
set -e

echo "saved $(pictures | xargs -r -d '\n' ls 2>/dev/null | wc -l) picture(s) as $SHOTS/$name*.png"
if [ "$status" = 124 ]; then
    echo "stopped after $seconds s"
fi
exit "$status"
