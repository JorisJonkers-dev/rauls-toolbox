// SPDX-License-Identifier: GPL-3.0-only

//! A stage was reached, for all players.

use nvdata_resolve::FormId;

/// A stage was reached. What it starts comes after this.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The quest.
    pub quest: FormId,
    /// The number of the stage.
    pub stage: i16,
    /// The player whose action led to it.
    pub acting: Option<FormId>,
}
