// SPDX-License-Identifier: GPL-3.0-only
//! The Overwrite folder of an Instance: what programs wrote that no Mod owns. [`list`] shows it, [`change`] makes a Mod
//! of it, moves files into a Mod, deletes them or gives them back to the Mod that has them, and takes back what a
//! program did to the Staging tree (a sweep).

use crate::{CancelToken, ErrorKind, Event, JobError, Outcome, Progress};
use nvmod_install::lifecycle::{self, Action};
pub use nvmod_install::lifecycle::{OverwriteFile, OverwriteList, Report};
use nvmod_install::mods::ModsError;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const LIST: &str = "overwrite.list";
const CHANGE: &str = "overwrite.change";

/// What [`list`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile whose Mods are looked at, `None` for the only one there is.
    #[serde(default)]
    pub profile: Option<String>,
}

/// What [`change`] does. Paths are inside Overwrite, `/` separated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Change {
    /// Move the files that one of `globs` names, or all of them when there is none, into a new Mod.
    CreateMod {
        /// The name of the new Mod.
        name: String,
        /// Patterns with `*`, `?` and `**`, ignoring case.
        globs: Vec<String>,
    },
    /// Move a file or a folder into a Mod.
    Move {
        /// The path.
        path: String,
        /// The Mod.
        to: String,
    },
    /// Move files or folders to the trash.
    Delete {
        /// The paths.
        paths: Vec<String>,
    },
    /// Move each file that a Mod has as well into that Mod, in the place of its own.
    Sync {
        /// Only the files of this Mod; needed when several Mods have a file.
        to: Option<String>,
    },
    /// Take what programs did to the Staging tree into Overwrite, and build the tree again. No rollback takes it back.
    Sweep {
        /// The Mod that takes the files, in the place of Overwrite.
        to: Option<String>,
        /// A pattern of paths to stage as copies from now on.
        protect: Option<String>,
    },
}

/// What [`change`] needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeRequest {
    /// The Instance folder.
    pub instance: PathBuf,
    /// The profile, `None` for the only one there is.
    #[serde(default)]
    pub profile: Option<String>,
    /// What to do.
    pub change: Change,
    /// Plan only: nothing is written.
    #[serde(default)]
    pub dry_run: bool,
}

fn error(job: &'static str, e: ModsError) -> JobError {
    match e {
        ModsError::Refused(why) => JobError::new(ErrorKind::Refused, job, why),
        ModsError::Failed(why) => JobError::new(ErrorKind::Failed, job, why),
    }
}

/// The files of Overwrite and, for each, the enabled Mods of the Profile that have the same path. Reads only.
///
/// # Errors
/// [`ErrorKind::Refused`] when the Instance or the Profile cannot be opened, or Overwrite holds a link.
pub fn list(
    request: &ListRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<OverwriteList>, JobError> {
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, false, LIST)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), LIST)?;
    progress.report(&Event::step("read-overwrite", "overwrite.list.reading"));
    lifecycle::overwrite_list(&instance, &profile)
        .map(Outcome::Done)
        .map_err(|e| error(LIST, e))
}

