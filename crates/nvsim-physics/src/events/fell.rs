// SPDX-License-Identifier: GPL-3.0-only

//! Somebody falls down limp.

use nvdata_resolve::FormId;

use crate::limp::Hit;

/// Somebody falls down limp from now on. It is said once, and not again for a push while they lie there.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Whose body it is.
    pub body: FormId,
    /// What hit them.
    pub hit: Hit,
}
