// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: tally/tally
// Writes the ids module of tally's own catalogue, the same way a repository's build.rs does.

#![allow(missing_docs)]

include!("src/idsgen.rs");

fn main() {
    tally_ids_gen::build("../../catalogue/tally");
}
