// SPDX-License-Identifier: GPL-3.0-only

//! The runner the window calls: one call per job, by name, with a JSON request, and a stream of events.
//!
//! A run happens on a thread of its own. The caller reads [`RunEvent`]s from the handle, one `started`, any number of
//! `progress` and `part`, and one `finished`, and may call [`RunHandle::cancel`] at any time.
//!
//! A job that changes something is two runs: [`Runner::plan`], which ends with the plan to show, and after a yes
//! [`Runner::apply`] with that plan.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, Part, ProgressSink};
use raul_job::{
    ArgError, Done, ExitCode, Face, Job, Plan, Registry, apply_guarded, plan_guarded,
    request_from_json, run_guarded,
};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

use crate::BuildError;
use crate::account::{self, Answers, TypedKey};
use crate::env::Env;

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
    /// The job was planned and nothing was changed: what a run of [`Runner::plan`] ends with.
    Planned {
        /// The plan, to give back to [`Runner::apply`] as it is.
        plan: Plan,
        /// The plan as text for a person.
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
    /// The job has a part of its result already, such as a line of a log that it follows. What the job finishes with
    /// does not repeat it.
    Part {
        /// The part as the command line prints it.
        text: String,
        /// The part as `--json` prints it.
        value: Value,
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
    /// The job changes nothing, so it has no plan.
    NoPlan(String),
    /// The job changes something, and has a plan to show first.
    NeedsPlan(String),
}

impl std::fmt::Display for StartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownJob(name) => write!(f, "no job `{name}` for the window"),
            Self::BadRequest(error) => write!(f, "the request is wrong: {error}"),
            Self::NoPlan(name) => write!(f, "`{name}` has no plan"),
            Self::NeedsPlan(name) => write!(f, "`{name}` changes something: plan it, then apply"),
        }
    }
}

impl std::error::Error for StartError {}

/// A run in progress.
#[derive(Debug)]
pub struct RunHandle {
    job: String,
    events: Receiver<RunEvent>,
    cancel: CancelToken,
    writes: bool,
    thread: Option<JoinHandle<()>>,
}

impl RunHandle {
    /// The events of the run. The channel closes after `finished`.
    #[must_use]
    pub fn events(&self) -> &Receiver<RunEvent> {
        &self.events
    }

    /// The name of the job.
    #[must_use]
    pub fn job(&self) -> &str {
        &self.job
    }

    /// Asks the job to stop at its next safe point.
    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    /// What asks the job to stop, for a caller that reads the events on another thread.
    #[must_use]
    pub fn cancel_token(&self) -> CancelToken {
        self.cancel.clone()
    }

    /// Whether this run may change something. One that only plans does not, whatever its job does later.
    #[must_use]
    pub fn writes(&self) -> bool {
        self.writes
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
    /// What the jobs need of the machine. None for jobs that a test made up.
    env: Option<Env>,
}

/// How a run ended that did the work of its job.
fn done(outcome: Outcome<Done, Failure>) -> RunResult {
    let exit_code = ExitCode::of_outcome(&outcome).code();
    match outcome {
        Outcome::Completed(done) => RunResult::Completed {
            value: done.value,
            text: done.text,
            exit_code,
        },
        Outcome::Cancelled => RunResult::Cancelled { exit_code },
        Outcome::Failed(failure) => RunResult::Failed { failure, exit_code },
    }
}

/// How a run ended that only planned.
fn planned(outcome: Outcome<Plan, Failure>) -> RunResult {
    match outcome {
        Outcome::Completed(plan) => RunResult::Planned {
            text: plan.text(),
            plan,
            exit_code: ExitCode::Ok.code(),
        },
        Outcome::Cancelled => done(Outcome::Cancelled),
        Outcome::Failed(failure) => done(Outcome::Failed(failure)),
    }
}

/// The events of one run.
struct Events(Sender<RunEvent>);

impl Events {
    fn send(&self, event: RunEvent) {
        // The window may have dropped the handle; the job runs to its end all the same.
        let _ = self.0.send(event);
    }
}

impl ProgressSink for Events {
    fn report(&mut self, event: &Event) {
        self.send(RunEvent::Progress {
            label: event.label.clone(),
            done: event.done,
            total: event.total,
        });
    }

    fn part(&mut self, part: Part<'_>) {
        self.send(RunEvent::Part {
            text: part.text.to_owned(),
            // A part is one JSON value by contract. Should it not be, its words are not lost.
            value: serde_json::from_str(part.json)
                .unwrap_or_else(|_| Value::String(part.json.to_owned())),
        });
    }
}

impl Runner {
    /// A runner over `registry`.
    #[must_use]
    pub fn new(registry: Arc<Registry>) -> Self {
        Self {
            registry,
            env: None,
        }
    }

