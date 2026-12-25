// SPDX-License-Identifier: GPL-3.0-only

//! The list of programs of an Instance: what can be started by a title. It is in the file of the Instance; the rules
//! of titles and of the import from Mod Organizer 2 are those of `nvmod-plan`.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
pub use nvmod_core::Executable;
use nvmod_core::{Finding, Severity, Target};
use nvmod_instance::InstanceError;
pub use nvmod_plan::Patch;
use serde::Serialize;
use std::path::{Path, PathBuf};

const LIST: &str = "run.programs";
const CHANGE: &str = "run.change-programs";

/// A change to the list.
#[derive(Debug, Clone)]
pub enum ProgramChange {
    /// Adds a program.
    Add(Executable),
    /// Changes a program.
    Edit {
        /// Its title.
        title: String,
        /// What changes.
        patch: Patch,
    },
    /// Takes a program off the list. The program itself stays.
    Remove {
        /// Its title.
        title: String,
    },
    /// Adds the programs of a Mod Organizer 2 instance, which is only read.
    Import {
        /// The folder of that instance.
        mo2: PathBuf,
    },
}

/// What a change did, or would do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProgramsReport {
    /// The programs that were there before and that are gone or different now.
    pub before: Vec<Executable>,
    /// The programs that are new or different.
    pub after: Vec<Executable>,
    /// What an import left out, and why.
    pub findings: Vec<Finding>,
}

/// The engine that `title` means, when it names the game and not a program: `game`, which is the original engine, and
/// the name of each engine. No program of the list can have such a title.
#[must_use]
pub fn engine_of_title(title: &str) -> Option<Target> {
    if title.eq_ignore_ascii_case(nvmod_plan::ENTRY_GAME) {
        return Some(Target::Vanilla);
    }
    let named = |target: &Target| title.eq_ignore_ascii_case(target.engine());
    Target::ALL.into_iter().find(named)
}

/// The programs of the Instance at `instance`, in the order of the list. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance.
pub fn programs(
    instance: &Path,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<Vec<Executable>>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("read-programs", "run.programs.reading"));
    crate::open(instance, false, LIST).map(|i| Outcome::Done(i.config.executables))
}

/// Why `title` and `binary` cannot be in the list, before `nvmod-plan` looks at them.
fn check(title: Option<&str>, binary: Option<&str>) -> Result<(), String> {
    if let Some(title) = title.filter(|title| engine_of_title(title).is_some()) {
        return Err(format!(
            "`{title}` is the game, which `raul play` starts; choose another title"
        ));
    }
    match binary.filter(|binary| !Path::new(binary).is_file()) {
        Some(binary) => Err(format!("the program {binary} is not a file")),
        None => Ok(()),
    }
}

/// Takes the programs out of `list` that have the title of an engine, which an import brings in, and says so.
fn take_out_engines(list: &mut Vec<Executable>) -> Vec<Finding> {
    let engine = |program: &mut Executable| engine_of_title(&program.title).is_some();
    let taken = list.extract_if(.., engine);
    let why = "not imported: `raul play` starts the engine of this name";
    taken
        .map(|program| Finding::new("exec.skipped", Severity::Info, program.title, why))
        .collect()
}

/// Makes `change` to the list of the Instance at `instance`, or with `dry_run` only says what it would do.
///
/// # Errors
/// [`ErrorKind::Refused`] when the folder is not an Instance, the title is not in the list, taken, empty or that of the
/// game, the program is not a file, or the folder to import from is no Mod Organizer 2 instance; [`ErrorKind::Failed`]
/// when the file of the Instance cannot be written, and the old one is still there.
pub fn change_programs(
    instance: &Path,
    change: &ProgramChange,
    dry_run: bool,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<ProgramsReport>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("read-programs", "run.change-programs.reading"));
    let refused = |why: String| JobError::new(ErrorKind::Refused, CHANGE, why);
    let mut instance = crate::open(instance, !dry_run, CHANGE)?;
    let old = instance.config.executables.clone();
    let mut list = old.clone();
    let mut findings = Vec::new();
    match change {
        ProgramChange::Add(program) => check(Some(&program.title), Some(&program.binary))
            .and_then(|()| nvmod_plan::add(&mut list, program.clone())),
        ProgramChange::Edit { title, patch } => {
            check(patch.title.as_deref(), patch.binary.as_deref())
                .and_then(|()| nvmod_plan::edit(&mut list, title, patch))
        }
        ProgramChange::Remove { title } => nvmod_plan::remove(&mut list, title).map(|_| ()),
        ProgramChange::Import { mo2 } => nvmod_plan::import_mo2(mo2, &mut list).map(|done| {
            findings = done.findings;
            findings.extend(take_out_engines(&mut list));
        }),
    }
    .map_err(refused)?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let not_in = |list: &[Executable], other: &[Executable]| -> Vec<Executable> {
        let gone = list.iter().filter(|program| !other.contains(program));
        gone.cloned().collect()
    };
    let report = ProgramsReport {
        before: not_in(&old, &list),
        after: not_in(&list, &old),
        findings,
    };
    if !dry_run && list != old {
        instance.set_executables(list).map_err(|e| match e {
            InstanceError::Io(why) => JobError::new(ErrorKind::Failed, CHANGE, why),
            InstanceError::Refused(why) | InstanceError::Invalid(why) => refused(why),
        })?;
    }
    Ok(Outcome::Done(report))
}
