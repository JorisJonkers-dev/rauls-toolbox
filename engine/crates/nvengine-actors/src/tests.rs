// SPDX-License-Identifier: GPL-3.0-only

//! People and the player in an app without a window. The rows are made up and handed in where the simulation would give
//! them, so no test needs a mover.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use bevy::app::{App, Update};
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::input::ButtonState;
use bevy::input::gamepad::{
    GamepadAxis, GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent,
    RawGamepadEvent,
};
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
use bevy::input::mouse::MouseMotion;
use bevy::math::{Quat, Vec2, Vec3};
use bevy::time::TimeUpdateStrategy;
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_assets::AssetPlugins;
use nvengine_input::{Controls, InputContext, InputPlugins};
use nvengine_loop::{Deltas, Frame, LoopPlugins, RunningGame, Stage};
use nvengine_mirror::{MirrorIndices, MirrorPlugins};
use nvengine_render::{CameraState, RenderPlugins, Scene};
use nvengine_settings::{SettingValue, Settings};
use nvengine_world::axes::to_bevy;
use nvengine_world::{CameraSpace, CameraSystems, PlacedReference, WorldPlugins};
use nvsim_actors::rows::person::PersonRow;
use nvsim_actors::{FIRST, Look, Velocity};
use nvsim_core::{
    Answer, Answered, CommandSource, EventSeq, Grants, PeerId, ProjectionDelta, Tick,
};
use nvsim_game::{Command, Setup, Simulation};
use nvsim_physics::Rules;
use nvsim_physics::limp::FallenRow;
use nvsim_testkit::{Plugins, id, object, placed, schema};
use nvsim_world::commands::move_;
use nvsim_world::rows::reference::ReferenceRow;
use nvsim_world::{Position, Size, Space, Turn, WorldCommand};

use super::*;

pub type Rows = Vec<(FormId, PersonRow)>;
pub type Delta = ProjectionDelta<PersonRow>;

pub const ANNA: u32 = 0x10;
pub const BEN: u32 = 0x11;
/// In the unit of a plugin file.
pub const METRE: f32 = 70.0;

pub fn person(local: u32, place: [f32; 3], around: u16) -> (FormId, PersonRow) {
    let place = Position::new(place).unwrap();
    (
        id(0, local),
        PersonRow::standing(place, Look::level(around)),
    )
}

/// The same, played by this player.
pub fn played(player: PeerId, (id, row): (FormId, PersonRow)) -> (FormId, PersonRow) {
    let mut row = row;
    row.player = Some(player);
    (id, row)
}

pub fn delta<R>(added: Vec<(FormId, R)>, changed: Vec<(FormId, R)>) -> ProjectionDelta<R> {
    ProjectionDelta {
        tick: Tick(0),
        events: EventSeq(0),
        full: false,
        added,
        changed,
        removed: Vec::new(),
    }
}

pub fn come(rows: Rows) -> Delta {
    delta(rows, Vec::new())
}

pub fn go_on(rows: Rows) -> Delta {
    delta(Vec::new(), rows)
}

pub fn leave(locals: &[u32]) -> Delta {
    let removed = locals.iter().map(|local| id(0, *local)).collect();
    Delta {
        removed,
        ..go_on(Vec::new())
    }
}

/// What a load gives: everything that is there now.
pub fn load(rows: Rows) -> Delta {
    Delta {
        full: true,
        ..come(rows)
    }
}

/// What the next frame gets in the place of what a simulation gives.
#[derive(Resource, Default)]
// state: presentation
struct Next {
    more: Option<Delta>,
    people: Vec<Delta>,
    fallen: Vec<ProjectionDelta<FallenRow>>,
    more_fallen: Option<ProjectionDelta<FallenRow>>,
    references: Vec<ProjectionDelta<ReferenceRow>>,
    fraction: f32,
}

fn hand_in(
    mut next: ResMut<'_, Next>,
    mut people: ResMut<'_, Deltas<PersonRow>>,
    mut references: ResMut<'_, Deltas<ReferenceRow>>,
    mut fallen: ResMut<'_, Deltas<FallenRow>>,
    mut frame: ResMut<'_, Frame>,
) {
    people.more = next.more.take();
    people.ticks = std::mem::take(&mut next.people);
    references.ticks = std::mem::take(&mut next.references);
    fallen.ticks = std::mem::take(&mut next.fallen);
    fallen.more = next.more_fallen.take();
    frame.fraction = next.fraction;
}

