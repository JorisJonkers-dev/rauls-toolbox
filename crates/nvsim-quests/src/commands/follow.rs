// SPDX-License-Identifier: GPL-3.0-only

//! Makes a quest the one that a player follows.

use nvdata_resolve::FormId;
use nvsim_core::{
    Change, CommandSource, Guarded, Origin, Permission, Refusal, SaveCommand, read_named,
    write_named,
};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::QuestEvent;
use crate::stores::followed::follow;
use crate::stores::players::sender;

/// The quest that a player follows shall be another one, or none. Whoever runs the session sends it when the player
/// chooses one on the page of the quests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The character of the player. A player himself is taken from the sender, and this name is read only for a code
    /// mod and the console.
    pub character: FormId,
    /// The quest he follows from now on. Nothing when he follows none.
    pub quest: Option<FormId>,
}

impl Command {
    /// Applies the command.
    ///
    /// Who does it: a player himself, or for a code mod and the console the player that the command names.
    ///
    /// # Errors
    ///
    /// Like [`follow`], and [`Refusal::Impossible`] when a player sends it without a character in the world.
    pub fn apply<E: From<QuestEvent>>(&self, change: &mut Change<'_, E>) -> Result<(), Refusal> {
        let character = by(change, self.character)?;
        follow(change, character, self.quest)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::FOLLOW
    }
}

/// Who does it: a player himself, or for a code mod and the console the player that the command names.
fn by<E>(change: &Change<'_, E>, named: FormId) -> Result<FormId, Refusal> {
    if let Origin::Command { source, .. } = change.origin()
        && matches!(source, CommandSource::Input | CommandSource::Peer(_))
    {
        let player = sender(change).ok_or_else(|| Refusal::Impossible {
            reason: "a player without a character in the world follows nothing".to_owned(),
        })?;
        return Ok(player);
    }
    Ok(named)
}

/// The character, whether there is a quest, and the quest.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.character, keys, out)?;
        out.bool(self.quest.is_some());
        if let Some(quest) = self.quest {
            write_named(quest, keys, out)?;
        }
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let character = read_named(input, keys)?;
        let is_some = input.bool()?;
        let quest = is_some.then(|| read_named(input, keys)).transpose()?;
        Ok(Self { character, quest })
    }
}