    /// A runner over every job of the player's build, on `env`.
    ///
    /// # Errors
    ///
    /// Fails as [`crate::registry`] does.
    pub fn over(env: &Env) -> Result<Self, BuildError> {
        Ok(Self {
            registry: Arc::new(crate::registry(env)?),
            env: Some(env.clone()),
        })
    }

    /// Every spec the window shows, as the document `raul schema` prints.
    #[must_use]
    pub fn describe(&self) -> Value {
        self.registry.schema_document()
    }

    fn job(&self, name: &str) -> Result<Arc<dyn Job>, StartError> {
        self.registry
            .by_name(name)
            .filter(|job| job.spec().faces.contains(Face::Window))
            .cloned()
            .ok_or_else(|| StartError::UnknownJob(name.to_owned()))
    }

    /// Starts the job `name` with `request` on a thread of its own.
    ///
    /// # Errors
    ///
    /// Fails when no job of this name is shown to the window, when the request names a parameter the window may not
    /// pass or leaves out a required one, and when the job has a plan that must be shown first.
    pub fn start(&self, name: &str, request: &Value) -> Result<RunHandle, StartError> {
        let job = self.job(name)?;
        if job.plans() {
            return Err(StartError::NeedsPlan(name.to_owned()));
        }
        let request = fitting(job.as_ref(), request)?;
        let writes = job.spec().changes;
        Ok(spawn(job, writes, move |job, progress, cancel| {
            done(run_guarded(job, request, progress, cancel))
        }))
    }

    /// Starts the first phase of the job `name`, which changes nothing. Its result is the plan.
    ///
    /// # Errors
    ///
    /// Fails as [`Runner::start`] does, and when the job has no plan.
    pub fn plan(&self, name: &str, request: &Value) -> Result<RunHandle, StartError> {
        let job = self.job(name)?;
        if !job.plans() {
            return Err(StartError::NoPlan(name.to_owned()));
        }
        let request = fitting(job.as_ref(), request)?;
        Ok(spawn(job, false, move |job, progress, cancel| {
            planned(plan_guarded(job, request, progress, cancel))
        }))
    }

    /// Starts the second phase: does what `plan`, the result of an earlier [`Runner::plan`], lists. The job refuses a
    /// plan that was changed or is out of date.
    ///
    /// # Errors
    ///
    /// Fails when the job of the plan is not shown to the window.
    pub fn apply(&self, plan: Plan) -> Result<RunHandle, StartError> {
        let job = self.job(&plan.job)?;
        let writes = job.spec().changes;
        Ok(spawn(job, writes, move |job, progress, cancel| {
            done(apply_guarded(job, plan, progress, cancel))
        }))
    }

    /// Saves the key of Nexus Mods that the player typed into the window, as `raul account nexus-key set` does with the one
    /// from standard input. A request may be kept, shown and logged, so the key is in none: it is only handed over here.
    ///
    /// # Errors
    ///
    /// Fails when this runner is over jobs without a machine ([`Runner::new`]).
    pub fn save_nexus_key(&self, key: TypedKey) -> Result<RunHandle, StartError> {
        let env = self.env.as_ref();
        let job = env.and_then(|env| account::set_typed(env, key).ok());
        let job = job.ok_or_else(|| StartError::UnknownJob("account_nexus_key_set".to_owned()))?;
        Ok(spawn(job, true, |job, progress, cancel| {
            let request = Value::Object(serde_json::Map::new());
            done(run_guarded(job, request, progress, cancel))
        }))
    }

