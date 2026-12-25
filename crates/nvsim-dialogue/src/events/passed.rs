// SPDX-License-Identifier: GPL-3.0-only

//! A line was passed over, or its script did not run.

use std::fmt;

use nvdata_resolve::FormId;
use nvsim_conditions::{Doubt, Unanswered};

/// Something in a conversation did not happen, and this is why. It is for the author of a mod and for the run log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The one who speaks.
    pub speaker: FormId,
    /// The line.
    pub line: FormId,
    /// Why.
    pub why: Why,
}

/// Why something did not happen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// Nobody can say whether its conditions hold, so they count as not holding.
    Line(Doubt),
    /// The same for the conditions of its quest, so none of the lines of the quest can be said.
    Quest(Doubt),
    /// The line is said, and its script did not run or did not come to its end.
    Script(String),
    /// Nobody can say whether the player succeeds in the challenge, so he fails.
    Challenge(Unanswered),
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the line {} of {}: ", self.line, self.speaker)?;
        match &self.why {
            Why::Line(doubt) => write!(f, "passed over, {doubt}"),
            Why::Quest(doubt) => write!(f, "passed over with all lines of its quest, {doubt}"),
            Why::Script(reason) => write!(f, "its script stopped, {reason}"),
            Why::Challenge(why) => write!(f, "its challenge counts as failed, {why:?}"),
        }
    }
}
