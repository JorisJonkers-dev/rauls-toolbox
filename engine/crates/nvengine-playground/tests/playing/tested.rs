// SPDX-License-Identifier: GPL-3.0-only

//! Tests that are programs in the sandbox, as those of a language without a compiler are.

use nvengine_modsdk::guest::{Engine, Mod, News};
use nvengine_modsdk::rows::set_mod_data_int;
use nvengine_playground::{ModRuntime, Playground, Scene, Tested, WasmRuntime, run_tests};

use crate::lamp::{Lamp, MANIFEST};
use crate::program::Arg::{Came, Float, Int, Text};
use crate::program::Does::{self, Calls, NeverEnds, Says, Tries};
use crate::program::that_calls;
use crate::world::{COUNTER, Counter};

/// The manifest of a program with these tests.
fn manifest(tests: &[&str]) -> String {
    let functions = tests.iter().map(|name| {
        format!("[[function]]\nname = \"{name}\"\nsummary = \"A test.\"\nreturns = \"nothing\"\n")
    });
    format!(
        r#"
schema_version = 2
id = "lamp-test"
name = "Tests of the lamp"
version = "1.0.0"
license = "GPL-3.0-only"
runtime = "component"
program = "lamp_test.wasm"
permissions = ["test.run", "log.write"]

[requires]
"nvengine:code-mod" = "0.5"

{}"#,
        functions.collect::<String>()
    )
}

/// Runs a program with these tests for the lamp that grows.
fn run(tests: &[(&str, Vec<Does>)]) -> Vec<Tested> {
    run_for(|| Scene::new().play::<Lamp>(MANIFEST), tests)
}

/// The same for the mod of these worlds.
fn run_for(
    world: impl Fn() -> Result<Playground, String>,
    tests: &[(&str, Vec<Does>)],
) -> Vec<Tested> {
    let names: Vec<_> = tests.iter().map(|(name, _)| *name).collect();
    let with_id: Vec<_> = tests
        .iter()
        .map(|(name, does)| (format!("lamp-test:{name}"), does.clone()))
        .collect();
    let functions: Vec<_> = with_id
        .iter()
        .map(|(name, does)| (name.as_str(), does.clone()))
        .collect();
    let mut runtime = WasmRuntime::new().unwrap();
    run_tests(
        &mut runtime,
        &manifest(&names),
        &that_calls(&functions),
        world,
    )
    .unwrap()
}

/// The lamp of the design's page, used as often as this.
fn uses(times: usize) -> Vec<Does> {
    let mut does = vec![Calls(
        "TestPlace",
        vec![Text("lamp"), Text("radius"), Float(100.0)],
    )];
    for _ in 0..times {
        does.push(Calls("TestActivate", vec![Came(0)]));
        does.push(Calls("TestTick", vec![]));
    }
    does
}

#[test]
fn a_test_in_the_sandbox_plays_the_lamp_and_says_what_it_did_cost() {
    let mut grows = uses(5);
    let radius = u32::try_from(grows.len()).unwrap();
    grows.extend([
        Calls("TestCall", vec![Text("GetRadius"), Came(0)]),
        Calls("TestEquals", vec![Came(radius), Float(337.5)]),
        Calls("TestValue", vec![Text("steps"), Came(0)]),
        Calls("TestEquals", vec![Came(radius + 2), Int(3)]),
        Says("it stops"),
    ]);
    // Each test has a world of its own, so this one begins at tick 0 again.
    let mut fails = uses(1);
    fails.extend([
        Calls("TestTick", vec![Int(2)]),
        Calls("TestAt", vec![Text("lamp_test.luau:12")]),
        Calls("TestCall", vec![Text("GetRadius"), Came(0)]),
        Calls("TestEquals", vec![Came(5), Int(225)]),
    ]);
    let [right, wrong] = &run(&[("grows", grows), ("fails", fails)])[..] else {
        panic!("two tests")
    };
    assert_eq!((&*right.name, &right.failed), ("grows", &None));
    assert_eq!(right.said, ["it stops"]);
    assert!(right.cost.cost.steps > 0);
    assert_eq!(right.cost.calls, 16);
    let words = "lamp_test.luau:12\ntick 3: `GetRadius` with (lamp 1)\ncame out: 150.0\nexpected: 225\nthe mod said \
                 nothing until then";
    assert_eq!(wrong.failed.as_deref(), Some(words));
}

