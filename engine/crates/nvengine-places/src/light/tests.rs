// SPDX-License-Identifier: GPL-3.0-only

//! The light in an app without a window. The rows are made up and handed in where the simulation would give them.

use std::sync::Arc;

use bevy::math::Vec3;
use bevy::time::TimeUpdateStrategy;
use nvdata_nif::figure::{Figure, Node};
use nvdata_nif::model::Transform;
use nvdata_testkit::TempDir;
use nvdata_testkit::modfolder::ModFolder;
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_actors::ActorPlugins;
use nvengine_assets::{AssetPlugins, AssetSource, GameFiles, Layers};
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_render::place::{DomeState, FogState};
use nvengine_render::{InstanceId, LightState, RenderPlugins, Scene, light_of_number};
use nvengine_settings::SettingValue;
use nvengine_sky::{WeatherDome, WeatherFog};
use nvengine_world::WorldPlugins;
use nvengine_world::axes::to_bevy;
use nvsim_actors::rows::person::PersonRow;
use nvsim_actors::{FIRST, Look};
use nvsim_core::{EventSeq, Grants, Tick};
use nvsim_game::{Setup, Simulation};
use nvsim_light::{Lamp, LampMark, Marks, RoomLight};
use nvsim_testkit::{Plugins, id, schema};
use nvsim_world::rows::reference::ReferenceRow;
use nvsim_world::{Position, Size, Turn};

use super::*;

pub const HALL: u32 = 0x100;
const SHED: u32 = 0x101;
const STREET: u32 = 0x200;
/// The body of the player.
const ANNA: u32 = 0x10;

pub fn inside(cell: u32) -> Space {
    Space::Inside(id(0, cell))
}

/// The light of a white lamp with half of its strength: that of half of the number 1.
pub fn half() -> f32 {
    light_of_number(Vec3::splat(0.5)).x
}

/// A white lamp in the hall that reaches four metres and has half of its strength.
pub fn hangs(place: [f32; 3]) -> HangingLamp {
    HangingLamp {
        lamp: id(0, 1),
        shines: Lamp {
            radius: 280.0,
            colour: [255; 3],
            marks: Marks::default(),
            falloff_exponent: 1.5,
            field_of_view: 60.0,
            fade: 0.5,
        },
        is_on: true,
        glow: None,
        space: inside(HALL),
        position: Position::new(place).unwrap(),
        turn: Turn::NONE,
    }
}

/// A room with a white light around and a thin fog.
fn lit() -> LitRoom {
    LitRoom {
        light: Some(RoomLight {
            ambient: [255; 3],
            fog_far: 700.0,
            ..RoomLight::default()
        }),
        is_like_outside: false,
    }
}

pub fn delta<R>(
    added: Vec<(u32, R)>,
    changed: Vec<(u32, R)>,
    removed: &[u32],
) -> ProjectionDelta<R> {
    let ids = |rows: Vec<(u32, R)>| rows.into_iter().map(|(local, row)| (id(0, local), row));
    ProjectionDelta {
        tick: Tick(1),
        events: EventSeq(0),
        full: false,
        added: ids(added).collect(),
        changed: ids(changed).collect(),
        removed: removed.iter().map(|local| id(0, *local)).collect(),
    }
}

/// What the next frame gets in the place of what a simulation gives.
#[derive(Resource, Default)]
// state: presentation
struct Next {
    rooms: Vec<ProjectionDelta<LitRoom>>,
    lamps: Vec<ProjectionDelta<HangingLamp>>,
    people: Vec<ProjectionDelta<PersonRow>>,
    references: Vec<ProjectionDelta<ReferenceRow>>,
    /// Without one it is that of the running game.
    fraction: Option<f32>,
}

