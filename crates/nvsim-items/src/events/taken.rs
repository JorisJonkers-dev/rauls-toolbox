// SPDX-License-Identifier: GPL-3.0-only

//! Somebody took what lay in the world.

use nvdata_resolve::FormId;

use crate::Thing;

/// A reference is not in the world any more, and what it stood for is with somebody. The [`EventRecord`](nvsim_core::EventRecord) around it says who did it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The reference that is gone.
    pub reference: FormId,
    /// Who has the things.
    pub by: FormId,
    /// What.
    pub thing: Thing,
    /// How many.
    pub count: u32,
}
