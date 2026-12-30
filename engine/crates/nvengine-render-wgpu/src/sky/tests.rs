// SPDX-License-Identifier: GPL-3.0-only

//! The systems without a graphics card: what they make is read from the entities and the materials.

use bevy::asset::AssetApp;
use bevy::ecs::change_detection::{DetectChanges, Tick};
use bevy::light::DirectionalLight;
use bevy::pbr::StandardMaterial;
use nvengine_assets::AssetPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_render::{CameraState, LightState, RenderBackend, SceneFrame};
use nvengine_settings::{Settings, SettingsPlugins};
use nvengine_sky::{Civil, MILKY_WAY_MAP, MOON_MAP, PLACE, PLACES, SkyPlugins, SkyTime};
use nvengine_wgpu_seam::ViewValues;
use nvplay_contract::describe::SettingValue;

use super::*;
use crate::light;

struct Painting {
    app: App,
    backend: WgpuBackend,
    frame: SceneFrame,
}

impl Painting {
    fn new() -> Self {
        let mut app = App::new();
        let backend = WgpuBackend::default();
        app.add_plugins(AssetPlugins)
            .init_asset::<StandardMaterial>()
            .init_resource::<ViewValues>()
            .init_resource::<SunSeen>()
            .insert_resource(SunBuffer(Handle::default()))
            .insert_resource(ViewBuffer(Handle::default()));
        light::add(&mut app, &backend);
        light::add_sun(&mut app);
        add(&mut app, &backend);
        Self {
            app,
            backend,
            frame: SceneFrame::default(),
        }
    }

    fn show(&mut self, sky: Option<&Arc<SkyState>>) {
        self.frame.sky = sky.cloned();
        self.backend.submit(&self.frame);
        self.app.update();
    }

    fn entities(&self) -> u32 {
        self.app.world().entities().count_spawned()
    }

    /// How many of the two entities of a real sky are hidden.
    fn hidden(&mut self) -> usize {
        let world = self.app.world_mut();
        let mut parts = world.query_filtered::<&Visibility, With<Overhead>>();
        let parts = parts.iter(world);
        parts.filter(|part| **part == Visibility::Hidden).count()
    }

    /// The light of the sun with its way, and that from the whole sky.
    fn light(&mut self) -> (f32, Vec3, f32) {
        let world = self.app.world_mut();
        let around = world.resource::<ViewValues>().around.max_element();
        let mut suns = world.query::<(&DirectionalLight, &Transform)>();
        let (sun, place) = suns.single(world).unwrap();
        (sun.illuminance, place.back().as_vec3(), around)
    }

    /// When the materials, the meshes and the pictures were last written.
    fn written(&self) -> [u32; 4] {
        let world = self.app.world();
        [
            world.resource_ref::<Assets<AirMaterial>>().last_changed(),
            world.resource_ref::<Assets<StarMaterial>>().last_changed(),
            world.resource_ref::<Assets<Mesh>>().last_changed(),
            world.resource_ref::<Assets<Image>>().last_changed(),
        ]
        .map(Tick::get)
    }
}

/// The real sky at noon and at midnight of a day, with the same stars.
fn skies() -> [Arc<SkyState>; 2] {
    let mut app = App::new();
    app.add_plugins((SettingsPlugins, LoopPlugins, SkyPlugins))
        .init_resource::<CameraState>();
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let place = SettingValue::Text(PLACES[0].0.to_owned());
    settings.set(PLACE.name(), place).unwrap();
    [43_200.0, 0.0].map(|seconds| {
        let civil = Civil::new(2281, 10, 19, seconds).unwrap();
        app.insert_resource(SkyTime(Some(civil)));
        app.update();
        let sky = app.world().resource::<nvengine_render::Sky>();
        sky.0.clone().unwrap()
    })
}

#[test]
fn a_real_sky_is_two_entities_and_the_plain_one_is_none() {
    let mut painting = Painting::new();
    painting.show(None);
    let (empty, plain) = (painting.entities(), painting.light());
    let [noon, midnight] = skies();
    painting.show(Some(&noon));
    assert_eq!(painting.entities(), empty + 2);
    assert!(painting.light().1.distance(noon.light.from) < 1e-6);
    painting.show(Some(&midnight));
    assert_eq!(painting.entities(), empty + 2);
    assert!(painting.light().0 < plain.0 && painting.light().2 < plain.2);
    painting.show(None);
    assert_eq!((painting.entities(), painting.light()), (empty, plain));
    // The map of the moon and the squares of the stars are not kept either.
    painting.show(None);
    let world = painting.app.world();
    assert!(world.resource::<Assets<AirMaterial>>().is_empty());
    assert!(world.resource::<Assets<StarMaterial>>().is_empty());
}

#[test]
fn a_backend_that_is_switched_off_takes_its_sky_with_it() {
    let mut painting = Painting::new();
    painting.show(None);
    let (empty, plain) = (painting.entities(), painting.light());
    painting.show(Some(&skies()[0]));
    painting.backend = WgpuBackend::default();
    painting.app.update();
    assert_eq!((painting.entities(), painting.light()), (empty, plain));
}

