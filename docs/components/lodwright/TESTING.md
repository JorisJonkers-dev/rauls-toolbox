<!-- Ported-From: lodwright-rs@683044e217d8567779cf0bde7bb0c8a86f0a6468 docs/TESTING.md -->
# Testing strategy

The rules for tests in this repository are in [docs/testing.md](../../testing.md). This file adds what is specific to a
tool that must never hold game data. It came with the code from the repository `lodwright-rs`.

```sh
cargo xtask check lodwright              # format, clippy, tests and the rules for the lodwright crates
cargo xtask check lodwright --only test  # the tests only
cargo xtask check raul                   # the crates of raul, with the tests of `raul lod`
```

## The rule

**Synthetic fixtures only.** Every test builds its bytes in memory with `lodwright-testkit` (plugin bytes, LAND
heights, DDS headers, and small meshes). Nothing binary is committed. The data guard (`cargo xtask guard`) fails the build on a game-data extension, a large file or a
binary file. The tool itself never writes game data into a repository: it reads the owner's data from a path given
at run time, and CI never has it.

## Layers

| Layer | What | Where |
| --- | --- | --- |
| Unit | One function or type, no I/O | next to the code (`#[cfg(test)]`) |
| Round trip | Every writer is read back by its reader, every reader by its writer, over generated inputs | each format module |
| Golden file | A writer's output for a fixed synthetic input equals a stored expectation | `crates/*/tests/golden/` as text (hex dumps or JSON, never raw binary), updated with `UPDATE_GOLDEN=1` and reviewed in the diff |
| Property | Invariants of the height and tile math, over random inputs | see below |
| Library API | Each call in process: result, progress, cancel and resume, error codes | `crates/lodwright-api/tests/` |
| Commands | What `raul lod` says and its verdicts; a run that is stopped and goes on | `crates/raul-jobs/src/lod/tests.rs`, `crates/raul/tests/lod_killed.rs` |
| Fuzz | Arbitrary bytes never panic a parser | `fuzz/lodwright/`; the committed seeds in pull requests, a minute per target in the nightly run |
| Oracle comparison | Generated output against the owner's existing reference-generator output | owner's machine only, see below |

