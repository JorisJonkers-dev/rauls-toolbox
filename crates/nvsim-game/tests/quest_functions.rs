// SPDX-License-Identifier: GPL-3.0-only

//! A made-up quest that its scripts play from the start to the reward, with the functions of the game. It needs the
//! scripts, the quests, the things and the world at once, so no lower level can show it.
//!
//! The bytes of the script come from `nvsim-testkit`, and not from a compiler, because there is none yet. No page gives
//! the numbers of the functions, so the ones here are made up and are given in this file alone.

mod place;

use nvbase_digest::Sha256;
use nvdata_script::{Catalogue, SYNTHETIC_OPCODES_FROM};
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{CommandEnvelope, CommandSource, Grants, PeerId, Precision};
use nvsim_game::{Command, Event, Setup, Simulation};
use nvsim_quests::commands::{player, set_stage};
use nvsim_quests::stores::progress::QUESTS;
use nvsim_quests::{Mark, Progress, QuestCommand, Seat};
use nvsim_save::SaveFile;
use nvsim_script::capabilities::WITH_A_TRAIT;
use nvsim_script::stores::globals::GLOBALS;
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_script::{FunctionTable, ScriptEvent};
use nvsim_testkit::script::{
    Arg, Line, On, Part, Script, a_global, count, global, num, op, scripted, set_global,
};
use nvsim_testkit::{Plugins, id, object, placed, schema};
use nvsim_world::WorldCommand;
use nvsim_world::commands::move_;

use place::{Played, quest, stage};

/// The functions that the script calls. The place in this list is the made-up number, counted from [`FIRST`].
const CALLED: [&str; 12] = [
    "GetStage",
    "SetStage",
    "StartQuest",
    "StopQuest",
    "GetObjectiveDisplayed",
    "GetObjectiveCompleted",
    "SetObjectiveDisplayed",
    "SetObjectiveCompleted",
    "GetItemCount",
    "AddItem",
    "RemoveItem",
    "GetDistance",
];
const SHOW_MESSAGE: u32 = FIRST + 12;
const FIRST: u32 = SYNTHETIC_OPCODES_FROM + 0x50;

/// The rows of the game with their bodies, and with numbers that are made up.
fn functions() -> FunctionTable {
    let mut groups = Catalogue::builtin().unwrap().groups().to_vec();
    for row in groups.iter_mut().flat_map(|group| &mut group.functions) {
        let place = CALLED.iter().position(|name| *name == row.name);
        row.opcode = match place {
            Some(place) => Some(FIRST + u32::try_from(place).unwrap()),
            None if row.name == "ShowMessage" => Some(SHOW_MESSAGE),
            None => None,
        };
    }
    let mut table = FunctionTable::new(Catalogue::from_groups(groups), &WITH_A_TRAIT);
    nvsim_script::functions::register(&mut table);
    nvsim_items::functions::register(&mut table);
    nvsim_quests::functions::register(&mut table);
    assert!(CALLED.iter().all(|name| table.is_built(name)));
    assert!(table.is_built("ShowMessage"));
    table
}

fn number(name: &str) -> u16 {
    let place = CALLED.iter().position(|one| *one == name).unwrap();
    u16::try_from(FIRST).unwrap() + u16::try_from(place).unwrap()
}

/// The player as a script names him. No plugin here has him.
const PLAYER: On = On::Form(0x14);
const QUEST: u32 = 0x40;
const COIN: u32 = 0x41;
const SWORD: u32 = 0x42;
const THANKS: u32 = 0x43;
/// The well at which the quest is, with the script, and two people with 5 and 2 coins.
const WELL: u32 = 0x50;
const ANN: u32 = 0x51;
const BOB: u32 = 0x52;
/// The objects of the three.
const STONE: u32 = 7;
const RICH: u32 = 8;
const POOR: u32 = 9;

fn call(on: On, name: &str, args: &[Arg]) -> Line {
    Line::Call(on, number(name), args.to_vec())
}

/// Whether a function gives this number.
fn gives(on: On, name: &str, args: &[Arg], is: &'static str) -> Vec<Part> {
    vec![
        Part::Call(on, number(name), args.to_vec()),
        num(is),
        op("=="),
    ]
}

fn and(mut one: Vec<Part>, other: Vec<Part>) -> Vec<Part> {
    one.extend(other);
    one.push(op("&&"));
    one
}

