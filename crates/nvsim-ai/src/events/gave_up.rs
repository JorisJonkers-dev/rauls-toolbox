// SPDX-License-Identifier: GPL-3.0-only

//! Somebody cannot get where his task wants him.

use nvdata_resolve::FormId;

use crate::Why;

/// Somebody stands now, for a reason, and tries again after [`GIVEN_UP`](crate::numbers::GIVEN_UP) ticks.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Who.
    pub person: FormId,
    /// The task.
    pub task: FormId,
    /// Why he cannot.
    pub why: Why,
}
