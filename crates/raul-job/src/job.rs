// SPDX-License-Identifier: GPL-3.0-only

//! The `Job` trait and the typed entry that makes a job of any request and outcome type one.

use std::panic::{AssertUnwindSafe, catch_unwind};

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::exit::Verdict;
use crate::person::Person;
use crate::plan::{Plan, Planned};
use crate::spec::JobSpec;

/// What a job that completed returns, in the three forms a face needs.
#[derive(Debug, Clone, PartialEq)]
pub struct Done {
    /// The outcome as JSON: what `--json`, the tool result and the window's result carry.
    pub value: Value,
    /// The outcome as text for a person.
    pub text: String,
    /// What the job says about what it looked at.
    pub verdict: Verdict,
}

impl Done {
    /// What a plan looks like as the result of a run that only plans (`--dry-run`, or a tool that plans): its JSON is
    /// the plan, its text the lines of the changes, and it is clean, because to be planned is no problem.
    #[must_use]
    pub fn of_plan(plan: &Plan) -> Self {
        Self {
            value: serde_json::to_value(plan).unwrap_or_default(),
            text: plan.text(),
            verdict: Verdict::Clean,
        }
    }
}

/// How far a face takes a job: all the way, or as far as its plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Run the job: for a job that changes things, plan and then apply.
    Run,
    /// Plan the job and stop: what `--dry-run` and the plan tool of a tool server do.
    Plan,
}

