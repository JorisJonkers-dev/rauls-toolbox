// SPDX-License-Identifier: GPL-3.0-only

//! The saves of a Profile: `raul saves`. Each job is a job of `nvmod-api` with the name of an Instance in the place
//! of its folder; the rules are there.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::saves as api;
use raul_job::{Job, JobSpec, Planned, SpecDraft, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::env::{Env, KnownInstance};
use crate::family::Family;
use crate::instance::{WITH_PATHS, clean, names_instance, reading};
use crate::nvmod::carry;
use crate::on_instance::on_instance;

mod backups;
mod delete;

const PAGE: &str = "saves";

/// What a job on the saves of one Profile is asked: `saves list`, `check`, `checksum` and `backup`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SavesRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// The Wine prefix that holds the saves of a Profile without saves of its own. Without it, the prefix of the
    /// Instance.
    pub prefix: Option<PathBuf>,
}

/// What `saves restore` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SavesRestoreRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Wine prefix that holds the saves of a Profile without saves of its own. Without it, the prefix of the
    /// Instance.
    #[serde(default)]
    pub prefix: Option<PathBuf>,
    /// The backup, by the id that `saves backup` gave, or `latest`.
    pub id: String,
}

/// What `saves transfer` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SavesTransferRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The Profile to copy the saves from.
    pub from: String,
    /// The Profile to copy them to.
    pub to: String,
    /// The Wine prefix that holds the saves of a Profile without saves of its own. Without it, the prefix of the
    /// Instance.
    #[serde(default)]
    pub prefix: Option<PathBuf>,
    /// Copy also the saves that have no co-save of the script extender beside them.
    #[serde(default)]
    pub force: bool,
}

names_instance!(
    SavesRequest,
    SavesRestoreRequest,
    SavesTransferRequest,
    backups::SavesBackupsRequest,
    delete::SavesDeleteRequest
);

/// One save.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SaveLine {
    /// The name of its file.
    pub name: String,
    /// Its size in bytes.
    pub size: u64,
    /// When it was last written, in seconds since 1970.
    pub modified: Option<i64>,
    /// `ok`, or `unreadable` when its head cannot be read.
    pub status: String,
    /// Why its head cannot be read.
    pub problem: Option<String>,
    /// How many plugins it was made with.
    pub plugins: Option<u64>,
    /// The name of the character, as the player gave it.
    pub player: Option<String>,
    /// Whether the co-save of the script extender is beside it.
    pub cosave: bool,
}

/// The saves of a Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SavesListed {
    /// The Profile.
    pub profile: String,
    /// The folder of the saves.
    pub folder: PathBuf,
    /// Whether the Profile keeps its own saves.
    pub local: bool,
    /// The saves, sorted by name.
    pub saves: Vec<SaveLine>,
}

/// One save, checked against the active plugins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SaveCheckLine {
    /// The name of its file.
    pub name: String,
    /// `ok`, `missing-plugins` or `unreadable`.
    pub status: String,
    /// The plugins it was made with that are not active in the Profile.
    pub missing: Vec<String>,
    /// Why its head cannot be read.
    pub problem: Option<String>,
}

/// The saves of a Profile, checked against its active plugins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SavesChecked {
    /// The Profile.
    pub profile: String,
    /// The folder of the saves.
    pub folder: PathBuf,
    /// Whether every save is `ok`.
    pub clean: bool,
    /// How many plugins are active in the Profile.
    pub active: u64,
    /// Every save.
    pub saves: Vec<SaveCheckLine>,
}

/// The size and the checksum of one save file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SumLine {
    /// The name of the file.
    pub name: String,
    /// Its size in bytes.
    pub size: u64,
    /// Its SHA-256 checksum, in hexadecimal.
    pub sha256: String,
}

/// The checksums of the saves of a Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SavesSummed {
    /// The Profile.
    pub profile: String,
    /// The folder of the saves.
    pub folder: PathBuf,
    /// Every file, sorted by name.
    pub files: Vec<SumLine>,
}

