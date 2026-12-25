// SPDX-License-Identifier: GPL-3.0-only

//! Somebody has done his task.

use nvdata_resolve::FormId;

/// Somebody is where his journey led him. No other task has an end: `[documented]`, claim C20 of
/// `specs/actors/tasks-of-a-person.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Who.
    pub person: FormId,
    /// The task.
    pub task: FormId,
}
