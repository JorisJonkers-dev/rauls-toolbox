// SPDX-License-Identifier: GPL-3.0-only

//! Somebody plays the made-up village with the keyboard and the mouse: from the first screen through its quest, with a save
//! and a load on the way.
//!
//! Joins every plugin group that [`nvengine_app::play`] wires with a game of `nvsim-game`. The parts have tests of their own;
//! only this one shows that they make a game together. Nothing is drawn, so it needs no graphics driver.

#[path = "../examples/first_walk/hands.rs"]
#[expect(dead_code, reason = "some of it is for pictures")]
mod hands;
#[path = "../examples/first_walk/saltwell.rs"]
mod saltwell;
#[path = "../examples/first_walk/walk.rs"]
mod walk;

use std::collections::{HashMap, HashSet, VecDeque};

use bevy::app::App;
use bevy::ecs::component::ComponentId;
use bevy::ecs::entity::Entity;
use bevy::ecs::schedule::graph::{Dag, Direction};
use bevy::ecs::schedule::{
    MultiThreadedExecutor, NodeId, Schedule, Schedules, SingleThreadedExecutor, SystemKey,
};
use bevy::ecs::system::SystemAccess;
use bevy::ecs::world::Mut;
use bevy::input::keyboard::KeyCode;
use bevy::math::Vec3;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow, Window};
use nvdata_resolve::FormId;
use nvdata_testkit::TempDir;
use nvengine_actors::{Bystanders, LooksPlugin, Person, PersonMirror};
use nvengine_app::{Names, Notes};
use nvengine_input::send;
use nvengine_loop::{RunningGame, Saves};
use nvengine_mirror::{MirrorIndices, RowHistory};
use nvengine_testkit::places::village::{
    ASKED, CLAPPER, COIN, DONE, FOUND, ODO, QUEST, REWARD, TESSA, Village, talk,
};
use nvengine_testkit::places::{Place as _, Size};
use nvengine_ui::screens::{conversation, pause, start, wrist};
use nvengine_ui::{ENGLISH, Moon, When};
use nvengine_ui_bevy::{LoadingScreen, Menus, Playing, Wrist};
use nvengine_world::{CameraSpace, PlacedReference};
use nvsim_actors::commands::renumber;
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_actors::{ActorCommand, CharacterId};
use nvsim_core::{PeerId, Precision};
use nvsim_items::stores::held::HELD;
use nvsim_quests::stores::progress::QUESTS;
use nvsim_testkit::id;
use nvsim_time::stores::clock::clock_in;

use hands::Hands;
use saltwell::{Saltwell, saltwell};

const SMALL: Size = Size {
    cells_around: 1,
    pixels: 16,
};

fn begin(home: &TempDir) -> (Hands, Saltwell) {
    let village = saltwell(SMALL, Village::MORNING, home.path());
    let hands = Hands::on(village.play.clone(), None);
    (hands, village)
}

/// How many of an object the player carries.
fn carries(hands: &Hands, base: u32) -> u32 {
    let stores = hands.game().unwrap().world().stores();
    let body = body_of(stores.get(PLAYERS), PeerId(0)).unwrap();
    let held = stores.get(HELD).get(body);
    held.map_or(0, |held| held.count_of(&id(0, base)))
}

/// The stage of the quest.
fn stage(hands: &Hands) -> Option<i16> {
    let stores = hands.game().unwrap().world().stores();
    stores.get(QUESTS).get(id(0, QUEST))?.stage()
}

/// The hour of the day in the game.
fn hour(hands: &Hands) -> f32 {
    let stores = hands.game().unwrap().world().stores();
    clock_in(stores).now().hour()
}

fn is_told(app: &App, note: &str) -> bool {
    let notes = app.world().resource::<Notes>();
    notes.texts().any(|text| text.contains(note))
}

