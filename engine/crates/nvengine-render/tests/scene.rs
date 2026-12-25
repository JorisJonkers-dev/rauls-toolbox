// SPDX-License-Identifier: GPL-3.0-only

//! A made-up scene in an app without a simulation: the test hands in what the ticks of a frame gave.
//!
//! It is here and not beside the code, because the backend that hashes a frame is in `nvengine-testkit`, which knows this
//! crate from outside only.

use std::sync::Arc;

use bevy::app::{App, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::ResMut;
use bevy::math::Vec3;
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, Frame, LoopPlugins, Stage};
use nvengine_mirror::{MirrorIndices, MirrorPlugins};
use nvengine_render::{
    CameraState, CellId, GroundPoint, GroundState, InstanceId, LayerState, RenderBackend,
    RenderCaps, RenderPlugins, Renderer, Scene, SceneFrame, Sky,
};
use nvengine_testkit::{DigestBackend, Digests, made_up_sky};
use nvengine_world::WorldPlugins;
use nvsim_core::{EventSeq, ProjectionDelta, Tick};
use nvsim_world::Position;
use nvsim_world::rows::reference::ReferenceRow;

type Delta = ProjectionDelta<ReferenceRow>;

/// What the next frame gets in the place of what a simulation gives.
#[derive(Resource, Default)]
// state: presentation
struct Next {
    start: Option<Delta>,
    ticks: Vec<Delta>,
    fraction: f32,
}

fn hand_in(
    mut next: ResMut<'_, Next>,
    mut deltas: ResMut<'_, Deltas<ReferenceRow>>,
    mut frame: ResMut<'_, Frame>,
) {
    let next = std::mem::take(&mut *next);
    (deltas.start, deltas.ticks) = (next.start, next.ticks);
    frame.fraction = next.fraction;
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((LoopPlugins, MirrorPlugins, WorldPlugins, RenderPlugins))
        .init_resource::<Next>()
        .add_systems(Update, hand_in.after(Stage::Step).before(Stage::Mirror));
    app
}

fn id(local: u32) -> FormId {
    FormId::from_parts(0, local).unwrap()
}

/// A reference that stands so many metres to the right.
fn at(local: u32, metres: f32) -> (FormId, ReferenceRow) {
    let position = Position::new([metres * 70.0, 0.0, 0.0]).unwrap();
    let row = ReferenceRow {
        base: id(7),
        model: Some("meshes\\made\\up.nif".into()),
        position,
        space: None,
    };
    (id(local), row)
}

fn delta(added: &[(u32, f32)], changed: &[(u32, f32)], removed: &[u32]) -> Delta {
    let rows = |rows: &[(u32, f32)]| rows.iter().map(|(local, x)| at(*local, *x)).collect();
    Delta {
        tick: Tick(0),
        events: EventSeq(0),
        full: false,
        added: rows(added),
        changed: rows(changed),
        removed: removed.iter().copied().map(id).collect(),
    }
}

/// Shows a frame with these ticks, and gives the scene of it.
fn frame(app: &mut App, ticks: Vec<Delta>, fraction: f32) -> &SceneFrame {
    app.insert_resource(Next {
        start: None,
        ticks,
        fraction,
    });
    app.update();
    app.world().resource::<Scene>().frame()
}

fn changed(scene: &SceneFrame) -> Vec<FormId> {
    scene.meshes.changed().map(|id| id.0).collect()
}

/// Where a mesh stands after the last two ticks, in metres to the right.
fn stands(scene: &SceneFrame, local: u32) -> Option<[f32; 2]> {
    let id = InstanceId(id(local));
    let states = [scene.meshes.previous(id)?, scene.meshes.current(id)?];
    Some(states.map(|state| state.place.x))
}

fn watched(app: &mut App) -> Digests {
    let backend = DigestBackend::default();
    let digests = backend.digests();
    app.world_mut()
        .resource_mut::<Renderer>()
        .switch_to(backend);
    digests
}

#[test]
fn a_moved_reference_changes_the_digest_of_the_frame() {
    let mut app = app();
    let digests = watched(&mut app);
    frame(&mut app, vec![delta(&[(1, 1.0), (2, 5.0)], &[], &[])], 0.0);
    let still = digests.last();
    frame(&mut app, vec![delta(&[], &[], &[])], 0.0);
    assert_eq!(digests.last(), still);

    frame(&mut app, vec![delta(&[], &[(1, 3.0)], &[])], 0.0);
    let moving = digests.last();
    assert_ne!(moving, still);
    // Between two ticks it goes on moving, and then it is at rest in another place.
    frame(&mut app, Vec::new(), 0.5);
    let further = digests.last();
    assert!(![still, moving].contains(&further));
    frame(&mut app, vec![delta(&[], &[], &[])], 0.0);
    assert!(![still, moving, further].contains(&digests.last()));
    // Back where it was, everything is as at first.
    frame(&mut app, vec![delta(&[], &[(1, 1.0)], &[])], 0.0);
    frame(&mut app, vec![delta(&[], &[], &[])], 0.0);
    assert_eq!(digests.last(), still);
    assert_eq!(digests.all().len(), 7);
}

