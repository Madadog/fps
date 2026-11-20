#!/usr/bin/env bash
# Checks that the tests catch a change (a fix undone, say) without touching
# the working tree:
#
#   tools/mutate.sh [-b] FILE OLD NEW [OLD NEW...] [-f FILE OLD NEW...] -- [TEST ARGS...]
#
# Copies the working tree (changes and all) to TARGET/mutate/tree, swaps
# each OLD there for its NEW (OLD must be in its FILE exactly once; -f moves
# on to another file) and runs `cargo test TEST ARGS` in it, its builds
# kept apart from this tree's (see apart in tools/common.sh), and the
# presets not baked into it (MAZE_NO_BAKE) unless -b says to: a change to
# the generators would bake them again for every try, and one that breaks
# them would stop the build before the tests could say so. Prints the
# tests that failed and the totals, then CAUGHT (exit 0: a test failed),
# MISSED (exit 1: they all passed) or NOT TRIED (exit 2: an OLD wasn't there
# just once, or the change didn't build).

source "$(dirname "$0")/common.sh"
bake=
if [ "${1:-}" = -b ]; then
    bake=1
    shift
fi
[ $# -ge 3 ] || usage
swaps=() file=$1
shift
while [ $# -gt 0 ] && [ "$1" != -- ]; do
    if [ "$1" = -f ]; then
        [ $# -ge 2 ] || usage
        file=$2
        shift 2
        continue
    fi
    [ $# -ge 2 ] && [ "$2" != -- ] || usage
    swaps+=("$file" "$1" "$2")
    shift 2
done
[ ${#swaps[@]} -gt 0 ] || usage
[ $# -gt 0 ] && shift

tree=$TARGET/mutate/tree
mkdir -p "$tree"
# (Copied afresh each time, not keeping the files' times, so the build
# can't take the copy for what it built last time.)
rsync -rlpD --delete --exclude=/target --exclude=/.git "$ROOT/" "$tree/"
python3 -I - "$tree" "${swaps[@]}" <<'EOF' || exit 2
import sys
tree, swaps = sys.argv[1], sys.argv[2:]
for k in range(0, len(swaps), 3):
    name, old, new = swaps[k:k + 3]
    path = f'{tree}/{name}'
    text = open(path).read()
    if text.count(old) != 1:
        sys.exit(f'NOT TRIED: {old!r} is in {name} {text.count(old)} times, not once')
    open(path, 'w').write(text.replace(old, new))
EOF

log=$TARGET/mutate/log
set +e
if [ -n "$bake" ]; then
    apart "$tree" 254 test "$@" >"$log" 2>&1
else
    MAZE_NO_BAKE=1 apart "$tree" 254 test "$@" >"$log" 2>&1
fi
status=$?
set -e
grep -E '^test .* FAILED$|^test result:' "$log" || true
grep -E -m 3 'panicked at' -A2 "$log" || true
if grep -qE '^error(\[E[0-9]+\])?:' "$log" && ! grep -q '^test result:' "$log"; then
    grep -E -m 5 '^error' -A6 "$log"
    echo "NOT TRIED: it didn't build (all of it in $log)"
    exit 2
elif [ "$(grep -oE '[0-9]+ passed; [0-9]+ failed' "$log" | awk '{n += $1 + $3} END {print n + 0}')" = 0 ]; then
    echo "NOT TRIED: no test matched"
    exit 2
elif [ $status != 0 ]; then
    echo "CAUGHT"
else
    echo "MISSED: every test passed"
    exit 1
fi
