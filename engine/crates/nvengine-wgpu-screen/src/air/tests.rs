// SPDX-License-Identifier: GPL-3.0-only

//! What the camera, the light and the boxes of fog get, without a graphics card.

use bevy::app::{App, TaskPoolPlugin};
use bevy::ecs::entity::Entity;
use bevy::light::DirectionalLight;
use bevy::math::Vec3;
use nvengine_app::EnginePlugins;
use nvengine_assets::AssetPlugins;
use nvengine_looks::{LOOK, LooksPlugins, QUALITY};
use nvengine_render::{Scene, SkyState};
use nvengine_settings::{SettingDef, SettingKey, SettingValue, Settings, declare};
use nvengine_sky::{Civil, REAL, SkyTime};
use nvengine_wgpu_seam::sun::SunSeen;
use nvengine_wgpu_seam::{Beams, SceneCamera};

use super::fog::LitFog;
use super::rays::RaysFrom;
use super::{
    Fineness, FogBox, GOD_RAYS, OF_THE_MOON, REAL_SKY, VOLUMETRIC_LIGHTING, plainness,
    plainness_of_a_sun,
};
use crate::ScreenPlugins;

/// How many percent of the pixels of the window the world is drawn with along each side, as another folder has it.
const RENDER_SCALE: &str = "graphics.render-scale";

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
fn light_is_seen_best_in_the_air_from_a_low_sun_and_least_from_the_moon() {
    let near = |one: f32, other: f32| (one - other).abs() < 1e-6;
    // Up to five degrees, and at 40 and more.
    let sine = |degrees: f32| degrees.to_radians().sin();
    for low in [-1.0, 0.0, 5.0] {
        assert!(near(plainness_of_a_sun(sine(low)), 1.0), "{low}");
    }
    for high in [40.0, 60.0, 90.0] {
        assert!(near(plainness_of_a_sun(sine(high)), 0.5), "{high}");
    }
    let hours = (5..=40_u8).map(|degrees| plainness_of_a_sun(sine(f32::from(degrees))));
    let hours: Vec<_> = hours.collect();
    for pair in hours.windows(2) {
        // It never jumps while the sun goes up.
        assert!(pair[0] >= pair[1] && pair[0] - pair[1] < 0.03, "{pair:?}");
    }
    let least = hours.into_iter().fold(1.0, f32::min);
    assert!(OF_THE_MOON < least / 2.0, "the moon is {OF_THE_MOON}");
}

#[test]
fn thick_clouds_let_no_beam_through() {
    let mut made = Made::new();
    made.at(9 * 60);
    made.app.update();
    let sky = made.app.world().resource::<Scene>().frame().sky.clone();
    let sky = sky.expect("the sky is real");
    let under = |clear: f32| {
        plainness(&SkyState {
            clear,
            ..SkyState::clone(&sky)
        })
    };
    assert!(under(1.0) > 0.4, "{}", under(1.0));
    assert!((under(0.5) - under(1.0) / 2.0).abs() < 1e-6);
    assert_eq!(under(0.0), 0.0);
}