/// The engine as far as this crate needs it, without a game.
pub fn app() -> App {
    app_with(|app| {
        app.add_plugins(ActorPlugins);
    })
}

/// The same, with the plugins of this crate added by `add`.
fn app_with(add: impl FnOnce(&mut App)) -> App {
    let mut app = App::new();
    app.add_plugins((LoopPlugins, InputPlugins, MirrorPlugins, AssetPlugins))
        .add_plugins((WorldPlugins, RenderPlugins));
    add(&mut app);
    app.init_resource::<Next>()
        .add_systems(Update, hand_in.after(Stage::Step).before(Stage::Mirror));
    app.world_mut()
        .resource_mut::<Controls>()
        .enter(InputContext::Play);
    app
}

/// Shows a frame with these ticks, so far after the last of them.
pub fn frame(app: &mut App, people: Vec<Delta>, fraction: f32) {
    app.insert_resource(Next {
        people,
        fraction,
        ..Next::default()
    });
    app.update();
}

/// Shows a frame without a tick, in which these later rows of a game that begins come.
pub fn frame_with_more(app: &mut App, more: Delta) {
    app.insert_resource(Next {
        more: Some(more),
        ..Next::default()
    });
    app.update();
}

/// The same with somebody in them who lies there already.
pub fn frame_with_more_fallen(app: &mut App, more: ProjectionDelta<FallenRow>) {
    app.insert_resource(Next {
        more_fallen: Some(more),
        ..Next::default()
    });
    app.update();
}

/// Shows a frame after a tick in which nobody walked and this is where the bodies are.
pub fn frame_with_fallen(app: &mut App, fallen: ProjectionDelta<FallenRow>, fraction: f32) {
    frame_with_rows(app, Vec::new(), fallen, fraction);
}

/// The same after a tick in which these people were put elsewhere.
pub fn frame_with_rows(
    app: &mut App,
    people: Rows,
    fallen: ProjectionDelta<FallenRow>,
    fraction: f32,
) {
    app.insert_resource(Next {
        people: vec![go_on(people)],
        fallen: vec![fallen],
        fraction,
        ..Next::default()
    });
    app.update();
}

pub fn entity(app: &mut App, local: u32) -> Option<Entity> {
    let mut people = app.world_mut().query::<(Entity, &Person)>();
    let mut people = people.iter(app.world());
    let found = people.find(|(_, person)| person.0 == id(0, local));
    found.map(|(entity, _)| entity)
}

/// Where the feet of a person are in the picture.
fn stands(app: &mut App, local: u32) -> Transform {
    let entity = entity(app, local).unwrap();
    *app.world().get::<Transform>(entity).unwrap()
}

fn is_at(app: &mut App, local: u32, place: [f32; 3]) -> bool {
    let (is, wanted) = (stands(app, local).translation, to_bevy(place));
    assert!(is.distance(wanted) < 1e-3, "{is} and not {wanted}");
    true
}

fn figures(app: &mut App) -> usize {
    app.world_mut().query::<&Figure>().iter(app.world()).count()
}

fn camera(app: &App) -> CameraState {
    let drawn = app.world().resource::<Scene>().frame().camera;
    assert_eq!(drawn, *app.world().resource::<CameraState>());
    drawn
}

#[test]
fn people_stand_and_look_between_their_last_two_rows() {
    let mut app = app();
    let walks = |metres: f32, around| {
        go_on(vec![
            person(ANNA, [metres * METRE, 0.0, 0.0], around),
            person(BEN, [0.0, 10.0 * METRE, metres * METRE], 0),
        ])
    };
    let there = vec![
        person(ANNA, [0.0; 3], 0),
        person(BEN, [0.0, 10.0 * METRE, 0.0], 0),
    ];
    frame(&mut app, vec![come(there)], 0.6);
    assert!(is_at(&mut app, ANNA, [0.0; 3]) && is_at(&mut app, BEN, [0.0, 10.0 * METRE, 0.0]));

    // One tick, and then a picture without one.
    let mut tick = vec![walks(1.0, 16_384)];
    for fraction in [0.25, 0.75] {
        frame(&mut app, std::mem::take(&mut tick), fraction);
        is_at(&mut app, ANNA, [fraction * METRE, 0.0, 0.0]);
        is_at(&mut app, BEN, [0.0, 10.0 * METRE, fraction * METRE]);
        let turned = Quat::from_rotation_y(-fraction * std::f32::consts::FRAC_PI_2);
        assert!(stands(&mut app, ANNA).rotation.angle_between(turned) < 1e-3);
    }

    // The machine was late and makes two ticks for one picture.
    frame(&mut app, vec![walks(1.5, 16_384), walks(2.0, 16_384)], 0.5);
    is_at(&mut app, ANNA, [1.75 * METRE, 0.0, 0.0]);
    // They stand still.
    frame(&mut app, vec![go_on(Vec::new())], 0.5);
    is_at(&mut app, ANNA, [2.0 * METRE, 0.0, 0.0]);
}

