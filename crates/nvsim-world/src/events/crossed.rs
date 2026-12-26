// SPDX-License-Identifier: GPL-3.0-only

//! A placed reference is in another space.

use nvdata_resolve::FormId;

use crate::{Position, Space, Turn};

/// A placed reference is in another space, as somebody is who went through a door. This one event says where it stands and
/// how it is turned there, so whoever follows it needs no [`Moved`](crate::WorldEvent::Moved) beside it, and there is
/// none.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Which one.
    pub reference: FormId,
    /// What its position counts in from now on.
    pub space: Space,
    /// Where it stands now.
    pub at: Position,
    /// How it is turned now, also when that did not change.
    pub turn: Turn,
}
