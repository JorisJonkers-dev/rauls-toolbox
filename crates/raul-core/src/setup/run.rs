// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Running the plan: each step is a call in this process, with no argument vector and no command re-entered.

use std::path::Path;

use raul_drivers::events::Event as TtwEvent;
use raul_drivers::events::Status;
use raul_drivers::ttw::{self, Target, TtwRequest};

use super::{CancelToken, Error, ErrorKind, Event, Outcome, Output, Progress, Request, Step, plan};

/// Run the setup `request` asks for: report the plan, then run each planned step in order, reporting it as a
/// progress step. A step the plan skips is reported as skipped. The run ends at the first failing step with its
/// typed [`Error`]; a stop asked for through `cancel` ends it before the next step, or inside a step that checks
/// the token, as [`Outcome::Cancelled`].
///
/// Mod archives are read in process (`zip`, `7z` and compressed `tar`; a `rar` or another format nvmod cannot read
/// is refused with its message). No step starts a process of its own.
///
/// # Errors
/// An [`Error`] naming the step, the job and the reason; the Instance is as that step left it (each job puts
/// back what it started).
pub fn run(
    request: &Request,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome, Error> {
    let planned = plan(request);
    let total = planned.len();
    progress.report(&Event::Planned {
        steps: planned.clone(),
    });
    let mut out = Output {
        completed: Vec::new(),
        skipped: Vec::new(),
        verify: None,
    };
    for (i, planned) in planned.into_iter().enumerate() {
        let (step, index) = (planned.step, i + 1);
        if cancel.is_cancelled() {
            return Ok(Outcome::Cancelled(out));
        }
        if let Some(reason) = planned.skip {
            progress.report(&Event::Skipped {
                step: step.clone(),
                index,
                total,
                reason,
            });
            out.skipped.push((step, reason));
            continue;
        }
        progress.report(&Event::Started {
            step: step.clone(),
            index,
            total,
        });
        if !execute(request, &step, progress, cancel, &mut out)? {
            return Ok(Outcome::Cancelled(out));
        }
        progress.report(&Event::Finished {
            step: step.clone(),
            index,
            total,
        });
        out.completed.push(step);
    }
    Ok(Outcome::Done(out))
}

/// The job's progress as the step's detail events.
fn detail<'a>(
    step: &'a Step,
    progress: &'a mut dyn Progress,
) -> impl FnMut(&nvmod_api::Event) + 'a {
    move |e| {
        progress.report(&Event::Detail {
            step: step.clone(),
            label: e.label.to_owned(),
            done: e.done,
            total: e.total,
        });
    }
}

/// The step's result: `None` when the job was cancelled; a job error becomes the step's typed error.
fn finish<T>(
    step: &Step,
    result: Result<nvmod_api::Outcome<T>, nvmod_api::JobError>,
) -> Result<Option<T>, Error> {
    match result {
        Ok(outcome) => Ok(outcome.done()),
        Err(e) => Err(Error {
            kind: match e.kind {
                nvmod_api::ErrorKind::Refused => ErrorKind::Refused,
                nvmod_api::ErrorKind::Internal => ErrorKind::Internal,
                _ => ErrorKind::Failed,
            },
            step: step.clone(),
            job: e.job,
            summary: e.summary,
        }),
    }
}

