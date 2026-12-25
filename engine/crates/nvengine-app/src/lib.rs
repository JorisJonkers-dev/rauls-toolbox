// SPDX-License-Identifier: GPL-3.0-only

//! The plugin wiring of the engine, and the start of its run log.
//!
//! Each engine crate exports one plugin group. [`EnginePlugins`] lists those groups and holds
//! no logic of its own. [`run_log`] starts the log that every crate writes to.

#![forbid(unsafe_code)]

pub mod run_log;

use bevy::app::{PluginGroup, PluginGroupBuilder};
use nvengine_extenders::ExtenderPlugins;
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_render::RenderPlugins;
use nvengine_settings::SettingsPlugins;
use nvengine_sky::SkyPlugins;
use nvengine_world::WorldPlugins;

/// Every plugin group of the engine, in the order they are added.
///
/// To add an engine crate: export one plugin group from it and add one `add_group` line here
/// (docs/extension-points.md).
#[derive(Debug, Clone, Copy, Default)]
pub struct EnginePlugins;

impl PluginGroup for EnginePlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add_group(SettingsPlugins)
            .add_group(LoopPlugins)
            .add_group(InputPlugins)
            .add_group(MirrorPlugins)
            .add_group(WorldPlugins)
            .add_group(RenderPlugins)
            .add_group(SkyPlugins)
            .add_group(ExtenderPlugins)
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::App;

    use super::*;

    #[test]
    fn an_app_with_the_engine_plugins_runs_one_update() {
        let mut app = App::new();
        app.add_plugins(EnginePlugins);
        app.update();
    }
}
