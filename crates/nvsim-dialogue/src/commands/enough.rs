// SPDX-License-Identifier: GPL-3.0-only

//! Wants a conversation to end that somebody else leads.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::DialogueEvent;
use crate::commands::{by, read_maybe, write_maybe};
use crate::stores::talks::enough;

/// A player who does not lead has enough of the conversation. When all of them do, it ends without a choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The one who speaks.
    pub speaker: FormId,
    /// The player who does it, when somebody else than a player sends it, such as a code mod. A player acts himself, and
    /// this is not looked at.
    pub player: Option<FormId>,
    /// The number of the turn that the sender saw.
    pub turn: u32,
}

impl Command {
    /// Applies the command.
    ///
    /// # Errors
    ///
    /// Like [`enough`], and when a player without a character sends it.
    pub fn apply<E: From<DialogueEvent>>(&self, change: &mut Change<'_, E>) -> Result<(), Refusal> {
        let player = by(change, self.player)?;
        let player = player.ok_or_else(|| Refusal::Impossible {
            reason: "only a player can have enough of a conversation, and none is named".to_owned(),
        })?;
        enough(change, self.speaker, player, self.turn)
    }
}

/// The fields in their order.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.speaker, keys, out)?;
        write_maybe(self.player, *keys, out)?;
        out.u32(self.turn);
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
            turn: input.u32()?,
        })
    }
}
