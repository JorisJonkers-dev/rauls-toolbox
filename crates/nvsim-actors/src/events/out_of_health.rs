// SPDX-License-Identifier: GPL-3.0-only

//! Somebody has no health any more.

use nvdata_resolve::FormId;

/// The health of a person stood above 0 and does not any more. It is said once: further damage says nothing, until the
/// person had some health again. What follows from it is for others to decide.
///
/// It is no state. Whoever comes later, such as after a load, asks [`People`](crate::People) for the health.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Who.
    pub person: FormId,
    /// Who or what caused it, when that is known.
    pub by: Option<FormId>,
}