#[test]
fn in_a_room_the_sky_is_hidden_and_kept() {
    let mut painting = Painting::new();
    let noon = &skies()[0];
    painting.show(Some(noon));
    let (entities, light, written) = (painting.entities(), painting.light(), painting.written());
    assert_eq!(painting.hidden(), 0);

    let room = LightState {
        from: Vec3::Y,
        direct: Vec3::ONE,
        around: Vec3::ONE,
    };
    painting.frame.place.light = Some(room);
    painting.show(Some(noon));
    assert_eq!((painting.hidden(), painting.entities()), (2, entities));
    let (strength, from, around) = painting.light();
    assert!((strength, around) == (1.0, 1.0) && from.distance(Vec3::Y) < 1e-6);
    painting.frame.place.light = None;
    painting.show(Some(noon));
    assert_eq!((painting.hidden(), painting.light()), (0, light));
    assert_eq!(painting.written(), written);
}

#[test]
fn nothing_is_written_while_the_sky_is_the_same() {
    let mut painting = Painting::new();
    let [noon, midnight] = skies();
    for sky in [None, Some(&noon)] {
        painting.show(sky);
        let before = painting.written();
        painting.show(sky);
        assert_eq!(painting.written(), before);
    }
    // Another hour of the same year has new numbers, and neither new squares nor a new map.
    let before = painting.written();
    painting.show(Some(&midnight));
    let now = painting.written();
    assert!(now[0] > before[0] && now[1] > before[1]);
    assert_eq!(now[2..], before[2..]);
}

#[test]
fn another_map_takes_the_place_of_the_first() {
    let mut painting = Painting::new();
    let [noon, _] = skies();
    painting.show(Some(&noon));
    let shown = |painting: &Painting| {
        let world = painting.app.world();
        let mut airs = world.resource::<Assets<AirMaterial>>().iter();
        let air = airs.next().unwrap().1;
        [air.map.clone(), air.milky_way.clone()]
    };
    let first = shown(&painting);
    let mut other = SkyState::clone(&noon);
    // One at a time, and the other one stays.
    other.moon.map = MILKY_WAY_MAP;
    painting.show(Some(&Arc::new(other.clone())));
    let second = shown(&painting);
    assert!(first[0] != second[0] && first[1] == second[1]);
    other.milky_way.map = MOON_MAP;
    painting.show(Some(&Arc::new(other)));
    let third = shown(&painting);
    assert!(second[0] == third[0] && second[1] != third[1]);
    let images = painting.app.world().resource::<Assets<Image>>();
    assert!(third.iter().all(|map| images.contains(map)));
}

#[test]
fn only_light_from_the_sun_or_the_moon_throws_shadows() {
    let mut painting = Painting::new();
    let shadows = |painting: &mut Painting| {
        let world = painting.app.world_mut();
        let mut suns = world.query::<&DirectionalLight>();
        suns.single(world).unwrap().shadow_maps_enabled
    };
    painting.show(None);
    assert!(!shadows(&mut painting), "the plain sky has none");
    let [noon, _] = skies();
    painting.show(Some(&noon));
    assert!(shadows(&mut painting));
    let mut dark = SkyState::clone(&noon);
    dark.light.direct = Vec3::ZERO;
    painting.show(Some(&Arc::new(dark)));
    assert!(!shadows(&mut painting));
    painting.show(Some(&noon));
    painting.show(None);
    assert!(!shadows(&mut painting));
}

#[test]
fn every_star_and_every_planet_has_a_square() {
    let [sky, _] = skies();
    let squares = squares(&sky.stars);
    assert_eq!(squares.count_vertices(), (sky.stars.len() + PLANETS) * 4);
    let Some(Indices::U32(triangles)) = squares.indices() else {
        panic!("there are too many corners for small numbers")
    };
    assert_eq!(triangles.len(), (sky.stars.len() + PLANETS) * 6);
}

#[test]
fn the_map_has_smaller_pictures_down_to_one_line() {
    let map = map(MOON_MAP);
    assert_eq!(map.texture_descriptor.size.width, 2048);
    assert_eq!(map.texture_descriptor.mip_level_count, 11);
    let sizes = (0..11).map(|level| (2048 >> level) * (1024 >> level) * 4);
    let data = map.data.unwrap();
    assert_eq!(data.len(), sizes.sum::<usize>());
    // The last one has two pixels, and each is the middle of a half of the moon. The far side, of which
    // both have a half, and the near one have about the same brightness from east to west.
    let last = &data[data.len() - 8..];
    assert!(last[0].abs_diff(last[4]) < 20 && last[0] > 150, "{last:?}");
}

#[test]
fn a_smaller_picture_has_the_middle_of_four_pixels() {
    let row = |numbers: [u8; 4]| numbers.map(|number| [number, 2 * number, 0, 255]);
    let picture = [row([1, 3, 10, 10]), row([5, 7, 20, 21])];
    let picture = picture.as_flattened().as_flattened();
    assert_eq!(half(picture, 4), [4, 8, 0, 255, 15, 31, 0, 255]);
}