How coverage is measured is in [docs/testing.md](../../testing.md#the-pyramid).

## Feature catalogue

`catalogue/lodwright/` lists what lodwright promises, one TOML file per group under an area
(`catalogue/lodwright/<area>/<group>.toml`), each item with a stable id and a state (`implemented`, `partial`,
`missing`, `deferred`, `n/a`; `gated` for what CI can never cover). A promise that is not built yet is an item with the
state `missing`, not an absent one.

Tests say which items they prove, from `lodwright-testkit`:

```rust
use lodwright_testkit::{covers, ids};

#[test]
fn a_second_call_with_the_same_request_is_up_to_date() {
    covers(&[ids::generate::run::UP_TO_DATE]);
    // ...
}
```

A tag names only what the test exercises and asserts on; a feature used only as setup is not tagged. Ignored tests
are not tagged. `crates/lodwright-testkit/build.rs` writes the `ids` module from the catalogue, so a wrong or removed
id does not compile. To rename an item keep its old full id in `aliases`; to drop one keep it with `retired = "<why>"`.
How the check and the reports work is the same for every product: see
[docs/testing.md](../../testing.md#feature-catalogues) and [feature catalogues](../../features/feature-catalogues.md).

## Properties for the height and tile math

Property tests use a small seeded generator inside the testkit. This is the list the project began with:

1. **VHGT round trip**: for heights on the quantisation grid whose neighbouring differences fit a signed byte,
   `decode(encode(h)) == h` exactly; for arbitrary heights the error is at most half a quantisation step.
2. **Integration order**: shifting every height by one step changes only the offset, not any delta.
3. **Block mapping**: for every cell `c` and block size `n`, `block_origin(block_of(c)) <= c < block_origin(block_of(c)) + n`;
   blocks tile the plane without gaps or overlap (negative cells included).
4. **Raster alignment**: a block-aligned raster's width and height are multiples of the block size, and cropping it
   to any block returns exactly that block's cells.
5. **Neighbour consistency**: the shared edge of two adjacent cells reads the same height from either cell once
   borders are resolved.
6. **Monotone simplification (later)**: a lower quality setting never yields more vertices; the vertex count stays
   at or under the 16-bit index cap; every kept vertex height equals the source height.
7. **Writer/reader identity**: for any valid `.lod` settings value, `parse(write(x)) == x`.

## Oracle comparison plan

This is the plan from before `verify` was built. What `verify` compares today is in
[contracts.md](contracts.md#verify), and how a change is judged in [ab-protocol.md](ab-protocol.md).

The existing Windows-only generator is the oracle, and its output is a fact about files ([clean-room.md](clean-room.md)). The owner runs it locally on
their own data and keeps the output out of every repository. Byte equality with it is not the goal
(simplification heuristics differ); the aim is statistical parity and equal or better visuals, judged in game.

1. **Pin the oracle**: record the generator versions and the settings used for the reference run in the
   owner's private notes; reference them in `notices/lodwright-rs/provenance/LOG.md` by role only.
2. **Facts first**: format questions (`.btr`/`.bto`/`.lod` layout) are answered from the open sources and by parsing
   oracle files on the owner's machine; the answer enters the repository as a provenance row, never as a file.
3. **Heights**: for each worldspace, the vertices of an existing `.btr` are checked
   against the height raster built from the plugins, which `raul lod heightmap` writes (unsimplified level-4 vertices must coincide with LAND samples
   within the quantisation tolerance).
4. **Settings and structure**: `.lod` files equal field by field; block counts and names per level equal.
5. **Statistics**: vertex and triangle counts per block, maximum and mean height error, texture dimensions and
   mip counts (what `lodcheck` already reports).
6. **In game**: the owner's viewpoints and `fnvbench` frame times, A/B against the oracle output.

## The `verify` command

```text
raul lod verify [<folder>] [--reference <folder> [--water-iou X] [--height-tolerance U] [--known-differences FILE]]
                [--allow-in-repo] [--json]
```

`verify` checks a generated LOD folder (without a name, that of the Profile) against the formats, and with `--reference` also against another folder. What it
measures and the document it writes are in [contracts.md](contracts.md#verify). Nothing from the files is echoed except
names of files and numbers.

- Exit codes: 0 clean, 1 findings (an error in the folder, or a difference from the reference), 2 a folder
  that cannot be read, that holds no LOD or that is inside a git working tree without `--allow-in-repo`, 5 a wrong command
  line. The tests are in `crates/raul-jobs/src/lod/tests.rs` and `crates/lodwright-api/tests/compare.rs`.
- It is read-only and never copies data from either folder into its output beyond counts and statistics.
  It refuses a folder or a `--reference` inside a git working tree unless `--allow-in-repo` is given; the flag applies
  to that run only.

## Tolerance bands for A/B comparisons

A number from one run is not yet a measurement: before an A/B comparison (the protocol is #129) the A side is run
several times on the same inputs, each run is checked with `raul lod verify <run> --reference <reference> --json`, and
`raul lod bands run1.json run2.json run3.json` prints, per statistic, the minimum and maximum over those runs (three
decimals, see `docs/components/lodwright/contracts.md`, Bands). A zero-width band means the statistic is exact across runs, which is what a
deterministic generator should give; a band with width says how much a statistic moves without any change. The B side
is then verified the same way, and a statistic only counts as changed by the B side where its value leaves the A band.
Bands are numbers only (block paths and values); the reports they come from stay out of the repository like any
output made from game data.

## Benchmarks policy

No benchmark runs in CI (shared runners are noisy and the machine's timing-sensitive work must not be disturbed).
Benchmarks are `cargo bench` targets over synthetic inputs (`lodwright-core`, `nvdata-dds`), run by hand, and a number enters a
pull request only with the input size, the machine and the command. A performance claim without those is not
accepted. Benchmark data is generated by the testkit; no game data is benchmarked in the repository.