    /// Signs the player in to a store, as `raul account login` does with the same `request`. What the store asks comes as
    /// parts of the result, and what the player types to it goes into the second value: never into a request, which may be
    /// kept, shown and logged.
    ///
    /// # Errors
    ///
    /// Fails when the request does not fit, or when this runner is over jobs without a machine ([`Runner::new`]).
    pub fn sign_in(&self, request: &Value) -> Result<(RunHandle, Answers), StartError> {
        let env = self.env.as_ref();
        let job = env.and_then(|env| account::login_for_window(env).ok());
        let (job, answers) =
            job.ok_or_else(|| StartError::UnknownJob("account_login".to_owned()))?;
        let request = fitting(job.as_ref(), request)?;
        let handle = spawn(job, true, |job, progress, cancel| {
            done(run_guarded(job, request, progress, cancel))
        });
        Ok((handle, answers))
    }
}

/// `request` as the job reads it, when the window may give it.
fn fitting(job: &dyn Job, request: &Value) -> Result<Value, StartError> {
    request_from_json(job.spec(), Face::Window, request).map_err(StartError::BadRequest)
}

/// Does `work` with `job` on a thread of its own and sends its events. `writes` says whether it may change something.
fn spawn(
    job: Arc<dyn Job>,
    writes: bool,
    work: impl FnOnce(&dyn Job, &mut dyn ProgressSink, &CancelToken) -> RunResult + Send + 'static,
) -> RunHandle {
    let (sender, events) = channel();
    let cancel = CancelToken::new();
    let token = cancel.clone();
    let name = job.spec().name.clone();
    let thread = std::thread::spawn(move || {
        let mut events = Events(sender);
        events.send(RunEvent::Started {
            job: job.spec().name.clone(),
            changes: job.spec().changes,
        });
        let result = work(job.as_ref(), &mut events, &token);
        events.send(RunEvent::Finished { result });
    });
    RunHandle {
        job: name,
        events,
        cancel,
        writes,
        thread: Some(thread),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    use nvbase_jobs::FailureKind;
    use raul_job::{Entry, Faces, JobSpec, Verdict};
    use serde::Deserialize;
    use serde_json::json;

    use super::*;

    #[derive(Debug, Deserialize, JsonSchema)]
    #[serde(default, deny_unknown_fields)]
    struct Req {
        /// How the fake job behaves: `count`, `follow`, `refuse`, `panic` or `wait`.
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
                if request.mode == "follow" {
                    let json = r#"{"line":1}"#;
                    progress.part(Part { text: "one", json });
                    let json = "not json";
                    progress.part(Part { text: "two", json });
                    return Outcome::Completed(Out { n: 0 });
                }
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
        // As a caller does that has given the handle to another thread.
        handle.cancel_token().cancel();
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
        assert!(!handle.writes());
        drop(handle);
    }

    #[test]
    fn a_part_of_a_result_comes_as_text_and_as_value_before_the_end() {
        let events = runner().start("count", &json!({"mode": "follow"}));
        let events = events.unwrap().finish();
        let part = |text: &str, value| RunEvent::Part {
            text: text.to_owned(),
            value,
        };
        assert_eq!(
            events[1..3],
            [
                part("one", json!({"line": 1})),
                part("two", json!("not json"))
            ]
        );
        assert!(matches!(events[3], RunEvent::Finished { .. }));
    }

    #[test]
    fn a_job_that_changes_something_is_planned_first_and_applied_from_its_plan() {
        use crate::on_instance::tests::{World, add, env};
        let world = Arc::new(World::default());
        let group = (vec!["lines".to_owned()], "Lines.".to_owned());
        let job = add(&env(&world, "one"), &world);
        let registry = Registry::new(vec![job, fake("count", Faces::ALL)], vec![group]).unwrap();
        let runner = Runner::new(Arc::new(registry));
        let request = json!({"line": "a"});
        let start = runner.start("lines_add", &request).unwrap_err();
        assert_eq!(start, StartError::NeedsPlan("lines_add".to_owned()));
        assert!(start.to_string().contains("plan it, then apply"));
        let result = |handle: RunHandle| match handle.finish().pop() {
            Some(RunEvent::Finished { result }) => result,
            other => panic!("did not finish: {other:?}"),
        };
        let planning = runner.plan("lines_add", &request).unwrap();
        assert!(!planning.writes(), "a plan changes nothing");
        let RunResult::Planned {
            plan,
            text,
            exit_code: 0,
        } = result(planning)
        else {
            panic!("no plan");
        };
        assert_eq!(text, "lines add would change:\n  add a to one");
        // The window has the plan as JSON between the two calls.
        let kept = serde_json::to_string(&plan).unwrap();
        let plan: Plan = serde_json::from_str(&kept).unwrap();
        let applying = runner.apply(plan.clone()).unwrap();
        assert!(applying.writes());
        let applied = result(applying);
        assert!(
            matches!(&applied, RunResult::Completed { value, .. } if *value == json!({"lines": 1})),
            "{applied:?}"
        );
        // The same plan again: there is a line more now.
        let again = result(runner.apply(plan).unwrap());
        let RunResult::Failed { failure, exit_code } = again else {
            panic!("not refused: {again:?}");
        };
        assert!(failure.summary.contains("out of date") && exit_code == 2);
    }

    #[test]
    fn a_plan_is_only_for_a_job_that_has_one_and_that_the_window_shows() {
        let error = runner().plan("count", &json!({})).unwrap_err();
        assert_eq!(error, StartError::NoPlan("count".to_owned()));
        assert_eq!(error.to_string(), "`count` has no plan");
        let hidden = Plan::new("hidden", json!({}), vec![], json!(null));
        let error = runner().apply(hidden).unwrap_err();
        assert_eq!(error, StartError::UnknownJob("hidden".to_owned()));
    }

    #[test]
    fn the_schema_of_the_events_describes_a_part_and_a_plan() {
        let schema = run_event_schema().to_string();
        assert!(schema.contains(r#""const":"part""#), "{schema}");
        assert!(schema.contains(r#""const":"planned""#), "{schema}");
        assert!(schema.contains(r#""token""#), "{schema}");
    }
}
