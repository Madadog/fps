#!/usr/bin/env bash
# release.sh [-n] [OUT]: the game built for this machine (cargo's release
# profile, stripped) and packed with assets/ into one archive in OUT (else
# TARGET/dist), to be unpacked and played anywhere:
#   maze-VERSION-linux-x86_64.tar.gz, maze-VERSION-windows-x86_64.zip or
#   maze-VERSION-macos-universal.tar.gz (one program for both of Apple's
#   processors; needs both targets: rustup target add aarch64-apple-darwin
#   x86_64-apple-darwin)
# VERSION is MAZE_VERSION, else what `git describe --tags` says. Prints the
# archive's path.
#   -n  not built again: what the last build left is packed
# On Linux the build needs ALSA's, udev's, X11's and Wayland's headers
# (libasound2-dev libudev-dev libx11-dev libwayland-dev libxkbcommon-dev);
# on Windows, 7z to pack with. .github/workflows/release.yml runs this on
# each of the three for a tag.

# (Not common.sh's: this runs on macOS and Windows too, where realpath has
# no -m.)
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
usage() {
    sed -n '2,/^$/p' "$0" | sed -E 's/^# ?//'
    exit 2
}
build=1
while getopts "nh" flag; do
    case $flag in
        n) build=0 ;;
        *) usage ;;
    esac
done
shift $((OPTIND - 1))
# (Said to cargo outright, as common.sh does: its own settings may have
# builds go somewhere else.)
TARGET=${CARGO_TARGET_DIR:-target}
case $TARGET in
    /* | [A-Za-z]:*) ;;
    *) TARGET=$PWD/$TARGET ;;
esac
export CARGO_TARGET_DIR=$TARGET
OUT=${1:-$TARGET/dist}
version=${MAZE_VERSION:-$(git describe --tags --always --dirty)}
machine=$(uname -m)
[ "$machine" = arm64 ] && machine=aarch64

export CARGO_PROFILE_RELEASE_STRIP=true
case $(uname -s) in
    Linux)
        platform=linux-$machine program=maze
        [ $build = 1 ] && cargo build --release --locked
        built=$TARGET/release/maze
        ;;
    Darwin)
        platform=macos-universal program=maze
        # (As far back as Apple's own processors go.)
        export MACOSX_DEPLOYMENT_TARGET=11.0
        halves=()
        for arch in aarch64 x86_64; do
            [ $build = 1 ] && cargo build --release --locked --target $arch-apple-darwin
            halves+=("$TARGET/$arch-apple-darwin/release/maze")
        done
        built=$TARGET/release/maze-universal
        mkdir -p "$TARGET/release"
        lipo -create -output "$built" "${halves[@]}"
        ;;
    MINGW* | MSYS* | CYGWIN*)
        platform=windows-$machine program=maze.exe
        [ $build = 1 ] && cargo build --release --locked
        built=$TARGET/release/maze.exe
        ;;
    *)
        echo "no release for $(uname -s)" >&2
        exit 1
        ;;
esac
[ -f "$built" ] || { echo "nothing built at $built" >&2; exit 1; }

# One folder in the archive, named as it is: the program, and assets/
# beside it, where the game looks for them.
name=maze-$version-$platform
mkdir -p "$OUT"
OUT=$(cd "$OUT" && pwd)
rm -rf "${OUT:?}/$name"
mkdir "$OUT/$name"
cp "$built" "$OUT/$name/$program"
cp -r assets "$OUT/$name/assets"
cd "$OUT"
if [ $program = maze.exe ]; then
    archive=$name.zip
    rm -f "$archive"
    7z a -bso0 -bsp0 "$archive" "$name"
else
    archive=$name.tar.gz
    tar -czf "$archive" "$name"
fi
rm -rf "$name"
echo "$OUT/$archive"
