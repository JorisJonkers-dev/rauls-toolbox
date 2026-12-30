// SPDX-License-Identifier: GPL-3.0-only

//! The world rests while somebody talks to the players, and while a player who is alone has the pause menu open.
//!
//! It takes the clock, the scripts, the quests and the conversations at once, so no lower level can show it.

mod place;

use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{PeerId, forms_looked_at};
use nvsim_dialogue::DialogueCommand;
use nvsim_dialogue::commands::{over, start, stop};
use nvsim_dialogue::stores::talks::TALKS;
use nvsim_dialogue::{Now, rests};
use nvsim_game::Command;
use nvsim_items::commands::add;
use nvsim_items::{ItemCommand, Thing};
use nvsim_quests::commands::{mark_objective, mark_quest, player, set_stage};
use nvsim_quests::{Mark, ObjectiveMark, QuestCommand, Seat};
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_testkit::script::{Script, a_global, global, num, op, scripted, set_global};
use nvsim_testkit::{Plugins, one_room, placed};
use nvsim_time::TimeCommand;
use nvsim_time::commands::{pause, set_hour};
use nvsim_world::WorldCommand;
use nvsim_world::commands::move_;

use nvsim_testkit::records::{
    Topic, Whom, asks, choices, first_made, healthy, holder, joins_in, line, objective, quest,
    stage, topics,
};
use place::{Played, of};

const QUEST: u32 = 0x40;
const COIN: u32 = 0x41;
const SMITH: u32 = 0x60;
/// Three characters of players. The first player comes with a body of his own instead: scripts run near such a player only.
const CHARACTERS: [u32; 3] = [0x62, 0x63, 0x64];
/// Who that is, with one coin.
const PERSON: u32 = 9;
/// Turns once in every tick, with a script.
const MILL: u32 = 0x65;
/// The references from here on are the coins of [`with_coins`].
const FIRST_COIN: u32 = 0x1000;
const TURNS: u32 = 0x30;
/// Where all of them are.
const ROOM: u32 = 0x80;
const GREETING: u32 = 0x100;
const WORK: u32 = 0x200;

/// The numbers of the functions that conditions ask here, from the same list as those of the game.
const HOUR: u32 = 18;
const ITEM_COUNT: u32 = 47;
const RUNS: u32 = 56;
const STAGE: u32 = 58;
const STAGE_DONE: u32 = 59;
const OBJECTIVE_COMPLETED: u32 = 420;
const OBJECTIVE_DISPLAYED: u32 = 421;
const QUEST_COMPLETED: u32 = 546;

fn plugins() -> Plugins {
    with_coins(0)
}

/// The room, in which so many coins lie. The greeting has one line for each thing that can be so, the last thing first.
fn with_coins(count: u32) -> Plugins {
    let speaker = |function, parameters, least| asks(Whom::Speaker, function, parameters, least);
    let conditions = [
        vec![speaker(HOUR, [0; 2], 20.0)],
        vec![speaker(QUEST_COMPLETED, [QUEST, 0], 1.0)],
        vec![speaker(OBJECTIVE_COMPLETED, [QUEST, 1], 1.0)],
        vec![speaker(OBJECTIVE_DISPLAYED, [QUEST, 1], 1.0)],
        vec![
            speaker(STAGE, [QUEST, 0], 10.0),
            speaker(STAGE_DONE, [QUEST, 10], 1.0),
        ],
        vec![asks(Whom::Player, ITEM_COUNT, [COIN, 0], 3.0)],
        vec![speaker(RUNS, [QUEST, 0], 1.0)],
        vec![],
    ];
    // A line is said only while its quest runs, so these belong to another one.
    let greets = (GREETING + 1..).zip(conditions);
    let greets = greets.map(|(local, all)| choices(line(local, QUEST + 8, 0, &all), &[WORK]));
    let topics = topics([
        Topic::new(GREETING, "GREETING", greets),
        Topic::new(WORK, "madeUpWork", [line(WORK + 1, QUEST + 8, 0, &[])]),
    ]);
    let one_more = [global(TURNS), num("1"), op("+")];
    let turns = Script::new().block(GAME_MODE, [set_global(TURNS, one_more)]);
    let made_up = objective(stage(quest(QUEST, false), 10), 1);
    let records = [
        made_up,
        quest(QUEST + 8, true),
        RecordSpec::new(b"MISC", COIN),
        a_global(TURNS, b'f', 0.0),
        turns.record(0x20),
        scripted(7, 0x20),
        holder(*b"CONT", 8, COIN, 1),
        healthy(holder(*b"NPC_", PERSON, COIN, 1), 100),
    ];
    let mut held = vec![placed(MILL, 7, [0.0; 3]), placed(SMITH, 8, [1.0; 3])];
    held.extend(CHARACTERS.map(|local| placed(local, 8, [2.0; 3])));
    held.extend((0..count).map(|at| placed(FIRST_COIN + at, COIN, [3.0; 3])));
    Plugins::from_files(&[("Base.esm", one_room(records, ROOM, held).group(topics))])
}

