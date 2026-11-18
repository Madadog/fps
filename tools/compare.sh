#!/usr/bin/env bash
# Pictures of the game as of a commit and as it is now, side by side:
#
#   tools/compare.sh [-r REV] [-k CAM] [-c CROP] [-w COLUMNS] NAME "PRESET"
#
# Runs PRESET (see tools/shot.sh) on the game as of REV (a commit, HEAD
# unless given), as NAME_was, and as it is now (the working tree, changes
# and all), as NAME_now, printing each run's log lines. Then tiles the
# pictures from CAM (a cam.NAME of the preset; the main view unless given),
# cropped to CROP (x0,y0,x1,y1 as shares of a picture; all of it unless
# given), COLUMNS a row (as many as there are frames, up to 6, unless
# given): REV's above, now's below, frame by frame, into
# MAZE_SHOTS/NAME_compare.png.
#
# REV's game is built once, in a scratch worktree whose builds are kept
# apart from this tree's (see apart in tools/common.sh), and kept as
# TARGET/compare/maze-COMMIT.

source "$(dirname "$0")/common.sh"
rev=HEAD cam= crop=0,0,1,1 cols=
while getopts "r:k:c:w:" o; do
    case $o in
        r) rev=$OPTARG ;;
        k) cam=$OPTARG ;;
        c) crop=$OPTARG ;;
        w) cols=$OPTARG ;;
        *) usage ;;
    esac
done
shift $((OPTIND - 1))
[ $# -eq 2 ] || usage
name=$1 preset=$2

commit=$(git rev-parse --verify "$rev^{commit}")
was=$TARGET/compare/maze-$commit
if [ ! -x "$was" ]; then
    tree=$TARGET/compare/tree
    mkdir -p "$TARGET/compare"
    git worktree remove --force "$tree" 2>/dev/null || rm -rf "$tree"
    git worktree prune
    git worktree add -q --detach "$tree" "$commit"
    trap 'git worktree remove --force "$tree"; git worktree prune' EXIT
    echo "building $(git log --oneline -1 "$commit")"
    apart "$tree" 255 build -q
    cp "$TARGET/debug/maze" "$was.part" && mv "$was.part" "$was"
fi
# (This tree's build last, so TARGET/debug/maze is its game again.)
cargo build -q "${CONFIG[@]}"

"$ROOT/tools/shot.sh" -b "$was" "${name}_was" "$preset" | sed 's/^/was  /' || echo "was  (the run failed)"
"$ROOT/tools/shot.sh" -b "$TARGET/debug/maze" "${name}_now" "$preset" | sed 's/^/now  /' || echo "now  (the run failed)"

# The pictures of each, in frame order (one with no frame if only one).
shopt -s nullglob
pictures() {
    local stem=$SHOTS/${name}_$1${cam:+_$cam}
    local many=("$stem"_[0-9]*.png)
    if [ ${#many[@]} -gt 0 ]; then printf '%s\n' "${many[@]}" | sort -V; elif [ -e "$stem.png" ]; then echo "$stem.png"; fi
}
mapfile -t before < <(pictures was)
mapfile -t after < <(pictures now)
if [ ${#before[@]} = 0 ] || [ ${#after[@]} = 0 ]; then
    echo "no pictures to compare${cam:+ from camera $cam}"
    exit 1
fi
n=${#before[@]}
cols=${cols:-$((n < 6 ? n : 6))}
# (Now's start on a row of their own.)
while [ $((${#before[@]} % cols)) != 0 ]; do before+=(-); done
python3 -I "$ROOT/tools/tile.py" "$SHOTS/${name}_compare.png" "$cols" "$crop" "${before[@]}" "${after[@]}"
