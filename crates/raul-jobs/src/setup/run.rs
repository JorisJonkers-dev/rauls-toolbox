// SPDX-License-Identifier: GPL-3.0-only

//! The run of `raul setup`: the masterlist, the steps through their journal, and what is said when they end.

use nvbase_jobs::cancel::INTERRUPTED;
use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use nvmod_instance::game_of;
use raul_core::journal::{self, RunError};
use raul_core::setup::{self, ErrorKind, Event as StepEvent, Request, SkipReason, Step, start};

use super::plan::SetupPlan;
use super::{SetupFinding, SetupOutcome, StepEnded, StepState, command};
use crate::env::{Env, KnownInstance};
use crate::seams::Held;
use crate::sort::source::Source;

/// Does what `plan` says. The lock of the Instance is held already when there is one.
pub(super) fn run(
    env: &Env,
    source: &Source,
    instance: &KnownInstance,
    plan: SetupPlan,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<SetupOutcome, Failure> {
    let Some(mut request) = plan.request else {
        return remove(instance, progress);
    };
    let mut notes = Vec::new();
    if request.masterlist.as_os_str().is_empty() {
        // Before the first step: without the rules no setup can end, and this is the one thing that needs the net.
        let source = source.for_game(game_of(&request.base));
        match source.masterlist(None, &instance.folder, progress) {
            Ok((file, note)) => {
                request.masterlist = file;
                notes.extend(note);
            }
            Err(failure) => return Outcome::Failed(failure),
        }
    }
    let mut steps = Steps {
        env,
        instance,
        request: &request,
        progress,
        cancel,
        wants_lock: !start::is_made(&instance.folder),
        lock: None,
        not_locked: None,
        now: String::new(),
        ended: Vec::new(),
        verified: None,
        findings: Vec::new(),
        notes,
    };
    let ran = journal::run(&request, &mut steps, cancel);
    let not_locked = steps.not_locked.take();
    if let Some(failure) = not_locked {
        return Outcome::Failed(Failure::failed(stopped(
            instance,
            &format!(
                "another program took the Instance in the moment it was made: {}",
                failure.summary
            ),
        )));
    }
    // A step that is stopped halfway takes back what it did, and says so as an error.
    let person_stopped = cancel.is_cancelled()
        && match &ran {
            Ok(outcome) => matches!(outcome, setup::Outcome::Cancelled(_)),
            Err(RunError::Setup(error)) => error.summary.contains(INTERRUPTED),
            Err(RunError::Journal(_)) => false,
        };
    match ran {
        Ok(setup::Outcome::Done(_)) => {}
        _ if person_stopped => {
            let line = if start::is_made(&instance.folder) {
                let go_on = command(instance, "resume");
                format!("stopped; what is done is kept, and {go_on} goes on with it")
            } else {
                "stopped; nothing was made".to_owned()
            };
            steps.progress.report(&Event::new(line, 0, 0));
            return Outcome::Cancelled;
        }
        // Only the install of Tale of Two Wastelands ends so by itself.
        Ok(setup::Outcome::Cancelled(_)) => {
            return Outcome::Failed(Failure::failed(stopped(
                instance,
                &format!("{} took too long and was stopped", steps.now),
            )));
        }
        Err(RunError::Setup(error)) if error.kind == ErrorKind::Unverified => {
            steps.end(&error.step, StepState::Failed);
        }
        Err(RunError::Setup(error)) => {
            let why = format!("the step `{}` failed: {}", error.step.id(), error.summary);
            let nothing_made = !start::is_made(&instance.folder);
            return Outcome::Failed(match error.kind {
                ErrorKind::Refused if nothing_made => Failure::refused(error.summary),
                ErrorKind::Internal => Failure::internal(stopped(instance, &why)),
                _ => Failure::failed(stopped(instance, &why)),
            });
        }
        Err(RunError::Journal(error)) => {
            let why = format!("the journal of the setup failed: {}", error.summary);
            return Outcome::Failed(Failure::failed(stopped(instance, &why)));
        }
    }
    Outcome::Completed(SetupOutcome {
        instance: instance.name.clone(),
        folder: instance.folder.clone(),
        profile: Some(plan.profile),
        removed: false,
        verified: steps.verified,
        steps: steps.ended,
        findings: steps.findings,
        notes: steps.notes,
    })
}

fn remove(
    instance: &KnownInstance,
    progress: &mut dyn ProgressSink,
) -> Outcome<SetupOutcome, Failure> {
    progress.report(&Event::new("removing the Instance", 0, 0));
    match start::remove(&instance.folder) {
        Ok(()) => Outcome::Completed(SetupOutcome {
            instance: instance.name.clone(),
            folder: instance.folder.clone(),
            profile: None,
            removed: true,
            steps: Vec::new(),
            verified: None,
            findings: Vec::new(),
            notes: Vec::new(),
        }),
        Err(why) => Outcome::Failed(Failure::failed(format!(
            "{why}\npart of the Instance `{}` is removed already; {} removes the rest, once the cause is gone",
            instance.name,
            command(instance, "restart")
        ))),
    }
}

/// Why a run ended before its end, with what it leaves and how to go on.
fn stopped(instance: &KnownInstance, why: &str) -> String {
    match start::journal(&instance.folder) {
        Ok(journal) if !journal.finished().is_empty() => format!(
            "{why}\n{} of {} {} done and kept in {}: {}\n{} goes on with the next one, and {} removes the Instance",
            journal.finished().len(),
            crate::instance::plural(journal.list().len(), "step"),
            if journal.finished().len() == 1 {
                "is"
            } else {
                "are"
            },
            instance.folder.display(),
            journal.finished().join(", "),
            command(instance, "resume"),
            command(instance, "restart")
        ),
        _ if start::is_made(&instance.folder) => format!(
            "{why}\nno step had ended, and {} is left; delete it before you start again",
            instance.folder.display()
        ),
        _ => format!("{why}\nnothing was made"),
    }
}

/// Follows the steps: it takes the lock as soon as there is an Instance to lock, and keeps what the outcome says.
struct Steps<'a> {
    env: &'a Env,
    instance: &'a KnownInstance,
    request: &'a Request,
    progress: &'a mut dyn ProgressSink,
    cancel: &'a CancelToken,
    /// Whether the Instance was not there when the run began, so that nobody could lock it.
    wants_lock: bool,
    lock: Option<Box<dyn Held>>,
    /// Why the lock could not be taken, when it could not.
    not_locked: Option<Failure>,
    /// The step that runs, in words.
    now: String,
    ended: Vec<StepEnded>,
    verified: Option<bool>,
    findings: Vec<SetupFinding>,
    notes: Vec<String>,
}