/// The quest: somebody has to come to the well with 3 coins. They go into the well, and everyone gets a sword.
fn well() -> Script {
    let quest = || Arg::Ref(On::Form(QUEST));
    let coin = || Arg::Ref(On::Form(COIN));
    let is_at = |stage| gives(On::Own, "GetStage", &[quest()], stage);
    let objective = |on| [quest(), Arg::Int(1), Arg::Int(on)];
    let came = vec![
        Part::Call(On::Own, number("GetDistance"), vec![Arg::Ref(PLAYER)]),
        num("100"),
        op("<"),
    ];
    let can_pay = vec![
        Part::Call(PLAYER, number("GetItemCount"), vec![coin()]),
        num("3"),
        op(">="),
    ];
    let shown = gives(On::Own, "GetObjectiveDisplayed", &objective(1)[..2], "1");
    let done = gives(On::Own, "GetObjectiveCompleted", &objective(1)[..2], "1");
    let block = [
        count("n"),
        Line::If(is_at("0")),
        call(On::Own, "StartQuest", &[quest()]),
        call(On::Own, "SetStage", &[quest(), Arg::Int(10)]),
        call(On::Own, "SetObjectiveDisplayed", &objective(1)),
        Line::ElseIf(and(and(is_at("10"), shown), and(came, can_pay))),
        call(PLAYER, "RemoveItem", &[coin(), Arg::Int(3), Arg::Int(1)]),
        call(On::Own, "SetObjectiveCompleted", &objective(1)),
        call(On::Own, "SetStage", &[quest(), Arg::Int(20)]),
        Line::ElseIf(and(is_at("20"), done)),
        call(PLAYER, "AddItem", &[Arg::Ref(On::Form(SWORD)), Arg::Int(1)]),
        Line::Call(
            On::Own,
            u16::try_from(SHOW_MESSAGE).unwrap(),
            vec![Arg::Ref(On::Form(THANKS)), Arg::Float(1.5)],
        ),
        call(On::Own, "SetStage", &[quest(), Arg::Int(30)]),
        call(On::Own, "StopQuest", &[quest()]),
        Line::EndIf,
    ];
    Script::new().int("n").block(GAME_MODE, block)
}

fn plugins() -> Plugins {
    let bare = |kind: [u8; 4], local| RecordSpec::new(&kind, local);
    let coins = |local, count: i32| {
        let entry = [COIN.to_le_bytes(), count.to_le_bytes()].concat();
        bare(*b"CONT", local).sub(b"CNTO", &entry)
    };
    let stage = |quest: RecordSpec, number: i16| quest.sub(b"INDX", &number.to_le_bytes());
    let quest = bare(*b"QUST", QUEST).sub(b"DATA", &[0, 0]);
    let quest = stage(stage(stage(quest, 10), 20), 30);
    let records = [
        well().record(0x20),
        scripted(STONE, 0x20),
        coins(RICH, 5),
        coins(POOR, 2),
        quest.sub(b"QOBJ", &1_i32.to_le_bytes()),
        bare(*b"CMNY", COIN),
        bare(*b"WEAP", SWORD),
        bare(*b"MESG", THANKS),
        placed(WELL, STONE, [0.0; 3]),
        // The two characters stand for people here, because only what is placed has a position in this world yet.
        placed(ANN, RICH, [900.0, 0.0, 0.0]),
        placed(BOB, POOR, [900.0, 50.0, 0.0]),
        object(6),
    ];
    Plugins::new(&[("Base.esm", &[], &records)])
}

fn start(plugins: &Plugins) -> Simulation {
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [0; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: Vec::new(),
    };
    let open = |plugin: &_| plugins.open(plugin);
    let (game, problems) = Simulation::start_with(functions(), setup, open).unwrap();
    assert_eq!(problems, []);
    game
}

/// Makes a tick, and gives the hash after it. Ann and Bob play from the first tick on, and Ann comes to the well in the
/// fifth.
fn tick(game: &mut Simulation) -> Sha256 {
    let sim = game.sim_mut();
    let next = sim.next_tick();
    let plays = |(local, peer)| {
        let character = id(0, local);
        let seat = Some(Seat::Peer(PeerId(peer)));
        Command::from(QuestCommand::from(player::Command { character, seat }))
    };
    let commands = match next.0 {
        1 => [(ANN, 1), (BOB, 2)].map(plays).to_vec(),
        5 => {
            let (reference, to) = (id(0, ANN), [30.0, 40.0, 0.0]);
            vec![Command::from(WorldCommand::from(move_::Command {
                reference,
                to,
            }))]
        }
        _ => Vec::new(),
    };
    for (seq, command) in (next.0 * 10..).zip(commands) {
        let source = CommandSource::Lab;
        let tick = next;
        sim.queue(CommandEnvelope {
            source,
            seq,
            tick,
            command,
        })
        .unwrap();
    }
    sim.run(1, |_| ());
    sim.world().hash(Precision::Exact)
}

fn progress(game: &Simulation) -> Progress {
    let quests = game.sim().world().stores().get(QUESTS);
    quests.get(id(0, QUEST)).cloned().unwrap_or_default()
}

/// How many Ann and Bob have of something.
fn have(game: &Simulation, thing: u32) -> [u32; 2] {
    let held = game.sim().world().stores();
    let held = held.get(nvsim_items::stores::held::HELD);
    [ANN, BOB].map(|who| {
        let contents = held.get(id(0, who));
        contents.map_or(0, |contents| contents.count_of(&id(0, thing)))
    })
}

