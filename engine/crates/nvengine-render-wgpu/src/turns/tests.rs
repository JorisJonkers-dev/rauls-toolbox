// SPDX-License-Identifier: GPL-3.0-only

use bevy::app::{App, Update};
use bevy::camera::{Camera, PerspectiveProjection};
use bevy::ecs::system::RunSystemOnce;
use bevy::ecs::world::World;
use bevy::light::cascade::build_directional_light_cascades;
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::math::{Quat, Vec3};
use bevy::transform::components::Transform;

use super::*;

const FRAME: Duration = Duration::from_millis(2);

/// A camera and a sun, with the maps that Bevy makes for them.
struct Made {
    app: App,
    eye: Entity,
    sun: Entity,
    turns: Turns,
    now: Duration,
}

impl Made {
    fn new(frame: Duration) -> Self {
        let mut app = App::new();
        app.insert_resource(DirectionalLightShadowMap { size: 2048 })
            .add_systems(Update, build_directional_light_cascades);
        let projection = Projection::Perspective(PerspectiveProjection {
            aspect_ratio: 16.0 / 9.0,
            ..PerspectiveProjection::default()
        });
        let camera = (Camera::default(), projection, GlobalTransform::IDENTITY);
        let eye = app.world_mut().spawn(camera).id();
        let down = Transform::IDENTITY.looking_to(Vec3::new(0.4, -1.0, 0.3), Vec3::Y);
        let config = CascadeShadowConfigBuilder {
            num_cascades: 3,
            first_cascade_far_bound: 15.0,
            maximum_distance: 150.0,
            ..CascadeShadowConfigBuilder::default()
        };
        let sun = DirectionalLight {
            shadow_maps_enabled: true,
            ..DirectionalLight::default()
        };
        let sun = (
            sun,
            config.build(),
            Cascades::default(),
            GlobalTransform::from(down),
        );
        let sun = app.world_mut().spawn(sun).id();
        let turns = Turns {
            frame,
            ..Turns::default()
        };
        Self {
            app,
            eye,
            sun,
            turns,
            now: Duration::ZERO,
        }
    }

    /// The next frame, with the camera there. Gives the maps as Bevy made them and as they are used, and what the camera sees.
    fn frame(&mut self, camera: Transform) -> (Vec<Cascade>, Vec<Cascade>, Vec<[Vec3A; 8]>) {
        let mut eye = self.app.world_mut().entity_mut(self.eye);
        let place = GlobalTransform::from(camera);
        eye.insert(place);
        self.app.update();
        let world = self.app.world();
        let sun = world.entity(self.sun);
        let maps = sun.get::<Cascades>().unwrap().cascades[&self.eye].clone();
        let config = sun.get::<CascadeShadowConfig>().unwrap();
        let projection = world.entity(self.eye).get::<Projection>().unwrap();
        let seen = slices(config, &place.affine(), projection);
        self.turns.number += 1;
        self.turns.kept.clear();
        let mut used = maps.clone();
        self.turns.choose(self.now, &seen, &mut used);
        self.now += self.turns.frame;
        (maps, used, seen)
    }

    fn drawn(&self) -> usize {
        self.turns.kept.iter().filter(|kept| !**kept).count()
    }
}

/// The camera walks and looks around, as somebody does who turns once in two seconds.
fn walks(frame: u16) -> Transform {
    let frame = f32::from(frame);
    let way = Vec3::new(3.0, 1.7, -7.0) + Vec3::X * 0.01 * frame;
    let turned = Quat::from_rotation_y(0.006 * frame) * Quat::from_rotation_x(-0.1);
    Transform::from_translation(way).with_rotation(turned)
}

#[test]
fn each_frame_draws_one_map_of_three() {
    let mut made = Made::new(FRAME);
    made.frame(walks(0));
    assert_eq!(made.drawn(), 3, "there is none to keep");
    let more = (1..400).filter(|frame| {
        made.frame(walks(*frame));
        assert!(made.drawn() > 0, "one has its turn");
        made.drawn() > 1
    });
    // The camera sometimes sees past the edge of a map while it turns.
    let more = more.count();
    assert!(more < 40, "{more} of 400 frames drew more than one");
}

#[test]
fn a_map_holds_what_the_camera_sees_and_is_never_old() {
    let mut made = Made::new(FRAME);
    let mut drawn = [Duration::ZERO; 3];
    for frame in 0..400 {
        let now = made.now;
        let (_, used, seen) = made.frame(walks(frame));
        for number in 0..3 {
            if made.turns.kept[number] {
                assert!(holds(&used[number], &seen[number]));
                assert!(now < drawn[number] + OLDEST[number]);
            } else {
                drawn[number] = now;
            }
        }
    }
}

#[test]
fn a_kept_map_has_its_shadows_where_they_were() {
    let mut made = Made::new(FRAME);
    let (_, first, _) = made.frame(walks(0));
    let (new, used, _) = made.frame(walks(1));
    let kept: Vec<_> = made.turns.kept.clone();
    assert!(kept.contains(&true));
    for number in (0..3).filter(|number| kept[*number]) {
        assert_eq!(used[number].clip_from_world, first[number].clip_from_world);
        assert_ne!(used[number].clip_from_world, new[number].clip_from_world);
    }
}

