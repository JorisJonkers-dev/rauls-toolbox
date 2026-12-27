# Testing

How tests are written here, where they live and what CI enforces. The reasons are in section 10
of [PLAN.md](PLAN.md) and in [ADR 0026](adr/0026-test-homes-and-cheap-gates.md).

The short version: **most tests are unit tests inside one crate.** An integration test is
written only when a unit test cannot show the thing. Nothing needs game files except test
level T3 and T4.

## Test levels

| Level | Shows | Lives in | Needs | Runs |
| --- | --- | --- | --- | --- |
| T0 unit | One function or type does what it says | `#[cfg(test)] mod tests` in the file under test | Nothing | Every pull request, affected crates |
| T1 crate integration | The crate's public API works end to end | `tests/*.rs` in the crate | Fixtures from the family testkit | Every pull request, affected crates |
| T2 headless integration | Several crates work together, with no window and no GPU | `crates/nvdev-systest` (root workspace), `engine/crates/nvengine-systest` (engine) | Generated fixtures | Pull requests that touch the crates involved |
| T3 game data | Behaviour on real plugins and mods | `tests/game_data*.rs` | The developer's own game install | Nightly, on machines that have the game |
| T4 platform and GPU | Rendering and installers per platform | Engine crates, T4 lane | A GPU | Nightly and before a release |

A crate is ready for review when `cargo nextest run -p <crate>` passes offline, with no game
files and nothing else built.

## The pyramid

Tests form a pyramid. Each level up holds fewer tests than the one below it.

- **Coverage comes from unit tests.** Line coverage is measured with the unit tests alone:
  `cargo llvm-cov nextest --workspace --locked --lib --bins`. A line that only a T1, T2 or T3
  test runs counts as not covered, and means a unit test is missing.
- **Integration tests show joins, not logic.** A T1 test shows that the parts of one crate fit
  through its public API. A T2 test shows that crates fit. Neither is where a rule, a parser
  branch or an error case is first tested.
- **System tests are the fewest.** A test that starts a whole program shows only what needs the
  whole program: argument handling, exit codes, that the parts are wired.
- **A finding from a higher level moves down.** When a T1, T2, T3 or program run finds a fault,
  the fix comes with a unit test on a generated fixture that shows the same fault.

### Shared modules

Logic that two crates need lives once, in the lowest family that may hold it, and is tested
fully there with unit tests. The crates that use it test only their own use of it. Before
writing tests around a second copy of something, move it. Usual candidates: searching folders
for files, key and secret stores (behind a trait, so a custom store can be passed), writers,
extractors, editors of files in place, and collections with their own rules.

A shared module takes its outside world as a parameter (a trait for the file system, the
store, the clock or the process runner), so its unit tests need no real folder, key chain or
program. The fake for use by other crates lives in the family testkit.

## Which level to choose

Ask these in order and stop at the first yes.

1. **Can one crate show it with made-up input?** Write a unit test (T0). This is the answer
   for parsing, precedence rules, validation, state machines, arithmetic and error cases.
2. **Is the thing a promise of the crate's public API?** For example "what `write` produces,
   `parse` reads back", or "a plan built by the testkit validates". Write a test in the crate's
   `tests/` (T1). It may use only the public API and the family testkit.
3. **Does it need two or more crates of different families, or a running engine `App`?** Write
   it in the systest crate of that workspace (T2). Keep these few: each one must name, in a
   comment, what no lower level could show.
4. **Does it need real game files?** Then it is T3. First ask whether a generated fixture
   could show the same thing. T3 tests are chosen per system by the owner.

Do not write an integration test to raise confidence in general. If a T1 or T2 test fails and
no unit test fails with it, add the unit test that would have caught it.

## Unit tests (T0)

- One behaviour per test. Name the test as a sentence about the behaviour:
  `an_empty_master_list_is_accepted`, not `test_parse_2`.
- Test through the smallest public function that shows the behaviour. Do not make a function
  public for a test; test it from the same file.
- Every error path the code can take has a test that takes it.
- No sleeping, no network, no clock without a parameter, no real home directory. Use
  `tempfile` for folders.
- No mocking framework. Where code talks to the outside (a store, a process, the file system
  of an install), it takes a trait, and the test passes a small fake. A fake for use by other
  crates lives in the family testkit.

