// SPDX-License-Identifier: GPL-3.0-only

//! Scripts of placed references run in every tick, and a save changes nothing of what they do.

use std::fmt::Write as _;
use std::path::Path;

use nvbase_digest::Sha256;
use nvdata_resolve::{FormId, LocalId};
use nvdata_script::{Catalogue, parse_group};
use nvdata_testkit::golden::assert_golden;
use nvsim_core::{
    Access, Change, CommandEnvelope, CommandSource, EventSeq, Grants, Origin, Precision, SimSystem,
    SystemId, Tick,
};
use nvsim_game::{Command, Event, Setup, Simulation};
use nvsim_save::SaveFile;
use nvsim_script::capabilities::WITH_A_TRAIT;
use nvsim_script::stores::globals::GLOBALS;
use nvsim_script::stores::next::NEXT;
use nvsim_script::stores::stops::{STOPS, Stopped};
use nvsim_script::stores::variables::VARIABLES;
use nvsim_script::vm::{Held, NoProgram, Why, rules::GAME_MODE};
use nvsim_script::{CallError, FunctionTable, ScriptEvent, Value};
use nvsim_testkit::script::{
    Arg, Ins, Line, On, Part, Script, Var, a_global, constant, count, global, num, op, scripted,
    set, set_global, var,
};
use nvsim_testkit::{Plugins, cell, id, object, placed, schema};
use nvsim_world::commands::place;
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::{Space, WorldCommand};

/// The rows that the scripts of these tests call.
const ROWS: &str = r#"
origin = "example"

[[function]]
name = "MadeUpPut"
opcode = 0xFF50
returns = "nothing"
source = "synthetic"
summary = "Puts the reference that it is called on somewhere."
needs = ["world"]
effect = "writes"
built = true
params = [
  { name = "x", type = "float" },
  { name = "y", type = "float" },
  { name = "z", type = "float" },
]

[[function]]
name = "MadeUpLater"
opcode = 0xFF51
returns = "nothing"
source = "synthetic"
summary = "Has no body yet."
"#;

const PUT: u16 = 0xFF50;
const LATER: u16 = 0xFF51;

fn functions() -> FunctionTable {
    let group = parse_group("example", ROWS).unwrap();
    let mut table = FunctionTable::new(Catalogue::from_groups(vec![group]), &WITH_A_TRAIT);
    table.register("MadeUpPut", |ctx, args| {
        let mut xyz = [0.0; 3];
        for (axis, arg) in xyz.iter_mut().zip(args) {
            let Value::Float(number) = arg else {
                return Err(CallError::Failed("this is no number".to_owned()));
            };
            #[allow(clippy::cast_possible_truncation)]
            (*axis = *number as f32);
        }
        let reference = ctx.reference()?;
        ctx.world()?.move_to(reference, xyz)?;
        Ok(Value::Nothing)
    });
    assert_eq!(table.problems(), []);
    table
}

fn start(plugins: &Plugins, systems: Vec<Box<dyn SimSystem<Event>>>) -> Simulation {
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [0; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems,
    };
    let started = Simulation::start_with(functions(), setup, |plugin| plugins.open(plugin));
    let (simulation, problems) = started.unwrap();
    assert_eq!(problems, []);
    simulation
}

const SCRIPT: u32 = 0x20;
const LAMP: u32 = 7;
const ROOM: u32 = 0x40;
/// Two references to the lamp. The script of each counts, and it tells the first one what it has.
const FIRST: u32 = 0x10;
const SECOND: u32 = 0x11;
const TOTAL: u32 = 0x30;
const WHOLE: u32 = 0x31;
const FIXED: u32 = 0x32;

