// SPDX-License-Identifier: GPL-3.0-only

//! `raul instance undo` and `raul instance trash`: the way back, and what it is kept in.

use std::sync::Arc;

use nvbase_time::civil::civil_from_days;
use nvmod_api::install::{NextUndo, RollbackRequest, next_undo, rollback};
use nvmod_api::trash::{self, Action, PassRequest, Removed, Report, What};
use raul_job::{Job, JobSpec, Planned, SpecError};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

use super::UNDO as PAGE;
use super::requests::{OfInstanceRequest, TrashRequest};
use crate::env::Env;
use crate::instance::{Changed, Shown, changing, clean, json, reading};
use crate::nvmod::carry;
use crate::on_instance::on_instance;

const ASKS: &str = "The command shows what it would do and asks first; --yes does not ask and --dry-run only shows.";

/// The time `at_ms`, in milliseconds since 1970, for a person: `2023-11-14 22:13 UTC`. It is the same at every look, so a
/// plan may hold it.
pub(crate) fn when(at_ms: u64) -> String {
    let minutes = at_ms / 60_000;
    let (year, month, day) =
        civil_from_days(i64::try_from(minutes / (24 * 60)).unwrap_or_default());
    let (hour, minute) = (minutes / 60 % 24, minutes % 60);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC")
}

/// What the undo of a change does, one line each.
pub(crate) fn undo_lines(next: &NextUndo) -> Vec<String> {
    let of = format!("in the Profile `{}`", next.profile);
    let what = match next.kind.as_str() {
        "install" => format!(
            "undo the install of the mod `{}` {of}: the mod is removed",
            next.r#mod
        ),
        "mods" => format!("undo the last change of the mod list {of}"),
        // The name is a Mod, or a file of Overwrite.
        "lifecycle" if !next.r#mod.is_empty() => format!(
            "undo the last change to a mod or to Overwrite {of}, the one of `{}`",
            next.r#mod
        ),
        "lifecycle" => format!("undo the last change to a mod or to Overwrite {of}"),
        "sort" => format!("undo the sort of the Load order {of}"),
        "plugins" => format!("undo the last change of the plugins {of}"),
        "profile" => format!(
            "undo the last change of the Profile `{}` itself",
            next.profile
        ),
        "migrate" => "restore the file of the Instance as an older version wrote it".to_owned(),
        other => format!("undo the change of the kind `{other}` {of}"),
    };
    let label = if next.label.is_empty() {
        String::new()
    } else {
        format!(" ({})", next.label)
    };
    let mut lines = vec![format!("{what}{label}, made at {}", when(next.at_ms))];
    if next.cut_off {
        lines.push(
            "that change was cut off before its end; what it had done is restored".to_owned(),
        );
    }
    lines
}

/// The outcome of an undo. `report` is the one of the rule, as JSON: it may name files that were kept because someone
/// added or changed them since.
fn undone(mut lines: Vec<String>, profile: String, report: Value) -> Changed {
    let kept: Vec<String> = report["kept"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|file| file.as_str().map(str::to_owned))
        .collect();
    if !kept.is_empty() {
        lines.push(format!(
            "added or changed since, so it is kept in the trash of the Instance: {}",
            super::install::some_of(&kept)
        ));
    }
    lines.push("run it again to undo the change before it".to_owned());
    Changed {
        profile: (!profile.is_empty()).then_some(profile),
        changes: lines,
        undo: false,
        report,
    }
}

/// `instance undo`.
pub(super) fn undo(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let request = |folder: &std::path::Path| RollbackRequest {
        instance: folder.to_owned(),
    };
    let spec = JobSpec::of::<OfInstanceRequest, Changed>(
        &["instance", "undo"],
        "Undo the last change to an Instance.",
        &format!(
            "Undoes the last change to the Instance that is not undone yet: an install, a change of the mod list, of a \
             mod, of the plugins or of a Profile, or a sort. Run it again to undo one change more. A sweep is passed \
             over, and a change is kept for a limited time (`raul instance trash`). There is no way to do an undone change \
             again but to make it again. {ASKS}"
        ),
        PAGE,
    )
    .changes(true)
    .finish()?;
    on_instance(
        env,
        spec,
        move |instance, _: &OfInstanceRequest, progress, cancel| {
            carry(
                progress,
                cancel,
                |progress, cancel| next_undo(&request(&instance.folder), progress, cancel),
                |next| Planned {
                    changes: undo_lines(&next),
                    data: next,
                },
            )
        },
        move |instance, _: OfInstanceRequest, next: NextUndo, progress, cancel| {
            carry(
                progress,
                cancel,
                |progress, cancel| rollback(&request(&instance.folder), progress, cancel),
                |report| undone(undo_lines(&next), report.profile.clone(), json(&report)),
            )
        },
        Changed::text,
        clean,
    )
}

