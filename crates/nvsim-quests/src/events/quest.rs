// SPDX-License-Identifier: GPL-3.0-only

//! A mark of a quest was set or taken away.

use nvdata_resolve::FormId;

use crate::Mark;

/// A quest was started, stopped, completed or failed, or another of its marks changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The quest.
    pub quest: FormId,
    /// Which mark.
    pub mark: Mark,
    /// Whether it is set now.
    pub on: bool,
}