/// A script with one of everything: it counts, reads and sets globals, decides in several arms, names another
/// reference, moves itself with a function, and stops at its end in every third tick.
fn busy() -> Script {
    let every = |of, is| vec![var("n"), num(of), op("%"), num(is), op("==")];
    let put = |x| Line::Call(On::Own, PUT, vec![x, Arg::Float(0.5), Arg::Int(3)]);
    let block = [
        count("n"),
        set_global(TOTAL, [global(TOTAL), num("0.1"), op("+")]),
        Line::If(every("4", "0")),
        set("last", [num("4")]),
        put(Arg::Var(Var::Own("n"))),
        Line::ElseIf(every("4", "1")),
        set("last", [global(TOTAL), num("7"), op("/")]),
        set_global(WHOLE, [global(WHOLE), num("1.7"), op("+")]),
        Line::Else,
        put(Arg::Int(-1)),
        Line::EndIf,
        set("other", [Part::Ref(On::Form(FIRST))]),
        Line::Set(Var::Of(On::Form(FIRST), 4), vec![var("n")]),
        Line::If(every("3", "0")),
        set("last", [var("other"), num("1"), op("+")]),
        Line::EndIf,
    ];
    let script = Script::new()
        .int("n")
        .float("last")
        .float("other")
        .int("told");
    script.block(GAME_MODE, block)
}

fn plugins() -> Plugins {
    let records = [
        busy().record(SCRIPT),
        scripted(LAMP, SCRIPT),
        object(8),
        cell(ROOM, None),
        placed(FIRST, LAMP, [1.0; 3]),
        placed(SECOND, LAMP, [2.0; 3]),
        placed(0x12, 8, [3.0; 3]),
        a_global(TOTAL, b'f', 1.0),
        a_global(WHOLE, b's', 5.0),
        constant(a_global(FIXED, b'f', 6.0)),
    ];
    Plugins::new(&[("Base.esm", &[], &records)])
}

/// Makes one tick, with a lamp that is placed in play in the fifth one, and gives the hash after it.
fn tick(game: &mut Simulation) -> Sha256 {
    let sim = game.sim_mut();
    let next = sim.next_tick();
    if next == Tick(5) {
        let (base, space, at) = (id(0, LAMP), Space::Inside(id(0, ROOM)), [9.0; 3]);
        let command = Command::from(WorldCommand::from(place::Command { base, space, at }));
        sim.queue(CommandEnvelope {
            source: CommandSource::Lab,
            seq: 1,
            tick: next,
            command,
        })
        .unwrap();
    }
    sim.run(1, |_| ());
    sim.world().hash(Precision::Exact)
}

fn variables(game: &Simulation, reference: FormId) -> [Held; 4] {
    let all = game.sim().world().stores().get(VARIABLES).get(reference);
    let all = all.expect("its script has set one");
    [1, 2, 3, 4].map(|index| all.get(index))
}

fn number(game: &Simulation, local: u32) -> f32 {
    *game
        .sim()
        .world()
        .stores()
        .get(GLOBALS)
        .get(id(0, local))
        .unwrap()
}

fn at(game: &Simulation, reference: FormId) -> [f32; 3] {
    let positions = game.sim().world().stores().get(POSITIONS);
    positions.get(reference).unwrap().xyz()
}

/// Everything that was said, with who said it.
fn said(game: &Simulation) -> Vec<(Origin, Event)> {
    let events = game.sim().world().events().since(EventSeq(0)).unwrap();
    let said = events.map(|record| (record.origin.clone(), record.event.clone()));
    said.collect()
}

fn stops(game: &Simulation) -> Vec<(FormId, Stopped)> {
    let stops = said(game).into_iter().filter_map(|event| match event {
        (Origin::Script(on), Event::Script(ScriptEvent::Stopped(stopped))) => Some((on, stopped)),
        _ => None,
    });
    stops.collect()
}

