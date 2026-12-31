// SPDX-License-Identifier: GPL-3.0-only

//! A made-up scene in an app without a simulation: the test hands in what the ticks of a frame gave.
//!
//! It is here and not beside the code, because the backend that hashes a frame is in `nvengine-testkit`, which knows this
//! crate from outside only.

use std::sync::Arc;
use std::time::Duration;

use bevy::app::{App, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::ResMut;
use bevy::math::{Quat, Vec3};
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, Frame, LoopPlugins, Stage};
use nvengine_mirror::{MirrorIndices, MirrorPlugins};
use nvengine_render::{
    CameraState, CellId, FigureState, Figures, GroundPoint, GroundState, InstanceId,
    LandDirections, LandTexture, LayerState, MeshState, RenderBackend, RenderCaps, RenderPlugins,
    Renderer, Scene, SceneFrame, SceneStage, Sky,
};
use nvengine_testkit::person::{ARMS, Stance, person};
use nvengine_testkit::{DigestBackend, Digests, made_up_sky};
use nvengine_world::{CameraSpace, Near, Portion, Stands, WorldPlugins};
use nvsim_core::{EventSeq, ProjectionDelta, Tick};
use nvsim_world::rows::reference::ReferenceRow;
use nvsim_world::{Position, Size, Space, Turn};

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
        turn: Turn::NONE,
        size: Size::ONE,
        space: None,
        is_disabled: false,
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
    let Stands(place) = app.world().get::<Stands>(entity.unwrap()).unwrap();
    assert_eq!(place.translation, drawn);
}

/// The first reference, a metre to the right, turned about the axis upwards and so large.
fn turned(degrees: f32, times: f32) -> (FormId, ReferenceRow) {
    let (id, row) = at(1, 1.0);
    let turn = Turn::new([0.0, 0.0, degrees.to_radians()]).unwrap();
    let size = Size::new(times).unwrap();
    (id, ReferenceRow { turn, size, ..row })
}

#[test]
fn a_mesh_is_turned_and_as_large_as_the_entity_of_its_reference() {
    let mut app = app();
    let digests = watched(&mut app);
    let mut there = delta(&[], &[], &[]);
    there.added = vec![turned(0.0, 2.5)];
    let scene = frame(&mut app, vec![there], 0.0);
    let state = scene.meshes.current(InstanceId(id(1))).unwrap();
    assert_eq!((state.rotation, state.size), (Quat::IDENTITY, 2.5));
    let still = digests.last();

    let mut turns = delta(&[], &[], &[]);
    turns.changed = vec![turned(90.0, 2.5)];
    let scene = frame(&mut app, vec![turns], 0.5);
    let [from, to] = [
        scene.meshes.previous(InstanceId(id(1))),
        scene.meshes.current(InstanceId(id(1))),
    ]
    .map(Option::unwrap);
    assert_ne!(digests.last(), still);
    // Clockwise from above, and half of the way in this frame.
    let half = from.rotation.slerp(to.rotation, scene.fraction);
    assert!(half.abs_diff_eq(Quat::from_rotation_y(-45_f32.to_radians()), 1e-6));
    let entity = app.world().resource::<MirrorIndices>().entity(id(1));
    let Stands(place) = app.world().get::<Stands>(entity.unwrap()).unwrap();
    assert!(place.rotation.abs_diff_eq(half, 1e-6), "{place:?}");
    assert_eq!(place.scale, Vec3::splat(2.5));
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

/// Somebody who stands so many metres to the right, with an arm that is bent like this.
fn somebody(metres: f32, arm: f32) -> FigureState {
    let stance = Stance::default().with(ARMS[0] + 1, Quat::from_rotation_x(arm));
    person(Vec3::X * metres, 0.0, &["meshes\\made\\body.nif"], &stance)
}

/// Shows a frame with these people, and gives the scene of it.
fn with<'a>(app: &'a mut App, people: &[(u32, FigureState)]) -> &'a SceneFrame {
    let people = people.iter().cloned();
    let people = people.map(|(local, state)| (InstanceId(id(local)), state));
    app.insert_resource(Figures(people.collect()));
    frame(app, Vec::new(), 0.5)
}

