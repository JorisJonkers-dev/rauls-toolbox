// SPDX-License-Identifier: GPL-3.0-only

//! A line has begun.

use nvdata_resolve::FormId;

/// Somebody has begun to say a line. It goes on until the command `over` for this turn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The one who speaks.
    pub speaker: FormId,
    /// The turn of the conversation.
    pub turn: u32,
    /// The line. Its form has the texts, and its sound is found by its id.
    pub line: FormId,
}
