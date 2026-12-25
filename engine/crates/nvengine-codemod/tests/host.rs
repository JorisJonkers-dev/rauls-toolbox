// SPDX-License-Identifier: GPL-3.0-only

//! The host's promises, shown with a fake runtime. A real runtime must keep every one of them.

use nvengine_codemod::{
    Budget, CodeModHost, HostCalls, LOG, LoadError, Manifest, ModInstance, ModRuntime, Offer,
    Policy, Trap, Usage,
};
use nvsim_core::Permission;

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

fn host(grant: &[Permission], budget: Budget) -> CodeModHost<FakeRuntime> {
    CodeModHost::new(
        FakeRuntime { lax: false },
        Offer::default(),
        Policy {
            grant: grant.to_vec(),
            budget,
        },
    )
}

const SMALL: Budget = Budget {
    steps: 10,
    memory_bytes: 100,
};

#[test]
fn a_mod_with_a_granted_permission_loads_runs_and_logs_under_its_id() {
    let mut host = host(&[LOG], SMALL);
    host.load(
        &manifest("made-up", "permissions = [\"log.write\"]\n"),
        b"log hello\nwork 3",
    )
    .expect("loads");
    assert_eq!(
        host.call("made-up", "on-load"),
        Ok(Usage {
            steps: 5,
            memory_bytes: 0
        })
    );
    assert_eq!(host.log(), ["[made-up] hello"]);
    assert_eq!(host.ids().collect::<Vec<_>>(), ["made-up"]);
}

#[test]
fn a_mod_that_asks_for_a_permission_the_policy_does_not_grant_is_not_loaded() {
    let mut host = host(&[], SMALL);
    let result = host.load(&manifest("made-up", "permissions = [\"log.write\"]\n"), b"");
    assert!(matches!(result, Err(LoadError::NotGranted(LOG))));
    assert!(host.get("made-up").is_none());
}

#[test]
fn a_mod_that_calls_a_host_function_it_did_not_ask_for_is_stopped_and_disabled() {
    let mut host = host(&[LOG], SMALL);
    host.load(&manifest("made-up", ""), b"log sneaky")
        .expect("loads");
    assert_eq!(host.call("made-up", "on-load"), Err(Trap::Denied("log")));
    assert_eq!(host.log().len(), 0);
    assert_eq!(
        host.get("made-up").and_then(|m| m.disabled()),
        Some(&Trap::Denied("log"))
    );
}

#[test]
fn a_mod_over_its_budget_is_stopped_and_not_called_again() {
    let mut host = host(&[LOG], SMALL);
    host.load(
        &manifest("greedy", "permissions = [\"log.write\"]\n"),
        b"work 50\nlog after",
    )
    .expect("loads");
    assert!(matches!(
        host.call("greedy", "on-load"),
        Err(Trap::OverBudget(_))
    ));
    assert!(matches!(
        host.call("greedy", "on-load"),
        Err(Trap::OverBudget(_))
    ));
    assert_eq!(
        host.log().len(),
        0,
        "nothing after the limit ran, and nothing ran again"
    );
}

#[test]
fn the_host_checks_usage_even_when_the_runtime_does_not_stop_the_mod() {
    let mut host = CodeModHost::new(
        FakeRuntime { lax: true },
        Offer::default(),
        Policy {
            grant: Vec::new(),
            budget: SMALL,
        },
    );
    host.load(&manifest("big", ""), b"hold 101").expect("loads");
    assert_eq!(
        host.call("big", "on-load"),
        Err(Trap::OverBudget(Usage {
            steps: 1,
            memory_bytes: 101
        }))
    );
}

#[test]
fn a_manifest_budget_is_capped_by_the_policy_and_may_be_smaller() {
    let mut host = host(&[], SMALL);
    let asked_more = "[budget]\nsteps = 1000\nmemory_bytes = 50\n";
    let loaded = host
        .load(&manifest("made-up", asked_more), b"")
        .expect("loads");
    assert_eq!(
        loaded.budget(),
        Budget {
            steps: 10,
            memory_bytes: 50
        }
    );
}

#[test]
fn a_mod_for_another_interface_version_is_refused_before_the_runtime_sees_it() {
    let mut host = host(&[], SMALL);
    let here = Offer::default().packages[nvengine_modsdk::PACKAGE].to_string();
    let text = manifest("made-up", "").replace(&here, "9.0.0");
    // The program is not text, so the fake runtime would fail on it; the error shows that
    // the version check came first.
    assert!(matches!(
        host.load(&text, &[0xFF, 0xFE]),
        Err(LoadError::Misfit(_))
    ));
}

#[test]
fn a_mod_with_an_incompatible_licence_is_refused() {
    let mut host = host(&[], SMALL);
    let text = manifest("made-up", "").replace("GPL-3.0-only", "Proprietary");
    assert!(matches!(host.load(&text, b""), Err(LoadError::Manifest(_))));
}

#[test]
fn one_id_loads_once_and_a_bad_program_is_a_runtime_error() {
    let mut host = host(&[], SMALL);
    host.load(&manifest("made-up", ""), b"").expect("loads");
    assert!(matches!(
        host.load(&manifest("made-up", ""), b""),
        Err(LoadError::AlreadyLoaded(_))
    ));
    assert!(matches!(
        host.load(&manifest("other", ""), &[0xFF, 0xFE]),
        Err(LoadError::Runtime(Trap::Failed(_)))
    ));
}

#[test]
fn a_failing_mod_is_disabled_and_a_missing_function_or_mod_is_not_a_reason_to_disable() {
    let mut host = host(&[], SMALL);
    host.load(&manifest("broken", ""), b"fail").expect("loads");
    host.load(&manifest("fine", ""), b"work 1").expect("loads");
    assert!(matches!(
        host.call("broken", "on-load"),
        Err(Trap::Failed(_))
    ));
    assert!(host.get("broken").and_then(|m| m.disabled()).is_some());
    assert!(matches!(
        host.call("fine", "on-save"),
        Err(Trap::NoSuchExport(_))
    ));
    assert!(host.get("fine").and_then(|m| m.disabled()).is_none());
    assert_eq!(
        host.call("fine", "on-load"),
        Ok(Usage {
            steps: 2,
            memory_bytes: 0
        })
    );
    assert!(matches!(
        host.call("absent", "on-load"),
        Err(Trap::NoSuchExport(_))
    ));
}
