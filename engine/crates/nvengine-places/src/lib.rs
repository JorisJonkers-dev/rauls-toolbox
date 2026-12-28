// SPDX-License-Identifier: GPL-3.0-only

//! What a place consists of, on its way into the picture.
//!
//! Each kind of thing, such as the [far land](far), is a folder below `src/` that the build finds. It reads the rows of the
//! simulation and writes its field of `Place` in `nvengine-render`. The README says how to add one.
//!
//! [`PlacesPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder};

mod chance;
mod small_copy;

include!(concat!(env!("OUT_DIR"), "/kinds.rs"));

/// Adds the systems of every kind of thing.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlacesPlugin;

impl Plugin for PlacesPlugin {
    fn build(&self, app: &mut App) {
        register(app);
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlacesPlugins;

impl PluginGroup for PlacesPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(PlacesPlugin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_starts_with_every_kind_that_the_build_found() {
        App::new().add_plugins(PlacesPlugins).update();
    }
}
