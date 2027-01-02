// SPDX-License-Identifier: GPL-3.0-only

//! The script of a quest runs while its quest runs, once in its delay, whether anybody is near or not, and not while
//! the world rests: claims C16 and C17 of `specs/script/language-script-types-and-blocks.md`. When the first run falls,
//! how a delay goes on after a stop or a rest, and how a fraction of a tick is counted are `[hypothesis]`:
//! `observation:quest-script-delay`.

use nvbase_digest::Sha256;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{Answer, CommandEnvelope, CommandSource, Grants, Precision, forms_looked_at};
use nvsim_game::{Command, Setup, Simulation};
use nvsim_quests::commands::mark_quest;
use nvsim_quests::{Mark, QuestCommand};
use nvsim_save::SaveFile;
use nvsim_script::stores::globals::GLOBALS;
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_testkit::script::{
    Arg, Line, On, Script, a_global, count, global, num, op, set_global, var,
};
use nvsim_testkit::{Plugins, id, object, one_room, placed, schema};
use nvsim_time::TimeCommand;
use nvsim_time::commands::pause;
use nvsim_world::stores::disabled::DISABLED;

const SCRIPT: u32 = 0x20;
const OTHER_SCRIPT: u32 = 0x21;
/// Two quests that name a script. [`QUEST`] has the smaller id.
const QUEST: u32 = 0x10;
const OTHER: u32 = 0x11;
/// A global that counts the runs of a script, and one that shows the order of two scripts.
const RUNS: u32 = 0x30;
const ORDER: u32 = 0x31;
/// A global that counts the runs of the script of the second quest.
const OTHER_RUNS: u32 = 0x32;
/// The base of the reference that a script switches, and the reference itself.
const LAMP: u32 = 7;
const FAR: u32 = 0x12;
/// Where the reference stands. No player comes near it in these tests.
const ROOM: u32 = 0x40;

fn start(plugins: &Plugins) -> Simulation {
    start_with(plugins, nvsim_script::built_in())
}

/// Starts these plugins with this table of functions.
fn start_with(plugins: &Plugins, functions: nvsim_script::FunctionTable) -> Simulation {
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: Vec::new(),
    };
    let open = |plugin: &_| plugins.open(plugin);
    let (game, problems) = Simulation::start_with(functions, setup, open).unwrap();
    assert_eq!(problems, []);
    game
}

/// Starts these plugins with the bodies of the quests beside those of the scripts, as the game has them.
fn start_with_quests(plugins: &Plugins) -> Simulation {
    let mut table = nvsim_script::built_in();
    nvsim_quests::functions::register(&mut table);
    start_with(plugins, table)
}

/// Sends a command for the next tick.
fn send(game: &mut Simulation, command: impl Into<Command>) {
    send_all(game, [command.into()]);
}

/// Sends these commands for the next tick, with numbers that no command before them had.
fn send_all(game: &mut Simulation, commands: impl IntoIterator<Item = Command>) {
    let sim = game.sim_mut();
    let tick = sim.next_tick();
    for (seq, command) in (tick.0 * 10..).zip(commands) {
        sim.queue(CommandEnvelope {
            source: CommandSource::Lab,
            seq,
            tick,
            command,
        })
        .unwrap();
    }
}

/// Makes these ticks. Nothing is refused.
fn ticks(game: &mut Simulation, count: u32) {
    for _ in 0..count {
        let mut refused = Vec::new();
        game.sim_mut().run(1, |step| {
            for said in &step.report.answers {
                if let Answer::Refused(refusal) = &said.answer {
                    refused.push(refusal.to_string());
                }
            }
        });
        assert_eq!(refused, Vec::<String>::new());
    }
}

/// Sends a command for the next tick and makes that tick.
fn lab(game: &mut Simulation, command: impl Into<Command>) {
    send(game, command);
    ticks(game, 1);
}

/// Makes one tick and gives the hash after it.
fn tick(game: &mut Simulation) -> Sha256 {
    let sim = game.sim_mut();
    sim.run(1, |_| ());
    sim.world().hash(Precision::Exact)
}

/// The command that lets a quest begin or stop running.
fn runs_on(quest: u32, on: bool) -> QuestCommand {
    mark_quest::Command {
        quest: id(0, quest),
        mark: Mark::Running,
        on,
    }
    .into()
}

/// A quest that names a script, with these flags and this delay in seconds in its record.
fn quest(local: u32, script: u32, flags: u8, delay: f32) -> RecordSpec {
    let data: Vec<u8> = [flags, 0, 0, 0]
        .into_iter()
        .chain(delay.to_le_bytes())
        .collect();
    RecordSpec::new(b"QUST", local)
        .sub(b"SCRI", &script.to_le_bytes())
        .sub(b"DATA", &data)
}