fn hand_in(
    mut next: ResMut<'_, Next>,
    mut rooms: ResMut<'_, Deltas<RoomRow>>,
    mut lamps: ResMut<'_, Deltas<LampRow>>,
    mut references: ResMut<'_, Deltas<ReferenceRow>>,
    people: Option<ResMut<'_, Deltas<PersonRow>>>,
    mut frame: ResMut<'_, Frame>,
) {
    let next = std::mem::take(&mut *next);
    (rooms.start, rooms.ticks) = (None, next.rooms);
    (lamps.start, lamps.ticks) = (None, next.lamps);
    (references.start, references.ticks) = (None, next.references);
    if let Some(mut people) = people {
        (people.start, people.ticks) = (None, next.people);
    }
    if let Some(fraction) = next.fraction {
        frame.fraction = fraction;
    }
}

/// An app with the light, whose camera is in the hall.
pub fn app() -> App {
    let mut app = app_with(register);
    app.insert_resource(CameraSpace(Some(inside(HALL))));
    app
}

fn app_with(add: impl FnOnce(&mut App)) -> App {
    let mut app = App::new();
    app.add_plugins((LoopPlugins, InputPlugins, MirrorPlugins, AssetPlugins))
        .add_plugins((WorldPlugins, RenderPlugins));
    add(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(
        std::time::Duration::ZERO,
    ))
    .init_resource::<Next>()
    .add_systems(Update, hand_in.after(Stage::Step).before(Stage::Mirror));
    app
}

/// Shows a frame with these ticks of the lamps, and gives the lamps of its scene.
pub fn lamps(app: &mut App, ticks: Vec<ProjectionDelta<HangingLamp>>) -> Vec<(u32, LampState)> {
    app.world_mut().resource_mut::<Next>().lamps = ticks;
    app.update();
    shown(app)
}

/// The lamps of the scene of the last frame.
pub fn shown(app: &App) -> Vec<(u32, LampState)> {
    let frame = app.world().resource::<Scene>().frame();
    let lamps = &frame.place.lamps;
    let lamp = |source: SourceId| Some((source.form.local().get(), lamps.current(source)?.clone()));
    lamps.keys().filter_map(lamp).collect()
}

fn light(app: &App) -> (Option<LightState>, bool) {
    let place = &app.world().resource::<Scene>().frame().place;
    (place.light, place.fog.is_some())
}

fn ids(lamps: &[(u32, LampState)]) -> Vec<u32> {
    lamps.iter().map(|(local, _)| *local).collect()
}

#[test]
fn a_lamp_that_is_switched_is_out_and_on_in_the_same_frame_and_no_other_one_changes() {
    let mut app = app();
    let many = || (1..200).map(|local| (local, hangs([0.0; 3])));
    let before = lamps(&mut app, vec![delta(many().collect(), vec![], &[])]);
    assert_eq!(before.len(), 199);
    let mut off = hangs([0.0; 3]);
    off.is_on = false;
    let now = lamps(&mut app, vec![delta(vec![], vec![(7, off)], &[])]);
    assert_eq!(now.len(), 198);
    assert!(now.iter().all(|lamp| lamp.0 != 7 && before.contains(lamp)));
    assert_eq!(lamps(&mut app, vec![]), now);
    let on = delta(vec![], vec![(7, hangs([0.0; 3]))], &[]);
    assert_eq!(lamps(&mut app, vec![on]), before);
    // Off and on again within one frame, and one that is gone.
    let ticks = vec![
        delta(vec![], vec![(7, off)], &[]),
        delta(vec![], vec![(7, hangs([0.0; 3]))], &[8]),
    ];
    assert_eq!(lamps(&mut app, ticks).len(), 198);
}

#[test]
fn a_lamp_goes_on_between_two_ticks_and_comes_to_rest() {
    let mut app = app();
    lamps(
        &mut app,
        vec![delta(vec![(1, hangs([0.0; 3]))], vec![], &[])],
    );
    let place = |app: &mut App, ticks, fraction| {
        app.world_mut().resource_mut::<Next>().fraction = Some(fraction);
        lamps(app, ticks)[0].1.place
    };
    let moves = || vec![delta(vec![], vec![(1, hangs([70.0, 0.0, 0.0]))], &[])];
    assert_eq!(place(&mut app, moves(), 0.25), Vec3::X * 0.25);
    assert_eq!(place(&mut app, vec![], 0.5), Vec3::X * 0.5);
    let nothing = || delta(vec![], vec![], &[]);
    assert_eq!(place(&mut app, vec![nothing()], 0.1), Vec3::X);
    assert_eq!(place(&mut app, vec![], 0.7), Vec3::X);
}

