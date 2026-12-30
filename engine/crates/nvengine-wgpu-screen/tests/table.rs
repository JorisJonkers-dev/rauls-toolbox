// SPDX-License-Identifier: GPL-3.0-only

//! The table of looks in the whole engine, with the line of every folder.
//!
//! Joins this crate with `nvengine-looks` and every crate that declares a setting. Only here all settings and all lines are there.

use bevy::app::{App, TaskPoolPlugin};
use nvengine_app::EnginePlugins;
use nvengine_assets::AssetPlugins;
use nvengine_looks::{Looks, LooksPlugins};
use nvengine_settings::Settings;
use nvengine_ui::PlayerId;
use nvengine_ui_bevy::MenusPlugin;
use nvengine_wgpu_screen::ScreenPlugins;

/// A folder needs no code here. It registers its settings, and what is wrong with a line of it is told by name.
#[test]
fn every_setting_that_a_look_names_is_declared_and_takes_the_value() {
    let mut app = App::new();
    // A folder can have a shader or a small table, which are files for the engine.
    let menus = MenusPlugin {
        player: PlayerId(0),
    };
    app.add_plugins((TaskPoolPlugin::default(), EnginePlugins, AssetPlugins))
        .add_plugins((LooksPlugins, ScreenPlugins, menus));
    let settings = app.world().resource::<Settings>();
    let table = app.world().resource::<Looks>().table();
    let faults = table.faults(settings);
    let told: Vec<_> = faults.iter().map(ToString::to_string).collect();
    assert_eq!(told, Vec::<String>::new());
}