#[test]
fn the_quest_can_be_played_from_the_first_screen_to_its_end() {
    let home = TempDir::new("walk");
    let (mut hands, _village) = begin(&home);
    walk::begins(&mut hands, "new-game");
    assert!(hands.feet().distance(Village::gate().feet) < 0.1);
    let seen_from = |hands: &Hands| hands.app.world().resource::<CameraSpace>().0;
    assert_eq!(seen_from(&hands), Some(Village.space()));

    hands.walks_to(TESSA.feet + Vec3::new(0.3, 0.0, 1.8));
    walk::speaks_to(&mut hands, TESSA);
    let names = hands.app.world().resource::<Names>();
    let world = hands.game().unwrap().world();
    assert_eq!(names.of_reference(world, TESSA.id()), TESSA.name);
    walk::listens(&mut hands);
    walk::says(&mut hands, talk::WHAT_IS_MISSING);
    walk::leaves(&mut hands);
    assert_eq!(stage(&hands), Some(ASKED));
    assert!(is_told(&hands.app, "Ask Odo Brandt"));

    hands.walks_to(ODO.feet + Vec3::new(1.8, 0.0, 0.4));
    walk::speaks_to(&mut hands, ODO);
    walk::listens(&mut hands);
    walk::says(&mut hands, talk::ABOUT_THE_CLAPPER);
    walk::leaves(&mut hands);
    assert_eq!(stage(&hands), Some(FOUND));

    walk::goes_into_the_house(&mut hands);
    walk::takes(&mut hands, CLAPPER);
    assert_eq!(carries(&hands, CLAPPER.local()), 1);
    let (feet, now) = (hands.feet(), hour(&hands));

    // A save, and the way back to the first screen.
    walk::pauses_and(&mut hands, "save");
    hands.waits_for_the_saves();
    hands.waits_until("the game is saved", |app| is_told(app, "Game saved"));
    hands.presses(KeyCode::Escape);
    walk::pauses_and(&mut hands, "first-screen");
    // The question whether to leave counts a moment after it is seen.
    hands.waits(30);
    hands.chooses("leave");
    let first = start::id().to_string();
    hands.waits_until("the first screen is there", |app| Hands::is_in(app, &first));
    assert!(hands.game().is_none());
    hands.waits(1);
    assert_eq!(hands.app.world().resource::<Notes>().texts().len(), 0);
    assert_eq!(seen_from(&hands), None);

    // Another run of the program goes on with it.
    drop(hands);
    let (mut hands, _village) = begin(&home);
    walk::begins(&mut hands, "load");
    assert!(hands.feet().distance(feet) < 0.1, "{}", hands.feet());
    assert!((hour(&hands) - now).abs() < 0.1);
    assert_eq!(
        (stage(&hands), carries(&hands, CLAPPER.local())),
        (Some(FOUND), 1)
    );

    walk::leaves_the_house(&mut hands);
    hands.walks_to(TESSA.feet + Vec3::new(1.2, 0.0, 1.6));
    walk::speaks_to(&mut hands, TESSA);
    walk::listens(&mut hands);
    hands.waits_until("she says thanks and no more", |app| Hands::is_in(app, ""));
    assert_eq!(stage(&hands), Some(DONE));
    assert_eq!(carries(&hands, CLAPPER.local()), 0);
    assert_eq!(carries(&hands, COIN), REWARD);

    // And the day goes on.
    let now = hour(&hands);
    hands.waits(60);
    assert!(hour(&hands) > now);
}

/// The number of the character that the game is about.
fn plays(hands: &Hands) -> u64 {
    let stores = hands.game().unwrap().world().stores();
    let players = stores.get(PLAYERS);
    let body = body_of(players, PeerId(0)).unwrap();
    players.get(body).unwrap().id.0
}

/// The names of the characters and their saves, as the page shows them.
fn shelf(hands: &Hands) -> Vec<(String, Vec<String>)> {
    let playing = hands.app.world().resource::<Playing>();
    let all = playing.characters.iter().map(|one| {
        let saves = one.saves.iter().map(|save| format!("{:?}", save.made));
        (one.called(&ENGLISH), saves.collect())
    });
    all.collect()
}

