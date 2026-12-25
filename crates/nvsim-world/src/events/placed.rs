// SPDX-License-Identifier: GPL-3.0-only

//! A new reference is there.

use nvdata_resolve::FormId;

use crate::Position;

/// The reference was made and stands here.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// The new reference.
    pub reference: FormId,
    /// The object that it is.
    pub base: FormId,
    /// Where it stands.
    pub at: Position,
}
