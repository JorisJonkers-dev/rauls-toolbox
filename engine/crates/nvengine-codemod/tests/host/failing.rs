// SPDX-License-Identifier: GPL-3.0-only

//! What happens when a mod fails: in every entry point, in every way, with a runtime that stops the
//! mod and with one that does not.

use nvengine_codemod::{Disabled, ModStatus, News, Turn};
use nvsim_core::Tick;
use nvsim_script::Value;

use crate::calls::counted;
use crate::made_up::{Doubles, Running, SMALL, SetCount, asks_for_all, id, manifest, notes};
use crate::migrating::{failed, played};
use crate::runtime::{self, LAX};
use crate::watched::Watched;

/// The ways into a mod after it was loaded. Loading has a test of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Entry {
    Events,
    Hook,
    Function,
    /// A function that another mod calls.
    Nested,
    /// The data of an older version, before the first tick. It has a test of its own, because the
    /// mod does not go on after it.
    Migrate,
}

const ENTRIES: [Entry; 5] = [
    Entry::Events,
    Entry::Hook,
    Entry::Function,
    Entry::Nested,
    Entry::Migrate,
];

/// Ways to fail: the steps, the words for it, and the entry points where it is a failure. A hook,
/// a nested function and a migration are refused every command, so they cannot send too many.
const FAULTS: [(&str, &str, &[Entry]); 9] = [
    (
        "fail it\tbroke\u{1b}",
        "the mod failed: it broke\u{FFFD}",
        &ENTRIES,
    ),
    (
        "work 9",
        "the mod went over its budget: it did more than 10 steps of work",
        &[Entry::Events, Entry::Hook, Entry::Function, Entry::Migrate],
    ),
    (
        "hold 101",
        "the mod went over its budget: it held more than 100 bytes of memory",
        &ENTRIES,
    ),
    (
        "call CountOf 1\ncall CountOf 1\ncall CountOf 1\ncall CountOf 1",
        "the mod went over its budget: it called the host more than 4 times",
        &[Entry::Events, Entry::Hook, Entry::Function, Entry::Migrate],
    ),
    (
        "log 1\nlog 2\nlog 3\nlog 4",
        "the mod went over its budget: it called the host more than 4 times",
        &[Entry::Events, Entry::Hook, Entry::Function, Entry::Migrate],
    ),
    (
        "call SetCount 1 1\ncall SetCount 1 1",
        "the mod went over its budget: it sent more than 2 commands",
        &[Entry::Events, Entry::Function],
    ),
    (
        "give nan",
        "the mod gave a value that it cannot give: a value is not a number (NaN)",
        &[Entry::Hook, Entry::Function, Entry::Nested],
    ),
    (
        "give words",
        "the mod gave a value that it cannot give: a value is Text and should be Float",
        &[Entry::Hook, Entry::Function, Entry::Nested],
    ),
    (
        "give long",
        "the mod gave a value that it cannot give: a value is Text and should be Float",
        &[Entry::Hook, Entry::Function, Entry::Nested],
    ),
];

/// The words that this runtime has for a fault.
fn in_words(words: &str) -> String {
    let own = "it broke\u{FFFD}";
    words.replace(own, &runtime::failed(own))
}

const FINE: &str = "[[function]]\nname = \"Fine\"\nsummary = \"\"\nreturns = \"float\"\n\
                    params = [{ name = \"of\", type = \"float\" }]\n";

/// Two mods: `made-up` does the same in each entry point, and `caller` calls its function.
fn running(lax: bool, body: &str) -> Running {
    let program = format!("{body}\n[hook]\n{body}\n[Half]\n{body}\n[Fine]\nremember\ngive 1.0");
    let runtime = Watched::lax(lax);
    let caller = "[Half]\ncall made-up:Half 1.0\ngive 7.0";
    let needs = "[depends]\nmade-up = \"1.0\"\n";
    Running::on(
        runtime,
        &[
            (asks_for_all("made-up", FINE), program.as_bytes()),
            (
                manifest("caller", &format!("{HALF}{needs}")),
                caller.as_bytes(),
            ),
        ],
    )
}

