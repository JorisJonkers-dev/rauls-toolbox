// SPDX-License-Identifier: GPL-3.0-only

//! The clock goes faster or slower.

use crate::Scale;

/// The time scale is another one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Event {
    /// The new one.
    pub scale: Scale,
}