/// The backup that `saves backup` made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SavesBackedUp {
    /// The Profile.
    pub profile: String,
    /// The id of the backup, which `saves restore` takes.
    pub id: String,
    /// How many files were copied.
    pub files: u64,
    /// How many bytes were copied.
    pub bytes: u64,
    /// How many symbolic links were left out.
    pub skipped_links: u64,
}

/// What `saves restore` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SavesRestored {
    /// The Profile.
    pub profile: String,
    /// The backup that was restored.
    pub restored: String,
    /// The backup of the saves as they were before. Restore it to undo. None when there were no saves.
    pub pre_restore: Option<String>,
    /// How many files were written.
    pub files: u64,
    /// The files in the folder that the backup does not have. They were left alone.
    pub kept_extra: Vec<String>,
}

/// What `saves transfer` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SavesTransferred {
    /// The files that were written: saves and co-saves.
    pub copied: Vec<String>,
    /// The files that were there already, with the same content.
    pub already_there: Vec<String>,
    /// The saves that were copied without a co-save.
    pub without_cosave: Vec<String>,
}

fn listed(output: api::ListOutput) -> SavesListed {
    SavesListed {
        profile: output.profile,
        folder: output.dir,
        local: output.local,
        saves: output
            .saves
            .into_iter()
            .map(|save| SaveLine {
                name: save.name,
                size: save.size,
                modified: save.modified,
                status: save.status.to_owned(),
                problem: save.problem,
                plugins: save.plugins.map(|count| count as u64),
                player: save.player,
                cosave: save.cosave,
            })
            .collect(),
    }
}

fn whose(local: bool) -> &'static str {
    if local {
        "the Profile's own"
    } else {
        "shared with the other Profiles"
    }
}

fn listed_text(list: &SavesListed) -> String {
    let mut lines = vec![format!(
        "{} of the Profile `{}` in {} ({})",
        crate::instance::plural(list.saves.len(), "save"),
        list.profile,
        list.folder.display(),
        whose(list.local)
    )];
    lines.extend(list.saves.iter().map(|save| {
        let mut notes = vec![crate::instance::plural(save.size, "byte")];
        if let Some(plugins) = save.plugins {
            notes.push(crate::instance::plural(plugins, "plugin"));
        }
        if save.cosave {
            notes.push("with a co-save".to_owned());
        }
        if let Some(why) = &save.problem {
            notes.push(format!("cannot be read: {why}"));
        }
        format!("  {}  {}", save.name, notes.join(", "))
    }));
    lines.join("\n")
}

/// The spec of a job on the saves: the prefix is a path, so a tool server does not get it.
fn saves_spec(draft: SpecDraft) -> Result<JobSpec, SpecError> {
    draft
        .path_param("prefix")
        .param_faces("prefix", WITH_PATHS)
        .finish()
}

/// Reads the saves of a Profile.
fn read(
    folder: &Path,
    profile: Option<&String>,
    prefix: Option<&PathBuf>,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<SavesListed, Failure> {
    let request = api::ListRequest {
        instance: folder.to_owned(),
        profile: profile.cloned(),
        prefix: prefix.cloned(),
    };
    carry(
        progress,
        cancel,
        |progress, cancel| api::list(&request, progress, cancel),
        listed,
    )
}

/// `saves list`.
fn list(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = saves_spec(JobSpec::of::<SavesRequest, SavesListed>(
        &["saves", "list"],
        "List the saves of a Profile.",
        "Lists the saves of a Profile: its own folder when the Profile keeps its own saves, and the folder of the \
         game in the Wine prefix otherwise. Each save is listed with its size, the number of plugins it was made \
         with, and whether the co-save of the script extender is beside it. It reads only.",
        PAGE,
    ))?;
    Ok(reading(
        env,
        spec,
        |folder, request: &SavesRequest, progress, cancel| {
            let list = api::ListRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                prefix: request.prefix.clone(),
            };
            api::list(&list, progress, cancel)
        },
        |_, output| listed(output),
        listed_text,
        clean,
    ))
}