/// Saves with the key, or loads.
fn uses_key(hands: &mut Hands, key: KeyCode) {
    hands.presses(key);
    hands.waits(2);
    hands.waits_for_the_saves();
}

fn goes_to_the_first_screen(hands: &mut Hands) {
    walk::pauses_and(hands, "first-screen");
    hands.waits(30);
    hands.chooses("leave");
    let first = start::id().to_string();
    hands.waits_until("the first screen is there", |app| Hands::is_in(app, &first));
}

#[test]
fn every_character_goes_on_with_its_own_saves() {
    let home = TempDir::new("walk-characters");
    let (mut hands, _village) = begin(&home);
    let of = |name: &str, saves: &[&str]| {
        let saves = saves.iter().map(|save| (*save).to_owned()).collect();
        (name.to_owned(), saves)
    };

    walk::begins(&mut hands, "new-game");
    let first = plays(&hands);
    hands.walks_to(TESSA.feet + Vec3::new(0.3, 0.0, 1.8));
    uses_key(&mut hands, KeyCode::F5);
    assert_eq!(shelf(&hands), [of("Character 1", &["Quick(1)"])]);
    let there = hands.feet();
    goes_to_the_first_screen(&mut hands);
    walk::begins(&mut hands, "new-game");
    let second = plays(&hands);
    assert_ne!(first, second);
    for _ in 0..4 {
        uses_key(&mut hands, KeyCode::F5);
    }
    // As many as the setting says, and none of them is one of the other character.
    let two = [
        of("Character 2", &["Quick(1)", "Quick(3)", "Quick(2)"]),
        of("Character 1", &["Quick(1)"]),
    ];
    assert_eq!(shelf(&hands), two);

    // The key loads what belongs to the one who plays.
    hands.walks_to(TESSA.feet + Vec3::new(0.3, 0.0, 1.8));
    let from = hands.feet();
    hands.presses(KeyCode::F9);
    let is_loading = |app: &App| app.world().resource::<LoadingScreen>().is_there();
    hands.waits_until("the loading screen comes", is_loading);
    assert!(hands.feet().distance(from) < 0.1);
    hands.waits_until("it is gone", |app| !is_loading(app));
    assert_eq!(plays(&hands), second);
    assert!(hands.feet().distance(Village::gate().feet) < 0.1);
    // Another one is loaded while the game runs, and then he is the first one of the page.
    walk::pauses_and(&mut hands, "load");
    hands.chooses(&format!("character {first:016x}"));
    hands.chooses("save");
    hands.waits(30);
    hands.chooses("load");
    hands.waits_until("the menus are gone", |app| Hands::is_in(app, ""));
    hands.waits(5);
    assert_eq!(plays(&hands), first);
    assert!(hands.feet().distance(there) < 0.1);
    assert_eq!(shelf(&hands)[0].0, "Character 1");

    // A save from before there were characters goes on as one of its own.
    let old = "newest".parse().unwrap();
    hands
        .app
        .world_mut()
        .resource_scope(|world, mut saves: Mut<'_, Saves>| {
            saves.save(world.resource::<RunningGame>(), old).unwrap();
        });
    hands.waits_for_the_saves();
    let seen = shelf(&hands);
    let nobody = of("Unknown character", &["Unknown"]);
    assert!(seen.contains(&nobody), "{seen:?}");
    walk::pauses_and(&mut hands, "load");
    hands.chooses("character nobody");
    hands.chooses("save");
    hands.waits(30);
    hands.chooses("load");
    hands.waits_until("the menus are gone", |app| Hands::is_in(app, ""));
    hands.waits(5);
    let third = plays(&hands);
    assert!(![first, second].contains(&third));
    uses_key(&mut hands, KeyCode::F5);
    assert_eq!(shelf(&hands)[0], of("Character 3", &["Quick(1)"]));
    assert_eq!(shelf(&hands).len(), 4);
}

