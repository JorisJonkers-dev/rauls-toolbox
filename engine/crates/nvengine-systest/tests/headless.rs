// SPDX-License-Identifier: GPL-3.0-only

//! The engine wiring runs without a window and without a GPU.

use bevy::app::{App, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::ResMut;
use nvengine_app::EnginePlugins;

/// How many times the `Update` schedule has run.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
struct Updates(u32);

fn count(mut updates: ResMut<Updates>) {
    updates.0 += 1;
}

fn headless_app() -> App {
    let mut app = App::new();
    app.add_plugins(EnginePlugins)
        .init_resource::<Updates>()
        .add_systems(Update, count);
    app
}

#[test]
fn the_engine_wiring_runs_a_few_updates_headless() {
    let mut app = headless_app();
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(app.world().resource::<Updates>(), &Updates(5));
}

#[test]
fn two_apps_do_not_share_state() {
    let (mut first, mut second) = (headless_app(), headless_app());
    first.update();
    second.update();
    second.update();
    assert_eq!(first.world().resource::<Updates>(), &Updates(1));
    assert_eq!(second.world().resource::<Updates>(), &Updates(2));
}