#[test]
fn the_script_of_every_placed_reference_runs_in_every_tick() {
    let mut game = start(&plugins(), Vec::new());
    for _ in 0..2 {
        tick(&mut game);
    }
    let (first, second) = (id(0, FIRST), id(0, SECOND));
    // The second one runs after the first, so what it tells is there last.
    let [n, last, other, told] = variables(&game, first);
    assert_eq!([n, told], [2.0, 2.0].map(Held::Number));
    assert!(matches!(last, Held::Number(last) if (0.15..0.16).contains(&last)));
    assert_eq!(other, Held::Form(first));
    assert!((number(&game, TOTAL) - 1.4).abs() < 0.001);
    // 5 and 1.7 are rounded down to 6 and then to 7, by both scripts in the first tick only.
    assert!((number(&game, WHOLE) - 7.0).abs() < 0.001);
    assert_eq!(at(&game, first), [-1.0, 0.5, 3.0]);

    for _ in 2..8 {
        tick(&mut game);
    }
    assert_eq!(at(&game, second), [8.0, 0.5, 3.0]);
    // The one that was placed in the fifth tick ran in that tick already.
    let made = FormId::run_time(LocalId::new(0).unwrap());
    assert_eq!(variables(&game, made)[0], Held::Number(4.0));
    assert_eq!(at(&game, made), [4.0, 0.5, 3.0]);
    // A move by a script is an event of the world like any other, with the reference of the script.
    let moved = said(&game)
        .into_iter()
        .find(|(_, event)| event.name() == "world");
    assert_eq!(moved.unwrap().0, Origin::Script(first));
    // The place is said with the count, and the script has begun again in the next tick.
    let stops = stops(&game);
    let of: Vec<_> = stops
        .iter()
        .map(|(on, stopped)| (*on, stopped.times))
        .collect();
    assert_eq!(of, [(first, 1)]);
    assert_eq!(stops[0].1.stop.why, Why::NoNumber(first));
}

#[test]
fn a_game_that_is_saved_goes_on_like_one_that_never_was() {
    saved_at_any_time(&plugins(), &[0, 1, 3, 5, 6, 20]);
}

/// Each of these scripts takes 45,000 steps, so two or three of the five run in a tick. Each adds up what the others
/// have done to a global, so the order shows.
#[test]
fn a_game_whose_ticks_are_full_goes_on_after_a_save_too() {
    let adds = || {
        set_global(
            TOTAL,
            [global(TOTAL), num("0.5"), op("*"), var("n"), op("+")],
        )
    };
    let lines = (0..4_500).flat_map(|_| [count("n"), adds()]);
    let script = Script::new().int("n").block(GAME_MODE, lines);
    let mut records = vec![
        script.record(SCRIPT),
        scripted(LAMP, SCRIPT),
        a_global(TOTAL, b'f', 1.0),
    ];
    records.extend((0..5).map(|at| placed(FIRST + at, LAMP, [0.0; 3])));
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let mut game = start(&plugins, Vec::new());
    tick(&mut game);
    let next = game.sim().world().stores().get(NEXT).iter().next();
    assert_eq!(next.map(|(reference, _)| reference), Some(id(0, FIRST + 3)));
    saved_at_any_time(&plugins, &[1, 2, 7]);
}

/// Compares a game that is saved and loaded at each of these ticks with one that goes on without.
fn saved_at_any_time(plugins: &Plugins, ticks: &[usize]) {
    let mut never = start(plugins, Vec::new());
    let expected: Vec<_> = (0..24).map(|_| tick(&mut never)).collect();
    for &saved_at in ticks {
        let mut game = start(plugins, Vec::new());
        let mut hashes: Vec<_> = (0..saved_at).map(|_| tick(&mut game)).collect();
        let bytes = game.save().unwrap().to_bytes().unwrap();
        for is_load in [true, false] {
            let save = SaveFile::read(&bytes).unwrap();
            let mut game = start(plugins, Vec::new());
            if is_load {
                game.load(save).unwrap();
            } else {
                game.join(save).unwrap();
            }
            let hash = game.sim().world().hash(Precision::Exact);
            assert!(saved_at == 0 || hash == hashes[saved_at - 1], "{saved_at}");
            hashes.extend((saved_at..24).map(|_| tick(&mut game)));
            assert_eq!(hashes, expected, "saved after tick {saved_at}");
            hashes.truncate(saved_at);
        }
    }
}

/// When these hashes change, every machine of a session needs the new program. The merge queue compares them on Linux,
/// macOS and Windows. After a change that is meant to change them, `UPDATE_GOLDEN=1` with this test writes the file
/// again.
#[test]
fn a_replay_with_scripts_gives_the_committed_hashes() {
    let mut game = start(&plugins(), Vec::new());
    let mut text = String::new();
    for at in 1..=40 {
        writeln!(text, "tick {at}: {}", tick(&mut game)).unwrap();
    }
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/scripts.txt");
    assert_golden(&file, &text);
}

