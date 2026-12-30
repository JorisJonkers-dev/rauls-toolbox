// SPDX-License-Identifier: GPL-3.0-only

//! Somebody is on a piece of furniture now.

use nvdata_resolve::FormId;

use crate::idles::PoseLeftOut;
use crate::seat::Seat;

/// Somebody sits, lies or leans from now on, because his task is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Who.
    pub person: FormId,
    /// Where. Without a pose the files have none for him, or nobody can tell which, and he stands at the mark.
    pub seat: Seat,
    /// What came before his pose and before the animation of sitting down in the files, and of which nobody can say whether he
    /// has it.
    pub left_out: Vec<PoseLeftOut>,
}
