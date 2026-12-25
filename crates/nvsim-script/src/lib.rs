// SPDX-License-Identifier: GPL-3.0-only

//! The table that binds script function rows to their bodies.
//!
//! - A **row** says that a function exists and what it takes (`nvdata-script`).
//! - A **body** is the Rust function that runs. It lives in the crate of its domain.
//! - The [`FunctionTable`] joins the two by name, checks every call against the row, and
//!   reports a row without a body and a body without a row.
//! - A body reaches the outside only through the [`BodyCtx`] it is given. It holds the
//!   [capabilities] that the row names in `needs`, each a small trait. The table refuses a row
//!   that needs more than there is, before any script runs.
//!
//! This crate never links Bevy and needs no GPU. What a script does for the player to see or to
//! hear is a [`ScriptEvent`] in the event log.
//!
//! The bodies in [`functions`] are the ones whose domain is scripting itself. Today that is
//! one synthetic example.

#![forbid(unsafe_code)]

mod body;
pub mod capabilities;
mod event;
mod table;
mod value;
pub mod vm;

pub use body::{Body, BodyCtx, Recording};
pub use event::ScriptEvent;
pub use table::{BindProblem, CallError, FunctionTable};
pub use value::Value;

/// The bodies that live in this crate: one module per file of `src/functions/`.
pub mod functions {
    include!(concat!(env!("OUT_DIR"), "/functions.rs"));
}
