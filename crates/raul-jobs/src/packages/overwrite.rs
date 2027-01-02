// SPDX-License-Identifier: GPL-3.0-only

//! `raul mods overwrite`: what programs wrote that no Mod owns.

use std::path::Path;
use std::sync::Arc;

use nvbase_jobs::CancelToken;
use nvmod_api::overwrite::{self as api, Change, OverwriteList, Report};
use nvmod_api::{Outcome, Progress};
use raul_job::{Job, JobSpec, SpecError};
use schemars::JsonSchema;
use serde::Serialize;

use super::OVERWRITE;
use super::install::some_of;
use super::requests::{
    OverwriteCreateModRequest, OverwriteDeleteRequest, OverwriteListRequest, OverwriteMoveRequest,
    OverwriteSyncRequest, SweepRequest,
};
use crate::env::Env;
use crate::instance::{Changed, Ran, Shown, changing, clean, json, reading};

const ASKS: &str = "The command shows what it would change and asks first; --yes does not ask and --dry-run only \
shows. `raul instance undo` undoes the change.";

/// One file of Overwrite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct OverwriteLine {
    /// The path inside Overwrite, with `/`.
    pub path: String,
    /// Its size in bytes.
    pub size: u64,
    /// The enabled mods that have the same file, the highest priority first.
    pub also_in: Vec<String>,
}

/// What is in Overwrite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct OverwriteListed {
    /// The Profile whose mods were looked at.
    pub profile: String,
    /// The files, sorted by path.
    pub files: Vec<OverwriteLine>,
}

fn listed(list: OverwriteList) -> OverwriteListed {
    OverwriteListed {
        profile: list.profile,
        files: list
            .files
            .into_iter()
            .map(|file| OverwriteLine {
                path: file.path,
                size: file.size,
                also_in: file.providers,
            })
            .collect(),
    }
}

fn listed_text(list: &OverwriteListed) -> String {
    if list.files.is_empty() {
        return "Overwrite is empty".to_owned();
    }
    let mut lines = vec![format!(
        "Overwrite has {}",
        crate::instance::plural(list.files.len(), "file")
    )];
    lines.extend(list.files.iter().map(|file| {
        let also = if file.also_in.is_empty() {
            String::new()
        } else {
            format!(", also in {}", file.also_in.join(", "))
        };
        format!("  {} ({}{also})", file.path, super::size(file.size))
    }));
    lines.join("\n")
}

/// `mods overwrite list`.
pub(super) fn list(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<OverwriteListRequest, OverwriteListed>(
        &["mods", "overwrite", "list"],
        "List what programs wrote that no mod owns.",
        "Lists the files of the Overwrite folder, which lie over the files of every mod, and for each the enabled mods \
         that have the same file. `raul mods overwrite sweep` puts there what a program wrote into the prepared mods. It \
         reads only.",
        OVERWRITE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &OverwriteListRequest, progress, cancel| {
            let list = api::ListRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
            };
            api::list(&list, progress, cancel)
        },
        |_, list| listed(list),
        listed_text,
        clean,
    ))
}

/// The report of a change, and the pattern that a sweep was asked to protect.
#[derive(Debug, Serialize)]
struct Swept {
    #[serde(flatten)]
    report: Report,
    #[serde(skip_serializing_if = "Option::is_none")]
    protect: Option<String>,
}

fn change_shown(report: &Report) -> Shown {
    let mut lines = Vec::new();
    if !report.files.is_empty() {
        let (count, name) = (report.files.len(), &report.name);
        let files = crate::instance::plural(count, "file");
        let detail = report.detail.as_deref().unwrap_or_default();
        lines.push(match report.action {
            "overwrite-create-mod" => {
                format!(
                    "make the mod `{name}` out of {files} of Overwrite, at the top of the mod list"
                )
            }
            "overwrite-move" => format!("move {files} out of Overwrite: {detail}"),
            "overwrite-delete" => format!("move {files} of Overwrite to the trash"),
            _ => format!("give {files} of Overwrite to the mod that has them, {detail}"),
        });
        lines.push(format!("files: {}", some_of(&report.files)));
        if report.action == "overwrite-create-mod" && !detail.is_empty() {
            lines.push(detail.to_owned());
        }
        if let Some(files) = report.staged_files {
            lines.push(format!(
                "the mods of the Profile were prepared again: {}",
                crate::instance::plural(files, "file")
            ));
        }
    }
    Shown {
        profile: Some(report.profile.clone()),
        lines,
        undo: report.journal.is_some(),
    }
}

fn swept_shown(swept: &Swept) -> Shown {
    let report = &swept.report;
    let mut lines = Vec::new();
    if report.status != "unchanged" {
        let of = |kind: &str| -> Vec<String> {
            report
                .changes
                .iter()
                .filter(|change| json(&change.kind) == kind)
                .map(|change| change.path.clone())
                .collect()
        };
        if !report.files.is_empty() {
            lines.push(format!(
                "take {} that a program wrote out of the prepared mods: {}",
                crate::instance::plural(report.files.len(), "file"),
                some_of(&report.files)
            ));
        }
        if let Some(detail) = &report.detail {
            lines.push(detail.clone());
        }
        for (kind, says) in [
            (
                "modified-in-place",
                "changed inside a mod by a program, and left as they are",
            ),
            ("deleted-by-program", "deleted by a program, and restored"),
        ] {
            let files = of(kind);
            if !files.is_empty() {
                lines.push(format!("{says}: {}", some_of(&files)));
            }
        }
        if let Some(pattern) = &swept.protect {
            lines.push(format!(
                "files that match `{pattern}` are copies in the prepared mods from now on"
            ));
        }
        if !lines.is_empty() {
            lines.push(
                "a sweep has no undo: `raul mods overwrite list` shows the files, and `move` or `delete` there \
                 decides about each"
                    .to_owned(),
            );
        }
    }
    Shown {
        profile: Some(report.profile.clone()),
        lines,
        undo: false,
    }
}

