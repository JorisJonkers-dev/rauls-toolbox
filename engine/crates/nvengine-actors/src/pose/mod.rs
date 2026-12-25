// SPDX-License-Identifier: GPL-3.0-only

//! How somebody moves in the picture.
//!
//! - [`does`](mod@does) says what somebody does, from their rows alone.
//! - [`files`] says which files somebody has, and [`rig`] which animation is played for a movement.
//!
//! These are pure functions. The simulation decides where a body is and what happens, and nothing here goes back to it.

mod does;
mod files;
mod load;
#[cfg(test)]
mod made;
mod rig;
mod run;
#[cfg(test)]
mod tests;

pub use does::{Does, Way};
pub use files::{FilesOfPeople, MoveFiles, PersonFiles};
pub use run::{Moving, PosePlugin};
