// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of the simulation share.
//!
//! [`Plugins`] are generated plugins with made-up records and their record table, which is what a game starts from. A
//! [`CellSpec`] is a cell with what is in it, for a plugin with a [`worldspace`] or with [`inner_cells`]. A
//! [`Replay`] is a whole game from a seed: its plugins and every command that is sent to it. The [`systems()`] move
//! everything about in every tick. A [`Script`](script::Script) is a compiled script that code makes. A [`ChaosNet`] is
//! a bad link between the machines of one test, which a seed decides. The [`village`] is a made-up place that players play
//! from the start to the end, and [`records`] is what such a place is made of. [`looks`] has the records that say how
//! people look, and [`limbs()`] are the bodies on the bones of somebody who can fall down.

#![forbid(unsafe_code)]

mod cells;
mod chaos;
mod limbs;
pub mod looks;
mod plugins;
pub mod records;
mod replay;
pub mod script;
mod systems;
pub mod village;

pub use cells::{CellSpec, cell, inner_cells, land_texture, one_room, worldspace};
pub use chaos::{ChaosNet, ChaosTransport, Weather};
pub use limbs::{BONES, HOUND, UPRIGHT, hound_limbs, limbs};
pub use plugins::{Plugin, Plugins, id, object, placed, schema};
pub use replay::Replay;
pub use systems::systems;
