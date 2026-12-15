// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
#![forbid(unsafe_code)]
// Seeded 2026-12-14: tighten in a follow-up Task.
#![allow(
    missing_docs,
    clippy::cast_possible_truncation,
    clippy::doc_markdown,
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::redundant_closure_for_method_calls
)]

pub mod models;
pub mod path_utils;
pub mod schedule;

pub use models::*;
