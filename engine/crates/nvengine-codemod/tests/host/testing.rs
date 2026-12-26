// SPDX-License-Identifier: GPL-3.0-only

//! Programs that test a mod: where they run, and what only they can call.

use nvdata_script::parse_group;
use nvengine_codemod::{LoadError, Misfit, Offer, Started};
use nvsim_core::Tick;
use nvsim_script::Value;

use crate::made_up::{Doubles, Files, SetCount, agreed, asks_for_all, notes, offer, start_with};
use crate::watched::Watched;

/// The functions of a made-up command that runs tests.
const TESTS: &str = r#"
origin = "example"

[[function]]
name = "Last"
returns = "any"
source = "synthetic"
summary = "Gives the last argument."
effect = "both"
built = true
params = [{ name = "text", type = "text" }, { name = "first", type = "any" }]
rest = { name = "more", type = "any", most = 2 }
"#;

fn with_tests() -> Offer {
    Offer {
        tests: parse_group("tests", TESTS).unwrap().functions,
        ..offer()
    }
}

/// A manifest that asks for the permission of a test too.
fn a_test(id: &str) -> String {
    asks_for_all(id, "").replace("\"log.write\"", "\"log.write\", \"test.run\"")
}

fn started(offer: Offer, profile: &[Files<'_>]) -> (Started<SetCount>, Watched) {
    let mut runtime = Watched::default();
    let granted = agreed(profile);
    let plugins = &["Made Up.esm"];
    let started = start_with(&mut runtime, offer, plugins, &granted, profile, "a page");
    (started, runtime)
}

/// The player may agree to it as often as he likes.
#[test]
fn a_game_refuses_a_program_that_is_a_test() {
    let profile = [(a_test("made-up"), &b""[..])];
    let (started, _) = started(offer(), &profile);
    assert_eq!(started.host.ids().count(), 0);
    assert_eq!(
        started.not_loaded[0].why,
        LoadError::Misfit(vec![Misfit::IsATest])
    );
    assert_eq!(
        started.not_loaded[0].to_string(),
        "the mod `made-up` was not loaded: it asks for `test.run`, so it is a test of a mod, and only a command for \
         tests can run it"
    );
}

/// Calls the function `Half` of the only program, and gives what the runtime saw and what it said.
fn runs(manifest: String, program: &str) -> (Value, Vec<String>, Vec<String>) {
    let profile = [(manifest, program.as_bytes())];
    let (started, runtime) = started(with_tests(), &profile);
    assert_eq!(started.not_loaded, []);
    let mut host = started.host;
    host.begin(Tick(1));
    let half = host.functions().find(|(_, row)| row.name == "made-up:Half");
    let (half, _) = half.unwrap();
    let value = host.call_function(&mut Doubles, half, &[Value::Float(0.0)]);
    let notes = notes(&host.deliver(&mut Doubles, &nvengine_codemod::News::default()));
    (value.unwrap(), runtime.journal.take(), notes)
}

#[test]
fn a_test_has_functions_that_take_and_give_every_kind_of_value_at_once() {
    let program =
        "[Half]\ncall Last a 1 b\ncall Last 1 1\ncall Last a 1 2 3 4\ncall Last a 2.5\ngive last";
    let (value, saw, notes) = runs(a_test("made-up"), program);
    let expected = [
        "made-up: Last = Text(\"b\")",
        "made-up: refused: `Last`: `text` is Text, not Int",
        "made-up: refused: `Last` takes 2 to 4 arguments, not 5",
        "made-up: Last = Float(2.5)",
    ];
    assert_eq!(saw, expected);
    assert_eq!((value, notes), (Value::Float(2.5), vec![]));
}

/// The number of the function is the one behind the rows of the engine.
#[test]
fn a_mod_beside_the_tests_can_call_none_of_their_functions() {
    let number = offer().rows.len();
    let program = format!("[Half]\ncall #{number} a 1\ngive 1.0");
    let (_, saw, _) = runs(asks_for_all("made-up", ""), &program);
    assert_eq!(saw.len(), 1);
    let why = "the permission `test.run` is missing";
    assert!(saw[0].ends_with(why), "{saw:?}");
}