/// A path or pattern inside Overwrite as the rule reads it, with `/`. A person on Windows types or completes it with a `\`,
/// which is `separator` there; elsewhere that is a letter of a name, and the rule refuses it.
fn inside(path: &str, separator: char) -> String {
    path.replace(separator, "/")
}

fn typed(path: &str) -> String {
    inside(path, std::path::MAIN_SEPARATOR)
}

fn apply(
    folder: &Path,
    profile: Option<&String>,
    change: Change,
    dry_run: bool,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Ran<Report> {
    let request = api::ChangeRequest {
        instance: folder.to_owned(),
        profile: profile.cloned(),
        change,
        dry_run,
    };
    api::change(&request, progress, cancel)
}

/// `mods overwrite create-mod`.
pub(super) fn create_mod(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<OverwriteCreateModRequest, Changed>(
        &["mods", "overwrite", "create-mod"],
        "Make a mod out of files of Overwrite.",
        &format!(
            "Makes a new, enabled mod at the top of the mod list and moves files of Overwrite into it: those that match a \
             pattern, or all of them without one. Its plugins are listed as inactive. {ASKS}"
        ),
        OVERWRITE,
    )
    .positional("name")
    .positional("patterns")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &OverwriteCreateModRequest, dry_run, progress, cancel| {
            let change = Change::CreateMod {
                name: request.name.clone(),
                globs: request.patterns.iter().map(|path| typed(path)).collect(),
            };
            apply(
                folder,
                request.profile.as_ref(),
                change,
                dry_run,
                progress,
                cancel,
            )
        },
        change_shown,
    )
}

/// `mods overwrite move`.
pub(super) fn move_to(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<OverwriteMoveRequest, Changed>(
        &["mods", "overwrite", "move"],
        "Move a file or folder of Overwrite into a mod.",
        &format!(
            "Moves a file or a folder of Overwrite into a mod. It is refused, and nothing is moved, when the mod has one \
             of the files already. {ASKS}"
        ),
        OVERWRITE,
    )
    .positional("file")
    .positional("to")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &OverwriteMoveRequest, dry_run, progress, cancel| {
            let change = Change::Move {
                path: typed(&request.file),
                to: request.to.clone(),
            };
            apply(
                folder,
                request.profile.as_ref(),
                change,
                dry_run,
                progress,
                cancel,
            )
        },
        change_shown,
    )
}

/// `mods overwrite delete`.
pub(super) fn delete(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<OverwriteDeleteRequest, Changed>(
        &["mods", "overwrite", "delete"],
        "Move files of Overwrite to the trash.",
        &format!("Moves files or folders of Overwrite to the trash of the Instance. {ASKS}"),
        OVERWRITE,
    )
    .positional("files")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &OverwriteDeleteRequest, dry_run, progress, cancel| {
            let change = Change::Delete {
                paths: request.files.iter().map(|path| typed(path)).collect(),
            };
            apply(
                folder,
                request.profile.as_ref(),
                change,
                dry_run,
                progress,
                cancel,
            )
        },
        change_shown,
    )
}

/// `mods overwrite sync`.
pub(super) fn sync(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<OverwriteSyncRequest, Changed>(
        &["mods", "overwrite", "sync"],
        "Give files of Overwrite to the mod that has the same file.",
        &format!(
            "Moves each file of Overwrite that one enabled mod has too into that mod, in the place of its own, which goes \
             to the trash. When several mods have a file it is refused and names them; --to says which mod is meant. \
             {ASKS}"
        ),
        OVERWRITE,
    )
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &OverwriteSyncRequest, dry_run, progress, cancel| {
            let change = Change::Sync {
                to: request.to.clone(),
            };
            apply(
                folder,
                request.profile.as_ref(),
                change,
                dry_run,
                progress,
                cancel,
            )
        },
        change_shown,
    )
}

/// `mods overwrite sweep`.
pub(super) fn sweep(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SweepRequest, Changed>(
        &["mods", "overwrite", "sweep"],
        "Take what a program wrote out of the prepared mods.",
        "Finds what programs did to the prepared mods since they were prepared. New and replaced files go to Overwrite, or to the \
         mod of --to, and the mods are prepared again, so every mod has its own file again. A file that a program changed inside \
         a mod is named and left as it is; --protect makes copies of such files from now on. There is no undo, so that \
         what a program wrote is never lost: decide about the files with the other commands of `raul mods overwrite`. The \
         command shows what it would change and asks first; --yes does not ask and --dry-run only shows.",
        OVERWRITE,
    )
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &SweepRequest, dry_run, progress, cancel| {
            let change = Change::Sweep {
                to: request.to.clone(),
                protect: request.protect.as_ref().map(|path| typed(path)),
            };
            let ran = apply(
                folder,
                request.profile.as_ref(),
                change,
                dry_run,
                progress,
                cancel,
            )?;
            Ok(match ran {
                Outcome::Done(report) => Outcome::Done(Swept {
                    report,
                    protect: request.protect.as_ref().map(|path| typed(path)),
                }),
                Outcome::Cancelled => Outcome::Cancelled,
            })
        },
        swept_shown,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_of_windows_reads_as_a_path_inside_overwrite_and_only_there() {
        assert_eq!(inside(r"logs\run.log", '\\'), "logs/run.log");
        assert_eq!(inside("logs/run.log", '\\'), "logs/run.log");
        assert_eq!(inside(r"odd\name", '/'), r"odd\name");
    }
}
