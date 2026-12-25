// SPDX-License-Identifier: GPL-3.0-only

//! An entry of a stage counts.

use nvdata_resolve::FormId;

/// The conditions of an entry hold, so it counts. Its text is in the form of the quest, at the same place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The quest.
    pub quest: FormId,
    /// The number of the stage.
    pub stage: i16,
    /// The place of the entry in the stage, from 0.
    pub entry: u32,
}
