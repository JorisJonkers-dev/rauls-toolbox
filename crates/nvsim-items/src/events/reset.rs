// SPDX-License-Identifier: GPL-3.0-only

//! What a container held is gone, because its cell was reset.

use nvdata_resolve::FormId;

/// A container has what it starts with again. What that is comes out when somebody looks into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// Which one.
    pub holder: FormId,
}
