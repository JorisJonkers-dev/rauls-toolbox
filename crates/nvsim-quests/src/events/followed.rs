// SPDX-License-Identifier: GPL-3.0-only

//! A player follows another quest.

use nvdata_resolve::FormId;

/// A player made another quest the one he follows, or none. That at most one quest is followed at a time is claim C27 of
/// `specs/quests/stages-and-objectives.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The character of the player.
    pub character: FormId,
    /// The quest he follows now. Nothing when he follows none.
    pub quest: Option<FormId>,
}