/// The state of the game after each part of a visit to one of the villagers.
fn visit(is_on_many_threads: bool) -> Vec<String> {
    let home = TempDir::new("walk-threads");
    let (mut hands, _village) = begin(&home);
    let mut schedules = hands.app.world_mut().resource_mut::<Schedules>();
    for (_, schedule) in schedules.iter_mut() {
        if is_on_many_threads {
            schedule.set_executor(MultiThreadedExecutor::new());
        } else {
            schedule.set_executor(SingleThreadedExecutor::new());
        }
    }
    let mut states = Vec::new();
    let mut notes = |hands: &Hands| {
        let world = hands.game().unwrap().world();
        states.push(format!(
            "tick {}, {}",
            world.tick().0,
            world.hash(Precision::Exact)
        ));
    };
    walk::begins(&mut hands, "new-game");
    // The number of a new character is by chance, and it is a part of the state.
    let (from, to) = (CharacterId(plays(&hands)), CharacterId(7));
    let mut game = hands.app.world_mut().resource_mut::<RunningGame>();
    let tick = game.next_tick();
    let named = ActorCommand::from(renumber::Command { from, to });
    send(&mut game, tick, named.into()).unwrap();
    hands.waits(5);
    assert_eq!(plays(&hands), to.0);
    notes(&hands);
    hands.walks_to(TESSA.feet + Vec3::new(0.3, 0.0, 1.8));
    notes(&hands);
    walk::speaks_to(&mut hands, TESSA);
    walk::listens(&mut hands);
    walk::says(&mut hands, talk::WHAT_IS_MISSING);
    walk::leaves(&mut hands);
    notes(&hands);
    walk::goes_into_the_house(&mut hands);
    walk::takes(&mut hands, CLAPPER);
    notes(&hands);
    hands.waits(60);
    notes(&hands);
    states
}

#[test]
fn the_game_is_the_same_on_one_thread_and_on_many() {
    let one = visit(false);
    assert_eq!(one, visit(true));
    assert!(
        one.windows(2).all(|two| two[0] != two[1]),
        "something happens"
    );
}

/// Two steps of a frame that share the game or the menus have an order. Without one a game could be another one on one machine than
/// on another.
#[test]
fn whoever_has_to_do_with_the_game_has_a_fixed_turn_in_a_frame() {
    let home = TempDir::new("walk-order");
    let (hands, _village) = begin(&home);
    let world = hands.app.world();
    let shared = [
        world.components().component_id::<RunningGame>(),
        world.components().component_id::<Menus>(),
    ];
    assert!(shared.iter().all(Option::is_some));
    let mut free = Vec::new();
    for (label, schedule) in world.resource::<Schedules>().iter() {
        let Ok(steps) = schedule.systems() else {
            continue;
        };
        let names: HashMap<_, _> = steps
            .map(|(key, step)| (key, step.name().to_string()))
            .collect();
        for (one, other, what) in &schedule.graph().conflicting_systems().0 {
            // Nothing is named when one of the two takes the whole world.
            if what.is_empty() || what.iter().any(|part| shared.contains(&Some(*part))) {
                free.push(format!("{label:?}: {} and {}", names[one], names[other]));
            }
        }
    }
    assert!(
        free.is_empty(),
        "no order, and the names are there with the feature `systems`: {free:#?}"
    );
}

