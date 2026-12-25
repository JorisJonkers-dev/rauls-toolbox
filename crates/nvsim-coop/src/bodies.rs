// SPDX-License-Identifier: GPL-3.0-only

//! [`Bodies`]: every player walks about with a body of their own.

use nvdata_resolve::FormId;
use nvsim_actors::commands::{join, leave};
use nvsim_actors::{ActorCommand, CharacterId};
use nvsim_core::PeerId;
use nvsim_game::Command;
use nvsim_world::Space;

use crate::Characters;

/// Gives every player a body. A character that the game knows comes back where it left, and any other begins as this says.
///
/// Two who bring the same character cannot both play it. The one who came later has it, and the other has no body any more:
/// the event `left` of `nvsim-actors` names them, and what they ask for with a body is refused.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bodies {
    /// The object of a new body: the record of a person, so that it holds things.
    pub base: FormId,
    /// The worldspace or the room in which it begins.
    pub space: Space,
    /// Where it begins.
    pub at: [f32; 3],
    /// How it is turned.
    pub around: u16,
}

impl Bodies {
    /// The command that brings a player into the world. Whoever runs the session sends it for the player at the host.
    #[must_use]
    pub fn joins(&self, player: PeerId, character: CharacterId) -> Command {
        let Self {
            base,
            space,
            at,
            around,
        } = *self;
        let command = join::Command {
            player,
            character,
            base,
            space,
            at,
            around,
        };
        ActorCommand::from(command).into()
    }
}

impl Characters for Bodies {
    fn enter(&mut self, peer: PeerId, character: CharacterId) -> Option<Command> {
        Some(self.joins(peer, character))
    }

    fn leave(&mut self, player: PeerId, _: Option<FormId>) -> Option<Command> {
        Some(ActorCommand::from(leave::Command { player }).into())
    }
}
