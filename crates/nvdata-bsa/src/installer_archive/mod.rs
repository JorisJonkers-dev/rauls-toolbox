// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
//! The BSA code of the TTW installer that moved here from `ttwright-api` (`services/archive/bsa`): the writers that
//! build the archives of an install (in memory, or streamed through files on disk), on the `ba2` crate, and the query of
//! the sizes of files in an archive, which reads through the shared reader ([`crate::lod_reader::Archive`]). The writers
//! are not merged with the other writers of this crate yet;
//! `docs/components/nvdata.md` (section "Readers that overlap") says where they agree.
//!
//! Every product opens an archive with `ba2` through [`open_file`] or [`open_bytes`] and unpacks its files with
//! [`unpack`], never with `ba2` itself: `ba2` trusts sizes that a damaged archive has wrong.
//!
//! What stayed in `ttwright-api`: the reader of one file or of the names (`BsaHandler`), and the manager of the archives
//! of an install (`BsaWriterManager`), which checks every output path with a type of that crate (`Containment`).
//!
//! The writers create files and folders: edge files of this crate.

// Seeded from ttwright-api, which carried these allows for this code (a task of its own tightens them).
#![allow(
    clippy::assigning_clones,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::default_trait_access,
    clippy::doc_markdown,
    clippy::if_not_else,
    clippy::ignored_unit_patterns,
    clippy::items_after_statements,
    clippy::manual_let_else,
    clippy::map_unwrap_or,
    clippy::match_same_arms,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    clippy::needless_pass_by_value,
    clippy::redundant_closure_for_method_calls,
    clippy::return_self_not_must_use,
    clippy::similar_names,
    clippy::single_match_else,
    clippy::too_many_lines,
    clippy::uninlined_format_args
)]

mod builder;
mod open;
mod sizes;
mod streaming_builder;

pub use builder::BsaBuilder;
pub use open::{open_bytes, open_file, unpack};
pub use sizes::get_bsa_file_sizes;
pub use streaming_builder::StreamingBsaBuilder;
