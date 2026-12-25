// SPDX-License-Identifier: GPL-3.0-only

//! Says who plays.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, PeerId, Permission, Refusal};
use nvsim_core::{SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::QuestEvent;
use crate::stores::players::{Seat, set_player};

/// The character of a player is in the world from now on, or is not any more. Whoever runs the session sends it when a
/// player joins and leaves, and again after a save was loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The reference of the character.
    pub character: FormId,
    /// From where the player plays. Nothing when he has left.
    pub seat: Option<Seat>,
}

impl Command {
    /// Applies the command.
    ///
    /// # Errors
    ///
    /// Like [`set_player`].
    pub fn apply<E: From<QuestEvent>>(&self, change: &mut Change<'_, E>) -> Result<(), Refusal> {
        set_player(change, self.character, self.seat)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::RUN
    }
}

/// The character, and the seat as [`Seat::write`] writes it.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.character, keys, out)?;
        out.bool(self.seat.is_some());
        if let Some(seat) = self.seat {
            seat.write(out);
        }
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let character = read_named(input, keys)?;
        let is_here = input.bool()?;
        let seat = is_here.then(|| Seat::read(input)).transpose()?;
        Ok(Self { character, seat })
    }
}

impl Seat {
    /// Writes whether it is a peer, and then his number as `u16`.
    pub(crate) fn write(self, out: &mut SectionWriter) {
        out.bool(matches!(self, Self::Peer(_)));
        if let Self::Peer(peer) = self {
            out.u16(peer.0);
        }
    }

    /// Reads what [`Seat::write`] wrote.
    pub(crate) fn read(input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let is_peer = input.bool()?;
        Ok(if is_peer {
            Self::Peer(PeerId(input.u16()?))
        } else {
            Self::Here
        })
    }
}