/// The game after a tick in which these players came, the first of them in this seat.
fn game(first: Seat, players: u16) -> Played {
    game_of(&plugins(), first, players)
}

fn game_of(plugins: &Plugins, first: Seat, players: u16) -> Played {
    let mut game = Played::start(plugins, nvsim_script::built_in());
    let seats = [first]
        .into_iter()
        .chain((1..).map(|peer| Seat::Peer(PeerId(peer))));
    game.lab(joins_in(ROOM, 0, PERSON, [0.0; 3]));
    let characters = [hero()].into_iter().chain(CHARACTERS.map(of));
    for (character, seat) in characters.zip(seats).take(players.into()) {
        plays(&mut game, character, Some(seat));
    }
    game
}

/// The body of the first player.
fn hero() -> FormId {
    first_made()
}

fn plays(game: &mut Played, character: FormId, seat: Option<Seat>) {
    game.lab(QuestCommand::from(player::Command { character, seat }));
}

fn begins() -> DialogueCommand {
    let (speaker, player, topic) = (of(SMITH), Some(hero()), None);
    let command = start::Command {
        speaker,
        player,
        topic,
    };
    command.into()
}

fn ends() -> DialogueCommand {
    let (speaker, player) = (of(SMITH), Some(hero()));
    stop::Command { speaker, player }.into()
}

/// The line that is being said.
fn said(game: &Played) -> Option<u32> {
    let stores = game.stores();
    let talk = stores.get(TALKS).get(of(SMITH))?;
    let Now::Saying { line, .. } = talk.now else {
        return None;
    };
    Some(line.local().get())
}

/// Makes 100 ticks in which nothing at all changes, and then one in which the world goes on.
fn rests_and_goes_on(game: &mut Played, goes_on: impl FnOnce(&mut Played)) {
    let still = game.digests();
    for _ in 0..100 {
        assert_eq!(game.tick(), Vec::<String>::new());
        assert_eq!(game.digests(), still, "at {:?}", game.now());
    }
    goes_on(game);
    game.ticks(1);
    let now = game.digests();
    let changed = still
        .iter()
        .filter(|(store, digest)| now[*store] != **digest);
    let changed: Vec<_> = changed.map(|(store, _)| *store).collect();
    for store in ["script.globals", "time.clock"] {
        assert!(changed.contains(&store), "{store} is not in {changed:?}");
    }
}

#[test]
fn nothing_happens_while_somebody_talks_whether_one_plays_or_four() {
    for (first, players) in [(Seat::Here, 1), (Seat::Peer(PeerId(0)), 4)] {
        let mut game = game(first, players);
        let before = game.digests();
        game.lab(begins());
        let after = game.digests();
        // It counts in the tick in which the conversation begins.
        for store in ["script.globals", "time.clock"] {
            assert_eq!(after[store], before[store], "{store}");
        }
        rests_and_goes_on(&mut game, |game| {
            // What is said and what is answered goes on meanwhile.
            let (speaker, player, turn) = (of(SMITH), Some(hero()), 1);
            let turn = game
                .game
                .sim()
                .world()
                .stores()
                .get(TALKS)
                .get(speaker)
                .map_or(turn, |talk| talk.turn);
            let heard = over::Command {
                speaker,
                player,
                turn,
            };
            game.lab(DialogueCommand::from(heard));
            assert_eq!(said(game), None, "he waits for an answer");
            game.lab(ends());
            assert!(!rests(game.stores().get(TALKS)));
        });
    }
}

#[test]
fn a_pause_stops_the_world_of_a_player_who_is_alone_and_of_nobody_else() {
    let pause = |on| TimeCommand::from(pause::Command { on });
    let mut game = game(Seat::Here, 1);
    game.lab(pause(true));
    rests_and_goes_on(&mut game, |game| {
        // The menu is still open when somebody joins, and it stops nobody.
        plays(game, of(CHARACTERS[0]), Some(Seat::Peer(PeerId(1))));
    });
    plays(&mut game, of(CHARACTERS[0]), None);
    rests_and_goes_on(&mut game, |game| {
        // A machine that takes the place of this one rests too. Whoever loads has no menu.
        let save = game.game.save().unwrap();
        let mut joined = Played::start(&plugins(), nvsim_script::built_in());
        joined.game.join(save.clone()).unwrap();
        joined.ticks(1);
        assert_eq!(joined.digests(), game.digests());
        game.game.load(save).unwrap();
    });
    game.lab(pause(true));
    rests_and_goes_on(&mut game, |game| {
        game.send(nvsim_core::CommandSource::Lab, pause(false));
    });
}

