// SPDX-License-Identifier: GPL-3.0-only

//! The clock went to another moment at once.

use crate::Moment;

/// Hours passed at once, or the hour was set. The clock of every tick sends no event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// What time it was.
    pub from: Moment,
    /// What time it is. It is before `from` when somebody set the clock back.
    pub to: Moment,
}
