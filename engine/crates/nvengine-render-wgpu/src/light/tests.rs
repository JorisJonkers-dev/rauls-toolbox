// SPDX-License-Identifier: GPL-3.0-only

//! The systems without a graphics card: what they make is read from the entities.

use std::ops::Range;
use std::sync::Arc;

use bevy::ecs::query::Added;
use nvdata_resolve::FormId;
use nvengine_render::place::{FogState, SpotState, WallsState};
use nvengine_render::{RenderBackend, SceneFrame, SkyState};
use nvengine_settings::SettingValue;
use nvengine_testkit::made_up_sky;

use super::*;

/// The lights of an app, the frame that it shows, and the backend between them.
struct Lighting {
    app: App,
    backend: WgpuBackend,
    frame: SceneFrame,
}

impl Lighting {
    fn new() -> Self {
        let mut app = App::new();
        let backend = WgpuBackend::default();
        app.init_resource::<ViewValues>()
            .init_resource::<WallValues>();
        add(&mut app, &backend);
        add_sun(&mut app);
        let frame = SceneFrame::default();
        Self {
            app,
            backend,
            frame,
        }
    }

    fn frame(&mut self, change: impl FnOnce(&mut SceneFrame)) {
        self.frame.place.lamps.begin();
        change(&mut self.frame);
        self.backend.submit(&self.frame);
        self.app.update();
    }

    /// Every lamp by its number: its entity, and whether it is a bulb and a spot.
    fn lamps(&mut self) -> Vec<(u16, Entity, [bool; 2])> {
        let world = self.app.world_mut();
        let mut lamps =
            world.query::<(&SceneLamp, Entity, Option<&PointLight>, Option<&SpotLight>)>();
        let lamps = lamps.iter(world);
        let mut lamps: Vec<_> = lamps
            .map(|(lamp, entity, bulb, spot)| {
                (lamp.0.number, entity, [bulb.is_some(), spot.is_some()])
            })
            .collect();
        lamps.sort_unstable();
        lamps
    }

    /// The one light from one side: its strength, where it comes from, and whether it throws shadows.
    fn sun(&mut self) -> (f32, Vec3, bool) {
        let world = self.app.world_mut();
        let mut suns = world.query::<(&DirectionalLight, &Transform)>();
        let (sun, place) = suns.single(world).unwrap();
        let from = place.back().as_vec3();
        (sun.illuminance, from, sun.shadow_maps_enabled)
    }
}

fn id(number: u16) -> SourceId {
    let form = FormId::from_parts(0, 1).unwrap();
    SourceId { form, number }
}

fn lamp(radius: f32) -> LampState {
    LampState {
        place: Vec3::X,
        colour: Vec3::new(0.5, -0.25, 2.0),
        radius,
        exponent: 1.5,
        shadow: false,
        spot: None,
        walls: None,
    }
}

fn cone(angle: f32) -> LampState {
    LampState {
        shadow: true,
        spot: Some(SpotState {
            direction: Vec3::NEG_Y,
            angle,
        }),
        ..lamp(4.0)
    }
}

fn set(frame: &mut SceneFrame, number: u16, state: LampState) {
    frame.place.lamps.set(id(number), state.clone(), state);
}

#[test]
fn shadows_go_as_far_as_the_readme_says() {
    let far = shadows().bounds.into_iter().map(f32::round);
    assert_eq!(far.collect::<Vec<_>>(), [15.0, 47.0, 150.0]);
}

#[test]
fn a_lamp_is_one_entity_for_as_long_as_it_is_there() {
    let mut lighting = Lighting::new();
    lighting.frame(|frame| (0..300).for_each(|number| set(frame, number, lamp(4.0))));
    let before = lighting.lamps();
    assert_eq!(before.len(), 300);
    // One changes and one goes, and nobody touches the others.
    lighting.frame(|frame| {
        set(frame, 7, lamp(5.0));
        frame.place.lamps.remove(id(8));
    });
    let mut expected = before;
    expected.remove(8);
    assert_eq!(lighting.lamps(), expected);
    let world = lighting.app.world();
    let changed = world.get::<PointLight>(expected[7].1).unwrap();
    assert_eq!(changed.range, 5.0);

    // Another backend takes all of them away.
    lighting.backend = WgpuBackend::default();
    lighting.app.update();
    assert_eq!(lighting.lamps(), []);
}

