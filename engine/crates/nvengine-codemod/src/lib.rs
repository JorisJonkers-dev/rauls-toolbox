// SPDX-License-Identifier: GPL-3.0-only

//! The host for code mods.
//!
//! A code mod is a program by a mod author that the engine runs in a sandbox. This crate holds
//! everything about that which does not depend on the sandbox technology:
//!
//! - the [`Manifest`] a mod ships, and the checks on it: licence, interface version, ids;
//! - the [`Permission`]s a mod asks for and the [`Policy`] that grants them;
//! - the [`Budget`] of one call, and what happens when a mod exceeds it;
//! - the [`ModRuntime`] seam: the one trait a sandbox technology implements;
//! - the [`CodeModHost`], which loads mods through a runtime and calls them.
//!
//! The host is headless: it links no Bevy and needs no game. The real runtimes are not added
//! yet (see the README). Tests run the host against a fake runtime.

#![forbid(unsafe_code)]

mod budget;
mod host;
mod manifest;
mod runtime;

pub use budget::{Budget, Usage};
pub use host::{CodeModHost, LoadError, LoadedMod, Policy};
pub use manifest::{
    InterfaceVersion, Manifest, ManifestProblem, Permission, RuntimeKind, license_is_compatible,
    parse_manifest,
};
pub use runtime::{HostCalls, ModInstance, ModRuntime, Trap};
