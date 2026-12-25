// SPDX-License-Identifier: GPL-3.0-only

//! Folders and files behind one trait.
//!
//! Several crates walk folders, look a name up without regard to case, or ask what an entry is.
//! They do it here once, against [`FileSystem`], so the rules (what a link is, what a cap does,
//! which match wins) are written and tested once. [`OsFs`] answers from the disk; [`MemFs`]
//! answers from memory, so a test needs no folder.

#![forbid(unsafe_code)]

mod busy;
mod held;
mod leftover;
mod lookup;
mod memory;
mod moved;
mod os;
mod system;
mod tree;
mod walk;
mod write;

pub use held::SystemLock;
pub use lookup::{CaseFold, Want, find_ci, find_path_ci, resolve_ci};
pub use memory::{MemFs, Op};
pub use moved::move_to;
pub use os::OsFs;
#[cfg(any(test, feature = "no-flush"))]
pub use os::skip_flushes;
pub use system::{DirEntry, FileSystem, Kind, Meta};
pub use tree::remove_tree;
pub use walk::{DEFAULT_MAX_DEPTH, Found, Links, OnError, Walk, WalkError, Walked};
pub use write::{Atomic, WriteError};
