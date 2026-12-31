// SPDX-License-Identifier: GPL-3.0-only

//! Two made-up kinds of row in an app without a simulation: the test hands the deliveries in.

use bevy::ecs::component::Component;
use bevy::ecs::lifecycle::{Add, Remove};
use bevy::ecs::observer::On;
use bevy::ecs::system::ResMut;
use bevy::ecs::world::{Mut, World};
use nvengine_loop::{Deltas, Frame, LoopPlugins};
use nvsim_core::{EventSeq, Forms, ProjectionDelta, StoreKey, Tick};

use super::*;

/// A cup on a shelf. The height says how far it is lifted.
#[derive(Debug, Clone, PartialEq)]
struct Cup {
    on: FormId,
    height: f32,
}

impl Projection for Cup {
    type Value = u8;
    type Row = Self;
    const STORE: StoreKey<u8> = StoreKey::new("test.cups");

    fn row(_: FormId, _: &u8, _: Forms<'_>) -> Self {
        unreachable!("there is no simulation here")
    }
}

/// A shelf.
#[derive(Debug, Clone, PartialEq)]
struct Shelf;

impl Projection for Shelf {
    type Value = u8;
    type Row = Self;
    const STORE: StoreKey<u8> = StoreKey::new("test.shelves");

    fn row(_: FormId, _: &u8, _: Forms<'_>) -> Self {
        unreachable!("there is no simulation here")
    }
}

/// The entity of a cup, and that of the shelf it stands on.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
// state: mirror
struct CupShown {
    form: FormId,
    shelf: Entity,
}

/// How high the cup is drawn.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
// state: mirror
struct Drawn(f32);

/// The entity of a shelf.
#[derive(Component, Debug, Clone, Copy)]
// state: mirror
struct ShelfShown;

struct CupMirror;

impl Writes<CupShown> for CupMirror {}
impl Writes<Drawn> for CupMirror {}

impl Mirror for CupMirror {
    type Rows = Cup;
    // By name it comes before its parent.
    const ID: MirrorId = MirrorId("test.cups");
    const PARENTS: &'static [MirrorId] = &[ShelfMirror::ID, MirrorId("test.not-here")];
    const IN_PARTS: bool = true;

    fn spawn(
        form: FormId,
        row: &Cup,
        index: &MirrorIndices,
        out: &mut MirrorWriter<'_, Self>,
    ) -> Entity {
        let cup = out.spawn();
        let shelf = index.entity(row.on).expect("the shelf is there first");
        out.insert(cup, CupShown { form, shelf });
        cup
    }

    fn update(
        cup: Entity,
        old: &Cup,
        new: &Cup,
        _: &MirrorIndices,
        out: &mut MirrorWriter<'_, Self>,
    ) {
        assert_ne!(old, new);
        // A lifted cup is not drawn before `between` has worked out where.
        out.remove::<Drawn>(cup);
    }

    fn between(
        cup: Entity,
        previous: &Cup,
        current: &Cup,
        fraction: f32,
        out: &mut MirrorWriter<'_, Self>,
    ) {
        let way = current.height - previous.height;
        out.insert(cup, Drawn(previous.height + way * fraction));
    }
}

struct ShelfMirror;

impl Writes<ShelfShown> for ShelfMirror {}

impl Mirror for ShelfMirror {
    type Rows = Shelf;
    const ID: MirrorId = MirrorId("test.shelves");

    fn spawn(_: FormId, _: &Shelf, _: &MirrorIndices, out: &mut MirrorWriter<'_, Self>) -> Entity {
        let shelf = out.spawn();
        out.insert(shelf, ShelfShown);
        shelf
    }

