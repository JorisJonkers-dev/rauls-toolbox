// SPDX-License-Identifier: GPL-3.0-only

//! Brings a player into the world.

use nvdata_resolve::FormId;
use nvsim_core::{
    Change, Guarded, PeerId, Permission, Refusal, SaveCommand, read_named, write_named,
};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};
use nvsim_world::{Position, Space, WorldEvent};

use crate::stores::players::{NewBody, join};
use crate::{ActorEvent, CharacterId, Look};

/// This player shall play this character from now on. One that the game does not know yet gets a new body.
///
/// Whoever starts the game sends it, and in a session the host. The command that brings in the first player is the same
/// as that for the fourth.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Who plays.
    pub player: PeerId,
    /// As which character.
    pub character: CharacterId,
    /// The object that a new body is.
    pub base: FormId,
    /// The worldspace or the room in which a new body is.
    pub space: Space,
    /// Where a new body stands: X, Y and Z, like those of a move in `nvsim-world`.
    pub at: [f32; 3],
    /// How a new body is turned, like [`Look::around`].
    pub around: u16,
}

impl Command {
    /// Applies the command and returns the body when it is a new one.
    ///
    /// # Errors
    ///
    /// Like [`join`], and when X, Y and Z are no position.
    pub fn apply<E: From<ActorEvent> + From<WorldEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        let at = Position::new(self.at).map_err(|error| Refusal::Impossible {
            reason: error.to_string(),
        })?;
        let (base, space, look) = (self.base, self.space, Look::level(self.around));
        let new = NewBody {
            base,
            space,
            at,
            look,
        };
        join(change, self.player, self.character, new)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::RUN
    }
}

/// The number of the player as `u16`, the character as `u64`, the object, the space, X, Y and Z as `f32`, and how the body
/// is turned as `u16`.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.u16(self.player.0);
        out.u64(self.character.0);
        write_named(self.base, keys, out)?;
        self.space.write_named(keys, out)?;
        self.at.into_iter().for_each(|number| out.f32(number));
        out.u16(self.around);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        Ok(Self {
            player: PeerId(input.u16()?),
            character: CharacterId(input.u64()?),
            base: read_named(input, keys)?,
            space: Space::read_named(input, keys)?,
            at: [input.f32()?, input.f32()?, input.f32()?],
            around: input.u16()?,
        })
    }
}
