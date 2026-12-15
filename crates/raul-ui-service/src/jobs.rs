// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! Running a command line as a job: its events go to a sink, or straight into the job table.
//!
//! A command that streams (`raul setup --json` prints one event per line) feeds the table while it runs. A
//! command that prints one report at the end gets a final record instead: `Started`, a log line, `Finished`. In
//! both cases the job is in the table from its start to its end, and a late or missing event cannot leave it
//! running.

use crate::exec::{CancelHandle, Exec, Output};
use crate::registry::Action;
use crate::service::{CliService, ServiceError, cause_of, repro};
use crate::wiring::outcome_of;
use raul_ui_model::error::{ExitClass, ViewError};
use raul_ui_model::job::{JobError, JobEvent, JobId, JobTable, Outcome};
use raul_ui_model::setup::{parse_line, to_job_event};

/// What to run as a job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobSpec {
    /// The job's id, chosen by the caller.
    pub id: JobId,
    /// The command.
    pub action: Action,
    /// The words after the command, before `--json` (a typed request's `args()`).
    pub args: Vec<String>,
    /// Whether the job writes to the Instance. Only a writing job is refused while another writes.
    pub writes: bool,
    /// Whether the command only plans (`--dry-run`): a successful run ends as a dry run.
    pub dry_run: bool,
    /// Whether Cancel is offered ([`Action::cancellable_run`] for the runs that can be stopped).
    pub cancellable: bool,
    /// The complete arguments of a second command (its name, words and flags), run right after the first one when it
    /// succeeded, as one job: the setup
    /// wizard's Instance step makes the Instance and its default profile that way.
    pub then: Option<Vec<String>>,
}

impl JobSpec {
    /// A job of `action` with its arguments.
    pub fn new(id: JobId, action: Action, args: Vec<String>) -> Self {
        let cancellable = action.cancellable_run(&args);
        Self {
            id,
            action,
            args,
            writes: false,
            dry_run: false,
            cancellable,
            then: None,
        }
    }

    /// Marks the job as one that runs `args` after its own command, as one job.
    #[must_use]
    pub fn then(mut self, args: Vec<String>) -> Self {
        self.then = Some(args);
        self
    }

    /// Marks the job as one that writes to the Instance.
    #[must_use]
    pub fn writing(mut self) -> Self {
        self.writes = true;
        self
    }

    /// Marks the job as a dry run. A dry run is not offered Cancel.
    #[must_use]
    pub fn dry(mut self) -> Self {
        self.dry_run = true;
        self.cancellable = false;
        self
    }
}

/// Keeps the events of one job well formed: `Started` first, and a `Finished` at the end whatever the command
/// printed.
pub(crate) struct Feed<'a> {
    spec: &'a JobSpec,
    sink: &'a mut dyn FnMut(JobEvent),
    started: bool,
    pub(crate) finished: bool,
    streamed: bool,
    /// The `Finished` the command reported in its stream, kept back ([`Feed::stream`]) while a second one may
    /// still sign the job off.
    held: Option<JobEvent>,
    last_seq: u64,
}

impl<'a> Feed<'a> {
    /// A feed of the events of `spec` into `sink`, before anything was sent.
    pub(crate) fn new(spec: &'a JobSpec, sink: &'a mut dyn FnMut(JobEvent)) -> Self {
        Self {
            spec,
            sink,
            started: false,
            finished: false,
            streamed: false,
            held: None,
            last_seq: 0,
        }
    }

    pub(crate) fn start(&mut self) {
        if !self.started {
            self.started = true;
            (self.sink)(JobEvent::Started {
                id: self.spec.id,
                op: self.spec.action.command().to_owned(),
                writes: self.spec.writes,
                cancellable: self.spec.cancellable,
            });
        }
    }

