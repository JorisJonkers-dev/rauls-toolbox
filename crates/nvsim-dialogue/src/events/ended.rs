// SPDX-License-Identifier: GPL-3.0-only

//! A conversation is over.

use nvdata_resolve::FormId;

/// Nobody talks to this one any more, or a conversation that waited does not begin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The one who spoke.
    pub speaker: FormId,
    /// Why it is over.
    pub why: Why,
}

/// Why a conversation is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// The last line was a goodbye.
    Goodbye,
    /// No line can be said, not even a goodbye. For a greeting that means that he has nothing to say to this player.
    NothingToSay,
    /// Somebody ended it.
    Stopped,
    /// The player who led it is not here any more. Nothing was chosen for him.
    LeaderLeft,
    /// Every player who does not lead it wanted that. Nothing was chosen.
    Enough,
    /// Nobody led it, and no player is here who could.
    NobodyHere,
    /// The one who spoke has died or is not in the world any more. The second script of his line does not run.
    SpeakerGone,
}

impl Why {
    /// Every reason, in the order of the numbers that a save has for them.
    pub(crate) const ALL: [Self; 7] = [
        Self::Goodbye,
        Self::NothingToSay,
        Self::Stopped,
        Self::LeaderLeft,
        Self::Enough,
        Self::NobodyHere,
        Self::SpeakerGone,
    ];
}