## Crate integration tests (T1)

- One file per topic in `tests/`. Each file is its own test binary, so keep the number small.
- Use only the public API. If the test needs something private, the API is missing something
  or the test belongs at T0.
- Fixtures come from the family testkit: `nvdata-testkit`, `nvplay-testkit`, and so on.
  A crate never has a `test-support` feature.

## Headless integration tests (T2)

- Root workspace: `crates/nvdev-systest`. Engine workspace: `engine/crates/nvengine-systest`. These
  crates hold only tests. Putting them in their own crates keeps cross-crate test dependencies
  out of product crates.
- An engine test builds a Bevy `App` from plugin groups and runs updates. It opens no window
  and needs no GPU.
- The top comment of each test says which crates it joins and why a lower level cannot show it.

## Fixtures

- **Fixtures are generated, never copied.** A testkit writes a minimal valid file from code,
  with made-up names and values. No file from the game, from a mod or from another project's
  test data enters the repository. The guard refuses game file types even when they are fake.
- A fixture that a test needs twice becomes a builder in the testkit.
- Generated files go to a temporary folder, never into the source tree.

## Property tests

Use `proptest` where a rule holds for all inputs:

- round trips: `parse(write(x)) == x`;
- a parser never panics on any bytes (it returns an error);
- an ordering is total and stable.

Keep the generators next to the type they generate, in the testkit when other crates need them.
Commit the `proptest-regressions` files: they are the failing cases found so far.

## Snapshots

Use `insta` only for text a person reads: CLI help and output, reports, generated
configuration, JSON contracts. Never for values a normal assertion can state. Review a snapshot
change like code: `cargo insta review`.

## Fuzzing

Every crate that parses untrusted input (a game file, a mod file, a file from the network)
says so in its manifest and has at least one `cargo fuzz` target:

```toml
[package.metadata.raul]
parser = true
```

```
fuzz/nvdata/fuzz_targets/read_header.rs
```

A fuzz folder that covers one crate sits in it (`crates/<package>/fuzz/`, where `cargo fuzz` puts it); one that covers several crates of a component is `fuzz/<component>/`. Either is its own small package outside the workspaces. The nightly run fuzzes
each target briefly, and longer once a week. A crash becomes a unit test with the input
reduced to the smallest failing bytes, written in the test as a byte literal.

## Feature catalogues

Each product keeps a catalogue of the features it promises in `catalogue/<product>/` (`loot`,
`lodwright`, `ttwright`, `nvmod`, `nvdata`, `nvdiag`, and `tally` for tally itself). A test marks
what it proves with `covers(&[ids::group::item])`; the ids are written by the `build.rs` of the
product's testkit from the shared generator copy `catalogue/tally_ids_gen.rs` (the output of
`cargo xtask tally ids --generator`, never edited by hand). A mark is checked against the catalogue of the
testkit the test imports `ids` from, so a catalogue scans the crates whose tests use its ids and
no others: `[scan] paths` in `catalogue/<product>/tally.toml` lists their flat folders
(`crates/<package>`; tally takes plain directories, not globs).

`cargo xtask catalogue check` runs `tally check` on every catalogue (the `tally` library, in the same process) and names the one that
fails; the `Catalogue ids` job of `pr.yml` runs it with `--base`, so a removed id fails too. Run
by hand, a catalogue is `cargo xtask tally check --root . --catalogue catalogue/<product>`; tally's own is
`cargo xtask tally check --root crates/tally --catalogue ../../catalogue/tally`. The ttwright catalogue
reads `target/contracts.json`, which the task writes first with an example of `ttwright-contract`
(`cargo xtask catalogue prepare` does only that, for `tally report`).

An item whose evidence is a document of the old repository that was not brought over cannot
name a file that is not here, and the format has no way to refer to the upstream. Such items
stay in `catalogue/<product>/known-gaps.tsv`, one `item id`, TAB, `path` per line. The task
accepts exactly that list: a new missing file, or a line whose file now exists, fails it.

## Mutation testing

The rule: **a feature has a test that fails when the feature is broken on purpose.**
`cargo mutants -p <crate>` breaks the code in small ways and reports the changes no test
noticed.

