// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: tally/tally
//! tally: a feature catalogue per repository, typed test tags, and reports of what is implemented, tested and
//! covered on Linux, Windows and macOS. See README.md.

#![forbid(unsafe_code)]
// Seeded 2026-12-14: tighten in a follow-up Task. The four clippy lints are the source's own policy;
// `missing_docs` is the workspace rule the source did not have.
#![allow(
    missing_docs,
    clippy::module_name_repetitions,
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::too_many_lines
)]

pub mod apart;
pub mod capability;
pub mod catalogue;
pub mod check;
pub mod cli;
pub mod date;
pub mod doc;
pub mod history;
pub mod import;
pub mod pages;
pub mod palette;
pub mod picture;
pub mod ports;
pub mod progress;
pub mod refs;
pub mod report;
pub mod results;
pub mod scan;
pub mod sha256;
pub mod site;
pub mod stage;
pub mod state;
pub mod titles;
pub mod tracks;
pub mod trend;

/// The ids generator (std only); repositories include a copy of this file from build.rs.
pub mod ids {
    include!("idsgen.rs");
}

#[cfg(test)]
mod idsgen_tests;

/// tally's own ids, for its unit tests.
#[cfg(test)]
pub(crate) mod own {
    include!(concat!(env!("OUT_DIR"), "/tally_ids.rs"));
}
