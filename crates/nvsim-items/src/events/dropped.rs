// SPDX-License-Identifier: GPL-3.0-only

//! Somebody put things into the world.

use nvdata_resolve::FormId;

use crate::Thing;

/// A new reference stands for things that somebody had. The [`EventRecord`](nvsim_core::EventRecord) around it says who did it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Who had them.
    pub holder: FormId,
    /// The reference that stands for all of them.
    pub reference: FormId,
    /// What.
    pub thing: Thing,
    /// How many.
    pub count: u32,
}