#[test]
fn a_slow_frame_draws_all_maps() {
    for frame in [6, 10, 16] {
        let mut made = Made::new(Duration::from_millis(frame));
        for frame in 0..20 {
            made.frame(walks(frame));
            assert_eq!(made.drawn(), 3);
        }
    }
}

#[test]
fn a_camera_that_is_elsewhere_has_new_maps() {
    let mut made = Made::new(FRAME);
    made.frame(walks(0));
    made.frame(walks(1));
    assert!(made.drawn() < 3);
    made.frame(Transform::from_xyz(400.0, 2.0, 90.0));
    assert_eq!(made.drawn(), 3);
}

#[test]
fn every_frame_draws_as_many_as_the_others() {
    for (frame, count) in [(1, 1), (2, 1), (3, 2), (4, 2), (7, 3)] {
        let frame = Duration::from_millis(frame);
        let mut each = [0; 3];
        for number in 0..4 {
            let turn = turn(frame, number);
            assert_eq!(turn.iter().filter(|drawn| **drawn).count(), count);
            for (each, drawn) in each.iter_mut().zip(turn) {
                *each += usize::from(drawn);
            }
        }
        assert!(each.iter().all(|drawn| *drawn > 0), "none is left out");
    }
}

/// Along the light a map becomes longer to both sides, and a place keeps the dot in which it lies.
#[test]
fn a_deeper_map_has_every_dot_where_it_was() {
    let mut made = Made::new(FRAME);
    let (maps, _, seen) = made.frame(walks(0));
    for (map, seen) in maps.into_iter().zip(seen) {
        let mut deeper = map.clone();
        deepen(&mut deeper);
        for corner in seen {
            let was = map.clip_from_world.transform_point3a(corner);
            let is = deeper.clip_from_world.transform_point3a(corner);
            assert_eq!((was.x, was.y), (is.x, is.y));
            assert!(is.z > 0.01 && is.z < 0.99, "{is}");
        }
        let both = deeper.clip_from_world * deeper.world_from_cascade;
        assert!(both.abs_diff_eq(deeper.clip_from_cascade, 1e-3));
    }
}

/// A guest is drawn before the scene, so it looks into the maps with the numbers of the frame before.
#[test]
fn a_guest_has_the_numbers_of_the_maps_on_the_card() {
    let mut made = Made::new(FRAME);
    let turns = take_turns.after(build_directional_light_cascades);
    made.app
        .init_resource::<Turns>()
        .init_resource::<Time<Real>>()
        .add_systems(Update, turns);
    let world = made.app.world_mut();
    world.entity_mut(made.eye).insert(SceneCamera);
    world.entity_mut(made.sun).insert(SceneSun);
    let lens = world.entity(made.eye).get::<Projection>().unwrap().clone();
    let guest = (
        Camera::default(),
        lens,
        GlobalTransform::IDENTITY,
        SharesShadows,
    );
    let guest = world.spawn(guest).id();
    let mut maps = |number: u16| {
        made.frame(walks(number));
        let sun = made.app.world().entity(made.sun);
        let all = &sun.get::<Cascades>().unwrap().cascades;
        let numbers = |camera: Entity| {
            let maps = all[&camera].iter();
            maps.map(|map| map.clip_from_world).collect::<Vec<_>>()
        };
        (numbers(made.eye), numbers(guest))
    };
    let (first, _) = maps(0);
    // Far enough for other numbers.
    let (second, guest) = maps(100);
    assert_eq!(guest, first);
    let (_, guest) = maps(200);
    assert_eq!(guest, second);
}

#[test]
fn nothing_is_listed_for_the_maps_of_a_guest() {
    let mut world = World::new();
    let [scene, guest] = [(); 2].map(|()| world.spawn_empty().id());
    world.entity_mut(guest).insert(SharesShadows);
    let mut lists = CascadesVisibleEntities::default();
    for camera in [scene, guest] {
        lists.entities.insert(camera, Vec::new());
    }
    let sun = world.spawn(lists).id();
    world.run_system_once(leave_out).unwrap();
    let lists = world.entity(sun).get::<CascadesVisibleEntities>().unwrap();
    assert!(lists.entities.keys().eq([&scene]));
}

#[test]
fn a_guest_draws_no_maps() {
    let mut world = World::new();
    let mut view = || {
        let light = LightEntity::Directional {
            light_entity: Entity::PLACEHOLDER,
            cascade_index: 0,
        };
        let map = world.spawn(light).id();
        let lights = ViewLightEntities { lights: vec![map] };
        (world.spawn(lights).id(), map)
    };
    let [(scene, own), (guest, other)] = [view(), view()];
    world.insert_resource(Guests(vec![guest]));
    world.run_system_once(share).unwrap();
    let lights = |view: Entity| world.entity(view).get::<ViewLightEntities>().unwrap();
    assert_eq!(lights(scene).lights, [own]);
    assert!(world.entity(own).contains::<LightEntity>());
    assert_eq!(lights(guest).lights, Vec::<Entity>::new());
    assert!(!world.entity(other).contains::<LightEntity>());
}
