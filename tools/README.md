# Tools for checking work

Each script's usage is the comment at its top (run it with no arguments to
see it).

- `shot.sh NAME "PRESET"`: builds the game and runs the scripted-screenshot
  harness (keys at the top of `src/debug.rs`), printing its log lines.
- `compare.sh [-r REV] [-k CAM] [-c CROP] NAME "PRESET"`: the same preset on
  the game as of a commit and as it is now, tiled into one picture.
- `tile.py OUT COLUMNS CROP PICTURE...`: pictures cropped alike and tiled.
- `mutate.sh FILE OLD NEW -- TEST ARGS`: checks the tests catch a change,
  made in a copy of the tree (never the working tree).
- `lean.toml`: cargo settings for smaller builds (`--config tools/lean.toml`).

And some that make things rather than check them: `decals.py` makes the
pictures in `assets/decals` that it has recipes for (the marks blades leave),
`sprites.py DIR` the creatures' flat pictures it has recipes for (the
stalker's, into `assets/entities`),
`spawner.py` the spawn tool's pictures (in hand, into `assets/fps`, and to
pick up, into `assets/pickups`), `charges.py` the demolition charges',
likewise, `icons.py` the building tools' icons (into `assets/icons`),
and `sfx.py [NAME...]` makes
the sounds in `assets/sfx` that it has recipes for (the same each time).

And one that builds the game for a browser: `web.sh [-p] [OUT]` makes a
folder to be served (the page from `web/index.html`, `assets`, and the game
built twice with the `web` profile: drawn with WebGPU, and with WebGL 2 for
browsers without it, where there's one light's shadows on the sun's and one
lamp's at most); `-p` pushes it to the `gh-pages` branch, which GitHub Pages
serves (https://madadog.github.io/fps/). What's different in a browser is in
`src/web.rs` and `procedural::threads` (there are no threads: what's done on
one elsewhere is done there and then).

And one that packs it to be given out: `release.sh [OUT]` builds the game
for the machine it's run on (Linux, Windows or macOS) and leaves one archive,
the program with `assets` beside it.

Both are run on GitHub (`.github/workflows`): `web.yml` builds and publishes
the browser's game whenever master's pushed, and `release.yml` makes a
release with the three archives for a pushed tag that begins with `v`
(`git tag v0.1.0 && git push origin v0.1.0`).

The scripts take these from the environment:

- `CARGO_TARGET_DIR`: where cargo builds (else `target`). Pictures go in its
  `shots` unless `MAZE_SHOTS` says where.
- `MAZE_CARGO_CONFIG`: a file of cargo settings every build is given, such as
  `tools/lean.toml`.

In the game's code, `crate::probe!("tag", "...")` prints a line when
`MAZE_PROBE` names its tag (see `src/probe.rs`).

And one for building: with `MAZE_NO_BAKE` set, the preset worlds aren't baked
into the game as it's built (see `crates/presets/build.rs`); it makes them
when they're played instead. `mutate.sh` sets it (unless given `-b`).

**Building another copy of the source into the same target is a trap.** Cargo
hashes this workspace's builds the same wherever its source is, and judges
them fresh by file times. So after a build from another tree, `cargo build`
here says it's fresh and leaves the other tree's game in place. `compare.sh`
and `mutate.sh` avoid this by giving their trees' builds a setting of their
own (see `apart` in `common.sh`). Do the same for any build from a worktree or
copy, or `cargo clean -p maze -p procedural -p presets` after one.