#[test]
fn who_is_put_elsewhere_or_comes_back_is_there_at_once() {
    let mut app = app();
    let there = vec![person(ANNA, [0.0; 3], 0), person(BEN, [0.0; 3], 0)];
    frame(&mut app, vec![come(there)], 0.0);
    let through_a_door = [100.0 * METRE, 0.0, 0.0];
    let ticks = vec![go_on(vec![
        person(ANNA, through_a_door, 32_768),
        person(BEN, [METRE, 0.0, 0.0], 0),
    ])];
    frame(&mut app, ticks, 0.5);
    is_at(&mut app, ANNA, through_a_door);
    let turned = Quat::from_rotation_y(std::f32::consts::PI);
    assert!(stands(&mut app, ANNA).rotation.angle_between(turned) < 1e-3);
    // Nobody else is touched by that.
    is_at(&mut app, BEN, [0.5 * METRE, 0.0, 0.0]);

    let first = entity(&mut app, BEN);
    frame(&mut app, vec![leave(&[BEN])], 0.5);
    assert_eq!(entity(&mut app, BEN), None);
    assert!(entity(&mut app, ANNA).is_some());
    let back = [3.0 * METRE, 0.0, 0.0];
    frame(&mut app, vec![come(vec![person(BEN, back, 0)])], 0.5);
    is_at(&mut app, BEN, back);
    assert_ne!(entity(&mut app, BEN), first);
}

#[test]
fn who_comes_and_leaves_within_one_frame_leaves_nothing() {
    let mut app = app();
    let mine = played(FIRST, person(ANNA, [0.0; 3], 0));
    let ticks = vec![
        come(vec![mine, person(BEN, [0.0; 3], 0)]),
        leave(&[ANNA, BEN]),
    ];
    frame(&mut app, ticks, 0.5);
    assert_eq!(
        (entity(&mut app, ANNA), entity(&mut app, BEN)),
        (None, None)
    );
    assert_eq!(figures(&mut app), 0);
    assert_eq!(app.world().resource::<OwnBody>().id(), None);
    assert_eq!(camera(&app), CameraState::default());
}

#[test]
fn a_person_needs_no_reference_and_stands_beside_the_one_that_is_there() {
    let mut app = app();
    let people = vec![come(vec![
        person(ANNA, [0.0; 3], 0),
        person(BEN, [METRE; 3], 0),
    ])];
    // Only the reference of one of them is there.
    let reference = ReferenceRow {
        base: id(0, 7),
        model: None,
        position: Position::new([0.0; 3]).unwrap(),
        turn: Turn::NONE,
        size: Size::ONE,
        space: None,
        is_disabled: false,
    };
    app.insert_resource(Next {
        people,
        references: vec![delta(vec![(id(0, ANNA), reference)], Vec::new())],
        fraction: 0.0,
        ..Next::default()
    });
    app.update();
    is_at(&mut app, BEN, [METRE; 3]);
    let index = app.world().resource::<MirrorIndices>();
    let (shown, none) = (index.entity(id(0, ANNA)).unwrap(), index.entity(id(0, BEN)));
    assert!(app.world().get::<PlacedReference>(shown).is_some());
    assert!(app.world().get::<Person>(shown).is_none() && none.is_none());
    assert_eq!(figures(&mut app), 2);
}

