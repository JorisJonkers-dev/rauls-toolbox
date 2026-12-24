// SPDX-License-Identifier: GPL-3.0-only

//! A placed reference stands somewhere else.

use nvdata_resolve::FormId;

use crate::Position;

/// A placed reference stands somewhere else. The [`EventRecord`](nvsim_core::EventRecord) around it says who moved it.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Which one.
    pub reference: FormId,
    /// Where it stands now.
    pub to: Position,
}
