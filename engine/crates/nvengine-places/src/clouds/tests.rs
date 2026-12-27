// SPDX-License-Identifier: GPL-3.0-only

use std::time::Duration;

use bevy::math::{Vec2, Vec3};
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::modfolder::ModFolder;
use nvengine_assets::Layers;
use nvengine_render::place::CloudsState;

use super::*;

#[test]
fn the_clouds_of_a_weather_come_and_go_and_those_of_a_program_stay() {
    let clouds = |model: &str| {
        Some(CloudsState {
            model: model.into(),
            ..CloudsState::default()
        })
    };
    let mut app = App::new();
    register(&mut app);
    // Without a place and without a weather there is nothing to do.
    app.update();
    let place = Place {
        clouds: clouds("of a program"),
        ..Place::default()
    };
    app.insert_resource(place).init_resource::<WeatherClouds>();
    for (weather, expected) in [
        (None, "of a program"),
        (clouds("one"), "one"),
        (clouds("other"), "other"),
    ] {
        app.insert_resource(WeatherClouds(weather));
        app.update();
        let shown = &app.world().resource::<Place>().clouds;
        assert_eq!(shown, &clouds(expected));
    }
    app.insert_resource(WeatherClouds(None));
    app.update();
    assert_eq!(app.world().resource::<Place>().clouds, None);
}

#[test]
fn every_picture_of_the_weather_is_looked_at_once_and_again_with_other_files() {
    // The left quarter is as thick as said, and the rest is a hole.
    let picture = |thick: u32| {
        masked_file(256, 256, 9, &Layout::ARGB8888, move |level, x, _| {
            if x << level < 64 { thick << 24 } else { 0 }
        })
    };
    let folder = TempDir::new("clouds");
    let files = |name: &str, thick: u32| {
        let game = ModFolder::new(folder.path().join(name))
            .file("textures/clouds.dds", &picture(thick))
            .file("textures/broken.dds", b"no picture");
        GameFiles(Arc::new(AssetSource::mount(&Layers {
            folders: vec![("Game".to_owned(), game.write())],
            ..Layers::default()
        })))
    };
    let layer = |name: &str| CloudState {
        picture: format!("textures\\{name}.dds").into(),
        layer: 0,
        colour: Vec3::ONE,
        speed: Vec2::ZERO,
        share: 1.0,
    };
    let mut app = App::new();
    register(&mut app);
    app.init_resource::<CloudPictures>()
        .insert_resource(files("one", 255))
        .insert_resource(WeatherClouds(Some(CloudsState {
            layers: ["clouds", "clouds", "broken", "missing"].map(layer).into(),
            ..CloudsState::default()
        })));
    let known = |app: &mut App| {
        for _ in 0..2000 {
            app.update();
            if app.world().resource::<CloudPictures>().0.len() == 3 {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let known = &app.world().resource::<CloudPictures>().0;
        let of = |name: &str| known.get(format!("textures\\{name}.dds").as_str()).copied();
        ["clouds", "broken", "missing"].map(of)
    };
    assert_eq!(known(&mut app), [Some(0.25), Some(0.0), Some(0.0)]);
    app.insert_resource(files("other", 51));
    let [thick, broken, missing] = known(&mut app);
    assert!((thick.unwrap() - 0.05).abs() < 1e-3, "{thick:?}");
    assert_eq!([broken, missing], [Some(0.0); 2]);
}
