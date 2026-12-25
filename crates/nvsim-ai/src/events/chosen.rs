// SPDX-License-Identifier: GPL-3.0-only

//! Somebody has another task.

use nvdata_resolve::FormId;

use crate::task::LeftOut;

/// Somebody does something else from now on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Who.
    pub person: FormId,
    /// His task. Without one he stands.
    pub task: Option<FormId>,
    /// The tasks before it whose turn it was, and that nobody can do yet.
    pub left_out: Vec<LeftOut>,
}