    pub(crate) fn emit(&mut self, event: JobEvent) {
        match &event {
            JobEvent::Started { .. } => {
                if self.started {
                    return;
                }
                self.started = true;
            }
            JobEvent::Progress { seq, .. } | JobEvent::Log { seq, .. } => {
                self.start();
                self.last_seq = self.last_seq.max(*seq);
            }
            JobEvent::Finished { seq, .. } => {
                self.start();
                self.last_seq = self.last_seq.max(*seq);
                self.finished = true;
            }
        }
        (self.sink)(event);
    }

    /// Lets one line of a stream in, when it is an event: the line a streaming direct job reports, read as the line a
    /// command printed would be.
    pub(crate) fn stream_line(&mut self, line: &str) {
        if let Some(event) = line_event(self.spec, line) {
            self.streamed = true;
            self.stream(event);
        }
    }

    pub(crate) fn next_seq(&mut self) -> u64 {
        self.last_seq += 1;
        self.last_seq
    }

    /// Lets a command's streamed event in. The `Finished` of a first command that has a second one is held
    /// back: that second one signs the job off, or, when it never runs, the held one does.
    fn stream(&mut self, event: JobEvent) {
        if self.spec.then.is_some() && matches!(event, JobEvent::Finished { .. }) {
            self.held = Some(event);
        } else {
            self.emit(event);
        }
    }
}

/// What the log says of a command that was stopped before it could report.
fn cancelled_line(spec: &JobSpec) -> String {
    if spec.writes {
        format!(
            "cancelled: raul {} was stopped before it could say what it left behind; run the Doctor{}",
            spec.action.command(),
            if spec.action == Action::Setup {
                " (the Instance can be continued with a resume or removed with a restart)"
            } else {
                ""
            }
        )
    } else {
        format!("cancelled: raul {} was stopped", spec.action.command())
    }
}

/// Asks a job to stop: the table marks it as cancelling (so it keeps holding the Instance until it ends) and
/// `handle`, the one the job was started with, tells the runner.
///
/// # Errors
/// [`JobError::Unknown`] or [`JobError::NotCancellable`] (not offered, not running, or already cancelling); the
/// handle is not touched then.
pub fn cancel_job(table: &mut JobTable, id: JobId, handle: &CancelHandle) -> Result<(), JobError> {
    table.request_cancel(id)?;
    handle.request();
    Ok(())
}

/// The job event one line of a command's output becomes: the driver commands (`ttw`, `lod generate`) print the
/// raul-events stream, `setup` its own.
fn line_event(spec: &JobSpec, line: &str) -> Option<JobEvent> {
    if let Some(event) = raul_ui_model::events::fill_job_event(spec.id, line) {
        return Some(event);
    }
    if let Some(event) = raul_ui_model::events::install_job_event(spec.id, line) {
        return Some(event);
    }
    match raul_ui_model::events::parse_line(line) {
        Ok(parsed) => raul_ui_model::events::to_job_event(spec.id, &parsed, spec.dry_run),
        Err(raul_ui_model::events::LineError::NotAnEvent) => parse_line(line)
            .ok()
            .and_then(|parsed| to_job_event(spec.id, &parsed)),
        Err(_) => None,
    }
}

impl<E: Exec> CliService<E> {
    /// Runs `spec` as a job, handing each [`JobEvent`] to `sink` as it happens. The command line is run with
    /// `--json` where it takes it: not for the commands without a JSON output, nor for `update auto`.
    ///
    /// Lines of standard output that are events (the setup stream) become job events as they arrive. When the
    /// command prints no events the job gets a final record; when it printed events but no `Finished`, one is
    /// added from the exit code. A command that fails is a job that finished: the returned [`Output`] has its
    /// exit code.
    ///
    /// # Errors
    /// [`ServiceError::Failed`] when the process could not be started; no event is sent then.
    pub fn run_job(
        &self,
        spec: &JobSpec,
        sink: &mut dyn FnMut(JobEvent),
    ) -> Result<Output, ServiceError> {
        self.run_job_cancellable(spec, sink, &CancelHandle::new())
    }