fn checked_text(found: &SavesChecked) -> String {
    let mut lines = vec![format!(
        "{} of the Profile `{}` checked against its {}: {}",
        crate::instance::plural(found.saves.len(), "save"),
        found.profile,
        crate::instance::plural(found.active, "active plugin"),
        if found.clean {
            "every one has its plugins active"
        } else {
            "not every one has its plugins active and can be read"
        }
    )];
    lines.extend(found.saves.iter().map(|save| {
        let note = match (&save.problem, save.missing.is_empty()) {
            (Some(why), _) => format!("cannot be read: {why}"),
            (None, true) => "ok".to_owned(),
            (None, false) => format!("needs {}", save.missing.join(", ")),
        };
        format!("  {}  {note}", save.name)
    }));
    lines.join("\n")
}

/// `saves check`.
fn check(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = saves_spec(JobSpec::of::<SavesRequest, SavesChecked>(
        &["saves", "check"],
        "Check the saves of a Profile against its active plugins.",
        "Compares the plugins that each save was made with to the plugins that are active in the Profile, and names \
         the ones a save needs that are not active. Exit code 1 when a save needs a plugin that is not active, or \
         cannot be read. It reads only.",
        PAGE,
    ))?;
    Ok(reading(
        env,
        spec,
        |folder, request: &SavesRequest, progress, cancel| {
            let check = api::CheckRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                prefix: request.prefix.clone(),
            };
            api::check(&check, progress, cancel)
        },
        |_, output: api::CheckOutput| SavesChecked {
            profile: output.profile,
            folder: output.dir,
            clean: output.clean,
            active: output.active as u64,
            saves: output
                .saves
                .into_iter()
                .map(|save| SaveCheckLine {
                    name: save.name,
                    status: save.status.to_owned(),
                    missing: save.missing,
                    problem: save.problem,
                })
                .collect(),
        },
        checked_text,
        |found| {
            if found.clean {
                Verdict::Clean
            } else {
                Verdict::Problem
            }
        },
    ))
}

/// `saves checksum`.
fn checksum(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = saves_spec(JobSpec::of::<SavesRequest, SavesSummed>(
        &["saves", "checksum"],
        "Print the size and the checksum of every save of a Profile.",
        "Prints the size and the SHA-256 checksum of every file in the folder of the saves, to compare two copies \
         of the saves. It reads only.",
        PAGE,
    ))?;
    Ok(reading(
        env,
        spec,
        |folder, request: &SavesRequest, progress, cancel| {
            let sum = api::ChecksumRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                prefix: request.prefix.clone(),
            };
            api::checksum(&sum, progress, cancel)
        },
        |_, output: api::ChecksumOutput| SavesSummed {
            profile: output.profile,
            folder: output.dir,
            files: output
                .checksums
                .into_iter()
                .map(|(name, (size, sha256))| SumLine { name, size, sha256 })
                .collect(),
        },
        |summed| {
            let mut lines = vec![format!(
                "{} of the saves of the Profile `{}` in {}",
                crate::instance::plural(summed.files.len(), "file"),
                summed.profile,
                summed.folder.display()
            )];
            lines.extend(
                summed
                    .files
                    .iter()
                    .map(|file| format!("  {}  {}  {}", file.sha256, file.size, file.name)),
            );
            lines.join("\n")
        },
        clean,
    ))
}

const ASKS: &str = "The command shows what it would do and asks first; --yes does not ask and --dry-run only shows.";

