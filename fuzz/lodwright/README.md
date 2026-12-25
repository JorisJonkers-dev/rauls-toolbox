# Fuzzing the future parsers

One target per parser the port will have: `plugin_records`, `lod_settings`, `dds_header`, `dds_texture` (the texture reader on both kinds of layout), `dds_bc7` (the BC7 reader on DX10 files of any small size), `bsa_archive`, `bsa_writer` (the writer, then the reader on its damaged output),
`btr_mesh`, `bto_mesh`, `nif_read` (the real NIF reader of `nvdata-nif`) and `nif_shapes` (its reader of the shapes of an object LOD block, on a block built in code with some words changed); `dds_header` runs the real reader and decoder of `nvdata-dds`. The targets of the ground (`land_vhgt`, `land_layers`) are in `fuzz/nvdata`, with `nvdata-land`. Today each is an empty-but-compiling harness (the readers do not exist; where the testkit
has a reference reader the harness runs it). Seed inputs come from `lodwright-testkit` builders, never from game
files; corpora and crashes are git-ignored (`fuzz/.gitignore`) and the data guard refuses committed binaries.

This directory is its own Cargo workspace, so `libfuzzer-sys` stays out of the shipped crates.
`cargo-fuzz` needs nightly; select it per invocation and do not add a `fuzz/rust-toolchain.toml`:

    cargo install --locked cargo-fuzz@0.13.2
    cargo +nightly fuzz list --fuzz-dir fuzz/lodwright
    cargo +nightly fuzz run --fuzz-dir fuzz/lodwright plugin_records -- -max_total_time=600

CI type-checks the harnesses on every pull request that touches them (`cargo xtask fuzz check`) and replays the
committed seeds in `seeds/<target>/` through each target (`cargo xtask fuzz replay`), with the pinned toolchain and
without `cargo-fuzz`. The seeds are tiny and hand-made: an empty file, one byte and a short malformed header. Those of
`nif_shapes` are changes to the block: a shape named twice, vertices named twice, shared textures, a long path. The
nightly workflow fuzzes each target for a minute.
