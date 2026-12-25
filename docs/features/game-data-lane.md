# The real-file lane

Summary: run every reader of game files on your own game install, and get counts and no content.

`cargo xtask game-data` is test level T3. It runs the readers of this repository (archives, plugins, programs,
file precedence, records, script bytecode, meshes and textures) over the game files you own, on your machine. It tells
you counts and kinds of failure. It never prints or keeps a byte of a game file. A change that ports, merges or alters a
reader of game files lands only after this lane passed on a machine that has the game
([ADR 0026](../adr/0026-test-homes-and-cheap-gates.md)).

## State

Built. Eleven test files in the root workspace make up the lane. It needs a real install, so CI does not run it on a pull
request; it runs on machines that have the game.

## How to use it

```sh
export NVENGINE_GAME_DATA=~/path/to/the/game/Data         # required
export NVENGINE_GAME_DATA_FO3=~/path/to/fallout3/Data     # optional
export NVENGINE_GAME_DATA_MODS=~/path/to/instance/mods     # optional: the mods folder of an Instance
cargo xtask game-data --report ~/scratch/report
cargo xtask game-data -- -E 'test(archive)'               # words after -- go to nextest
```

Variables: `NVENGINE_GAME_DATA` (the data folder, required), `NVENGINE_GAME_DATA_FO3`, `NVENGINE_GAME_DATA_MODS` (the `mods` folder
of an Instance, one sub-folder per mod, each searched recursively, no links followed, folders starting with a dot
skipped; unset or holding no mod folder, the mod checks skip with a message that names the variable and no path), `NVENGINE_GAME_DATA_REPORT` (the report folder).
The task sets `NVENGINE_GAME_DATA_REQUIRED=1` itself.

## What happens

- The task checks that the required folder is set and is a folder, and that an optional one that is set is a folder.
  Otherwise it stops with a message that names the variable and no path.
- It finds every crate with a `tests/game_data*.rs` file and runs `cargo nextest run --profile game-data --no-fail-fast`
  on them. The profile runs only tests with `game_data` in the name, one at a time.
- A file that fails is recorded and the test fails at its end, with the count per kind of error. Each test also has a
  floor of files, so an empty or wrong folder cannot pass. An empty file is a failure of its own.
- The report folder holds `summary.txt` (counts only, which roots ran, time, and peak memory where the platform's
  `time` program reports it) and the private per-test files. Old files of the lane in that folder are cleared first.
- A report folder inside the repository is refused. The default is a folder in the system temp directory.
- A test run without the lane (an ordinary `cargo nextest run`) prints why and returns when the variable is not set.
- Known broken files of the game are listed by class and count in `crates/nvdata-testkit/game-data-expected.tsv`: the
  lane allows exactly that many failures of that kind.
- A finding becomes a unit test on a generated fixture in the reader's crate; the steps are in
  [docs/testing.md](../testing.md#the-game-data-lane).
- The task exits non-zero when any test fails, or when no crate has a game-data test.

## Limits and known faults

- It needs your own game files; nothing here supplies them.
- It prints counts, kinds, sizes and times. The name of a file goes nowhere, not even into the private report. To find
  the file that failed, look in the private report for its folder (`game`, `fo3` or `mods`) and its size in bytes, and
  search your own folder for a file of that size.
- When a reader panics, the lane prints the line of code and not the text of the panic, which could quote the file.
- The script decoder runs with an empty function table, so every call counts as an opcode not in the table
  (`game_data_script_decode.rs`).
- The test-file table in `docs/testing.md` lists every `tests/game_data*.rs` file; `cargo xtask game-data` runs the
  crates that have one.

## Where it lives

- Task: `xtask/src/game_data.rs`. Nextest profile `game-data` in `.config/nextest.toml`. Helper:
  `nvdata_testkit::game_data` in [`nvdata-testkit`](../../crates/nvdata-testkit/).
- Test files: `crates/nvdata-bsa/tests/game_data_archives.rs`, `crates/nvdata-esm/tests/game_data_plugins.rs`,
  `crates/nvdata-pe/tests/game_data_executables.rs`, `crates/nvdata-vfs/tests/game_data_precedence.rs` and ten in
  `crates/nvdev-systest/tests/` (`assets`, `load_order`, `lodwright_plugins`, `loot_plugins`, `observed_archives`,
  `observed_plugins`, `observed_textures`, `records`, `script_decode`, `ttwright_archives`). The three observed files
  count what the specs in `specs/observations/` claim and print numbers only.
- Components: [nvdata](../components/nvdata.md), [nvdev](../components/nvdev.md). The rules for game data are in
  [LEGAL.md](../../LEGAL.md). The unit tests of the task are in `xtask/src/game_data.rs`.
- Fixtures without a game: [synthetic worlds](synthetic-worlds.md).
