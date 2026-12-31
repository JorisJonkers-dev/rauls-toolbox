// SPDX-License-Identifier: GPL-3.0-only

//! How somebody moves in the picture.
//!
//! - [`does`](mod@does) says what somebody does, from their rows alone.
//! - [`files`] says which files somebody has, and [`rig`] which animation is played for a movement.
//! - [`playing`] says where in it they are and how one goes over into the next, and gives the pose.
//! - [`head`] turns the head to where they look.
//! - [`often`] says how often that is worked out for somebody who is small in the picture.
//! - [`rests`] knows who sits or lies, and in which animation.
//!
//! These are pure functions. The simulation decides where a body is and what happens, and nothing here goes back to it.

mod does;
mod files;
mod head;
mod load;
#[cfg(test)]
pub mod made;
mod often;
mod playing;
mod rests;
mod rig;
mod run;
mod step;
#[cfg(test)]
mod tests;

pub use does::{Does, Way};
pub use files::{FilesOfPeople, MoveFiles, PersonFiles};
pub(crate) use load::ask;
pub use rig::Rig;
pub use run::{Moving, PosePlugin, Posed, go_on};
