// SPDX-License-Identifier: GPL-3.0-only

//! People and the player in an app without a window. The rows are made up and handed in where the simulation would give
//! them, so no test needs a mover.

use bevy::app::{App, Update};
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::ResMut;
use bevy::math::{Quat, Vec3};
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, Frame, LoopPlugins, Stage};
use nvengine_mirror::{MirrorIndices, MirrorPlugins};
use nvengine_render::{CameraState, RenderPlugins, Scene};
use nvengine_settings::{SettingValue, Settings};
use nvengine_world::axes::to_bevy;
use nvengine_world::{PlacedReference, WorldPlugins};
use nvsim_actors::rows::person::PersonRow;
use nvsim_actors::{FIRST, Look, Velocity};
use nvsim_core::{EventSeq, PeerId, ProjectionDelta, Tick};
use nvsim_testkit::id;
use nvsim_world::Position;
use nvsim_world::rows::reference::ReferenceRow;

use super::*;

type Rows = Vec<(FormId, PersonRow)>;
type Delta = ProjectionDelta<PersonRow>;

const ANNA: u32 = 0x10;
const BEN: u32 = 0x11;
/// In the unit of a plugin file.
const METRE: f32 = 70.0;

fn person(local: u32, place: [f32; 3], around: u16) -> (FormId, PersonRow) {
    let place = Position::new(place).unwrap();
    (
        id(0, local),
        PersonRow::standing(place, Look::level(around)),
    )
}

/// The same, played by this player.
fn played(player: PeerId, (id, row): (FormId, PersonRow)) -> (FormId, PersonRow) {
    let mut row = row;
    row.player = Some(player);
    (id, row)
}

fn delta<R>(added: Vec<(FormId, R)>, changed: Vec<(FormId, R)>) -> ProjectionDelta<R> {
    ProjectionDelta {
        tick: Tick(0),
        events: EventSeq(0),
        full: false,
        added,
        changed,
        removed: Vec::new(),
    }
}

fn come(rows: Rows) -> Delta {
    delta(rows, Vec::new())
}

fn go_on(rows: Rows) -> Delta {
    delta(Vec::new(), rows)
}

fn leave(locals: &[u32]) -> Delta {
    let removed = locals.iter().map(|local| id(0, *local)).collect();
    Delta {
        removed,
        ..go_on(Vec::new())
    }
}

/// What a load gives: everything that is there now.
fn load(rows: Rows) -> Delta {
    Delta {
        full: true,
        ..come(rows)
    }
}

/// What the next frame gets in the place of what a simulation gives.
#[derive(Resource, Default)]
// state: presentation
struct Next {
    people: Vec<Delta>,
    references: Vec<ProjectionDelta<ReferenceRow>>,
    fraction: f32,
}

fn hand_in(
    mut next: ResMut<'_, Next>,
    mut people: ResMut<'_, Deltas<PersonRow>>,
    mut references: ResMut<'_, Deltas<ReferenceRow>>,
    mut frame: ResMut<'_, Frame>,
) {
    people.ticks = std::mem::take(&mut next.people);
    references.ticks = std::mem::take(&mut next.references);
    frame.fraction = next.fraction;
}

/// The engine as far as this crate needs it, without a game.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins((LoopPlugins, MirrorPlugins))
        .add_plugins((WorldPlugins, RenderPlugins, ActorPlugins))
        .init_resource::<Next>()
        .add_systems(Update, hand_in.after(Stage::Step).before(Stage::Mirror));
    app
}

/// Shows a frame with these ticks, so far after the last of them.
fn frame(app: &mut App, people: Vec<Delta>, fraction: f32) {
    app.insert_resource(Next {
        people,
        fraction,
        ..Next::default()
    });
    app.update();
}

fn entity(app: &mut App, local: u32) -> Option<Entity> {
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
    };
    app.insert_resource(Next {
        people,
        references: vec![delta(vec![(id(0, ANNA), reference)], Vec::new())],
        fraction: 0.0,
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
