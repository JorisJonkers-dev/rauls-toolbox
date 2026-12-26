// SPDX-License-Identifier: GPL-3.0-only

//! The weather has changed.

use nvdata_resolve::FormId;

/// A change that [`began`](super::began) is complete. A player who goes into another worldspace before that leaves the
/// change, and there is no event then. The row says what is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// The reference of the player's body.
    pub player: FormId,
    /// The weather that is on now.
    pub weather: Option<FormId>,
    /// The weather that is gone.
    pub from: Option<FormId>,
}