#[test]
fn only_the_original_look_keeps_a_part_of_the_glare_of_a_sliver_of_the_sun() {
    let mut made = Made::new();
    for (look, least) in [("original", 0.25), ("enhanced", 0.0), ("original", 0.25)] {
        made.set(LOOK.name(), SettingValue::Text(look.to_owned()));
        made.app.update();
        let sun = made.app.world().resource::<SunSeen>();
        assert!((sun.least - least).abs() < 1e-6, "{look}: {}", sun.least);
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
        let by_day = rays.direction == sun;
        // The setting is 40 of 100, of which a low sun has two fifths and the moon a fifth of that.
        let most = if by_day { 0.16 } else { 0.032 };
        assert!(
            rays.strength > 0.0 && rays.strength < most + 1e-6,
            "at {minutes}: {rays:?}"
        );
        assert!(by_day || rays.direction == moon);
        count[usize::from(!by_day)] += 1;
        if by_day && sun.y > 0.04 {
            assert!(rays.strength > 0.079, "at {minutes}: {rays:?}");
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
    let lit = |made: &Made| {
        made.app
            .world()
            .entity(made.camera)
            .get::<LitFog>()
            .cloned()
    };
    assert_eq!(lit(&made), None, "there is no fog");

    let fog = FogBox {
        place: Vec3::new(1.0, 2.0, 3.0),
        size: Vec3::new(4.0, 5.0, 6.0),
        density: 0.3,
        colour: Vec3::new(1.0, 0.5, 0.25),
    };
    let entity = made.app.world_mut().spawn(fog).id();
    let mut cells = Vec::new();
    for word in ["high", "ultra"] {
        made.light(word);
        let lit = lit(&made).expect("there is fog, and light");
        assert_eq!((lit.boxes, lit.light), (vec![fog], made.sun));
        let Fineness::Grid(sides) = lit.fineness else {
            panic!("{word} is worked out pixel by pixel");
        };
        cells.push(sides.iter().product::<u32>());
    }
    assert!(cells[1] > cells[0], "{cells:?}");
    // It is brightest while the sun is low.
    let mut brighter = |hour: u16| {
        made.at(hour * 60);
        made.app.update();
        lit(&made).expect("the sun is up").brighter
    };
    let [noon, afternoon, evening] = [12, 15, 16].map(&mut brighter);
    assert!(
        0.7 < noon && noon < afternoon && afternoon < evening && evening <= 1.5,
        "{noon} at noon, {afternoon} at three, {evening} at four"
    );
    // It follows a change.
    let thicker = FogBox {
        density: 0.6,
        ..fog
    };
    made.app.world_mut().entity_mut(entity).insert(thicker);
    made.app.update();
    assert_eq!(lit(&made).unwrap().boxes, [thicker]);

    // Fog without a light would only be dark, and a light without shadows does not say where a beam ends.
    let shadows = |made: &mut Made, on: bool| {
        let mut sun = made.app.world_mut().entity_mut(made.sun);
        sun.get_mut::<DirectionalLight>()
            .unwrap()
            .shadow_maps_enabled = on;
        made.app.update();
    };
    shadows(&mut made, false);
    assert_eq!(lit(&made), None);
    shadows(&mut made, true);

    // It is there with fewer pixels too.
    made.set(RENDER_SCALE, SettingValue::Integer(50));
    assert!(lit(&made).is_some());

    // Only a measurement wants the exact way, and only while the setting is on.
    made.app.insert_resource(Fineness::Pixels(1024));
    made.app.update();
    assert_eq!(lit(&made).unwrap().fineness, Fineness::Pixels(1024));
    made.light("off");
    assert_eq!(lit(&made), None);
    made.app.world_mut().remove_resource::<Fineness>();
    made.light("high");
    assert_eq!(REAL.name(), REAL_SKY);
    made.set(REAL_SKY, SettingValue::Bool(false));
    assert_eq!(lit(&made), None);
}

/// The look decides while the player has not chosen a value.
#[test]
fn the_original_look_has_no_light_in_the_air_but_that_of_the_files() {
    let mut made = Made::new();
    made.app.update();
    let beams = |made: &Made| *made.app.world().resource::<Beams>();
    let values = |made: &Made| {
        let settings = made.app.world().resource::<Settings>();
        (settings.get(GOD_RAYS), settings.get(VOLUMETRIC_LIGHTING))
    };
    assert_eq!(values(&made), (0, "off".to_owned()));
    assert_eq!(beams(&made), Beams::OfTheFiles);
    let words = [LOOK.name(), QUALITY.name()];
    let enhanced = ["enhanced", "high"].map(|word| SettingValue::Text(word.to_owned()));
    for (name, word) in words.into_iter().zip(enhanced) {
        made.set(name, word);
    }
    made.app.update();
    assert_eq!(values(&made), (60, "high".to_owned()));
    assert_eq!(beams(&made), Beams::Weaker(0.4));
    // The strength of the rays is that of the beams too, also where the sky has no sun.
    made.set(REAL_SKY, SettingValue::Bool(false));
    for (strength, part) in [(30, 0.2), (0, 0.0)] {
        made.set(GOD_RAYS.name(), SettingValue::Integer(strength));
        assert_eq!(beams(&made), Beams::Weaker(part));
    }
    made.set(LOOK.name(), SettingValue::Text("original".to_owned()));
    assert_eq!(beams(&made), Beams::OfTheFiles);
}
