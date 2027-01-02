// SPDX-License-Identifier: GPL-3.0-only

//! A place was found.

use nvdata_resolve::FormId;

/// This place was found: a player came near its mark, and no player had found it before. What the display does with
/// it is not here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Which one: the reference of its mark.
    pub place: FormId,
}
