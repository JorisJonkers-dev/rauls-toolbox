// SPDX-License-Identifier: GPL-3.0-only

//! Which mods are loaded, in which order, and what they may do.

use std::collections::BTreeMap;

use nvengine_codemod::{Budget, LOG, LoadError, Started, parse_permission};
use nvsim_core::{CommandSource, Grants, ModId};

use crate::made_up::{Files, MadeUpRuntime, Running, SMALL, agreed, id, manifest, start};

const LOGS: &str = "permissions = [\"log.write\"]\n";

/// What no made-up runtime can load. When a mod with this program is refused for another reason,
/// the runtime never saw it.
const NO_PROGRAM: &[u8] = &[0xFF, 0xFE];

/// Why the only mod was not loaded, although the player agreed to it.
fn refused(manifest: String, program: &[u8]) -> LoadError {
    let profile = [(manifest, program)];
    let mut started = start(&mut MadeUpRuntime::default(), &agreed(&profile), &profile);
    assert_eq!(started.host.ids().count(), 0);
    started.not_loaded.remove(0).why
}

#[test]
fn mods_run_in_the_order_of_what_they_need_and_one_that_fails_takes_its_users_along() {
    let needs = |other: &str| format!("[depends]\n{other} = \"1.0\"\n");
    let profile = [
        (manifest("doors", &needs("library")), &b""[..]),
        ("no manifest".to_owned(), b""),
        (manifest("lamps", &needs("broken")), b""),
        (manifest("library", ""), b""),
        (manifest("broken", ""), NO_PROGRAM),
        (manifest("beds", ""), b""),
    ];
    let Started {
        host, not_loaded, ..
    } = start(&mut MadeUpRuntime::default(), &agreed(&profile), &profile);
    let ids: Vec<&str> = host.ids().map(ModId::as_str).collect();
    assert_eq!(ids, ["library", "doors", "beds"]);
    let words: Vec<String> = not_loaded.iter().map(ToString::to_string).collect();
    assert!(words[0].starts_with("mod 2 was not loaded: the manifest cannot be read"));
    assert_eq!(
        words[1..],
        [
            "the mod `lamps` was not loaded: it needs the mod `broken`, which was not loaded",
            "the mod `broken` was not loaded: the mod failed: the program is not text",
        ]
    );
}

#[test]
fn a_mod_that_asks_for_more_than_was_granted_is_not_loaded_and_says_what_is_new() {
    let runtime = &mut MadeUpRuntime::default();
    let profile = [(manifest("made-up", LOGS), &b"log one"[..])];
    let started = start(runtime, &BTreeMap::new(), &profile);
    assert_eq!(started.host.ids().count(), 0);
    let why = started.not_loaded[0].to_string();
    let words = "it asks for `log.write`, which nobody granted yet";
    assert!(why.ends_with(words), "{why}");

    // An update that wants more is asked about, and only about what is new.
    let more = "permissions = [\"log.write\", \"world.write\"]\n";
    let update = [(manifest("made-up", more), &b"log two"[..])];
    let started = start(runtime, &agreed(&profile), &update);
    let new = parse_permission("world.write").into_iter().collect();
    assert_eq!(started.not_loaded[0].why, LoadError::NotGranted(new));
}

#[test]
fn an_update_that_asks_for_nothing_new_is_loaded_with_a_new_grant() {
    let runtime = &mut MadeUpRuntime::default();
    let profile = [(manifest("made-up", LOGS), &b"log one"[..])];
    let update: [Files<'_>; 1] = [(manifest("made-up", LOGS), b"log two")];
    let started = start(runtime, &agreed(&profile), &update);
    assert_eq!(started.not_loaded, []);
    let renewed: BTreeMap<_, _> = started.renewed.into_iter().collect();
    assert_eq!(renewed, agreed(&update));
    assert_eq!(start(runtime, &renewed, &update).renewed, []);
}

#[test]
fn the_gate_of_the_simulation_gets_what_the_loaded_mods_may_do_and_nothing_else() {
    let running = Running::new(&[(manifest("made-up", LOGS), b"")]);
    let others = Grants::new().with_everything(CommandSource::Input);
    let grants = running.host.grants(others);
    let world = parse_permission("world.write").unwrap();
    let made_up = CommandSource::CodeMod(id("made-up"));
    assert!(grants.allow(&CommandSource::Input, world));
    assert!(grants.allow(&made_up, LOG) && !grants.allow(&made_up, world));
    // Its id does not open the door for something else with the same name.
    assert!(!grants.allow(&CommandSource::DllHost(id("made-up")), LOG));
}

#[test]
fn a_mod_for_another_interface_or_with_another_licence_never_reaches_the_runtime() {
    let here = crate::made_up::offer().packages[nvengine_modsdk::PACKAGE].to_string();
    let text = manifest("made-up", "").replace(&here, "9.0.0");
    let why = refused(text, NO_PROGRAM);
    assert!(matches!(why, LoadError::Misfit(_)), "{why}");
    let text = manifest("made-up", "").replace("GPL-3.0-only", "Proprietary");
    let why = refused(text, NO_PROGRAM);
    assert!(matches!(why, LoadError::Manifest(_)), "{why}");
}

#[test]
fn a_budget_of_the_manifest_is_capped_and_may_be_smaller() {
    let asks = "[budget]\nsteps = 1000\nmemory_bytes = 50\ncommands = 1\n";
    let running = Running::new(&[(manifest("made-up", asks), b"")]);
    let given = Budget {
        memory_bytes: 50,
        commands: 1,
        ..SMALL.call
    };
    assert_eq!(running.host.get(&id("made-up")).unwrap().budget(), given);
}

/// Loading may run code of the program, so it has the limits of a call.
#[test]
fn a_program_that_fails_while_it_is_loaded_is_not_loaded() {
    for lax in [false, true] {
        for (step, words) in [
            ("fail no\u{7} luck", "the mod failed: no\u{FFFD} luck"),
            (
                "work 10",
                "the mod went over its budget: it did more than 10 steps of work",
            ),
            (
                "hold 101",
                "the mod went over its budget: it held more than 100 bytes of memory",
            ),
        ] {
            let program = format!("[load]\n{step}");
            let profile = [(manifest("made-up", ""), program.as_bytes())];
            let mut runtime = MadeUpRuntime {
                lax,
                ..MadeUpRuntime::default()
            };
            let started = start(&mut runtime, &agreed(&profile), &profile);
            assert_eq!(started.host.ids().count(), 0);
            assert_eq!(started.not_loaded[0].why.to_string(), words);
        }
    }
}