#[test]
fn the_card_is_asked_only_for_many_lamps() {
    let mut lighting = Lighting::new();
    let may = GlobalClusterGpuSettings {
        initial_z_slice_list_capacity: 1,
        initial_index_list_capacity: 1,
    };
    lighting.app.insert_resource(GlobalClusterSettings {
        supports_storage_buffers: true,
        clustered_decals_are_usable: false,
        gpu_clustering: Some(may),
        max_uniform_buffer_clusterable_objects: 204,
        view_cluster_bindings_max_indices: 16_384,
    });
    ask_the_card(&mut lighting.app);
    let few = u16::try_from(FEW).unwrap();
    let has_shaders = lighting.app.world().resource::<HasShaders>().clone();
    let mut room_on_the_card = |lamps: Range<u16>, off: Option<u16>| {
        lighting.frame(|frame| {
            lamps.for_each(|number| set(frame, number, lamp(4.0)));
            if let Some(off) = off {
                frame.place.lamps.remove(id(off));
            }
        });
        let settings = lighting.app.world().resource::<GlobalClusterSettings>();
        let card = settings.gpu_clustering.as_ref();
        card.map(|card| card.initial_index_list_capacity)
    };
    // It begins, so that it has its shaders when it is asked later.
    assert_eq!(room_on_the_card(0..few, None), Some(PLACES[1]));
    has_shaders.0.store(true, Ordering::Relaxed);
    assert_eq!(room_on_the_card(0..0, None), None);
    // One more, in the frame in which it comes, and then one less.
    assert_eq!(room_on_the_card(few..few + 1, None), Some(PLACES[1]));
    assert_eq!(room_on_the_card(0..0, Some(3)), None);
}

#[test]
fn a_lamp_that_becomes_a_spot_is_no_bulb_any_more() {
    let mut lighting = Lighting::new();
    lighting.frame(|frame| set(frame, 1, lamp(4.0)));
    assert_eq!(lighting.lamps()[0].2, [true, false]);
    lighting.frame(|frame| set(frame, 1, cone(1.0)));
    let lamps = lighting.lamps();
    assert_eq!((lamps.len(), lamps[0].2), (1, [false, true]));
    lighting.frame(|frame| set(frame, 1, lamp(4.0)));
    let lamps = lighting.lamps();
    assert_eq!((lamps.len(), lamps[0].2), (1, [true, false]));
}

/// A part finds the lights by their marks, and switches on what Bevy has for them, once.
#[test]
fn what_a_part_switches_on_stays_when_a_light_changes() {
    type New<T> = (With<T>, Added<T>);
    let part = |mut suns: Query<'_, '_, &mut DirectionalLight, New<SceneSun>>,
                mut bulbs: Query<'_, '_, &mut PointLight, New<SceneLamp>>,
                mut spots: Query<'_, '_, &mut SpotLight, New<SceneLamp>>| {
        for mut sun in &mut suns {
            sun.contact_shadows_enabled = true;
        }
        for mut lamp in &mut bulbs {
            lamp.contact_shadows_enabled = true;
        }
        for mut lamp in &mut spots {
            lamp.contact_shadows_enabled = true;
        }
    };
    let mut lighting = Lighting::new();
    lighting.app.add_systems(Update, part.in_set(PartSystems));
    for step in [1.0, 2.0, 3.0] {
        lighting.frame(|frame| {
            set(frame, 1, lamp(step));
            set(frame, 2, cone(step / 4.0));
            frame.place.light = Some(LightState {
                from: Vec3::X,
                direct: Vec3::splat(step),
                around: Vec3::ZERO,
            });
        });
        let world = lighting.app.world_mut();
        let sun = world.query::<&DirectionalLight>().single(world).unwrap();
        let is = (sun.illuminance, sun.contact_shadows_enabled);
        assert_eq!(is, (step, true));
        let bulb = world.query::<&PointLight>().single(world).unwrap();
        assert_eq!((bulb.range, bulb.contact_shadows_enabled), (step, true));
        let spot = world.query::<&SpotLight>().single(world).unwrap();
        let is = (spot.outer_angle, spot.contact_shadows_enabled);
        assert_eq!(is, (step / 8.0, true));
    }
}