/// Every node reachable from `from`, where a set node stands for its members and a member
/// inherits the edges of its sets, as `ScheduleGraph::build_schedule` flattens them.
fn reachable(schedule: &Schedule, from: NodeId) -> HashSet<NodeId> {
    let dependency = schedule.graph().dependency();
    let hierarchy = schedule.graph().hierarchy();
    // The members of a set, transitively.
    let members = |set: NodeId, hierarchy: &Dag<NodeId>| {
        let mut out = HashSet::new();
        let mut queue = VecDeque::from([set]);
        while let Some(node) = queue.pop_front() {
            for child in hierarchy.neighbors(node) {
                if out.insert(child) {
                    queue.push_back(child);
                }
            }
        }
        out
    };
    // The sets a system belongs to, transitively.
    let sets_of = |system: NodeId, hierarchy: &Dag<NodeId>| {
        let mut out = HashSet::new();
        let mut queue = VecDeque::from([system]);
        while let Some(node) = queue.pop_front() {
            for parent in hierarchy.neighbors_directed(node, Direction::Incoming) {
                if out.insert(parent) {
                    queue.push_back(parent);
                }
            }
        }
        out
    };
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([from]);
    while let Some(node) = queue.pop_front() {
        if !seen.insert(node) {
            continue;
        }
        for next in dependency.neighbors(node) {
            queue.push_back(next);
        }
        if node.is_system() {
            // A member inherits the dependency edges of its sets.
            for set in sets_of(node, hierarchy) {
                for next in dependency.neighbors(set) {
                    queue.push_back(next);
                }
            }
        } else {
            // A set stands for its members.
            for member in members(node, hierarchy) {
                queue.push_back(member);
            }
        }
    }
    seen
}

/// A step that makes or takes away people or things has an order with every step that looks for them,
/// in one schedule or the other way round. Bevy cannot see the makers, because making or taking away an
/// entity goes through `Commands`, which say nothing: the list of them is written by hand in
/// `nvengine-actors`, and the readers are derived from what the steps say they read. A step that takes
/// the whole world is left out, as in the test above. Marks on the ground are no entities: they live in
/// `Place`, whose conflicts Bevy sees already.
#[test]
fn whoever_makes_or_takes_away_has_an_order_with_whoever_looks_for_them() {
    let home = TempDir::new("walk-makers");
    let (mut hands, _village) = begin(&home);
    let world = hands.app.world_mut();
    let people = world.register_component::<Person>();
    let things = world.register_component::<PlacedReference>();
    let mut free = Vec::new();
    let mut checked = 0;
    for (label, schedule) in world.resource::<Schedules>().iter() {
        let Ok(steps) = schedule.systems_with_access() else {
            continue;
        };
        let steps: Vec<_> = steps.collect();
        let names: HashMap<_, _> = steps
            .iter()
            .map(|(key, step)| (*key, step.system().name().to_string()))
            .collect();
        // The readers of a kind, from what the steps say they read.
        let readers = |component: ComponentId| -> Vec<SystemKey> {
            steps
                .iter()
                .filter_map(|(key, step)| {
                    let SystemAccess::Shared(access) = step.access() else {
                        return None;
                    };
                    access.combined_access().has_read(component).then_some(*key)
                })
                .collect()
        };
        for (component, makers) in [
            (people, LooksPlugin::makers_of_people_in(schedule)),
            (things, LooksPlugin::makers_of_things_in(schedule)),
        ] {
            for (name, maker) in &makers {
                for reader in readers(component) {
                    if *maker == reader {
                        continue;
                    }
                    checked += 1;
                    let forward = reachable(schedule, NodeId::System(*maker))
                        .contains(&NodeId::System(reader));
                    let backward = reachable(schedule, NodeId::System(reader))
                        .contains(&NodeId::System(*maker));
                    if !forward && !backward {
                        free.push(format!("{label:?}: {name} and {}", names[&reader]));
                    }
                }
            }
        }
    }
    assert!(checked > 0, "no pair of a maker and a reader was checked");
    assert!(
        free.is_empty(),
        "no order, and the names are there with the feature `systems`: {free:#?}"
    );
}

/// The kind of entity that a step can make or take away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Kind {
    /// A person, shown by `Person`.
    People,
    /// A thing, shown by `PlacedReference`.
    Things,
}

/// The step of the hand-written list that made an entity, as far as the world says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Maker {
    /// `apply` of `nvengine-mirror`, through the mirror that shows the form.
    Apply,
    /// `stand` of `bystander`, for a bystander who is near.
    Stand,
}

/// The entities of one frame, by kind: the form each shows and the step of the list that made it.
struct Seen {
    /// The people, by entity.
    people: HashMap<Entity, (FormId, Option<Maker>)>,
    /// The things, by entity.
    things: HashMap<Entity, (FormId, Option<Maker>)>,
}