    fn update(_: Entity, _: &Shelf, _: &Shelf, _: &MirrorIndices, _: &mut MirrorWriter<'_, Self>) {}
}

fn id(local: u32) -> FormId {
    FormId::from_parts(0, local).unwrap()
}

fn cup(on: u32, height: f32) -> Cup {
    Cup { on: id(on), height }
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

fn gone<R>(removed: &[u32]) -> ProjectionDelta<R> {
    ProjectionDelta {
        removed: removed.iter().copied().map(id).collect(),
        ..delta(Vec::new(), Vec::new())
    }
}

fn lifted(cup_id: u32, height: f32) -> ProjectionDelta<Cup> {
    delta(Vec::new(), vec![(id(cup_id), cup(9, height))])
}

fn nothing<R>() -> ProjectionDelta<R> {
    delta(Vec::new(), Vec::new())
}

fn full<R>(delta: ProjectionDelta<R>) -> ProjectionDelta<R> {
    ProjectionDelta {
        full: true,
        ..delta
    }
}

/// What the next frame gets in the place of what a simulation gives.
#[derive(Resource, Default)]
// state: presentation
struct Next {
    cups: Deltas<Cup>,
    shelves: Deltas<Shelf>,
    fraction: f32,
}

fn hand_in(
    mut next: ResMut<Next>,
    mut cups: ResMut<Deltas<Cup>>,
    mut shelves: ResMut<Deltas<Shelf>>,
    mut frame: ResMut<Frame>,
) {
    let next = std::mem::take(&mut *next);
    *cups = next.cups;
    *shelves = next.shelves;
    frame.fraction = next.fraction;
}

fn app() -> App {
    let mut app = App::new();
    // The plugins of the mirrors may come before the group that runs them.
    app.add_plugins(MirrorPlugin::<CupMirror>::default())
        .add_plugins((LoopPlugins, MirrorPlugins))
        .add_plugins(MirrorPlugin::<ShelfMirror>::default())
        .init_resource::<Next>()
        .add_systems(Update, hand_in.after(Stage::Step).before(Stage::Mirror));
    app
}

/// Shows a frame with these ticks.
fn frame(
    app: &mut App,
    shelves: Vec<ProjectionDelta<Shelf>>,
    cups: Vec<ProjectionDelta<Cup>>,
    fraction: f32,
) {
    let mut next = Next {
        fraction,
        ..Next::default()
    };
    next.shelves.ticks = shelves;
    next.cups.ticks = cups;
    app.insert_resource(next);
    app.update();
}

/// An app that shows the shelf 9 with these cups on it.
fn with_cups(cups: &[u32]) -> App {
    let mut app = app();
    let cups = cups.iter().map(|at| (id(*at), cup(9, 0.0))).collect();
    let shelf = delta(vec![(id(9), Shelf)], Vec::new());
    frame(&mut app, vec![shelf], vec![delta(cups, Vec::new())], 0.0);
    app
}

fn entity(app: &App, form: u32) -> Option<Entity> {
    app.world().resource::<MirrorIndices>().entity(id(form))
}

/// The forms of all cups that have an entity.
fn cups(app: &mut App) -> Vec<FormId> {
    let mut shown = app.world_mut().query::<&CupShown>();
    let mut forms: Vec<_> = shown.iter(app.world()).map(|cup| cup.form).collect();
    forms.sort_unstable();
    forms
}

fn drawn(app: &App, form: u32) -> Option<f32> {
    let entity = entity(app, form).unwrap();
    app.world().get::<Drawn>(entity).map(|drawn| drawn.0)
}

#[test]
fn a_removed_row_removes_its_entity() {
    let mut app = with_cups(&[1, 2]);
    let (first, second) = (entity(&app, 1).unwrap(), entity(&app, 2).unwrap());
    assert_eq!(cups(&mut app), [id(1), id(2)]);
    frame(&mut app, vec![nothing()], vec![gone(&[1])], 0.0);
    assert_eq!(cups(&mut app), [id(2)]);
    assert_eq!((entity(&app, 1), entity(&app, 2)), (None, Some(second)));
    assert!(app.world().get_entity(first).is_err());
    let history = app.world().resource::<RowHistory<CupMirror>>();
    assert_eq!(history.current(id(1)), None);
}

#[test]
fn what_a_large_game_leaves_out_at_first_comes_later() {
    let mut app = with_cups(&[1, 2]);
    let cups_of = |more: &[u32]| {
        let rows = more.iter().map(|at| (id(*at), cup(9, 1.0))).collect();
        delta(rows, Vec::new())
    };
    let mut next = Next::default();
    next.shelves.start = Some(full(delta(vec![(id(9), Shelf)], Vec::new())));
    next.cups.start = Some(full(cups_of(&[1])));
    app.insert_resource(next);
    app.update();
    assert_eq!(cups(&mut app), [id(1)]);
    // The next part comes before the ticks of its frame.
    let mut next = Next::default();
    next.cups.more = Some(cups_of(&[2, 3]));
    next.cups.ticks = vec![lifted(2, 4.0)];
    app.insert_resource(next);
    app.update();
    assert_eq!(cups(&mut app), [id(1), id(2), id(3)]);
    let history = app.world().resource::<RowHistory<CupMirror>>();
    assert_eq!(history.current(id(2)).map(|cup| cup.height), Some(4.0));
    assert!(!history.is_new());
}

/// What came and went, in this order.
#[derive(Resource, Default)]
// state: presentation
struct Order(Vec<&'static str>);

#[test]
fn children_are_added_after_and_removed_before_their_parent() {
    let mut app = app();
    app.init_resource::<Order>();
    app.add_observer(|_: On<'_, '_, Add<ShelfShown>>, mut order: ResMut<Order>| {
        order.0.push("shelf comes");
    });
    app.add_observer(
        |_: On<'_, '_, Remove<ShelfShown>>, mut order: ResMut<Order>| {
            order.0.push("shelf goes");
        },
    );
    app.add_observer(|_: On<'_, '_, Add<CupShown>>, mut order: ResMut<Order>| {
        order.0.push("cup comes");
    });
    app.add_observer(
        |_: On<'_, '_, Remove<CupShown>>, mut order: ResMut<Order>| {
            order.0.push("cup goes");
        },
    );
    let new = |at: u32| delta(vec![(id(at), cup(9, 0.0))], Vec::new());
    let shelf = || delta(vec![(id(9), Shelf)], Vec::new());
    // Everything in one frame: what is gone in the second tick comes back in the third.
    frame(
        &mut app,
        vec![shelf(), gone(&[9]), shelf()],
        vec![new(1), gone(&[1]), new(2)],
        0.0,
    );
    let order = &app.world().resource::<Order>().0;
    let comes = ["shelf comes", "cup comes"];
    assert_eq!(order[..2], comes);
    assert_eq!(order[2..4], ["cup goes", "shelf goes"]);
    assert_eq!(order[4..], comes);
    assert_eq!(cups(&mut app), [id(2)]);
}

#[test]
fn a_full_delivery_after_a_load_leaves_no_old_entity() {
    let mut app = with_cups(&[1, 2]);
    frame(&mut app, vec![nothing()], vec![lifted(2, 8.0)], 0.5);
    assert_eq!(drawn(&app, 2), Some(4.0));
    let before = [1, 2, 9].map(|form| entity(&app, form).unwrap());

    let mut next = Next::default();
    // The shelf has another form in the save, and the cup 2 is there again.
    let shelf = delta(vec![(id(8), Shelf)], Vec::new());
    next.shelves.start = Some(full(shelf));
    let there = vec![(id(2), cup(8, 1.0)), (id(3), cup(8, 3.0))];
    next.cups.start = Some(full(delta(there, Vec::new())));
    // The frame of the load also has a tick.
    next.cups.ticks = vec![gone(&[3])];
    next.fraction = 0.5;
    app.insert_resource(next);
    app.update();

    assert!(
        before
            .iter()
            .all(|old| app.world().get_entity(*old).is_err())
    );
    assert_eq!(cups(&mut app), [id(2)]);
    assert_eq!((entity(&app, 1), entity(&app, 9)), (None, None));
    // It does not glide there from where it was in the game before.
    assert_eq!(drawn(&app, 2), Some(1.0));
    let cup = app.world().get::<CupShown>(entity(&app, 2).unwrap());
    assert_eq!(cup.unwrap().shelf, entity(&app, 8).unwrap());
}

#[test]
fn nobody_finds_the_old_game_in_the_next_one_that_begins_while_it_still_goes() {
    let mut app = with_cups(&(10..9_010).collect::<Vec<_>>());
    frame(&mut app, vec![full(nothing())], vec![full(nothing())], 0.0);
    // The shelves go at once, because a query may look for them.
    let shelves = |app: &mut App| {
        app.world_mut()
            .query::<&ShelfShown>()
            .iter(app.world())
            .count()
    };
    assert_eq!((cups(&mut app).len(), shelves(&mut app)), (7_000, 0));

    // The next game has some of the same forms, and they are other cups.
    let mut next = Next::default();
    next.shelves.start = Some(full(delta(vec![(id(9), Shelf)], Vec::new())));
    let new = (9_000..9_020).map(|form| (id(form), cup(9, 3.0)));
    next.cups.start = Some(full(delta(new.collect(), Vec::new())));
    app.insert_resource(next);
    app.update();
    let ours: Vec<_> = (9_000..9_020).map(|form| entity(&app, form)).collect();
    let mut frames = 0;
    loop {
        let history = app.world().resource::<RowHistory<CupMirror>>();
        for form in 10..9_020 {
            let is_new = form >= 9_000;
            assert_eq!(entity(&app, form).is_some(), is_new, "{form}");
            assert_eq!(history.current(id(form)).is_some(), is_new, "{form}");
        }
        for (form, ours) in (9_000..).zip(&ours) {
            assert_eq!((drawn(&app, form), entity(&app, form)), (Some(3.0), *ours));
        }
        if cups(&mut app).len() == 20 {
            break;
        }
        frames += 1;
        assert!(frames < 10, "the old ones never go");
        frame(&mut app, Vec::new(), Vec::new(), 0.0);
    }
    assert_eq!(frames, 3);
}

#[test]
fn what_a_large_game_leaves_goes_in_small_parts_until_the_next_one_comes() {
    let all: Vec<_> = (10..26_010).collect();
    let mut app = with_cups(&all);
    let count = |app: &mut App| cups(app).len();
    assert_eq!(count(&mut app), 26_000);
    // The game ends, and the player sees the first screen. Nobody finds a cup any more, though most still have an entity.
    frame(&mut app, Vec::new(), vec![full(nothing())], 0.0);
    assert_eq!(count(&mut app), 24_000);
    assert!(all.iter().all(|form| entity(&app, *form).is_none()));
    assert!(entity(&app, 9).is_some(), "the shelf is of another mirror");
    frame(&mut app, Vec::new(), Vec::new(), 0.0);
    assert_eq!(count(&mut app), 22_000);
    // The rows of another game come behind a loading screen.
    let world = app.world_mut();
    world.resource_scope(|world, mut history: Mut<'_, RowHistory<CupMirror>>| {
        history.show(0.0, true, world);
    });
    assert_eq!(count(&mut app), 2_000);
    frame(&mut app, Vec::new(), Vec::new(), 0.0);
    assert_eq!(count(&mut app), 0);
}

#[test]
fn the_history_holds_the_last_two_ticks() {
    let mut app = with_cups(&[1]);
    let heights = |app: &App| {
        let history = app.world().resource::<RowHistory<CupMirror>>();
        let previous = history.previous(id(1)).unwrap().height;
        (previous, history.current(id(1)).unwrap().height)
    };
    assert_eq!((heights(&app), drawn(&app, 1)), ((0.0, 0.0), Some(0.0)));
    // Two ticks in one frame: only the last two rows count.
    let two = vec![lifted(1, 4.0), lifted(1, 8.0)];
    frame(&mut app, Vec::new(), two, 0.25);
    assert_eq!((heights(&app), drawn(&app, 1)), ((4.0, 8.0), Some(5.0)));
    // No tick: only the fraction moved on.
    frame(&mut app, Vec::new(), Vec::new(), 0.5);
    assert_eq!((heights(&app), drawn(&app, 1)), ((4.0, 8.0), Some(6.0)));
    // A tick that leaves the cup where it is.
    frame(&mut app, Vec::new(), vec![nothing()], 0.5);
    assert_eq!((heights(&app), drawn(&app, 1)), ((8.0, 8.0), Some(8.0)));
    // It moved and came to rest within one frame.
    let moved = vec![lifted(1, 2.0), nothing()];
    frame(&mut app, Vec::new(), moved, 0.5);
    assert_eq!((heights(&app), drawn(&app, 1)), ((2.0, 2.0), Some(2.0)));
}

#[test]
fn the_last_row_of_what_is_gone_is_there_for_one_frame() {
    let mut app = with_cups(&[1, 2]);
    let gone_at = |app: &App, form| {
        let history = app.world().resource::<RowHistory<CupMirror>>();
        history.gone(id(form)).map(|cup| cup.height)
    };
    // It moved in the first tick, went away in the second, and the third knows nothing of it.
    let ticks = vec![lifted(1, 4.0), gone(&[1]), nothing()];
    frame(&mut app, Vec::new(), ticks, 0.5);
    assert_eq!((gone_at(&app, 1), entity(&app, 1)), (Some(4.0), None));
    assert_eq!(gone_at(&app, 2), None, "it is still there");
    frame(&mut app, Vec::new(), Vec::new(), 0.5);
    assert_eq!(gone_at(&app, 1), None);
    // What a full delivery does not have belongs to the game before.
    let ticks = vec![gone(&[2]), full(nothing())];
    frame(&mut app, Vec::new(), ticks, 0.5);
    assert_eq!((gone_at(&app, 2), entity(&app, 2)), (None, None));
}

#[test]
fn what_is_at_rest_is_not_drawn_again() {
    let mut app = with_cups(&[1, 2]);
    let cup = entity(&app, 1).unwrap();
    app.world_mut().entity_mut(cup).insert(Drawn(77.0));
    frame(&mut app, vec![nothing()], vec![lifted(2, 8.0)], 0.5);
    assert_eq!((drawn(&app, 1), drawn(&app, 2)), (Some(77.0), Some(4.0)));
}

#[test]
fn the_history_names_what_a_frame_shows_anew_and_what_it_lost() {
    let mut app = with_cups(&[1, 2, 3]);
    let lists = |app: &App| {
        let history = app.world().resource::<RowHistory<CupMirror>>();
        [history.left(), history.shown()].map(<[FormId]>::to_vec)
    };
    let ids = |of: &[u32]| of.iter().copied().map(id).collect::<Vec<_>>();
    assert_eq!(lists(&app), [ids(&[]), ids(&[1, 2, 3])], "all are new");
    // One is lifted, and as long as it is between two ticks each frame shows it otherwise.
    frame(&mut app, Vec::new(), vec![lifted(2, 4.0)], 0.25);
    assert_eq!(lists(&app), [ids(&[]), ids(&[2])]);
    frame(&mut app, Vec::new(), Vec::new(), 0.5);
    assert_eq!(lists(&app), [ids(&[]), ids(&[2])]);
    // It comes to rest, which is something else than the last frame showed. Then nothing happens any more.
    frame(&mut app, Vec::new(), vec![nothing()], 0.5);
    assert_eq!(lists(&app), [ids(&[]), ids(&[2])]);
    frame(&mut app, Vec::new(), vec![nothing()], 0.5);
    assert_eq!(lists(&app), [ids(&[]), ids(&[])]);
    // One moves and is gone within a frame.
    let ticks = vec![lifted(1, 4.0), gone(&[1])];
    frame(&mut app, Vec::new(), ticks, 0.5);
    assert_eq!(lists(&app), [ids(&[1]), ids(&[])]);
    // After a load everything is another one.
    let there = delta(vec![(id(2), cup(9, 1.0))], Vec::new());
    frame(&mut app, Vec::new(), vec![full(there)], 0.5);
    let is_new = |app: &App| app.world().resource::<RowHistory<CupMirror>>().is_new();
    assert_eq!(lists(&app), [ids(&[]), ids(&[2])]);
    assert!(is_new(&app));
    frame(&mut app, Vec::new(), Vec::new(), 0.5);
    assert!(!is_new(&app));
}

#[test]
fn a_component_that_is_removed_is_off_the_entity() {
    let mut world = World::new();
    let mut out = MirrorWriter::<CupMirror>::new(&mut world);
    let cup = out.spawn();
    let shelf = out.spawn();
    out.insert(cup, Drawn(1.0));
    out.insert(cup, CupShown { form: id(1), shelf });
    out.remove::<Drawn>(cup);
    assert_eq!(world.get::<Drawn>(cup), None);
    // The other one stays.
    assert!(world.get::<CupShown>(cup).is_some());
}

#[test]
fn an_entity_that_something_else_took_away_is_left_alone() {
    let mut app = with_cups(&[1]);
    let cup = entity(&app, 1).unwrap();
    app.world_mut().despawn(cup);
    frame(&mut app, Vec::new(), vec![lifted(1, 8.0)], 0.5);
    frame(&mut app, Vec::new(), vec![gone(&[1])], 0.5);
    assert_eq!((cups(&mut app).len(), entity(&app, 1)), (0, None));
}

#[test]
#[should_panic(expected = "the form 00000009 has an entity of `test.shelves`")]
fn two_mirrors_in_the_index_cannot_show_one_form() {
    let _ = with_cups(&[9]);
}

/// The name on a shelf: something else about a form that another mirror shows.
#[derive(Component, Debug, Clone, Copy)]
// state: mirror
struct NameShown;

struct NameMirror;

impl Writes<NameShown> for NameMirror {}

impl Mirror for NameMirror {
    type Rows = Shelf;
    const ID: MirrorId = MirrorId("test.names");
    const IN_INDEX: bool = false;

    fn spawn(_: FormId, _: &Shelf, _: &MirrorIndices, out: &mut MirrorWriter<'_, Self>) -> Entity {
        let name = out.spawn();
        out.insert(name, NameShown);
        name
    }

    fn update(_: Entity, _: &Shelf, _: &Shelf, _: &MirrorIndices, _: &mut MirrorWriter<'_, Self>) {}
}

#[test]
fn a_mirror_that_is_not_in_the_index_shows_forms_of_another_one() {
    let mut app = app();
    app.add_plugins(MirrorPlugin::<NameMirror>::default());
    let names = |app: &mut App| {
        let mut shown = app.world_mut().query::<(Entity, &NameShown)>();
        let names = shown.iter(app.world()).map(|(entity, _)| entity);
        names.collect::<Vec<_>>()
    };
    let shelf = || vec![delta(vec![(id(9), Shelf)], Vec::new())];
    frame(&mut app, shelf(), Vec::new(), 0.0);
    let shown = entity(&app, 9).unwrap();
    assert!(app.world().get::<ShelfShown>(shown).is_some());
    let name = names(&mut app);
    assert!(name.len() == 1 && name[0] != shown);

    // Both go in one tick and come back in the next.
    let mut ticks = vec![gone(&[9])];
    ticks.extend(shelf());
    frame(&mut app, ticks, Vec::new(), 0.0);
    let (again, new_name) = (entity(&app, 9).unwrap(), names(&mut app));
    assert!(again != shown && new_name.len() == 1 && new_name != name);
    frame(&mut app, vec![gone(&[9])], Vec::new(), 0.0);
    assert_eq!((entity(&app, 9), names(&mut app)), (None, Vec::new()));
}

/// A mirror with this name and these parents.
macro_rules! empty_mirror {
    ($name:ident, $id:literal, $parent:literal) => {
        struct $name;
        impl Mirror for $name {
            type Rows = Shelf;
            const ID: MirrorId = MirrorId($id);
            const PARENTS: &'static [MirrorId] = &[MirrorId($parent)];
            fn spawn(
                _: FormId,
                _: &Shelf,
                _: &MirrorIndices,
                out: &mut MirrorWriter<'_, Self>,
            ) -> Entity {
                out.spawn()
            }
            fn update(
                _: Entity,
                _: &Shelf,
                _: &Shelf,
                _: &MirrorIndices,
                _: &mut MirrorWriter<'_, Self>,
            ) {
            }
        }
    };
}

empty_mirror!(Hen, "test.hen", "test.egg");
empty_mirror!(Egg, "test.egg", "test.hen");
empty_mirror!(OtherHen, "test.hen", "test.none");

#[test]
#[should_panic(expected = "mirrors are parents in a circle: test.egg, test.hen")]
fn a_circle_of_parents_is_refused() {
    let mut app = app();
    app.add_plugins(MirrorPlugin::<Hen>::default())
        .add_plugins(MirrorPlugin::<Egg>::default());
    app.update();
}

#[test]
#[should_panic(expected = "two mirrors are called `test.hen`")]
fn two_mirrors_with_one_name_are_refused() {
    let mut app = App::new();
    app.add_plugins(MirrorPlugin::<Hen>::default())
        .add_plugins(MirrorPlugin::<OtherHen>::default());
}
