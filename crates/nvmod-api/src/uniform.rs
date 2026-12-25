// SPDX-License-Identifier: GPL-3.0-only
//! The read-only jobs of this crate in the uniform shape of `nvbase-jobs`, for a registry that lists them: the
//! Doctor and the verification of an install.
//!
//! This module only adapts. The checks are the ones of [`crate::doctor::check`] and [`crate::verify::verify`]; here
//! their progress becomes `nvbase-jobs` events, their error
//! becomes a [`Failure`], and their report becomes an outcome that has a JSON Schema and the text the command line
//! has always printed.

use nvbase_jobs::{Failure, ProgressSink};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

use crate::doctor::{CheckRequest, Finding, Report, Target};
use crate::verify::{VerifyOutput, VerifyRequest};
use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};

/// Forwards the events of a job of this crate to a sink of the uniform shape. The label is the job's own label key
/// (`doctor.check.checking`).
struct Forward<'a>(&'a mut dyn ProgressSink);

impl ProgressSink<Event> for Forward<'_> {
    fn report(&mut self, event: &Event) {
        self.0.report(&nvbase_jobs::Event::new(
            event.label,
            event.done.unwrap_or(0),
            event.total.unwrap_or(0),
        ));
    }
}

/// The failure that an error of this crate is, with the same kind.
#[must_use]
pub fn failure_of(error: &JobError) -> Failure {
    match error.kind {
        ErrorKind::Refused => Failure::refused(error.summary.clone()),
        ErrorKind::Corrupt => Failure::corrupt(error.summary.clone()),
        ErrorKind::Failed => Failure::failed(error.summary.clone()),
        _ => Failure::internal(error.summary.clone()),
    }
}

/// Runs `job` with `progress` and `cancel` in the uniform shape and maps what it returns.
fn run<T, U>(
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
    job: impl FnOnce(&mut dyn Progress, &CancelToken) -> Result<Outcome<T>, JobError>,
    outcome: impl FnOnce(T) -> U,
) -> nvbase_jobs::Outcome<U, Failure> {
    match job(&mut Forward(progress), cancel) {
        Ok(Outcome::Done(done)) => nvbase_jobs::Outcome::Completed(outcome(done)),
        Ok(Outcome::Cancelled) => nvbase_jobs::Outcome::Cancelled,
        Err(error) => nvbase_jobs::Outcome::Failed(failure_of(&error)),
    }
}

/// One finding of the Doctor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FindingOut {
    /// The stable identifier of the check, such as `loadorder.missing-master`.
    pub code: String,
    /// How serious it is: `info`, `warning` or `error`.
    pub severity: String,
    /// What it is about: a file, a Mod or a plugin.
    pub subject: String,
    /// What was found and, where it helps, what to do.
    pub message: String,
}

/// What the Doctor found, counted and listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Findings {
    /// The most serious severity found, or none when nothing was found.
    pub worst: Option<String>,
    /// How many findings are information.
    pub info: u64,
    /// How many findings are warnings.
    pub warnings: u64,
    /// How many findings are errors.
    pub errors: u64,
    /// The findings, in the order the checks ran.
    pub findings: Vec<FindingOut>,
}

fn findings_of(report: &Report) -> Findings {
    let list: Vec<FindingOut> = match report {
        Report::Base(report) | Report::Instance(report) => &report.findings,
        Report::Mo2(report) => &report.findings,
    }
    .iter()
    .map(|finding| FindingOut {
        code: finding.code.to_owned(),
        severity: finding.severity.as_str().to_owned(),
        subject: finding.subject.clone(),
        message: finding.message.clone(),
    })
    .collect();
    let count = |severity: &str| list.iter().filter(|f| f.severity == severity).count() as u64;
    Findings {
        worst: report.worst().map(|worst| worst.as_str().to_owned()),
        info: count("info"),
        warnings: count("warning"),
        errors: count("error"),
        findings: list,
    }
}