#[test]
fn a_backend_that_joins_late_gets_everything_as_new() {
    let ticks = [
        delta(&[(1, 1.0), (2, 5.0), (3, 9.0)], &[], &[]),
        delta(&[], &[(2, 6.0)], &[]),
        delta(&[(4, 0.0)], &[(1, 2.0)], &[3]),
        delta(&[], &[], &[]),
        delta(&[], &[(4, 1.0)], &[]),
    ];
    let mut first = app();
    let all = watched(&mut first);
    for tick in &ticks {
        frame(&mut first, vec![tick.clone()], 0.5);
    }
    let all = all.all();
    for joins in 1..ticks.len() {
        let mut late = app();
        let mut digests = Digests::default();
        for (number, tick) in ticks.iter().enumerate() {
            if number == joins {
                digests = watched(&mut late);
            }
            frame(&mut late, vec![tick.clone()], 0.5);
        }
        assert_eq!(digests.all(), all[joins..], "it joined at frame {joins}");
    }
}

#[test]
fn a_backend_that_takes_the_place_of_another_gets_everything_too() {
    let mut app = app();
    assert_eq!(app.world().resource::<Renderer>().capabilities(), None);
    let first = watched(&mut app);
    frame(&mut app, vec![delta(&[(1, 1.0)], &[], &[])], 0.0);
    let second = watched(&mut app);
    let can = app.world().resource::<Renderer>().capabilities();
    assert_eq!(can, Some(RenderCaps::default()));
    frame(&mut app, Vec::new(), 0.0);
    assert_eq!(second.all(), first.all());
}

#[test]
fn a_frame_lists_what_is_new_what_moves_what_came_to_rest_and_what_is_gone() {
    let mut app = app();
    let there = delta(&[(1, 1.0), (2, 5.0)], &[], &[]);
    let scene = frame(&mut app, vec![there], 0.0);
    assert_eq!(changed(scene), [id(1), id(2)]);
    assert_eq!(stands(scene, 1), Some([1.0, 1.0]));

    let scene = frame(&mut app, vec![delta(&[], &[(1, 3.0)], &[])], 0.0);
    assert_eq!(changed(scene), [id(1)]);
    assert_eq!(stands(scene, 1), Some([1.0, 3.0]));
    // Without a tick only the way between the two goes on.
    let scene = frame(&mut app, Vec::new(), 0.5);
    assert_eq!((changed(scene), scene.fraction), (vec![], 0.5));

    let scene = frame(&mut app, vec![delta(&[], &[], &[])], 0.0);
    assert_eq!(changed(scene), [id(1)]);
    assert_eq!(stands(scene, 1), Some([3.0, 3.0]));

    let scene = frame(&mut app, vec![delta(&[], &[], &[2])], 0.0);
    assert_eq!((changed(scene), stands(scene, 2)), (vec![id(2)], None));
    let scene = frame(&mut app, vec![delta(&[], &[], &[])], 0.0);
    assert_eq!(changed(scene), []);
}

#[test]
fn several_ticks_in_one_frame_leave_the_states_of_the_last_two() {
    let mut app = app();
    let ticks = vec![
        delta(&[(1, 1.0), (2, 0.0), (3, 0.0)], &[], &[]),
        delta(&[], &[(1, 2.0), (2, 4.0)], &[]),
        delta(&[], &[(1, 3.0)], &[3]),
    ];
    let scene = frame(&mut app, ticks, 0.0);
    assert_eq!(stands(scene, 1), Some([2.0, 3.0]));
    assert_eq!(stands(scene, 2), Some([4.0, 4.0]));
    // It came and went within the frame, so nobody has to know.
    assert_eq!(changed(scene), [id(1), id(2)]);
}

#[test]
fn after_a_load_the_scene_is_that_of_the_new_game() {
    let mut app = app();
    let digests = watched(&mut app);
    let there = delta(&[(1, 1.0), (2, 5.0), (3, 7.0)], &[], &[]);
    frame(&mut app, vec![there], 0.0);
    app.insert_resource(Next {
        start: Some(Delta {
            full: true,
            ..delta(&[(1, 4.0), (3, 7.0)], &[], &[])
        }),
        ..Next::default()
    });
    app.update();
    let scene = app.world().resource::<Scene>().frame();
    // It has a new entity and does not glide from where it stood before.
    assert_eq!(stands(scene, 1), Some([4.0, 4.0]));
    assert_eq!(stands(scene, 2), None);
    assert_eq!(changed(scene), [id(1), id(2), id(3)]);
    assert_eq!(digests.all().len(), 2);
}

#[test]
fn a_mesh_is_drawn_where_the_entity_of_its_reference_stands() {
    let mut app = app();
    frame(&mut app, vec![delta(&[(1, 1.0)], &[], &[])], 0.0);
    let ticks = vec![delta(&[], &[(1, 3.0)], &[])];
    let scene = frame(&mut app, ticks, 0.25);
    let id = InstanceId(id(1));
    let (from, to) = (scene.meshes.previous(id), scene.meshes.current(id));
    let drawn = from.unwrap().place.lerp(to.unwrap().place, scene.fraction);
    assert_eq!(drawn, Vec3::X * 1.5);
    let entity = app.world().resource::<MirrorIndices>().entity(id.0);
    let place = app.world().get::<Transform>(entity.unwrap()).unwrap();
    assert_eq!(place.translation, drawn);
}

