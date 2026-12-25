// SPDX-License-Identifier: GPL-3.0-only

//! Somebody plays now, or not any more.

use nvdata_resolve::FormId;

/// The character of a player came into the world or left it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The reference of the character.
    pub character: FormId,
    /// Whether the player is here now.
    pub is_here: bool,
}
