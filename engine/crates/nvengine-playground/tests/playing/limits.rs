// SPDX-License-Identifier: GPL-3.0-only

//! Mods that do too much, and mods that want something of the computer.

use nvengine_modsdk::guest::{Engine, Mod, News};
use nvengine_playground::{Playground, Scene};

use crate::program;

/// The manifest of a mod that is told when something is used.
fn manifest(id: &str) -> String {
    format!(
        r#"
schema_version = 2
id = "{id}"
name = "Made up"
version = "1.0.0"
license = "GPL-3.0-only"
runtime = "component"
program = "made_up.wasm"
permissions = ["world.read", "log.write"]

[requires]
"nvengine:code-mod" = "0.5"

[[subscription]]
kind = "activated"
"#
    )
}

fn use_something(w: &mut Playground) {
    let switch = w.place("switch", &[]);
    w.activate(switch);
}

/// The program is a loop without an end. The sandbox stops it, so the test ends and says what it did cost.
#[test]
fn a_program_that_does_too_much_fails_its_test_with_what_it_cost() {
    let mut w = Playground::with_program(&manifest("busy"), &program::busy());
    use_something(&mut w);
    let why = w.try_tick().unwrap_err();
    let mut lines = why.lines();
    assert_eq!(lines.next(), Some("tick 1: the mod failed"));
    assert_eq!(
        lines.next(),
        Some("the events: the mod went over its budget: it did more than 1000000 steps of work")
    );
    let steps = w.cost().cost.steps;
    assert!(steps >= 1_000_000, "{steps}");
    let cost = lines.next().unwrap();
    let starts = format!("in this tick it did {steps} steps of work, held ");
    assert!(cost.starts_with(&starts), "{cost}");
    assert!(w.runs(), "once is not too often");
}

/// It writes to the log for ever, and does not look at the answer.
struct Chatty;

impl Mod for Chatty {
    fn on_events(engine: &mut dyn Engine, _: News) {
        loop {
            let _ = engine.log("again");
        }
    }
}

#[test]
fn a_mod_in_its_test_that_calls_without_end_is_stopped_as_well() {
    let mut w = Playground::with_mod::<Chatty>(&manifest("chatty"));
    use_something(&mut w);
    let why = w.try_tick().unwrap_err();
    let line = "the events: the mod went over its budget: it called the host more than 4096 times";
    assert_eq!(why.lines().nth(1), Some(line));
    assert!(why.contains("tick 1: the mod said: again"), "{why}");
}

struct Panics;

impl Mod for Panics {
    fn on_events(_: &mut dyn Engine, _: News) {
        panic!("made up");
    }
}

#[test]
fn a_mod_that_panics_fails_and_after_five_times_it_does_not_run_any_more() {
    let mut w = Playground::with_mod::<Panics>(&manifest("panics"));
    for left in (0..5).rev() {
        use_something(&mut w);
        let why = w.try_tick().unwrap_err();
        let line = "the events: the mod failed: it panicked: made up";
        assert_eq!(why.lines().nth(1), Some(line));
        assert_eq!(w.runs(), left > 0);
    }
    use_something(&mut w);
    w.tick();
}

#[test]
fn a_program_that_wants_a_clock_is_not_loaded() {
    let scene = Scene::new();
    let refused = scene.play_program(&manifest("clock"), &program::with_a_clock());
    let why = refused.err().expect("nothing gives a mod a clock");
    assert!(why.contains("wasi:clocks/monotonic-clock"), "{why}");
}

#[test]
fn a_mod_that_asks_for_what_this_world_does_not_have_is_refused_with_the_reason() {
    struct Nothing;
    impl Mod for Nothing {}
    let scene = Scene::new();
    let manifest = manifest("asks").replace("\"activated\"", "\"exploded\"");
    let why = scene.play::<Nothing>(&manifest).err().unwrap();
    assert!(why.contains("this engine has no event `exploded`"), "{why}");
    let why = scene.play::<Nothing>("id = 3").err().unwrap();
    assert!(why.starts_with("mod 1 was not loaded: "), "{why}");
}
