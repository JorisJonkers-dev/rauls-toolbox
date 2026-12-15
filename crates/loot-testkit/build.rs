// Ported-From: loot-rs/loot-rs
// SPDX-License-Identifier: GPL-3.0-only
// Writes the ids module of the feature catalogue (catalogue/loot/) for the tests, with the generator copy that the
// pinned tally version ships (`tally ids --generator catalogue/tally_ids_gen.rs`; `tally check` fails when it is
// stale). Standard library only: no build dependency.
// Seeded 2026-12-14: tighten in a follow-up Task.
// The included generator is a copy that the tally tool ships, so it is not edited here.
#![allow(missing_docs)]

include!("../../catalogue/tally_ids_gen.rs");

fn main() {
    tally_ids_gen::build("../../catalogue/loot");
}
