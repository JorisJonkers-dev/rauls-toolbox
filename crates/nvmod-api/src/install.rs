// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-api
//! Installing a Mod from an archive into a profile, and taking the last install back.

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
use nvbase_files::{FileSystem, OsFs};
pub use nvmod_install::LimitOverrides;
pub use nvmod_install::Question;
pub use nvmod_install::Report;
use nvmod_install::{InstallError, Request as ModInstallRequest};
pub use nvmod_install::{OnConflict, OtherGame, Placement, Sign};
pub use nvmod_journal::RollbackReport;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const INSTALL: &str = "install.install";
const ROLLBACK: &str = "install.rollback";
const NEXT_UNDO: &str = "install.next-undo";

/// What [`install`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    pub profile: Option<String>,
    /// The archive, or a folder to install as it is.
    pub archive: PathBuf,
    /// The Mod's folder name; the archive's file name without its extension when `None`.
    #[serde(default)]
    pub name: Option<String>,
    /// Plan only: nothing is written.
    #[serde(default)]
    pub dry_run: bool,
    /// A JSON file with answers to the FOMOD's questions.
    #[serde(default)]
    pub answers: Option<PathBuf>,
    /// Answers given in memory (question id to the chosen option names); they replace the file's answer for the
    /// same group. This is how a caller that asked the questions step by step (see [`crate::fomod`]) gives the
    /// result back.
    #[serde(default)]
    pub fomod_answers: Option<BTreeMap<String, Vec<String>>>,
    /// What to do when a Mod folder of that name exists: refuse (the default), replace, merge or rename. The
    /// report's `mod` is the folder that was written, and its `conflict` says what happened.
    #[serde(default)]
    pub on_conflict: OnConflict,
    /// Where the new Mod goes in `modlist.txt`: the top (highest priority, the default), a position counted from
    /// the top, or right under a named entry.
    #[serde(default)]
    pub placement: Placement,
    /// The most bytes the extraction may write; `None` for the default limit.
    #[serde(default)]
    pub max_extract_bytes: Option<u64>,
    /// The other limits of the extraction (entries, bytes per entry, expansion ratio, folder depth, steps of work,
    /// seconds); a value left `None` keeps its default. `max_extract_bytes`, when set, wins over `max_bytes` here.
    #[serde(default)]
    pub extract_limits: LimitOverrides,
}

/// How a Mod goes into the Instance, for [`install_with`]: what [`InstallRequest`] has no field for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallChoices {
    /// Install a Mod of the other game too. Without this it is refused when nothing in it is for the game of the Instance.
    #[serde(default)]
    pub other_game: bool,
}

/// The result of [`install`].
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "kebab-case", tag = "outcome", content = "result")]
pub enum InstallOutput {
    /// The Mod was installed, or would be with a dry run.
    Installed(Report),
    /// The FOMOD needs answers before anything can be installed; nothing was written.
    Questions(Vec<Question>),
}

/// What [`reinstall`] and [`reconfigure`] need.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReinstallRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    pub profile: Option<String>,
    /// The Mod to install again, by folder name.
    pub r#mod: String,
    /// The archive, when it is not where the Mod's saved answers say it was installed from.
    #[serde(default)]
    pub archive: Option<PathBuf>,
    /// [`reconfigure`] only: answers that replace the saved answer of each group they name.
    #[serde(default)]
    pub answers: Option<BTreeMap<String, Vec<String>>>,
    /// Plan only: nothing is written.
    #[serde(default)]
    pub dry_run: bool,
    /// The most bytes the extraction may write; `None` for the default limit.
    #[serde(default)]
    pub max_extract_bytes: Option<u64>,
    /// The other limits of the extraction; see [`InstallRequest::extract_limits`].
    #[serde(default)]
    pub extract_limits: LimitOverrides,
}

/// The answers in a JSON file: `{"answers": {"<step>/<group>": ["<option>", ...]}}`, or the map alone. The file saved with
/// a Mod is one, and so is a result of [`crate::fomod::next`] that carries the answers.
///
/// # Errors
/// [`ErrorKind::Refused`] when the file cannot be read or has another shape.
pub fn read_answers(path: &Path) -> Result<BTreeMap<String, Vec<String>>, JobError> {
    nvmod_install::read_answers(path)
        .map_err(|why| JobError::new(ErrorKind::Refused, "install.read-answers", why))
}

