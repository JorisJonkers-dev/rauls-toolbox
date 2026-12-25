// SPDX-License-Identifier: GPL-3.0-only

//! The canary test of rule 1 (LEGAL.md): bytes of a game file never leave the lab.
//!
//! A made-up "game file", a made-up engine answer and made-up request parameters all carry a
//! canary string. After every request has run, the canary must be in no result, no error
//! message and no file of the store.

mod common;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use common::{FakeEngine, lab};
use nvbase_jobs::{CancelToken, NoProgress, Outcome};
use nvdev_lab::driver::EngineReply;
use nvdev_lab::jobs::jobs;
use nvdev_lab::policy::Destination;
use nvdev_lab::request::{FixtureGenerate, Request};
use nvdev_lab::{Lab, LabConfig};
use serde_json::json;

/// A string no real file holds.
const CANARY: &str = "CANARY-7f3a-made-up-asset-bytes";

fn files_below(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_below(&path, found);
        } else {
            found.push(path);
        }
    }
}

fn holds_canary(bytes: &[u8]) -> bool {
    bytes
        .windows(CANARY.len())
        .any(|window| window == CANARY.as_bytes())
}

/// An engine that prints the canary everywhere it can.
fn talking_engine() -> FakeEngine {
    FakeEngine(Ok(EngineReply {
        exit_code: Some(0),
        stdout: format!("describe\n{CANARY}\ncheck {CANARY}\nplay\nscene\n"),
        stderr: format!("loaded asset: {CANARY}\n"),
    }))
}

#[test]
fn the_canary_reaches_no_answer_of_a_job() {
    let dir = tempfile::tempdir().unwrap();
    // The folders of the store and of the game hold the canary too: no job says where they are.
    let store = dir.path().join(CANARY);
    let open = move |_| {
        let mut config = LabConfig::from_settings(None, None, |key| match key {
            "RAUL_LAB_STORE" => Some(store.clone().into()),
            "NVENGINE_GAME_DATA" => Some(format!("/{CANARY}/game").into()),
            _ => None,
        })?;
        config.engine = Some(Box::new(talking_engine()));
        Lab::open(config)
    };
    let jobs = jobs(Destination::Remote, open).unwrap();
    let run = |name: &str, request| {
        let job = jobs.iter().find(|job| job.spec().name == name).unwrap();
        match job.run(request, &mut NoProgress, &CancelToken::new()) {
            Outcome::Completed(done) => format!("{}\n{}", done.value, done.text),
            other => format!("{other:?}"),
        }
    };
    let answers = [
        run("lab_status", json!({})),
        run("lab_fixture_generate", json!({"name": "plain"})),
        run("lab_fixture_generate", json!({"name": CANARY})),
        run(
            "lab_fixture_generate",
            json!({"name": "a", "master": [format!("../{CANARY}.esm")]}),
        ),
        run("lab_engine_check", json!({})),
        run("lab_runs_list", json!({})),
    ];
    assert!(
        answers[0].contains("game data configured: yes"),
        "{answers:?}"
    );
    assert!(answers[4].contains("missing verbs: check"), "{answers:?}");
    for answer in answers {
        assert!(!answer.contains(CANARY), "{answer}");
    }
}

#[test]
fn the_canary_reaches_no_result_no_error_and_no_stored_file() {
    let (dir, lab) = lab(Some(talking_engine()));

    // A fake game folder next to the store, with the canary in a fake plugin.
    let game = dir.path().join("game/Data");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("Fake.esm"), format!("TES4{CANARY}")).unwrap();

    let fixture = |name: &str, masters: Vec<String>| {
        Request::FixtureGenerate(FixtureGenerate {
            name: name.to_owned(),
            masters,
            ..FixtureGenerate::default()
        })
    };
    let requests = [
        Request::Status,
        fixture("plain", vec!["Made Up.esm".to_owned()]),
        // Parameters that try to carry the canary, or to point at the fake game file.
        fixture(CANARY, Vec::new()),
        fixture("../game/Data/Fake", Vec::new()),
        fixture("masters", vec![format!("../game/Data/{CANARY}.esm")]),
        Request::EngineCheck,
        Request::RunsList,
        Request::Status,
    ];

    let mut output = String::new();
    for request in &requests {
        match lab.handle(request) {
            Ok(reply) => {
                writeln!(output, "{reply:?}").unwrap();
                let reply = reply.release(Destination::Remote).unwrap();
                output.push_str(&serde_json::to_string(&reply).unwrap());
                writeln!(output, "{reply:?}").unwrap();
            }
            Err(error) => writeln!(output, "{error}\n{error:?}").unwrap(),
        }
    }
    assert!(output.contains("engine_check"), "the requests did run");
    assert!(!holds_canary(output.as_bytes()), "{output}");

    let mut stored = Vec::new();
    files_below(lab.store().sandbox().root(), &mut stored);
    assert!(
        stored.len() >= 5,
        "runs and a fixture are stored: {stored:?}"
    );
    for path in stored {
        assert!(
            !holds_canary(&std::fs::read(&path).unwrap()),
            "{}",
            path.display()
        );
    }

    // The fake game file is untouched, and the check above can find a canary at all.
    assert!(holds_canary(&std::fs::read(game.join("Fake.esm")).unwrap()));
}
