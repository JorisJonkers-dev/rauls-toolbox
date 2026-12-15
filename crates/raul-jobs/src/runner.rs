// SPDX-License-Identifier: GPL-3.0-only

//! The runner the window calls: one call per job, by name, with a JSON request, and a stream of events.
//!
//! A run happens on a thread of its own. The caller reads [`RunEvent`]s from the handle, one `started`, any number of
//! `progress` and one `finished`, and may call [`RunHandle::cancel`] at any time.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome};
use raul_job::{ArgError, ExitCode, Face, Registry, request_from_json, run_guarded};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

/// How a run ended, for the window.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum RunResult {
    /// The job finished.
    Completed {
        /// The outcome, as the job's outcome schema describes it.
        value: Value,
        /// The outcome as text for a person.
        text: String,
        /// The exit code the command line would give.
        exit_code: u8,
    },
    /// The job was cancelled.
    Cancelled {
        /// The exit code the command line would give.
        exit_code: u8,
    },
    /// The job failed.
    Failed {
        /// Why.
        failure: Failure,
        /// The exit code the command line would give.
        exit_code: u8,
    },
}

/// One event of a run.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum RunEvent {
    /// The job started.
    Started {
        /// The job's name.
        job: String,
        /// Whether the job changes anything on the machine.
        changes: bool,
    },
    /// The job made progress.
    Progress {
        /// What the job is doing.
        label: String,
        /// Units of work finished.
        done: u64,
        /// Units of work in total; zero when not known.
        total: u64,
    },
    /// The job ended. Always the last event.
    Finished {
        /// How it ended.
        result: RunResult,
    },
}

/// The JSON Schema of [`RunEvent`], for the window's TypeScript types.
#[must_use]
pub fn run_event_schema() -> Value {
    serde_json::to_value(schemars::schema_for!(RunEvent)).unwrap_or(Value::Null)
}

/// Why a run did not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartError {
    /// No job has this name, or the window does not show it.
    UnknownJob(String),
    /// The request does not fit the job's parameters.
    BadRequest(ArgError),
}

impl std::fmt::Display for StartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownJob(name) => write!(f, "no job `{name}` for the window"),
            Self::BadRequest(error) => write!(f, "the request is wrong: {error}"),
        }
    }
}

impl std::error::Error for StartError {}

/// A run in progress.
#[derive(Debug)]
pub struct RunHandle {
    events: Receiver<RunEvent>,
    cancel: CancelToken,
    thread: Option<JoinHandle<()>>,
}

impl RunHandle {
    /// The events of the run. The channel closes after `finished`.
    #[must_use]
    pub fn events(&self) -> &Receiver<RunEvent> {
        &self.events
    }

    /// Asks the job to stop at its next safe point.
    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    /// Waits for the run to end and returns every event that was not read yet.
    #[must_use]
    pub fn finish(mut self) -> Vec<RunEvent> {
        if let Some(thread) = self.thread.take() {
            // A panic of the job is turned into a failure inside the thread; the join cannot fail.
            let _ = thread.join();
        }
        self.events.try_iter().collect()
    }
}

/// Starts jobs of a registry for the window.
#[derive(Debug, Clone)]
pub struct Runner {
    registry: Arc<Registry>,
}

fn result_of(outcome: &Outcome<raul_job::Done, Failure>) -> RunResult {
    let exit_code = ExitCode::of_outcome(outcome).code();
    match outcome {
        Outcome::Completed(done) => RunResult::Completed {
            value: done.value.clone(),
            text: done.text.clone(),
            exit_code,
        },
        Outcome::Cancelled => RunResult::Cancelled { exit_code },
        Outcome::Failed(failure) => RunResult::Failed {
            failure: failure.clone(),
            exit_code,
        },
    }
}

fn send(events: &Sender<RunEvent>, event: RunEvent) {
    // The window may have dropped the handle; the job runs to its end all the same.
    let _ = events.send(event);
}

