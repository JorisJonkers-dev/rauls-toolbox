// SPDX-License-Identifier: GPL-3.0-only

//! A player is in the world.

use nvdata_resolve::FormId;
use nvsim_core::PeerId;
use nvsim_world::Position;

use crate::CharacterId;

/// The body of a player came into the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Who.
    pub player: PeerId,
    /// As which character.
    pub character: CharacterId,
    /// The body.
    pub body: FormId,
    /// Where it stands.
    pub at: Position,
    /// Whether the character was never in this game before.
    pub is_new: bool,
}
