// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of the simulation share.
//!
//! [`Plugins`] are generated plugins with made-up records and their record table, which is what a game starts from. A
//! [`Replay`] is a whole game from a seed: its plugins and every command that is sent to it. The [`systems()`] move
//! everything about in every tick.

#![forbid(unsafe_code)]

mod plugins;
mod replay;
mod systems;

pub use plugins::{Plugin, Plugins, id, object, placed, schema};
pub use replay::Replay;
pub use systems::systems;