fn refuse(step: &Step, job: &'static str, summary: String) -> Error {
    Error {
        kind: ErrorKind::Refused,
        step: step.clone(),
        job,
        summary,
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(|| path.to_string_lossy(), |n| n.to_string_lossy())
        .into_owned()
}

/// raul's add-ons for the Profile, before Staging so the tree has them: each change and each add-on that could not
/// be added is a note. An add-on never fails the setup: the Instance works without it.
fn addons(req: &Request, step: &Step, progress: &mut dyn Progress) {
    let note = |text: String| Event::Note {
        step: step.clone(),
        text,
    };
    let opened = nvmod_instance::NvmodInstance::open(&req.instance).and_then(|i| {
        let profile = i.resolve_profile(req.profile.as_deref())?;
        Ok((i, profile))
    });
    let (instance, profile) = match opened {
        Ok(x) => x,
        Err(e) => {
            progress.report(&note(format!("the add-ons were not checked: {e}")));
            return;
        }
    };
    let report = raul_drivers::addons::apply(&instance, &profile, false);
    for a in &report.addons {
        for c in &a.changes {
            progress.report(&note(format!("add-on {}: {c}", a.name)));
        }
        if let Some(e) = &a.error {
            progress.report(&note(format!("add-on {} was not added: {e}", a.name)));
        }
    }
}

/// The install of `archive`, as its step asks for it.
pub(super) fn install_request(req: &Request, archive: &Path) -> nvmod_api::install::InstallRequest {
    use nvmod_api::install::{InstallRequest, LimitOverrides, OnConflict, Placement};
    InstallRequest {
        instance: req.instance.clone(),
        profile: req.profile.clone(),
        archive: archive.to_owned(),
        name: None,
        dry_run: false,
        answers: req.answers.clone(),
        max_extract_bytes: None,
        extract_limits: LimitOverrides::default(),
        fomod_answers: None,
        on_conflict: OnConflict::default(),
        placement: Placement::Top,
    }
}

/// Run one step. `Ok(false)` means the step was cancelled.
#[allow(clippy::too_many_lines)] // one arm per step
fn execute(
    req: &Request,
    step: &Step,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
    out: &mut Output,
) -> Result<bool, Error> {
    use nvmod_api as api;
    let instance = req.instance.clone();
    let profile = req.profile.clone();
    match step {
        Step::Init => {
            if let Some(why) = crate::game_folder::refusal(&req.base) {
                return Err(refuse(step, "init.create", why));
            }
            let request = api::init::CreateRequest {
                instance,
                base: req.base.clone(),
            };
            let r = api::init::create(&request, &mut detail(step, progress), cancel);
            Ok(finish(step, r)?.is_some())
        }
        Step::ImportMo2 => {
            let Some(mo2) = req.import_mo2.clone() else {
                return Ok(true);
            };
            let request = api::import_mo2::ImportRequest {
                mo2,
                instance,
                base: req.base.clone(),
                profile,
                copy_only: req.copy,
            };
            let r = api::import_mo2::import(&request, &mut detail(step, progress), cancel);
            match finish(step, r)? {
                None => Ok(false),
                Some(api::import_mo2::ImportOutput::Imported(_)) => Ok(true),
                Some(api::import_mo2::ImportOutput::Disagreements(findings)) => Err(refuse(
                    step,
                    "import_mo2.import",
                    format!(
                        "the MO2 profile and the base copy disagree ({} findings); nothing was imported",
                        findings.len()
                    ),
                )),
            }
        }
        Step::Profile => {
            // A crash can come between the end of this step and its entry in the journal. The Instance is new, so a
            // Profile of this name is the one of the setup; its last file says that it is whole.
            let name = profile.as_deref().unwrap_or(api::profile::DEFAULT_NAME);
            let folder = instance.join("profiles").join(name);
            if folder.join("loadorder.txt").is_file() {
                return Ok(true);
            }
            let request = api::profile::CreateRequest {
                instance,
                name: profile,
            };
            let r = api::profile::create(&request, &mut detail(step, progress), cancel);
            Ok(finish(step, r)?.is_some())
        }
        Step::Target => {
            let request = api::target::SetRequest {
                instance,
                target: api::target::Target::NvRs,
            };
            let r = api::target::set(&request, &mut detail(step, progress), cancel);
            let done = finish(step, r)?.is_some();
            if done {
                // The engine is linked in: its capabilities come from it, for the Doctor (#398).
                crate::capabilities::write_provided(&req.instance).map_err(|e| Error {
                    kind: ErrorKind::Failed,
                    step: step.clone(),
                    job: "target.capabilities",
                    summary: format!("the engine's capabilities could not be written: {e}"),
                })?;
            }
            Ok(done)
        }
        Step::Ttw => run_ttw(req, step, progress, cancel),
        Step::Mod(archive) => {
            let request = install_request(req, archive);
            let r = api::install::install(&request, &mut detail(step, progress), cancel);
            match finish(step, r)? {
                None => Ok(false),
                Some(api::install::InstallOutput::Installed(_)) => Ok(true),
                Some(api::install::InstallOutput::Questions(questions)) => Err(refuse(
                    step,
                    "install.install",
                    format!(
                        "the installer of {} has {} that the answers file does not answer",
                        file_name(archive),
                        nvmod_instance::plural(questions.len(), "question")
                    ),
                )),
            }
        }
        Step::Stage => {
            addons(req, step, progress);
            let request = api::stage::StageRequest {
                instance,
                profile,
                copy: req.copy,
                full: false,
            };
            let r = api::stage::stage(&request, &mut detail(step, progress), cancel);
            Ok(finish(step, r)?.is_some())
        }
        Step::Sort => {
            let request = api::loadorder::SortRequest {
                instance,
                profile,
                masterlist: req.masterlist.clone(),
                apply: true,
                mode: api::loadorder::SortMode::Full,
            };
            let r = api::loadorder::sort(&request, &mut detail(step, progress), cancel);
            Ok(finish(step, r)?.is_some())
        }
        Step::Stamp => {
            let request = api::sort_apply::KeepOrderRequest { instance, profile };
            let r = api::sort_apply::keep_order(&request, &mut detail(step, progress), cancel);
            Ok(finish(step, r)?.is_some())
        }
        Step::Verify => {
            let request = api::verify::VerifyRequest {
                instance,
                profile,
                masterlist: Some(req.masterlist.clone()),
                catalog: req.catalog.clone(),
                proton: None,
                fail_on: api::verify::Severity::Error,
            };
            let r = api::verify::verify(&request, &mut detail(step, progress), cancel);
            let Some(verify) = finish(step, r)? else {
                return Ok(false);
            };
            let passed = verify.verified;
            progress.report(&Event::Checked {
                step: step.clone(),
                verified: passed,
                findings: verify.doctor.findings.clone(),
            });
            let why = if verify.nv_rs.verified {
                "the Doctor reports problems at the error level or above".to_owned()
            } else {
                verify.nv_rs.message.clone()
            };
            out.verify = Some(verify);
            if passed {
                Ok(true)
            } else {
                Err(Error {
                    kind: ErrorKind::Unverified,
                    step: step.clone(),
                    job: "verify.verify",
                    summary: format!("the finished Instance does not pass the check: {why}"),
                })
            }
        }
    }
}

/// The TTW step: raul's own in-process ttwright driver, never nvmod's TTW job.
fn run_ttw(
    req: &Request,
    step: &Step,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<bool, Error> {
    let Some(choice) = &req.ttw else {
        return Ok(true);
    };
    let request = TtwRequest {
        target: Target::Instance {
            folder: req.instance.clone(),
            profile: req.profile.clone(),
        },
        fallout3: Some(choice.fallout3.clone()),
        newvegas: choice.newvegas.clone(),
        oblivion: None,
        locations: Vec::new(),
        allow_unsupported_version: false,
        package: choice.package.clone(),
        dry_run: false,
        resume: choice.resume,
        timeout: choice.timeout.unwrap_or(ttw::DEFAULT_TIMEOUT),
        free_space: Some(crate::space::free_bytes),
    };
    // This setup's own cancel token stops the install: no process-wide request is set, so nothing else is stopped.
    let cancelled = || cancel.is_cancelled();
    let outcome = {
        ttw::install_with_stop(
            &request,
            raul_drivers::Stop::Run(&cancelled),
            &mut |event| {
                let (label, done, total) = match event {
                    TtwEvent::Phase { phase } => (format!("ttw.{phase}"), None, None),
                    TtwEvent::Progress {
                        phase, done, of, ..
                    } => (format!("ttw.{phase}"), Some(done), (of > 0).then_some(of)),
                    _ => return,
                };
                progress.report(&Event::Detail {
                    step: step.clone(),
                    label,
                    done,
                    total,
                });
            },
        )
    };
    let kind = match outcome.result.status {
        Status::Success => return Ok(true),
        Status::Cancelled => return Ok(false),
        Status::Failed | Status::Unverifiable => ErrorKind::Failed,
        Status::Refused | Status::Unsupported => ErrorKind::Refused,
    };
    Err(Error {
        kind,
        step: step.clone(),
        job: "ttw.install",
        summary: outcome
            .result
            .error
            .map_or_else(|| "TTW was not installed".to_owned(), |e| e.message),
    })
}