/// What the Doctor says of a folder.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DoctorOutcome {
    /// What was checked: `base`, `instance` or `mod-organizer-2`.
    pub target: String,
    /// The severity at or above which a finding counts as a problem.
    pub fail_on: String,
    /// Whether a finding is at or above `fail_on`.
    pub found: bool,
    /// The findings, counted and listed.
    pub summary: Findings,
    /// The whole report, as `nvmod doctor --json` prints it.
    pub report: Value,
    /// The report as text, as `nvmod doctor` prints it.
    #[serde(skip)]
    pub text: String,
}

/// The Doctor on a folder: [`crate::doctor::check`] in the uniform shape.
pub fn doctor(
    request: &CheckRequest,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> nvbase_jobs::Outcome<DoctorOutcome, Failure> {
    doctor_with(request, Vec::new(), progress, cancel)
}

/// [`doctor`] with `more`, the findings of the caller's own checks, which count like the others.
pub fn doctor_with(
    request: &CheckRequest,
    more: Vec<Finding>,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> nvbase_jobs::Outcome<DoctorOutcome, Failure> {
    let target = match &request.target {
        Target::Base { .. } => "base",
        Target::Instance { .. } => "instance",
    };
    run(
        progress,
        cancel,
        |progress, token| crate::doctor::check(request, progress, token),
        |mut done| {
            done.report.add(more);
            DoctorOutcome {
                target: match (&done.report, target) {
                    (Report::Mo2(_), _) => "mod-organizer-2".to_owned(),
                    (_, target) => target.to_owned(),
                },
                fail_on: request.fail_on.as_str().to_owned(),
                found: done
                    .report
                    .worst()
                    .is_some_and(|worst| worst >= request.fail_on),
                summary: findings_of(&done.report),
                report: serde_json::to_value(&done.report).unwrap_or(Value::Null),
                text: done.report.to_text(),
            }
        },
    )
}

/// The state of the installed nv-rs against its install record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct NvRsOut {
    /// Whether the Instance has an nv-rs install record.
    pub installed: bool,
    /// Whether the program is the file the record names.
    pub verified: bool,
    /// What was found, in words.
    pub message: String,
}

/// What the verification of an install says.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct VerifyOutcome {
    /// The severity at or above which a finding of the Doctor fails the verification.
    pub fail_on: String,
    /// Whether the install is confirmed: no finding at or above `fail_on`, and nv-rs is the file its record names.
    pub verified: bool,
    /// What the Doctor found on the Instance.
    pub doctor: Findings,
    /// The installed nv-rs against its install record.
    pub nv_rs: NvRsOut,
    /// The launch plan of the vanilla plus xNVSE path, as `nvmod verify --json` prints it.
    pub launch_plan: Value,
    /// The whole Doctor report, as `nvmod doctor --json` prints it.
    pub report: Value,
    /// The verification as text, as `nvmod verify` prints it.
    #[serde(skip)]
    pub text: String,
}

fn verify_text(done: &VerifyOutput) -> String {
    format!(
        "{}nv-rs: {}\n{}nvmod verify: {}\n",
        done.doctor.to_text(),
        done.nv_rs.message,
        done.launch_plan.to_text(),
        if done.verified {
            "verified"
        } else {
            "verification failed"
        }
    )
}

/// The verification of an install: [`crate::verify::verify`] in the uniform shape.
pub fn verify(
    request: &VerifyRequest,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> nvbase_jobs::Outcome<VerifyOutcome, Failure> {
    run(
        progress,
        cancel,
        |progress, token| crate::verify::verify(request, progress, token),
        |done| VerifyOutcome {
            fail_on: request.fail_on.as_str().to_owned(),
            verified: done.verified,
            doctor: findings_of(&Report::Instance(done.doctor.clone())),
            nv_rs: NvRsOut {
                installed: done.nv_rs.installed,
                verified: done.nv_rs.verified,
                message: done.nv_rs.message.clone(),
            },
            launch_plan: serde_json::to_value(&done.launch_plan).unwrap_or(Value::Null),
            report: serde_json::to_value(&done.doctor).unwrap_or(Value::Null),
            text: verify_text(&done),
        },
    )
}
