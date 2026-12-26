// SPDX-License-Identifier: GPL-3.0-only

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};

use nvbase_jobs::{Event, Failure, Outcome, ProgressSink};
use raul_job::{ChangingEntry, Entry, Face, Faces, Job, JobSpec, Planned, Registry, Verdict};
use schemars::JsonSchema;
use serde_json::json;

use super::*;

/// Long enough for a run on a busy machine. No test waits for it unless it fails.
const SOON: Duration = Duration::from_secs(60);

#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct Req {
    /// How many steps it takes.
    steps: u64,
}

#[derive(Debug, Serialize, JsonSchema)]
struct Out {
    /// How many steps it took.
    steps: u64,
}

fn spec(name: &str, faces: Faces, changes: bool) -> JobSpec {
    JobSpec::of::<Req, Out>(&[name], "A made-up job.", "Runs under test.", "page")
        .changes(changes)
        .faces(faces)
        .finish()
        .unwrap()
}

/// Takes its steps, and between two of them it can stop. Without a number of steps it goes on until it is cancelled.
fn work(
    steps: u64,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Out, Failure> {
    let mut step = 0;
    while steps == 0 || step < steps {
        if cancel.is_cancelled() {
            return Outcome::Cancelled;
        }
        step += 1;
        progress.report(&Event::new("step", step, steps));
        if steps == 0 {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    Outcome::Completed(Out { steps })
}

fn reader(name: &str, faces: Faces) -> Arc<dyn Job> {
    Arc::new(Entry::new(
        spec(name, faces, false),
        |request: Req, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
            work(request.steps, progress, cancel)
        },
        |out| format!("{} steps", out.steps),
        |_| Verdict::Clean,
    ))
}

/// A job that changes something. `whole` is false while it is between two safe points.
fn writer(name: &str, whole: &Arc<AtomicBool>) -> Arc<dyn Job> {
    let whole = Arc::clone(whole);
    Arc::new(ChangingEntry::new(
        spec(name, Faces::ALL, true),
        |request: &Req, _: &mut dyn ProgressSink, _: &CancelToken| {
            Outcome::Completed(Planned {
                changes: vec![format!("take {} steps", request.steps)],
                data: request.steps,
            })
        },
        move |_: Req, steps: u64, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
            whole.store(false, Ordering::SeqCst);
            let ended = work(steps, progress, cancel);
            // What is half done is brought to its end before the job stops.
            std::thread::sleep(Duration::from_millis(50));
            whole.store(true, Ordering::SeqCst);
            ended
        },
        |out: &Out| format!("{} steps", out.steps),
        |_| Verdict::Clean,
    ))
}

fn calls_with(whole: &Arc<AtomicBool>) -> Arc<Calls> {
    let whole = Arc::clone(whole);
    Calls::new(move || {
        let jobs = vec![
            reader("look", Faces::ALL),
            reader("hidden", Faces::only(Face::Cli)),
            writer("write", &whole),
            writer("play", &whole),
        ];
        Ok(Runner::new(Arc::new(Registry::new(jobs, vec![]).unwrap())))
    })
}

fn calls() -> Arc<Calls> {
    calls_with(&Arc::default())
}

/// What the page sends, as the text of its message.
fn ask(text: &Value) -> Ask {
    serde_json::from_value(text.clone()).unwrap()
}

fn start(calls: &Arc<Calls>, message: &Value) -> Result<(String, Receiver<RunEvent>), Refused> {
    let (send, events) = channel();
    let id = calls.start(ask(message), move |event| send.send(event).unwrap())?;
    Ok((id, events))
}

/// Starts a job of the test with a plan, the way a page does it.
fn apply(calls: &Arc<Calls>, job: &str) -> (String, Receiver<RunEvent>) {
    let request = json!({"phase": "plan", "job": job, "request": {"steps": 0}});
    let (_, events) = start(calls, &request).unwrap();
    let RunResult::Planned { plan, .. } = end(&events) else {
        panic!("no plan");
    };
    // The page had it as JSON.
    let message = json!({"phase": "apply", "plan": plan});
    let (id, events) = start(calls, &message).unwrap();
    // It is at work once it says so.
    while !matches!(
        events.recv_timeout(SOON).unwrap(),
        RunEvent::Progress { .. }
    ) {}
    (id, events)
}

/// How the run ends, which is its last event.
fn end(events: &Receiver<RunEvent>) -> RunResult {
    loop {
        if let RunEvent::Finished { result } = events.recv_timeout(SOON).unwrap() {
            assert!(events.recv().is_err(), "an event after the end");
            return result;
        }
    }
}

#[test]
fn a_run_gives_its_events_in_order_and_its_end_last() {
    let calls = calls();
    let request = json!({"phase": "run", "job": "look", "request": {"steps": 5000}});
    let (id, events) = start(&calls, &request).unwrap();
    assert_eq!(id, "run-1");
    let events: Vec<RunEvent> = events.iter().collect();
    assert!(matches!(&events[0], RunEvent::Started { job, changes: false } if job == "look"));
    let steps: Vec<u64> = events
        .iter()
        .filter_map(|event| match event {
            RunEvent::Progress { done, .. } => Some(*done),
            _ => None,
        })
        .collect();
    assert!(
        steps.is_sorted() && steps.last() == Some(&5000),
        "{steps:?}"
    );
    assert_eq!(steps.len() + 2, events.len());
    let Some(RunEvent::Finished {
        result:
            RunResult::Completed {
                value,
                text,
                exit_code: 0,
            },
    }) = events.last()
    else {
        panic!("{events:?}");
    };
    assert_eq!(
        (value, text.as_str()),
        (&json!({"steps": 5000}), "5000 steps")
    );
    assert_eq!(calls.close(Instant::now()), Close::Now, "nothing is left");
}

#[test]
fn a_part_of_a_result_is_never_left_out_and_comes_after_the_progress_before_it() {
    let (send, events) = channel();
    let progress = |done| RunEvent::Progress {
        label: "s".to_owned(),
        done,
        total: 9,
    };
    let part = |line: &str| RunEvent::Part {
        text: line.to_owned(),
        value: json!(line),
    };
    for event in [
        progress(1),
        progress(2),
        progress(3),
        part("a"),
        part("b"),
        progress(4),
    ] {
        send.send(event).unwrap();
    }
    drop(send);
    let mut seen = Vec::new();
    pass_on(&events, |event| seen.push(event));
    let parts = seen.iter().position(|event| *event == part("a")).unwrap();
    assert_eq!(seen[parts - 1], progress(3), "{seen:?}");
    assert_eq!(seen[parts + 1..], [part("b"), progress(4)]);
}

#[test]
fn a_cancel_ends_the_run_that_it_names_and_an_unknown_one_nothing() {
    let calls = calls();
    let request = json!({"phase": "run", "job": "look", "request": {"steps": 0}});
    let (first, one) = start(&calls, &request).unwrap();
    let (second, two) = start(&calls, &request).unwrap();
    assert_ne!(first, second);
    calls.cancel("run-99");
    calls.cancel(&first);
    assert!(matches!(end(&one), RunResult::Cancelled { exit_code: 4 }));
    assert!(calls.state().live.contains_key(&second), "it goes on");
    calls.cancel(&second);
    assert!(matches!(end(&two), RunResult::Cancelled { .. }));
    calls.cancel(&second);
}

#[test]
fn what_the_runner_refuses_does_not_start_and_says_why() {
    let calls = calls();
    let refused = |message: Value| start(&calls, &message).unwrap_err();
    for (message, kind, says) in [
        (
            json!({"phase": "run", "job": "nope", "request": {}}),
            Why::Request,
            "no job `nope`",
        ),
        (
            json!({"phase": "run", "job": "hidden", "request": {}}),
            Why::Request,
            "no job `hidden`",
        ),
        (
            json!({"phase": "run", "job": "look", "request": {"file": "/x"}}),
            Why::Request,
            "file",
        ),
        (
            json!({"phase": "run", "job": "write", "request": {}}),
            Why::Request,
            "plan it",
        ),
        (
            json!({"phase": "plan", "job": "look", "request": {}}),
            Why::NoPlan,
            "no plan",
        ),
    ] {
        let refused = refused(message);
        assert_eq!(refused.kind, kind, "{refused:?}");
        assert!(refused.message.contains(says), "{refused:?}");
    }
    let sent = serde_json::to_value(Refused::from(StartError::NoPlan("x".to_owned()))).unwrap();
    assert_eq!(
        sent,
        json!({"kind": "no_plan", "message": "`x` has no plan"})
    );
    for other in [
        json!({}),
        json!({"phase": "run", "program": "/bin/sh"}),
        json!({"phase": "exec"}),
    ] {
        assert!(serde_json::from_value::<Ask>(other).is_err());
    }
    let broken = Calls::new(|| Err("made up".to_owned()));
    assert_eq!(broken.describe().unwrap_err().kind, Why::Unable);
}

#[test]
fn a_plan_that_a_page_made_up_is_not_applied() {
    let calls = calls();
    let plan = Plan::new("write", json!({"steps": 1}), vec![], json!(1));
    assert!(plan.is_intact(), "its token fits, and still");
    let message = json!({"phase": "apply", "plan": plan});
    let refused = start(&calls, &message).unwrap_err();
    assert_eq!(refused.kind, Why::Request);
    assert!(refused.message.contains("plan it again"), "{refused:?}");
    let request = json!({"phase": "plan", "job": "write", "request": {"steps": 1}});
    let (_, events) = start(&calls, &request).unwrap();
    let RunResult::Planned { plan, .. } = end(&events) else {
        panic!("no plan");
    };
    let message = json!({"phase": "apply", "plan": plan});
    let (_, events) = start(&calls, &message).unwrap();
    assert!(matches!(end(&events), RunResult::Completed { .. }));
}

#[test]
fn the_jobs_are_described_with_what_the_window_may_show() {
    let described = calls().describe().unwrap();
    assert_eq!(described["jobs"].as_array().unwrap().len(), 4);
}

#[test]
fn a_window_that_closes_waits_until_the_run_that_writes_is_at_a_safe_point() {
    let whole = Arc::new(AtomicBool::new(true));
    let calls = calls_with(&whole);
    let (_, events) = apply(&calls, "write");
    assert!(
        !whole.load(Ordering::SeqCst),
        "it is in the middle of its work"
    );
    let now = Instant::now();
    assert_eq!(calls.close(now), Close::Wait);
    assert_eq!(
        calls.close(now),
        Close::Patience,
        "asked twice, as a double click does"
    );
    let late = json!({"phase": "run", "job": "look", "request": {"steps": 1}});
    let refused = start(&calls, &late).unwrap_err();
    assert!(refused.message.contains("closing"), "{refused:?}");
    let mut said = Vec::new();
    calls.until_it_may_go(|text| said.push(text.to_owned()));
    assert!(whole.load(Ordering::SeqCst), "the window waited for it");
    assert!(matches!(end(&events), RunResult::Cancelled { .. }));
    assert!(said[0].contains("waiting for `raul write`"), "{said:?}");
    assert_eq!(calls.close(Instant::now()), Close::Now);
}

#[test]
fn a_run_that_does_not_stop_ends_with_the_program_when_it_is_asked_again_later() {
    let calls = calls();
    // A run that nobody can stop: its token is not the one of the job.
    let live = Live {
        job: "write".to_owned(),
        running: Running::new("write", true),
        cancel: CancelToken::new(),
        answers: None,
    };
    calls.state().live.insert("run-1".to_owned(), live);
    let now = Instant::now();
    assert_eq!(calls.close(now), Close::Wait);
    assert_eq!(calls.close(now + Duration::from_secs(5)), Close::Patience);
    assert!(!calls.state().has_let_go);
    assert_eq!(calls.close(now + Duration::from_secs(10)), Close::End);
    assert!(calls.state().has_let_go, "the log has its end");
}

#[test]
fn the_game_outlives_the_first_request_and_a_page_that_is_loaded_again() {
    let calls = calls();
    let (_, game) = apply(&calls, "play");
    let look = json!({"phase": "run", "job": "look", "request": {"steps": 0}});
    let (_, other) = start(&calls, &look).unwrap();
    calls.page_left();
    assert!(matches!(end(&other), RunResult::Cancelled { .. }));
    let now = Instant::now();
    assert_eq!(calls.close(now), Close::Wait);
    let plays = |calls: &Calls| {
        !calls
            .state()
            .live
            .values()
            .any(|run| run.cancel.is_cancelled())
    };
    assert!(plays(&calls), "the player still plays");
    assert_eq!(calls.close(now + Duration::from_secs(2)), Close::Patience);
    assert!(matches!(end(&game), RunResult::Cancelled { .. }));
    calls.until_it_may_go(|_| {});
}