impl Steps<'_> {
    fn end(&mut self, step: &Step, state: StepState) {
        self.ended.push(StepEnded {
            step: step.id(),
            what: setup::describe(step, self.request),
            state,
        });
    }

    fn take_lock(&mut self) {
        if !self.wants_lock || !start::is_made(&self.instance.folder) {
            return;
        }
        self.wants_lock = false;
        match self.env.lock(&self.instance.folder, "setup") {
            Ok(held) => self.lock = Some(held),
            Err(failure) => {
                self.not_locked = Some(failure);
                self.cancel.cancel();
            }
        }
    }
}

impl ProgressSink<StepEvent> for Steps<'_> {
    fn report(&mut self, event: &StepEvent) {
        self.take_lock();
        match event {
            StepEvent::Planned { .. } => {}
            StepEvent::Started { step, index, total } => {
                self.now = format!(
                    "step {index} of {total}: {}",
                    setup::describe(step, self.request)
                );
                self.progress.report(&Event::new(self.now.clone(), 0, 0));
            }
            StepEvent::Detail { done, total, .. } => self.progress.report(&Event::new(
                self.now.clone(),
                done.unwrap_or(0),
                total.unwrap_or(0),
            )),
            StepEvent::Skipped { step, reason, .. } => self.end(
                step,
                match reason {
                    SkipReason::Done => StepState::DoneBefore,
                    SkipReason::KeepsImportedOrder => StepState::NotNeeded,
                },
            ),
            StepEvent::Finished { step, .. } => self.end(step, StepState::Done),
            StepEvent::Checked {
                verified, findings, ..
            } => {
                self.verified = Some(*verified);
                self.findings = findings.iter().map(finding).collect();
            }
            StepEvent::Note { text, .. } => self.notes.push(text.clone()),
        }
    }
}

fn finding(found: &setup::Finding) -> SetupFinding {
    SetupFinding {
        code: found.code.to_owned(),
        severity: found.severity.as_str().to_owned(),
        subject: found.subject.clone(),
        message: found.message.clone(),
    }
}

/// The outcome for a person.
pub(super) fn text(done: &SetupOutcome) -> String {
    let (name, folder) = (&done.instance, done.folder.display());
    if done.removed {
        return format!(
            "removed the Instance `{name}` from {folder}; `raul setup --instance {name} --game <folder>` starts again"
        );
    }
    let count = |state: StepState| done.steps.iter().filter(|step| step.state == state).count();
    let before = match count(StepState::DoneBefore) {
        0 => String::new(),
        more => format!(", after {more} of an earlier run"),
    };
    let ran = format!(
        "{} done{before}",
        crate::instance::plural(count(StepState::Done), "step")
    );
    let passes = done.verified != Some(false);
    let mut lines = vec![if passes {
        format!("the Instance `{name}` in {folder} is ready and passes the check: {ran}")
    } else {
        format!("the Instance `{name}` in {folder} is made, and does not pass the check: {ran}")
    }];
    lines.extend(done.notes.iter().map(|note| format!("note: {note}")));
    lines.extend(
        done.findings
            .iter()
            .filter(|found| found.severity != "info")
            .map(|found| {
                format!(
                    "[{}] {}: {} ({})",
                    found.severity, found.subject, found.message, found.code
                )
            }),
    );
    // The engine of the game is there with the game. nv-rs is a program of its own, which the setup does not download.
    let is_for_nv_rs = done.steps.iter().any(|one| one.step == Step::Target.id());
    lines.push(if passes {
        let engine = if is_for_nv_rs {
            format!(
                "`raul engine update --instance {name}` downloads its engine `nv-rs` when that is not on this computer yet, "
            )
        } else {
            String::new()
        };
        format!(
            "next: {engine}`raul play --instance {name}` starts the game, and `raul modlist plan <list> --instance {name}` \
             shows what a mod list would add"
        )
    } else {
        format!(
            "everything is kept: put right what the check names, and `raul setup --instance {name} --resume` checks again"
        )
    });
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use nvmod_instance::NvmodInstance;
    use nvmod_testkit::BaseBuilder;

    use super::*;

    #[test]
    fn an_instance_in_which_no_step_of_a_setup_ended_is_named_as_one_to_delete() {
        let temp = tempfile::tempdir().unwrap();
        let instance = KnownInstance {
            name: "main".to_owned(),
            folder: temp.path().join("main"),
        };
        assert_eq!(stopped(&instance, "why"), "why\nnothing was made");
        let base = temp.path().join("base");
        BaseBuilder::steam().write(&base);
        NvmodInstance::create(&instance.folder, &base).unwrap();
        assert_eq!(
            stopped(&instance, "why"),
            format!(
                "why\nno step had ended, and {} is left; delete it before you start again",
                instance.folder.display()
            )
        );
    }
}
