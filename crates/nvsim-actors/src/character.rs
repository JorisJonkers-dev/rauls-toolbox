// SPDX-License-Identifier: GPL-3.0-only

//! Whose body it is.

use nvsim_core::{HashState, PeerId, StateHash};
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
    /// The player who plays it now. Without a player its body is not in the world.
    pub player: Option<PeerId>,
    /// Where the body came into the world, or where it was when it left. There it comes back.
    pub at: Position,
    /// How it was turned then.
    pub look: Look,
}

impl HashState for Character {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.id.0);
        hash.put(&self.player.map(|player| player.0));
        hash.put(&self.at);
        hash.put(&self.look);
    }
}
