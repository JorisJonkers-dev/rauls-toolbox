// SPDX-License-Identifier: GPL-3.0-only

//! What goes around the start of the game or of a program: the checks and the steps before it, and what is collected
//! and compared after it has ended. The start itself is the caller's, who also holds the lock of the Instance from
//! before [`prepare`] until after [`Prepared::finish`].

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
use nvbase_process::{ProcessCheck, ProcessSource};
use nvmod_backup::clock;
use nvmod_deploy::{Options, StageError};
use nvmod_instance::NvmodInstance;
use nvmod_profile::Target;
pub use nvmod_saves::Change;
use nvmod_saves::{Error as SavesError, Guard};
use std::path::PathBuf;

const PREPARE: &str = "run.prepare";

/// What happens to the Staging tree before the start.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Staging {
    /// Nothing. An engine that reads the folders of the Mods needs no tree.
    #[default]
    Leave,
    /// It is built when there is none or it is older than what it is made of.
    WhenOld,
    /// It is built again also when it is current.
    Again,
}

/// What [`prepare`] does before the start.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrepareRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The Profile, `None` for the active or the only one.
    pub profile: Option<String>,
    /// What happens to the Staging tree.
    pub staging: Staging,
    /// Whether the Profile is placed in the Wine prefix of the Instance, for a program that runs in it.
    pub place: bool,
    /// Whether the saves are copied to a new backup when the newest one does not hold them all.
    pub back_up_saves: bool,
}

/// What was done before the start, and what the end needs.
#[derive(Debug)]
pub struct Prepared {
    instance: NvmodInstance,
    prefix: Option<Target>,
    guard: Guard,
    /// The Profile.
    pub profile: String,
    /// How many files the Staging tree has, when it was built.
    pub staged: Option<usize>,
    /// How many changes placing the Profile in the prefix made, when it was placed.
    pub placed: Option<usize>,
    /// The new backup of the saves, by its id.
    pub backup: Option<String>,
    /// What was left out, and why.
    pub notes: Vec<String>,
}

/// What came of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    /// How many files of the Profile the game or the program changed in the prefix.
    pub collected: usize,
    /// The save files that are new, changed or gone.
    pub saves: Vec<Change>,
    /// What the player should look at: a save changed where the Profile does not save, or something was not collected.
    pub warnings: Vec<String>,
}

/// Why nothing may start while `mod_organizer` is the answer to whether Mod Organizer 2 runs. Two managers must not
/// share an Instance, so not knowing is a no as well.
///
/// # Errors
/// The reason, in the words for the player.
pub fn may_start(mod_organizer: &ProcessCheck) -> Result<(), String> {
    match mod_organizer {
        ProcessCheck::NotRunning => Ok(()),
        ProcessCheck::Running(name) => Err(format!(
            "Mod Organizer 2 is running (process `{name}`). Close it first: two managers must not share an Instance"
        )),
        ProcessCheck::Unknown => Err(
            "cannot tell whether Mod Organizer 2 is running, because this system gives no list of processes that can \
             be read. Two managers must not share an Instance, so nothing was started"
                .to_owned(),
        ),
    }
}

/// The saves of `profile`, copied to a new backup unless the newest backup holds each of them as it is. Returns the
/// id of the new one.
fn back_up_saves(
    instance: &NvmodInstance,
    profile: &str,
    prefix: Option<&Target>,
) -> Result<Option<String>, JobError> {
    let Ok(location) = nvmod_saves::locate(instance, profile, prefix) else {
        // No prefix yet, so no save has been made in it.
        return Ok(None);
    };
    let saves = nvmod_saves::checksums(&location.dir).map_err(saves_failure)?;
    if saves.is_empty() {
        return Ok(None);
    }
    // A backup that cannot be read counts as one that has none of them.
    let newest = nvmod_saves::find_backup(instance, profile, "latest").and_then(|id| {
        let files = [".nvmod", "saves-backup", id.as_str(), "files"];
        nvmod_saves::checksums(&instance.root.join(files.iter().collect::<PathBuf>()))
    });
    if newest.is_ok_and(|held| saves.iter().all(|(name, sum)| held.get(name) == Some(sum))) {
        return Ok(None);
    }
    nvmod_saves::backup(instance, profile, &location, clock::now())
        .map(|made| Some(made.id))
        .map_err(saves_failure)
}

/// Why nothing was started: the saves have to be known, so that none is lost.
fn saves_failure(e: SavesError) -> JobError {
    let (kind, why) = match e {
        SavesError::Refused(why) => (ErrorKind::Refused, why),
        SavesError::Corrupt(why) => (ErrorKind::Corrupt, why),
        SavesError::Failed(why) => (ErrorKind::Failed, why),
    };
    JobError::new(
        kind,
        PREPARE,
        format!("the saves cannot be read or backed up, so nothing was started: {why}"),
    )
}

