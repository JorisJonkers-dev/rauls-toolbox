// SPDX-License-Identifier: GPL-3.0-only

//! The seam between the host and a sandbox technology.

use std::fmt;

use crate::budget::{Budget, Usage};
use crate::manifest::Manifest;

/// Why a call into a mod stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trap {
    /// The mod used more than its budget. The call was stopped.
    OverBudget(Usage),
    /// The mod called a host function it has no permission for.
    Denied(&'static str),
    /// The mod's program failed.
    Failed(String),
    /// The mod has no such function.
    NoSuchExport(String),
}

impl fmt::Display for Trap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OverBudget(usage) => write!(
                f,
                "the mod went over its budget ({} steps, {} bytes)",
                usage.steps, usage.memory_bytes
            ),
            Self::Denied(function) => write!(f, "the mod has no permission for `{function}`"),
            Self::Failed(reason) => write!(f, "the mod failed: {reason}"),
            Self::NoSuchExport(name) => write!(f, "the mod has no function `{name}`"),
        }
    }
}

impl std::error::Error for Trap {}

/// The host functions a mod may call, as the runtime sees them. The host gives a runtime an
/// implementation that already checks permissions; the runtime only forwards calls.
pub trait HostCalls {
    /// `host.log` of the interface.
    ///
    /// # Errors
    ///
    /// Returns [`Trap::Denied`] when the mod lacks the permission.
    fn log(&mut self, message: &str) -> Result<(), Trap>;
}

/// One loaded mod.
pub trait ModInstance {
    /// Calls an exported function of the mod. The runtime stops the call when it goes over the
    /// budget and returns [`Trap::OverBudget`].
    ///
    /// # Errors
    ///
    /// Returns the [`Trap`] that stopped the call.
    fn call(
        &mut self,
        export: &str,
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Result<Usage, Trap>;
}

/// A sandbox technology: it turns a mod's program into an instance.
///
/// This trait is the whole seam. The host never names a technology. One implementation is
/// planned for WebAssembly components and one for Luau; neither is in the repository yet, and
/// the tests use a fake.
pub trait ModRuntime {
    /// Loads a program.
    ///
    /// # Errors
    ///
    /// Returns [`Trap::Failed`] when the bytes are not a program this runtime can run.
    fn load(&mut self, manifest: &Manifest, program: &[u8]) -> Result<Box<dyn ModInstance>, Trap>;
}