/// `saves backup`.
fn backup(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = saves_spec(
        JobSpec::of::<SavesRequest, SavesBackedUp>(
            &["saves", "backup"],
            "Copy the saves of a Profile to a backup.",
            &format!(
                "Copies every file of the folder of the saves into a new backup inside the Instance. The saves are \
                 only read. Symbolic links are left out. {ASKS} A save that was written since the plan makes the \
                 plan out of date."
            ),
            PAGE,
        )
        .changes(true),
    )?;
    on_instance(
        env,
        spec,
        |instance: &KnownInstance, request: &SavesRequest, progress, cancel| {
            read(
                &instance.folder,
                request.profile.as_ref(),
                request.prefix.as_ref(),
                progress,
                cancel,
            )
            .map(|found| Planned {
                changes: vec![format!(
                    "copy {} of the Profile `{}` in {} to a new backup",
                    crate::instance::plural(found.saves.len(), "save"),
                    found.profile,
                    found.folder.display()
                )],
                data: found,
            })
        },
        |instance: &KnownInstance, request: SavesRequest, found: SavesListed, progress, cancel| {
            let backup = api::BackupRequest {
                instance: instance.folder.clone(),
                // The Profile of the plan, also when another one became the active one since.
                profile: Some(found.profile),
                prefix: request.prefix,
            };
            carry(
                progress,
                cancel,
                |progress, cancel| api::backup(&backup, progress, cancel),
                |made| SavesBackedUp {
                    profile: made.profile,
                    id: made.id,
                    files: made.files as u64,
                    bytes: made.bytes,
                    skipped_links: made.skipped_links as u64,
                },
            )
        },
        |made| {
            let mut lines = vec![format!(
                "made the backup `{}` of the saves of the Profile `{}`: {}, {}",
                made.id,
                made.profile,
                crate::instance::plural(made.files, "file"),
                crate::instance::plural(made.bytes, "byte")
            )];
            if made.skipped_links > 0 {
                lines.push(format!(
                    "{} {} left out",
                    crate::instance::plural(made.skipped_links, "symbolic link"),
                    if made.skipped_links == 1 {
                        "was"
                    } else {
                        "were"
                    }
                ));
            }
            lines.join("\n")
        },
        clean,
    )
}

fn restored_text(done: &SavesRestored) -> String {
    let mut lines = vec![format!(
        "restored the backup `{}` into the saves of the Profile `{}`: {}",
        done.restored,
        done.profile,
        crate::instance::plural(done.files, "file")
    )];
    lines.push(match &done.pre_restore {
        Some(id) => format!("the saves as they were are the backup `{id}`; restore it to undo"),
        None => "there were no saves before, so no backup of them was made".to_owned(),
    });
    if !done.kept_extra.is_empty() {
        lines.push(format!(
            "left alone, because the backup does not have them: {}",
            done.kept_extra.join(", ")
        ));
    }
    lines.join("\n")
}

/// What a plan to restore saves holds: the backup, by its id also when `latest` was asked for, and the saves there now.
#[derive(Debug, Serialize, Deserialize)]
struct RestoreFrom {
    id: String,
    now: SavesListed,
}

/// `saves restore`.
fn restore(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = saves_spec(
        JobSpec::of::<SavesRestoreRequest, SavesRestored>(
            &["saves", "restore"],
            "Bring the saves of a Profile back from a backup.",
            &format!(
                "Copies the files of a backup back into the folder of the saves. The id is the one that `raul saves \
                 backup` gave, or `latest`. The saves as they are now are copied to a new backup first, so restoring \
                 that one undoes the restore. A file that the backup does not have is left alone. {ASKS}"
            ),
            PAGE,
        )
        .positional("id")
        .changes(true),
    )?;
    on_instance(
        env,
        spec,
        |instance: &KnownInstance, request: &SavesRestoreRequest, progress, cancel| {
            let now = match read(
                &instance.folder,
                request.profile.as_ref(),
                request.prefix.as_ref(),
                progress,
                cancel,
            ) {
                Outcome::Completed(now) => now,
                Outcome::Cancelled => return Outcome::Cancelled,
                Outcome::Failed(failure) => return Outcome::Failed(failure),
            };
            let which = api::RestoreRequest {
                instance: instance.folder.clone(),
                profile: Some(now.profile.clone()),
                prefix: request.prefix.clone(),
                id: request.id.clone(),
            };
            carry(
                progress,
                cancel,
                |progress, cancel| api::restore_plan(&which, progress, cancel),
                |id| Planned {
                    changes: vec![
                        format!(
                            "copy the saves of the backup `{id}` into {} for the Profile `{}`",
                            now.folder.display(),
                            now.profile
                        ),
                        format!(
                            "{} copied to a new backup first",
                            if now.saves.len() == 1 {
                                "the save that is there now is".to_owned()
                            } else {
                                format!("the {} saves there now are", now.saves.len())
                            }
                        ),
                    ],
                    data: RestoreFrom { id, now },
                },
            )
        },
        |instance: &KnownInstance,
         request: SavesRestoreRequest,
         from: RestoreFrom,
         progress,
         cancel| {
            let restore = api::RestoreRequest {
                instance: instance.folder.clone(),
                profile: Some(from.now.profile),
                prefix: request.prefix,
                // The backup that the plan names, also when `latest` was asked for.
                id: from.id,
            };
            carry(
                progress,
                cancel,
                |progress, cancel| api::restore(&restore, progress, cancel),
                |done| SavesRestored {
                    profile: done.profile,
                    restored: done.restored,
                    pre_restore: done.pre_restore,
                    files: done.files as u64,
                    kept_extra: done.kept_extra,
                },
            )
        },
        restored_text,
        clean,
    )
}

