// SPDX-License-Identifier: GPL-3.0-only

//! Things were destroyed.

use nvdata_resolve::FormId;

use crate::Thing;

/// Somebody or a container had things that are gone. The [`EventRecord`](nvsim_core::EventRecord) around it says who did it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Who had them.
    pub holder: FormId,
    /// What.
    pub thing: Thing,
    /// How many.
    pub count: u32,
    /// Whether whoever did it wants the player to see no message.
    pub quiet: bool,
}