/// The mod that calls has every permission that the called one needs.
const HALF: &str = "permissions = [\"world.read\", \"world.write\", \"log.write\"]\n\
                    [[function]]\nname = \"Half\"\nsummary = \"\"\nreturns = \"float\"\n\
                    params = [{ name = \"of\", type = \"float\" }]\n";

/// Calls the mod through this entry point, which fails, and gives what the host has then.
fn enter(running: &mut Running, entry: Entry) -> Turn<SetCount> {
    let host = &mut running.host;
    match entry {
        Entry::Events => {
            let events = [counted(0)];
            let news = News {
                events: &events,
                ..News::default()
            };
            return host.deliver(&mut Doubles, &news);
        }
        Entry::Hook => {
            let result = running.hook(3.0);
            // The input goes on unchanged.
            assert_eq!(result.value, Value::Float(3.0));
            assert_eq!(result.failed, [id("made-up")]);
        }
        Entry::Function => {
            assert_eq!(running.function("made-up:Half", 1.0), Ok(Value::Float(0.0)));
        }
        // The one that called goes on.
        Entry::Nested => {
            assert_eq!(running.function("caller:Half", 1.0), Ok(Value::Float(7.0)));
        }
        Entry::Migrate => unreachable!("it has a test of its own"),
    }
    Turn {
        commands: Vec::new(),
        notes: Vec::new(),
    }
}

#[test]
fn a_call_that_fails_costs_its_commands_and_the_memory_and_the_mod_goes_on() {
    for (fault, words, entries) in FAULTS {
        let words = &in_words(words);
        for (entry, lax) in entries
            .iter()
            .filter(|entry| **entry != Entry::Migrate)
            .flat_map(|entry| LAX.iter().map(|lax| (*entry, *lax)))
        {
            let case = format!("{entry:?}, lax: {lax}, {fault}");
            let mut running = running(lax, &format!("remember\ncall SetCount 1 1\n{fault}"));
            let mut turn = enter(&mut running, entry);

            // In the same tick the mod runs again, and remembers nothing from before.
            running.saw();
            assert_eq!(running.function("made-up:Fine", 1.0), Ok(Value::Float(1.0)));
            assert_eq!(running.saw(), ["made-up: remembers 1"], "{case}");

            let status = running.host.get(&id("made-up")).unwrap().status();
            if entry == Entry::Nested {
                // Whoever calls it could make a mod fail as often as it likes.
                assert_eq!(status, ModStatus::Running, "{case}");
            } else {
                assert!(
                    matches!(status, ModStatus::Failed { count: 1, .. }),
                    "{case}"
                );
            }

            if entry != Entry::Events {
                turn = running.host.deliver(&mut Doubles, &News::default());
                // The events of this tick are what the mod is told next.
                assert_eq!(running.saw()[0], "made-up: tick 1; missing", "{case}");
            }
            let failed: Vec<String> = notes(&turn);
            let failed = failed.iter().find(|note| note.contains(words));
            assert!(failed.is_some(), "{case}: {:?}", notes(&turn));
            if entry == Entry::Events {
                assert_eq!(turn.commands, [], "{case}");
                running.host.begin(Tick(2));
                running.deliver(&News::default());
                assert_eq!(running.saw()[0], "made-up: tick 2; missing", "{case}");
            }
        }
    }
}