#[test]
fn a_script_that_cannot_go_on_stops_alone_and_is_named() {
    let bad = |line: Line| {
        Script::new()
            .int("n")
            .block(GAME_MODE, [count("n"), line, count("n")])
    };
    let long = Script::new()
        .int("n")
        .block(GAME_MODE, vec![count("n"); 20_000]);
    let good = Script::new().int("n").block(GAME_MODE, [count("n")]);
    let gone = Line::Call(On::Form(0x99), PUT, vec![Arg::Int(1); 3]);
    let form = set("n", [Part::Ref(On::Form(FIRST))]);
    let later = Line::Call(On::Own, LATER, vec![]);
    let odd = Line::Raw(Ins::Raw(0x77, vec![1, 2, 3]));
    let scripts = [
        (long.record(0x20), Why::TooManySteps(50_000), 12_502),
        (bad(gone).record(0x21), Why::NoForm(Some(id(0, 0x99))), 3),
        (bad(form).record(0x22), Why::NoNumber(id(0, FIRST)), 3),
        (
            bad(later).record(0x23),
            CallError::NoBody("MadeUpLater".to_owned()).into(),
            3,
        ),
        (bad(odd).record(0x24), Why::Damaged, 3),
        (
            good.record_with(0x25, None),
            Why::NoProgram(NoProgram::NotCompiled),
            0,
        ),
    ];
    let mut records = vec![
        good.record(0x26),
        scripted(0x36, 0x26),
        placed(0x16, 0x36, [0.0; 3]),
    ];
    let mut expected = Vec::new();
    for (at, (record, why, place)) in (0..).zip(scripts) {
        records.push(record);
        records.push(scripted(0x30 + at, 0x20 + at));
        records.push(placed(0x10 + at, 0x30 + at, [0.0; 3]));
        expected.push((id(0, 0x10 + at), id(0, 0x20 + at), why, place));
    }
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let mut game = start(&plugins, Vec::new());
    game.sim_mut().run(9, |_| ());
    let counted = |local| variables(&game, id(0, local))[0];
    assert_eq!(
        counted(0x16),
        Held::Number(9.0),
        "the last one runs in every tick"
    );
    // What the others did before they stopped is there.
    assert_eq!(counted(0x10), Held::Number(9.0 * 12_500.0));
    assert_eq!(counted(0x11), Held::Number(9.0));
    let found: Vec<_> = stops(&game)
        .into_iter()
        .map(
            |(
                on,
                Stopped {
                    script,
                    stop,
                    times,
                },
            )| {
                assert_eq!(times, 1);
                (on, script, stop.why, stop.place)
            },
        )
        .collect();
    assert_eq!(found, expected);
    let counts = game.sim().world().stores().get(STOPS).iter();
    let counts: Vec<u64> = counts
        .flat_map(|(_, stops)| stops.iter().map(|it| it.1))
        .collect();
    assert_eq!(counts, [9, 9, 9, 9, 9, 1]);
}

/// A made-up system that writes down where the first reference is, and puts it elsewhere.
struct Pushes;

impl SimSystem<Event> for Pushes {
    fn id(&self) -> SystemId {
        // By its name it would come first.
        SystemId("a rule")
    }

    fn access(&self) -> Access {
        Access::new().writes(POSITIONS)
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        let first = id(0, FIRST);
        let [x, ..] = change.read(POSITIONS).get(first).unwrap().xyz();
        nvsim_world::stores::positions::move_reference(change, first, [x, 0.0, 0.0]).unwrap();
    }
}

#[test]
fn the_scripts_run_before_every_other_system() {
    let mut game = start(&plugins(), vec![Box::new(Pushes)]);
    let order: Vec<_> = game.sim().world().schedule().order().collect();
    let ends = (order.first().copied(), order.last().copied());
    let expected = (nvsim_script::GameMode::ID, SystemId("a rule"));
    assert_eq!(ends, (Some(expected.0), Some(expected.1)));
    game.sim_mut().run(4, |_| ());
    assert_eq!(at(&game, id(0, FIRST)), [4.0, 0.0, 0.0]);
}
