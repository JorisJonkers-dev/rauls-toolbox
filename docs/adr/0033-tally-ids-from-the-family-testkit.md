# 0033: Typed tally ids come from the family testkit; items name their source with `ported_from`

- Status: Accepted
- Date: 2026-12-13
- Plan: section 15; closes the open part of [0016](0016-progress-with-tally-rendered-to-pages.md)

## Context

tally's generator, as loot-rs uses it, is one file (`catalogue/tally_ids_gen.rs`) included by
the package's `build.rs`. `tally_ids_gen::build("catalogue")` reads one catalogue folder and
writes `$OUT_DIR/tally_ids.rs`, which the crate includes. That is one catalogue per package.
Here a catalogue belongs to a product whose tests are spread over many crates. tally's own
repository was not on this machine; its use in loot-rs was read instead.

## Decision

- Each catalogue has exactly one crate that generates its ids: the family testkit
  (`nvdata-testkit` for `catalogue/nvdata`, `nvsim-testkit`, `nvmod-testkit`, `raul-testkit`,
  and `nvengine-testkit` in the engine workspace). Its `build.rs` includes the one shared
  generator copy at `catalogue/tally_ids_gen.rs` and calls `build` with the path of its
  catalogue. It re-exports `ids` and `covers`.
- Tests in any crate of the family write `use <family>_testkit::{covers, ids};`. Every crate
  with tests already depends on its testkit for fixtures.
- Tools that keep their own catalogue (`loot-rs`, `lodwright`, `ttwright`, `tally`) keep
  their own `build.rs`, as today.
- The new item field is `ported_from = "<source id>"`, an id from `ports/sources.toml`. It
  may be set on a group as the default for its items. An item without it is the project's own
  work. The name matches the `Ported-From` file header (ADR 0025). The existing `origin`
  (`original` or `ours`) keeps its meaning: whether the original game has the feature.

## Consequences

- A catalogue edit rebuilds one testkit and the tests that use it, never product code.
- One generator copy for the workspace; `tally check` keeps it current.
- tally needs two small changes during its move: accept `ported_from`, and report bars per
  source. Whether the generator ignores an unknown key today was not checked.

## Alternatives considered

- A `build.rs` in every crate: many copies of the include and many rebuilds.
- One `*-ids` crate per catalogue: one more crate per family for no gain over the testkit.
- Naming the field `source`: collides with `sources.toml` in a catalogue, which pins reference
  lists and means something else.

## What would reopen this

A family whose crates cannot depend on their testkit, or a tally release that generates ids
for several catalogues itself.
