// SPDX-License-Identifier: GPL-3.0-only

//! Begins a conversation.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::DialogueEvent;
use crate::commands::{by, read_maybe, write_maybe};
use crate::stores::talks::start;

/// Somebody shall talk to the players. The player who sends it leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The one who speaks.
    pub speaker: FormId,
    /// The player who does it, when somebody else than a player sends it, such as a code mod. A player acts himself, and
    /// this is not looked at.
    pub player: Option<FormId>,
    /// The first topic. Without one it is the greeting.
    pub topic: Option<FormId>,
}

impl Command {
    /// Applies the command.
    ///
    /// # Errors
    ///
    /// Like [`start`], and when a player without a character sends it.
    pub fn apply<E: From<DialogueEvent>>(&self, change: &mut Change<'_, E>) -> Result<(), Refusal> {
        let player = by(change, self.player)?;
        start(change, self.speaker, player, self.topic)
    }
}

/// The fields in their order.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.speaker, keys, out)?;
        write_maybe(self.player, *keys, out)?;
        write_maybe(self.topic, *keys, out)?;
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        Ok(Self {
            speaker: read_named(input, keys)?,
            player: read_maybe(input, *keys)?,
            topic: read_maybe(input, *keys)?,
        })
    }
}
