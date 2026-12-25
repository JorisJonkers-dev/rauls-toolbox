// SPDX-License-Identifier: GPL-3.0-only

//! A cell is reset.

use nvdata_resolve::FormId;

/// Somebody entered a cell that had expired. What belongs to it goes back to what the plugins say, in the same tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// Which cell.
    pub cell: FormId,
}