/// Something in the trash that is no longer kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TrashLine {
    /// Its name in the trash.
    pub id: String,
    /// What it is, in words.
    pub about: String,
    /// The size of its files in bytes.
    pub bytes: u64,
}

/// The trash of an Instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TrashShown {
    /// The size of its files in bytes. Files that are links to the files of mods count too.
    pub bytes: u64,
    /// How many files it holds.
    pub files: u64,
    /// How many changes the Instance remembers.
    pub changes: u64,
    /// How many of the newest changes of each Profile are kept however old they are.
    pub keep: u64,
    /// How many days a change is kept.
    pub days: u32,
    /// What is no longer kept, and goes at the next change or with `trash clean`.
    pub due: Vec<TrashLine>,
    /// The changes that are left alone, because they were cut off or cannot be read.
    pub left_alone: Vec<String>,
}

fn about(item: &Removed) -> String {
    match item.what {
        What::Entry if item.profile.is_empty() => format!("a change, made at {}", when(item.at_ms)),
        What::Entry => format!(
            "a change in the Profile `{}`, made at {}",
            item.profile,
            when(item.at_ms)
        ),
        What::Orphan => "files of a change that is no longer known".to_owned(),
        What::Download => "a forgotten download".to_owned(),
        What::Save => format!("saves that were deleted at {}", when(item.at_ms)),
    }
}

fn trash_shown(report: Report) -> TrashShown {
    TrashShown {
        bytes: report.trash_bytes,
        files: report.trash_files,
        changes: report.journal_entries as u64,
        keep: report.keep_entries as u64,
        days: report.keep_days,
        due: report
            .removed
            .iter()
            .map(|item| TrashLine {
                id: item.id.clone(),
                about: about(item),
                bytes: item.bytes,
            })
            .collect(),
        left_alone: report.untouched,
    }
}

fn trash_text(shown: &TrashShown) -> String {
    let mut lines = vec![
        format!(
            "the trash holds {} in {}; {} can be looked back at",
            super::size(shown.bytes),
            crate::instance::plural(shown.files, "file"),
            crate::instance::plural(shown.changes, "change")
        ),
        format!(
            "kept for an undo: the newest {} of each Profile, and every change of the last {}",
            crate::instance::plural(shown.keep, "change"),
            crate::instance::plural(shown.days, "day")
        ),
    ];
    if shown.due.is_empty() {
        lines.push("nothing is due to go".to_owned());
    } else {
        let bytes = shown.due.iter().map(|item| item.bytes).sum();
        lines.push(format!(
            "due to go: {}, {}; `raul instance trash clean` removes {} now",
            crate::instance::plural(shown.due.len(), "item"),
            super::size(bytes),
            if shown.due.len() == 1 { "it" } else { "them" }
        ));
        // What holds no file is in the count; it says nothing to a person.
        lines.extend(
            shown
                .due
                .iter()
                .filter(|item| item.bytes > 0)
                .map(|item| format!("  {}: {}", super::size(item.bytes), item.about)),
        );
    }
    if !shown.left_alone.is_empty() {
        lines.push(format!(
            "left alone, because they were cut off or cannot be read: {}",
            shown.left_alone.join(", ")
        ));
    }
    lines.join("\n")
}

fn pass_shown(report: &Report) -> Shown {
    let mut lines = Vec::new();
    if !report.removed.is_empty() {
        let changes = report
            .removed
            .iter()
            .filter(|item| item.what == What::Entry)
            .count();
        let other = report.removed.len() - changes;
        lines.push(format!(
            "delete {} of the trash for good: {} that can then no longer be undone, and {}",
            super::size(report.freed_bytes),
            crate::instance::plural(changes, "change"),
            crate::instance::plural(other, "other item")
        ));
        lines.extend(
            report
                .removed
                .iter()
                .filter(|item| item.bytes > 0)
                .map(|item| format!("{}: {}", super::size(item.bytes), about(item))),
        );
    }
    Shown {
        profile: None,
        lines,
        undo: false,
    }
}