/// Why `job` installed nothing.
fn stopped(error: &InstallError, job: &'static str) -> JobError {
    let kind = match error {
        InstallError::Failed(_) => ErrorKind::Failed,
        InstallError::Refused(_) | InstallError::OtherGame(_) | InstallError::Questions(_) => {
            ErrorKind::Refused
        }
    };
    JobError::new(kind, job, error.to_string())
}

fn replay(
    request: &ReinstallRequest,
    job: &'static str,
    run: fn(&nvmod_install::ReinstallRequest) -> Result<Report, InstallError>,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<InstallOutput>, JobError> {
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, !request.dry_run, job)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), job)?;
    progress.report(&Event::step("install", "install.install.installing"));
    let mut overrides = request.extract_limits;
    if request.max_extract_bytes.is_some() {
        overrides.max_bytes = request.max_extract_bytes;
    }
    let inner = nvmod_install::ReinstallRequest {
        instance: &instance,
        profile: &profile,
        r#mod: &request.r#mod,
        archive: request.archive.as_deref(),
        answers: request.answers.as_ref(),
        dry_run: request.dry_run,
        limits: nvmod_install::Limits::with_overrides(&overrides),
    };
    match run(&inner) {
        Ok(report) => Ok(Outcome::Done(InstallOutput::Installed(report))),
        Err(InstallError::Questions(questions)) => {
            Ok(Outcome::Done(InstallOutput::Questions(questions)))
        }
        Err(error) => Err(stopped(&error, job)),
    }
}

/// Install a Mod again from its archive with the FOMOD answers saved next to it
/// (`mods/<name>/.nvmod/fomod-answers.json`). The Mod folder is replaced; its priority, enabled state, Plugin
/// states, notes and categories stay.
///
/// # Errors
/// [`ErrorKind::Refused`] when the Mod has no saved answers or its archive is not there;
/// [`ErrorKind::Failed`] when a step failed and the Instance was put back.
pub fn reinstall(
    request: &ReinstallRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<InstallOutput>, JobError> {
    replay(
        request,
        "install.reinstall",
        nvmod_install::reinstall,
        progress,
        cancel,
    )
}

/// Like [`reinstall`], with `request.answers` replacing the saved answer of each group they name. A group the
/// change opens up is a [`InstallOutput::Questions`] result and nothing is written; [`crate::fomod::next`] with
/// `reconfigure` set asks those step by step with the old choices ticked.
///
/// # Errors
/// As [`reinstall`].
pub fn reconfigure(
    request: &ReinstallRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<InstallOutput>, JobError> {
    replay(
        request,
        "install.reconfigure",
        nvmod_install::reconfigure,
        progress,
        cancel,
    )
}

/// What [`rollback`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RollbackRequest {
    /// The Instance folder.
    pub instance: PathBuf,
}

/// Install `request.archive` into `request.profile` of the Instance, or plan to.
///
/// A FOMOD whose choices cannot be inferred is a result, not an error: [`InstallOutput::Questions`] carries the
/// questions and nothing was written, and a second call with `request.answers` completes the install. A Mod of the other
/// game is refused; [`install_with`] can install it.
///
/// # Errors
/// [`ErrorKind::Refused`] before anything was written; [`ErrorKind::Failed`] when a step failed and the Instance
/// was put back.
pub fn install(
    request: &InstallRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<InstallOutput>, JobError> {
    install_with(request, InstallChoices::default(), progress, cancel)
}

/// [`install`] with a choice for a Mod of the other game.
///
/// # Errors
/// As [`install`].
pub fn install_with(
    request: &InstallRequest,
    choices: InstallChoices,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<InstallOutput>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, !request.dry_run, INSTALL)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), INSTALL)?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("install", "install.install.installing"));
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let mut overrides = request.extract_limits;
    if request.max_extract_bytes.is_some() {
        overrides.max_bytes = request.max_extract_bytes;
    }
    let limits = nvmod_install::Limits::with_overrides(&overrides);
    let mod_request = ModInstallRequest {
        instance: &instance,
        profile: &profile,
        archive: &request.archive,
        name: request.name.as_deref(),
        dry_run: request.dry_run,
        answers: request.answers.as_deref(),
        answers_inline: request.fomod_answers.as_ref(),
        limits,
        on_conflict: request.on_conflict,
        placement: request.placement.clone(),
        other_game: choices.other_game,
    };
    match nvmod_install::install(&mod_request) {
        Ok(report) => Ok(Outcome::Done(InstallOutput::Installed(report))),
        Err(InstallError::Questions(questions)) => {
            Ok(Outcome::Done(InstallOutput::Questions(questions)))
        }
        Err(error) => Err(stopped(&error, INSTALL)),
    }
}

