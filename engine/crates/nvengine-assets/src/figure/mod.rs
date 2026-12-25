// SPDX-License-Identifier: GPL-3.0-only

//! What moves: a skeleton, the parts that its bones move, and the animations that move the bones.
//!
//! They come from different files and find each other by the names of the bones. The rule for a name
//! that is not there, is there twice or is written in another case is the one of
//! [`Skeleton::find`]. Everything here is plain data and pure functions: a [`Pose`] needs no entity
//! for its bones, and nothing here draws.

mod animation;
#[cfg(test)]
pub(crate) mod made;
mod matcher;
mod names;
mod place;
mod skeleton;
mod skinned;
#[cfg(test)]
mod tests;

pub(crate) use animation::BoneTrack;
pub use animation::{Animation, Moves};
pub use matcher::{Filed, Matcher};
pub use names::{Doubts, Found};
pub use place::Place;
pub(crate) use place::matrix;
pub use skeleton::{Bone, Pose, Skeleton};
pub use skinned::{Fit, PartFit, SkinnedModel};
pub(crate) use skinned::{Node, SkinBone, weigh};

/// The most bones of a skeleton, and the most nodes of a model with a skin. It is what one figure may
/// cost: a pose of so many takes 32 KiB. `[hypothesis]` no skeleton of the game or of a mod comes near
/// it.
pub const MAX_BONES: usize = 1024;

/// The longest name of a bone in bytes. The names in a file have no limit of their own.
pub(crate) const MAX_NAME: usize = 256;
