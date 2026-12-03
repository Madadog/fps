#!/usr/bin/env bash
# web.sh [-p] [-n] [OUT]: the game built for a browser, as a folder to be
# served (OUT, else TARGET/site): the page (web/index.html), assets/, and
# the game twice (maze.js, maze_bg.wasm): in gpu/ drawn with WebGPU, in gl/
# with WebGL 2 for browsers without (the page picks; ?gl or ?gpu on its
# address says which).
#   -p  then published: OUT pushed to origin as the branch gh-pages (all
#       of it, the branch's history not kept), which GitHub Pages serves
#   -n  not built again: OUT as it is (with -p, to publish what was looked at)
# Needs the wasm32-unknown-unknown target (rustup target add ...) and a
# wasm-bindgen of the version Cargo.lock has (cargo install wasm-bindgen-cli
# --version ...). Each build takes ten minutes or so. To look at it:
# python3 -m http.server -d OUT, then the address that prints.

source "$(dirname "$0")/common.sh"
publish=0 build=1
while getopts "pnh" flag; do
    case $flag in
        p) publish=1 ;;
        n) build=0 ;;
        *) usage ;;
    esac
done
shift $((OPTIND - 1))
OUT=$(realpath -m "${1:-$TARGET/site}")

if [ $build = 1 ]; then
    want=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/^version = "\(.*\)"$/\1/p')
    have=$(wasm-bindgen --version 2>/dev/null | awk '{print $2}' || true)
    if [ "$have" != "$want" ]; then
        echo "wasm-bindgen ${have:-is not installed}: the game needs $want (cargo install wasm-bindgen-cli --version $want --locked)" >&2
        exit 1
    fi
    rm -rf "$OUT"
    mkdir -p "$OUT"
    for way in gpu gl; do
        features=()
        [ $way = gpu ] && features=(--features webgpu)
        cargo build "${CONFIG[@]}" --profile web --target wasm32-unknown-unknown "${features[@]}"
        # (Not put through wasm-opt: 133 with -Os makes the file 6% smaller
        # but no smaller as it's sent, compressed, and the WebGL game it
        # leaves can't make its shaders; with --all-features, or from an old
        # one, 112, no browser will start it.)
        wasm-bindgen --target web --no-typescript --out-dir "$OUT/$way" --out-name maze "$TARGET/wasm32-unknown-unknown/web/maze.wasm"
    done
    cp -r assets "$OUT/assets"
    sed "s|/\*GPU_BYTES\*/0|$(stat -c %s "$OUT/gpu/maze_bg.wasm")|; s|/\*GL_BYTES\*/0|$(stat -c %s "$OUT/gl/maze_bg.wasm")|" web/index.html > "$OUT/index.html"
    # (For GitHub Pages: the folder served as it is.)
    touch "$OUT/.nojekyll"
    du -sh "$OUT" "$OUT"/*/maze_bg.wasm
fi

if [ $publish = 1 ]; then
    [ -f "$OUT/index.html" ] || { echo "nothing built in $OUT" >&2; exit 1; }
    origin=$(git remote get-url origin)
    from=$(git rev-parse --short HEAD)
    rm -rf "$OUT/.git"
    git -C "$OUT" init -q -b gh-pages
    git -C "$OUT" add -A
    git -C "$OUT" -c user.name="$(git config user.name)" -c user.email="$(git config user.email)" commit -q -m "The game for a browser, as of $from"
    git -C "$OUT" push -f "$origin" gh-pages
    rm -rf "$OUT/.git"
fi
