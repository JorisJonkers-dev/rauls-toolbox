// SPDX-License-Identifier: GPL-3.0-only

//! Things went from one to another.

use nvdata_resolve::FormId;

use crate::Thing;

/// A container or a person has things that another one had. The [`EventRecord`](nvsim_core::EventRecord) around it says who did it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Who had them.
    pub from: FormId,
    /// Who has them.
    pub to: FormId,
    /// What.
    pub thing: Thing,
    /// How many.
    pub count: u32,
}