    /// [`CliService::run_job`] that can be stopped: when `cancel` is requested the command is asked to end and
    /// forced to after a grace period (see [`Exec::run_cancellable`]), and the job ends as follows.
    ///
    /// * The command reported its own end (a `finished` event, or an exit code of its own): that is the outcome,
    ///   so a command that rolled itself back ends as [`Outcome::RolledBack`] and one that kept its partial
    ///   result as [`Outcome::KeptPartial`].
    /// * The command was cut off by the signal before it could report: a job that writes ends as
    ///   [`Outcome::Failed`] (the state is not known, the log says to run the Doctor), one that does not write as
    ///   [`Outcome::Cancelled`].
    /// * Cancel was requested before the command started: it is not started, and the job is
    ///   [`Outcome::Cancelled`].
    ///
    /// # Errors
    /// [`ServiceError::Failed`] when the process could not be started; no event is sent then.
    #[allow(clippy::too_many_lines)]
    pub fn run_job_cancellable(
        &self,
        spec: &JobSpec,
        sink: &mut dyn FnMut(JobEvent),
        cancel: &CancelHandle,
    ) -> Result<Output, ServiceError> {
        // `raul update auto` is read in words, and `raul update auto on|off` refuses `--json`.
        let json = spec.action.takes_json()
            && !(spec.action == Action::Update && spec.args.first().is_some_and(|w| w == "auto"));
        let args = Self::words(spec.action, spec.args.clone(), json);
        let mut feed = Feed::new(spec, sink);
        if cancel.is_requested() {
            feed.start();
            let line = String::from("cancelled before it started: nothing was run");
            feed.emit(JobEvent::Log {
                id: spec.id,
                seq: 1,
                line,
            });
            feed.emit(JobEvent::Finished {
                id: spec.id,
                seq: 2,
                outcome: Outcome::Cancelled,
                exit: ExitClass::Ok,
            });
            return Ok(Output {
                code: None,
                stdout: String::new(),
                stderr: String::new(),
            });
        }
        let out = self
            .exec()
            .run_cancellable(
                &args,
                &mut |line| {
                    let event = line_event(spec, line);
                    if let Some(event) = event {
                        feed.streamed = true;
                        feed.stream(event);
                    }
                },
                cancel,
            )
            .map_err(|why| {
                let mut e = ViewError::new(ExitClass::Internal, why, "Nothing was started");
                e.repro = Some(repro(&args));
                ServiceError::Failed(e)
            })?;
        // A second command runs only once the first one went through, and only while nothing asked to stop.
        let out = match (&spec.then, out.code) {
            (Some(then), Some(0)) if !cancel.is_requested() => {
                let args = then.clone();
                let out = self
                    .exec()
                    .run_cancellable(&args, &mut |_| {}, cancel)
                    .map_err(|why| {
                        let mut e = ViewError::new(ExitClass::Internal, why, "Nothing was started");
                        e.repro = Some(repro(&args));
                        ServiceError::Failed(e)
                    })?;
                // The second command signs the job off: the end the first one reported does not.
                feed.held = None;
                out
            }
            _ => out,
        };
        // No second command ran: the end the first command reported in its stream is the job's end.
        if !feed.finished
            && let Some(event) = feed.held.take()
        {
            feed.emit(event);
        }
        if !feed.finished {
            let cut_off = out.code.is_none() && cancel.is_requested();
            let class = out.code.map_or(ExitClass::Internal, ExitClass::from_code);
            let outcome = if class == ExitClass::Ok && spec.dry_run {
                Outcome::DryRun
            } else if cut_off && !spec.writes {
                Outcome::Cancelled
            } else {
                outcome_of(class)
            };
            let class = if outcome == Outcome::Cancelled {
                ExitClass::Ok
            } else {
                class
            };
            feed.start();
            if !feed.streamed {
                let line = if cut_off {
                    cancelled_line(spec)
                } else if class == ExitClass::Ok {
                    format!("raul {} finished", spec.action.command())
                } else {
                    cause_of(&out.stderr, spec.action.command())
                };
                let seq = feed.next_seq();
                feed.emit(JobEvent::Log {
                    id: spec.id,
                    seq,
                    line,
                });
            }
            if cut_off && feed.streamed {
                let seq = feed.next_seq();
                feed.emit(JobEvent::Log {
                    id: spec.id,
                    seq,
                    line: cancelled_line(spec),
                });
            }
            let seq = feed.next_seq();
            feed.emit(JobEvent::Finished {
                id: spec.id,
                seq,
                outcome,
                exit: class,
            });
        }
        Ok(out)
    }

