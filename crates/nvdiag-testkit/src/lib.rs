// SPDX-License-Identifier: GPL-3.0-only

//! Test support of the diagnostics component (`nvdiag-*`).
//!
//! It holds the ids of the feature catalogue `catalogue/nvdiag` (ADR 0033): a test says which promises it proves
//! with `covers(&[ids::area::group::ITEM])`, and an id the catalogue lacks does not compile. Generators for
//! synthetic runs and a fake engine driver are added here when the crates that use them exist.

#![forbid(unsafe_code)]

// Written by build.rs from the catalogue with the shared generator.
#[allow(missing_docs, clippy::all, clippy::pedantic)]
mod tally {
    include!(concat!(env!("OUT_DIR"), "/tally_ids.rs"));
}
pub use tally::{Id, covers, ids};

#[cfg(test)]
mod tests {
    use super::{covers, ids};

    #[test]
    fn the_ids_of_the_catalogue_are_generated() {
        covers(&[
            ids::log::run::RUN_LOG_REDACTION,
            ids::log::run::RUN_LOG_ROTATION,
            ids::log::run::SECRET_NEVER_PRINTS,
        ]);
    }
}
