# Synthetic worlds

Summary: write a made-up game install, mod archives and an installer package to try the programs on by hand.

`cargo xtask synth <preset>` writes a whole test world made by code: a fake New Vegas-like install, optionally a fake
Fallout 3-like install, mod archives and an installer package. Every byte comes from a seed and made-up names. Nothing
is taken from a game, a mod or the real installer package, so you can run `nvmod`, `lodwright`, `ttwright` and `loot-rs`
on it without owning the game. The rules for game data are in [LEGAL.md](../../LEGAL.md).

## State

Built. Five presets exist. The same generator serves the program tests of `nvdev-systest`.

## How to use it

```sh
cargo xtask synth tiny                      # writes .synth/tiny-1/ in the repository (git ignores it)
cargo xtask synth ttw-demo --seed 7 --out ~/scratch/world
nvmod init --base ~/scratch/world/fnv --instance ~/scratch/inst
```

The presets:

| Preset | What it writes |
| --- | --- |
| `tiny` | One New Vegas-like install, the smallest that runs every program |
| `small` | One install of the next size up |
| `lod-demo` | One install of a larger size, for generating distant land |
| `ttw-demo` | A tiny install of each game and an installer package (`package/synth.mpi`) with an empty `destination/` |
| `mod-stress` | A tiny install and a folder `mods/` of archives: one of each odd kind (plain, wrapped, FOMOD, with masters, zero byte, empty folder, case collision, path escape), a pair that conflict, and 150 filler mods |

Layout of a world: `fnv/` and `fo3/` are installs (an executable and a `Data/` folder), `mods/`, `package/`,
`destination/`, and a marker file `.synth-world` that names the preset and the seed. The task prints one line of counts
per part.

## What happens

- The same preset and seed give the same files.
- The default folder is `.synth/<preset>-<seed>/` at the repository root. `.gitignore` lists `/.synth/`, so a generated
  game-type file cannot be staged, and `guard` and `lint` never see it.
- `--out` names another folder. A folder inside the repository that git does not ignore is refused, and so is a folder
  that already holds files this task did not make. A folder that holds the marker is cleared first, so no stale file stays.
- An unknown preset prints the list of presets and exits non-zero.
- The task runs the example `synth` of `nvdev-synth` through Cargo, so the first run builds it.

## Limits and known faults

- The worlds show nothing about how real mods or real game files behave: odd encodings, huge sizes and quirks of the
  original data stay with the [real-file lane](game-data-lane.md).
- The large size class (150 mods and 150 filler plugins, a 32 MiB archive) runs in tests only when `NVDEV_SYNTH_LARGE`
  is set. No preset writes it.
- There is no `--size` option: a preset fixes the size.

## Where it lives

- Task: `xtask/src/synth.rs`. Crate: [`nvdev-synth`](../../crates/nvdev-synth/) (modules `preset`, `mods`, `ttw`, `loot`,
  `builder`, `write`). Component: [nvdev](../components/nvdev.md); the test levels are in
  [docs/testing.md](../testing.md#synthetic-worlds).
- Tests: unit tests in the crate and in `xtask/src/synth.rs`; program tests in `crates/nvdev-systest/tests/`
  (`lodwright_synthetic.rs`, `loot_synthetic.rs`, `nvmod_synthetic.rs`, `raul_synthetic.rs`, `ttwright_synthetic.rs`);
  `xtask/tests/synth_in_repo.rs` runs the guard over a world in the default folder.