#[test]
fn a_test_that_never_ends_or_cannot_do_something_fails_and_the_next_one_runs() {
    let place = || Calls("TestPlace", vec![Text("lantern")]);
    let ticks = |times| Calls("TestTick", vec![Int(times)]);
    let gives_up = || Calls("TestFail", vec![Text("no lamp")]);
    let calls = |name| Calls("TestCall", vec![Text(name)]);
    let tests = [
        ("busy", vec![NeverEnds]),
        ("places", vec![place()]),
        ("waits", vec![ticks(1_000_000_000)]),
        ("gives_up", vec![ticks(1), gives_up()]),
        ("calls", vec![calls("MakeItGrow")]),
        ("goes_back", vec![ticks(-1)]),
        ("empty", vec![]),
    ];
    let tested = run(&tests);
    let why: Vec<_> = tested.iter().map(|test| test.failed.as_deref()).collect();
    let starts = [
        "the test went over its budget: it did more than 1000000 steps of work\nit did 10",
        "`place`: there is no `lantern` here. There are `lamp`",
        "a test can make 20000 ticks",
        "tick 1: no lamp\nthe mod said nothing until then",
        "tick 0: `MakeItGrow` with ()\nrefused: no function `MakeItGrow`",
        "a test cannot make -1 ticks",
    ];
    for (why, starts) in why.iter().zip(starts) {
        assert!(why.unwrap().starts_with(starts), "{why:?}");
    }
    assert_eq!(why.len(), 7);
    assert_eq!(why[6], None);
}

/// A language with one kind of number gives a whole one back for one with a fraction, and the question is still known.
#[test]
fn a_number_that_comes_back_as_the_other_kind_is_still_what_came_out_last() {
    let mut asks = uses(0);
    asks.extend([
        Calls("TestCall", vec![Text("GetRadius"), Came(0)]),
        Calls("TestEquals", vec![Int(100), Int(3)]),
    ]);
    let tested = &run(&[("asks", asks)])[0];
    let words = "tick 0: `GetRadius` with (lamp 1)\ncame out: 100.0\nexpected: 3\nthe mod said nothing until then";
    assert_eq!(tested.failed.as_deref(), Some(words));
}

#[test]
fn the_first_thing_that_goes_wrong_is_the_reason_whatever_the_program_does_then() {
    let fails = |why| Tries("TestFail", vec![Text(why)]);
    let tick = || Tries("TestTick", vec![]);
    let goes_on = vec![
        tick(),
        fails("first"),
        tick(),
        fails("second"),
        Says("done"),
    ];
    let tested = &run(&[("goes_on", goes_on)])[0];
    let words = "tick 1: first\nthe mod said nothing until then";
    assert_eq!(tested.failed.as_deref(), Some(words));
    assert_eq!(tested.said, ["done"]);
}

