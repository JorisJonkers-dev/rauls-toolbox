// SPDX-License-Identifier: GPL-3.0-only

//! Takes a player out of the world.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, PeerId, Permission, Refusal, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::ActorEvent;
use crate::stores::players::leave;

/// The body of this player shall leave the world. The character stays in the save.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Whose.
    pub player: PeerId,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`leave`].
    pub fn apply<E: From<ActorEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        leave(change, self.player).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::RUN
    }
}

/// The number of the player as `u16`.
impl SaveCommand for Command {
    fn write(&self, _: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.u16(self.player.0);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let player = PeerId(input.u16()?);
        Ok(Self { player })
    }
}
