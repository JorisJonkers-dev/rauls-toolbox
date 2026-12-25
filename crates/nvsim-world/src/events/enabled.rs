// SPDX-License-Identifier: GPL-3.0-only

//! A placed reference is switched on or off.

use nvdata_resolve::FormId;

/// A placed reference is switched on or off, by itself or because its enable parent is. It stands where it stood. How it
/// comes into sight or leaves it is not said here, because a fade is something to see and no state.
///
/// When a parent was switched, its event is the cause of those of all that follow it, over any number of steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Which one.
    pub reference: FormId,
    /// Whether it is on now.
    pub on: bool,
}