#[test]
fn the_sky_goes_with_the_frame_and_is_the_same_one_until_somebody_changes_it() {
    let mut app = app();
    let digests = watched(&mut app);
    assert_eq!(frame(&mut app, Vec::new(), 0.0).sky, None);
    let plain = digests.last();

    let real = Arc::new(made_up_sky());
    app.insert_resource(Sky(Some(Arc::clone(&real))));
    for _ in 0..2 {
        let scene = frame(&mut app, Vec::new(), 0.0);
        assert!(Arc::ptr_eq(scene.sky.as_ref().unwrap(), &real));
        assert_ne!(digests.last(), plain);
    }
    // A backend that joins now gets it too.
    let late = watched(&mut app);
    frame(&mut app, Vec::new(), 0.0);
    assert_eq!(late.last(), digests.last());

    app.insert_resource(Sky::default());
    assert_eq!(frame(&mut app, Vec::new(), 0.0).sky, None);
    assert_eq!(late.last(), plain);
}

#[test]
fn a_reference_whose_object_has_no_model_is_not_in_the_scene() {
    let mut app = app();
    let mut ticks = vec![delta(&[(1, 1.0), (2, 5.0)], &[], &[])];
    ticks[0].added[0].1.model = None;
    let scene = frame(&mut app, ticks, 0.0);
    assert_eq!(changed(scene), [id(2)]);
    // One that loses its model is gone.
    let mut ticks = vec![delta(&[], &[(2, 6.0)], &[])];
    ticks[0].changed[0].1.model = None;
    let scene = frame(&mut app, ticks, 0.0);
    assert_eq!(changed(scene), [id(2)]);
    assert_eq!(scene.meshes.keys().len(), 0);
    let scene = frame(&mut app, vec![delta(&[], &[], &[1, 2])], 0.0);
    assert_eq!(changed(scene), []);
}

#[test]
fn the_scene_is_seen_from_where_the_camera_is_in_this_frame() {
    let mut app = app();
    let camera = CameraState {
        place: Vec3::new(1.0, 2.0, 3.0),
        ..CameraState::default()
    };
    app.insert_resource(camera);
    assert_eq!(frame(&mut app, Vec::new(), 0.0).camera, camera);
}

#[test]
fn the_ground_of_a_cell_is_in_the_digest_and_no_ground_is_not() {
    let hash = |ground: Option<GroundState>| {
        let mut frame = SceneFrame::default();
        frame.ground.begin();
        if let Some(ground) = ground {
            let ground = Arc::new(ground);
            frame.ground.set(CellId(id(1)), Arc::clone(&ground), ground);
        }
        let mut backend = DigestBackend::default();
        backend.submit(&frame);
        backend.digests().last()
    };
    let flat = || {
        let point = GroundPoint {
            place: Vec3::ZERO,
            normal: Vec3::Y,
            colour: [255; 3],
        };
        GroundState {
            points: vec![point; GroundState::SIDE * GroundState::SIDE],
            quarters: Default::default(),
        }
    };
    let changes: [fn(&mut GroundState); 6] = [
        |_| {},
        |ground| ground.points[7].place.y = 1.0,
        |ground| ground.points[7].normal = Vec3::X,
        |ground| ground.points[7].colour = [255, 254, 255],
        |ground| ground.quarters[1].base = Some("textures\\made\\sand.dds".into()),
        |ground| {
            let opacity = vec![9; GroundState::QUARTER_SIDE * GroundState::QUARTER_SIDE];
            ground.quarters[1].layers.push(LayerState {
                texture: None,
                opacity: opacity.into(),
            });
        },
    ];
    let hashes = changes.map(|change| {
        let mut ground = flat();
        change(&mut ground);
        hash(Some(ground))
    });
    let hashes: Vec<_> = hashes.into_iter().chain([hash(None)]).collect();
    for (number, one) in hashes.iter().enumerate() {
        assert!(!hashes[number + 1..].contains(one), "{number}");
    }
}

#[test]
fn the_triangles_of_a_quarter_cover_it_once_and_face_up() {
    let side = u16::try_from(GroundState::QUARTER_SIDE).unwrap();
    let mut squares = vec![0; usize::from(side - 1).pow(2)];
    for triangle in GroundState::triangles() {
        let [a, b, c] = triangle.map(|point| [point % side, point / side].map(i32::from));
        // Twice the area, which is above zero when the points go against the clock.
        let twice = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        assert_eq!(twice, 1, "{triangle:?}");
        let [west, south] = [0, 1].map(|axis| a[axis].min(b[axis]).min(c[axis]));
        squares[usize::try_from(south * i32::from(side - 1) + west).unwrap()] += 1;
    }
    assert!(squares.iter().all(|triangles| *triangles == 2));
}