#[test]
fn everybody_has_a_figure_but_the_player_who_looks() {
    let mut app = app();
    let (anna, ben) = (person(ANNA, [0.0; 3], 0), person(BEN, [METRE, 0.0, 0.0], 0));
    let rows = vec![played(FIRST, anna), played(PeerId(2), ben)];
    frame(&mut app, vec![come(rows)], 0.0);
    let has = |app: &mut App, local| {
        let entity = entity(app, local).unwrap();
        app.world().get::<Figure>(entity).copied()
    };
    assert_eq!(has(&mut app, ANNA), None);
    let figure = has(&mut app, BEN).unwrap();
    assert_eq!(figure.body, stands(&mut app, BEN));

    // Ben looks up, and only his head does.
    let (_, mut row) = played(PeerId(2), ben);
    row.look = Look::new(0, 8192).unwrap();
    frame(&mut app, vec![go_on(vec![(id(0, BEN), row)])], 1.0);
    let looks = has(&mut app, BEN).unwrap();
    assert_eq!(looks.body, figure.body);
    assert!((looks.head.rotation * Vec3::NEG_Z).y > 0.7);

    // The host gave this machine the number 2: now it is Ben who looks.
    app.insert_resource(Me(PeerId(2)));
    frame(&mut app, Vec::new(), 0.0);
    assert!(has(&mut app, ANNA).is_some() && has(&mut app, BEN).is_none());
    let own = app.world().resource::<OwnBody>();
    assert_eq!((own.id(), own.look()), (Some(id(0, BEN)), row.look));
    // Nobody plays Ben any more.
    frame(&mut app, vec![go_on(vec![ben])], 0.0);
    assert_eq!(figures(&mut app), 2);
}

/// How the camera would be turned with this look.
fn looks(look: Look) -> Quat {
    view::View::of(look).rotation()
}

#[test]
fn the_picture_is_seen_from_the_eyes_of_the_own_body() {
    let mut app = app();
    let look = Look::new(16_384, -4000).unwrap();
    let mine = |x: f32| {
        let (id, mut row) = played(FIRST, person(ANNA, [x * METRE, 0.0, 0.0], 0));
        (row.look, row.velocity) = (look, Velocity::new([60.0 * METRE, 0.0, 0.0]).unwrap());
        (id, row)
    };
    // Somebody else is in the world for longer, and that is no matter.
    let other = person(BEN, [0.0; 3], 0);
    frame(&mut app, vec![come(vec![other])], 0.0);
    assert_eq!(camera(&app), CameraState::default());
    frame(&mut app, vec![come(vec![mine(5.0)])], 0.0);
    let seen = camera(&app);
    assert!(seen.place.distance(Vec3::new(5.0, 1.65, 0.0)) < 1e-4);
    assert!(seen.rotation.angle_between(looks(look)) < 1e-3);
    assert!((seen.field_of_view.to_degrees() - 60.0).abs() < 1e-3);

    frame(&mut app, vec![go_on(vec![mine(6.0)])], 0.25);
    assert!(camera(&app).place.distance(Vec3::new(5.25, 1.65, 0.0)) < 1e-4);
    // The two settings count at once.
    let mut settings = app.world_mut().resource_mut::<Settings>();
    for (key, value) in [(FIELD_OF_VIEW, 90), (HEIGHT_OF_EYES, 200)] {
        settings
            .set(key.name(), SettingValue::Integer(value))
            .unwrap();
    }
    frame(&mut app, Vec::new(), 0.5);
    let seen = camera(&app);
    assert!(seen.place.distance(Vec3::new(5.5, 2.0, 0.0)) < 1e-4);
    assert!((seen.field_of_view.to_degrees() - 90.0).abs() < 1e-3);

    // The body leaves, and the picture stays where it is.
    frame(&mut app, vec![leave(&[ANNA])], 0.0);
    assert_eq!(camera(&app), seen);
    // After a load the player looks where the loaded body does, and nothing glides there.
    let (loaded, mut row) = mine(-9.0);
    row.look = Look::level(300);
    frame(&mut app, vec![load(vec![(loaded, row)])], 0.5);
    let seen = camera(&app);
    assert!(seen.place.distance(Vec3::new(-9.0, 2.0, 0.0)) < 1e-4);
    assert!(seen.rotation.angle_between(looks(row.look)) < 1e-3);
}

/// Where the camera was for somebody who asks between the stages `Mirror` and `Present`, as the light and the sky do.
#[derive(Resource, Default)]
// state: presentation
struct Asked(Option<Space>, Vec3);

fn ask(space: Res<'_, CameraSpace>, camera: Res<'_, CameraState>, mut asked: ResMut<'_, Asked>) {
    *asked = Asked(space.0, camera.place);
}

