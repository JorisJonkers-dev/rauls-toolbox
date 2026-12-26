// SPDX-License-Identifier: GPL-3.0-only

//! The library for Python: plugins, a load order and conflicts, read with the readers of Raul
//! (docs/features/python-library.md).
//!
//! What it does is plain Rust in the modules below. The feature `module` adds `module`, the thin layer that Python sees.

#![forbid(unsafe_code)]

pub mod conflicts;
pub mod failure;
pub mod folder;
pub mod loaded;
#[cfg(feature = "module")]
mod module;
pub mod record;
