// SPDX-License-Identifier: GPL-3.0-only

//! Somebody looked into a container for the first time.

use nvdata_resolve::FormId;

/// What a container or a person starts with was worked out, because somebody looked into it for the first time, or for
/// the first time since its cell was reset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// Which one.
    pub holder: FormId,
    /// Whether it got all that its base form gives. When it did not, a list contains itself, lies too deep in others, or
    /// asks for too much. What no plugin has is left out and does not count here.
    pub whole: bool,
}