/// The first frame behind a door has to be seen in the light of the room behind it, so whoever makes that light has to know
/// the room. Bevy says by itself who comes first by the order in which the plugins are added, so both orders are tried.
#[test]
fn who_asks_where_the_camera_is_knows_it_in_the_frame_of_a_door() {
    let [street, room] = [Space::World(id(0, 0x100)), Space::Inside(id(0, 0x200))];
    let reference = |space| ReferenceRow {
        base: id(0, 7),
        model: None,
        position: Position::new([0.0; 3]).unwrap(),
        turn: Turn::NONE,
        size: Size::ONE,
        space: Some(space),
        is_disabled: false,
    };
    let mine = |x: f32| vec![played(FIRST, person(ANNA, [x * METRE, 0.0, 0.0], 0))];
    let system = || {
        ask.after(Stage::Mirror)
            .after(CameraSystems)
            .before(Stage::Present)
    };
    for actors_first in [true, false] {
        let mut app = app_with(|app| {
            app.init_resource::<Asked>();
            if actors_first {
                app.add_plugins(ActorPlugins).add_systems(Update, system());
            } else {
                app.add_systems(Update, system()).add_plugins(ActorPlugins);
            }
        });
        app.insert_resource(Next {
            people: vec![come(mine(0.0))],
            references: vec![delta(vec![(id(0, ANNA), reference(street))], Vec::new())],
            fraction: 0.0,
            ..Next::default()
        });
        app.update();
        let asked = |app: &App| {
            let Asked(space, place) = *app.world().resource::<Asked>();
            (space, place.x)
        };
        assert_eq!(asked(&app), (Some(street), 0.0));
        app.insert_resource(Next {
            people: vec![go_on(mine(50.0))],
            references: vec![delta(Vec::new(), vec![(id(0, ANNA), reference(room))])],
            fraction: 0.5,
            ..Next::default()
        });
        app.update();
        assert_eq!(asked(&app), (Some(room), 50.0), "first: {actors_first}");
    }
}

#[test]
fn a_free_camera_is_where_it_was_put_and_then_the_eyes_of_the_player_count_again() {
    let mut app = app();
    let anna = played(FIRST, person(ANNA, [METRE, 0.0, 0.0], 0));
    frame(&mut app, vec![load(vec![anna])], 0.0);
    let seen = |app: &App| {
        let space = app.world().resource::<CameraSpace>().0;
        (*app.world().resource::<CameraState>(), space)
    };
    let eyes = seen(&app);
    let free = CameraState {
        place: Vec3::new(4.0, 30.0, -7.0),
        ..CameraState::default()
    };
    let room = Space::Inside(id(0, 0x200));
    app.insert_resource(FreeCamera(Some((free, room))));
    frame(&mut app, Vec::new(), 0.5);
    assert_eq!(seen(&app), (free, Some(room)));
    app.insert_resource(FreeCamera(None));
    frame(&mut app, Vec::new(), 0.5);
    assert_eq!(seen(&app).0, eyes.0);
}

#[test]
fn of_two_bodies_with_one_player_the_one_that_was_there_stays() {
    let mut app = app();
    let anna = played(FIRST, person(ANNA, [0.0; 3], 0));
    let ben = played(FIRST, person(BEN, [METRE; 3], 0));
    let own = |app: &App| app.world().resource::<OwnBody>().id();
    // Both at once is a fault. Then it is the one with the lower id on every machine.
    frame(&mut app, vec![load(vec![anna, ben])], 0.0);
    assert_eq!(own(&app), Some(anna.0));
    frame(&mut app, vec![load(vec![ben])], 0.0);
    frame(&mut app, vec![come(vec![anna])], 0.0);
    assert_eq!(own(&app), Some(ben.0));
    // It leaves, and the other one did not change in that tick.
    frame(&mut app, vec![leave(&[BEN])], 0.0);
    assert_eq!(own(&app), Some(anna.0));
    frame(&mut app, vec![load(vec![ben])], 0.0);
    // The player goes on with another character: one row loses the number in the tick in which the other gets it.
    let nobody = person(BEN, [METRE; 3], 0);
    frame(&mut app, vec![delta(vec![anna], vec![nobody])], 0.0);
    assert_eq!(own(&app), Some(anna.0));
}

/// The mouse says that it moved.
fn mouse(app: &mut App, right: f32, towards: f32) {
    let delta = Vec2::new(right, towards);
    app.world_mut().write_message(MouseMotion { delta });
}

