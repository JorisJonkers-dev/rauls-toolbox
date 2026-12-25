// SPDX-License-Identifier: GPL-3.0-only

//! The data of a mod is gone for good.

use nvsim_core::ModId;

/// Somebody removed everything that a mod kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The mod.
    pub id: ModId,
}