/// Undo the last install, sort or Mods change of the Instance.
///
/// # Errors
/// [`ErrorKind::Refused`] when there is nothing to undo; [`ErrorKind::Failed`] when a restore step failed.
pub fn rollback(
    request: &RollbackRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<RollbackReport>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, false, ROLLBACK)?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("rollback", "install.rollback.rolling-back"));
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    match nvmod_journal::rollback(&instance) {
        Ok(report) => Ok(Outcome::Done(report)),
        Err(nvmod_journal::RollbackError::Refused(why)) => {
            Err(JobError::new(ErrorKind::Refused, ROLLBACK, why))
        }
        Err(nvmod_journal::RollbackError::Failed(why)) => {
            Err(JobError::new(ErrorKind::Failed, ROLLBACK, why))
        }
    }
}

/// The change that the next [`rollback`] of an Instance takes back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextUndo {
    /// The journal entry.
    pub journal: String,
    /// The kind of change: `install`, `sort`, `mods`, `plugins`, `lifecycle`, `profile` or `migrate`.
    pub kind: String,
    /// The Mod that was installed, or the Mod or file of a `lifecycle` change; empty when the change names none.
    pub r#mod: String,
    /// The Profile; empty when the change was to the Instance itself.
    pub profile: String,
    /// The words the change gave itself; empty when it gave none.
    pub label: String,
    /// When the change was made, in milliseconds since the Unix epoch.
    pub at_ms: u64,
    /// Whether the change was cut off before its end.
    pub cut_off: bool,
}

