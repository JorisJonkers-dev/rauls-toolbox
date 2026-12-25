// SPDX-License-Identifier: GPL-3.0-only

//! What the plugins place in the world, as entities.
//!
//! Every placed reference of the simulation has an entity with a [`PlacedReference`] and a
//! `Transform`, which stands between the last two places of the reference. It has nothing to see
//! yet, and it does not turn: `nvsim-world` does not read the rotation, because the order in which
//! its angles apply is an open question in `specs/records/placed-reference.md`.
//!
//! [`Cells`] has the land of the cells, and [`Near`] says which cells and which things are near the camera.
//!
//! [`WorldPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

pub mod axes;
mod cells;
mod near;
mod reference;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use nvengine_loop::Stage;
use nvengine_mirror::MirrorPlugin;
use nvengine_settings::declare;

pub use cells::Cells;
pub use near::{CELLS_AROUND, CameraSpace, Near, Spot, Things};
pub use reference::{PlacedReference, ReferenceMirror};

/// Keeps the [`Cells`] of the game, and declares how far the camera sees. What draws moves [`Near`] to where the camera
/// is, because it knows that.
#[derive(Debug, Clone, Copy, Default)]
pub struct CellsPlugin;

impl Plugin for CellsPlugin {
    fn build(&self, app: &mut App) {
        declare(app, near::defs());
        app.init_resource::<Cells>()
            .init_resource::<CameraSpace>()
            .init_resource::<Near>()
            .add_systems(Update, cells::ask.in_set(Stage::Mirror));
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorldPlugins;

impl PluginGroup for WorldPlugins {
    fn build(self) -> PluginGroupBuilder {
        // One line for each mirror.
        PluginGroupBuilder::start::<Self>()
            .add(MirrorPlugin::<ReferenceMirror>::default())
            .add(CellsPlugin)
    }
}