fn key(app: &mut App, key_code: KeyCode, down: bool) {
    let state = if down {
        ButtonState::Pressed
    } else {
        ButtonState::Released
    };
    app.world_mut().write_message(KeyboardInput {
        key_code,
        logical_key: Key::Enter,
        state,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
}

#[test]
fn the_mouse_turns_the_view_in_the_frame_in_which_it_moves() {
    let mut app = app();
    frame(
        &mut app,
        vec![load(vec![played(FIRST, person(ANNA, [0.0; 3], 0))])],
        0.0,
    );
    let before = camera(&app);
    mouse(&mut app, 100.0, -50.0);
    // No tick is made in this frame.
    frame(&mut app, Vec::new(), 0.4);
    // 0.06 degrees for each step of the mouse.
    let steps = |degrees: f32| view::whole(degrees, 65_536.0 / 360.0);
    let look = app.world().resource::<OwnBody>().look();
    assert_eq!(i64::from(look.around()), steps(6.0));
    assert_eq!(i64::from(look.up()), steps(3.0));
    assert!(camera(&app).rotation.angle_between(looks(look)) < 1e-3);
    assert_ne!(camera(&app).rotation, before.rotation);
    assert_eq!(camera(&app).place, before.place);
    // A row that says where the body looked in the last tick does not turn it back.
    let ticks = vec![go_on(vec![played(FIRST, person(ANNA, [1.0; 3], 0))])];
    frame(&mut app, ticks, 0.0);
    assert_eq!(app.world().resource::<OwnBody>().look(), look);
}

/// The game of a generated plugin. It has no people yet, so the test hands in the row of the player.
fn game() -> RunningGame {
    let records = [object(7), placed(ANNA, 7, [0.0; 3])];
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Input),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    RunningGame::new(started.unwrap().0)
}

/// A made-up command: a reference stands where the numbers of the wish say.
fn told(wish: Wish) -> Command {
    let walk = f32::from(wish.direction) + 256.0 * f32::from(wish.share);
    let up = f32::from(wish.look.up()) + if wish.jump { 100_000.0 } else { 0.0 };
    let to = [walk, f32::from(wish.look.around()), up];
    let reference = id(0, ANNA);
    WorldCommand::from(move_::Command { reference, to }).into()
}

/// The first delivery of the next game that runs.
#[derive(Resource)]
// state: presentation
struct Begins(Option<Delta>);

fn rows_of_a_game(
    game: Res<'_, RunningGame>,
    frame: Res<'_, Frame>,
    mut begins: ResMut<'_, Begins>,
    mut people: ResMut<'_, Deltas<PersonRow>>,
) {
    let before = game.world().tick().0 - u64::from(frame.ticks);
    people.start = begins.0.take();
    if let Some(start) = &mut people.start {
        start.tick = Tick(before);
    }
    let ticks = (1..=u64::from(frame.ticks)).map(|number| Delta {
        tick: Tick(before + number),
        ..go_on(Vec::new())
    });
    people.ticks = ticks.collect();
}

/// A game that runs, in which the player has a body. The rows are not followed, because this game has none.
fn playing() -> App {
    playing_with(vec![played(FIRST, person(ANNA, [0.0; 3], 0))])
}

fn playing_with(people: Rows) -> App {
    let mut app = App::new();
    app.init_resource::<Deltas<PersonRow>>()
        .add_plugins((LoopPlugins, InputPlugins, OwnBodyPlugin))
        .insert_resource(WishCommand(|wish| Some(told(wish))))
        .insert_resource(game())
        .insert_resource(Begins(Some(load(people))))
        .add_systems(
            Update,
            rows_of_a_game.after(Stage::Step).before(Stage::Mirror),
        );
    app.world_mut()
        .resource_mut::<Controls>()
        .enter(InputContext::Play);
    pass(&mut app, 0);
    app
}

/// Shows a frame after so many milliseconds, and gives its wishes. Each of them was a command that the simulation took.
fn pass(app: &mut App, milliseconds: u64) -> Vec<(Tick, Wish)> {
    let wall = Duration::from_millis(milliseconds);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(wall));
    app.update();
    let wishes = app.world().resource::<Wishes>().0.clone();
    let answers = &app.world().resource::<Frame>().answers;
    let applied = |answer: &Answer| matches!(answer, Answer::Applied { .. });
    assert!(answers.iter().all(|answered| applied(&answered.answer)));
    assert_eq!(answers.len(), wishes.len());
    if let Some((_, wish)) = wishes.last() {
        let world = app.world().resource::<RunningGame>().world();
        let positions = world
            .stores()
            .get(nvsim_world::stores::positions::POSITIONS);
        let to = positions.get(id(0, ANNA)).unwrap().xyz();
        let reference = id(0, ANNA);
        let is = Command::from(WorldCommand::from(move_::Command { reference, to }));
        assert_eq!(is, told(*wish));
    }
    wishes
}

