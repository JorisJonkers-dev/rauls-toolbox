// SPDX-License-Identifier: GPL-3.0-only

//! A cell is near a player now.

use nvdata_resolve::FormId;

/// This cell is near a player now, and was near none in the tick before. A second player who comes near it is not told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Which one.
    pub cell: FormId,
}
