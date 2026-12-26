// SPDX-License-Identifier: GPL-3.0-only

//! What the camera gets, without a graphics card.

use bevy::app::{App, TaskPoolPlugin};
use bevy::ecs::entity::Entity;
use nvengine_app::EnginePlugins;
use nvengine_assets::AssetPlugins;
use nvengine_looks::LooksPlugins;
use nvengine_render::Scene;
use nvengine_settings::{SettingValue, Settings};
use nvengine_sky::{Civil, REAL, SkyTime};
use nvengine_wgpu_seam::SceneCamera;

use super::rays::RaysFrom;
use super::{GOD_RAYS, REAL_SKY};
use crate::ScreenPlugins;

struct Made {
    app: App,
    camera: Entity,
}

impl Made {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), EnginePlugins, AssetPlugins))
            .add_plugins((LooksPlugins, ScreenPlugins));
        let world = app.world_mut();
        Self {
            camera: world.spawn(SceneCamera).id(),
            app,
        }
    }

    fn at(&mut self, minutes: u16) {
        let civil = Civil::new(2281, 10, 19, f64::from(minutes) * 60.0);
        self.app.insert_resource(SkyTime(civil.ok()));
    }

    fn set(&mut self, name: &str, value: SettingValue) {
        let mut settings = self.app.world_mut().resource_mut::<Settings>();
        settings.set(name, value).unwrap();
        self.app.update();
    }
}

#[test]
fn rays_come_from_the_sun_by_day_and_from_the_moon_at_night() {
    let mut made = Made::new();
    made.set(GOD_RAYS.name(), SettingValue::Integer(40));
    let mut count = [0; 3];
    for minutes in (0..24 * 60).step_by(10) {
        made.at(minutes);
        made.app.update();
        let world = made.app.world();
        let rays = world.entity(made.camera).get::<RaysFrom>();
        let sky = world.resource::<Scene>().frame().sky.as_ref();
        let sky = sky.expect("the sky is real");
        let [sun, moon] = [sky.sun.direction, sky.moon.direction];
        let Some(rays) = rays else {
            assert!(sun.y <= 0.0, "at {minutes} the sun has no rays");
            count[2] += 1;
            continue;
        };
        assert!(
            rays.direction.y > 0.0,
            "at {minutes} it is below the horizon"
        );
        assert!(rays.strength > 0.0 && rays.strength <= 0.4);
        let by_day = rays.direction == sun;
        assert!(by_day || rays.direction == moon);
        count[usize::from(!by_day)] += 1;
        if by_day && rays.strength > 0.39 {
            assert!(rays.colour.max_element() > 0.3, "at {minutes}: {rays:?}");
        } else if !by_day {
            // The moon gives far less light.
            assert!(rays.colour.max_element() < 0.12, "at {minutes}: {rays:?}");
        }
    }
    assert!(count.iter().all(|count| *count > 3), "{count:?}");

    made.at(15 * 60);
    made.set(GOD_RAYS.name(), SettingValue::Integer(0));
    assert!(!made.app.world().entity(made.camera).contains::<RaysFrom>());
    made.set(GOD_RAYS.name(), SettingValue::Integer(40));
    assert_eq!(REAL.name(), REAL_SKY);
    made.set(REAL_SKY, SettingValue::Bool(false));
    assert!(!made.app.world().entity(made.camera).contains::<RaysFrom>());
}
