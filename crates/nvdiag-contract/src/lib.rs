// SPDX-License-Identifier: GPL-3.0-only

//! The documents of diagnostics.
//!
//! Three versioned JSON documents: a [`benchmark::BenchmarkReport`], a
//! [`stability::StabilityReport`] and a [`bundle::BundleManifest`]. Each carries an integer
//! `schema_version`. This crate only defines and reads them: it opens no file and reads no
//! clock, so times are text the producer wrote. The contract only grows.

#![forbid(unsafe_code)]

pub mod benchmark;
pub mod bundle;
pub mod document;
pub mod log;
pub mod stability;

pub use nvbase_schema::{Compatibility, Unsupported};

/// The schema version of the documents this crate defines.
pub const SCHEMA_VERSION: u32 = 1;

/// Decides whether a document of version `found` is read by this crate.
///
/// # Errors
///
/// Returns [`Unsupported`] when `found` is neither [`SCHEMA_VERSION`] nor the one before it.
pub fn check_schema_version(found: u32) -> Result<Compatibility, Unsupported> {
    nvbase_schema::check(found, SCHEMA_VERSION)
}
