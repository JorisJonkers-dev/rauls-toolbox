// SPDX-License-Identifier: GPL-3.0-only

//! Where a secret key is kept, behind one trait.
//!
//! The store a person's key lives in differs by machine: the OS key chain, a file only they can read, an
//! environment variable. Each is a [`KeyStore`]; a [`Chain`] tries them in order. The OS key chain itself binds
//! an outside system, so it stays in the app and implements [`KeyStore`] there.

#![forbid(unsafe_code)]

mod chain;
mod file;
mod secret;
mod store;

pub use chain::{Chain, OnError};
pub use file::FileStore;
pub use secret::{KeyError, Secret};
pub use store::{CachedStore, EnvStore, KeyStore, MemoryStore};
