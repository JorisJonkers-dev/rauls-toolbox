// SPDX-License-Identifier: GPL-3.0-only

//! The table that binds script function rows to their bodies.
//!
//! - A **row** says that a function exists and what it takes (`nvdata-script`).
//! - A **body** is the Rust function that runs. It lives in the crate of its domain.
//! - The [`FunctionTable`] joins the two by name, checks every call against the row, and
//!   reports a row without a body and a body without a row.
//! - A body reaches the world only through the [`Host`] it is given.
//!
//! This crate never links Bevy and needs no GPU. The engine passes its own [`Host`].
//!
//! The bodies in [`functions`] are the ones whose domain is scripting itself. Today that is
//! one synthetic example.

#![forbid(unsafe_code)]

mod host;
mod table;
mod value;

pub use host::{Host, RecordingHost, extension};
pub use table::{BindProblem, Body, CallError, FunctionTable};
pub use value::Value;

/// The bodies that live in this crate: one module per file of `src/functions/`.
pub mod functions {
    include!(concat!(env!("OUT_DIR"), "/functions.rs"));
}
