// SPDX-License-Identifier: GPL-3.0-only

//! Shows a made-up world with the whole engine. The world itself is in `nvengine-testkit`, and [`thing`] is for what a plugin
//! adds to it.

use std::sync::Arc;

use bevy::app::{App, PluginGroup};
use bevy::math::Vec3;
use bevy::render::RenderPlugin;
use nvdata_testkit::TempDir;
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_app::EnginePlugins;
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers};
use nvengine_loop::RunningGame;
use nvengine_render_wgpu::{Target, WgpuPlugins, wgpu_plugins_with_renderer};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::Place;
use nvengine_world::CameraSpace;
use nvengine_world::axes::to_plugin;

/// An app with the whole engine that shows the world, as somebody sees it who stands in this place of it. The folder goes
/// when it is dropped.
pub fn show(app: &mut App, target: Target, world: &MadeUpWorld, place: &dyn Place) -> TempDir {
    show_with_renderer(app, target, world, place, None)
}

/// The same as [`show`], but with a renderer made from other settings of the card. Used by drawing
/// tests that simulate a card.
pub fn show_with_renderer(
    app: &mut App,
    target: Target,
    world: &MadeUpWorld,
    place: &dyn Place,
    renderer: Option<RenderPlugin>,
) -> TempDir {
    let folder = TempDir::new("made-up-world");
    let archive = folder.path().join("Made Up.bsa");
    std::fs::write(&archive, world.archive()).expect("the folder can be written");
    let layers = Layers {
        folders: vec![("Game".to_owned(), folder.path().to_owned())],
        archives: vec![archive],
        ..Layers::default()
    };
    let stands = place.stands();
    let plugins = match renderer {
        Some(renderer) => wgpu_plugins_with_renderer(target, renderer),
        None => WgpuPlugins(target).build(),
    };
    app.add_plugins((EnginePlugins, AssetPlugins, plugins))
        .insert_resource(RunningGame::new(world.start()))
        .insert_resource(GameFiles(Arc::new(AssetSource::mount(&layers))))
        .insert_resource(CameraSpace(Some(place.space())))
        .insert_resource(stands[0].camera());
    folder
}

/// The record of a thing that is turned so many degrees about each axis of a file and is so many times as large as its model.
pub fn thing(number: u32, base: u32, place: Vec3, degrees: [f32; 3], size: f32) -> RecordSpec {
    let numbers = [to_plugin(place), degrees.map(f32::to_radians)];
    let bytes = numbers.map(|three| three.map(f32::to_le_bytes).concat());
    RecordSpec::new(b"REFR", number)
        .sub(b"NAME", &base.to_le_bytes())
        .sub(b"DATA", &bytes.concat())
        .sub(b"XSCL", &size.to_le_bytes())
}