/// A script that counts its runs in this global.
fn counts_in(local: u32) -> Script {
    Script::new().block(
        GAME_MODE,
        [set_global(local, [global(local), num("1"), op("+")])],
    )
}

/// A script that counts its runs in the global `RUNS`.
fn counts() -> Script {
    counts_in(RUNS)
}

/// The plugins of a game with one quest that names the counting script, with this delay in its record.
fn plugins(delay: f32) -> Plugins {
    let records = [
        counts().record(SCRIPT),
        quest(QUEST, SCRIPT, 0, delay),
        a_global(RUNS, b'f', 0.0),
    ];
    Plugins::from_files(&[("Base.esm", one_room(records, ROOM, Vec::new()))])
}

/// What a global says.
fn number(game: &Simulation, local: u32) -> f32 {
    *game
        .sim()
        .world()
        .stores()
        .get(GLOBALS)
        .get(id(0, local))
        .unwrap()
}

#[test]
fn a_quest_runs_its_script_once_in_its_delay_and_not_while_it_stops_or_the_world_rests() {
    let mut game = start(&plugins(1.0));
    // No player is anywhere near: nobody comes at all, and the quest begins running in the first tick.
    lab(&mut game, runs_on(QUEST, true));
    assert_eq!(number(&game, RUNS), 0.0);
    // A second has 60 ticks, and the first run falls one delay after the quest began: a `[hypothesis]`.
    ticks(&mut game, 59);
    assert_eq!(number(&game, RUNS), 0.0);
    ticks(&mut game, 1);
    assert_eq!(number(&game, RUNS), 1.0);
    // Ten runs in ten seconds.
    ticks(&mut game, 539);
    assert_eq!(number(&game, RUNS), 9.0);
    ticks(&mut game, 1);
    assert_eq!(number(&game, RUNS), 10.0);
    // Stopped, it runs no more, and begun again the delay begins anew: a `[hypothesis]`.
    lab(&mut game, runs_on(QUEST, false));
    ticks(&mut game, 120);
    assert_eq!(number(&game, RUNS), 10.0);
    lab(&mut game, runs_on(QUEST, true));
    ticks(&mut game, 59);
    assert_eq!(number(&game, RUNS), 10.0);
    ticks(&mut game, 1);
    assert_eq!(number(&game, RUNS), 11.0);
    // The world rests while a player who is alone has the pause menu open; here nobody plays at all. The run that
    // falls due in the rest does not happen.
    lab(&mut game, TimeCommand::from(pause::Command { on: true }));
    ticks(&mut game, 120);
    assert_eq!(number(&game, RUNS), 11.0);
    // Awake again, what was due falls once, and the delay counts from now: a `[hypothesis]`.
    lab(&mut game, TimeCommand::from(pause::Command { on: false }));
    assert_eq!(number(&game, RUNS), 12.0);
    ticks(&mut game, 59);
    assert_eq!(number(&game, RUNS), 12.0);
    ticks(&mut game, 1);
    assert_eq!(number(&game, RUNS), 13.0);
}

#[test]
fn a_delay_of_zero_means_the_default_of_five_seconds() {
    let mut game = start(&plugins(0.0));
    lab(&mut game, runs_on(QUEST, true));
    // The default is 5 seconds, which is 300 ticks: claim C17.
    ticks(&mut game, 299);
    assert_eq!(number(&game, RUNS), 0.0);
    ticks(&mut game, 1);
    assert_eq!(number(&game, RUNS), 1.0);
    ticks(&mut game, 299);
    assert_eq!(number(&game, RUNS), 1.0);
    ticks(&mut game, 1);
    assert_eq!(number(&game, RUNS), 2.0);
}

#[test]
fn a_game_that_is_saved_mid_delay_goes_on_like_one_that_never_was() {
    saved_at_any_time(&plugins(1.0), &[0, 1, 30, 61, 200, 600]);
}

/// Compares a game that is saved and loaded at each of these ticks with one that goes on without.
fn saved_at_any_time(plugins: &Plugins, saves: &[usize]) {
    let mut never = start(plugins);
    send(&mut never, runs_on(QUEST, true));
    let expected: Vec<_> = (0..700).map(|_| tick(&mut never)).collect();
    for &saved_at in saves {
        let mut game = start(plugins);
        send(&mut game, runs_on(QUEST, true));
        let mut hashes: Vec<_> = (0..saved_at).map(|_| tick(&mut game)).collect();
        let bytes = game.save().unwrap().to_bytes().unwrap();
        for is_load in [true, false] {
            let save = SaveFile::read(&bytes).unwrap();
            let mut game = start(plugins);
            if is_load {
                game.load(save).unwrap();
            } else {
                game.join(save).unwrap();
            }
            let hash = game.sim().world().hash(Precision::Exact);
            assert!(saved_at == 0 || hash == hashes[saved_at - 1], "{saved_at}");
            hashes.extend((saved_at..700).map(|_| tick(&mut game)));
            assert_eq!(hashes, expected, "saved after tick {saved_at}");
            hashes.truncate(saved_at);
        }
    }
}