fn transferred_text(done: &SavesTransferred) -> String {
    let mut lines = vec![format!(
        "copied {}",
        crate::instance::plural(done.copied.len(), "file")
    )];
    if !done.already_there.is_empty() {
        lines.push(format!(
            "{} {} there already, with the same content",
            crate::instance::plural(done.already_there.len(), "file"),
            if done.already_there.len() == 1 {
                "was"
            } else {
                "were"
            }
        ));
    }
    if !done.without_cosave.is_empty() {
        lines.push(format!(
            "copied without a co-save: {}",
            done.without_cosave.join(", ")
        ));
    }
    lines.join("\n")
}

/// `saves transfer`.
fn transfer(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = saves_spec(
        JobSpec::of::<SavesTransferRequest, SavesTransferred>(
            &["saves", "transfer"],
            "Copy the saves of one Profile to another.",
            &format!(
                "Copies the saves of one Profile, each with its co-save of the script extender, to another Profile. \
                 Nothing is removed from the first one, and a file that is there already is not replaced. A save \
                 without a co-save is refused unless --force is given. {ASKS}"
            ),
            PAGE,
        )
        .positional("from")
        .positional("to")
        .changes(true),
    )?;
    on_instance(
        env,
        spec,
        |instance: &KnownInstance, request: &SavesTransferRequest, progress, cancel| {
            read(
                &instance.folder,
                Some(&request.from),
                request.prefix.as_ref(),
                progress,
                cancel,
            )
            .map(|found| Planned {
                changes: vec![format!(
                    "copy {} of the Profile `{}` to the Profile `{}`",
                    crate::instance::plural(found.saves.len(), "save"),
                    found.profile,
                    request.to
                )],
                data: found,
            })
        },
        |instance: &KnownInstance,
         request: SavesTransferRequest,
         found: SavesListed,
         progress,
         cancel| {
            let transfer = api::TransferRequest {
                instance: instance.folder.clone(),
                from: found.profile,
                to: request.to,
                prefix: request.prefix,
                force: request.force,
            };
            carry(
                progress,
                cancel,
                |progress, cancel| api::transfer(&transfer, progress, cancel),
                |done| SavesTransferred {
                    copied: done.copied,
                    already_there: done.already_there,
                    without_cosave: done.without_cosave,
                },
            )
        },
        transferred_text,
        clean,
    )
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new()
        .group(&["saves"], "List, check, back up, move and delete saves.")
        .job(list(env)?)
        .job(check(env)?)
        .job(checksum(env)?)
        .job(backup(env)?)
        .job(backups::backups(env)?)
        .job(restore(env)?)
        .job(transfer(env)?)
        .job(delete::delete(env)?))
}

#[cfg(test)]
pub(crate) mod tests {
    use nvbase_jobs::Outcome;
    use raul_job::{Face, Verdict};
    use serde_json::json;

    use crate::instance::tests::World;

    /// A made-up Instance whose Profile keeps its own saves: two files that are no saves, one with a co-save.
    pub(super) fn with_saves() -> World {
        let world = World::new();
        world.ok(
            &["profile", "set"],
            json!({"switch": "local-saves", "value": "on"}),
        );
        world.write("profiles/Default/saves/Save 1.fos", b"made up");
        world.write("profiles/Default/saves/Save 1.nvse", b"made up too");
        world.write("profiles/Default/saves/Save 2.fos", b"made up");
        world
    }

