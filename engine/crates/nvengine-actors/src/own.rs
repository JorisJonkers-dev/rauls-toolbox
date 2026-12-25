// SPDX-License-Identifier: GPL-3.0-only

//! The player whose picture this is.

use bevy::ecs::resource::Resource;
use nvsim_actors::FIRST;
use nvsim_core::PeerId;

/// The number of the player whose picture this is. It is that of a player who is alone, which is also that of a host. A
/// machine that joins a session sets it to the number that it got there.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
// state: presentation
pub struct Me(pub PeerId);

impl Default for Me {
    fn default() -> Self {
        Self(FIRST)
    }
}
