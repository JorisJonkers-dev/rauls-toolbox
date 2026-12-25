// SPDX-License-Identifier: GPL-3.0-only

//! The host's promises, shown with a fake runtime. A real runtime must keep every one of them.

use std::collections::BTreeMap;

use nvengine_codemod::{
    Budget, CodeModHost, GrantSet, HostCalls, LOG, LoadError, Manifest, ModFiles, ModInstance,
    ModRuntime, Offer, Setup, Started, Trap, Usage, parse_manifest, parse_permission,
};
use nvsim_core::{CommandSource, Grants, ModId};

/// A fake program: its "bytes" are lines of text, one step each.
///
/// - `log <text>` calls the host's log;
/// - `work <n>` uses n steps;
/// - `hold <n>` holds n bytes;
/// - `fail` fails.
struct FakeRuntime {
    /// When set, the runtime reports usage and does not stop the mod itself.
    lax: bool,
}

struct FakeInstance {
    steps: Vec<String>,
    lax: bool,
}

impl ModRuntime for FakeRuntime {
    fn load(&mut self, _manifest: &Manifest, program: &[u8]) -> Result<Box<dyn ModInstance>, Trap> {
        let text = std::str::from_utf8(program)
            .map_err(|_| Trap::Failed("the program is not text".to_owned()))?;
        Ok(Box::new(FakeInstance {
            steps: text.lines().map(str::to_owned).collect(),
            lax: self.lax,
        }))
    }
}