/// What the scripts said themselves, with the tick.
fn told(game: &Simulation) -> Vec<(u64, ScriptEvent)> {
    let events = game.sim().world().events();
    let events = events.since(nvsim_core::EventSeq(0)).unwrap();
    let told = events.filter_map(|record| match &record.event {
        Event::Script(event) => Some((record.tick.0, event.clone())),
        _ => None,
    });
    told.collect()
}

#[test]
fn a_script_plays_a_quest_from_its_start_to_the_reward() {
    let plugins = plugins();
    let mut game = start(&plugins);
    tick(&mut game);
    let now = progress(&game);
    assert_eq!((now.stage(), now.is_running()), (Some(10), true));
    assert!(now.objectives[&1].is_shown && !now.objectives[&1].is_completed);
    for _ in 2..=4 {
        tick(&mut game);
    }
    assert_eq!(progress(&game).stage(), Some(10), "nobody came yet");
    assert_eq!(have(&game, COIN), [5, 2], "the script has only asked");

    tick(&mut game);
    assert_eq!(progress(&game).stage(), Some(20));
    assert!(progress(&game).objectives[&1].is_completed);
    // Nobody caused the script, so both pay, and Bob had only 2.
    assert_eq!((have(&game, COIN), have(&game, SWORD)), ([2, 0], [0, 0]));
    for _ in 6..=12 {
        tick(&mut game);
    }
    let now = progress(&game);
    assert_eq!(
        (now.stage(), now.marks.has(Mark::Running)),
        (Some(30), false)
    );
    assert_eq!((have(&game, COIN), have(&game, SWORD)), ([2, 0], [1, 1]));
    let told = told(&game);
    let [(6, ScriptEvent::MessageShown(shown))] = &told[..] else {
        panic!("one message in the sixth tick and no script that stopped: {told:?}")
    };
    assert_eq!(shown.to, [ANN, BOB].map(|who| id(0, who)));
    assert_eq!(shown.message, id(0, THANKS));
}

#[test]
fn the_quest_goes_the_same_way_on_two_machines_and_after_a_save_at_any_time() {
    let plugins = plugins();
    let hashes =
        |game: &mut Simulation, ticks| -> Vec<_> { (0..ticks).map(|_| tick(game)).collect() };
    let expected = hashes(&mut start(&plugins), 12);
    assert_eq!(hashes(&mut start(&plugins), 12), expected);
    for saved_after in 0..12 {
        let mut game = start(&plugins);
        let before = hashes(&mut game, saved_after);
        assert_eq!(before, expected[..saved_after]);
        let bytes = game.save().unwrap().to_bytes().unwrap();
        for is_load in [true, false] {
            let save = SaveFile::read(&bytes).unwrap();
            let mut game = start(&plugins);
            if is_load {
                game.load(save).unwrap();
            } else {
                game.join(save).unwrap();
            }
            let after = hashes(&mut game, 12 - saved_after);
            assert_eq!(
                after,
                expected[saved_after..],
                "saved after tick {saved_after}"
            );
        }
    }
}

/// A quest whose stage sets itself again with its own script, and one with a stage that leads to two others. The scripts
/// count how often they run.
#[test]
fn a_stage_whose_script_sets_a_stage_goes_on_in_the_same_tick_and_ends() {
    const RUNS: u32 = 0x30;
    const CHAIN: u32 = 0x44;
    const ROUND: u32 = 0x45;
    let one_more = || {
        let sum = [global(RUNS), num("1"), op("+")];
        set_global(RUNS, sum)
    };
    let sets = |quest, number| {
        let args = [Arg::Ref(On::Form(quest)), Arg::Int(number)];
        Script::new().result([one_more(), call(On::Own, "SetStage", &args)])
    };
    let last = Script::new().result([one_more()]);
    let chain = sets(CHAIN, 20).add_to(stage(quest(CHAIN, true), 10));
    let chain = sets(CHAIN, 30).add_to(stage(chain, 20));
    let chain = last.add_to(stage(chain, 30));
    // The mark that lets a stage be reached again.
    let round = RecordSpec::new(b"QUST", ROUND).sub(b"DATA", &[1 | 8, 0]);
    let round = sets(ROUND, 10).add_to(stage(round, 10));
    let records = [a_global(RUNS, b'f', 0.0), chain, round];
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let mut game = Played::start(&plugins, functions());
    let mut set_first = |quest| {
        let quest = id(0, quest);
        let command = set_stage::Command {
            quest,
            stage: 10,
            acting: None,
        };
        game.lab(QuestCommand::from(command));
        let globals = game.game.sim().world().stores().get(GLOBALS);
        *globals.get(id(0, RUNS)).unwrap()
    };
    assert_eq!(set_first(CHAIN), 3.0);
    // Its script is refused the stage when it is 100 deep, and stops there.
    assert_eq!(set_first(ROUND), 103.0);
    let before = game.digests()["script.globals"];
    game.ticks(3);
    assert_eq!(game.digests()["script.globals"], before);
}
