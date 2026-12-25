// SPDX-License-Identifier: GPL-3.0-only

//! What the plugins place in the world, as entities.
//!
//! Every placed reference of the simulation has an entity with a [`PlacedReference`] and a
//! `Transform`, which stands between the last two places of the reference. It has nothing to see
//! yet, and it does not turn: `nvsim-world` does not read the rotation, because the order in which
//! its angles apply is an open question in `specs/records/placed-reference.md`.
//!
//! [`WorldPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

pub mod axes;
mod reference;

use bevy::app::{PluginGroup, PluginGroupBuilder};
use nvengine_mirror::MirrorPlugin;

pub use reference::{PlacedReference, ReferenceMirror};

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorldPlugins;

impl PluginGroup for WorldPlugins {
    fn build(self) -> PluginGroupBuilder {
        // One line for each mirror.
        PluginGroupBuilder::start::<Self>().add(MirrorPlugin::<ReferenceMirror>::default())
    }
}