#[test]
fn every_tick_gets_one_wish_and_it_is_the_view_of_the_picture() {
    let mut app = playing();
    key(&mut app, KeyCode::KeyW, true);
    mouse(&mut app, 10.0, 0.0);
    // Too short for a tick.
    assert_eq!(pass(&mut app, 5), []);
    let seen = app.world().resource::<OwnBody>().look();
    assert_eq!(seen.around(), 109);
    let wishes = pass(&mut app, 45);
    let ticks: Vec<_> = wishes.iter().map(|(tick, _)| *tick).collect();
    assert_eq!(ticks, [Tick(1), Tick(2), Tick(3)]);
    let walks = wishes[0].1;
    assert!(walks.look == seen && walks.share > 0);
    assert!(wishes.iter().all(|(_, wish)| *wish == walks));

    // A jump waits for its tick when a menu opens, with the other key still down. The next tick has neither a walk nor
    // the jump, and nor has one after the menu.
    key(&mut app, KeyCode::Space, true);
    assert_eq!(pass(&mut app, 5), []);
    app.world_mut()
        .resource_mut::<Controls>()
        .enter(InputContext::Menu);
    let stands = Wish { share: 0, ..walks };
    assert_eq!(pass(&mut app, 20)[0].1, stands);
    app.world_mut()
        .resource_mut::<Controls>()
        .enter(InputContext::Play);
    assert_eq!(pass(&mut app, 20)[0].1, stands);
    key(&mut app, KeyCode::KeyW, false);
    key(&mut app, KeyCode::KeyW, true);
    assert_eq!(pass(&mut app, 20)[0].1, walks);
}

#[test]
fn another_game_gets_no_wish_before_its_body_was_seen() {
    let mut app = playing();
    key(&mut app, KeyCode::KeyW, true);
    mouse(&mut app, 100.0, 0.0);
    assert_eq!(pass(&mut app, 50).len(), 3);
    // The other one begins at tick 0, and its body looks somewhere else.
    let body = played(FIRST, person(ANNA, [0.0; 3], 5000));
    app.insert_resource(game());
    app.insert_resource(Begins(Some(load(vec![body]))));
    assert_eq!(pass(&mut app, 50), []);
    let first = pass(&mut app, 50)[0];
    assert_eq!((first.0, first.1.look), (Tick(4), Look::level(5000)));
}

#[test]
fn another_number_steers_the_body_with_that_number_at_once() {
    let ben = played(PeerId(2), person(BEN, [0.0; 3], 5000));
    let mut app = playing_with(vec![played(FIRST, person(ANNA, [0.0; 3], 0)), ben]);
    app.insert_resource(Me(PeerId(2)));
    let looks = pass(&mut app, 50).into_iter().map(|(_, wish)| wish.look);
    assert_eq!(looks.collect::<Vec<_>>(), [Look::level(5000); 3]);
}

/// The answers that are on their way, and how many ticks each takes.
#[derive(Resource)]
// state: presentation
struct OnTheWay(u64, Vec<Answered>);

/// Holds the answers of the game back, as if its commands had to go to a host first.
fn come_late(
    mut frame: ResMut<'_, Frame>,
    mut late: ResMut<'_, OnTheWay>,
    game: Res<'_, RunningGame>,
) {
    let OnTheWay(ticks, answers) = &mut *late;
    let now = game.world().tick();
    for mut answered in std::mem::take(&mut frame.answers) {
        if let Answer::Applied { tick, .. } = &mut answered.answer {
            tick.0 += *ticks;
        }
        answers.push(answered);
    }
    let is_there = |answered: &Answered| matches!(answered.answer, Answer::Applied { tick, .. } if tick <= now);
    let there = answers.partition_point(is_there);
    frame.answers = answers.drain(..there).collect();
}

static ASKED: AtomicU32 = AtomicU32::new(0);

/// A world without anything, in which a body falls.
#[expect(clippy::unnecessary_wraps, reason = "it is a `MoverOf`")]
fn nothing_is_there(_: &RunningGame, _: FormId) -> Option<Mover<'_>> {
    ASKED.fetch_add(1, Ordering::Relaxed);
    Some(Mover {
        space: id(0, 9),
        room: true,
        rules: Rules::default(),
        seconds: 1.0 / 60.0,
        solids: Box::new(|_| Near::new()),
    })
}

