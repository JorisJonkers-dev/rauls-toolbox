// SPDX-License-Identifier: GPL-3.0-only

//! The host for code mods.
//!
//! A code mod is a program by a mod author that the engine runs in a sandbox. This crate holds
//! everything about that which does not depend on the sandbox technology:
//!
//! - the [`Manifest`] a mod ships, and the checks on it;
//! - the [`Offer`] of the engine: the interface, the events, the rows and the hooks that a mod can
//!   ask for, each with its permission;
//! - the [`order`] in which mods run;
//! - the [`GrantSet`], which says what the player allows one program of a mod;
//! - the [`Budget`] of one call, and what happens when a mod exceeds it;
//! - the [`ModRuntime`] seam: the one trait a sandbox technology implements;
//! - the [`CodeModHost`], which loads mods through a runtime and calls them.
//!
//! The host is headless: it links no Bevy and needs no game. The real runtimes are not added
//! yet (see the README). Tests run the host against a fake runtime.

#![forbid(unsafe_code)]

mod budget;
mod grant;
mod host;
mod manifest;
mod offer;
mod order;
mod permission;
mod runtime;
mod text;

pub use budget::{AskedBudget, Budget, Usage};
pub use grant::{GrantSet, PermissionGroup, Standing, groups};
pub use host::{CodeModHost, LoadError, LoadedMod, ModFiles, NotLoaded, Setup, Started};
pub use manifest::{
    Interest, MOST_MANIFEST_BYTES, MOST_NAME, Manifest, ManifestProblem, RuntimeKind,
    SCHEMA_VERSION, Scope, license_is_compatible, parse_manifest,
};
pub use offer::{Misfit, Offer, Offered};
pub use order::{Order, OrderProblem, order};
pub use permission::{LOG, parse_permission};
pub use runtime::{HostCalls, ModInstance, ModRuntime, Trap};
pub use text::{MOST_SHOWN, shown};
