// SPDX-License-Identifier: GPL-3.0-only

//! A conversation has begun.

use nvdata_resolve::FormId;

/// Somebody has begun to talk to the players. The world rests until no conversation is left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The one who speaks.
    pub speaker: FormId,
    /// The player who leads, when one does.
    pub leader: Option<FormId>,
}
