// SPDX-License-Identifier: GPL-3.0-only

//! A mod has its data.

use nvsim_core::ModId;

/// A mod declared its data, for the first time in this game or anew.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The mod.
    pub id: ModId,
    /// The version of the data that was there before.
    pub from: Option<u32>,
    /// The version that it has now.
    pub to: u32,
}
