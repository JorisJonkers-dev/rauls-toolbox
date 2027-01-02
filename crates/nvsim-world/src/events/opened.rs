// SPDX-License-Identifier: GPL-3.0-only

//! A door that only closes a wall is open or closed.

use nvdata_resolve::FormId;

/// A door that only closes a wall has opened or closed. `open` says whether it holds nobody now; one that waits to close
/// is still open, and this event says when it closes. What reads the event, such as what draws the door,
/// is not said here, because that is something to see and no state.
///
/// That a door has these states is a `[hypothesis]`: claim C3 of `specs/world/doors-in-place.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Which one.
    pub reference: FormId,
    /// Whether it is open now.
    pub open: bool,
}