/// Change what is in Overwrite. One journal entry per change, so one `raul instance undo` takes it back; a sweep has an
/// entry that a rollback passes over. The token is checked before the change starts.
///
/// # Errors
/// [`ErrorKind::Refused`] before anything was written, also when the game or Mod Organizer 2 runs;
/// [`ErrorKind::Failed`] when a step failed and, but for a sweep, the Instance was put back.
pub fn change(
    request: &ChangeRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Result<Outcome<Report>, JobError> {
    let _scope = cancel.scope();
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let instance = crate::open(&request.instance, !request.dry_run, CHANGE)?;
    let profile = crate::profile(&instance, request.profile.as_deref(), CHANGE)?;
    if !request.dry_run
        && let Some(busy) = nvmod_backup::in_use(&instance.root)
    {
        return Err(JobError::new(ErrorKind::Refused, CHANGE, busy.to_string()));
    }
    let (target, action) = match &request.change {
        Change::CreateMod { name, globs } => (
            name.as_str(),
            Action::OverwriteCreateMod {
                globs: globs.clone(),
            },
        ),
        Change::Move { path, to } => (path.as_str(), Action::OverwriteMove { to: to.clone() }),
        Change::Delete { paths } => match paths.split_first() {
            Some((first, more)) => (
                first.as_str(),
                Action::OverwriteDelete {
                    more: more.to_vec(),
                },
            ),
            None => {
                return Err(JobError::new(
                    ErrorKind::Refused,
                    CHANGE,
                    "say which files to delete",
                ));
            }
        },
        Change::Sync { to } => ("overwrite", Action::OverwriteSync { to: to.clone() }),
        Change::Sweep { to, protect } => (
            "overwrite",
            Action::Sweep {
                to: to.clone(),
                protect: protect.clone(),
            },
        ),
    };
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    progress.report(&Event::step("change-overwrite", "overwrite.change.writing"));
    lifecycle::apply(&instance, &profile, target, &action, request.dry_run)
        .map(Outcome::Done)
        .map_err(|e| error(CHANGE, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NoProgress;
    use nvdata_testkit::TempDir;
    use nvmod_testkit::{BaseBuilder, snapshot};
    use std::path::Path;

    /// An Instance with the enabled Mod `Roads` and three files in Overwrite, one of which `Roads` has as well.
    fn instance(temp: &TempDir) -> PathBuf {
        let base = temp.path().join("base");
        BaseBuilder::steam().write(&base);
        let root = temp.path().join("fnv");
        let made = nvmod_instance::NvmodInstance::create(&root, &base).unwrap();
        made.create_profile("Default").unwrap();
        write(&root, "profiles/Default/modlist.txt", "+Roads\r\n");
        write(&root, "mods/Roads/textures/road.txt", "mine");
        for file in ["textures/road.txt", "logs/a.log", "logs/b.log"] {
            write(&root, &format!("overwrite/{file}"), "written");
        }
        root
    }

    fn write(root: &Path, file: &str, text: &str) {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn files(root: &Path) -> Vec<String> {
        let request = ListRequest {
            instance: root.to_owned(),
            profile: None,
        };
        match list(&request, &mut NoProgress, &CancelToken::new()).unwrap() {
            Outcome::Done(list) => list
                .files
                .iter()
                .map(|file| format!("{}{}", file.path, file.providers.join(" ")))
                .collect(),
            Outcome::Cancelled => panic!("cancelled"),
        }
    }

    fn run(root: &Path, change: Change, dry_run: bool) -> Result<Report, JobError> {
        let request = ChangeRequest {
            instance: root.to_owned(),
            profile: None,
            change,
            dry_run,
        };
        match super::change(&request, &mut NoProgress, &CancelToken::new())? {
            Outcome::Done(report) => Ok(report),
            Outcome::Cancelled => panic!("cancelled"),
        }
    }

    #[test]
    fn each_change_moves_what_it_says_and_a_dry_run_moves_nothing() {
        let temp = TempDir::new("overwrite-api");
        let root = instance(&temp);
        let all = ["logs/a.log", "logs/b.log", "textures/road.txtRoads"];
        assert_eq!(files(&root), all);
        let sync = || Change::Sync { to: None };
        let before = snapshot(&root);
        let plan = run(&root, sync(), true).unwrap();
        assert_eq!(
            (plan.files, plan.journal),
            (vec!["textures/road.txt".to_owned()], None)
        );
        assert_eq!(snapshot(&root), before);
        run(&root, sync(), false).unwrap();
        assert_eq!(files(&root), all[..2]);
        let delete = Change::Delete {
            paths: vec!["logs/a.log".to_owned()],
        };
        run(&root, delete, false).unwrap();
        let to_mod = Change::CreateMod {
            name: "Logs".to_owned(),
            globs: vec!["logs/*.log".to_owned()],
        };
        assert!(run(&root, to_mod, false).unwrap().journal.is_some());
        assert_eq!(files(&root), [""; 0]);
        assert!(root.join("mods/Logs/logs/b.log").is_file());
    }

    #[test]
    fn what_is_not_there_is_refused() {
        let temp = TempDir::new("overwrite-api-refused");
        let root = instance(&temp);
        for change in [
            Change::Delete { paths: Vec::new() },
            Change::Delete {
                paths: vec!["../mods".to_owned()],
            },
            Change::Move {
                path: "logs".to_owned(),
                to: "Nope".to_owned(),
            },
        ] {
            let before = snapshot(&root);
            let error = run(&root, change, false).unwrap_err();
            assert_eq!(error.kind, ErrorKind::Refused, "{}", error.summary);
            assert_eq!(snapshot(&root), before);
        }
    }
}
