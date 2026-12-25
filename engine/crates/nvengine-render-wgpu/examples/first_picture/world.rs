// SPDX-License-Identifier: GPL-3.0-only

//! Shows a made-up world with the whole engine. The world itself is in `nvengine-testkit`.

use std::sync::Arc;

use bevy::app::App;
use nvdata_testkit::TempDir;
use nvengine_app::EnginePlugins;
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers};
use nvengine_loop::RunningGame;
use nvengine_render_wgpu::{Target, WgpuPlugins};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::Place;
use nvengine_world::CameraSpace;

/// An app with the whole engine that shows the world, as somebody sees it who stands in this place of it. The folder goes
/// when it is dropped.
pub fn show(app: &mut App, target: Target, world: &MadeUpWorld, place: &dyn Place) -> TempDir {
    let folder = TempDir::new("made-up-world");
    let archive = folder.path().join("Made Up.bsa");
    std::fs::write(&archive, world.archive()).expect("the folder can be written");
    let layers = Layers {
        folders: vec![("Game".to_owned(), folder.path().to_owned())],
        archives: vec![archive],
        ..Layers::default()
    };
    let stands = place.stands();
    app.add_plugins((EnginePlugins, AssetPlugins, WgpuPlugins(target)))
        .insert_resource(RunningGame::new(world.start()))
        .insert_resource(GameFiles(Arc::new(AssetSource::mount(&layers))))
        .insert_resource(CameraSpace(Some(place.space())))
        .insert_resource(stands[0].camera());
    folder
}