#[test]
fn a_script_switches_a_reference_in_a_cell_nobody_is_near() {
    // The first run switches the reference off, the next one on again, and so on.
    let switch = Script::new().int("n").block(
        GAME_MODE,
        [
            count("n"),
            Line::If(vec![var("n"), num("1"), op("==")]),
            Line::Call(On::Form(FAR), 0x1022, vec![]),
            Line::Else,
            Line::Call(On::Form(FAR), 0x1021, vec![]),
            Line::EndIf,
        ],
    );
    let records = [
        switch.record(SCRIPT),
        quest(QUEST, SCRIPT, 0, 1.0),
        object(LAMP),
    ];
    let held = vec![placed(FAR, LAMP, [0.0; 3])];
    let plugins = Plugins::from_files(&[("Base.esm", one_room(records, ROOM, held))]);
    let mut game = start(&plugins);
    let far = id(0, FAR);
    let disabled = |game: &Simulation| game.sim().world().stores().get(DISABLED).get(far).is_some();
    // Nobody is near: no player comes at all.
    assert!(!disabled(&game));
    lab(&mut game, runs_on(QUEST, true));
    ticks(&mut game, 60);
    assert!(disabled(&game), "the first run switches it off");
    ticks(&mut game, 60);
    assert!(!disabled(&game), "the next run switches it on again");
}

#[test]
fn two_quests_due_in_one_tick_run_in_the_order_of_their_ids_on_every_machine() {
    // Each script puts its own digit behind what stands in the global, so the order shows in the number.
    let digit = |script: u32, d: &'static str| {
        Script::new()
            .block(
                GAME_MODE,
                [set_global(
                    ORDER,
                    [global(ORDER), num("10"), op("*"), num(d), op("+")],
                )],
            )
            .record(script)
    };
    let records = [
        digit(SCRIPT, "1"),
        digit(OTHER_SCRIPT, "2"),
        quest(QUEST, SCRIPT, 0, 1.0),
        quest(OTHER, OTHER_SCRIPT, 0, 1.0),
        a_global(ORDER, b'f', 0.0),
    ];
    let plugins = Plugins::from_files(&[("Base.esm", one_room(records, ROOM, Vec::new()))]);
    let play = |plugins: &Plugins| {
        let mut game = start(plugins);
        send_all(
            &mut game,
            [runs_on(QUEST, true).into(), runs_on(OTHER, true).into()],
        );
        let hashes: Vec<_> = (0..200).map(|_| tick(&mut game)).collect();
        (game, hashes)
    };
    let (one, expected) = play(&plugins);
    // Three runs of each, and every time the smaller id first: 121212, and not 212121.
    assert_eq!(number(&one, ORDER), 121_212.0);
    let (other, hashes) = play(&plugins);
    assert_eq!(hashes, expected, "the same on every machine");
    assert_eq!(number(&other, ORDER), 121_212.0);
}

#[test]
fn a_tick_in_which_no_quest_is_due_looks_at_no_more_forms_for_a_thousand_running_quests() {
    let counts: [u32; 2] = [0, 1_000];
    let [few, many] = counts.map(|count| {
        let mut game = start(&many_quests(count));
        // The first ticks schedule the first runs, and none is due before the delay of 5 seconds is over.
        ticks(&mut game, 3);
        let before = forms_looked_at();
        ticks(&mut game, 1);
        forms_looked_at() - before
    });
    assert_eq!(many, few);
    assert!(many < 500, "{many}");
}

/// A game with this many quests that run from the start and name the counting script, all with a delay of 5 seconds.
fn many_quests(count: u32) -> Plugins {
    let mut records = vec![counts().record(SCRIPT), a_global(RUNS, b'f', 0.0)];
    for local in 0..count {
        // Bit 0 of the flags: the quest runs from the start.
        records.push(quest(0x1000 + local, SCRIPT, 1, 5.0));
    }
    Plugins::from_files(&[("Base.esm", one_room(records, ROOM, Vec::new()))])
}

/// Makes ticks until this global changes, and gives how many it took. Panics when it does not change in `limit`.
#[allow(clippy::float_cmp)] // the global counts whole runs, so the comparison is exact
fn ticks_until(game: &mut Simulation, local: u32, limit: u32) -> u32 {
    let before = number(game, local);
    for taken in 1..=limit {
        tick(game);
        if number(game, local) != before {
            return taken;
        }
    }
    panic!("the global did not change in {limit} ticks");
}