/// The entities of people and of things now, and the step of the list that made each, as far as the
/// world says. What is learned is kept in `known`, also for an entity that lingers after its game went.
fn snapshot(hands: &mut Hands, known: &mut HashMap<Entity, Maker>) -> Seen {
    let world = hands.app.world_mut();
    let mut people = HashMap::new();
    let mut query = world.query::<(Entity, &Person)>();
    for (entity, Person(id)) in query.iter(world) {
        people.insert(entity, (*id, None));
    }
    let mut things = HashMap::new();
    let mut query = world.query::<(Entity, &PlacedReference)>();
    for (entity, placed) in query.iter(world) {
        things.insert(entity, (placed.id, None));
    }
    let persons = world.resource::<RowHistory<PersonMirror>>();
    let bystanders = world.resource::<Bystanders>();
    let index = world.resource::<MirrorIndices>();
    // Two entities that show one person are neither of them whom the list names.
    let mut counts: HashMap<FormId, usize> = HashMap::new();
    for (id, _) in people.values() {
        *counts.entry(*id).or_default() += 1;
    }
    for (id, maker) in people.values_mut() {
        *maker = if counts[id] > 1 {
            None
        } else if persons.current(*id).is_some() {
            // The mirror of the people shows everybody who has a row.
            Some(Maker::Apply)
        } else if bystanders.row(*id).is_some() {
            // A bystander who is near has an entity from `stand`.
            Some(Maker::Stand)
        } else {
            None
        };
    }
    for (entity, (id, maker)) in &mut things {
        // The index has the entity of a reference of the game that runs. One that lingers of an older
        // game is known from an earlier frame.
        *maker = (index.entity(*id) == Some(*entity)).then_some(Maker::Apply);
    }
    for map in [&people, &things] {
        for (entity, (_, maker)) in map {
            if let Some(maker) = maker {
                known.insert(*entity, *maker);
            }
        }
    }
    Seen { people, things }
}

/// Counts what came and went between two frames, by kind and by the step of the list that made the
/// entity. What moved by no step in the list goes into `free`, with the words of what moved.
fn tally(
    before: &Seen,
    after: &Seen,
    known: &HashMap<Entity, Maker>,
    counts: &mut HashMap<(Kind, Maker), usize>,
    free: &mut Vec<String>,
) {
    for (kind, one, other) in [
        (Kind::People, &before.people, &after.people),
        (Kind::Things, &before.things, &after.things),
    ] {
        let what = match kind {
            Kind::People => "a person",
            Kind::Things => "a thing",
        };
        for (entity, (id, maker)) in other {
            if one.contains_key(entity) {
                continue;
            }
            match maker {
                Some(maker) => *counts.entry((kind, *maker)).or_default() += 1,
                None => free.push(format!(
                    "{what} came, showing {id:?}, by no step in the list"
                )),
            }
        }
        for (entity, (id, maker)) in one {
            if other.contains_key(entity) {
                continue;
            }
            match (*maker).or(known.get(entity).copied()) {
                Some(maker) => *counts.entry((kind, maker)).or_default() += 1,
                None => free.push(format!(
                    "{what} went, showing {id:?}, by no step in the list"
                )),
            }
        }
    }
}

