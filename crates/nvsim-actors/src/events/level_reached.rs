// SPDX-License-Identifier: GPL-3.0-only

//! A character has reached a level.

use nvdata_resolve::FormId;

/// A character reached one or more levels. It is said once for everything that one command took, with how many levels
/// that was. What follows from it is for others to decide.
///
/// It is no state. Whoever comes later, such as after a load, asks [`LEVELS`](crate::stores::levels::LEVELS) for the
/// level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Who.
    pub person: FormId,
    /// How many levels were reached.
    pub levels: u32,
}
