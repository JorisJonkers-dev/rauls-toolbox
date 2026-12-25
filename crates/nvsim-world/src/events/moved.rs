// SPDX-License-Identifier: GPL-3.0-only

//! A placed reference stands somewhere else, or is turned otherwise.

use nvdata_resolve::FormId;

use crate::{Position, Turn};

/// A placed reference stands somewhere else, or is turned otherwise, or both. The
/// [`EventRecord`](nvsim_core::EventRecord) around it says who moved it.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Which one.
    pub reference: FormId,
    /// Where it stands now.
    pub to: Position,
    /// How it is turned now. Nothing when that did not change.
    pub turn: Option<Turn>,
}
