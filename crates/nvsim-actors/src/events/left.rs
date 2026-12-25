// SPDX-License-Identifier: GPL-3.0-only

//! A player is not in the world any more.

use nvdata_resolve::FormId;
use nvsim_core::PeerId;
use nvsim_world::Position;

use crate::CharacterId;

/// The body of a player left the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Who.
    pub player: PeerId,
    /// As which character.
    pub character: CharacterId,
    /// The body, which comes back with the character.
    pub body: FormId,
    /// Where it was.
    pub at: Position,
}