    /// [`CliService::run_job`] into the job table. A writing job is refused while another job writes.
    ///
    /// # Errors
    /// [`ServiceError::Failed`] with a refusal when another job holds the Instance, or when the process could
    /// not be started.
    pub fn run_job_in(&self, spec: &JobSpec, table: &mut JobTable) -> Result<Output, ServiceError> {
        self.run_job_in_cancellable(spec, table, &CancelHandle::new())
    }

    /// [`CliService::run_job_in`] that [`cancel_job`] can stop, given the same `cancel` handle.
    ///
    /// # Errors
    /// As [`CliService::run_job_in`].
    pub fn run_job_in_cancellable(
        &self,
        spec: &JobSpec,
        table: &mut JobTable,
        cancel: &CancelHandle,
    ) -> Result<Output, ServiceError> {
        if spec.writes
            && let Err(busy) = table.check_can_start_writer()
        {
            let what = match busy {
                raul_ui_model::job::JobError::Busy(id) => {
                    format!("another job (number {}) is writing to the Instance", id.0)
                }
                other => format!("{other:?}"),
            };
            return Err(ServiceError::Failed(ViewError::new(
                ExitClass::Refused,
                what,
                "Nothing was started",
            )));
        }
        self.run_job_cancellable(
            spec,
            &mut |event| {
                table.apply(event);
            },
            cancel,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::ScriptedExec;
    use raul_ui_model::job::JobState;

    const PLAN: &str = r#"{"seq":1,"event":"plan","dry_run":false,"resume":false,"instance":"/i","steps":[{"step":"init","description":"Make the Instance"}]}"#;
    const STEP_STARTED: &str = r#"{"seq":2,"event":"step","step":"init","status":"started","index":1,"total":1,"description":"Make the Instance"}"#;
    const STEP_DONE: &str = r#"{"seq":3,"event":"step","step":"init","status":"done","index":1,"total":1,"detail":"made"}"#;
    const FINISHED: &str = r#"{"seq":4,"event":"finished","status":"ok","exit_code":0,"rolled_back":false,"resumable":false}"#;

    fn setup_spec() -> JobSpec {
        JobSpec::new(
            JobId(1),
            Action::Setup,
            vec!["--instance".into(), "/i".into()],
        )
        .writing()
    }

    fn collect(svc: &CliService<ScriptedExec>, spec: &JobSpec) -> (Vec<JobEvent>, Output) {
        let mut events = Vec::new();
        let out = svc.run_job(spec, &mut |e| events.push(e)).unwrap();
        (events, out)
    }

    #[test]
    fn a_streaming_command_feeds_the_table_line_by_line() {
        let exec = ScriptedExec::new();
        exec.on_run(&[PLAN, STEP_STARTED, STEP_DONE, FINISHED], 0, "");
        let svc = CliService::new(exec);
        let mut table = JobTable::default();
        svc.run_job_in(&setup_spec(), &mut table).unwrap();
        let job = table.get(JobId(1)).unwrap();
        assert_eq!(job.state, JobState::Finished(Outcome::Completed));
        assert_eq!(job.progress_text(), "1 of 1");
        assert!(job.writes && job.log_tail.contains(&"made".to_owned()));
        let args = &svc.exec().calls()[0];
        assert_eq!(args.first().map(String::as_str), Some("setup"));
        assert_eq!(args.last().map(String::as_str), Some("--json"));
    }

    #[test]
    fn the_update_check_setting_is_read_and_written_without_json() {
        for (words, sent) in [
            (vec!["auto"], vec!["update", "auto"]),
            (vec!["auto", "off"], vec!["update", "auto", "off"]),
            (vec!["check"], vec!["update", "check", "--json"]),
        ] {
            let exec = ScriptedExec::new();
            exec.on_run(&[], 0, "");
            let svc = CliService::new(exec);
            let words = words.into_iter().map(str::to_owned).collect();
            collect(&svc, &JobSpec::new(JobId(1), Action::Update, words));
            assert_eq!(svc.exec().calls()[0], sent);
        }
    }

    #[test]
    fn a_stream_cut_short_is_finished_from_the_exit_code() {
        let exec = ScriptedExec::new();
        exec.on_run(&[PLAN, STEP_STARTED], 4, "raul setup: it broke");
        let svc = CliService::new(exec);
        let (events, out) = collect(&svc, &setup_spec());
        assert_eq!(out.code, Some(4));
        let Some(JobEvent::Finished {
            seq, outcome, exit, ..
        }) = events.last()
        else {
            panic!("no Finished");
        };
        assert_eq!(
            (*seq, *outcome, *exit),
            (3, Outcome::RolledBack, ExitClass::StepFailedRolledBack)
        );
        let mut table = JobTable::default();
        for e in events {
            table.apply(e);
        }
        assert!(table.writing().is_none());
    }

    #[test]
    fn a_refusal_that_prints_only_finished_still_gets_a_started() {
        let exec = ScriptedExec::new();
        exec.on_run(
            &[r#"{"seq":1,"event":"finished","status":"refused","exit_code":2,"rolled_back":false,"reason":"no"}"#],
            2,
            "",
        );
        let svc = CliService::new(exec);
        let mut table = JobTable::default();
        svc.run_job_in(&setup_spec(), &mut table).unwrap();
        assert_eq!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(Outcome::Refused)
        );
    }

    #[test]
    fn a_command_that_prints_one_report_gets_a_final_record() {
        let exec = ScriptedExec::new();
        exec.on_run(&["{", "  \"profile\": \"Default\"", "}"], 0, "");
        exec.on_run(&[], 4, "raul sort: the write failed\nmore");
        exec.on_run(&["{}"], 0, "");
        let svc = CliService::new(exec);
        let spec = JobSpec::new(JobId(7), Action::Sort, vec!["--apply".into()]).writing();
        let mut table = JobTable::default();
        svc.run_job_in(&spec, &mut table).unwrap();
        let j = table.get(JobId(7)).unwrap();
        assert_eq!(j.state, JobState::Finished(Outcome::Completed));
        assert_eq!(j.log_tail, ["raul sort finished"]);

        let spec = JobSpec::new(JobId(8), Action::Sort, vec![]).writing();
        svc.run_job_in(&spec, &mut table).unwrap();
        let j = table.get(JobId(8)).unwrap();
        assert_eq!(j.state, JobState::Finished(Outcome::RolledBack));
        assert_eq!(j.log_tail, ["the write failed"]);
        assert_eq!(j.exit, Some(ExitClass::StepFailedRolledBack));

        let spec = JobSpec::new(JobId(9), Action::InstallMod, vec![]).dry();
        svc.run_job_in(&spec, &mut table).unwrap();
        assert_eq!(
            table.get(JobId(9)).unwrap().state,
            JobState::Finished(Outcome::DryRun)
        );
    }

    /// Starts the run, asks to stop once the plan arrived (through the job table, as a screen does).
    fn cancel_after_the_plan(svc: &CliService<ScriptedExec>, spec: &JobSpec) -> (JobTable, Output) {
        let cancel = CancelHandle::new();
        let mut table = JobTable::default();
        let mut asked = false;
        let out = svc
            .run_job_cancellable(
                spec,
                &mut |e| {
                    table.apply(e);
                    if !asked {
                        asked = true;
                        cancel_job(&mut table, spec.id, &cancel).unwrap();
                        assert_eq!(table.get(spec.id).unwrap().state, JobState::Cancelling);
                    }
                },
                &cancel,
            )
            .unwrap();
        (table, out)
    }

    #[test]
    fn a_stopped_setup_ends_as_the_command_reported_it() {
        let rolled_back = r#"{"seq":3,"event":"finished","status":"failed","exit_code":4,"rolled_back":true,"resumable":false}"#;
        let kept = r#"{"seq":3,"event":"finished","status":"failed","exit_code":4,"rolled_back":false,"resumable":true}"#;
        for (stop, code, want) in [
            (vec![rolled_back], Some(4), Outcome::RolledBack),
            (vec![kept], Some(4), Outcome::KeptPartial),
            (vec![], None, Outcome::Failed),
        ] {
            let exec = ScriptedExec::new();
            exec.on_run(&[PLAN, STEP_STARTED, STEP_DONE, FINISHED], 0, "")
                .on_cancel(&stop, code, "");
            let svc = CliService::new(exec);
            let (table, out) = cancel_after_the_plan(&svc, &setup_spec());
            assert_eq!(out.code, code);
            let job = table.get(JobId(1)).unwrap();
            assert!(job.cancellable, "the plan of a real run offers Cancel");
            assert_eq!(job.state, JobState::Finished(want), "{stop:?}");
            if want == Outcome::Failed {
                assert!(
                    job.log_tail.iter().any(|l| l.contains("resume")),
                    "{:?}",
                    job.log_tail
                );
            }
            assert!(table.writing().is_none(), "the Instance is free again");
        }
    }

    #[test]
    fn a_stopped_job_that_writes_nothing_is_cancelled_and_one_that_cannot_be_stopped_is_refused() {
        let exec = ScriptedExec::new();
        exec.on_run(&[PLAN, STEP_STARTED, FINISHED], 0, "")
            .on_cancel(&[], None, "");
        let svc = CliService::new(exec);
        let spec = JobSpec::new(JobId(4), Action::InstallMod, vec![]);
        assert!(spec.cancellable && !spec.writes);
        let (table, _) = cancel_after_the_plan(&svc, &spec);
        let job = table.get(JobId(4)).unwrap();
        assert_eq!(job.state, JobState::Finished(Outcome::Cancelled));
        assert_eq!(job.exit, Some(ExitClass::Ok));

        // Sort cannot be stopped, a dry run is not offered Cancel, and a finished job is over.
        let sort = JobSpec::new(JobId(5), Action::Sort, vec![]);
        assert!(!sort.cancellable);
        assert!(
            !JobSpec::new(JobId(6), Action::Ttw, vec![])
                .dry()
                .cancellable
        );
        let mut table = JobTable::default();
        svc.exec().on_run(&["{}"], 0, "");
        svc.run_job_in(&sort, &mut table).unwrap();
        let handle = CancelHandle::new();
        assert!(cancel_job(&mut table, JobId(5), &handle).is_err());
        assert!(cancel_job(&mut table, JobId(99), &handle).is_err());
        assert!(
            !handle.is_requested(),
            "a refused cancel does not touch the runner"
        );
    }

    #[test]
    fn a_second_writer_is_refused_before_anything_runs() {
        let exec = ScriptedExec::new();
        let svc = CliService::new(exec);
        let mut table = JobTable::default();
        table.apply(JobEvent::Started {
            id: JobId(1),
            op: "setup".into(),
            writes: true,
            cancellable: false,
        });
        let spec = JobSpec::new(JobId(2), Action::Rollback, vec![]).writing();
        let ServiceError::Failed(e) = svc.run_job_in(&spec, &mut table).unwrap_err() else {
            panic!("expected a refusal");
        };
        assert_eq!(e.exit, ExitClass::Refused);
        assert!(e.what.contains("number 1"));
        assert_eq!(svc.exec().calls().len(), 0);
        // A read is allowed alongside.
        let read = JobSpec::new(JobId(3), Action::Doctor, vec![]);
        svc.exec().on_run(&["{}"], 0, "");
        svc.run_job_in(&read, &mut table).unwrap();
        assert!(table.get(JobId(3)).is_some());
    }

    #[test]
    fn a_second_command_runs_as_part_of_the_same_job_only_after_the_first() {
        let exec = ScriptedExec::new();
        exec.on_run(&[], 0, "").on_run(&[], 0, "");
        let svc = CliService::new(exec);
        let spec = JobSpec::new(
            JobId(1),
            Action::Init,
            vec!["--instance".into(), "/i".into()],
        )
        .then(vec![
            "create".into(),
            "--name".into(),
            "Default".into(),
            "--instance".into(),
            "/i".into(),
        ])
        .writing();
        let mut table = JobTable::default();
        svc.run_job_in(&spec, &mut table).unwrap();
        assert_eq!(
            svc.exec().calls(),
            [
                vec!["init", "--instance", "/i"],
                vec!["create", "--name", "Default", "--instance", "/i"]
            ]
        );
        assert_eq!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(Outcome::Completed)
        );

        // A first command that failed leaves the second one out.
        svc.exec().on_run(&[], 4, "raul init: it broke");
        let spec = JobSpec::new(JobId(2), Action::Init, vec![]).then(vec!["create".into()]);
        svc.run_job(&spec, &mut |_| {}).unwrap();
        assert_eq!(svc.exec().calls().len(), 3, "nothing ran after the failure");
    }

    /// The Instance step of the wizard: a first command that reports its own end in its stream, then a
    /// `create` of the profile.
    fn then_spec(id: u64) -> JobSpec {
        JobSpec::new(
            JobId(id),
            Action::Init,
            vec!["--instance".into(), "/i".into()],
        )
        .then(vec![
            "create".into(),
            "--name".into(),
            "Default".into(),
            "--instance".into(),
            "/i".into(),
        ])
        .writing()
    }

    #[test]
    fn a_second_command_signs_the_job_off_even_when_the_first_one_streamed_its_end() {
        let exec = ScriptedExec::new();
        exec.on_run(&[PLAN, STEP_STARTED, STEP_DONE, FINISHED], 0, "")
            .on_run(&[], 1, "raul create: the profile is taken");
        let svc = CliService::new(exec);
        let mut table = JobTable::default();
        svc.run_job_in(&then_spec(1), &mut table).unwrap();
        assert_eq!(
            svc.exec().calls(),
            [
                vec!["init", "--instance", "/i"],
                vec!["create", "--name", "Default", "--instance", "/i"]
            ]
        );
        // The first command's streamed `finished` said `ok`; the failing second one decides instead.
        let job = table.get(JobId(1)).unwrap();
        assert_eq!(job.state, JobState::Finished(Outcome::Failed));
        assert_eq!(job.exit, Some(ExitClass::ProblemsFound));
        assert!(table.writing().is_none(), "the Instance is free again");

        // A second command that went through ends the job completed, not as the first one's end.
        svc.exec()
            .on_run(&[PLAN, STEP_STARTED, STEP_DONE, FINISHED], 0, "")
            .on_run(&[], 0, "");
        svc.run_job_in(&then_spec(2), &mut table).unwrap();
        assert_eq!(
            table.get(JobId(2)).unwrap().state,
            JobState::Finished(Outcome::Completed)
        );
    }

    #[test]
    fn a_process_that_cannot_start_sends_no_events() {
        let exec = ScriptedExec::new();
        exec.on_start_failure("could not start raul");
        let svc = CliService::new(exec);
        let mut sent = 0;
        let err = svc.run_job(&setup_spec(), &mut |_| sent += 1).unwrap_err();
        assert_eq!(sent, 0);
        assert_eq!(err.view_error().effect, "Nothing was started");
    }
}
