// SPDX-License-Identifier: GPL-3.0-only

//! What the camera, the light and the boxes of fog get, without a graphics card.

use bevy::app::{App, TaskPoolPlugin};
use bevy::ecs::entity::Entity;
use bevy::light::{DirectionalLight, FogVolume, VolumetricFog, VolumetricLight};
use bevy::math::Vec3;
use bevy::transform::components::Transform;
use nvengine_app::EnginePlugins;
use nvengine_assets::AssetPlugins;
use nvengine_looks::LooksPlugins;
use nvengine_render::Scene;
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};
use nvengine_sky::{Civil, REAL, SkyTime};
use nvengine_wgpu_seam::SceneCamera;

use super::rays::RaysFrom;
use super::{FogBox, GOD_RAYS, REAL_SKY, RENDER_SCALE, VOLUMETRIC_LIGHTING};
use crate::ScreenPlugins;

struct Made {
    app: App,
    camera: Entity,
    sun: Entity,
}

impl Made {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), EnginePlugins, AssetPlugins))
            .add_plugins((LooksPlugins, ScreenPlugins));
        // Another folder has this one, when it is there.
        let settings = app.world().get_resource::<Settings>();
        if settings.is_none_or(|settings| settings.value(RENDER_SCALE).is_none()) {
            let scale = SettingKey::new(RENDER_SCALE);
            declare(
                &mut app,
                [SettingDef::number(
                    scale,
                    "Scale",
                    "Made up.",
                    50..=100,
                    100,
                )],
            );
        }
        let world = app.world_mut();
        let light = DirectionalLight {
            shadow_maps_enabled: true,
            ..DirectionalLight::default()
        };
        Self {
            camera: world.spawn(SceneCamera).id(),
            sun: world.spawn(light).id(),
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

    fn light(&mut self, word: &str) {
        let word = SettingValue::Text(word.to_owned());
        self.set(VOLUMETRIC_LIGHTING.name(), word);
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
}

#[test]
fn fog_is_lit_while_the_setting_is_on_and_nothing_stays() {
    let mut made = Made::new();
    made.at(15 * 60);
    made.light("high");
    // The steps on the camera, and whether the light and the box have their part.
    let state = |made: &Made, fog: Option<Entity>| {
        let world = made.app.world();
        let steps = world.entity(made.camera).get::<VolumetricFog>();
        let is_lit = world.entity(made.sun).contains::<VolumetricLight>();
        let is_there = fog.map(|fog| world.entity(fog).contains::<FogVolume>());
        (steps.map(|fog| fog.step_count), is_lit, is_there)
    };
    assert_eq!(state(&made, None), (None, false, None), "there is no fog");

    let fog = FogBox {
        place: Vec3::new(1.0, 2.0, 3.0),
        size: Vec3::new(4.0, 5.0, 6.0),
        density: 0.3,
        colour: Vec3::new(1.0, 0.5, 0.25),
    };
    let fog = made.app.world_mut().spawn(fog).id();
    for (word, steps) in [("high", 32), ("ultra", 64)] {
        made.light(word);
        assert_eq!(state(&made, Some(fog)), (Some(steps), true, Some(true)));
    }
    // It follows a change.
    made.app.world_mut().get_mut::<FogBox>(fog).unwrap().density = 0.6;
    made.app.update();
    let there = made.app.world().entity(fog);
    let (volume, at) = there.components::<(&FogVolume, &Transform)>();
    assert!((volume.density_factor - 0.6).abs() < 1e-6);
    assert_eq!(at.translation, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(at.scale, Vec3::new(4.0, 5.0, 6.0));

    // Fog without a light would only be dark, and a light without shadows does not say where a beam ends.
    let shadows = |made: &mut Made, on: bool| {
        let mut sun = made.app.world_mut().entity_mut(made.sun);
        sun.get_mut::<DirectionalLight>()
            .unwrap()
            .shadow_maps_enabled = on;
        made.app.update();
    };
    shadows(&mut made, false);
    assert_eq!(state(&made, Some(fog)), (None, false, Some(false)));
    shadows(&mut made, true);

    made.set(RENDER_SCALE, SettingValue::Integer(99));
    assert_eq!(state(&made, Some(fog)), (None, false, Some(false)));
    made.set(RENDER_SCALE, SettingValue::Integer(100));
    assert_eq!(state(&made, Some(fog)), (Some(64), true, Some(true)));

    made.light("off");
    assert_eq!(state(&made, Some(fog)), (None, false, Some(false)));
    made.light("high");
    assert_eq!(REAL.name(), REAL_SKY);
    made.set(REAL_SKY, SettingValue::Bool(false));
    assert_eq!(state(&made, Some(fog)), (None, false, Some(false)));
}
