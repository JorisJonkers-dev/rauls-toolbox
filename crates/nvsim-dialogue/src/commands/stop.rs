// SPDX-License-Identifier: GPL-3.0-only

//! Ends a conversation.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::DialogueEvent;
use crate::commands::{by, read_maybe, write_maybe};
use crate::stores::talks::stop;

/// The leader goes away. Nothing is chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The one who speaks.
    pub speaker: FormId,
    /// The player who does it, when somebody else than a player sends it, such as a code mod. A player acts himself, and
    /// this is not looked at.
    pub player: Option<FormId>,
}

impl Command {
    /// Applies the command.
    ///
    /// # Errors
    ///
    /// Like [`stop`], and when a player without a character sends it.
    pub fn apply<E: From<DialogueEvent>>(&self, change: &mut Change<'_, E>) -> Result<(), Refusal> {
        let player = by(change, self.player)?;
        stop(change, self.speaker, player)
    }
}

/// The fields in their order.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.speaker, keys, out)?;
        write_maybe(self.player, *keys, out)?;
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
        })
    }
}