fn figures(scene: &SceneFrame) -> [Vec<FormId>; 2] {
    let changed = scene.figures.changed().map(|id| id.0).collect();
    [changed, scene.figures.keys().map(|id| id.0).collect()]
}

#[test]
fn everybody_is_in_the_frame_as_they_stand_in_it() {
    let mut app = app();
    let digests = watched(&mut app);
    with(&mut app, &[]);
    let empty = digests.last();
    let (one, two) = ((1, somebody(1.0, 0.0)), (2, somebody(2.0, 0.0)));
    let scene = with(&mut app, &[two.clone(), one.clone()]);
    assert_eq!(figures(scene), [vec![id(1), id(2)], vec![id(1), id(2)]]);
    let still = digests.last();
    // Whoever makes the same pose anew in every frame changes nothing.
    let scene = with(&mut app, &[(1, somebody(1.0, 0.0)), two.clone()]);
    assert_eq!(figures(scene), [vec![], vec![id(1), id(2)]]);
    assert_eq!(digests.last(), still);

    // The bent arm is in the frame in which it bends, in both states: nothing lies between two of them.
    let bent = somebody(1.0, 1.0);
    let scene = with(&mut app, &[(1, bent.clone()), two.clone()]);
    assert_eq!(figures(scene), [vec![id(1)], vec![id(1), id(2)]]);
    let key = InstanceId(id(1));
    assert_eq!(scene.figures.current(key), Some(&bent));
    assert_eq!(scene.figures.previous(key), Some(&bent));
    let moved = digests.last();
    assert!(![still, empty].contains(&moved));
    // A backend that joins now gets everybody as new.
    let late = watched(&mut app);
    with(&mut app, &[(1, bent), two.clone()]);
    assert_eq!(late.last(), moved);

    let scene = with(&mut app, &[two]);
    assert_eq!(figures(scene), [vec![id(1)], vec![id(2)]]);
    with(&mut app, &[]);
    assert_eq!(late.last(), empty);
}

#[test]
fn a_new_place_comes_in_cell_by_cell_the_nearest_first_and_goes_in_the_same_way() {
    let mut app = app();
    app.insert_resource(Portion::of(Some(Duration::ZERO)));
    let world = Space::World(id(90));
    // One thing in every cell from the third one in the west to the third one in the east, 58 metres each.
    let things = [-3, -2, -1, 0, 1, 2, 3].map(|cell| {
        let metres = (f32::from(i8::try_from(cell).unwrap()) + 0.5) * 4096.0 / 70.0;
        (u32::try_from(cell + 10).unwrap(), metres)
    });
    let mut there = delta(&things, &[], &[]);
    for (_, row) in &mut there.added {
        row.space = Some(world);
    }
    app.insert_resource(CameraSpace(Some(world)));
    // The camera looks to the east.
    app.insert_resource(CameraState {
        rotation: Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2),
        ..CameraState::default()
    });
    let mut order = changed(frame(&mut app, vec![there], 0.0));
    while app.world().resource::<Near>().coming() > 0 {
        let new = changed(frame(&mut app, Vec::new(), 0.0));
        assert!(new.len() <= 1, "{new:?}");
        order.extend(new);
    }
    assert_eq!(order[0], id(10));
    let mut beside = order[1..3].to_vec();
    beside.sort_unstable();
    assert_eq!(beside, [id(9), id(11)]);
    assert_eq!(order[3..], [id(12), id(13), id(8), id(7)]);

    app.insert_resource(CameraSpace(None));
    let mut left = order.len();
    while left > 0 {
        let scene = frame(&mut app, Vec::new(), 0.0);
        let now = scene.meshes.keys().len();
        assert!(left - now <= 1, "{now} of {left}");
        left = now;
    }
}

