// SPDX-License-Identifier: GPL-3.0-only

use std::path::Path;
use std::sync::mpsc::channel;

use raul_core::instance_lock::InstanceGuard;
use raul_jobs::{KnownInstance, RunEvent, RunResult};
use serde_json::{Value, json};

use super::*;
use crate::calls::Calls;

/// A made-up Instance with a Profile, and the calls of a window that knows it.
fn window(root: &Path) -> Arc<Calls> {
    let (base, folder) = (root.join("game"), root.join("instance"));
    nvmod_testkit::BaseBuilder::steam().write(&base);
    let instance = nvmod_instance::NvmodInstance::create(&folder, &base).unwrap();
    instance.create_profile("Default").unwrap();
    let env = seams::fill(Env {
        settings_file: Some(root.join("config.toml")),
        instances: vec![KnownInstance {
            name: "one".to_owned(),
            folder,
        }],
        ..Env::default()
    });
    Calls::new(move || runner_over(&env))
}

/// Sends `message` as a page does, and gives how the run ended.
fn ended(calls: &Arc<Calls>, message: Value) -> RunResult {
    let (send, events) = channel();
    let ask = serde_json::from_value(message).unwrap();
    calls
        .start(ask, move |event| send.send(event).unwrap())
        .unwrap();
    let last = events.iter().last();
    let Some(RunEvent::Finished { result }) = last else {
        panic!("no end: {last:?}");
    };
    result
}

#[test]
fn the_doctor_looks_at_a_real_instance() {
    let temp = tempfile::tempdir().unwrap();
    let calls = window(temp.path());
    let result = ended(
        &calls,
        json!({"phase": "run", "job": "doctor", "request": {}}),
    );
    let RunResult::Completed { value, .. } = result else {
        panic!("{result:?}");
    };
    assert!(
        !value["summary"]["findings"].as_array().unwrap().is_empty(),
        "{value}"
    );
}

#[test]
fn an_instance_that_a_terminal_works_on_is_refused_and_free_again_afterwards() {
    let temp = tempfile::tempdir().unwrap();
    let calls = window(temp.path());
    let plan = json!({"phase": "plan", "job": "profile_create", "request": {"name": "Other"}});
    let RunResult::Planned { plan, .. } = ended(&calls, plan) else {
        panic!("no plan");
    };
    let apply = json!({"phase": "apply", "plan": plan});
    let terminal = InstanceGuard::acquire(&temp.path().join("instance"), "sort").unwrap();
    let result = ended(&calls, apply.clone());
    let RunResult::Failed {
        failure,
        exit_code: 2,
    } = &result
    else {
        panic!("{result:?}");
    };
    assert!(failure.summary.contains("in use"), "{failure}");
    drop(terminal);
    let result = ended(&calls, apply);
    assert!(matches!(result, RunResult::Completed { .. }), "{result:?}");
    let profile = temp.path().join("instance").join("profiles").join("Other");
    assert!(profile.is_dir());
}