#[test]
fn only_lamps_of_the_place_of_the_camera_are_there() {
    let mut app = app();
    let mut there = hangs([0.0; 3]);
    there.space = inside(SHED);
    // One cell has 4096 units.
    let outside = |cells: u16| {
        let mut lamp = hangs([4096.0 * f32::from(cells) + 1.0, 1.0, 0.0]);
        lamp.space = Space::World(id(0, STREET));
        lamp
    };
    let mut rows = vec![(1, hangs([0.0; 3])), (2, there)];
    rows.extend((0..8).map(|cells| (10 + u32::from(cells), outside(cells))));
    assert_eq!(ids(&lamps(&mut app, vec![delta(rows, vec![], &[])])), [1]);
    let mut from = |space| {
        app.insert_resource(CameraSpace(space));
        ids(&lamps(&mut app, vec![]))
    };
    assert_eq!(from(Some(inside(SHED))), [2]);
    // Four cells around are shown, and one more gives light over their border.
    let street = Some(Space::World(id(0, STREET)));
    assert_eq!(from(street), [10, 11, 12, 13, 14, 15]);
    assert_eq!(from(None), [0; 0]);
}

#[test]
fn a_limit_makes_far_lamps_darker_and_takes_none_away_that_is_near() {
    let mut app = app();
    // Its light begins at 9 and at 20 metres.
    let rows = [1, 13, 24].map(|metres: u16| {
        let place = [f32::from(metres) * 70.0, 0.0, 0.0];
        (metres.into(), hangs(place))
    });
    lamps(&mut app, vec![delta(rows.to_vec(), vec![], &[])]);
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let limit = SettingValue::Integer(10);
    settings.set(settings::DISTANCE.name(), limit).unwrap();
    let colours = |app: &mut App| {
        let lamps = lamps(app, vec![]);
        lamps
            .iter()
            .map(|lamp| (lamp.0, lamp.1.colour.x))
            .collect::<Vec<_>>()
    };
    assert_eq!(colours(&mut app), [(1, half()), (13, half() / 2.0)]);
    // The camera goes there.
    app.world_mut().resource_mut::<CameraState>().place.x = 11.0;
    assert_eq!(
        colours(&mut app),
        [(1, half()), (13, half()), (24, half() / 2.0)]
    );
}

#[test]
fn a_room_has_its_light_and_its_fog_and_outside_there_is_that_of_the_weather() {
    let mut app = app();
    let rooms = |app: &mut App, ticks| {
        app.world_mut().resource_mut::<Next>().rooms = ticks;
        app.update();
        light(app)
    };
    let expected = Some(room::light(&lit().light.unwrap()));
    assert_eq!(
        rooms(&mut app, vec![delta(vec![(HALL, lit())], vec![], &[])]),
        (expected, true)
    );
    assert_eq!(rooms(&mut app, vec![]), (expected, true));
    for other in [
        LitRoom {
            is_like_outside: true,
            ..lit()
        },
        LitRoom {
            light: None,
            ..lit()
        },
    ] {
        let changed = delta(vec![], vec![(HALL, other)], &[]);
        assert_eq!(rooms(&mut app, vec![changed]), (None, false));
        let back = delta(vec![], vec![(HALL, lit())], &[]);
        assert_eq!(rooms(&mut app, vec![back]), (expected, true));
    }
    app.insert_resource(CameraSpace(Some(Space::World(id(0, STREET)))));
    assert_eq!(rooms(&mut app, vec![]), (None, false));
    // A weather without fog takes none away that a program has, and the light outside is nobody's here.
    let own = FogState {
        colour: Vec3::X,
        near: 1.0,
        far: 2.0,
        power: 1.0,
        end: None,
    };
    let mut place = app.world_mut().resource_mut::<Place>();
    (place.light, place.fog) = (expected, Some(own));
    assert_eq!(rooms(&mut app, vec![]), (expected, true));
    let fog = |app: &App| app.world().resource::<Scene>().frame().place.fog;
    let of_the_weather = FogState { far: 900.0, ..own };
    app.insert_resource(WeatherFog(Some(of_the_weather)));
    assert_eq!(rooms(&mut app, vec![]), (expected, true));
    assert_eq!(fog(&app), Some(of_the_weather));
    // In the room it is that of the room, and with the weather goes its fog.
    app.insert_resource(CameraSpace(Some(inside(HALL))));
    rooms(&mut app, vec![]);
    assert_eq!(fog(&app), room::fog(&lit().light.unwrap()));
    app.insert_resource(CameraSpace(Some(Space::World(id(0, STREET)))));
    rooms(&mut app, vec![]);
    assert_eq!(fog(&app), Some(of_the_weather));
    app.insert_resource(WeatherFog(None));
    rooms(&mut app, vec![]);
    assert_eq!(fog(&app), None);
}

