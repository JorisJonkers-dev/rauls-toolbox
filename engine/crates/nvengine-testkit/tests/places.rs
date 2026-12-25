// SPDX-License-Identifier: GPL-3.0-only

//! Every place of the made-up world is what it says: with the whole engine and without a window.
//!
//! Joins this crate with `nvengine-app`, because only the scene of a frame shows what is in front of somebody's eyes. That
//! it is seen in a picture too is what `tests/picture.rs` of `nvengine-render-wgpu` shows.

use std::collections::BTreeSet;
use std::time::Duration;

use bevy::app::App;
use bevy::math::Vec3;
use bevy::time::TimeUpdateStrategy;
use nvdata_bsa::read_bytes;
use nvengine_app::EnginePlugins;
use nvengine_loop::RunningGame;
use nvengine_render::{InstanceId, Scene, SceneFrame};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::{ALL, Hills, Place, Stand, hills};
use nvengine_world::CameraSpace;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(EnginePlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
        .insert_resource(RunningGame::new(MadeUpWorld::with_all().start()));
    app
}

/// What somebody has around them who stands there.
fn seen<'a>(app: &'a mut App, place: &dyn Place, stand: &Stand) -> &'a SceneFrame {
    app.insert_resource(CameraSpace(Some(place.space())))
        .insert_resource(stand.camera());
    app.update();
    app.world().resource::<Scene>().frame()
}

#[test]
fn everybody_sees_what_the_place_says() {
    let mut app = app();
    for &place in ALL {
        let stands = place.stands();
        assert_ne!(stands, []);
        for stand in stands {
            let scene = seen(&mut app, place, &stand);
            let camera = scene.camera;
            assert_eq!(camera, stand.camera());
            for thing in &stand.sees {
                let mesh = scene.meshes.current(InstanceId(thing.id()));
                let stands = mesh.expect("it is in the scene").place;
                assert!(stands.distance(thing.middle) < 1e-3, "{thing:?} {stands}");
                let to = camera.rotation.inverse() * (stands - camera.place);
                // Not beyond the upper and the lower edge, nor beyond the sides of a picture that is a third wider.
                let edge = (camera.field_of_view / 2.0).tan() * -to.z;
                let inside = to.y.abs() < edge && to.x.abs() < edge * 4.0 / 3.0;
                assert!(to.z < 0.0 && inside, "{thing:?}: {to}");
            }
        }
    }
}

#[test]
fn the_archive_has_every_model_that_stands_somewhere() {
    let archive = MadeUpWorld::with_all().archive();
    let files = read_bytes(&archive).unwrap();
    let files: BTreeSet<_> = files.files.iter().map(|file| file.path.clone()).collect();
    let mut app = app();
    for &place in ALL {
        let scene = seen(&mut app, place, &place.stands()[0]);
        assert!(scene.meshes.keys().len() > 0);
        for id in scene.meshes.keys() {
            let model = &scene.meshes.current(id).unwrap().model;
            let path = model.replace('\\', "/").to_lowercase();
            assert!(files.contains(&path), "{path}");
        }
    }
}

#[test]
fn whoever_stands_on_the_hills_has_the_ground_under_their_feet() {
    let mut app = app();
    for stand in Hills.stands() {
        let scene = seen(&mut app, &Hills, &stand);
        let grounds = scene.ground.keys();
        let points = grounds.flat_map(|cell| scene.ground.current(cell).unwrap().points.clone());
        let points: Vec<_> = points.collect();
        let flat = |place: Vec3| place.with_y(0.0);
        let near = |far: f32| {
            let feet = flat(stand.feet);
            (points.iter()).filter(move |point| flat(point.place).distance(feet) < far)
        };
        let under: Vec<_> = near(0.01).collect();
        let [point] = under[..] else {
            panic!("{under:?}")
        };
        assert!(point.place.distance(stand.feet) < 0.01, "{point:?}");
        // Nobody slides down there.
        assert!(point.normal.y > 0.9, "{point:?}");
        // The rule says the same as the plugin, but for the steps in which that counts.
        for point in near(30.0) {
            let at = bevy::math::Vec2::new(point.place.x, -point.place.z);
            assert!((hills::height(at) - point.place.y).abs() < 0.06, "{at}");
        }
    }
}