#[test]
fn a_quest_that_was_stopped_before_the_save_waits_for_no_run_after_a_load() {
    // The quest runs from the start (bit 0 of the flags) and names the counting script.
    let records = [
        counts().record(SCRIPT),
        quest(QUEST, SCRIPT, 1, 1.0),
        a_global(RUNS, b'f', 0.0),
    ];
    let plugins = Plugins::from_files(&[("Base.esm", one_room(records, ROOM, Vec::new()))]);
    // The game that goes on: the quest runs from the start, and is stopped before its first run falls.
    let mut game = start(&plugins);
    ticks(&mut game, 10);
    lab(&mut game, runs_on(QUEST, false));
    let bytes = game.save().unwrap().to_bytes().unwrap();
    let at_save = game.sim().world().hash(Precision::Exact);
    let expected: Vec<_> = (0..700).map(|_| tick(&mut game)).collect();
    // Loaded and joined, the game has the same hash in every following tick until the delay is over, and no run falls.
    for is_load in [true, false] {
        let save = SaveFile::read(&bytes).unwrap();
        let mut loaded = start(&plugins);
        if is_load {
            loaded.load(save).unwrap();
        } else {
            loaded.join(save).unwrap();
        }
        assert_eq!(loaded.sim().world().hash(Precision::Exact), at_save);
        let hashes: Vec<_> = (0..700).map(|_| tick(&mut loaded)).collect();
        assert_eq!(hashes, expected, "loaded: {is_load}");
        assert_eq!(number(&loaded, RUNS), 0.0, "no run falls after the load");
    }
    assert_eq!(number(&game, RUNS), 0.0);
}

#[test]
fn a_script_changes_the_delay_of_its_own_quest_and_of_another() {
    // The script of QUEST sets the delay of its own quest to 2 seconds and of OTHER to 3 seconds, and counts its runs.
    // SetQuestDelay is 0x11DC.
    let sets = Script::new().block(
        GAME_MODE,
        [
            Line::Call(
                On::Form(QUEST),
                0x11DC,
                vec![Arg::Ref(On::Form(QUEST)), Arg::Float(2.0)],
            ),
            Line::Call(
                On::Form(QUEST),
                0x11DC,
                vec![Arg::Ref(On::Form(OTHER)), Arg::Float(3.0)],
            ),
            set_global(RUNS, [global(RUNS), num("1"), op("+")]),
        ],
    );
    let records = [
        sets.record(SCRIPT),
        counts_in(OTHER_RUNS).record(OTHER_SCRIPT),
        quest(QUEST, SCRIPT, 1, 1.0),
        quest(OTHER, OTHER_SCRIPT, 1, 1.0),
        a_global(RUNS, b'f', 0.0),
        a_global(OTHER_RUNS, b'f', 0.0),
    ];
    let plugins = Plugins::from_files(&[("Base.esm", one_room(records, ROOM, Vec::new()))]);
    let mut game = start_with_quests(&plugins);
    // Both quests run from the start with a delay of 1 second in their records, so their first runs fall together.
    ticks_until(&mut game, RUNS, 100);
    assert_eq!(
        number(&game, OTHER_RUNS),
        1.0,
        "both were due in the same tick"
    );
    // The script set its own delay to 2 seconds: the next run falls 120 ticks later, and not 60.
    let own = ticks_until(&mut game, RUNS, 200);
    assert_eq!(own, 120);
    // The other quest got a delay of 3 seconds before its own run was scheduled again, so its next run falls 180
    // ticks after its first, which is 60 ticks after the second run of QUEST.
    assert_eq!(
        number(&game, OTHER_RUNS),
        1.0,
        "its run did not fall after 60 ticks"
    );
    let other = ticks_until(&mut game, OTHER_RUNS, 200);
    assert_eq!(other, 60);
    // The changed delays and the scheduled runs are in the save: loaded and joined, the game goes on with the same
    // hash in every tick.
    let bytes = game.save().unwrap().to_bytes().unwrap();
    let at_save = game.sim().world().hash(Precision::Exact);
    let expected: Vec<_> = (0..700).map(|_| tick(&mut game)).collect();
    for is_load in [true, false] {
        let save = SaveFile::read(&bytes).unwrap();
        let mut loaded = start_with_quests(&plugins);
        if is_load {
            loaded.load(save).unwrap();
        } else {
            loaded.join(save).unwrap();
        }
        assert_eq!(loaded.sim().world().hash(Precision::Exact), at_save);
        let hashes: Vec<_> = (0..700).map(|_| tick(&mut loaded)).collect();
        assert_eq!(hashes, expected, "loaded: {is_load}");
    }
}