#[test]
fn the_sky_of_the_original_is_over_the_land_with_its_light_and_not_over_a_room() {
    let mut app = app();
    let street = Space::World(id(0, STREET));
    let of_the_sky = LightState {
        from: Vec3::Y,
        direct: Vec3::ONE,
        around: Vec3::X,
    };
    let dome = |clear| DomeState {
        model: "sky.nif".into(),
        above: Vec3::X,
        low: Vec3::Y,
        horizon: Vec3::Z,
        discs: Vec::new(),
        night: None,
        clear,
        spread: 0.0,
        by_moon: false,
    };
    let mut seen = |space, sky: Option<f32>, rooms| {
        app.insert_resource(CameraSpace(Some(space)));
        app.insert_resource(WeatherDome(sky.map(|clear| (dome(clear), of_the_sky))));
        app.world_mut().resource_mut::<Next>().rooms = rooms;
        app.update();
        let place = &app.world().resource::<Scene>().frame().place;
        (place.light, place.dome.as_ref().map(|dome| dome.clear))
    };
    let hall = vec![delta(vec![(HALL, lit())], vec![], &[])];
    let of_the_hall = Some(room::light(&lit().light.unwrap()));
    assert_eq!(seen(inside(HALL), Some(1.0), hall), (of_the_hall, None));
    assert_eq!(
        seen(street, Some(1.0), vec![]),
        (Some(of_the_sky), Some(1.0))
    );
    assert_eq!(
        seen(street, Some(0.5), vec![]),
        (Some(of_the_sky), Some(0.5))
    );
    // In a room that behaves like the outside it stays.
    let like_outside = LitRoom {
        is_like_outside: true,
        ..lit()
    };
    let shed = vec![delta(vec![(SHED, like_outside)], vec![], &[])];
    assert_eq!(
        seen(inside(SHED), Some(0.5), shed),
        (Some(of_the_sky), Some(0.5))
    );
    assert_eq!(seen(inside(HALL), Some(0.5), vec![]), (of_the_hall, None));
    // With the real sky, or without a weather, there is none.
    assert_eq!(seen(street, None, vec![]), (None, None));
}

