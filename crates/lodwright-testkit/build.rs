// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-testkit
//! Writes the ids module of the lodwright catalogue (catalogue/lodwright, read by tally) with tally's generator: the one
//! shared copy at `catalogue/tally_ids_gen.rs` (ADR 0033), which `tally check` keeps equal to the pinned tally's.

// tally's generator is a copy of another repository's file: it is held to that file's lints, not this workspace's.
#![allow(missing_docs, clippy::all, clippy::pedantic)]

include!("../../catalogue/tally_ids_gen.rs");

fn main() {
    tally_ids_gen::build("../../catalogue/lodwright");
}