- Run it yourself before review on the crate you changed.
- The nightly run does it for crates changed that day and posts surviving mutants to a
  tracking issue. It does not block a pull request.
- Later, per crate: once a crate has real code, its count of surviving mutants is recorded and
  may only go down.

## Game-data tests (T3)

- They sit in files named `tests/game_data*.rs`, and every test in them has `game_data` in its
  name. nextest puts them in the group `game-data` and runs them one at a time.
- They read the folder from `NVENGINE_GAME_DATA`. When it is unset they print why and return:
  an ordinary run skips them. In the game-data lane `NVENGINE_GAME_DATA_REQUIRED` is set, and
  a missing folder is a failure.
- They print counts and names of checks, never file content. Recordings, results and frames
  stay on the developer's machine (rule 1 in [LEGAL.md](../LEGAL.md)).
- The skip rule, the walk of the folders, the collection of failures and the printing are one
  helper, `nvdata_testkit::game_data`; a test file does not repeat them.

## The game-data lane

The lane runs every reader of game files on the player's own files: archives, plugins, programs,
file precedence, and the meshes and textures inside archives. It is the gate of
[ADR 0026](adr/0026-test-homes-and-cheap-gates.md) for readers: **a change that ports, merges or
alters a reader of game files lands only after `cargo xtask game-data` has passed on a machine
that has the game**, and the port report or pull request says the counts.

### How to run it

```
export NVENGINE_GAME_DATA=<the game's data folder>
export NVENGINE_GAME_DATA_FO3=<a Fallout 3 data folder>      # optional
export NVENGINE_GAME_DATA_MODS=<the mods folder of an Instance>  # optional
cargo xtask game-data [--report <folder>] [-- <nextest arguments>]
```

`cargo xtask game-data --table --game <folder>` runs only the tests that feed the report `report.md`, which a player can
send ([the real-file lane](features/game-data-lane.md)). A test file whose name begins with `game_data_table` feeds it.

The task checks the variables, runs `cargo nextest run --profile game-data` for every crate that
has a `tests/game_data*.rs` file, first in the root workspace and then in the engine's, with
`NVENGINE_GAME_DATA_REQUIRED=1`, and writes `summary.txt` (counts only) into the report folder. A root that is not set is skipped with a message, and the
summary says which roots ran. Run by hand, `cargo nextest run --profile game-data` does the same
for the crates you name with `-p`.

| Variable | Meaning |
| --- | --- |
| `NVENGINE_GAME_DATA` | The data folder of the game. Required in the lane. |
| `NVENGINE_GAME_DATA_FO3` | A Fallout 3 data folder, for the Fallout 3 archive and plugin shapes. |
| `NVENGINE_GAME_DATA_MODS` | The `mods` folder of an Instance of the mod manager: one sub-folder per mod, not the Instance folder itself. Each mod folder is searched recursively; a file directly in `mods` is no mod and is not read. The walk follows no link, skips folders whose name starts with a dot and stops at `MAX_WALK_DEPTH` and `MAX_WALK_FILES` (a walk that stops there is a failure). Unset, or a folder with no mod folder in it: the mod checks skip with a message that names the variable and no path. |
| `NVENGINE_GAME_DATA_REQUIRED` | Set by the task: a missing required root fails. |
| `NVENGINE_GAME_DATA_REPORT` | The folder of the private report. Default: a folder in the system temp directory. It is never inside the repository. |

### What it checks