    #[test]
    fn list_shows_the_saves_of_the_profile_and_says_when_no_prefix_holds_them() {
        let world = World::new();
        let why = world.refused(&["saves", "list"], json!({}));
        assert!(
            why.starts_with(
                "profile `Default` keeps its saves in the prefix, and no prefix was found"
            ),
            "{why}"
        );
        let world = with_saves();
        let done = world.ok(&["saves", "list"], json!({}));
        assert_eq!(done.value["local"], true);
        assert_eq!(done.value["saves"][0]["name"], "Save 1.fos");
        assert_eq!(done.value["saves"][0]["cosave"], true);
        assert_eq!(done.value["saves"][1]["status"], "unreadable");
        let lines: Vec<&str> = done.text.lines().collect();
        assert!(
            lines[0].starts_with("2 saves of the Profile `Default` in ")
                && lines[0].ends_with("(the Profile's own)"),
            "{}",
            done.text
        );
        assert!(lines[1].starts_with("  Save 1.fos  7 bytes, with a co-save, cannot be read: "));
    }

    #[test]
    fn check_is_a_problem_when_a_save_cannot_be_read() {
        let world = with_saves();
        let done = world.ok(&["saves", "check"], json!({}));
        assert_eq!(done.verdict, Verdict::Problem);
        assert_eq!(done.value["clean"], false);
        assert_eq!(done.value["active"], 3);
        assert!(
            done.text.starts_with(
                "2 saves of the Profile `Default` checked against its 3 active plugins: not every one has its \
                 plugins active and can be read\n  Save 1.fos  cannot be read: "
            ),
            "{}",
            done.text
        );
        world.refused(&["saves", "check"], json!({"profile": "Nope"}));
    }

    #[test]
    fn checksum_gives_the_size_and_the_sum_of_every_file() {
        let world = with_saves();
        let done = world.ok(&["saves", "checksum"], json!({}));
        let files = done.value["files"].as_array().unwrap();
        assert_eq!(files.len(), 3);
        assert_eq!(files[1]["name"], "Save 1.nvse");
        assert_eq!(files[1]["size"], 11);
        assert_eq!(files[0]["sha256"], files[2]["sha256"], "the same bytes");
        assert_eq!(files[0]["sha256"].as_str().unwrap().len(), 64);
    }

    #[test]
    fn backup_copies_the_saves_and_restore_brings_them_back_and_keeps_the_state_before() {
        let world = with_saves();
        let plan = world.plan(&["saves", "backup"], json!({}));
        assert!(
            plan.changes[0].starts_with("copy 2 saves of the Profile `Default` in ")
                && plan.changes[0].ends_with(" to a new backup"),
            "{:?}",
            plan.changes
        );
        let Outcome::Completed(made) = world.apply(&["saves", "backup"], plan) else {
            panic!("not applied");
        };
        assert_eq!(made.value["files"], 3);
        assert_eq!(made.value["bytes"], 25);
        let id = made.value["id"].as_str().unwrap().to_owned();
        world.write("profiles/Default/saves/Save 1.fos", b"played on");
        let plan = world.plan(&["saves", "restore"], json!({"id": "latest"}));
        assert!(
            plan.changes[0].starts_with(&format!("copy the saves of the backup `{id}` into ")),
            "{:?}",
            plan.changes
        );
        assert_eq!(
            plan.changes[1],
            "the 2 saves there now are copied to a new backup first"
        );
        let Outcome::Completed(done) = world.apply(&["saves", "restore"], plan) else {
            panic!("not applied");
        };
        assert_eq!(done.value["restored"], id.as_str());
        assert_eq!(world.text("profiles/Default/saves/Save 1.fos"), "made up");
        let before = done.value["pre_restore"].as_str().unwrap().to_owned();
        assert!(
            done.text
                .contains(&format!("the backup `{before}`; restore it to undo"))
        );
        world.ok(&["saves", "restore"], json!({"id": before}));
        assert_eq!(world.text("profiles/Default/saves/Save 1.fos"), "played on");
        let why = world.refused(&["saves", "restore"], json!({"id": "nope"}));
        assert_eq!(why, "there is no save backup `nope`");
    }

