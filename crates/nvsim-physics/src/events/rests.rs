// SPDX-License-Identifier: GPL-3.0-only

//! A limp body has come to rest.

use nvdata_resolve::FormId;

/// A body that fell lies still now.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Whose it is.
    pub body: FormId,
}