| Test file | Checks, over every matching file under the roots |
| --- | --- |
| `crates/nvdata-bsa/tests/game_data_archives.rs` | The directory of every `.bsa` reads with each archive reader and the readers agree on count, paths, sizes and flags; a bounded sample of entries per archive (all of a small archive) extracts to the recorded size; time per file. |
| `crates/nvdata-esm/tests/game_data_plugins.rs` | The header of every `.esm` and `.esp` under the three rule sets and where they disagree; the master list against the plugins present; the whole file with the loot records reader. |
| `crates/nvdev-systest/tests/game_data_load_order.rs` | A load order of the plugins present, and a `MasterMap` for every plugin. |
| `crates/nvdata-pe/tests/game_data_executables.rs` | `inspect` on every `.exe` and `.dll` of the game's folder and the mods; the game's own program shows a version. |
| `crates/nvdata-vfs/tests/game_data_precedence.rs` | A `Vfs` of the loose files and archives of each data folder: every winner exists, folding is consistent, and the lodwright resolver and `Vfs` agree on every winner. |
| `crates/nvdev-systest/tests/game_data_assets.rs` | A bounded sample of meshes and textures per archive, extracted and parsed. |
| `crates/nvdev-systest/tests/game_data_lodwright_plugins.rs` | `lodwright-core` reads every plugin with land layers and placed references (and for heights only, with the same masters and worlds); the plugins of the game and Fallout 3 roots are put in load order and every worldspace is assembled. |
| `crates/nvdev-systest/tests/game_data_loot_plugins.rs` | `loot-core` reads every header from the file and from bytes and they agree with each other and with the master list of `nvdata-esm`; the plugins of each root sort into an order that holds each once, each master before its plugins, and is unique. |
| `crates/nvdev-systest/tests/game_data_ttwright_archives.rs` | `ttwright-api` recognises the game folder of each root, and `BsaHandler::extract_file` (on `ba2`) gives as many bytes as `nvdata-bsa` extracts for a sample of every archive. |
| `crates/nvdev-systest/tests/game_data_records.rs` | Every record of a type with a shipped layout decodes with the layout of its game, counted as `ok`, `partial` or `failed`; every record that decoded in full encodes back to the bytes it came from. |
| `crates/nvdev-systest/tests/game_data_script_decode.rs` | `nvdata-script` decodes every compiled script of every plugin within its limits, with an empty function table; a script fails only when the decoder refuses it or panics. |
| `crates/nvdev-systest/tests/game_data_table_files.rs` | Every file, loose or in an archive, is counted by its kind and by who reads it, and read by the reader of `nvdata` that knows it: whole, in part or refused, with the reasons. A measure for `report.md` and no gate: it fails only when a reader panics. |
| `crates/nvdev-systest/tests/game_data_table_called_functions.rs` | Which script functions the game and the mods call, how often, and by which number: from compiled scripts, the texts beside them, conditions and script files. A measure in files beside `report.md` and no gate: it fails only when a reader panics. |
| `engine/crates/nvengine-systest/tests/game_data_table_engine.rs` | Each game starts from its own plugins, and the engine makes a picture, a skeleton, an animation, a texture, a sound or the tiles of a menu of every file that it can make something of. A measure as well: it fails only when the engine panics. |
| `crates/nvdev-systest/tests/game_data_observed_plugins.rs` | Observations of the plugin container for `specs/observations/`: header sizes, group types and labels, form id byte order and top byte, compressed records, subrecord framing, script variable types, the two layout sets. Prints counts only. |
| `crates/nvdev-systest/tests/game_data_observed_archives.rs` | Observations of the archive layout: version, flags, records, the flag and size bit of compression, trailers, stored name hashes and their order. Prints counts only. |
| `crates/nvdev-systest/tests/game_data_observed_textures.rs` | Observations of texture headers, formats, mip chains and cube maps, and of the settings files of distant terrain. Prints counts only. |
| `crates/nvdev-systest/tests/game_data_observed_faces_lips_and_trees.rs` | Observations of the files of faces and trees with `nvdata-face` and `nvdata-tree`: what is read, refused or left out. Of lips: how their length follows that of the voice, and at which distance their bytes repeat. Prints counts only. |

A file that fails is recorded, not fatal on the first: the test fails at its end, with the count
per error kind. Each test also has a floor (at least so many files of the game root), so that an
empty or wrong folder cannot pass. A file of no bytes is one failure of its own
(`<format>.empty_file`).

A new reader joins by adding one function to the test file of its crate (or a new
`tests/game_data_<topic>.rs`), and calling `Findings::finish` at its end.

### What may be printed

Counts, verdict classes, error kinds, sizes and times. Never the name of a file, never a path of a
machine, never a byte, string, record, texture or mesh from inside a game or mod file, and never
the text of an error or of a panic that may quote the file. The private report, which stays on the
machine (rule 1 of [LEGAL.md](../LEGAL.md)), names no file either: it gives the root, the size in
bytes and the offset of each failure, and whoever has the files finds the one that failed by its
size. The summary and the port report carry counts and classes only. Peak memory is measured per run by the task (the largest resident size of a process of the
run), and per file where the platform reports it in a file (Linux).