    #[test]
    fn a_plan_to_back_up_is_out_of_date_when_a_save_was_written_since() {
        let world = with_saves();
        let plan = world.plan(&["saves", "backup"], json!({}));
        world.write("profiles/Default/saves/Save 3.fos", b"made up");
        assert!(world.out_of_date(&["saves", "backup"], plan));
        assert!(
            !world
                .folder()
                .join("profiles/Default/save-backups")
                .exists()
        );
    }

    #[test]
    fn a_plan_to_restore_is_out_of_date_when_a_save_or_a_newer_backup_was_made_since() {
        let world = with_saves();
        let why = world.no_plan(&["saves", "restore"], json!({"id": "latest"}));
        assert_eq!(why, "there is no save backup yet");
        world.ok(&["saves", "backup"], json!({}));
        let plan = world.plan(&["saves", "restore"], json!({"id": "latest"}));
        world.write("profiles/Default/saves/Save 4.fos", b"made up");
        assert!(world.out_of_date(&["saves", "restore"], plan));
        let plan = world.plan(&["saves", "restore"], json!({"id": "latest"}));
        world.ok(&["saves", "backup"], json!({}));
        assert!(world.out_of_date(&["saves", "restore"], plan));
        let why = world.no_plan(&["saves", "restore"], json!({"id": "nope"}));
        assert_eq!(why, "there is no save backup `nope`");
    }

    #[test]
    fn transfer_copies_the_saves_to_another_profile_and_asks_for_force_without_a_cosave() {
        let world = with_saves();
        world.ok(&["profile", "create"], json!({"name": "Other"}));
        world.ok(
            &["profile", "set"],
            json!({"profile": "Other", "switch": "local-saves", "value": "on"}),
        );
        let request = json!({"from": "Default", "to": "Other"});
        let plan = world.plan(&["saves", "transfer"], request.clone());
        assert_eq!(
            plan.changes,
            ["copy 2 saves of the Profile `Default` to the Profile `Other`"]
        );
        let why = world.refused(&["saves", "transfer"], request);
        assert!(
            why.starts_with("no .nvse co-save next to: Save 2.fos"),
            "{why}"
        );
        let forced = json!({"from": "Default", "to": "Other", "force": true});
        let done = world.ok(&["saves", "transfer"], forced.clone());
        assert_eq!(
            done.value,
            json!({"copied": ["Save 1.fos", "Save 1.nvse", "Save 2.fos"], "already_there": [],
                   "without_cosave": ["Save 2.fos"]})
        );
        assert_eq!(
            done.text,
            "copied 3 files\ncopied without a co-save: Save 2.fos"
        );
        assert_eq!(
            world.text("profiles/Other/saves/Save 1.nvse"),
            "made up too"
        );
        let again = world.ok(&["saves", "transfer"], forced);
        assert_eq!(again.value["copied"], json!([]));
        assert!(
            again.text.contains("3 files were there already"),
            "{}",
            again.text
        );
        let why = world.refused(
            &["saves", "transfer"],
            json!({"from": "Nope", "to": "Other"}),
        );
        assert_eq!(why, "the Instance has no profile `Nope`");
    }

    #[test]
    fn the_jobs_that_write_have_a_plan_and_no_tool_of_an_assistant_gets_the_prefix() {
        let world = World::empty();
        for (verb, changes) in [
            ("list", false),
            ("check", false),
            ("checksum", false),
            ("backup", true),
            ("restore", true),
            ("transfer", true),
        ] {
            let job = world.job(&["saves", verb]);
            assert_eq!(
                (job.plans(), job.spec().changes),
                (changes, changes),
                "{verb}"
            );
            assert!(job.spec().faces.contains(Face::Mcp), "{verb}");
            let prefix = job.spec().param("prefix").expect("a prefix");
            assert!(!prefix.faces.contains(Face::Mcp), "{verb}");
            assert!(prefix.faces.contains(Face::Cli), "{verb}");
        }
    }
}
