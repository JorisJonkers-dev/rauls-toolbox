// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-api
//! Importing one Mod Organizer 2 profile into a new nvmod Instance. The MO2 instance is only read.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress, init};
pub use nvmod_core::Finding;
use nvmod_mo2::ImportError;
pub use nvmod_mo2::{Plan, Report};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const IMPORT: &str = "import_mo2.import";

/// What [`import`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportRequest {
    /// The MO2 instance folder (read only).
    pub mo2: PathBuf,
    /// The folder of the new nvmod Instance (must not exist, must not lie inside the MO2 instance).
    pub instance: PathBuf,
    /// The base copy of the game the new Instance points at.
    pub base: PathBuf,
    /// The profile to import; MO2's selected profile (or the only one) when `None`.
    #[serde(default)]
    pub profile: Option<String>,
    /// Copy every file instead of hard-linking.
    #[serde(default)]
    pub copy_only: bool,
}

/// How an import ended.
#[derive(Debug, Clone, Serialize)]
pub enum ImportOutput {
    /// The profile was imported.
    Imported(Report),
    /// The profile files contradict each other; nothing was written.
    Disagreements(Vec<Finding>),
}

/// What [`import`] would do.
#[derive(Debug, Clone, Serialize)]
pub enum PlanOutput {
    /// It would import this profile.
    Ready {
        /// The new Instance and the base copy.
        folders: init::PlanOutput,
        /// What would be brought over, and what would not.
        plan: Box<Plan>,
    },
    /// The profile files contradict each other, so nothing would be written.
    Disagreements(Vec<Finding>),
}

/// Say what [`import`] would do for `request`, and write nothing. It reads the MO2 profile and the folders of its Mods.
///
/// # Errors
/// [`ErrorKind::Refused`] for what [`import`] refuses, and what `init::plan` does about the two folders;
/// [`ErrorKind::Failed`] when a folder cannot be read.
pub fn plan(
    request: &ImportRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<PlanOutput>, JobError> {
    let _scope = cancel.scope();
    let wanted = init::CreateRequest {
        instance: request.instance.clone(),
        base: request.base.clone(),
    };
    let folders = match init::plan(&wanted, progress, cancel)? {
        Outcome::Done(folders) => folders,
        Outcome::Cancelled => return Ok(Outcome::Cancelled),
    };
    progress.report(&Event::step("read-mo2", "import_mo2.plan.reading"));
    let read = nvmod_mo2::plan(&request.inner());
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    match read {
        Ok(plan) => Ok(Outcome::Done(PlanOutput::Ready {
            folders,
            plan: Box::new(plan),
        })),
        Err(ImportError::Disagree(found)) => Ok(Outcome::Done(PlanOutput::Disagreements(found))),
        Err(e) => Err(import_error(e)),
    }
}

impl ImportRequest {
    fn inner(&self) -> nvmod_mo2::Request<'_> {
        nvmod_mo2::Request {
            mo2: &self.mo2,
            instance: &self.instance,
            base: &self.base,
            profile: self.profile.as_deref(),
            copy_only: self.copy_only,
        }
    }
}

fn import_error(e: ImportError) -> JobError {
    match e {
        ImportError::Refused(why) => JobError::new(ErrorKind::Refused, IMPORT, why),
        ImportError::Failed(why) => JobError::new(ErrorKind::Failed, IMPORT, why),
        ImportError::Disagree(_) => JobError::new(
            ErrorKind::Refused,
            IMPORT,
            "the files of the profile contradict each other",
        ),
    }
}

/// Import the MO2 profile of `request` into a new nvmod Instance. The first event with a count comes as soon as the
/// Instance is there, and one more after each Mod folder.
///
/// # Errors
/// [`ErrorKind::Refused`] before anything was written; [`ErrorKind::Failed`] when a step failed and the new
/// Instance was removed again.
pub fn import(
    request: &ImportRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<ImportOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let importing = Event::step("import", "import_mo2.import.importing");
    progress.report(&importing);
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let mut count = |done: usize, total: usize| {
        progress.report(&Event {
            done: Some(done as u64),
            total: Some(total as u64),
            ..importing.clone()
        });
    };
    match nvmod_mo2::import_with(&request.inner(), &mut count) {
        Ok(report) => Ok(Outcome::Done(ImportOutput::Imported(report))),
        Err(ImportError::Disagree(findings)) => {
            Ok(Outcome::Done(ImportOutput::Disagreements(findings)))
        }
        Err(e) => Err(import_error(e)),
    }
}
