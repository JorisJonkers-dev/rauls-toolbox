# lodwright-testkit

Synthetic fixture builders for the `lodwright-*` tools: plugin bytes, LAND heights, DDS headers
and shape sets, all made in code. No game file enters this repository, so this crate is the only
source of test data for them. The shape sets, images, random source, golden-file helper and the BSA archive builder (`nvdata_testkit::lod_bsa`) moved
to `nvdata-testkit` with the readers that use them; they are re-exported here under their old paths. The feature ids
of `catalogue/lodwright/` are generated here by `build.rs`, with the shared generator at `catalogue/tally_ids_gen.rs`.

## Role

`testkit`. A `[dev-dependencies]` entry of the other crates; it ships in none of them.

A whole fake install or a set that joins several families is built by [`nvdev-synth`](../nvdev-synth/README.md) on top of these helpers; see "Synthetic worlds" in `docs/testing.md`.