/// A save is made between two pictures, and to compare everything that is placed with the plugins takes a tenth of a second in a
/// large game.
#[test]
fn a_save_looks_only_at_what_play_has_changed() {
    let [few, many] = [10, 8_000].map(|coins| {
        let mut game = game_of(&with_coins(coins), Seat::Here, 1);
        let (reference, to) = (of(FIRST_COIN), [4.0; 3]);
        game.lab(WorldCommand::from(move_::Command { reference, to }));
        game.ticks(1);
        let before = forms_looked_at();
        game.game.save().unwrap();
        forms_looked_at() - before
    });
    assert_eq!(many, few);
    assert!(many < 100, "{many}");
}

/// How many forms the tick looks at that looks at most of them, among this many.
fn most_in_a_tick(game: &mut Played, ticks: u32) -> u64 {
    let one = |_| {
        let before = forms_looked_at();
        game.ticks(1);
        forms_looked_at() - before
    };
    (0..ticks).map(one).max().unwrap()
}

/// To find out who is where among everything takes more than half a second in a large game, so no tick may do it.
#[test]
fn no_tick_looks_at_everything_that_is_placed_after_a_start_a_load_or_a_long_rest() {
    const COINS: u32 = 8_000;
    /// What a tick looks at with a few things in the room is about a third of it.
    const LIMIT: u64 = 1_000;
    let plugins = with_coins(COINS);
    let start = || game_of(&plugins, Seat::Here, 1);
    let pause = |on| Command::from(TimeCommand::from(pause::Command { on }));
    let rests = [
        (pause(true), pause(false)),
        (begins().into(), ends().into()),
    ];
    for (begins, ends) in rests {
        // The first tick is among these, and the one after a load.
        let before = forms_looked_at();
        let game = start();
        let started = forms_looked_at() - before;
        assert!(started > u64::from(COINS), "it is done here: {started}");
        for mut game in [game.loaded(start()), game] {
            let first = most_in_a_tick(&mut game, 3);
            assert!(first < LIMIT, "{first}");

            // Somebody always moves, and the stores do not remember that for the whole rest.
            let (reference, to) = (of(FIRST_COIN), [4.0; 3]);
            game.lab(WorldCommand::from(move_::Command { reference, to }));
            game.lab(begins.clone());
            let meanwhile = most_in_a_tick(&mut game, 90);
            game.send(nvsim_core::CommandSource::Lab, ends.clone());
            let after = most_in_a_tick(&mut game, 3);
            assert!(
                meanwhile.max(after) < LIMIT,
                "{begins:?}: {meanwhile}, {after}"
            );
        }
    }
}

#[test]
fn a_condition_gets_its_answer_from_the_quests_the_things_and_the_clock() {
    let mut game = game(Seat::Here, 1);
    let last = GREETING + 8;
    let quest = of(QUEST);
    let marked = |mark| {
        QuestCommand::from(mark_quest::Command {
            quest,
            mark,
            on: true,
        })
    };
    let objective = |mark| {
        QuestCommand::from(mark_objective::Command {
            quest,
            objective: 1,
            mark,
            on: true,
        })
    };
    let gives = add::Command {
        holder: hero(),
        thing: Thing::plain(of(COIN)),
        count: 2,
    };
    let steps: [Option<Command>; 8] = [
        None,
        Some(marked(Mark::Running).into()),
        // The character had one of its own.
        Some(ItemCommand::from(gives).into()),
        Some(
            QuestCommand::from(set_stage::Command {
                quest,
                stage: 10,
                acting: None,
            })
            .into(),
        ),
        Some(objective(ObjectiveMark::Shown).into()),
        Some(objective(ObjectiveMark::Completed).into()),
        Some(marked(Mark::Completed).into()),
        Some(TimeCommand::from(set_hour::Command { hour: 20.0 }).into()),
    ];
    for (expected, step) in (GREETING + 1..=last).rev().zip(steps) {
        if let Some(command) = step {
            game.lab(command);
        }
        game.lab(begins());
        assert_eq!(said(&game), Some(expected));
        game.lab(ends());
        // His line is over when he is stopped, and that needs a tick.
        game.ticks(1);
    }
}