/// Nothing comes or goes in the frames of a load by a step that is not in the hand-written list: every
/// person and every thing that appears or disappears is made or taken away by `stand` of `bystander` or
/// by `apply` of `nvengine-mirror`. The frames of a quick load are watched one by one, because that is
/// when a game ends and another one begins.
#[test]
fn nothing_comes_or_goes_by_a_step_that_is_not_in_the_list() {
    let home = TempDir::new("walk-comings");
    let (mut hands, _village) = begin(&home);
    walk::begins(&mut hands, "new-game");
    // Near somebody, so that `stand` has bystanders to make and to take away.
    hands.walks_to(TESSA.feet + Vec3::new(0.3, 0.0, 1.8));
    uses_key(&mut hands, KeyCode::F5);
    let mut known = HashMap::new();
    let mut counts = HashMap::new();
    let mut free = Vec::new();
    let mut before = snapshot(&mut hands, &mut known);
    hands.presses(KeyCode::F9);
    let mut after = snapshot(&mut hands, &mut known);
    tally(&before, &after, &known, &mut counts, &mut free);
    let is_loading = |app: &App| app.world().resource::<LoadingScreen>().is_there();
    let (mut saw_loading, mut quiet) = (false, 0);
    for _ in 0..400 {
        before = after;
        hands.waits(1);
        after = snapshot(&mut hands, &mut known);
        tally(&before, &after, &known, &mut counts, &mut free);
        if is_loading(&hands.app) {
            saw_loading = true;
            quiet = 0;
        } else if saw_loading {
            quiet += 1;
            if quiet >= 30 {
                break;
            }
        }
    }
    assert!(saw_loading, "the quick load never came");
    assert!(free.is_empty(), "by no step in the list: {free:#?}");
    let moved = |kind: Kind| {
        counts
            .iter()
            .filter(|((one, _), _)| *one == kind)
            .map(|(_, how_many)| how_many)
            .sum::<usize>()
    };
    assert!(
        moved(Kind::People) > 0,
        "no person came or went in the frames that were watched"
    );
    assert!(
        moved(Kind::Things) > 0,
        "no thing came or went in the frames that were watched"
    );
    let by = |maker: Maker| {
        counts
            .iter()
            .filter(|((_, one), _)| *one == maker)
            .map(|(_, how_many)| how_many)
            .sum::<usize>()
    };
    assert!(
        by(Maker::Apply) > 0,
        "the mirrors made and took away nothing"
    );
    assert!(by(Maker::Stand) > 0, "`stand` made and took away nobody");
}

#[test]
fn the_world_rests_in_a_conversation_and_in_the_pause() {
    let home = TempDir::new("walk-rests");
    let (mut hands, _village) = begin(&home);
    walk::begins(&mut hands, "new-game");
    hands.walks_to(TESSA.feet + Vec3::new(0.3, 0.0, 1.8));

    let stands = |hands: &mut Hands| {
        // What was on its way is there.
        hands.waits(5);
        let now = hour(hands);
        hands.waits(60);
        assert!((hour(hands) - now).abs() < f32::EPSILON);
    };
    walk::speaks_to(&mut hands, TESSA);
    stands(&mut hands);
    let talk = conversation::id().to_string();
    assert!(Hands::is_in(&hands.app, &talk));
    hands.waits(30);
    hands.presses(KeyCode::Escape);
    hands.waits_until("the conversation is over", |app| Hands::is_in(app, ""));

    let now = hour(&hands);
    hands.waits(60);
    assert!(hour(&hands) > now);

    hands.presses(KeyCode::Escape);
    let menu = pause::id().to_string();
    hands.waits_until("the pause is there", |app| Hands::is_in(app, &menu));
    stands(&mut hands);
    let here = hands.app.world().resource::<Playing>().here.clone();
    let clock = clock_in(hands.game().unwrap().world().stores());
    let date = clock.date();
    let When {
        year, month, day, ..
    } = here.when.unwrap();
    assert_eq!((year, month, day), (date.year, date.month + 1, date.day));
    let When {
        hour: h, minute, ..
    } = here.when.unwrap();
    let minutes = f32::from(h) * 60.0 + f32::from(minute);
    let since = hour(&hands) * 60.0 - minutes;
    assert!((-0.01..1.01).contains(&since), "{since}");
    assert!(matches!(here.moon, Some(Moon { lit: 0..=100, .. })));
    // The world has no name, and nothing says these yet, so the menu has them not either.
    assert_eq!((here.place, here.weather, here.quest), (None, None, None));
    assert_eq!(here.level, None);
    let [now, whole] = here.health.unwrap();
    assert!(0 < now && now <= whole, "{now} of {whole}");
    hands.presses(KeyCode::Escape);
    hands.waits_until("the pause is over", |app| Hands::is_in(app, ""));
    let now = hour(&hands);
    hands.waits(60);
    assert!(hour(&hands) > now);
}

