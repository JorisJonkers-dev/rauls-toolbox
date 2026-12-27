// SPDX-License-Identifier: GPL-3.0-only

//! How a test fails: with the line of the test, the tick, what came out and what was expected.

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind, set_hook, take_hook};
use std::sync::Once;

use nvengine_modsdk::guest::{Engine, Mod, News};
use nvengine_playground::Playground;

use crate::lamp::{self, MANIFEST};

thread_local! {
    static SAID: RefCell<Option<(String, u32)>> = const { RefCell::new(None) };
}

/// What a test that fails says, and the line of this file on which it says so.
pub fn failure(test: impl FnOnce()) -> (String, u32) {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        let before = take_hook();
        set_hook(Box::new(move |info| {
            let location = info.location().filter(|at| at.file().ends_with("fails.rs"));
            let line = location.map_or(0, std::panic::Location::line);
            let said = info.payload_as_str().unwrap_or_default().to_owned();
            SAID.set(Some((said, line)));
            before(info);
        }));
    });
    let failed = catch_unwind(AssertUnwindSafe(test));
    assert!(failed.is_err(), "the test should fail");
    SAID.take().expect("the hook heard of it")
}

/// The lamp that grows, which says so.
struct Talks;

impl Mod for Talks {
    fn on_events(engine: &mut dyn Engine, news: News) {
        engine
            .log(&format!("{} events", news.events.len()))
            .unwrap();
        lamp::Lamp::on_events(engine, news);
    }
}

fn lamp() -> (Playground, nvengine_playground::FormId) {
    let mut w = Playground::with_mod::<Talks>(MANIFEST);
    let lamp = w.place("lamp", &[("radius", 100.0)]);
    (w, lamp)
}

#[test]
fn a_wrong_value_names_the_line_the_tick_and_both_values() {
    let (mut w, lamp) = lamp();
    w.activate(lamp);
    w.tick();
    w.tick();
    let here = line!() + 1;
    let (said, line) = failure(|| w.call("GetRadius", &[lamp.into()]).equals(225.0));
    assert_eq!(line, here);
    let words = [
        "tick 2: `GetRadius` with (lamp 1)",
        "came out: 150.0",
        "expected: 225.0",
        "until then:",
        "  tick 1: the mod said: 1 events",
        "  tick 2: the mod said: 0 events",
    ];
    assert_eq!(said.lines().collect::<Vec<_>>(), words);
}

/// This fails with words that start like these, on the line of the test that does it.
#[track_caller]
fn cannot(w: &mut Playground, words: &str, does: impl FnOnce(&mut Playground)) {
    let here = std::panic::Location::caller().line();
    let (said, line) = failure(|| does(w));
    assert!(said.starts_with(words), "{said}");
    assert!((here..here + 6).contains(&line), "{line}: {said}");
}

#[test]
fn what_a_test_cannot_do_is_said_on_its_line_too() {
    let (mut w, lamp) = lamp();
    let w = &mut w;
    let words = "`place`: there is no `lantern` here. There are `lamp`, `switch`";
    cannot(w, words, |w| {
        let _ = w.place("lantern", &[]);
    });
    let words = "`place`: this has no `radius`. It has `x`, `y` and `z`";
    cannot(w, words, |w| {
        let _ = w.place("stone", &[("radius", 1.0)]);
    });
    cannot(w, "`place`: `Other.esp:000801`: ", |w| {
        let _ = w.place("Other.esp:000801", &[]);
    });
    let words = "`activate`: Playground.esm:000025 does not stand in the world";
    cannot(w, words, |w| w.activate(w.form("coin")));
    cannot(w, "`value`: ", |w| drop(w.value("size", Some(lamp))));
    let words =
        "tick 0: `GetRadius` with (\"lamp\")\nrefused: `GetRadius`: `light` is Form, not Text";
    cannot(w, words, |w| drop(w.call("GetRadius", &["lamp".into()])));
    let words = "tick 0: `MakeItGrow` with ()\nrefused: no function `MakeItGrow`";
    cannot(w, words, |w| drop(w.call("MakeItGrow", &[])));
}