/// The file of a lamp whose light is one metre to the east and two metres up, in a node with this name. That one hangs in
/// another one, which is turned.
fn torch(name: &str) -> Vec<u8> {
    let foot = Node {
        name: "Foot".to_owned(),
        transform: Transform {
            rotation: [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            ..Transform::default()
        },
        ..Node::default()
    };
    let light = Node {
        name: name.to_owned(),
        parent: Some(0),
        transform: Transform {
            translation: [0.0, 70.0, 140.0],
            ..Transform::default()
        },
        ..Node::default()
    };
    let figure = Figure {
        nodes: vec![foot, light],
        ..Figure::default()
    };
    figure.to_file().unwrap().write().unwrap()
}

#[test]
fn a_lamp_shines_from_the_node_that_its_model_has_for_it() {
    let dir = TempDir::new("lamps");
    let kinds = ["AttachLight", "AttachLight02", "AttachLighter"];
    let path = |name: &str| format!("meshes\\made\\{name}.nif");
    let mut folder = ModFolder::new(dir.path().join("Mod"));
    for name in kinds {
        folder = folder.file(&path(name), &torch(name));
    }
    let source = AssetSource::mount(&Layers {
        folders: vec![("Mod".to_owned(), folder.write())],
        ..Layers::default()
    });
    let mut app = app();
    app.insert_resource(GameFiles(Arc::new(source)));

    // Each stands one metre to the east, looks to the east and is twice as large.
    let turn = Turn::new([0.0, 0.0, std::f32::consts::FRAC_PI_2]).unwrap();
    let lamp = HangingLamp {
        turn,
        ..hangs([70.0, 0.0, 0.0])
    };
    let row = |name: Option<&str>, size: f32| ReferenceRow {
        base: lamp.lamp,
        model: name.map(|name| path(name).into()),
        position: lamp.position,
        turn,
        size: Size::new(size).unwrap(),
        space: Some(lamp.space),
        is_disabled: false,
    };
    let rows = (1..).zip(kinds.map(|name| row(Some(name), 2.0)));
    let rows = rows.chain([(4, row(None, 2.0))]).collect();
    let mut next = app.world_mut().resource_mut::<Next>();
    next.references = vec![delta(rows, vec![], &[])];
    let hang = delta((1..5).map(|local| (local, lamp)).collect(), vec![], &[]);
    let at_first = lamps(&mut app, vec![hang]);
    assert_eq!(ids(&at_first), [1, 2, 3, 4]);

    let foot = Vec3::X;
    // What is in the east of the model is in the south now.
    let node = foot + 2.0 * Vec3::new(0.0, 2.0, 1.0);
    let settles = |app: &mut App, wanted: [Vec3; 4]| {
        let begun = std::time::Instant::now();
        loop {
            app.update();
            let places: Vec<Vec3> = shown(app).iter().map(|(_, lamp)| lamp.place).collect();
            let is_close = |(one, other): (&Vec3, &Vec3)| one.distance(*other) < 1e-4;
            if places.iter().zip(&wanted).all(is_close) {
                return;
            }
            assert!(begun.elapsed().as_secs() < 60, "{places:?}");
            std::thread::yield_now();
        }
    };
    settles(&mut app, [node, node, foot, foot]);

    // Another size, and another model without such a node.
    let mut next = app.world_mut().resource_mut::<Next>();
    let others = vec![(1, row(Some(kinds[0]), 1.0)), (2, row(Some(kinds[2]), 2.0))];
    next.references = vec![delta(vec![], others, &[])];
    settles(&mut app, [(foot + node) / 2.0, foot, foot, foot]);
}

/// The place of the camera in the middle of a cell of a worldspace, in the axes of the scene. One cell has 4096 units.
fn in_cell(cell: [f32; 2]) -> Vec3 {
    to_bevy([cell[0] * 4096.0 + 2048.0, cell[1] * 4096.0 + 2048.0, 0.0])
}

/// A lamp keeps the model it last had while its mesh is not in the scene. The lamps are seen one ring wider than the
/// meshes, so without that its light would jump to the foot of its reference and back when the mesh comes.
#[test]
fn a_lamp_keeps_its_model_while_its_mesh_is_not_in_the_scene() {
    let dir = TempDir::new("lamps");
    let path = "meshes\\made\\torch.nif";
    let folder = ModFolder::new(dir.path().join("Mod")).file(path, &torch("AttachLight"));
    let source = AssetSource::mount(&Layers {
        folders: vec![("Mod".to_owned(), folder.write())],
        ..Layers::default()
    });
    let mut app = app();
    app.insert_resource(GameFiles(Arc::new(source)));
    let street = Space::World(id(0, STREET));
    app.insert_resource(CameraSpace(Some(street)));

    // The lamp and its reference stand in the cell of the camera, one metre to the east, turned a quarter and twice as large.
    let turn = Turn::new([0.0, 0.0, std::f32::consts::FRAC_PI_2]).unwrap();
    let lamp = HangingLamp {
        turn,
        space: street,
        ..hangs([70.0, 0.0, 0.0])
    };
    let reference = ReferenceRow {
        base: lamp.lamp,
        model: Some(path.into()),
        position: lamp.position,
        turn,
        size: Size::new(2.0).unwrap(),
        space: Some(street),
        is_disabled: false,
    };
    app.world_mut().resource_mut::<Next>().references =
        vec![delta(vec![(1, reference)], vec![], &[])];
    let at_first = lamps(&mut app, vec![delta(vec![(1, lamp)], vec![], &[])]);
    assert_eq!(ids(&at_first), [1]);

    // The light settles at the node of the model, not at the foot of the reference.
    let node = Vec3::X + 2.0 * Vec3::new(0.0, 2.0, 1.0);
    let mesh = |app: &App| {
        app.world()
            .resource::<Scene>()
            .frame()
            .meshes
            .current(InstanceId(id(0, 1)))
            .is_some()
    };
    let place = |app: &App| {
        let lamps = shown(app);
        assert_eq!(lamps.len(), 1);
        lamps[0].1.place
    };
    let settles = |app: &mut App| {
        let begun = std::time::Instant::now();
        loop {
            app.update();
            let found = place(app);
            if found.distance(node) < 1e-4 {
                return;
            }
            assert!(begun.elapsed().as_secs() < 60, "{found:?} != {node:?}");
            std::thread::yield_now();
        }
    };
    settles(&mut app);

    // The camera goes far away: the mesh leaves the scene, and the lamp is out of the view.
    app.world_mut().resource_mut::<CameraState>().place = in_cell([100.0, 0.0]);
    app.update();
    app.update();
    assert!(!mesh(&app));
    assert_eq!(shown(&app), []);

    // Five cells away the lamp is in the view again, four cells around and one more, but its mesh is not in the scene.
    // Its light stays at the node of the model it last had.
    app.world_mut().resource_mut::<CameraState>().place = in_cell([5.0, 0.0]);
    app.update();
    assert!(!mesh(&app));
    assert!(place(&app).distance(node) < 1e-4);

    // The camera comes back and the mesh with it: the light never left the node.
    app.world_mut().resource_mut::<CameraState>().place = in_cell([0.0, 0.0]);
    app.update();
    assert!(mesh(&app));
    assert!(place(&app).distance(node) < 1e-4);
    app.update();
    assert!(place(&app).distance(node) < 1e-4);
}

/// The body of the player here.
fn stands(space: Space, x: f32) -> (PersonRow, ReferenceRow) {
    let position = Position::new([x, 0.0, 0.0]).unwrap();
    let mut person = PersonRow::standing(position, Look::level(0));
    person.player = Some(FIRST);
    let reference = ReferenceRow {
        base: id(0, 7),
        model: None,
        position,
        turn: Turn::NONE,
        size: Size::ONE,
        space: Some(space),
        is_disabled: false,
    };
    (person, reference)
}

/// Otherwise a room would be seen for one frame in the light of the day outside. Bevy says by itself who comes first by the
/// order in which the plugins are added, so both orders are tried.
#[test]
fn the_first_frame_behind_a_door_has_the_light_of_the_room() {
    for actors_first in [true, false] {
        let mut app = app_with(|app| {
            if actors_first {
                app.add_plugins(ActorPlugins);
                register(app);
            } else {
                register(app);
                app.add_plugins(ActorPlugins);
            }
        });
        let (person, reference) = stands(Space::World(id(0, STREET)), 0.0);
        app.insert_resource(Next {
            people: vec![delta(vec![(ANNA, person)], vec![], &[])],
            references: vec![delta(vec![(ANNA, reference)], vec![], &[])],
            ..Next::default()
        });
        app.update();
        assert_eq!(light(&app), (None, false));

        let (person, reference) = stands(inside(HALL), 500.0);
        app.insert_resource(Next {
            rooms: vec![delta(vec![(HALL, lit())], vec![], &[])],
            lamps: vec![delta(vec![(1, hangs([0.0; 3]))], vec![], &[])],
            people: vec![delta(vec![], vec![(ANNA, person)], &[])],
            references: vec![delta(vec![], vec![(ANNA, reference)], &[])],
            fraction: Some(0.5),
        });
        app.update();
        let expected = Some(room::light(&lit().light.unwrap()));
        assert_eq!(light(&app), (expected, true), "first: {actors_first}");
        assert_eq!(ids(&shown(&app)), [1]);

        // And back again: the light of the day is there at once.
        let (person, reference) = stands(Space::World(id(0, STREET)), 0.0);
        app.insert_resource(Next {
            rooms: vec![delta(vec![], vec![], &[HALL])],
            lamps: vec![delta(vec![], vec![], &[1])],
            people: vec![delta(vec![], vec![(ANNA, person)], &[])],
            references: vec![delta(vec![], vec![(ANNA, reference)], &[])],
            fraction: Some(0.5),
        });
        app.update();
        assert_eq!((light(&app), shown(&app).len()), ((None, false), 0));
    }
}

/// A game without a lamp: only its ticks count here.
fn game() -> RunningGame {
    game_with(&[])
}

/// A game with these records.
fn game_with(records: &[RecordSpec]) -> RunningGame {
    let plugins = Plugins::new(&[("Base.esm", &[], records)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        mods: Vec::new(),
        grants: Grants::new(),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    RunningGame::new(started.unwrap().0)
}

#[test]
fn a_lamp_that_somebody_carries_shines_where_he_is_and_to_all_sides() {
    // It lasts for ever, reaches ten metres and marks nothing. After its colour come the marks, the exponent and the field of view.
    let numbers = [
        (-1_i32).to_le_bytes(),
        700_u32.to_le_bytes(),
        [255, 0, 255, 0],
        [0; 4],
        1.0_f32.to_le_bytes(),
        90.0_f32.to_le_bytes(),
        [0; 4],
        [0; 4],
    ];
    let lamp = RecordSpec::new(b"LIGH", 0x20).sub(b"DATA", &numbers.concat());
    let lamp = lamp.sub(b"FNAM", &0.5_f32.to_le_bytes());
    let game = game_with(&[lamp]);
    let forms = game.world().stores().forms();
    let at = Vec3::new(3.0, 1.5, -2.0);
    let light = carried(forms, id(0, 0x20), at).expect("it is a lamp");
    assert_eq!((light.place, light.radius), (at, 10.0));
    // As with a lamp that hangs, half of its strength is half of the number of its colour.
    assert_eq!(light.colour, Vec3::new(half(), 0.0, half()));
    assert!(!light.shadow && light.spot.is_none());
    assert!(carried(forms, id(0, 0x21), at).is_none());
}

#[test]
fn a_lamp_flickers_by_the_ticks_of_the_game_and_rests_while_the_world_does() {
    let mut app = app();
    let mut lamp = hangs([0.0; 3]);
    lamp.shines.marks = Marks::default().with(LampMark::Pulse as u8, true);
    let rows = vec![(1, lamp), (2, hangs([0.0; 3]))];
    lamps(&mut app, vec![delta(rows, vec![], &[])]);
    app.insert_resource(game());
    let mut after = |milliseconds: u64| {
        let wall = std::time::Duration::from_millis(milliseconds);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(wall));
        app.update();
        let lamps = shown(&app);
        assert_eq!(lamps[1].1.colour, Vec3::splat(half()));
        lamps[0].1.colour.x / half()
    };
    let light: Vec<_> = (0..30).map(|_| after(33)).collect();
    let (low, high) = light.iter().fold((1.0_f32, 0.0_f32), |(low, high), light| {
        (low.min(*light), high.max(*light))
    });
    assert!(low < 0.4 && high > 0.96 && high <= 1.0, "{low} {high}");
    assert_eq!(after(0), light[29]);
}
