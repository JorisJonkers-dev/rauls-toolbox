// SPDX-License-Identifier: GPL-3.0-only

//! Verdict rules over diagnostic documents.
//!
//! Pure functions over the documents of `nvdiag-contract`: no file, no clock, no process.
//!
//! - [`benchmark`] compares two benchmark reports against a budget.
//! - [`stability`] classifies a stability report as pass or fail, with reasons.
//! - [`bundle`] checks a support bundle manifest for entries that are not safe to unpack.

#![forbid(unsafe_code)]

pub mod benchmark;
pub mod bundle;
pub mod query;
pub mod stability;
