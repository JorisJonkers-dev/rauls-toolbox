// SPDX-License-Identifier: GPL-3.0-only

use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use nvbase_jobs::Failure;
use nvbase_keys::KeyStore;
use nvbase_time::Clock;
use nvdiag_log::{Config, Redactor, Session};
use raul_core::instance_lock::InstanceGuard;
use raul_core::nexus::{KeySource, Secret};
use raul_jobs::{KnownInstance, NexusKeys, RunEvent, RunResult, Stores};
use raul_store::{GameStore, Store};
use raul_store_testkit::{CODE, MadeUpStores, NAME, PASSWORD, secrets_in};
use serde_json::{Value, json};
use tracing::level_filters::LevelFilter;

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

/// Keys in memory, so that no test comes near the keyring of the machine.
#[derive(Debug, Default)]
struct Keys(Mutex<Option<Secret>>);

impl NexusKeys for Keys {
    fn find(&self) -> Result<Option<(Secret, KeySource)>, Failure> {
        let saved = self.0.lock().unwrap().clone();
        Ok(saved.map(|key| (key, KeySource::Keyring)))
    }

    fn set(&self, key: Secret) -> Result<(), Failure> {
        *self.0.lock().unwrap() = Some(key);
        Ok(())
    }

    fn clear(&self) -> Result<bool, Failure> {
        Ok(self.0.lock().unwrap().take().is_some())
    }
}

/// The log of a window, in the folder `state`.
fn log_in(state: &Path) -> (Session, PathBuf) {
    let log = Session::start(Config {
        op: "window".to_owned(),
        version: String::new(),
        state_dir: Some(state.to_owned()),
        redactor: Redactor::new(),
        stderr_level: LevelFilter::OFF,
        write_file: true,
    });
    let file = log.log_path().unwrap().to_owned();
    (log, file)
}

#[test]
fn a_key_that_was_typed_is_saved_and_is_in_no_event_and_not_in_the_log() {
    const KEY: &str = "made-up-key-0123";
    let temp = tempfile::tempdir().unwrap();
    let keys = Arc::new(Keys::default());
    let env = Env {
        nexus_keys: Some(keys.clone()),
        ..Env::default()
    };
    let calls = Calls::new(move || runner_over(&env));
    let (log, file) = log_in(temp.path());
    let save = |typed: &str| {
        let (send, events) = channel();
        let key = serde_json::from_value(json!(typed)).unwrap();
        let id = calls.save_nexus_key(key, move |event| send.send(event).unwrap());
        let events: Vec<RunEvent> = events.iter().collect();
        format!("{id:?} {events:?}")
    };
    let saved = save(KEY);
    let refused = save("two made-up words");
    log.finish(0);
    let log = std::fs::read_to_string(file).unwrap();
    let (key, _) = keys.find().unwrap().unwrap();
    assert_eq!(key.expose(), KEY);
    assert!(saved.contains("Completed"), "{saved}");
    assert!(refused.contains("exit_code: 5"), "{refused}");
    let lines = log
        .lines()
        .filter(|line| line.contains("account_nexus_key_set"));
    assert!(lines.count() >= 4, "both runs begin and end in it: {log}");
    for (what, said) in [("saved", &saved), ("refused", &refused), ("log", &log)] {
        assert!(
            !said.contains(KEY) && !said.contains("two made-up"),
            "{what}: {said}"
        );
    }
}

/// The made-up stores, which let everybody in who knows the made-up password.
#[derive(Debug)]
struct MadeUp(MadeUpStores);

impl Stores for MadeUp {
    fn game_store(&self, store: Store) -> &dyn GameStore {
        self.0.store(store)
    }

    fn session(&self, store: Store) -> &dyn KeyStore {
        self.0.session(store)
    }

    fn salt(&self) -> &dyn KeyStore {
        self.0.salt()
    }

    fn clock(&self) -> &dyn Clock {
        self.0.clock()
    }
}

#[test]
fn a_sign_in_asks_the_page_and_no_answer_is_in_an_event_or_in_the_log() {
    let temp = tempfile::tempdir().unwrap();
    let stores = MadeUpStores::new(&temp.path().join("config"), &[]);
    let env = Env {
        stores: Some(Arc::new(MadeUp(stores))),
        data: Some(temp.path().join("data")),
        ..Env::default()
    };
    let calls = Calls::new(move || runner_over(&env));
    let (log, file) = log_in(temp.path());
    let (send, events) = channel();
    let request = json!({"steam": true, "password": true});
    let run = calls
        .sign_in(&request, move |event| send.send(event).unwrap())
        .unwrap();
    calls.answer("run-99", "an answer to nobody".to_owned());
    let mut all = Vec::new();
    for event in &events {
        if let RunEvent::Part { value, .. } = &event {
            let answer = match value["step"].as_str() {
                Some("name") => NAME,
                Some("password") => PASSWORD,
                _ => CODE,
            };
            calls.answer(&run, answer.to_owned());
        }
        all.push(event);
    }
    calls.answer(&run, "an answer after the end".to_owned());
    let refused = calls.sign_in(&json!({"steam": true, "name": NAME}), |_| {});
    log.finish(0);
    let log = std::fs::read_to_string(file).unwrap();
    let last = all.last();
    assert!(
        matches!(
            last,
            Some(RunEvent::Finished {
                result: RunResult::Completed { .. }
            })
        ),
        "{last:?}"
    );
    let parts = all
        .iter()
        .filter(|event| matches!(event, RunEvent::Part { .. }));
    assert_eq!(parts.count(), 3, "the name, the password and the code");
    assert!(log.contains("account_login"), "{log}");
    assert_eq!(refused.unwrap_err().kind, crate::calls::Why::Request);
    let told = serde_json::to_string(&all).unwrap();
    for (what, said) in [("events", &told), ("log", &log)] {
        assert_eq!(secrets_in(said), [""; 0], "{what}: {said}");
        assert!(!said.contains("an answer"), "{what}: {said}");
    }
}