/// `instance trash`.
pub(super) fn trash(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<TrashRequest, TrashShown>(
        &["instance", "trash"],
        "Show what the trash of an Instance holds.",
        "Shows how large the trash of the Instance is and what is due to go. The trash holds what changes removed or \
         replaced, so that `raul instance undo` can restore it. After each change, what is no longer kept is deleted by \
         itself. It reads only.",
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &TrashRequest, progress, cancel| {
            trash::pass(
                &pass(folder, request, Action::Report, true),
                progress,
                cancel,
            )
        },
        |_, report| trash_shown(report),
        trash_text,
        clean,
    ))
}

fn pass(
    folder: &std::path::Path,
    request: &TrashRequest,
    action: Action,
    dry_run: bool,
) -> PassRequest {
    PassRequest {
        instance: folder.to_owned(),
        action,
        dry_run,
        keep_entries: request
            .keep
            .map(|keep| usize::try_from(keep).unwrap_or(usize::MAX)),
        keep_days: request.days,
        now_ms: None,
    }
}

/// `instance trash clean`.
pub(super) fn clean_trash(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<TrashRequest, Changed>(
        &["instance", "trash", "clean"],
        "Delete what the trash no longer has to keep.",
        &format!(
            "Deletes what is no longer kept for an undo: old changes with their files, files of changes that are not known \
             any more, and old forgotten downloads. --keep and --days set the limits for this time only. What is deleted \
             cannot be restored. {ASKS}"
        ),
        PAGE,
    )
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &TrashRequest, dry_run, progress, cancel| {
            trash::pass(
                &pass(folder, request, Action::Clean, dry_run),
                progress,
                cancel,
            )
        },
        pass_shown,
    )
}

/// `instance trash empty`.
pub(super) fn empty(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<OfInstanceRequest, Changed>(
        &["instance", "trash", "empty"],
        "Delete the whole trash of an Instance.",
        &format!(
            "Deletes every file of the trash. The changes that need one of them, and the older ones of the same Profile, \
             can no longer be undone; newer ones can. What is deleted cannot be restored. {ASKS}"
        ),
        PAGE,
    )
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, _: &OfInstanceRequest, dry_run, progress, cancel| {
            let all = TrashRequest::default();
            trash::pass(
                &pass(folder, &all, Action::Empty, dry_run),
                progress,
                cancel,
            )
        },
        pass_shown,
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn next(kind: &str) -> NextUndo {
        NextUndo {
            journal: "1".to_owned(),
            kind: kind.to_owned(),
            r#mod: if kind == "install" { "Roads" } else { "" }.to_owned(),
            profile: "Default".to_owned(),
            label: String::new(),
            at_ms: 1_700_000_000_123,
            cut_off: false,
        }
    }

    #[test]
    fn each_kind_of_change_has_its_own_words_and_none_has_an_empty_name() {
        let mut seen = Vec::new();
        for kind in [
            "install",
            "mods",
            "lifecycle",
            "sort",
            "plugins",
            "profile",
            "migrate",
            "new-kind",
        ] {
            let lines = undo_lines(&next(kind));
            assert_eq!(lines.len(), 1);
            assert!(!lines[0].contains("``"), "{}", lines[0]);
            assert!(
                lines[0].ends_with(", made at 2023-11-14 22:13 UTC"),
                "{}",
                lines[0]
            );
            assert!(!seen.contains(&lines[0]), "{}", lines[0]);
            seen.extend(lines);
        }
        let cut_off = NextUndo {
            cut_off: true,
            label: "made up".to_owned(),
            ..next("mods")
        };
        let lines = undo_lines(&cut_off);
        assert!(lines[0].contains(" (made up), made at"), "{lines:?}");
        assert!(lines[1].contains("cut off"), "{lines:?}");
    }

    #[test]
    fn an_undo_names_the_files_that_it_kept() {
        let kept = json!({"kept": [".nvmod/trash/1/undone/mods/Roads/notes.txt"]});
        let done = undone(vec!["undo".to_owned()], "Default".to_owned(), kept);
        assert!(
            done.changes[1].contains("kept in the trash"),
            "{:?}",
            done.changes
        );
        assert!(done.changes[1].ends_with("mods/Roads/notes.txt"));
        let none = undone(vec!["undo".to_owned()], String::new(), json!({}));
        assert_eq!((none.changes.len(), none.profile), (2, None));
    }
}
