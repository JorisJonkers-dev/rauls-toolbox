// SPDX-License-Identifier: GPL-3.0-only

//! Which lines were said.

use nvsim_core::{HashState, Start, StateHash, StoreKey};

/// A line was said. That is one memory for each line, whoever said it and to whom: claims C20 and C21 of
/// `specs/dialogue/conditions-and-topics.md`. So a line that is said once is said once for all players.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Said;

/// That it is there says everything.
impl HashState for Said {
    fn hash_state(&self, _: &mut StateHash) {}
}

/// The lines that were said, each under its own id.
pub const SAID: StoreKey<Said> = StoreKey::new("dialogue.said");

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(SAID, []);
}
