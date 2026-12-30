// SPDX-License-Identifier: GPL-3.0-only
//! The fire, smoke, steam and dust of a model, as its file says it: every system of particles with its modifiers in
//! the order of the file, and the things of the model that they name.
//!
//! What is known of these blocks is in `specs/nif/particles.md`, and the claims C1 to C52 here are its claims. The
//! numbers are those of the file and nothing is worked out of them: how particles move is the business of whoever moves
//! them. [`Model`](crate::model::Model) gives the parts of the same file that stand still.

mod controllers;
mod emitters;
mod forces;
mod modifiers;
mod pass;
mod play;
mod read;
mod system;
mod write;

use crate::file::NifFile;
use crate::links::Result;
use crate::model::{LeftOut, ModelPart, Transform};
use crate::surface::{BillboardKind, SurfaceMotion};
pub use controllers::{Controller, Driven, Drives, Targets};
pub use emitters::{Emission, Emitter, EmitterShape, FirstWay};
pub use forces::{Collider, ColliderShape, Field};
pub use modifiers::{Decay, Force, Frames, Modifier, ModifierKind, Spawn, Symmetry};
pub use system::{Data, DataKind, System, SystemKind};

/// The particles of a model.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Particles {
    /// The nodes, the shapes and the systems of the model, each after the one above it, and with all that is below it
    /// before the next one beside it. Behind them come systems that only the list of a node names, and models of single
    /// particles, which only a system names.
    pub objects: Vec<Object>,
    /// The systems, in the order of their objects.
    pub systems: Vec<System>,
    /// The numbers of the objects that only the list of a node names, and that are no child of any node (claim C7).
    pub only_listed: Vec<usize>,
    /// What the file has besides them that has to do with particles, or that could, each block once, in the order in
    /// which it was come upon.
    pub left_out: Vec<LeftOut>,
}

/// Something with a place, which a block of particles can name. Its number is its place in [`Particles::objects`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Object {
    /// Its name. It can be empty.
    pub name: String,
    /// The number of the node that it hangs from, or nothing for one at the top.
    pub parent: Option<usize>,
    /// From its space to that of the node above it.
    pub transform: Transform,
    /// Whether the file says not to show it, and all that is below it.
    pub hidden: bool,
    /// What shows and hides it with the time, and all that is below it (claims C39 and C40). What is above it has its
    /// own.
    pub shown: Vec<SurfaceMotion>,
    /// The number of a `BSValueNode`, which names something that a plugin has (claim C45).
    pub addon: Option<u32>,
    /// Whether it is a thing of the model. One that is not is the look of a single particle (claims C4 and C23).
    pub in_model: bool,
    /// What it is.
    pub kind: ObjectKind,
}

/// What an [`Object`] is.
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectKind {
    /// A node, with how it turns with the camera when it does.
    Node(Option<BillboardKind>),
    /// `BSMasterParticleSystem`: a node with a list of systems (claim C6).
    Master {
        /// The most emitters, or what else the number is for.
        most: u16,
        /// The numbers of the objects of its systems.
        systems: Vec<usize>,
    },
    /// A shape. What can be drawn of it is here when particles leave it or look like it: when a system names it, or a
    /// node above it. Its transform is that of the object. A shape that bones move is here at rest, and is named.
    Shape(Option<Box<ModelPart>>),
    /// A system of particles: one of [`Particles::systems`].
    System,
}

impl Default for ObjectKind {
    fn default() -> Self {
        Self::Node(None)
    }
}

impl Particles {
    /// Reads the particles of a file. Bytes behind the footer are ignored, as
    /// [`NifFile::read_ignoring_trailing_bytes`] does it. A file without any is no error.
    ///
    /// # Errors
    /// See [`Particles::of`], and those of the container.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        Self::of(&NifFile::read_ignoring_trailing_bytes(bytes)?)
    }

    /// The particles of a file that was read. A block of particles that is damaged or of a kind that is not known is
    /// left out by name, or is there as far as it reads and is named too.
    ///
    /// # Errors
    /// [`ModelError::LaterGame`](crate::model::ModelError::LaterGame) for a file of a later game.
    /// [`ModelError::Block`](crate::model::ModelError::Block) when the tree of the model is damaged: a block is in it
    /// twice, which could be a circle, names one that is not there, does not have the fields of its type, or has a
    /// place that is no number; and when the particles of the file are larger than [`MAX_BYTES`](crate::MAX_BYTES).
    pub fn of(file: &NifFile) -> Result<Self> {
        read::particles(file)
    }
}

impl System {
    /// The modifier with this name, by which a controller finds it (claim C34).
    #[must_use]
    pub fn named(&self, name: &str) -> Option<&Modifier> {
        self.modifiers.iter().find(|one| one.name == name)
    }
}

#[cfg(test)]
mod tests;
