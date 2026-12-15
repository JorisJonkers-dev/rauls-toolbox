// SPDX-License-Identifier: GPL-3.0-only

//! Each request of the lab, end to end, on a store in a temporary folder.

mod common;

use common::{FakeEngine, NOW, lab, reply};
use nvdev_lab::LabError;
use nvdev_lab::driver::DriverError;
use nvdev_lab::policy::{Class, Destination};
use nvdev_lab::request::{FixtureGenerate, Reply, Request, RequestKind, Verdict};

fn fixture(name: &str) -> FixtureGenerate {
    FixtureGenerate {
        name: name.to_owned(),
        masters: vec!["Made Up.esm".to_owned()],
        master_flag: true,
        record_count: 7,
    }
}

#[test]
fn status_reports_the_requests_and_makes_no_run() {
    let (_dir, lab) = lab(None);
    let status = lab.status().unwrap();
    let names: Vec<_> = RequestKind::ALL.iter().map(|kind| kind.name()).collect();
    assert_eq!(status.requests, names);
    assert_eq!(status.runs, 0);
    assert!(!status.engine_configured);
    assert!(!status.game_data_configured);
    assert_eq!(lab.status().unwrap().runs, 0);
}

#[test]
fn a_generated_fixture_reads_back_and_is_listed_as_a_run() {
    let (_dir, lab) = lab(None);
    let result = lab.fixture_generate(&fixture("first")).unwrap();
    assert_eq!(result.handle, "fixtures/first.esp");
    assert_eq!(result.verdict, Verdict::Pass);
    assert!(result.is_master);
    assert_eq!(result.record_count, 7);
    assert_eq!(result.masters, ["Made Up.esm"]);
    let on_disk =
        std::fs::metadata(lab.store().sandbox().root().join("fixtures/first.esp")).unwrap();
    assert_eq!(on_disk.len(), result.bytes);

    let runs = lab.runs_list().unwrap().runs;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].run_id, result.run_id);
    assert_eq!(runs[0].kind, "fixture_generate");
    assert_eq!(runs[0].started_at, NOW);
    assert_eq!(runs[0].verdict, Verdict::Pass);
}

#[test]
fn a_fixture_is_never_overwritten() {
    let (_dir, lab) = lab(None);
    lab.fixture_generate(&fixture("once")).unwrap();
    assert!(matches!(
        lab.fixture_generate(&fixture("once")),
        Err(LabError::FixtureExists)
    ));
    assert_eq!(lab.runs_list().unwrap().runs.len(), 1);
}

#[test]
fn a_fixture_name_that_is_a_path_is_refused_and_writes_nothing() {
    let (dir, lab) = lab(None);
    assert!(matches!(
        lab.fixture_generate(&fixture("../escape")),
        Err(LabError::Invalid(_))
    ));
    assert_eq!(lab.runs_list().unwrap().runs.len(), 0);
    assert!(!dir.path().join("escape.esp").exists());
}

#[test]
fn engine_check_without_an_engine_is_unavailable() {
    let (_dir, lab) = lab(None);
    let result = lab.engine_check().unwrap();
    assert_eq!(result.verdict, Verdict::Unavailable);
    assert_eq!(result.missing_verbs.len(), 4);
    let (_dir, lab) = common::lab(Some(FakeEngine(Err(DriverError::NotStarted))));
    assert_eq!(lab.engine_check().unwrap().verdict, Verdict::Unavailable);
}

#[test]
fn engine_check_passes_when_every_verb_is_listed() {
    let engine = FakeEngine(Ok(reply(0, "describe\ncheck\nplay\nscene\n")));
    let (_dir, lab) = lab(Some(engine));
    let result = lab.engine_check().unwrap();
    assert_eq!(result.verdict, Verdict::Pass);
    assert_eq!(result.verbs, ["describe", "check", "play", "scene"]);
    assert_eq!(result.missing_verbs, [] as [String; 0]);
    assert_eq!(result.exit_code, Some(0));
    assert!(lab.status().unwrap().engine_configured);
}

#[test]
fn engine_check_fails_on_a_missing_verb_an_unknown_line_or_a_bad_exit() {
    for (exit, stdout) in [
        (0, "describe\ncheck\nplay\n"),
        (0, "describe\ncheck\nplay\nscene\nlaunch\n"),
        (1, "describe\ncheck\nplay\nscene\n"),
    ] {
        let (_dir, lab) = lab(Some(FakeEngine(Ok(reply(exit, stdout)))));
        assert_eq!(
            lab.engine_check().unwrap().verdict,
            Verdict::Fail,
            "{stdout}"
        );
    }
}

#[test]
fn handle_answers_every_kind_with_a_shareable_reply() {
    let (_dir, lab) = lab(None);
    let requests = [
        Request::Status,
        Request::RunsList,
        Request::FixtureGenerate(fixture("each")),
        Request::EngineCheck,
    ];
    assert_eq!(requests.len(), RequestKind::ALL.len());
    for request in requests {
        let reply = lab.handle(&request).unwrap();
        assert_eq!(reply.class(), Class::Shareable);
        let reply = reply.release(Destination::Remote).unwrap();
        let matches_kind = matches!(
            (request.kind(), &reply),
            (RequestKind::Status, Reply::Status(_))
                | (RequestKind::RunsList, Reply::RunsList(_))
                | (RequestKind::FixtureGenerate, Reply::Fixture(_))
                | (RequestKind::EngineCheck, Reply::EngineCheck(_))
        );
        assert!(matches_kind, "{request:?}");
    }
}
