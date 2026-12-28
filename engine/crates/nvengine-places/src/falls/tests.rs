// SPDX-License-Identifier: GPL-3.0-only

use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_render::RenderPlugins;
use nvengine_world::WorldPlugins;
use nvsim_core::Grants;
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{Plugins, id, schema};

use super::*;

fn seconds(seconds: f32) -> Duration {
    Duration::from_secs_f32(seconds)
}

#[test]
fn the_ground_gets_wet_and_dries_slowly_and_who_comes_finds_it_wet() {
    let mut ground = Ground::default();
    let mut after = |rain: f32, time: f32, expected: f32| {
        let wet = ground.goes_on(rain, seconds(time));
        assert!((wet - expected).abs() < 1e-3, "{wet} at {time}");
    };
    after(0.0, 10.0, 0.0);
    // It gets as wet as it rains, and no more.
    after(0.2, 12.0, 0.1);
    after(0.2, 16.0, 0.2);
    after(0.4, 18.0, 0.3);
    after(0.4, 22.0, 0.4);
    after(0.2, 23.8, 0.39);
    after(0.0, 27.4, 0.37);
    // Rain that is there from one moment to the next, or gone, is that of another place or of a saved game.
    after(1.0, 27.5, 1.0);
    after(0.8, 29.3, 0.99);
    after(0.0, 29.4, 0.0);
    // Hours were waited, and an older game is loaded.
    after(0.2, 5000.0, 0.2);
    after(0.1, 3.0, 0.1);
}

#[test]
fn a_program_can_let_it_rain_where_no_weather_does() {
    let rain = |rain: f32, wet: f32| {
        let (snow, roofs) = (0.0, None);
        Some(FallsState {
            rain,
            snow,
            wet,
            roofs,
        })
    };
    let mut app = App::new();
    register(&mut app);
    // Without a place there is nothing to do.
    app.update();
    let falls = rain(0.25, 0.0);
    app.insert_resource(Place {
        falls,
        ..Place::default()
    });
    for (weather, time, expected) in [
        (0.0, 0.0, rain(0.25, 0.0)),
        (1.0, 100.0, rain(1.0, 1.0)),
        (0.8, 101.8, rain(0.8, 0.99)),
        (0.0, 200.0, None),
    ] {
        app.insert_resource(WeatherStorm {
            rain: weather,
            ..WeatherStorm::default()
        });
        app.world_mut().resource_mut::<Place>().time = seconds(time);
        app.update();
        assert_eq!(app.world().resource::<Place>().falls, expected);
    }
}

/// A place in metres is a place on the map, and what covers it is as high as the camera sees it.
#[test]
fn every_point_of_the_square_is_looked_at_where_it_is() {
    let middle = corner([2, -3]) + 64.0;
    assert_eq!(middle, Vec2::new(40.0, -40.0));
    // A roof of 2 by 1 metres over 10 metres to the east and 20 to the south, 3 metres up.
    let top = |[east, north]: [f32; 2]| {
        let [east, south] = [east / 70.0, -north / 70.0];
        let is_there = (10.0..12.0).contains(&east) && (20.0..21.0).contains(&south);
        is_there.then_some(210.0)
    };
    let seen = look(top, Vec2::new(8.0, 16.0));
    let side = usize::from(RoofsState::SIDE);
    assert_eq!(seen.heights.len(), side * side);
    for (number, height) in seen.heights.iter().enumerate() {
        let is_there = (4..8).contains(&(number % side)) && (8..10).contains(&(number / side));
        let expected = if is_there { 3.0 } else { RoofsState::OPEN };
        assert!((height - expected).abs() < 1e-4, "{height} at {number}");
    }
}

fn simulation() -> Simulation {
    let plugins = Plugins::new(&[("Base.esm", &[], &[])]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new(),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    started.expect("the plugin is sound").0
}

#[test]
fn the_roofs_go_along_with_the_camera_while_it_rains() {
    let mut app = App::new();
    app.add_plugins((LoopPlugins, MirrorPlugins, WorldPlugins, RenderPlugins));
    register(&mut app);
    app.insert_resource(RunningGame::new(simulation()))
        .insert_resource(CameraSpace(Some(Space::World(id(0, 0x90)))));
    let rains = |app: &mut App, rain: f32| {
        app.insert_resource(WeatherStorm {
            rain,
            ..WeatherStorm::default()
        });
    };
    let goes = |app: &mut App, east: f32| {
        app.insert_resource(CameraState {
            place: Vec3::new(east, 2.0, 0.0),
            ..CameraState::default()
        });
    };
    // The corner of what is there after so many frames.
    let seen = |app: &mut App| {
        for _ in 0..500 {
            app.update();
            std::thread::sleep(Duration::from_millis(1));
        }
        let falls = app.world().resource::<Place>().falls.clone();
        falls.and_then(|falls| falls.roofs)
    };
    rains(&mut app, 1.0);
    goes(&mut app, 1.0);
    let first = seen(&mut app).unwrap();
    assert_eq!(first.corner, corner([0, 0]));
    assert!(
        first
            .heights
            .iter()
            .all(|height| *height == RoofsState::OPEN)
    );
    // A step is no reason to look again.
    goes(&mut app, 15.0);
    let same = seen(&mut app).unwrap();
    assert!(std::sync::Arc::ptr_eq(&first.0, &same.0));
    goes(&mut app, 17.0);
    assert_eq!(seen(&mut app).unwrap().corner, corner([1, 0]));
    rains(&mut app, 0.0);
    app.world_mut().resource_mut::<Place>().falls = None;
}
