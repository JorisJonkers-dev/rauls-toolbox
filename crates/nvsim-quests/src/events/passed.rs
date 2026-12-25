// SPDX-License-Identifier: GPL-3.0-only

//! An entry of a stage was passed over, or its script did not run.

use std::fmt;

use nvdata_resolve::FormId;
use nvsim_conditions::Doubt;

/// Something that a stage starts did not happen, and this is why. It is for the author of a mod and for the run log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The quest.
    pub quest: FormId,
    /// The number of the stage.
    pub stage: i16,
    /// The place of the entry in the stage, from 0.
    pub entry: u32,
    /// Why.
    pub why: Why,
}

/// Why something did not happen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// Nobody can say whether the conditions hold, so they count as not holding.
    Doubt(Doubt),
    /// The entry counts, and its script did not run or did not come to its end.
    Script(String),
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            quest,
            stage,
            entry,
            why,
        } = self;
        write!(f, "stage {stage} of the quest {quest}, entry {entry}: ")?;
        match why {
            Why::Doubt(doubt) => write!(f, "passed over, {doubt}"),
            Why::Script(reason) => write!(f, "its script stopped, {reason}"),
        }
    }
}
