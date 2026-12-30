// SPDX-License-Identifier: GPL-3.0-only

//! Somebody who was to fall down limp does not.

use nvdata_resolve::FormId;

/// Whoever was to fall keeps their place: nothing can move their body, or nobody can read their skeleton. It is said once, and
/// in the place of [`fell`](super::fell).
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Whose body it is.
    pub body: FormId,
}
