// SPDX-License-Identifier: GPL-3.0-only

//! A body flies.

use nvdata_resolve::FormId;

/// A body flies from now on, whatever it stood on. The [`EventRecord`](nvsim_core::EventRecord) around it says who threw it.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Whose it is.
    pub body: FormId,
    /// How fast, in units of a plugin file and in seconds, along the axes of the world.
    pub speed: [f32; 3],
}