#[test]
fn a_migration_that_fails_in_any_way_leaves_the_data_and_the_mod_does_not_run() {
    let save = played(&["Base.esm"]);
    let own = (
        "add game count nan",
        "the mod gave a value that it cannot give: a value is not a number (NaN)",
    );
    let faults = FAULTS
        .iter()
        .filter(|fault| fault.2.contains(&Entry::Migrate));
    let faults = faults.map(|(steps, words, _)| (*steps, *words));
    for (steps, words) in faults.chain([own]) {
        let words = in_words(words);
        for lax in LAX.iter().copied() {
            // The rows for its data are closed to the mod meanwhile, and the call counts.
            let steps = format!("take visits count\ncall HasModData visits\n{steps}");
            let game = failed(&save, &steps, lax);
            let notes = &game.notes;
            assert_eq!(notes[0], format!("[made-up] `migrate`: {words}"), "{lax}");
            let why = "it is of version 1, and the mod failed to bring it to its own";
            assert_eq!(crate::migrating::why(&game), why, "{lax}");
        }
    }
}

#[test]
fn a_mod_that_fails_too_often_is_disabled_with_those_that_need_it() {
    let needs = |other: &str| format!("[depends]\n{other} = \"1.0\"\n");
    let mut running = Running::new(&[
        (
            asks_for_all("broken", ""),
            b"[Half]\nfail again\n[hook]\ngive 9.0",
        ),
        (asks_for_all("uses", &needs("broken")), b"[hook]\ngive 9.0"),
        (
            asks_for_all("uses-that", &needs("uses")),
            b"[hook]\ngive 9.0",
        ),
        (asks_for_all("other", ""), b"[hook]\ngive 2.0"),
    ]);
    for _ in 0..SMALL.failures {
        assert_eq!(running.function("broken:Half", 1.0), Ok(Value::Float(0.0)));
    }
    // Nothing of them is called any more, and the player is told of each of them.
    assert_eq!(running.function("uses:Half", 1.0), Ok(Value::Float(0.0)));
    assert_eq!(running.hook(1.0).value, Value::Float(2.0));
    let events = [counted(0)];
    let news = News {
        events: &events,
        ..News::default()
    };
    let turn = running.deliver(&news);
    assert_eq!(running.saw(), ["other: tick 1; event [Int(0)]"]);
    let again = runtime::failed("again");
    let failed = &format!("[broken] broken:Half: the mod failed: {again}");
    let disabled = "the mod is disabled until the next start: it";
    let expected = [
        failed.to_owned(),
        failed.to_owned(),
        failed.to_owned(),
        format!(
            "[broken] {disabled} failed too often, the last time because the mod failed: {again}"
        ),
        format!("[uses] {disabled} needs `broken`, which is disabled"),
        format!("[uses-that] {disabled} needs `uses`, which is disabled"),
        "[uses] `uses:Half` was called and its mod does not run; the caller got an empty value"
            .to_owned(),
    ];
    assert_eq!(notes(&turn), expected);
    let status = running.host.get(&id("uses")).unwrap().status();
    assert_eq!(status, ModStatus::Disabled(Disabled::Needs(id("broken"))));
    // It stays so.
    running.host.begin(Tick(1000));
    assert_eq!(running.host.get(&id("uses")).unwrap().status(), status);
}

#[test]
fn failures_that_lie_far_apart_disable_nothing() {
    let mut running = Running::new(&[(asks_for_all("clumsy", ""), b"[Half]\nfail")]);
    let host_status = |running: &Running| running.host.get(&id("clumsy")).unwrap().status();
    let half = SMALL.failures_within / 2;
    for time in 0..10 {
        running.host.begin(Tick(1 + time * half));
        running.function("clumsy:Half", 1.0).unwrap();
        // Two of them always count, and the third one back is forgotten.
        let count = if time == 0 { 1 } else { 2 };
        assert!(
            matches!(host_status(&running), ModStatus::Failed { count: now, .. } if now == count)
        );
    }
    let last = 1 + 9 * half;
    running.host.begin(Tick(last + SMALL.failures_within));
    assert_eq!(host_status(&running), ModStatus::Running);

    // Those before a load belong to another game, whatever their ticks were.
    running.function("clumsy:Half", 1.0).unwrap();
    running.host.go_on_from(Tick(3), []);
    assert_eq!(host_status(&running), ModStatus::Running);
}