### How a finding becomes a unit test

1. Name the class of the failure by its error kind, from the counts.
2. Reproduce its shape with a generator of the testkit, from the format and not from the file:
   "a header whose description field is empty", "an archive with a folder block of zero files". Never
   copy or trim the real file.
3. Write the unit test that shows the same thing in the crate of the reader, and say in its doc
   comment which lane finding it came from (the class only).
4. Fix the reader, or, if the reader's limit is right, say why. A limit is not weakened to pass.
5. If the file is broken and the original game cannot load it either, record the class in
   `crates/nvdata-testkit/game-data-expected.tsv` (test, kind, count, reason: classes and counts,
   never a file name). The lane then allows that many failures of that kind and no more.
6. If neither fits, leave the lane failing and list the class in the pull request.

## Synthetic worlds

`nvdev-synth` builds whole test worlds with no game file: a fake New Vegas install and a fake Fallout 3 install (an
executable with the version resource Raul accepts, INI files, plugins, archives with the names the tools look for,
loose files), worldspaces with noise terrain, textures and references of several kinds, mod plugins that move,
disable, delete and add references, installer packages with every operation kind, mod archives of every kind
(including empty, case-colliding and path-escaping ones) and plugin sets with masterlists of 3 to 5,000 plugins.
Every byte is made by code from a seed, with made-up names, so the same seed gives the same world and nothing is
taken from a game, a mod or the real installer package (see [LEGAL.md](../LEGAL.md)).

- **Unit tests** of the generator: round trips through the repository's own readers, determinism, damaged variants,
  a property test. They live in `crates/nvdev-synth`.
- **Program tests** in `crates/nvdev-systest/tests/*_synthetic.rs`: `lodwright`, `ttwright`, `nvmod`, `loot` and
  `raul` run on a generated world. Each file says in its top comment what no lower level could show. A fault they
  find is fixed in the crate that owns it with a unit test on a small generated fixture, or reported.
- **Large sizes** (4,096 cells, 150 mods and 150 filler plugins, 32 MiB of filler) run only when
  `NVDEV_SYNTH_LARGE=1`, as the game-data tests run only when their variable is set. `.config/nextest.toml` has no
  slow group yet; a `synthetic-large` profile that sets the variable would be the place for it.
- **By hand**: `cargo xtask synth <preset> [--seed N] [--out <dir>]` with the presets `tiny`, `small`, `lod-demo`,
  `ttw-demo`, `mod-stress` and `picks-demo` writes a world and prints counts. The default folder is `.synth/<preset>-<seed>/` in the
  repository, which `.gitignore` lists, so a generated game-type file can never be staged and `cargo xtask guard`
  and `lint` (which read tracked files) never see it. `--out` names another folder; one inside the repository that
  git does not ignore is refused, and so is a folder that holds files the task did not make. A test checks that a
  world in the default folder leaves `git status` clean and the guard green, and that the guard does refuse the
  same files when they are forced into the index.

What it does not cover: how real mods and real game files behave (odd encodings, huge sizes, quirks of the
original data). That stays with the game-data lane above.

## Claims about the game in tests

A test that states how the game behaves carries the same tag as a spec: `[documented]` with
the source, `[observed]` with the method, `[analysed]` with the request id, or `[hypothesis]`
([research-method.md](research-method.md)). A test built on a hypothesis says
so in its name or its first comment, so that nobody reads it as fact.

## Three rules for every test

Carried from the repositories this one was seeded from ([ADR 0051](adr/0051-tests-run-without-retries.md)).

1. **One behaviour per test**, named as that behaviour (see Unit tests above). Reviewers hold
   this; no program can.
2. **No retries.** A test that fails once is a failure. The one exception is the override in
   `.config/nextest.toml` for `two_thousand_archives_list_quickly_without_hashing`: it fails only
   under the load of a whole workspace running at once, and gets one retry. Any other `retries`
   in that file needs a comment above its table: `# Retries: YYYY-MM-DD <reason>`, and either the
   date is at most 14 days old or the comment names an issue (`#123`) or a record under
   `docs/adr/`.
3. **A flaky test is fixed, or quarantined for at most 14 days** with `#[ignore = "<reason>,
   #<issue>"]`. Every `#[ignore]` has a reason string. The 14 days are kept by the issue; no
   program checks them.

