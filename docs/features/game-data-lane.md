# The real-file lane

Summary: see how far the engine gets with every file of your own games, and run every reader on them; you get counts and no content.

`cargo xtask game-data` is test level T3. It runs the readers of this repository (archives, plugins, programs, file
precedence, records, script bytecode, meshes, textures, menus, faces and trees) over the game files you own, on your machine.
It tells you counts and kinds of failure. It never prints or keeps a byte of a game file. A change that ports, merges or
alters a reader of game files lands only after this lane passed on a machine that has the game
([ADR 0026](../adr/0026-test-homes-and-cheap-gates.md)).

## State

Built. Sixteen test files in the root workspace and one in the engine workspace make up the lane. It needs a real install,
so CI does not run it on a pull request; it runs on machines that have the game.

## How to make a report that you can send

You need [Git](https://git-scm.com), [Rust](https://rustup.rs) and, on Windows, the C++ build tools that the installer of
Rust offers. In a terminal (PowerShell on Windows):

```sh
git clone https://github.com/JorisJonkers-dev/rauls-toolbox
cd rauls-toolbox
cargo xtask game-data --table --game "/path/to/Fallout New Vegas" --fo3 "/path/to/Fallout 3 goty"
```

On Windows the last line has the paths of your games, for example
`--game "C:\Program Files (x86)\Steam\steamapps\common\Fallout New Vegas"`. Leave out `--fo3 …` when you have no Fallout 3,
and add `--mods "<folder of an Instance>"` to have its mods counted too. **Send the file `report.md`**: the last lines name
its folder. The same text is in the window.

`report.md` has one part for each game and one for the mods, with these tables:

- **Every kind of file**, loose or in an archive: how many, how large, who reads it, and how many are read whole, in part
  or not at all. A kind that nobody reads yet is in it with its number and size. Models, animations, textures, plugins,
  menus, the four kinds of files of a face and trees are read. A file with the extension `xml` is a menu only in the folder
  `menus`; elsewhere it is something else, such as the settings of a mod, and is only counted.
- **What is left out** of the files that are read in part, by the type of the block and the reason. So far every tree is read
  in part, because each has sections that no public page explains.
- **Why files are refused.**
- **How the parts of the models look**: how many parts have each property, each flag of a shader and a texture in each
  place, how many turn with the camera, and of how many a picture of the engine shows all that the file says. A part is one
  shape of a model that is not hidden, and it counts once in a row. These rows count parts and no loss. A texture that no
  file has is in another table. The same table has the systems of particles, their modifiers and their controllers by their
  type, and counts what the guesses on them rest on (`specs/observations/particle-files.md`).
  It also says how many models [the wind moves](wind-marks.md), how, and by which sign, and which of our own words was in a name
  when that was the sign (`specs/observations/wind-model-counts.md`).
- **How the textures are stored**: how many are of each kind, such as DXT1 or BC7, how many have a longer side of up to so many
  pixels, how many have every smaller size, some or none, how many have six sides, and how many the engine has to unpack
  because a side is no multiple of four.
- **What the engine makes of the files**: pictures of models, models that bones move, skeletons, animations, textures,
  sounds and the tiles of menus. A texture that a part mirrors counts once more there, because it needs six sides. After it
  stands what the engine does not use of files that it reads, with each thing that a picture does not show of a part, and why
  it makes nothing of others. Each menu is put together with the files that it puts in and worked out once without a running
  game: the report counts the files that it puts in by the folder in which they were, those that nobody has, the steps that read
  a tile that is not there, the traits that depend on themselves, and the words of the game whose number nobody knows. A piece
  that only other menus put in counts once with each of them and not as a menu. The menus of the games are not in play yet. The
  tiles are worked out here by the code that will do it there; in which folders a file that is put in is looked for is a guess
  that these counts test.
- **The people of the plugins**: everybody is put together from the records as in play, and each file that this needs is read. It
  says how many are whole, and for each part (skeleton, movements, body, hands, head, eyes, mouth, face, colour of the skin, hair,
  clothes, bones, textures) how many have it as the records say, hidden under clothes or missing, and why. It does not say
  whether somebody looks right.
- **The far land** of each worldspace that has files of it: how many blocks of land, things and trees are read, and what they
  take in memory. The worldspaces have numbers, because their names are words of the game.
- **The start of the game** from its own plugins: how many things stand in the world and how many of them have a model that
  the engine makes, why the others have none and of which type they are, the ground of the cells, the time and the memory. It says how many worldspaces have no file of far land,
  which `raul lod generate` can make. Then for each type of record how many of them the
  game uses, and what is wrong with the plugins.

It holds numbers, and words that stand in this program. The extension of a file and the type of a block can be made up by
a mod, so they are looked up in a list, and what is not there counts as `other`. No name of a file, a folder or a mod, no
path and nothing that is written in a file is in the report. Nothing is sent by itself, and your games are only read.

The lane has two parts, the readers and then the engine. The first run builds both, and the engine takes the longest. After
the readers `report.md` is there already and says that the engine is not in it yet.

After the build each part took one to two seconds for each GB, with 3 GB of made-up textures and small models and the files in
the memory of a fast machine. Models and sounds of a game are more work and a disk is slower, so give a whole install some
minutes more. While the tests read, a line says how far they are, and the report says how long each part took.

## How to run the whole lane

```sh
export NVENGINE_GAME_DATA=~/path/to/the/game/Data         # required
export NVENGINE_GAME_DATA_FO3=~/path/to/fallout3/Data     # optional
export NVENGINE_GAME_DATA_MODS=~/path/to/instance/mods     # optional: the mods folder of an Instance
cargo xtask game-data --report ~/scratch/report            # with the report of the section above
cargo xtask game-data -- -E 'test(archive)'               # words after -- go to nextest
```

This needs [nextest](https://nexte.st) too, which `mise install` brings. The options `--game`, `--fo3` and `--mods` count
before the variables. Both take the folder of a game or the data folder in it, and an Instance or its `mods` folder.

Variables: `NVENGINE_GAME_DATA` (the data folder, required), `NVENGINE_GAME_DATA_FO3`, `NVENGINE_GAME_DATA_MODS` (the `mods` folder
of an Instance, one sub-folder per mod, each searched recursively, no links followed, folders starting with a dot
skipped; unset or holding no mod folder, the mod checks skip with a message that names the variable and no path), `NVENGINE_GAME_DATA_REPORT` (the report folder).
The task sets `NVENGINE_GAME_DATA_REQUIRED=1` itself.

## What happens

- The task checks that the required folder is set and is a folder, and that an optional one that is set is a folder.
  Otherwise it stops with a message that names the variable and no path.
- It finds every crate with a `tests/game_data*.rs` file and runs `cargo nextest run --profile game-data --no-fail-fast`
  on them: first those of the root workspace, then those of the engine. The profile runs only tests with `game_data` in the
  name, one at a time. With words after `--` only the root workspace runs.
- A file that fails is recorded and the test fails at its end, with the count per kind of error. Each test also has a
  floor of files, so an empty or wrong folder cannot pass. An empty file is a failure of its own.
- A file that is refused is a number in `report.md` and does not fail the lane; it is a measure and no gate. The lane
  fails when a reader panics on a file.
- The report folder holds `report.md`, `summary.txt` (counts only, which roots ran, time, and peak memory where the platform's
  `time` program reports it) and the private per-test files. Old files of the lane in that folder are cleared first, and
  no others; a `report.md` or a `summary.txt` that is there is replaced. The numbers are written while the tests read, so a file that ends the program does not lose the rest.
- A report folder inside the repository, a game or an Instance is refused. The default is a folder in the system temp directory.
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
- `report.md` says what the readers and the engine get out of a file, not whether the picture or the sound is right. The
  engine opens no window and no sound device for it.
- Whether a texture that a part mirrors has six sides is only asked where the model and the texture are in the same game or
  the same mod.
- That a picture shows all of a part means that the engine looks at everything that the file says of it. Nobody compared
  such a picture with the original game.
- The engine hears a damaged piece of a sound as silence and tells nobody, so such a sound counts as made.
- No public page says where the name of a file that a menu puts in counts from `[hypothesis]`. The lane looks in
  `menus/prefabs`, in `menus`, in the data folder and beside the file that asks, in this order. The numbers by folder show
  which of these is right; a name that more than one of them has says nothing about that and has a row of its own. When most
  files are missing, the right one is another. A mod can put in files of the game, which
  lie elsewhere, so for mods the report does not say what is missing.
- A menu is worked out without the values that the game sets while it runs, and nothing of it is drawn. So the report cannot
  say whether a menu looks right.
- The report starts a game with its own plugins alone. The mods folder says no order for the plugins in it, so no game is
  started with them. Fallout 3 is started by the rules of New Vegas, as the engine does it today.
- The memory in the report is that of the whole test up to then, so for the second game it can be that of the first one. Only
  Linux says it.
- Links are not followed, and the folder of a mod that starts with a dot is not entered. The report counts the links.
- The program folder of a game, above its data folder, is not in `report.md`. Another test of the lane reads the
  programs in it.
- When a reader panics, the lane prints the line of code and not the text of the panic, which could quote the file.
- The script decoder runs with an empty function table, so every call counts as an opcode not in the table
  (`game_data_script_decode.rs`).
- The test-file table in `docs/testing.md` lists every `tests/game_data*.rs` file; `cargo xtask game-data` runs the
  crates that have one.

## Where it lives

- Task: `xtask/src/game_data.rs`; the report is made in `xtask/src/game_data/report.rs` from the tables that the tests
  write (`nvdata_testkit::game_data::Table`). The lists of kinds and of blocks are in
  `crates/nvdev-systest/tests/every_file/`, and what the engine does is in
  `engine/crates/nvengine-systest/tests/every_asset/`. Nextest profile `game-data` in `.config/nextest.toml`. Helper:
  `nvdata_testkit::game_data` in [`nvdata-testkit`](../../crates/nvdata-testkit/).
- Test files: `crates/nvdata-bsa/tests/game_data_archives.rs`, `crates/nvdata-esm/tests/game_data_plugins.rs`,
  `crates/nvdata-pe/tests/game_data_executables.rs`, `crates/nvdata-vfs/tests/game_data_precedence.rs` and twelve in
  `crates/nvdev-systest/tests/` (`assets`, `load_order`, `lodwright_plugins`, `loot_plugins`, `observed_archives`,
  `observed_faces_lips_and_trees`, `observed_plugins`, `observed_textures`, `records`, `script_decode`, `table_files`,
  `ttwright_archives`), and `engine/crates/nvengine-systest/tests/game_data_table_engine.rs`. The four observed files count
  what the specs in `specs/observations/` claim and print numbers only.
- Components: [nvdata](../components/nvdata.md), [nvdev](../components/nvdev.md). The rules for game data are in
  [LEGAL.md](../../LEGAL.md). The unit tests of the task are in `xtask/src/game_data.rs`.
- Fixtures without a game: [synthetic worlds](synthetic-worlds.md).
