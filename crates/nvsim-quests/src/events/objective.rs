// SPDX-License-Identifier: GPL-3.0-only

//! An objective was shown, hidden, completed, or that was taken back.

use nvdata_resolve::FormId;

use crate::ObjectiveMark;

/// A mark of an objective changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The quest.
    pub quest: FormId,
    /// The number of the objective.
    pub objective: i32,
    /// Which mark.
    pub mark: ObjectiveMark,
    /// Whether it is set now.
    pub on: bool,
}
