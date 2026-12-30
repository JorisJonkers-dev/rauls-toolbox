// SPDX-License-Identifier: GPL-3.0-only

use std::time::Duration;

use bevy::math::{Vec2, Vec3};
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::modfolder::ModFolder;
use nvengine_assets::Layers;
use nvengine_render::place::CloudsState;
use nvengine_settings::{SettingDef, SettingKey, SettingValue};
use nvengine_sky::Lightning;

use super::lightning::LIGHTNING;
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
    app.insert_resource(place)
        .init_resource::<WeatherClouds>()
        .init_resource::<WeatherStorm>();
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
fn a_storm_lights_the_clouds_up_for_a_moment_unless_the_player_wants_none() {
    let clouds = CloudsState {
        layers: vec![CloudState {
            layer: 0,
            picture: "made".into(),
            speed: Vec2::ZERO,
            colour: Vec3::splat(0.1),
            share: 1.0,
        }],
        ..CloudsState::default()
    };
    let mut app = App::new();
    register(&mut app);
    app.init_resource::<Place>()
        .insert_resource(WeatherClouds(Some(clouds.clone())))
        .insert_resource(WeatherStorm {
            lightning: Some(Lightning {
                often: 1.0,
                colour: Vec3::ONE,
            }),
            ..WeatherStorm::default()
        });
    // In five seconds there is one lightning.
    let lit = |app: &mut App| {
        let moments = (0..250_u64).map(|moment| Duration::from_millis(moment * 20));
        let seen = moments.map(|time| {
            app.world_mut().resource_mut::<Place>().time = time;
            app.update();
            let place = app.world().resource::<Place>();
            let shown = place.clouds.as_ref().unwrap();
            // Whatever is bright is all of it.
            assert_eq!(shown.flash == Vec3::ZERO, *shown == clouds);
            shown.flash != Vec3::ZERO
        });
        seen.filter(|is_lit| *is_lit).count()
    };
    let count = lit(&mut app);
    assert!((20..100).contains(&count), "{count} of 250");
    let set = |app: &mut App, name: &str, on: bool| {
        let mut settings = app.world_mut().resource_mut::<Settings>();
        settings.set(name, SettingValue::Bool(on)).unwrap();
    };
    set(&mut app, LIGHTNING.name(), false);
    assert_eq!(lit(&mut app), 0);
    set(&mut app, LIGHTNING.name(), true);
    assert_eq!(lit(&mut app), count);
    // The option for less motion is that of the menus, and it switches this off too.
    let less: SettingKey<bool> = SettingKey::new("ui.less-motion");
    let def = SettingDef::switch(less, "Reduce motion", "Less moves.", false);
    declare(&mut app, [def]);
    assert_eq!(lit(&mut app), count);
    set(&mut app, less.name(), true);
    assert_eq!(lit(&mut app), 0);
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
