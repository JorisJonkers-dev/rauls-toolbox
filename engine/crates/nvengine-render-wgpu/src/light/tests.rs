// SPDX-License-Identifier: GPL-3.0-only

//! The systems without a graphics card: what they make is read from the entities.

use std::ops::Range;
use std::sync::Arc;

use bevy::ecs::query::Added;
use nvdata_resolve::FormId;
use nvengine_render::place::{FogState, SpotState};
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
        app.init_resource::<ViewValues>();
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

/// What level ground and a wall that faces the sun get from both lights, in the red part.
fn on_ground_and_wall(strength: f32, from: Vec3, around: Vec3) -> [f32; 2] {
    let across = from.x.hypot(from.z);
    [from.y, across].map(|part| strength * part / PI + around.x)
}

#[test]
fn under_thick_clouds_the_light_is_soft_and_level_ground_is_as_light_as_before() {
    let mut lighting = Lighting::new();
    let from = Vec3::new(0.8, 0.6, 0.0);
    let light = LightState {
        from,
        direct: Vec3::splat(1000.0),
        around: Vec3::splat(50.0),
    };
    let mut under = |clear: f32, is_soft: bool, in_a_room: bool| {
        let mut settings = lighting.app.world_mut().resource_mut::<Settings>();
        settings
            .set(SOFT_UNDER_CLOUDS.name(), SettingValue::Bool(is_soft))
            .unwrap();
        lighting.frame(|frame| {
            let sky = SkyState {
                light,
                clear,
                ..made_up_sky()
            };
            frame.sky = Some(Arc::new(sky));
            frame.place.light = in_a_room.then_some(light);
        });
        let around = lighting.app.world().resource::<ViewValues>().around;
        let (strength, seen_from, _) = lighting.sun();
        assert!(seen_from.distance(from) < 1e-5);
        (strength, on_ground_and_wall(strength, from, around))
    };
    let (_, [ground, wall]) = under(1.0, true, false);
    // The option is off, or no cloud is there.
    for (clear, is_soft) in [(0.0, false), (0.5, false), (1.0, true)] {
        assert_eq!(under(clear, is_soft, false), (1000.0, [ground, wall]));
    }
    for (clear, strength) in [(0.5, 600.0), (0.0, 200.0)] {
        let (left, [soft_ground, soft_wall]) = under(clear, true, false);
        assert!((left - strength).abs() < 0.01, "{left} of {strength}");
        assert!(
            (soft_ground - ground).abs() < 0.01,
            "{soft_ground} {ground}"
        );
        assert!(soft_wall < wall, "{soft_wall} {wall}");
    }
    // The clouds of the sky are nothing to a room.
    assert_eq!(under(0.0, true, true).0, 1000.0);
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