impl Runner {
    /// A runner over `registry`.
    #[must_use]
    pub fn new(registry: Arc<Registry>) -> Self {
        Self { registry }
    }

    /// Every spec the window shows, as the document `raul schema` prints.
    #[must_use]
    pub fn describe(&self) -> Value {
        self.registry.schema_document()
    }

    /// Starts the job `name` with `request` on a thread of its own.
    ///
    /// # Errors
    ///
    /// Fails when no job of this name is shown to the window, or the request names a parameter the window may not
    /// pass or leaves out a required one.
    pub fn start(&self, name: &str, request: &Value) -> Result<RunHandle, StartError> {
        let job = self
            .registry
            .by_name(name)
            .filter(|job| job.spec().faces.contains(Face::Window))
            .ok_or_else(|| StartError::UnknownJob(name.to_owned()))?
            .clone();
        let request =
            request_from_json(job.spec(), Face::Window, request).map_err(StartError::BadRequest)?;
        let (sender, events) = channel();
        let cancel = CancelToken::new();
        let token = cancel.clone();
        let thread = std::thread::spawn(move || {
            send(
                &sender,
                RunEvent::Started {
                    job: job.spec().name.clone(),
                    changes: job.spec().changes,
                },
            );
            let mut sink = |event: &Event| {
                send(
                    &sender,
                    RunEvent::Progress {
                        label: event.label.clone(),
                        done: event.done,
                        total: event.total,
                    },
                );
            };
            let outcome = run_guarded(job.as_ref(), request, &mut sink, &token);
            send(
                &sender,
                RunEvent::Finished {
                    result: result_of(&outcome),
                },
            );
        });
        Ok(RunHandle {
            events,
            cancel,
            thread: Some(thread),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    use nvbase_jobs::{FailureKind, ProgressSink};
    use raul_job::{Entry, Faces, Job, JobSpec, Verdict};
    use serde::Deserialize;
    use serde_json::json;

    use super::*;

    #[derive(Debug, Deserialize, JsonSchema)]
    #[serde(default, deny_unknown_fields)]
    struct Req {
        /// How the fake job behaves: `count`, `refuse`, `panic` or `wait`.
        mode: String,
        /// Only the command line may pass this.
        secret: String,
    }

    impl Default for Req {
        fn default() -> Self {
            Self {
                mode: "count".to_owned(),
                secret: String::new(),
            }
        }
    }

    #[derive(Debug, Serialize, JsonSchema)]
    struct Out {
        /// A made-up count.
        n: u32,
    }

    fn fake(name: &str, faces: Faces) -> Arc<dyn Job> {
        let spec = JobSpec::of::<Req, Out>(&[name], "A fake job.", "Runs under test.", "page")
            .param_faces("secret", Faces::only(Face::Cli))
            .faces(faces)
            .finish()
            .unwrap();
        Arc::new(Entry::new(
            spec,
            |request: Req, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
                assert_ne!(request.mode, "panic", "made up");
                if request.mode == "refuse" {
                    return Outcome::<Out, Failure>::Failed(Failure::refused("no"));
                }
                for step in 0..3 {
                    progress.report(&Event::new("step", step, 3));
                    if request.mode == "wait" {
                        while !cancel.is_cancelled() {
                            std::thread::sleep(Duration::from_millis(1));
                        }
                        return Outcome::Cancelled;
                    }
                }
                Outcome::Completed(Out { n: 3 })
            },
            |out| format!("n is {}", out.n),
            |_| Verdict::Clean,
        ))
    }

    fn runner() -> Runner {
        let jobs = vec![
            fake("count", Faces::ALL),
            fake("hidden", Faces::only(Face::Cli)),
        ];
        Runner::new(Arc::new(Registry::new(jobs, vec![]).unwrap()))
    }

    #[test]
    fn a_run_streams_started_progress_and_finished_in_order() {
        let handle = runner().start("count", &json!({})).unwrap();
        let events = handle.finish();
        assert_eq!(
            events,
            [
                RunEvent::Started {
                    job: "count".to_owned(),
                    changes: false
                },
                RunEvent::Progress {
                    label: "step".to_owned(),
                    done: 0,
                    total: 3
                },
                RunEvent::Progress {
                    label: "step".to_owned(),
                    done: 1,
                    total: 3
                },
                RunEvent::Progress {
                    label: "step".to_owned(),
                    done: 2,
                    total: 3
                },
                RunEvent::Finished {
                    result: RunResult::Completed {
                        value: json!({"n": 3}),
                        text: "n is 3".to_owned(),
                        exit_code: 0
                    }
                },
            ]
        );
    }

    #[test]
    fn a_failure_and_a_panic_end_the_stream_with_a_failed_result_and_the_exit_code() {
        for (mode, kind, code) in [
            ("refuse", FailureKind::Refused, 2),
            ("panic", FailureKind::Internal, 4),
        ] {
            let events = runner()
                .start("count", &json!({"mode": mode}))
                .unwrap()
                .finish();
            let Some(RunEvent::Finished {
                result: RunResult::Failed { failure, exit_code },
            }) = events.last()
            else {
                panic!("{events:?}");
            };
            assert_eq!(failure.kind, kind);
            assert_eq!(*exit_code, code);
        }
    }

    #[test]
    fn cancel_stops_a_waiting_job_and_the_last_event_says_cancelled() {
        let handle = runner().start("count", &json!({"mode": "wait"})).unwrap();
        let first = handle
            .events()
            .recv_timeout(Duration::from_secs(10))
            .unwrap();
        assert!(matches!(first, RunEvent::Started { .. }));
        let second = handle
            .events()
            .recv_timeout(Duration::from_secs(10))
            .unwrap();
        assert!(matches!(second, RunEvent::Progress { done: 0, .. }));
        handle.cancel();
        let events = handle.finish();
        assert_eq!(
            events.last(),
            Some(&RunEvent::Finished {
                result: RunResult::Cancelled { exit_code: 4 }
            })
        );
    }

    #[test]
    fn the_channel_closes_after_finished() {
        let handle = runner().start("count", &json!({})).unwrap();
        let mut last = None;
        loop {
            match handle.events().recv_timeout(Duration::from_secs(10)) {
                Ok(event) => last = Some(event),
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => panic!("the stream did not end"),
            }
        }
        assert!(matches!(last, Some(RunEvent::Finished { .. })));
    }

    #[test]
    fn an_unknown_job_or_one_the_window_does_not_show_does_not_start() {
        let error = runner().start("nope", &json!({})).unwrap_err();
        assert_eq!(error, StartError::UnknownJob("nope".to_owned()));
        assert_eq!(error.to_string(), "no job `nope` for the window");
        assert_eq!(
            runner().start("hidden", &json!({})).unwrap_err(),
            StartError::UnknownJob("hidden".to_owned())
        );
    }

    #[test]
    fn a_parameter_the_window_may_not_pass_does_not_start_the_job() {
        let error = runner()
            .start("count", &json!({"secret": "x"}))
            .unwrap_err();
        assert!(
            matches!(&error, StartError::BadRequest(ArgError::NotForFace { param, face: Face::Window }) if param == "secret")
        );
        assert_eq!(
            error.to_string(),
            "the request is wrong: `secret` cannot be given on the window"
        );
        let error = runner().start("count", &json!(3)).unwrap_err();
        assert_eq!(error, StartError::BadRequest(ArgError::NotAnObject));
    }

    #[test]
    fn describe_and_the_event_schema_are_documents_for_the_window() {
        let document = runner().describe();
        assert_eq!(document["jobs"].as_array().unwrap().len(), 2);
        let schema = run_event_schema();
        let text = schema.to_string();
        assert!(
            text.contains("started") && text.contains("progress") && text.contains("finished"),
            "{text}"
        );
    }

    #[test]
    fn a_dropped_handle_does_not_stop_the_job() {
        let handle = runner().start("count", &json!({})).unwrap();
        drop(handle);
    }
}
