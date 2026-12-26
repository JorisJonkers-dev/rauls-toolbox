# Feature catalogues

Summary: list what each program must do, tag the tests that prove it, and count how far each product is.

Each product keeps a catalogue of its features in `catalogue/<product>/`. A test names the features it proves with a typed tag
(`covers(&[ids::...])`). `tally` reads the catalogue and the tags, checks that they agree, and draws progress: built, has a
test, passes, and passes on Linux, Windows and macOS. `cargo xtask catalogue check` runs the check on every catalogue.

## State

Built. Catalogues exist for `lodwright`, `loot`, `nvdata`, `nvdiag`, `nvmod`, `raul`, `tally`
and `ttwright`. The progress pictures are drawn on the main branch by a workflow; none is kept in a pull request.

## How to use it

```sh
cargo xtask catalogue check                       # every catalogue; name the ones that fail
cargo xtask catalogue check --base origin/main    # also fail when an id is gone without `retired` or an alias
cargo xtask tally report --depth 1 --catalogue catalogue/loot # progress per area, in the terminal
cargo xtask tally report --depth 3 --missing --format md --catalogue catalogue/nvmod
cargo xtask tally site --out target/site --date 2026-12-24   # the progress of every track, in target/site/progress
```

In a test, tag what it proves with the ids module that `build.rs` makes from the catalogue; a wrong or removed id does not
compile. Add a feature by adding an item to a group file `catalogue/<product>/<area>/<group>.toml`. The format is
[FORMAT.md](../../crates/tally/docs/FORMAT.md); the commands are in [USAGE.md](../../crates/tally/docs/USAGE.md).
A feature that works only in the old program `raul-legacy`, which drives the engine nv-rs until `raul play` can, gets
`reach = "old programs"`: it then counts as still to build on the progress pages, and its status, tests and evidence stay as
they are.

## What happens

- `tally check` exits 1 on any error and 0 otherwise. It checks that ids are valid, unique and in the file their id names;
  that every tag names a live id inside a test; that the pins of reference lists match; that no test claims more than ten
  ids without a stated reason; with `--base`, that no id disappears without `retired` or an alias; with `--ratchet`, that
  the covered and tagged counts do not drop. Skipped, ignored and retried tests never count as passing.
- `tally report` prints a table per area (`--depth 1`), group (`2`) or item with its tests (`3`), as `term`, `md`, `json`
  or `svg`. Without test results (`--results`) nothing counts as passing or covered. An item is covered only when a tagged
  test passed on all three systems.
- `tally site` writes the progress pages into a folder: one page for the tracks, one per track, one per capability with a
  table of its features, and one for the project's own tools. They need no script, and every link is relative, so the
  folder can stand under any address. A card shows how many features are proven, tested, built and still to build, and "n of m"
  counts the ones that are built or further. The command also keeps the counts of each day in a file, and draws for every
  track how they changed, as shares of the features that are known today. The files and the data are described in
  [SITE.md](../../crates/tally/docs/SITE.md).
- `tally ingest` reads nextest JUnit files or libtest output into a results file. `tally doc <file>` fills the
  `<!-- tally:group -->` tables of a document, and `--check` only compares.
- `cargo xtask catalogue check` runs `tally check` (the library, in the same process) on each folder with a `tally.toml` and names each
  catalogue that fails. Paths in a catalogue are relative to the repository root, except `tally`'s own, which is relative to
  its crate. The `ttwright` catalogue first reads `target/contracts.json`, which the task writes by running an
  example of `ttwright-contract`.
- `cargo xtask tally <command>` runs any tally command (`check`, `report`, `site`, `refs`, `ingest`, `ids`, `doc`, `help`) in the same process
  through the library; tally is no program of its own. Its options, output and exit codes (0 ok, 1 findings, 2 error or usage)
  are those of the old program.
- `cargo xtask catalogue prepare` writes only those generated files, so that `tally report` can run.
- A catalogue may list evidence documents of the old repositories that were not brought over in
  `catalogue/<product>/known-gaps.tsv` (only `lodwright` has one now). The task accepts exactly that list: a new gap, or a
  gap that was closed but is still listed, fails it.

## Limits and known faults

- Item states are written by people; tally compares them with the tags and the evidence files but cannot tell that an item
  is built when the catalogue says it is not and nothing tags it.
- `catalogue/loot` shows two items of the area `load_order` as missing at this commit.
- Progress pictures and reports are not committed by a pull request; they are drawn on the main branch.

## Where it lives

- Crate: [`tally`](../../crates/tally/); tasks `xtask/src/catalogue.rs` and `xtask/src/tally.rs`; catalogues in [`catalogue/`](../../catalogue/).
  Components: [tally](../components/tally.md); test levels in [docs/testing.md](../testing.md).
- Tests: unit tests in `crates/tally`, in `xtask/src/catalogue.rs` and in `xtask/src/tally.rs`; every catalogue's tags are checked by the job
  `Catalogue ids` of `.github/workflows/pr.yml`.
