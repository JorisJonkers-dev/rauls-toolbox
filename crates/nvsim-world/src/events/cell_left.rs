// SPDX-License-Identifier: GPL-3.0-only

//! A cell is near no player any more.

use nvdata_resolve::FormId;

/// This cell is near no player any more: the last one went away, or left the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Which one.
    pub cell: FormId,
}