/// Brings the Staging tree up to date when it is not, and returns how many files it has then.
fn stage(
    instance: &NvmodInstance,
    profile: &str,
    restage: bool,
) -> Result<Option<usize>, JobError> {
    if !nvmod_plan::plan_staging(instance, profile, restage, false).builds() {
        return Ok(None);
    }
    match nvmod_deploy::stage(instance, profile, Options::default()) {
        Ok(report) => Ok(Some(report.manifest.files)),
        Err(StageError::Refused(why)) => Err(JobError::new(ErrorKind::Refused, PREPARE, why)),
        Err(StageError::Failed(why)) => Err(JobError::new(
            ErrorKind::Failed,
            PREPARE,
            format!(
                "the mods of the Profile could not be prepared, and those prepared before are unchanged: {why}"
            ),
        )),
    }
}

/// Everything between the plan of a run and its start: nothing else manages the Instance, the Staging tree is up to
/// date, the saves are backed up, the Profile is in the prefix, and the checksums of the saves are taken. The caller
/// holds the lock of the Instance.
///
/// # Errors
/// [`ErrorKind::Refused`] when Mod Organizer 2 runs or nobody can tell (see [`may_start`]), the folder is not an
/// Instance, the Profile cannot be chosen, or a step does not want to; [`ErrorKind::Failed`] when a step fails, which
/// puts back what it did itself.
pub fn prepare(
    request: &PrepareRequest,
    processes: &dyn ProcessSource,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<Prepared>, JobError> {
    let _scope = cancel.scope();
    let mut go_on = |step, label| {
        if !cancel.is_cancelled() {
            progress.report(&Event::step(step, label));
        }
        !cancel.is_cancelled()
    };
    if !go_on("check", "run.prepare.checking") {
        return Ok(Outcome::Cancelled);
    }
    may_start(&nvmod_plan::mo2_check(processes))
        .map_err(|why| JobError::new(ErrorKind::Refused, PREPARE, why))?;
    let instance = crate::open(&request.instance, true, PREPARE)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), PREPARE)?;
    let mut notes = Vec::new();
    let mut staged = None;
    if request.staging != Staging::Leave {
        if !go_on("stage", "run.prepare.staging") {
            return Ok(Outcome::Cancelled);
        }
        staged = stage(&instance, &profile, request.staging == Staging::Again)?;
    }
    // Windows has no prefix: nothing places a Profile in its folders yet.
    let prefix = Target::from_prefix(&instance.root.join("compatdata"), instance.config.game);
    if !go_on("saves", "run.prepare.saves") {
        return Ok(Outcome::Cancelled);
    }
    let backup = if request.back_up_saves {
        back_up_saves(&instance, &profile, prefix.as_ref().ok())?
    } else {
        None
    };
    // Placing the Profile moves no save, so what they are now is what the game finds.
    let guard = Guard::before(&instance, &profile, prefix.as_ref().ok()).map_err(saves_failure)?;
    // The Profile goes into the prefix last: after it nothing can fail or be cancelled, so whatever is placed is
    // collected again by [`Prepared::finish`].
    let mut placed = None;
    if request.place {
        if !go_on("place", "run.prepare.placing") {
            return Ok(Outcome::Cancelled);
        }
        match &prefix {
            Ok(prefix) => {
                let report = nvmod_profile::apply(&instance, &profile, prefix, false).map_err(|e| {
                    let (kind, why) = match e {
                        nvmod_profile::Error::Refused(why) => (ErrorKind::Refused, why),
                        nvmod_profile::Error::Failed(why) => (ErrorKind::Failed, why),
                    };
                    JobError::new(kind, PREPARE, why)
                })?;
                placed = Some(report.actions.len());
            }
            Err(_) if cfg!(windows) => notes.push(
                "the Profile is not placed: on Windows the game still reads the plugin list, the INIs and the saves of \
                 your own folders"
                    .to_owned(),
            ),
            Err(_) => notes.push(
                "the Profile is not placed yet: the Instance has no Wine prefix before the first start. The next start \
                 uses the plugin list, the INIs and the saves of the Profile"
                    .to_owned(),
            ),
        }
    }
    let prefix = prefix.ok();
    Ok(Outcome::Done(Prepared {
        guard,
        // Only what was placed is collected.
        prefix: prefix.filter(|_| placed.is_some()),
        instance,
        profile,
        staged,
        placed,
        backup,
        notes,
    }))
}

impl Prepared {
    /// Collects what the game or the program changed in the prefix into the Profile, and compares the saves with what
    /// they were. It does all of it whatever the end was, also when the caller was asked to stop.
    #[must_use]
    pub fn finish(self) -> Finished {
        let mut warnings = Vec::new();
        let collected = self.prefix.map_or(0, |prefix| {
            match nvmod_profile::finish(&self.instance, &prefix, false) {
                Ok(report) => report.actions.len(),
                Err(nvmod_profile::Error::Refused(why) | nvmod_profile::Error::Failed(why)) => {
                    warnings.push(format!(
                        "what changed in the INIs and the plugin list is not collected into the Profile `{}`: {why}",
                        self.profile
                    ));
                    0
                }
            }
        });
        let saves = match self.guard.after() {
            Ok(report) => {
                warnings.extend(report.warnings);
                report.changes
            }
            Err(SavesError::Refused(why) | SavesError::Corrupt(why) | SavesError::Failed(why)) => {
                warnings.push(format!(
                    "the saves cannot be read, so nobody can say which ones changed: {why}"
                ));
                Vec::new()
            }
        };
        Finished {
            collected,
            saves,
            warnings,
        }
    }
}