/// The rows say that the body stands. Only a guess can let it fall, and only a wish that waits makes one.
#[test]
fn a_wish_without_an_answer_moves_the_picture_and_whoever_is_alone_asks_for_nothing() {
    for (ticks, asks) in [(0, false), (5, true)] {
        let mut app = playing();
        app.insert_resource(MoverOf(nothing_is_there))
            .insert_resource(OnTheWay(ticks, Vec::new()))
            .add_systems(Update, come_late.after(Stage::Step).before(Stage::Mirror));
        let before = app.world().resource::<CameraState>().place;
        ASKED.store(0, Ordering::Relaxed);
        for _ in 0..20 {
            app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                17,
            )));
            app.update();
        }
        let after = app.world().resource::<CameraState>().place;
        assert_eq!(after.y < before.y - 0.1, asks, "{before} {after}");
        assert_eq!(ASKED.load(Ordering::Relaxed), if asks { 20 } else { 0 });
    }
}

fn connect_a_controller(app: &mut App) -> Entity {
    let pad = app.world_mut().spawn_empty().id();
    let connected = GamepadConnection::Connected {
        name: "made up".to_owned(),
        vendor_id: None,
        product_id: None,
    };
    let event = GamepadConnectionEvent::new(pad, connected);
    app.world_mut()
        .write_message(RawGamepadEvent::Connection(event.clone()));
    app.world_mut().write_message(event);
    pass(app, 0);
    pad
}

/// What a player does before a frame: the mouse moves, keys go down and up, the right stick goes around, and a menu
/// opens for a while.
fn is_busy(app: &mut App, pad: Entity, number: u16) {
    let far = f32::from(number);
    mouse(app, far * 1.3 - 40.0, 7.5 - far * 0.2);
    let around = (far % 21.0 - 10.0) / 10.0;
    for (axis, value) in [
        (GamepadAxis::RightStickX, around),
        (GamepadAxis::RightStickY, 0.4 - around.abs()),
    ] {
        let event = RawGamepadAxisChangedEvent::new(pad, axis, value);
        app.world_mut().write_message(RawGamepadEvent::Axis(event));
    }
    let keys = [
        KeyCode::KeyW,
        KeyCode::KeyD,
        KeyCode::ShiftLeft,
        KeyCode::Space,
    ];
    for (every, code) in (3..).zip(keys) {
        if number.is_multiple_of(every) {
            key(app, code, number.is_multiple_of(2 * every));
        }
    }
    let mut controls = app.world_mut().resource_mut::<Controls>();
    match number {
        20 => controls.enter(InputContext::Menu),
        26 => controls.enter(InputContext::Play),
        _ => {}
    }
}

/// Plays a second in frames of these lengths.
fn a_second(app: &mut App, frames: &[u64], before: impl Fn(&mut App, u16)) -> Vec<(Tick, Wish)> {
    let mut wishes = Vec::new();
    for (number, length) in (0..).zip(frames.iter().cycle()) {
        before(app, number);
        wishes.extend(pass(app, *length));
        if wishes.len() >= 60 {
            break;
        }
    }
    wishes.truncate(60);
    wishes
}

#[test]
fn a_recording_gives_the_same_wishes_at_every_frame_rate() {
    let mut live = playing();
    let pad = connect_a_controller(&mut live);
    live.world_mut().resource_mut::<Controls>().record();
    let wished = a_second(&mut live, &[20], |app, number| is_busy(app, pad, number));
    for is in [
        |wish: &Wish| wish.jump,
        |wish: &Wish| wish.share == 255,
        |wish: &Wish| wish.share == 0,
        |wish: &Wish| wish.direction == 32,
        |wish: &Wish| wish.look.around() > 1000 && wish.look.up() < -1000,
    ] {
        assert!(wished.iter().any(|(_, wish)| is(wish)), "{wished:?}");
    }
    let recording = live.world().resource::<Controls>().recording().cloned();
    for frames in [&[5][..], &[50], &[1, 70, 9, 20]] {
        let mut again = playing();
        let mut controls = again.world_mut().resource_mut::<Controls>();
        controls.replay(recording.clone().unwrap());
        let replayed = a_second(&mut again, frames, |_, _| ());
        assert_eq!(replayed, wished, "{frames:?}");
    }
}