#[test]
fn every_value_of_a_lamp_reaches_bevy() {
    let (light, place) = bulb(&lamp(4.0), PointLight::default());
    // A colour below 0 stays there: such a lamp takes light away.
    assert_eq!(light.color, Color::linear_rgb(0.5, -0.25, 2.0));
    assert!((light.intensity / 4.0 / PI - LampState::WHITE).abs() < 0.01);
    assert_eq!((light.range, light.radius), (4.0, 1.5));
    assert!(!light.shadow_maps_enabled);
    assert_eq!(place.translation, Vec3::X);
    assert_eq!(spot(&lamp(4.0), SpotLight::default()).map(|_| ()), None);

    let (light, place) = spot(&cone(1.0), SpotLight::default()).unwrap();
    assert_eq!((light.range, light.radius), (4.0, 1.5));
    assert!(light.shadow_maps_enabled);
    assert!((light.outer_angle - 0.5).abs() < 1e-6 && light.inner_angle < light.outer_angle);
    assert!(place.forward().distance(Vec3::NEG_Y) < 1e-6);
    // Bevy has no cone that is wider than half a ball.
    assert!(
        spot(&cone(6.0), SpotLight::default())
            .unwrap()
            .0
            .outer_angle
            < PI / 2.0
    );
}

#[test]
fn the_light_of_a_room_takes_the_place_of_the_other_one_and_throws_no_shadow() {
    let mut lighting = Lighting::new();
    lighting.frame(|_| {});
    let plain = lighting.sun();
    let around = |lighting: &Lighting| lighting.app.world().resource::<ViewValues>().around;
    assert_eq!((plain.0, plain.2), (SUN, false));
    assert_eq!(around(&lighting), Vec3::splat(SKY * LightState::OF_A_SKY));

    let light = LightState {
        from: Vec3::X,
        direct: Vec3::new(100.0, 50.0, 0.0),
        around: Vec3::new(1.0, 2.0, 3.0),
    };
    lighting.frame(|frame| frame.place.light = Some(light));
    let (strength, from, has_shadows) = lighting.sun();
    assert_eq!((strength, has_shadows), (100.0, false));
    assert!(from.distance(Vec3::X) < 1e-6);
    assert_eq!(around(&lighting), light.around);

    lighting.frame(|frame| frame.place.light = None);
    assert_eq!(lighting.sun(), plain);
    assert_eq!(around(&lighting), Vec3::splat(SKY * LightState::OF_A_SKY));
}

#[test]
fn thick_clouds_take_up_to_half_of_the_sun_and_two_thirds_of_that_come_from_above() {
    let mut lighting = Lighting::new();
    let from = Vec3::new(0.8, 0.6, 0.0);
    let light = LightState {
        from,
        direct: Vec3::splat(1000.0),
        around: Vec3::splat(50.0),
    };
    // The strength of the sun, and what the clouds and the sun without them give to level ground.
    let mut under = |spread: f32, is_soft: bool, is_of_weather: bool, in_a_room: bool| {
        let mut settings = lighting.app.world_mut().resource_mut::<Settings>();
        settings
            .set(SOFT_UNDER_CLOUDS.name(), SettingValue::Bool(is_soft))
            .unwrap();
        lighting.frame(|frame| {
            let sky = SkyState {
                light,
                clear: 0.0,
                spread,
                is_of_weather,
                ..made_up_sky()
            };
            frame.sky = Some(Arc::new(sky));
            frame.place.light = in_a_room.then_some(light);
        });
        let view = *lighting.app.world().resource::<ViewValues>();
        let (strength, seen_from, _) = lighting.sun();
        assert!(seen_from.distance(from) < 1e-5);
        (strength, view.above, on_level(light, &view).x)
    };
    // The option is off, or no cloud spreads anything, whatever hides the sun.
    for (spread, is_soft) in [(1.0, false), (0.5, false), (0.0, true)] {
        let (strength, above, _) = under(spread, is_soft, true, false);
        assert_eq!((strength, above), (1000.0, Vec3::ZERO));
    }
    for is_of_weather in [false, true] {
        for (spread, strength) in [(0.2, 900.0), (1.0, 500.0)] {
            let (left, above, level) = under(spread, true, is_of_weather, false);
            assert!((left - strength).abs() < 0.01, "{left} of {strength}");
            let expected = level * (1000.0 - strength) / 1000.0 * 2.0 / 3.0;
            assert!((above - expected).abs().max_element() < 0.01, "{above}");
        }
    }
    // The number of the sun gets less with the angle, so level ground has less of its light than by the angle alone.
    let [light, number] = [false, true].map(|of_weather| under(1.0, true, of_weather, false).2);
    assert!((light - 1000.0 * from.y / PI).abs() < 0.01, "{light}");
    assert!(number < 0.9 * light, "{number} of {light}");
    // The clouds of the sky are nothing to a room.
    let (strength, above, _) = under(1.0, true, true, true);
    assert_eq!((strength, above), (1000.0, Vec3::ZERO));
}