## What CI enforces

`cargo xtask lint` refuses, on every pull request:

| Rule | How to satisfy it |
| --- | --- |
| A crate has no test | Add one. A crate that truly has nothing to test gives the reason: `[package.metadata.raul] no_tests = "..."`. |
| A crate marked `parser = true` has no fuzz target | Add `fuzz/fuzz_targets/<name>.rs`. |
| A test with `game_data` in its name sits outside `tests/game_data*.rs`, or the other way round | Move or rename it. |
| `retries` in `.config/nextest.toml` without a dated reason, or older than 14 days without an issue or record | Fix the test, or write the comment of rule 2 above. |
| `#[ignore]` without a reason string in `crates/` or `engine/crates/` (the run prints how many there are) | `#[ignore = "<why>, #<issue>"]`. |

Not enforced, but reported by the nightly run: line coverage per crate, surviving mutants,
unused dependencies. There is no coverage floor: a number to reach invites tests written for
the number.

## Commands

| Command | Use |
| --- | --- |
| `cargo nextest run -p <crate>` | A crate's T0 and T1 tests |
| `cargo nextest run -p nvdev-systest` | Root T2 tests |
| `cd engine && cargo nextest run -p nvengine-systest --config-file ../.config/nextest.toml` | Engine T2 tests |
| `cargo xtask game-data` | T3, the game-data lane, with `NVENGINE_GAME_DATA` set |
| `cargo nextest run --profile game-data -p <crate>` | T3 for one crate, with the variables set by hand |
| `cargo mutants -p <crate>` | Mutation testing of one crate |
| `cargo insta review` | Accept or reject snapshot changes |
| `cargo xtask affected --base origin/main` | Which crates your change can affect |
| `cargo xtask catalogue check` | `tally check` on every feature catalogue |
| `cargo xtask tally <command>` | Any tally command (`check`, `report`, `ingest`, `refs`, `ids`, `doc`) |
| `cargo xtask synth <preset>` | Write a synthetic world to `.synth/<preset>-<seed>/` (see Synthetic worlds) |

## Program runs

How to run the built programs on real data and the workflows on your machine without touching the game, the
mods or the network.

1. **Build once:** `cargo build --release --locked -p raul -p raul-cli-legacy`. The programs are `raul` and `raul-legacy`
   in `target/release/`. The development lab is `cargo xtask lab`, which builds its own `raul`.
2. **One sandbox per run, outside the repository and outside every game folder.** Start each program with a
   cleared environment and these variables, as `crates/raul-testkit/src/sandbox.rs` sets them for tests: `HOME`,
   `USERPROFILE`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_STATE_HOME`, `XDG_CACHE_HOME`, `APPDATA`, `LOCALAPPDATA`,
   `TMPDIR`, `TMP`, `TEMP`, `RAUL_CONFIG_DIR` and `RAUL_DATA_DIR`, all inside the sandbox.
3. **Game and mod folders are read-only sources.** Point only inputs at them (`--game`, `--data` of a read-only
   command); every Instance, Staging tree, prefix and other output is in the sandbox. Do not
   point `raul setup` or `raul profile stage` at a real game folder: they link its files into the staging tree. Build a
   small copy of the game in the sandbox instead (a copied plugin or two, and the files that `raul game find` looks for).
4. **Measure** with `/usr/bin/time -l` (peak memory) and a time limit (`perl -e 'alarm N; exec @ARGV'`); keep
   the stderr tail. Report counts, verdicts, exit codes and timings, never names from a game or mod file
   (LEGAL.md, rule 1).
5. **No network.** Skip whatever downloads: `raul update`, `raul engine update`, `raul modlist fetch`, `raul modlist fill`,
   `raul tools fetch` and `raul sort rules update`. Give `raul sort --masterlist` a file you wrote.
6. **Check an order yourself:** read the `MAST` records of each plugin and require every master earlier in the
   list and every master-flagged plugin before the first plain one.
7. **Workflows:** see "Running the pull request jobs locally with act" in [ci.md](ci.md). Run from a plain clone,
   never pass a token, and do not run `release.yml`, `pages.yml`, `claims.yml` or `digest.yml`.