/// Runs `job` as far as `phase` says, guarded against a panic. A [`Phase::Plan`] result is the plan as a [`Done`].
pub fn run_phase(
    job: &dyn Job,
    phase: Phase,
    request: Value,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Done, Failure> {
    match phase {
        Phase::Run => run_guarded(job, request, progress, cancel),
        Phase::Plan => {
            preview_guarded(job, request, progress, cancel).map(|plan| Done::of_plan(&plan))
        }
    }
}

/// A job in the registry. It has the uniform shape of `nvbase-jobs`: a request, progress, a cancel token and an
/// outcome.
pub trait Job: Send + Sync {
    /// The description of the job.
    fn spec(&self) -> &JobSpec;

    /// Runs the job. `request` is a JSON object that already passed [`crate::request_from_json`] or
    /// [`crate::request_from_args`]; the job reads it into its own request type.
    fn run(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure>;

    /// Whether the job has the two phases of a job that changes something: [`Job::plan`] and [`Job::apply`].
    fn plans(&self) -> bool {
        false
    }

    /// The first phase: reads and decides, and lists what the job would change. Changes nothing. `request` is as for
    /// [`Job::run`]. A job without the two phases refuses.
    fn plan(
        &self,
        _request: Value,
        _progress: &mut dyn ProgressSink,
        _cancel: &CancelToken,
    ) -> Outcome<Plan, Failure> {
        Outcome::Failed(Failure::refused("this job has no plan"))
    }

    /// The first phase for someone who only looks and applies nothing now. It is [`Job::plan`], and a job that takes a
    /// lock for its plan needs none for this.
    fn preview(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Plan, Failure> {
        self.plan(request, progress, cancel)
    }

    /// Asks `person` what `request` leaves open, and gives back the request with the answers in it. None when there is
    /// nothing to ask, which is so for most jobs.
    ///
    /// It is called before the first plan, and once more when that plan was refused, with the reason in `refused`.
    /// Whoever answers here gives the job what a request could have said at once, so a face without a person loses
    /// nothing.
    fn ask(
        &self,
        _request: &Value,
        _refused: Option<&Failure>,
        _person: &mut dyn Person,
        _cancel: &CancelToken,
    ) -> Outcome<Option<Value>, Failure> {
        Outcome::Completed(None)
    }

    /// The second phase: does what `plan` lists. A plan that is not intact, or is for another job, is refused
    /// before anything is done.
    fn apply(
        &self,
        _plan: Plan,
        _progress: &mut dyn ProgressSink,
        _cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        Outcome::Failed(Failure::refused("this job has nothing to apply"))
    }
}

/// What `run` returns, and an internal failure when it panics.
fn guarded<T>(run: impl FnOnce() -> Outcome<T, Failure>) -> Outcome<T, Failure> {
    catch_unwind(AssertUnwindSafe(run)).unwrap_or_else(|_| {
        Outcome::Failed(Failure::internal("the job stopped with an internal error"))
    })
}

/// Runs `job` and turns a panic into an internal failure, so no face ends on a fault of one job.
pub fn run_guarded(
    job: &dyn Job,
    request: Value,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Done, Failure> {
    guarded(|| job.run(request, progress, cancel))
}

/// Runs the first phase of `job` and turns a panic into an internal failure.
pub fn plan_guarded(
    job: &dyn Job,
    request: Value,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Plan, Failure> {
    guarded(|| job.plan(request, progress, cancel))
}

/// Runs the first phase of `job` for someone who only looks, and turns a panic into an internal failure.
pub fn preview_guarded(
    job: &dyn Job,
    request: Value,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Plan, Failure> {
    guarded(|| job.preview(request, progress, cancel))
}

/// Lets `job` ask `person`, and turns a panic into an internal failure.
pub fn ask_guarded(
    job: &dyn Job,
    request: &Value,
    refused: Option<&Failure>,
    person: &mut dyn Person,
    cancel: &CancelToken,
) -> Outcome<Option<Value>, Failure> {
    guarded(|| job.ask(request, refused, person, cancel))
}

/// Runs the second phase of `job` and turns a panic into an internal failure.
pub fn apply_guarded(
    job: &dyn Job,
    plan: Plan,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Done, Failure> {
    guarded(|| job.apply(plan, progress, cancel))
}

type RunFn<R, O> =
    dyn Fn(R, &mut dyn ProgressSink, &CancelToken) -> Outcome<O, Failure> + Send + Sync;

/// A job over a request type `R` and an outcome type `O`.
pub struct Entry<R, O> {
    spec: JobSpec,
    run: Box<RunFn<R, O>>,
    text: fn(&O) -> String,
    verdict: fn(&O) -> Verdict,
}

impl<R, O> Entry<R, O> {
    /// An entry that runs `run`, and shows an outcome with `text` and `verdict`.
    ///
    /// `run` is the job in the uniform shape. Its error type is anything that becomes a [`Failure`].
    pub fn new<E: Into<Failure>>(
        spec: JobSpec,
        run: impl Fn(R, &mut dyn ProgressSink, &CancelToken) -> Outcome<O, E> + Send + Sync + 'static,
        text: fn(&O) -> String,
        verdict: fn(&O) -> Verdict,
    ) -> Self {
        Self {
            spec,
            run: Box::new(move |request, progress, cancel| {
                run(request, progress, cancel).map_failed(Into::into)
            }),
            text,
            verdict,
        }
    }
}

impl<R, O> Job for Entry<R, O>
where
    R: DeserializeOwned + 'static,
    O: Serialize + 'static,
{
    fn spec(&self) -> &JobSpec {
        &self.spec
    }

    fn run(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        let request: R = match serde_json::from_value(request) {
            Ok(request) => request,
            Err(error) => {
                return Outcome::Failed(Failure::invalid(format!(
                    "the request does not fit: {error}"
                )));
            }
        };
        match (self.run)(request, progress, cancel) {
            Outcome::Completed(output) => match serde_json::to_value(&output) {
                Ok(value) => Outcome::Completed(Done {
                    value,
                    text: (self.text)(&output),
                    verdict: (self.verdict)(&output),
                }),
                Err(_) => {
                    Outcome::Failed(Failure::internal("the outcome cannot be written as JSON"))
                }
            },
            Outcome::Cancelled => Outcome::Cancelled,
            Outcome::Failed(failure) => Outcome::Failed(failure),
        }
    }
}

type PlanFn<R, P> =
    dyn Fn(&R, &mut dyn ProgressSink, &CancelToken) -> Outcome<Planned<P>, Failure> + Send + Sync;
type ApplyFn<R, P, O> =
    dyn Fn(R, P, &mut dyn ProgressSink, &CancelToken) -> Outcome<O, Failure> + Send + Sync;

/// A job that changes something, over a request `R`, the state of its plan `P` and an outcome `O`.
///
/// It has two phases. `plan` reads the request and lists what would change; it takes the request by reference so it
/// cannot consume what `apply` needs, and it changes nothing. `apply` takes the request and the state `plan` made.
/// [`Job::run`] is the two in a row, which is what the command line does without `--dry-run`.
pub struct ChangingEntry<R, P, O> {
    spec: JobSpec,
    plan: Box<PlanFn<R, P>>,
    apply: Box<ApplyFn<R, P, O>>,
    text: fn(&O) -> String,
    verdict: fn(&O) -> Verdict,
}

impl<R, P, O> ChangingEntry<R, P, O> {
    /// An entry with the two phases. Its spec must say `changes(true)`.
    pub fn new(
        spec: JobSpec,
        plan: impl Fn(&R, &mut dyn ProgressSink, &CancelToken) -> Outcome<Planned<P>, Failure>
        + Send
        + Sync
        + 'static,
        apply: impl Fn(R, P, &mut dyn ProgressSink, &CancelToken) -> Outcome<O, Failure>
        + Send
        + Sync
        + 'static,
        text: fn(&O) -> String,
        verdict: fn(&O) -> Verdict,
    ) -> Self {
        Self {
            spec,
            plan: Box::new(plan),
            apply: Box::new(apply),
            text,
            verdict,
        }
    }
}

fn read<T: DeserializeOwned>(value: Value, what: &str) -> Result<T, Failure> {
    serde_json::from_value(value)
        .map_err(|error| Failure::invalid(format!("the {what} does not fit: {error}")))
}

impl<R, P, O> Job for ChangingEntry<R, P, O>
where
    R: DeserializeOwned + 'static,
    P: Serialize + DeserializeOwned + 'static,
    O: Serialize + 'static,
{
    fn spec(&self) -> &JobSpec {
        &self.spec
    }

    fn plans(&self) -> bool {
        true
    }

    fn plan(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Plan, Failure> {
        let typed: R = match read(request.clone(), "request") {
            Ok(typed) => typed,
            Err(failure) => return Outcome::Failed(failure),
        };
        match (self.plan)(&typed, progress, cancel) {
            Outcome::Completed(planned) => match serde_json::to_value(&planned.data) {
                Ok(data) => {
                    Outcome::Completed(Plan::new(&self.spec.name, request, planned.changes, data))
                }
                Err(_) => Outcome::Failed(Failure::internal("the plan cannot be written as JSON")),
            },
            Outcome::Cancelled => Outcome::Cancelled,
            Outcome::Failed(failure) => Outcome::Failed(failure),
        }
    }

    fn apply(
        &self,
        plan: Plan,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        if plan.job != self.spec.name {
            return Outcome::Failed(Failure::refused(format!(
                "the plan is for `{}`, not for `{}`",
                plan.job, self.spec.name
            )));
        }
        if !plan.is_intact() {
            return Outcome::Failed(Failure::refused(
                "the plan was changed after it was made; make it again",
            ));
        }
        let (request, data) = match (read(plan.request, "request"), read(plan.data, "plan")) {
            (Ok(request), Ok(data)) => (request, data),
            (Err(failure), _) | (_, Err(failure)) => return Outcome::Failed(failure),
        };
        match (self.apply)(request, data, progress, cancel) {
            Outcome::Completed(output) => match serde_json::to_value(&output) {
                Ok(value) => Outcome::Completed(Done {
                    value,
                    text: (self.text)(&output),
                    verdict: (self.verdict)(&output),
                }),
                Err(_) => {
                    Outcome::Failed(Failure::internal("the outcome cannot be written as JSON"))
                }
            },
            Outcome::Cancelled => Outcome::Cancelled,
            Outcome::Failed(failure) => Outcome::Failed(failure),
        }
    }

    fn run(
        &self,
        request: Value,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Outcome<Done, Failure> {
        match self.plan(request, progress, cancel) {
            Outcome::Completed(plan) => self.apply(plan, progress, cancel),
            Outcome::Cancelled => Outcome::Cancelled,
            Outcome::Failed(failure) => Outcome::Failed(failure),
        }
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    use nvbase_jobs::Event;

    use super::*;
    use crate::spec::fixtures::{Demo, Out, demo_spec};

    /// A job that counts the folders it is given, reports one event per folder and honours cancel.
    pub fn demo_job() -> Entry<Demo, Out> {
        Entry::new(
            demo_spec(),
            |request: Demo, progress, cancel| {
                let total = request.folders.len() as u64;
                for (index, _) in request.folders.iter().enumerate() {
                    if cancel.is_cancelled() {
                        return Outcome::<Out, Failure>::Cancelled;
                    }
                    progress.report(&Event::new("counting", index as u64, total));
                }
                if request.name == "refuse" {
                    return Outcome::Failed(Failure::refused("told to refuse"));
                }
                assert_ne!(request.name, "panic", "made up");
                Outcome::Completed(Out {
                    found: u32::try_from(total).unwrap_or(u32::MAX),
                })
            },
            |out| format!("found {}", out.found),
            |out| {
                if out.found == 0 {
                    Verdict::Problem
                } else {
                    Verdict::Clean
                }
            },
        )
    }

    use std::sync::{Arc, Mutex};

    use schemars::JsonSchema;
    use serde::{Deserialize, Serialize};

    /// The request of the fake changing job.
    #[derive(Debug, Default, Deserialize, JsonSchema)]
    #[serde(default, deny_unknown_fields)]
    pub struct Move {
        /// The file to move.
        pub from: String,
        /// Where to move it.
        pub to: String,
    }

    /// What the fake job's plan keeps for `apply`.
    #[derive(Debug, Serialize, Deserialize)]
    pub struct MovePlan {
        pub from: String,
        pub to: String,
    }

    /// What the fake job did.
    #[derive(Debug, Serialize, JsonSchema)]
    pub struct Moved {
        /// How many files it moved.
        pub moved: u32,
    }

    /// A job that moves a file in a made-up file system, a list of names. `plan` refuses to move a file that is not
    /// there and changes nothing; `apply` moves it.
    pub fn changing_job(disk: &Arc<Mutex<Vec<String>>>) -> ChangingEntry<Move, MovePlan, Moved> {
        let spec =
            crate::JobSpec::of::<Move, Moved>(&["files", "move"], "Move a file.", "Moves.", "page")
                .changes(true)
                .finish()
                .unwrap();
        let (planning, applying) = (Arc::clone(disk), Arc::clone(disk));
        ChangingEntry::new(
            spec,
            move |request: &Move, progress, cancel| {
                if cancel.is_cancelled() {
                    return Outcome::Cancelled;
                }
                progress.report(&Event::new("planning", 0, 1));
                let files = planning.lock().unwrap();
                if !files.contains(&request.from) {
                    return Outcome::Failed(Failure::refused(format!("no file {}", request.from)));
                }
                Outcome::Completed(Planned {
                    changes: vec![format!("move {} to {}", request.from, request.to)],
                    data: MovePlan {
                        from: request.from.clone(),
                        to: request.to.clone(),
                    },
                })
            },
            move |request: Move, data: MovePlan, progress, cancel| {
                if cancel.is_cancelled() {
                    return Outcome::Cancelled;
                }
                progress.report(&Event::new("applying", 0, 1));
                assert_eq!(request.from, data.from, "the plan is for the request");
                assert_ne!(data.to, "panic", "made up");
                let mut files = applying.lock().unwrap();
                files.retain(|name| *name != data.from);
                files.push(data.to);
                Outcome::Completed(Moved { moved: 1 })
            },
            |out| format!("moved {}", out.moved),
            |_| Verdict::Clean,
        )
    }
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::Event;
    use serde_json::json;

    use super::fixtures::demo_job;
    use super::*;

    fn run(job: &dyn Job, request: Value) -> (Outcome<Done, Failure>, Vec<u64>) {
        let mut seen = Vec::new();
        let mut sink = |event: &Event| seen.push(event.done);
        let outcome = run_guarded(job, request, &mut sink, &CancelToken::new());
        (outcome, seen)
    }

    #[test]
    fn an_entry_reads_the_request_runs_and_gives_json_text_and_verdict() {
        let job = demo_job();
        let (outcome, seen) = run(&job, json!({"folders": ["a", "b"]}));
        assert_eq!(seen, [0, 1]);
        assert_eq!(
            outcome,
            Outcome::Completed(Done {
                value: json!({"found": 2}),
                text: "found 2".to_owned(),
                verdict: Verdict::Clean,
            })
        );
        let (outcome, _) = run(&job, json!({}));
        assert!(matches!(
            outcome,
            Outcome::Completed(Done {
                verdict: Verdict::Problem,
                ..
            })
        ));
    }

    #[test]
    fn a_request_of_the_wrong_shape_is_an_invalid_failure() {
        let (outcome, seen) = run(&demo_job(), json!({"count": "many"}));
        let Outcome::Failed(failure) = outcome else {
            panic!("{outcome:?}");
        };
        assert_eq!(failure.kind, nvbase_jobs::FailureKind::Invalid);
        assert!(
            failure.summary.starts_with("the request does not fit"),
            "{failure}"
        );
        assert_eq!(seen, Vec::<u64>::new());
    }

    #[test]
    fn cancel_and_failure_pass_through() {
        let job = demo_job();
        let token = CancelToken::new();
        token.cancel();
        let outcome = job.run(
            json!({"folders": ["a"]}),
            &mut nvbase_jobs::NoProgress,
            &token,
        );
        assert_eq!(outcome, Outcome::Cancelled);
        let (outcome, _) = run(&job, json!({"name": "refuse"}));
        assert_eq!(outcome, Outcome::Failed(Failure::refused("told to refuse")));
    }

    #[test]
    fn a_panic_is_an_internal_failure_and_not_a_crash() {
        let (outcome, _) = run(&demo_job(), json!({"name": "panic"}));
        assert_eq!(
            outcome,
            Outcome::Failed(Failure::internal("the job stopped with an internal error"))
        );
    }

    #[test]
    fn the_entry_exposes_its_spec() {
        assert_eq!(demo_job().spec().name, "demo_run");
    }

    #[test]
    fn an_error_type_that_converts_to_a_failure_is_mapped() {
        #[derive(Debug)]
        struct Mine;
        impl From<Mine> for Failure {
            fn from(_: Mine) -> Self {
                Failure::corrupt("mine")
            }
        }
        let entry: Entry<crate::spec::fixtures::Demo, crate::spec::fixtures::Out> = Entry::new(
            crate::spec::fixtures::demo_spec(),
            |_request, _progress, _cancel| {
                Outcome::<crate::spec::fixtures::Out, Mine>::Failed(Mine)
            },
            |_| String::new(),
            |_| Verdict::Clean,
        );
        let (outcome, _) = run(&entry, json!({}));
        assert_eq!(outcome, Outcome::Failed(Failure::corrupt("mine")));
    }

    #[test]
    fn an_outcome_that_cannot_be_written_as_json_is_an_internal_failure() {
        struct Bad;
        impl Serialize for Bad {
            fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom("no"))
            }
        }
        let entry: Entry<crate::spec::fixtures::Demo, Bad> = Entry::new(
            crate::spec::fixtures::demo_spec(),
            |_request, _progress, _cancel| Outcome::<Bad, Failure>::Completed(Bad),
            |_| String::new(),
            |_| Verdict::Clean,
        );
        let (outcome, _) = run(&entry, json!({}));
        assert_eq!(
            outcome,
            Outcome::Failed(Failure::internal("the outcome cannot be written as JSON"))
        );
    }

    mod changing {
        use std::sync::{Arc, Mutex};

        use nvbase_jobs::FailureKind;

        use super::super::fixtures::changing_job;
        use super::*;

        fn disk(names: &[&str]) -> Arc<Mutex<Vec<String>>> {
            Arc::new(Mutex::new(names.iter().map(|n| (*n).to_owned()).collect()))
        }

        fn files(disk: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
            disk.lock().unwrap().clone()
        }

        fn plan_of(job: &dyn Job, request: Value) -> Plan {
            let outcome = plan_guarded(
                job,
                request,
                &mut nvbase_jobs::NoProgress,
                &CancelToken::new(),
            );
            let Outcome::Completed(plan) = outcome else {
                panic!("{outcome:?}");
            };
            plan
        }

        #[test]
        fn the_plan_lists_what_would_change_and_changes_nothing() {
            let disk = disk(&["a"]);
            let job = changing_job(&disk);
            assert!(job.plans());
            let plan = plan_of(&job, json!({"from": "a", "to": "b"}));
            assert_eq!(plan.job, "files_move");
            assert_eq!(plan.changes, ["move a to b"]);
            assert_eq!(plan.data, json!({"from": "a", "to": "b"}));
            assert!(plan.is_intact());
            assert_eq!(files(&disk), ["a"], "planning changed nothing");
        }

        #[test]
        fn applying_the_plan_does_it_and_gives_the_outcome() {
            let disk = disk(&["a"]);
            let job = changing_job(&disk);
            let plan = plan_of(&job, json!({"from": "a", "to": "b"}));
            let outcome = apply_guarded(
                &job,
                plan,
                &mut nvbase_jobs::NoProgress,
                &CancelToken::new(),
            );
            assert_eq!(
                outcome,
                Outcome::Completed(Done {
                    value: json!({"moved": 1}),
                    text: "moved 1".to_owned(),
                    verdict: Verdict::Clean
                })
            );
            assert_eq!(files(&disk), ["b"]);
        }

        #[test]
        fn run_is_the_plan_and_then_the_apply_with_the_progress_of_both() {
            let disk = disk(&["a"]);
            let job = changing_job(&disk);
            let mut labels = Vec::new();
            let mut sink = |event: &Event| labels.push(event.label.clone());
            let outcome = run_guarded(
                &job,
                json!({"from": "a", "to": "b"}),
                &mut sink,
                &CancelToken::new(),
            );
            assert!(matches!(outcome, Outcome::Completed(_)));
            assert_eq!(labels, ["planning", "applying"]);
            assert_eq!(files(&disk), ["b"]);
        }

        #[test]
        fn a_plan_that_fails_stops_the_run_before_anything_is_applied() {
            let disk = disk(&["a"]);
            let job = changing_job(&disk);
            let outcome = run_guarded(
                &job,
                json!({"from": "zz", "to": "b"}),
                &mut nvbase_jobs::NoProgress,
                &CancelToken::new(),
            );
            assert_eq!(outcome, Outcome::Failed(Failure::refused("no file zz")));
            assert_eq!(files(&disk), ["a"]);
        }

        #[test]
        fn a_plan_that_was_edited_or_belongs_to_another_job_is_refused_and_nothing_is_done() {
            let disk = disk(&["a"]);
            let job = changing_job(&disk);
            let apply = |plan: Plan| {
                apply_guarded(
                    &job,
                    plan,
                    &mut nvbase_jobs::NoProgress,
                    &CancelToken::new(),
                )
            };
            let mut edited = plan_of(&job, json!({"from": "a", "to": "b"}));
            edited.changes.push("delete everything".to_owned());
            assert_eq!(
                apply(edited),
                Outcome::Failed(Failure::refused(
                    "the plan was changed after it was made; make it again"
                ))
            );
            let mut other = plan_of(&job, json!({"from": "a", "to": "b"}));
            other.job = "files_copy".to_owned();
            assert_eq!(
                apply(other),
                Outcome::Failed(Failure::refused(
                    "the plan is for `files_copy`, not for `files_move`"
                ))
            );
            assert_eq!(files(&disk), ["a"]);
        }

        #[test]
        fn a_plan_whose_state_does_not_fit_is_invalid_and_not_applied() {
            let disk = disk(&["a"]);
            let job = changing_job(&disk);
            let broken = Plan::new(
                "files_move",
                json!({"from": "a"}),
                vec![],
                json!({"from": 3}),
            );
            let Outcome::Failed(failure) = apply_guarded(
                &job,
                broken,
                &mut nvbase_jobs::NoProgress,
                &CancelToken::new(),
            ) else {
                panic!("did not fail");
            };
            assert_eq!(failure.kind, FailureKind::Invalid);
            assert!(
                failure.summary.starts_with("the plan does not fit"),
                "{failure}"
            );
            assert_eq!(files(&disk), ["a"]);
        }

        #[test]
        fn a_request_that_does_not_fit_is_invalid_in_the_plan_phase() {
            let job = changing_job(&disk(&[]));
            let outcome = plan_guarded(
                &job,
                json!({"from": 3}),
                &mut nvbase_jobs::NoProgress,
                &CancelToken::new(),
            );
            let Outcome::Failed(failure) = outcome else {
                panic!("did not fail");
            };
            assert_eq!(failure.kind, FailureKind::Invalid);
            assert!(
                failure.summary.starts_with("the request does not fit"),
                "{failure}"
            );
        }

        #[test]
        fn cancel_stops_either_phase() {
            let disk = disk(&["a"]);
            let job = changing_job(&disk);
            let token = CancelToken::new();
            token.cancel();
            let request = json!({"from": "a", "to": "b"});
            assert_eq!(
                plan_guarded(&job, request.clone(), &mut nvbase_jobs::NoProgress, &token),
                Outcome::Cancelled
            );
            let plan = plan_of(&job, request);
            assert_eq!(
                apply_guarded(&job, plan, &mut nvbase_jobs::NoProgress, &token),
                Outcome::Cancelled
            );
            assert_eq!(files(&disk), ["a"]);
        }

        #[test]
        fn a_panic_in_either_phase_is_an_internal_failure() {
            let disk = disk(&["a"]);
            let job = changing_job(&disk);
            let plan = plan_of(&job, json!({"from": "a", "to": "panic"}));
            let outcome = apply_guarded(
                &job,
                plan,
                &mut nvbase_jobs::NoProgress,
                &CancelToken::new(),
            );
            assert_eq!(
                outcome,
                Outcome::Failed(Failure::internal("the job stopped with an internal error"))
            );
        }

        #[test]
        fn a_phase_runs_the_job_all_the_way_or_stops_at_the_plan() {
            let disk = disk(&["a"]);
            let job = changing_job(&disk);
            let request = json!({"from": "a", "to": "b"});
            let planned = run_phase(
                &job,
                Phase::Plan,
                request.clone(),
                &mut nvbase_jobs::NoProgress,
                &CancelToken::new(),
            );
            let Outcome::Completed(done) = planned else {
                panic!("{planned:?}");
            };
            assert_eq!(done.text, "files move would change:\n  move a to b");
            assert_eq!(done.verdict, Verdict::Clean);
            assert_eq!(done.value["changes"], json!(["move a to b"]));
            assert_eq!(files(&disk), ["a"]);
            let ran = run_phase(
                &job,
                Phase::Run,
                request,
                &mut nvbase_jobs::NoProgress,
                &CancelToken::new(),
            );
            assert!(matches!(ran, Outcome::Completed(done) if done.text == "moved 1"));
            assert_eq!(files(&disk), ["b"]);
        }

        #[test]
        fn a_job_that_only_runs_has_no_plan_and_nothing_to_apply() {
            let job = demo_job();
            assert!(!job.plans());
            let plan = Plan::new("demo_run", json!({}), vec![], json!(null));
            assert_eq!(
                plan_guarded(
                    &job,
                    json!({}),
                    &mut nvbase_jobs::NoProgress,
                    &CancelToken::new()
                ),
                Outcome::Failed(Failure::refused("this job has no plan"))
            );
            assert_eq!(
                apply_guarded(
                    &job,
                    plan,
                    &mut nvbase_jobs::NoProgress,
                    &CancelToken::new()
                ),
                Outcome::Failed(Failure::refused("this job has nothing to apply"))
            );
        }
    }
}