impl ModInstance for FakeInstance {
    fn call(
        &mut self,
        export: &str,
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Result<Usage, Trap> {
        if export != "on-load" {
            return Err(Trap::NoSuchExport(export.to_owned()));
        }
        let mut usage = Usage::default();
        for step in &self.steps {
            let (verb, rest) = step.split_once(' ').unwrap_or((step, ""));
            match verb {
                "log" => host.log(rest)?,
                "work" => usage.steps += rest.parse::<u64>().unwrap_or(0),
                "hold" => usage.memory_bytes = usage.memory_bytes.max(rest.parse().unwrap_or(0)),
                "fail" => return Err(Trap::Failed("the program failed".to_owned())),
                _ => {}
            }
            usage.steps += 1;
            if !self.lax && !usage.within(budget) {
                return Err(Trap::OverBudget(usage));
            }
        }
        Ok(usage)
    }
}

fn manifest(id: &str, extra: &str) -> String {
    let interface = Offer::default().packages[nvengine_modsdk::PACKAGE].clone();
    format!(
        "schema_version = 2\nid = \"{id}\"\nname = \"Made-up mod\"\nversion = \"1.0.0\"\nlicense = \"GPL-3.0-only\"\n\
         runtime = \"component\"\nprogram = \"made_up.wasm\"\n\
         requires = {{ \"{}\" = \"{interface}\" }}\n{extra}",
        nvengine_modsdk::PACKAGE
    )
}

/// The grants of a player who agreed to everything that these mods ask for.
fn agreed(profile: &[(String, &[u8])]) -> BTreeMap<ModId, GrantSet> {
    let read = profile.iter().filter_map(|(manifest, program)| {
        let manifest = parse_manifest(manifest).ok()?;
        Some((manifest.id.clone(), GrantSet::of(&manifest, program)))
    });
    read.collect()
}

fn start(granted: &BTreeMap<ModId, GrantSet>, lax: bool, profile: &[(String, &[u8])]) -> Started {
    let profile: Vec<ModFiles<'_>> = profile
        .iter()
        .map(|(manifest, program)| ModFiles { manifest, program })
        .collect();
    let setup = Setup {
        offer: Offer::default(),
        granted,
        budget: SMALL,
        profile: &profile,
    };
    CodeModHost::start(&mut FakeRuntime { lax }, &setup)
}

/// The host when every mod is loaded and the player agreed to all of them.
fn host(profile: &[(String, &[u8])]) -> CodeModHost {
    let started = start(&agreed(profile), false, profile);
    assert_eq!((started.not_loaded, started.renewed), (vec![], vec![]));
    started.host
}

/// Why the only mod was not loaded, although the player agreed to it.
fn refused(manifest: String, program: &[u8]) -> LoadError {
    let profile = [(manifest, program)];
    let mut started = start(&agreed(&profile), false, &profile);
    assert_eq!(started.host.ids().count(), 0);
    started.not_loaded.remove(0).why
}

fn id(id: &str) -> ModId {
    id.parse().unwrap()
}

const SMALL: Budget = Budget {
    steps: 10,
    memory_bytes: 100,
};

const LOGS: &str = "permissions = [\"log.write\"]\n";

#[test]
fn a_mod_with_a_granted_permission_loads_runs_and_logs_under_its_id() {
    let mut host = host(&[(manifest("made-up", LOGS), b"log hello\nwork 3")]);
    assert_eq!(
        host.call(&id("made-up"), "on-load"),
        Ok(Usage {
            steps: 5,
            memory_bytes: 0
        })
    );
    assert_eq!(host.log(), ["[made-up] hello"]);
}

#[test]
fn mods_run_in_the_order_of_what_they_need_and_one_that_fails_takes_its_users_along() {
    let needs = |other: &str| format!("[depends]\n{other} = \"1.0\"\n");
    let profile = [
        (manifest("doors", &needs("library")), &b""[..]),
        ("no manifest".to_owned(), b""),
        (manifest("lamps", &needs("broken")), b""),
        (manifest("library", ""), b""),
        (manifest("broken", ""), &[0xFF, 0xFE]),
        (manifest("beds", ""), b""),
    ];
    let Started {
        host, not_loaded, ..
    } = start(&agreed(&profile), false, &profile);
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
    let profile = [(manifest("made-up", LOGS), &b"log one"[..])];
    let started = start(&BTreeMap::new(), false, &profile);
    assert_eq!(started.host.ids().count(), 0);
    let why = started.not_loaded[0].to_string();
    let words = "it asks for `log.write`, which nobody granted yet";
    assert!(why.ends_with(words), "{why}");

    // An update that wants more is asked about, and only about what is new.
    let more = "permissions = [\"log.write\", \"world.write\"]\n";
    let update = [(manifest("made-up", more), &b"log two"[..])];
    let started = start(&agreed(&profile), false, &update);
    let new = parse_permission("world.write").into_iter().collect();
    assert_eq!(started.not_loaded[0].why, LoadError::NotGranted(new));
}

#[test]
fn an_update_that_asks_for_nothing_new_is_loaded_with_a_new_grant() {
    let profile = [(manifest("made-up", LOGS), &b"log one"[..])];
    let update = [(manifest("made-up", LOGS), &b"log two"[..])];
    let started = start(&agreed(&profile), false, &update);
    assert_eq!(started.not_loaded, []);
    let renewed: BTreeMap<_, _> = started.renewed.into_iter().collect();
    assert_eq!(renewed, agreed(&update));
    assert_eq!(start(&renewed, false, &update).renewed, []);
}

#[test]
fn the_gate_of_the_simulation_gets_what_the_loaded_mods_may_do_and_nothing_else() {
    let host = host(&[(manifest("made-up", LOGS), b"")]);
    let grants = host.grants(Grants::new().with_everything(CommandSource::Input));
    let world = parse_permission("world.write").unwrap();
    let made_up = CommandSource::CodeMod(id("made-up"));
    assert!(grants.allow(&CommandSource::Input, world));
    assert!(grants.allow(&made_up, LOG) && !grants.allow(&made_up, world));
    // Its id does not open the door for something else with the same name.
    assert!(!grants.allow(&CommandSource::DllHost(id("made-up")), LOG));
}

#[test]
fn a_mod_that_calls_a_host_function_it_did_not_ask_for_is_stopped_and_disabled() {
    let mut host = host(&[(manifest("made-up", ""), b"log sneaky")]);
    let made_up = id("made-up");
    assert_eq!(host.call(&made_up, "on-load"), Err(Trap::Denied("log")));
    assert_eq!(host.log().len(), 0);
    let disabled = host.get(&made_up).and_then(|m| m.disabled());
    assert_eq!(disabled, Some(&Trap::Denied("log")));
}

#[test]
fn a_mod_over_its_budget_is_stopped_and_not_called_again() {
    let mut host = host(&[(manifest("greedy", LOGS), b"work 50\nlog after")]);
    for _ in 0..2 {
        assert!(matches!(
            host.call(&id("greedy"), "on-load"),
            Err(Trap::OverBudget(_))
        ));
    }
    assert_eq!(
        host.log().len(),
        0,
        "nothing after the limit ran, and nothing ran again"
    );
}

#[test]
fn the_host_checks_usage_even_when_the_runtime_does_not_stop_the_mod() {
    let profile = [(manifest("big", ""), &b"hold 101"[..])];
    let mut host = start(&agreed(&profile), true, &profile).host;
    assert_eq!(
        host.call(&id("big"), "on-load"),
        Err(Trap::OverBudget(Usage {
            steps: 1,
            memory_bytes: 101
        }))
    );
}

#[test]
fn a_manifest_budget_is_capped_by_the_policy_and_may_be_smaller() {
    let asked_more = "[budget]\nsteps = 1000\nmemory_bytes = 50\n";
    let host = host(&[(manifest("made-up", asked_more), b"")]);
    let given = Budget {
        steps: 10,
        memory_bytes: 50,
    };
    assert_eq!(host.get(&id("made-up")).unwrap().budget(), given);
}

/// The program is not text, so the fake runtime would fail on it. The error shows that the runtime
/// never saw it.
#[test]
fn a_mod_for_another_interface_or_with_another_licence_never_reaches_the_runtime() {
    let here = Offer::default().packages[nvengine_modsdk::PACKAGE].to_string();
    let text = manifest("made-up", "").replace(&here, "9.0.0");
    let why = refused(text, &[0xFF, 0xFE]);
    assert!(matches!(why, LoadError::Misfit(_)), "{why}");
    let text = manifest("made-up", "").replace("GPL-3.0-only", "Proprietary");
    let why = refused(text, &[0xFF, 0xFE]);
    assert!(matches!(why, LoadError::Manifest(_)), "{why}");
}

#[test]
fn a_failing_mod_is_disabled_and_a_missing_function_or_mod_is_not_a_reason_to_disable() {
    let mut host = host(&[
        (manifest("broken", ""), b"fail"),
        (manifest("fine", ""), b"work 1"),
    ]);
    let (broken, fine) = (id("broken"), id("fine"));
    let failed = host.call(&broken, "on-load");
    assert!(matches!(failed, Err(Trap::Failed(_))));
    assert!(host.get(&broken).and_then(|m| m.disabled()).is_some());
    for (id, export) in [(&fine, "on-save"), (&id("nobody"), "on-load")] {
        let missing = host.call(id, export);
        assert!(matches!(missing, Err(Trap::NoSuchExport(_))));
    }
    assert!(host.get(&fine).and_then(|m| m.disabled()).is_none());
}