#[test]
fn who_is_too_far_away_or_in_another_space_is_left_out() {
    let mut app = app();
    let [world, room] = [Space::World(id(90)), Space::Inside(id(91))];
    let mut there = delta(&[(1, 0.0), (2, 0.0), (3, 0.0)], &[], &[]);
    there.added[0].1.space = Some(world);
    there.added[1].1.space = Some(room);
    app.insert_resource(CameraSpace(Some(world)));
    let people = |metres| [1, 2, 3].map(|local| (local, somebody(metres, 0.0)));
    app.insert_resource(Figures(
        people(1.0)
            .map(|(local, state)| (InstanceId(id(local)), state))
            .into(),
    ));
    let scene = frame(&mut app, vec![there], 0.0);
    // Nobody says where the third one is, so they are always shown.
    assert_eq!(figures(scene)[1], [id(1), id(3)]);
    // The place counts at which the figure stands, and not the one of the reference.
    assert_eq!(figures(with(&mut app, &people(5000.0)))[1], [id(3)]);
    app.insert_resource(CameraSpace(Some(room)));
    assert_eq!(figures(with(&mut app, &people(1.0)))[1], [id(2), id(3)]);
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

fn sand(directions: Option<LandDirections>) -> LandTexture {
    let colours = "textures\\made\\sand.dds".into();
    LandTexture {
        colours,
        directions,
    }
}

fn ripples(gloss: Option<u8>) -> LandDirections {
    let file = "textures\\made\\sand_n.dds".into();
    LandDirections { file, gloss }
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
    let changes: [fn(&mut GroundState); 9] = [
        |_| {},
        |ground| ground.points[7].place.y = 1.0,
        |ground| ground.points[7].normal = Vec3::X,
        |ground| ground.points[7].colour = [255, 254, 255],
        |ground| ground.quarters[1].base = Some(sand(None)),
        |ground| ground.quarters[1].base = Some(sand(Some(ripples(None)))),
        |ground| ground.quarters[1].base = Some(sand(Some(ripples(Some(0))))),
        |ground| ground.quarters[1].base = Some(sand(Some(ripples(Some(30))))),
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

/// A place of one thing and the ground of one cell, as code makes it.
fn stage() -> SceneStage {
    let thing = MeshState {
        model: "made/up.nif".into(),
        place: Vec3::X,
        rotation: Quat::IDENTITY,
        size: 1.0,
    };
    let point = GroundPoint {
        place: Vec3::ZERO,
        normal: Vec3::Y,
        colour: [255; 3],
    };
    let ground = GroundState {
        points: vec![point; GroundState::SIDE * GroundState::SIDE],
        quarters: Default::default(),
    };
    SceneStage {
        things: [(InstanceId(id(5)), thing)].into(),
        ground: [(CellId(id(6)), Arc::new(ground))].into(),
    }
}

#[test]
fn a_stage_is_in_the_scene_while_no_game_runs_and_goes_with_its_resource() {
    let mut app = app();
    app.insert_resource(stage());
    let scene = frame(&mut app, Vec::new(), 1.0);
    assert_eq!(stands(scene, 5), Some([1.0, 1.0]));
    assert!(scene.ground.current(CellId(id(6))).is_some());
    // Nothing of it is new in the next frame.
    assert_eq!(changed(frame(&mut app, Vec::new(), 1.0)), []);

    app.world_mut().remove_resource::<SceneStage>();
    let scene = frame(&mut app, Vec::new(), 1.0);
    assert_eq!(stands(scene, 5), None);
    assert!(scene.ground.current(CellId(id(6))).is_none());
    // A game that comes after it has its things as always.
    let scene = frame(&mut app, vec![delta(&[(1, 3.0)], &[], &[])], 1.0);
    assert_eq!(changed(scene), [id(1)]);
}
