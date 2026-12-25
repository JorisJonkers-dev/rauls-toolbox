// SPDX-License-Identifier: GPL-3.0-only

//! Whose body it is.

use nvsim_core::{HashState, PeerId, StateHash};
use nvsim_save::{SaveError, SectionReader, SectionWriter};
use nvsim_world::Position;

use crate::Look;

/// Which character of a save it is. The program of a player makes the number once, keeps it, and brings it to every
/// session, so a player who comes back gets the character that they had. The simulation takes any number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CharacterId(pub u64);

/// The character of a player, which has one body. It stays in the save when the player is not there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Character {
    /// Which one.
    pub id: CharacterId,
    /// Whether somebody plays it.
    pub state: CharacterState,
}

/// Whether somebody plays a character.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CharacterState {
    /// This player does, and the body is in the world.
    Played(PeerId),
    /// Nobody does, and the body is not in the world. It comes back where it left.
    Away {
        /// Where that is.
        at: Position,
        /// How it was turned then.
        look: Look,
    },
}

impl Character {
    /// The player who plays it now.
    #[must_use]
    pub const fn player(&self) -> Option<PeerId> {
        match self.state {
            CharacterState::Played(player) => Some(player),
            CharacterState::Away { .. } => None,
        }
    }

    /// The number as `u64`, and whether it is played as `bool`. Then comes the player as `u16`, or X, Y and Z as `f32`
    /// and the look.
    pub(crate) fn write(&self, out: &mut SectionWriter) {
        out.u64(self.id.0);
        out.bool(self.player().is_some());
        match self.state {
            CharacterState::Played(player) => out.u16(player.0),
            CharacterState::Away { at, look } => {
                write_position(at, out);
                look.write(out);
            }
        }
    }

    pub(crate) fn read(input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let id = CharacterId(input.u64()?);
        let state = if input.bool()? {
            CharacterState::Played(PeerId(input.u16()?))
        } else {
            let (at, look) = (read_position(input)?, Look::read(input)?);
            CharacterState::Away { at, look }
        };
        Ok(Self { id, state })
    }
}

impl HashState for Character {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.id.0);
        hash.put(&self.player().map(|player| player.0));
        if let CharacterState::Away { at, look } = self.state {
            hash.put(&at);
            hash.put(&look);
        }
    }
}

pub fn write_position(position: Position, out: &mut SectionWriter) {
    let numbers = position.xyz().into_iter();
    numbers.for_each(|number| out.f32(number));
}

pub fn read_position(input: &mut SectionReader<'_>) -> Result<Position, SaveError> {
    let xyz = [input.f32()?, input.f32()?, input.f32()?];
    Position::new(xyz).map_err(|error| input.wrong(error.to_string()))
}