/// What [`rollback`] would take back now. Reads only.
///
/// It passes over what `nvmod_journal::rollback` passes over: a change that is undone already, a sweep, and an entry
/// without a journal, which was cut off before it began.
///
/// # Errors
/// [`ErrorKind::Refused`] when there is nothing to undo; [`ErrorKind::Failed`] when the journal of a newer change cannot
/// be read, because no older change is undone across it.
pub fn next_undo(
    request: &RollbackRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<NextUndo>, JobError> {
    let instance = crate::open(&request.instance, false, NEXT_UNDO)?;
    progress.report(&Event::step("read-journal", "install.next-undo.reading"));
    let failed = |why: String| JobError::new(ErrorKind::Failed, NEXT_UNDO, why);
    let journals = instance.root.join(".nvmod").join("journal");
    let mut ids: Vec<String> = match OsFs.list(&journals) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        entries => entries
            .and_then(|entries| entries.into_iter().collect::<Result<Vec<_>, _>>())
            .map_err(|e| failed(format!("{}: {e}", journals.display())))?
            .into_iter()
            .map(|entry| entry.name.to_string_lossy().into_owned())
            .collect(),
    };
    ids.sort_unstable_by(|a, b| b.cmp(a));
    for id in ids {
        if cancel.is_cancelled() {
            return Ok(Outcome::Cancelled);
        }
        match OsFs.stat(&journals.join(&id).join("journal.json")) {
            Ok(_) => {}
            // Cut off before it began: there is nothing to undo in it.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(failed(format!("{id}: {e}"))),
        }
        let entry = nvmod_journal::load(&instance, &id).map_err(|why| {
            failed(format!(
                "{why}; this change cannot be undone, and no older one is undone across it. Repair the file, or delete \
                 the folder `{id}` to give up the way back to before this change"
            ))
        })?;
        if entry.status() == "rolled-back" || entry.kind() == nvmod_journal::KIND_SWEEP {
            continue;
        }
        return Ok(Outcome::Done(NextUndo {
            kind: entry.kind().to_owned(),
            r#mod: entry.mod_name().to_owned(),
            profile: entry.profile().to_owned(),
            label: entry.label().to_owned(),
            at_ms: entry.at_ms(),
            cut_off: entry.status() == "in-progress",
            journal: id,
        }));
    }
    Err(JobError::new(
        ErrorKind::Refused,
        NEXT_UNDO,
        "there is no change to undo",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NoProgress;
    use nvdata_testkit::TempDir;
    use nvmod_testkit::{BaseBuilder, ZipBuilder, snapshot};

    /// An Instance with the Profile `Default` and an archive with one plugin.
    fn world(temp: &TempDir) -> (PathBuf, PathBuf) {
        let base = temp.path().join("base");
        BaseBuilder::steam().write(&base);
        let root = temp.path().join("fnv");
        let made = nvmod_instance::NvmodInstance::create(&root, &base).unwrap();
        made.create_profile("Default").unwrap();
        let archive = temp.path().join("Roads.zip");
        ZipBuilder::new()
            .file("Roads.esp", b"made up")
            .write(&archive);
        (root, archive)
    }

    fn put(root: &Path, archive: &Path, name: &str) {
        let request: InstallRequest = serde_json::from_value(serde_json::json!({
            "instance": root, "archive": archive, "name": name
        }))
        .unwrap();
        let done = install(&request, &mut NoProgress, &CancelToken::new()).unwrap();
        assert!(matches!(done, Outcome::Done(InstallOutput::Installed(_))));
    }

    fn next(root: &Path) -> Result<NextUndo, JobError> {
        let request = RollbackRequest {
            instance: root.to_owned(),
        };
        match next_undo(&request, &mut NoProgress, &CancelToken::new())? {
            Outcome::Done(next) => Ok(next),
            Outcome::Cancelled => panic!("cancelled"),
        }
    }

    fn undo(root: &Path) -> RollbackReport {
        let request = RollbackRequest {
            instance: root.to_owned(),
        };
        match rollback(&request, &mut NoProgress, &CancelToken::new()).unwrap() {
            Outcome::Done(report) => report,
            Outcome::Cancelled => panic!("cancelled"),
        }
    }

    #[test]
    fn the_next_undo_is_what_a_rollback_then_takes_back() {
        let temp = TempDir::new("next-undo");
        let (root, archive) = world(&temp);
        let none = next(&root).unwrap_err();
        assert_eq!(none.kind, ErrorKind::Refused);
        put(&root, &archive, "One");
        put(&root, &archive, "Two");
        for name in ["Two", "One"] {
            let before = snapshot(&root);
            let found = next(&root).unwrap();
            assert_eq!(snapshot(&root), before, "it reads only");
            assert_eq!(
                (found.r#mod.as_str(), found.kind.as_str()),
                (name, "install")
            );
            assert!(!found.cut_off && found.at_ms > 0);
            assert_eq!(undo(&root).journal, found.journal);
        }
        assert_eq!(
            next(&root).unwrap_err().summary,
            "there is no change to undo"
        );
    }

    #[test]
    fn a_newer_change_that_cannot_be_read_stops_the_undo_and_one_that_never_began_does_not() {
        let temp = TempDir::new("next-undo-unread");
        let (root, archive) = world(&temp);
        put(&root, &archive, "One");
        let newer = root.join(".nvmod/journal/9999999999999999-000001-1");
        std::fs::create_dir_all(&newer).unwrap();
        assert_eq!(next(&root).unwrap().r#mod, "One");
        std::fs::write(newer.join("journal.json"), b"{").unwrap();
        let error = next(&root).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Failed);
        assert!(error.summary.contains("no older one"), "{}", error.summary);
    }
}