#[test]
fn a_test_in_the_sandbox_reads_messages_and_the_log_and_names_forms() {
    let equals = |came, expected| Calls("TestEquals", vec![Came(came), expected]);
    let shows = vec![
        Calls("TestForm", vec![Text("message")]),
        Calls("TestCall", vec![Text("counter:Count"), Came(0)]),
        Calls("TestMessage", vec![Int(0)]),
        Calls("TestTick", vec![]),
        Calls("TestMessage", vec![Int(0)]),
        equals(4, Came(0)),
        Calls("TestMessage", vec![Int(0), Int(0)]),
        equals(6, Float(0.0)),
        // There is no second message, and the first one has no second value: the same as before the tick.
        Calls("TestMessage", vec![Int(1)]),
        equals(8, Came(2)),
        Calls("TestMessage", vec![Int(0), Int(1)]),
        equals(10, Came(2)),
        Calls("TestForm", vec![Text("coin")]),
        Calls("TestPlayer", vec![]),
        Calls(
            "TestCall",
            vec![Text("AddItem"), Came(13), Came(12), Int(4)],
        ),
        Calls("TestCall", vec![Text("GetItemCount"), Came(13), Came(12)]),
        equals(15, Int(4)),
        // The mod said nothing, so this fails and shows what is in the log.
        Calls("TestLog", vec![]),
        equals(17, Text("nothing")),
    ];
    let tested = &run_for(
        || Scene::new().play::<Counter>(COUNTER),
        &[("shows", shows)],
    )[0];
    let words =
        "tick 1: the value\ncame out: \"\"\nexpected: \"nothing\"\nthe mod said nothing until then";
    assert_eq!(tested.failed.as_deref(), Some(words));
}

const TICKS: i64 = 5_000;

/// It writes as much as it may in every tick. What it sends has an answer, so it is called again.
struct Talkative;

impl Mod for Talkative {
    fn on_events(engine: &mut dyn Engine, news: News) {
        for line in 0..16 {
            engine.log(&format!("{}, {line}", news.tick)).unwrap();
        }
        let lamp = engine.form_named("Playground.esm:000020").unwrap();
        set_mod_data_int(engine, "steps", 1, Some(lamp)).unwrap();
    }
}

/// The test gets the end of a long log, and does not wait for it.
#[test]
fn the_log_of_a_talkative_mod_ends_with_the_newest_line() {
    let does = vec![
        Calls("TestPlace", vec![Text("switch")]),
        Calls("TestActivate", vec![Came(0)]),
        Calls("TestTick", vec![Int(TICKS)]),
        Calls("TestLog", vec![]),
        Calls("TestEquals", vec![Came(3), Int(0)]),
    ];
    let world = || Scene::new().play::<Talkative>(MANIFEST);
    let tested = &run_for(world, &[("listens", does)])[0];
    let failed = tested.failed.as_ref().unwrap();
    let log = failed.lines().nth(1).unwrap();
    let lines = log.split("\\n").count();
    assert!((1_000..10_000).contains(&lines), "{lines}");
    let last = format!("\\n{TICKS}, 14\\n{TICKS}, 15\"");
    assert!(log.ends_with(&last), "{failed}");
}

/// The world of a mod has no tests, and neither has a game.
#[test]
fn a_test_is_no_mod_and_a_mod_is_no_test() {
    let program = that_calls(&[]);
    let refused = Scene::new().play_program(&manifest(&[]), &program);
    let why = refused.err().unwrap();
    assert!(
        why.contains("it asks for `test.run`, so it is a test of a mod"),
        "{why}"
    );

    let runtime: &mut dyn ModRuntime = &mut WasmRuntime::new().unwrap();
    let world = || Ok(Playground::without_mod());
    let why = run_tests(runtime, MANIFEST, &program, world).unwrap_err();
    assert_eq!(
        why,
        "a test asks for the permission `test.run` in its manifest"
    );
}

/// Nobody opens the data of a test, and a mod whose data nobody opened does not run. So it would find no fault at all.
#[test]
fn a_test_that_wants_to_keep_data_is_refused_and_does_not_pass_without_running() {
    let gives_up = [(
        "lamp-test:gives_up",
        vec![Calls("TestFail", vec![Text("no")])],
    )];
    let data = "\n[data]\nschema = 1\n\n[data.values]\nseen = { kind = \"int\" }\n";
    let manifest =
        manifest(&["gives_up"]).replace("\"test.run\"", "\"test.run\", \"mod_data.write\"");
    let refused = run_tests(
        &mut WasmRuntime::new().unwrap(),
        &(manifest + data),
        &that_calls(&gives_up),
        || Ok(Playground::without_mod()),
    );
    let why = "a test keeps no data, so its manifest has no `[data]`";
    assert_eq!(refused, Err(why.to_owned()));
}