#[test]
fn a_part_finds_the_values_of_its_frame() {
    let mut lighting = Lighting::new();
    let fog = FogState {
        colour: Vec3::ONE,
        near: 1.0,
        far: 2.0,
        power: 1.0,
        end: None,
    };
    lighting.frame(|frame| frame.place.fog = Some(fog));
    let values = lighting.app.world().resource::<ViewValues>();
    assert_eq!(values.fog, Some(fog));
}

#[test]
fn light_is_a_colour_and_a_strength() {
    let (colour, strength) = apart(Vec3::new(50.0, 100.0, 25.0));
    assert_eq!(strength, 100.0);
    assert_eq!(colour, LinearRgba::rgb(0.5, 1.0, 0.25).into());
    assert_eq!(apart(Vec3::ZERO).1, 0.0);
}

/// `light.wesl` finds the map of a lamp by the number that stands in the place of what only shadows of Bevy need.
#[test]
fn a_lamp_with_walls_has_the_number_of_its_map_and_loses_it_with_them() {
    let walls = |share: f32| WallsState {
        far: vec![7; usize::from(WallsState::SIDE).pow(2)].into(),
        share,
    };
    let mut lighting = Lighting::new();
    let mut marks = |bulb: LampState, spot: LampState| {
        lighting.frame(|frame| {
            set(frame, 1, bulb);
            set(frame, 2, spot);
        });
        let world = lighting.app.world_mut();
        let bulb = world.query::<&PointLight>().single(world).unwrap();
        let bulb = bulb.shadow_depth_bias;
        let spot = world.query::<&SpotLight>().single(world).unwrap();
        [bulb, spot.shadow_depth_bias]
    };
    let plain = [
        PointLight::DEFAULT_SHADOW_DEPTH_BIAS,
        SpotLight::DEFAULT_SHADOW_DEPTH_BIAS,
    ];
    let with = |lamp: LampState, share: Option<f32>| LampState {
        walls: share.map(walls),
        ..lamp
    };
    let cone = LampState {
        shadow: false,
        ..cone(1.0)
    };
    assert_eq!(marks(lamp(4.0), cone.clone()), plain);
    let half = [Some(0.5), Some(1.0)];
    let both = |[bulb, spot]: [Option<f32>; 2]| (with(lamp(4.0), bulb), with(cone.clone(), spot));
    let (bulb, spot) = both(half);
    assert_eq!(marks(bulb, spot), [1.25, 2.5]);
    let (bulb, spot) = both([None, Some(0.0)]);
    assert_eq!(marks(bulb, spot), [plain[0], 2.0]);
    // A spot with shadows of Bevy has what Bevy needs there.
    let (_, spot) = both([None, Some(1.0)]);
    let spot = LampState {
        shadow: true,
        ..spot
    };
    assert_eq!(marks(lamp(4.0), spot), plain);
}