#[test]
fn the_pointer_is_held_while_somebody_plays_and_free_in_a_menu() {
    let home = TempDir::new("walk-pointer");
    let (mut hands, _village) = begin(&home);
    let window = hands
        .app
        .world_mut()
        .spawn((Window::default(), PrimaryWindow))
        .id();
    let is_held = |hands: &mut Hands, has_focus: bool| {
        let mut entity = hands.app.world_mut().entity_mut(window);
        entity.get_mut::<Window>().unwrap().focused = has_focus;
        hands.waits(1);
        let pointer = hands.app.world().get::<CursorOptions>(window).unwrap();
        assert_ne!(pointer.visible, pointer.grab_mode == CursorGrabMode::Locked);
        !pointer.visible
    };
    assert!(!is_held(&mut hands, true));
    walk::begins(&mut hands, "new-game");
    assert!(is_held(&mut hands, true));
    assert!(!is_held(&mut hands, false));
    assert!(is_held(&mut hands, true));
    hands.presses(KeyCode::Escape);
    assert!(!is_held(&mut hands, true));
}

#[test]
fn what_he_took_is_in_the_wrist_computer_and_he_drops_it_there() {
    let home = TempDir::new("walk-wrist");
    let (mut hands, _village) = begin(&home);
    walk::begins(&mut hands, "new-game");
    walk::goes_into_the_house(&mut hands);
    walk::takes(&mut hands, CLAPPER);
    hands.presses(KeyCode::Tab);
    let items = wrist::Section::Items.id().to_string();
    hands.waits_until("it is open", |app| Hands::is_in(app, &items));
    let has_it = |app: &App| {
        let things = &app.world().resource::<Wrist>().known.things;
        things.iter().any(|thing| thing.name == CLAPPER.name)
    };
    hands.waits_until("his things are in it", has_it);
    let name = hands.app.world().resource::<Wrist>().known.name.clone();
    assert!(name.is_some_and(|name| !name.is_empty()));
    let menus = |hands: &Hands| {
        let menus = &hands.app.world().resource::<Menus>().0;
        let page = menus.page().map(ToString::to_string);
        let is_at_a_thing = menus.focus().and_then(wrist::thing_of).is_some();
        (page.unwrap_or_default(), is_at_a_thing)
    };
    for _ in 0..5 {
        if menus(&hands).0 != "page misc" {
            hands.presses(KeyCode::PageDown);
        }
    }
    for _ in 0..12 {
        if !menus(&hands).1 {
            hands.presses(KeyCode::ArrowDown);
        }
    }
    assert_eq!(menus(&hands), ("page misc".to_owned(), true));
    hands.presses(KeyCode::KeyQ);
    hands.waits_until("it is dropped", |app| !has_it(app));
    assert_eq!(carries(&hands, CLAPPER.local()), 0);
    hands.presses(KeyCode::Tab);
    assert!(Hands::is_in(&hands.app, ""));
    // It keeps nothing while it is closed.
    assert_eq!(hands.app.world().resource::<Wrist>().known.things, []);
}

#[test]
fn who_steps_away_has_nothing_in_front_and_a_thing_is_taken_once() {
    let home = TempDir::new("walk-takes");
    let (mut hands, _village) = begin(&home);
    walk::begins(&mut hands, "new-game");
    // Without the quest too: whoever finds the clapper first can bring it later.
    walk::goes_into_the_house(&mut hands);
    walk::looks_at_item(&mut hands, CLAPPER);
    walk::takes(&mut hands, CLAPPER);
    hands.presses(KeyCode::KeyE);
    hands.waits(10);
    assert_eq!(carries(&hands, CLAPPER.local()), 1);
    assert_eq!(stage(&hands), None);
    assert!(is_told(&hands.app, CLAPPER.name));
}
